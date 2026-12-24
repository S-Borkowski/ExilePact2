# Crafting mechanics: what each crafting item does

The crafting helper's knowledge base: every currency, omen, essence tier,
desecration bone, alloy, flux, catalyst family and liquid emotion family that
changes the modifiers of an item the helper covers, described in our own words.
The modifier data itself (every modifier, its tiers, item levels and weights)
is not here; it is the extractor's output under `apps/crafting-helper/data/`.
This doc says what the items that add, remove and reroll those modifiers do.

Every entry ends with a `Source:` line naming the poe2db page the claim was
read from and the date it was fetched. A claim the pages did not settle is
marked so in the entry and listed under [Gaps](#gaps). Nothing here is copied
from a page: no page, table or item text is stored in this repository
(AGENTS.md § "Legal").

The facts added from the crafting guides read on 2026-10-30 (issue #35) are
tagged where they stand, `(label: <label>; <source>, <date>)`, with one of
three labels: **community guide** (only a guide says it), **documented**
(Grinding Gear Games or poe2db says it) or **not established** (nothing
settles it, or it is inferred). A tag is an addition to an entry; its
`Source:` line stays. In `docs/models/crafting-slots-spec.md` a
community-guide fact is labelled not established, per that spec's own table.
The facts taken from the community *PoE2 Crafting Codex* for issue #40 are
tagged the same way, each naming the codex section it came from by its
anchor; where the codex disagrees with what is recorded here, the
disagreement is noted beside the fact and the recorded value stays.

This doc describes Path of Exile 2 1.0.1. What 1.0 changed was read on
2026-12-17 and is tagged where it stands, with that date and one more label:
**simulator (Craft of Exile 2), not measured in game** (what Craft of Exile
2's simulator did when tried repeatedly). Since 2026-12-21, by the owner's
rule, a simulator result counts as confirmed game behaviour: it wins over a
community guide, and GGG's own text still wins over it. The label stays,
because this project did not observe it in the game. An entry without such a
tag was read before 1.0, and the 1.0 patch notes name no change to it. Since
1.0 a new fact is taken only from GGG's own sites, poe2db and Craft of Exile
2 (GGG's 1.0.1 notes in a copy, below). The full list of 1.0's changes, each
with its source, is in [`patch-1-0.md`](patch-1-0.md).

What the game's patch 1.0.1 (2026-12-23) changed was read on 2026-12-24 and
is tagged with that date. GGG's own post did not load, so its notes were read
as copied by patchbot; "documented" with that date means that copy. The full
list is in [`patch-1-0-1.md`](patch-1-0-1.md).

`## Crafting patterns seen` paraphrases the crafting routes in the owner's
Discord paste. They seed the M4 blueprints; they are players' routes, not
claims about the game, and each step that names a mechanic links back to the
entry above that describes it.

`tests/test_crafting_helper_mechanics_doc.py` pins this doc's shape: its
sections, the terms a blueprint can name, a source on every entry, the
fourteen posts, the wiki gap, and a label tag at each place a guide's or the
codex's fact stands or 1.0 changed a rule.

## Sources

Fetched 2026-10-28 from poe2db.tw, one request at a time and at least three
seconds apart, with a User-Agent naming the tool, after reading robots.txt
(which disallows only the `marked` and `markdown_history` paths). The raw
pages were kept on the fetching machine only.

- `https://poe2db.tw/us/Stackable_Currency`: every stackable currency with its
  one-line effect, including the Greater and Perfect orbs, desecration bones,
  alloys, fluxes, every essence and every catalyst.
- `https://poe2db.tw/us/Omen`: every omen with its effect.
- `https://poe2db.tw/us/Essence`: every essence, with the modifier each adds
  per item kind.
- `https://poe2db.tw/us/Desecrated_Modifiers`: the desecrated modifier lists
  and the page's own description of desecration.
- `https://poe2db.tw/us/Liquid_Emotions`: every liquid emotion and the jewel
  modifier it adds for each jewel colour.
- `https://poe2db.tw/us/Catalysts`: every catalyst and the modifier kind its
  quality enhances.
- `https://poe2db.tw/us/Minimum_Modifier_Level`: what the "Minimum Modifier
  Level" line on Greater and Perfect currency means.
- `https://poe2db.tw/us/Modifiers`: fetched to look for the affix limits of a
  rare item; it is an index page and does not state them (they are answered
  from the 2026-10-29 sources below).

Fetched 2026-10-29, for the 0.5 availability and slot facts (game version
0.5.5; facts paraphrased, nothing pasted):

- `https://www.pathofexile.com/forum/view-thread/3932540`: the official 0.5.0
  patch notes (one crafted and one desecrated modifier per item, the
  Standard-only Currency Exchange listings).
- `https://pathofexile2.wiki.fextralife.com/Patch_Notes_040`: a summary of the
  0.4.0 and older patch notes (the omens made unobtainable in 0.3.0, the
  Homogenising drops disabled in 0.4.0).
- `https://poe2db.tw/us/Greater_Orb_of_Augmentation`: a Magic item holds up
  to two random modifiers.
- `https://maxroll.gg/poe2/resources/path-of-exile-2-crafting-overview`: a
  community guide, for the one-and-one and three-and-three split.

Read 2026-10-30, for the guide facts of issue #35. The Mobalytics pages are
the owner's paste of 2026-10-30, each file starting with its source URL and
copy date, kept on the owner's machine outside the repository; only facts
are taken from them, in our own words.

- `https://mobalytics.gg/poe-2/guides/ssf-crafting`, the owner's paste of
  2026-10-30: fracturing beside a desecrated modifier, the Alchemy and
  reforge fallback.
- `https://mobalytics.gg/poe-2/guides/lightning-arrow-crafting`, the
  owner's paste of 2026-10-30: the Abyss mark turning a fracture into a
  one-in-three pick.
- `https://mobalytics.gg/poe-2/guides/isolation-crafting`, the owner's paste
  of 2026-10-30: the isolation principle, and Perfect Exalted's level floor
  keeping a top tier.
- `https://mobalytics.gg/poe-2/guides/fracturing-orbs`, the owner's paste of
  2026-10-30: fracturing as the first step of an isolated craft.
- `https://mobalytics.gg/poe-2/guides/omen-of-recombination`, the owner's
  paste of 2026-10-30: what Omen of Recombination does and when it pays.
- `https://mobalytics.gg/poe-2/guides/campaign-martial-weapon-crafting`, the
  owner's paste of 2026-10-30: the restart rule for a weak magic weapon.
- `https://mobalytics.gg/poe-2/guides/crafting-basics-part-1`, the owner's
  paste of 2026-10-30: hybrid modifiers, item-level breakpoints.
- `https://mobalytics.gg/poe-2/guides/essences`, the owner's paste of
  2026-10-30: one essence modifier per item, Perfect essence removals, the
  Abyss mark.
- `https://mobalytics.gg/poe-2/guides/0-3-crafting-changes`, the owner's
  paste of 2026-10-30: the Greater and Perfect currency levels, Perfect
  essences as a chosen Chaos Orb.
- `https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2`,
  reviewed 2026-10-30 (issue #35): the rescue of a full rare by a
  side-steered desecration (boots without movement speed).

Fetched 2026-10-30, to settle two questions the guides raised:

- `https://www.pathofexile.com/forum/view-thread/3932540`: the 0.5.0 patch
  notes again, for alloys adding crafted modifiers.
- `https://poe2db.tw/us/Essence_of_the_Abyss` and
  `https://poe2db.tw/us/Essence`: Essence of the Abyss is a corrupted
  essence, and the Crystallisation omens name Perfect or corrupted essences.

Read 2026-10-30, for issue #40's review of the codex (one page, seventeen
anchored sections; the review's verdict per section is in
[the research doc](crafting-helper-research.md#crafting-codex-review-issue-40)):

- `https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html`, read
  2026-10-30: a community summary that says it covers patch 0.5.5 and calls
  itself a quick reference rather than ground truth. Taken from it: modifier
  groups, the 0.5 Greater orb levels, Sanctification's effect, the size of
  Catalysing Exaltation's favour, the 0.5 catalyst sources and caps, a
  Divine Orb leaving a fractured modifier, the Abyss mark's replacement, the
  0.5 removal of Omen of Recombination, lord omens stacked on a Necromancy
  omen, Runic Ward enchants and the crafted slot, the flux count, Instant
  Leech desecrations, the 0.5 Vaal infusers, the item-level breakpoints and
  a source for the dropped league pools. Each is a short fact in our own
  words; nothing of the page is stored.

The other pages of the owner's paste (waystones, Vaal and corruption, gems,
runes, minion gear, league start, essence farming and the Homogenising
crafts) were not used: they are out of the helper's scope.

Read 2026-12-17, for what Path of Exile 2 1.0 changed:

- `https://pathofexile2.com/community/post/683`: GGG's 1.0.0 patch notes,
  posted 2026-12-08.
- `https://pathofexile2.com/community/post/12865`: GGG's 1.0.0c patch notes,
  posted 2026-12-17. The sixteen other posts of the series, 1.0.0 Hotfix to
  1.0.0c Hotfix 3, change no crafting item; `patch-1-0.md` lists them.
- `https://poe2db.tw/us/Keywords`: the game's own keyword texts on
  fractured, crafted, desecrated and sanctified items, the Mark of the
  Abyssal Lord, Forgemarks and Bloodmarks.
- `https://poe2db.tw/us/Stackable_Currency`, `https://poe2db.tw/us/Omen`,
  `https://poe2db.tw/us/Essence`, `https://poe2db.tw/us/Liquid_Emotions` and
  `https://poe2db.tw/us/Fracturing_Orb`: the 1.0 item texts.
- `https://beta.craftofexile.com/?game=poe2`: Craft of Exile 2's simulator,
  on its 1.0.0.5.2 data, tried by hand; only the counts are recorded.

Read 2026-12-24, for what the game's patch 1.0.1 changed:

- https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes:
  GGG's 1.0.1 patch notes of 2026-12-23, as copied by patchbot. Compared with
  two more copies, https://allthings.how/path-of-exile-2-1-0-1-patch-notes/
  and
  https://titanquisitor.com/2026/12/23/path-of-exile-2-update-1-0-1-patch-notes/:
  the same on every modifier line. GGG's own post,
  https://pathofexile2.com/community/post/24252, did not load and was not
  read.
- poe2db's pages, fetched again.
- https://beta.craftofexile.com/?game=poe2: Craft of Exile 2's data, patch
  1.0.1.1.

The slot rules the crafting helper plans with, and the omen-stacking
questions no page settles, are written down and labelled in
[`docs/models/crafting-slots-spec.md`](../models/crafting-slots-spec.md).

Not read: poe2wiki (behind a bot wall agents cannot pass), listed under Gaps.

## Item basics

These are the terms the rest of the doc uses. Where a fact below comes from a
currency's own description, that currency's entry carries the source.

- **Rarity.** An item is Normal (no explicit modifiers), Magic or Rare. Orb of
  Transmutation turns Normal into Magic with one modifier; Orb of Augmentation
  adds a modifier to a Magic item; Regal Orb turns Magic into Rare adding one
  modifier; Orb of Alchemy goes straight from Normal or Magic to a Rare with
  four. Unique items are out of scope for the helper.
- **Prefixes and suffixes.** Every explicit modifier is either a prefix or a
  suffix (the extractor records which). Many omens restrict a currency to one
  side: "Sinistral" means prefixes, "Dextral" means suffixes. A Magic item
  carries at most one prefix and one suffix, a Rare at most three of each
  (poe2db gives a Magic item two modifiers; maxroll's crafting overview gives
  the per-side split; both fetched 2026-10-29). The liquid emotions that
  grant "+1 prefix/suffix modifier allowed" are the way past those limits.
- **Modifier groups.** An item holds at most one modifier of each group
  (the data files' `family`). What a crafting item does when its
  modifier's group is already on the item depends on its kind. A Lesser,
  plain or Greater essence (Magic to Rare) fails without being used up
  (label: community guide;
  https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#anatomy,
  read 2026-10-30), and the route engine never plans one there. A swap
  currency (a Perfect essence; a corrupted essence: Hysteria, Delirium,
  Horror, Insanity, the Abyss, the Breach, the Sanguar and the Bloodbound
  Essence; an alloy; a liquid emotion) removes a random modifier and then
  adds its own; GGG's 1.0 notes and poe2db's item texts say nothing of a
  group already on the item (label:
  not established; https://pathofexile2.com/community/post/683 and
  https://poe2db.tw/us/Stackable_Currency, read 2026-12-17). Craft of
  Exile 2 refuses it every time and leaves the item unchanged, for every
  kind (the Sanguar and the Bloodbound Essence were not tried), at any tier
  of the group, when that modifier is fractured and when it is on the side
  a Crystallisation omen excludes; its own code drops
  the currency before any removal, and by the owner's rule of 2026-12-21
  that refusal counts as the game's behaviour (label: simulator (Craft of
  Exile 2), not measured in game;
  https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17, its
  1.0.0.5.2 data). The helper keeps one value per kind (Perfect essence,
  corrupted essence, alloy, liquid emotion) in `ch-blueprint`'s
  catalogue, and every one ships `refused`: while the group is on the item
  the currency is not planned, in listed and in state order, and the route
  says to remove that modifier first; with that modifier fractured the
  currency is never usable on the item. In-game checks 4 and 5
  (`patch-1-0.md` § "Not established") would make the fact measured, and a
  contrary result would turn a kind to `forced`, where
  the removal takes that modifier for certain; that behaviour is built and
  tested behind the value, which no setting reaches. Perfect Essence of the
  Infinite, which has three outcomes, was not refused by the simulator; no
  route aims at it. A swap currency on an item that already holds a
  crafted modifier is refused too, even when that modifier is fractured
  (label: simulator (Craft of Exile 2), not measured in game;
  https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17, its
  1.0.0.5.2 data); the limit of one crafted modifier is documented (see
  "Crafted and desecrated modifiers" below). Which side a skill-level
  modifier is on depends on the class. Since
  1.0 the spell skill levels on staves, wands and foci and the minion skill
  levels on sceptres are prefixes; they were suffixes before (label:
  documented; https://pathofexile2.com/community/post/683, posted
  2026-12-08, read 2026-12-17). poe2db still lists the others as suffixes:
  those of amulets, helmets, gloves and quivers, the martial weapons' melee
  and projectile levels, and Perfect Essence of Battle's `+# to Level of all
  Attack Skills` (label: documented; poe2db's class pages, for example
  https://poe2db.tw/us/Amulets, fetched 2026-12-17). So the codex's rule of
  thumb that every such modifier is a prefix (read 2026-10-30) is still not
  followed.
- **Bases that change the limits.** Some ring and amulet bases carry an
  implicit that allows one more or one fewer prefix or suffix. In the
  helper's shipped data (poe2db's base rows,
  https://poe2db.tw/us/Rings and https://poe2db.tw/us/Amulets, fetched
  2026-10-28): Dusk Ring and Dusk Amulet, `+1 Prefix Modifier allowed` and
  `-1 Suffix Modifier allowed`; Gloam Ring and Gloam Amulet, the reverse;
  Distorted Amulet, `-1 Suffix Modifier allowed`; Twisted Amulet, `-1
  Prefix Modifier allowed`. So a rare Dusk Ring takes four prefixes and two
  suffixes. The Absent, Lament and Portent Amulet rows also list such a
  line, one of many implicit lines in each row (8, 38 and 8), not their
  one fixed implicit; which of them such an amulet carries is not
  established here. The helper counts every such line on the
  item, implicit or explicit, with its sign, a side never below 0. How the
  game writes these implicits in a `Ctrl+Alt+C` copy is not measured.
- **Crafted and desecrated modifiers.** Since 0.5 an item may carry one
  crafted modifier (an essence's modifier is one) and one desecrated
  modifier, and a desecrated modifier no longer counts as crafted (0.5.0
  patch notes, https://www.pathofexile.com/forum/view-thread/3932540,
  fetched 2026-10-29). So an item holds one essence modifier at a time, and
  an alloy's modifier is that same one crafted modifier (see Alloys)
  (label: documented; the 0.5.0 notes, fetched 2026-10-29 and 2026-10-30;
  the community guide https://mobalytics.gg/poe-2/guides/essences, read
  2026-10-30, says the same of essences). The 1.0 keyword text states both
  limits and adds that a crafted modifier otherwise behaves like any other
  (label: documented; https://poe2db.tw/us/Keywords, fetched 2026-12-17). A
  modifier can be crafted and fractured at once, as Essence of the Breach's
  and Liquid Contempt's are; it then holds the item's one crafted place for
  good.
- **Hybrid modifiers.** A hybrid modifier improves two stats and still takes
  one prefix or suffix slot: poe2db lists each hybrid as one modifier, and
  the owner's real magic boots (the helper's fixture
  `ch-item/fixtures/real/boots-magic-hybrid-unmet-advanced.txt`) hold a
  two-line prefix beside a suffix (label: documented; poe2db's modifier
  pages, fetched 2026-10-28, and the community guide
  https://mobalytics.gg/poe-2/guides/crafting-basics-part-1, read
  2026-10-30). On the plain tooltip a hybrid's value is said to be summed
  into the single-stat line of the same stat, so a line reading 120% can be
  a 90% modifier plus a hybrid's 30%; this is not measured (label: community
  guide; https://mobalytics.gg/poe-2/guides/crafting-basics-part-1, read
  2026-10-30).
- **Item level and modifier level.** Each modifier tier has a level, and an
  item can only roll a tier whose level is at or below the item's level. The
  Greater and Perfect currencies raise a floor instead: they add only modifiers
  of at least their Minimum Modifier Level (see that entry).
- **Tiers.** One modifier family (for example maximum Life) has several tiers
  with rising level and value ranges. Players say "T1" for the best tier an
  item can roll; the data files keep each tier's level and range.
- **Spawn weight.** Equipment modifiers carry a relative weight that decides
  how often a random roll picks them. poe2db's 1.0 pages publish no usable
  weight for desecrated modifiers, for jewels, for six of the seven new
  classes (Tower Shields, Crest Shields, Targes, One Hand Swords, Two Hand
  Swords, Traps) and for the body armours of all three attributes; nor for
  267 tiers on the other equipment pages, which show the placeholder 1
  (label: documented; poe2db's modifier pages, such as
  https://poe2db.tw/us/Wands, fetched 2026-12-17 and again 2026-12-24).
  Daggers have weights there since 2026-12-24. The other weights
  are from before 1.0; whether they still hold is not established. For
  1,330 placeholder tiers, every ordinary-pool one outside the jewels, the helper
  uses the weight Craft of Exile 2's data gives instead, row by row in
  `apps/crafting-helper/data/weight-overrides.json`, which keeps poe2db's number
  beside it; 85 of them read a flat 500 that may be the site's default
  rather than a gathered value and are flagged `estimate`. The site credits
  community-gathered data for these weights, and where it has them from is
  not established (label: simulator (Craft of Exile 2), not measured in
  game; https://beta.craftofexile.com/?game=poe2, read 2026-12-17, its
  1.0.0.5.2 data, and again 2026-12-24, its 1.0.1.1 data). The game's patch
  1.0.1 made increased Fire, Cold, Lightning and Chaos Damage on rings roll
  50% more often, Life Regeneration on rings and amulets 20% less often, and
  Cast Speed on rings and amulets 25% more often (label: documented; the
  notes as copied at
  https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes,
  read 2026-12-24). poe2db still shows the old weights of the first two, so
  for those 41 tiers the helper uses Craft of Exile 2's, which are exactly
  the announced share. The rings' Cast Speed has the same weight on that site
  before and after the patch, so what it is now is not established. It gives every jewel modifier 1, as poe2db does, and
  flags its own weights for desecrated modifiers unknown, so those pools
  stay without odds
  ([`docs/adr/0002-crafting-helper-weight-sources.md`](../adr/0002-crafting-helper-weight-sources.md)).
- **Fractured.** A fractured modifier is permanent: nothing removes or alters
  it, and a desecrated modifier can never become one (label: documented;
  https://poe2db.tw/us/Keywords, fetched 2026-12-17). It comes from a
  Fracturing Orb, from Essence of the Breach or Liquid Contempt, or from a
  Forgemark or Bloodmark once it is forged.
- **Desecrated and unrevealed.** Desecration adds a hidden modifier that is
  revealed later, choosing from offered options (see Desecration).
- **Quality.** Armour and weapons take ordinary quality currency. Rings and
  amulets (and jewels) take catalyst quality instead, which strengthens one kind
  of modifier (see Catalysts).

## Currency

### Orb of Transmutation

Makes a Normal item Magic with one random modifier. The usual first step from
a white base. Greater and Perfect versions exist (see the next section).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Orb of Augmentation

Adds one random modifier to a Magic item that has room for one. Greater and
Perfect versions exist.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Regal Orb

Makes a Magic item Rare and adds one random modifier, keeping the modifiers it
had. Omens of Sinistral and Dextral Coronation restrict the added modifier to
one side, but are no longer obtainable since 0.3.0; Omen of Homogenising
Coronation makes it share a type with an existing modifier, and since 0.5 is
on the Currency Exchange only in Standard. Greater and Perfect versions exist.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28;
https://www.pathofexile.com/forum/view-thread/3932540 and
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Orb of Alchemy

Makes a Normal or Magic item Rare with four random modifiers. Omens of
Sinistral and Dextral Alchemy push the result to the most prefixes or the
most suffixes it can have; they are no longer obtainable since 0.3.0.

When Transmutation and Augmentation leave a poor magic item, an Alchemy on
it is a fresh four-modifier try, and a poor rare it produces is still worth
keeping: three rares of the same rarity can be reforged at the bench into one
new unidentified rare (label: community guide;
https://mobalytics.gg/poe-2/guides/ssf-crafting, read 2026-10-30). The same
guide warns against it on physical weapons, where a poor magic base is kept
for the reforge instead. The reforge is not a helper route (see Out of
scope).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Exalted Orb

Adds one random modifier to a Rare item. The most omen-steered currency in
the game: Sinistral or Dextral Exaltation pick the side, Greater Exaltation
adds two modifiers, Homogenising Exaltation matches an existing modifier's
type and Catalysing Exaltation spends catalyst quality to favour a modifier
kind. Players call a plain use a "slam". Greater and Perfect versions exist.
It needs a free slot: it cannot be used on a Rare that already has six
modifiers. Homogenising Exaltation is on the Currency Exchange only in
Standard since 0.5. Which side a plain slam lands on when one side is full,
and how the omens stack, are labelled in
`docs/models/crafting-slots-spec.md`.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28;
https://poe2db.tw/us/Greater_Exalted_Orb and
https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-29

### Chaos Orb

On a Rare item, removes one random modifier and adds one new random modifier:
a one-for-one swap, not a full reroll. Omen of Whittling makes it remove the
lowest-level modifier; Sinistral and Dextral Erasure restrict the removal to
prefixes or suffixes. Greater and Perfect versions exist.

It never removes a fractured modifier (see Fractured). On a rare whose only
modifier is fractured it adds one modifier and removes none: Craft of Exile 2
did so in 200 of 200 tries on boots, and the helper counts a Chaos Orb there
as an add alone (`chaos-only-fractured-adds`; label: simulator (Craft of
Exile 2), not measured in game; https://beta.craftofexile.com/?game=poe2,
reviewed 2026-12-17, its 1.0.0.5.2 data). An item with two or more
modifiers, all fractured, was not tried.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Orb of Annulment

Removes one random modifier. Sinistral and Dextral Annulment restrict it to
one side, Greater Annulment removes two, and Omen of Light makes it remove
only desecrated modifiers.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Divine Orb

Rerolls the numbers within their ranges on an item's modifiers, leaving which
modifiers it has alone. Omen of the Blessed limits it to implicit modifiers.
Whether fractured or desecrated modifiers are rerolled too is not stated (see
Gaps); the codex says a fractured one is left as it is (see Fracturing Orb).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Fracturing Orb

On a Rare item with at least four fracturable modifiers, picks one of them at
random and fractures it, locking it in place for good (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17). Before 1.0 any four modifiers were enough. It cannot be used on
an item that already has a fractured modifier (label: documented;
https://poe2db.tw/us/Fracturing_Orb, fetched 2026-12-17), so it works once
per item, and never after Essence of the Breach or Liquid Contempt.

A desecrated modifier cannot be fractured (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, and
https://poe2db.tw/us/Keywords, both read 2026-12-17). An unrevealed one was
never picked in 200 tries (label:
simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, read 2026-12-17). Whether a
desecrated modifier still counts towards the four is open: read literally,
the 1.0 text says it does not, and the helper plans by that; the simulator
counts any four modifiers (label: not established;
https://pathofexile2.com/community/post/683 against
https://beta.craftofexile.com/?game=poe2, both read 2026-12-17).

The Mark of the Abyssal Lord that Essence of the Abyss adds was said never
to be picked, so that a four-modifier rare carrying it would fracture the
wanted modifier one time in three instead of one in four
(label: community guide; https://mobalytics.gg/poe-2/guides/ssf-crafting and
https://mobalytics.gg/poe-2/guides/lightning-arrow-crafting, read
2026-10-30). The simulator refutes that: on a rare with the mark and three
other modifiers the orb could be used and picked the mark 46 times in 200,
about one in four (label: simulator (Craft of Exile 2), not measured in
game; https://beta.craftofexile.com/?game=poe2, read 2026-12-17). GGG and
poe2db do not say, so by the owner's rule of 2026-12-21 the helper counts
the mark towards the four and as one of the modifiers the orb may pick
(`abyss-mark-fracturable`): the orb is offered where the mark makes the
fourth, its odds are the targets over the pool, mark included, and the
trick gains nothing.

The guides fracture early, on a good base with exactly four
modifiers of which one is excellent, and build the rest of the item around
the locked one (label: community guide;
https://mobalytics.gg/poe-2/guides/fracturing-orbs, read 2026-10-30).

A Divine Orb does not change a fractured modifier's values either (label:
community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#fracture,
read 2026-10-30). The codex's isolation trick
(https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tricks,
read 2026-10-30) used the orb more than once on one item; the 1.0 text rules
that out. Several fractured modifiers on one item now come from Forgemarks
(see Forgemarks and Bloodmarks).

Source: https://poe2db.tw/us/Fracturing_Orb, fetched 2026-12-17

### Orb of Chance

Used on a Normal item, either turns it into a Unique or destroys it, at
random. Omen of Chance prevents the destruction. Uniques are out of scope for
the helper; the orb is listed because blueprints may name it as a way to spend
a failed base.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Hinekora's Lock

Lets the item show what the next currency used on it would produce, before
committing. Any change to the item cancels the preview. Whether the preview
can be refused and the currency kept is not stated (see Gaps).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Mirror of Kalandra

Makes a mirrored copy of an item. A mirrored item cannot be changed further
(the page does not say so; this is the long-standing meaning of "mirrored"
and is listed under Gaps).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Artificer's Orb

Adds an augment socket to a martial weapon, wand, staff or armour piece. The
augments themselves (runes, soul cores) are out of scope.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Scroll of Wisdom

Identifies an item. Unidentified items show no modifiers to read.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Blacksmith's Whetstone

Raises the quality of a martial weapon.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Arcanist's Etcher

Raises the quality of a wand, staff or sceptre.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Armourer's Scrap

Raises the quality of an armour piece.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Shards

Transmutation, Chance, Regal and Artificer's Shards are listed beside their
orbs with no effect text of their own. How many make a whole orb is not stated
on the page (see Gaps).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

## Greater and Perfect currency

### Minimum Modifier Level

A line carried by the Greater and Perfect currencies and by the Ancient bones.
Every random modifier such an item adds is at least that level, unless a
modifier type would then be ruled out entirely. Such currency cannot be used
on an item whose item level is below the minimum. In practice: they skip the
low tiers, and they are wasted on modifier pools that only have low-level
tiers (the owner's paste notes jewel modifiers are all level 1).

Source: https://poe2db.tw/us/Minimum_Modifier_Level, fetched 2026-10-28

### Greater Orb of Transmutation

The Orb of Transmutation effect with a Minimum Modifier Level of 44. One
guide gives 55 for the Greater Transmutation and Augmentation orbs; the
helper keeps poe2db's 44 and records the disagreement (label: documented;
44 from poe2db, 55 from the community guide
https://mobalytics.gg/poe-2/guides/0-3-crafting-changes, read 2026-10-30).
The codex explains the gap: it gives 44 since 0.5 and 55 before, so the
other guide's 55 is the older value (label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tiers,
read 2026-10-30).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Perfect Orb of Transmutation

The Orb of Transmutation effect with a Minimum Modifier Level of 70.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Greater Orb of Augmentation

The Orb of Augmentation effect with a Minimum Modifier Level of 44. The same
guide gives 55 here too; the helper keeps poe2db's 44 (label: documented; 44
from poe2db, 55 from the community guide
https://mobalytics.gg/poe-2/guides/0-3-crafting-changes, read 2026-10-30).
The codex gives 44 since 0.5 and 55 before it, as for Transmutation
(label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tiers,
read 2026-10-30).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Perfect Orb of Augmentation

The Orb of Augmentation effect with a Minimum Modifier Level of 70.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Greater Regal Orb

The Regal Orb effect with a Minimum Modifier Level of 35.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Perfect Regal Orb

The Regal Orb effect with a Minimum Modifier Level of 50.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Greater Exalted Orb

The Exalted Orb effect with a Minimum Modifier Level of 35.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Perfect Exalted Orb

The Exalted Orb effect with a Minimum Modifier Level of 50. Players use it to
add a modifier that is likely a high tier ("perfect slam").

The level-50 floor does not rule a family out: when every tier of a family
the item can reach is below 50, the family's best reachable tier stays in the
pool. That is the Minimum Modifier Level page's own exception, and the
isolation guide's amulet example relies on it, a Perfect Exalted Orb leaving
only the top tier of a family whose lower tiers sit under 50 (label:
documented;
https://poe2db.tw/us/Minimum_Modifier_Level, fetched 2026-10-28; the
community guide https://mobalytics.gg/poe-2/guides/isolation-crafting, read
2026-10-30, agrees). The helper's modifier pool already keeps that tier
when it applies the floor.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28;
https://poe2db.tw/us/Minimum_Modifier_Level, fetched 2026-10-28

### Greater Chaos Orb

The Chaos Orb swap with a Minimum Modifier Level of 35 on the added modifier.
Which modifier it removes is still random.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Perfect Chaos Orb

The Chaos Orb swap with a Minimum Modifier Level of 50 on the added modifier.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

## Essences

Essences come in four tiers (Lesser, plain, Greater, Perfect) of the same
families, plus a set of single-tier special essences. Families seen on the
page: the Body (life), the Mind (mana), Enhancement (hybrid defences),
Abrasion, Flames, Ice and Electricity (added or extra damage), Ruin (chaos
resistance), Battle (accuracy, attack skill levels), Sorcery (spell damage,
spell skill levels), Haste (attack speed), the Infinite (attributes), Seeking
(critical hit), Insulation, Thawing and Grounding (fire, cold and lightning
resistance), Alacrity, Opulence and Command. Each essence's modifier depends
on the item kind it is used on; the data files record which essence adds
which modifier on which class.

1.0 changed many of their values (life, added damage on two-handed weapons,
cast speed, critical hit chance, and spell damage, which is now "more"
instead of "increased"); the data files hold the values and
[`patch-1-0.md`](patch-1-0.md) lists them. Since 1.0.0c every essence for
martial weapons works on Traps too; a bug made some of them fail (label:
documented; https://pathofexile2.com/community/post/12865, posted and read
2026-12-17).

### Lesser Essence

Turns a Magic item Rare and adds the family's guaranteed modifier at its
lowest tier, like a Regal Orb whose new modifier is chosen.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Essence (plain tier)

The same Magic-to-Rare upgrade with a guaranteed modifier, at a higher range
than the Lesser tier.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Greater Essence

The same Magic-to-Rare upgrade at the highest range of the three upgrade
tiers. Some families widen the item kinds at this tier (Greater Essence of
Battle also takes gloves and quivers).

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Perfect Essence

Works on a Rare item instead: removes one random modifier and adds the
family's guaranteed modifier. The perfect modifier is usually a different,
stronger stat than the lower tiers add, and is often limited to one item kind
(for example Perfect Essence of the Body only on body armour). Omens of
Sinistral and Dextral Crystallisation choose which side the removal comes
from. Since 0.5 the essence's modifier is the item's one crafted modifier, and
it is always added.

In effect it is a Chaos Orb whose added modifier is chosen: one random
removal, then a certain add. The removal can be narrowed like any other, by
a fractured modifier, a Crystallisation omen or a full side, so on a set-up
item it can leave a single candidate and be certain (label: community guide;
https://mobalytics.gg/poe-2/guides/0-3-crafting-changes and
https://mobalytics.gg/poe-2/guides/essences, read 2026-10-30; the owner's
reading of 2026-10-30 is the same). When the side the essence's modifier
belongs to is already full, the removal is taken from that side to make
room (label: community guide; https://mobalytics.gg/poe-2/guides/essences,
read 2026-10-30; not established in the slot spec, which labels every
community-guide fact so).

The codex adds that a Crystallisation omen for the other side cannot make
room on a full side: the essence still needs room on its own side, so the
three-and-three cap holds (label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#caveats,
read 2026-10-30). The simulator refused that craft in 100 of 100 tries (see
Omen of Sinistral Crystallisation). The helper's essence-swap rule already refuses a swap with
no room for the essence's modifier. Its 0.5 values for Perfect Essence of
Battle (+3 on two-handed melee weapons and crossbows, +2 on one-handed
weapons and bows) agree with the data, but it calls that modifier a prefix,
where the data lists `+# to Level of all Attack Skills` as a suffix; the
data's side is kept (label: documented; poe2db's essence rows, fetched
2026-10-28, against the codex
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#essences,
read 2026-10-30). In 1.0 it also works on Traps, adding +3, and Perfect
Essence of Sorcery's spell skill levels are a prefix, +3 on a staff and +2 on
a wand (label: documented; https://poe2db.tw/us/Essence, fetched 2026-12-17;
GGG's notes itemise neither).

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28;
https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-29

### Essence of Hysteria

A special essence that works like a Perfect Essence (remove one random
modifier, add a guaranteed one) and has a different modifier for nearly every
equipment kind: minion skill levels on helmets, critical damage bonus on
gloves, movement speed on boots, block chance on shields, and so on.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Essence of Delirium

A special essence that removes a random modifier and adds one that allocates
a random notable passive, on body armour only.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Essence of Horror

A special essence that removes a random modifier and adds a large increase to
the effect of socketed augments, on gloves or boots.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Essence of Insanity

A special essence that removes a random modifier and adds, on belts, a
modifier that grants two enchantments when the item is later corrupted.

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28

### Essence of the Abyss

A special essence that removes a random modifier and adds the Mark of the
Abyssal Lord to any equipment.

It is a corrupted essence: poe2db gives its internal type as one, and both
Crystallisation omens act on a Perfect or corrupted essence, so either omen
confines this essence's removal to its side (label: documented;
https://poe2db.tw/us/Essence_of_the_Abyss and https://poe2db.tw/us/Essence,
fetched 2026-10-30).

Desecrating an item that carries the mark always removes the mark and puts an
unrevealed desecrated modifier of a higher tier in its place (label:
documented; https://poe2db.tw/us/Keywords, fetched 2026-12-17). Two guides
said so before 1.0 (label: community guide;
https://mobalytics.gg/poe-2/guides/essences and
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#essences,
read 2026-10-30). How much higher the tier is, is not stated.

The guides also say the mark cannot be fractured, which would turn a
four-modifier fracture into a one-in-three pick (label: community guide;
https://mobalytics.gg/poe-2/guides/ssf-crafting and
https://mobalytics.gg/poe-2/guides/lightning-arrow-crafting, read
2026-10-30). The simulator refutes that, and since 2026-12-21 the helper
counts the mark as one the orb may pick (see Fracturing Orb).

Source: https://poe2db.tw/us/Essence, fetched 2026-10-28;
https://poe2db.tw/us/Essence_of_the_Abyss and https://poe2db.tw/us/Essence,
fetched 2026-10-30

### Essence of the Breach

A special essence that removes a random modifier and raises the maximum
quality of jewellery by 20%, which lets catalyst quality go higher.

Since 1.0 the modifier it adds is fractured (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17), and it is crafted too (label: documented;
https://poe2db.tw/us/Essence, fetched 2026-12-17). So it keeps its slot for
good, the item takes no other crafted modifier afterwards, and a Fracturing
Orb no longer works on it.

Source: https://poe2db.tw/us/Essence, fetched 2026-12-17

### Essence of the Sanguar

New with the game's patch 1.0.1, whose notes name it (as copied at
https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes, read
2026-12-24). A special essence that removes a random modifier from a rare
staff or wand and adds a suffix of modifier level 63: empowered spells inflict
Corrupted Blood for 20-30% of the damage they dealt. The effect is poe2db's
text. That it works with a Crystallisation omen, and is refused by a modifier
of its own family, as the older special essences do, was not tried (see
[`patch-1-0-1.md`](patch-1-0-1.md#not-established)).

Source: https://poe2db.tw/us/Essence, fetched 2026-12-24

### Bloodbound Essence

New with the game's patch 1.0.1, like Essence of the Sanguar, and with the
same open points. It works on a rare bow, crossbow, dagger, mace, sword,
quarterstaff, spear, talisman or trap and adds a suffix of modifier level 63:
critical hits with the weapon inflict Corrupted Blood for 21-27% of the damage
they dealt.

Source: https://poe2db.tw/us/Essence, fetched 2026-12-24

## Desecration

Desecrating a Rare item adds one unrevealed desecrated modifier; if the item
has no free slot, a random existing modifier is removed to make room. The
modifier stays hidden until it is revealed at the Well of Souls, where the
player picks from offered options. An item that already has a desecrated
modifier cannot be desecrated again; removing it (Omen of Light with an Orb
of Annulment) makes room for another attempt. Desecrated modifiers carry the
names of the Abyssal lords (Ulaman's / of Ulaman, Amanamu's / of Amanamu,
Kurgal's / of Kurgal), plus "of the Abyss" on equipment and "Lightless" on
jewels. On the page fetched, every equipment desecrated modifier is level 65
and every jewel one level 1.

Each bone desecrates one item group, in three grades: Gnawed (only on items
up to item level 64), Preserved (no limit) and Ancient (Minimum Modifier
Level 40). The codex gives the Gnawed limit as a modifier level of 64 in
one section and an item level of 64 in another; the helper keeps poe2db's
item level (label: documented; poe2db, fetched 2026-10-28, against the
codex https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#breakpoints
and its #abyss section, read 2026-10-30).

Since 0.5 the Instant Leech desecrated modifiers no longer roll (label:
community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#abyss,
read 2026-10-30). The helper's data lists none, so it agrees.

### Desecration and reveal

The mechanism above: hidden modifier added, revealed later from a choice of
options, one desecrated modifier per item. A desecration needs no free slot:
on a full item it removes a random existing modifier first. Since 0.5 the
limit is one desecrated modifier per item, and that modifier no longer
counts as the item's crafted one, so an item can carry one of each. The
offered options can include ordinary modifiers unless an omen forces a lord.
Omen of Abyssal Echoes allows one reroll of the offered options at reveal;
Sinistral and Dextral Necromancy pick the side; Sovereign, Liege and
Blackblooded force the lord. The 1.0 keyword text repeats the limits: one
desecrated modifier, a random removal only when the modifiers are full, and
no fracturing of a desecrated modifier (label: documented;
https://poe2db.tw/us/Keywords, fetched 2026-12-17).

When the side a Necromancy omen picks is already full, the modifier the
desecration removes to make room comes from that same side. No GGG or
poe2db page says so; the two facts above agree with it (a desecration
removes first when the item is full, and the omen fixes the side), and
maxroll's rescue of a full rare relies on it: boots with no movement speed
lose a prefix to a prefix-side desecration, and a later reveal can offer
movement speed (label: community guide;
https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2,
reviewed 2026-10-30 for issue #35). Craft of Exile 2's bone with Sinistral
Necromancy removed a prefix in every try, on three prefixes and one suffix
and on three and three (`full-desecration-same-side`; label: simulator
(Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17, its
1.0.0.5.2 data).

Source: https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-28 and 2026-10-29;
https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-29

### Gnawed Jawbone

Desecrates a Rare weapon or quiver of item level 64 or lower.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Preserved Jawbone

Desecrates a Rare weapon or quiver.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Ancient Jawbone

Desecrates a Rare weapon or quiver, with a Minimum Modifier Level of 40.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Gnawed Rib

Desecrates a Rare armour piece of item level 64 or lower.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Preserved Rib

Desecrates a Rare armour piece.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Ancient Rib

Desecrates a Rare armour piece, with a Minimum Modifier Level of 40.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Gnawed Collarbone

Desecrates a Rare amulet, ring or belt of item level 64 or lower.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Preserved Collarbone

Desecrates a Rare amulet, ring or belt.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Ancient Collarbone

Desecrates a Rare amulet, ring or belt, with a Minimum Modifier Level of 40.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Altered Collarbone

Desecrates a Rare amulet, ring or belt with a chance of an "otherworldly"
modifier. Which modifiers count as otherworldly is not stated (see Gaps).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Preserved Cranium

Desecrates a Rare jewel. The only bone for jewels; jewel desecrations are
the level-1 "Lightless" and lord-named jewel modifiers.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

## Omens

An omen does nothing on its own. While it sits in the inventory it changes
the next use of one currency, and is used up by it. Only the crafting omens
are listed; the rest (logbook, shrine, strongbox, waystone and similar) are
under Out of scope.

### Omen of Whittling

The next Chaos Orb removes the lowest-level modifier on the item instead of a
random one. Players use it to replace a known weak modifier.

"Lowest-level" is the modifier's level, not its tier: on 200 rings whose one
lowest-level modifier was not their one worst-tier modifier, the lowest level
went 197 times and the worst tier never (3 tries were not readable). A
fractured lowest modifier is left and the next lowest goes (200 of 200). When
two tie for the lowest, one of them goes at random: 102 and 97 of 200, 1 not
readable. With an Erasure omen on the same Chaos Orb both omens apply. On
rings whose lowest modifier of the omen's side was not the item's lowest, 200
tries each, the lowest prefix went 200 of 200 with Omen of Sinistral Erasure
and the lowest suffix 200 of 200 with the Dextral one; Whittling alone took
the item's lowest 200 of 200 on such rings, and Sinistral Erasure alone the
lowest prefix in 90
(label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 and 2026-12-24).
What Whittling takes beside a Forgemark or Bloodmark was not tried
(`whittling-beside-mark`).

The helper whittles only where one modifier it does not want is certain to
go: the one lowest level among those not fractured, and never beside a mark.
Since 1.0.7 it adds the Erasure omen of the side to clear where only that
makes it certain.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Sinistral Erasure

The next Chaos Orb removes only a prefix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Dextral Erasure

The next Chaos Orb removes only a suffix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Sinistral Alchemy

The next Orb of Alchemy gives the item as many prefixes as it can hold. No
longer obtainable since 0.3.0.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Dextral Alchemy

The next Orb of Alchemy gives the item as many suffixes as it can hold. No
longer obtainable since 0.3.0.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Sinistral Coronation

The next Regal Orb adds only a prefix. No longer obtainable since 0.3.0.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Dextral Coronation

The next Regal Orb adds only a suffix. No longer obtainable since 0.3.0.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Homogenising Coronation

The next Regal Orb adds a modifier of the same type as one already on the
item. What "type" means here (family, tag) is not stated (see Gaps). Its
drops were disabled in 0.4.0; since 0.5 it is on the Currency Exchange only
in Standard, and copies already owned still work.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://www.pathofexile.com/forum/view-thread/3932540 and
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Greater Exaltation

The next Exalted Orb adds two random modifiers instead of one. Whether it
needs two free slots, and whether with a Sinistral or Dextral Exaltation omen
both modifiers land on that side, are not established; both are labelled in
`docs/models/crafting-slots-spec.md`.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Sinistral Exaltation

The next Exalted Orb adds only prefixes.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Dextral Exaltation

The next Exalted Orb adds only suffixes.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Homogenising Exaltation

The next Exalted Orb adds a modifier of the same type as one already on the
item. Its drops were disabled in 0.4.0; since 0.5 it is on the Currency
Exchange only in Standard, and copies already owned still work.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://www.pathofexile.com/forum/view-thread/3932540 and
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Catalysing Exaltation

The next Exalted Orb spends all of the item's catalyst quality to raise the
chance of a modifier of the kind that quality favours.

At 20% quality a modifier of the favoured kind has five times its usual
weight. On a rare ring with no modifiers a plain Exalted Orb, 1,500 tries
each, gave life 12.8% without the omen and 45.4% with it, and mana 17.1% and
51.0%; a Greater one, 6,000 tries each, gave life 10.1% and 35.5% (a factor of
4.9) and a Perfect one 6.4% and 25.8% (5.1). The quality is gone afterwards,
hit or miss. With Omen of Sinistral Exaltation on the same orb both omens
apply: all 300 tries landed on a prefix, and 118 of them were life modifiers
(39.4% expected with the favour, 11.5% without; both computed from the spawn
weights from before the game's patch 1.0.1, not counted). With Omen of Dextral Exaltation too: all 4,000 tries
landed on a suffix, 1,763 of them life modifiers (44.1%; computed 43.5% with
the favour, 13.3% without), against 129 of 1,000 without the Catalysing omen
(label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23, the Dextral one
2026-12-24). The site's formula reads 1 + 0.2 for each point up to
20%, then 0.12 for each point above, 7.4 times at 40%: a reading, no other
quality was counted.

The codex sizes it: the favoured kind's weight is about five times its
usual at 20% catalyst quality and about seven and a half times at 40%, and
40% is a data point, not a cap (label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#omens,
read 2026-10-30). It also says the quality keeps its value after a slam
that misses, which disagrees with poe2db's text that the omen spends all
of it and with the simulator above, where a miss spends it too. The helper
follows poe2db and the simulator: since 1.0.7 its odds count the five times at
20% quality on a ring or an amulet, and every try counts the catalysts again
(label: simulator (Craft of Exile 2), not measured in game; poe2db, fetched
2026-10-28, against the codex
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tags,
read 2026-10-30).

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Greater Annulment

The next Orb of Annulment removes two modifiers. No longer obtainable since
0.3.0, per the old patch notes; poe2db carries no legacy note and one
community reference still lists it, so treat it as a legacy item.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28;
https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29

### Omen of Sinistral Annulment

The next Orb of Annulment removes only a prefix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Dextral Annulment

The next Orb of Annulment removes only a suffix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Light

The next Orb of Annulment removes only desecrated modifiers. Since an item
holds one desecrated modifier, this removes exactly that one and frees the
item for another desecration.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Sinistral Crystallisation

The next alloy, Perfect essence or corrupted essence removes only a prefix to
make room for its guaranteed modifier. The 1.0 notes add alloys to the omen's
text and call it a change of description only, so it worked with them before
(label: documented; https://pathofexile2.com/community/post/683, posted
2026-12-08, read 2026-12-17).

It acts on every special essence tried as on a Perfect one (Essence of the
Sanguar and Bloodbound Essence, new in the game's patch 1.0.1, were not
tried). Essence of Hysteria on a ring with two prefixes and two suffixes, 200
tries each: 107 prefixes and 93 suffixes went with no omen, 200 prefixes and
no suffix with this one. Every
Perfect essence, Essence of Delirium, Horror, Insanity, the Abyss and the
Breach, and all 13 alloys kept to the omen's side in each of 60 tries, on one
class each. With the added modifier's own side full, an omen for the other
side is refused (100 of 100). A Forgemark, a Bloodmark or an unrevealed
desecrated modifier alone on the omen's side is what goes: 200 of 200 each
with Essence of Hysteria and with Swift Alloy on a ring, where a fractured
modifier alone there had the essence refused 200 of 200 (tried 2026-12-24).
The site offers no omen for a liquid emotion, which is a reading, not a count
(label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23).

Source: https://poe2db.tw/us/Omen, fetched 2026-12-17

### Omen of Dextral Crystallisation

The next alloy, Perfect essence or corrupted essence removes only a suffix;
alloys are named since 1.0, as for the Sinistral one (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17).

With it Essence of Hysteria took no prefix and 200 suffixes in 200 tries on
the same ring, also with three suffixes on it, the side its modifier lands on
(100 of 100); the other essences and the alloys as for the Sinistral one
(label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23).

Source: https://poe2db.tw/us/Omen, fetched 2026-12-17

### Omen of Sinistral Necromancy

The next desecration adds only a prefix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Dextral Necromancy

The next desecration adds only a suffix.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Abyssal Echoes

The next time desecrated modifiers are revealed, the offered options can be
rerolled once.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of the Sovereign

The next desecration of a weapon or a piece of jewellery is guaranteed an
Ulaman modifier.

Since the game's patch 1.0.1 the three lord omens work on swords, traps and
daggers (label: documented; the notes as copied at
https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes, read
2026-12-24). An omen acts only on a desecration, so those classes can be
desecrated too. Whether a belt or a quiver counts is not stated, and the
helper names no lord omen on either.

The lord omens (this one, the Liege and the Blackblooded) are used together
with a Sinistral or Dextral Necromancy omen on the same desecration: the
Necromancy omen picks the side and the lord omen the lord (label: community
guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tricks,
read 2026-10-30). The helper's routes do the same: a desecration aimed at
one lord's desecrated modifier on a weapon, ring or amulet names that lord's
omen beside the Necromancy omen (the `lord-omen` rule; the slot spec's fact
`lord-with-side-omen`).

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of the Liege

The next desecration of a weapon or a piece of jewellery is guaranteed an
Amanamu modifier.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of the Blackblooded

The next desecration of a weapon or a piece of jewellery is guaranteed a
Kurgal modifier.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of the Blessed

The next Divine Orb rerolls only the implicit modifiers' values.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Sanctification

The next Divine Orb used on a Rare item sanctifies it: each modifier's value
is multiplied by its own random 78% to 122%, and most crafting no longer
works on the item afterwards (label: documented;
https://poe2db.tw/us/Keywords, fetched 2026-12-17). The codex said the same
before 1.0 (label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#omens,
read 2026-10-30), while a bug then made the real range 80% to 120% (label:
documented; https://pathofexile2.com/community/post/683, posted 2026-12-08,
read 2026-12-17). The helper names it in no route.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Chance

The next Orb of Chance does not destroy the item.

Source: https://poe2db.tw/us/Omen, fetched 2026-10-28

### Omen of Recombination

Listed on the omen page with no effect text. A guide says it makes the next
recombination Lucky: the outcome is rolled twice and the better one kept.
Since a failed first roll gets a second try, the omen is worth its price
when the recombination's chance of failing, times what its input items cost
to replace, is at least the omen's own cost (label: community guide;
https://mobalytics.gg/poe-2/guides/omen-of-recombination, read 2026-10-30).
The helper models no recombination, so it never names this omen in a route.

The codex says 0.5 removed the omen and deleted the copies players held,
and that the Recombinators are switched off for the Runes of Aldur league
(label: community guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#caveats,
read 2026-10-30).

Source: not established

## Alloys

An alloy works like a Perfect Essence: on a Rare item it removes one random
modifier and adds a guaranteed one, chosen by the item kind. The modifiers are
ones the ordinary pools do not offer (many about Runic Ward). Each entry names
the item kinds and what the alloy adds there, in short. An alloy's modifier
is the item's one crafted modifier (the 0.5 limit, see Item basics): the
0.5.0 notes describe alloys as adding crafted modifiers by replacing an
existing one, and the same notes allow one crafted modifier per item
(label: documented; https://www.pathofexile.com/forum/view-thread/3932540,
fetched 2026-10-30).

The codex warns that a Runic Ward enchantment from the Verisium Anvil also
takes the one crafted slot, so an item carrying one cannot take an alloy's
or an essence's modifier as well (label: not established; the community
guide https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#aldur,
read 2026-10-30). The helper reads no enchantment and does not model this.

### Runic Alloy

Maximum Runic Ward on rings, increased maximum Runic Ward on amulets, Runic
Ward regeneration on belts.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Adaptive Alloy

Extra fire damage while missing Runic Ward on staves and wands, Puppet Master
stacks for command skills on sceptres, attack speed while missing Runic Ward
on gloves.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Protective Alloy

Runic Ward recovery when a charm is used on belts, maximum Runic Ward on
weapons, Runic Ward recovery on block on shields.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Expansive Alloy

Remnant pickup range on gloves, presence area on body armour, mana cost
efficiency on helmets, temporary minion limit on boots.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Swift Alloy

Cast speed on gloves, attack speed on rings, totem placement speed on shields
and foci. Since 1.0 it adds nothing on belts, where it gave flask charge gain
(label: documented; https://pathofexile2.com/community/post/683, posted
2026-12-08, read 2026-12-17).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Cyclonic Alloy

Less slowing from debuffs on body armour, skill effect duration on boots,
damaging ailment duration on gloves, Archon buff duration on helmets.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Prismatic Alloy

Elemental penetration on gloves, ailment magnitude on martial weapons,
exposure effect on foci, staves and wands, minion ailment magnitude on
sceptres.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Mystic Alloy

Spell area on helmets, attack area on gloves, Spirit on boots, extra chains
on quivers, an extra elemental infusion on caster weapons. The quiver line is
reworded in 1.0 with the same range: projectile attacks have a chance to
chain (label: documented; https://poe2db.tw/us/Stackable_Currency, fetched
2026-12-17).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Sovereign Alloy

Socketed augment effect on weapons, Runic Ward on armour, a boost to explicit
resistance modifiers on jewellery and belts.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

### Celestial Alloy

A two-stat modifier: maximum mana with spell skill levels on staves and
wands, accuracy with critical hit chance on martial weapons. Before 1.0 the
second stat there was attack speed (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Transcendent Alloy

A two-stat modifier: extra cold damage with cast speed on staves, foci and
wands, physical damage with all attributes on martial weapons. The two caster
lines swapped their order in 1.0; their values are unchanged.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### The Runebinder's Alloy

Build-specific weapon modifiers: plant overgrowth Archon on staves, elemental
skill limit on wands, Puppet Master stacks on sceptres, ballista totems on
crossbows, mark effect on bows. In 1.0 the sceptre value is 3 to 4 stacks (4
to 5 before) and the crossbow line is reworded (label: documented;
https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### The Runefather's Alloy

Build-specific weapon modifiers: Glory retention on maces, Tempest Bell hits
on quarterstaves, weapon range on spears, lightning contributing to ignite on
talismans.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

## Fluxes

poe2db lists five fluxes, the entries below. The codex, working from the
0.5 patch notes, counts three; the helper keeps poe2db's five (label:
documented; https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28,
against the community guide
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#aldur,
read 2026-10-30).

Since 1.0 each of the four resistance fluxes converts one random matching
modifier, where it converted all of them before, and can no longer make
several modifiers of one type (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17). The second half is read here as: an item that already holds a
resistance modifier of the flux's own type (fire for Blazing, cold for
Chilling, lightning for Crackling, chaos for Void) has nothing the flux can
convert, whatever else it holds. So which resistance is converted is certain
only when the item has exactly one matching resistance, that one is not
fractured, and none of the flux's own type is on the item.

The simulator agrees with that reading. With one of its own type on the item
the flux was refused in every try: Blazing on fire and cold in 100 of 100,
Chilling and Crackling on cold and lightning in 200 of 200 each. Void with a
chaos resistance already on the item was not tried. With two matching
resistances and none of its own type, Blazing on cold and lightning converted
each in 100 of 200 tries (label: simulator (Craft of Exile 2), not measured in
game; https://beta.craftofexile.com/?game=poe2, read 2026-12-17).

A flux leaves a fractured resistance unchanged: on a fractured cold resistance
the simulator changed nothing in 20 of 20 tries and reported the craft a
success (label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, read 2026-12-17). Which flux, and
whether another matching resistance was on the item, were not recorded, so
whether a flux's pick can fall on a fractured resistance beside one it can
alter is not established; the helper gives such a flux no odds.

### Blazing Flux

Turns one random cold or lightning resistance modifier on the item into the
equivalent fire resistance modifier.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Chilling Flux

Turns one random fire or lightning resistance modifier into the equivalent
cold resistance modifier.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Crackling Flux

Turns one random fire or cold resistance modifier into the equivalent
lightning resistance modifier.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Void Flux

Turns one random fire, cold or lightning resistance modifier into the
equivalent chaos resistance modifier. Players roll a high-tier elemental
resistance and convert it, because chaos resistance rolls are rarer. How
"equivalent" maps tiers and values is not stated (see Gaps).

From a cold resistance, Craft of Exile 2 gave the chaos tier by the cold
one's, 20 tries for each of the eight cold tiers: cold T8 becomes chaos T6,
T7 T5, T6 T4, T5 and T4 T3, T3 and T2 T2, T1 T1 (`void-flux-cold-tiers`;
label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17, its
1.0.0.5.2 data). The site's tier index was read as its key's trailing
number, higher is better, and its cold and chaos resistance tier rows (8
and 6, with the levels and ranges of `apps/crafting-helper/data/`) were
read on 2026-12-21, so the app's T1 is the site's best. Since 1.0.3 the
helper counts that tier. Not recorded: where the value falls inside the new
tier, any other flux, and a Void Flux on fire or lightning (one cold T5
that became fire T5 has no recorded number of tries).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Perfect Flux

Raises the skills granted by an item to level 20.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28

## Catalysts

Catalysts drop from Breach. Each adds quality to a ring or amulet (the plain
ones) or to a jewel (the Refined ones) that strengthens one kind of modifier,
and replaces any other quality type already on the item. Essence of the Breach
raises the cap on jewellery quality; Omen of Catalysing Exaltation spends the
quality to favour that kind on the next Exalted Orb. How quality scales a
modifier's values is not stated (see Gaps).
One entry per family; each family has a plain and a Refined version.

The quality a catalyst gives falls as the item level rises. Flesh Catalysts
taking a ring from 0% to 20%, the mean of 200 runs: 1.0 at item level 1, 2.0
at 20, 3.0 at 40, 7.0 at 60, 10.0 at 75, 16.8 at 82 and 16.9 at 100. At the top
one adds 1%, and 2% about one time in five. Only those seven item levels and
that one catalyst were counted
(label: simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23).
The helper takes these counts for every catalyst, and the next counted level's
for an item level between two of them.

The codex says that in 0.5 catalysts come only from the Genesis Tree, not
from Breach as above, and gives the quality caps: 20% normally, 50% on a
Breach Ring, and up to 65% with the Genesis Tree's nodes (label: community
guide;
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#quality,
read 2026-10-30). Uul-Netol's Catalyst is one place it disagrees with
poe2db; see that entry. Since 1.0 an item's own quality is capped at 50%,
where the hard cap was 40%, and the cap leaves out quality granted by
another source (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17). The codex's 65% is from before 1.0, and whether the Genesis
Tree's extra counts as the item's own quality was not read, so whether 65%
still holds is not established. The 1.0 notes change nothing else about
catalysts.

### Flesh Catalyst

Life modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Neural Catalyst

Mana modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Carapace Catalyst

Armour, Evasion and Energy Shield modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Uul-Netol's Catalyst

Physical modifiers. The codex says attack modifiers; the helper keeps
poe2db's physical (label: documented; poe2db, fetched 2026-10-28, against
the community guide
https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#quality,
read 2026-10-30).

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Xoph's Catalyst

Fire modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Tul's Catalyst

Cold modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Esh's Catalyst

Lightning modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Chayula's Catalyst

Chaos modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Reaver Catalyst

Attack modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Sibilant Catalyst

Caster modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Skittering Catalyst

Speed modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Adaptive Catalyst

Attribute modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

### Necrotic Catalyst

Minion modifiers.

Source: https://poe2db.tw/us/Catalysts, fetched 2026-10-28

## Liquid emotions

Liquid emotions (from Delirium) craft jewels. On a Rare jewel each one
removes a random modifier and adds a guaranteed crafted modifier that depends
on the jewel's colour (Ruby, Sapphire, Emerald, and for some Diamond). The
plain versions work on basic jewels; the "Ancient" versions work on Time-Lost
jewels and add radius-based modifiers instead. Each emotion comes in one
strength named in its title (Diluted, plain, Concentrated or Potent); the
strength is part of the item's name, not a choice. Used outside crafting they
also make an area Delirious, which is out of scope. One entry per family.

1.0 narrowed the ranges of Ire, Guilt, Greed, Paranoia, Envy and Disgust on
basic jewels (label: documented; https://poe2db.tw/us/Liquid_Emotions,
fetched 2026-12-17), and changed what Despair, Fear, the Ancient Melancholy
and Contempt add.

### Ire

Defences: increased Armour (Ruby), Energy Shield (Sapphire) or Evasion
(Emerald), all prefixes. Diluted strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Guilt

Fire, cold or lightning damage by colour, prefixes. Diluted strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Greed

Physical, chaos or elemental damage by colour, prefixes. Diluted strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Paranoia

Attack damage (Ruby prefix), cast speed (Sapphire suffix) or attack speed
(Emerald suffix).

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Envy

Mana cost paid with life (Ruby suffix), spell damage (Sapphire prefix) or
cooldown recovery (Emerald suffix).

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Disgust

Life regeneration (Ruby), mana on kill (Sapphire) or life on kill (Emerald),
all suffixes.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Despair

Rage on melee hit (Ruby suffix), skill effect duration (Sapphire suffix) or
ailment magnitude (Emerald prefix). Before 1.0 the last two were spell and
attack critical chance, both suffixes. GGG's notes name the Ancient version
(label: documented; https://pathofexile2.com/community/post/683, posted
2026-12-08, read 2026-12-17); poe2db shows the change on both, and the sides
(label: documented; https://poe2db.tw/us/Liquid_Emotions, fetched
2026-12-17).

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-12-17

### Fear

Critical damage bonus on Ruby, Sapphire and Emerald alike, a suffix. Before
1.0 it was warcry speed, spell critical damage or attack critical damage by
colour (label: documented; https://pathofexile2.com/community/post/683,
posted 2026-12-08, read 2026-12-17). Concentrated strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-12-17

### Suffering

Maximum rage (Ruby prefix), area of effect (Sapphire prefix) or movement
speed (Emerald suffix). Concentrated strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Isolation

On basic jewels, +1% to a maximum resistance by colour (Diamond for chaos),
suffixes. The Ancient version instead converts increases to two elements into
the third within the jewel's radius. Concentrated strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Melancholy

On basic jewels, an on-hit debuff that needs the other two colours socketed
in the tree, a suffix. The Ancient version, a prefix, upgrades a Time-Lost
jewel's radius to Large and makes the small passives in it 25% less
effective; before 1.0 it was Very Large with no penalty (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, read
2026-12-17). It is the "radius" step in the owner's jewel routes. Potent
strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-12-17

### Ferocity

Increased effect of the jewel's prefixes (as a suffix) or of its suffixes (as
a prefix), on every colour. The Ancient version adds a resistance to notable
passives in radius. Potent strength.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-10-28

### Contempt

Allows one more modifier on the other side: as a prefix it allows an extra
suffix, as a suffix an extra prefix. Both the plain and the Ancient versions
do this. Potent strength.

Since 1.0 the modifier is fractured as well as crafted (label: documented;
https://pathofexile2.com/community/post/683, posted 2026-12-08, and
https://poe2db.tw/us/Liquid_Emotions, both read 2026-12-17). So it can no
longer be taken off: the extra slot and the slot it fills both stay, and no
other liquid emotion fits that jewel afterwards, because its one crafted
modifier is spent. The owner's jewel routes, which used it and removed it
later, no longer work as written.

Source: https://poe2db.tw/us/Liquid_Emotions, fetched 2026-12-17

## Forgemarks and Bloodmarks

New in 1.0, with the Conquerors of Wraeclast league. These currencies put a
mark, an unfinished modifier, in place of a modifier the player chooses.
Reforging the item at the Forgemaster's Bench (called the Reforging Bench
before 1.0) then turns each mark into a finished modifier. While it guides a
craft the helper offers one to recover from a missed reveal or a missed
essence (a Bloodmark since 1.0.4, a Forgemark since 1.0.5) and, since 1.0.5,
a Forgemark as a last resort on a modifier no safe removal is left for; it
also plans a Bloodmark for a Bloodforged target ([`README.md`](README.md)
§ "Overview"). These marks are not the Mark of the Abyssal Lord.

A plain, Greater or Perfect Forgemark becomes a random fractured modifier
from the pool that could normally appear on the item. An Upgrading Forgemark
does not: it raises the modifier it stands for by one tier (see Upgrading
Forgemarks). An item can hold any number of Forgemarks, but
one that already has a fractured modifier cannot be forgemarked, so every
mark goes on before the first reforge. A Bloodmark works the same way but
becomes an exclusive Bloodforged modifier, and an item holds only one (label:
documented; https://poe2db.tw/us/Keywords, fetched 2026-12-17).

Marking a missed desecrated or essence modifier frees its place: the item can
then be desecrated, or given an essence, again as if it never had been.
Several modifiers can be forgemarked, one at a time, before the item is forged
once; forging then locks the outcome for good (label: the owner's account,
2026-12-22). How the helper's routes use it is in
[`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Marks as
recovery", § "The last-resort mark" and § "A Bloodforged target": they mark a
missed modifier, or one no safe removal is left for, and forge last.

What Craft of Exile 2 does, on an Adorned Coat of item level 79 (label:
simulator (Craft of Exile 2), not measured in game;
https://beta.craftofexile.com/?game=poe2, read and tried 2026-12-22, its
1.0.0.5.2 data):

- **The place is freed at once**, before forging. With its revealed or
  unrevealed desecrated modifier marked, the item no longer counts as
  desecrated; with its crafted modifier marked, it can take a crafted one
  again. A Bloodmark replaces a suffix the same way.
- **A mark still fills its prefix or suffix slot**, and it is on the side of
  the modifier it replaced: an Exalted Orb added nothing to an item with six
  marks. That try shows only that the slots are taken. The simulator's mark
  also carries no modifier family, so it blocks none; how that was seen is
  not recorded.
- **A mark can be lost.** On an item with one mark and three modifiers an Orb
  of Annulment took the mark in 48 of 200 tries and a Chaos Orb in 53. A bone
  on a full item with one mark among six took it in 28 of 200. A Fracturing
  Orb never fractures a mark (0 of 200), though the simulator counts the mark
  towards the four modifiers the orb needs. The helper does not count it:
  GGG's text asks for four fracturable modifiers, and that wins over the
  simulator (the owner's decision, 2026-12-22). Essence of Hysteria took a mark
  beside two ordinary modifiers in 56 to 72 of 200 tries, and it and Swift
  Alloy took it every time where an omen left them nothing else (2026-12-24;
  simulator (Craft of Exile 2), not measured in game). A Perfect essence and a
  liquid emotion were not tried. The helper counts a mark as one they may all
  take (`swap-removal-takes-mark`, whose label is still not established).
  Which kind of mark these tries used, a Forgemark or a Bloodmark, is not
  recorded; the helper takes the counts to hold for a Bloodmark and, since
  1.0.5, for a Forgemark too, which is an assumption.
- **Forging turns every mark at once** into a fractured modifier on the
  mark's side, not crafted (600 of 600 marks, which kind not recorded). A
  Forgemark's is rolled from the ordinary pool
  by its ordinary weights (read in its code), at the mark's Minimum Modifier Level or above
  (Perfect: never below 50). The replaced modifier's own group may come back
  (33 of 200). A Bloodmark's result follows the family rule: every mark comes
  off, then a modifier that shares a family with an explicit one then on the
  item is left out of the draw, so beside such a modifier the forge never
  gives it (read in the simulator's code and data on 2026-12-22, not counted,
  not measured in game). The item then has a fractured modifier, so nothing on it can
  be marked again, but it can still be desecrated or given a Perfect essence
  if that place is free.
- **Limits**: the plain Forgemark currencies for weapons, quivers, armour,
  belts, amulets and rings work up to item level 64, a Bloodmark from item
  level 65, one per item; Forgemarks and one Bloodmark can sit together.
  "Plain" is read as the plain grade alone (Crimson Iron, Scarlet Hide,
  Vermilion Gold), since these tries used the Perfect grade at item level 79:
  Greater, Perfect and Raw Bloodstone get no such limit. That reading is
  ours, not a try. From below, a Greater Forgemark's currency needs item
  level 35 and a Perfect one's 50: that a currency with a Minimum Modifier
  Level cannot be used on an item below it is documented (§ "Minimum Modifier
  Level"), that it holds for the currencies that place these marks is our
  reading, and neither was tried.

How the game copies a Bloodmark is measured (the owner's amulet, 2026-12-22,
`ch-item/fixtures/real/amulets-magic-bloodmark-advanced.txt`): the header
`{ Suffix Modifier "" (Tier: 1) }`, with an empty name, over `Bloodmarked by
Rithva — Unscalable Value`, so the line names the vial. The other three vials
have not been copied; the helper reads them by the same form (not measured:
the owner's reading). A mark replaces the modifier whole and keeps nothing
of what it was, desecrated or crafted, as a Chaos Orb's removal does (the
owner, 2026-12-22, from play; no copy of such an item is kept), so its header
is the same plain one. The amulet was Magic, so a Bloodmark does not need a
Rare one.

How the game copies a Forgemark is measured for two kinds, on one Magic two
hand sword of the owner's, copied three times on 2026-12-22 (under
`ch-item/fixtures/real/`):

- An Upgrading Forgemark, on the suffix, is `{ Suffix Modifier "" (Tier: 1) }`
  over `Upgrading Forgemark — Unscalable Value`
  (`two-hand-swords-magic-upgrading-forgemark-advanced.txt`). The line does
  not say which modifier it stands for.
- A second mark, on the prefix beside it, is the same header with `Prefix`
  over `Forgemark — Unscalable Value`
  (`two-hand-swords-magic-forgemarks-advanced.txt`). The physical damage
  prefix it replaced was gone at once, and the sword's damage fell with it.
  That this bare word is the plain grade's is inferred, not measured, since
  which currency was used was not said. The inference rests on the sword's
  item level, 24: currency with a Minimum Modifier Level cannot be used on an
  item whose item level is below it (§ "Minimum Modifier Level"), and a
  Greater Forgemark's is 35, a Perfect one's 50. That the rule holds for the
  currencies that place those marks is our reading. What the forge made of
  the mark, a modifier of modifier level 16 in poe2db's data, does not tell
  the grades apart: a modifier type the minimum would rule out entirely is
  excepted from it, and whether that carries to a Forgemark is not
  established.
- So a Forgemark needs no Rare item, goes on a prefix or on a suffix, and two
  of different kinds sit together. A Forgemark on a Rare item, or on a
  desecrated or crafted modifier, has not been copied.
- No line names the currency.

A Greater and a Perfect Forgemark are read as `Greater Forgemark — Unscalable
Value` and `Perfect Forgemark — Unscalable Value`: assumed, not measured (the
owner's decision, 2026-12-22; `forgemark-grade-wording`). They are the words
of Craft of Exile 2's importer, two of whose four are confirmed by the sword
and whose word for a Bloodmark, plain `Bloodmark`, is not what the game
writes. The helper reports a mark in any other wording and never guesses it.
The sword does not rule out that a higher grade copies as the bare `Forgemark`
too. Above item level 64, on any class but Jewels, the helper takes a bare one
for a mark of unknown grade, since the currency of a plain one does not work
there (simulator, as "Limits" above reads it), and asks for the line. At item
level 64 or below, or on a Jewel, a higher grade that copied bare would be read
as plain.

One forge then finished both of the sword's marks
(`two-hand-swords-magic-forgemarks-forged-advanced.txt`): the Forgemark became
`Smoking`, a fire damage prefix of tier 8, another family than the one it had
replaced, and the Upgrading Forgemark `of Regrowth`, life per enemy hit at
tier 2, where the owner says it was tier 3 before the mark. Both are
fractured, each on its own side, neither is marked crafted, and `Fractured
Item` is the item's last line. That suffix has modifier level 30 in the data
on a sword of item level 24, so an Upgrading Forgemark's result was not held
to the item level (seen once; nothing documents it).

Forged, that amulet read `{ Fractured Suffix Modifier "of Blood" (Tier: 1) }`
over `Grants Skill: Unleash — Unscalable Value`, with `Fractured Item` as the
item's last line (`amulets-magic-bloodforged-advanced.txt`, 2026-12-22): on
one Bloodmark the game does what the simulator does, a fractured modifier on
the mark's side that is not marked crafted.

### Forgemark currencies

A modifier the player chooses becomes a Forgemark. The three grades differ in
the Minimum Modifier Level of the result: none for the plain mark, 35 for
Greater and 50 for Perfect (label: documented; https://poe2db.tw/us/Keywords,
fetched 2026-12-17).

- Weapons and quivers: Crimson Iron (plain), Sanguine Iron (Greater),
  Sovereign Iron (Perfect).
- Armour and belts: Scarlet Hide, Incurable Hide, Undying Hide.
- Amulets and rings: Vermilion Gold, Auric Gold, Eternal Gold.
- Jewels: Raw Bloodstone (plain only).

The item levels each works at are under "Limits" above.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Upgrading Forgemarks

Sanguar Resin (weapons and quivers), Sanguar Thread (armour and belts) and
Sanguar Oil (amulets and rings) mark a chosen modifier so that the bench
raises it by one tier instead of rolling a new one. They come only from Acts
1 and 2, and do not work on an item above item level 35 (label: documented;
https://poe2db.tw/us/Keywords, fetched 2026-12-17). The result is fractured
(measured once, the owner's sword above). No route of the helper uses one.
Until 1.0.0c they were
called Crimson Copper, Crimson Leather and Crimson Silver (label: documented;
https://pathofexile2.com/community/post/12865, posted and read 2026-12-17).

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17

### Bloodmark currencies

A suffix the player chooses becomes a Bloodmark: Bloodvial of Komaki on a
weapon, of Eldra on armour, of Rithva on an amulet or ring, of Sevira on an
amulet or belt. The game's patch 1.0.1 gave Eldra's vial Bloodforged
modifiers for shields, bucklers and foci (label: documented; the notes as
copied at
https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes, read
2026-12-24), and poe2db lists two for sceptres, which take Komaki's. It lists
none for quivers and jewels. A Bloodstone of Sevira, which poe2db listed
without an effect on 2026-12-17, was gone from its lists on 2026-12-24.

Source: https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-24

### Bloodforged modifiers

What a forged Bloodmark leaves. poe2db's class pages list them apart from the
ordinary modifiers: 194 rows on the pages of 26 classes (every one but Jewels
and Quivers; 173 rows and 20 classes before the game's patch 1.0.1), every one
a suffix named `of Blood` of modifier level 65, with no tiers. Two of the new
ones share their line with another suffix: +2-4% to maximum Block chance on
shields and bucklers with a desecrated one of +1-2%, and 75-100% reduced
Critical Damage Bonus on Targes with an ordinary one of 21-54%. On armour the list
differs by attribute variant. Every row's weight is the placeholder poe2db
writes where it knows none, so how likely each is is not established. The
helper keeps the lists per class (`apps/crafting-helper/data/classes/`,
`bloodforged`) and shows `odds unknown`.

Each row carries one or two faction tags: `conquerors_karui_mod` on weapons,
`conquerors_ezomyte_mod` on armour, `conquerors_maraketh_mod` on rings and
`conquerors_vampire_mod` on belts: one tag for each group of classes that
takes one Bloodvial. An amulet takes two Bloodvials, and its nine rows carry
the Maraketh tag, the Vampire tag or both. Which vial gives which was tried
in Craft of Exile 2, 1,000 forges per vial from one marked amulet
(`bloodforged-vial-split`, simulator (Craft of Exile 2), not measured in
game, 2026-12-22):

| Bloodvial | Bloodforged modifiers on an amulet |
|---|---|
| Rithva only | `Warcries inflict Blind`; `+# to Level of all Warcry Skill Gems` |
| Sevira only | `Opening Blows Leech #% of Physical Attack Damage as Life`; `Gain # Darkness on Hit with Chaos Skills` |
| Either | the five that grant Unleash, Impurity, Spellslinger, Sigil of Power and Blood Ground |

The tags agree with it on six and not on three: they put Spellslinger and
Sigil of Power on Rithva alone and Blood Ground on Sevira alone. The helper
follows the simulator. The counts are no odds: the site gives all nine the
same placeholder weight, and Unleash came about twice as often as each other
for no reason found.

Source: https://poe2db.tw/us/Amulets, fetched 2026-12-17, with poe2db's other
class pages of that day; https://beta.craftofexile.com/?game=poe2, tried
2026-12-22 (its 1.0.0.5.2 data)

## Out of scope

Listed so a reader knows they were seen and left out on purpose, not missed.

- **Corruption, Vaal Orb included.** Vaal Orb changes an item unpredictably
  and corrupts it; a corrupted item cannot be crafted further by the
  currencies above. Corruption outcomes are the owner's scope exclusion, and
  so are the currencies that act only on corrupted items or corruption
  enchantments: Architect's Orb, Vaal Cultivation Orb, the four Orbs of
  Sacrifice (Yaomac's, Kopec's, Kamasa's, Yugul's), the Vaal infusers that
  push quality past the cap with a chance to corrupt, Omen of Corruption,
  and Omen of Putrefaction (replaces every modifier with up to six
  unrevealed ones and corrupts the item; the owner's paste mentions it once
  as a gamble). 0.5 split the single Vaal infuser into four, the
  Armourer's, Blacksmith's, Arcanist's and Catalysing infusers, one per kind
  of quality (label: community guide;
  https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#vaal,
  read 2026-10-30); recorded only, as corruption stays out of scope.
- **Uniques**: Omen of the Ancients (turns an Orb of Chance result into a
  random unique of the class) and Vaal Cultivation Orb.
- **Skill gems**: Gemcutter's Prism, the Jeweller's Orbs, Crystallised
  Corruption, Thaumaturgic Flux.
- **Augments and sockets**: runes and soul cores, Orb of Extraction, Core
  Destabiliser.
- **Item classes the helper does not cover**: flasks and charms (Glassblower's
  Bauble), waystones (Preserved Vertebrae, the waystone Chaos omens), tablets
  (Ancient Infuser).
- **The dropped league pools**: the `chronomancy`, `decay`, `breach_caster`
  and `breach_minion` modifier groups the extractor leaves out. The codex
  says their modifiers come from meta-crafting runes and the Genesis Tree's
  branches (label: community guide;
  https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#aldur,
  read 2026-10-30). Still not read into the data; a follow-up.
- **Omens with no crafting effect**: the Sagas (logbooks), Refreshment,
  Resurgence, Amelioration, Answered Prayers, Secret Compartments, the Hunt,
  Reinforcements, Gambling, Bartering.
- **Non-crafting stackables**: splinters, artifacts, Rogue's Marker, Gold,
  Verisium, Starlit Ore, crests, Cryptic Key.
- **Delirium side effect** of liquid emotions (making an area Delirious).
- **The reforge bench** (the Forgemaster's Bench since 1.0, which also
  finishes Forgemarks): three items of the same rarity go in and one new
  unidentified item of that rarity comes out, so three poor rares become
  one fresh try (label: community guide;
  https://mobalytics.gg/poe-2/guides/ssf-crafting, read 2026-10-30). A
  helper route follows one item, which a three-into-one step cannot, so it
  is recorded here and under Orb of Alchemy, not offered as a route.
- **Omen of Recombination as a route step**: the helper models no
  recombination; the omen's effect is recorded in its entry.

## Crafting patterns seen

Paraphrased from the owner's Discord paste (a local file, never copied into
the repository), split at its `---` lines into fourteen chunks. The owner
counted thirteen; chunk 7 holds no craft and is kept so the numbering matches
the paste. "Prefix exalt" and the like mean the currency with the omen that
restricts it to that side. Item kinds marked "inferred" are read from the
modifiers a post names, not stated in it.

The posts are from 2026-10-28, before 1.0, and are kept as they were. What
1.0 changed in them: in posts 3 and 6 the Contempt modifier can no longer be
removed and no second liquid emotion fits after it, so neither route works as
written; the radius in post 3 is now Large; several critical modifiers left
jewels and gloves (posts 3, 4 and 9); Essence of the Breach's modifier stays
for good (posts 2 and 11); and a flux converts one resistance, not all of
them (post 14). The entries above have the sources.

### Post 1

- Item kind: not stated; an item carrying a 20% quality modifier and a global
  modifier.
- Goal: a cheaper finish (the poster counts the saving in Divine Orbs, the
  trade unit).
- Steps: desecrate before annulling and reveal the desecrated modifier; then
  use Omen of Whittling with a Chaos Orb, which the poster says reliably takes
  off the quality modifier because it is the lowest level; then add the
  global modifier.

Source: Discord post 1, owner's paste, 2026-10-28

### Post 2

- Item kind: jewellery, an amulet (inferred from defence catalyst quality and
  the global-defence perfect essence).
- Goal: finish the craft with high defence quality and a global defence
  modifier.
- Steps: Sinistral Exaltation with an Exalted Orb; Sinistral Crystallisation
  with Essence of the Breach for the extra quality cap, bringing defence
  quality to 40; Sinistral Annulment; another prefix exalt; Sinistral
  Crystallisation with the global defence essence; finally desecrate for
  what the poster calls skill quality (which desecrated modifier is meant is
  not clear from the post).

Source: Discord post 2, owner's paste, 2026-10-28

### Post 3

- Item kind: Time-Lost jewel (inferred from the Ancient liquids and radius).
- Goal: two critical modifiers, a desecrated modifier and the Very Large
  radius, with no budget limit.
- Steps:
  1. Start from a jewel that already has two critical suffixes.
  2. Ancient Potent Liquid Contempt for one extra suffix slot; restart on a
     miss.
  3. Dextral Exaltation with a plain Exalted Orb (Greater and Perfect are
     wasted: jewel modifiers are all level 1).
  4. On a bad suffix, either Dextral Annulment then exalt again, or Dextral
     Erasure with Chaos Orbs, until the suffixes are right. The poster calls
     this the first costly stage.
  5. Remove the Contempt modifier with Sinistral Erasure or Sinistral
     Annulment.
  6. Desecrate on the prefix side (Sinistral Necromancy) and leave it
     unrevealed.
  7. Ancient Potent Liquid Melancholy for the radius; if it removed the
     desecrated modifier, desecrate again, and repeat until the jewel holds
     both.
  8. Reveal with Omen of Abyssal Echoes; use Omen of Light and redesecrate
     until the result is good.

Source: Discord post 3, owner's paste, 2026-10-28

### Post 4

- Item kind: jewel (inferred, follows post 3).
- Goal: three critical modifiers plus mana, on a radius jewel.
- Steps: none given; the poster says suffix-only Chaos Orbs would be needed
  and that is very costly or very random, so gambling the five modifiers
  with Omen of Putrefaction (a corruption, out of scope) may be the better
  bet.

Source: Discord post 4, owner's paste, 2026-10-28

### Post 5

- Item kind: jewel (inferred, same thread).
- Goal: increased mana as a prefix.
- Steps: keep the desecration for the prefix side.

Source: Discord post 5, owner's paste, 2026-10-28

### Post 6

- Item kind: any jewel, basic or Time-Lost (the poster says the route is the
  same for all).
- Goal: three wanted modifiers on one side, then fill the other.
- Steps:
  1. Buy a cheap jewel with two wanted modifiers on the same side.
  2. Gamble the Potent Liquid Contempt for the extra slot on that side;
     restart on a miss.
  3. Desecrate the third modifier; use Abyssal Echoes and Omen of Light as
     often as needed until the three are right.
  4. Remove the Contempt modifier with a side-restricted annul or chaos.
  5. Exalt into any empty slot.
  6. Chaos the other side's two modifiers until satisfied (stop at one good
     one to gamble, or keep going for two).
  7. Last, the final liquid: radius on Time-Lost jewels, increased effect on
     the rest.
- Limit: does not work when the desecrated modifier wanted is an unusual one
  on the two-modifier side.

Source: Discord post 6, owner's paste, 2026-10-28

### Post 7

No craft: the chunk only points to video crafting guides.

Source: Discord post 7, owner's paste, 2026-10-28

### Post 8

- Item kind: boots (inferred from movement speed and Essence of Horror).
- Goal: movement speed, Runic Ward, both attributes, augment effect, with the
  chosen runes.
- Steps: start from a base with a fractured modifier and two sockets; Chaos
  Orb until an attribute lands; Sinistral Exaltation with an Exalted Orb for
  a prefix; Sinistral Crystallisation with Essence of Horror; exalt another
  prefix; socket a +1 rune; an alloy with Sinistral Crystallisation for Runic
  Ward; desecrate a suffix until the other attribute appears; exalt a last
  random prefix; socket the wanted runes.

Source: Discord post 8, owner's paste, 2026-10-28

### Post 9

- Item kind: gloves (inferred from Essence of Hysteria for critical damage,
  flat lightning to attacks and melee skill levels).
- Goal: critical damage, melee skill levels, attack speed, a desecrated
  modifier.
- Steps: exalt a suffix; Essence of Hysteria with Dextral Crystallisation;
  desecrate a prefix for a common, heavily weighted defensive modifier that
  blocks the prefix pool; Perfect Exalted Orb with Sinistral Exaltation; Omen
  of Light with an annul, then desecrate a suffix; then repeat perfect exalts
  and desecrations until attack speed lands. If the slammed prefixes are
  poor and lower level than the ones to keep, Omen of Whittling clears them.
  The poster warns that without a large budget it is mostly luck.

Source: Discord post 9, owner's paste, 2026-10-28

### Post 10

- Item kind: ring.
- Goal: three top-tier resistances and flat damage (the poster notes the
  asker's suffix needs may differ).
- Steps: Chaos Orb for the first top-tier resistance; Omen of Whittling or a
  Perfect Exalted Orb for the second; whittle for the third; whittle for the
  second top-tier flat damage; desecrate for the third. No other omens: brute
  force with whittling.

Source: Discord post 10, owner's paste, 2026-10-28

### Post 11

- Item kind: ring.
- Goal: flat attack damage prefixes with resistance suffixes.
- Steps: Essence of the Breach; Reaver Catalyst to 40% attack quality; Chaos
  Orb until the second flat attack modifier; desecrate or perfect-exalt the
  last flat; whittle the suffixes until resistances land. The poster warns
  rings get costly on bad luck.

Source: Discord post 11, owner's paste, 2026-10-28

### Post 12

- Item kind: weapon, caster (staff or wand) or physical (inferred from the
  alloys named).
- Goal: a budget route to a good weapon.
- Steps: Chaos Orb for a top-two tier of spell or physical damage; exalt a
  suffix; Dextral Crystallisation with Celestial Alloy; exalt another suffix
  (if it is cast speed, annul the suffix and retry); Dextral Crystallisation
  with Transcendent Alloy; then a side-restricted Perfect Exalted Orb on one
  side and a desecration on the other.

Source: Discord post 12, owner's paste, 2026-10-28

### Post 13

- Item kind: caster weapon or focus (inferred from cast speed by alloy).
- Goal: cast speed and a filled item.
- Steps: exalt a prefix; an alloy for cast speed with Sinistral
  Crystallisation; desecrate to block the mana modifier from rolling; Omen of
  Greater Exaltation with a Perfect Exalted Orb; Omen of Light, then desecrate
  the last slot.

Source: Discord post 13, owner's paste, 2026-10-28

### Post 14

- Item kind: not stated; resistance and intelligence suffixes with life,
  mana or hybrid energy-shield prefixes and a desecrated Spirit modifier (an
  amulet fits, inferred).
- Goal: top-tier resistances, top-tier prefixes, a desecrated Spirit modifier.
- Steps: annul down to one modifier and Chaos Orb for any top-tier
  resistance; Void Flux to make it chaos resistance; side-restricted Perfect
  Exalted Orb for another top-tier resistance; Blazing Flux to make that one
  fire; if a resistance misses, annul and restart from the right step;
  desecrate a suffix for top-tier intelligence or a resistance to block the
  suffix pool, with Echoes and Light as needed; two perfect prefix slams,
  whittling a miss (the second for life, mana or hybrid energy shield); last,
  Omen of Light and desecrate again for the Spirit modifier.

Source: Discord post 14, owner's paste, 2026-10-28

## Crafting principles from the guides

The practice the crafting guides of 2026-10-30 teach, beyond single
mechanics. They are players' advice, labelled as such; the helper's route
engine follows them where `docs/models/crafting-slots-spec.md` says so.

- **Isolation.** A random step becomes a sure one when everything but the
  wanted outcome is excluded before it is taken: a fractured modifier is
  never removed, a side omen rules out the other side, Whittling picks the
  lowest-level modifier, and a Minimum Modifier Level drops the low tiers.
  Set the item up so those exclusions leave one candidate, and the step
  cannot miss (label: community guide;
  https://mobalytics.gg/poe-2/guides/isolation-crafting and
  https://mobalytics.gg/poe-2/guides/fracturing-orbs, read 2026-10-30).
  The slot spec's "Certain removals first" rule is our use of it.
- **Gamble last.** The same guides order a craft so that its certain steps
  come first and the step that can still fail comes at the end, when
  nothing more depends on it (label: community guide;
  https://mobalytics.gg/poe-2/guides/isolation-crafting, read 2026-10-30).
- **Restart a weak magic start.** For a magic martial weapon, a damage
  prefix in its family's best or second-best tier is worth a Regal Orb or
  an essence; anything lower is worth a new base instead (label: community
  guide; https://mobalytics.gg/poe-2/guides/campaign-martial-weapon-crafting,
  read 2026-10-30).
- **Item-level breakpoints.** A tier only rolls on an item whose level
  reaches the tier's, so the target tiers set the base's minimum item
  level. The guide's examples: the top elemental resistance tier needs item
  level 82, and boots' top movement speed tier 82 and the second 70 (label:
  community guide; https://mobalytics.gg/poe-2/guides/crafting-basics-part-1,
  read 2026-10-30). The helper's shipped data, from poe2db's boots pages
  fetched 2026-10-28, has the top tier at 82 but the second (Cheetah's) at
  65 on every boots base, `prefix-increased-movement-speed`; the helper keeps
  the data's 65 (label: documented; poe2db, fetched 2026-10-28, against
  the guide read 2026-10-30). The codex agrees with the data on five
  breakpoints: movement speed's top tier at 82; the top fire, cold and
  lightning resistance tiers at 82; body armour's top chaos resistance tier
  at 81; a wand's top lightning spell level tier at 81; and a bow's top
  additional-arrow tier at 82. It gives movement speed's second tier as 70,
  like the other guide, where the data says 65, and the data's 65 stays
  (label: community guide;
  https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#breakpoints,
  read 2026-10-30). In 1.0 the wand breakpoint is gone with its tier: the top
  lightning spell level is +4, at level 75; the others are unchanged (label:
  documented; poe2db's class pages, for example https://poe2db.tw/us/Wands,
  fetched 2026-12-17).
  `apps/crafting-helper/crates/ch-data/tests/codex_breakpoints.rs` pins them
  against the data and the trade link's item-level floor.
- **Alchemy and the reforge fallback.** A magic start that went badly can be
  turned rare by an Orb of Alchemy for a second chance, and poor rares can
  be fed three at a time to the reforge bench for a new unidentified one
  (label: community guide; https://mobalytics.gg/poe-2/guides/ssf-crafting,
  read 2026-10-30). Neither is a helper route; see Orb of Alchemy and Out
  of scope.

## Gaps

Questions the poe2db pages did not answer. Each is open until someone reads
a better source or measures it in the game.

- **poe2wiki was not read.** Its crafting pages sit behind an Anubis bot wall
  that agents cannot pass; they need a browser. Reading them and filling the
  gaps below is the owner's to do (or a later workorder's), as an edit to
  this doc.
- **What 1.0 left open** (2026-12-17). The full list, with the check that
  would settle each point and what the helper does until then, is in
  [`patch-1-0.md`](patch-1-0.md#not-established).
- **What the game's patch 1.0.1 left open** (2026-12-24) is in
  [`patch-1-0-1.md`](patch-1-0-1.md#not-established) in the same form.
- **Affix limits** (answered 2026-10-29). A Magic item carries one prefix
  and one suffix, a Rare three and three: poe2db's Greater Orb of
  Augmentation page (https://poe2db.tw/us/Greater_Orb_of_Augmentation) gives
  a Magic item two modifiers, and maxroll's crafting overview
  (https://maxroll.gg/poe2/resources/path-of-exile-2-crafting-overview)
  gives the split. See Item basics.
- **Omen stacking and slot edge cases.** Whether Omen of Greater Exaltation
  with a Sinistral or Dextral Exaltation omen adds two modifiers of that
  side, whether Greater Exaltation needs two free slots, and whether an
  Exalted Orb lands on the open side when the other is full are not
  established (community guides or inference
  only). They are labelled, with their sources, in
  `docs/models/crafting-slots-spec.md`. That Whittling picks by modifier level
  was answered in the simulator on 2026-12-23 (see Omen of Whittling). That a
  fractured modifier is never
  removed is documented since 1.0 (https://poe2db.tw/us/Keywords, fetched
  2026-12-17).
- **Omen of Recombination**: listed with no effect text on poe2db. A
  community guide (2026-10-30) describes it as making a recombination
  Lucky; no GGG or poe2db text confirms it, so its entry stays not
  established. The codex
  (https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#caveats,
  read 2026-10-30) says 0.5 removed the omen, deleting the copies players
  held, and switched the Recombinators off for the Runes of Aldur league;
  if so, the question would not matter to a 0.5 craft (community guide;
  not established).
- **Crystallisation on alloys** (answered 2026-12-17). Alloys count: the 1.0
  omen text names them, and GGG calls that a change of description only.
- **Which essences are "corrupted".** The Crystallisation omens name them;
  the essence page does not label any. Essence of the Abyss is one (poe2db's
  Essence of the Abyss page, fetched 2026-10-30, gives its type).
  Answered in the simulator (2026-12-23): Hysteria, Delirium, Horror, Insanity
  and the Breach, the other single-tier ones then in the game, obey the omens
  too (see Omen of Sinistral Crystallisation). The two the game's patch 1.0.1
  added, Essence of the Sanguar and Bloodbound Essence, were not tried.
- **Essence of the Abyss** (answered 2026-12-21). The next desecration
  always replaces the mark with an unrevealed modifier of a higher tier
  (https://poe2db.tw/us/Keywords, 2026-12-17). The last open point, whether
  a Fracturing Orb can pick the mark and whether it counts towards the
  orb's four, is settled by the owner's simulator rule of 2026-12-21: the
  simulator picked it 46 times in 200, so it counts and may be picked
  (`abyss-mark-fracturable`; see Fracturing Orb).
  (Whether an alloy's modifier is the item's crafted one left this list on
  2026-10-30: the 0.5.0 patch notes settle it; see Alloys.)
- **Omen of Sanctification** (answered 2026-12-17). The game's keyword text
  gives the 78% to 122% multiplier and says most crafting stops working on
  the item (https://poe2db.tw/us/Keywords).
- **Forgemarks and Bloodmarks** (brought up to date 2026-12-23): how the
  game copies a Greater and a Perfect Forgemark (assumed), a Forgemark on a
  Rare item or on a desecrated or crafted modifier, and a Bloodmark of any
  vial but Rithva's; how the tooltip draws a mark; whether a swap currency's
  removal can take one; whether a Forgemark can be lost as the counted mark
  was; which modifier Omen of Whittling takes beside one; how marks forged
  together exclude each other; by what weights a Bloodforged modifier is
  picked; whether the amulet's two vials split its list in the game as they
  do in Craft of Exile 2; and whether the bench charges anything. An Upgrading Forgemark's fractured result left
  this list on 2026-12-22: the owner's sword shows it.
- **Homogenising omens**: what "the same type" matches (family, tag group).
- **Omen of Whittling**: a fractured modifier is never removed (label:
  documented; https://poe2db.tw/us/Keywords, fetched 2026-12-17). Answered in
  the simulator (2026-12-23; see Omen of Whittling): it picks by modifier
  level, a tie is broken at random, and a fractured lowest one is passed over
  for the next. Still open: whether a desecrated modifier can be its target,
  and what it takes beside a mark.
- **Divine Orb** on fractured and desecrated modifiers, answered in part:
  the codex
  (https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#fracture,
  read 2026-10-30) says a fractured modifier is left unchanged; desecrated
  modifiers are still open.
- **Hinekora's Lock**: whether a previewed result can be declined.
- **Mirror of Kalandra**: that a mirrored item is locked is long-standing
  knowledge, not stated on the page.
- **Shards**: how many combine into a whole orb.
- **Catalysts**: how quality scales the favoured modifiers' values. The
  quality one catalyst adds and Catalysing Exaltation's favour at 20% quality
  were answered in the simulator on 2026-12-23 (see Catalysts and Omen of
  Catalysing Exaltation); other catalysts, other item levels and the favour at
  other qualities were not counted. The caps, and the favour before that, are
  the codex's
  (https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#quality
  and its #omens section, read 2026-10-30): a 20% normal cap (50% on a
  Breach Ring, 65% with Genesis Tree nodes) and a favour of about five
  times at 20% quality and seven and a half at 40%. Those caps are from
  before 1.0: GGG's 1.0.0 notes cap an item's own quality at 50% (40%
  before), leaving out quality granted by another source
  (https://pathofexile2.com/community/post/683, read 2026-12-17). Whether
  the Genesis Tree's extra counts as the item's own quality was not read, so
  whether 65% still holds is not established.
- **Fluxes**: how a converted resistance's tier and value map onto the new
  element, except a Void Flux's tier on a cold resistance
  (`void-flux-cold-tiers`, the simulator's reading, 2026-12-21), and whether
  a flux's pick can fall on a fractured resistance
  beside one it can alter (a fractured one is left unchanged, the
  simulator's reading, 2026-12-21).
- **Desecration levels.** Gnawed bones are limited to item level 64, yet
  every equipment desecrated modifier on the page is level 65; whether the
  page lists only one tier per modifier is not established. The codex calls
  the Gnawed limit a modifier level in one section and an item level in
  another (see Desecration). On poe2db's pages (fetched 2026-12-24) no
  usable spawn weight is published for desecrated modifiers, jewels, six
  new classes (Tower Shields, Crest Shields, Targes, One Hand Swords,
  Two Hand Swords, Traps) and the body armours of all three
  attributes, nor for 267 tiers on the other equipment pages, which show
  the placeholder 1. The weights that remain, but the Daggers', are from
  before 1.0; whether
  they still hold is not established. Craft of Exile 2's data fills the
  1,330 placeholder tiers outside the jewels (Item basics, "Spawn
  weight"); where it has those weights from is not established, and the
  jewels and the desecrated modifiers still have none.
- **Altered Collarbone**: which modifiers are "otherworldly".
