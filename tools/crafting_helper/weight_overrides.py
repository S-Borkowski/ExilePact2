"""Craft of Exile 2's weights for the tiers poe2db shows only its placeholder for: import them, and check the file.

Developer-only, offline:

    py -3 -m tools.crafting_helper.weight_overrides import RESEARCH.json... [--data DIR]
    py -3 -m tools.crafting_helper.weight_overrides check [--data DIR]

poe2db prints a weight of 1 where it has no real one, and the crafting helper
reads a pool holding such a tier as unknown. `apps/crafting-helper/data/
weight-overrides.json` gives some of those tiers another source's weight, row
by row; `ch-data` applies each row when it loads the class file, refuses one
that does not fit it, and every chance that counts a row names its source.

`import` reads research files (JSON: `source`, `url`, `site_version`,
`fetched`, and `rows`, each with `class`, `variant`, `mod_id`, `tier`,
`poe2db_weight`, `coe2_weight` and `reason`; any other key of a row, its
modifier text among them, is never copied) and writes the shipped file from
them and the shipped class data, nothing else. A row is imported when its
class, variant, modifier id and tier are a tier of the class file's ordinary
(`normal`) pool whose weight there is poe2db's placeholder, its own
`poe2db_weight` is that placeholder, the research file's `site_version` names
a 1.0 data patch, and its `coe2_weight` is an integer above 1 with no
`reason`. A row with no usable value is left out and counted. A row that does
not fit the data (no such tier, a tier poe2db has a real weight for, a
placeholder the class file no longer shows, a tier given twice) stops the
import with every misfit printed, and nothing is written: the research file is
stale and has to be looked up again, never adjusted here.

Each imported row keeps both values: `weight` is the site's, `poe2db` is 1.
`source` is `Craft of Exile 2`, `url` and `read` the research file's `url` and
`fetched`. A row is flagged `estimate` when every looked-up tier of its
(class, variant, modifier) reads 500 and the class data weighs that modifier
500 in no other pool (class and variant): possibly the site's flat default
rather than a value it gathered. It is imported and counted all the same, and
a chance that counts it says so. The rows are sorted, so a second run writes
the same bytes.

`check` reads only the shipped file and the shipped class data, holds every
row to the rules above (the estimate flag worked out again), and the file to
the bytes `import` writes; it prints each problem and exits 1 on any.

The file holds names, ids and numbers only (AGENTS.md § "Legal").
"""
from __future__ import annotations

import argparse
import datetime as _dt
import json
import re
import sys
from pathlib import Path

from tools.crafting_helper.poe2db import (
    DEFAULT_DATA,
    OVERRIDE_ROW_KEYS,
    OVERRIDES_FILE,
    PLACEHOLDER_WEIGHT,
    ToolError,
    dumps,
    load_data,
)

SCHEMA = 1
SOURCE = "Craft of Exile 2"
# A weight the site gives every tier of a modifier alike, when poe2db never
# weighs that modifier so, may be its default rather than a gathered value.
FLAT_WEIGHT = 500
_PATCH_1_0 = re.compile(r"\bdata patch 1\.0(\.\d+)*\b")
_RESEARCH_KEYS = ("source", "url", "site_version", "fetched", "rows")


def _is_iso_date(value) -> bool:
    try:
        return _dt.date.fromisoformat(value).isoformat() == value
    except (TypeError, ValueError):
        return False


def _is_int(value) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


# --------------------------------------------------------------------------
# The class data, as the rows are held to it

class Tiers:
    """The ordinary pool's tiers of the shipped class data, by (class, variant, modifier id, tier)."""

    def __init__(self, classes: dict[str, dict]):
        self.weight: dict[tuple, object] = {}
        # Modifier id -> the pools (class, variant) where poe2db itself weighs a tier of it 500.
        self.flat_elsewhere: dict[str, set[tuple]] = {}
        for name, data in classes.items():
            for mod in data.get("mods") or []:
                if mod.get("section") != "normal":
                    continue
                for variant, tiers in (mod.get("tiers") or {}).items():
                    for tier in tiers:
                        self.weight[(name, variant, mod["id"], tier["tier"])] = tier.get("weight")
                        if tier.get("weight") == FLAT_WEIGHT:
                            self.flat_elsewhere.setdefault(mod["id"], set()).add((name, variant))

    def misfit(self, key: tuple) -> str | None:
        """Why a row aimed at `key` cannot stand in the data, or None."""
        if key not in self.weight:
            return "the class data's ordinary pool has no such tier"
        if self.weight[key] != PLACEHOLDER_WEIGHT:
            return "poe2db's weight for the tier is %r, not its placeholder %d" % (self.weight[key],
                                                                                 PLACEHOLDER_WEIGHT)
        return None

    def estimates(self, rows: list[dict]) -> set[tuple]:
        """The (class, variant, modifier) entries of `rows` to flag `estimate`."""
        by_entry: dict[tuple, list[int]] = {}
        for row in rows:
            by_entry.setdefault((row["class"], row["variant"], row["mod"]), []).append(row["weight"])
        flagged = set()
        for (name, variant, mod), weights in by_entry.items():
            elsewhere = self.flat_elsewhere.get(mod, set()) - {(name, variant)}
            if all(w == FLAT_WEIGHT for w in weights) and not elsewhere:
                flagged.add((name, variant, mod))
        return flagged


def _row_label(row: dict) -> str:
    return "%s %s %s T%s" % (row.get("class"), row.get("variant"), row.get("mod_id", row.get("mod")),
                             row.get("tier"))


# --------------------------------------------------------------------------
# Import

def _research_problems(name: str, research) -> list[str]:
    if not isinstance(research, dict) or any(k not in research for k in _RESEARCH_KEYS):
        return ["%s: not a research file (it needs %s)" % (name, ", ".join(_RESEARCH_KEYS))]
    problems = []
    if not isinstance(research["site_version"], str) or not _PATCH_1_0.search(research["site_version"]):
        problems.append("%s: site_version %r names no 1.0 data patch; refused"
                        % (name, research["site_version"]))
    if not isinstance(research["url"], str) or not research["url"].startswith("https://"):
        problems.append("%s: url %r is not an https address" % (name, research["url"]))
    if not _is_iso_date(research["fetched"]):
        problems.append("%s: fetched %r is not an ISO date" % (name, research["fetched"]))
    if not isinstance(research["rows"], list) or not all(isinstance(r, dict) for r in research["rows"]):
        problems.append("%s: rows is not a list of objects" % name)
    return problems


def build(research_files: list[tuple[str, dict]], classes: dict[str, dict]) -> tuple[dict, list[str], int]:
    """(the shipped file, every misfit, how many rows had no usable value) from parsed research files."""
    problems: list[str] = []
    for name, research in research_files:
        problems += _research_problems(name, research)
    if problems:
        return {}, problems, 0
    tiers = Tiers(classes)
    rows: list[dict] = []
    seen: set[tuple] = set()
    skipped = 0
    for name, research in research_files:
        for row in research["rows"]:
            key = (row.get("class"), row.get("variant"), row.get("mod_id"), row.get("tier"))
            misfit = tiers.misfit(key)
            if misfit is None and row.get("poe2db_weight") != PLACEHOLDER_WEIGHT:
                misfit = "its poe2db_weight %r is not poe2db's placeholder" % (row.get("poe2db_weight"),)
            if misfit is None and key in seen:
                misfit = "the tier is given twice"
            if misfit is not None:
                problems.append("%s: %s: %s" % (name, _row_label(row), misfit))
                continue
            seen.add(key)
            value = row.get("coe2_weight")
            if row.get("reason") or not _is_int(value) or value <= PLACEHOLDER_WEIGHT:
                skipped += 1
                continue
            rows.append({"class": key[0], "variant": key[1], "mod": key[2], "tier": key[3], "weight": value,
                         "source": SOURCE, "url": research["url"], "read": research["fetched"],
                         "poe2db": PLACEHOLDER_WEIGHT})
    if problems:
        return {}, problems, skipped
    flagged = tiers.estimates(rows)
    for row in rows:
        if (row["class"], row["variant"], row["mod"]) in flagged:
            row["estimate"] = True
    rows.sort(key=_sort_key)
    return {"schema": SCHEMA, "source_note": source_note(research_files, rows, skipped), "rows": rows}, [], skipped


def _sort_key(row: dict) -> tuple:
    return (row["class"], row["variant"], row["mod"], row["tier"])


def _tier_weights(rows: list[dict], name: str, mod: str, count: int) -> list[int]:
    found = sorted((r["tier"], r["weight"]) for r in rows if r["class"] == name and r["mod"] == mod)
    return [weight for _, weight in found[:count]]


def source_note(research_files: list[tuple[str, dict]], rows: list[dict], skipped: int) -> str:
    """What the file is, from its rows and the research files it was imported from."""
    urls = sorted({r["url"] for _, r in research_files})
    dates = sorted({r["fetched"] for _, r in research_files})
    versions = sorted({r["site_version"] for _, r in research_files})
    flagged = sum(1 for row in rows if row.get("estimate"))
    entries = {(r["class"], r["variant"], r["mod"]) for r in rows if r.get("estimate")}
    note = (
        "Spawn weights from Craft of Exile 2 (%s, read %s; the site's version: %s) for tiers of the ordinary "
        "pool that poe2db shows only its placeholder weight %d for, one row per tier, written by "
        "`py -3 -m tools.crafting_helper.weight_overrides import`. weight is the site's value, poe2db the value "
        "poe2db shows (%d). The site credits community-gathered data for its Path of Exile 2 weights; whether "
        "a weight holds in the game is not established. %d rows; %d of them, in %d modifier entries, are "
        "flagged estimate: every looked-up tier of the modifier in that pool reads %d and poe2db weighs that "
        "modifier %d in no other pool, possibly the site's flat default. %d looked-up rows had no usable value "
        "and are left out."
        % (", ".join(urls), " and ".join(dates), "; ".join(versions), PLACEHOLDER_WEIGHT, PLACEHOLDER_WEIGHT,
           len(rows), flagged, len(entries), FLAT_WEIGHT, FLAT_WEIGHT, skipped)
    )
    crit = "suffix-increased-critical-hit-chance"
    dagger, sword = _tier_weights(rows, "Daggers", crit, 3), _tier_weights(rows, "One Hand Swords", crit, 3)
    if dagger == [250, 500, 500] and sword == [125, 250, 500]:
        note += (" Daggers' critical hit chance reads 250, 500, 500 on its three best tiers where One Hand "
                 "Swords' reads 125, 250, 500: possibly a slip on the site, imported as given.")
    return note


def import_files(paths: list[Path], data_dir: Path | None = None, out=None) -> list[str]:
    """Write the shipped file from the research files at `paths`; every misfit, and nothing written on any."""
    out = out or sys.stdout
    data_dir = Path(data_dir) if data_dir is not None else DEFAULT_DATA
    research_files = []
    for path in paths:
        try:
            research_files.append((Path(path).name, json.loads(Path(path).read_text(encoding="utf-8"))))
        except (OSError, UnicodeDecodeError, ValueError) as err:
            raise ToolError("%s: %s" % (path, err)) from None
    data, problems, skipped = build(research_files, load_data(data_dir))
    for problem in problems:
        print(problem, file=out)
    if problems:
        print("%d misfit(s); nothing written" % len(problems), file=out)
        return problems
    target = data_dir / OVERRIDES_FILE
    with open(target, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(dumps(data))
    flagged = sum(1 for row in data["rows"] if row.get("estimate"))
    print("wrote %s: %d rows, %d flagged estimate, %d without a usable value left out"
          % (target, len(data["rows"]), flagged, skipped), file=out)
    return []


# --------------------------------------------------------------------------
# Check

def check_file(data: dict, text: str, classes: dict[str, dict]) -> list[str]:
    """Every problem with the shipped file `data` (read from `text`) against the class data."""
    if not isinstance(data, dict) or set(data) != {"schema", "source_note", "rows"}:
        return ["the file holds exactly schema, source_note and rows"]
    problems = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not isinstance(data["source_note"], str) or not data["source_note"]:
        problems.append("source_note is empty")
    rows = data["rows"]
    if not isinstance(rows, list) or not all(isinstance(r, dict) for r in rows):
        return problems + ["rows is not a list of objects"]
    tiers = Tiers(classes)
    seen: set[tuple] = set()
    good: list[dict] = []
    for row in rows:
        label = _row_label(row)
        keys = set(row)
        if not set(OVERRIDE_ROW_KEYS) <= keys or keys - set(OVERRIDE_ROW_KEYS) - {"estimate"}:
            problems.append("%s: its keys are %s" % (label, ", ".join(sorted(keys))))
            continue
        if "estimate" in row and row["estimate"] is not True:
            problems.append("%s: estimate is true or absent" % label)
        if not _is_int(row["weight"]) or row["weight"] <= PLACEHOLDER_WEIGHT:
            problems.append("%s: weight %r is not a weight" % (label, row["weight"]))
        if row["poe2db"] != PLACEHOLDER_WEIGHT:
            problems.append("%s: poe2db is %r, not the placeholder %d" % (label, row["poe2db"], PLACEHOLDER_WEIGHT))
        if not isinstance(row["source"], str) or not row["source"]:
            problems.append("%s: no source" % label)
        if not isinstance(row["url"], str) or not row["url"].startswith("https://"):
            problems.append("%s: url %r is not an https address" % (label, row["url"]))
        if not _is_iso_date(row["read"]):
            problems.append("%s: read %r is not an ISO date" % (label, row["read"]))
        key = (row["class"], row["variant"], row["mod"], row["tier"])
        misfit = tiers.misfit(key)
        if misfit:
            problems.append("%s: %s" % (label, misfit))
        if key in seen:
            problems.append("%s: the tier is given twice" % label)
        seen.add(key)
        good.append(row)
    flagged = tiers.estimates([r for r in good if _is_int(r["weight"])])
    for row in good:
        want = (row["class"], row["variant"], row["mod"]) in flagged
        if want != bool(row.get("estimate")):
            problems.append("%s: estimate should be %s" % (_row_label(row), "true" if want else "absent"))
    if not problems:
        if rows != sorted(rows, key=_sort_key):
            problems.append("rows are not sorted by class, variant, mod and tier")
        if text != dumps(data):
            problems.append("not written as import writes it")
    return problems


def check(data_dir: Path | None = None, out=None) -> list[str]:
    out = out or sys.stdout
    data_dir = Path(data_dir) if data_dir is not None else DEFAULT_DATA
    path = data_dir / OVERRIDES_FILE
    try:
        text = path.read_bytes().decode("utf-8").replace("\r\n", "\n")
        data = json.loads(text)
    except (OSError, UnicodeDecodeError, ValueError) as err:
        problems = ["%s: %s" % (path, err)]
    else:
        problems = check_file(data, text, load_data(data_dir))
    for problem in problems:
        print(problem, file=out)
    print("%s: %s" % (path, "%d problem(s)" % len(problems) if problems else "clean"), file=out)
    return problems


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.crafting_helper.weight_overrides",
        description="Developer-only, offline: write weight-overrides.json from looked-up research files, "
                    "or check it against the class data.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{import,check}")
    i = sub.add_parser("import", help="write weight-overrides.json from research files")
    i.add_argument("research", type=Path, nargs="+", help="research JSON files")
    i.add_argument("--data", type=Path, default=None, help="data folder (default apps/crafting-helper/data)")
    c = sub.add_parser("check", help="hold weight-overrides.json to the import's rules and the class data")
    c.add_argument("--data", type=Path, default=None, help="data folder (default apps/crafting-helper/data)")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.command == "import":
            return 1 if import_files(args.research, args.data) else 0
        return 1 if check(args.data) else 0
    except ToolError as err:
        print("weight_overrides: error: %s" % err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
