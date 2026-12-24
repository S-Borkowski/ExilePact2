"""poe2db's spawn weights beside Craft of Exile 2's, tier by tier: compare them, and check the shipped weights.

Developer-only, offline, standard library only:

    py -3 -m tools.crafting_helper.coe2_weights compare [--cache DIR] [--data DIR] [--report FILE] [--research-out FILE]
    py -3 -m tools.crafting_helper.coe2_weights check [--data DIR] [--report FILE]

This tool makes no network request and imports no network module. Craft of
Exile 2's published data files are saved once, by hand (the owner's decision,
2026-12-18: "fetch it one time now to build the data, dont fetch it from the
tool itself"), into a snapshot folder, by default
`%LOCALAPPDATA%\\ExilePact2\\crafting-helper\\coe2-cache\\`, outside every
git checkout (a folder inside one is refused, as poe2db's cache is). The
folder holds the site's `data.json` and `localization/english.json` of one
data patch, saved as `data.json` and `english.json`, and an `index.json`
written by hand: `patch`, and under `files` one record per request (`name`,
`url`, `fetched`, `status`). `docs/crafting-helper/weight-comparison.md`
§ "How to rerun" gives the requests.

`compare` matches every ordinary (`normal`) tier of every pool of the data
folder, jewels included, to the site: the pool's class (an armour variant
`str_dex` is `<Class> (STR/DEX)`, a one-variant class its name, a jewel its
base name), the tier's side, its affix name case-folded and its required
level, among the modifiers the site weighs for that class. Where that key
names more than one of the site's modifiers, the value ranges decide: equal
ranges (each range and the list sorted) first, then ranges one side lists
in full among the other's (poe2db's pages hide some stats). A tier with no
such modifier, or whose only candidates have other ranges, is `unmatched`;
one left with several is `ambiguous`. A matched tier is sorted by its two
weights, a real weight being an integer above 1 (ADR 0002):

- `equal`: both real and equal;
- `differ`: both real and different, a discrepancy; poe2db's weight stays;
- `patched`: both real and different, and a patch in `weight_overrides.PATCHES`
  (the reviewed table of what patch notes changed) makes the site's weight
  exactly poe2db's older one: the site's weight is taken, through
  `weight-overrides.json`;
- `poe2db-only`: poe2db real, the site 1 or null: poe2db's weight stays;
- `coe2-only`: poe2db 1 or null, the site real: the site's weight is taken,
  through `weight-overrides.json`;
- `neither`: no real weight on either site.

Desecrated tiers are counted, not compared. `compare` writes the report
(sources, counts per class and variant, every discrepancy, the one-site-only
counts, how to rerun, and a fenced `json` block), and the research file in
`weight_overrides import`'s format holding the `coe2-only` rows and, each with
its `patch`, the `patched` ones. It writes
neither the data folder nor `weight-overrides.json`; its `pending` flags
say whether either should change: `poe2db_refresh` when `poe2db diff` sees a
change between the shipped data and `--data`, `overrides_import` when the
`coe2-only` or the `patched` set (key, weight and patch) differs from the
shipped override rows.

`check` recomputes from the data folder alone the three digests the block
holds (sha256 over the sorted `coe2-only` rows of `weight-overrides.json`,
over its sorted `patched` rows, and over the sorted real poe2db tier weights,
each row `[class, variant, mod, tier, weight]`, a patched one with its patch
after them), compares them and the counts they rest on with the
block, holds both `pending` flags to false, and exits 1 naming each
difference.

The report holds ids, class names and numbers only: no affix name and no
modifier text (AGENTS.md § "Legal").
"""
from __future__ import annotations

import argparse
import datetime as _dt
import hashlib
import json
import os
import sys
from pathlib import Path

from tools.crafting_helper.poe2db import (
    CLASS_TABLE,
    DEFAULT_DATA,
    OVERRIDES_FILE,
    PLACEHOLDER_WEIGHT,
    ToolError,
    changed_classes,
    dumps,
    load_data,
    refuse_inside_git,
)
from tools.crafting_helper.weight_overrides import backing_patch

SITE = "https://beta.craftofexile.com"
PAGE_URL = SITE + "/?game=poe2"
SOURCE = "Craft of Exile 2"
CACHE_INDEX = "index.json"
DATA_FILE = "data.json"
LANG_FILE = "english.json"
RESEARCH_FILE = "research-coe2-weights.json"
DEFAULT_REPORT = Path(__file__).resolve().parents[2] / "docs" / "crafting-helper" / "weight-comparison.md"
USER_AGENT = "ExilePact2-crafting-helper-coe2/1 (developer data snapshot, one-time, by hand; " \
             "+https://github.com/S-Borkowski/ExilePact2)"

CATEGORIES = ("equal", "differ", "patched", "poe2db-only", "coe2-only", "neither", "unmatched", "ambiguous")
DISCREPANCIES = ("differ", "unmatched", "ambiguous")
NOT_COMPARED = "desecrated-not-compared"
VARIANT_LABELS = {"str": "STR", "dex": "DEX", "int": "INT", "str_dex": "STR/DEX", "str_int": "STR/INT",
                  "dex_int": "DEX/INT", "str_dex_int": "STR/DEX/INT"}
# modgroups.entries[].type on the site
SIDES = {1: "prefix", 2: "suffix"}


def default_cache_dir() -> Path:
    base = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(base) / "ExilePact2" / "crafting-helper" / "coe2-cache"


def is_real(weight) -> bool:
    """A weight a source knows: an integer above poe2db's placeholder (ADR 0002)."""
    return isinstance(weight, int) and not isinstance(weight, bool) and weight > PLACEHOLDER_WEIGHT


def digest(rows: list[list]) -> str:
    text = json.dumps(sorted(rows), separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


# --------------------------------------------------------------------------
# The snapshot

def _embedded(path: Path, open_ch: str, close_ch: str):
    """The JSON a script file assigns (`coedata={...}`, `coelang=[...]`)."""
    try:
        text = path.read_text(encoding="utf-8")
        return json.loads(text[text.index(open_ch):text.rindex(close_ch) + 1])
    except (OSError, UnicodeDecodeError, ValueError) as err:
        raise ToolError("%s is not a readable snapshot file: %s" % (path, err)) from None


class Site:
    """Craft of Exile 2's data of one patch, as the comparison reads it."""

    def __init__(self, data: dict, labels: list, patch: str, read: str, data_url: str):
        self.patch, self.read, self.data_url = patch, read, data_url
        try:
            self.mods = {m["id"]: m for m in data["mods"]["entries"]}
            self.sides = {g["id"]: SIDES.get(g["type"]) for g in data["modgroups"]["entries"]}
            self.classes: dict[str, list[int]] = {}
            for entry in data["classes"]["entries"]:
                self.classes.setdefault(labels[entry["label"]], []).append(entry["id"])
            self.classmods = {int(cid): {int(mid): w for mid, w in weights.items()}
                              for cid, weights in data["classmods"].items()}
            self._keys: dict[int, dict[tuple, list[int]]] = {}
            self.labels = labels
        except (KeyError, TypeError, ValueError, IndexError) as err:
            raise ToolError("the snapshot's data file lacks a key the comparison needs: %r" % (err,)) from None

    def class_id(self, name: str) -> int | None:
        found = self.classes.get(name, [])
        return found[0] if len(found) == 1 else None

    def candidates(self, cid: int, side: str, name: str, level: int) -> list[int]:
        """The site's modifiers it weighs for class `cid` with this side, affix name and required level."""
        if cid not in self._keys:
            keys: dict[tuple, list[int]] = {}
            for mid in self.classmods.get(cid, {}):
                mod = self.mods.get(mid)
                if mod is None or self.sides.get(mod.get("group")) is None:
                    continue
                key = (self.sides[mod["group"]], str(self.labels[mod["label"]]).casefold(), mod["minlvl"])
                keys.setdefault(key, []).append(mid)
            self._keys[cid] = keys
        return sorted(self._keys[cid].get((side, str(name).casefold(), level), []))

    def ranges(self, mid: int) -> list[list]:
        return [stat["range"] for stat in self.mods[mid].get("stats") or []]

    def weight(self, cid: int, mid: int):
        return self.classmods.get(cid, {}).get(mid)


def load_site(cache: Path) -> Site:
    cache = Path(cache)
    refuse_inside_git(cache, "Craft of Exile 2 snapshot")
    try:
        index = json.loads((cache / CACHE_INDEX).read_text(encoding="utf-8"))
        files = {f["name"]: f for f in index["files"]}
        patch = index["patch"]
        data_rec = files[DATA_FILE]
        lang_rec = files[LANG_FILE]
    except (OSError, UnicodeDecodeError, ValueError, KeyError, TypeError) as err:
        raise ToolError("%s holds no usable %s (patch, and files with %s and %s): %r"
                        % (cache, CACHE_INDEX, DATA_FILE, LANG_FILE, err)) from None
    for rec in (data_rec, lang_rec):
        if rec.get("status") != 200:
            raise ToolError("%s: %s was saved with HTTP %r, not 200" % (cache, rec.get("name"), rec.get("status")))
        if "/json/poe2/%s/" % patch not in str(rec.get("url")):
            raise ToolError("%s: %s's url %r is not of data patch %s" % (cache, rec.get("name"), rec.get("url"),
                                                                         patch))
    data = _embedded(cache / DATA_FILE, "{", "}")
    labels = _embedded(cache / LANG_FILE, "[", "]")
    return Site(data, labels, patch, data_rec["fetched"], data_rec["url"])


# --------------------------------------------------------------------------
# Matching and sorting the tiers

_JEWEL_BASES = {page.variant: page.slug.replace("_", " ") for c in CLASS_TABLE if c.jewel for page in c.pages}
_JEWEL_CLASSES = {c.name for c in CLASS_TABLE if c.jewel}


def site_class(name: str, variant: str) -> str:
    """The site's class name for one of our pools."""
    if name in _JEWEL_CLASSES:
        return _JEWEL_BASES.get(variant, variant)
    if variant == "all":
        return name
    return "%s (%s)" % (name, VARIANT_LABELS.get(variant, variant.upper()))


def _norm(values) -> list[tuple]:
    return sorted(tuple(sorted(v)) for v in values or [])


def _within(small: list, large: list) -> bool:
    return all(small.count(v) <= large.count(v) for v in small)


def _match(site: Site, cid: int, side: str, tier: dict) -> tuple[str, list[int]]:
    """('matched', [mid]) or ('unmatched' | 'ambiguous', candidates)."""
    found = site.candidates(cid, side, tier.get("name"), tier.get("ilvl"))
    if not found:
        return "unmatched", []
    ours = _norm(tier.get("values"))
    exact = [m for m in found if _norm(site.ranges(m)) == ours]
    near = [m for m in found if _within(ours, _norm(site.ranges(m))) or _within(_norm(site.ranges(m)), ours)]
    for chosen in (exact, near):
        if len(chosen) == 1:
            return "matched", chosen
        if len(chosen) > 1:
            return "ambiguous", chosen
    return "unmatched", found


def sort_weights(poe2db, coe2) -> str:
    if is_real(poe2db) and is_real(coe2):
        return "equal" if poe2db == coe2 else "differ"
    if is_real(poe2db):
        return "poe2db-only"
    if is_real(coe2):
        return "coe2-only"
    return "neither"


def _variants(data: dict) -> list[str]:
    found = [p["variant"] for p in data.get("pages") or []]
    for mod in data.get("mods") or []:
        found += list(mod.get("tiers") or {})
    return list(dict.fromkeys(found))


def compare_data(classes: dict[str, dict], site: Site) -> dict:
    """Every tier sorted: {'pools': {(class, variant): counts}, 'rows': [...], 'settled': n}."""
    pools: dict[tuple, dict[str, int]] = {}
    rows: list[dict] = []
    settled = 0
    for name, data in classes.items():
        for variant in _variants(data):
            pools[(name, variant)] = dict.fromkeys(CATEGORIES + (NOT_COMPARED,), 0)
        for mod in data.get("mods") or []:
            for variant, tiers in (mod.get("tiers") or {}).items():
                counts = pools[(name, variant)]
                if mod.get("section") != "normal":
                    counts[NOT_COMPARED] += len(tiers)
                    continue
                cid = site.class_id(site_class(name, variant))
                for tier in tiers:
                    row = {"class": name, "variant": variant, "mod": mod["id"], "tier": tier["tier"],
                           "poe2db": tier.get("weight"), "coe2": None}
                    if cid is None:
                        status, found = "unmatched", []
                    else:
                        status, found = _match(site, cid, mod.get("kind"), tier)
                        if status == "matched" and len(site.candidates(cid, mod.get("kind"), tier.get("name"),
                                                                       tier.get("ilvl"))) > 1:
                            settled += 1
                    if status == "matched":
                        row["coe2"] = site.weight(cid, found[0])
                        row["category"] = sort_weights(row["poe2db"], row["coe2"])
                        patch = backing_patch(name, mod["id"], row["poe2db"], row["coe2"]) \
                            if row["category"] == "differ" else None
                        if patch is not None:
                            row.update(category="patched", patch=patch)
                    else:
                        row["category"] = status
                        row["coe2"] = [site.weight(cid, m) for m in found] if found else None
                    counts[row["category"]] += 1
                    rows.append(row)
    return {"pools": pools, "rows": rows, "settled": settled}


# --------------------------------------------------------------------------
# What the block holds

def coe2_only_rows(rows: list[dict]) -> list[list]:
    return sorted([r["class"], r["variant"], r["mod"], r["tier"], r["coe2"]] for r in rows
                  if r["category"] == "coe2-only")


def patched_rows(rows: list[dict]) -> list[list]:
    return sorted([r["class"], r["variant"], r["mod"], r["tier"], r["coe2"], r["patch"]] for r in rows
                  if r["category"] == "patched")


def poe2db_real_rows(classes: dict[str, dict]) -> list[list]:
    return sorted([name, variant, mod["id"], tier["tier"], tier["weight"]]
                  for name, data in classes.items() for mod in data.get("mods") or []
                  if mod.get("section") == "normal"
                  for variant, tiers in (mod.get("tiers") or {}).items() for tier in tiers
                  if is_real(tier.get("weight")))


def override_rows(data_dir: Path) -> tuple[list[list], list[list]]:
    """The shipped override rows: those over a placeholder, and those a patch backs, each with its patch."""
    path = Path(data_dir) / OVERRIDES_FILE
    try:
        rows = json.loads(path.read_bytes().decode("utf-8"))["rows"]
        return (sorted([r["class"], r["variant"], r["mod"], r["tier"], r["weight"]] for r in rows
                       if "patch" not in r),
                sorted([r["class"], r["variant"], r["mod"], r["tier"], r["weight"], r["patch"]] for r in rows
                       if "patch" in r))
    except FileNotFoundError:
        return [], []
    except (OSError, UnicodeDecodeError, ValueError, KeyError, TypeError) as err:
        raise ToolError("%s is not a readable override file: %r" % (path, err)) from None


def poe2db_read(classes: dict[str, dict]) -> str:
    found = sorted({p["fetched"] for data in classes.values() for p in data.get("pages") or [] if p.get("fetched")})
    return " to ".join(dict.fromkeys([found[0], found[-1]])) if found else "never"


def block(classes: dict[str, dict], site: Site, result: dict, shipped: dict[str, dict],
          shipped_overrides: tuple[list[list], list[list]]) -> dict:
    total = dict.fromkeys(CATEGORIES + (NOT_COMPARED,), 0)
    for counts in result["pools"].values():
        for key, n in counts.items():
            total[key] += n
    coe2_rows = coe2_only_rows(result["rows"])
    patched = patched_rows(result["rows"])
    real = poe2db_real_rows(classes)
    return {
        "poe2db_read": poe2db_read(classes),
        "coe2_read": site.read,
        "coe2_patch": site.patch,
        "coe2_url": PAGE_URL,
        "coe2_data_url": site.data_url,
        "counts": {"tiers": total, "poe2db_real": len(real), "coe2_only_rows": len(coe2_rows),
                   "patched_rows": len(patched), "settled_by_ranges": result["settled"]},
        "digests": {"coe2_only": digest(coe2_rows), "patched": digest(patched), "poe2db_real": digest(real)},
        "pending": {"poe2db_refresh": bool(changed_classes(shipped, classes)),
                    "overrides_import": (coe2_rows, patched) != tuple(shipped_overrides)},
    }


# --------------------------------------------------------------------------
# The report

_HEADS = {"equal": "equal", "differ": "differ", "patched": "patched", "poe2db-only": "poe2db only",
          "coe2-only": "Craft of Exile 2 only", "neither": "neither", "unmatched": "unmatched", "ambiguous": "ambiguous",
          NOT_COMPARED: "desecrated, not compared"}


def _show(value) -> str:
    if value is None:
        return "none"
    if isinstance(value, list):
        return " or ".join(_show(v) for v in value) or "none"
    return str(value)


def report_text(result: dict, meta: dict, today: str) -> str:
    total = meta["counts"]["tiers"]
    pending = meta["pending"]
    lines = [
        "# Spawn weights: poe2db beside Craft of Exile 2",
        "",
        "Written by `py -3 -m tools.crafting_helper.coe2_weights compare` on %s; `py -3 -m "
        "tools.crafting_helper.coe2_weights check` holds the shipped weights to the block at the end. "
        "Ids, class names and numbers only: no affix name and no modifier text. The policy is "
        "[ADR 0002](../adr/0002-crafting-helper-weight-sources.md)." % today,
        "",
        "## Sources",
        "",
        "- poe2db (https://poe2db.tw/us/, one item-class page per pool): the compared data's pages were "
        "fetched %s." % meta["poe2db_read"],
        "- Craft of Exile 2 (%s): data patch %s, its data file (%s) and English labels read %s, once, by "
        "hand; no tool fetches the site." % (meta["coe2_url"], meta["coe2_patch"], meta["coe2_data_url"],
                                            meta["coe2_read"]),
        "- A real weight is an integer above %d. poe2db prints %d where it has no weight (ADR 0002)."
        % (PLACEHOLDER_WEIGHT, PLACEHOLDER_WEIGHT),
        "",
        "## Counts",
        "",
        "Every ordinary tier of every pool, jewels included, is matched to the site by class, side, affix "
        "name and required level among the modifiers the site weighs for the class; where that names more "
        "than one, the value ranges decide (%d tiers were settled so). `equal` and `differ`: both sites "
        "weigh the tier. `patched`: both do, and a patch note backs the difference. `poe2db only`: "
        "the site shows 1 or nothing. `Craft of Exile 2 only`: poe2db shows "
        "its placeholder. `neither`: no weight on either site. Desecrated tiers are counted, not compared."
        % meta["counts"]["settled_by_ranges"],
        "",
        "| Class | Variant | " + " | ".join(_HEADS[c] for c in CATEGORIES + (NOT_COMPARED,)) + " |",
        "|---|---|" + "---|" * (len(CATEGORIES) + 1),
    ]
    for (name, variant), counts in result["pools"].items():
        lines.append("| %s | %s | %s |" % (name, variant, " | ".join(str(counts[c]) for c in
                                                                     CATEGORIES + (NOT_COMPARED,))))
    lines.append("| **All** | | %s |" % " | ".join("**%d**" % total[c] for c in CATEGORIES + (NOT_COMPARED,)))
    lines += ["", "## Discrepancies", ""]
    found = [r for r in result["rows"] if r["category"] in DISCREPANCIES]
    if not found:
        lines.append("None: no tier is weighed by both sites with different values%s, and every tier matched "
                     "exactly one of the site's modifiers."
                     % (" but the ones a patch note backs" if total["patched"] else ""))
    else:
        lines += ["A `differ` row keeps poe2db's weight. An `unmatched` or `ambiguous` row is a difference of "
                  "shape, not of weight: no modifier, or several, on the site for the tier.", "",
                  "| Class | Variant | Modifier id | Tier | Kind | poe2db | Craft of Exile 2 |",
                  "|---|---|---|---|---|---|---|"]
        for r in found:
            lines.append("| %s | %s | `%s` | %d | %s | %s | %s |" % (r["class"], r["variant"], r["mod"], r["tier"],
                                                                     r["category"], _show(r["poe2db"]),
                                                                     _show(r["coe2"])))
    lines += ["", "## Backed by a patch note", ""]
    backed = [r for r in result["rows"] if r["category"] == "patched"]
    if not backed:
        lines.append("None: no difference between the two sites is one a patch note states.")
    else:
        lines += ["poe2db still shows the weight from before the patch; the patch's notes state how much more or "
                  "less often the modifier rolls, and the site's weight is exactly that. These tiers take the "
                  "site's weight, through `weight-overrides.json` (ADR 0002); the reviewed table of changes is "
                  "`PATCHES` in `tools/crafting_helper/weight_overrides.py`.", "",
                  "| Class | Variant | Modifier id | Tier | Patch | poe2db | Craft of Exile 2 |",
                  "|---|---|---|---|---|---|---|"]
        for r in backed:
            lines.append("| %s | %s | `%s` | %d | %s | %s | %s |" % (r["class"], r["variant"], r["mod"], r["tier"],
                                                                     r["patch"], r["poe2db"], r["coe2"]))
    lines += [
        "",
        "## One site only",
        "",
        "A tier only one site weighs takes that site's weight. poe2db's stays in the class data; Craft of "
        "Exile 2's enters through `apps/crafting-helper/data/weight-overrides.json`, one row per tier, over a "
        "real poe2db weight only where a patch note backs it (ADR 0002). A tier neither site weighs stays unknown.",
        "",
        "| Class | poe2db only | Craft of Exile 2 only | neither |",
        "|---|---|---|---|",
    ]
    by_class: dict[str, dict[str, int]] = {}
    for (name, _), counts in result["pools"].items():
        mine = by_class.setdefault(name, {"poe2db-only": 0, "coe2-only": 0, "neither": 0})
        for key in mine:
            mine[key] += counts[key]
    for name, counts in by_class.items():
        lines.append("| %s | %d | %d | %d |" % (name, counts["poe2db-only"], counts["coe2-only"], counts["neither"]))
    lines += [
        "",
        "The Craft of Exile 2 only set (%d rows) with the patched set (%d rows) %s the shipped "
        "`weight-overrides.json` by key and weight: %s."
        % (meta["counts"]["coe2_only_rows"], meta["counts"]["patched_rows"],
           "differs from" if pending["overrides_import"] else "equals",
           "re-import it from the research file" if pending["overrides_import"]
           else "the shipped file stays as it is, with its read date"),
        "The compared poe2db data %s the shipped class data: %s."
        % ("differs from" if pending["poe2db_refresh"] else "is", "replace the shipped data with the fresh "
           "extract" if pending["poe2db_refresh"] else "nothing to replace"),
        "",
        "## How to rerun",
        "",
        "1. Save Craft of Exile 2's data once, by hand, into a folder outside every checkout (default "
        "`%LOCALAPPDATA%\\ExilePact2\\crafting-helper\\coe2-cache\\`): four requests, at least 3 s apart, "
        "HTTP 200 only. Read the patch from the page's two `json/poe2/<patch>/` script paths.",
        "",
        "   ```sh",
        "   UA=\"%s\"" % USER_AGENT,
        "   curl -sS --compressed -A \"$UA\" -o robots.txt %s/robots.txt" % SITE,
        "   curl -sS --compressed -A \"$UA\" -o poe2.html \"%s\"" % PAGE_URL,
        "   curl -sS --compressed -A \"$UA\" -o data.json \"%s/json/poe2/<patch>/data.json\"" % SITE,
        "   curl -sS --compressed -A \"$UA\" -o english.json \"%s/json/poe2/<patch>/localization/english.json\""
        % SITE,
        "   ```",
        "",
        "   Write `index.json` beside them: `patch`, and `files`, one record per request with `name`, `url`, "
        "`fetched` and `status`.",
        "2. Re-read poe2db into a fresh cache and folder outside the checkout, and see what moved: "
        "`py -3 -m tools.crafting_helper.poe2db fetch --cache <fresh> --max-age 0`, `py -3 -m "
        "tools.crafting_helper.poe2db extract --cache <fresh> --out <scratch>`, `py -3 -m "
        "tools.crafting_helper.poe2db diff apps/crafting-helper/data <scratch>`.",
        "3. `py -3 -m tools.crafting_helper.coe2_weights compare --data <the data that will ship> "
        "--research-out <outside the checkout>` rewrites this report and the research file.",
        "4. If `pending.poe2db_refresh` is true, extract into `apps/crafting-helper/data`; if "
        "`pending.overrides_import` is true, `py -3 -m tools.crafting_helper.weight_overrides import "
        "<research file>`; then compare again against the shipped data.",
        "5. `py -3 -m tools.crafting_helper.coe2_weights check` exits 0 when the shipped weights are the ones "
        "this report describes.",
        "",
        "## Block",
        "",
        "Read by `check`. Digests are sha256 over the sorted `[class, variant, mod, tier, weight]` rows, "
        "compact JSON: `coe2_only` over the Craft of Exile 2 only rows, `patched` over the patched rows, each "
        "with its patch as a sixth value, `poe2db_real` over every real poe2db weight of an ordinary tier.",
        "",
        "```json",
        json.dumps(meta, indent=2, ensure_ascii=False),
        "```",
        "",
    ]
    return "\n".join(lines)


def research(result: dict, site: Site) -> dict:
    """The `coe2-only` and `patched` rows, in `weight_overrides import`'s research format."""
    return {
        "source": SOURCE,
        "url": PAGE_URL,
        "site_version": "data patch %s" % site.patch,
        "fetched": site.read,
        "rows": [dict({"class": r["class"], "variant": r["variant"], "mod_id": r["mod"], "tier": r["tier"],
                       "poe2db_weight": r["poe2db"], "coe2_weight": r["coe2"], "reason": None},
                      **({"patch": r["patch"]} if r["category"] == "patched" else {}))
                 for r in sorted(result["rows"], key=lambda r: (r["class"], r["variant"], r["mod"], r["tier"]))
                 if r["category"] in ("coe2-only", "patched")],
    }


def compare(cache: Path | None = None, data_dir: Path | None = None, report: Path | None = None,
            research_out: Path | None = None, shipped_dir: Path | None = None, today=None, out=None) -> dict:
    """Write the report and the research file; returns the block."""
    out = out or sys.stdout
    cache = Path(cache) if cache is not None else default_cache_dir()
    data_dir = Path(data_dir) if data_dir is not None else DEFAULT_DATA
    shipped_dir = Path(shipped_dir) if shipped_dir is not None else DEFAULT_DATA
    report = Path(report) if report is not None else DEFAULT_REPORT
    research_out = Path(research_out) if research_out is not None else cache / RESEARCH_FILE
    refuse_inside_git(research_out, "Craft of Exile 2 research file")
    today = (today or _dt.date.today)()
    site = load_site(cache)
    classes = load_data(data_dir)
    shipped = classes if shipped_dir.resolve() == data_dir.resolve() else load_data(shipped_dir)
    result = compare_data(classes, site)
    meta = block(classes, site, result, shipped, override_rows(shipped_dir))
    report.parent.mkdir(parents=True, exist_ok=True)
    with open(report, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(report_text(result, meta, today.isoformat()))
    research_out.parent.mkdir(parents=True, exist_ok=True)
    with open(research_out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(dumps(research(result, site)))
    total = meta["counts"]["tiers"]
    print("wrote %s: %s" % (report, ", ".join("%s %d" % (c, total[c]) for c in CATEGORIES + (NOT_COMPARED,))),
          file=out)
    print("wrote %s: %d rows, %d of them backed by a patch"
          % (research_out, meta["counts"]["coe2_only_rows"] + meta["counts"]["patched_rows"],
             meta["counts"]["patched_rows"]), file=out)
    print("pending: poe2db_refresh %s, overrides_import %s"
          % (str(meta["pending"]["poe2db_refresh"]).lower(), str(meta["pending"]["overrides_import"]).lower()),
          file=out)
    return meta


# --------------------------------------------------------------------------
# Check

def read_block(text: str) -> dict:
    text = text.replace("\r\n", "\n")
    start = text.find("```json\n")
    end = text.find("\n```", start + 1)
    if start < 0 or end < 0:
        raise ToolError("the report holds no ```json block")
    try:
        found = json.loads(text[start + len("```json\n"):end])
    except ValueError as err:
        raise ToolError("the report's json block does not parse: %s" % err) from None
    if not isinstance(found, dict):
        raise ToolError("the report's json block is not an object")
    return found


def check_block(found: dict, classes: dict[str, dict], overrides: tuple[list[list], list[list]]) -> list[str]:
    """Every way the shipped data and override rows (`override_rows`) are not what the block describes."""
    problems = []
    ordinary, patched = overrides
    digests = found.get("digests") if isinstance(found.get("digests"), dict) else {}
    counts = found.get("counts") if isinstance(found.get("counts"), dict) else {}
    tiers = counts.get("tiers") if isinstance(counts.get("tiers"), dict) else {}
    if "patched" not in digests or "patched_rows" not in counts or "patched" not in tiers:
        problems.append("the block holds no patched count and digest: the report was written before patched rows "
                        "were compared; run `compare` again")
    real = poe2db_real_rows(classes)
    for name, rows in (("coe2_only", ordinary), ("patched", patched), ("poe2db_real", real)):
        if digests.get(name) != digest(rows):
            problems.append("digests.%s is %r; the shipped data gives %s" % (name, digests.get(name), digest(rows)))
    for name, want in (("coe2_only_rows", len(ordinary)), ("patched_rows", len(patched)),
                       ("poe2db_real", len(real))):
        if counts.get(name) != want:
            problems.append("counts.%s is %r; the shipped data gives %d" % (name, counts.get(name), want))
    for name, rows in (("coe2-only", ordinary), ("patched", patched)):
        if tiers.get(name) != len(rows):
            problems.append("counts.tiers.%s is %r; weight-overrides.json holds %d such rows"
                            % (name, tiers.get(name), len(rows)))
    pending = found.get("pending") if isinstance(found.get("pending"), dict) else {}
    for name in ("poe2db_refresh", "overrides_import"):
        if pending.get(name) is not False:
            problems.append("pending.%s is %r, not false: the shipped weights are not the compared ones"
                            % (name, pending.get(name)))
    return problems


def check(data_dir: Path | None = None, report: Path | None = None, out=None) -> list[str]:
    out = out or sys.stdout
    data_dir = Path(data_dir) if data_dir is not None else DEFAULT_DATA
    report = Path(report) if report is not None else DEFAULT_REPORT
    try:
        found = read_block(report.read_bytes().decode("utf-8"))
        problems = check_block(found, load_data(data_dir), override_rows(data_dir))
    except (OSError, UnicodeDecodeError) as err:
        problems = ["%s: %s" % (report, err)]
    except ToolError as err:
        problems = ["%s: %s" % (report, err)]
    for problem in problems:
        print(problem, file=out)
    print("%s: %s" % (report, "%d problem(s)" % len(problems) if problems else "matches the shipped weights"),
          file=out)
    return problems


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.crafting_helper.coe2_weights",
        description="Developer-only, offline: compare poe2db's spawn weights with a saved snapshot of Craft of "
                    "Exile 2's data, tier by tier, or check the shipped weights against the report.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{compare,check}")
    c = sub.add_parser("compare", help="write the comparison report and the research file")
    c.add_argument("--cache", type=Path, default=None,
                   help="the snapshot folder, outside any git checkout "
                        "(default %%LOCALAPPDATA%%\\ExilePact2\\crafting-helper\\coe2-cache)")
    c.add_argument("--data", type=Path, default=None, help="data folder (default apps/crafting-helper/data)")
    c.add_argument("--report", type=Path, default=None,
                   help="report file (default docs/crafting-helper/weight-comparison.md)")
    c.add_argument("--research-out", type=Path, default=None,
                   help="research file for weight_overrides import, outside any git checkout "
                        "(default %s in the snapshot folder)" % RESEARCH_FILE)
    k = sub.add_parser("check", help="hold the shipped weights to the report's block")
    k.add_argument("--data", type=Path, default=None, help="data folder (default apps/crafting-helper/data)")
    k.add_argument("--report", type=Path, default=None,
                   help="report file (default docs/crafting-helper/weight-comparison.md)")
    return parser


def main(argv: list[str] | None = None, today=None) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.command == "compare":
            compare(args.cache, args.data, args.report, args.research_out, today=today)
            return 0
        return 1 if check(args.data, args.report) else 0
    except ToolError as err:
        print("coe2_weights: error: %s" % err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
