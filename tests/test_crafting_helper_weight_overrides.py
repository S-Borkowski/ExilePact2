"""tools/crafting_helper/weight_overrides.py: Craft of Exile 2's weights imported for poe2db's placeholder tiers.

Every case runs on a small data folder and small research files written here,
in a temporary directory: two classes (Rings and Amulets), a few modifiers each,
some tiers holding poe2db's placeholder weight 1 and some a real weight. The
values are invented; no case reads the local research files or the shipped
data, and nothing touches the network.

Each rule keeps a negative control beside it: the row that is imported next to
the one that is not, the file that passes `check` next to the one changed to
fail it.
"""
import contextlib
import copy
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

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
CLASSES = {
    "Rings": [
        mod("suffix-cast-speed", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("prefix-life", {"all": [tier(1, 1000), tier(2, 1000)]}),
        mod("suffix-crit", {"all": [tier(1, 500)]}),
        mod("suffix-desecrated-thing", {"all": [tier(1, 1)]}, section="desecrated"),
    ],
    "Amulets": [
        mod("suffix-cast-speed", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("suffix-crit", {"all": [tier(1, 1), tier(2, 1)]}),
        mod("prefix-life", {"all": [tier(1, 1), tier(2, 800)]}),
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


if __name__ == "__main__":
    unittest.main()
