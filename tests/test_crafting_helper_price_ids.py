"""tools/crafting_helper/price_ids.py: the catalogue's base item ids, with no network.

Every case runs on small pages written here in the site's shape (invented
items and ids; never a saved page), an injected fetcher that records each
request, and an injected clock, so nothing sends a request or sleeps. The
list pages sit in a temporary folder laid out as `poe2db.py`'s page cache,
the item pages in a second one, the catalogue in a third file.

The baseline is the site as a polite client must treat it (`Fetch`): robots
first, requests spaced by the delay, each page asked once, nothing to another
host, nothing written inside a git checkout or into the list pages' cache.
The targets are the rows `extract` makes (`Extract`) and the rules `check`
holds the file to (`Check`); each keeps a negative control beside it: a
second run that asks nothing next to one that asks for the one page missing,
a page whose own row is found next to one without the row, a clean table
next to each way of breaking it. `Shipped` runs the same check on
`apps/crafting-helper/data/price-ids.json`.
"""
import contextlib
import copy
import datetime
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db, price_ids  # noqa: E402

TODAY = datetime.date(2026, 12, 18)
LISTS = (poe2db.ListPage("Stackable_Currency", "StackableCurrencyItem"), poe2db.ListPage("Omen", "OmenItem"))
ROBOTS = b"User-agent: *\nDisallow: /private/\n"
P = "Metadata/Items/"


def url(slug):
    return "https://poe2db.tw/us/" + slug


class FakeClock:
    """A monotonic clock that only moves when slept on or told to."""

    def __init__(self):
        self.t = 1000.0
        self.sleeps = []

    def monotonic(self):
        return self.t

    def sleep(self, seconds):
        self.sleeps.append(seconds)
        self.t += seconds

    def today(self):
        return TODAY


class FakeSite:
    """Serves `routes` (URL to a page's text, or to an int for an HTTP error) and records each request."""

    def __init__(self, clock, routes, robots=ROBOTS):
        self.clock = clock
        self.calls = []
        self.routes = dict(routes)
        self.routes[poe2db.ROBOTS_URL] = robots

    def __call__(self, address, user_agent):
        self.calls.append(address)
        self.user_agent = user_agent
        self.clock.t += 0.4
        answer = self.routes.get(address, 404)
        if isinstance(answer, int):
            return answer, b""
        return 200, answer if isinstance(answer, bytes) else answer.encode("utf-8")


def card(name, value):
    return '<div class="col"><div class="card name-value p-1"><div class="name">%s</div>' \
           '<div class="value">%s</div></div></div>' % (name, value)


def item_page(*panes):
    """An item page: each pane is (item id or None, whether the page opens on it); no pane, no tabs."""
    out = ["<!DOCTYPE html><html><body>"]
    for n, (value, active) in enumerate(panes):
        out.append('<div id="Pane%d" class="tab-pane fade%s"><div class="itemName">Invented</div>'
                   % (n, " show active" if active else ""))
        out.append(card("DropLevel", "1") + (card("Type", value) if value else "") + card("Tags", "invented"))
        out.append("</div>")
    return "".join(out + ["</body></html>"])


def plain_page(value):
    """An item page without tabs, as the site writes an item that has one form only."""
    return "<!DOCTYPE html><html><body>%s%s</body></html>" % (card("Flags", "x"), card("Type", value))


def list_page(tabs):
    """A list page in the site's shape: `tabs` maps a tab id to [(invented name, href), ...]."""
    out = ["<!DOCTYPE html><html><body><div class='tab-content'>"]
    for tab_id, items in tabs.items():
        out.append('<div id="%s" class="tab-pane fade"><div class="card"><h5 class="card-header">%s /%d </h5>'
                   % (tab_id, tab_id, len(items)))
        for name, href in items:
            link = '<a class="item_currency StackableCurrency" href="%s">' % href
            out.append('<div class="col"><div class="flex-shrink-0">%s<img src="x.webp" /></a></div>'
                       '<div class="flex-grow-1 ms-2">%s%s</a><div class="explicitMod">Invented effect on '
                       '<a class="KeywordPopups" href="Elsewhere">Glimmer</a></div></div></div>' % (link, link, name))
        out.append("</div></div>")
    return "\n".join(out + ["</div></body></html>"])


CURRENCY = [("Orb of Moths", "Orb_of_Moths"), ("Lantern Orb", "Lantern_Orb"), ("Dim Orb", "Dim_Orb")]
OMENS = [("Omen of Moths", "Omen_of_Moths")]
ENTRIES = [("orb-of-moths", "Orb of Moths"), ("lantern-orb", "Lantern Orb"), ("dim-orb", "Dim Orb"),
           ("omen-of-moths", "Omen of Moths")]
PAGES = {
    url("Orb_of_Moths"): item_page((P + "Currency/CurrencyMoths", True)),
    # The page opens on its second tab: its own row is that tab's, not the first one in the page.
    url("Lantern_Orb"): item_page((P + "QuestItems/LanternQuest", False), (P + "Currency/CurrencyLantern", True),
                                  (P + "Currency/CurrencyLanternLow", False)),
    url("Dim_Orb"): plain_page(P + "Currency/CurrencyDim"),
    url("Omen_of_Moths"): plain_page(P + "Currency/OmenMoths"),
}


class PriceIdsTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.tmp = Path(self._tmp.name)
        self.cache = self.tmp / "price-ids-cache"
        self.lists_cache = self.tmp / "poe2db-cache"
        self.catalogue = self.tmp / "catalogue.json"
        self.out_file = self.tmp / "data" / "price-ids.json"
        self.clock = FakeClock()
        self.write_lists({"Stackable_Currency": {"StackableCurrencyItem": CURRENCY}, "Omen": {"OmenItem": OMENS}})
        self.write_catalogue(ENTRIES)

    def write_lists(self, pages):
        self.lists_cache.mkdir(exist_ok=True)
        index = {"schema": 1, "pages": {}}
        for slug, tabs in pages.items():
            (self.lists_cache / (slug + ".html")).write_text(list_page(tabs), encoding="utf-8")
            index["pages"][slug] = {"slug": slug, "url": url(slug), "fetched": "2026-12-17", "status": 200,
                                    "file": slug + ".html"}
        (self.lists_cache / "index.json").write_text(json.dumps(index), encoding="utf-8")

    def write_catalogue(self, entries):
        half = len(entries) // 2
        groups = [{"kind": "currency", "label": "Currency",
                   "entries": [{"id": i, "name": n} for i, n in entries[:half]]},
                  {"kind": "omen", "label": "Omens", "entries": [{"id": i, "name": n} for i, n in entries[half:]]}]
        self.catalogue.write_text(json.dumps(groups), encoding="utf-8")

    def run_tool(self, *argv, site=None):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = price_ids.main(list(argv), fetcher=site, clock=self.clock, lists=LISTS)
        return code, out.getvalue(), err.getvalue()

    def common(self):
        return ["--cache", str(self.cache), "--lists-cache", str(self.lists_cache),
                "--catalogue", str(self.catalogue)]

    def fetch(self, site, *more):
        return self.run_tool("fetch", *self.common(), *more, site=site)

    def extract(self, *more):
        return self.run_tool("extract", *self.common(), "--out", str(self.out_file), *more)

    def fetched(self, pages=PAGES):
        site = FakeSite(self.clock, pages)
        code, _, err = self.fetch(site)
        self.assertEqual(code, 0, err)
        return site

    def rows(self):
        return {row["id"]: row for row in json.loads(self.out_file.read_bytes())["rows"]}


class Fetch(PriceIdsTestCase):
    def test_robots_first_then_each_page_once_spaced_by_the_delay(self):
        site = self.fetched()
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL] + [url(slug) for _, slug in CURRENCY + OMENS])
        self.assertEqual(site.user_agent, poe2db.USER_AGENT)
        # One sleep before each page, the whole delay: the gap counts from the end of the previous answer.
        self.assertEqual(len(self.clock.sleeps), 4)
        for slept in self.clock.sleeps:
            self.assertAlmostEqual(slept, 3.0)
        index = json.loads((self.cache / "index.json").read_bytes())
        self.assertEqual(index["pages"]["Dim_Orb"], {"slug": "Dim_Orb", "url": url("Dim_Orb"),
                                                     "fetched": "2026-12-18", "status": 200, "file": "Dim_Orb.html"})

    def test_a_second_run_asks_nothing(self):
        self.fetched()
        again = FakeSite(self.clock, PAGES)
        code, out, err = self.fetch(again)
        self.assertEqual(code, 0, err)
        self.assertEqual(again.calls, [])
        self.assertIn("nothing asked", out)

    def test_a_second_run_asks_only_for_what_is_missing(self):
        self.fetched()
        (self.cache / "Lantern_Orb.html").unlink()
        again = FakeSite(self.clock, PAGES)
        code, _, err = self.fetch(again)
        self.assertEqual(code, 0, err)
        self.assertEqual(again.calls, [poe2db.ROBOTS_URL, url("Lantern_Orb")])

    def test_a_page_that_is_not_there_is_recorded_and_not_asked_again(self):
        pages = dict(PAGES)
        pages[url("Dim_Orb")] = 404
        self.fetched(pages)
        again = FakeSite(self.clock, pages)
        code, _, err = self.fetch(again)
        self.assertEqual(code, 0, err)
        self.assertEqual(again.calls, [])
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        row = self.rows()["dim-orb"]
        self.assertIsNone(row["base_item"])
        self.assertIn("404", row["why"])

    def test_any_other_answer_stops_the_run_and_is_asked_again(self):
        pages = dict(PAGES)
        pages[url("Lantern_Orb")] = 503
        site = FakeSite(self.clock, pages)
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("HTTP 503", err)
        # Stopped there: the pages after it were not asked for.
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL, url("Orb_of_Moths"), url("Lantern_Orb")])
        again = FakeSite(self.clock, PAGES)
        code, _, err = self.fetch(again)
        self.assertEqual(code, 0, err)
        self.assertEqual(again.calls, [poe2db.ROBOTS_URL, url("Lantern_Orb"), url("Dim_Orb"), url("Omen_of_Moths")])

    def test_what_robots_disallows_is_never_asked_for(self):
        site = FakeSite(self.clock, PAGES, robots=b"User-agent: *\nDisallow: /us/Dim_Orb\n")
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("robots.txt disallows Dim_Orb", err)
        self.assertEqual(site.calls, [poe2db.ROBOTS_URL])
        self.assertFalse(self.cache.exists())

    def test_a_request_to_another_host_is_refused(self):
        session = price_ids.Session(FakeSite(self.clock, {}), self.clock, 3.0)
        with self.assertRaises(poe2db.ToolError) as caught:
            session.get("https://example.com/us/Orb_of_Moths")
        self.assertIn("only asks poe2db.tw", str(caught.exception))
        self.assertEqual(session.fetcher.calls, [])
        # Control: the same session does ask its own host.
        self.assertEqual(session.get(poe2db.ROBOTS_URL)[0], 200)

    def test_a_link_to_another_host_is_no_page_and_is_never_asked(self):
        for href in ("https://example.com/us/Dim_Orb", "//example.com/Dim_Orb", "/us/Dim_Orb", "../Dim_Orb",
                     "Dim_Orb?x=1", ""):
            with self.subTest(href=href):
                self.write_lists({"Stackable_Currency": {"StackableCurrencyItem": CURRENCY[:2] + [("Dim Orb", href)]},
                                  "Omen": {"OmenItem": OMENS}})
                site = FakeSite(self.clock, PAGES)
                code, _, err = self.fetch(site)
                self.assertEqual(code, 0, err)
                self.assertTrue(all(call.startswith("https://poe2db.tw/") for call in site.calls), site.calls)
                self.assertNotIn(url("Dim_Orb"), site.calls)
                code, _, err = self.extract()
                self.assertEqual(code, 0, err)
                row = self.rows()["dim-orb"]
                self.assertEqual((row["base_item"], row["source"], row["read"]), (None, None, None))
                self.assertIn("not one page of the site", row["why"])

    def test_the_cache_is_refused_inside_a_git_checkout(self):
        site = FakeSite(self.clock, PAGES)
        code, _, err = self.run_tool("fetch", "--cache", str(ROOT / "price-ids-cache"), "--lists-cache",
                                     str(self.lists_cache), "--catalogue", str(self.catalogue), site=site)
        self.assertEqual(code, 1)
        self.assertIn("inside the git checkout", err)
        self.assertEqual(site.calls, [])
        self.assertFalse((ROOT / "price-ids-cache").exists())

    def test_a_delay_under_the_minimum_is_refused(self):
        site = FakeSite(self.clock, PAGES)
        code, _, err = self.fetch(site, "--delay", "1.5")
        self.assertEqual(code, 2)
        self.assertIn("minimum", err)
        self.assertEqual(site.calls, [])
        # Control: the minimum itself is accepted.
        code, _, err = self.fetch(site, "--delay", "2")
        self.assertEqual(code, 0, err)

    def test_the_list_pages_cache_is_only_read(self):
        def snapshot():
            return {p.name: p.read_bytes() for p in self.lists_cache.iterdir()}
        before = snapshot()
        self.fetched()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        self.assertEqual(snapshot(), before)

    def test_a_missing_list_page_stops_the_run_before_any_request(self):
        (self.lists_cache / "Omen.html").unlink()
        site = FakeSite(self.clock, PAGES)
        code, _, err = self.fetch(site)
        self.assertEqual(code, 1)
        self.assertIn("no cached list page Omen", err)
        self.assertEqual(site.calls, [])


class Extract(PriceIdsTestCase):
    def test_the_row_is_found_and_the_file_is_the_catalogue_in_order(self):
        self.fetched()
        code, out, err = self.extract()
        self.assertEqual(code, 0, err)
        raw = self.out_file.read_bytes()
        data = json.loads(raw)
        self.assertEqual(list(data), ["schema", "source_note", "rows"])
        self.assertEqual(data["schema"], 1)
        self.assertIn("poe2db", data["source_note"])
        self.assertEqual(data["rows"], [
            {"id": "orb-of-moths", "base_item": P + "Currency/CurrencyMoths", "source": url("Orb_of_Moths"),
             "read": "2026-12-18", "seen": None},
            {"id": "lantern-orb", "base_item": P + "Currency/CurrencyLantern", "source": url("Lantern_Orb"),
             "read": "2026-12-18", "seen": None},
            {"id": "dim-orb", "base_item": P + "Currency/CurrencyDim", "source": url("Dim_Orb"),
             "read": "2026-12-18", "seen": None},
            {"id": "omen-of-moths", "base_item": P + "Currency/OmenMoths", "source": url("Omen_of_Moths"),
             "read": "2026-12-18", "seen": None}])
        self.assertNotIn(b"\r", raw)
        self.assertTrue(raw.endswith(b"}\n"))
        self.assertIn("Currency: 2 of 2 with an id", out)
        self.assertEqual(price_ids.check_file(self.out_file, self.catalogue, min_ids=4, required=("dim-orb",)), [])

    def test_a_page_that_names_other_items_ids_gives_its_own(self):
        own, why = price_ids.own_type(PAGES[url("Lantern_Orb")])
        self.assertEqual((own, why), (P + "Currency/CurrencyLantern", None))
        # Control: the other two ids are on the page, in document order before and after it.
        self.assertIn("QuestItems/LanternQuest", PAGES[url("Lantern_Orb")])
        self.assertIn("CurrencyLanternLow", PAGES[url("Lantern_Orb")])

    def test_a_page_with_several_items_that_opens_on_none_gives_no_id(self):
        page = item_page((P + "Currency/A", False), (P + "Currency/B", False))
        self.assertEqual(price_ids.own_type(page), (None, price_ids.WHY_NO_OWN))
        both = item_page((P + "Currency/A", True), (P + "Currency/B", True))
        self.assertEqual(price_ids.own_type(both), (None, price_ids.WHY_NO_OWN))

    def test_a_page_without_the_row_gives_no_id_and_the_reason(self):
        pages = dict(PAGES)
        pages[url("Dim_Orb")] = item_page((None, True))
        self.fetched(pages)
        code, out, err = self.extract()
        self.assertEqual(code, 0, err)
        rows = self.rows()
        self.assertEqual(rows["dim-orb"], {"id": "dim-orb", "base_item": None, "source": url("Dim_Orb"),
                                           "read": "2026-12-18", "seen": None, "why": price_ids.WHY_NO_ROW})
        self.assertIn("no id for dim-orb", out)
        # Control: the page beside it still gives its id.
        self.assertEqual(rows["orb-of-moths"]["base_item"], P + "Currency/CurrencyMoths")

    def test_only_a_value_that_starts_metadata_items_counts(self):
        for value in ("Currency", "Metadata/Monsters/Moth", "Metadata/Items/", "metadata/items/Currency/X"):
            with self.subTest(value=value):
                own, why = price_ids.own_type(plain_page(value))
                self.assertIsNone(own)
                self.assertIn("not an item id", why)
        self.assertEqual(price_ids.own_type(plain_page(P + "Currency/X")), (P + "Currency/X", None))
        # A row that only looks like it (another name, or the id in running text) is not the row.
        other = "<html><body>%s<p>%sCurrency/Y</p></body></html>" % (card("BaseType", P + "Currency/X"), P)
        self.assertEqual(price_ids.own_type(other), (None, price_ids.WHY_NO_ROW))

    def test_a_name_with_no_link_gives_no_id_and_the_reason(self):
        self.write_catalogue(ENTRIES + [("orb-of-nowhere", "Orb of Nowhere")])
        self.fetched()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        self.assertEqual(self.rows()["orb-of-nowhere"],
                         {"id": "orb-of-nowhere", "base_item": None, "source": None, "read": None, "seen": None,
                          "why": price_ids.WHY_NO_LINK})

    def test_a_name_linked_to_two_pages_gives_no_id(self):
        self.write_lists({"Stackable_Currency": {"StackableCurrencyItem": CURRENCY},
                          "Omen": {"OmenItem": OMENS + [("Dim Orb", "Dim_Orb_2")]}})
        self.fetched()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        row = self.rows()["dim-orb"]
        self.assertIsNone(row["base_item"])
        self.assertIn("2 pages: Dim_Orb, Dim_Orb_2", row["why"])

    def test_a_page_that_was_not_fetched_gives_no_id(self):
        self.fetched()
        (self.cache / "Dim_Orb.html").unlink()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        row = self.rows()["dim-orb"]
        self.assertEqual((row["base_item"], row["read"], row["why"]), (None, None, price_ids.WHY_NOT_FETCHED))

    def test_two_items_with_one_id_are_refused_and_nothing_is_written(self):
        pages = dict(PAGES)
        pages[url("Dim_Orb")] = plain_page(P + "Currency/CurrencyMoths")
        self.fetched(pages)
        code, _, err = self.extract()
        self.assertEqual(code, 1)
        self.assertIn("two items with one id", err)
        self.assertIn("orb-of-moths and dim-orb", err)
        self.assertFalse(self.out_file.exists())

    def test_seen_is_read_from_the_recorded_hour_when_it_is_given(self):
        market = self.tmp / "hour.json"
        market.write_text(json.dumps({"next_change_id": 1, "markets": [
            {"market_pair": [P + "Currency/CurrencyMoths", P + "Currency/CurrencyDim"]},
            {"market_pair": [P + "Currency/CurrencyMoths", P + "Currency/Unlisted"]}]}), encoding="utf-8")
        self.fetched()
        code, out, err = self.extract("--market", str(market))
        self.assertEqual(code, 0, err)
        self.assertEqual({k: row["seen"] for k, row in self.rows().items()},
                         {"orb-of-moths": True, "dim-orb": True, "lantern-orb": False, "omen-of-moths": False})
        # Not seen trading is kept, id and all.
        self.assertEqual(self.rows()["lantern-orb"]["base_item"], P + "Currency/CurrencyLantern")
        self.assertIn("2 of 4 ids were market keys", out)

    def test_seen_is_kept_without_an_hour_for_an_id_that_did_not_change(self):
        self.fetched()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        # Baseline: no hour and no file to replace gives null everywhere.
        self.assertEqual({row["seen"] for row in self.rows().values()}, {None})
        data = json.loads(self.out_file.read_bytes())
        known = {"orb-of-moths": True, "lantern-orb": False, "dim-orb": True}
        for row in data["rows"]:
            row["seen"] = known.get(row["id"])
        # The Dim Orb's id in the replaced file is another one, and the omen is not in it.
        next(r for r in data["rows"] if r["id"] == "dim-orb")["base_item"] = P + "Currency/CurrencyDimOld"
        data["rows"] = [r for r in data["rows"] if r["id"] != "omen-of-moths"]
        self.out_file.write_text(poe2db.dumps(data), encoding="utf-8")
        code, out, err = self.extract()
        self.assertEqual(code, 0, err)
        self.assertEqual({k: row["seen"] for k, row in self.rows().items()},
                         {"orb-of-moths": True, "lantern-orb": False, "dim-orb": None, "omen-of-moths": None})
        self.assertIn("2 of 4 ids keep the `seen` of the replaced file", out)
        # An hour, when given, decides every row again: nothing is kept.
        market = self.tmp / "hour.json"
        market.write_text(json.dumps({"markets": [{"market_pair": [P + "Currency/CurrencyLantern",
                                                                   P + "Currency/CurrencyDim"]}]}), encoding="utf-8")
        code, _, err = self.extract("--market", str(market))
        self.assertEqual(code, 0, err)
        self.assertEqual({k: row["seen"] for k, row in self.rows().items()},
                         {"orb-of-moths": False, "lantern-orb": True, "dim-orb": True, "omen-of-moths": False})

    def test_a_row_that_lost_its_id_keeps_no_seen(self):
        pages = dict(PAGES)
        pages[url("Dim_Orb")] = item_page((None, True))
        self.fetched(pages)
        self.assertEqual(self.extract()[0], 0)
        data = json.loads(self.out_file.read_bytes())
        row = next(r for r in data["rows"] if r["id"] == "dim-orb")
        self.assertIsNone(row["base_item"])
        row["seen"] = True
        self.out_file.write_text(poe2db.dumps(data), encoding="utf-8")
        self.assertEqual(self.extract()[0], 0)
        self.assertIsNone(self.rows()["dim-orb"]["seen"])

    def test_a_replaced_file_that_cannot_be_read_stops_the_run(self):
        self.fetched()
        self.out_file.parent.mkdir(parents=True)
        for text in ("{", "[]", '{"rows": 1}'):
            with self.subTest(text):
                self.out_file.write_text(text, encoding="utf-8")
                code, _, err = self.extract()
                self.assertEqual(code, 1)
                self.assertIn("`seen`", err)
                self.assertEqual(self.out_file.read_text(encoding="utf-8"), text)

    def test_a_file_that_is_not_an_hour_of_the_feed_is_refused(self):
        market = self.tmp / "hour.json"
        market.write_text(json.dumps({"markets": []}), encoding="utf-8")
        self.fetched()
        code, _, err = self.extract("--market", str(market))
        self.assertEqual(code, 1)
        self.assertIn("no markets", err)
        self.assertFalse(self.out_file.exists())


class Check(PriceIdsTestCase):
    def setUp(self):
        super().setUp()
        self.fetched()
        code, _, err = self.extract()
        self.assertEqual(code, 0, err)
        self.data = json.loads(self.out_file.read_bytes())
        self.entries = price_ids.load_catalogue(self.catalogue)

    def problems(self, data, min_ids=4, required=("orb-of-moths",)):
        return price_ids.check_data(data, self.entries, min_ids, required)

    def broken(self, change):
        data = copy.deepcopy(self.data)
        change(data)
        return self.problems(data)

    def test_the_extracted_file_is_clean(self):
        self.assertEqual(self.problems(self.data), [])

    def test_each_broken_rule_is_named(self):
        def no_why(d):
            d["rows"][2]["base_item"] = None

        def blank_why(d):
            d["rows"][2].update(base_item=None, why=" ")

        def seen_without_id(d):
            d["rows"][2].update(base_item=None, seen=False, why="x")

        cases = {
            "keys are not": lambda d: d.pop("source_note"),
            "schema is 2": lambda d: d.update(schema=2),
            "source_note does not name": lambda d: d.update(source_note="somewhere"),
            "not the catalogue's 4 ids": lambda d: d["rows"].reverse(),
            "not the catalogue's": lambda d: d["rows"].pop(),
            "does not start Metadata/Items/": lambda d: d["rows"][0].update(base_item="Currency/Moths"),
            "is not a poe2db URL": lambda d: d["rows"][0].update(source="https://example.com/us/Orb_of_Moths"),
            "not a poe2db URL": lambda d: d["rows"][0].update(source="http://poe2db.tw/us/Orb_of_Moths"),
            "is not an ISO date": lambda d: d["rows"][0].update(read="18.12.2026"),
            "read None is not": lambda d: d["rows"][0].update(read=None),
            "seen is not true, false or null": lambda d: d["rows"][0].update(seen="yes"),
            "row dim-orb: keys are not": no_why,
            "no id and no reason": blank_why,
            "seen is set on a row with no id": seen_without_id,
            "row orb-of-moths: keys are not": lambda d: d["rows"][0].update(why="a reason beside an id"),
            "is the id of orb-of-moths and lantern-orb":
                lambda d: d["rows"][1].update(base_item=d["rows"][0]["base_item"]),
        }
        for message, change in cases.items():
            with self.subTest(message=message):
                self.assertTrue(any(message in p for p in self.broken(change)), self.broken(change))

    def test_too_few_ids_or_a_quote_currency_without_one_fails(self):
        self.assertEqual(self.problems(self.data, min_ids=5),
                         ["only 4 of 4 items have an id; at least 5 must"])
        data = copy.deepcopy(self.data)
        data["rows"][0] = {"id": "orb-of-moths", "base_item": None, "source": None, "read": None, "seen": None,
                           "why": price_ids.WHY_NO_LINK}
        self.assertEqual(self.problems(data, min_ids=3), ["orb-of-moths has no id"])
        # Control: the same file passes when that item is not one of the required.
        self.assertEqual(self.problems(data, min_ids=3, required=("dim-orb",)), [])

    def test_the_command_fails_on_a_file_not_written_as_extract_writes_it(self):
        self.out_file.write_text(json.dumps(self.data), encoding="utf-8")
        problems = price_ids.check_file(self.out_file, self.catalogue, min_ids=4, required=())
        self.assertEqual(problems, ["price-ids.json is not written as extract writes it"])
        # The command applies the shipped file's count, which four invented items do not reach.
        code, out, _ = self.run_tool("check", "--data", str(self.out_file), "--catalogue", str(self.catalogue))
        self.assertEqual(code, 1)
        self.assertIn("at least 200 must", out)
        self.assertIn("chaos-orb has no id", out)

    def test_a_missing_file_is_a_problem(self):
        code, out, _ = self.run_tool("check", "--data", str(self.tmp / "none.json"),
                                     "--catalogue", str(self.catalogue))
        self.assertEqual(code, 1)
        self.assertIn("is missing", out)


class Shipped(unittest.TestCase):
    """`apps/crafting-helper/data/price-ids.json` as `extract` wrote it from the pages read 2026-12-18."""

    @classmethod
    def setUpClass(cls):
        _, cls.data = poe2db._read_data(price_ids.DEFAULT_DATA)
        cls.rows = {row["id"]: row for row in cls.data["rows"]}

    def test_the_check_passes(self):
        self.assertEqual(price_ids.check_file(price_ids.DEFAULT_DATA), [])

    def test_one_row_per_catalogue_entry_in_its_order(self):
        _, groups = poe2db._read_data(price_ids.DEFAULT_CATALOGUE)
        self.assertEqual([row["id"] for row in self.data["rows"]],
                         [entry["id"] for group in groups for entry in group["entries"]])

    def test_the_quote_currencies_and_the_count(self):
        # The Chaos Orb's id is the one read at planning, a check that the row found is the page's own.
        self.assertEqual(self.rows["chaos-orb"]["base_item"], "Metadata/Items/Currency/CurrencyRerollRare")
        self.assertEqual(self.rows["chaos-orb"]["source"], "https://poe2db.tw/us/Chaos_Orb")
        for item in price_ids.REQUIRED:
            self.assertTrue(self.rows[item]["base_item"], item)
        self.assertGreaterEqual(sum(1 for row in self.data["rows"] if row["base_item"]), price_ids.MIN_IDS)

    def test_a_row_without_an_id_says_why(self):
        for row in self.data["rows"]:
            if row["base_item"] is None:
                self.assertTrue(row["why"].strip(), row["id"])
            else:
                self.assertNotIn("why", row)


if __name__ == "__main__":
    unittest.main()
