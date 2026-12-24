"""tools/crafting_helper/poe2db.py: fetch, extract and check the crafting helper's data, with no network.

Every case runs against an injected fetcher that serves synthetic pages from
`tests/fixtures/crafting_helper/poe2db/` (the site's shape, invented bases,
modifiers and essences; never a saved page) and an injected clock, so nothing
here sends a request or sleeps. A small class table stands in for the real
one: Gloves with two attribute variants (`str`, `int`), Rings on a single
page and Jewels with one jewel page. Caches and output folders live in
temporary directories. The item list pages are built in this file
(`list_page`), and only the cases about them ask for any: everywhere else
`run` passes no list page.

The baseline is the site as a polite client must treat it (`Fetch`): what
robots.txt disallows is never asked for, requests are spaced by the delay, a
fresh cache is not asked again, and nothing is written inside a git checkout.
The targets are the files `extract` makes from the pages (`Extract`), its
loud failure on a page whose structure it does not know, which leaves every
file alone (`Surprises`), and the rules `check` holds the files to
(`CheckData`). Each keeps a negative control beside it: an allow-all
robots.txt that does fetch, a delay at the minimum that is accepted, a stale
page that is fetched, an essence tier that is not matched, a well-formed set
of pages that extracts, and clean files the check passes.

`Baseline` keeps what the tool did with Path of Exile 2 1.0's pages before it
knew them, each against the old constant; `Release10` holds what it does now,
`BlankRows` the one row patch 1.0.1's pages show without its text,
`Catalogue` the item names read from the list pages, and `Diff` the report
that compares two data folders.
"""
import contextlib
import copy
import datetime
import io
import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db, weight_overrides  # noqa: E402
from tools.quest_tracker import poe2db as quest_poe2db  # noqa: E402
from tools.waystone_roller import poe2db as waystone_poe2db  # noqa: E402

FIXTURES = ROOT / "tests" / "fixtures" / "crafting_helper" / "poe2db"
TODAY = datetime.date(2026, 10, 28)
TABLE = (
    poe2db._armour("Gloves", "Gloves", "Gloves", ("str", "int")),
    poe2db._single("Rings", "Ring", "Rings"),
    poe2db._jewels("Jewels", "Jewel", ("Ruby",)),
)
SLUGS = ["Gloves_str", "Gloves_int", "Rings", "Ruby"]
URLS = ["https://poe2db.tw/us/%s" % slug for slug in SLUGS]


class FakeClock:
    """A monotonic clock that only moves when slept on or told to."""

    def __init__(self, today=TODAY):
        self.t = 1000.0
        self.sleeps = []
        self._today = today

    def monotonic(self):
        return self.t

    def sleep(self, seconds):
        self.sleeps.append(seconds)
        self.t += seconds

    def today(self):
        return self._today


class FakeSite:
    """Serves fixture files at the site's URLs and records each request.

    A request takes 0.4 s of fake time, so the delay has something to subtract.
    `routes` maps a URL to a fixture name, or to an int for an HTTP error.
    """

    def __init__(self, clock, robots="robots.txt"):
        self.clock = clock
        self.calls = []
        self.routes = {url: slug + ".html" for url, slug in zip(URLS, SLUGS)}
        if robots is not None:
            self.routes[poe2db.ROBOTS_URL] = robots

    def __call__(self, url, user_agent):
        self.calls.append((self.clock.monotonic(), url, user_agent))
        self.clock.t += 0.4
        route = self.routes.get(url)
        if route is None:
            return 404, b"not found"
        if isinstance(route, int):
            return route, b"unavailable"
        return 200, (FIXTURES / route).read_bytes()

    def urls(self):
        return [url for _, url, _ in self.calls]


def run(argv, fetcher=None, clock=None, table=TABLE, lists=()):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = poe2db.main(argv, fetcher=fetcher, clock=clock, table=table, lists=lists)
    return code, out.getvalue(), err.getvalue()


def fixture_text(slug):
    return (FIXTURES / (slug + ".html")).read_text(encoding="utf-8")


def make_cache(folder, pages=None, fetched="2026-10-28"):
    """A cache as fetch leaves it, holding the fixture pages or the `pages` given by slug."""
    folder.mkdir(parents=True, exist_ok=True)
    records = {}
    pages = pages or {}
    for slug in SLUGS + [slug for slug in pages if slug not in SLUGS]:
        html = pages[slug] if slug in pages else fixture_text(slug)
        (folder / (slug + ".html")).write_text(html, encoding="utf-8", newline="\n")
        records[slug] = {"slug": slug, "url": poe2db.page_url(slug), "fetched": fetched, "status": 200,
                         "file": slug + ".html"}
    (folder / poe2db.CACHE_INDEX).write_text(json.dumps({"schema": 1, "pages": records}), encoding="utf-8")
    return folder


def edit_view(html, change):
    """`html` with its ModsView JSON passed through `change(view)`."""
    start = html.index("{", html.index("new ModsView("))
    view, end = json.JSONDecoder().raw_decode(html, start)
    change(view)
    return html[:start] + json.dumps(view, ensure_ascii=False) + html[end:]


def tree(folder):
    """{relative path: bytes} of every file under `folder`."""
    return {p.relative_to(folder).as_posix(): p.read_bytes() for p in sorted(folder.rglob("*")) if p.is_file()}


class Poe2dbTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.addCleanup(self._tmp.cleanup)
        # Every positive case below writes here; it must not be a checkout.
        self.assertIsNone(quest_poe2db.git_tree_of(self.tmp), "the temp folder sits inside a git checkout")

    def extract_pages(self, pages=None, name="out", lists=()):
        cache = make_cache(self.tmp / ("cache-" + name), pages)
        out_dir = self.tmp / name
        code, out, err = run(["extract", "--cache", str(cache), "--out", str(out_dir)], lists=lists)
        return code, out, err, out_dir


# --------------------------------------------------------------------------
# Fetch: the baseline a polite client keeps

class Fetch(Poe2dbTestCase):
    def fetch(self, *extra, site=None, clock=None, cache=None):
        clock = clock or FakeClock()
        site = site or FakeSite(clock)
        cache = cache or self.tmp / "cache"
        code, out, err = run(["fetch", "--cache", str(cache), *extra], fetcher=site, clock=clock)
        return code, out, err, site, clock, cache

    def test_reads_robots_first_then_every_page_in_table_order(self):
        code, out, err, site, _, cache = self.fetch()
        self.assertEqual(code, 0, err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL] + URLS)
        index = json.loads((cache / poe2db.CACHE_INDEX).read_text(encoding="utf-8"))
        for slug, url in zip(SLUGS, URLS):
            record = index["pages"][slug]
            self.assertEqual((record["url"], record["status"], record["fetched"], record["file"]),
                             (url, 200, "2026-10-28", slug + ".html"))
            self.assertTrue((cache / record["file"]).is_file())
        self.assertIn("fetched 4 page(s)", out)

    def test_user_agent_names_this_tool_and_repository(self):
        _, _, _, site, _, _ = self.fetch()
        self.assertEqual({ua for _, _, ua in site.calls}, {poe2db.USER_AGENT})
        self.assertIn("ExilePact2-crafting-helper-poe2db", poe2db.USER_AGENT)
        self.assertIn("github.com/S-Borkowski/ExilePact2", poe2db.USER_AGENT)
        # Negative control: not the agent of either sibling tool.
        self.assertNotEqual(poe2db.USER_AGENT, quest_poe2db.USER_AGENT)
        self.assertNotEqual(poe2db.USER_AGENT, waystone_poe2db.USER_AGENT)

    def test_requests_are_spaced_by_the_delay(self):
        _, _, _, site, clock, _ = self.fetch("--delay", "5")
        times = [t for t, _, _ in site.calls]
        self.assertEqual(len(times), 5)
        # The gap runs from the end of one request to the start of the next,
        # so a slow answer (0.4 s here) never shortens it.
        self.assertEqual(clock.sleeps, [5.0] * 4)
        for before, after in zip(times, times[1:]):
            self.assertGreaterEqual(after - (before + 0.4), 5.0)

    def test_default_delay_is_three_seconds(self):
        _, _, _, _, clock, _ = self.fetch()
        self.assertEqual(clock.sleeps, [3.0] * 4)

    def test_crawl_delay_longer_than_the_delay_wins(self):
        clock = FakeClock()
        _, _, err, _, clock, _ = self.fetch(site=FakeSite(clock, robots="robots_crawl_delay.txt"), clock=clock)
        self.assertEqual(clock.sleeps, [7.0] * 4, err)

    def test_delay_under_the_minimum_is_refused(self):
        code, _, err, site, _, cache = self.fetch("--delay", "1.9")
        self.assertNotEqual(code, 0)
        self.assertIn("minimum", err)
        self.assertEqual(site.calls, [])
        self.assertFalse(cache.exists())
        with self.assertRaises(poe2db.ToolError):
            poe2db.fetch(self.tmp / "direct", delay=1.0, fetcher=FakeSite(FakeClock()), clock=FakeClock(),
                         table=TABLE)

    def test_delay_at_the_minimum_is_accepted(self):
        code, _, err, site, clock, _ = self.fetch("--delay", "2")
        self.assertEqual(code, 0, err)
        self.assertEqual(len(site.calls), 5)
        self.assertEqual(clock.sleeps, [2.0] * 4)

    def test_cache_inside_a_git_checkout_is_refused(self):
        clock = FakeClock()
        site = FakeSite(clock)
        inside = ROOT / "tests" / "fixtures" / "crafting_helper" / "never-created-cache"
        code, _, err = run(["fetch", "--cache", str(inside)], fetcher=site, clock=clock)
        self.assertEqual(code, 1)
        self.assertIn("git checkout", err)
        self.assertEqual(site.calls, [])
        self.assertFalse(inside.exists())
        # Control: the same call outside a checkout writes the cache.
        code, _, err, _, _, cache = self.fetch()
        self.assertEqual(code, 0, err)
        self.assertTrue((cache / poe2db.CACHE_INDEX).is_file())

    def test_fresh_cache_is_not_fetched_again(self):
        self.fetch()
        code, out, err, site, _, _ = self.fetch(clock=FakeClock(TODAY + datetime.timedelta(days=6)))
        self.assertEqual(code, 0, err)
        # Not even robots.txt is asked when every page is fresh.
        self.assertEqual(site.calls, [])
        self.assertIn("nothing asked", out)

    def test_stale_cache_is_fetched_again(self):
        self.fetch()
        code, _, err, site, _, _ = self.fetch(clock=FakeClock(TODAY + datetime.timedelta(days=7)))
        self.assertEqual(code, 0, err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL] + URLS)
        # A max-age of 0 always fetches, too.
        code, _, err, site, _, _ = self.fetch("--max-age", "0")
        self.assertEqual(code, 0, err)
        self.assertEqual(len(site.calls), 5)

    def test_only_the_stale_page_is_fetched(self):
        _, _, _, _, _, cache = self.fetch()
        (cache / "Rings.html").unlink()
        code, out, err, site, _, _ = self.fetch()
        self.assertEqual(code, 0, err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL, "https://poe2db.tw/us/Rings"])
        self.assertIn("3 already cached", out)

    def test_robots_disallow_fetches_no_page(self):
        clock = FakeClock()
        code, _, err, site, _, cache = self.fetch(site=FakeSite(clock, robots="robots_disallow_rings.txt"),
                                                  clock=clock)
        self.assertEqual(code, 1)
        self.assertIn("robots.txt", err)
        self.assertIn("Rings", err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL])
        self.assertFalse((cache / "Gloves_str.html").exists())

    def test_missing_robots_allows_the_pages(self):
        # Negative control for the case above: a robots.txt that answers 404
        # (no rules at all) lets every page through.
        clock = FakeClock()
        code, _, err, site, _, _ = self.fetch(site=FakeSite(clock, robots=None), clock=clock)
        self.assertEqual(code, 0, err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL] + URLS)

    def test_failed_page_is_an_error_that_leaves_its_entry_unchanged(self):
        _, _, _, _, _, cache = self.fetch()
        before = json.loads((cache / poe2db.CACHE_INDEX).read_text(encoding="utf-8"))["pages"]["Rings"]
        page = (cache / "Rings.html").read_bytes()
        clock = FakeClock(TODAY + datetime.timedelta(days=8))
        site = FakeSite(clock)
        site.routes["https://poe2db.tw/us/Rings"] = 503
        code, _, err, site, _, _ = self.fetch(site=site, clock=clock)
        self.assertEqual(code, 1)
        self.assertIn("HTTP 503", err)
        # It stops there: Ruby, after Rings in the table, is not asked.
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL] + URLS[:3])
        index = json.loads((cache / poe2db.CACHE_INDEX).read_text(encoding="utf-8"))["pages"]
        self.assertEqual(index["Rings"], before)
        self.assertEqual((cache / "Rings.html").read_bytes(), page)
        # Control: the pages before it were refreshed.
        self.assertEqual(index["Gloves_str"]["fetched"], "2026-11-05")

    def test_session_only_asks_poe2db(self):
        clock = FakeClock()
        site = FakeSite(clock)
        session = poe2db.Session(site, clock, 3.0)
        for url in ("https://example.com/us/Rings", "http://poe2db.tw/us/Rings", "https://poe2db.tw.example/x"):
            with self.assertRaises(poe2db.ToolError):
                session.get(url)
        self.assertEqual(site.calls, [])
        # Control: a page of the site itself goes through.
        self.assertEqual(session.get("https://poe2db.tw/us/Rings")[0], 200)
        self.assertEqual(len(site.calls), 1)

    def test_help_names_the_four_commands(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as caught:
            poe2db.main(["--help"])
        self.assertEqual(caught.exception.code, 0)
        for command in ("fetch", "extract", "check", "diff"):
            self.assertIn(command, out.getvalue())

    def test_default_cache_is_the_tools_own_folder(self):
        path = str(poe2db.default_cache_dir())
        self.assertIn("crafting-helper", path)
        self.assertTrue(path.endswith("poe2db-cache"))


# --------------------------------------------------------------------------
# Extract: the files made from the pages

class Extract(Poe2dbTestCase):
    def setUp(self):
        super().setUp()
        self.code, self.out, self.err, self.dir = self.extract_pages()
        self.assertEqual(self.code, 0, self.err)
        self.index = json.loads((self.dir / "index.json").read_text(encoding="utf-8"))
        self.gloves = self.load("classes/gloves.json")
        self.rings = self.load("classes/rings.json")
        self.jewels = self.load("classes/jewels.json")

    def load(self, name):
        return self.load_from(self.dir, name)

    def load_from(self, folder, name):
        return json.loads((folder / name).read_text(encoding="utf-8"))

    def mod(self, data, first_line):
        found = [m for m in data["mods"] if m["lines"][0] == first_line]
        self.assertEqual(len(found), 1, "%r: %r" % (first_line, [m["lines"] for m in data["mods"]]))
        return found[0]

    def entry(self, data, name, field="essences"):
        found = [e for e in data[field] if e["name"] == name]
        self.assertEqual(len(found), 1, "%r: %r" % (name, [e["name"] for e in data[field]]))
        return found[0]

    def test_writes_the_index_and_one_file_per_class(self):
        self.assertEqual(sorted(tree(self.dir)), ["classes/gloves.json", "classes/jewels.json",
                                                   "classes/rings.json", "index.json"])
        self.assertEqual(list(self.index), ["schema", "source_note", "classes"])
        self.assertEqual(self.index["classes"], [
            {"class": "Gloves", "file": "classes/gloves.json", "variants": ["str", "int"]},
            {"class": "Rings", "file": "classes/rings.json", "variants": ["all"]},
            {"class": "Jewels", "file": "classes/jewels.json", "variants": ["ruby"]},
        ])
        for words in ("poe2db", "CC BY-NC-SA 3.0", "Grinding Gear Games", "2026-10-24"):
            self.assertIn(words, self.index["source_note"])
        self.assertIn("Gloves: 3 bases, 7 mods, 5 essences, 0 liquid", self.out)

    def test_class_file_fields_and_page_records(self):
        self.assertEqual(list(self.gloves), ["schema", "class", "code", "source_note", "pages", "bases", "mods",
                                             "essences", "liquid", "bloodforged"])
        # A class whose pages have none has an empty list, not a missing key.
        self.assertEqual([d["bloodforged"] for d in (self.gloves, self.rings, self.jewels)], [[], [], []])
        self.assertEqual((self.gloves["class"], self.gloves["code"]), ("Gloves", "Gloves"))
        self.assertEqual([(p["variant"], p["url"], p["fetched"]) for p in self.gloves["pages"]],
                         [("str", "https://poe2db.tw/us/Gloves_str", "2026-10-28"),
                          ("int", "https://poe2db.tw/us/Gloves_int", "2026-10-28")])
        self.assertEqual(self.jewels["pages"][0]["url"], "https://poe2db.tw/us/Ruby")

    def test_ranges_with_either_dash_negative_decimal_and_lone_numbers(self):
        swarm = self.mod(self.gloves, "# Lanternmoths circle you")
        # An em dash (0.5—1.5) and an en dash (-10–-5), negative and decimal.
        self.assertEqual(swarm["tiers"]["str"][0]["values"], [[0.5, 1.5], [-10, -5]])
        adds = self.mod(self.gloves, "Adds # to # Glimmer Damage to Attacks")
        self.assertEqual(adds["tiers"]["str"][0]["values"], [[1, 1], [4, 4]])
        lantern = self.mod(self.gloves, "+# to Level of all Lantern Skills")
        self.assertEqual(lantern["tiers"]["str"][0]["values"], [[1, 1]])
        hollowed = self.mod(self.jewels, "Lanterns in Radius also grant # Glimmer per Second")
        self.assertEqual(hollowed["tiers"]["ruby"][0]["values"], [[0.1, 0.1]])

    def test_br_starts_a_line_and_hidden_stats_are_dropped(self):
        swarm = self.mod(self.gloves, "# Lanternmoths circle you")
        self.assertEqual(swarm["lines"], ["# Lanternmoths circle you", "Lanternmoths deal #% less Damage"])
        # Control: the page does carry the hidden stat.
        self.assertIn("hidden moth orbit radius [20]", fixture_text("Gloves_str"))
        rings = {b["name"]: b for b in self.rings["bases"]}
        self.assertEqual(rings["Copper Circle"]["implicits"],
                         [{"lines": ["Adds # to # Glimmer Damage", "Lanterns burn #% longer"],
                           "values": [[1, 1], [3, 3], [10, 10]]}])
        # An implicit made only of hidden stats is no implicit.
        self.assertEqual(rings["Moth Loop"]["implicits"], [])

    def test_keyword_text_is_kept(self):
        self.mod(self.gloves, "+# to maximum Vigour")
        desecrated = self.mod(self.gloves, "+# to Vigour and Resolve")
        self.assertEqual(desecrated["section"], "desecrated")
        self.assertEqual(desecrated["family"], ["Vigour", "Resolve"])

    def test_every_template_holds_no_digit_or_markup(self):
        for data in (self.gloves, self.rings, self.jewels):
            texts = [line for m in data["mods"] for line in m["lines"]]
            texts += [line for e in data["essences"] + data["liquid"] for line in e["lines"]]
            texts += [line for b in data["bases"] for i in b["implicits"] for line in i["lines"]]
            self.assertTrue(texts)
            for line in texts:
                self.assertIsNone(re.search(r"[0-9\[\]<>]", line), line)

    def test_tiers_numbered_per_variant(self):
        vigour = self.mod(self.gloves, "+# to maximum Vigour")
        self.assertEqual(list(vigour["tiers"]), ["str", "int"])
        # Tier 1 is the highest item level, separately in each variant.
        self.assertEqual([(t["tier"], t["ilvl"], t["name"], t["values"]) for t in vigour["tiers"]["str"]],
                         [(1, 40, "Stalwart", [[15, 19]]), (2, 20, "Hardy", [[10, 14]]),
                          (3, 1, "Sturdy", [[5, 9]])])
        self.assertEqual([(t["tier"], t["ilvl"], t["name"]) for t in vigour["tiers"]["int"]],
                         [(1, 30, "Resolute"), (2, 1, "Sturdy")])
        # A mod one variant lacks has no tiers there at all.
        self.assertEqual(list(self.mod(self.gloves, "# Lanternmoths circle you")["tiers"]), ["str"])

    def test_equal_item_levels_put_higher_values_first(self):
        ward = self.mod(self.gloves, "#% increased Glimmer Ward")
        self.assertEqual([(t["tier"], t["ilvl"], t["name"], t["values"]) for t in ward["tiers"]["str"]],
                         [(1, 30, "Glowing", [[10, 12]]), (2, 10, "Gleaming", [[7, 9]]),
                          (3, 10, "Glinting", [[4, 6]])])

    def test_one_family_with_two_templates_is_two_mods(self):
        lantern = self.mod(self.gloves, "+# to Level of all Lantern Skills")
        moth = self.mod(self.gloves, "+# to Level of all Moth Skills")
        self.assertEqual(lantern["family"], moth["family"])
        self.assertEqual(lantern["family"], ["GlimmerSkillLevel"])
        self.assertNotEqual(lantern["id"], moth["id"])

    def test_ids_are_kebab_and_unique(self):
        for data in (self.gloves, self.rings, self.jewels):
            ids = [m["id"] for m in data["mods"]]
            self.assertEqual(len(ids), len(set(ids)))
            for ident in ids:
                self.assertRegex(ident, r"^[a-z0-9]+(-[a-z0-9]+)*$")
        self.assertEqual(self.mod(self.gloves, "+# to maximum Vigour")["id"], "prefix-to-maximum-vigour")
        self.assertEqual(self.mod(self.gloves, "+# to Vigour and Resolve")["id"],
                         "desecrated-suffix-to-vigour-and-resolve")

    def test_weights_not_established(self):
        weights = {(d["class"], p["variant"]): p["weights"]
                   for d in (self.gloves, self.rings, self.jewels) for p in d["pages"]}
        # Equipment normal rows carry real spawn weights ...
        self.assertEqual(weights[("Gloves", "str")], {"normal": "spawn", "desecrated": "not-established"})
        # ... desecrated rows are all 1, and a page without them says none ...
        self.assertEqual(weights[("Gloves", "int")], {"normal": "spawn", "desecrated": "none"})
        self.assertEqual(weights[("Rings", "all")], {"normal": "spawn", "desecrated": "none"})
        # ... and a jewel page's normal rows are all 1: not weights either.
        self.assertEqual(weights[("Jewels", "ruby")], {"normal": "not-established",
                                                        "desecrated": "not-established"})
        self.assertEqual(self.mod(self.gloves, "+# to maximum Vigour")["tiers"]["str"][0]["weight"], 1000)
        # A desecrated row without DropChance has a null weight, not a zero.
        hollowed = self.mod(self.jewels, "Lanterns in Radius also grant # Glimmer per Second")
        self.assertIsNone(hollowed["tiers"]["ruby"][0]["weight"])

    def test_catalyst_tags_are_written_on_ordinary_modifiers(self):
        # The thirteen catalyst tags only, sorted; every other tag of the row is left out, and a row
        # with none of them says so with an empty list.
        self.assertEqual({m["lines"][0]: m["tags"] for m in self.rings["mods"]},
                         {"#% increased Lantern Glow": ["fire", "lightning"], "+#% to Dusk Resistance": []})
        self.assertEqual([list(m) for m in self.rings["mods"]], [poe2db.TAGGED_MOD_KEYS] * 2)
        self.assertEqual({t for m in self.jewels["mods"] if m["section"] == "normal" for t in m["tags"]}, {"fire"})
        # A desecrated modifier, and every modifier of a class no catalyst fits, carries no such key.
        for data in (self.gloves, self.jewels):
            for mod in data["mods"]:
                if data is self.gloves or mod["section"] != "normal":
                    self.assertEqual(list(mod), poe2db.MOD_KEYS)

    def test_ignored_groups_are_counted_per_page(self):
        self.assertEqual([p["ignored"] for p in self.gloves["pages"]],
                         [{"corrupted": 2, "socketable": 1}, {"bonded": 1}])
        self.assertEqual(self.rings["pages"][0]["ignored"], {"breach_caster": 1, "corrupted": 1})
        # Empty groups are not listed.
        self.assertEqual(self.jewels["pages"][0]["ignored"], {})
        for data in (self.gloves, self.rings):
            for m in data["mods"]:
                self.assertNotIn("invented", " ".join(m["lines"]))

    def test_duplicate_essence_rows_are_one_entry(self):
        # Two rows of different Code with the same display are one entry ...
        self.assertEqual(fixture_text("Gloves_str").count(">Lesser Essence of Warding<"), 2)
        self.entry(self.gloves, "Lesser Essence of Warding")
        # ... and one row on both variant pages is one entry naming both.
        vigour = self.entry(self.gloves, "Lesser Essence of Vigour")
        self.assertEqual(vigour["variants"], ["str", "int"])
        self.assertEqual(vigour["slug"], "Lesser_Essence_of_Vigour")

    def test_essence_matches_tier(self):
        vigour = self.entry(self.gloves, "Lesser Essence of Vigour")
        self.assertEqual(vigour["matches"]["str"], {"mod": "prefix-to-maximum-vigour", "tier": 2})
        # Control: the int page has no ilvl-20 tier of the family, so no match.
        self.assertIsNone(vigour["matches"]["int"])
        # Two tiers of one mod share the item level: the one whose values are equal.
        warding = self.entry(self.gloves, "Lesser Essence of Warding")
        self.assertEqual(warding["matches"], {"str": {"mod": "prefix-increased-glimmer-ward", "tier": 2}})
        # Two mods of one family share the item level: the one whose values are equal.
        moths = self.entry(self.gloves, "Essence of Moths")
        self.assertEqual(moths["matches"], {"str": {"mod": "suffix-to-level-of-all-moth-skills", "tier": 1}})
        # An essence-only mark and an alloy match nothing.
        hollow = self.entry(self.gloves, "Essence of the Hollow")
        self.assertEqual((hollow["group"], hollow["removes"], hollow["matches"]),
                         ("perfect_essence", True, {"str": None}))
        alloy = self.entry(self.gloves, "Fluttering Alloy")
        self.assertEqual((alloy["alloy"], alloy["perfect"], alloy["matches"]), (True, False, {"str": None}))
        dusk = self.entry(self.rings, "Essence of Dusk")
        self.assertEqual(dusk["matches"], {"all": {"mod": "suffix-to-dusk-resistance", "tier": 1}})
        perfect = self.entry(self.rings, "Perfect Essence of Glow")
        self.assertEqual((perfect["perfect"], perfect["matches"]), (True, {"all": None}))

    def vigour_with_values(self, name, essence=True, tier=False):
        """The str page's Lesser Essence of Vigour after its essence row, its ilvl-20 tier, or both, read 30-40."""
        def thirty(text):
            return text.replace("+(10", "+(30").replace("14)", "40)")

        def change(view):
            if essence:
                row = [r for r in view["essence"] if r["Code"] == "MaximumVigour2"][0]
                row["str"] = thirty(row["str"])
            if tier:
                row = [r for r in view["normal"] if r["Name"] == "Hardy"][0]
                row["str"] = thirty(row["str"])
        code, _, err, out_dir = self.extract_pages({"Gloves_str": edit_view(fixture_text("Gloves_str"), change)},
                                                   name=name)
        self.assertEqual(code, 0, err)
        # The int page keeps its own row, so the str row is an entry of its own.
        vigour = [e for e in self.load_from(out_dir, "classes/gloves.json")["essences"]
                  if e["name"] == "Lesser Essence of Vigour" and e["variants"] == ["str"]]
        self.assertEqual([e["values"] for e in vigour], [[[30, 40]]])
        return vigour[0]

    def test_single_candidate_with_other_values_is_not_matched(self):
        # One tier of the same kind, family and item level, with other values:
        # it is not what the essence adds, so the essence matches nothing.
        self.assertEqual(self.vigour_with_values("other-values")["matches"], {"str": None})

    def test_single_candidate_with_equal_values_is_matched_baseline(self):
        # Control: the same page with the tier changed alike still pairs them.
        vigour = self.vigour_with_values("equal-values", tier=True)
        self.assertEqual(vigour["matches"], {"str": {"mod": "prefix-to-maximum-vigour", "tier": 2}})

    def test_liquid_emotions_are_kept_and_matched(self):
        self.assertEqual([e["name"] for e in self.jewels["liquid"]],
                         ["Diluted Liquid Wonder", "Potent Liquid Wistfulness"])
        wonder = self.entry(self.jewels, "Diluted Liquid Wonder", "liquid")
        self.assertEqual(list(wonder), poe2db.LIQUID_KEYS)
        self.assertEqual(wonder["matches"], {"ruby": {"mod": "prefix-increased-glimmer", "tier": 1}})
        self.assertIsNone(self.entry(self.jewels, "Potent Liquid Wistfulness", "liquid")["matches"]["ruby"])
        self.assertEqual(self.jewels["essences"], [])
        self.assertEqual(self.gloves["liquid"], [])

    def test_bases_per_variant_with_required_level(self):
        self.assertEqual([(b["name"], b["variant"], b["req_level"]) for b in self.gloves["bases"]],
                         [("Lanternguard Mitts", "str", 33), ("Mothsilk Wraps", "int", 12),
                          ("Tinplate Mitts", "str", None)])
        lantern = self.gloves["bases"][0]
        self.assertEqual(lantern["implicits"], [{"lines": ["#% increased Lantern Glow"], "values": [[4, 6]]}])
        self.assertEqual([(b["name"], b["req_level"]) for b in self.rings["bases"]],
                         [("Copper Circle", 5), ("Lantern Band", 12), ("Moth Loop", None)])
        # A jewel's base is the page's own item; the unique tab is not read.
        self.assertEqual(self.jewels["bases"], [{"name": "Ruby", "variant": "ruby", "req_level": None,
                                                 "implicits": []}])
        self.assertNotIn("Invented Unique", json.dumps(self.rings))

    def test_output_is_deterministic(self):
        again = self.extract_pages(name="again")[3]
        self.assertEqual(tree(self.dir), tree(again))
        # Rows and bases in another page order give the same files.
        def reverse(view):
            for key in ("normal", "essence", "perfect_essence"):
                view[key].reverse()
        html = edit_view(fixture_text("Gloves_str"), reverse)
        cards = re.findall(r'<div class="col">.*?</div></div></div></div></div>\n', html)
        self.assertEqual(len(cards), 2)
        html = html.replace(cards[0] + cards[1], cards[1] + cards[0])
        self.assertNotEqual(html, fixture_text("Gloves_str"))
        code, _, err, shuffled = self.extract_pages({"Gloves_str": html}, "shuffled")
        self.assertEqual(code, 0, err)
        self.assertEqual(tree(self.dir), tree(shuffled))

    def test_files_are_utf8_lf_with_a_trailing_newline(self):
        for name, raw in tree(self.dir).items():
            self.assertNotIn(b"\r", raw, name)
            self.assertTrue(raw.endswith(b"}\n"), name)
            self.assertEqual(raw.decode("utf-8"), poe2db.dumps(json.loads(raw)), name)

    def test_check_passes_on_what_extract_wrote(self):
        code, out, err = run(["check", "--data", str(self.dir)])
        self.assertEqual(code, 0, out + err)
        self.assertIn("clean", out)
        for data, item_class in zip((self.gloves, self.rings, self.jewels), TABLE):
            self.assertEqual(poe2db.check_data(data, item_class), [])


# --------------------------------------------------------------------------
# Surprises: a page the parser does not know stops it, and writes nothing

class Surprises(Poe2dbTestCase):
    def assert_refused(self, slug, html, *words):
        out_dir = self.tmp / "out"
        (out_dir / "classes").mkdir(parents=True, exist_ok=True)
        (out_dir / "index.json").write_text("untouched\n", encoding="utf-8")
        (out_dir / "classes" / "gloves.json").write_text("untouched\n", encoding="utf-8")
        before = tree(out_dir)
        cache = make_cache(self.tmp / "cache", {slug: html})
        code, _, err = run(["extract", "--cache", str(cache), "--out", str(out_dir)])
        self.assertEqual(code, 1, err)
        self.assertIn(slug, err)
        for word in words:
            self.assertIn(word, err)
        self.assertEqual(tree(out_dir), before)
        return err

    def test_good_pages_extract(self):
        # Positive control for every case below: the same harness, good pages.
        code, _, err, out_dir = self.extract_pages()
        self.assertEqual(code, 0, err)
        self.assertEqual(len(tree(out_dir)), 4)

    def test_schema_surprise_leaves_files_alone(self):
        # Rings, the second class, breaks after Gloves parsed cleanly: still
        # nothing at all is written, not even the Gloves file.
        html = edit_view(fixture_text("Rings"), lambda v: v["opt"].__setitem__("ItemClassesCode", "Amulet"))
        self.assert_refused("Rings", html, "ItemClassesCode", "Amulet")
        self.assertFalse((self.tmp / "out" / "classes" / "rings.json").exists())

    def test_no_mods_view(self):
        html = fixture_text("Ruby").replace("new ModsView(", "new ModsTable(")
        self.assert_refused("Ruby", html, "ModsView")

    def test_mods_view_that_is_not_json(self):
        html = fixture_text("Rings").replace('"opt": {', '"opt" {', 1)
        self.assert_refused("Rings", html, "not JSON")

    def test_variants_that_differ_from_the_table(self):
        html = edit_view(fixture_text("Gloves_int"),
                         lambda v: v["baseitem"]["opts"].__setitem__("dex", "dex"))
        self.assert_refused("Gloves_int", html, "opts", "dex")

    def test_normal_group_missing_or_empty(self):
        self.assert_refused("Rings", edit_view(fixture_text("Rings"), lambda v: v.pop("normal")), "normal")
        self.assert_refused("Rings", edit_view(fixture_text("Rings"), lambda v: v.__setitem__("normal", [])),
                            "normal")

    def test_kept_row_missing_a_key(self):
        html = edit_view(fixture_text("Gloves_str"), lambda v: v["essence"][1].pop("Level"))
        self.assert_refused("Gloves_str", html, "essence row 2", "Level")
        # Control: DropChance is optional; the row extracts with a null weight.
        html = edit_view(fixture_text("Rings"), lambda v: v["normal"][0].pop("DropChance"))
        code, _, err, out_dir = self.extract_pages({"Rings": html}, "no-drop-chance")
        self.assertEqual(code, 0, err)

    def test_rows_of_one_modifier_that_disagree_on_tags(self):
        # `Bright` and `Radiant` are two tiers of one modifier.
        html = edit_view(fixture_text("Rings"), lambda v: v["normal"][1].__setitem__("fossil_no", ["fire"]))
        self.assert_refused("Rings", html, "Lantern Glow", "tags")
        # Control: a difference no catalyst names is no disagreement.
        html = edit_view(fixture_text("Rings"),
                         lambda v: v["normal"][1].__setitem__("fossil_no", ["drop", "lightning", "fire"]))
        code, _, err, _ = self.extract_pages({"Rings": html}, "other-tags")
        self.assertEqual(code, 0, err)

    def test_an_ordinary_row_without_its_tag_list(self):
        for n, change in enumerate((lambda row: row.pop("fossil_no"),
                                    lambda row: row.__setitem__("fossil_no", None),
                                    lambda row: row.__setitem__("fossil_no", ["fire", 3]))):
            with self.subTest(n):
                html = edit_view(fixture_text("Rings"), lambda v: change(v["normal"][2]))
                self.assert_refused("Rings", html, "normal row 3", "fossil_no")
        # Control: on a class no catalyst fits, the list is not read.
        html = edit_view(fixture_text("Gloves_str"), lambda v: v["normal"][0].__setitem__("fossil_no", None))
        code, _, err, _ = self.extract_pages({"Gloves_str": html}, "gloves-no-tags")
        self.assertEqual(code, 0, err)

    def test_generation_type_other_than_prefix_or_suffix(self):
        html = edit_view(fixture_text("Ruby"), lambda v: v["liquid"][0].__setitem__("ModGenerationTypeID", "3"))
        self.assert_refused("Ruby", html, "liquid row 1", "generation type")

    def test_value_that_will_not_parse(self):
        html = fixture_text("Rings").replace('(3<span class=\\"ndash\\">—</span>5)', "(3<span>—</span>?)", 1)
        self.assertNotEqual(html, fixture_text("Rings"))
        self.assert_refused("Rings", html, "normal row 1", "?")
        html = edit_view(fixture_text("Rings"), lambda v: v["normal"][1].__setitem__("Level", "forty"))
        self.assert_refused("Rings", html, "Level", "forty")

    def test_base_count_against_the_tab_header(self):
        html = fixture_text("Rings").replace("Rings Item /3", "Rings Item /4")
        self.assert_refused("Rings", html, "RingsItem", "/4", "3 bases")

    def test_unknown_non_empty_group(self):
        html = edit_view(fixture_text("Gloves_str"), lambda v: v.__setitem__("harbinger", [{"Name": "x"}]))
        self.assert_refused("Gloves_str", html, "harbinger")
        # A legacy group every page carries empty is a surprise once it is not.
        html = edit_view(fixture_text("Gloves_str"), lambda v: v.__setitem__("delve", [{"Name": "x"}]))
        self.assert_refused("Gloves_str", html, "delve")
        # Control: an empty unknown group is not a surprise.
        html = edit_view(fixture_text("Gloves_str"), lambda v: v.__setitem__("harbinger", []))
        self.assertEqual(self.extract_pages({"Gloves_str": html}, "empty-group")[0], 0)

    def test_the_socketable_groups_of_1_0_1_are_dropped(self):
        groups = ("Rune", "SoulCore", "UniqueRune", "Idol", "AbyssalEye", "CongealedMist")

        def split(view):
            view.pop("socketable", None)
            for n, group in enumerate(groups, 1):
                view[group] = [{"Name": "x", "ModGenerationTypeID": "0"}] * n
        html = edit_view(fixture_text("Gloves_str"), split)
        code, _, err, out_dir = self.extract_pages({"Gloves_str": html}, "split")
        self.assertEqual(code, 0, err)
        page = json.loads((out_dir / "classes" / "gloves.json").read_text(encoding="utf-8"))["pages"][0]
        self.assertEqual(page["ignored"], dict({g: n for n, g in enumerate(groups, 1)}, corrupted=2))
        # Control: a seventh nobody named still stops the run.
        html = edit_view(html, lambda v: v.__setitem__("Talisman", [{"Name": "x", "ModGenerationTypeID": "0"}]))
        self.assert_refused("Gloves_str", html, "'Talisman'", "neither kept nor known")

    def test_jewel_page_for_another_jewel(self):
        html = edit_view(fixture_text("Ruby"), lambda v: v["baseitem"].__setitem__("Code", "Emerald"))
        self.assert_refused("Ruby", html, "Emerald")

    def test_empty_cache_says_fetch_first(self):
        cache = self.tmp / "empty-cache"
        cache.mkdir()
        code, _, err = run(["extract", "--cache", str(cache), "--out", str(self.tmp / "x")])
        self.assertEqual(code, 1)
        self.assertIn("fetch", err)
        self.assertFalse((self.tmp / "x").exists())


# --------------------------------------------------------------------------
# BlankRows: the listed row a page shows without its text

RADIUS = TABLE[:2] + (poe2db._jewels("Jewels", "Jewel", ("Time-Lost_Emerald", "Time-Lost_Diamond", "Time-Lost_Ruby")),)
RELOAD_TEXT = "Lanterns in Radius also grant <span class='mod-value'>(5\u20147)</span>% increased Winding speed"


def reload_row(text=RELOAD_TEXT, **changes):
    return dict({"Name": "of Reloading", "Level": "1", "ModGenerationTypeID": "2",
                 "ModFamilyList": ["CrossbowReloadSpeed"], "DropChance": 1, "str": text,
                 "fossil_no": ["attack", "speed"], "spawn_no": ["dex_radius_jewel", "default"],
                 "hover": "?s=invented"}, **changes)


class BlankRows(Poe2dbTestCase):
    def extract_jewels(self, name, emerald=(), diamond=(), ruby=()):
        """Three radius jewels, each the Ruby fixture with the rows given added to `normal`."""
        pages = {}
        for slug, rows in (("Time-Lost_Emerald", emerald), ("Time-Lost_Diamond", diamond), ("Time-Lost_Ruby", ruby)):
            def change(view, slug=slug, rows=rows):
                view["baseitem"]["Code"] = slug.replace("_", " ")
                view["normal"] += rows
            pages[slug] = edit_view(fixture_text("Ruby"), change)
        cache = make_cache(self.tmp / ("cache-" + name), pages)
        out_dir = self.tmp / name
        code, out, err = run(["extract", "--cache", str(cache), "--out", str(out_dir)], table=RADIUS)
        return code, out, err, out_dir

    def reload(self, out_dir):
        data = json.loads((out_dir / "classes" / "jewels.json").read_text(encoding="utf-8"))
        return next(m for m in data["mods"] if m["family"] == ["CrossbowReloadSpeed"])

    def assert_stops(self, name, *words, **pages):
        code, _, err, out_dir = self.extract_jewels(name, **pages)
        self.assertEqual(code, 1, name)
        for word in words:
            self.assertIn(word, err)
        self.assertFalse(out_dir.exists())

    def test_the_listed_row_borrows_its_sisters_text(self):
        code, out, err, out_dir = self.extract_jewels("borrowed", [reload_row("")], [reload_row()])
        self.assertEqual(code, 0, err)
        self.assertIn("Time-Lost_Emerald normal row 3: no displayed line; its text is taken from the same row on "
                      "Time-Lost_Diamond", out)
        got = self.reload(out_dir)
        self.assertEqual(got["lines"], ["Lanterns in Radius also grant #% increased Winding speed"])
        self.assertEqual(sorted(got["tiers"]), ["time-lost-diamond", "time-lost-emerald"])
        self.assertEqual(got["tiers"]["time-lost-emerald"], got["tiers"]["time-lost-diamond"])
        # The same data as when the page shows the row itself.
        code, _, err, whole = self.extract_jewels("whole", [reload_row()], [reload_row()])
        self.assertEqual(code, 0, err)
        self.assertEqual(tree(whole), tree(out_dir))
        # Two sisters with one text are one answer.
        code, _, err, _ = self.extract_jewels("two-alike", [reload_row("")], [reload_row()], [reload_row()])
        self.assertEqual(code, 0, err)

    def test_the_text_back_is_said(self):
        code, out, err, _ = self.extract_jewels("back", [reload_row()], [reload_row()])
        self.assertEqual(code, 0, err)
        self.assertIn("Time-Lost_Emerald normal row 3: the text is back", out)
        self.assertNotIn("is taken from", out)

    def test_no_sister_row_stops_the_run(self):
        words = ("Time-Lost_Emerald normal row 3", "no displayed line", "no other Jewels page")
        self.assert_stops("alone", *words, emerald=[reload_row("")])
        # A sister as blank as the row gives no text.
        self.assert_stops("both-blank", *words, emerald=[reload_row("")], diamond=[reload_row("")])

    def test_two_sister_texts_stop_the_run(self):
        self.assert_stops("two-texts", "Time-Lost_Emerald normal row 3", "2 different texts",
                          emerald=[reload_row("")], diamond=[reload_row()],
                          ruby=[reload_row(RELOAD_TEXT.replace("(5", "(6"))])

    def test_a_sister_that_differs_in_one_field_is_no_sister(self):
        for n, change in enumerate(({"Name": "of Winding"}, {"Level": "2"}, {"ModGenerationTypeID": "1"},
                                    {"ModFamilyList": ["WindingSpeed"]}, {"DropChance": 2}, {"fossil_no": ["attack"]},
                                    {"spawn_no": ["dexjewel", "default"]}, {"hover": "?s=other"}, {"extra": 1})):
            with self.subTest(change):
                self.assert_stops("differs%d" % n, "no other Jewels page",
                                  emerald=[reload_row("")], diamond=[reload_row(**change)])

    def test_a_blank_row_that_is_not_listed_stops_as_before(self):
        # On another page, and on the listed page under another name, level or family.
        self.assert_stops("page", "Time-Lost_Diamond normal row 3: no displayed line",
                          emerald=[reload_row()], diamond=[reload_row("")])
        for n, change in enumerate(({"Name": "of Winding"}, {"Level": "2"}, {"ModFamilyList": ["WindingSpeed"]})):
            with self.subTest(change):
                self.assert_stops("unlisted%d" % n, "Time-Lost_Emerald normal row 3: no displayed line",
                                  emerald=[reload_row("", **change)], diamond=[reload_row(**change)])

    def test_the_list_is_the_one_row(self):
        self.assertEqual([tuple(row) for row in poe2db.BLANK_ROWS],
                         [("Time-Lost_Emerald", "normal", "of Reloading", 1, ("CrossbowReloadSpeed",))])


# --------------------------------------------------------------------------
# CheckData: the rules the files are held to

class CheckData(Poe2dbTestCase):
    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        try:
            cache = make_cache(Path(tmp.name) / "cache")
            files = poe2db.extract(cache, Path(tmp.name) / "out", out=io.StringIO(), table=TABLE, lists=())
        finally:
            tmp.cleanup()
        cls.gloves = files["classes/gloves.json"]
        cls.jewels = files["classes/jewels.json"]
        cls.files = files

    def broken(self, change, data=None):
        data = copy.deepcopy(data or self.gloves)
        change(data)
        return poe2db.check_data(data, TABLE[0] if data["class"] == "Gloves" else None)

    def test_clean_file_passes(self):
        self.assertEqual(poe2db.check_data(self.gloves, TABLE[0]), [])
        self.assertEqual(poe2db.check_data(self.jewels, TABLE[2]), [])

    def test_digit_in_a_template_is_refused(self):
        problems = self.broken(lambda d: d["mods"][0]["lines"].__setitem__(0, "5% increased Glimmer Ward"))
        self.assertTrue(any("digit" in p for p in problems), problems)
        self.assertTrue(self.broken(lambda d: d["essences"][0]["lines"].__setitem__(0, "+2 to Moth Skills")))
        self.assertTrue(self.broken(lambda d: d["bases"][0]["implicits"][0]["lines"].__setitem__(0, "<b>#</b>")))
        self.assertTrue(self.broken(lambda d: d["mods"][0]["lines"].__setitem__(0, "radius [#]")))

    def test_values_that_differ_from_the_hash_count_are_refused(self):
        problems = self.broken(lambda d: d["mods"][0]["tiers"]["str"][0]["values"].append([1, 2]))
        self.assertTrue(any("values for" in p for p in problems), problems)
        self.assertTrue(self.broken(lambda d: d["essences"][0]["values"].clear()))
        self.assertTrue(self.broken(lambda d: d["mods"][0]["tiers"]["str"][0].__setitem__("values", [[1]])))

    def test_tier_gap_is_refused(self):
        problems = self.broken(lambda d: d["mods"][0]["tiers"]["str"][2].__setitem__("tier", 4))
        self.assertTrue(any("without gaps" in p for p in problems), problems)
        self.assertTrue(self.broken(lambda d: d["mods"][0]["tiers"]["str"].reverse()))

    def test_dangling_match_is_refused(self):
        def dangle(d):
            d["essences"][0]["matches"]["str"]["mod"] = "prefix-no-such-mod"
        problems = self.broken(dangle)
        self.assertTrue(any("names no mod" in p for p in problems), problems)
        # A tier the mod does not have in that variant dangles too.
        def no_tier(d):
            d["essences"][0]["matches"]["str"]["tier"] = 9
        self.assertTrue(self.broken(no_tier))

    def test_check_refuses_a_match_with_unequal_values(self):
        def other_values(d):
            vigour = [e for e in d["essences"] if e["name"] == "Lesser Essence of Vigour"][0]
            self.assertEqual(vigour["matches"]["str"], {"mod": "prefix-to-maximum-vigour", "tier": 2})
            vigour["values"] = [[30, 40]]
        problems = self.broken(other_values)
        self.assertTrue(any("whose values are not the entry's" in p for p in problems), problems)
        # Control: the shipped files, the Celestial Alloy's included, pass.
        self.assertEqual(poe2db.check(poe2db.DEFAULT_DATA, out=io.StringIO()), [])

    def test_check_holds_the_catalyst_tags(self):
        rings = self.files["classes/rings.json"]
        self.assertEqual(poe2db.check_data(rings, TABLE[1]), [])
        for value in (["lightning", "fire"], ["fire", "fire"], ["damage"], "fire", None, [3]):
            with self.subTest(value):
                problems = self.broken(lambda d: d["mods"][0].__setitem__("tags", value), rings)
                self.assertTrue(any("tags" in p for p in problems), problems)
        # A missing key, and a key where none belongs.
        self.assertTrue(self.broken(lambda d: d["mods"][0].pop("tags"), rings))
        self.assertTrue(self.broken(lambda d: d["mods"][0].__setitem__("tags", ["fire"])))

    def test_other_breaks_are_refused(self):
        self.assertTrue(self.broken(lambda d: d["pages"][0].__setitem__("fetched", "yesterday")))
        self.assertTrue(self.broken(lambda d: d["pages"][0]["weights"].__setitem__("normal", "maybe")))
        self.assertTrue(self.broken(lambda d: d["pages"][0].__setitem__("unused_bases", -1)))
        self.assertTrue(self.broken(lambda d: d["pages"][0]["placeholders"].__setitem__("normal", 7)))
        self.assertTrue(self.broken(lambda d: d["mods"][1].__setitem__("id", d["mods"][0]["id"])))
        self.assertTrue(self.broken(lambda d: d["mods"].reverse()))
        self.assertTrue(self.broken(lambda d: d["mods"][0].__setitem__("kind", "implicit")))
        self.assertTrue(self.broken(lambda d: d["essences"][0].__setitem__("variants", ["dex"])))
        self.assertTrue(self.broken(lambda d: d["bases"][0].__setitem__("variant", "dex")))
        self.assertTrue(self.broken(lambda d: d.__setitem__("code", "Glove")))
        self.assertTrue(self.broken(lambda d: d.__setitem__("extra", 1)))

    def test_check_command_reports_each_problem(self):
        out_dir = self.tmp / "data"
        for name, data in self.files.items():
            path = out_dir / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(poe2db.dumps(data), encoding="utf-8", newline="\n")
        code, out, err = run(["check", "--data", str(out_dir)])
        self.assertEqual(code, 0, out + err)
        # A checkout with CRLF line endings is the same content.
        crlf = (out_dir / "classes" / "rings.json")
        crlf.write_bytes(crlf.read_bytes().replace(b"\n", b"\r\n"))
        self.assertEqual(run(["check", "--data", str(out_dir)])[0], 0)
        broken = copy.deepcopy(self.gloves)
        broken["mods"][0]["lines"][0] = "5% increased Glimmer Ward"
        (out_dir / "classes" / "gloves.json").write_text(poe2db.dumps(broken), encoding="utf-8", newline="\n")
        (out_dir / "classes" / "jewels.json").unlink()
        code, out, _ = run(["check", "--data", str(out_dir)])
        self.assertEqual(code, 1)
        self.assertIn("classes/gloves.json", out)
        self.assertIn("digit", out)
        self.assertIn("classes/jewels.json: missing", out)
        # A hand-reformatted file is not what extract writes.
        (out_dir / "classes" / "gloves.json").write_text(json.dumps(self.gloves, indent=4) + "\n",
                                                          encoding="utf-8")
        self.assertIn("not written as extract writes it", run(["check", "--data", str(out_dir)])[1])
        shutil.rmtree(out_dir)
        code, out, _ = run(["check", "--data", str(out_dir)])
        self.assertEqual(code, 1)
        self.assertIn("extract", out)


# --------------------------------------------------------------------------
# Path of Exile 2 1.0: what its pages hold that the earlier ones did not

def with_bloodmarks(html, count=2):
    """`html` with the row group 1.0 added to most class pages, holding `count` invented rows."""
    return edit_view(html, lambda v: v.__setitem__("bloodmark", [
        {"Name": "", "Level": "1", "ModGenerationTypeID": "3", "ModFamilyList": ["InventedMark"],
         "str": "Invented mark %s" % "abc"[n]} for n in range(count)]))


def bloodforged_row(text, tags=("conquerors_lantern_mod",), family=("InventedForged",), **changes):
    """One row of a page's `bloodmark` group in the site's shape, its text and family invented."""
    return dict({"Name": "of Embers", "Level": "65", "ModGenerationTypeID": "2", "ModFamilyList": list(family),
                 "DropChance": 1, "str": text, "fossil_no": list(tags), "spawn_no": ["ring", "default"],
                 "mod_no": [], "adds_no": [], "mod_fossil_item": [], "hover": ""}, **changes)


def with_bloodforged(html, *rows):
    return edit_view(html, lambda v: v.__setitem__("bloodmark", list(rows)))


GRANTS = "Grants Skill: Ember Dance"
FLARE = "<span class='mod-value'>(15<span class=\"ndash\">\u2014</span>20)</span>% increased Flare<br/>Flares linger"
# A value span that holds a keyword link instead of a number, as one Belts row has it.
KEYWORD = ("Memory of <span class='mod-value'><span class=\"KeywordPopups\" data-hover=\"?s=x\">Moth's Memory"
           "</span></span>")

# The shield class of the table before 1.0 split it in three.
SHIELDS_BEFORE_1_0 = poe2db._armour("Shields", "Shield", "Shields", ("str", "str_dex", "str_int"))


def with_unused_base(html):
    """The Rings page with one of its three bases marked as poe2db marks an unused one."""
    changed = html.replace(">Moth Loop</a>", ">[DNT-UNUSED] Moth Loop</a>")
    assert changed != html
    return changed


class Baseline(Poe2dbTestCase):
    """What the tool did with 1.0's pages before it knew them, by the old constants."""

    def test_bloodmark_group_is_refused_baseline(self):
        html = with_bloodmarks(fixture_text("Rings"))
        # The old constants: neither a kept group nor a known ignored one.
        with mock.patch.multiple(poe2db, KEPT_GROUPS=tuple(g for g in poe2db.KEPT_GROUPS if g != "bloodmark"),
                                 IGNORED_GROUPS=poe2db.IGNORED_GROUPS - {"bloodmark"}):
            code, _, err, out_dir = self.extract_pages({"Rings": html})
        self.assertEqual(code, 1)
        self.assertIn("'bloodmark' holds 2 rows", err)
        self.assertFalse(out_dir.exists())

    def test_unused_base_fails_the_data_check_baseline(self):
        # A mark no name starts with: nothing is dropped, as before.
        with mock.patch.object(poe2db, "UNUSED_MARK", "\0"):
            code, _, err, out_dir = self.extract_pages({"Rings": with_unused_base(fixture_text("Rings"))})
        self.assertEqual(code, 1)
        self.assertIn("'[DNT-UNUSED] Moth Loop' is not plain text", err)
        self.assertFalse(out_dir.exists())

    def test_shields_are_one_class_of_three_pages_baseline(self):
        self.assertEqual(SHIELDS_BEFORE_1_0.code, "Shield")
        self.assertEqual([p.slug for p in SHIELDS_BEFORE_1_0.pages],
                         ["Shields_str", "Shields_str_dex", "Shields_str_int"])


class Release10(Poe2dbTestCase):
    """What it does with them now."""

    def rings(self, html, name="out"):
        code, out, err, out_dir = self.extract_pages({"Rings": html}, name)
        self.assertEqual(code, 0, err)
        self.assertEqual(run(["check", "--data", str(out_dir)])[0], 0)
        return json.loads((out_dir / "classes" / "rings.json").read_text(encoding="utf-8")), out

    def test_unused_bases_are_dropped(self):
        plain, _ = self.rings(fixture_text("Rings"), "plain")
        self.assertEqual((plain["pages"][0]["unused_bases"], len(plain["bases"])), (0, 3))
        data, out = self.rings(with_unused_base(fixture_text("Rings")), "unused")
        self.assertEqual([b["name"] for b in data["bases"]], ["Copper Circle", "Lantern Band"])
        self.assertEqual(data["pages"][0]["unused_bases"], 1)
        self.assertIn("Rings: 2 bases", out)
        self.assertIn("1 unused bases dropped", out)
        # Control: any other bracketed name is still a surprise, not dropped.
        html = fixture_text("Rings").replace(">Moth Loop</a>", ">[Other] Moth Loop</a>")
        code, _, err, _ = self.extract_pages({"Rings": html}, "other")
        self.assertEqual(code, 1)
        self.assertIn("[Other] Moth Loop", err)

    def test_placeholder_rows_are_counted_per_page(self):
        def placeholders(view):
            for row in view["normal"][:2]:
                row["DropChance"] = "1"
        html = edit_view(fixture_text("Gloves_str"), placeholders)
        code, out, err, out_dir = self.extract_pages({"Gloves_str": html})
        self.assertEqual(code, 0, err)
        gloves, jewels = (json.loads((out_dir / "classes" / name).read_text(encoding="utf-8"))
                          for name in ("gloves.json", "jewels.json"))
        weights = {(v, m["section"]): [] for v in ("str", "int") for m in gloves["mods"]}
        for m in gloves["mods"]:
            for variant, tiers in m["tiers"].items():
                weights[(variant, m["section"])] += [tier["weight"] for tier in tiers]
        str_page, int_page = gloves["pages"]
        self.assertEqual(str_page["placeholders"], {"normal": 2, "desecrated": weights[("str", "desecrated")].count(1)})
        self.assertGreater(str_page["placeholders"]["desecrated"], 0)
        # A mixed page still carries real weights, so the label alone does not tell.
        self.assertEqual(str_page["weights"]["normal"], "spawn")
        self.assertGreater(max(weights[("str", "normal")]), 1)
        # Controls: the other page has none, and a row with no weight at all is not a placeholder.
        self.assertEqual(int_page["placeholders"], {"normal": 0, "desecrated": 0})
        rows = [tier["weight"] for m in jewels["mods"] if m["section"] == "desecrated"
                for tier in m["tiers"]["ruby"]]
        self.assertIn(None, rows)
        self.assertEqual(jewels["pages"][0]["placeholders"]["desecrated"], rows.count(1))
        self.assertIn("2 ordinary-pool placeholder rows", out)


# --------------------------------------------------------------------------
# Bloodforged: the modifiers a forged Bloodmark leaves

class Bloodforged(Poe2dbTestCase):
    def extracted(self, pages, name="out"):
        code, out, err, out_dir = self.extract_pages(pages, name)
        self.assertEqual(code, 0, err)
        self.assertEqual(run(["check", "--data", str(out_dir)])[0], 0)
        return {f: json.loads((out_dir / "classes" / (f + ".json")).read_text(encoding="utf-8"))
                for f in ("gloves", "rings", "jewels")}, out

    def test_bloodforged_rows_are_kept_per_class(self):
        plain, _ = self.extracted({}, "plain")
        rows = [bloodforged_row(GRANTS, family=()), bloodforged_row(FLARE)]
        marked, out = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), *rows)}, "marked")
        self.assertEqual(marked["rings"]["bloodforged"], [
            {"id": "bloodforged-suffix-increased-flare", "kind": "suffix", "name": "of Embers", "ilvl": 65,
             "family": ["InventedForged"], "lines": ["#% increased Flare", "Flares linger"], "values": [[15, 20]],
             "tags": ["conquerors_lantern_mod"], "variants": ["all"]},
            {"id": "bloodforged-suffix-grants-skill-ember-dance", "kind": "suffix", "name": "of Embers",
             "ilvl": 65, "family": [], "lines": [GRANTS], "values": [], "tags": ["conquerors_lantern_mod"],
             "variants": ["all"]}])
        self.assertIn("2 Bloodforged", out)
        self.assertNotIn("bloodmark", marked["rings"]["pages"][0]["ignored"])
        # Controls: nothing else of that file moved, and the other classes have none.
        self.assertEqual(dict(marked["rings"], bloodforged=[]), plain["rings"])
        self.assertEqual((marked["gloves"], marked["jewels"]), (plain["gloves"], plain["jewels"]))

    def test_a_bloodforged_row_keeps_its_faction_tags(self):
        both = ["conquerors_moth_mod", "gem", "conquerors_lantern_mod"]
        rows = [bloodforged_row(GRANTS, tags=both), bloodforged_row(FLARE, tags=["fire", "conquerors_moth_mod"])]
        data, _ = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), *rows)})
        # The faction tags only, sorted; the other mod tags are no faction's.
        self.assertEqual([m["tags"] for m in data["rings"]["bloodforged"]],
                         [["conquerors_moth_mod"], ["conquerors_lantern_mod", "conquerors_moth_mod"]])
        # A row that names no faction is not what the group is known to hold.
        for n, tags in enumerate((["gem"], [], None)):
            html = with_bloodforged(fixture_text("Rings"), bloodforged_row(GRANTS, tags=tags or (), fossil_no=tags))
            code, _, err, out_dir = self.extract_pages({"Rings": html}, "no-faction-%d" % n)
            self.assertEqual(code, 1)
            self.assertIn("Rings bloodmark row 1", err)
            self.assertFalse(out_dir.exists())

    def test_a_keyword_inside_a_value_reads_as_text(self):
        data, _ = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), bloodforged_row(KEYWORD))})
        kept = data["rings"]["bloodforged"][0]
        self.assertEqual((kept["lines"], kept["values"]), (["Memory of Moth's Memory"], []))
        # Controls: a value that is neither a number nor a keyword still stops the run,
        # words outside a keyword link and a keyword beside a digit among them.
        for shown in ("none", "(3?)", "", '<span class="KeywordPopups">Moth</span> 3?'):
            with self.subTest(shown), self.assertRaises(ValueError):
                poe2db.mod_text("Memory of <span class='mod-value'>%s</span>" % shown)
        self.assertEqual(poe2db.mod_text("<span class='mod-value'>+(2-3)</span> to Moths"),
                         (["+# to Moths"], [[2, 3]]))

    def test_keyword_markup_in_a_bloodforged_line_shows_its_word(self):
        # A keyword poe2db did not turn into a link, as the Slam row on the maces pages has it.
        rows = [bloodforged_row("[Flares] <span class='mod-value'>(1-2)</span> times"),
                bloodforged_row("+5 to [MothWing|Moth Wings]")]
        data, _ = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), *rows)})
        self.assertEqual([m["lines"] for m in data["rings"]["bloodforged"]], [["+# to Moth Wings"], ["Flares # times"]])
        # Controls: brackets around anything else, and in any other group, still stop the run.
        for n, (group, text) in enumerate((("bloodmark", "Flares [5]"), ("normal", "[Flares] linger"))):
            html = edit_view(fixture_text("Rings"), lambda v: v.setdefault(group, []).append(bloodforged_row(text)))
            code, _, err, out_dir = self.extract_pages({"Rings": html}, "brackets-%d" % n)
            self.assertEqual(code, 1)
            self.assertIn("holds a digit, `[` or markup", err)
            self.assertFalse(out_dir.exists())

    def test_a_bloodforged_weight_is_never_written(self):
        rows = [bloodforged_row(GRANTS), bloodforged_row(FLARE, DropChance=500)]
        data, _ = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), *rows)})
        kept = data["rings"]["bloodforged"]
        self.assertEqual(len(kept), 2)
        for mod in kept:
            self.assertNotIn("weight", mod)
        self.assertNotIn("500", json.dumps(kept))
        # The check refuses a file that gained one.
        kept[0]["weight"] = 1
        self.assertTrue(any("bloodforged 0: keys" in p for p in poe2db.check_data(data["rings"], TABLE[1])))

    def test_bloodforged_rows_alike_on_several_variants_are_one_modifier(self):
        alike, other = bloodforged_row(GRANTS), bloodforged_row(FLARE)
        data, _ = self.extracted({"Gloves_str": with_bloodforged(fixture_text("Gloves_str"), other, alike, alike),
                                  "Gloves_int": with_bloodforged(fixture_text("Gloves_int"), alike)})
        self.assertEqual([(m["lines"][0], m["variants"]) for m in data["gloves"]["bloodforged"]],
                         [("#% increased Flare", ["str"]), (GRANTS, ["str", "int"])])

    def test_a_bloodmark_group_with_a_prefix_or_another_level_stops_the_run(self):
        good = bloodforged_row(GRANTS)
        for n, (change, word) in enumerate((({"ModGenerationTypeID": "1"}, "prefix"), ({"Level": "64"}, "64"),
                                            ({"ModGenerationTypeID": "3"}, "generation type"))):
            with self.subTest(word):
                html = with_bloodforged(fixture_text("Rings"), good, bloodforged_row(FLARE, **change))
                code, _, err, out_dir = self.extract_pages({"Rings": html}, "bad-%d" % n)
                self.assertEqual(code, 1)
                self.assertIn("Rings bloodmark row 2", err)
                self.assertIn(word, err)
                self.assertFalse(out_dir.exists())
        # Control: the same page with both rows as the group has them extracts.
        self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), good, bloodforged_row(FLARE))}, "good")

    def test_the_check_holds_the_bloodforged_rules(self):
        rows = [bloodforged_row(GRANTS), bloodforged_row(FLARE)]
        data, _ = self.extracted({"Rings": with_bloodforged(fixture_text("Rings"), *rows)})
        rings = data["rings"]
        self.assertEqual(poe2db.check_data(rings, TABLE[1]), [])
        for field, value in (("kind", "prefix"), ("ilvl", 64), ("tags", []), ("tags", ["gem"]), ("values", []),
                             ("variants", ["str"]), ("name", ""), ("lines", ["5% increased Flare"]),
                             ("id", rings["bloodforged"][1]["id"]), ("id", rings["mods"][0]["id"])):
            with self.subTest(field=field, value=value):
                broken = copy.deepcopy(rings)
                broken["bloodforged"][0][field] = value
                self.assertTrue(poe2db.check_data(broken, TABLE[1]))
        reversed_list = dict(rings, bloodforged=rings["bloodforged"][::-1])
        self.assertTrue(any("not sorted" in p for p in poe2db.check_data(reversed_list, TABLE[1])))


# --------------------------------------------------------------------------
# Catalogue: the item names on the list pages

LISTS = (poe2db.ListPage("Stackable_Currency", "StackableCurrencyItem"), poe2db.ListPage("Omen", "OmenItem"))


def list_page(tabs):
    """A list page in the site's shape: `tabs` maps a tab id to (link class, invented names)."""
    out = ["<!DOCTYPE html><html><body><div class='tab-content'>"]
    for tab_id, (cls, names) in tabs.items():
        out.append('<div id="%s" class="tab-pane fade"><div class="card"><h5 class="card-header">%s /%d </h5>'
                   '<div class="newItemPopup"><h5 class="card-header"><a href="About">About</a></h5></div>'
                   % (tab_id, tab_id, len(names)))
        for name in names:
            link = '<a class="%s" href="x">' % cls
            out.append('<div class="col"><div class="flex-shrink-0">%s<img src="x.webp" /></a></div>'
                       '<div class="flex-grow-1 ms-2">%s%s</a><div class="explicitMod">Invented effect text on '
                       '<a class="KeywordPopups" href="y">Glimmer</a></div></div></div>' % (link, link, name))
        out.append("</div></div>")
    return "\n".join(out + ["</div></body></html>"])


def list_pages():
    currency, omen = "item_currency StackableCurrency", "whiteitem Omen"
    return {
        "Stackable_Currency": list_page({
            "StackableCurrencyItem": (currency, ["Orb of Moths", "Lantern Orb", "Lantern Orb",
                                                 "[DNT-UNUSED] Dim Orb"]),
            "OilItem": (currency, ["Glimmer Oil"]),
            "Essence": (currency, ["Essence of Dusk"]),
            "CurrencyRef": ("PassiveSkills", ["Moth Passive"])}),
        "Omen": list_page({"OmenItem": (omen, ["Omen of Moths", "Orb of Moths"]),
                           "OmenRef": (omen, ["Omen of Elsewhere"])}),
    }


class Catalogue(Poe2dbTestCase):
    def test_catalogue_names_are_read_from_the_list_pages(self):
        code, out, err, out_dir = self.extract_pages(list_pages(), lists=LISTS)
        self.assertEqual(code, 0, err)
        raw = (out_dir / "catalogue-seen.json").read_bytes()
        seen = json.loads(raw)
        # Every item tab, sorted, each name once; no unused item, no name from
        # a reference tab, no keyword link and no effect text.
        self.assertEqual(seen["names"], ["Essence of Dusk", "Glimmer Oil", "Lantern Orb", "Omen of Moths",
                                         "Orb of Moths"])
        self.assertEqual(seen["pages"], [
            {"url": "https://poe2db.tw/us/Stackable_Currency", "fetched": "2026-10-28"},
            {"url": "https://poe2db.tw/us/Omen", "fetched": "2026-10-28"}])
        self.assertEqual(seen["fetched"], "2026-10-28")
        self.assertEqual(list(seen), poe2db.CATALOGUE_KEYS)
        self.assertEqual(raw.decode("utf-8"), poe2db.dumps(seen))
        self.assertIn("catalogue-seen.json: 5 names from 2 pages", out)
        # Control: the pages do carry what was left out.
        for word in ("Invented effect text", "Moth Passive", "Omen of Elsewhere", "[DNT-UNUSED] Dim Orb"):
            self.assertIn(word, "".join(list_pages().values()))

    def test_fetched_is_the_oldest_pages_date(self):
        pages = [(LISTS[0], "2026-12-19", ["B"]), (LISTS[1], "2026-12-17", ["A", "B"])]
        seen = poe2db.build_catalogue(pages)
        self.assertEqual((seen["fetched"], seen["names"]), ("2026-12-17", ["A", "B"]))
        self.assertEqual(poe2db.check_catalogue(seen, LISTS), [])

    def test_list_pages_are_fetched_after_the_class_pages(self):
        clock = FakeClock()
        site = FakeSite(clock)
        urls = [poe2db.page_url(page.slug) for page in LISTS]
        # The fake site answers from its fixtures; the pages' content is not read here.
        site.routes.update({url: "Rings.html" for url in urls})
        cache = self.tmp / "cache"
        code, _, err = run(["fetch", "--cache", str(cache)], fetcher=site, clock=clock, lists=LISTS)
        self.assertEqual(code, 0, err)
        self.assertEqual(site.urls(), [poe2db.ROBOTS_URL] + URLS + urls)
        self.assertEqual(clock.sleeps, [3.0] * 6)
        self.assertTrue((cache / "Omen.html").is_file())

    def test_a_list_page_it_does_not_know_writes_nothing(self):
        good = list_pages()
        cases = {
            "OmenItem": good["Omen"].replace('id="OmenItem"', 'id="Omens"'),
            "/3 but it lists 2": good["Omen"].replace("OmenItem /2", "OmenItem /3"),
            "links no item": good["Omen"].replace('class="whiteitem Omen"', 'class="other"'),
        }
        for n, (word, html) in enumerate(cases.items()):
            with self.subTest(word):
                self.assertNotEqual(html, good["Omen"])
                code, _, err, out_dir = self.extract_pages(dict(good, Omen=html), "bad%d" % n, LISTS)
                self.assertEqual(code, 1)
                self.assertIn("Omen: ", err)
                self.assertIn(word, err)
                self.assertFalse(out_dir.exists())
        # A list page that was never fetched is named, like a class page.
        code, _, err, _ = self.extract_pages({"Omen": good["Omen"]}, "unfetched", LISTS)
        self.assertEqual(code, 1)
        self.assertIn("no cached page for Stackable_Currency", err)

    def test_check_holds_the_catalogue_and_the_overrides(self):
        _, _, err, out_dir = self.extract_pages(list_pages(), lists=LISTS)
        path = out_dir / "catalogue-seen.json"
        good = json.loads(path.read_text(encoding="utf-8"))

        def check():
            code, out, _ = run(["check", "--data", str(out_dir)], lists=LISTS)
            return code, out
        self.assertEqual(check()[0], 0, err)

        def broken(change):
            data = copy.deepcopy(good)
            change(data)
            return poe2db.check_catalogue(data, LISTS)
        self.assertEqual(broken(lambda d: None), [])
        self.assertTrue(broken(lambda d: d["names"].reverse()))
        self.assertTrue(broken(lambda d: d["names"].append(d["names"][-1])))
        self.assertTrue(broken(lambda d: d["names"].append("[DNT-UNUSED] Zinc Orb")))
        self.assertTrue(broken(lambda d: d["names"].clear()))
        self.assertTrue(broken(lambda d: d["pages"].pop()))
        self.assertTrue(broken(lambda d: d["pages"][0].__setitem__("fetched", "yesterday")))
        self.assertTrue(broken(lambda d: d.__setitem__("fetched", "2026-10-29")))
        self.assertTrue(broken(lambda d: d.__setitem__("effects", {})))

        path.unlink()
        self.assertIn("catalogue-seen.json: missing", check()[1])
        path.write_text(json.dumps(good), encoding="utf-8")
        self.assertIn("catalogue-seen.json: not written as extract writes it", check()[1])
        path.write_text(poe2db.dumps(good), encoding="utf-8", newline="\n")
        # The overrides are optional and written by `weight_overrides import`:
        # their shape and its bytes are held here, whether a row fits the
        # class data is that tool's check.
        overrides = out_dir / "weight-overrides.json"
        row = {"class": "Rings", "variant": "all", "mod": "suffix-x", "tier": 1, "weight": 800,
               "source": "Craft of Exile 2", "url": "https://example.invalid", "read": "2026-12-17", "poe2db": 1}
        empty = {"schema": 1, "source_note": "a note", "rows": []}
        for data, code in ((empty, 0), (dict(empty, rows=[row]), 0), (dict(empty, rows=[dict(row, estimate=True)]), 0),
                           (dict(empty, rows=[{"class": "Rings"}]), 1), (dict(empty, rows=[dict(row, text="x")]), 1),
                           (dict(empty, rows=[dict(row, estimate=False)]), 1), (dict(empty, schema=2), 1),
                           ({"rows": []}, 1), (dict(empty, rows={}), 1), (dict(empty, rows=[1]), 1), ([], 1)):
            with self.subTest(data):
                overrides.write_text(poe2db.dumps(data), encoding="utf-8", newline="\n")
                self.assertEqual(check()[0], code)
        # A row over a real weight is held to the reviewed patch table and the class files as well.
        rings = json.loads((out_dir / "classes" / "rings.json").read_text(encoding="utf-8"))
        ring = next(m for m in rings["mods"] if m["section"] == "normal" and m["tiers"]["all"][0]["weight"] == 400)
        table = [{"patch": "9.1", "source": "invented notes", "url": None, "read": "2026-12-24",
                  "changes": [{"class": "Rings", "mods": [ring["id"]], "percent": 150}]}]
        real = dict(row, mod=ring["id"], weight=600, poe2db=400, patch="9.1")
        patched = {"schema": 1, "source_note": "a note", "patches": table, "rows": [real]}
        with mock.patch.object(weight_overrides, "PATCHES", table):
            for data, code in ((patched, 0), (dict(patched, rows=[dict(real, weight=601)]), 1),
                               (dict(patched, rows=[dict(real, tier=2)]), 1),
                               (dict(empty, rows=[dict(row, mod=ring["id"], weight=600, poe2db=400)]), 1)):
                with self.subTest(data):
                    overrides.write_text(poe2db.dumps(data), encoding="utf-8", newline="\n")
                    self.assertEqual(check()[0], code)
        overrides.write_text(poe2db.dumps(patched), encoding="utf-8", newline="\n")
        self.assertIn("'9.1' is not in the reviewed table", check()[1])
        for text, code in ((json.dumps(empty), 1), ("{", 1)):
            with self.subTest(text):
                overrides.write_text(text, encoding="utf-8")
                self.assertEqual(check()[0], code)


# --------------------------------------------------------------------------
# Diff: what changed between two data folders

class Diff(Poe2dbTestCase):
    def setUp(self):
        super().setUp()
        self.assertEqual(self.extract_pages(name="old")[0], 0)
        # An older folder: its pages predate the two counts, and its third
        # class is one the new folder does not have.
        for path in (self.tmp / "old" / "classes").glob("*.json"):
            data = json.loads(path.read_text(encoding="utf-8"))
            for page in data["pages"]:
                del page["unused_bases"], page["placeholders"]
            path.write_text(poe2db.dumps(data), encoding="utf-8")
        index = self.tmp / "old" / "index.json"
        index.write_text(index.read_text(encoding="utf-8").replace('"class": "Jewels"', '"class": "Old Jewels"'),
                         encoding="utf-8")

    def report(self, pages, *extra):
        code, _, err, _ = self.extract_pages(pages, "new")
        self.assertEqual(code, 0, err)
        code, out, err = run(["diff", str(self.tmp / "old"), str(self.tmp / "new"), *extra])
        self.assertEqual(code, 0, err)
        return out

    @staticmethod
    def section(report, name):
        return report.split("\n## %s\n\n" % name)[1].split("\n\n## ")[0].rstrip("\n").split("\n")

    def test_diff_lists_added_removed_and_side_flips(self):
        def change(view):
            for row in view["normal"]:
                if row["ModFamilyList"] == ["MaximumVigour"]:
                    row["str"] = row["str"].replace("to maximum", "to the maximum")  # reworded
                if row["Name"] == "Glowing":
                    row["str"] = row["str"].replace("(10", "(11")  # one tier's values
                    row["DropChance"] = "1"
                if "Lantern Skills" in row["str"]:
                    row["ModGenerationTypeID"] = "1"  # a suffix before
        html = edit_view(fixture_text("Gloves_str"), change)
        html = html.replace(">Tinplate Mitts</a>", ">Brass Mitts</a>")
        gloves = self.section(self.report({"Gloves_str": html}), "Gloves")
        # The int page keeps the old wording, so the old modifier is there still, without its str tiers.
        self.assertIn("- modifiers added: 1", gloves)
        self.assertIn("  - prefix `+# to the maximum Vigour`", gloves)
        self.assertIn("- side flips: 1", gloves)
        self.assertIn("  - prefix `+# to Level of all Lantern Skills`, before a suffix", gloves)
        self.assertIn("- tier changes: 1 values, 0 tiers added, 3 removed", gloves)
        self.assertIn("    - str: tier 1 (Glowing, ilvl 30): 10 to 12 -> 11 to 12; weight 500 -> 1", gloves)
        self.assertIn("    - str: old tier 1 (Stalwart, ilvl 40) removed: 15 to 19", gloves)
        self.assertIn("- bases added: 1: Brass Mitts (str)", gloves)
        self.assertIn("- bases removed: 1: Tinplate Mitts (str)", gloves)
        self.assertTrue(any(line.startswith("- placeholder rows, normal, str: 0 of ")
                            and " -> 1 of " in line for line in gloves), gloves)
        self.assertNotIn("- modifiers removed", "\n".join(gloves))

    def test_removed_modifiers_and_the_summary_table(self):
        html = edit_view(fixture_text("Rings"), lambda v: v["normal"].pop())
        out = self.report({"Rings": html})
        old = json.loads((self.tmp / "old" / "classes" / "rings.json").read_text(encoding="utf-8"))
        new = json.loads((self.tmp / "new" / "classes" / "rings.json").read_text(encoding="utf-8"))
        gone = {m["id"] for m in old["mods"]} - {m["id"] for m in new["mods"]}
        self.assertEqual(len(gone), 1)
        self.assertIn("- modifiers removed: 1", self.section(out, "Rings"))
        self.assertIn("| Rings | %d -> %d | 0 | 1 | 0 | 0 | 3 -> 3 | 0 | 0 | 0 of "
                      % (len(old["mods"]), len(new["mods"])), out)
        # Control: the class nothing happened to says so, apart from its placeholders.
        gloves = self.section(out, "Gloves")
        self.assertEqual([line for line in gloves if not line.startswith("- placeholder rows")], [])
        self.assertIn("fetched 2026-10-28; new pages from https://poe2db.tw, fetched 2026-10-28.", out)

    def test_diff_header_names_its_source(self):
        out = self.report(None)
        header = out.split("\n\n")[1]
        self.assertEqual(header, "Written by `py -3 -m tools.crafting_helper.poe2db diff`. Old pages from "
                                 "https://poe2db.tw, fetched 2026-10-28; new pages from https://poe2db.tw, "
                                 "fetched 2026-10-28.")
        # The site is read from the pages' own URLs, not written in: pages
        # from elsewhere name elsewhere.
        old, new = poe2db.load_data(self.tmp / "old"), poe2db.load_data(self.tmp / "new")
        for data in new.values():
            for page in data["pages"]:
                page["url"] = page["url"].replace("https://poe2db.tw", "https://mirror.example.invalid")
        moved = poe2db.diff_text(old, new).split("\n\n")[1]
        self.assertIn("Old pages from https://poe2db.tw, fetched", moved)
        self.assertIn("new pages from https://mirror.example.invalid, fetched", moved)

    def test_a_class_on_one_side_only(self):
        out = self.report(None)
        self.assertEqual(self.section(out, "Jewels")[0], "The class is new.")
        self.assertEqual(self.section(out, "Old Jewels")[0], "The class is gone.")
        self.assertIn("- bases added: 1: Ruby (ruby)", self.section(out, "Jewels"))
        self.assertIn("- bases removed: 1: Ruby (ruby)", self.section(out, "Old Jewels"))

    def test_out_writes_the_same_text_and_a_bad_folder_is_an_error(self):
        printed = self.report(None)
        target = self.tmp / "report.md"
        code, _, err = run(["diff", str(self.tmp / "old"), str(self.tmp / "new"), "--out", str(target)])
        self.assertEqual(code, 0, err)
        self.assertEqual(target.read_bytes().decode("utf-8"), printed)
        # The folders' own paths stay out of a report meant for the repository.
        self.assertNotIn(str(self.tmp), printed)
        code, _, err = run(["diff", str(self.tmp / "nowhere"), str(self.tmp / "new")])
        self.assertEqual(code, 1)
        self.assertIn("nowhere", err)

    def test_changed_classes_sets_fetch_dates_aside(self):
        # A re-read that changes no value changes no class, though diff's text
        # still lists each pool's placeholder share; one changed weight does.
        def wands(fetched, weight):
            return {"class": "Wands", "pages": [{"variant": "all", "url": "u", "fetched": fetched}],
                    "mods": [{"id": "prefix-a", "section": "normal", "kind": "prefix", "family": ["A"],
                              "lines": ["# a"], "tiers": {"all": [{"tier": 1, "name": "N", "ilvl": 1,
                                                                   "weight": weight, "values": [[1, 2]]}]}}],
                    "bases": [], "essences": [], "liquid": []}

        old = {"Wands": wands("2026-12-17", 1)}
        self.assertEqual(poe2db.changed_classes(old, {"Wands": wands("2026-12-18", 1)}), [])
        self.assertIn("placeholder rows", poe2db.diff_text(old, {"Wands": wands("2026-12-18", 1)}))
        self.assertEqual(poe2db.changed_classes(old, {"Wands": wands("2026-12-18", 800)}), ["Wands"])
        self.assertEqual(poe2db.changed_classes(old, {}), ["Wands"])


# --------------------------------------------------------------------------
# The real class table

class ClassTable(unittest.TestCase):
    def test_class_table_is_1_0(self):
        table = poe2db.CLASS_TABLE
        self.assertEqual(len(table), 28)
        self.assertEqual(sum(len(c.pages) for c in table), 56)
        self.assertEqual(len({p.slug for c in table for p in c.pages}), 56)
        names = [c.name for c in table]
        self.assertEqual(names[:7], ["Gloves", "Boots", "Helmets", "Body Armours", "Tower Shields",
                                     "Crest Shields", "Targes"])
        self.assertEqual(names[-3:], ["Amulets", "Rings", "Jewels"])
        by_name = {c.name: c for c in table}
        # The seven classes 1.0 added: one page each, under poe2db's own codes.
        for name, code, slug in (("Tower Shields", "TowerShield", "Tower_Shields"),
                                 ("Crest Shields", "CrestShield", "Crest_Shields"),
                                 ("Targes", "Targe", "Targes"),
                                 ("One Hand Swords", "One Hand Sword", "One_Hand_Swords"),
                                 ("Two Hand Swords", "Two Hand Sword", "Two_Hand_Swords"),
                                 ("Daggers", "Dagger", "Daggers"), ("Traps", "TrapTool", "Traps")):
            with self.subTest(name):
                self.assertEqual(by_name[name], poe2db.ItemClass(name, code, (poe2db.Page("all", slug),), False))
        # The class they replace is gone, pages included.
        self.assertNotIn(SHIELDS_BEFORE_1_0.name, by_name)
        self.assertFalse({p.slug for p in SHIELDS_BEFORE_1_0.pages} & {p.slug for c in table for p in c.pages})
        self.assertEqual([p.slug for p in by_name["Body Armours"].pages][-1], "Body_Armours_str_dex_int")
        self.assertEqual(by_name["Quarterstaves"].code, "Warstaff")
        self.assertEqual([p.variant for p in by_name["Rings"].pages], ["all"])
        self.assertEqual(by_name["Jewels"].pages[4], poe2db.Page("time-lost-ruby", "Time-Lost_Ruby"))
        self.assertTrue(by_name["Jewels"].jewel)
        self.assertEqual(poe2db.class_file(by_name["One Hand Maces"]), "classes/one-hand-maces.json")
        self.assertEqual(poe2db.build_index()["classes"][3],
                         {"class": "Body Armours", "file": "classes/body-armours.json",
                          "variants": ["str", "dex", "int", "str_dex", "str_int", "dex_int", "str_dex_int"]})

    def test_the_list_pages(self):
        self.assertEqual([p.slug for p in poe2db.LIST_PAGES],
                         ["Stackable_Currency", "Omen", "Catalysts", "Essence", "Liquid_Emotions"])
        slugs = {p.slug for c in poe2db.CLASS_TABLE for p in c.pages}
        self.assertFalse(slugs & {p.slug for p in poe2db.LIST_PAGES})

    def test_default_data_folder_is_the_apps(self):
        self.assertEqual(poe2db.DEFAULT_DATA, ROOT / "apps" / "crafting-helper" / "data")


if __name__ == "__main__":
    unittest.main()
