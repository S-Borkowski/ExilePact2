"""A reader for the game's compiled ``*.datc64`` balance tables.

Developer-only. Usage:

    py -3 -m tools.quest_tracker.outside.datc64 <file> --schema
    py -3 -m tools.quest_tracker.outside.datc64 <file> --find "<text>"
    py -3 -m tools.quest_tracker.outside.datc64 <file> --find "<text>" --fk <parent.datc64>

``*.datc64`` are fixed-width binary tables under ``data/balance/``. A table is

- a u32 record count (little-endian) at byte 0,
- ``count`` fixed-width rows back to back,
- an 8-byte ``0xbb`` fill,
- a trailing string section of UTF-16LE, null-terminated strings (a null code
  unit ends each; further null padding may follow before the next string).

There are no in-file column definitions; the row width is recovered from the
fill: ``row_size = (fill_start - 4) / count``, where ``fill_start`` is the
position of the unique 8-byte ``0xbb`` run. String columns are u32 offsets
relative to the fill start (the first string sits at offset 8, just past the
fill); foreign keys are u64 row indexes, read here through their low u32 at
byte 0 (which is how the queststates -> quest link is stored).

``--schema`` prints the row count, row size and string-section bounds.
``--find`` looks a UTF-16LE string up — as a substring of the string section —
and, for each occurrence that starts a stored string, names the rows whose
u32 field points at it, so a field can be pinned to a table and a column.
``--fk`` follows the u32 foreign key at byte 0 of each row ``--find`` named
into another table and prints that table row's strings.

Read the extracted tables only while the game is closed; nothing here writes.
"""
from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

from tools.quest_tracker.outside.common import ToolError

FILL = b"\xbb" * 8
TERMINATOR = b"\x00" * 4


class Table:
    """One ``.datc64`` file, parsed lazily into fixed-width rows."""

    def __init__(self, path: Path):
        self.path = Path(path)
        self.data = self.path.read_bytes()
        if len(self.data) < 12:
            raise ToolError("%s is too small (%d bytes) to be a .datc64 table" % (self.path, len(self.data)))
        self.count, = struct.unpack_from("<I", self.data, 0)
        fill = self.data.find(FILL)
        if fill < 4:
            raise ToolError("%s has no 8-byte 0xbb fill after its rows" % self.path)
        row_body = fill - 4
        if self.count == 0 or row_body % self.count:
            raise ToolError("%s: the 0xbb fill at %d does not divide into %d rows"
                            % (self.path, fill, self.count))
        self.fill = fill
        self.row_size = row_body // self.count
        self.strings_at = fill + 8

    def row(self, index: int) -> bytes:
        if not 0 <= index < self.count:
            raise ToolError("row %d is out of range (0..%d)" % (index, self.count - 1))
        start = 4 + index * self.row_size
        return self.data[start:start + self.row_size]

    def read_string(self, rel: int) -> str:
        """The string at a u32 offset `rel`, relative to the fill start."""
        i = self.fill + rel
        out = bytearray()
        while i + 1 < len(self.data):
            lo, hi = self.data[i], self.data[i + 1]
            if lo == 0 and hi == 0:
                break
            out += bytes((lo, hi))
            i += 2
        return out.decode("utf-16-le", errors="replace")

    def string_starts(self) -> dict[int, str]:
        """Every stored string's start offset (relative to the fill) and text."""
        starts: dict[int, str] = {}
        i = self.strings_at
        while i + 1 < len(self.data):
            out = bytearray()
            j = i
            while j + 1 < len(self.data):
                lo, hi = self.data[j], self.data[j + 1]
                if lo == 0 and hi == 0:
                    break
                out += bytes((lo, hi))
                j += 2
            if out:
                starts[i - self.fill] = out.decode("utf-16-le", errors="replace")
            if j + 1 >= len(self.data):
                break
            # Skip the null code unit the string ended on and any further null
            # padding before the next string; the gap is not a fixed width.
            j += 2
            while j + 1 < len(self.data) and self.data[j] == 0 and self.data[j + 1] == 0:
                j += 2
            i = j
        return starts

    def is_string_start(self, rel: int) -> bool:
        """Whether `rel` names the first code unit of a stored string."""
        if rel < 8:
            return False
        if rel == 8:
            return True
        return self.data[self.fill + rel - 2:self.fill + rel] == b"\x00\x00"

    def rows_pointing_at(self, rel: int) -> list[tuple[int, int]]:
        """(row index, byte offset) of every u32 field equal to `rel`."""
        hits = []
        for r in range(self.count):
            row = self.row(r)
            for off in range(0, len(row) - 3):
                if struct.unpack_from("<I", row, off)[0] == rel:
                    hits.append((r, off))
        return hits

    def row_strings(self, index: int) -> list[str]:
        """The strings a row references, in byte order, deduplicated."""
        row = self.row(index)
        found = []
        for off in range(0, len(row) - 3):
            rel = struct.unpack_from("<I", row, off)[0]
            if not self.is_string_start(rel):
                continue
            text = self.read_string(rel)
            if text and text not in found:
                found.append(text)
        return found

    def schema(self) -> str:
        return "rows=%d row_size=%d fill=%d strings=%d..%d" % (
            self.count, self.row_size, self.fill, self.strings_at, len(self.data))


def find(table: Table, text: str) -> list[dict]:
    """Where `text` occurs in the string section, and what points at it."""
    needle = text.encode("utf-16-le")
    section = table.data[table.strings_at:]
    hits = []
    pos = 0
    while True:
        j = section.find(needle, pos)
        if j < 0:
            break
        rel = j + 8  # section starts at fill+8, so a byte j is rel j+8
        at_start = table.is_string_start(rel)
        entry = {
            "rel": rel,
            "string_start": at_start,
            "string": table.read_string(rel) if at_start else None,
            "rows": table.rows_pointing_at(rel) if at_start else [],
        }
        hits.append(entry)
        pos = j + 1
    return hits


def _print_find(table: Table, text: str, hits: list[dict]) -> None:
    for e in hits:
        if e["string_start"]:
            shown = ", ".join("row %d col %d" % (r, c) for r, c in e["rows"]) or "no row references it"
            print('found %r at offset %d (string start): %s' % (e["string"], e["rel"], shown))
        else:
            print("found %r inside a string at offset %d" % (text, e["rel"]))


def follow(parent: Table, table: Table, hits: list[dict]) -> None:
    """Print the parent-table row each found row's byte-0 u32 foreign key names."""
    seen = set()
    for e in hits:
        for row_index, _ in e["rows"]:
            key, = struct.unpack_from("<I", table.row(row_index), 0)
            if key in seen:
                continue
            seen.add(key)
            if not 0 <= key < parent.count:
                print("fk: row %d points at row %d, out of range for %s" % (row_index, key, parent.path))
                continue
            print("fk: row %d -> %s row %d: %s"
                  % (row_index, parent.path.name, key, ", ".join(parent.row_strings(key))))


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog="datc64", description="Read a compiled .datc64 balance table.")
    p.add_argument("file", type=Path)
    p.add_argument("--schema", action="store_true", help="print the row count, row size and string bounds")
    p.add_argument("--find", metavar="TEXT", default=None, help="look a UTF-16LE string up")
    p.add_argument("--fk", metavar="PARENT", type=Path, default=None,
                   help="follow the found rows' byte-0 foreign key into PARENT")
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        table = Table(args.file)
        if args.schema:
            print(table.schema())
            return 0
        if args.find is None:
            print("datc64: error: give --schema or --find", file=sys.stderr)
            return 1
        hits = find(table, args.find)
        if not hits:
            print("not found: %r is not in %s" % (args.find, table.path.name), file=sys.stderr)
            return 1
        _print_find(table, args.find, hits)
        if args.fk is not None:
            follow(Table(args.fk), table, hits)
        return 0
    except ToolError as err:
        print("datc64: error: %s" % err, file=sys.stderr)
        return 1
    except (OSError, ValueError, struct.error) as err:
        print("datc64: error: %s" % err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
