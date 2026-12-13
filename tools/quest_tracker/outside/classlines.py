"""The classes' remark texts and ascendancies, read from the game's own tables.

Developer-only. Usage:

    py -3 -m tools.quest_tracker.outside.classlines classes [--data FILE]
    py -3 -m tools.quest_tracker.outside.classlines control --data FILE
    py -3 -m tools.quest_tracker.outside.classlines remarks --class NAME [NAME ...] \
        --data FILE --client VERSION [--read DATE] [--out FILE]
    py -3 -m tools.quest_tracker.outside.classlines lines --data FILE

poe2db's pages for the Duelist and the Shadow carry no campaign remarks, so
their rows of the quest data's ``remarks`` table come from the game instead.
Five compiled tables under ``data/balance/`` of a local extract hold them
(``datc64.py`` reads the container; the columns below are a static reading of
client 1.0.0, in byte offsets of a row):

- ``characters.datc64``: one row per class; its name is the string at 8.
- ``ascendancy.datc64``: one row per ascendancy; its key (``<Class><n>``) is
  the string at 0, its class a ``characters`` row index at 12, its name the
  string at 44. A name that opens with a square bracket is a development
  marker, not an ascendancy.
- ``characteraudioevents.datc64``: one row per remark moment; its key, the
  one poe2db's class pages print, is the string at 0.
- ``charactertextaudio.datc64``: one row per spoken line; its own key is the
  string at 0, the text the string at 8, the sound file the string at 16.
- ``charactereventtextaudio.datc64``: the link. A row names a moment (a
  ``characteraudioevents`` row index at 0) and a class (a ``characters`` row
  index at 16), then a count at 32 and an offset at 40, relative to the fill,
  of that many 16-byte entries, each opening with a ``charactertextaudio`` row
  index.

A sixth, ``npctextaudio.datc64`` (key at 0, text at 24), backs ``lines``.

``classes`` prints each class and its ascendancies; with ``--data`` it also
compares them with the data's ``classes`` table. ``control`` proves the join:
it rebuilds the ``remarks`` rows the data already ships (class, key and text,
after the text rules below) and prints, per class, how many it reproduced, and
each row it did not by class and key, never by text. ``remarks`` drafts the
rows of the named classes for the keys the data already ships, and nothing
else. ``lines`` looks up every exact NPC ``line`` signal of the data and
prints the keys of the rows that hold it, flagging a key that names a class
(that class's variant of the line, which must not be an exact-line signal).

The text rules are the data's own: markup tags and braces removed, whitespace
collapsed and trimmed; a text with a development marker or fewer than twelve
letters is no remark; and a text another moment also speaks is dropped unless
the data attaches that moment to the same steps, since the reader could not
tell which was spoken.

Nothing here writes into a git checkout or prints a whole table, and every
result is a static reading of the extract, never a measurement. The extract
defaults to ``%LOCALAPPDATA%\\ExilePact2\\quest-tracker\\ggpk-extract\\extracted``.
Exit codes: 0 done, 1 error or a failed comparison, 2 a table is missing.
"""
from __future__ import annotations

import argparse
import datetime as _dt
import json
import os
import re
import struct
import sys
from pathlib import Path

from tools.quest_tracker.outside import common
from tools.quest_tracker.outside.common import ToolError
from tools.quest_tracker.outside.datc64 import Table

BALANCE = ("data", "balance")
CHARACTERS = "characters.datc64"
ASCENDANCY = "ascendancy.datc64"
EVENTS = "characteraudioevents.datc64"
TEXTS = "charactertextaudio.datc64"
LINKS = "charactereventtextaudio.datc64"
NPC_TEXTS = "npctextaudio.datc64"

MIN_LETTERS = 12
# The fewest shipped rows `control` must reproduce for the join to count as
# understood: what a text-only match found when the tool was planned.
CONTROL_FLOOR = 246
_TAG = re.compile(r"<[^<>]*>")


class MissingTable(ToolError):
    """A table the command needs is not in the extract (exit 2)."""


def default_extract() -> Path:
    base = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(base) / "ExilePact2" / "quest-tracker" / "ggpk-extract" / "extracted"


def open_table(extract: Path, name: str) -> Table:
    path = Path(extract).joinpath(*BALANCE, name)
    if not path.is_file():
        raise MissingTable("missing table %s (extract it first; nothing extracted enters a repository)" % path)
    return Table(path)


def refuse_extract_in_git(extract: Path) -> None:
    tree = common.git_tree_of(Path(extract))
    if tree is not None:
        raise ToolError("refusing to read an extract at %s: it is inside the git checkout %s. Extracted game "
                        "tables stay outside every repository." % (extract, tree))


def _u64(row: bytes, at: int) -> int:
    return struct.unpack_from("<Q", row, at)[0]


def _string(table: Table, row: bytes, at: int) -> str:
    return table.read_string(_u64(row, at))


def clean_text(text: str) -> str:
    """Markup tags and braces removed, whitespace collapsed and trimmed."""
    return " ".join(_TAG.sub("", text).replace("{", "").replace("}", "").split())


def letters(text: str) -> str:
    return "".join(ch for ch in text.lower() if ch.isalpha())


def unusable(text: str) -> bool:
    """A development marker, or too short for the reader to tell apart."""
    return "[" in text or len(letters(text)) < MIN_LETTERS


# --------------------------------------------------------------------------
# The tables

def class_names(extract: Path) -> list[str]:
    table = open_table(extract, CHARACTERS)
    return [_string(table, table.row(i), 8) for i in range(table.count)]


def ascendancies(extract: Path) -> list[tuple[str, list[str]]]:
    """Each class, in the table's order, with its ascendancies' names."""
    names = class_names(extract)
    table = open_table(extract, ASCENDANCY)
    found: dict[str, list[str]] = {name: [] for name in names}
    for i in range(table.count):
        row = table.row(i)
        owner, name = _u64(row, 12), _string(table, row, 44).strip()
        if owner >= len(names):
            raise ToolError("%s row %d names class row %d of %d" % (ASCENDANCY, i, owner, len(names)))
        if name and not name.startswith("["):
            found[names[owner]].append(name)
    return list(found.items())


class Join:
    """Event, class and text joined over the three audio tables.

    `texts[(class, event key)]` is every distinct cleaned text that class
    speaks at that moment, in table order; `voiced[letters]` the event keys
    under which any class has a line with those letters and a sound file.
    """

    def __init__(self, extract: Path):
        self.classes = class_names(extract)
        events = open_table(extract, EVENTS)
        lines = open_table(extract, TEXTS)
        links = open_table(extract, LINKS)
        keys = [_string(events, events.row(i), 0) for i in range(events.count)]
        self.texts: dict[tuple[str, str], list[str]] = {}
        self.voiced: dict[str, set[str]] = {}
        self.links = links.count
        for i in range(links.count):
            row = links.row(i)
            event, owner, count, at = _u64(row, 0), _u64(row, 16), _u64(row, 32), _u64(row, 40)
            if event >= len(keys) or owner >= len(self.classes):
                raise ToolError("%s row %d names event row %d or class row %d, out of range"
                                % (LINKS, i, event, owner))
            start = links.fill + at
            if count and start + 16 * count > len(links.data):
                raise ToolError("%s row %d: its %d entries run past the end of the file" % (LINKS, i, count))
            kept = self.texts.setdefault((self.classes[owner], keys[event]), [])
            for k in range(count):
                index = _u64(links.data, start + 16 * k)
                if index >= lines.count:
                    raise ToolError("%s row %d names text row %d of %d" % (LINKS, i, index, lines.count))
                line = lines.row(index)
                text = clean_text(_string(lines, line, 8))
                if not text:
                    continue
                if text not in kept:
                    kept.append(text)
                if _string(lines, line, 16).strip():
                    self.voiced.setdefault(letters(text), set()).add(keys[event])

    def of(self, name: str, key: str) -> list[str]:
        return self.texts.get((name, key), [])


def load_data(path: Path) -> dict:
    try:
        with open(path, encoding="utf-8") as fh:
            data = json.load(fh)
    except (OSError, ValueError) as err:
        raise ToolError("%s is not readable JSON (%s)" % (path, err))
    if not isinstance(data, dict) or not isinstance(data.get("remarks"), list):
        raise ToolError("%s has no `remarks` table" % path)
    return data


def shipped_keys(data: dict) -> list[tuple[str, str | None]]:
    """The (key, boss) pairs the data's remarks rows carry, in file order."""
    return list(dict.fromkeys((row["key"], row.get("boss")) for row in data["remarks"]))


def attachments(data: dict) -> dict[str, frozenset]:
    """Each shipped key's steps: where a `remark` signal names the key, or a
    `kill_remark` signal names the boss its rows are for."""
    by_name: dict[tuple[str, str], set] = {}
    for quest in data.get("quests", []):
        for step in quest.get("steps", []):
            for signal in step.get("signals", []):
                what = signal.get("what")
                name = signal.get("key") if what == "remark" else signal.get("boss") if what == "kill_remark" else None
                if name:
                    by_name.setdefault((what, name), set()).add((quest.get("id"), step.get("id")))
    out = {}
    for key, boss in shipped_keys(data):
        where = by_name.get(("kill_remark", boss), set()) if boss else by_name.get(("remark", key), set())
        out[key] = frozenset(out.get(key, frozenset()) | where)
    return out


# --------------------------------------------------------------------------
# The commands

def cmd_classes(extract: Path, data_path: Path | None, out) -> int:
    table = ascendancies(extract)
    for name, names in table:
        print("%s: %s" % (name, ", ".join(names) if names else "(none)"), file=out)
    if data_path is None:
        return 0
    data = load_data(data_path)
    have = {c["name"]: list(c["ascendancies"]) for c in data.get("classes", [])}
    want = {name: names for name, names in table if names}
    differs = 0
    for name in sorted(set(have) | set(want)):
        if sorted(have.get(name, [])) != sorted(want.get(name, [])):
            differs += 1
            print("differs: %s: the data has %s, the table %s"
                  % (name, sorted(have.get(name, [])) or "no entry", sorted(want.get(name, [])) or "no ascendancy"),
                  file=out)
    print("classes: %d with ascendancies in the table, %d in the data, %d differ"
          % (len(want), len(have), differs), file=out)
    return 1 if differs else 0


def cmd_control(extract: Path, data_path: Path, out) -> int:
    data = load_data(data_path)
    join = Join(extract)
    rows = [row for row in data["remarks"] if row.get("source_url")]
    per: dict[str, list[int]] = {}
    missed = []
    for row in rows:
        tally = per.setdefault(row["class"], [0, 0])
        tally[1] += 1
        texts = join.of(row["class"], row["key"])
        if clean_text(row["text"]) in texts:
            tally[0] += 1
        else:
            missed.append((row["class"], row["key"], "no text for the key" if not texts else "another text"))
    for name, (got, total) in per.items():
        print("%s: %d of %d rows reproduced" % (name, got, total), file=out)
    for name, key, why in missed:
        print("not reproduced: %s %s (%s)" % (name, key, why), file=out)
    got = sum(t[0] for t in per.values())
    ok = got >= min(CONTROL_FLOOR, len(rows))
    print("control: %d shipped rows, %d reproduced with the same class, key and text, %d not; %d link rows read; %s"
          % (len(rows), got, len(rows) - got, join.links,
             "the join holds" if ok else "FEWER THAN %d: the join is not understood" % CONTROL_FLOOR), file=out)
    return 0 if ok else 1


def draft(join: Join, data: dict, names: list[str], source: str, read: str) -> tuple[list[dict], list[str]]:
    """The draft rows of `names` for the keys the data ships, and one gap
    line per class and key with no usable text."""
    for name in names:
        if name not in join.classes:
            raise ToolError("no class %r in %s (it has %s)" % (name, CHARACTERS, ", ".join(join.classes)))
        if any(row["class"] == name and row.get("source_url") for row in data["remarks"]):
            raise ToolError("%s already has poe2db rows in the data; its rows are the remark ledger's" % name)
    attached = attachments(data)
    rows, gaps = [], []
    for key, boss in shipped_keys(data):
        for name in names:
            kept, why = [], "no text in the table"
            for text in join.of(name, key):
                others = join.voiced.get(letters(text), set()) - {key}
                if unusable(text):
                    why = "too short or a development marker"
                elif any(attached.get(other) != attached[key] for other in others):
                    why = "its text is also another moment's"
                else:
                    kept.append(text)
            for text in kept:
                row = {"class": name}
                if boss:
                    row["boss"] = boss
                row.update({"key": key, "text": text, "source": source, "fetched": read})
                rows.append(row)
            if not kept:
                gaps.append("gap: %s %s: %s" % (name, key, why))
    return rows, gaps


def cmd_remarks(extract: Path, data_path: Path, names: list[str], client: str, read: str,
                out_path: Path | None, out, err) -> int:
    if out_path is not None:
        common.refuse_inside_git(out_path, "draft of remark rows")
    data = load_data(data_path)
    source = "game table data/balance/%s, client %s" % (TEXTS, client)
    rows, gaps = draft(Join(extract), data, names, source, read)
    for gap in gaps:
        print(gap, file=err)
    text = json.dumps({"remarks": rows}, indent=2, ensure_ascii=False) + "\n"
    if out_path is None:
        out.write(text)
    else:
        Path(out_path).write_text(text, encoding="utf-8", newline="\n")
        print("remarks: %d rows written to %s" % (len(rows), out_path), file=out)
    print("remarks: %d rows for %s, %d gaps" % (len(rows), ", ".join(names), len(gaps)), file=err)
    return 0


def cmd_lines(extract: Path, data_path: Path, out) -> int:
    data = load_data(data_path)
    table = open_table(extract, NPC_TEXTS)
    keys: dict[str, list[str]] = {}
    for i in range(table.count):
        row = table.row(i)
        keys.setdefault(clean_text(_string(table, row, 24)), []).append(_string(table, row, 0))
    classes = class_names(extract)
    wanted = []
    for quest in data.get("quests", []):
        lists = [("unlock", quest.get("unlock", [])), ("start", quest.get("start", [])),
                 ("done", quest.get("done", [])), ("window_closes", quest.get("window_closes", []))]
        lists += [(step.get("id"), step.get("signals", [])) for step in quest.get("steps", [])]
        for where, signals in lists:
            wanted += [(quest.get("id"), where, s["line"]) for s in signals if s.get("kind") == "npc" and s.get("line")]
    variants = absent = 0
    for quest, where, line in wanted:
        found = keys.get(clean_text(line), [])
        named = sorted({c for key in found for c in classes if re.search(r"(?<![A-Za-z])%s(?![a-z])" % re.escape(c), key)})
        if not found:
            absent += 1
            print("%s/%s: not in the table" % (quest, where), file=out)
        elif named:
            variants += 1
            print("%s/%s: CLASS VARIANT (%s): %s" % (quest, where, ", ".join(named), ", ".join(found)), file=out)
        else:
            print("%s/%s: %s" % (quest, where, ", ".join(found)), file=out)
    print("lines: %d exact NPC lines, %d a class's variant, %d not in the table"
          % (len(wanted), variants, absent), file=out)
    return 1 if variants else 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog="classlines",
        description="The classes' remark texts and ascendancies, read from the game's own tables (a static reading).")
    sub = p.add_subparsers(dest="command", required=True)

    def command(name, text, data_required):
        c = sub.add_parser(name, help=text, description=text)
        c.add_argument("--extract", type=Path, default=None,
                       help="the extract's root, holding data/balance, outside any git checkout "
                            "(default %%LOCALAPPDATA%%\\ExilePact2\\quest-tracker\\ggpk-extract\\extracted)")
        c.add_argument("--data", type=Path, required=data_required, help="the quest data to compare with or draft for")
        return c

    command("classes", "each class and its ascendancies; with --data, compared with its classes table", False)
    command("control", "reproduce the remarks rows the data ships, to prove the join", True)
    r = command("remarks", "draft the named classes' rows for the keys the data already ships", True)
    r.add_argument("--class", dest="classes", nargs="+", required=True, metavar="NAME")
    r.add_argument("--client", required=True, help="the client version the extract was taken from, e.g. 1.0.0")
    r.add_argument("--read", default=None, metavar="DATE", help="the date the table was read (default today)")
    r.add_argument("--out", type=Path, default=None, help="write the draft here, outside any git checkout")
    command("lines", "the table keys of every exact NPC line signal of the data", True)
    return p


def main(argv: list[str] | None = None, out=None, err=None) -> int:
    out, err = out or sys.stdout, err or sys.stderr
    args = build_parser().parse_args(argv)
    try:
        extract = args.extract or default_extract()
        refuse_extract_in_git(extract)
        if args.command == "classes":
            return cmd_classes(extract, args.data, out)
        if args.command == "control":
            return cmd_control(extract, args.data, out)
        if args.command == "lines":
            return cmd_lines(extract, args.data, out)
        read = args.read or _dt.date.today().isoformat()
        _dt.date.fromisoformat(read)
        return cmd_remarks(extract, args.data, args.classes, args.client, read, args.out, out, err)
    except MissingTable as error:
        print("classlines: error: %s" % error, file=err)
        return 2
    except ToolError as error:
        print("classlines: error: %s" % error, file=err)
        return 1
    except (OSError, ValueError, struct.error) as error:
        print("classlines: error: %s" % error, file=err)
        return 1


if __name__ == "__main__":
    sys.exit(main())
