"""tools/crafting_helper/coe2_weights.py: poe2db's spawn weights beside Craft of Exile 2's, tier by tier.

Every case runs on small files written here, in a temporary directory outside
any checkout: a data folder in poe2db.py's shape (Rings, Gloves with two
armour variants, Jewels) and a snapshot folder in Craft of Exile 2's shape
(`coedata=` and `coelang=` script files and a hand-written `index.json`).
The values, names and lines are invented; no case reads the shipped data or
the real snapshot, the clock is injected, and nothing touches the network.

Each rule keeps a negative control beside it: the tier sorted one way next to
the tier sorted the other, the check that passes next to the one made to
fail.
"""
import ast
import contextlib
import copy
import datetime
import io
import json
import socket
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import coe2_weights, poe2db, weight_overrides  # noqa: E402
from tools.force_rmtree import force_rmtree  # noqa: E402
from tools.quest_tracker import poe2db as quest_poe2db  # noqa: E402

TODAY = datetime.date(2026, 12, 18)
PATCH = "1.0.0.5.2"
LINE = "#% increased Invented Stat"
AFFIX = "Inventor's"


def tier(number: int, weight, name: str, ilvl: int, values) -> dict:
    return {"tier": number, "name": name, "ilvl": ilvl, "weight": weight, "values": values}


def mod(mod_id: str, kind: str, variant_tiers: dict, section: str = "normal") -> dict:
    return {"id": mod_id, "section": section, "kind": kind, "family": [mod_id], "lines": [LINE + " " + mod_id],
            "tiers": variant_tiers}


# Our side. Rings: an equal tier, a differing one, poe2db only, the site only,
# a tier the site lacks, one it names twice alike, one it names twice with
# other ranges (settled). Gloves: the site only on str_dex, equal on dex.
# Jewels: neither site weighs the ruby's tier. One desecrated tier, never compared.
CLASSES = {
    "Rings": {
        "pages": [{"variant": "all", "url": "https://poe2db.tw/us/Rings", "fetched": "2026-12-17"}],
        "mods": [
            mod("prefix-life", "prefix", {"all": [tier(1, 1000, AFFIX, 50, [[10, 20]])]}),
            mod("prefix-mana", "prefix", {"all": [tier(1, 900, "Mana A", 40, [[5, 9]])]}),
            mod("suffix-speed", "suffix", {"all": [tier(1, 700, "Speed A", 30, [[1, 2]])]}),
            mod("suffix-cast", "suffix", {"all": [tier(1, 1, "Cast A", 60, [[3, 4]]),
                                                  tier(2, 1, "Cast B", 20, [[1, 2]])]}),
            mod("prefix-lost", "prefix", {"all": [tier(1, 400, "Lost A", 10, [[1, 1]])]}),
            mod("prefix-twin", "prefix", {"all": [tier(1, 300, "Twin A", 70, [[8, 8]])]}),
            mod("prefix-pair", "prefix", {"all": [tier(1, 600, "Pair A", 75, [[60, 56], [2, 2]])]}),
            mod("suffix-desecrated", "suffix", {"all": [tier(1, 1, "Dark A", 65, [[1, 3]])]},
                section="desecrated"),
        ],
    },
    "Gloves": {
        "pages": [{"variant": "dex", "url": "https://poe2db.tw/us/Gloves_dex", "fetched": "2026-12-17"},
                  {"variant": "str_dex", "url": "https://poe2db.tw/us/Gloves_str_dex", "fetched": "2026-12-17"}],
        "mods": [
            mod("prefix-armour", "prefix", {"dex": [tier(1, 1000, "Armour A", 50, [[10, 20]])],
                                            "str_dex": [tier(1, 1, "Armour A", 50, [[10, 20]])]}),
        ],
    },
    "Jewels": {
        "pages": [{"variant": "ruby", "url": "https://poe2db.tw/us/Ruby", "fetched": "2026-12-17"}],
        "mods": [mod("prefix-area", "prefix", {"ruby": [tier(1, 1, "Blasting", 1, [[4, 6]])]})],
    },
}

# The site's side. Labels are indices into the English list.
LABELS = ["Rings", "Gloves (DEX)", "Gloves (STR/DEX)", "Ruby", AFFIX, "Mana A", "Speed A", "Cast A", "Cast B",
          "Twin A", "Pair A", "Armour A", "Blasting", "Site-only stat text", "Fire A", "Fire B", "Regen A"]
CLASS_IDS = {"Rings": 1, "Gloves (DEX)": 2, "Gloves (STR/DEX)": 3, "Ruby": 4}


def site_mod(mid: int, label: str, group: int, level: int, ranges) -> dict:
    return {"id": mid, "key": "Key%d" % mid, "label": LABELS.index(label), "group": group, "minlvl": level,
            "maxlvl": 100, "stats": [{"index": mid, "label": LABELS.index("Site-only stat text"), "range": r}
                                     for r in ranges]}


SITE_MODS = [
    site_mod(10, AFFIX, 1, 50, [[10, 20]]),        # equal
    site_mod(11, "Mana A", 1, 40, [[5, 9]]),       # differ
    site_mod(12, "Speed A", 2, 30, [[1, 2]]),      # poe2db only: the site gives 1
    site_mod(13, "Cast A", 2, 60, [[3, 4]]),       # the site only
    site_mod(14, "Cast B", 2, 20, [[1, 2]]),       # the site only
    site_mod(15, "Twin A", 1, 70, [[8, 8]]),       # ambiguous: two alike
    site_mod(16, "Twin A", 1, 70, [[8, 8]]),
    site_mod(17, "Pair A", 1, 75, [[2, 2], [56, 60]]),  # settled by ranges: this one
    site_mod(18, "Pair A", 1, 75, [[99, 99]]),
    site_mod(20, "Armour A", 1, 50, [[10, 20]]),
    site_mod(30, "Blasting", 1, 1, [[4, 6]]),
    # Weighed only in `Patched`.
    site_mod(40, "Fire A", 1, 80, [[24, 28]]),
    site_mod(41, "Fire B", 1, 60, [[19, 23]]),
    site_mod(42, "Regen A", 2, 45, [[2, 3]]),
]
CLASSMODS = {
    "1": {"10": 1000, "11": 950, "12": 1, "13": 800, "14": 1200, "15": 300, "16": 300, "17": 600, "18": 50},
    "2": {"20": 1000},
    "3": {"20": 1000},
    "4": {"30": 1},
}


def site_data(classmods=None) -> dict:
    return {
        "classes": {"entries": [{"id": cid, "label": LABELS.index(name)} for name, cid in CLASS_IDS.items()]},
        "mods": {"entries": SITE_MODS},
        "modgroups": {"entries": [{"id": 1, "type": 1, "domain": 1}, {"id": 2, "type": 2, "domain": 1}]},
        "classmods": classmods if classmods is not None else CLASSMODS,
    }


def overrides_from(rows: list[list]) -> dict:
    return {"schema": 1, "source_note": "test", "rows": [
        {"class": c, "variant": v, "mod": m, "tier": t, "weight": w, "source": "Craft of Exile 2",
         "url": "https://beta.craftofexile.com/?game=poe2", "read": "2026-12-17", "poe2db": 1}
        for c, v, m, t, w in rows]}


# The site-only rows the data above should give, key and weight.
COE2_ONLY = [["Gloves", "str_dex", "prefix-armour", 1, 1000], ["Rings", "all", "suffix-cast", 1, 800],
             ["Rings", "all", "suffix-cast", 2, 1200]]


class Coe2WeightsTestCase(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="ch-coe2-weights-"))
        self.addCleanup(force_rmtree, self.tmp)
        self.assertIsNone(quest_poe2db.git_tree_of(self.tmp), "the temp folder sits inside a git checkout")
        self.data = self.tmp / "data"
        self.write_data(self.data, CLASSES)
        self.cache = self.tmp / "coe2-cache"
        self.write_site(site_data())
        self.report = self.tmp / "weight-comparison.md"
        self.research = self.tmp / "research.json"
        self.write_overrides(COE2_ONLY)

    @staticmethod
    def write_data(folder: Path, classes: dict):
        (folder / "classes").mkdir(parents=True, exist_ok=True)
        index = {"classes": []}
        for name, body in classes.items():
            file = "classes/%s.json" % name.lower()
            index["classes"].append({"class": name, "file": file})
            (folder / file).write_text(poe2db.dumps(dict(body, **{"class": name})), encoding="utf-8")
        (folder / poe2db.DATA_INDEX).write_text(poe2db.dumps(index), encoding="utf-8")

    def write_site(self, data: dict, status: int = 200):
        self.cache.mkdir(parents=True, exist_ok=True)
        base = "https://beta.craftofexile.com/json/poe2/%s/" % PATCH
        (self.cache / "data.json").write_text("coedata=" + json.dumps(data), encoding="utf-8")
        (self.cache / "english.json").write_text("coelang=" + json.dumps(LABELS) + ";", encoding="utf-8")
        index = {"patch": PATCH, "files": [
            {"name": "data.json", "url": base + "data.json?v=1", "fetched": "2026-12-18", "status": status},
            {"name": "english.json", "url": base + "localization/english.json?v=1", "fetched": "2026-12-18",
             "status": 200}]}
        (self.cache / "index.json").write_text(json.dumps(index), encoding="utf-8")

    def write_overrides(self, rows: list[list]):
        (self.data / poe2db.OVERRIDES_FILE).write_text(poe2db.dumps(overrides_from(rows)), encoding="utf-8")

    def compare(self, data=None) -> dict:
        out = io.StringIO()
        return coe2_weights.compare(self.cache, data or self.data, self.report, self.research,
                                    shipped_dir=self.data, today=lambda: TODAY, out=out)

    def run_tool(self, *argv) -> tuple[int, str]:
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = coe2_weights.main(list(argv), today=lambda: TODAY)
        return code, out.getvalue()

    def rows(self) -> dict[tuple, dict]:
        result = coe2_weights.compare_data(poe2db.load_data(self.data), coe2_weights.load_site(self.cache))
        return {(r["class"], r["variant"], r["mod"], r["tier"]): r for r in result["rows"]}

    def section(self, name: str) -> str:
        text = self.report.read_text(encoding="utf-8")
        return text.split("\n## %s\n" % name)[1].split("\n## ")[0]


class Sorting(Coe2WeightsTestCase):
    def test_one_site_only_takes_that_sites_weight(self):
        rows = self.rows()
        # poe2db shows its placeholder, the site a weight: the site's is taken.
        cast = rows[("Rings", "all", "suffix-cast", 1)]
        self.assertEqual((cast["category"], cast["poe2db"], cast["coe2"]), ("coe2-only", 1, 800))
        armour = rows[("Gloves", "str_dex", "prefix-armour", 1)]
        self.assertEqual(armour["category"], "coe2-only")
        # The same modifier on a variant poe2db weighs is agreement (the variant maps to its own class).
        self.assertEqual(rows[("Gloves", "dex", "prefix-armour", 1)]["category"], "equal")
        # poe2db weighs it, the site gives 1: poe2db's stays, and it is no discrepancy.
        speed = rows[("Rings", "all", "suffix-speed", 1)]
        self.assertEqual((speed["category"], speed["poe2db"], speed["coe2"]), ("poe2db-only", 700, 1))
        meta = self.compare()
        written = json.loads(self.research.read_text(encoding="utf-8"))
        self.assertEqual(written["site_version"], "data patch " + PATCH)
        self.assertEqual(written["fetched"], "2026-12-18")
        self.assertEqual(sorted([r["class"], r["variant"], r["mod_id"], r["tier"], r["coe2_weight"]]
                                for r in written["rows"]), COE2_ONLY)
        self.assertTrue(all(r["poe2db_weight"] == 1 and r["reason"] is None for r in written["rows"]))
        self.assertNotIn("suffix-speed", self.section("Discrepancies"))
        self.assertEqual(meta["counts"]["tiers"]["poe2db-only"], 1)
        self.assertEqual(meta["counts"]["coe2_only_rows"], 3)

    def test_both_real_and_equal_is_agreement(self):
        rows = self.rows()
        life = rows[("Rings", "all", "prefix-life", 1)]
        self.assertEqual((life["category"], life["poe2db"], life["coe2"]), ("equal", 1000, 1000))
        meta = self.compare()
        self.assertEqual(meta["counts"]["tiers"]["equal"], 3)
        self.assertNotIn("prefix-life", self.section("Discrepancies"))

    def test_both_real_and_different_is_a_discrepancy_and_poe2db_stays(self):
        before = (self.data / "classes" / "rings.json").read_bytes()
        rows = self.rows()
        mana = rows[("Rings", "all", "prefix-mana", 1)]
        self.assertEqual((mana["category"], mana["poe2db"], mana["coe2"]), ("differ", 900, 950))
        meta = self.compare()
        self.assertIn("| Rings | all | `prefix-mana` | 1 | differ | 900 | 950 |", self.section("Discrepancies"))
        self.assertEqual(meta["counts"]["tiers"]["differ"], 1)
        # Not imported, and the class data keeps poe2db's weight.
        self.assertNotIn("prefix-mana", self.research.read_text(encoding="utf-8"))
        self.assertEqual((self.data / "classes" / "rings.json").read_bytes(), before)
        # Negative control: the site agreeing makes it no discrepancy.
        classmods = copy.deepcopy(CLASSMODS)
        classmods["1"]["11"] = 900
        self.write_site(site_data(classmods))
        self.assertEqual(self.rows()[("Rings", "all", "prefix-mana", 1)]["category"], "equal")

    def test_neither_site_has_a_weight(self):
        rows = self.rows()
        area = rows[("Jewels", "ruby", "prefix-area", 1)]
        self.assertEqual((area["category"], area["poe2db"], area["coe2"]), ("neither", 1, 1))
        meta = self.compare()
        self.assertEqual(meta["counts"]["tiers"]["neither"], 1)
        self.assertNotIn("prefix-area", self.research.read_text(encoding="utf-8"))
        # Desecrated tiers are counted, never compared.
        self.assertNotIn(("Rings", "all", "suffix-desecrated", 1), rows)
        self.assertEqual(meta["counts"]["tiers"]["desecrated-not-compared"], 1)
        # Negative control: the site weighing it makes it the site's.
        classmods = copy.deepcopy(CLASSMODS)
        classmods["4"]["30"] = 250
        self.write_site(site_data(classmods))
        self.assertEqual(self.rows()[("Jewels", "ruby", "prefix-area", 1)]["category"], "coe2-only")

    def test_unmatched_and_ambiguous_tiers_are_reported(self):
        rows = self.rows()
        self.assertEqual(rows[("Rings", "all", "prefix-lost", 1)]["category"], "unmatched")
        twin = rows[("Rings", "all", "prefix-twin", 1)]
        self.assertEqual((twin["category"], twin["coe2"]), ("ambiguous", [300, 300]))
        # Negative control: two candidates whose ranges differ are settled by
        # them (each range and the list sorted), not called ambiguous.
        pair = rows[("Rings", "all", "prefix-pair", 1)]
        self.assertEqual((pair["category"], pair["coe2"]), ("equal", 600))
        meta = self.compare()
        found = self.section("Discrepancies")
        self.assertIn("| Rings | all | `prefix-lost` | 1 | unmatched | 400 | none |", found)
        self.assertIn("| Rings | all | `prefix-twin` | 1 | ambiguous | 300 | 300 or 300 |", found)
        self.assertNotIn("prefix-pair", found)
        self.assertEqual((meta["counts"]["tiers"]["unmatched"], meta["counts"]["tiers"]["ambiguous"]), (1, 1))
        self.assertEqual(meta["counts"]["settled_by_ranges"], 1)
        # A single candidate whose ranges disagree is no match either.
        changed = copy.deepcopy(CLASSES)
        changed["Rings"]["mods"][0]["tiers"]["all"][0]["values"] = [[11, 21]]
        self.write_data(self.data, changed)
        self.assertEqual(self.rows()[("Rings", "all", "prefix-life", 1)]["category"], "unmatched")


class Report(Coe2WeightsTestCase):
    def test_report_holds_no_modifier_text(self):
        self.compare()
        text = self.report.read_text(encoding="utf-8")
        for heading in ("Sources", "Counts", "Discrepancies", "One site only", "How to rerun"):
            self.assertIn("\n## %s\n" % heading, text)
        # No line of ours, no affix name of either site, no label of the site's.
        self.assertNotIn("Invented Stat", text)
        for label in LABELS:
            if label not in CLASS_IDS and label not in ("Rings",):
                self.assertNotIn(label, text, label)
        # Ids, class names and numbers are there.
        self.assertIn("`prefix-mana`", text)
        self.assertIn("| Gloves | str_dex |", text)
        self.assertNotIn(str(self.tmp), text)
        block = coe2_weights.read_block(text)
        for key in ("poe2db_read", "coe2_read", "coe2_patch", "coe2_url", "counts", "digests", "pending"):
            self.assertIn(key, block)
        self.assertEqual(block["coe2_url"], "https://beta.craftofexile.com/?game=poe2")
        self.assertEqual(block["coe2_patch"], PATCH)
        self.assertIn("on 2026-12-18", text)
        # Written the same way twice.
        first = self.report.read_bytes()
        self.compare()
        self.assertEqual(self.report.read_bytes(), first)
        self.assertNotIn(b"\r\n", first)

    def test_unchanged_rows_keep_the_shipped_file(self):
        shipped = (self.data / poe2db.OVERRIDES_FILE).read_bytes()
        meta = self.compare()
        self.assertEqual(meta["pending"], {"poe2db_refresh": False, "overrides_import": False})
        self.assertEqual((self.data / poe2db.OVERRIDES_FILE).read_bytes(), shipped)
        self.assertIn("equals the shipped `weight-overrides.json`", self.section("One site only"))
        # Negative control: one weight moved on the site is an import to make,
        # and compare still writes nothing into the data folder.
        classmods = copy.deepcopy(CLASSMODS)
        classmods["1"]["13"] = 850
        self.write_site(site_data(classmods))
        meta = self.compare()
        self.assertEqual(meta["pending"], {"poe2db_refresh": False, "overrides_import": True})
        self.assertEqual((self.data / poe2db.OVERRIDES_FILE).read_bytes(), shipped)
        # A fresh poe2db folder with a changed value is a refresh to make; one
        # that differs only in its fetch dates is not.
        fresh = self.tmp / "fresh"
        redated = copy.deepcopy(CLASSES)
        for body in redated.values():
            for page in body["pages"]:
                page["fetched"] = "2026-12-18"
        self.write_data(fresh, redated)
        self.write_site(site_data())
        self.assertEqual(self.compare(fresh)["pending"]["poe2db_refresh"], False)
        redated["Rings"]["mods"][1]["tiers"]["all"][0]["weight"] = 901
        self.write_data(fresh, redated)
        self.assertEqual(self.compare(fresh)["pending"]["poe2db_refresh"], True)


class Check(Coe2WeightsTestCase):
    def test_check_fails_when_overrides_and_report_disagree(self):
        self.compare()
        code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 0, out)
        # One override weight off: both the digest and nothing else name it.
        self.write_overrides([r if r[2] != "suffix-cast" or r[3] != 2 else r[:4] + [1100] for r in COE2_ONLY])
        code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 1, out)
        self.assertIn("digests.coe2_only", out)
        self.assertNotIn("digests.poe2db_real", out)
        # A row fewer: the count is named too.
        self.write_overrides(COE2_ONLY[1:])
        code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 1, out)
        self.assertIn("counts.coe2_only_rows", out)
        # A poe2db weight moved under the report.
        self.write_overrides(COE2_ONLY)
        changed = copy.deepcopy(CLASSES)
        changed["Rings"]["mods"][0]["tiers"]["all"][0]["weight"] = 999
        self.write_data(self.data, changed)
        code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 1, out)
        self.assertIn("digests.poe2db_real", out)
        # A report whose pending flag is set fails even where the digests agree.
        self.write_data(self.data, CLASSES)
        text = self.report.read_text(encoding="utf-8").replace('"overrides_import": false',
                                                               '"overrides_import": true')
        self.report.write_text(text, encoding="utf-8")
        code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 1, out)
        self.assertIn("pending.overrides_import", out)


FIRE, REGEN = "prefix-increased-fire-damage", "suffix-life-regeneration-per-second"


class Patched(Coe2WeightsTestCase):
    """A difference a patch note backs exactly is `patched`; any other is still `differ`."""

    def setUp(self):
        super().setUp()
        classes = copy.deepcopy(CLASSES)
        classes["Rings"]["mods"] += [
            mod(FIRE, "prefix", {"all": [tier(1, 500, "Fire A", 80, [[24, 28]]),
                                         tier(2, 500, "Fire B", 60, [[19, 23]])]}),
            mod(REGEN, "suffix", {"all": [tier(1, 1000, "Regen A", 45, [[2, 3]])]}),
        ]
        self.write_data(self.data, classes)
        # Fire A is the patch's 150 percent; Fire B is off it; Regen A is the patch's 80 percent.
        self.classmods = copy.deepcopy(CLASSMODS)
        self.classmods["1"].update({"40": 750, "41": 600, "42": 800})
        self.write_site(site_data(self.classmods))

    def import_research(self) -> int:
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code = weight_overrides.main(["import", str(self.research), "--data", str(self.data)])
        self.assertEqual(code, 0, out.getvalue())
        return code

    def check(self) -> tuple[int, str]:
        return self.run_tool("check", "--data", str(self.data), "--report", str(self.report))

    def test_a_patch_backed_difference_is_its_own_category(self):
        rows = self.rows()
        fire = rows[("Rings", "all", FIRE, 1)]
        self.assertEqual((fire["category"], fire["poe2db"], fire["coe2"], fire["patch"]),
                         ("patched", 500, 750, "1.0.1"))
        self.assertEqual(rows[("Rings", "all", REGEN, 1)]["category"], "patched")
        # The same modifier at another weight, and a modifier no patch lists.
        for key in (("Rings", "all", FIRE, 2), ("Rings", "all", "prefix-mana", 1)):
            self.assertEqual(rows[key]["category"], "differ", key)
            self.assertNotIn("patch", rows[key])

    def test_patched_rows_are_counted_and_go_to_the_research_file(self):
        meta = self.compare()
        self.assertEqual((meta["counts"]["tiers"]["patched"], meta["counts"]["tiers"]["differ"]), (2, 2))
        self.assertEqual((meta["counts"]["patched_rows"], meta["counts"]["coe2_only_rows"]), (2, 3))
        self.assertIn("patched", meta["digests"])
        self.assertTrue(meta["pending"]["overrides_import"])
        found = {(r["mod_id"], r["tier"]): r for r in json.loads(self.research.read_text("utf-8"))["rows"]}
        self.assertEqual(len(found), 5)
        self.assertEqual((found[(FIRE, 1)]["poe2db_weight"], found[(FIRE, 1)]["coe2_weight"],
                          found[(FIRE, 1)]["patch"]), (500, 750, "1.0.1"))
        self.assertNotIn((FIRE, 2), found)
        self.assertNotIn("patch", found[("suffix-cast", 1)])
        # The report lists each patched tier apart from the discrepancies.
        self.assertIn("| Rings | all | `%s` | 1 | 1.0.1 | 500 | 750 |" % FIRE, self.section("Backed by a patch note"))
        self.assertNotIn("| Rings | all | `%s` | 1 |" % FIRE, self.section("Discrepancies"))
        self.assertIn("| Rings | all | `%s` | 2 | differ | 500 | 600 |" % FIRE, self.section("Discrepancies"))

    def test_check_holds_the_patched_rows(self):
        self.compare()
        self.import_research()
        self.assertEqual(self.compare()["pending"], {"poe2db_refresh": False, "overrides_import": False})
        self.assertEqual(self.check()[0], 0, self.check()[1])
        path = self.data / poe2db.OVERRIDES_FILE
        good = json.loads(path.read_text(encoding="utf-8"))
        # A patched row's weight moved, and a patched row lost: named as patched, the other digest clean.
        moved = copy.deepcopy(good)
        next(r for r in moved["rows"] if r.get("patch"))["weight"] = 751
        path.write_text(poe2db.dumps(moved), encoding="utf-8")
        code, out = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("digests.patched", out)
        self.assertNotIn("digests.coe2_only", out)
        lost = copy.deepcopy(good)
        lost["rows"].remove(next(r for r in lost["rows"] if r.get("patch")))
        path.write_text(poe2db.dumps(lost), encoding="utf-8")
        code, out = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("counts.patched_rows", out)
        self.assertIn("counts.tiers.patched", out)
        self.assertNotIn("counts.coe2_only_rows", out)

    def test_a_block_written_before_patched_rows_fails_with_a_message(self):
        self.compare()
        self.import_research()
        self.compare()
        text = self.report.read_text(encoding="utf-8")
        block = coe2_weights.read_block(text)
        del block["counts"]["patched_rows"], block["counts"]["tiers"]["patched"], block["digests"]["patched"]
        start, end = text.index("```json\n") + 8, text.rindex("\n```")
        self.report.write_text(text[:start] + json.dumps(block, indent=2) + text[end:], encoding="utf-8")
        code, out = self.check()
        self.assertEqual(code, 1, out)
        self.assertIn("written before patched rows were compared; run `compare` again", out)
        self.assertNotIn("Traceback", out)


class Offline(Coe2WeightsTestCase):
    def test_cache_inside_a_checkout_is_refused(self):
        inside = ROOT / "tests" / "fixtures" / "crafting_helper" / "never-created-coe2-cache"
        code, out = self.run_tool("compare", "--cache", str(inside), "--data", str(self.data),
                                  "--report", str(self.report), "--research-out", str(self.research))
        self.assertEqual(code, 1, out)
        self.assertIn("inside the git checkout", out)
        self.assertFalse(inside.exists())
        self.assertFalse(self.report.exists())
        # The research file is refused there too.
        target = ROOT / "tests" / "fixtures" / "crafting_helper" / "never-created-research.json"
        code, out = self.run_tool("compare", "--cache", str(self.cache), "--data", str(self.data),
                                  "--report", str(self.report), "--research-out", str(target))
        self.assertEqual(code, 1, out)
        self.assertFalse(target.exists())
        # Negative control: both outside a checkout.
        code, out = self.run_tool("compare", "--cache", str(self.cache), "--data", str(self.data),
                                  "--report", str(self.report), "--research-out", str(self.research))
        self.assertEqual(code, 0, out)
        self.assertTrue(self.research.exists())

    def test_module_makes_no_network_request(self):
        tree = ast.parse(Path(coe2_weights.__file__).read_text(encoding="utf-8"))
        imported = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                imported |= {alias.name for alias in node.names}
            elif isinstance(node, ast.ImportFrom):
                imported.add(node.module or "")
        network = {"socket", "ssl", "http", "urllib", "requests", "ftplib", "smtplib", "asyncio"}
        self.assertEqual({name for name in imported if name.split(".")[0] in network}, set())
        self.assertNotIn("fetch", coe2_weights.build_parser().format_help())

        def refuse(*args, **kwargs):
            raise AssertionError("coe2_weights opened a connection")

        with mock.patch.object(socket, "socket", refuse), mock.patch.object(socket, "create_connection", refuse):
            self.compare()
            code, out = self.run_tool("check", "--data", str(self.data), "--report", str(self.report))
        self.assertEqual(code, 0, out)
        # Negative control: the patch does stop a connection.
        with mock.patch.object(socket, "create_connection", refuse):
            with self.assertRaises(AssertionError):
                socket.create_connection(("example.invalid", 80))

    def test_a_snapshot_saved_without_http_200_is_refused(self):
        self.write_site(site_data(), status=403)
        code, out = self.run_tool("compare", "--cache", str(self.cache), "--data", str(self.data),
                                  "--report", str(self.report), "--research-out", str(self.research))
        self.assertEqual(code, 1, out)
        self.assertIn("403", out)
        self.assertFalse(self.report.exists())

    def test_default_cache_is_the_tools_own_folder(self):
        with mock.patch.dict("os.environ", {"LOCALAPPDATA": str(self.tmp)}):
            self.assertEqual(coe2_weights.default_cache_dir(),
                             self.tmp / "ExilePact2" / "crafting-helper" / "coe2-cache")


if __name__ == "__main__":
    unittest.main()
