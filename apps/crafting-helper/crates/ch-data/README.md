# ch-data

The crafting helper's modifier data, as a Rust library (`ch_data`). It embeds
`apps/crafting-helper/data/index.json` and the 28 class files at build time
(`include_str!`), with `weight-overrides.json` and `trade-stats.json`, parses
each once, lazily, the first time it is asked for, and answers questions
about a parsed item (`ch_item::Item`). It reads no file at run time and has no UI; the blueprint engine (`ch-engine`) is its
consumer. Every type a view may render derives `serde::Serialize`.

## What it answers

- **The class and variant.** `class_data(&ItemClass)` finds the class file
  whose `class` equals `ItemClass::as_str()` (`ItemClass::Other` is out of
  scope). `variant_of(&item)` takes the variant from the data base whose
  `name` equals the item's base type exactly (`Amethyst Ring` → `all`,
  `Sirenscale Gloves` → `int`, `Sapphire` → `sapphire`). No base type, or a
  base the data does not list, is reported as unknown (`VariantUnknown`),
  and every lookup that needs a variant then answers unknown, never a guess.
- **What an item can roll.** `ClassData::valid_mods(variant, item_level)`
  lists every modifier with a tier on the variant at or below the item
  level, with those tiers and the best of them; `normal`-section modifiers
  and `desecrated`-section ones (by desecration only) apart.
  `ClassData::mod_tiers(id, variant)` gives one modifier's tiers.
- **Essences and liquid emotions.** `ClassData::essences_for(mod, variant,
  floor)` and `liquids_for` return the entries whose `matches[variant]` is
  that modifier at tier `floor` or better (1 is the best tier).
- **Modifiers only an essence or an alloy adds** (1.0.2; the alloys' since
  1.0.7). On load, `essence_only` derives one class modifier, in the
  `essence` section with one tier, for each essence or alloy entry that
  matches nothing in the class's pools, and points the entry at it: 93 of
  essences in 20 classes and 122 of alloys in the 27 other than Jewels
  (`the_shipped_data_has_93_essence_only_and_122_alloy_only_mods`). They have
  no weight and are in no pool. `ClassData::only_source(id)` is the entry that
  adds one, its `alloy` set for an alloy. The module's comment holds the rule
  and the entries left out.
- **Bloodforged modifiers** (1.0.5): what a forged Bloodmark leaves.
  `ClassData::bloodforged` is the class's list (empty on Jewels and Quivers,
  which no Bloodvial works on), `bloodforged_on(variant)` a variant's part of it,
  `find_bloodforged(id)` one by its id, and `bloodforged_of(&modifier)` the
  one an item's modifier is. Each is a suffix named `of Blood` of modifier
  level 65, a static reading of poe2db's class pages. It has no tier and no
  weight (poe2db prints only its placeholder, and nothing says they are
  equally likely), so it is not among `mods`, in no pool and in no trade
  search. `tags` are poe2db's faction tags as read; on an amulet they do not
  settle which vial gives the modifier.
- **The join.** `join(&item)` matches each prefix and suffix of a parsed
  item to a data modifier and tier (below).
- **Odds.** `add_odds(&item, target, floor, &AddOptions)` is the chance one
  random add rolls the target at the floor or better; `removal_odds(&join,
  wanted, side, Removal)` the chance a removal takes a modifier that is not
  wanted. Each is `Odds::Known` (a percent and its basis, such as `9000 of
  63700 weight, pre-1.0 weights from poe2db fetched 2026-12-24`) or
  `Odds::Unknown` with the reason. One step only: no simulation, no expected
  cost.

- **Catalyst tags** (1.0.7). `Mod::tags` says which of the thirteen kinds a
  catalyst favours (`life`, `caster`, ...) poe2db gives a modifier. Only the
  ordinary modifiers of Amulets, Rings and Jewels carry it, the classes a
  catalyst is used on; everywhere else it is empty, which means not read, not
  that a modifier has none.

## The join

For each explicit modifier (`ModKind::Prefix` or `Suffix`; implicit, rune,
enchant and corruption ones are left out):

1. Candidates are the class's modifiers of the same side whose `lines` equal
   the modifier's line templates in order, exact strings (both keep a
   leading `+`), in either section: a revealed desecrated modifier on a real
   item joins a `normal`-section one.
2. Only candidates with tiers on the item's variant stay.
3. The tier is the one whose name equals the header's affix name; when no
   name or several match, the one whose every range holds the modifier's
   values. `Matched::decided_by` says which rule did.
4. A modifier with no candidate in step 1 that is fractured, as every forged
   mark is, joins the Bloodforged modifier with its side, its lines and, where
   the header shows one, its affix name: `JoinResult::Bloodforged`, with the id,
   the family list and the modifier level. `JoinedMod::bloodforged` returns
   it; `JoinedMod::matched` stays `None`, as there is no tier. Its values are
   not compared: no two Bloodforged modifiers of a class share their lines.

The result carries the data modifier id, its section and family, the derived
tier, the tier's modifier level (what whittling compares), the game's
`Tier:` and the fractured, desecrated and unrevealed flags; or `Unmatched`
with the reason. An unrevealed modifier is never joined. Nor is a Bloodmark
not yet forged: when the item's variant is known, its reason is
`Unmatched::BenchMark` (`bench-mark` when serialised), not `NoCandidate`. On
an item whose variant is unknown every modifier's reason is
`VariantUnknown`, so ask `Modifier::bloodmark` or `Item::has_bench_mark`,
not the join, whether there is a mark. A forged one joins its Bloodforged
modifier (step 4). That is measured on one item, whose line is a granted
skill; how the game copies the others is not measured, so one whose copy
differs from poe2db's text (a line broken elsewhere, or the belts' `Legacy of
Mage's Legacy`, where poe2db shows a keyword in a value's place) would read
`NoCandidate`, not another modifier.

Measured on the five distinct real items in `ch-item`'s `fixtures/real/`
that were copied before patch 1.0: 16 of the 18 explicit modifiers join to one data
modifier by affix name, and every derived tier equals the game's `Tier:`. The
other two are lines 1.0 reworded or removed (a crossbow's `+#% to Critical
Hit Chance`, a jewel's critical spell damage); they joined the data of
2026-10-28 and join nothing now. How 1.0 shows them on an item made before it
is not established. Of those that join, the two revealed desecrated ones
(the crossbow's `Incinerating`, the gloves' `of Exile`) join
`normal`-section modifiers. Of the two amulet copies of 2026-12-22 the
Bloodmark joins nothing (`BenchMark`) and the forged one joins its
Bloodforged modifier, `Grants Skill: Unleash`.

## Slots, pools and odds

- **Affix limits** (`AFFIX_LIMITS`, one table): Normal 0 and 0, Magic 1
  prefix and 1 suffix, Rare 3 and 3, Rare jewels 2 and 2. Not established
  in the docs; the owner's default (2026-10-29). `item_affix_limits` then
  counts every `Prefix Modifier allowed` / `Suffix Modifier allowed` line
  on the item, implicit or explicit, with its sign: a Contempt liquid
  emotion (`+# Suffix Modifier allowed` as a prefix, or the reverse) adds
  one on the other side; a base implicit raises or lowers a side (Dusk
  Amulet and Dusk Ring `+1` prefix and `-1` suffix, Gloam the reverse,
  Distorted Amulet `-1` suffix, Twisted Amulet `-1` prefix, so a rare Dusk
  Ring has 4 and 2). A side never goes below 0. `ch-item` reads a leading
  `-` as the value's sign and keeps a leading `+` in the template; both
  are counted. How the game writes a base's limit implicit in a copy is
  not measured: `tests/limits.rs` builds its items from the data's lines.
- **The add pool**: `normal`-section modifiers on the variant, of the sides
  with a free slot (narrowed by a side omen), minus any sharing a family
  with a modifier already on the item; each with its tiers at or below the
  item level. With a Minimum Modifier Level (Greater and Perfect
  currencies, Ancient bones) only tiers at or above it, except that a
  modifier whose every reachable tier is below it keeps its highest
  reachable tier.
- **Add odds**: the target's weight (only its tiers at the floor or better)
  over the pool's. Unknown when any tier that can roll has no real weight
  (after the overrides below, that is every jewel pool), when the variant's
  page weights are not `spawn` (every jewel page,
  `Body_Armours_str_dex_int`, the classes new in patch 1.0 but Daggers)
  unless an override gives every tier in the pool a weight, or when a modifier
  already on the item did not join (its family is then unknown) or is a
  Bloodforged one (what it excludes is not established).
- **No real weight**: poe2db prints a weight of 1 where it has none, and
  since patch 1.0 it does so for every new or moved modifier. Reading a
  class file turns that 1 into no weight (`Tier::weight` is `None`), so
  nothing can count it. One such tier makes the pool unknown
  (`Pool::unweighed`), and the reason says how many there are and names one:
  counted as 1, as it was until 1.0, it made every other modifier's chance
  read too high. It is the pool that counts, not the page: in the class
  file a ring's prefixes are all weighted, its suffixes hold cast speed's
  placeholders, which the overrides below fill.
- **The age of a weight**: what was counted on 2026-12-17 is that 5,943 of
  the 5,947 ordinary equipment tiers that kept their text, name and item
  level show the weight they had before 1.0
  (`docs/crafting-helper/crafting-helper-research.md`, "The weight trap").
  That fits poe2db not having refreshed them, and it fits weights the game
  did not change; which it is is not established. So a known chance that
  counts poe2db's weights calls them `pre-1.0 weights from poe2db fetched
  <date>` (`Pool::share`), never this patch's. The classes that came with 1.0
  (`CLASSES_SINCE_1_0`) have no weight from before it, so theirs read
  `weights from poe2db fetched <date>`. Daggers are the one of them poe2db
  weighs (since its fetch of 2026-12-24); which patch its weights belong to
  is not established.
- **Certain from the shape**: the pool's shape can settle an add whatever the
  weights (`Pool::certainty`, since 0.1.4). When the exclusions leave the
  target alone and each of its tiers counts at the floor, the add is certain
  (`Odds::certain(true, ...)`); when the target is not in the pool, it is
  certain not to hit. So an add its exclusions make certain reads 100% on a
  jewel or in a mixed pool too.
- **A favour** (1.0.7): `Pool::favouring(times, favoured)` is the pool with
  every modifier `favoured` names weighing `times` as much, which is how
  `ch-engine` counts Omen of Catalysing Exaltation. It adds and removes none,
  so an add certain from the pool's shape stays certain, and one a missing
  weight leaves unknown stays unknown.
- **Overrides**: `data/weight-overrides.json` holds Craft of Exile 2's
  weight for 1,371 tiers. For 1,330 of them poe2db shows only its
  placeholder: every such tier outside the jewels (whose pools no source
  weighs) in the shipped data, so no pool but a jewel's is left partly
  weighted. For the other 41, on Rings and Amulets, poe2db shows a weight the
  game's patch 1.0.1 changed (below). The file is
  written by `py -3 -m tools.crafting_helper.weight_overrides import` from
  the looked-up research files and checked by its `check` (ADR 0002,
  `docs/adr/0002-crafting-helper-weight-sources.md`). A row is `class`,
  `variant`, `mod` (the modifier id), `tier`, `weight` (the site's value),
  `source`, `url`, `read` (ISO date), `poe2db` (the value poe2db prints
  for that tier: its placeholder 1, or the older weight on a row with
  `patch`) and, on 85 rows, `estimate`:
  every looked-up tier of that modifier in that pool reads 500 and poe2db
  weighs the modifier 500 in no other pool, so the value may be the site's
  flat default. `weight_overrides()` reads the file, and a class file's
  rows are applied when the file is first parsed
  (`ClassData::apply_overrides`), so every pool counts them. A row that
  names no tier, gives no weight, names no source, repeats a tier, aims at
  a tier poe2db has a real weight for (but for a patched row, next), or
  disagrees with the class file about poe2db's value is refused there, the
  installer every pool reads
  through, and `tests/weights.rs` loads every class, so a refresh that
  outdates a row fails there.
- **Weights a patch changed**: a row with `patch` replaces a real weight of
  poe2db's, and only where the file's `patches` table proves it. The table
  names each patch, its notes and, per class and modifier, the new frequency
  in percent of the old one. The row's weight must be exactly `poe2db` times
  that percent, and `poe2db` must still be what the class file shows, so the
  day poe2db shows the new weight itself the row is refused
  (`a_patch_row_misfits_once_poe2db_moves`). The table holds patch 1.0.1: fire,
  cold, lightning and chaos damage on Rings at 150%, Life Regeneration on
  Rings and Amulets at 80%. A pool with such a row names both sources and
  never says that poe2db has no weight for it (`CountedSource::patched`).
- **Which weights a chance counted**: a known chance carries them as data
  beside its basis (`Odds::weights`, `WeightSources`): poe2db's fetch date
  when it counts poe2db's weights, each override source with its read
  date, whether a counted tier is flagged `estimate`, and, from those,
  whether poe2db has no weight in the pool at all. The basis says the
  same in words: `<hits> of <total> weight, pre-1.0 weights from poe2db
  fetched <date>, <n> of <rows> tier weights from Craft of Exile 2 read
  <date>`, then `, <k> of them an estimate` and, when every counted weight
  is an override, `, poe2db has no weight for this pool`. A product
  (`Odds::times`) and a reveal's estimate keep the weights of what they
  were made from. A reader that needs the sources (the Blocker line) reads
  the data, never the text, which holds a count per pool.
- Anchor: a Rare `Amethyst Ring`, item level 76, prefix side, `+# to maximum
  Life` at floor T8 is 8000 of 75500 (10.6%), at T1 1000 of 75500 (1.3%), and
  with a Minimum Modifier Level of 50 at T1 1000 of 23200 (4.3%). Until the
  data of 2026-12-24, when the game's patch 1.0.1 made the damage prefixes
  half as likely again, the totals were 69500 and 22200.
- **Removal odds**: `Random` (chaos, annul, perfect essence, liquid): the
  removable modifiers on the side that are not wanted over all removable
  ones, a fractured one never removable. `Whittle`: the lowest modifier
  level goes, certain when it is unique, unknown on a tie or an unjoined
  modifier. `Desecrated` (Omen of Light with annul): the desecrated
  modifier goes, certain when there is one. `Odds::times` multiplies an
  essence's certain add by its removal factor.
- Desecration and reveal odds are not computed here: no weights are
  established for them (`weights.desecrated` is `not-established`).
  Since 0.3.0 `ch-engine` works a reveal's estimate from a formula and
  hands it back as `Odds::estimate(fraction, basis)`: known, the percent
  the fraction's, `hits` of `total` the fraction in millionths (so it never
  overflows and stays within 0.0001 percentage points of the percent),
  and a basis that says what the estimate rests on, not a weight.

## Trade: start weights and the search query

The `trade` module serves the app's *Find a base on trade* panel. It is pure
and offline: it builds the trade site's search JSON as a
`serde_json::Value`, and the address, the league and the link are
`ch-app`'s. The stat ids come from `apps/crafting-helper/data/trade-stats.json`
(embedded as `TRADE_STATS_JSON`, parsed by `trade_stats()`), which
`tools/crafting_helper/trade_stats.py` writes from the site's public stat
list: per class, per modifier id, the site's text and every id carrying it,
or `searchable: false` with the reason (`hybrid`, `no trade stat`). Since
1.0.1 a mapped modifier also carries `fractured`, its ids in the site's
`fractured` group, one per explicit id, as the tool read them from the list
(never made by renaming a prefix); the key is absent when the list has no
fractured entry for one of the ids (on the 2026-12-17 list, one modifier of
924: Jewels' `Recover #% of maximum Mana on Kill`).

- **Start weight** (`start_weight(data, variant, item_level, mod, floor)`):
  how rare a modifier is to roll on a base, as a 1-in-N add. The add pool
  of the modifier's own side on the variant (`add_pool`, unchanged) and
  `Pool::odds(mod, floor)`; known with `hits` of `total`, the weight is
  `total / hits`. A floor of `None` ("any tier") is the worst reachable
  tier, so a stricter floor gives a higher weight; no item level reaches
  every tier. A floor that is not a reachable tier, or a modifier outside
  the ordinary pool, is refused. Anchor: Rings (`all`) at item level 82,
  `+# to Accuracy Rating` at T1 (400) weighs 75500 / 400 = 188.75, 2.5
  times `+# to maximum Life` at T1 (1000).
- **The default weight**: where the odds are unknown, the weight is 1.0
  (`DEFAULT_WEIGHT`). As one tier without a real weight leaves the whole side
  unknown, every modifier of that side on the base has the same default, and
  the trade link then orders that side by roll value alone. The result says
  `source: default` and carries the reason; it is never silent.
- **The offer** (`trade_offer(class, base, item_level)`): every
  ordinary-pool modifier with a reachable tier, prefixes and suffixes apart,
  each with its lines, reachable tiers, any-tier weight and whether it can
  be searched for (`Searchability`: the site's text and ids, or why not; a
  modifier of more than one line is a hybrid whatever the mapping says).
- **The query** (`trade_query(&TradeSearch)`): a magic item of the base
  (`query.type`), online, not corrupted, with `ilvl.min` only when an item
  level is given, and two stat groups over every stat id of every pick: a
  `count` group asking for 2 when the picks hold a prefix and a suffix and
  *Both slots* is on, else 1 (with `count_line` saying why; a magic item
  holds one prefix and one suffix), whose filters carry `value.min` only
  for a pick whose floor is a chosen tier; and a `weight` group whose
  weight per stat is the trade weight, asking for the sort
  `{"statgroup.1":"desc"}` (in Live 3, 2026-10-30, the site opened the
  search sorted by price instead: the guide's Known limitations). The
  trade weight is the rarity weight over the top value: the maximum roll,
  as the site values it, of the best tier the pick can have at the item
  level (tier 1 with none; the mean of the two maximums on an
  `Adds # to #` line), to four significant digits, so a pick adds at most
  its rarity weight. The site's weighted sum averages the two numbers, and
  so does a count group's `value.min` (both measured on one stat, Lightning
  damage to Attacks on rings: the owner, 2026-12-23;
  [§ "Trade stat ids"](../../../../docs/crafting-helper/crafting-helper-research.md#trade-stat-ids)).
  The reference value (the floor tier's minimum roll, averaged the same way)
  is only the count group's `value.min`.
  A value pair is read lower end first
  (`low_high`): poe2db prints some ranges ("reduced", "faster") high end
  first.
  The query's `ilvl.min` is the item level the caller passes; `ch-app`
  passes the typed one, or, with the field blank, the suggestion below.
  Refused, with the reason, for an unknown class or base, no pick, more
  than `MAX_TRADE_PICKS` (8), a modifier picked twice or outside the
  ordinary pool, an unreachable floor, or a modifier the site has no stat
  for. Each entry of the report carries the weight, its source, the
  reference value, the top value and the stat ids.
- **The fractured search** (`TradeSearch::fractured`, since 1.0.1): a
  **rare** item of the base, online, not corrupted, with the misc filter
  `fractured_item` true and one stat group over the one pick's fractured
  ids (`and` for one id; a `count` of 1 for a text the site lists under
  several), `value.min` only for a chosen floor, no weight group, sorted by
  price (`{"price":"asc"}`). `count_line` reads `The search asks for a rare
  item with <modifier> fractured.` More than one pick is refused with `a
  fractured search takes one modifier: remove <n>` (the caller keeps the
  picks), and a pick without fractured ids with `NO_FRACTURED_STAT`;
  `Searchability::fractured` holds the ids, empty when there are none. The
  names (the `fractured.` group, `fractured_item`, `rare`) come from the
  site's lists of 2026-12-17, and the owner checked on the site on
  2026-12-18, for one base, that its results honour the search. Whether a
  fractured modifier also matches its `explicit.` id is not established.
  The magic search's query is unchanged, byte for byte
  (`magic_search_is_unchanged_baseline`).
- **The suggested item level** (`suggested_item_level(class, base,
  picks)`, since 0.1.4): the item level the picked floors need, the
  highest `ilvl` of any pick's floor tier on the base's variant (a better
  tier needs more, so the floor tier's own level is the least that
  reaches it). `None` with no floor picked, and for an unknown class or
  base; a pick outside the class or a floor that is not a tier of the
  variant adds nothing. Anchors from the shipped data: boots movement
  speed at least T1 gives 82 and at least T2 gives 65; a ring with fire
  resistance at least T1 and life at any tier gives 82. The trade view
  carries it, and the search uses it while the item-level field is blank.

### Several bases, any base, and a base to finish a craft

`base_query(&BaseSearch)` builds every search; `trade_query` is its magic and
fractured modes for one base, and those two queries are what they were, byte
for byte (`one_base_queries_are_unchanged_baseline`). A `BaseSearch` names one
base type, or none for **any base of the class**, and a `SearchMode`: `Magic`,
`Fractured` or `CraftStart`.

- **Several bases** are one search each: `type` is one string, and nothing we
  read shows a query naming two. A `TradeScope` (some bases, or any) says what
  they offer together. `trade_offer_over` is the union of their modifiers,
  each with the names of the bases that lack it (`lacked_by`); `trade_fits`
  says for a set of picks which bases take them all at their floors, and which
  picks the others lack. For any base the same answers name **kinds**, the
  bases sharing one modifier pool: `Armour and Evasion`, or a jewel's name.
- **Any base** (`any_base`): no `type`, but the class's category
  (`trade_category`, all 28 classes; `accessory.ring` and `armour.gloves`
  measured on the site by the owner, 2026-12-23, the rest a static reading of
  the site's filter list, 2026-12-17). Four cases:
  - every kind takes the picks, or the class has one kind: the category alone;
  - only some kinds of an armour do: `equipment_filters` also asks for at
    least 1 of each defence (`ar`, `ev`, `es`) every fitting kind has, read
    from the variant's name (static reading; the `es` minimum itself is
    measured, 2026-12-23, `ar` and `ev` are not). A minimum cannot rule out a
    hybrid, so `TradeQuery::skip` names the kinds that still show and cannot
    take the picks;
  - only some jewels do: `AnyBase::Each` names them, one search per base, as
    no filter tells jewels apart;
  - none does: refused, naming the pick no kind reaches, or saying that they
    cannot go together.
- **Over several kinds** a pick's weight is the lowest 1-in-N among those that
  take every pick (`start_weight_over` gives a list row the same over the
  kinds that take that one). A default is not a 1-in-N and stands only where
  no kind has a real one. A modifier has the same tiers, levels and rolls on
  every variant that rolls it, which is what lets one floor and one value
  stand for all (`shared_modifiers_have_the_same_tiers_on_every_variant`).
  `suggested_item_level_over` takes the highest level over the variants, and
  counts modifiers no search carries (desecrated, an essence's) too.
- **A base to finish a craft** (`CraftStart`): `status` `available` (buyout and
  in person), the rarity the caller passes (`nonunique`, `rare` or `magic`:
  which of them has a route is the engine's to say), and not corrupted,
  mirrored, fractured, crafted or desecrated, so the craft's one-offs are
  still free. No `sort`, as two links without one opened cheapest first.
  That order is measured (the owner, 2026-12-23), and so are `magic`, `rare`
  and `corrupted` in the older searches. For `available`, instant buyout
  listings appeared on both links that day; whether the page would show them
  without the option was not checked. `nonunique` and the other four
  exclusions are static readings of the site's filter list.
  `StartStrength` sets how much the base must already carry:

  | Strength | Count | Minimum sum |
  |---|---|---|
  | `AtLeastOne` | 1 | none |
  | `AsGoodAsHardest` (default) | 1 | the hardest pick's |
  | `TwoOrMore` | 2 | the hardest pick's |

  The **minimum sum** is the weight group's `value.min` (measured on two
  links: the owner, 2026-12-23): the highest, over the picks, of the
  trade weight times the floor's value, rounded down to three significant
  digits, so that the hardest pick at its floor passes alone. An
  `Adds # to #` floor counts as the average of its two numbers, as the site's
  sum does (measured on one stat, 2026-12-23: the research note's
  [§ "Trade stat ids"](../../../../docs/crafting-helper/crafting-helper-research.md#trade-stat-ids)).
  It is left out, and `minimum_note` says why, when the picks mix real and
  default weights
  (two scales), or when one has no number in its line (what the site adds for
  it is not established). With default weights alone it is worked from them.

  Picks the site reads as **one stat** are asked for once, at the lower floor
  and the higher weight: a ring's increased Rarity is a prefix and a suffix
  under one stat id, and asked for twice, one modifier would count as two.
  `TwoOrMore` is refused with fewer than two stats picked, and for magic items
  alone with every pick on one side.

The site's query keys come from its public filter list (2026-10-29). Live 3
(2026-10-30) confirmed that the `?q=` link loads with the Count group
(min 2) and the Weighted Sum group holding the chosen stats and their
weights, as the owner read them on the page; the `statgroup` sort did not
take (the page opened sorted by price). The later checks, of the fractured
search (2026-12-18) and of two links of the search for a base to finish a
craft (2026-12-23), are named where each search is described above; anything
else about how the site applies the query is not established. The table of
every part and its label is in the research note
([§ "Trade stat ids"](../../../../docs/crafting-helper/crafting-helper-research.md#trade-stat-ids)).

## Tests

```
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-data
cargo clippy --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-data --all-targets -- -D warnings
```

`tests/data.rs` checks the embedded files against the index, the variant
from the base type, the join and its tiers on the real fixtures (read in
place from `crates/ch-item/fixtures/real/`) and on the constructed ones of the
seven 1.0 classes, the valid modifiers, the ring
anchor above, unknown odds on a jewel, the essence lookup by floor and
(0.3.0) an estimate's ratio and basis
(`an_estimate_is_known_with_a_small_ratio_and_its_basis`). The
data itself is refreshed by `tools/crafting_helper/poe2db.py`; a refresh
that moves a weight or tier moves the expected numbers with it, as
`tests/common/mod.rs` works each from the class file's own JSON, never
through this crate's pools.

`tests/bloodforged.rs` (1.0.5) holds the Bloodforged lists: the 26 classes
that have one, found by id and by an item's lines, no weight in any file and
none in a pool, that no two of a class share their lines, and which of them
share a line with an ordinary or a desecrated suffix (on shields, bucklers
and targes, since the game's patch 1.0.1) and how the join tells the two
apart. The owner's forged amulet joins in
`tests/data.rs` (`the_forged_bloodmark_joins_its_bloodforged_modifier`).

`tests/weights.rs` holds the honest weights: a fully weighted pool's chance is
what it was before 1.0 (`fully_weighted_pool_odds_unchanged_baseline`), the
old rule that counted a placeholder as 1 and why it read too high
(`mixed_pool_counts_the_placeholder_as_one_baseline`), the mixed pool's
reason, the basis' age, and the overrides, shipped and refused.

`tests/tags.rs` (1.0.7) holds the catalyst tags and a favoured pool: the three
classes carry them (`the_catalyst_tags_load`), no other class does
(`no_other_class_has_a_tag_baseline`), the tag's weight counts five times
(`a_favoured_pool_weighs_the_tag_five_times`) and no certainty moves
(`a_favour_changes_no_certainty`).

`tests/trade.rs` checks the trade module on the same data: the ring pool
anchor pinned before it existed, the start weights and their default, the
offer, and the query's keys, count rule, local stat ids, value floors and
refusals, and the suggested item level: none without a floor
(`trade_suggested_item_level_is_none_without_floors_baseline`) and the
highest floor tier's level otherwise
(`trade_suggested_item_level_is_the_highest_floor_tier_level`, the
anchors above). A refresh of `trade-stats.json` that moves an id changes
the Gloves anchors there. The magic search's query for four of those cases
is pinned byte for byte (`magic_search_is_unchanged_baseline`), and the
fractured search has its own: the fractured id, never the explicit one
(`fractured_search_uses_the_fractured_stat_id`), and a rare, fractured
item, one pick, refusing a modifier with no fractured id
(`fractured_search_is_rare_and_fractured_only`). Two one-base queries
more are pinned (`one_base_queries_are_unchanged_baseline`); the rest covers
the categories, the offer and the four cases for any base, and the craft
search's strengths, minimum sum, excluded states and refusals. No test
contacts the trade site: the expected queries are literals.

`tests/isolation.rs` (0.1.4) holds the add certainty: a pool of the
target alone is certain on jewel tiers with placeholder weights
(`a_pool_of_one_is_certain_without_weights`), a pool without the target
is certain not to hit
(`a_pool_without_the_target_is_certain_not_to_hit`), both still so in a mixed
pool (`isolation_stays_certain_in_a_mixed_pool`), and a pool the
weights decide keeps its percent
(`a_weighed_pool_keeps_its_percent_baseline`). `tests/hybrid.rs` (0.1.4)
reads `ch-item`'s constructed crossbow with a hybrid increased Physical
Damage and Accuracy prefix beside the plain increased Physical Damage
one (different families, so they share an item): the hybrid joins as one
modifier (`a_hybrid_prefix_joins_as_one_modifier_beside_its_plain_family`)
and takes one prefix slot, leaving none free
(`a_hybrid_prefix_takes_one_prefix_slot`).

`tests/codex_breakpoints.rs` (0.2.0, issue #40) holds the item-level
breakpoints the community PoE2 Crafting Codex gives against the data:
the four that agree sit at the codex's level on every variant of their
class (`codex_breakpoints_agree_with_the_data`), movement speed's second
tier keeps the data's 65 on every boots variant where the codex says 70
(`movement_speed_second_tier_keeps_the_data_level`), a wand's top lightning
spell level tier sits at 1.0's 75, not the codex's 81
(`wand_lightning_levels_top_tier_keeps_the_1_0_level`), and
`suggested_item_level` gives each breakpoint's level as the trade floor
for a single pick at that tier, on one base of every variant
(`the_trade_floor_follows_the_codex_breakpoints`). A data refresh that
moves one of these tiers fails here; record the new level, and any new
disagreement with the codex, in the "Item-level breakpoints" entry of
[`crafting-mechanics.md`](../../../../docs/crafting-helper/crafting-mechanics.md).
