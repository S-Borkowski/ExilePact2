"""tools/quest_tracker/outside/classlines: class remarks and ascendancies from the game's tables.

Nothing here reads the extracted ``data/balance/*.datc64``. Each test builds
small synthetic tables in a temporary folder outside the repository, in the
column layout the tool reads (its module docstring), with invented classes,
moments and lines.

The baseline is the join itself: a class's line for a moment comes back
through the three audio tables, cleaned by the data's text rules, and
``control`` reproduces the rows a data file already ships. The targets are the
surfaces the workorder calls: ``classes`` (and its comparison with a data
file), ``control`` naming a row it cannot reproduce by class and key and never
by text, ``remarks --class`` drafting rows for shipped keys only and inventing
none, ``lines`` flagging a class's variant of an NPC line, and the refusals:
an extract or an output inside a git checkout, and a missing table (exit 2).
"""
import contextlib
import io
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.quest_tracker.outside import classlines, common  # noqa: E402


class Pool:
    """The variable section of a table: strings and blobs after the fill."""

    def __init__(self):
        self.data = bytearray()

    def add(self, blob: bytes) -> int:
        """Appends `blob` and returns its offset relative to the fill."""
        rel = 8 + len(self.data)
        self.data += blob
        return rel

    def string(self, text: str) -> int:
        return self.add(text.encode("utf-16-le") + b"\x00" * 4)


def write_table(path: Path, row_size: int, rows: list[dict], pool: Pool) -> None:
    """`rows` map a byte offset to a u64 value; everything else is zero."""
    out = bytearray(struct.pack("<I", len(rows)))
    for fields in rows:
        row = bytearray(row_size)
        for at, value in fields.items():
            struct.pack_into("<Q", row, at, value)
        out += row
    path.write_bytes(bytes(out) + b"\xbb" * 8 + bytes(pool.data))


CLASSES = ["Brawler", "Seer", "Wanderer"]
# (key, class, name): a name in square brackets is a development marker.
ASCENDANCIES = [("Brawler1", 0, "Pit Champion"), ("Brawler2", 0, "[DNT-UNUSED] Bouncer"),
                ("Seer1", 1, "Augur"), ("Seer2", 1, "Stargazer"), ("Wanderer1", 2, "Pathless")]
EVENTS = ["OgreKilled", "GateSeen", "BridgeCrossed", "WellFound", "TowerSeen", "CaveSeen"]
# (own key, text, sound file)
LINES = [
    ("Brawler_Ogre", "Down goes the big one.", "b_ogre.ogg"),                     # 0
    ("Seer_Ogre", "<i>{The stars}   foretold this fall.", "s_ogre.ogg"),          # 1
    ("Wanderer_Ogre", "That was a long road to one ogre.", "w_ogre.ogg"),         # 2
    ("Brawler_Gate", "A gate. Good, I like gates.", "b_gate.ogg"),                # 3
    ("Seer_Gate", "The gate remembers older hands.", "s_gate.ogg"),               # 4
    ("Wanderer_Gate", "Hm.", "w_gate.ogg"),                                       # 5
    ("Wanderer_Bridge", "[DNT] placeholder bridge line", "w_bridge.ogg"),         # 6
    ("Wanderer_Well", "Water, at last, and nobody guarding it.", "w_well.ogg"),   # 7
    ("Wanderer_Tower", "Shared words for two different places.", "w_tower.ogg"),  # 8
    ("Wanderer_Cave", "Shared words for two different places.", "w_cave.ogg"),    # 9
    ("Seer_Well", "The well is deeper than it looks.", "s_well.ogg"),             # 10
    ("Seer_Tower", "A tower nobody has climbed in an age.", "s_tower.ogg"),       # 11
    ("Seer_Cave", "The cave breathes out cold air.", "s_cave.ogg"),               # 12
]
# (event, class, line indexes)
LINKS = [(0, 0, [0]), (0, 1, [1]), (0, 2, [2]), (1, 0, [3]), (1, 1, [4]), (1, 2, [5]), (2, 2, [6]),
         (3, 2, [7]), (4, 2, [8]), (5, 2, [9]), (3, 1, [10]), (4, 1, [11]), (5, 1, [12])]
NPC_LINES = [("Smith_Greeting", "Mind the forge, traveller."),
             ("Smith_Greeting_Seer", "Mind the forge, stargazer."),
             ("Brawlers_Rest_Sign", "No fighting inside.")]


def build_extract(root: Path, skip: str | None = None) -> Path:
    balance = root / "data" / "balance"
    balance.mkdir(parents=True)

    def table(name, row_size, rows, pool):
        if name != skip:
            write_table(balance / name, row_size, rows, pool)

    pool = Pool()
    table(classlines.CHARACTERS, 24, [{8: pool.string(name)} for name in CLASSES], pool)
    pool = Pool()
    table(classlines.ASCENDANCY, 64,
          [{0: pool.string(key), 12: owner, 44: pool.string(name)} for key, owner, name in ASCENDANCIES], pool)
    pool = Pool()
    table(classlines.EVENTS, 16, [{0: pool.string(key)} for key in EVENTS], pool)
    pool = Pool()
    table(classlines.TEXTS, 40,
          [{0: pool.string(key), 8: pool.string(text), 16: pool.string(audio)} for key, text, audio in LINES], pool)
    pool = Pool()
    rows = []
    for event, owner, lines in LINKS:
        entries = b"".join(struct.pack("<QQ", index, 0) for index in lines)
        rows.append({0: event, 16: owner, 32: len(lines), 40: pool.add(entries)})
    table(classlines.LINKS, 68, rows, pool)
    pool = Pool()
    table(classlines.NPC_TEXTS, 48, [{0: pool.string(key), 24: pool.string(text)} for key, text in NPC_LINES], pool)
    return root


def page_row(name, key, text, boss=None):
    row = {"class": name}
    if boss:
        row["boss"] = boss
    row.update({"key": key, "text": text, "source_url": "https://example.invalid/" + name, "fetched": "2026-01-02"})
    return row


def remark(key, area="A1"):
    return {"kind": "screen", "what": "remark", "key": key, "area": area}


DATA = {
    "classes": [{"name": "Brawler", "ascendancies": ["Pit Champion"]},
                {"name": "Seer", "ascendancies": ["Stargazer", "Augur"]},
                {"name": "Wanderer", "ascendancies": ["Pathless"]}],
    "quests": [{"id": "q", "done": [{"kind": "npc", "speaker": "Smith", "area": "A1",
                                    "line": "Mind the forge, traveller."}],
                "steps": [
                    {"id": "ogre", "signals": [{"kind": "screen", "what": "kill_remark", "boss": "The Ogre",
                                               "area": "A1"}]},
                    {"id": "gate", "signals": [remark("GateSeen"), remark("BridgeCrossed")]},
                    {"id": "well", "signals": [remark("WellFound")]},
                    {"id": "tower", "signals": [remark("TowerSeen")]},
                    {"id": "cave", "signals": [remark("CaveSeen")]}]}],
    "remarks": [
        page_row("Brawler", "OgreKilled", "Down goes the big one.", boss="The Ogre"),
        page_row("Seer", "OgreKilled", "The stars foretold this fall.", boss="The Ogre"),
        page_row("Brawler", "GateSeen", "A gate. Good, I like gates."),
        page_row("Seer", "GateSeen", "The gate remembers older hands."),
        page_row("Seer", "BridgeCrossed", "A row for a key the Seer's table has no line for."),
        page_row("Seer", "WellFound", "The well is deeper than it looks."),
        page_row("Seer", "TowerSeen", "A tower nobody has climbed in an age."),
        page_row("Seer", "CaveSeen", "The cave breathes out cold air."),
    ],
}


def run(argv):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = classlines.main(argv, out=out, err=err)
    return code, out.getvalue(), err.getvalue()


class ClasslinesTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.assertIsNone(common.git_tree_of(self.tmp), "the temp folder sits inside a git checkout")
        self.extract = build_extract(self.tmp / "extract")

    def tearDown(self):
        self._tmp.cleanup()

    def data_file(self, data=None) -> Path:
        path = self.tmp / "quests.json"
        path.write_text(json.dumps(DATA if data is None else data), encoding="utf-8")
        return path

    def args(self, command, *rest, data=None):
        return [command, "--extract", str(self.extract), "--data", str(self.data_file(data)), *rest]

    # -- the join (baseline) --------------------------------------------------

    def test_join_returns_each_class_line_cleaned(self):
        join = classlines.Join(self.extract)
        self.assertEqual(join.classes, CLASSES)
        self.assertEqual(join.links, len(LINKS))
        self.assertEqual(join.of("Brawler", "OgreKilled"), ["Down goes the big one."])
        # Markup tags and braces go, whitespace collapses.
        self.assertEqual(join.of("Seer", "OgreKilled"), ["The stars foretold this fall."])
        self.assertEqual(join.of("Brawler", "BridgeCrossed"), [])
        self.assertEqual(join.of("Nobody", "OgreKilled"), [])

    def test_text_rules(self):
        self.assertEqual(classlines.clean_text("  <i>{One}</i>\n two  "), "One two")
        self.assertTrue(classlines.unusable("Hm."))
        self.assertTrue(classlines.unusable("[DNT] a long enough placeholder line"))
        self.assertFalse(classlines.unusable("Twelve letters."))

    # -- classes ---------------------------------------------------------------

    def test_classes_lists_ascendancies_without_development_markers(self):
        code, out, _ = run(["classes", "--extract", str(self.extract)])
        self.assertEqual(code, 0)
        self.assertEqual(out.splitlines(),
                         ["Brawler: Pit Champion", "Seer: Augur, Stargazer", "Wanderer: Pathless"])
        self.assertNotIn("DNT", out)

    def test_classes_compares_with_the_data(self):
        code, out, _ = run(self.args("classes"))
        self.assertEqual(code, 0, out)
        self.assertEqual(out.splitlines()[-1], "classes: 3 with ascendancies in the table, 3 in the data, 0 differ")
        wrong = dict(DATA, classes=[{"name": "Brawler", "ascendancies": ["Pit Champion", "Bouncer"]},
                                    {"name": "Seer", "ascendancies": ["Augur", "Stargazer"]}])
        code, out, _ = run(self.args("classes", data=wrong))
        self.assertEqual(code, 1)
        self.assertIn("differs: Brawler: the data has ['Bouncer', 'Pit Champion'], the table ['Pit Champion']", out)
        self.assertIn("differs: Wanderer: the data has no entry, the table ['Pathless']", out)
        self.assertEqual(out.splitlines()[-1], "classes: 3 with ascendancies in the table, 2 in the data, 2 differ")

    # -- control ----------------------------------------------------------------

    def test_control_reproduces_the_shipped_rows(self):
        data = dict(DATA, remarks=[r for r in DATA["remarks"] if r["key"] != "BridgeCrossed"])
        code, out, _ = run(self.args("control", data=data))
        self.assertEqual(code, 0, out)
        lines = out.splitlines()
        self.assertEqual(lines[:2], ["Brawler: 2 of 2 rows reproduced", "Seer: 5 of 5 rows reproduced"])
        self.assertTrue(lines[-1].startswith("control: 7 shipped rows, 7 reproduced with the same class, key and "
                                             "text, 0 not; 13 link rows read; the join holds"), lines[-1])

    def test_control_names_a_miss_by_class_and_key_never_by_text(self):
        data = json.loads(json.dumps(DATA))
        data["remarks"][0]["text"] = "A text the table does not hold."
        # A table-sourced row is not a control row: it came from the table.
        data["remarks"].append({"class": "Wanderer", "key": "WellFound", "text": "Anything at all, really.",
                                "source": "game table", "fetched": "2026-01-02"})
        code, out, _ = run(self.args("control", data=data))
        self.assertEqual(code, 1)
        self.assertIn("not reproduced: Brawler OgreKilled (another text)", out)
        self.assertIn("not reproduced: Seer BridgeCrossed (no text for the key)", out)
        self.assertNotIn("A text the table does not hold", out)
        self.assertNotIn("Down goes the big one", out)
        self.assertTrue(out.splitlines()[-1].startswith("control: 8 shipped rows, 6 reproduced"), out)
        self.assertIn("the join is not understood", out.splitlines()[-1])

    # -- remarks ----------------------------------------------------------------

    def test_remarks_drafts_rows_for_shipped_keys_only(self):
        code, out, err = run(self.args("remarks", "--class", "Wanderer", "--client", "9.9.9", "--read", "2026-01-03"))
        self.assertEqual(code, 0, err)
        rows = json.loads(out)["remarks"]
        source = "game table data/balance/charactertextaudio.datc64, client 9.9.9"
        self.assertEqual(rows, [
            {"class": "Wanderer", "boss": "The Ogre", "key": "OgreKilled",
             "text": "That was a long road to one ogre.", "source": source, "fetched": "2026-01-03"},
            {"class": "Wanderer", "key": "WellFound", "text": "Water, at last, and nobody guarding it.",
             "source": source, "fetched": "2026-01-03"},
        ])
        self.assertTrue(all("source_url" not in row for row in rows))
        # No text is invented: a line too short, a development marker and a
        # text two different moments share each leave a gap.
        self.assertEqual([l for l in err.splitlines() if l.startswith("gap:")], [
            "gap: Wanderer GateSeen: too short or a development marker",
            "gap: Wanderer BridgeCrossed: too short or a development marker",
            "gap: Wanderer TowerSeen: its text is also another moment's",
            "gap: Wanderer CaveSeen: its text is also another moment's",
        ])
        self.assertEqual(err.splitlines()[-1], "remarks: 2 rows for Wanderer, 4 gaps")

    def test_remarks_keeps_a_text_two_moments_of_the_same_step_share(self):
        data = json.loads(json.dumps(DATA))
        steps = data["quests"][0]["steps"]
        steps[3]["signals"].append(remark("CaveSeen"))
        del steps[4]
        code, out, err = run(self.args("remarks", "--class", "Wanderer", "--client", "9.9.9", data=data))
        self.assertEqual(code, 0, err)
        keys = [row["key"] for row in json.loads(out)["remarks"]]
        self.assertEqual(keys, ["OgreKilled", "WellFound", "TowerSeen", "CaveSeen"])

    def test_remarks_refuses_a_class_the_ledger_owns_or_the_table_lacks(self):
        code, _, err = run(self.args("remarks", "--class", "Seer", "--client", "9.9.9"))
        self.assertEqual(code, 1)
        self.assertIn("Seer already has poe2db rows in the data", err)
        code, _, err = run(self.args("remarks", "--class", "Nobody", "--client", "9.9.9"))
        self.assertEqual(code, 1)
        self.assertIn("no class 'Nobody'", err)

    def test_remarks_writes_outside_a_checkout_only(self):
        inside = ROOT / "tests" / "classlines-draft.json"
        code, _, err = run(self.args("remarks", "--class", "Wanderer", "--client", "9.9.9", "--out", str(inside)))
        self.assertEqual(code, 1)
        self.assertIn("refusing to write", err)
        self.assertFalse(inside.exists())
        outside = self.tmp / "draft.json"
        code, out, err = run(self.args("remarks", "--class", "Wanderer", "--client", "9.9.9", "--out", str(outside)))
        self.assertEqual(code, 0, err)
        self.assertEqual(len(json.loads(outside.read_text(encoding="utf-8"))["remarks"]), 2)
        self.assertIn("2 rows written to", out)

    # -- lines ------------------------------------------------------------------

    def test_lines_flags_a_class_variant(self):
        code, out, _ = run(self.args("lines"))
        self.assertEqual(code, 0, out)
        self.assertEqual(out.splitlines(), ["q/done: Smith_Greeting",
                                            "lines: 1 exact NPC lines, 0 a class's variant, 0 not in the table"])
        data = json.loads(json.dumps(DATA))
        data["quests"][0]["done"][0]["line"] = "Mind the forge, stargazer."
        data["quests"][0]["steps"][0]["signals"].append(
            {"kind": "npc", "speaker": "Smith", "area": "A1", "line": "A line no table holds."})
        code, out, _ = run(self.args("lines", data=data))
        self.assertEqual(code, 1)
        self.assertIn("q/done: CLASS VARIANT (Seer): Smith_Greeting_Seer", out)
        self.assertIn("q/ogre: not in the table", out)

    def test_a_class_name_inside_another_word_is_not_a_variant(self):
        data = json.loads(json.dumps(DATA))
        data["quests"][0]["done"][0]["line"] = "No fighting inside."
        code, out, _ = run(self.args("lines", data=data))
        self.assertEqual(code, 0, out)
        self.assertIn("q/done: Brawlers_Rest_Sign", out)

    # -- refusals -----------------------------------------------------------------

    def test_an_extract_inside_a_checkout_is_refused(self):
        code, out, err = run(["classes", "--extract", str(ROOT / "tests")])
        self.assertEqual(code, 1)
        self.assertEqual(out, "")
        self.assertIn("refusing to read an extract", err)

    def test_a_missing_table_is_exit_2_and_named(self):
        for command, name in (("classes", classlines.ASCENDANCY), ("control", classlines.LINKS),
                              ("lines", classlines.NPC_TEXTS)):
            extract = build_extract(self.tmp / ("without-" + command), skip=name)
            argv = [command, "--extract", str(extract), "--data", str(self.data_file())]
            code, out, err = run(argv)
            self.assertEqual(code, 2, (command, out, err))
            self.assertIn("missing table", err)
            self.assertIn(name, err)
        code, _, err = run(["classes", "--extract", str(self.tmp / "nowhere")])
        self.assertEqual(code, 2)
        self.assertIn(classlines.CHARACTERS, err)

    def test_nothing_prints_a_whole_table(self):
        for command in ("classes", "control", "lines"):
            _, out, err = run(self.args(command))
            for _, text, _ in LINES:
                self.assertNotIn(text, out + err, command)


if __name__ == "__main__":
    unittest.main()
