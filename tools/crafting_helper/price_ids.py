"""The base item id of every catalogue item, read from poe2db.tw's item pages: fetch, extract, check.

Developer-only. GGG's Currency Exchange feed names an item by its base item
id (`Metadata/Items/...`), the crafting helper by its own catalogue id. This
tool writes the table between the two and ships it as data:

    py -3 -m tools.crafting_helper.price_ids fetch [--cache DIR] [--lists-cache DIR] [--delay S]
    py -3 -m tools.crafting_helper.price_ids extract [--cache DIR] [--lists-cache DIR] [--market FILE] [--out FILE]
    py -3 -m tools.crafting_helper.price_ids check [--data FILE]

The items are the entries of `apps/crafting-helper/fixtures/catalogue.json`
(the catalogue as `ch-app` writes it), in its order. Each item's page is the
one poe2db's list pages link under that item's name: the five list pages
`poe2db.py` reads are read here from its page cache, which this tool never
writes to and never refreshes. An item no list page links, an item linked to
two different pages and a link that is not one relative page name have no
page.

`fetch` asks for every such page that is not in this tool's own cache yet,
with `poe2db.py`'s session: robots.txt first, one request at a time, at least
`--delay` seconds apart (default 3, never under 2, raised to robots.txt's
`Crawl-delay` when that is longer), only to poe2db.tw, with its User-Agent. A
page is asked for once: a second run asks only for what is missing, and when
nothing is missing it asks nothing, robots.txt included. A page that answers
HTTP 404 is recorded as that and not asked again; any other answer but 200
stops the run and leaves the cache as it was. The cache, by default
`%LOCALAPPDATA%\\ExilePact2\\crafting-helper\\price-ids-cache\\`, holds the
raw pages and `index.json`; it is refused inside a git checkout, because raw
pages are never tracked, and it is not `poe2db.py`'s page cache.

`extract` works offline from both caches. An item's id is its page's own
`Type` row: a name and value pair whose name is `Type`. A page that shows
several items under one name puts each in a tab of its own, and its own item
is the tab the page opens on; the rows of the other tabs are other items'.
Only a value that starts `Metadata/Items/` counts. An item with no page, a
page that was not fetched and a page without such a row give a row with no id
and the reason. Two items with one id stop the run with nothing written: one
of the two links is then wrong, and a price would be shown beside the wrong
item. `--market` names a local copy of one hour's answer of the feed; with it
every row with an id records whether that id was a market key in that hour
(`seen`). Without it a row keeps the `seen` it has in the file being replaced
when its id there is the same one, and is null otherwise: a new item, or one
whose id changed. A file to replace that cannot be read stops the run, since
its `seen` would be lost. An id that was not seen trading is kept.

The output, by default `apps/crafting-helper/data/price-ids.json`, holds
`schema`, `source_note` and `rows`: one row per catalogue id, each with `id`,
`base_item` (the id, or null), `source` (the page's URL, null when the item
has no page), `read` (the day the page was fetched, null when it was not),
`seen`, and `why` when `base_item` is null. It keeps identifiers, URLs and
dates, and nothing else of a page (AGENTS.md § "Legal").

`check` holds that file to these rules and to the catalogue: the same ids in
the same order, each once, every id a `Metadata/Items/` value with a poe2db
URL and an ISO date, no id twice, a reason on every row without one, at least
`MIN_IDS` ids, and an id for each of `REQUIRED` (the three currencies the feed
quotes prices in). It prints each problem and exits 1 on any, 0 when the file
is clean.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
import urllib.parse
from pathlib import Path

from tools.crafting_helper import poe2db
from tools.crafting_helper.poe2db import ExtractError, Session, ToolError, _load_robots
from tools.quest_tracker.poe2db import SystemClock, parse_html, refuse_inside_git, urllib_fetcher

DATA_FILE = "price-ids.json"
DEFAULT_DATA = poe2db.DEFAULT_DATA / DATA_FILE
DEFAULT_CATALOGUE = Path(__file__).resolve().parents[2] / "apps" / "crafting-helper" / "fixtures" / "catalogue.json"
CACHE_INDEX = "index.json"

SCHEMA = 1
SOURCE_NOTE = (
    "Base item ids from poe2db's item pages (poe2db.tw; its wiki content is CC BY-NC-SA 3.0), each read "
    "from the page's own Type row on the row's read date; an id is the game's identifier for the item, "
    "by Grinding Gear Games. `seen` says whether the id was a market key in one recorded hour of GGG's "
    "Currency Exchange feed, and is null when no hour was read for it. An item without an id says why."
)
ID_PREFIX = "Metadata/Items/"
FILE_KEYS = ["schema", "source_note", "rows"]
ROW_KEYS = ["id", "base_item", "source", "read", "seen"]
# The shipped table must give at least this many items an id, and one to each
# of the three currencies the feed quotes prices in; fewer means poe2db's item
# pages cannot be the source, which is a decision and not a data refresh.
MIN_IDS = 200
REQUIRED = ("exalted-orb", "chaos-orb", "divine-orb")

# One page name, as the list pages write it: relative, no path, no query.
_HREF_RE = re.compile(r"^[A-Za-z0-9_%'().,!~*-]+$")
_SAFE_FILE_RE = re.compile(r"[^A-Za-z0-9_.-]")

WHY_NO_LINK = "no poe2db list page links an item of this name"
WHY_NOT_FETCHED = "its poe2db page is not in the cache; run `fetch`"
WHY_NO_ROW = "its poe2db page has no Type row"
WHY_NO_OWN = "its poe2db page shows several items and opens on none of them"


def default_cache_dir() -> Path:
    base = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(base) / "ExilePact2" / "crafting-helper" / "price-ids-cache"


# --------------------------------------------------------------------------
# The items and the page of each

def load_catalogue(path: Path | None = None) -> list[dict]:
    """The catalogue's entries, `{id, name}` each, in the catalogue's order."""
    path = Path(path) if path is not None else DEFAULT_CATALOGUE
    _, groups = poe2db._read_data(path)
    if not isinstance(groups, list):
        raise ToolError("%s is not the catalogue: a list of groups" % path)
    entries = []
    for group in groups:
        for entry in group["entries"]:
            entries.append({"id": entry["id"], "name": entry["name"]})
    ids = [e["id"] for e in entries]
    if len(set(ids)) != len(ids):
        raise ToolError("%s names a catalogue id twice" % path)
    return entries


def parse_links(html: str, page) -> dict[str, set[str]]:
    """The `href` of every item one list page shows in its item tabs, by the item's name."""
    tabs = [tab for tab in parse_html(html).find_all(cls="tab-pane")
            if tab.attrs.get("id", "").endswith("Item") or tab.attrs.get("id") == "Essence"]
    if page.tab not in [tab.attrs.get("id") for tab in tabs]:
        raise ExtractError("%s: no item tab div.tab-pane#%s" % (page.slug, page.tab))
    links: dict[str, set[str]] = {}
    for tab in tabs:
        for card in tab.find_all(cls="flex-grow-1"):
            link = next((a for a in card.find_all("a")
                         if (a.has_class("item_currency") or a.has_class("whiteitem")) and a.text()), None)
            if link is not None:
                links.setdefault(" ".join(link.text().split()), set()).add(link.attrs.get("href", ""))
    return links


def load_links(lists_cache: Path, lists=poe2db.LIST_PAGES) -> dict[str, set[str]]:
    """Every item link of the cached list pages. Reads `poe2db.py`'s cache, writes nothing."""
    lists_cache = Path(lists_cache)
    index = poe2db._load_index(lists_cache)
    links: dict[str, set[str]] = {}
    for page in lists:
        record = index["pages"].get(page.slug)
        if not record or record.get("status") != 200 or not record.get("file") \
                or not (lists_cache / record["file"]).is_file():
            raise ToolError("no cached list page %s in %s; `poe2db.py fetch` writes it" % (page.slug, lists_cache))
        for name, hrefs in parse_links(poe2db._cached(lists_cache, record), page).items():
            links.setdefault(name, set()).update(hrefs)
    return links


def page_of(name: str, links: dict[str, set[str]]) -> tuple[str | None, str | None]:
    """(page name, None) for the page the lists link under `name`, or (None, why there is none)."""
    hrefs = sorted(links.get(name) or ())
    if not hrefs:
        return None, WHY_NO_LINK
    if len(hrefs) > 1:
        return None, "poe2db's list pages link this name to %d pages: %s" % (len(hrefs), ", ".join(hrefs))
    if not _HREF_RE.match(hrefs[0]):
        return None, "poe2db's list pages link this name to %r, which is not one page of the site" % hrefs[0]
    return hrefs[0], None


def item_url(slug: str) -> str:
    return poe2db.page_url(slug)


def _file_name(slug: str) -> str:
    return _SAFE_FILE_RE.sub(lambda m: "~%02X" % ord(m.group()), slug) + ".html"


# --------------------------------------------------------------------------
# Fetch: each item page once

def _have(record: dict | None, cache: Path) -> bool:
    """Whether a page was asked for already: kept, or answered that it does not exist."""
    if not record:
        return False
    if record.get("status") == 404:
        return True
    return record.get("status") == 200 and bool(record.get("file")) and (cache / record["file"]).is_file()


def fetch(cache: Path, lists_cache: Path, catalogue: Path | None = None, delay: float = poe2db.DEFAULT_DELAY,
          fetcher=None, clock=None, out=None, lists=poe2db.LIST_PAGES) -> dict:
    """Fetch robots.txt and every item page the cache lacks.

    Returns {"fetched": [page, ...], "cached": [page, ...], "absent": [page, ...]}.
    """
    out = out or sys.stdout
    if not delay >= poe2db.MIN_DELAY:
        raise ToolError("refusing --delay %s: the minimum is %s seconds between requests"
                        % (delay, poe2db.MIN_DELAY))
    cache = Path(cache)
    refuse_inside_git(cache, "price id cache")
    clock = clock or SystemClock()
    links = load_links(lists_cache, lists)
    slugs: list[str] = []
    for entry in load_catalogue(catalogue):
        slug, _ = page_of(entry["name"], links)
        if slug is not None and slug not in slugs:
            slugs.append(slug)
    index = poe2db._load_index(cache)
    missing = [s for s in slugs if not _have(index["pages"].get(s), cache)]
    cached = [s for s in slugs if s not in missing]
    if not missing:
        print("all %d item pages are in the cache; nothing asked" % len(slugs), file=out)
        return {"fetched": [], "cached": cached, "absent": []}

    session = Session(fetcher or urllib_fetcher, clock, float(delay))
    robots = _load_robots(session)
    crawl_delay = robots.crawl_delay()
    if crawl_delay is not None and crawl_delay > session.delay:
        session.delay = crawl_delay
    refused = [s for s in missing if not robots.allows(item_url(s))]
    if refused:
        raise ToolError("robots.txt disallows %s; nothing fetched" % ", ".join(refused))
    today = clock.today().isoformat()
    fetched: list[str] = []
    absent: list[str] = []
    for slug in missing:
        url = item_url(slug)
        status, body = session.get(url)
        record = {"slug": slug, "url": url, "fetched": today, "status": status}
        if status == 200:
            cache.mkdir(parents=True, exist_ok=True)
            record["file"] = _file_name(slug)
            (cache / record["file"]).write_bytes(body)
            fetched.append(slug)
            print("fetch %s: %d bytes" % (slug, len(body)), file=out)
        elif status == 404:
            cache.mkdir(parents=True, exist_ok=True)
            absent.append(slug)
            print("fetch %s: HTTP 404, recorded and not asked again" % slug, file=out)
        else:
            raise ToolError("%s answered HTTP %s; its cache entry is unchanged (%d page(s) fetched before it)"
                            % (url, status, len(fetched)))
        index["pages"][slug] = record
        poe2db._save_index(cache, index)
    print("fetched %d page(s), %d not there, %d already cached; cache %s"
          % (len(fetched), len(absent), len(cached), cache), file=out)
    return {"fetched": fetched, "cached": cached, "absent": absent}


# --------------------------------------------------------------------------
# Reading one item page

def _type_rows(node) -> list[str]:
    values = []
    for card in node.find_all(cls="name-value"):
        name, value = card.find(cls="name"), card.find(cls="value")
        if name is not None and value is not None and name.text().strip() == "Type":
            values.append(value.text().strip())
    return values


def own_type(html: str) -> tuple[str | None, str | None]:
    """(the page's own base item id, None), or (None, why the page gives none).

    A page with several items keeps each in a `tab-pane`; its own item is the
    pane it opens on (`active`), and only that pane's rows are read.
    """
    root = parse_html(html)
    scope = root
    panes = [pane for pane in root.find_all(cls="tab-pane") if _type_rows(pane)]
    if panes:
        active = [pane for pane in panes if pane.has_class("active")]
        if len(active) != 1:
            return None, WHY_NO_OWN
        scope = active[0]
    values = sorted(set(_type_rows(scope)))
    if not values:
        return None, WHY_NO_ROW
    ids = [value for value in values if value.startswith(ID_PREFIX) and len(value) > len(ID_PREFIX)]
    if not ids:
        return None, "its poe2db page's Type row is not an item id (it does not start %s)" % ID_PREFIX
    if len(ids) > 1:
        return None, "its poe2db page's own item has %d Type rows" % len(ids)
    return ids[0], None


def market_keys(path: Path) -> set[str]:
    """Every item id that is one side of a market in one hour's answer of the feed."""
    with open(path, encoding="utf-8") as fh:
        answer = json.load(fh)
    markets = answer.get("markets") if isinstance(answer, dict) else None
    if not isinstance(markets, list) or not markets:
        raise ToolError("%s is not an hour's answer of the feed: no markets" % path)
    keys: set[str] = set()
    for market in markets:
        keys.update(market["market_pair"])
    return keys


def known_seen(path: Path) -> dict[tuple[str, str], bool | None]:
    """What the file `extract` is about to replace says of each (catalogue id, base item id); empty without one."""
    path = Path(path)
    if not path.is_file():
        return {}
    try:
        _, data = poe2db._read_data(path)
        return {(row["id"], row["base_item"]): row["seen"] for row in data["rows"] if row["base_item"] is not None}
    except (UnicodeDecodeError, ValueError, KeyError, TypeError) as err:
        raise ToolError("%s cannot be read, and replacing it would lose its `seen` (%r); give --market, or another "
                        "--out" % (path, err)) from None


# --------------------------------------------------------------------------
# The file and its rules

def build(entries: list[dict], links: dict[str, set[str]], cache: Path, keys: set[str] | None = None,
          known: dict[tuple[str, str], bool | None] | None = None) -> dict:
    """price-ids.json from the catalogue's entries, the list pages' links and the cached item pages.

    `seen` is read from `keys`, one hour's market keys; without them it is what `known` (`known_seen`) says."""
    cache = Path(cache)
    index = poe2db._load_index(cache)
    rows = []
    for entry in entries:
        row = {"id": entry["id"], "base_item": None, "source": None, "read": None, "seen": None}
        slug, why = page_of(entry["name"], links)
        if slug is not None:
            row["source"] = item_url(slug)
            record = index["pages"].get(slug)
            if not _have(record, cache):
                why = WHY_NOT_FETCHED
            elif record["status"] == 404:
                row["read"] = record["fetched"]
                why = "its poe2db page answered HTTP 404"
            else:
                row["read"] = record["fetched"]
                row["base_item"], why = own_type(poe2db._cached(cache, record))
        if row["base_item"] is None:
            row["why"] = why
        elif keys is not None:
            row["seen"] = row["base_item"] in keys
        else:
            row["seen"] = (known or {}).get((row["id"], row["base_item"]))
        rows.append(row)
    return {"schema": SCHEMA, "source_note": SOURCE_NOTE, "rows": rows}


def _shared_ids(rows: list[dict]) -> list[str]:
    owners: dict[str, list[str]] = {}
    for row in rows:
        if isinstance(row, dict) and isinstance(row.get("base_item"), str):
            owners.setdefault(row["base_item"], []).append(str(row.get("id")))
    return ["%s is the id of %s" % (base, " and ".join(ids)) for base, ids in owners.items() if len(ids) > 1]


def check_data(data, entries: list[dict], min_ids: int = MIN_IDS, required=REQUIRED) -> list[str]:
    """Every way the table breaks its rules or differs from the catalogue; empty when it keeps them."""
    if not isinstance(data, dict) or list(data) != FILE_KEYS:
        return ["keys are not %s" % FILE_KEYS]
    problems: list[str] = []
    if data["schema"] != SCHEMA:
        problems.append("schema is %r, not %d" % (data["schema"], SCHEMA))
    if not isinstance(data["source_note"], str) or "poe2db" not in data["source_note"]:
        problems.append("source_note does not name poe2db")
    rows = data["rows"]
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        return problems + ["rows is not a list of rows"]
    if [row.get("id") for row in rows] != [entry["id"] for entry in entries]:
        problems.append("the rows are not the catalogue's %d ids, each once, in its order" % len(entries))
    for row in rows:
        where = "row %s" % row.get("id")
        base = row.get("base_item")
        keys = ROW_KEYS + (["why"] if base is None else [])
        if list(row) != keys:
            problems.append("%s: keys are not %s" % (where, keys))
            continue
        if base is None:
            if not isinstance(row["why"], str) or not row["why"].strip():
                problems.append("%s: no id and no reason" % where)
            if row["seen"] is not None:
                problems.append("%s: seen is set on a row with no id" % where)
            if row["source"] is None:
                # An item with no page: nothing was read, so there is no date either.
                if row["read"] is not None:
                    problems.append("%s: a read date without a page" % where)
                continue
        else:
            if not isinstance(base, str) or not base.startswith(ID_PREFIX) or len(base) == len(ID_PREFIX) \
                    or base != base.strip():
                problems.append("%s: base_item %r does not start %s" % (where, base, ID_PREFIX))
            if row["seen"] is not None and not isinstance(row["seen"], bool):
                problems.append("%s: seen is not true, false or null" % where)
        source = row["source"]
        parts = urllib.parse.urlsplit(source) if isinstance(source, str) else None
        if parts is None or parts.scheme != "https" or parts.netloc != poe2db.SITE_HOST:
            problems.append("%s: source %r is not a poe2db URL" % (where, source))
        if (base is not None or row["read"] is not None) and not poe2db._is_iso_date(row["read"]):
            problems.append("%s: read %r is not an ISO date" % (where, row["read"]))
    problems.extend(_shared_ids(rows))
    by_id = {row.get("id"): row for row in rows}
    with_id = sum(1 for row in rows if row.get("base_item") is not None)
    if with_id < min_ids:
        problems.append("only %d of %d items have an id; at least %d must" % (with_id, len(rows), min_ids))
    for item in required:
        if (by_id.get(item) or {}).get("base_item") is None:
            problems.append("%s has no id" % item)
    return problems


def check_file(path: Path, catalogue: Path | None = None, min_ids: int = MIN_IDS, required=REQUIRED) -> list[str]:
    path = Path(path)
    if not path.is_file():
        return ["%s is missing; run `extract` first" % path]
    try:
        text, data = poe2db._read_data(path)
    except (UnicodeDecodeError, ValueError) as err:
        return ["%s: %s" % (path, err)]
    problems = check_data(data, load_catalogue(catalogue), min_ids, required)
    if text != poe2db.dumps(data):
        problems.append("%s is not written as extract writes it" % path.name)
    return problems


def group_counts(data: dict, catalogue: Path | None = None) -> list[tuple[str, int, int]]:
    """(group label, items with an id, items) per catalogue group, in the catalogue's order."""
    path = Path(catalogue) if catalogue is not None else DEFAULT_CATALOGUE
    _, groups = poe2db._read_data(path)
    have = {row["id"] for row in data["rows"] if row["base_item"] is not None}
    return [(group["label"], sum(1 for e in group["entries"] if e["id"] in have), len(group["entries"]))
            for group in groups]


def extract(cache: Path, lists_cache: Path, catalogue: Path | None = None, market: Path | None = None,
            out_file: Path | None = None, out=None, lists=poe2db.LIST_PAGES) -> dict:
    """Write price-ids.json from the caches. Returns the data as written."""
    out = out or sys.stdout
    out_file = Path(out_file) if out_file is not None else DEFAULT_DATA
    entries = load_catalogue(catalogue)
    keys = market_keys(market) if market is not None else None
    known = known_seen(out_file) if keys is None else None
    data = build(entries, load_links(lists_cache, lists), cache, keys, known)
    shared = _shared_ids(data["rows"])
    if shared:
        raise ExtractError("two items with one id, nothing written: " + "; ".join(shared[:8]))
    # The count and the three quote currencies are the shipped file's rule (`check`), not this step's:
    # a table that falls short is still written, so that what is missing can be read.
    problems = check_data(data, entries, min_ids=0, required=())
    if problems:
        raise ExtractError("the table breaks the file rules, nothing written: " + "; ".join(problems[:8]))
    out_file.parent.mkdir(parents=True, exist_ok=True)
    tmp = out_file.with_name(out_file.name + ".tmp")
    with open(tmp, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(poe2db.dumps(data))
    os.replace(tmp, out_file)
    rows = data["rows"]
    with_id = [row for row in rows if row["base_item"] is not None]
    for label, have, total in group_counts(data, catalogue):
        print("%s: %d of %d with an id" % (label, have, total), file=out)
    for row in rows:
        if row["base_item"] is None:
            print("no id for %s: %s" % (row["id"], row["why"]), file=out)
    if keys is not None:
        print("%d of %d ids were market keys in the recorded hour" %
              (sum(1 for row in with_id if row["seen"]), len(with_id)), file=out)
    else:
        print("%d of %d ids keep the `seen` of the replaced file" %
              (sum(1 for row in with_id if row["seen"] is not None), len(with_id)), file=out)
    print("wrote %s: %d rows, %d with an id" % (out_file, len(rows), len(with_id)), file=out)
    return data


def check(data_file: Path | None = None, catalogue: Path | None = None, out=None) -> list[str]:
    out = out or sys.stdout
    data_file = Path(data_file) if data_file is not None else DEFAULT_DATA
    problems = check_file(data_file, catalogue)
    for problem in problems:
        print(problem, file=out)
    print("%s: %s" % (data_file, "%d problem(s)" % len(problems) if problems else "clean"), file=out)
    return problems


# --------------------------------------------------------------------------
# Command line

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="py -3 -m tools.crafting_helper.price_ids",
        description="Developer-only: read each catalogue item's base item id from its poe2db.tw page, write "
                    "the crafting helper's price id table from them, and check that table.")
    sub = parser.add_subparsers(dest="command", required=True, metavar="{fetch,extract,check}")

    def caches(p):
        p.add_argument("--cache", type=Path, default=None,
                       help="this tool's page cache, outside any git checkout "
                            "(default %%LOCALAPPDATA%%\\ExilePact2\\crafting-helper\\price-ids-cache)")
        p.add_argument("--lists-cache", type=Path, default=None,
                       help="poe2db.py's page cache, read for the list pages and never written "
                            "(default %%LOCALAPPDATA%%\\ExilePact2\\crafting-helper\\poe2db-cache)")
        p.add_argument("--catalogue", type=Path, default=None,
                       help="the catalogue (default apps/crafting-helper/fixtures/catalogue.json)")

    f = sub.add_parser("fetch", help="fetch robots.txt and every item page the cache lacks, politely")
    caches(f)
    f.add_argument("--delay", type=float, default=poe2db.DEFAULT_DELAY,
                   help="seconds between requests (default %s, minimum %s)" % (poe2db.DEFAULT_DELAY, poe2db.MIN_DELAY))

    e = sub.add_parser("extract", help="write price-ids.json from the cached pages")
    caches(e)
    e.add_argument("--market", type=Path, default=None,
                   help="a local copy of one hour's answer of the Currency Exchange feed, to fill `seen` from "
                        "(without it, an unchanged id keeps the `seen` of the file replaced)")
    e.add_argument("--out", type=Path, default=None,
                   help="the file to write (default apps/crafting-helper/data/price-ids.json)")

    c = sub.add_parser("check", help="hold price-ids.json to its rules and to the catalogue")
    c.add_argument("--data", type=Path, default=None,
                   help="the file to check (default apps/crafting-helper/data/price-ids.json)")
    c.add_argument("--catalogue", type=Path, default=None,
                   help="the catalogue (default apps/crafting-helper/fixtures/catalogue.json)")
    return parser


def main(argv: list[str] | None = None, fetcher=None, clock=None, lists=poe2db.LIST_PAGES) -> int:
    args = build_parser().parse_args(argv)
    try:
        if args.command == "check":
            return 1 if check(args.data, args.catalogue) else 0
        cache = args.cache if args.cache is not None else default_cache_dir()
        lists_cache = args.lists_cache if args.lists_cache is not None else poe2db.default_cache_dir()
        if args.command == "fetch":
            if not args.delay >= poe2db.MIN_DELAY:
                print("price_ids: error: refusing --delay %s: the minimum is %s seconds between requests"
                      % (args.delay, poe2db.MIN_DELAY), file=sys.stderr)
                return 2
            fetch(cache, lists_cache, args.catalogue, delay=args.delay, fetcher=fetcher, clock=clock, lists=lists)
        else:
            extract(cache, lists_cache, args.catalogue, market=args.market, out_file=args.out, lists=lists)
    except ToolError as err:
        print("price_ids: error: %s" % err, file=sys.stderr)
        return 1
    except (OSError, KeyError, json.JSONDecodeError) as err:
        print("price_ids: error: %s" % err, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
