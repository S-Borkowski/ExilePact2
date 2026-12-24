"""poe2db.tw's item-class modifier pages: fetch them politely and write the crafting helper's data.

Developer-only. This is the one piece of the crafting helper that touches the
network, and it only ever asks poe2db.tw:

    py -3 -m tools.crafting_helper.poe2db fetch [--cache DIR] [--delay S] [--max-age DAYS]
    py -3 -m tools.crafting_helper.poe2db extract [--cache DIR] [--out DIR]
    py -3 -m tools.crafting_helper.poe2db check [--data DIR]
    py -3 -m tools.crafting_helper.poe2db diff OLD NEW [--out FILE]

`fetch` reads robots.txt, then every page of the class table and of the list
pages below (currency, omens, catalysts, essences, liquid emotions) that is not
fresh in the cache: one request at a time, at least `--delay` seconds apart
(default 3, never under 2, raised to robots.txt's `Crawl-delay` when that is
longer), with a User-Agent naming this tool and repository. A page fetched
within `--max-age` days (default 7) is not asked again; when every page is
fresh nothing is asked at all, robots.txt included. A page that answers
anything but HTTP 200 stops the run with an error and leaves its cache entry
as it was. The cache, by default
`%LOCALAPPDATA%\\ExilePact2\\crafting-helper\\poe2db-cache\\`, holds the raw
pages and `index.json` (one record per page: URL, fetch date, HTTP status,
file); it is refused inside a git checkout, because raw pages are never
tracked.

`extract` works offline from the cache. Each item-class page embeds one
`new ModsView({...})` call whose argument is JSON; from it the tool keeps the
`normal` and `desecrated` modifier rows, the `essence` and `perfect_essence`
rows (essences and alloys), the `liquid` rows (liquid emotions, jewels only)
and the `bloodmark` rows (the Bloodforged modifiers a forged Bloodmark leaves,
the class file's `bloodforged` list), and counts every other non-empty group
under the page's `ignored` (corruption outcomes, everything that goes into a
socket, league pools). The base types come from the page's `...Item` tab (or, on a
jewel page, the page's own item); a base poe2db marks `[DNT-UNUSED]` is not in
the game, so it is dropped and counted under the page's `unused_bases`. A tier row of weight 1
is poe2db's placeholder, not a weight it knows, and each page records how many
of its rows hold one under `placeholders`. Modifier text keeps the displayed lines only: hidden stats
(`span.secondary`) are dropped, keyword links keep their text, `<br>` starts a
new line, and every number or range becomes `#`, its values kept beside the
template in order. Rows with the same section, kind, family list and lines are
one modifier, with tiers numbered per attribute variant from the highest item
level down (equal levels: higher values first; two rows alike in every field
are one tier). Essence and liquid rows alike after this reduction are one
entry listing the variants it appeared on, and each is matched, per variant,
to the modifier tier it adds: same kind and family, a tier of the same item
level and the same value ranges, exactly one such tier, and null otherwise (a
lone tier with other values is not what the entry adds; line text is not
compared). A Bloodforged row is a suffix of modifier level 65 with at least one
faction tag (`conquerors_..._mod`); any other row in that group stops the run.
On the classes a catalyst fits (`TAGGED_CLASSES`) every `normal` modifier has
`tags`: which of the thirteen catalyst tags (`CATALYST_TAGS`) the page's own
`fossil_no` mod tags give its rows, sorted, `[]` for none. They are read, never
worked out from the wording; rows of one modifier that disagree stop the run.
Rows alike on several variants are one modifier listing them. It has no tiers,
and never a weight: every one read shows poe2db's placeholder. A value that
holds a keyword link and no digit is text, not a number, and stays in the
line; a keyword poe2db left in the game's own markup (`[Shown]`) reads as the
word it shows. A row with no displayed line stops the run, but for the rows
`BLANK_ROWS` names (page, group, name, level and family), each a hole seen on
one page while another page of the same class shows the same row whole: such a
row takes its text from the one row on another page of its class, in the same
cache, that agrees with it on every other field. No such row, or two with
different texts, stops the run. `extract` prints each borrowing, and says when
a listed row has its text back. Every class file is checked with `check_data` before anything is
written, and nothing at all is written unless every class passes;
a page whose structure the tool does not know (no ModsView, an unexpected
item class or variant list, an unknown non-empty row group, a missing key, an
unparsable value, a base count that differs from its tab header) stops it with
a non-zero exit naming the page. The output, by default
`apps/crafting-helper/data/`, is `index.json`, `classes/<class>.json` and
`catalogue-seen.json`; every list in it is sorted by content, so a refresh
diffs cleanly. `catalogue-seen.json` holds the item names the list pages show,
and nothing else of them, with each page's URL and fetch date, so a test can
prove offline that a name still exists there. Listed is not obtainable: poe2db
also lists items the game no longer drops.

`check` loads `index.json`, every class file it names and `catalogue-seen.json`,
prints each problem and exits 1 on any, 0 when the files keep the schema. When
`weight-overrides.json` lies beside them (Craft of Exile 2's weights for tiers
poe2db shows only its placeholder for, written by `py -3 -m
tools.crafting_helper.weight_overrides import`, never by `extract`), it must
hold `schema` 1, `source_note` and `rows`, each row exactly the keys
`OVERRIDE_ROW_KEYS` plus an optional `estimate`, or `patch` as its last key on
a row that replaces a real poe2db weight, with the `patches` those rows name
before `rows`, written as the import writes it. A row without `patch` replaces
the placeholder and nothing else, and one with it is held here too to
`weight_overrides.PATCHES`, the reviewed table, and to the class file's own
weight; whether every other row fits the class data is `weight_overrides
check`'s rule, and `ch-data`'s when it loads the file.

`diff` compares two data folders (the older may predate a field or a class) and
prints, as Markdown, what changed per class: modifiers added, removed and moved
to the other side, tier values, bases added and removed, and placeholder rows.
Its header names the site the pages came from, read from their URLs, and their
fetch dates. A modifier is compared by its text, so a reworded one is one
removed and one added. `--out` writes the same text to a file as UTF-8.

The data files keep modifier lines as `#` templates, affix and essence names,
and the source URL and fetch date of every page, nothing else, under the
owner's 2026-10-24 decision on short game text (AGENTS.md § "Legal").
"""
from __future__ import annotations

import argparse
import datetime as _dt
import io
import json
import os
import re
import sys
import urllib.parse
from collections import namedtuple
from pathlib import Path

from tools.quest_tracker.poe2db import (
    Node,
    Robots,
    SystemClock,
    ToolError,
    parse_html,
    refuse_inside_git,
    urllib_fetcher,
)

SITE_HOST = "poe2db.tw"
SITE = "https://" + SITE_HOST
ROBOTS_URL = SITE + "/robots.txt"
USER_AGENT = (
    "ExilePact2-crafting-helper-poe2db/1 (developer data tool, one request at a time; "
    "+https://github.com/S-Borkowski/ExilePact2)"
)
MIN_DELAY = 2.0
DEFAULT_DELAY = 3.0
DEFAULT_MAX_AGE = 7
CACHE_INDEX = "index.json"
DATA_INDEX = "index.json"
CATALOGUE_FILE = "catalogue-seen.json"
OVERRIDES_FILE = "weight-overrides.json"
# A row of OVERRIDES_FILE holds these keys, and besides at most one of `estimate`
# (true) and `patch`, its last key, on a row that replaces a real poe2db weight.
OVERRIDE_ROW_KEYS = ("class", "variant", "mod", "tier", "weight", "source", "url", "read", "poe2db")
# The file's keys, in order, without and with a row that names a patch.
OVERRIDE_FILE_KEYS = (["schema", "source_note", "rows"], ["schema", "source_note", "patches", "rows"])
DEFAULT_DATA = Path(__file__).resolve().parents[2] / "apps" / "crafting-helper" / "data"

SCHEMA = 1
SOURCE_NOTE = (
    "Item class modifier data from poe2db (poe2db.tw; its wiki content is CC BY-NC-SA 3.0); "
    "modifier lines, affix names, base names and essence names are game text by Grinding Gear "
    "Games, quoted under the owner's 2026-10-24 decision. Values are replaced by # and kept "
    "beside each line; hidden stats are left out."
)
CATALOGUE_NOTE = (
    "Item names on poe2db's list pages (poe2db.tw; its wiki content is CC BY-NC-SA 3.0) on the fetch "
    "date; the names are game text by Grinding Gear Games, quoted under the owner's 2026-10-24 "
    "decision. A listed item is not necessarily obtainable."
)


# --------------------------------------------------------------------------
# The class table: the item classes in scope and the pages that carry them

Page = namedtuple("Page", "variant slug")
ItemClass = namedtuple("ItemClass", "name code pages jewel")

ARMOUR_SIX = ("str", "dex", "int", "str_dex", "str_int", "dex_int")


def _armour(name: str, code: str, prefix: str, variants) -> ItemClass:
    return ItemClass(name, code, tuple(Page(v, "%s_%s" % (prefix, v)) for v in variants), False)


def _single(name: str, code: str, slug: str) -> ItemClass:
    return ItemClass(name, code, (Page("all", slug),), False)


def _jewels(name: str, code: str, slugs) -> ItemClass:
    return ItemClass(name, code, tuple(Page(slug.lower().replace("_", "-"), slug) for slug in slugs), True)


# `name` is the game's "Item Class:" text (the key M2 and M4 join on), `code`
# poe2db's `opt.ItemClassesCode` for the class, in the roadmap's order. For the
# seven classes 1.0 added (three shields, two swords, daggers, traps) the name
# is poe2db's plural; what the game prints is measured for Two Hand Swords
# alone and not established for the other six.
CLASS_TABLE = (
    _armour("Gloves", "Gloves", "Gloves", ARMOUR_SIX),
    _armour("Boots", "Boots", "Boots", ARMOUR_SIX),
    _armour("Helmets", "Helmet", "Helmets", ARMOUR_SIX),
    _armour("Body Armours", "Body Armour", "Body_Armours", ARMOUR_SIX + ("str_dex_int",)),
    _single("Tower Shields", "TowerShield", "Tower_Shields"),
    _single("Crest Shields", "CrestShield", "Crest_Shields"),
    _single("Targes", "Targe", "Targes"),
    _single("Quivers", "Quiver", "Quivers"),
    _single("Bucklers", "Buckler", "Bucklers"),
    _single("Foci", "Focus", "Foci"),
    _single("Wands", "Wand", "Wands"),
    _single("One Hand Maces", "One Hand Mace", "One_Hand_Maces"),
    _single("One Hand Swords", "One Hand Sword", "One_Hand_Swords"),
    _single("Daggers", "Dagger", "Daggers"),
    _single("Sceptres", "Sceptre", "Sceptres"),
    _single("Spears", "Spear", "Spears"),
    _single("Bows", "Bow", "Bows"),
    _single("Staves", "Staff", "Staves"),
    _single("Two Hand Maces", "Two Hand Mace", "Two_Hand_Maces"),
    _single("Two Hand Swords", "Two Hand Sword", "Two_Hand_Swords"),
    _single("Quarterstaves", "Warstaff", "Quarterstaves"),
    _single("Crossbows", "Crossbow", "Crossbows"),
    _single("Talismans", "Talisman", "Talismans"),
    _single("Traps", "TrapTool", "Traps"),
    _single("Belts", "Belt", "Belts"),
    _single("Amulets", "Amulet", "Amulets"),
    _single("Rings", "Ring", "Rings"),
    _jewels("Jewels", "Jewel", ("Ruby", "Emerald", "Sapphire", "Diamond", "Time-Lost_Ruby",
                                 "Time-Lost_Emerald", "Time-Lost_Sapphire", "Time-Lost_Diamond")),
)

# The pages that list items by name, each with the tab it cannot do without.
# Every item tab of a page is read, since poe2db files a few currencies under
# tabs of their own (Sanguar Oil sits alone under `OilItem`).
ListPage = namedtuple("ListPage", "slug tab")
LIST_PAGES = (
    ListPage("Stackable_Currency", "StackableCurrencyItem"),
    ListPage("Omen", "OmenItem"),
    ListPage("Catalysts", "CatalystItem"),
    ListPage("Essence", "Essence"),
    ListPage("Liquid_Emotions", "LiquidItem"),
)


def page_url(slug: str) -> str:
    return "%s/us/%s" % (SITE, slug)


def kebab(text: str) -> str:
    return "-".join(re.findall(r"[a-z0-9]+", text.lower()))


def class_file(item_class: ItemClass) -> str:
    return "classes/%s.json" % kebab(item_class.name)


def default_cache_dir() -> Path:
    base = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(base) / "ExilePact2" / "crafting-helper" / "poe2db-cache"


class ExtractError(ToolError):
    """A page's structure is not what the parser knows; the message starts with the page."""


# --------------------------------------------------------------------------
# Network: one host, one request at a time, a fixed minimum gap

class Session:
    """Sends one request at a time, at least `delay` seconds apart, and only to poe2db.tw.

    The quest tracker's session has the same rules but sends its own
    User-Agent, so this tool keeps its own.
    """

    def __init__(self, fetcher, clock, delay: float):
        self.fetcher = fetcher
        self.clock = clock
        self.delay = delay
        self.last: float | None = None
        self.requests: list[str] = []

    def get(self, url: str) -> tuple[int, bytes]:
        parts = urllib.parse.urlsplit(url)
        if parts.scheme != "https" or parts.netloc != SITE_HOST:
            raise ToolError("refusing a request to %s: this tool only asks %s" % (url, SITE_HOST))
        if self.last is not None:
            wait = self.delay - (self.clock.monotonic() - self.last)
            if wait > 0:
                self.clock.sleep(wait)
        try:
            status, body = self.fetcher(url, USER_AGENT)
        finally:
            self.last = self.clock.monotonic()
        self.requests.append(url)
        return status, body


def _load_robots(session: Session) -> Robots:
    status, body = session.get(ROBOTS_URL)
    if status == 200:
        return Robots(body.decode("utf-8", "replace"))
    if status in (401, 403):
        return Robots(disallow_all=True)
    if 400 <= status < 500:
        return Robots(allow_all=True)
    raise ToolError("robots.txt answered HTTP %s; fetching nothing until it can be read" % status)


# --------------------------------------------------------------------------
# Cache

def _load_index(cache: Path) -> dict:
    path = Path(cache) / CACHE_INDEX
    if not path.is_file():
        return {"schema": 1, "pages": {}}
    with open(path, encoding="utf-8") as fh:
        data = json.load(fh)
    data.setdefault("pages", {})
    return data


def _save_index(cache: Path, index: dict) -> None:
    path = Path(cache) / CACHE_INDEX
    tmp = path.with_suffix(".json.tmp")
    with open(tmp, "w", encoding="utf-8", newline="\n") as fh:
        json.dump(index, fh, indent=2, sort_keys=True, ensure_ascii=False)
        fh.write("\n")
    os.replace(tmp, path)


def _fresh(record: dict | None, cache: Path, today: _dt.date, max_age: int) -> bool:
    if not record or record.get("status") != 200 or not record.get("file"):
        return False
    if not (Path(cache) / record["file"]).is_file():
        return False
    try:
        fetched = _dt.date.fromisoformat(record["fetched"])
    except (KeyError, TypeError, ValueError):
        return False
    # A record dated after today (a clock that moved back) is not fresh either.
    return 0 <= (today - fetched).days < max_age


def _all_pages(table) -> list[Page]:
    return [page for item_class in table for page in item_class.pages]


def fetch(cache: Path, delay: float = DEFAULT_DELAY, max_age: int = DEFAULT_MAX_AGE,
          fetcher=None, clock=None, out=None, table=CLASS_TABLE, lists=LIST_PAGES) -> dict:
    """Fetch robots.txt and every stale page of `table` and `lists` into `cache`.

    Returns {"fetched": [slug, ...], "cached": [slug, ...]}.
    """
    out = out or sys.stdout
    if not delay >= MIN_DELAY:
        raise ToolError("refusing --delay %s: the minimum is %s seconds between requests" % (delay, MIN_DELAY))
    if max_age < 0:
        raise ToolError("--max-age cannot be negative")
    cache = Path(cache)
    refuse_inside_git(cache, "poe2db cache")
    clock = clock or SystemClock()
    today = clock.today()
    index = _load_index(cache)
    pages = _all_pages(table) + list(lists)
    stale = [p for p in pages if not _fresh(index["pages"].get(p.slug), cache, today, max_age)]
    cached = [p.slug for p in pages if p not in stale]
    if not stale:
        print("all %d pages cached within %d days; nothing asked" % (len(pages), max_age), file=out)
        return {"fetched": [], "cached": cached}

    session = Session(fetcher or urllib_fetcher, clock, float(delay))
    robots = _load_robots(session)
    crawl_delay = robots.crawl_delay()
    if crawl_delay is not None and crawl_delay > session.delay:
        session.delay = crawl_delay
    refused = [p.slug for p in stale if not robots.allows(page_url(p.slug))]
    if refused:
        raise ToolError("robots.txt disallows %s; nothing fetched" % ", ".join(refused))
    fetched: list[str] = []
    for page in stale:
        url = page_url(page.slug)
        status, body = session.get(url)
        if status != 200:
            raise ToolError("%s answered HTTP %s; its cache entry is unchanged (%d page(s) fetched before it)"
                            % (url, status, len(fetched)))
        cache.mkdir(parents=True, exist_ok=True)
        name = page.slug + ".html"
        (cache / name).write_bytes(body)
        index["pages"][page.slug] = {"slug": page.slug, "url": url, "fetched": today.isoformat(),
                                     "status": status, "file": name}
        _save_index(cache, index)
        fetched.append(page.slug)
        print("fetch %s: %d bytes" % (page.slug, len(body)), file=out)
    print("fetched %d page(s), %d already cached; cache %s" % (len(fetched), len(cached), cache), file=out)
    return {"fetched": fetched, "cached": cached}


# --------------------------------------------------------------------------
# Reading one page

KEPT_GROUPS = ("normal", "desecrated", "essence", "perfect_essence", "liquid", "bloodmark")
SECTIONS = ("normal", "desecrated")
ESSENCE_GROUPS = ("essence", "perfect_essence")
# What every row of the `bloodmark` group is on the pages read so far.
BLOODFORGED_KIND = "suffix"
BLOODFORGED_ILVL = 65
# Dropped on purpose, counted under the page's `ignored`: corruption outcomes,
# what goes into a socket, and league pools whose crafting source is not
# established. poe2db showed the socketables as one group, `socketable`, and
# since patch 1.0.1 as the six in the last line.
IGNORED_GROUPS = frozenset({
    "corrupted", "corruption_upgrade", "socketable", "bonded", "marksman", "decay", "soul",
    "destruction", "berserking", "chronomancy", "rotmother",
    "Rune", "SoulCore", "UniqueRune", "Idol", "AbyssalEye", "CongealedMist",
})
IGNORED_PREFIXES = ("breach_",)
# Legacy groups every page carries empty; a non-empty one is a surprise.
EMPTY_GROUPS = frozenset({
    "master", "delve", "incursion", "elder", "shaper", "crusader", "redeemer", "hunter", "warlord",
    "veiled", "scourgeup", "scourgedown", "bestiary", "haunted", "sentinel", "synthesis",
    "synthesis_corrupted", "infamous", "searing", "eater", "enchant", "warbands", "graft_corrupted",
})
# Top-level lists that are not row groups (a jewel page's `ids`).
NOT_GROUPS = frozenset({"ids"})
KINDS = {"1": "prefix", "2": "suffix"}
ROW_KEYS = {
    "normal": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str"),
    "desecrated": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str"),
    "essence": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str", "IsPerfect", "IsAlloy",
                "Removes"),
    "perfect_essence": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str", "IsPerfect",
                        "IsAlloy", "Removes"),
    "liquid": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str"),
    "bloodmark": ("Name", "Level", "ModGenerationTypeID", "ModFamilyList", "str", "fossil_no"),
}
# The rows seen without their text, each on one page while another page of the
# class showed the same row whole. A blank row not named here stops the run.
BlankRow = namedtuple("BlankRow", "page group name level family")
BLANK_ROWS = (
    BlankRow("Time-Lost_Emerald", "normal", "of Reloading", 1, ("CrossbowReloadSpeed",)),  # 2026-12-24
)
WEIGHTS = ("spawn", "not-established", "none")
# What poe2db shows for a row whose weight it does not have.
PLACEHOLDER_WEIGHT = 1
# poe2db's mark on an item that exists in the data but not in the game.
UNUSED_MARK = "[DNT-UNUSED]"

_MODS_VIEW = "new ModsView("
_NUM = r"[+-]?\d+(?:\.\d+)?"
# `(5–8)`, `(0.1—0.5)`, `(-10—-5)`: a range as poe2db prints it, then any lone number.
_VALUE_RE = re.compile(r"\(\s*(%s)\s*[–—-]\s*(%s)\s*\)|(\d+(?:\.\d+)?)" % (_NUM, _NUM))
# What a `span.mod-value` may hold: a signed range or number, maybe with a `%`.
_MOD_VALUE_RE = re.compile(r"^[+-]?(?:\(\s*%s\s*[–—-]\s*%s\s*\)|\d+(?:\.\d+)?)%%?$" % (_NUM, _NUM))
# Which Bloodvial's faction a `bloodmark` row belongs to, among its `fossil_no` mod tags.
_FACTION_RE = re.compile(r"^conquerors_[a-z]+_mod$")
# The game's own keyword markup, `[Shown]` or `[Group|Shown]`, where poe2db left
# it unresolved (docs/quest-tracker/quest-tracker-research.md has the form as
# the client writes it).
_KEYWORD_MARKUP_RE = re.compile(r"\[(?:[A-Za-z]+\|)?([A-Za-z][A-Za-z' ]*)\]")
# The mod tags a catalyst names: one per catalyst, the plain and the Refined
# alike (docs/models/crafting-slots-spec.md, `catalysing-favour`), and the
# classes a catalyst fits, whose `normal` modifiers keep them.
CATALYST_TAGS = frozenset({
    "life", "mana", "defences", "physical", "fire", "cold", "lightning", "chaos", "attack", "caster",
    "speed", "attribute", "minion",
})
TAGGED_CLASSES = ("Amulets", "Rings", "Jewels")
_COUNT_RE = re.compile(r"/\s*(\d+)\s*$")
_LEVEL_RE = re.compile(r"\bLevel\s+(\d+)\b")
_SKIP_TEXT_TAGS = frozenset({"script", "style", "template"})


def _number(text: str):
    value = float(text)
    return int(value) if value.is_integer() and "." not in text else value


def template(text: str) -> tuple[str, list[list]]:
    """One displayed line as a `#` template, and one [min, max] per `#`."""
    values: list[list] = []

    def swap(match: re.Match) -> str:
        if match.group(3) is not None:
            n = _number(match.group(3))
            values.append([n, n])
        else:
            values.append([_number(match.group(1)), _number(match.group(2))])
        return "#"

    line = _VALUE_RE.sub(swap, text)
    return " ".join(line.split()), values


def mod_text(html: str) -> tuple[list[str], list[list]]:
    """A modifier's displayed lines as templates and their values, in order.

    Raises ValueError for a `span.mod-value` that holds something other than a
    number, a range or a keyword link; a keyword stays in the line as text.
    """
    return _node_text(parse_html(html))


def _node_text(node: Node) -> tuple[list[str], list[list]]:
    pieces: list[str] = []

    def walk(n: Node) -> None:
        for child in n.children:
            if isinstance(child, str):
                pieces.append(child)
            elif child.tag == "br":
                pieces.append("\n")
            elif child.has_class("secondary"):
                continue
            elif child.tag in _SKIP_TEXT_TAGS:
                continue
            else:
                if child.has_class("mod-value"):
                    shown = "".join(child.text().split())
                    keyword = child.find(cls="KeywordPopups") is not None and not re.search(r"\d", shown)
                    if not keyword and not _MOD_VALUE_RE.match(shown):
                        raise ValueError("a value reads %r" % shown)
                walk(child)

    walk(node)
    lines: list[str] = []
    values: list[list] = []
    for raw in "".join(pieces).split("\n"):
        line, found = template(raw)
        if line:
            lines.append(line)
            values.extend(found)
    return lines, values


def mods_view(html: str, where: str) -> dict:
    """The JSON object a page passes to `new ModsView(...)`."""
    count = html.count(_MODS_VIEW)
    if count != 1:
        raise ExtractError("%s: the page holds %d `new ModsView(` calls, not 1" % (where, count))
    start = html.find("{", html.index(_MODS_VIEW))
    try:
        data, _ = json.JSONDecoder().raw_decode(html, start)
    except (ValueError, json.JSONDecodeError) as err:
        raise ExtractError("%s: the ModsView argument is not JSON (%s)" % (where, err)) from None
    if not isinstance(data, dict):
        raise ExtractError("%s: the ModsView argument is not an object" % where)
    return data


def _int(value, what: str, where: str) -> int:
    try:
        text = str(value).strip()
        if isinstance(value, bool) or not re.fullmatch(r"-?\d+", text):
            raise ValueError
        return int(text)
    except ValueError:
        raise ExtractError("%s: %s %r is not a whole number" % (where, what, value)) from None


def _kind(value, where: str) -> str:
    kind = KINDS.get(str(value).strip())
    if kind is None:
        raise ExtractError("%s: generation type %r is neither 1 (prefix) nor 2 (suffix)" % (where, value))
    return kind


def _family(value, where: str) -> list[str]:
    if not isinstance(value, list) or not all(isinstance(f, str) and f for f in value):
        raise ExtractError("%s: ModFamilyList %r is not a list of names" % (where, value))
    return list(value)


def _plain(value, where: str) -> str:
    if not isinstance(value, str):
        raise ExtractError("%s: Name %r is not text" % (where, value))
    text = parse_html(value).text() if "<" in value else value
    return " ".join(text.split())


def _anchor(value, where: str) -> tuple[str, str]:
    """(name, slug) of the item link an essence or liquid row names."""
    link = parse_html(value).find("a") if isinstance(value, str) else None
    href = link.attrs.get("href", "") if link is not None else ""
    name = " ".join(link.text().split()) if link is not None else ""
    slug = href.rsplit("/", 1)[-1]
    if not name or not slug:
        raise ExtractError("%s: Name does not link an item (%r)" % (where, str(value)[:80]))
    return name, slug


def _lines(row: dict, where: str) -> tuple[list[str], list[list]]:
    if not isinstance(row["str"], str):
        raise ExtractError("%s: str is not text" % where)
    try:
        lines, values = mod_text(row["str"])
    except ValueError as err:
        raise ExtractError("%s: %s" % (where, err)) from None
    if not lines:
        raise ExtractError("%s: no displayed line" % where)
    return lines, values


def _is_listed(row, listed: BlankRow) -> bool:
    return isinstance(row, dict) and isinstance(row.get("Name"), str) \
        and " ".join(row["Name"].split()) == listed.name and str(row.get("Level")).strip() == str(listed.level) \
        and row.get("ModFamilyList") == list(listed.family)


def _is_blank(row: dict) -> bool:
    """Whether a row shows no line at all; a text that will not parse is not blank."""
    try:
        return isinstance(row.get("str"), str) and not mod_text(row["str"])[0]
    except ValueError:
        return False


def fill_blank_rows(item_class: ItemClass, views: dict[str, dict]) -> list[str]:
    """Give each `BLANK_ROWS` row of the class's pages (`views`, by slug) its sister's text, in place.

    The sister is the row of the same group on another page of the class that
    agrees on every field but the text. Returns what there is to say of the
    listed rows; raises when a blank one has no sister, or sisters with
    different texts.
    """
    said = []
    for listed in BLANK_ROWS:
        rows = views.get(listed.page, {}).get(listed.group)
        for n, row in enumerate(rows if isinstance(rows, list) else [], 1):
            if not _is_listed(row, listed):
                continue
            where = "%s %s row %d" % (listed.page, listed.group, n)
            if not _is_blank(row):
                said.append("%s: the text is back; BLANK_ROWS need not name this row" % where)
                continue
            rest = {key: value for key, value in row.items() if key != "str"}
            texts: dict[str, list[str]] = {}
            for slug, view in views.items():
                others = view.get(listed.group) if slug != listed.page else None
                for other in others if isinstance(others, list) else []:
                    if isinstance(other, dict) and isinstance(other.get("str"), str) and not _is_blank(other) \
                            and {key: value for key, value in other.items() if key != "str"} == rest:
                        texts.setdefault(other["str"], []).append(slug)
            if not texts:
                raise ExtractError("%s: no displayed line, and no other %s page shows the same row with one"
                                   % (where, item_class.name))
            if len(texts) > 1:
                raise ExtractError("%s: no displayed line, and the same row has %d different texts on %s"
                                   % (where, len(texts), ", ".join(s for slugs in texts.values() for s in slugs)))
            (text, slugs), = texts.items()
            row["str"] = text
            said.append("%s: no displayed line; its text is taken from the same row on %s"
                        % (where, " and ".join(slugs)))
    return said


def _factions(value, where: str) -> list[str]:
    """The faction tags among a row's mod tags, sorted, each once."""
    found = sorted({t for t in value if isinstance(t, str) and _FACTION_RE.match(t)}) \
        if isinstance(value, list) else []
    if not found:
        raise ExtractError("%s: fossil_no %r names no faction" % (where, value))
    return found


def _catalyst_tags(row: dict, where: str) -> list[str]:
    """Which catalyst tags a `normal` row carries, sorted, each once."""
    value = row.get("fossil_no")
    if not isinstance(value, list) or not all(isinstance(t, str) for t in value):
        raise ExtractError("%s: fossil_no %r is not a list of mod tags" % (where, value))
    return sorted(CATALYST_TAGS & set(value))


def _row(group: str, row, where: str, tagged: bool = False) -> dict:
    if not isinstance(row, dict):
        raise ExtractError("%s: the row is not an object" % where)
    missing = [key for key in ROW_KEYS[group] if key not in row]
    if missing:
        raise ExtractError("%s: the row has no %s" % (where, ", ".join(missing)))
    lines, values = _lines(row, where)
    out = {"kind": _kind(row["ModGenerationTypeID"], where), "family": _family(row["ModFamilyList"], where),
           "lines": lines, "values": values, "ilvl": _int(row["Level"], "Level", where)}
    if group in SECTIONS:
        out["name"] = _plain(row["Name"], where)
        chance = row.get("DropChance")
        out["weight"] = None if chance is None else _int(chance, "DropChance", where)
        if tagged and group == "normal":
            out["tags"] = _catalyst_tags(row, where)
    elif group == "bloodmark":
        if (out["kind"], out["ilvl"]) != (BLOODFORGED_KIND, BLOODFORGED_ILVL):
            raise ExtractError("%s: a %s of level %d, not the %s of level %d a Bloodforged modifier is"
                               % (where, out["kind"], out["ilvl"], BLOODFORGED_KIND, BLOODFORGED_ILVL))
        out["name"] = _plain(row["Name"], where)
        out["lines"] = [_KEYWORD_MARKUP_RE.sub(r"\1", line) for line in lines]
        out["tags"] = _factions(row["fossil_no"], where)
    else:
        out["name"], out["slug"] = _anchor(row["Name"], where)
    if group in ESSENCE_GROUPS:
        for key in ("IsPerfect", "IsAlloy", "Removes"):
            if row[key] not in (0, 1, "0", "1", True, False):
                raise ExtractError("%s: %s %r is not a flag" % (where, key, row[key]))
        out["perfect"] = row["IsPerfect"] in (1, "1", True)
        out["alloy"] = row["IsAlloy"] in (1, "1", True)
        out["removes"] = row["Removes"] in (1, "1", True)
    return out


def _weights(rows: list[dict]) -> str:
    if not rows:
        return "none"
    if any(r["weight"] is not None and r["weight"] > 1 for r in rows):
        return "spawn"
    return "not-established"


def _tab_count(tab: Node, where: str) -> int:
    """The N of the `/N` a tab's own header ends with."""
    header = tab.find(cls="card-header")
    match = _COUNT_RE.search(header.text()) if header is not None else None
    if match is None:
        raise ExtractError("%s: the %s tab header has no /N count" % (where, tab.attrs["id"]))
    return int(match.group(1))


def _base_tab(root: Node, where: str) -> Node:
    tabs = [n for n in root.find_all(cls="tab-pane") if n.attrs.get("id", "").endswith("Item")]
    if len(tabs) != 1:
        raise ExtractError("%s: %d base-item tabs (div.tab-pane#...Item), not 1" % (where, len(tabs)))
    return tabs[0]


def _bases(root: Node, variant: str, where: str) -> list[dict]:
    tab = _base_tab(root, where)
    tab_id = tab.attrs["id"]
    count = _tab_count(tab, where)
    bases: list[dict] = []
    for card in tab.find_all(cls="flex-grow-1"):
        link = card.find("a", cls="whiteitem")
        if link is None:
            continue
        name = " ".join(link.text().split())
        if not name:
            raise ExtractError("%s: a base in %s has no name" % (where, tab_id))
        req = card.find(cls="requirements")
        level = _LEVEL_RE.search(req.text()) if req is not None else None
        implicits = []
        for node in card.find_all(cls="implicitMod"):
            try:
                lines, values = _node_text(node)
            except ValueError as err:
                raise ExtractError("%s: base %s: %s" % (where, name, err)) from None
            if lines:
                implicits.append({"lines": lines, "values": values})
        bases.append({"name": name, "variant": variant, "req_level": int(level.group(1)) if level else None,
                      "implicits": implicits})
    if len(bases) != count:
        raise ExtractError("%s: the %s tab header says /%d but it lists %d bases"
                           % (where, tab_id, count, len(bases)))
    return bases


def _name_key(name: str) -> tuple[str, str]:
    return name.lower(), name


def parse_list(html: str, page: ListPage) -> list[str]:
    """The item names one cached list page shows in its item tabs, sorted, each once."""
    where = page.slug
    tabs = {}
    for tab in parse_html(html).find_all(cls="tab-pane"):
        tab_id = tab.attrs.get("id", "")
        if tab_id.endswith("Item") or tab_id == "Essence":
            tabs[tab_id] = tab
    if page.tab not in tabs:
        raise ExtractError("%s: no item tab div.tab-pane#%s" % (where, page.tab))
    names: set[str] = set()
    for tab_id, tab in tabs.items():
        count = _tab_count(tab, where)
        listed = []
        for card in tab.find_all(cls="flex-grow-1"):
            link = next((a for a in card.find_all("a")
                         if (a.has_class("item_currency") or a.has_class("whiteitem")) and a.text()), None)
            if link is None:
                raise ExtractError("%s: an entry of %s links no item" % (where, tab_id))
            listed.append(" ".join(link.text().split()))
        if not listed or len(listed) != count:
            raise ExtractError("%s: the %s tab header says /%d but it lists %d items"
                               % (where, tab_id, count, len(listed)))
        names.update(name for name in listed if not name.startswith(UNUSED_MARK))
    return sorted(names, key=_name_key)


def parse_page(html: str, item_class: ItemClass, page: Page, fetched: str, view: dict | None = None) -> dict:
    """What one cached page holds, reduced: its record, bases and kept rows by group.

    `view` is the page's ModsView when the caller has read it already."""
    where = page.slug
    view = mods_view(html, where) if view is None else view
    opt = view.get("opt") if isinstance(view.get("opt"), dict) else {}
    if opt.get("ItemClassesCode") != item_class.code:
        raise ExtractError("%s: opt.ItemClassesCode is %r, not %r" % (where, opt.get("ItemClassesCode"),
                                                                    item_class.code))
    baseitem = view.get("baseitem") if isinstance(view.get("baseitem"), dict) else {}
    opts = baseitem.get("opts")
    variants = [p.variant for p in item_class.pages]
    if opts and (not isinstance(opts, dict) or sorted(opts) != sorted(variants)):
        raise ExtractError("%s: baseitem.opts lists %s, not the table's %s"
                           % (where, sorted(opts) if isinstance(opts, dict) else opts, variants))
    rows: dict[str, list[dict]] = {}
    ignored: dict[str, int] = {}
    for key, value in view.items():
        if not isinstance(value, list) or key in NOT_GROUPS:
            continue
        if key in KEPT_GROUPS:
            tagged = item_class.name in TAGGED_CLASSES
            rows[key] = [_row(key, row, "%s %s row %d" % (where, key, n), tagged) for n, row in enumerate(value, 1)]
        elif not value:
            continue
        elif key in IGNORED_GROUPS or key.startswith(IGNORED_PREFIXES):
            ignored[key] = len(value)
        else:
            raise ExtractError("%s: the row group %r holds %d rows and is neither kept nor known to be "
                               "dropped" % (where, key, len(value)))
    if not rows.get("normal"):
        raise ExtractError("%s: the normal group is missing or empty" % where)
    if item_class.jewel:
        code = baseitem.get("Code")
        if not isinstance(code, str) or code.replace(" ", "_") != page.slug:
            raise ExtractError("%s: baseitem.Code is %r, not this jewel" % (where, code))
        bases = [{"name": code, "variant": page.variant, "req_level": None, "implicits": []}]
    else:
        bases = _bases(parse_html(html), page.variant, where)
    used = [base for base in bases if not base["name"].startswith(UNUSED_MARK)]
    return {
        "page": {"variant": page.variant, "url": page_url(page.slug), "fetched": fetched,
                 "weights": {s: _weights(rows.get(s, [])) for s in SECTIONS},
                 "ignored": dict(sorted(ignored.items())), "unused_bases": len(bases) - len(used)},
        "bases": used,
        "rows": {g: rows.get(g, []) for g in KEPT_GROUPS},
    }


# --------------------------------------------------------------------------
# Building one class file

def _desc(values: list[list]) -> tuple:
    return tuple(-x for pair in values for x in pair)


def _text_key(lines: list[str]) -> tuple:
    return tuple(line.lower() for line in lines), tuple(lines)


def mod_sort_key(mod: dict):
    return (SECTIONS.index(mod["section"]), mod["kind"], _text_key(mod["lines"]), mod["family"])


def base_sort_key(base: dict):
    return (base["name"].lower(), base["name"], base["variant"], base["req_level"] is None,
            base["req_level"] or 0, json.dumps(base["implicits"]))


def entry_sort_key(entry: dict):
    return (entry["name"].lower(), entry["name"], entry["kind"], _text_key(entry["lines"]), entry["family"],
            json.dumps(entry["values"]), entry["ilvl"], entry.get("group", ""), entry.get("perfect", False),
            entry.get("alloy", False), entry.get("removes", False))


def bloodforged_sort_key(mod: dict):
    return (mod["kind"], _text_key(mod["lines"]), mod["family"], json.dumps(mod["values"]), mod["tags"],
            mod["name"], mod["ilvl"])


def _slug(lines: list[str]) -> str:
    return "-".join(re.findall(r"[a-z]+", lines[0].lower())) or "mod"


def _ident(base: str, used: dict[str, int]) -> str:
    """`base`, or `base-2` and on when it was given before."""
    used[base] = used.get(base, 0) + 1
    return base if used[base] == 1 else "%s-%d" % (base, used[base])


def _matches(entry: dict, mods: list[dict]) -> dict:
    """Per variant, the modifier tier the essence or liquid row adds, or None.

    A tier qualifies when it has the entry's kind, family and item level and
    exactly its value ranges; the entry is paired only when exactly one tier
    qualifies. A lone candidate with other values is not what the entry adds
    (the Celestial Alloy beside maximum Mana on Staves and Wands), so it is
    not paired. Line text is not compared: many essences read a generic line
    beside a tier that names one attribute.
    """
    found = {}
    for variant in entry["variants"]:
        pairs = [(mod, tier) for mod in mods if mod["kind"] == entry["kind"] and mod["family"] == entry["family"]
                 for tier in mod["tiers"].get(variant, [])
                 if tier["ilvl"] == entry["ilvl"] and tier["values"] == entry["values"]]
        found[variant] = {"mod": pairs[0][0]["id"], "tier": pairs[0][1]["tier"]} if len(pairs) == 1 else None
    return found


def placeholder_rows(mods: list[dict], variant: str) -> dict[str, int]:
    """Per section, how many of a variant's tier rows hold poe2db's placeholder weight."""
    return {section: sum(tier["weight"] == PLACEHOLDER_WEIGHT for mod in mods if mod["section"] == section
                         for tier in mod["tiers"].get(variant, [])) for section in SECTIONS}


def _build_bloodforged(pages: list[dict], order: list[str]) -> list[dict]:
    """The class's Bloodforged modifiers: rows alike on several variants are one, listing them."""
    found: dict[str, dict] = {}
    for parsed in pages:
        for row in parsed["rows"].get("bloodmark", []):
            kept = found.setdefault(json.dumps(row, sort_keys=True), dict(row, variants=set()))
            kept["variants"].add(parsed["page"]["variant"])
    done: list[dict] = []
    used: dict[str, int] = {}
    for mod in sorted(found.values(), key=bloodforged_sort_key):
        mod["id"] = _ident("bloodforged-%s-%s" % (mod["kind"], _slug(mod["lines"])), used)
        mod["variants"] = [v for v in order if v in mod["variants"]]
        done.append({key: mod[key] for key in BLOODFORGED_KEYS})
    return done


def build_class(item_class: ItemClass, pages: list[dict]) -> dict:
    """The class file from the parsed pages of `item_class`, in table order."""
    order = [p.variant for p in item_class.pages]
    groups: dict[tuple, dict] = {}
    bases: dict[str, dict] = {}
    entries = {"essence": {}, "liquid": {}}
    for parsed in pages:
        variant = parsed["page"]["variant"]
        for base in parsed["bases"]:
            bases.setdefault(json.dumps(base, sort_keys=True), base)
        for section in SECTIONS:
            for row in parsed["rows"][section]:
                key = (section, row["kind"], tuple(row["family"]), tuple(row["lines"]))
                group = groups.setdefault(key, {"section": section, "kind": row["kind"], "family": row["family"],
                                                "lines": row["lines"], "tags": row.get("tags"), "tiers": {}})
                if row.get("tags") != group["tags"]:
                    raise ExtractError("%s: rows of %r disagree on their catalyst tags: %r and %r"
                                       % (parsed["page"]["url"], row["lines"], group["tags"], row.get("tags")))
                group["tiers"].setdefault(variant, []).append(
                    {"name": row["name"], "ilvl": row["ilvl"], "weight": row["weight"], "values": row["values"]})
        for source, target in (("essence", "essence"), ("perfect_essence", "essence"), ("liquid", "liquid")):
            for row in parsed["rows"][source]:
                entry = {"name": row["name"], "slug": row["slug"]}
                if target == "essence":
                    entry.update({"group": source, "perfect": row["perfect"], "alloy": row["alloy"],
                                  "removes": row["removes"]})
                entry.update({"kind": row["kind"], "ilvl": row["ilvl"], "family": row["family"],
                              "lines": row["lines"], "values": row["values"]})
                kept = entries[target].setdefault(json.dumps(entry, sort_keys=True), dict(entry, variants=[]))
                if variant not in kept["variants"]:
                    kept["variants"].append(variant)

    mods: list[dict] = []
    used: dict[str, int] = {}
    for group in sorted(groups.values(), key=mod_sort_key):
        base = ("desecrated-" if group["section"] == "desecrated" else "") + group["kind"] + "-" + _slug(group["lines"])
        ident = _ident(base, used)
        tiers = {}
        for variant in order:
            rows = group["tiers"].get(variant)
            if not rows:
                continue
            # Two rows alike in every field (poe2db lists some desecrated mods
            # twice) are one tier: nothing on the item tells them apart.
            rows = list({json.dumps(r, sort_keys=True): r for r in rows}.values())
            rows = sorted(rows, key=lambda r: (-r["ilvl"], _desc(r["values"]), r["name"],
                                               -1 if r["weight"] is None else -r["weight"]))
            tiers[variant] = [{"tier": n, "name": r["name"], "ilvl": r["ilvl"], "weight": r["weight"],
                               "values": r["values"]} for n, r in enumerate(rows, 1)]
        mod = {"id": ident, "section": group["section"], "kind": group["kind"], "family": group["family"],
               "lines": group["lines"]}
        if group["tags"] is not None:
            mod["tags"] = group["tags"]
        mods.append(dict(mod, tiers=tiers))

    def finish(found: dict) -> list[dict]:
        done = []
        for entry in sorted(found.values(), key=entry_sort_key):
            entry["variants"] = [v for v in order if v in entry["variants"]]
            entry["matches"] = _matches(entry, mods)
            done.append(entry)
        return done

    return {
        "schema": SCHEMA, "class": item_class.name, "code": item_class.code, "source_note": SOURCE_NOTE,
        "pages": [dict(p["page"], placeholders=placeholder_rows(mods, p["page"]["variant"])) for p in pages],
        "bases": sorted(bases.values(), key=base_sort_key),
        "mods": mods,
        "essences": finish(entries["essence"]),
        "liquid": finish(entries["liquid"]),
        "bloodforged": _build_bloodforged(pages, order),
    }


def build_index(table=CLASS_TABLE) -> dict:
    return {"schema": SCHEMA, "source_note": SOURCE_NOTE,
            "classes": [{"class": c.name, "file": class_file(c), "variants": [p.variant for p in c.pages]}
                        for c in table]}


def build_catalogue(pages: list[tuple[ListPage, str, list[str]]]) -> dict:
    """catalogue-seen.json from (page, fetch date, names) of every list page.

    `fetched` is the oldest page's date: every name was seen on that day or later.
    """
    return {"schema": SCHEMA, "source_note": CATALOGUE_NOTE, "fetched": min(fetched for _, fetched, _ in pages),
            "pages": [{"url": page_url(page.slug), "fetched": fetched} for page, fetched, _ in pages],
            "names": sorted({name for _, _, names in pages for name in names}, key=_name_key)}


# --------------------------------------------------------------------------
# The rules the data files are held to

INDEX_KEYS = ["schema", "source_note", "classes"]
INDEX_CLASS_KEYS = ["class", "file", "variants"]
CLASS_KEYS = ["schema", "class", "code", "source_note", "pages", "bases", "mods", "essences", "liquid",
              "bloodforged"]
PAGE_KEYS = ["variant", "url", "fetched", "weights", "ignored", "unused_bases", "placeholders"]
CATALOGUE_KEYS = ["schema", "source_note", "fetched", "pages", "names"]
BASE_KEYS = ["name", "variant", "req_level", "implicits"]
MOD_KEYS = ["id", "section", "kind", "family", "lines", "tiers"]
# An ordinary modifier of a class a catalyst fits (`TAGGED_CLASSES`).
TAGGED_MOD_KEYS = ["id", "section", "kind", "family", "lines", "tags", "tiers"]
TIER_KEYS = ["tier", "name", "ilvl", "weight", "values"]
ESSENCE_KEYS = ["name", "slug", "group", "perfect", "alloy", "removes", "kind", "ilvl", "family", "lines",
                "values", "variants", "matches"]
LIQUID_KEYS = ["name", "slug", "kind", "ilvl", "family", "lines", "values", "variants", "matches"]
# No weight: poe2db shows only its placeholder for these.
BLOODFORGED_KEYS = ["id", "kind", "name", "ilvl", "family", "lines", "values", "tags", "variants"]
MAX_LINE = 200
_ID_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_BAD_TEXT_RE = re.compile(r"[\[<>0-9]")
_BAD_NAME_RE = re.compile(r"[\[<>]")


def _is_int(value) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


def _is_number(value) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _mod_keys(item_class, mod: dict) -> list[str]:
    """The keys a modifier of this class and section is written with."""
    return TAGGED_MOD_KEYS if item_class in TAGGED_CLASSES and mod.get("section") == "normal" else MOD_KEYS


def _check_text(where: str, lines, values, problems: list[str]) -> None:
    if not isinstance(lines, list) or not lines or not all(isinstance(x, str) and x for x in lines):
        problems.append("%s: lines is not a list of text" % where)
        return
    for line in lines:
        if _BAD_TEXT_RE.search(line):
            problems.append("%s: line %r holds a digit, `[` or markup" % (where, line))
        if len(line) > MAX_LINE:
            problems.append("%s: a line is %d characters, over %d" % (where, len(line), MAX_LINE))
        if line != " ".join(line.split()):
            problems.append("%s: line %r has stray whitespace" % (where, line))
    if not isinstance(values, list) or not all(
            isinstance(v, list) and len(v) == 2 and all(_is_number(x) for x in v) for v in values):
        problems.append("%s: values is not a list of [min, max] numbers" % where)
    elif len(values) != sum(line.count("#") for line in lines):
        problems.append("%s: %d values for %d `#` in the lines"
                        % (where, len(values), sum(line.count("#") for line in lines)))


def _check_family(where: str, family, problems: list[str]) -> None:
    if not isinstance(family, list) or not all(isinstance(f, str) and f for f in family):
        problems.append("%s: family is not a list of names" % where)


def _check_name(where: str, name, problems: list[str], empty_ok: bool = False) -> None:
    if not isinstance(name, str) or (not empty_ok and not name.strip()) or _BAD_NAME_RE.search(name) \
            or name != " ".join(name.split()):
        problems.append("%s: name %r is not plain text" % (where, name))


def _sorted_by(items: list, key) -> bool:
    try:
        return items == sorted(items, key=key)
    except (TypeError, KeyError):
        return False


def check_data(data: dict, item_class: ItemClass | None = None) -> list[str]:
    """Every way one class file breaks the data rules; empty when it keeps them."""
    problems: list[str] = []
    if not isinstance(data, dict):
        return ["the class file is not an object"]
    if list(data) != CLASS_KEYS:
        return ["top-level keys are %s, not %s" % (list(data), CLASS_KEYS)]
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not isinstance(data["class"], str) or not data["class"]:
        problems.append("class is %r" % (data["class"],))
    if item_class is not None and (data["class"], data["code"]) != (item_class.name, item_class.code):
        problems.append("class and code are %r, %r, not %r, %r" % (data["class"], data["code"], item_class.name,
                                                                 item_class.code))
    if not isinstance(data["source_note"], str) or "poe2db" not in data["source_note"]:
        problems.append("source_note does not name poe2db")

    pages = data["pages"]
    variants: list[str] = []
    if not isinstance(pages, list) or not pages:
        problems.append("pages is empty or not a list")
        pages = []
    for n, page in enumerate(pages):
        where = "page %d" % n
        if not isinstance(page, dict) or list(page) != PAGE_KEYS:
            problems.append("%s: keys are not %s" % (where, PAGE_KEYS))
            continue
        if not isinstance(page["variant"], str) or not page["variant"] or page["variant"] in variants:
            problems.append("%s: variant %r is empty or repeated" % (where, page["variant"]))
        variants.append(page["variant"])
        if not isinstance(page["url"], str) or not page["url"].startswith(SITE + "/us/"):
            problems.append("%s: url %r is not a poe2db page" % (where, page["url"]))
        try:
            _dt.date.fromisoformat(page["fetched"])
        except (TypeError, ValueError):
            problems.append("%s: fetched %r is not an ISO date" % (where, page["fetched"]))
        weights = page["weights"]
        if not isinstance(weights, dict) or list(weights) != list(SECTIONS) \
                or not all(w in WEIGHTS for w in weights.values()):
            problems.append("%s: weights %r" % (where, weights))
        ignored = page["ignored"]
        if not isinstance(ignored, dict) or not all(_is_int(c) and c > 0 for c in ignored.values()) \
                or list(ignored) != sorted(ignored):
            problems.append("%s: ignored %r" % (where, ignored))
        if not _is_int(page["unused_bases"]) or page["unused_bases"] < 0:
            problems.append("%s: unused_bases %r" % (where, page["unused_bases"]))
    if item_class is not None and variants != [p.variant for p in item_class.pages]:
        problems.append("page variants are %s, not %s" % (variants, [p.variant for p in item_class.pages]))

    bases = data["bases"]
    if not isinstance(bases, list) or not bases:
        problems.append("bases is empty or not a list")
        bases = []
    for n, base in enumerate(bases):
        where = "base %d" % n
        if not isinstance(base, dict) or list(base) != BASE_KEYS:
            problems.append("%s: keys are not %s" % (where, BASE_KEYS))
            continue
        _check_name(where, base["name"], problems)
        if base["variant"] not in variants:
            problems.append("%s: variant %r has no page" % (where, base["variant"]))
        if base["req_level"] is not None and not (_is_int(base["req_level"]) and base["req_level"] > 0):
            problems.append("%s: req_level %r" % (where, base["req_level"]))
        if not isinstance(base["implicits"], list):
            problems.append("%s: implicits is not a list" % where)
            continue
        for k, implicit in enumerate(base["implicits"]):
            if not isinstance(implicit, dict) or list(implicit) != ["lines", "values"]:
                problems.append("%s implicit %d: keys are not lines, values" % (where, k))
            else:
                _check_text("%s implicit %d" % (where, k), implicit["lines"], implicit["values"], problems)
    if bases and all(isinstance(b, dict) and list(b) == BASE_KEYS for b in bases) \
            and not _sorted_by(bases, base_sort_key):
        problems.append("bases are not sorted by content")

    mods = data["mods"]
    tiers_of: dict[str, dict] = {}
    if not isinstance(mods, list) or not mods:
        problems.append("mods is empty or not a list")
        mods = []
    keys: set[tuple] = set()
    for n, mod in enumerate(mods):
        where = "mod %d (%s)" % (n, mod.get("id") if isinstance(mod, dict) else "?")
        if not isinstance(mod, dict):
            problems.append("%s: not an object" % where)
            continue
        if list(mod) != _mod_keys(data["class"], mod):
            problems.append("%s: keys are not %s" % (where, _mod_keys(data["class"], mod)))
            continue
        tags = mod.get("tags", [])
        if not isinstance(tags, list) or not all(isinstance(t, str) and t in CATALYST_TAGS for t in tags) \
                or tags != sorted(set(tags)):
            problems.append("%s: tags %r are not catalyst tags, sorted, each once" % (where, tags))
        ident = mod["id"]
        if not isinstance(ident, str) or not _ID_RE.match(ident):
            problems.append("%s: id is not a kebab slug" % where)
        elif ident in tiers_of:
            problems.append("%s: id is used twice" % where)
        if mod["section"] not in SECTIONS:
            problems.append("%s: section %r" % (where, mod["section"]))
        if mod["kind"] not in KINDS.values():
            problems.append("%s: kind %r" % (where, mod["kind"]))
        _check_family(where, mod["family"], problems)
        lines = mod["lines"]
        # The line rules of _check_text; a mod's values live on its tiers.
        if not isinstance(lines, list) or not lines or not all(isinstance(x, str) and x for x in lines):
            problems.append("%s: lines is not a list of text" % where)
            continue
        hashes = sum(line.count("#") for line in lines)
        for line in lines:
            if _BAD_TEXT_RE.search(line):
                problems.append("%s: line %r holds a digit, `[` or markup" % (where, line))
            if len(line) > MAX_LINE or line != " ".join(line.split()):
                problems.append("%s: line %r is too long or has stray whitespace" % (where, line))
        key = (mod["section"], mod["kind"], json.dumps(mod["family"]), tuple(lines))
        if key in keys:
            problems.append("%s: the same section, kind, family and lines as another mod" % where)
        keys.add(key)
        tiers = mod["tiers"]
        if not isinstance(tiers, dict) or not tiers:
            problems.append("%s: tiers is empty or not an object" % where)
            continue
        tiers_of[ident] = tiers
        if [v for v in variants if v in tiers] != list(tiers):
            problems.append("%s: tier variants %s are not page variants in page order" % (where, list(tiers)))
        for variant, rows in tiers.items():
            at = "%s %s" % (where, variant)
            if not isinstance(rows, list) or not rows:
                problems.append("%s: no tiers" % at)
                continue
            if not all(isinstance(r, dict) and list(r) == TIER_KEYS for r in rows):
                problems.append("%s: tier keys are not %s" % (at, TIER_KEYS))
                continue
            if [r["tier"] for r in rows] != list(range(1, len(rows) + 1)):
                problems.append("%s: tiers are numbered %s, not 1..%d without gaps"
                                % (at, [r["tier"] for r in rows], len(rows)))
            for r in rows:
                if not _is_int(r["ilvl"]) or r["ilvl"] < 0:
                    problems.append("%s tier %s: ilvl %r" % (at, r["tier"], r["ilvl"]))
                if r["weight"] is not None and not (_is_int(r["weight"]) and r["weight"] >= 0):
                    problems.append("%s tier %s: weight %r" % (at, r["tier"], r["weight"]))
                _check_name("%s tier %s" % (at, r["tier"]), r["name"], problems, empty_ok=True)
                values = r["values"]
                if not isinstance(values, list) or not all(
                        isinstance(v, list) and len(v) == 2 and all(_is_number(x) for x in v) for v in values):
                    problems.append("%s tier %s: values is not a list of [min, max] numbers" % (at, r["tier"]))
                elif len(values) != hashes:
                    problems.append("%s tier %s: %d values for %d `#` in the lines"
                                    % (at, r["tier"], len(values), hashes))
            ilvls = [r["ilvl"] for r in rows if _is_int(r["ilvl"])]
            if ilvls != sorted(ilvls, reverse=True):
                problems.append("%s: tier 1 is not the highest item level" % at)
    if mods and all(isinstance(m, dict) and list(m) == _mod_keys(data["class"], m) for m in mods) \
            and not _sorted_by(mods, mod_sort_key):
        problems.append("mods are not sorted by content")
    # Counted again from the tiers, which only a well-formed file allows.
    for page in pages if not problems else []:
        counted = placeholder_rows(mods, page["variant"])
        if page["placeholders"] != counted:
            problems.append("page %s: placeholders %r, but its tier rows of weight %d are %r"
                            % (page["variant"], page["placeholders"], PLACEHOLDER_WEIGHT, counted))

    for field, keys_wanted in (("essences", ESSENCE_KEYS), ("liquid", LIQUID_KEYS)):
        entries = data[field]
        if not isinstance(entries, list):
            problems.append("%s is not a list" % field)
            continue
        for n, entry in enumerate(entries):
            where = "%s %d" % (field, n)
            if not isinstance(entry, dict) or list(entry) != keys_wanted:
                problems.append("%s: keys are not %s" % (where, keys_wanted))
                continue
            _check_name(where, entry["name"], problems)
            if not isinstance(entry["slug"], str) or not re.fullmatch(r"[A-Za-z0-9_'%.()-]+", entry["slug"]):
                problems.append("%s: slug %r" % (where, entry["slug"]))
            if field == "essences":
                if entry["group"] not in ESSENCE_GROUPS:
                    problems.append("%s: group %r" % (where, entry["group"]))
                for flag in ("perfect", "alloy", "removes"):
                    if not isinstance(entry[flag], bool):
                        problems.append("%s: %s is not true or false" % (where, flag))
            if entry["kind"] not in KINDS.values():
                problems.append("%s: kind %r" % (where, entry["kind"]))
            if not _is_int(entry["ilvl"]) or entry["ilvl"] < 0:
                problems.append("%s: ilvl %r" % (where, entry["ilvl"]))
            _check_family(where, entry["family"], problems)
            _check_text(where, entry["lines"], entry["values"], problems)
            found = entry["variants"]
            if not isinstance(found, list) or not found or [v for v in variants if v in found] != found:
                problems.append("%s: variants %r are not page variants in page order" % (where, found))
                continue
            matches = entry["matches"]
            if not isinstance(matches, dict) or list(matches) != found:
                problems.append("%s: matches does not name exactly its variants" % where)
                continue
            for variant, match in matches.items():
                if match is None:
                    continue
                if not isinstance(match, dict) or list(match) != ["mod", "tier"]:
                    problems.append("%s: match for %s is not {mod, tier} or null" % (where, variant))
                elif match["mod"] not in tiers_of:
                    problems.append("%s: match for %s names no mod %r" % (where, variant, match["mod"]))
                elif match["tier"] not in [r.get("tier") for r in tiers_of[match["mod"]].get(variant, [])
                                           if isinstance(r, dict)]:
                    problems.append("%s: match for %s names tier %r, which %s does not have there"
                                    % (where, variant, match["tier"], match["mod"]))
                elif [r.get("values") for r in tiers_of[match["mod"]][variant]
                      if isinstance(r, dict) and r.get("tier") == match["tier"]] != [entry["values"]]:
                    problems.append("%s: match for %s names tier %r of %s, whose values are not the entry's"
                                    % (where, variant, match["tier"], match["mod"]))
        if entries and all(isinstance(e, dict) and list(e) == keys_wanted for e in entries) \
                and not _sorted_by(entries, entry_sort_key):
            problems.append("%s are not sorted by content" % field)
    return problems + _check_bloodforged(data["bloodforged"], variants, set(tiers_of))


def _check_bloodforged(mods, variants: list[str], taken: set[str]) -> list[str]:
    """Every way a class's Bloodforged modifiers break the data rules; `taken` holds the other modifiers' ids."""
    if not isinstance(mods, list):
        return ["bloodforged is not a list"]
    problems: list[str] = []
    for n, mod in enumerate(mods):
        where = "bloodforged %d" % n
        if not isinstance(mod, dict) or list(mod) != BLOODFORGED_KEYS:
            problems.append("%s: keys are not %s" % (where, BLOODFORGED_KEYS))
            continue
        if not isinstance(mod["id"], str) or not _ID_RE.match(mod["id"]):
            problems.append("%s: id is not a kebab slug" % where)
        elif mod["id"] in taken:
            problems.append("%s: id %s is used twice" % (where, mod["id"]))
        else:
            taken.add(mod["id"])
        if (mod["kind"], mod["ilvl"]) != (BLOODFORGED_KIND, BLOODFORGED_ILVL):
            problems.append("%s: a %r of level %r, not a %s of level %d"
                            % (where, mod["kind"], mod["ilvl"], BLOODFORGED_KIND, BLOODFORGED_ILVL))
        _check_name(where, mod["name"], problems)
        _check_family(where, mod["family"], problems)
        _check_text(where, mod["lines"], mod["values"], problems)
        tags = mod["tags"]
        if not isinstance(tags, list) or not tags \
                or not all(isinstance(t, str) and _FACTION_RE.match(t) for t in tags) or tags != sorted(set(tags)):
            problems.append("%s: tags %r are not faction tags, sorted, each once" % (where, tags))
        found = mod["variants"]
        if not isinstance(found, list) or not found or [v for v in variants if v in found] != found:
            problems.append("%s: variants %r are not page variants in page order" % (where, found))
    if not problems and not _sorted_by(mods, bloodforged_sort_key):
        problems.append("bloodforged are not sorted by content")
    return problems


def check_index(index: dict, table=CLASS_TABLE) -> list[str]:
    """Every way `index.json` breaks the data rules; empty when it keeps them."""
    if not isinstance(index, dict) or list(index) != INDEX_KEYS:
        return ["index.json keys are not %s" % INDEX_KEYS]
    problems: list[str] = []
    if index["schema"] != SCHEMA:
        problems.append("index.json schema is %r, not %d" % (index["schema"], SCHEMA))
    if not isinstance(index["source_note"], str) or "poe2db" not in index["source_note"]:
        problems.append("index.json source_note does not name poe2db")
    if index["classes"] != build_index(table)["classes"]:
        problems.append("index.json classes are not the class table's %d classes, in order" % len(table))
    return problems


def _is_iso_date(value) -> bool:
    try:
        return _dt.date.fromisoformat(value).isoformat() == value
    except (TypeError, ValueError):
        return False


def check_catalogue(data: dict, lists=LIST_PAGES) -> list[str]:
    """Every way `catalogue-seen.json` breaks the data rules; empty when it keeps them."""
    if not isinstance(data, dict) or list(data) != CATALOGUE_KEYS:
        return ["keys are not %s" % CATALOGUE_KEYS]
    problems: list[str] = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not isinstance(data["source_note"], str) or "poe2db" not in data["source_note"]:
        problems.append("source_note does not name poe2db")
    pages = data["pages"]
    if not isinstance(pages, list) or not pages             or not all(isinstance(p, dict) and list(p) == ["url", "fetched"] for p in pages):
        problems.append("pages is not a list of {url, fetched}")
    else:
        if [p["url"] for p in pages] != [page_url(p.slug) for p in lists]:
            problems.append("page urls are not the %d list pages', in order" % len(lists))
        dates = [p["fetched"] for p in pages]
        if not all(_is_iso_date(d) for d in dates):
            problems.append("a page's fetched is not an ISO date: %s" % dates)
        elif data["fetched"] != min(dates):
            problems.append("fetched %r is not the oldest page's date" % (data["fetched"],))
    names = data["names"]
    if not isinstance(names, list) or not names or not all(isinstance(n, str) for n in names):
        return problems + ["names is empty or not a list of text"]
    for name in names:
        _check_name("names", name, problems)
    if names != sorted(set(names), key=_name_key):
        problems.append("names are not sorted, each once")
    return problems


def override_row_problem(row: dict) -> str | None:
    """What is wrong with the keys of one row of `weight-overrides.json`, or None."""
    extra = set(row) - set(OVERRIDE_ROW_KEYS) - {"estimate", "patch"}
    missing = set(OVERRIDE_ROW_KEYS) - set(row)
    if extra or missing:
        return "its keys are %s" % ", ".join(sorted(row))
    if "estimate" in row and row["estimate"] is not True:
        return "estimate is true or absent"
    if "patch" in row and "estimate" in row:
        return "a row with patch is never an estimate"
    if "patch" in row and list(row)[-1] != "patch":
        return "patch is not its last key"
    return None


def check_overrides(data: dict, classes: dict[str, dict] | None = None) -> list[str]:
    """What `weight-overrides.json` is held to here: `schema` 1, `source_note` and `rows`, each row the keys
    `OVERRIDE_ROW_KEYS` and at most `estimate` (true) or `patch` besides; a row without `patch` replaces the
    placeholder, one with it a real weight, as `weight_overrides.PATCHES` and, when given, the class files
    `classes` have it. Whether a row without `patch` fits the class data is
    `tools.crafting_helper.weight_overrides check`'s rule."""
    # Imported here: weight_overrides, which owns the reviewed table and the rule, imports this module.
    from tools.crafting_helper import weight_overrides

    if not isinstance(data, dict) or list(data) not in OVERRIDE_FILE_KEYS:
        return ["the file holds exactly schema, source_note and rows, with patches before rows when a row names one"]
    problems = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    rows = data["rows"]
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        return problems + ["rows is not a list of objects"]
    problems += weight_overrides.patches_problems(data)
    tiers = weight_overrides.Tiers(classes) if classes is not None else None
    for i, row in enumerate(rows):
        problem = override_row_problem(row)
        if problem is None and "patch" in row:
            problem = weight_overrides.patch_misfit(row, tiers)
        elif problem is None and row["poe2db"] != PLACEHOLDER_WEIGHT:
            problem = "poe2db is %r, not the placeholder %d, and the row names no patch" % (row["poe2db"],
                                                                                         PLACEHOLDER_WEIGHT)
        if problem is not None:
            problems.append("rows[%d] %s: %s" % (i, weight_overrides.row_label(row), problem))
    return problems


def dumps(data: dict) -> str:
    return json.dumps(data, indent=2, ensure_ascii=False) + "\n"


def _read_data(path: Path) -> tuple[str, dict]:
    """A data file's text, a CRLF checkout read as LF, and what it holds."""
    text = Path(path).read_bytes().decode("utf-8").replace("\r\n", "\n")
    return text, json.loads(text)


def check_dir(data_dir: Path, table=CLASS_TABLE, lists=LIST_PAGES) -> list[str]:
    """Every problem with the data files under `data_dir`."""
    data_dir = Path(data_dir)
    path = data_dir / DATA_INDEX
    if not path.is_file():
        return ["%s is missing; run `extract` first" % path]
    try:
        text, index = _read_data(path)
    except (UnicodeDecodeError, ValueError) as err:
        return ["%s: %s" % (path, err)]
    problems = check_index(index, table)
    if text != dumps(index):
        problems.append("index.json is not written as extract writes it")
    by_name = {c.name: c for c in table}
    classes: dict[str, dict] = {}
    before = len(problems)
    for entry in index.get("classes") or []:
        if not isinstance(entry, dict) or not isinstance(entry.get("file"), str):
            continue
        file = data_dir / entry["file"]
        if not file.is_file():
            problems.append("%s: missing" % entry["file"])
            continue
        try:
            text, data = _read_data(file)
        except (UnicodeDecodeError, ValueError) as err:
            problems.append("%s: %s" % (entry["file"], err))
            continue
        problems.extend("%s: %s" % (entry["file"], p) for p in check_data(data, by_name.get(entry.get("class"))))
        if text != dumps(data):
            problems.append("%s: not written as extract writes it" % entry["file"])
        classes[entry.get("class")] = data
    # Class files that break their own rules cannot hold a row to anything; they are named above.
    held = classes if len(problems) == before else None
    # `extract` writes the catalogue; `weight_overrides import` writes the overrides, which are optional.
    for name, required, writer, rules in (
            (CATALOGUE_FILE, True, "extract", lambda data: check_catalogue(data, lists)),
            (OVERRIDES_FILE, False, "weight_overrides import", lambda data: check_overrides(data, held))):
        file = data_dir / name
        if not file.is_file():
            if required and lists:
                problems.append("%s: missing" % name)
            continue
        try:
            text, data = _read_data(file)
        except (UnicodeDecodeError, ValueError) as err:
            problems.append("%s: %s" % (name, err))
            continue
        problems.extend("%s: %s" % (name, p) for p in rules(data))
        if text != dumps(data):
            problems.append("%s: not written as %s writes it" % (name, writer))
    return problems


# --------------------------------------------------------------------------
# Extract and check

def _cached(cache: Path, record: dict) -> str:
    with open(cache / record["file"], encoding="utf-8", errors="replace") as fh:
        return fh.read()


def extract(cache: Path, out_dir: Path | None = None, out=None, table=CLASS_TABLE, lists=LIST_PAGES) -> dict:
    """Write index.json, every class file and, from `lists`, catalogue-seen.json from the cache.

    Returns {file: data} as written.
    """
    out = out or sys.stdout
    cache = Path(cache)
    index = _load_index(cache)
    missing = []
    for page in _all_pages(table) + list(lists):
        record = index["pages"].get(page.slug)
        if not record or record.get("status") != 200 or not record.get("file") \
                or not (cache / record["file"]).is_file():
            missing.append(page.slug)
    if missing:
        raise ToolError("no cached page for %s in %s; run `fetch` first" % (", ".join(missing), cache))
    files: dict[str, dict] = {}
    problems: list[str] = []
    said: list[str] = []
    for item_class in table:
        pages = {page.slug: _cached(cache, index["pages"][page.slug]) for page in item_class.pages}
        views = {slug: mods_view(html, slug) for slug, html in pages.items()}
        said += fill_blank_rows(item_class, views)
        parsed = [parse_page(pages[page.slug], item_class, page, index["pages"][page.slug]["fetched"],
                             views[page.slug]) for page in item_class.pages]
        data = build_class(item_class, parsed)
        problems.extend("%s: %s" % (item_class.name, p) for p in check_data(data, item_class))
        files[class_file(item_class)] = data
    if lists:
        records = [index["pages"][page.slug] for page in lists]
        seen = build_catalogue([(page, record["fetched"], parse_list(_cached(cache, record), page))
                                for page, record in zip(lists, records)])
        problems.extend("%s: %s" % (CATALOGUE_FILE, p) for p in check_catalogue(seen, lists))
        files[CATALOGUE_FILE] = seen
    if problems:
        raise ExtractError("the extracted data breaks the file rules, nothing written: " + "; ".join(problems[:8]))
    files[DATA_INDEX] = build_index(table)
    out_dir = Path(out_dir) if out_dir is not None else DEFAULT_DATA
    for name, data in files.items():
        path = out_dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_name(path.name + ".tmp")
        with open(tmp, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(dumps(data))
        os.replace(tmp, path)
    for line in said:
        print(line, file=out)
    for item_class in table:
        data = files[class_file(item_class)]
        print("%s: %d bases, %d mods, %d essences, %d liquid, %d Bloodforged; %d unused bases dropped, "
              "%d ordinary-pool placeholder rows"
              % (item_class.name, len(data["bases"]), len(data["mods"]), len(data["essences"]),
                 len(data["liquid"]), len(data["bloodforged"]), sum(p["unused_bases"] for p in data["pages"]),
                 sum(p["placeholders"]["normal"] for p in data["pages"])), file=out)
    if lists:
        print("%s: %d names from %d pages" % (CATALOGUE_FILE, len(files[CATALOGUE_FILE]["names"]), len(lists)),
              file=out)
    print("wrote %d class files and %s under %s"
          % (len(table), " and ".join([DATA_INDEX] + [CATALOGUE_FILE] * bool(lists)), out_dir), file=out)
    return files


def check(data_dir: Path | None = None, out=None, table=CLASS_TABLE, lists=LIST_PAGES) -> list[str]:
    out = out or sys.stdout
    data_dir = Path(data_dir) if data_dir is not None else DEFAULT_DATA
    problems = check_dir(data_dir, table, lists)
    for problem in problems:
        print(problem, file=out)
    print("%s: %s" % (data_dir, "%d problem(s)" % len(problems) if problems else "clean"), file=out)
    return problems


# --------------------------------------------------------------------------
# Diff: what a refresh changed

def load_data(data_dir: Path) -> dict[str, dict]:
    """{class name: class file} of a data folder, in its index's order."""
    data_dir = Path(data_dir)
    try:
        _, index = _read_data(data_dir / DATA_INDEX)
        return {entry["class"]: _read_data(data_dir / entry["file"])[1] for entry in index["classes"]}
    except (OSError, UnicodeDecodeError, ValueError, KeyError, TypeError) as err:
        raise ToolError("%s is not a readable data folder: %r" % (data_dir, err)) from None


def _pair(old: list, new: list, *keys) -> tuple[list[tuple], list, list]:
    """Pair two lists' items by each key in turn; then what no key paired, old and new.

    A key that gives None for an item leaves it to the next one.
    """
    pairs: list[tuple] = []
    for key in keys:
        waiting: dict = {}
        for item in new:
            if key(item) is not None:
                waiting.setdefault(key(item), []).append(item)
        left, taken = [], set()
        for item in old:
            found = waiting.get(key(item))
            if found:
                pairs.append((item, found[0]))
                taken.add(id(found.pop(0)))
            else:
                left.append(item)
        old, new = left, [item for item in new if id(item) not in taken]
    return pairs, old, new


def _show_values(values: list[list]) -> str:
    return ", ".join("%s" % a if a == b else "%s to %s" % (a, b) for a, b in values) or "no value"


def _tier_label(tier: dict) -> str:
    return "tier %d (%silvl %d)" % (tier["tier"], tier["name"] + ", " if tier["name"] else "", tier["ilvl"])


def _tier_changes(old: dict, new: dict) -> tuple[dict[str, int], list[str]]:
    """Counts and lines for what differs between two versions of one modifier's tiers."""
    counts = {"values": 0, "added": 0, "removed": 0}
    found: dict[str, list[str]] = {}
    for variant in list(new["tiers"]) + [v for v in old["tiers"] if v not in new["tiers"]]:
        pairs, gone, fresh = _pair(
            old["tiers"].get(variant, []), new["tiers"].get(variant, []),
            lambda t: (t["name"], t["ilvl"]), lambda t: t["name"] or None, lambda t: t["ilvl"])
        texts = []
        for a, b in sorted(pairs, key=lambda pair: pair[1]["tier"]):
            parts = []
            if a["values"] != b["values"]:
                counts["values"] += 1
                parts.append("%s -> %s" % (_show_values(a["values"]), _show_values(b["values"])))
            parts += ["%s %s -> %s" % (field, a[field], b[field]) for field in ("name", "ilvl", "weight")
                      if a[field] != b[field]]
            if parts:
                texts.append("%s: %s" % (_tier_label(b), "; ".join(parts)))
        counts["removed"] += len(gone)
        counts["added"] += len(fresh)
        texts += ["old %s removed: %s" % (_tier_label(t), _show_values(t["values"])) for t in gone]
        texts += ["%s added: %s" % (_tier_label(t), _show_values(t["values"])) for t in fresh]
        for text in texts:
            found.setdefault(text, []).append(variant)
    return counts, ["%s: %s" % (", ".join(variants), text) for text, variants in found.items()]


def _mod_label(mod: dict) -> str:
    return "%s%s `%s`" % ("desecrated " if mod["section"] == "desecrated" else "", mod["kind"],
                          " / ".join(mod["lines"]))


def _placeholder_share(data: dict, section: str, variants: list[str]) -> str:
    """`51 of 152`, counted from the tiers: an older folder's pages do not record it."""
    rows = sum(len(mod["tiers"].get(v, [])) for mod in data["mods"] if mod["section"] == section for v in variants)
    return "%d of %d" % (sum(placeholder_rows(data["mods"], v)[section] for v in variants), rows)


def _diff_class(old: dict | None, new: dict | None) -> tuple[list, list[str]]:
    """One class's cells of the summary table, and its own lines."""
    out = ["The class is new.", ""] if old is None else ["The class is gone.", ""] if new is None else []
    nothing = {"pages": [], "bases": [], "mods": []}
    old, new = old or nothing, new or nothing
    pairs, gone, fresh = _pair(
        old["mods"], new["mods"],
        lambda m: (m["section"], m["kind"], tuple(m["lines"]), tuple(m["family"])),
        lambda m: (m["section"], m["kind"], tuple(m["lines"])),
        # What is still unpaired with the same text is on the other side.
        lambda m: (m["section"], tuple(m["lines"]), tuple(m["family"])),
        lambda m: (m["section"], tuple(m["lines"])))
    flips, families, changed = [], [], []
    total = {"values": 0, "added": 0, "removed": 0}
    for a, b in sorted(pairs, key=lambda pair: mod_sort_key(pair[1])):
        counts, lines = _tier_changes(a, b)
        total = {key: n + counts[key] for key, n in total.items()}
        if a["kind"] != b["kind"]:
            flips.append("%s, before a %s" % (_mod_label(b), a["kind"]))
        if a["family"] != b["family"]:
            families.append("%s: %s -> %s" % (_mod_label(b), ", ".join(a["family"]), ", ".join(b["family"])))
        if lines:
            changed += ["  - " + _mod_label(b)] + ["    - " + line for line in lines]
    for title, items in (("modifiers added", [_mod_label(m) for m in fresh]),
                         ("modifiers removed", [_mod_label(m) for m in gone]),
                         ("side flips", flips), ("family changes", families)):
        if items:
            out += ["- %s: %d" % (title, len(items))] + ["  - " + item for item in items]
    if changed:
        out += ["- tier changes: %d values, %d tiers added, %d removed"
                % (total["values"], total["added"], total["removed"])] + changed

    before, after = ({(b["name"], b["variant"]) for b in data["bases"]} for data in (old, new))
    for title, bases in (("bases added", after - before), ("bases removed", before - after)):
        if bases:
            out.append("- %s: %d: %s" % (title, len(bases), ", ".join(
                name if variant == "all" else "%s (%s)" % (name, variant) for name, variant in sorted(bases))))

    variants = list(dict.fromkeys(p["variant"] for p in new["pages"] + old["pages"]))
    for section in SECTIONS:
        shares: dict[tuple, list[str]] = {}
        for variant in variants:
            share = tuple(_placeholder_share(data, section, [variant]) for data in (old, new))
            if not all(text.startswith("0 ") for text in share):
                shares.setdefault(share, []).append(variant)
        out += ["- placeholder rows, %s, %s: %s -> %s" % (section, ", ".join(where), *share)
                for share, where in shares.items()]
    cells = ["%d -> %d" % (len(old["mods"]), len(new["mods"])), len(fresh), len(gone), len(flips), total["values"],
             "%d -> %d" % (len(before), len(after)), len(after - before), len(before - after),
             "%s -> %s" % tuple(_placeholder_share(data, "normal", variants) for data in (old, new))]
    return cells, out or ["No change."]


def diff_text(old: dict[str, dict], new: dict[str, dict]) -> str:
    """The Markdown report of two `load_data` results, classes in the new folder's order."""
    def dates(classes: dict[str, dict]) -> str:
        found = sorted({p["fetched"] for data in classes.values() for p in data["pages"]})
        return " to ".join(dict.fromkeys([found[0], found[-1]])) if found else "never"

    def sites(classes: dict[str, dict]) -> str:
        found = sorted({"%s://%s" % urllib.parse.urlsplit(p["url"])[:2]
                        for data in classes.values() for p in data["pages"] if p.get("url")})
        return " and ".join(found) if found else "no site"

    out = [
        "# What changed in the crafting data",
        "",
        "Written by `py -3 -m tools.crafting_helper.poe2db diff`. Old pages from %s, fetched %s; new pages "
        "from %s, fetched %s." % (sites(old), dates(old), sites(new), dates(new)),
        "",
        "Modifiers are matched by their text: a reworded one is one removed and one added. Side flips are "
        "modifiers of unchanged text that moved between prefix and suffix. A base is counted once per "
        "attribute variant. A placeholder row is a tier whose weight on poe2db is %d, which stands for "
        "a weight poe2db does not have; the table counts the ordinary pool only. Essences, liquid emotions, "
        "Bloodforged modifiers and a base's own level and modifiers are not compared." % PLACEHOLDER_WEIGHT,
        "",
        "| Class | Modifiers | added | removed | side flips | tier values changed | Bases | added | removed "
        "| placeholder rows |",
        "|---|---|---|---|---|---|---|---|---|---|",
    ]
    details: list[str] = []
    for name in list(new) + [n for n in old if n not in new]:
        cells, lines = _diff_class(old.get(name), new.get(name))
        out.append("| %s | %s |" % (name, " | ".join(str(cell) for cell in cells)))
        details += ["", "## " + name, ""] + lines
    return "\n".join(out + details) + "\n"


def changed_classes(old: dict[str, dict], new: dict[str, dict]) -> list[str]:
    """The classes whose file a refresh from `new` would change, page fetch dates set aside.

    The new folder's classes first, then those gone. `diff`'s text is no test of
    this: it lists every pool's placeholder share, changed or not, and leaves
    essences, liquid emotions and Bloodforged modifiers out.
    """
    def undated(data):
        if data is None:
            return None
        pages = [{k: v for k, v in page.items() if k != "fetched"} for page in data.get("pages") or []]
        return dict(data, pages=pages)

    return [name for name in list(new) + [n for n in old if n not in new]
            if undated(old.get(name)) != undated(new.get(name))]


def diff(old_dir: Path, new_dir: Path, out_file: Path | None = None, out=None) -> str:
    """Print what changed between two data folders, or write it to `out_file`. Returns the text."""
    out = out or sys.stdout
    text = diff_text(load_data(old_dir), load_data(new_dir))
    if out_file is None:
        out.write(text)
    else:
        with open(out_file, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print("wrote %s" % out_file, file=out)
    return text


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.crafting_helper.poe2db",
        description="Developer-only: fetch poe2db.tw's item-class modifier pages and item lists, write the "
                    "crafting helper's data files from them, check those files, and compare two sets.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{fetch,extract,check,diff}")

    f = sub.add_parser("fetch", help="fetch robots.txt and every stale class and list page into the cache, politely")
    f.add_argument("--cache", type=Path, default=None,
                   help="cache folder, outside any git checkout "
                        "(default %%LOCALAPPDATA%%\\ExilePact2\\crafting-helper\\poe2db-cache)")
    f.add_argument("--delay", type=float, default=DEFAULT_DELAY,
                   help="seconds between requests (default %s, minimum %s)" % (DEFAULT_DELAY, MIN_DELAY))
    f.add_argument("--max-age", type=int, default=DEFAULT_MAX_AGE, metavar="DAYS",
                   help="leave a page fetched within this many days alone (default %d)" % DEFAULT_MAX_AGE)

    e = sub.add_parser("extract", help="write index.json, the class files and catalogue-seen.json from the cached pages")
    e.add_argument("--cache", type=Path, default=None, help="cache folder (default as for fetch)")
    e.add_argument("--out", type=Path, default=None,
                   help="data folder (default apps/crafting-helper/data)")

    c = sub.add_parser("check", help="hold every data file to the schema")
    c.add_argument("--data", type=Path, default=None, help="data folder (default apps/crafting-helper/data)")

    d = sub.add_parser("diff", help="print what changed between two data folders, per class, as Markdown")
    d.add_argument("old", type=Path, help="the older data folder")
    d.add_argument("new", type=Path, help="the newer data folder")
    d.add_argument("--out", type=Path, default=None, help="write the report to this file instead of printing it")
    return parser


def main(argv: list[str] | None = None, fetcher=None, clock=None, table=CLASS_TABLE, lists=LIST_PAGES) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        if args.command == "check":
            return 1 if check(args.data, table=table, lists=lists) else 0
        if args.command == "diff":
            if isinstance(sys.stdout, io.TextIOWrapper):
                # A name may hold a letter the console's code page lacks.
                sys.stdout.reconfigure(encoding="utf-8")
            diff(args.old, args.new, args.out)
            return 0
        cache = args.cache if args.cache is not None else default_cache_dir()
        if args.command == "fetch":
            if not args.delay >= MIN_DELAY:
                print("poe2db: error: refusing --delay %s: the minimum is %s seconds between requests"
                      % (args.delay, MIN_DELAY), file=sys.stderr)
                return 2
            fetch(cache, delay=args.delay, max_age=args.max_age, fetcher=fetcher, clock=clock, table=table,
                  lists=lists)
        else:
            extract(cache, out_dir=args.out, table=table, lists=lists)
    except ToolError as err:
        print("poe2db: error: %s" % err, file=sys.stderr)
        return 1
    except (OSError, json.JSONDecodeError) as err:
        print("poe2db: error: %s" % err, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
