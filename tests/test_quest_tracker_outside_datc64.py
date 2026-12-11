"""tools/quest_tracker/outside/datc64: the fixed-width balance-table reader.

Nothing here reads the extracted ``data/balance/*.datc64``. Each test builds a
small synthetic table in a temporary folder outside the repository, in the
format the reader pins: a u32 row count, fixed-width rows, an 8-byte ``0xbb``
fill, then a UTF-16LE string section whose strings are u32-offset from the
fill start. One string column, one numeric column and one u64 foreign-key
column, so a round trip pins the format without depending on the game's data.

The baseline is what a reader must see in any such table: the row count, the
row width recovered from the fill, and every string back at its offset. The
targets are the surfaces the workorder calls: ``--schema``, ``--find`` naming
the row and column that point at a string, ``--fk`` following the byte-0
foreign key, a lookup that misses, and a file with no fill that is refused.
"""
import contextlib
import io
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.quest_tracker.outside import common, datc64  # noqa: E402


def build_table(rows, path: Path) -> None:
    """A synthetic table; `rows` is a list of (fk, number, string)."""
    offsets = []
    rel = 8  # the first string sits just past the 8-byte fill
    body = bytearray()
    for _fk, _num, text in rows:
        offsets.append(rel)
        rel += len(text.encode("utf-16-le")) + 4  # two null code units end it
    out = struct.pack("<I", len(rows))
    for (fk, num, _text), off in zip(rows, offsets):
        out += struct.pack("<Q", fk) + struct.pack("<I", num) + struct.pack("<I", off)
    out += b"\xbb" * 8
    for (_fk, _num, text) in rows:
        out += text.encode("utf-16-le") + b"\x00" * 4
    path.write_bytes(bytes(out))


ROWS = [(0, 100, "alpha"), (1, 200, "beta"), (0, 300, "gamma")]


class TempTable(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)
        self.assertIsNone(common.git_tree_of(self.tmp), "the temp folder sits inside a git checkout")
        self.path = self.tmp / "t.datc64"
        build_table(ROWS, self.path)
        self.table = datc64.Table(self.path)

    def tearDown(self):
        self._tmp.cleanup()

    def run_main(self, argv):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = datc64.main(argv)
        return code, out.getvalue(), err.getvalue()


# --------------------------------------------------------------------------
# Baseline: the table layout

class Layout(TempTable):
    def test_count_row_size_and_fill(self):
        self.assertEqual(self.table.count, 3)
        self.assertEqual(self.table.row_size, 16)  # u64 fk + u32 num + u32 string
        self.assertEqual(self.table.fill, 4 + 3 * 16)
        self.assertEqual(self.table.strings_at, self.table.fill + 8)

    def test_round_trips_every_string(self):
        starts = self.table.string_starts()
        self.assertEqual([starts[8], starts[22], starts[34]], ["alpha", "beta", "gamma"])

    def test_row_strings_in_byte_order(self):
        self.assertEqual(self.table.row_strings(0), ["alpha"])

    def test_a_file_with_no_fill_is_refused(self):
        bad = self.tmp / "bad.datc64"
        bad.write_bytes(struct.pack("<I", 1) + b"\x00" * 16)
        with self.assertRaises(common.ToolError):
            datc64.Table(bad)

    def test_a_fill_that_does_not_divide_is_refused(self):
        bad = self.tmp / "bad.datc64"
        bad.write_bytes(struct.pack("<I", 2) + b"\x00" * 11 + b"\xbb" * 8)
        with self.assertRaises(common.ToolError):
            datc64.Table(bad)


# --------------------------------------------------------------------------
# Target: the command line surfaces

class CommandLine(TempTable):
    def test_schema_prints_the_row_count(self):
        code, stdout, _ = self.run_main([str(self.path), "--schema"])
        self.assertEqual(code, 0)
        self.assertIn("rows=3", stdout)

    def test_find_names_the_row_and_column(self):
        code, stdout, _ = self.run_main([str(self.path), "--find", "beta"])
        self.assertEqual(code, 0, stdout)
        self.assertIn("offset 22", stdout)
        self.assertIn("row 1 col 12", stdout)

    def test_find_misses_exit_1(self):
        code, _, err = self.run_main([str(self.path), "--find", "nope"])
        self.assertEqual(code, 1)
        self.assertIn("not found", err)

    def test_fk_follows_the_byte0_foreign_key(self):
        # "gamma" is in row 2, whose byte-0 fk is 0 -> row 0 -> "alpha".
        code, stdout, _ = self.run_main([str(self.path), "--find", "gamma", "--fk", str(self.path)])
        self.assertEqual(code, 0, stdout)
        self.assertIn("row 0", stdout)
        self.assertIn("alpha", stdout)


if __name__ == "__main__":
    unittest.main()
