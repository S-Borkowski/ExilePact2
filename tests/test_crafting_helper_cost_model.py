"""tools/crafting_helper/cost_model.py: the cost model, its case files and its spec.

The model is built from `docs/models/crafting-cost-spec.md` alone and holds
the engine to the spec through the shared case files
`apps/crafting-helper/crates/ch-engine/tests/items/cost/price-cases.json`,
`cost-cases.json` and `carry-cases.json`.

Baselines (how things stand without a price): the slot model's route chains
still solve as `route-chance.json` records, and with *Show average cost* off
the comparison of two routes is exactly the slot model's `recommend`
(`..._baseline`).

Targets: every case projects as its file records; a few values worked by
hand here, apart from the case files, so neither can drift to match the
other; each price and cost rule of the spec, each with a control beside it
(a market the rule has to leave out, or a mutated record the checker has
to refuse); and the instrument check, a seeded simulation that spends
currency try by try and must agree with the closed form, with a wrong price
as its positive control.
"""
import ast
import contextlib
import copy
import io
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import cost_model as cm  # noqa: E402
from tools.crafting_helper import slot_model as sm  # noqa: E402

SPEC = ROOT / "docs" / "models" / "crafting-cost-spec.md"
COST_DIR = ROOT / "apps" / "crafting-helper" / "crates" / "ch-engine" / "tests" / "items" / "cost"

PRICE_KINDS = {"pooled", "one-quote", "quote-without-rate", "zero-volume", "other-league",
               "private-league", "thin", "no-market-in-league"}
COST_KINDS = {"all-priced", "missing-price", "unknown-step", "certain-route", "with-base-price",
              "no-base-price", "compare-by-cost", "compare-falls-back-to-uses", "three-units",
              "unit-without-price"}
CARRY_KINDS = {"filled", "zero-part", "rounded", "carried", "below-one", "left-out"}

EX, CH, DI = "ex", "chaos", "div"
QUOTES = {"exalted": EX, "chaos": CH, "divine": DI}
LEAGUE = "Conquerors of Wraeclast"


def market(a, b, va, vb, league=LEAGUE, ratios=None):
    lo, hi = ratios or ({a: 1, b: 1}, {a: 1, b: 1})
    return {"league": league, "market_id": f"{a}|{b}", "market_pair": [a, b],
            "volume_traded": {a: va, b: vb}, "lowest_stock": {a: 1, b: 1}, "highest_stock": {a: 2, b: 2},
            "lowest_ratio": lo, "highest_ratio": hi}


RATES = [market(DI, EX, 2, 480), market(CH, EX, 100, 1200)]


def table(markets, items, league=LEAGUE):
    return cm.price_table({"next_change_id": 0, "markets": markets}, league, QUOTES, items)


def chains():
    return {c["id"]: c for c in sm.load_route_chance()["chains"]}


def solved(cid):
    return sm.solve_chain(chains()[cid])


class Baseline(unittest.TestCase):
    def test_route_chains_solve_as_recorded_baseline(self):
        # the expected uses a cost is built on are the slot model's, unchanged
        self.assertEqual(sm.chance_problems(), [])

    def test_switch_off_compares_by_uses_as_today_baseline(self):
        data = sm.load_route_chance()
        for rec in data["recommendations"]:
            with self.subTest(recommendation=rec["id"]):
                routes = [(rid, solved(rid)) for rid in rec["routes"]]
                got = cm.compare(routes, None)
                today = sm.recommend(routes)
                self.assertEqual(got["basis"], "uses")
                self.assertEqual((got["recommended"], got["per_craft"], got["missing"]),
                                 (today["recommended"], today["per_craft"], today["missing"]))
                self.assertEqual(got["unpriced"], [])


class Cases(unittest.TestCase):
    def test_case_files_match_the_model(self):
        self.assertEqual(cm.check(), [])
        for name in ("price-cases.json", "cost-cases.json", "carry-cases.json"):
            with self.subTest(file=name):
                data = cm.load(COST_DIR / name)
                self.assertEqual(data["spec"], "docs/models/crafting-cost-spec.md")
                ids = [c["id"] for c in data["cases"]]
                self.assertEqual(len(ids), len(set(ids)), "case ids are unique")
                for c in data["cases"]:
                    self.assertTrue(c["about"].strip(), c["id"])

    def test_case_files_cover_every_kind(self):
        price = {c["kind"] for c in cm.load(cm.PRICE_CASES)["cases"]}
        cost = {c["kind"] for c in cm.load(cm.COST_CASES)["cases"]}
        self.assertEqual(price, PRICE_KINDS)
        self.assertEqual(cost, COST_KINDS)
        # the cost cases' routes are the slot spec's recorded chains
        known = set(chains())
        for c in cm.load(cm.COST_CASES)["cases"]:
            with self.subTest(case=c["id"]):
                self.assertLessEqual(set(c["routes"]), known)
                self.assertEqual(bool(c["compare"]), len(c["routes"]) == 2)

    def test_a_changed_expectation_is_reported(self):
        price = cm.load(cm.PRICE_CASES)
        cost = cm.load(cm.COST_CASES)
        bad_price, bad_cost = copy.deepcopy(price), copy.deepcopy(cost)
        first = next(iter(bad_price["cases"][0]["expect"]["items"].values()))
        first["price"] += 0.01
        bad_cost["cases"][0]["expect"]["routes"]["uncertain-removal"]["attempt"] += 0.01
        cmp_case = next(c for c in bad_cost["cases"] if c["kind"] == "compare-by-cost")
        cmp_case["expect"]["comparison"]["recommended"] = "the other one"
        with tempfile.TemporaryDirectory() as tmp:
            p, c = Path(tmp) / "price.json", Path(tmp) / "cost.json"
            p.write_text(json.dumps(bad_price), encoding="utf-8")
            c.write_text(json.dumps(bad_cost), encoding="utf-8")
            problems = cm.check(p, c)
            self.assertEqual(len(problems), 3, problems)
            with contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(cm.main(["check", "--price", str(p), "--cost", str(c)]), 1)
            self.assertIn("3 difference(s)", out.getvalue())
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(cm.main(["check"]), 0)

    def test_worked_by_hand(self):
        # written here from the spec, apart from the case files
        cases = {c["id"]: c for c in cm.load(cm.PRICE_CASES)["cases"]}
        pooled = cases["pooled-three-quotes"]["expect"]
        self.assertAlmostEqual(pooled["rates"]["chaos"], 1200 / 100, places=9)
        self.assertAlmostEqual(pooled["rates"]["divine"], 480 / 2, places=9)
        item_a = next(v for k, v in pooled["items"].items() if k.endswith("CaseItemA"))
        self.assertAlmostEqual(item_a["price"], (50 + 100 * 12 + 1 * 240) / (10 + 20 + 5), places=9)
        self.assertEqual(item_a["traded"], 35)
        thin = cases["thin-below-ten"]["expect"]["items"]
        self.assertEqual(sorted(v["thin"] for k, v in thin.items() if "CaseItem" in k), [False, True])

        cost = {c["id"]: c for c in cm.load(cm.COST_CASES)["cases"]}
        ur = cost["uncertain-removal-priced"]["expect"]["routes"]["uncertain-removal"]
        attempt = 3.25 * 4 + 3 * 20 + 3 * 30 + 2.25 * 15
        self.assertAlmostEqual(ur["attempt"], attempt, places=9)
        self.assertAlmostEqual(ur["per_item"], attempt / 0.75, places=9)
        fb = cost["fracture-with-base"]["expect"]["routes"]["fracture-then-reroll"]
        self.assertAlmostEqual(fb["per_item"], (60 + 0.25 * 4 + 5 * 2 + 10) / 0.25, places=9)
        pick = cost["cost-picks-fracture"]["expect"]["comparison"]
        self.assertEqual(pick["basis"], "cost")
        self.assertAlmostEqual(pick["per_item"]["fracture-then-reroll"], 50.0, places=9)
        self.assertAlmostEqual(pick["per_item"]["annul-down-then-reroll"], 53.0, places=9)
        self.assertEqual(pick["recommended"], "fracture-then-reroll")
        # control: on the same routes, uses recommend the other one
        self.assertEqual(sm.recommend([(r, solved(r)) for r in ("fracture-then-reroll", "annul-down-then-reroll")])
                         ["recommended"], "annul-down-then-reroll")


class Price(unittest.TestCase):
    def test_pooled_by_volume_never_one_quote(self):
        got = table(RATES + [market("a", EX, 10, 50), market(CH, "a", 100, 20), market("a", DI, 5, 1)], ["a"])
        self.assertAlmostEqual(got["items"]["a"]["price"], 1490 / 35, places=9)
        for one in (50 / 10, 1200 / 20, 240 / 5):
            self.assertNotAlmostEqual(got["items"]["a"]["price"], one, places=3)

    def test_exalted_is_one_and_quotes_are_their_rates(self):
        got = table(RATES, [EX, CH, DI])
        self.assertEqual(got["items"][EX]["price"], 1.0)
        self.assertAlmostEqual(got["items"][CH]["price"], 12.0, places=9)
        self.assertAlmostEqual(got["items"][DI]["price"], 240.0, places=9)
        self.assertEqual(got["items"][DI]["traded"], 2)
        self.assertTrue(got["items"][DI]["thin"])

    def test_only_the_chosen_league_exactly(self):
        others = [market("a", EX, 50, 500, league="Standard"),
                  market("a", EX, 50, 5000, league=f"{LEAGUE} (PL12345)"),
                  market("a", EX, 50, 50, league=f"HC {LEAGUE}"),
                  market("a", EX, 50, 50, league=LEAGUE.lower())]
        got = table(RATES + [market("a", EX, 20, 60)] + others, ["a"])
        self.assertAlmostEqual(got["items"]["a"]["price"], 3.0, places=9)
        self.assertEqual(got["markets"], 3)
        # control: the private league chosen reads its own market
        private = table(RATES + [market("a", EX, 20, 60)] + others, ["a"], league=f"{LEAGUE} (PL12345)")
        self.assertAlmostEqual(private["items"]["a"]["price"], 100.0, places=9)

    def test_no_volume_no_price_never_zero(self):
        got = table(RATES + [market("a", EX, 0, 0, ratios=({"a": 0, EX: 0}, {"a": 0, EX: 0}))], ["a", "b"])
        self.assertEqual((got["items"]["a"]["price"], got["items"]["a"]["reason"]), (None, cm.NO_VOLUME))
        self.assertEqual((got["items"]["b"]["price"], got["items"]["b"]["reason"]), (None, cm.NO_MARKET))
        # control: one trade gives a price
        traded = table(RATES + [market("a", EX, 1, 4)], ["a"])
        self.assertAlmostEqual(traded["items"]["a"]["price"], 4.0, places=9)

    def test_a_quote_without_a_rate_is_left_out(self):
        markets = [market(CH, EX, 100, 1200), market("a", DI, 4, 1), market("b", EX, 10, 40), market("b", DI, 400, 1)]
        got = table(markets, ["a", "b", DI])
        self.assertIsNone(got["rates"]["divine"])
        self.assertEqual(got["items"]["a"]["reason"], cm.NO_RATE)
        self.assertAlmostEqual(got["items"]["b"]["price"], 4.0, places=9)
        self.assertEqual(got["items"][DI]["reason"], cm.NO_MARKET)
        # control: with the divine market, both are priced and b's divine trades count
        got = table(markets + [market(DI, EX, 2, 480)], ["a", "b"])
        self.assertAlmostEqual(got["items"]["a"]["price"], 60.0, places=9)
        self.assertAlmostEqual(got["items"]["b"]["price"], (40 + 240) / 410, places=9)

    def test_a_league_with_no_trades_has_no_prices(self):
        got = table([market(CH, EX, 0, 0), market("a", EX, 10, 10, league="Standard")], [EX, "a"])
        self.assertEqual(got["traded_markets"], 0)
        for item in (EX, "a"):
            self.assertEqual(got["items"][item]["reason"], cm.LEAGUE_NOT_TRADED)
        # control: one traded market in the league and the Exalted Orb is 1
        self.assertEqual(table([market("a", EX, 1, 1)], [EX])["items"][EX]["price"], 1.0)

    def test_thin_below_ten(self):
        got = table(RATES + [market("a", EX, 9, 27), market("b", EX, 10, 30)], ["a", "b"])
        self.assertEqual((got["items"]["a"]["thin"], got["items"]["b"]["thin"]), (True, False))
        self.assertEqual(cm.THIN_BELOW, 10)

    def test_ratios_and_stock_are_not_read(self):
        plain = table(RATES + [market("a", EX, 10, 50)], ["a"])
        odd = market("a", EX, 10, 50, ratios=({"a": 1, EX: 1000}, {"a": 1000, EX: 1}))
        odd["lowest_stock"], odd["highest_stock"] = {"a": 0, EX: 0}, {"a": 99999, EX: 7}
        self.assertEqual(table(RATES + [odd], ["a"]), plain)
        # control: a different volume is a different price
        self.assertNotEqual(table(RATES + [market("a", EX, 10, 60)], ["a"]), plain)

    def test_refuses_what_is_not_an_answer(self):
        with self.assertRaises(ValueError):
            cm.price_table({}, LEAGUE, QUOTES, [])
        with self.assertRaises(ValueError):
            cm.price_table({"markets": []}, LEAGUE, {"exalted": EX, "chaos": EX, "divine": DI}, [])
        bad = market("a", EX, 10, 50)
        bad["volume_traded"]["a"] = -1
        with self.assertRaises(ValueError):
            table([bad], ["a"])
        # a malformed market of another league is not read
        bad["league"] = "Standard"
        self.assertEqual(table(RATES + [bad], [EX])["items"][EX]["price"], 1.0)


class Cost(unittest.TestCase):
    def test_attempt_and_per_item(self):
        prices = {"fracturing-orb": 60.0, "orb-of-annulment": 4.0, "perfect-chaos-orb": 2.0}
        got = cm.route_cost(solved("fracture-then-reroll"), prices, 10)
        self.assertAlmostEqual(got["attempt"], 60 + 1 + 10, places=9)
        self.assertAlmostEqual(got["per_item"], (71 + 10) / 0.25, places=9)
        self.assertTrue(got["complete"] and got["base_counted"])
        self.assertFalse(got["certain"])
        empty = cm.route_cost(solved("fracture-then-reroll"), prices, None)
        self.assertAlmostEqual(empty["per_item"], 71 / 0.25, places=9)
        self.assertFalse(empty["base_counted"])
        zero = cm.route_cost(solved("fracture-then-reroll"), prices, 0)
        self.assertTrue(zero["base_counted"])

    def test_missing_price_is_named_not_zero(self):
        prices = {"orb-of-annulment": 4.0, "perfect-exalted-orb": 20.0, "omen-of-sinistral-exaltation": 30.0}
        got = cm.route_cost(solved("uncertain-removal"), prices)
        self.assertFalse(got["complete"])
        self.assertEqual([m["id"] for m in got["missing"]], ["omen-of-sinistral-annulment"])
        self.assertAlmostEqual(got["missing"][0]["uses"], 2.25, places=9)
        self.assertAlmostEqual(got["attempt"], 3.25 * 4 + 3 * 20 + 3 * 30, places=9)
        steps = cm.step_costs(chains()["uncertain-removal"], solved("uncertain-removal"), prices)
        self.assertIsNone(steps["clean"]["cost"])
        self.assertAlmostEqual(steps["slam"]["cost"], 4 * (20 + 30), places=9)
        # nothing priced: no number at all
        self.assertIsNone(cm.route_cost(solved("uncertain-removal"), {})["attempt"])

    def test_unknown_step_gives_the_partial_total(self):
        prices = {"perfect-chaos-orb": 2.0, "desecrate": 2.0, "omen-of-sinistral-necromancy": 8.0}
        got = cm.route_cost(solved("unknown-reveal"), prices, 5)
        self.assertAlmostEqual(got["attempt"], 10 * 2 + 2 + 8, places=9)
        self.assertEqual(got["unknown"]["step"], "reveal")
        self.assertIsNone(got["chance"])
        self.assertIsNone(got["per_item"])
        self.assertEqual(got["label"], "unknown")
        self.assertFalse(got["complete"])

    def test_the_reveal_spends_nothing_its_omen_does(self):
        spent, missing = cm.spend({"reveal": 2.0, "omen-of-abyssal-echoes": 2.0}, {"omen-of-abyssal-echoes": 6.0})
        self.assertEqual((spent, missing), (12.0, []))
        # control: any other id without a price is named
        _, missing = cm.spend({"desecrate": 2.0}, {"omen-of-abyssal-echoes": 6.0})
        self.assertEqual(missing, [{"id": "desecrate", "uses": 2.0}])

    def test_a_price_is_positive_and_a_base_is_from_zero(self):
        for bad in (0, -1, float("nan"), float("inf"), True, "3"):
            with self.subTest(price=bad), self.assertRaises(ValueError):
                cm.spend({"x": 1}, {"x": bad})
        for bad in (-0.5, float("nan"), True, "5"):
            with self.subTest(base=bad), self.assertRaises(ValueError):
                cm.route_cost(solved("fracture-then-reroll"), {}, bad)

    def test_compare_by_cost_only_with_every_price(self):
        routes = [(r, solved(r)) for r in ("fracture-then-reroll", "annul-down-then-reroll")]
        prices = {"fracturing-orb": 0.5, "orb-of-annulment": 4.0, "perfect-chaos-orb": 2.0}
        got = cm.compare(routes, prices, 1)
        self.assertEqual((got["basis"], got["recommended"]), ("cost", "fracture-then-reroll"))
        self.assertTrue(got["base_counted"])
        # control: drop one price and it is uses again, the price named
        fewer = dict(prices)
        del fewer["fracturing-orb"]
        got = cm.compare(routes, fewer, 1)
        self.assertEqual((got["basis"], got["recommended"], got["unpriced"]),
                         ("uses", "annul-down-then-reroll", ["fracturing-orb"]))
        # a tie recommends nothing
        tie = cm.compare([("a", solved("annul-down-then-reroll")), ("b", solved("annul-down-then-reroll"))], prices)
        self.assertEqual(tie["basis"], "cost")
        self.assertIsNone(tie["recommended"])


class Units(unittest.TestCase):
    """The spec's "The cost in three units", worked by hand here."""

    REMOVAL = {"orb-of-annulment": 4.0, "perfect-exalted-orb": 20.0, "omen-of-sinistral-exaltation": 30.0,
               "omen-of-sinistral-annulment": 15.0}

    def test_three_units_convert_the_exalted_total(self):
        prices = dict(self.REMOVAL, **{cm.CHAOS_ORB: 10.0, cm.DIVINE_ORB: 250.0})
        got = cm.three_units(solved("uncertain-removal"), prices)
        per_item = (3.25 * 4 + 3 * 20 + 3 * 30 + 2.25 * 15) / 0.75
        self.assertEqual(got["basis"], "per-item")
        self.assertAlmostEqual(got["exalted"], per_item, places=9)
        self.assertAlmostEqual(got["chaos"], per_item / 10, places=9)
        self.assertAlmostEqual(got["divine"], per_item / 250, places=9)
        self.assertFalse(got["at_least"])
        self.assertIsNone(got["base"])
        # the breakdown: uses per finished item, price, share; it sums to the headline
        rows = {r["id"]: r for r in got["breakdown"]}
        self.assertEqual(sorted(rows), sorted(self.REMOVAL))
        self.assertAlmostEqual(rows["orb-of-annulment"]["uses"], 3.25 / 0.75, places=9)
        self.assertAlmostEqual(rows["perfect-exalted-orb"]["share"], 3 / 0.75 * 20, places=9)
        self.assertAlmostEqual(sum(r["share"] for r in got["breakdown"]), per_item, places=9)

    def test_base_is_a_share_on_either_basis(self):
        prices = {"fracturing-orb": 60.0, "orb-of-annulment": 4.0, "perfect-chaos-orb": 2.0}
        got = cm.three_units(solved("fracture-then-reroll"), prices, 10)
        self.assertEqual(got["basis"], "per-item")
        self.assertAlmostEqual(got["base"], 10 / 0.25, places=9)
        self.assertAlmostEqual(got["exalted"], (71 + 10) / 0.25, places=9)
        self.assertAlmostEqual(sum(r["share"] for r in got["breakdown"]) + got["base"], got["exalted"], places=9)
        # a certain route is per attempt, the base counted once; the reveal is not listed
        prices = {"orb-of-annulment": 4.0, "perfect-chaos-orb": 2.0, "desecrate": 2.0,
                  "omen-of-dextral-necromancy": 8.0, "omen-of-abyssal-echoes": 6.0, "omen-of-light": 25.0}
        certain = cm.three_units(solved("reroll-fractured-start"), prices, 5)
        attempt = cm.route_cost(solved("reroll-fractured-start"), prices)["attempt"]
        self.assertEqual(certain["basis"], "attempt")
        self.assertAlmostEqual(certain["exalted"], attempt + 5, places=9)
        self.assertEqual(certain["base"], 5.0)
        self.assertNotIn("reveal", [r["id"] for r in certain["breakdown"]])

    def test_a_unit_without_a_rate_is_left_out(self):
        got = cm.three_units(solved("uncertain-removal"), dict(self.REMOVAL, **{cm.CHAOS_ORB: 10.0}))
        self.assertIsNone(got["divine"])
        self.assertAlmostEqual(got["chaos"], got["exalted"] / 10, places=9)
        # control: with the Divine Orb priced, it shows
        both = cm.three_units(solved("uncertain-removal"), dict(self.REMOVAL, **{cm.CHAOS_ORB: 10.0,
                                                                                 cm.DIVINE_ORB: 250.0}))
        self.assertIsNotNone(both["divine"])

    def test_a_partial_total_is_at_least_and_none_is_no_headline(self):
        prices = {"perfect-chaos-orb": 2.0, "desecrate": 2.0, "omen-of-sinistral-necromancy": 8.0}
        got = cm.three_units(solved("unknown-reveal"), prices)
        self.assertEqual(got["basis"], "attempt")
        self.assertTrue(got["at_least"])
        self.assertAlmostEqual(got["exalted"], 10 * 2 + 2 + 8, places=9)
        unpriced = cm.three_units(solved("uncertain-removal"), {"orb-of-annulment": 4.0})
        self.assertTrue(unpriced["at_least"])
        self.assertEqual([r["id"] for r in unpriced["breakdown"]], ["orb-of-annulment"])
        self.assertIsNone(cm.three_units(solved("uncertain-removal"), {}))

    def test_a_changed_unit_expectation_is_reported(self):
        cost = cm.load(cm.COST_CASES)
        bad = copy.deepcopy(cost)
        case = next(c for c in bad["cases"] if c["kind"] == "three-units")
        route = case["routes"][0]
        case["expect"]["routes"][route]["units"]["chaos"] += 0.01
        with tempfile.TemporaryDirectory() as tmp:
            c = Path(tmp) / "cost.json"
            c.write_text(json.dumps(bad), encoding="utf-8")
            self.assertEqual(len(cm.check(cost_path=c)), 1)


class Carried(unittest.TestCase):
    """The spec's "The cost as one carried amount", worked by hand here."""

    def text(self, exalted, chaos=8, divine=400):
        return cm.carried(exalted, chaos, divine)["text"]

    def test_carry_cases_match_the_model(self):
        cases = cm.load(cm.CARRY_CASES)["cases"]
        self.assertEqual({c["kind"] for c in cases}, CARRY_KINDS)
        for c in cases:
            with self.subTest(case=c["id"]):
                self.assertEqual(cm.carried(c["exalted"], c["chaos"], c["divine"]), c["expect"])
        # control: a changed text, and a changed reason, are each reported
        bad = cm.load(cm.CARRY_CASES)
        bad["cases"][0]["expect"]["text"] = "375 Exalted"
        named = next(c for c in bad["cases"] if c["expect"]["left_out"])
        named["expect"]["left_out"][0]["why"] = "something else"
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "carry.json"
            p.write_text(json.dumps(bad), encoding="utf-8")
            self.assertEqual(len(cm.check(carry_path=p)), 2)
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(cm.main(["check", "--carry", str(p)]), 1)

    def test_rounding_carries_up(self):
        # the rest rounds to a whole Chaos Orb's worth; just under a half it does not
        self.assertEqual(self.text(15.5), "2 Chaos")
        self.assertEqual(self.text(15.4), "1 Chaos, 7 Exalted")
        # Chaos and Exalted Orbs together reach a Divine Orb; under it they stay
        self.assertEqual(self.text(100.4, 7.6, 100.6), "1 Divine")
        self.assertEqual(self.text(100.4, 7.6, 101), "13 Chaos, 2 Exalted")
        # both carries at once, onto a Divine Orb already there
        self.assertEqual(self.text(799.6), "2 Divine")
        # a half goes up, never to the even number
        self.assertEqual([self.text(x) for x in (0.5, 1.5, 2.5)], ["1 Exalted", "2 Exalted", "3 Exalted"])
        # no part holds a whole next orb, and the amount is within half an Exalted Orb
        uncarried = 0
        for chaos, divine in ((8, 400), (7.6, 100.6), (1.3, 1.9), (11.8, 243.2), (None, 100.6), (2.5, 7)):
            for i in range(1, 4000):
                e = i * 0.137
                got = cm.carried(e, chaos, divine)["parts"]
                low = (got["chaos"] or 0) * (chaos or 0) + got["exalted"]
                if chaos is not None:
                    self.assertLess(got["exalted"], chaos, (e, chaos, divine))
                self.assertLess(low, divine, (e, chaos, divine))
                self.assertLessEqual(abs(got["divine"] * divine + low - e), 0.5 + 1e-6, (e, chaos, divine))
                rest = e % divine % chaos if chaos else e % divine
                uncarried += int(rest + 0.5) >= (chaos or divine)
        self.assertGreater(uncarried, 100, "the amounts tried need the carry")

    def test_below_one_exalted(self):
        for e in (0.49, 0.3, 1e-9):
            got = cm.carried(e, 8, 400)
            self.assertEqual(got["text"], "less than 1 Exalted")
            self.assertEqual(got["parts"], {"divine": 0, "chaos": 0, "exalted": 0})
        # exactly nothing is no cost line, and 1 is 1
        self.assertIsNone(cm.carried(0, 8, 400))
        self.assertEqual(self.text(1), "1 Exalted")

    def test_an_orb_not_above_the_one_below_is_left_out(self):
        no_chaos = {"id": cm.CHAOS_ORB, "why": cm.NOT_ABOVE}
        no_divine = {"id": cm.DIVINE_ORB, "why": cm.NOT_ABOVE}
        for chaos in (0.8, 1):
            got = cm.carried(527, chaos, 400)
            self.assertEqual((got["text"], got["left_out"]), ("1 Divine, 127 Exalted", [no_chaos]))
        # the orb below a Divine Orb is the Chaos Orb when it has a part ...
        for divine in (6, 8):
            got = cm.carried(50, 8, divine)
            self.assertEqual((got["text"], got["left_out"]), ("6 Chaos, 2 Exalted", [no_divine]))
        # ... and the Exalted Orb when it has none
        self.assertEqual(self.text(50, 0.8, 6), "8 Divine, 2 Exalted")
        self.assertEqual(cm.carried(50, 0.8, 0.9)["left_out"], [no_chaos, no_divine])
        # an orb with no price is another reason
        self.assertEqual(cm.carried(50, None, 400)["left_out"], [{"id": cm.CHAOS_ORB, "why": cm.NO_PRICE}])
        # control: both above the one below, nothing is left out
        self.assertEqual(cm.carried(50, 8, 400)["left_out"], [])


class Simulation(unittest.TestCase):
    def runs(self):
        seen, out = set(), []
        for c in cm.load(cm.COST_CASES)["cases"]:
            for rid in c["routes"]:
                key = (rid, json.dumps(c["prices"], sort_keys=True), c.get("base_price"))
                if key not in seen:
                    seen.add(key)
                    out.append((c["id"], rid, c["prices"], c.get("base_price")))
        return out

    def test_closed_form_matches_the_seeded_simulation(self):
        for case_id, rid, prices, base in self.runs():
            with self.subTest(case=case_id, route=rid):
                self.assertEqual(cm.simulation_problems(chains()[rid], prices, base), [])

    def test_simulation_is_deterministic(self):
        c = chains()["uncertain-removal"]
        prices = {"orb-of-annulment": 4.0, "perfect-exalted-orb": 20.0}
        self.assertEqual(cm.simulate_cost(c, prices, 5, 2000), cm.simulate_cost(c, prices, 5, 2000))
        self.assertNotEqual(cm.simulate_cost(c, prices, 5, 2000), cm.simulate_cost(c, prices, 5, 2000, seed=1))

    def test_a_wrong_price_fails_the_check(self):
        # the positive control: the instrument can say no
        c = chains()["uncertain-removal"]
        prices = {"orb-of-annulment": 4.0, "perfect-exalted-orb": 20.0, "omen-of-sinistral-exaltation": 30.0,
                  "omen-of-sinistral-annulment": 15.0}
        self.assertEqual(cm.simulation_problems(c, prices, 5), [])
        wrong = dict(prices, **{"perfect-exalted-orb": 25.0})
        problems = cm.simulation_problems(c, prices, 5, closed_prices=wrong)
        self.assertTrue(any("an attempt costs" in p for p in problems), problems)
        self.assertTrue(any("per finished item" in p for p in problems), problems)
        # and on a route with a loop that always finishes
        loop = chains()["reroll-fractured-start"]
        full = {k: 3.0 for k in sm.solve_chain(loop)["uses"]}
        self.assertEqual(cm.simulation_problems(loop, full), [])
        self.assertTrue(cm.simulation_problems(loop, full, closed_prices=dict(full, **{"perfect-chaos-orb": 3.3})))


class SideRecovery(unittest.TestCase):
    def test_side_recovery_cost_counts_the_loop(self):
        """The recovery loop's cost counts every use of the loop: the
        essence again, the side annulment and its omen, and the wrong
        reveals' Light, worked by hand in the case's 'about'."""
        case = {c["id"]: c for c in cm.load(cm.COST_CASES)["cases"]}["swap-miss-recovery-priced"]
        self.assertEqual(case["routes"], ["swap-miss-side-recovery"])
        prices = case["prices"]
        got = cm.route_cost(solved("swap-miss-side-recovery"), prices)
        by_hand = (1.5 * prices["essence-of-hysteria"] + 1.5 * prices["orb-of-annulment"]
                   + prices["omen-of-dextral-annulment"] + prices["desecrate"]
                   + prices["omen-of-dextral-necromancy"] + prices["omen-of-abyssal-echoes"]
                   + 0.5 * prices["omen-of-light"])
        self.assertAlmostEqual(got["attempt"], by_hand, places=9)
        self.assertAlmostEqual(got["attempt"], 124.5, places=9)
        self.assertAlmostEqual(got["per_item"], 124.5, places=9)
        self.assertTrue(got["complete"] and got["certain"])
        # control: counting the essence once, as a route that never follows
        # the miss would, is a different number
        self.assertNotAlmostEqual(got["attempt"], by_hand - 0.5 * prices["essence-of-hysteria"], places=3)
        self.assertEqual(cm.simulation_problems(chains()["swap-miss-side-recovery"], prices), [])

class Spec(unittest.TestCase):
    def test_spec_labels_and_names(self):
        text = SPEC.read_text(encoding="utf-8")
        for word in ("our rule", "documented", "measured", "not established", "volume_traded", "Exalted Orb",
                     "thinly traded", "per finished item", "price-cases.json", "cost-cases.json",
                     "carry-cases.json", "less than 1 Exalted", "a half up"):
            self.assertIn(word, text)
        # every kind a case file uses is named in the spec
        for kind in PRICE_KINDS | COST_KINDS | CARRY_KINDS:
            self.assertIn(f"`{kind}`", text)
        # every measured claim names the capture's hour and league once
        self.assertIn("15:00 UTC on 2026-12-17", text)
        self.assertIn(LEAGUE, text)
        self.assertIn("fewer than 10", text)
        self.assertTrue(text.rstrip().splitlines()[-1].strip(), "ends with what the model cannot show")
        self.assertIn("## What the model cannot show", text)
        self.assertGreater(text.index("## What the model cannot show"), text.index("## The case files"))

    def test_model_is_stdlib_only_and_sends_nothing(self):
        src = Path(cm.__file__).read_text(encoding="utf-8")
        tree = ast.parse(src)
        names = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                names |= {a.name.split(".")[0] for a in node.names}
            elif isinstance(node, ast.ImportFrom):
                names.add((node.module or "").split(".")[0])
        self.assertLessEqual(names, {"__future__", "argparse", "json", "math", "random", "sys", "pathlib",
                                     "tools"})
        self.assertFalse(re.search(r"\b(urllib|http|socket|requests)\b", src))


if __name__ == "__main__":
    unittest.main()
