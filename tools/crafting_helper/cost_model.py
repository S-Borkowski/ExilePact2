"""The cost model: a price from one hour of the exchange feed, and what a route costs.

Developer-only, stdlib only. Built from `docs/models/crafting-cost-spec.md`
alone (a gap the spec leaves is filled in the spec first, then here), and
held against the engine (`ch-engine`) through three shared case files under
`apps/crafting-helper/crates/ch-engine/tests/items/cost/`:

    py -3 -m tools.crafting_helper.cost_model check [--price FILE] [--cost FILE] [--carry FILE] [--chance FILE]
    py -3 -m tools.crafting_helper.cost_model show [--price FILE] [--cost FILE] [--carry FILE] [--chance FILE]

`check` prices every case of `price-cases.json`, costs every case of
`cost-cases.json` and carries every case of `carry-cases.json`, and fails,
naming each difference, when a result departs from its file. `show` prints
what the model computes, for writing a new case; a recorded expectation is
never edited to match the model (a difference is a spec or model defect).

What is here:

- `price_table`: the prices, in Exalted Orbs, of the items asked for, from
  one answer of the feed and one league (the spec's "From the answer to a
  price"): the league's markets only, the Chaos and Divine Orb's rates from
  their own markets against the Exalted Orb, an item's markets against the
  three quotes pooled by volume, no volume no price, and the thin mark;
- `spend`, `route_cost` and `step_costs`: expected uses times price (the
  spec's "What a step and a route cost"), the cost per finished item with
  the typed base price, and what a partial total leaves out and names;
- `three_units`: the headline cost per finished item (or per attempt) in
  Exalted, Chaos and Divine Orbs, an orb without a price left out, with
  its per-currency breakdown (the spec's "The cost in three units");
- `carried`: an amount in Exalted Orbs written as one amount carried between
  Divine, Chaos and Exalted Orbs (the spec's "The cost as one carried
  amount");
- `compare`: routes compared by cost per finished item when every currency
  of every route has a price, else by expected uses as the slot model's
  `recommend` does;
- `simulate_cost` and `simulation_problems`: the model's own instrument
  check, a seeded walk of the chain that spends each currency at its price
  try by try and counts finished items, held against the closed form.

The chains, their expected uses and the uses comparison come from
`slot_model.py` (`solve_chain`, `recommend`); nothing there is changed. The
model has no catalogue and no feed: a case gives its answer, its ids and
its prices. It sends nothing and reads no file but its three case files and the slot model's chains.
"""
from __future__ import annotations

import argparse
import json
import math
import random
import sys
from pathlib import Path

if __package__ in (None, ""):  # run as a file: make the package importable
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from tools.crafting_helper import slot_model as sm  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
COST_DIR = ROOT / "apps" / "crafting-helper" / "crates" / "ch-engine" / "tests" / "items" / "cost"
PRICE_CASES = COST_DIR / "price-cases.json"
COST_CASES = COST_DIR / "cost-cases.json"
CARRY_CASES = COST_DIR / "carry-cases.json"

# The three quote currencies, as a case names them. The unit is the first.
QUOTES = ("exalted", "chaos", "divine")

# Fewer than this many of an item traded in the hour: thinly traded.
THIN_BELOW = 10

# Why an item has no price (the spec's "What has no price").
LEAGUE_NOT_TRADED = "league-not-traded"
NO_MARKET = "no-market"
NO_VOLUME = "no-volume"
NO_RATE = "no-rate"

# The catalogue ids whose prices (their rates) turn a cost in Exalted Orbs
# into Chaos and Divine Orbs (the spec's "The cost in three units").
CHAOS_ORB = "chaos-orb"
DIVINE_ORB = "divine-orb"

# Why an orb has no part in a carried amount (the spec's "The cost as one
# carried amount"): no price, or worth no more than the orb below it.
NO_PRICE = "no-price"
NOT_ABOVE = "not-above"

# Uses that name no crafting item and so spend nothing: the catalogue's
# placeholder for the reveal at the Well of Souls.
NOT_ITEMS = ("reveal",)

TOLERANCE = sm.CHAIN_TOLERANCE


# --- a price ---------------------------------------------------------------


def _volume(market):
    """A market's pair and the units of each side traded: (a, b, units of a,
    units of b). ValueError when the market is not shaped as documented."""
    pair = market.get("market_pair")
    volumes = market.get("volume_traded")
    if not isinstance(pair, list) or len(pair) != 2 or pair[0] == pair[1] or not isinstance(volumes, dict):
        raise ValueError(f"market {market.get('market_id')!r}: not a pair with volumes")
    out = []
    for item_id in pair:
        n = volumes.get(item_id, 0)
        if isinstance(n, bool) or not isinstance(n, int) or n < 0:
            raise ValueError(f"market {market.get('market_id')!r}: volume {n!r}")
        out.append(n)
    return pair[0], pair[1], out[0], out[1]


def _no_price(reason):
    return {"price": None, "traded": 0, "thin": False, "reason": reason}


def _priced(price, traded):
    return {"price": price, "traded": traded, "thin": traded < THIN_BELOW, "reason": None}


def price_table(answer, league, quotes, items):
    """The prices of `items` (feed ids) in Exalted Orbs, from one answer of
    the feed and the markets of `league` alone (spec § "From the answer to a
    price"). `quotes` gives the feed ids of the three quote currencies.

    Returns the number of the league's markets, how many of them traded, the
    Chaos and Divine Orb's rates (None without one), and per item its price
    (None with the reason), the units of it the price is built from, and
    whether it is thinly traded. A market counts as traded only when both
    of its sides have volume."""
    if not isinstance(answer, dict) or not isinstance(answer.get("markets"), list):
        raise ValueError("the answer has no list of markets")
    if sorted(quotes) != sorted(QUOTES) or len(set(quotes.values())) != len(QUOTES):
        raise ValueError(f"quotes must name {', '.join(QUOTES)}, each its own id")
    unit = quotes["exalted"]
    mine = [_volume(m) for m in answer["markets"] if m.get("league") == league]
    traded = [m for m in mine if m[2] > 0 and m[3] > 0]

    def against(item_id, other, rows):
        """(units of the item, units of the other) over the rows that pair them."""
        mine_, theirs = 0, 0
        for a, b, va, vb in rows:
            if (a, b) == (item_id, other):
                mine_, theirs = mine_ + va, theirs + vb
            elif (b, a) == (item_id, other):
                mine_, theirs = mine_ + vb, theirs + va
        return mine_, theirs

    def listed(item_id, other, rows):
        return any({a, b} == {item_id, other} for a, b, _, _ in rows)

    rates, quote_units = {unit: 1.0}, {}
    for name in QUOTES[1:]:
        units, exalted = against(quotes[name], unit, traded)
        quote_units[quotes[name]] = units
        rates[quotes[name]] = exalted / units if units else None

    out = {}
    for item_id in items:
        if not traded:
            out[item_id] = _no_price(LEAGUE_NOT_TRADED)
        elif item_id == unit:
            out[item_id] = {"price": 1.0, "traded": None, "thin": False, "reason": None}
        elif item_id in rates:
            if rates[item_id] is not None:
                out[item_id] = _priced(rates[item_id], quote_units[item_id])
            else:
                out[item_id] = _no_price(NO_VOLUME if listed(item_id, unit, mine) else NO_MARKET)
        else:
            value, units, seen, had_volume = 0.0, 0, False, False
            for quote_id, rate in rates.items():
                seen = seen or listed(item_id, quote_id, mine)
                n, paid = against(item_id, quote_id, traded)
                had_volume = had_volume or n > 0
                if rate is not None:
                    value, units = value + paid * rate, units + n
            if units:
                out[item_id] = _priced(value / units, units)
            else:
                out[item_id] = _no_price(NO_RATE if had_volume else NO_VOLUME if seen else NO_MARKET)
    return {"markets": len(mine), "traded_markets": len(traded),
            "rates": {name: rates[quotes[name]] for name in QUOTES[1:]}, "items": out}


# --- a cost ----------------------------------------------------------------


def _price_of(prices, item_id):
    """A currency's price, or None when it has none. A price that is not a
    positive number is an error: no volume is no price, never zero."""
    p = (prices or {}).get(item_id)
    if p is None:
        return None
    if isinstance(p, bool) or not isinstance(p, (int, float)) or not math.isfinite(p) or p <= 0:
        raise ValueError(f"the price of {item_id!r} is {p!r}")
    return float(p)


def _base(base_price):
    """The typed base price: None when empty, else a number from 0 up."""
    if base_price is None:
        return None
    if (isinstance(base_price, bool) or not isinstance(base_price, (int, float))
            or not math.isfinite(base_price) or base_price < 0):
        raise ValueError(f"the base price is {base_price!r}")
    return float(base_price)


def spend(uses, prices):
    """Expected uses times price, summed over the currencies that have one,
    and the ones that have none, each with its expected uses, by id. The
    cost is None when something is spent and none of it has a price. A use
    that names no crafting item (`NOT_ITEMS`) spends nothing."""
    cost, priced, missing = 0.0, 0, []
    for item_id in sorted(uses):
        if item_id in NOT_ITEMS:
            continue
        p = _price_of(prices, item_id)
        if p is None:
            missing.append({"id": item_id, "uses": uses[item_id]})
        else:
            cost, priced = cost + uses[item_id] * p, priced + 1
    return (None if missing and not priced else cost), missing


def route_cost(solved, prices, base_price=None):
    """What one attempt of a solved route (`slot_model.solve_chain`) costs
    and what a finished item costs (spec § "What a step and a route cost"
    and "The cost per finished item").

    `attempt` is the spend of one attempt over the currencies with a price;
    of a route with an unknown step, the spend up to the first time the
    route reaches it. `complete` says nothing was left out. `per_item` is
    the attempt's cost plus the typed base price, over the chance: None
    while the chance is unknown or 0, or the attempt has no number.
    `certain` says the route always finishes, where the app shows no
    per-item line; `base_counted` whether a base price was typed."""
    base = _base(base_price)
    totals = solved["uses"] if solved["uses"] is not None else solved["partial"]
    attempt, missing = spend(totals, prices) if totals is not None else (None, [])
    chance = solved["chance"]
    per_item = None
    if attempt is not None and chance is not None and chance > TOLERANCE:
        per_item = (attempt + (base or 0.0)) / chance
    return {"attempt": attempt, "complete": solved["unknown"] is None and not missing and attempt is not None,
            "missing": missing, "unknown": solved["unknown"], "label": solved["label"],
            "chance": chance, "certain": chance is not None and chance >= 1 - TOLERANCE,
            "per_item": per_item, "base_counted": base is not None and per_item is not None}


def three_units(solved, prices, base_price=None):
    """The route's headline cost in three units (spec § "The cost in three
    units"), or None when the attempt has no number.

    `basis` is `per-item` when the chance is known, above 0 and below
    certain, else `attempt`. `exalted` is the cost per finished item, or the
    attempt's cost plus the typed base price once; `chaos` and `divine` are
    that over the Chaos and Divine Orb's prices (`CHAOS_ORB`, `DIVINE_ORB`),
    None for an orb without one. `at_least` says the total is not complete.
    `breakdown` lists, by id, each priced currency with expected uses: its
    uses on the basis, its price and its share; `base` is the base price's
    share when one is typed. The shares and `base` sum to `exalted`."""
    cost = route_cost(solved, prices, base_price)
    if cost["attempt"] is None:
        return None
    base = _base(base_price)
    per_item = cost["per_item"] is not None and not cost["certain"]
    over = cost["chance"] if per_item else 1.0
    exalted = cost["per_item"] if per_item else cost["attempt"] + (base or 0.0)
    totals = solved["uses"] if solved["uses"] is not None else solved["partial"]
    breakdown = []
    for item_id in sorted(totals):
        p = _price_of(prices, item_id)
        if item_id in NOT_ITEMS or p is None or totals[item_id] <= 0:
            continue
        uses = totals[item_id] / over
        breakdown.append({"id": item_id, "uses": uses, "price": p, "share": uses * p})

    def unit(item_id):
        p = _price_of(prices, item_id)
        return None if p is None else exalted / p

    return {"basis": "per-item" if per_item else "attempt", "exalted": exalted,
            "chaos": unit(CHAOS_ORB), "divine": unit(DIVINE_ORB), "at_least": not cost["complete"],
            "breakdown": breakdown, "base": None if base is None else base / over}


def carried(exalted, chaos, divine):
    """An amount in Exalted Orbs written as one amount carried between the
    three orbs (the spec's "The cost as one carried amount"), at the Chaos
    and the Divine Orb's prices, None for one without: each orb's part (None
    for an orb left out), the text, and the orbs left out with why. None for
    an amount that is not above 0, which is no cost line."""
    if not (exalted > 0 and math.isfinite(exalted)):
        return None
    left_out = []

    def rung(orb, price, below):
        """The orb's price when it has a part, else None and it is named."""
        if price is not None and price > below:
            return price
        left_out.append({"id": orb, "why": NO_PRICE if price is None else NOT_ABOVE})
        return None

    c = rung(CHAOS_ORB, chaos, 1)
    d = rung(DIVINE_ORB, divine, 1 if c is None else c)

    def fill(amount, price):
        """The whole orbs in the amount, and what is left."""
        whole = math.floor(amount / price + TOLERANCE)
        return whole, max(amount - whole * price, 0.0)

    divines, rest = (None, exalted) if d is None else fill(exalted, d)
    chaoses, rest = (None, rest) if c is None else fill(rest, c)
    exalts = math.floor(rest + 0.5 + TOLERANCE)
    if c is not None and exalts + TOLERANCE >= c:
        chaoses, exalts = chaoses + 1, 0
    if d is not None and (0 if c is None else chaoses * c) + exalts + TOLERANCE >= d:
        divines, chaoses, exalts = divines + 1, None if c is None else 0, 0
    shown = [f"{n:,} {orb}" for n, orb in ((divines, "Divine"), (chaoses, "Chaos"), (exalts, "Exalted")) if n]
    return {"parts": {"divine": divines, "chaos": chaoses, "exalted": exalts},
            "text": ", ".join(shown) or "less than 1 Exalted", "left_out": left_out}


def step_costs(chain, solved, prices):
    """Per state whose odds are known, what its step costs on an attempt
    that reaches it: its average tries times what one use spends. A step
    that spends a currency with no price has no number: it names the
    currencies instead, each with its expected uses."""
    out = {}
    for st in chain["states"]:
        tries = solved["tries"].get(st["id"])
        if tries is None:
            continue
        cost, missing = spend({k: tries * n for k, n in st.get("uses", {}).items()}, prices)
        out[st["id"]] = {"cost": None if missing else cost, "missing": missing}
    return out


def compare(routes, prices, base_price=None):
    """Between routes given as [(id, solve_chain result)]: by cost per
    finished item when every currency of every route has a price and every
    route's chance is known, the lower recommended, the base price counted
    in both when one is typed (`base_counted`); otherwise by expected
    currency uses, exactly as `slot_model.recommend` (spec § "Comparing
    routes"). `prices` None is the switch off. A route that never finishes
    is never recommended, and a tie recommends nothing. `unpriced` names the
    currencies whose missing price kept the comparison on uses."""
    costs = {rid: route_cost(r, prices, base_price) for rid, r in routes}
    base_counted = _base(base_price) is not None
    if prices is not None and all(c["complete"] for c in costs.values()):
        per = {rid: c["per_item"] for rid, c in costs.items()}
        known = sorted((v, rid) for rid, v in per.items() if v is not None)
        best = None
        if len(known) == 1:
            best = known[0][1]
        elif len(known) > 1 and known[1][0] - known[0][0] > TOLERANCE * max(1.0, known[1][0]):
            best = known[0][1]
        return {"basis": "cost", "recommended": best, "per_item": per, "base_counted": base_counted,
                "per_craft": None, "missing": [], "unpriced": []}
    by_uses = sm.recommend(routes)
    unpriced = sorted({m["id"] for c in costs.values() for m in c["missing"]}) if prices is not None else []
    return {"basis": "uses", "recommended": by_uses["recommended"], "per_item": None, "base_counted": False,
            "per_craft": by_uses["per_craft"], "missing": by_uses["missing"], "unpriced": unpriced}


# --- the instrument check: a seeded simulation -----------------------------


def simulate_cost(chain, prices, base_price=None, tries=sm.SIM_TRIES, seed=sm.SIM_SEED):
    """The chain walked `tries` times with a fixed seed, try by try: each
    use spends its currencies at their prices (one without a price spends
    nothing, as in the closed form), an attempt ends at done, failed or an
    unknown step, and finished items are counted. Gives the mean spend of an
    attempt and the spend, bases included, per finished item, each with its
    standard error. Deterministic for a given seed."""
    sm.solve_chain(chain)  # refuses a chain that is not one
    base = _base(base_price) or 0.0
    states = {st["id"]: st for st in chain["states"]}
    per_use = {}
    for sid, st in states.items():
        cost, _ = spend(st.get("uses", {}), prices)
        per_use[sid] = cost or 0.0
    rng = random.Random(seed)
    spent, done = [], []
    for _ in range(tries):
        sid, run = chain["start"], 0.0
        for _ in range(sm.SIM_STEP_LIMIT):
            if sid in sm.TERMINALS or "unknown" in states[sid]:
                break
            run += per_use[sid]
            r, acc, nxt = rng.random(), 0.0, None
            for o in states[sid]["outcomes"]:
                if o["chance"] <= 0:
                    continue
                acc += o["chance"]
                nxt = o["to"]
                if r < acc:
                    break
            sid = nxt
        else:
            raise ValueError(f"chain {chain['id']!r}: an attempt ran past {sm.SIM_STEP_LIMIT} steps")
        spent.append(run)
        done.append(1.0 if sid == "done" else 0.0)

    def mean_se(xs):
        m = sum(xs) / tries
        return m, math.sqrt(sum((x - m) ** 2 for x in xs) / (tries - 1) / tries)

    attempt, attempt_se = mean_se(spent)
    finished = sum(done)
    per_item = per_item_se = None
    if finished:
        # The ratio of two sums; its error from the residuals of each attempt.
        per_item = (sum(spent) + base * tries) / finished
        _, resid_se = mean_se([x + base - per_item * d for x, d in zip(spent, done)])
        per_item_se = resid_se / (finished / tries)
    return {"attempt": attempt, "attempt_se": attempt_se, "finished": int(finished),
            "chance": finished / tries, "per_item": per_item, "per_item_se": per_item_se}


def simulation_problems(chain, prices, base_price=None, closed_prices=None,
                        tries=sm.SIM_TRIES, seed=sm.SIM_SEED):
    """Where the closed form lies more than `slot_model.SIM_ERRORS` standard
    errors from the seeded simulation. The simulation always spends at
    `prices`; `closed_prices`, when given, are what the closed form is
    worked with instead, which is how a test proves the check can fail."""
    exact = route_cost(sm.solve_chain(chain), prices if closed_prices is None else closed_prices, base_price)
    sim = simulate_cost(chain, prices, base_price, tries, seed)
    problems = []

    def far(want, got, se):
        return abs(want - got) > sm.SIM_ERRORS * se + TOLERANCE

    if far(exact["attempt"] or 0.0, sim["attempt"], sim["attempt_se"]):
        problems.append(f"{chain['id']}: an attempt costs {exact['attempt']} exact, {sim['attempt']} simulated")
    if exact["chance"] is not None:
        se = math.sqrt(sim["chance"] * (1 - sim["chance"]) / tries)
        if far(exact["chance"], sim["chance"], se):
            problems.append(f"{chain['id']}: chance {exact['chance']} exact, {sim['chance']} simulated")
    if (exact["per_item"] is None) != (sim["per_item"] is None):
        if exact["unknown"] is None and exact["attempt"] is not None:
            problems.append(f"{chain['id']}: per finished item {exact['per_item']} exact, "
                            f"{sim['per_item']} simulated")
    elif exact["per_item"] is not None and far(exact["per_item"], sim["per_item"], sim["per_item_se"]):
        problems.append(f"{chain['id']}: per finished item {exact['per_item']} exact, "
                        f"{sim['per_item']} simulated")
    return problems


# --- the case files --------------------------------------------------------


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def price_computed(data, case):
    return price_table({"markets": case["markets"]}, case["league"], data["quotes"], case["items"])


def cost_computed(case, chains):
    """What a cost case records: each of its routes' cost and steps, its
    headline in three units for a case with `units`, and, for a case that
    compares, the comparison."""
    solved = [(rid, sm.solve_chain(chains[rid])) for rid in case["routes"]]
    prices, base = case["prices"], case.get("base_price")
    out = {"routes": {}}
    for rid, r in solved:
        out["routes"][rid] = dict(route_cost(r, prices, base), steps=step_costs(chains[rid], r, prices))
        if case.get("units"):
            out["routes"][rid]["units"] = three_units(r, prices, base)
    if case.get("compare"):
        out["comparison"] = compare(solved, prices, base)
    return out


def carry_computed(case):
    return carried(case["exalted"], case["chaos"], case["divine"])


def _chains(chance_path=None):
    return {c["id"]: c for c in sm.load_route_chance(chance_path)["chains"]}


def check(price_path=None, cost_path=None, chance_path=None, carry_path=None):
    """Each recorded case that departs from the model."""
    problems = []
    prices = load(price_path or PRICE_CASES)
    for case in prices["cases"]:
        got = price_computed(prices, case)
        if not sm._close(case["expect"], got):
            problems.append(f"{case['id']} / price: recorded {json.dumps(case['expect'])}, "
                            f"model {json.dumps(got)}")
    chains = _chains(chance_path)
    for case in load(cost_path or COST_CASES)["cases"]:
        got = cost_computed(case, chains)
        if not sm._close(case["expect"], got):
            problems.append(f"{case['id']} / cost: recorded {json.dumps(case['expect'])}, "
                            f"model {json.dumps(got)}")
    for case in load(carry_path or CARRY_CASES)["cases"]:
        got = carry_computed(case)
        if case["expect"] != got:
            problems.append(f"{case['id']} / carry: recorded {json.dumps(case['expect'])}, "
                            f"model {json.dumps(got)}")
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(prog="py -3 -m tools.crafting_helper.cost_model",
                                 description=__doc__.split("\n")[0])
    ap.add_argument("command", choices=["check", "show"])
    ap.add_argument("--price", default=str(PRICE_CASES))
    ap.add_argument("--cost", default=str(COST_CASES))
    ap.add_argument("--carry", default=str(CARRY_CASES))
    ap.add_argument("--chance", default=str(sm.ROUTE_CHANCE))
    args = ap.parse_args(argv)
    if args.command == "show":
        prices = load(args.price)
        print(json.dumps({c["id"]: price_computed(prices, c) for c in prices["cases"]}, indent=2))
        chains = _chains(args.chance)
        print(json.dumps({c["id"]: cost_computed(c, chains) for c in load(args.cost)["cases"]}, indent=2))
        print(json.dumps({c["id"]: carry_computed(c) for c in load(args.carry)["cases"]}, indent=2))
        return 0
    problems = check(args.price, args.cost, args.chance, args.carry)
    for p in problems:
        print(p)
    print("ok" if not problems else f"{len(problems)} difference(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
