"""tools/crafting_helper/weight_overrides.py: Craft of Exile 2's weights imported for poe2db's placeholder tiers.

Every case runs on a small data folder and small research files written here,
in a temporary directory: two classes (Rings and Amulets), a few modifiers each,
some tiers holding poe2db's placeholder weight 1 and some a real weight. The
values are invented; no case reads the local research files or the shipped
data, and nothing touches the network.

Each rule keeps a negative control beside it: the row that is imported next to
the one that is not, the file that passes `check` next to the one changed to
fail it.

`Patched` holds the one exception to "never over a real poe2db weight": a tier
a game patch changed and poe2db did not follow. Its rows name two entries of
the tool's own reviewed table (Rings' fire damage and life regeneration), so
the case fails if that table loses them.
"""
import contextlib
import copy
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db, weight_overrides  # noqa: E402
from tools.force_rmtree import force_rmtree  # noqa: E402

URL = "https://example.invalid/craft"


def tier(number: int, weight) -> dict:
    return {"tier": number, "name": "T%d" % number, "ilvl": 90 - 10 * number, "weight": weight,
            "values": [[number, number + 1]]}


def mod(mod_id: str, variant_tiers: dict, section: str = "normal") -> dict:
    return {"id": mod_id, "section": section, "kind": mod_id.split("-")[0], "family": [mod_id],
            "lines": ["# %s" % mod_id], "tiers": variant_tiers}


# Rings: cast speed is placeholders only; life is real throughout; crit has
# a real 500 (so a flat 500 elsewhere is no estimate). Amulets: cast speed and
# crit are placeholders, life has one placeholder tier beside a real one.
# Rings' fire damage and life regeneration hold the real weights patch 1.0.1
# changed; Amulets' fire damage is as real, and no patch lists it.
CLASSES = {
    "Rings": [
        mod("suffix-cast-speed", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("prefix-life", {"all": [tier(1, 1000), tier(2, 1000)]}),
        mod("suffix-crit", {"all": [tier(1, 500)]}),
        mod("prefix-increased-fire-damage", {"all": [tier(1, 500), tier(2, 500)]}),
        mod("suffix-life-regeneration-per-second", {"all": [tier(1, 1000)]}),
        mod("suffix-desecrated-thing", {"all": [tier(1, 1)]}, section="desecrated"),
    ],
    "Amulets": [
        mod("suffix-cast-speed", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("suffix-crit", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("prefix-life", {"all": [tier(1, 1), tier(2, 800)]}),
        mod("prefix-increased-fire-damage", {"all": [tier(1, 500)]}),
    ],
}


def research_row(name: str, mod_id: str, number: int, value, reason=None, **extra) -> dict:
    row = {"mod_id": mod_id, "class": name, "variant": "all", "tier": number, "side": mod_id.split("-")[0],
           "required_level": 50, "text": "never imported", "poe2db_weight": 1, "coe2_weight": value,
           "reason": reason}
    row.update(extra)
    return row


def research(rows: list, version: str = "Beta 0.7, data patch 1.0.0.5.2") -> dict:
    return {"source": "Craft of Exile 2 (beta)", "url": URL, "site_version": version, "fetched": "2026-12-17",
            "rows": rows}


GOOD_ROWS = [
    research_row("Rings", "suffix-cast-speed", 1, 800),
    research_row("Rings", "suffix-cast-speed", 2, 1000),
    research_row("Amulets", "suffix-cast-speed", 2, 500),
    research_row("Amulets", "suffix-cast-speed", 1, 500),
    research_row("Amulets", "suffix-crit", 1, 500),
    research_row("Amulets", "suffix-crit", 2, 500),
    research_row("Amulets", "prefix-life", 1, 1200),
]


class WeightOverridesTestCase(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="ch-weight-overrides-"))
        self.addCleanup(force_rmtree, self.tmp)
        self.data = self.tmp / "data"
        (self.data / "classes").mkdir(parents=True)
        index = {"classes": []}
        for name, mods in CLASSES.items():
            file = "classes/%s.json" % name.lower()
            index["classes"].append({"class": name, "file": file})
            (self.data / file).write_text(json.dumps({"class": name, "mods": mods}), encoding="utf-8")
        (self.data / poe2db.DATA_INDEX).write_text(json.dumps(index), encoding="utf-8")

    def write(self, name: str, content: dict) -> Path:
        path = self.tmp / name
        path.write_text(json.dumps(content), encoding="utf-8")
        return path

    def run_tool(self, *argv) -> tuple[int, str]:
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = weight_overrides.main([*argv, "--data", str(self.data)])
        return code, out.getvalue()

    def import_rows(self, rows: list, version: str | None = None) -> tuple[int, str]:
        content = research(rows) if version is None else research(rows, version)
        return self.run_tool("import", str(self.write("research.json", content)))

    @property
    def shipped(self) -> Path:
        return self.data / poe2db.OVERRIDES_FILE

    def rows(self) -> list[dict]:
        return json.loads(self.shipped.read_text(encoding="utf-8"))["rows"]


class Import(WeightOverridesTestCase):
    def test_import_writes_the_same_file_twice(self):
        code, out = self.import_rows(GOOD_ROWS)
        self.assertEqual(code, 0, out)
        first = self.shipped.read_bytes()
        code, out = self.import_rows(list(reversed(GOOD_ROWS)))
        self.assertEqual(code, 0, out)
        self.assertEqual(self.shipped.read_bytes(), first)
        self.assertNotIn(b"\r\n", first)
        rows = self.rows()
        self.assertEqual(len(rows), len(GOOD_ROWS))
        self.assertEqual(rows, sorted(rows, key=lambda r: (r["class"], r["variant"], r["mod"], r["tier"])))
        # Both values stay; only the weight rows are copied, never the text.
        ring = next(r for r in rows if r["class"] == "Rings" and r["tier"] == 1)
        self.assertEqual(ring, {"class": "Rings", "variant": "all", "mod": "suffix-cast-speed", "tier": 1,
                                "weight": 800, "source": "Craft of Exile 2", "url": URL, "read": "2026-12-17",
                                "poe2db": 1})
        self.assertNotIn("never imported", self.shipped.read_text(encoding="utf-8"))
        note = json.loads(self.shipped.read_text(encoding="utf-8"))["source_note"]
        self.assertIn("data patch 1.0.0.5.2", note)
        self.assertIn("community-gathered", note)
        # What it writes passes both checks.
        self.assertEqual(self.run_tool("check"), (0, "%s: clean\n" % self.shipped))
        self.assertEqual(poe2db.check_overrides(json.loads(self.shipped.read_text(encoding="utf-8"))), [])

    def test_a_row_without_a_craft_of_exile_value_is_not_imported(self):
        rows = GOOD_ROWS[:2] + [
            research_row("Amulets", "suffix-cast-speed", 1, None, reason="the site shows no weight"),
            research_row("Amulets", "suffix-cast-speed", 2, 1),
            research_row("Amulets", "suffix-crit", 1, 600, reason="hidden on the site"),
            research_row("Amulets", "suffix-crit", 2, "600"),
        ]
        code, out = self.import_rows(rows)
        self.assertEqual(code, 0, out)
        self.assertIn("4 without a usable value left out", out)
        self.assertEqual([(r["class"], r["tier"]) for r in self.rows()], [("Rings", 1), ("Rings", 2)])
        self.assertIn("4 looked-up rows had no usable value", json.loads(self.shipped.read_text("utf-8"))["source_note"])

    def test_a_row_that_does_not_fit_the_data_stops_the_import(self):
        self.assertEqual(self.import_rows(GOOD_ROWS)[0], 0)
        before = self.shipped.read_bytes()
        misfits = [
            (research_row("Rings", "prefix-life", 1, 1500), "not its placeholder"),  # a real weight
            (research_row("Rings", "suffix-no-such", 1, 800), "no such tier"),
            (research_row("Rings", "suffix-cast-speed", 9, 800), "no such tier"),
            (research_row("Rings", "suffix-desecrated-thing", 1, 800), "no such tier"),  # not the ordinary pool
            (research_row("Amulets", "suffix-cast-speed", 1, 800, poe2db_weight=500), "poe2db_weight"),
            (research_row("Rings", "suffix-cast-speed", 1, 900), "given twice"),
        ]
        for row, why in misfits:
            with self.subTest(why=why, row=row["mod_id"]):
                code, out = self.import_rows(GOOD_ROWS + [row])
                self.assertEqual(code, 1, out)
                self.assertIn(why, out)
                self.assertIn("nothing written", out)
                self.assertEqual(self.shipped.read_bytes(), before)
        # Every misfit is printed, not the first alone.
        code, out = self.import_rows(GOOD_ROWS + [row for row, _ in misfits])
        self.assertEqual(code, 1)
        self.assertIn("%d misfit(s)" % len(misfits), out)

    def test_a_site_version_that_is_not_1_0_is_refused(self):
        for version in ("Beta 0.7, data patch 0.5.5.5", "data patch 10.1", "1.0.0.5.2", ""):
            with self.subTest(version=version):
                code, out = self.import_rows(GOOD_ROWS, version)
                self.assertEqual(code, 1, out)
                self.assertIn("names no 1.0 data patch", out)
                self.assertFalse(self.shipped.exists())
        for version in ("data patch 1.0.0.5.2", "Beta 0.7, data patch 1.0", "data patch 1.0.1"):
            with self.subTest(version=version):
                self.assertEqual(self.import_rows(GOOD_ROWS, version)[0], 0)

    def test_flat_500_without_a_poe2db_500_in_another_pool_is_an_estimate(self):
        self.assertEqual(self.import_rows(GOOD_ROWS)[0], 0)
        flagged = {(r["class"], r["mod"], r["tier"]) for r in self.rows() if r.get("estimate")}
        # Amulets' cast speed: 500 on every tier, and poe2db weighs cast
        # speed 500 nowhere: flagged. Amulets' crit: 500 on every tier, but
        # the rings weigh crit 500 on poe2db: not flagged. Rings' cast speed
        # is not flat; Amulets' life has one looked-up tier, not 500.
        self.assertEqual(flagged, {("Amulets", "suffix-cast-speed", 1), ("Amulets", "suffix-cast-speed", 2)})
        self.assertTrue(all(r["estimate"] is True for r in self.rows() if "estimate" in r))
        self.assertIn("2 of them, in 1 modifier entries, are flagged estimate",
                      json.loads(self.shipped.read_text("utf-8"))["source_note"])
        # One tier of the flat pair off 500: neither is flagged.
        rows = [r if (r["class"], r["mod_id"], r["tier"]) != ("Amulets", "suffix-cast-speed", 1)
                else research_row("Amulets", "suffix-cast-speed", 1, 400) for r in GOOD_ROWS]
        self.assertEqual(self.import_rows(rows)[0], 0)
        self.assertEqual([r for r in self.rows() if r.get("estimate")], [])


class Check(WeightOverridesTestCase):
    def setUp(self):
        super().setUp()
        self.assertEqual(self.import_rows(GOOD_ROWS)[0], 0)
        self.good = json.loads(self.shipped.read_text(encoding="utf-8"))

    def check_changed(self, change) -> tuple[int, str]:
        data = copy.deepcopy(self.good)
        change(data)
        self.shipped.write_text(poe2db.dumps(data), encoding="utf-8", newline="\n")
        return self.run_tool("check")

    def test_check_holds_each_row_to_the_import_rules(self):
        self.assertEqual(self.check_changed(lambda d: None)[0], 0)

        def row(d, name, mod_id, number):
            return next(r for r in d["rows"] if (r["class"], r["mod"], r["tier"]) == (name, mod_id, number))

        broken = {
            "not its placeholder": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(
                mod="prefix-life"),
            "no such tier": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(tier=7),
            "not a weight": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(weight=1),
            "not the placeholder": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(poe2db=500),
            "not an https address": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(url="http://x"),
            "not an ISO date": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(read="yesterday"),
            "estimate should be absent": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(estimate=True),
            "estimate should be true": lambda d: row(d, "Amulets", "suffix-cast-speed", 1).pop("estimate"),
            "its keys are": lambda d: row(d, "Rings", "suffix-cast-speed", 1).update(text="a line"),
            "given twice": lambda d: d["rows"].append(dict(row(d, "Rings", "suffix-cast-speed", 2))),
            "not sorted": lambda d: d["rows"].reverse(),
            "schema": lambda d: d.update(schema=2),
        }
        for why, change in broken.items():
            with self.subTest(why=why):
                code, out = self.check_changed(change)
                self.assertEqual(code, 1, out)
                self.assertIn(why, out)
        # The bytes import writes, and no others.
        self.shipped.write_text(json.dumps(self.good), encoding="utf-8")
        code, out = self.run_tool("check")
        self.assertEqual(code, 1)
        self.assertIn("not written as import writes it", out)

    def test_poe2db_check_holds_the_file_shape(self):
        self.assertEqual(poe2db.check_overrides(self.good), [])
        for change in (lambda d: d.pop("source_note"), lambda d: d.update(rows={}),
                       lambda d: d["rows"][0].update(text="a line"), lambda d: d["rows"][0].pop("poe2db"),
                       lambda d: d["rows"][0].update(estimate=False)):
            data = copy.deepcopy(self.good)
            change(data)
            self.assertTrue(poe2db.check_overrides(data), data)

    def test_a_file_without_patched_rows_holds_no_patch_and_the_same_words(self):
        self.assertEqual(list(self.good), ["schema", "source_note", "rows"])
        self.assertNotIn("patch", self.shipped.read_text(encoding="utf-8").replace("data patch", ""))


FIRE, REGEN = "prefix-increased-fire-damage", "suffix-life-regeneration-per-second"


def patched_row(mod_id: str, number: int, poe2db_weight, value, patch="1.0.1", name="Rings", **extra) -> dict:
    return research_row(name, mod_id, number, value, poe2db_weight=poe2db_weight, patch=patch, **extra)


PATCHED_ROWS = [patched_row(FIRE, 1, 500, 750), patched_row(FIRE, 2, 500, 750), patched_row(REGEN, 1, 1000, 800)]


class Patched(WeightOverridesTestCase):
    """A real poe2db weight is replaced only where the reviewed table backs the new one exactly."""

    def setUp(self):
        super().setUp()
        code, out = self.import_rows(GOOD_ROWS + PATCHED_ROWS)
        self.assertEqual(code, 0, out)
        self.good = json.loads(self.shipped.read_text(encoding="utf-8"))
        self.classes = poe2db.load_data(self.data)

    @staticmethod
    def row(data: dict, mod_id: str = FIRE, number: int = 1, name: str = "Rings") -> dict:
        return next(r for r in data["rows"] if (r["class"], r["mod"], r["tier"]) == (name, mod_id, number))

    def both(self, data: dict, classes: dict | None = None) -> tuple[list[str], list[str]]:
        """What `check` and `poe2db check` each say of `data`."""
        classes = classes or self.classes
        return (weight_overrides.check_file(data, poe2db.dumps(data), classes),
                poe2db.check_overrides(data, classes))

    def test_a_patch_row_replaces_a_stale_real_weight(self):
        self.assertEqual(list(self.good), ["schema", "source_note", "patches", "rows"])
        self.assertEqual(self.good["schema"], 1)
        self.assertEqual(self.good["patches"], weight_overrides.PATCHES)
        self.assertEqual(self.row(self.good),
                         {"class": "Rings", "variant": "all", "mod": FIRE, "tier": 1, "weight": 750,
                          "source": "Craft of Exile 2", "url": URL, "read": "2026-12-17", "poe2db": 500,
                          "patch": "1.0.1"})
        self.assertEqual(list(self.row(self.good))[-1], "patch")
        self.assertEqual((self.row(self.good, REGEN)["poe2db"], self.row(self.good, REGEN)["weight"]), (1000, 800))
        self.assertEqual(len(self.good["rows"]), len(GOOD_ROWS) + 3)
        # A row over a placeholder is as it was.
        self.assertNotIn("patch", self.row(self.good, "suffix-cast-speed"))
        self.assertIn("3 rows carry patch", self.good["source_note"])
        self.assertEqual(self.both(self.good), ([], []))
        self.assertEqual(self.run_tool("check"), (0, "%s: clean\n" % self.shipped))

    def test_a_real_weight_without_a_patch_is_still_refused(self):
        # The same change with nothing to back it, in the import and in both
        # checks of a file that holds it.
        before = self.shipped.read_bytes()
        code, out = self.import_rows(GOOD_ROWS + [research_row("Rings", FIRE, 1, 750, poe2db_weight=500)])
        self.assertEqual(code, 1, out)
        self.assertIn("not its placeholder", out)
        self.assertEqual(self.shipped.read_bytes(), before)
        data = copy.deepcopy(self.good)
        self.row(data).pop("patch")
        for problems in self.both(data):
            self.assertTrue(any("not the placeholder 1" in p and FIRE in p for p in problems), problems)

    def test_the_reviewed_table(self):
        self.assertEqual([(p["patch"], c["class"], sorted(c["mods"]), c["percent"])
                          for p in weight_overrides.PATCHES for c in p["changes"]],
                         [("1.0.1", "Rings", ["prefix-increased-chaos-damage", "prefix-increased-cold-damage",
                                              FIRE, "prefix-increased-lightning-damage"], 150),
                          ("1.0.1", "Rings", [REGEN], 80), ("1.0.1", "Amulets", [REGEN], 80)])
        for entry in weight_overrides.PATCHES:
            self.assertEqual(list(entry), ["patch", "source", "url", "read", "changes"])
            self.assertIn("Grinding Gear Games", entry["source"])
            self.assertTrue(entry["url"] is None or entry["url"].startswith("https://"))
            self.assertTrue(poe2db._is_iso_date(entry["read"]))
            for change in entry["changes"]:
                self.assertEqual(list(change), ["class", "mods", "percent"])

    def test_import_refuses_what_the_table_does_not_back(self):
        before = self.shipped.read_bytes()
        cases = {
            "not its placeholder": research_row("Rings", FIRE, 1, 750, poe2db_weight=500),  # no patch
            "'9.9' is not in the reviewed table": patched_row(FIRE, 1, 500, 750, patch="9.9"),
            "lists no change of": patched_row("prefix-life", 1, 1000, 1500),
            "lists no change of Amulets %s" % FIRE: patched_row(FIRE, 1, 500, 750, name="Amulets"),
            "is not poe2db's 500 changed to 150 percent": patched_row(FIRE, 1, 500, 751),
            "not the 400 the row says": patched_row(FIRE, 1, 400, 600),
            "no such tier": patched_row(FIRE, 9, 500, 750),
        }
        for why, row in cases.items():
            with self.subTest(why=why):
                code, out = self.import_rows(GOOD_ROWS + [row])
                self.assertEqual(code, 1, out)
                self.assertIn(why, out)
                self.assertIn(row["mod_id"], out)
                self.assertIn("nothing written", out)
                self.assertEqual(self.shipped.read_bytes(), before)
        # A patch over a placeholder replaces nothing real.
        table = copy.deepcopy(weight_overrides.PATCHES)
        table[0]["changes"][0]["mods"].append("suffix-cast-speed")
        with mock.patch.object(weight_overrides, "PATCHES", table):
            code, out = self.import_rows([patched_row("suffix-cast-speed", 1, 1, 2)])
        self.assertEqual(code, 1, out)
        self.assertIn("not a real weight", out)

    def test_a_patch_row_that_does_not_prove_its_change_is_refused(self):
        def aim(data, **values):
            self.row(data).update(values)

        def reorder(data):
            row = self.row(data)
            row["poe2db"] = row.pop("poe2db")

        cases = {
            "no patch": lambda d: self.row(d).pop("patch"),
            "an unknown patch": lambda d: aim(d, patch="9.9"),
            "a modifier the patch does not list": lambda d: aim(d, mod="prefix-life", poe2db=1000, weight=1500),
            "a class the patch does not list": lambda d: aim(d, **{"class": "Amulets"}),
            "a wrong weight": lambda d: aim(d, weight=751),
            "a stale weight poe2db never showed": lambda d: aim(d, poe2db=400, weight=600),
            "an estimate": lambda d: aim(d, estimate=True, patch=self.row(d).pop("patch")),
            "patch is not the last key": reorder,
            "a changed percent in the file": lambda d: d["patches"][0]["changes"][0].update(percent=151),
            "a change added in the file": lambda d: d["patches"][0]["changes"].append(
                {"class": "Rings", "mods": ["prefix-life"], "percent": 150}),
            "no patches list": lambda d: d.pop("patches"),
            "patches after rows": lambda d: d.update(patches=d.pop("patches")),
            "patches no row uses": lambda d: d.update(rows=[r for r in d["rows"] if "patch" not in r]),
        }
        for why, change in cases.items():
            with self.subTest(why=why):
                data = copy.deepcopy(self.good)
                change(data)
                data["rows"].sort(key=lambda r: (r["class"], r["variant"], r["mod"], r["tier"]))
                mine, extractors = self.both(data)
                self.assertTrue(mine, "weight_overrides check passed it")
                self.assertTrue(extractors, "poe2db check passed it")
        # Each misfit of a row names the row, in both.
        data = copy.deepcopy(self.good)
        self.row(data)["weight"] = 751
        for problems in self.both(data):
            self.assertEqual(len(problems), 1, problems)
            self.assertIn("Rings all %s T1" % FIRE, problems[0])
            self.assertIn("150 percent", problems[0])

    def test_a_patch_row_misfits_once_poe2db_moves(self):
        moved = copy.deepcopy(self.classes)
        fire = next(m for m in moved["Rings"]["mods"] if m["id"] == FIRE)
        fire["tiers"]["all"][0]["weight"] = 750
        for problems in self.both(self.good, moved):
            self.assertEqual(len(problems), 1, problems)
            self.assertIn("poe2db's weight for the tier is 750, not the 500 the row says", problems[0])
        # Control: the other tier, which did not move, still fits.
        self.assertNotIn("T2", problems[0])

    def test_a_change_of_100_percent_is_no_change(self):
        table = copy.deepcopy(weight_overrides.PATCHES)
        table[0]["changes"][0]["percent"] = 100
        with mock.patch.object(weight_overrides, "PATCHES", table):
            code, out = self.import_rows([patched_row(FIRE, 1, 500, 500)])
            self.assertEqual(code, 1, out)
            self.assertIn("100 percent, which changes nothing", out)
            data = copy.deepcopy(self.good)
            data["patches"] = table
            data["rows"] = [dict(self.row(data), weight=500)]
            for problems in self.both(data):
                self.assertTrue(any("100 percent" in p for p in problems), problems)
        # Control: at 110 the same row passes with 550.
        table[0]["changes"][0]["percent"] = 110
        with mock.patch.object(weight_overrides, "PATCHES", table):
            self.assertEqual(self.import_rows([patched_row(FIRE, 1, 500, 550)])[0], 0)

    def test_a_patched_row_is_never_an_estimate(self):
        # 500 on every tier, and poe2db weighs it 500 nowhere else: an
        # ordinary modifier read so is flagged, a patched one is not.
        table = copy.deepcopy(weight_overrides.PATCHES)
        table[0]["changes"][1]["percent"] = 50
        with mock.patch.object(weight_overrides, "PATCHES", table):
            code, out = self.import_rows(GOOD_ROWS + [patched_row(REGEN, 1, 1000, 500)])
            self.assertEqual(code, 0, out)
            self.assertEqual({r["mod"] for r in self.rows() if r.get("estimate")}, {"suffix-cast-speed"})
            self.assertEqual(self.run_tool("check")[0], 0)


if __name__ == "__main__":
    unittest.main()
