"""The crafting helper's shipped data: `apps/crafting-helper/data/` as `extract` wrote it from poe2db.tw.

`tests/test_crafting_helper_poe2db.py` holds the extractor to its rules on
synthetic pages; this module holds the files actually shipped to the same
rules, plus the facts about the real pages the milestone pins: the 28 item
classes of the class table and their variant counts, every page's source on
poe2db.tw with an ISO fetch date, the Gloves life prefix and the essence that
adds it, the jewels' weights and liquid emotions, the 26 classes with
Bloodforged modifiers, and that every currency the helper's catalogue names
is on poe2db's item lists. Each rule keeps a negative control beside it: the
same file with one defect fails the check.

When a refresh changes the site's content, `extract` rewrites these files and
the facts below may move; a fact that moved is a change to review, not a test
to loosen.
"""
import copy
import datetime
import json
import re
import sys
import unittest
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import poe2db, price_ids, trade_stats, weight_overrides  # noqa: E402

DATA = ROOT / "apps" / "crafting-helper" / "data"
# The catalogue the app shows, as ch-app writes it for the pages' tests.
CATALOGUE = ROOT / "apps" / "crafting-helper" / "fixtures" / "catalogue.json"


def _read(path: Path) -> tuple[str, dict]:
    # A Windows checkout with core.autocrlf turns LF into CRLF; the content is
    # what is pinned, not the checkout's line endings.
    text = path.read_bytes().decode("utf-8").replace("\r\n", "\n")
    return text, json.loads(text)


class ShippedData(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index_text, cls.index = _read(DATA / poe2db.DATA_INDEX)
        cls.texts: dict[str, str] = {}
        cls.files: dict[str, dict] = {}
        for entry in cls.index["classes"]:
            cls.texts[entry["class"]], cls.files[entry["class"]] = _read(DATA / entry["file"])

    def test_the_check_command_passes(self):
        self.assertEqual(poe2db.check_dir(DATA), [])

    def test_index_is_the_class_table(self):
        self.assertEqual(poe2db.check_index(self.index), [])
        self.assertEqual(self.index, poe2db.build_index())
        self.assertIn("CC BY-NC-SA 3.0", self.index["source_note"])
        self.assertEqual(len(self.index["classes"]), 28)
        counts = sorted(len(c["variants"]) for c in self.index["classes"] if len(c["variants"]) > 1)
        self.assertEqual(counts, [6, 6, 6, 7, 8])
        names = [c["class"] for c in self.index["classes"]]
        self.assertEqual(names[:5], ["Gloves", "Boots", "Helmets", "Body Armours", "Tower Shields"])
        self.assertEqual(names[-1], "Jewels")
        # Patch 1.0's split and its four new weapon classes.
        for name in ("Crest Shields", "Targes", "One Hand Swords", "Two Hand Swords", "Daggers", "Traps"):
            self.assertIn(name, names)
        self.assertNotIn("Shields", names)
        # The folder holds the files the index names, the item names of
        # poe2db's lists, the trade stat mapping (trade_stats.py writes it
        # beside them), the weight overrides (`weight_overrides import`
        # writes them), the base item ids of the catalogue (`price_ids
        # extract` writes them), and nothing else.
        on_disk = sorted(p.relative_to(DATA).as_posix() for p in DATA.rglob("*") if p.is_file())
        self.assertEqual(on_disk, sorted([poe2db.DATA_INDEX, poe2db.CATALOGUE_FILE, poe2db.OVERRIDES_FILE,
                                          trade_stats.DATA_FILE, price_ids.DATA_FILE]
                                         + [c["file"] for c in self.index["classes"]]))

    def test_every_catalogue_name_is_on_poe2db(self):
        # No route may name an item that no longer exists: every name of the
        # app's catalogue is on poe2db's item lists as fetched.
        _, seen = _read(DATA / poe2db.CATALOGUE_FILE)
        listed = set(seen["names"])
        _, catalogue = _read(CATALOGUE)
        names = [entry["name"] for group in catalogue for entry in group["entries"]]
        self.assertGreater(len(names), 100)
        self.assertEqual([name for name in names if name not in listed], [])
        # Controls: the lists do not hold just any name, and 1.0.0c's rename
        # shows they are the current ones.
        self.assertNotIn("Orb of No Such Thing", listed)
        self.assertIn("Sanguar Resin", listed)

    def test_every_class_file_passes_check_data(self):
        by_name = {c.name: c for c in poe2db.CLASS_TABLE}
        for name, data in self.files.items():
            with self.subTest(item_class=name):
                self.assertEqual(poe2db.check_data(data, by_name[name]), [])
                variants = [p["variant"] for p in data["pages"]]
                self.assertEqual(variants, [p.variant for p in by_name[name].pages])

    def test_every_page_is_a_poe2db_url_with_an_iso_fetch_date(self):
        for name, data in self.files.items():
            for page in data["pages"]:
                with self.subTest(item_class=name, variant=page["variant"]):
                    url = urllib.parse.urlsplit(page["url"])
                    self.assertEqual((url.scheme, url.netloc), ("https", "poe2db.tw"))
                    self.assertTrue(url.path.startswith("/us/"), page["url"])
                    self.assertEqual(datetime.date.fromisoformat(page["fetched"]).isoformat(), page["fetched"])

    def test_written_exactly_as_extract_writes_it(self):
        self.assertNotIn("\r", self.index_text)
        self.assertEqual(self.index_text, poe2db.dumps(self.index))
        for name, data in self.files.items():
            with self.subTest(item_class=name):
                self.assertNotIn("\r", self.texts[name])
                self.assertEqual(self.texts[name], poe2db.dumps(data))
        # Control: a hand-reformatted copy is not what extract writes.
        gloves = self.files["Gloves"]
        self.assertNotEqual(json.dumps(gloves, indent=4) + "\n", poe2db.dumps(gloves))

    def test_no_markup_or_digits_in_templates(self):
        for name, data in self.files.items():
            lines = [line for m in data["mods"] for line in m["lines"]]
            lines += [line for e in data["essences"] + data["liquid"] + data["bloodforged"] for line in e["lines"]]
            with self.subTest(item_class=name):
                self.assertTrue(lines)
                for line in lines:
                    self.assertIsNone(re.search(r"[\[<>0-9]", line), line)
                self.assertNotRegex(self.texts[name], r"data-hover|<span|<a |<br|class=")

    def test_weight_labels(self):
        # Desecrated rows never carry a real weight, and the normal rows of
        # every jewel page and of six of the seven 1.0 classes are all 1:
        # labelled, never shipped as spawn. poe2db weighs the seventh,
        # Daggers, since its fetch of 2026-12-24.
        unweighted = {"Jewels", "Tower Shields", "Crest Shields", "Targes", "One Hand Swords", "Two Hand Swords",
                      "Traps"}
        for name, data in self.files.items():
            for page in data["pages"]:
                with self.subTest(item_class=name, variant=page["variant"]):
                    self.assertIn(page["weights"]["desecrated"], ("not-established", "none"))
                    whole = name in unweighted or page["variant"] == "str_dex_int"
                    self.assertEqual(page["weights"]["normal"], "not-established" if whole else "spawn")
                    # A spawn page may still hold placeholder rows; the
                    # count it records is the rows' own.
                    rows = [tier["weight"] for m in data["mods"] if m["section"] == "normal"
                            for tier in m["tiers"].get(page["variant"], [])]
                    self.assertEqual(page["placeholders"]["normal"], rows.count(poe2db.PLACEHOLDER_WEIGHT))
                    self.assertEqual(whole, rows.count(poe2db.PLACEHOLDER_WEIGHT) == len(rows))
        sceptres = {p["weights"]["desecrated"] for p in self.files["Sceptres"]["pages"]}
        self.assertEqual(sceptres, {"none"})

    def test_gloves(self):
        gloves = self.files["Gloves"]
        self.assertEqual(sorted(p["variant"] for p in gloves["pages"]),
                         ["dex", "dex_int", "int", "str", "str_dex", "str_int"])
        self.assertEqual({(p["weights"]["normal"], p["weights"]["desecrated"]) for p in gloves["pages"]},
                         {("spawn", "not-established")})
        life = [m for m in gloves["mods"]
                if m["section"] == "normal" and m["kind"] == "prefix" and m["lines"] == ["+# to maximum Life"]]
        self.assertEqual(len(life), 1)
        tiers = life[0]["tiers"]["int"]
        self.assertEqual(len(tiers), 9)
        self.assertEqual((tiers[0]["tier"], tiers[0]["ilvl"]), (1, 60))
        self.assertEqual([t["tier"] for t in tiers], list(range(1, 10)))
        self.assertEqual([t["ilvl"] for t in tiers], sorted((t["ilvl"] for t in tiers), reverse=True))
        self.assertTrue(all(isinstance(t["weight"], int) and t["weight"] > 1 for t in tiers))
        body = [e for e in gloves["essences"] if e["name"] == "Lesser Essence of the Body"]
        self.assertEqual(len(body), 1)
        self.assertEqual(body[0]["matches"]["int"], {"mod": life[0]["id"], "tier": 7})
        self.assertEqual(tiers[6]["ilvl"], body[0]["ilvl"])
        self.assertEqual(tiers[6]["values"], body[0]["values"])
        self.assertEqual(gloves["liquid"], [])

    def test_jewels(self):
        jewels = self.files["Jewels"]
        self.assertEqual({p["weights"]["normal"] for p in jewels["pages"]}, {"not-established"})
        self.assertEqual(jewels["essences"], [])
        self.assertTrue(jewels["liquid"])
        self.assertEqual(len(jewels["bases"]), 8)
        mod_ids = {m["id"] for m in jewels["mods"]}
        matched = [v for e in jewels["liquid"] for v in e["matches"].values() if v is not None]
        self.assertTrue(matched)
        for match in matched:
            self.assertIn(match["mod"], mod_ids)

    def test_catalyst_tags_are_on_three_classes(self):
        # Every ordinary modifier of the classes a catalyst works on says
        # which of the thirteen tags it has, an empty list for none; no other
        # modifier and no other class has the key.
        counts = {}
        for name, data in self.files.items():
            normal = [m for m in data["mods"] if m["section"] == "normal"]
            other = [m for m in data["mods"] if m["section"] != "normal"]
            self.assertFalse(any("tags" in m for m in other), name)
            if name not in poe2db.TAGGED_CLASSES:
                self.assertFalse(any("tags" in m for m in normal), name)
                continue
            for m in normal:
                self.assertEqual(m["tags"], sorted(set(m["tags"]) & poe2db.CATALYST_TAGS), m["id"])
            counts[name] = (len(normal), sum(not m["tags"] for m in normal))
        self.assertEqual(counts, {"Amulets": (34, 7), "Rings": (31, 2), "Jewels": (316, 134)})
        # One modifier per kind of tag a ring's catalysts reach.
        rings = {m["id"]: m["tags"] for m in self.files["Rings"]["mods"] if m["section"] == "normal"}
        self.assertEqual(rings["prefix-to-maximum-life"], ["life"])
        self.assertEqual(rings["prefix-to-maximum-mana"], ["mana"])
        self.assertIn("cold", rings["suffix-to-cold-resistance"])
        # Negative control: a tag the thirteen do not hold fails the check.
        broken = copy.deepcopy(self.files["Rings"])
        next(m for m in broken["mods"] if m["section"] == "normal")["tags"] = ["gem"]
        item_class = next(c for c in poe2db.CLASS_TABLE if c.name == "Rings")
        self.assertEqual(poe2db.check_data(self.files["Rings"], item_class), [])
        self.assertTrue(poe2db.check_data(broken, item_class))

    def test_every_vial_class_lists_bloodforged_modifiers(self):
        # The classes the four Bloodvials work on, and no other, each on
        # every one of its pages: all but Jewels and Quivers since 1.0.1.
        vials = {"Bows", "Crossbows", "Daggers", "One Hand Maces", "One Hand Swords", "Quarterstaves", "Spears",
                 "Staves", "Talismans", "Traps", "Two Hand Maces", "Two Hand Swords", "Wands", "Body Armours",
                 "Boots", "Gloves", "Helmets", "Amulets", "Rings", "Belts", "Tower Shields", "Crest Shields",
                 "Targes", "Bucklers", "Foci", "Sceptres"}
        self.assertEqual(set(self.files) - vials, {"Jewels", "Quivers"})
        listed = {name: data["bloodforged"] for name, data in self.files.items()}
        self.assertEqual({name for name, mods in listed.items() if mods}, vials)
        for name in vials:
            with self.subTest(item_class=name):
                self.assertEqual({v for m in listed[name] for v in m["variants"]},
                                 {p["variant"] for p in self.files[name]["pages"]})
                for m in listed[name]:
                    self.assertEqual((m["kind"], m["name"], m["ilvl"]), ("suffix", "of Blood", 65))
                    self.assertNotIn("weight", m)
        # An amulet takes two vials, so its rows carry two factions' tags; a
        # belt takes one.
        self.assertEqual({t for m in listed["Amulets"] for t in m["tags"]},
                         {"conquerors_maraketh_mod", "conquerors_vampire_mod"})
        self.assertEqual({t for m in listed["Belts"] for t in m["tags"]}, {"conquerors_vampire_mod"})
        # The one the owner forged, and the Belts row whose value is a keyword.
        self.assertIn(["Grants Skill: Unleash"], [m["lines"] for m in listed["Amulets"]])
        self.assertIn(["Legacy of Mage's Legacy"], [m["lines"] for m in listed["Belts"]])
        self.assertFalse(any("bloodmark" in p["ignored"] for d in self.files.values() for p in d["pages"]))

    def test_the_check_refuses_a_bad_file(self):
        # Negative control: the shipped Gloves file with one defect at a time fails.
        gloves = self.files["Gloves"]
        item_class = poe2db.CLASS_TABLE[0]
        life = next(n for n, m in enumerate(gloves["mods"])
                    if m["section"] == "normal" and m["lines"] == ["+# to maximum Life"])

        def broken(change):
            data = copy.deepcopy(gloves)
            change(data)
            return poe2db.check_data(data, item_class)

        self.assertEqual(broken(lambda d: None), [])
        self.assertTrue(broken(lambda d: d["mods"][life]["lines"].__setitem__(0, "+5 to maximum Life")))
        self.assertTrue(broken(lambda d: d["mods"][life]["lines"].__setitem__(0, "<span>#</span>")))
        self.assertTrue(broken(lambda d: d["mods"][life]["tiers"]["int"].pop(0)))
        self.assertTrue(broken(lambda d: d["mods"][life]["tiers"]["int"][0]["values"].append([1, 2])))
        self.assertTrue(broken(lambda d: d["pages"][0].__setitem__("fetched", "yesterday")))
        self.assertTrue(broken(lambda d: d["essences"][0]["matches"].__setitem__(
            "int", {"mod": "no-such-mod", "tier": 1})))
        self.assertTrue(broken(lambda d: d.__setitem__("class", "Boots")))

    def test_every_override_row_names_a_placeholder_or_a_patched_tier(self):
        # weight-overrides.json, as `weight_overrides import` wrote it: each
        # row a tier of a class file's ordinary pool, the site's weight
        # beside poe2db's, and no jewel (no source has a jewel weight).
        # poe2db shows only its placeholder for the tier, or, where the row
        # names a patch, a weight from before it that the reviewed table's
        # percent turns into the site's.
        text, shipped = _read(DATA / poe2db.OVERRIDES_FILE)
        self.assertEqual(weight_overrides.check_file(shipped, text, self.files), [])
        rows = shipped["rows"]
        self.assertGreater(len(rows), 0)
        placeholders = {(name, variant, m["id"], t["tier"])
                        for name, data in self.files.items() for m in data["mods"] if m["section"] == "normal"
                        for variant, tiers in m["tiers"].items() for t in tiers
                        if t["weight"] == poe2db.PLACEHOLDER_WEIGHT}
        percents = {(p["patch"], c["class"], mod): c["percent"]
                    for p in weight_overrides.PATCHES for c in p["changes"] for mod in c["mods"]}
        patched = [row for row in rows if "patch" in row]
        self.assertTrue(patched)
        for row in rows:
            key = (row["class"], row["variant"], row["mod"], row["tier"])
            if row in patched:
                percent = percents[row["patch"], row["class"], row["mod"]]
                self.assertNotIn(key, placeholders, row)
                self.assertEqual(row["weight"] * 100, row["poe2db"] * percent, row)
            else:
                self.assertIn(key, placeholders, row)
                self.assertEqual(row["poe2db"], poe2db.PLACEHOLDER_WEIGHT, row)
            self.assertGreater(row["weight"], poe2db.PLACEHOLDER_WEIGHT, row)
            self.assertEqual(row["source"], "Craft of Exile 2", row)
            self.assertNotEqual(row["class"], "Jewels", row)
        # Every change the table lists is in the file.
        self.assertEqual({(row["patch"], row["class"], row["mod"]) for row in patched}, set(percents))
        # Negative control: a row moved onto a tier with a real weight fails.
        real = next((name, variant, m["id"], t["tier"])
                    for name, data in self.files.items() for m in data["mods"] if m["section"] == "normal"
                    for variant, tiers in m["tiers"].items() for t in tiers if t["weight"] == 1000)
        moved = copy.deepcopy(shipped)
        moved["rows"][0].update(zip(("class", "variant", "mod", "tier"), real))
        self.assertTrue(any("not its placeholder" in p
                            for p in weight_overrides.check_file(moved, poe2db.dumps(moved), self.files)))


class ShippedTradeStats(unittest.TestCase):
    """`trade-stats.json` as `trade_stats.py map` wrote it from the trade site's 2026-12-17 stat list.

    The modifier and hybrid counts are the class files' own. The ceiling is
    what the 1.0 refresh left without a stat, reviewed line by line: 47
    modifiers of 19 wordings, 23 of them `#% reduced Attribute Requirements`
    (one per class that rolls it), the rest lines the site words otherwise or
    does not list. A refresh that maps fewer is a change to review, not a
    ceiling to raise.
    """

    UNLISTED = 47

    @classmethod
    def setUpClass(cls):
        cls.text, cls.mapping = _read(DATA / trade_stats.DATA_FILE)

    def test_the_check_command_passes(self):
        self.assertEqual(trade_stats.check_dir(DATA), [])
        self.assertNotIn("\r", self.text)
        self.assertEqual(self.text, trade_stats.dumps(self.mapping))

    def test_source_url_and_iso_fetch_date(self):
        self.assertEqual(self.mapping["source"], "https://www.pathofexile.com/api/trade2/data/stats")
        fetched = self.mapping["fetched"]
        self.assertEqual(datetime.date.fromisoformat(fetched).isoformat(), fetched)
        self.assertIn("Grinding Gear Games", self.mapping["source_note"])

    def test_coverage_is_at_least_the_measured_counts(self):
        counts = trade_stats.coverage(self.mapping)
        _, index = _read(DATA / poe2db.DATA_INDEX)
        ordinary = [m for c in index["classes"] for m in _read(DATA / c["file"])[1]["mods"]
                    if m["section"] == "normal"]
        hybrids = sum(len(m["lines"]) > 1 for m in ordinary)
        self.assertGreater(len(ordinary), 1000)
        self.assertEqual(counts["modifiers"], len(ordinary))
        self.assertEqual(counts["hybrid"], hybrids)
        self.assertLessEqual(counts["no trade stat"], self.UNLISTED)
        floor = len(ordinary) - hybrids - self.UNLISTED
        self.assertGreaterEqual(counts["searchable"], floor)
        self.assertGreater(counts["local"], 0)
        # Control: the floors are not met by an empty mapping.
        empty = {"classes": {name: {} for name in self.mapping["classes"]}}
        self.assertLess(trade_stats.coverage(empty)["searchable"], floor)

    def test_fractured_ids_cover_the_searchable_modifiers(self):
        """The 2026-12-17 list has a fractured entry for 923 of the 924 mapped modifiers.

        The one without is `Recover #% of maximum Mana on Kill` (Jewels),
        which the site lists under no fractured id. A refresh that loses more
        than a handful is a change to review.
        """
        mapped = [e for entries in self.mapping["classes"].values() for e in entries.values() if "ids" in e]
        without = sorted({e["text"] for e in mapped if "fractured" not in e})
        self.assertGreaterEqual(len(mapped), 900)
        self.assertLessEqual(len(without), 5, without)
        self.assertIn("Recover #% of maximum Mana on Kill", without)
        for entry in mapped:
            for explicit, fractured in zip(entry["ids"], entry.get("fractured", [])):
                self.assertEqual(explicit.split(".", 1)[1], fractured.split(".", 1)[1])
        life = self.mapping["classes"]["Rings"]["prefix-to-maximum-life"]
        self.assertEqual(life["fractured"], ["fractured.stat_3299347043"])
        # Not searchable entries carry no fractured key.
        self.assertFalse(any("fractured" in e for entries in self.mapping["classes"].values()
                             for e in entries.values() if "ids" not in e))

    def test_anchor_modifiers(self):
        classes = self.mapping["classes"]
        gloves, rings = classes["Gloves"], classes["Rings"]
        self.assertTrue(gloves["prefix-increased-armour"]["text"].endswith(" (Local)"))
        self.assertEqual(gloves["prefix-to-accuracy-rating"]["text"], "# to Accuracy Rating")
        self.assertEqual(gloves["prefix-to-accuracy-rating"], rings["prefix-to-accuracy-rating"])
        self.assertEqual(rings["prefix-to-maximum-life"]["text"], "# to maximum Life")
        self.assertEqual(gloves["prefix-increased-armour-2"], {"searchable": False, "reason": "hybrid"})
        self.assertEqual(len(rings["suffix-to-all-attributes"]["ids"]), 2)
        self.assertTrue(all(i.startswith("explicit.stat_") for e in classes.values() for v in e.values()
                            for i in v.get("ids", [])))


if __name__ == "__main__":
    unittest.main()
