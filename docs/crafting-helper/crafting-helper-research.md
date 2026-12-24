# Crafting Helper: research note

What the crafting helper's modifier data rests on: which poe2db.tw pages it
reads and what they carry, the developer tool that turns them into the
shipped data, the shape of those files, and what is not established. The
crafting mechanics themselves (currencies, omens, essences, desecration and
the rest) are described in [`crafting-mechanics.md`](crafting-mechanics.md).

The data is poe2db's reference data about item classes, not a structure of
the game client, so nothing here goes into `docs/RUNTIME_DATA_MODELS.md`. No
decompiler was used. The sources are poe2db.tw's item-class pages and five
of its item lists, fetched 2026-12-24 by the tool below (61 pages and
robots.txt, one request at a time, 3 s apart), after the game's patch 1.0.1
([`patch-1-0-1.md`](patch-1-0-1.md)); before that on 2026-12-17, when they
showed Path of Exile 2 1.0 ([`patch-1-0.md`](patch-1-0.md) § "Is each poe2db
page 1.0" has the evidence per page), and first on 2026-10-28, before 1.0.
poe2wiki is not read, and the tool reads nothing of Craft of Exile. Craft of
Exile 2's weights for the 1,330 ordinary tiers outside the jewels where
poe2db shows only its placeholder, and for 41 where the patch notes show
poe2db's weight to be out of date, come from a snapshot of the site's data of
2026-12-24 kept outside the repository, and are imported
row by row (§ "Data files", `weight-overrides.json`). What the
refreshes changed is in § "The 1.0 refresh" and § "The 1.0.1 refresh". The trade search's
stat ids come from the trade site's public stat list, fetched 2026-12-17
(§ "Trade stat ids"); the trade site's ids and query format are a
website's interface, not a fact about the game client either.

## poe2db ModsView pages

Counted on the pages of 2026-12-17; the pages of 2026-12-24 have the same
shape, and the counts that moved are in § "The 1.0.1 refresh". Its robots.txt disallowed only
`/*/marked` and `/*/markdown_history` when it was read on 2026-10-28; `fetch`
reads it again on every run.

- **Which pages.** The class pages (`/us/Gloves`, `/us/Boots`, `/us/Helmets`,
  `/us/Body_Armours`, `/us/Jewels`) carry text only: no
  ModsView, no weights, no levels, and no link to the attribute pages (read
  2026-10-28). The
  data lives on one page per attribute variant for four armour classes
  (`/us/Gloves_str` … `/us/Gloves_dex_int`; Body Armours add
  `Body_Armours_str_dex_int`), one
  page per class for weapons, shields, offhands and jewellery
  (`/us/Tower_Shields`, `/us/Daggers`, `/us/Rings`, …), and one page per
  jewel base (`/us/Ruby`, `/us/Time-Lost_Diamond`, …). The tool's class table
  names all 56; every one answered 200 and carried a ModsView on 2026-12-17.
  The three `Shields_*` pages of before 1.0 answer 404 since.
- **The ModsView object.** Each page calls `new ModsView({...})` exactly once;
  the argument is a JSON object, read with `json.JSONDecoder().raw_decode`
  from its opening brace. Top-level keys seen across the 56 pages: `opt`,
  `baseitem`, `config`, `gen`, `ids` (jewel pages: a list of integers, not a
  row group) and 43 row groups. `opt.ItemClassesCode` is the class's code
  (`Gloves`, `Helmet`, `Body Armour`, `Warstaff` for Quarterstaves,
  `TrapTool` for Traps, `Jewel`, …); `baseitem.opts` lists the attribute
  variants on armour pages and is absent or empty elsewhere; on a jewel page
  `baseitem.Code` is the jewel's own base name.
- **Row groups kept.** Totals over the 56 pages: `normal` 7921 rows,
  `essence` 1864, `desecrated` 870, `perfect_essence` 487, `bloodmark` 173
  (on 41 of the 56 pages), `liquid` 96 (jewel pages only; empty on every
  equipment page). `bloodmark` is new with 1.0 and kept since 1.0.5: the
  Bloodforged modifiers a forged Bloodmark can become, written to the class
  file's `bloodforged` list. A route can aim at one.
- **Row groups counted and dropped.** Non-empty on some page, with their
  totals: `socketable` 4710, `bonded` 3675, `corrupted` 553,
  `corruption_upgrade` 521, `berserking` 180, `marksman`
  168, `soul` 147, `decay` 138, `destruction` 126, `chronomancy` 102,
  `breach_caster` 89, `breach_minion` 74, `breach_otherworldly` 36.
  Empty on every page: `bestiary`, `crusader`,
  `delve`, `eater`, `elder`, `enchant`, `graft_corrupted`, `haunted`,
  `hunter`, `incursion`, `infamous`, `master`, `redeemer`, `rotmother`,
  `scourgedown`, `scourgeup`, `searing`, `sentinel`, `shaper`, `synthesis`,
  `synthesis_corrupted`, `veiled`, `warbands`, `warlord`.
- **Modifier rows** (`normal`, `desecrated`): `Name` (affix name, plain
  text), `Level` (the modifier's item level, as a string),
  `ModGenerationTypeID` (`"1"` prefix, `"2"` suffix), `ModFamilyList` (list
  of family names), `DropChance` (string or integer) and `str` (the displayed
  text as HTML). `DropChance` is absent on 48 desecrated rows, all on jewel
  pages.
- **Essence rows** (`essence`, `perfect_essence`) add `Code` (the modifier's
  id), `IsPerfect`, `IsAlloy`, `Removes`, and a `Name` that is a link to the
  essence's page (slug from the link, name from its text). `perfect_essence`
  holds the perfect essences, the corrupted ones (Hysteria, Horror, the
  Abyss) and the alloys. One essence can appear as several rows with
  different `Code` but the same display.
- **Liquid rows** (`liquid`) have the essence row's shape without
  `IsPerfect`/`IsAlloy`/`Removes`, and a `Name` linking to a liquid emotion
  (`Diluted_Liquid_Ire` and the like).
- **The text.** Values are `span.mod-value`; a range is two numbers joined by
  an em dash (U+2014) in a `span.ndash`, possibly negative or decimal; lone
  numbers occur too. Since 1.0 a range may be printed high end first: 138 value
  pairs of the shipped modifier tiers are, on "reduced" and "faster" lines
  (none before). The files keep the page's order, and `ch-data` reads a pair
  lower end first. Keyword links keep their text. `<br>` separates lines:
  681 kept rows have more than one. 16 kept rows carry a `span.secondary` (a
  hidden internal stat, not item text); the tool drops it, as the waystone
  tool does.
- **Weights.** On 40 of the 56 pages the `normal` rows carry real spawn
  weights (1000, 800, 500, 250, 125 …). Every `desecrated` row has 1 or
  nothing, and every `normal` row is 1 on 16 pages: the eight jewels,
  `Body_Armours_str_dex_int` and the seven classes new in 1.0. A 1 is the
  site's placeholder, not a weight. It also stands on 265 of the 5,999
  `normal` tiers of the 40 other pages, in 24 of them (§ "The 1.0 refresh",
  "The weight trap").
- **Base types.** Armour variant pages hold them in a tab `#<X>BaseItem`
  whose header reads like "Gloves BaseItem /35", single-class pages in
  `#<Class>Item` ("Rings Item /29"). Each base is a card whose name link has
  class `whiteitem` (the image link has it too), with an optional
  "Requires: Level …" block and implicit lines. The header's `/N` equalled
  the card count on every page. No drop level is on these pages.
- **Families with several templates.** One family can hold modifiers with
  different text in one class (the socketed-skill levels for melee, spell,
  minion and projectile skills share one family). Shipped counts of families
  with more than one template: 147 on jewels, 0 to 8 per other class.
- **Item lists.** Five more pages list items by name in tabs whose header
  carries a count, checked like the base tabs: `/us/Stackable_Currency`,
  `/us/Omen`, `/us/Catalysts`, `/us/Essence` and `/us/Liquid_Emotions`, 326
  names in all. Listed is not obtainable: poe2db still lists items GGG made
  unobtainable ([`patch-1-0.md`](patch-1-0.md) says which).

Counts from this run, after grouping (`extract`'s summary): 1775 base
entries (one per base and variant page), 1056 normal and 480 desecrated
modifiers holding 8789 tiers, 1016 essence entries and 71 liquid-emotion
entries. Sceptres have no desecrated rows; jewels have no essences.

## The 1.0 refresh

The pages of 2026-12-17 against those of 2026-10-28. The tier-by-tier
difference is [`patch-1-0-data-diff.md`](patch-1-0-data-diff.md), as `diff`
printed it; what GGG announced, against what poe2db shows, is
[`patch-1-0.md`](patch-1-0.md). What follows was counted on the cached pages
and the shipped files, offline.

- **What stopped the old tool**, and what it does now:
  - the `Shields_*` pages answer 404. The class table names `Tower_Shields`,
    `Crest_Shields` and `Targes` in their place, and the four new weapon
    pages;
  - the new row group `bloodmark` (173 rows on 41 pages) was neither kept nor
    known. It was put on the ignored list and counted, and is kept since
    1.0.5 (the class file's `bloodforged` list);
  - two bases marked `[DNT-UNUSED]`, one on Staves and one on Targes, broke
    the rule that a name holds no bracket. They are not in the game, so they
    are dropped and counted in the page's `unused_bases`.
- **A reworded modifier is a new id.** An id comes from the modifier's text,
  so a changed word or capital is one modifier removed and one added. That
  is by design: the trade text changes with it. `diff` is how to see it.
- **The weight trap.** Of the 5,947
  `normal` equipment tiers that kept their text, name and item level, 5,943
  show the weight they had before 1.0. That count fits poe2db not having
  refreshed its spawn weights, and it fits weights the game did not change;
  which of the two it is is not established. The other four, physical leech's best
  tiers on bows and crossbows, went from the placeholder to 1000. The
  modifiers that are new, reworded or moved to the other side show the
  placeholder 1 on 245 of their 254 tiers on those pages; the other nine are
  two reworded ones (a quiver's chance to pierce, a bow's chance of one more
  projectile) that have real weights. A page like that still tests as
  `spawn`, and counting its 1 as a weight made the pool's total too small,
  so every surviving modifier's chance read too high. Each page now records
  its placeholder rows (`placeholders`), and `ch-data` calls a pool with one
  in it unknown. `normal` placeholder rows on the pages that carry weights:

  | Page | Placeholder rows | Side |
  |---|---|---|
  | Wands | 51 of 152 | both |
  | Staves | 57 of 158 | both |
  | One Hand Maces, Two Hand Maces | 17 of 155 each | suffix |
  | Talismans | 15 of 161 | suffix |
  | Crossbows | 11 of 151 | suffix |
  | Spears | 10 of 160 | suffix |
  | Bows | 10 of 144 | suffix |
  | Amulets | 9 of 212 | suffix |
  | Quarterstaves | 7 of 153 | suffix |
  | Foci | 6 of 108 | prefix |
  | Gloves | 5 on each of the 6 pages | suffix |
  | Belts | 5 of 140 | prefix |
  | Rings | 5 of 203 | suffix |
  | Sceptres | 4 of 150 | prefix |
  | Body Armours `int`, `str_int`, `dex_int` | 3 each | suffix |
  | Quivers | 2 of 97 | suffix |

  None on Boots, Helmets, Bucklers and Body Armours `str`, `dex` and
  `str_dex`. Whether the numbers from before 1.0 still hold is not
  established; every known chance says where they come from. Since the
  routes workorder every one of these 265 rows, and the 1,220 ordinary
  tiers of `Body_Armours_str_dex_int` and the seven new classes, carries
  Craft of Exile 2's weight instead (§ "Data files",
  `weight-overrides.json`), so these pools are known again; the jewels'
  702 placeholder tiers are not, since the site gives every jewel
  modifier 1 too.
- **The `family` check.** `family` is copied from each row's `ModFamilyList`,
  so it cannot differ from poe2db's by construction: all 8,791 `normal` and
  `desecrated` rows of the pages were looked up in the built files, and none
  has a family that is missing there. No modifier that kept its text and side
  changed family in 1.0. One modifier has no family name at all, the
  desecrated Dagger suffix on maximum Impales, so nothing can conflict with
  it. Against Craft of Exile 2, looked at by hand on 2026-12-17, one family
  differed on the old data: Ancient Concentrated Liquid Fear on the Time-Lost
  Sapphire. Re-read on the refreshed data it agrees: poe2db now gives it the
  critical damage bonus and the family `CriticalStrikeMultiplier` on the
  Time-Lost Ruby, Emerald and Sapphire, so the difference was 1.0's change,
  not the sources'. That the game's own rule is "two modifiers that share a
  family name exclude each other" is how both sites model it, not
  established.

## The 1.0.1 refresh

The pages of 2026-12-24, after the game's patch 1.0.1 of 2026-12-23, against
those of 2026-12-17. The tier-by-tier difference is
[`patch-1-0-1-data-diff.md`](patch-1-0-1-data-diff.md), as `diff` printed it;
what the notes announce is [`patch-1-0-1.md`](patch-1-0-1.md). What follows
was counted on the cached pages and the shipped files, offline.

- **Two things stopped the tool**, and what it does now:
  - poe2db split the row group `socketable` into six: `Rune` (2655 rows),
    `SoulCore` (792), `UniqueRune` (1199), `Idol` (322), `AbyssalEye` (75) and
    `CongealedMist` (6), so the pages have 48 groups. They are augments for
    sockets, as `socketable` was, and are ignored and counted as it was;
  - one `normal` row on the Time-Lost Emerald page, "of Reloading", came with
    no displayed text. A row without text still stops the run. `BLANK_ROWS`
    names this one row, and its text is taken from the one row on another
    jewel page that agrees with it in every other field (the Time-Lost
    Diamond's). None, or two with different text, stops the run. The command
    prints that it borrowed a line, and says when the page shows it again.
- **Rows.** `normal` 7923 (two more: the sceptres' new suffix),
  `perfect_essence` 500 (13 more, the two new essences), `bloodmark` 194 on 47
  pages (173 on 41), `bonded` 3859. `essence`, `desecrated`, `liquid` and the
  other dropped groups did not change.
- **`extract`'s summary**: 1800 base entries, 1057 normal and 480 desecrated
  modifiers holding 8791 tiers, 1029 essence entries and 71 liquid-emotion
  entries. The five item lists hold 327 names: the two new essences came, and
  Bloodstone of Sevira went.
- **Weights.** The Daggers page has real weights for the first time, on all
  157 ordinary tiers, so 41 of the 56 pages have spawn weights and 15 do not:
  the eight jewels, `Body_Armours_str_dex_int` and the other six classes new
  in 1.0. No weight moved on any other page, although the notes say that some
  on rings and amulets did: poe2db took over the patch's values and not its
  weights. The placeholder stands on 267 of the 6,158 `normal` tiers of the 41
  pages, in the same 24 of them. The two more are the sceptres' suffix, so
  neither side of a sceptre is fully weighted by poe2db now.
- **The daggers' weights against Craft of Exile 2's**: 124 of 157 agree. The
  33 others are added cold damage (10 tiers, poe2db 0.8 times the site's),
  added fire damage (9, 1.125 times), added lightning damage (10, 1.1 times)
  and the level of all Melee Skills (4, half). Which is right is not
  established; poe2db's are used.
- **A Bloodforged line is no proof of the kind any more.** Until this refresh
  no Bloodforged modifier shared its line with another modifier of its class.
  Now `+#% to maximum Block chance` on the three shield classes and Bucklers
  is also a desecrated modifier's (2-4 against 1-2), and the reduced Critical
  Damage Bonus on Targes an ordinary one's (75-100 against 21-54). `ch-data`
  tells them apart by the fracture, the name `of Blood` and the ranges.
- **Letter case.** poe2db now writes "uses" in the trap cooldown lines where
  it wrote "Uses". Which the game prints is not established, so `ch-data`
  compares lines without regard to letter case.

## Data extractor

`tools/crafting_helper/poe2db.py`, standard library only, developer-only.
Four commands:

```
py -3 -m tools.crafting_helper.poe2db fetch [--cache DIR] [--delay S] [--max-age DAYS]
py -3 -m tools.crafting_helper.poe2db extract [--cache DIR] [--out DIR]
py -3 -m tools.crafting_helper.poe2db check [--data DIR]
py -3 -m tools.crafting_helper.poe2db diff OLD NEW [--out FILE]
```

- **`fetch`** reads robots.txt, then every page of the class table and the
  five item lists not fresh
  in the cache, one request at a time, `--delay` seconds apart (default 3,
  minimum 2, raised to robots.txt's `Crawl-delay` when that is longer), with
  a User-Agent naming the tool and this repository, and only to poe2db.tw.
  A page fetched within `--max-age` days (default 7) is not asked again; when
  every page is fresh nothing is asked, robots.txt included. The cache
  defaults to `%LOCALAPPDATA%\ExilePact2\crafting-helper\poe2db-cache\` and
  holds the raw pages plus `index.json` (URL, fetch date, HTTP status, file
  per page). It refuses: a `--delay` under the minimum (exit 2), a cache
  folder inside a git checkout (raw pages are never tracked), a run with a
  page robots.txt disallows (nothing is fetched), and any answer other than HTTP 200 (the run stops
  and that page's cache entry is left as it was). A full run is 61
  requests plus robots.txt.
- **`extract`** works offline from the cache and writes `index.json`,
  `classes/<class>.json` and `catalogue-seen.json` under `--out` (default
  `apps/crafting-helper/data`). It builds every class, checks each with
  `check_data`, and writes nothing unless all pass. It refuses, naming the
  page, when: a page of the table is not in the cache; a page has no `new
  ModsView(` call, more than one, or an argument that is not JSON;
  `opt.ItemClassesCode` is not the table's code; `baseitem.opts` is present
  and differs from the table's variants; `normal` is missing or empty; a
  kept row lacks a required key (`DropChance` is optional); a kept row's
  generation type is not 1 or 2; a value does not parse; the base tab's card
  count differs from its header's `/N`; or a non-empty row group is neither
  kept nor on the known-ignored list; or a kept row has no displayed text and
  is not the one named in `BLANK_ROWS` (§ "The 1.0.1 refresh"). Run again on the cached pages of
  2026-12-24, it wrote the shipped files again.
- **`check`** loads `index.json`, every class file it names and
  `catalogue-seen.json`, and `weight-overrides.json` when it is there (that
  its `rows` are objects, and since 1.0.7 that every row with a `patch` is
  proved by the reviewed table; `ch-data` checks what the rest say), prints each
  problem and exits 1 on any, 0 when the files keep the schema below and are
  byte for byte what `extract` would write. `tests/test_crafting_helper_data.py`
  holds the shipped files to the same rules plus the facts pinned below.
- **`diff`** compares two data folders and prints, as Markdown, what changed
  per class: modifiers added, removed and moved to the other side, tier
  values, bases, and placeholder rows. The older folder may lack a class or a
  field. Essences, liquid emotions, Bloodforged modifiers and a base's level
  and implicits are not compared.

The tool's fixture tests (`tests/test_crafting_helper_poe2db.py`) run on
synthetic pages in the site's shape with invented modifier lines, an
injected fetcher and clock, and no network.

## Data files

As shipped under `apps/crafting-helper/data/`. Every file is UTF-8 with LF
line endings, written by one fixed JSON dump (two-space indent, a trailing
newline), with keys in a fixed order and lists sorted by content rather than
page order, so a refresh diffs cleanly.

**`index.json`**: `schema` (1), `source_note` (names poe2db, its CC BY-NC-SA
3.0 licence and GGG's game text quoted under the owner's 2026-10-24
decision), and `classes`, one `{class, file, variants}` per item class in
the class table's order: Gloves, Boots, Helmets, Body Armours
(6, 6, 6 and 7 variants), Tower Shields, Crest Shields, Targes, Quivers,
Bucklers, Foci, Wands, One Hand Maces, One Hand Swords, Daggers,
Sceptres, Spears, Bows, Staves, Two Hand Maces, Two Hand Swords,
Quarterstaves, Crossbows,
Talismans, Traps, Belts, Amulets, Rings (variant `all`), and Jewels (8
variants, one per jewel base, the slug in kebab case: `ruby` …
`time-lost-diamond`).
`class` is the game's "Item Class:" text, the key the item parser and the
blueprints join on; for the seven classes new in 1.0 it is poe2db's plural
name. What the game prints is measured for one of them, `Two Hand Swords`
(the owner's copied sword, 2026-12-22), and not established for the other six.

**`classes/<class>.json`**: `schema`, `class`, `code` (poe2db's class code),
`source_note`, then:

- `pages`: one `{variant, url, fetched, weights, ignored, unused_bases,
  placeholders}` per page.
  `weights` has `normal` and `desecrated`, each `spawn` (some row has an
  integer weight above 1), `not-established` (rows present, none above 1) or
  `none` (no rows). `ignored` counts the dropped row groups by name,
  `unused_bases` the bases dropped for poe2db's `[DNT-UNUSED]` mark, and
  `placeholders` the `normal` and `desecrated` tiers whose weight is 1.
- `bases`: `{name, variant, req_level, implicits}`; `req_level` is an
  integer or null (no requirement shown), `implicits` a list of
  `{lines, values}`.
- `mods`: `{id, section, kind, family, lines, tiers}`, and on the `normal`
  modifiers of Amulets, Rings and Jewels `tags` (below). `section` is `normal`
  or `desecrated`, `kind` `prefix` or `suffix`, `family` the family list.
  `tiers` maps each variant the modifier appears on to its tiers,
  `{tier, name, ilvl, weight, values}`, numbered 1..n without gaps from the
  highest item level down (equal levels: higher values first). `weight` is
  the page's number, the placeholder 1 included (`ch-data` reads a 1 as no
  weight), or null when the row has none.
  `tags` (since 1.0.7) says which of the thirteen catalyst tags the page's own
  mod tags (`fossil_no`) give the modifier, sorted: `attack`, `attribute`,
  `caster`, `chaos`, `cold`, `defences`, `fire`, `life`, `lightning`, `mana`,
  `minion`, `physical`, `speed`; `[]` for none. They are read, never worked
  out from the wording. `extract` stops when the rows of one modifier
  disagree, `check` refuses any other tag, and no other class or section has
  the key. 34 modifiers of Amulets (7 with no tag), 31 of Rings (2) and 316 of
  Jewels (134).
- `essences`: `{name, slug, group, perfect, alloy, removes, kind, ilvl,
  family, lines, values, variants, matches}`; `group` is `essence` or
  `perfect_essence`; `variants` lists the pages it appeared on; `matches`
  maps each of those variants to `{mod, tier}` (the modifier tier it adds)
  or null.
- `liquid`: the essence shape without `group`, `perfect`, `alloy` and
  `removes`.
- `bloodforged` (since 1.0.5): `{id, kind, name, ilvl, family, lines, values,
  tags, variants}`, from the page's `bloodmark` rows; 111 modifiers on 26
  classes, an empty list on Jewels and Quivers. `kind` is always `suffix` and
  `ilvl` 65; `extract` stops on a row that is anything else. `tags` are the
  faction tags (`conquerors_..._mod`) of the row, at least one, and
  `variants` the pages it appeared on. There are no tiers and no weight:
  every row read shows poe2db's placeholder.

**`catalogue-seen.json`**: `schema`, `source_note`, `fetched` (an ISO date),
`pages` (each item list's URL and fetch date) and `names`, the item names the
five lists showed. `tests/test_crafting_helper_data.py` holds every name of
the app's catalogue to it.

**`weight-overrides.json`**: `schema`, `source_note`, `patches` and `rows`,
spawn weights from a source other than poe2db for tiers poe2db has none for
or, since 1.0.7, shows one for that a game patch changed, one
row per tier: `class`, `variant`, `mod`, `tier`, `weight` (the value used),
`poe2db` (what poe2db shows), `source`, `url`, `read` and, where it is
flagged, `estimate`, or, where a patch note backs it, `patch`. `patches` is
the reviewed table such a row must fit: per patch its source, URL and read
date, and per change the class, the modifiers and the percent of the old
weight
([`crates/ch-data/README.md`](../../apps/crafting-helper/crates/ch-data/README.md),
"Overrides"). It is never edited by hand: `py -3 -m
tools.crafting_helper.weight_overrides import <research file>...` writes it
from research files and the shipped class data, and `check` holds the
shipped file to the same rules. A row without a `patch` is imported only where the class
file's ordinary pool has that tier at the placeholder, the research row's
poe2db value is 1, the research file names a 1.0 data patch, and the other
source's value is a whole number above 1 with no reason given; a row that
does not fit the data stops the import, and nothing is written. `ch-data`
applies each row when it loads the class file and refuses one aimed at a
tier with a real poe2db weight, as it refuses every other misfit. A row with
a `patch` is the one exception: it must aim at a real weight, and its own
must be exactly the percent `patches` gives for that class and modifier.

It holds 1,371 rows, all from Craft of Exile 2 (beta.craftofexile.com,
data patch 1.0.1.1, read 2026-12-24), imported from the research file that
`coe2_weights compare` writes outside the repository: 267 in the 24 pages
with gaps, 1,063 on `Body_Armours_str_dex_int` and the six new classes poe2db
does not weigh, and 41 that replace a real weight on the word of the notes of
the game's patch 1.0.1 (increased Fire, Cold, Lightning and Chaos Damage on
rings, 24 tiers, 500 to 750; Life Regeneration on rings, 7, and amulets, 10,
1000 to 800). 85 rows, in 52 (class, variant, modifier) entries, are flagged
`estimate`, by the rule below.

The first import, of 2026-12-17 (data patch 1.0.0.5.2), held 1,485 rows from two research files
of the same day kept outside the repository: 265 rows in 24 pools of 17
classes (the placeholder rows of § "The weight trap") and 1,220 in the
eight pools of `Body_Armours_str_dex_int` and the seven new classes. No
row was left out and none aimed at a tier with a real weight. Only names,
ids and numbers are imported, never a modifier's text. What backs the
values, counted when they were read: where poe2db does weigh a tier in
the first file's 24 pools, the site's value equals poe2db's (342 of 342);
on the three shield classes 375 of 389 rows equal the pre-1.0 Shields
weights the 1.0 data replaced; on the three-attribute body armours,
Daggers, both Swords and Traps there is no control, and where the site
has them from is not established (it credits community-gathered data).
98 rows read 500 on every looked-up tier of a modifier that poe2db
weighs 500 in no other pool, possibly the site's flat default: they were
imported and flagged `estimate`, and a chance that counts one says so.
The daggers' 157 rows left the file on 2026-12-24, when poe2db gave the class
its own weights. The
policy is [ADR 0002](../adr/0002-crafting-helper-weight-sources.md).

**The whole comparison** (since 1.0.2). `py -3 -m
tools.crafting_helper.coe2_weights compare` matches every ordinary tier of
every shipped pool, jewels included, with Craft of Exile 2's data, read
from a snapshot of the site's `data.json` and English labels saved once by
hand on 2026-12-24 (data patch 1.0.1.1) into a `coe2-cache-1.0.1.1` folder
outside the repository, and writes the tracked report
[`weight-comparison.md`](weight-comparison.md): ids, class names and
counts, no modifier text. Of the shipped data's ordinary tiers, 5,817 are
weighed alike by both sites, 33 differ (all on Daggers), 41 differ as the
patch notes say, none are weighed by poe2db
alone, 1,330 by Craft of Exile 2 alone (with the 41, exactly the rows above, key and
weight), and 702 by neither; none was left unmatched or ambiguous (13
were settled by their value ranges), and 868 desecrated tiers are
counted, not compared. On the snapshot of 2026-12-18 it was 5,734 alike, none
that differ and 1,485 by Craft of Exile 2 alone. `coe2_weights check` holds the
shipped weights to the report's digests; the rerun is the report's § "How
to rerun". That the site's values are community-gathered rather than
measured in the game is unchanged.

`lines` are templates: every number or range is `#`, so no digit, `<`, `>`
or `[` is left; `values` holds one `[min, max]` per `#` across the lines, in
order (a lone number is `[n, n]`). Ids are kebab case, unique per file and
derived from the content. A modifier is one group per (section, kind,
family list, lines); two templates in one family are two modifiers sharing
`family`, which M4 needs for the one-modifier-per-family rule. An essence or
liquid emotion is matched, per variant, to the modifier tier with the same
kind, family and item level whose value ranges equal its own, when exactly
one tier is such; it is null otherwise. Line text is not compared: on 330
matched (entry, variant) pairs an essence carries a generic line beside a
tier that names one attribute (counted in
`docs/models/crafting-slots-spec.md` § "Safe swaps"). Until 1.0.1 a lone candidate was matched without comparing
values, which paired the Celestial Alloy's hybrid modifier with tier 2 of
the maximum Mana prefix on Staves and Wands.

Facts the tests pin from this run: 28 classes with variant counts 6, 6,
6, 7 and 8 for the multi-page ones; no `Shields` class; Gloves pages all
`spawn` for normal and `not-established` for desecrated; the Gloves `+# to
maximum Life` prefix has 9 tiers on the int page, tier 1 at item level 60,
and Lesser Essence of the Body matches its tier 7; every page of the jewels
and of six of the seven new classes is `not-established` for normal weights,
the Daggers' is `spawn` since 2026-12-24, and each
page's `placeholders` is its rows' own count; jewels have liquid emotions
and no essences; Sceptres have no desecrated rows.

## Trade stat ids

The *Find a base on trade* panel searches the trade site by its own stat
ids, which poe2db does not carry. They come from the trade site's public
stat list, mapped to the class files' modifiers by a developer tool and
shipped as `apps/crafting-helper/data/trade-stats.json`. The app never
asks the site for them.

**Source.** `https://www.pathofexile.com/api/trade2/data/stats`, public, no
login. `py -3 -m tools.crafting_helper.trade_stats fetch` sends one `GET`
with a User-Agent naming the tool and this repository and keeps the raw
answer outside every checkout
(`%LOCALAPPDATA%\ExilePact2\crafting-helper\trade-cache\`, `stats.json` and
`index.json`); it is never committed. The shipped file was mapped from the
fetch of 2026-12-17 (HTTP 200). The answer's `result` is a list of groups
(`pseudo`, `explicit`, `implicit`, `fractured`, `crafted`, `enchant`,
`rune`, `desecrated`, `sanctum`, `skill`), each with `entries` of `{id,
text, type}`. Only `explicit` and, since 1.0.1, `fractured` are read
(below, "Fractured stat ids"). `explicit`: 3752 entries, ids of the form
`explicit.stat_<number>`, texts written as templates like ours but without
a leading `+` (`# to maximum Life` where the class files have `+# to
maximum Life`). `trade-stats.json` keeps the source URL, the fetch date, a
source note (the texts are game text by Grinding Gear Games, quoted under
the owner's 2026-10-24 decision) and, per class and per ordinary-pool
modifier id, either the matched `{text, ids}` or `{searchable: false,
reason}`, a matched one with `fractured` beside `ids` where the site lists
one (below); nothing else of the list. `trade_stats check` refuses a file
whose ids do not start `explicit.stat_`, whose `fractured` list is not one
`fractured.stat_` id per id with the same stat number, whose modifier ids
are not the class file's normal modifiers, or that lacks the source or the
date.

**Fractured stat ids** (since 1.0.1, for the trade panel's search for a
rare base with a fractured modifier). A static reading of the site's list
of 2026-12-17: its `fractured` group holds 1,390 entries, 1,388 distinct
ids, each with the number and the text of an `explicit.` entry. `map`
records, for a matched modifier, `fractured`, a list parallel to `ids`:
for each id, the id of the `fractured` entry with the same stat number and
the same text, read from the list, never made by renaming the prefix. When
one id has no such entry the key is left out, and the panel does not offer
that modifier for a fractured search (`no fractured stat for this modifier
on the trade site`). Of the 924 searchable modifiers, 923 have one; the
one without is the Jewels' `Recover #% of maximum Mana on Kill`. The
search itself asks for a rare, uncorrupted item of the base with the
misc filter `fractured_item` and the pick's fractured ids, as the site's
own filter lists name them (read 2026-12-17). The site's bot check
stopped the research browser before a result was read, so 1.0.1 tagged
the mode as unchecked. The owner then ran a built fractured search on the
trade site on 2026-12-18 and reported that it works ("it does work, just
tested it"): its results honour the search, and 1.0.2 drops the tag.
Still not established: whether a fractured modifier also matches its
`explicit.` id in the ordinary search.

**Matching.** Only `normal` (ordinary-pool) modifiers are mapped; a magic
base is bought for those, so desecrated modifiers are left out.

- A modifier matches by its first line with one leading `+` removed,
  against the `explicit` texts, exactly.
- A modifier with more than one line is a hybrid and is not searchable
  (reason `hybrid`). The site lists each line as a stat of its own, and a
  hybrid's first line is often a plain modifier's text (`#% increased
  Armour` with `+# to maximum Life`), so a search by one line would find
  the plain modifier too. A hybrid is never mapped by a line.
- A line the list does not carry is not searchable (reason `no trade
  stat`). Nothing is rewritten to make it match (a `reduced` read as a
  negative `increased`, say): a guess is a wrong search.
- A text listed under several ids keeps every id, and the search lists
  each in the same group. The list held 32 such texts; the shipped mapping
  uses five of them (`#% increased Critical Hit Chance`, `#% more Spell
  Damage`, `# to Spirit`, `# to all Attributes`, `#% increased Spirit`), in
  22 class entries.
- **Local stats**, a static reading of the site's list and the game's
  local-modifier convention, not measured: the `explicit` group carries
  eight texts ending ` (Local)` (such as `# to Armour (Local)` and `# to
  Accuracy Rating (Local)`) beside their plain twins. An armour class
  (Gloves, Boots, Helmets, Body Armours, Tower Shields, Crest Shields,
  Targes, Bucklers, Foci) takes the
  `(Local)` id where the site lists one, except for Accuracy Rating, which
  is global on armour; a martial weapon (Bows, Crossbows, One Hand Maces,
  Two Hand Maces, One Hand Swords, Two Hand Swords, Daggers, Quarterstaves,
  Spears, Talismans, Traps) takes it too. `map` refuses a class that is in
  none of its three sets. Every
  other class (Rings, Amulets, Belts, Quivers, Jewels, Wands, Sceptres,
  Staves) takes the plain id. The live checks `gloves-local` and
  `gloves-global` test the rule on Gloves.

**Coverage**, as `trade_stats map` printed it for the 2026-12-17 list and the
data of 2026-12-24: 1057
normal modifiers over the 28 classes, 924 searchable (52 of them by a
`(Local)` id), 86 hybrid and 47 with no trade stat. The one more than on the
data of 2026-12-17 is the sceptres' Puppet Master suffix
(`explicit.stat_2840930496`), and no other id moved (900, 791, 42, 77 and 32
on the data and list of October). Belts and
Amulets are fully searchable; Rings lose one hybrid, Jewels one hybrid and 9
modifiers with no trade stat; Helmets (16 hybrids) and Body Armours (15
hybrids, 3 with no trade stat) lose the most.

**Modifiers whose stat ids changed with 1.0.** `map` prints each modifier
that was in the replaced file under other ids. Against the file of
2026-10-30 it printed three, and each is right by the rules above:

- `#% increased Critical Hit Chance` on Helmets and on Amulets: the site now
  lists this text under a second id (`explicit.stat_2375316951`) beside the
  one it had (`explicit.stat_587431675`). Both are searched. Right: 1.0 made
  the martial weapons' critical hit chance an increase with the same words,
  and the list does not say which id is which, so one id alone could miss
  the item. The Gloves' and the martial weapons' new modifiers take both too.
- The jewel modifier that upgrades the radius to Large: from
  `explicit.stat_3891355829|2` to not searchable (hybrid). Right: 1.0 gave it
  a second line, the penalty to small passives, and a hybrid is never mapped
  by one line. The plain text is still on the site's list.

The change to fear is silent: the site can give one stat's old text to
another stat, and the same modifier then matches the wrong one. The list of
2026-12-17 did that to the jewels' chance to inflict Bleeding on hit, seen by
mapping the class files of before 1.0 against it. The 1.0 data no longer has
that modifier, so nothing shipped rests on it. This is why `map` prints every
changed id, and why a refresh is read line by line.

**Not matched, and why.** The 47 with no trade stat have 19 wordings:

- `#% reduced Attribute Requirements`, on all 23 weapon and armour classes
  that roll it. The site lists `#% increased Attribute Requirements` only.
- `#% reduced Duration of Bleeding on You` and `#% reduced Poison Duration
  on you` (Body Armours): the site lists the `increased` forms.
- `#% reduced Movement Speed Penalty from using Skills while moving` (Spears,
  Bows, Crossbows), new in 1.0.
- `Loads # additional bolts` and `Grenade Skills have +# Cooldown Uses`
  (Crossbows).
- `Bow Attacks have +#% Surpassing chance to fire an additional Projectile`
  (Quivers, Bows).
- `#% chance for Spell Skills to fire # additional Projectiles` (Wands,
  Staves) and `Warcries Empower # additional Attacks` (One Hand Maces, Two
  Hand Maces, Talismans).
- `Allies in your Presence have +#% to all Elemental Resistances`
  (Sceptres).
- 9 jewel modifiers: `#% reduced Slowing Potency of Debuffs on You`, the
  minions' elemental and chaos resistances, `You can apply +# Maximum Impales
  on targets`, and five "Notable/Small Passive Skills in Radius also grant
  ..." lines (of the first three, of `+# to Maximum Rage` and of the
  Surpassing chance to Pierce).

Each would need a rewrite of the text, or of its sign, that the site's list
does not confirm, so each stays not searchable, and the panel lists it as
such, until a refreshed list carries its text. A refresh is `fetch` then
`map` (README § "Maintenance triggers").

**The search for a base to finish a craft.** What the query builder rests on
for the search [ADR 0007](../adr/0007-crafting-helper-imaginary-base-search.md)
decides on. "Measured" means the owner opened a link of ours that carries the
part and the record of it says that part was looked at on the page: the magic
search on 2026-10-30, the fractured one on 2026-12-18, and two links of the
new search on 2026-12-23, any ring and any gloves with Energy Shield. The
owner was asked whether on those two the category was set, the weighted sum
had its minimum with every result at or above it, results came cheapest
first, instant buyout listings appeared and every pair of gloves had Energy
Shield, and answered "Both look right". A third and a fourth link that
day asked one question each: how the weighted sum counts a modifier of two
numbers, and how a `count` group's least value reads one. Their rows below say
what they held. A part that was in a link but was not
asked about stays a static reading: a name or shape read in a list or in
another tool's source. The filter list is
`https://www.pathofexile.com/api/trade2/data/filters`, fetched 2026-12-17.
Path of Building PoE2 is read at commit
[`253ac8a`](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/blob/253ac8a/src/Classes/TradeQueryGenerator.lua)
(2026-12-23), a third party's tool, not a statement by GGG.

| Part of the query | What we know | Label, source, date |
|---|---|---|
| `query.type` | One base type's name, as one string. No source we read shows a list of names. | Measured for one base, 2026-10-30 |
| `type_filters.category.option` | A whole class, by the ids below. | `accessory.ring` and `armour.gloves` measured, 2026-12-23; the other 26 static reading: the site's public filter list, 2026-12-17 |
| `type_filters.rarity.option` | `magic` and `rare`, and `nonunique` for anything but a unique. | `magic` measured, 2026-10-30, and `rare`, 2026-12-18; `nonunique` static reading: the filter list, 2026-12-17, and Path of Building PoE2 sends it (in both links of 2026-12-23, not asked about) |
| `status.option` | `online`, and `available`, which the site words "Instant Buyout and In Person". | `online` measured, 2026-10-30; `available`: instant buyout listings appeared on both links, 2026-12-23; whether the page would show them without the option was not checked |
| `type_filters.ilvl.min` | The least item level. | Measured, 2026-10-30 |
| `misc_filters` | `corrupted`, `mirrored`, `fractured_item`, `crafted` and `desecrated`, each `false` to leave such items out. | `corrupted` measured, 2026-10-30; `fractured_item` measured as `true` only, 2026-12-18; the rest, and `fractured_item` as `false`, static reading: the filter list, 2026-12-17 (in both links of 2026-12-23, not asked about one by one) |
| `equipment_filters` | `ar`, `ev` and `es`, each with a `min`: the item's Armour, Evasion and Energy Shield. | `es` measured, 2026-12-23; `ar` and `ev` static reading: the filter list, 2026-12-17 |
| A `count` group | Its `value.min` is how many of its stats an item must have, each with its own least value. | Measured, 2026-10-30 |
| A `weight` group | Each stat's `value.weight`. | Measured, 2026-10-30 |
| `value.min` on the `weight` group | The least weighted sum. | Measured, 2026-12-23; first read in Path of Building PoE2 at `253ac8a`, which sends it |
| A modifier of two numbers in the weighted sum | The sum counts the average of the two. The link: rings, a `weight` group with only `explicit.stat_1754445556` (Adds # to # Lightning damage to Attacks) at weight 1, `value.min` 15. The owner's answer: "weighted sum starts at 15 (1 to 29 lightning damage)". (1 + 29) / 2 is 15; the two added would be 30, the first alone 1, the second alone 29. | Measured for that one stat at weight 1, 2026-12-23; other two-number stats not checked one by one |
| A modifier of two numbers under its own `value.min` in a `count` group | The least value is compared with the average of the two, as in the sum. The link: rings, one `count` group (at least 1) with only `explicit.stat_1754445556` (Adds # to # Lightning damage to Attacks), its `value.min` 15. Asked for the lowest pair listed, the owner answered: "1 to 29". (1 + 29) / 2 is 15. Compared with the two added, or with the second alone, lower pairs would pass, from about 1 to 14 or 1 to 15; compared with the first alone, nothing would pass, as our data has it no higher than 4 on a ring. | Measured for that one stat on rings, 2026-12-23; other two-number stats not checked one by one, and an `and` group not checked |
| Complexity limit | The site is said to refuse a query above a complexity of 200. By that tool's accounting, eight picks come to about 150; what a `count` group costs in that sum is our assumption. | Static reading: a comment in Path of Building PoE2 at `253ac8a`, 2026-12-23; the `count` group's cost not established |
| Order | Not sent by the new search. The two links with no sort opened cheapest first; the one link that asked for the weighted sum opened sorted by price. What the site does with any other sort was not measured, a sort by price included. Our fractured search sends one by price (what our code does, not a measurement). | Measured: the two links, 2026-12-23; the one, 2026-10-30. The rest not established |

Category ids, from `https://www.pathofexile.com/api/trade2/data/filters`,
fetched 2026-12-17 (static reading, but for the two measured above). All 28
classes have one:

| Classes | Ids |
|---|---|
| Weapons | Daggers `weapon.dagger`, One Hand Swords `weapon.onesword`, One Hand Maces `weapon.onemace`, Spears `weapon.spear`, Wands `weapon.wand`, Sceptres `weapon.sceptre`, Two Hand Swords `weapon.twosword`, Two Hand Maces `weapon.twomace`, Quarterstaves `weapon.warstaff`, Talismans `weapon.talisman`, Bows `weapon.bow`, Crossbows `weapon.crossbow`, Staves `weapon.staff`, Traps `weapon.trap` |
| Armour | Helmets `armour.helmet`, Body Armours `armour.chest`, Gloves `armour.gloves`, Boots `armour.boots` |
| Off-hand | Quivers `armour.quiver`, Tower Shields `armour.towershield`, Targes `armour.targe`, Crest Shields `armour.crestshield`, Foci `armour.focus`, Bucklers `armour.buckler` |
| Accessories and jewels | Amulets `accessory.amulet`, Belts `accessory.belt`, Rings `accessory.ring`, Jewels `jewel` |

What our own data adds, each a static reading of data of 2026-12-17:

- Only Gloves, Boots, Helmets, Body Armours and Jewels have more than one
  variant, that is, bases with different modifier pools. The 508 modifiers
  that have tiers on more than one variant of their class, 408 ordinary and
  100 desecrated, have the same tiers on each; only the weight can differ.
- An armour variant's name gives its defences: `str` Armour, `dex` Evasion,
  `int` Energy Shield, and a combination each of its parts. The names were
  compared with the defences on poe2db's cards for the 1,004 `bases` entries
  of Gloves, Boots, Helmets and Body Armours, with no exception found; no
  command was kept for that comparison. A minimum of one defence therefore
  finds every base that has it, the hybrids too, and cannot leave a hybrid
  out.
- 32 of our base names, counted once per class, are not in the site's item
  list (`Golden Hoop` and `Dark Staff`, for example): the `bases` of
  `data/classes/*.json` whose name is no `type` in
  `https://www.pathofexile.com/api/trade2/data/items`, fetched 2026-12-17.
  They are 31 distinct names, as one is a base of two classes. A search by
  such a name may find nothing.

Not established:

- whether the site honours, from our `?q=` link, the category ids other than
  `accessory.ring` and `armour.gloves`, the `ar` and `ev` minimums,
  `nonunique`, and the misc filters above that are not marked measured;
- whether an `and` group's `value.min` also reads a modifier of two numbers as
  their average, as the weighted sum and a `count` group do, and whether every
  other two-number stat is read that way;
- whether the site honours any order a link asks for;
- the complexity limit itself, and how the site counts it, the `count` group
  included;
- whether `type` takes more than one name, and whether a `weight2` group
  exists for this game;
- how the site's pseudo stats for empty prefixes and suffixes count, so the
  search does not ask for open slots.

`docs/RUNTIME_DATA_MODELS.md` gets nothing from this: these are facts about
the trade website and our own data, and nothing about the game client was
learned.

## Not established and negatives

Measured since (M4, the owner's five real item texts of 2026-10-28, against
the data of that day; on the 1.0 data 16 of the 18 modifiers below still
join, at the same tiers, and the other two are lines 1.0 reworded or
removed):

- **The derived tier number equals the game's `Tier:`.** The tier number
  the data files carry (derived by the extractor from poe2db's levels, tier
  1 the best on the variant), on the tier `ch-data` joins each modifier to
  by its affix name or its values, matched the `Tier:` in the header
  on all 18 explicit modifiers the five real items carry (2, 6, 6, 4 and 0
  per item), `ch-data`'s `real_fixture_tiers_equal_game_tiers`. Five items
  of five classes; a class none of them is has not been compared.
- **Revealed desecrated modifiers join to the normal section.** The
  crossbow's `Incinerating` and the gloves' `of Exile`, both marked
  `Desecrated` in their headers, are normal-pool modifiers at tiers 4 and 2
  (`desecrated_mods_join_to_normal_section`), so a reveal may offer
  normal-pool modifiers as well as the desecrated pool's. The engine counts
  both: since 0.3.0 a reveal's chance is an estimate that names the
  not-established facts it rests on (one option from the desecrated pool,
  the others drawn like an Exalted Orb over the side's ordinary modifiers;
  the guide's Known limitations), and it stays unknown where an Exalted
  Orb's chance on that side would.

Not established:

- **Desecrated and jewel weights.** The pages show 1 or nothing; shipped as
  `not-established`, with a null `weight` where the row had none (48
  desecrated jewel tiers). Craft of Exile 2 has none either (every jewel
  modifier 1, its desecrated weights flagged unknown), so these pools stay
  unknown.
- **The normal weights of `Body_Armours_str_dex_int` and six of the seven new
  classes.** Every row shows 1 on 2026-12-24 (the Daggers' did on 2026-12-17
  and have weights now); the pages are labelled
  `not-established`. Whether the site lacks the numbers
  for them or the game rolls them evenly is not established. The class
  files keep poe2db's 1; the app counts Craft of Exile 2's weight for each
  tier instead (§ "Data files", `weight-overrides.json`), and where that
  site has these from is not established.
- **Weight 1 on a page that has spawn weights** (267 tiers, by page in
  § "The 1.0 refresh", with two more on Sceptres). Shipped as the number 1 and read as no weight, so a
  pool that holds one is unknown unless every such tier in it has another
  source's weight; Craft of Exile 2's covers all 267. That the 1 is a
  placeholder is a reading: nearly every modifier 1.0 added or moved got it
  at once.
- **Whether the weights from before 1.0 still hold.** poe2db shows them
  unchanged beside 1.0's values, and showed the old ones on 2026-12-24 for the
  ring and amulet modifiers the game's patch 1.0.1 changed.
- **How often Cast Speed rolls on rings since the game's patch 1.0.1**, and
  **which site's weight is right on 33 dagger tiers**
  ([`patch-1-0-1.md`](patch-1-0-1.md#not-established)).
- **The text after "Item Class:"** for six of the seven new classes; poe2db's
  plural names are used. The seventh, `Two Hand Swords`, is measured (the
  owner's copied sword, 2026-12-22).
- **Base drop level.** Not on these pages; it would take one request per
  base. Only the required level ships.
- **Unmatched essences.** Many essence entries match no modifier tier on
  some or every variant: the corrupted essences (Essence of the Abyss's
  "Mark of the Abyssal Lord", Essence of Horror), the alloys, and the
  Essence of the Infinite family, whose generic "Strength, Dexterity or
  Intelligence" line found no modifier of the same kind, family and item
  level. Each is
  `null` rather than a guess; 37 liquid-emotion matches on jewels are null
  likewise.

Negatives and rejected alternatives:

- **Scraping the class pages** (`/us/Gloves` and the like): they carry text
  only, no weights or levels, and no links to the variant pages, so the
  variants are fixed in the tool's class table and checked against each
  page's `baseitem.opts`.
- **One data file per page**: 56 files, while M4 looks modifiers up per
  class. Per-class files with per-variant tiers instead.
- **Refusing a page on `DropChance` 1**: it is the site's placeholder, so the
  page is labelled, not refused.
- **A warning, not a refusal, for an unknown row group**: rejected, because a
  new group may be a new crafting mechanic; the developer adds it to the kept
  or the ignored list. 1.0's `bloodmark` was one: ignored at first, kept
  since 1.0.5.
- **An upper bound for a pool with a placeholder** ("at most X%"): rejected,
  because it is a number made from an unknown.
- **Dropped groups.** Corruption outcomes (`corrupted`,
  `corruption_upgrade`) are outside the owner's scope; rune and soul-core
  augments (`bonded`, and `socketable`, since 2026-12-24 `Rune`, `SoulCore`,
  `UniqueRune`, `Idol`, `AbyssalEye` and `CongealedMist`) are socketing, not modifier crafting;
  the league pools (`breach_*`, `marksman`, `decay`, `soul`, `destruction`,
  `berserking`, `chronomancy`, `rotmother`) have no established crafting
  source. Their counts stay under each page's `ignored` so a refresh shows
  drift. Uniques are not read. (The crafting codex of 2026-10-30 names a
  source for four of them; see the review below.)
- **poe2wiki and craftofexile**: not fetched by any tool. poe2wiki sits
  behind an anti-bot wall and craftofexile serves no data in its HTML. Craft
  of Exile 2 was used by hand on 2026-12-17, for what its simulator does
  ([`crafting-mechanics.md`](crafting-mechanics.md), the facts labelled
  simulator) and to compare families; its data is not copied.

## Crafting Codex review (issue #40)

This review is of 2026-10-30, before 1.0, and is kept as it was written. 1.0
has settled some of what it left open ([`patch-1-0.md`](patch-1-0.md)): a
Fracturing Orb cannot be used on an item that has a fractured modifier, so
Trick I works once per item; the Crystallisation omens name alloys beside
Perfect and corrupted essences; spell skill levels on caster weapons are
prefixes; and a desecration always removes the Mark of the Abyssal Lord.

Source: the community *PoE2 Crafting Codex*,
`https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html`, read
2026-10-30. One page in seventeen anchored sections; it says it covers patch
0.5.5 and calls itself a quick reference, not ground truth, so what it adds
is labelled **community guide** in
[`crafting-mechanics.md`](crafting-mechanics.md) (§ "Sources" there lists
what was taken). Only short facts in our own words were kept, each with the
URL, its section's anchor and the date; the page itself is not stored.

Each section got one or more verdicts: **already covered** (the helper's
docs or engine already say it), **adds a fact** (a labelled fact in
`crafting-mechanics.md`), **adds a rule** (a route-engine rule), **adds a
blueprint** (a shipped route) or **out of scope** (the helper's scope
leaves it out). The titles below are ours, not the page's. Where the codex
disagrees with the data, the data was kept and the disagreement written
beside the fact.

| # | Section (our title) | Anchor | Verdict | Where it landed |
|---|---|---|---|---|
| I | Item anatomy | `#anatomy` | adds a fact | `crafting-mechanics.md` Item basics, "Modifier groups": one modifier per group, and an essence of a group already on the item fails unspent (the route engine already refuses it). Its "skill levels are prefixes" rule of thumb disagrees with the data, noted there. Rarity, sides and implicits already covered; enchantments out of scope. |
| II | Item-level breakpoints | `#breakpoints` | adds a fact | Crafting principles, "Item-level breakpoints": five breakpoints agree with the data, movement speed's second tier (70 against the data's 65) does not; `ch-data/tests/codex_breakpoints.rs` pins all six. Campaign levelling pace out of scope. |
| III | Greater and Perfect floors | `#tiers` | adds a fact | Greater Orb of Transmutation and of Augmentation: 44 since 0.5, 55 before, which explains the recorded 44-against-55 disagreement. The other floors already covered. |
| IV | Currency list | `#currencies` | already covered | Every orb in the helper's scope has an entry; Vaal Orb is out of scope. |
| V | Essences | `#essences` | adds a fact | Essence of the Abyss (the next desecration replaces the mark; the higher-tier claim gains a second guide and stays not established) and Perfect Essence (Battle's 0.5 values agree, its side disagrees). Hysteria on Foci and Perfect Sorcery's classes agree with the data. Essence farming and the Remnant of Corruption out of scope. |
| VI | Omens | `#omens` | adds a fact; adds a rule | Omen of Sanctification's effect, Catalysing Exaltation's size, and the lord omens stacked on a Necromancy omen (the route engine's `lord-omen` rule). The waystone omens out of scope (the Waystone Roller's). |
| VII | Modifier tags | `#tags` | adds a blueprint | The catalyst-biased exalt for rings and amulets (`jewellery-catalyst-exalt`, with sections X and XIII). Since 1.0.7 the class files of Amulets, Rings and Jewels carry the catalyst tags of their ordinary modifiers, so a target is mapped to its catalyst. Catalysing Exaltation's quality after a miss disagrees with poe2db, noted at the omen; Craft of Exile 2's simulator spends it hit or miss. |
| VIII | Abyss and desecration | `#abyss` | adds a rule; adds a fact | The lord omens (`lord-omen`); Instant Leech desecrations gone since 0.5, which the data agrees with (Desecration intro). Bones already covered; Vertebrae out of scope. |
| IX | Fracturing | `#fracture` | already covered; adds a fact | Isolation and fracture-first already covered; a Divine Orb leaves a fractured modifier unchanged (Fracturing Orb, Gaps "Divine Orb"). Drop sources out of scope. |
| X | Quality and catalysts | `#quality` | adds a fact | Catalysts intro: the Genesis Tree as the only 0.5 source and the 20%, 50% and 65% caps; Uul-Netol's Catalyst's kind disagrees, noted at its entry. Whetstone, scrap and etcher already covered; Artificer's Orb out of scope. |
| XI | Sockets, runes and soul cores | `#sockets` | out of scope | Augments and sockets stay out of the helper's scope. |
| XII | Vaal and corruption | `#vaal` | out of scope | Documented only: the 0.5 split of the Vaal infuser into four is added to the corruption bullet under Out of scope. |
| XIII | Tricks | `#tricks` | adds a rule; adds a blueprint | Trick II gives `lord-omen`, Trick IV the catalyst route; Tricks I, V, VI and VII already covered; Trick III not adopted (below). |
| XIV | Crafting order | `#workflow` | already covered | The routes' state-ordered steps and "Gamble last"; its quality, divine, socket and corruption steps out of scope. |
| XV | Runes of Aldur league | `#aldur` | adds a fact; out of scope | Alloys already covered; Runic Ward enchants count as the crafted modifier (Alloys intro, not established); three fluxes against poe2db's five (Fluxes intro); a source for the dropped league pools (Out of scope). Runeforging, Remnants, Kalguuran gems, Ritual and the Atlas masters out of scope. No currency, omen or essence in the helper's scope is missing from the data. |
| XVI | Tools | `#tools` | already covered | poe2db is the data source; craftofexile is linked from the craft window and listed under Gaps. |
| XVII | Caveats | `#caveats` | adds a fact | Omen of Recombination removed in 0.5 (entry and Gaps); an omen cannot break the three-and-three cap (Perfect Essence), which the engine's essence-swap rule already holds. |

Not adopted, with why:

- **Trick III**, a Perfect essence with a Crystallisation omen: no Perfect
  essence's own modifier is a class modifier a route can target, and
  whether Crystallisation works on Essence of Hysteria is under Gaps.
- **Trick I with several fractures**: not established that an item can hold
  two fractured modifiers.
- **Trick VI's Essence of the Abyss clean-up**: the routes' annulment does
  the same without spending the crafted slot, and the tier claim behind it
  is not established.
- **Buying a base at the breakpoint or a level or two above**: the trade
  link sets no item-level maximum (owner question 5's default).
- **Choosing a catalyst per target**: not adopted then, as the data had no
  modifier tags. Done in 1.0.7, from poe2db's own tags on Amulets, Rings and
  Jewels.

Follow-up candidates (no issue opened; owner question 2's default):

- Read the dropped league pools (`chronomancy`, `decay`, `breach_caster`,
  `breach_minion`) now that the codex names their source (meta-crafting
  runes and the Genesis Tree's branches).
- Map a target modifier to its catalyst, once a source for modifier tags
  is read. Done in 1.0.7: the class files carry the tags (`tags`), and the
  engine picks the catalyst (the spec's "Catalysing Exaltation in state
  order").
- Settle Crystallisation on Essence of Hysteria, and Trick III with it.
  Done on 2026-12-23: Craft of Exile 2's simulator keeps the removal to the
  omen's side (200 of 200 each way; `crystallisation-special-essences` in
  the spec), and since 1.0.7 the safe swap uses the omens.
- Settle the disagreements the review recorded (movement speed's second
  tier, Battle's and lightning spell levels' side, Uul-Netol's kind, the
  flux count, the Gnawed bone limit) by a live check or a GGG source.
  Catalysing Exaltation after a miss was one of them: answered on 2026-12-23
  in Craft of Exile 2's simulator, not measured in game, where a miss spends
  the quality too (`catalysing-favour` in the spec).
- Whether an item can hold two fractured modifiers, and whether the Runic
  Ward enchantment takes the crafted slot.

## Item tooltip on screen

M6's screen watch reads the hovered item's tooltip from the game's window.
What it looks like was measured on the owner's screenshots of 2026-10-29,
static, before any live session; the game facts are folded into
[`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Item tooltip
(on screen)".

**Method.** The owner took fourteen PNGs of the game's window, each with
the hovered item's `Ctrl+Alt+C` copy beside it, in a folder outside every
repository (never committed): a rare amulet plain and with Alt held, rare
gloves with a rune in the stash plain and with Alt, a magic ring, a normal
belt, a rare quarterstaff, a rare jewel, rare gloves with an unrevealed
desecrated modifier plain and with Alt, the stash and inventory with
nothing hovered, an Exalted Orb, and the amulet and the gloves again at
1920 x 1080. A fifteenth, shot 13, came after Live 1's first run (below). Shots 01-11
and 13 are 2560 x 1440 fullscreen, HUD scale middle, UI text size medium; 12a and 12b are the game windowed at 1920 x 1080,
captured with the Windows title bar. They were decoded with `qt-capture`'s
decoder and read with Windows' OCR (en-US), the backend the app uses.
`crates/ch-watch/tests/shots.txt` lists each shot's kind, its client inside
the image and its hand-measured tooltip boxes; the tests in
`crates/ch-watch/tests/shots.rs` read the folder `CH_TOOLTIP_SHOTS` names
(`#[ignore]`d, so the default run needs no image):

```text
CH_TOOLTIP_SHOTS="$USERPROFILE/crafting-helper-shots" cargo test -p ch-watch --test shots -- --include-ignored
```

A box was measured against shot 10 (the same stash, nothing hovered) where
the scene matches: the body is where a pixel is about a fifth of the same
pixel without the tooltip. Elsewhere it was read off the pixel rows and
columns where the darkening stops. The header's top is its first frame row.

**Positive control first.** `whole_image_ocr_reads_the_copied_mod_lines`:
OCR of each whole equipment shot, no locator, against its copy's explicit
modifier lines: 4 of 4, 4 of 4, 3 of 3, 3 of 3, 2 of 2, 0 of 0 (the normal
belt), 6 of 6, 4 of 4, 4 of 5, 4 of 5 (the unrevealed modifier's line is
glyphs), 4 of 4 and 3 of 3, and 3 of 3 for shot 13. OCR reads this tooltip; the questions below
rest on it.

The questions:

1. **Where it draws.** Beside the hovered item, kept inside the window: in
   ten of the fifteen tooltips it lies flush against the client's left
   edge, in five within ten pixels of its top, whole each time (shot 13's
   is neither: its body starts 98 pixels in, its header at row 148). At
   2560 x 1440 the boxes were 663 to 877 pixels wide (0.26 to 0.34 of the
   client) and 194 to 631 high; at 1920 x 1080 the amulet's box is the same
   fraction of the client as at 1440 (0.108 to 0.336 of its height, both),
   so the tooltip scales with the client. Hovering the quarterstaff (07)
   drew the equipped weapon's tooltip beside it, higher and to the right,
   with its own name lines; no other shot shows one, and their key hints
   offer `Shift Compare`. When the game draws a comparison is not
   established. `shot_tooltip_boxes_match_the_measured_ones` holds the
   locator's boxes to the measured ones within a hundredth of the client.
2. **Pixel features.** The header is drawn opaque: a frame line along its
   top (a bright row, two darker ones, two more bright ones, each one
   colour along the line; gold for a rare, blue-grey for a magic item, grey
   for a normal one, pale brown for currency), a dark band with the name
   lines, and a second frame line along its bottom, about 42 pixels below
   the top for one name line and about 69 for two at 1440 (three quarters
   of that at 1080). Corner ornaments reach a quarter of that past the line.
   The body below darkens the scene behind it to about a fifth (median 0.19
   over 8,645 pixels of shot 01 against shot 10) and has no border, so over
   the stash's dark grid its bottom shows only faintly: the locator's box
   may run on below the tooltip (01: to row 838 against a measured 484), and
   the reader keeps only the lines that cross the box's middle. The
   no-tooltip shot finds none and the currency shot reads as another item
   (`shots_without_a_tooltip_find_none`); the stash's title plate, the same
   gold, is too short and its band too thin to pass.
3. **What OCR reads of a crop.** The plain form: the name lines, the item
   class in the singular (`Amulet`, `Gloves`, `Quarterstaff`, the equipped
   weapon's `Two Hand Mace`), the properties, the requirements (without
   `(unmet)`; OCR splits the line where its colour changes, `Requires: Level
   54,` then `225` then `Dex, 90 Int`, which the reader joins), the rune's
   line, the implicit, and each explicit modifier's line with its value and
   without a range; no item level and no `Item Class:` or `Rarity:` line.
   Confusions seen: `UARTERSTAFF`, `PHYSIcAL`, `OSMAXIMUM` for `of
   maximum`, `PUCE` for `Place`, `CLICKib`, `REQUIRE*`, and at 1080 `P R t C
   E CHEC K`; small capitals come back upper case. The fixed interface
   strings are the key hints the game draws in a small panel near the item,
   over the tooltip's box or below it: `Alt Inspect`, `Shift Compare`, `Ctrl
   Quick Move`, `Shift Alt Price Check`, and `Use` on currency. The matcher
   counts them (`INTERFACE_STRINGS` after `KEY_CAPS`, spaces ignored) and
   the class line. Whether the plain tooltip sums two modifiers' identical
   stat lines into one is not established: no shot's item has two.
4. **Name colours** (the most common bright pixel of the name lines, RGB):
   rare 254, 224, 85; magic 122, 151, 254; normal 200, 200, 200; currency
   170, 158, 130. Unique: not in the shots, so not established.
5. **Which form.** Plain. Held Alt adds the ranges, writes `Amulet: Item
   Level 12` for the class line and puts `Implicit`, `Prefix` and `Suffix`
   at the box's left edge and a tier (`T12`) at its right, but OCR lost the
   value of 2 of its 11 revealed modifier lines (`TO LIGHTNING RESISTANCE`)
   and of the amulet's implicit, against none in the plain shots; the reader
   drops the edge labels. The guide does not ask for Alt.
6. **Times** (release build, this machine, `examples/shot_timings.rs`):
   locating on a whole 2560 x 1440 client takes 12 to 36 ms (median of 5),
   on 1920 x 1080 14 to 16 ms; OCR of one crop 34 to 215 ms, the most for
   the jewel's box, which runs on 1009 rows over the dark stash. OCR of a
   whole 2560 x 1440 shot took 694 to 847 ms. The copy of the window is not
   part of these times: Live 1 measured it together with the locating and
   the OCR, a minute at a time (§ "Live 1" below).
7. **Unrevealed and fractured modifiers.** An unrevealed desecrated
   modifier shows, plain and with Alt, as a row of green glyphs that OCR
   reads nothing of, then the line `Take this item to the Well of Souls to
   reveal the Desecrated Modifier`; the copy writes `{ Prefix Modifier
   "Veiled" }` then `Desecrated Prefix`. The matcher calls an item with one,
   or a tooltip with that line, unreadable. A fractured modifier is in no
   shot: not established, and unreadable likewise.

**The reads** (`shots_read_the_copied_mods_or_say_unreadable`): 7 of the 9
plain-form equipment shots read as their copy (both amulets, both rune
gloves, the ring, the belt, the jewel), and the rest are unreadable, never a
different item: the quarterstaff's `of the Parasite` suffix (a suffix the
copy gives no tier) has no modifier in the quarterstaff data, so its line
is not accounted for; and the gloves with the unrevealed modifier. Of the
Alt shots, the amulet reads as its copy and the rune gloves are unreadable
(a lost value).

Two findings changed the matcher:

- **An item can carry a tier its item level does not allow in the data.**
  The rune gloves (item level 43) have `Gleaming`, tier 5 of `Adds # to #
  Physical Damage to Attacks`, whose data item level is 46; reading tiers
  from item-level-filtered data, the plain line `Adds 5 to 9` fit tier 6
  alone and the read came back as a different item. The matcher now counts
  every tier of the variant, and a modifier whose id and values are the
  item's keeps the item's tier (the modifier is unchanged); new values that
  fit two tiers stay unreadable.
- **A reducing modifier's range runs high to low** in the copy: the belt's
  `12(15-10)% reduced Charm Charges used`, best to worst (the owner,
  2026-10-29). `ch-item` reads it (the belt's copy parses and joins), the
  matcher drops it like any range, and a tier holds a value between its
  bounds in either order.

**Shot 13: the rare belt Live 1 could not read** (measured on the owner's
screenshot `13-belt-plain` and its copy, 2026-10-29). In Live 1's first run, hovering
a rare `Utility Belt` (item level 77: a charm slot line, a requirement, a
flask implicit, two prefixes and a suffix) logged the tooltip as
unreadable, a line not accounted for. The owner's screenshot of the same
hover, with the app's overlay drawn at the top centre, reproduced it on
this machine: the locator found one box (its header's top at row 148, the
body from column 98 to 791 and down to row 488 by hand; the locator's box
runs on to row 831 over the dark stash, as for shot 01), the overlay was
not in it, and OCR returned the two name lines and seven lines below. Each
line was measured by taking it out of the read in turn: only without the
requirement line did the read classify as unchanged. The class line
(`Belt`), the charm slot line (a property, by its name), the implicit and
the three modifier lines were all accounted for. OCR had read the
requirement line's first word as two broken pieces, six letters for eight,
while its colon, `Level` and the value came back intact; the key match on
the line's first words could not place it. Why OCR broke that word here and
not on the other shots is not established (the line lies over the stash
grid's slot numbers in this shot). The matcher now also accounts for a
requirement line by what follows its last colon, `Level` and its value,
then only attributes with their values, whatever came before it; without
the colon, or with any other word after it, the line stays unaccounted for.
That leaves one named case open: a requirement line that carries `(unmet)`,
the form the item's copy writes for an attribute the character does not
meet (`89 (unmet) Dex`, `docs/RUNTIME_DATA_MODELS.md` § "Item text
(Ctrl+Alt+C and Ctrl+C)"). If OCR breaks that line's first word and reads
an `(unmet)` after its colon, neither the key match nor the fallback places
it, and the item reads as unreadable, never as another item. No shot's
tooltip read the word (question 3: the requirement lines read without it),
so whether the game ever draws it there is not established.
`the_belt_shot_reads_unchanged` (in `tests/shots.rs`) failed on the code
before the fix and passes after it.
`a_belt_with_charm_slots_and_a_flask_implicit_reads_unchanged` (in
`tests/matcher.rs`, no screenshot) builds a belt of the same shape, its own
name and values, and was green before the fix: the belt's line content, as
the game writes it, was never the cause. It is kept as a pin, with the
measured form of the requirement line (the first word broken, the rest
intact) and its negatives added. With shot 13, 8 of the 10 plain-form
equipment shots read as their copy.

**Shots 08 and 13 after the 1.0 data** (measured on the same shots,
2026-12-23). The 1.0 data refresh moved tiers, so two of these pre-1.0
copies hold rolls outside the range their tier has now: the belt's
`Virile` life prefix (100 to 119 then, 120 to 139 now, so its value lies in
tier 4) and the jewel's energy shield prefix (10 to 20 then, 12 to 18 now).
The copy's affix name still gave the held tier, while the matcher let an
unchanged modifier keep its tier only when the value fitted it, so the belt
read as changed and the jewel as unreadable. A modifier with the held item's
id and values now keeps the held tier whatever the range says, and 8 of the
10 read as their copy again. The quarterstaff is still unreadable, now
because its critical hit suffix, a flat bonus in the copy, is not in the
data in that form. Whether the 1.0 game shows an item from before it with
its old rolls and tiers is not established: these copies were all taken
before 1.0.

Not observed in the shots: a black copy, a tooltip cut by the window's
edge, a tooltip over a bright scene (every body ended over the dark stash
or a dark panel), and a unique item. The locator and the reader are also
tested on synthetic tooltips drawn the same way
(`locator_finds_a_synthetic_tooltip`).

### Live 1

Measured 2026-10-29, 14:28-14:53Z (times UTC), with the M6 workorder's
Live procedure 1 on its second run (capture
`.claude/workorders/crafting-helper-m6-ocr-overlay-live-1.md`; the session's
store kept outside the repository). The first run, capture
`crafting-helper-m6-ocr-overlay-live-1-attempt-1.md`, was ruled
instrument-blind and counts for nothing here but the belt of shot 13. The
build was the release exe of commit `0ca9d7f8` (the `round-3` fix, "the
pages wait for the app state at start"; SHA-256 `E00E2B8D…8EE8`), run as
its own process beside the game with a store folder of its own. An earlier
start of the same run, on the build before that fix, left the main window
blank (its pages asked for the app's state before it existed) and was
stopped; the rerun from the build is what follows. The app sent the game
nothing; the owner hovered, held Alt and used the orb by hand.

The game's client read as 2560 x 1440 (`watch: game window 2560x1440`,
each time it came in front), the physical resolution the owner gave for
the shots, so the app's copy sees physical pixels. The owner grabbed a rare
belt with `Ctrl+Alt+C` then `Ctrl+Alt+X` while in the game, picked four
targets and accepted the route `fill-desecrate-exalt`; its first step was a
plain Exalted Orb for the cold resistance suffix.

The checks, each against the capture's `## Checks`:

- **build**: pass. The exe was the one built at that commit, and its
  `start:` line named the session's store.
- **ocr-ready**: pass. `watch: on (OCR en-US)` when the game first came in
  front with the craft guiding.
- **control**: pass. `qt-capture`'s OCR self-test passed on this machine
  before the session, and, in the game, hovering the crafted belt with
  nothing used read `watch: tooltip unchanged`: the copy, the locator and
  the OCR saw this tooltip in this session, the positive control for every
  read below.
- **overlay-shown**: pass. `overlay: placed top-center` and `overlay:
  shown`; the owner saw the step over the game at the top middle.
- **overlay-hides**: pass. Leaving the game logged `overlay: hidden (game
  not in front)`, coming back `overlay: shown`; the log shows the same
  pair at each switch of window in the session.
- **other-item**: pass. Hovering an item of another kind read `watch:
  tooltip another item`, and no outcome was applied.
- **screen-outcome**: pass. After the Exalted Orb, the hovered belt read
  `watch: tooltip changed` and, about 1 s later, `craft: miss at fill (from
  the screen)`: a real miss, read from the screen with no grab, and the
  overlay showed the miss branch's next step. The last `unchanged` read
  before it was 6 s earlier; when within those 6 s the orb went on is not
  timestamped. A grab after it logged `craft: grab matches the screen` and
  applied nothing a second time.
- **watch-off**: pass, on the driver's ruling. Turning the watch off logged
  `watch: idle (screen watch off)`; the next minute line counted 2 copies
  and the one after 0. The driver ruled the first window began 5 s before
  the switch, so its 2 copies fell before it; the minute line gives no time
  per copy, so that placement is the driver's inference.
- **end-hides**: pass in substance, on the driver's ruling. Ending the
  craft logged `craft: ended` and `watch: idle (not guiding)`, but not
  `overlay: hidden (not guiding)`: the overlay was already hidden because
  the game was not in front, and the app logs a change only. No `overlay:
  shown` followed, and the owner confirmed the panel stayed hidden back in
  the game.
- **hotkey-in-game**: the `Ctrl+Alt+X` grab reached the app with the game
  in front (`grab from the shortcut: 20 lines`, and 22 lines later); the
  paste fallback was not needed.
- **busy-minute**: the `watch: minute:` lines from the start of guiding to
  the watch going off. With the game in front and no tooltip in view, a
  minute held 61 to 98 copies at 3.2 to 5.0 s busy, about 50 ms for a copy
  and its locating. With tooltips hovered, the busiest minutes were 82
  copies, 19 OCR reads and 7.9 s, and 73 copies, 13 OCR reads and 8.1 s:
  up to about 8 s of copy and OCR in a minute. A minute with the game out
  of front, or the watch off, counted 0 copies and 2 or 3 ms busy.
- **alt-held**: not observed. The tooltip states read in the seconds Alt
  may have been held were `unreadable`, `unchanged` and `none`, but neither
  the owner's reply nor the log gives a time for Alt, so no state is tied
  to it.
- **read-latency**: not observed as defined (from the owner's reply to the
  outcome line): the outcome was logged before the reply arrived, and the
  reply carries no time. What the log does give is the 1 s from `tooltip
  changed` to the outcome, above.

Not observed in this session: a black copy (`watch: black`), a `watch:
tooltip covered by the overlay` line, an unexpected change, and an
`error: watch:` line. Hovering between items also toggled `another item`
and `none` a second or two at a time, without any outcome. The owner's
remarks on the app from this session went to the post-Live fix batch and
are recorded with the app, not here.
