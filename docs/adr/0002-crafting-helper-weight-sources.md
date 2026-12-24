# 0002: Crafting Helper odds count a weight only where a source gives one, row by row

## Status

Accepted, 2026-12-17. Ships with the Crafting Helper release after 1.0.0
(the `crafting-helper-1-0` feature). Amended 2026-12-24: a patch note may
back replacing a real poe2db weight (the last section).

## Context

The helper's chances are one weighted draw: a target's spawn weight over the
pool's. Its weights come from poe2db's item-class pages
(`tools/crafting_helper/poe2db.py`). Patch 1.0 broke two things about them
(`docs/crafting-helper/crafting-helper-research.md`, "The weight trap"):

1. **Placeholders.** poe2db prints a weight of 1 where it has none. Since 1.0
   it does so for every new, reworded or moved modifier: 2,187 tiers of the
   ordinary pools in the shipped data, 702 of them jewels'. Counted as 1, as
   the helper did before, a placeholder makes the pool's total too small, so
   every other modifier's chance reads too high.
2. **Age.** On 2026-12-17, 5,943 of the 5,947 ordinary equipment tiers that
   kept their text, name and item level showed the weight they had before
   1.0. That fits poe2db not having refreshed them, and it fits weights the
   game did not change; which it is is not established.

Part 1 of the feature made a pool with a placeholder unknown, said in every
known chance that its weights are from before 1.0, and built
`data/weight-overrides.json` empty: one row per tier, another source's weight
for a tier poe2db has none for. The owner then asked for the missing weights
to be looked up (2026-12-17, "Look up all ~200", and "look them up" for the
jewels). GGG's sites publish no weights. Craft of Exile 2's simulator
(beta.craftofexile.com, data patch 1.0.0.5.2, read 2026-12-17) gives a value
for 1,485 of the placeholder tiers; for the jewels it gives 1 on every
modifier, as poe2db does, and for desecrated modifiers it flags its own
weights unknown. Its About page credits community-gathered data for its Path
of Exile 2 weights.

What backs the looked-up values, counted when they were read:

- In the 24 pools of the first research file, the site's value for every
  tier poe2db does weigh equals poe2db's (342 of 342).
- On the three shield classes, 375 of 389 looked-up rows equal the
  pre-1.0 Shields weights that part 1's data replaced, matched by modifier
  id and level; the other 14 match no old row by id.
- On the three-attribute body armours, Daggers, both Swords and Traps there
  is no control at all: the values are on the scale of the nearest class,
  and where the site has them from is not established.
- Daggers' critical hit chance reads 250, 500, 500 on its three best tiers
  where One Hand Swords' reads 125, 250, 500: possibly a slip on the site.
- 98 rows, in 59 (class, variant, modifier) entries, read 500 on every
  looked-up tier where poe2db weighs the same modifier 500 in no other pool:
  possibly the site's flat default rather than a gathered value.

## Options

1. **Keep every pool with a placeholder unknown.** Honest, but it leaves
   most weapon classes, the new classes and several jewellery sides without
   any chance, while a source the owner chose has a value for each tier.
2. **Replace the data's weights with the site's wholesale.** One source
   throughout, but it would overwrite poe2db's real weights with values that
   have no better standing, lose the record of which number came from where,
   and import the jewels' and desecrated pools' 1 as if it were a weight.
3. **A second data file per source, or a field per pool saying how its
   weights were checked.** More structure, but the data folder is a closed
   set of files with one reader, and a per-pool verdict would restate the
   evidence above as if it were a measurement of each pool.
4. **Row by row, only where poe2db has none, labelled.** One file, one
   installer; another source's weight enters for one tier at a time, never
   over a real poe2db weight, and every chance says which weights it
   counted.
5. **Drop the flat-500 rows.** Fewer doubtful values, but the owner's rule is
   to import them and label them.

## Decision

Option 4, with the flat-500 rows imported and flagged (not option 5):

- **A placeholder makes its pool unknown.** A pool is known only when every
  tier that can roll in it has a weight. After the import that leaves every
  jewel pool unknown, and desecrated pools stay unknown by their own rule.
- **Another source's weight enters only through `weight-overrides.json`,
  one row per tier, never over a real poe2db weight.** A row keeps both
  values (`weight` the site's, `poe2db` the placeholder 1), its source, URL
  and read date, and `estimate` where it is flagged. The file is written by
  `py -3 -m tools.crafting_helper.weight_overrides import` from the research
  files, never by hand; the import stops on any row that does not fit the
  data, and `check` holds the shipped file to the same rules.
  `ClassData::apply_overrides`, the installer every pool reads through,
  refuses a row aimed at a tier with a real poe2db weight as it refuses
  every other misfit, so the rule holds whoever writes the file.
- **Every chance says which weights it counted**, as data beside its basis
  text (`ch_data::WeightSources`) and in its words: poe2db's `pre-1.0
  weights from poe2db fetched <date>` when it counts any; `<n> of <rows> tier
  weights from Craft of Exile 2 read <date>` for the looked-up ones, never
  called game data; `<k> of them an estimate` when a counted tier is
  flagged; and `poe2db has no weight for this pool` when every counted
  weight is an override. A product of two chances and a reveal's estimate
  keep the weights of what they were made from. A chance that counts no
  weight (a count of modifiers, a certainty) carries none.

## Consequences

- Every non-jewel pool is fully weighted: 42 pools by side gain chances, 54
  had them. The jewels' 16 pools and every desecrated pool stay unknown,
  with the reason; only a roll sample, or a source GGG or one of these sites
  names later, would change that.
- A number the player sees may rest on the site's community-gathered value
  rather than poe2db's, and says so; whether either holds in the game is not
  established, and the guide says that too.
- A poe2db refresh that gives one of these tiers a real weight makes its row
  a misfit: `tests/weights.rs` and `weight_overrides check` fail, and the
  research has to be looked up again rather than the file adjusted.
- Readers of a chance's sources read the data, not the text: the Blocker line
  once repeated a source because the text holds a per-pool count.
- The Dagger critical hit chance values are imported as given, with the note
  in the file's `source_note` and the guide.

## 2026-12-18: the comparison tool, for 1.0.2

The owner asked for Craft of Exile 2's weights to feed the shipped data
mechanically, and decided how the site is read: "fetch it one time now to
build the data, dont fetch it from the tool itself". So the site's published
data files of one patch (`data.json` and its English labels) are saved once,
by hand, outside the checkout (four requests, at least 3 s apart; its
robots.txt answers with the app's HTML page, so there are no rules), and
`py -3 -m tools.crafting_helper.coe2_weights` works from that snapshot alone.
It has no fetch command, imports no network module, and refuses a snapshot
folder inside a git checkout, as poe2db's cache is refused.

- **`compare`** matches every ordinary tier of every pool, jewels included,
  to the site by class (an armour variant to its attribute class, a jewel to
  its base), side, affix name and required level among the modifiers the
  site weighs for the class, and lets the value ranges settle a key that
  names more than one. It writes
  `docs/crafting-helper/weight-comparison.md` (ids, class names and numbers
  only) and a research file in `weight_overrides import`'s format, outside
  the checkout. It writes neither the class data nor
  `weight-overrides.json`; its `pending` flags say whether either should
  change.
- **Take the weight from whoever has it.** A tier only one site weighs
  takes that site's weight: poe2db's stays in the class data, Craft of
  Exile 2's enters through `weight-overrides.json` as before, one row per
  tier, never over a real poe2db weight. A tier neither weighs stays
  unknown.
- **Both real and different is a discrepancy, and poe2db's weight stays.**
  It is listed in the report, never imported; the same holds for a tier the
  site has no modifier for, or several alike (a difference of shape, not of
  weight).
- **An unchanged set keeps the shipped file.** The override file is
  re-imported only when the site-only set (key and weight) differs from its
  rows, so a re-read that changes no value does not move their read date.
- **`check`** recomputes, from the shipped data alone, a digest of the
  override rows and one of poe2db's real weights, holds them and the counts
  under them to the report's block, and holds both `pending` flags false:
  "the shipped weights are the ones the report describes" is a command.

This run, against data patch 1.0.0.5.2 read 2026-12-18 and the shipped
poe2db data (fetched 2026-12-17; poe2db re-read on 2026-12-18 into a fresh
cache and extracted, with no value changed): 5,734 tiers equal on both
sites, 0 weighed by both with different values, 0 by poe2db alone, 1,485 by
Craft of Exile 2 alone (each equal, key and weight, to a shipped override
row), 702 jewel tiers weighed by neither, 0 unmatched and 0 ambiguous (13
tiers whose key named two of the site's modifiers were settled by their
value ranges), and 868 desecrated tiers not compared. Neither `pending` flag
is set, so no shipped data file changed.

## 2026-12-24: a patch note may back a row over a real weight, for 1.0.7

The notes of the game's patch 1.0.1 (read as copied by patchbot; GGG's own
post did not load) say how much more or less often some ring and amulet
modifiers roll. poe2db took over the patch's new values and went on showing
the old weights, while Craft of Exile 2's data patch 1.0.1.1 shows weights
that moved by exactly the announced share. The rule above, "never over a real
poe2db weight", would have kept 41 numbers that the notes say are out of
date.

**Decision.** A row may replace a real poe2db weight when a patch note backs
it, and only then. The row names the patch in a `patch` field, and it is
accepted only when all of this holds:

- the patch is in the reviewed table (`PATCHES` in
  `tools/crafting_helper/weight_overrides.py`: patch, source, URL, read date,
  and per change the class, the modifiers and the percent of the old weight);
- exactly one change of that patch lists the row's class and modifier;
- the class file still holds a real weight for the tier, the one the row
  gives as `poe2db`;
- `weight` is exactly that `percent` of it (`weight * 100 == poe2db *
  percent`), and the percent is not 100;
- the row is not an `estimate`.

`weight-overrides.json` carries the table as `patches`, so the app checks the
same proof when it loads the data, without a list of its own.
`weight_overrides import` and `check`, `poe2db check` and
`ClassData::apply_overrides` all refuse a row that fails it. Every other rule
of this record stands: a row without a `patch` over a real weight is refused
as before.

**What it covers.** 41 tiers: increased Fire, Cold, Lightning and Chaos Damage
on rings (24, 150 percent, 500 to 750) and Life Regeneration on rings (7) and
amulets (10), 80 percent, 1000 to 800. The notes also raise Cast Speed on
rings and amulets by 25%. The amulets' is an ordinary row, since poe2db has
only its placeholder there (800 to 1000). The rings' is not taken: Craft of
Exile 2 shows 1000 before and after the patch, and 1250 would be our own sum,
which no source gives. It stays 1000, and the guide says that the sources
disagree.

**The comparison has a category for it.** `coe2_weights compare` counts such
a tier as `patched`, apart from `differ`, with a digest of its own. A tier
that differs without a note's backing is still a discrepancy, and poe2db's
weight still stays: on 2026-12-24 that is 33 dagger tiers, whose class
poe2db began to weigh that day. Which number is right there is not
established.

**The rows end by themselves.** When poe2db takes over the new weight, the
`poe2db` value of the row no longer fits and every check fails
(`a_patch_row_misfits_once_poe2db_moves`). The change is then taken out of the
table and `compare` and `import` run again.

**The words follow the source.** A chance that counts poe2db's weights says
`pre-1.0 weights` only for a class older than 1.0. For the seven classes 1.0
added (`CLASSES_SINCE_1_0` in `ch-data`) it says `weights from poe2db fetched
<date>`; today that is Daggers alone, the only one of them poe2db weighs. "Its
placeholder" is said only of a row that replaces one.

**A doubt this settled.** The "possible slip" in Daggers' critical hit chance
(250, 500, 500 on the three best tiers) is not one: poe2db's own dagger
weights, new on 2026-12-24, read the same.

**Rejected:**

- *Keep poe2db's number and say it is out of date.* The helper would show
  chances the notes contradict.
- *A flag on the row that forces it in*, or *a list of allowed tiers*. Either
  lets a wrong number through as easily as a right one; the percent is
  something a check can work out again.
- *Edit the class files.* They are poe2db's page as fetched, `check` holds
  them to that, and the next refresh would undo the edit without a word.
