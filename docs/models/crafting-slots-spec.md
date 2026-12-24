# Crafting slots: the mechanism behind state-ordered routes

This spec writes down, in our own words, how the crafting items the
Crafting Helper's state-ordered blueprints use change an item's modifier
slots, and the rules a route follows on them. The stdlib model
(`tools/crafting_helper/slot_model.py`) is built from this file alone, and
the engine (`ch-engine`) is held to the model through the shared case file
`apps/crafting-helper/crates/ch-engine/tests/items/slots/cases.json`, and
beside it `reveal-odds.json` (§ "Reveal odds"), `reroll-cases.json`
(§ "Chaos reroll"), `route-chance.json` (§ "Route chance and expected
uses"), `catalysing-cases.json` (§ "Catalysing Exaltation in state order"),
`marks-cases.json` (§ "Marks as recovery") and `last-resort-cases.json`
(§ "The last-resort mark" and § "A Bloodforged target"). Why the design is
shaped this way:
[ADR 0001](../adr/0001-crafting-helper-route-design.md).

A gap this spec does not answer is fixed here, with a label, before the
model or the engine guesses it.

## Labels and sources

Game: Path of Exile 2 1.0.1 (read 2026-12-24; before it 1.0.0c, read
2026-12-17 up to its Hotfix 3; the Conquerors of Wraeclast league). Every
fact below was read on public pages, each with its own date: GGG's patch
notes, poe2db's item pages and community guides, most on 2026-10-29 and
2026-10-30 for game version 0.5.5 (the Mobalytics guides as the owner copied
them, maxroll's crafting guide as issue #35 reviewed it), on 2026-12-17 what
1.0 changed, and on 2026-12-24 what 1.0.1 changed. A row with no source of
2026-12-17 or later was read before 1.0, and neither patch's notes name a
change to it; that is "not mentioned", not a check of the game. Every change
1.0 made, with its source, is in
[`patch-1-0.md`](../crafting-helper/patch-1-0.md), and every change 1.0.1
made in [`patch-1-0-1.md`](../crafting-helper/patch-1-0-1.md). Nothing here
comes from the game client, but for what two pastes of the owner's amulet
and three of the owner's sword showed on 2026-12-22 (the measured row
below). No page is copied; a row may quote short modifier lines of the game,
with their source and date, as `bloodforged-vial-split` does.

Accepted sources for a new fact, since 2026-12-17 (the owner's rule): GGG's
own sites (pathofexile2.com, pathofexile.com), poe2db, and Craft of Exile 2.
GGG wins a disagreement; where poe2db and Craft of Exile 2 differ, both are
recorded with the one used and why. No news site, wiki or community guide
is a source for a new fact; a fact that rests only on one keeps its label
until an accepted source or an in-game check confirms it. GGG's 1.0.1 post
did not load on 2026-12-24, so its notes are read in patchbot's copy,
compared with two others, and count as GGG's notes.

Since 2026-12-21 (the owner's rule), Craft of Exile 2 simulates the game's
behaviour closely enough that what it does is taken as confirmed game
behaviour: a simulator result wins over a community guide, and the routes
may act on it as on any other confirmed fact. GGG's own text still wins
over the simulator where the two disagree. A simulator fact keeps its own
label, because this project did not observe it in the game.

Each fact carries one label:

| Label | Means | From the research's label |
|---|---|---|
| measured | Observed in the game by this project, with the session named. | (none; the project's own.) No whole fact below is measured yet. Some links are, on two Magic items of the owner's, 2026-12-22. An amulet (two pastes, `ch-item/fixtures/real/amulets-magic-bloodmark-advanced.txt` and `amulets-magic-bloodforged-advanced.txt`) shows how a Bloodmark of Rithva's vial copies, that a Bloodmark needs no Rare item, and that forging it left a fractured suffix not marked crafted. A two hand sword (three pastes, `two-hand-swords-magic-upgrading-forgemark-advanced.txt`, `two-hand-swords-magic-forgemarks-advanced.txt` and `two-hand-swords-magic-forgemarks-forged-advanced.txt`, beside them) shows how a Forgemark of the bare wording and an Upgrading one copy (that the bare wording is the plain grade's is inferred, not measured: § "Marks as recovery", "Read back"), that they go on a Magic item, one on its prefix and one on its suffix, that a mark replaces the modifier whole, and what one forge made of both. How a Bloodmark, the bare and the Upgrading Forgemark copy is in no row (§ "Marks as recovery", "Read back"); what a Greater and a Perfect one are assumed to copy as is the row `forgemark-grade-wording`; the rest is in `bench-mark-limits`, `forge-marks-fractured`, `forgemark-ordinary-pool` and `forge-upgrading-one-tier`, whose rows say so in their text and keep their own label. |
| documented | Stated by GGG's patch notes or poe2db's item and keyword text (before 1.0, the wiki's copy of patch notes too). | `documented` |
| simulator | What Craft of Exile 2's simulator did, tried repeatedly with the number of tries given. Its full wording, in a fact, a document or the app, is exactly `simulator (Craft of Exile 2), not measured in game`. By the owner's rule of 2026-12-21 it counts as confirmed game behaviour; it still never becomes documented or measured without another source (measured means observed in the game by this project). | `simulator` |
| not established | Stated only by a community guide (named in the fact), inferred from other facts, or answered by no source. | `community` and `not established` |
| refuted | A claim an accepted source contradicts. The row is kept so its id and its history stay findable; no route relies on it, and no blueprint may name it in `relies_on`. | (none) |

A route may rely on a not-established or a simulator fact; when it does,
its blueprint names the fact's id in `relies_on`. `ch-blueprint` knows
exactly the ids of the rows labelled not established or simulator below,
and a test fails when the two lists differ. A later live session changes a
label to measured and names the session; it does not change the id.

## Facts

| id | label | fact | source |
|---|---|---|---|
| `magic-slots` | documented | A magic item holds at most one prefix and one suffix. | https://poe2db.tw/us/Greater_Orb_of_Augmentation, fetched 2026-10-29 |
| `rare-slots` | documented | A rare item holds at most three prefixes and three suffixes; an Exalted Orb cannot be used on a rare with six. | https://poe2db.tw/us/Greater_Exalted_Orb, fetched 2026-10-29 |
| `transmute-adds-one` | documented | An Orb of Transmutation (any grade) makes a normal item magic with one modifier. | https://poe2db.tw/us/Greater_Orb_of_Transmutation, fetched 2026-10-29 |
| `augment-adds-one` | documented | An Orb of Augmentation (any grade) adds one random modifier to a magic item with a free slot. | https://poe2db.tw/us/Greater_Orb_of_Augmentation, fetched 2026-10-29 |
| `exalt-adds-one` | documented | An Exalted Orb (any grade) adds one random modifier to a rare item. | https://poe2db.tw/us/Greater_Exalted_Orb, fetched 2026-10-29 |
| `regal-adds-one` | documented | A Regal Orb (any grade) makes a magic item rare and adds one random modifier, keeping the modifiers it had; Greater and Perfect Regal Orbs carry a Minimum Modifier Level of 35 and 50. | https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28 |
| `alchemy-four-modifiers` | documented | An Orb of Alchemy makes a normal or magic item rare with four random modifiers. | https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28 |
| `currency-min-level` | documented | Greater and Perfect Exalted Orbs add a modifier of level at least 35 and 50; Greater and Perfect Transmutation and Augmentation at least 44 and 70. A modifier family whose every tier the item can roll is below the minimum keeps its best such tier in the pool, so a Perfect Exalted Orb can still add it (poe2db's own exception to the minimum; Mobalytics' isolation guide relies on it for an amulet). Mobalytics' 0.3 crafting-changes guide gives the Greater Transmutation and Augmentation a minimum of 55; poe2db says 44, and 44 is kept. | https://poe2db.tw/us/Perfect_Exalted_Orb and https://poe2db.tw/us/Perfect_Orb_of_Augmentation, fetched 2026-10-29; https://poe2db.tw/us/Minimum_Modifier_Level, fetched 2026-10-28; https://mobalytics.gg/poe-2/guides/isolation-crafting and https://mobalytics.gg/poe-2/guides/0-3-crafting-changes, fetched 2026-10-30 |
| `greater-exaltation-adds-two` | documented | Omen of Greater Exaltation makes the next Exalted Orb add two random modifiers. | https://poe2db.tw/us/Omen_of_Greater_Exaltation, fetched 2026-10-29 |
| `side-exaltation` | documented | Omen of Sinistral (Dextral) Exaltation makes the next Exalted Orb add only a prefix (suffix). | https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `annulment-removes-one` | documented | An Orb of Annulment removes one random modifier from a magic or rare item. | https://poe2db.tw/us/Orb_of_Annulment, fetched 2026-10-29 |
| `side-annulment` | documented | Omen of Sinistral (Dextral) Annulment makes the next Orb of Annulment remove only a prefix (suffix). | https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `light-removes-desecrated` | documented | Omen of Light makes the next Orb of Annulment remove only a desecrated modifier. | https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `whittling-lowest` | documented | Omen of Whittling makes the next Chaos Orb remove the item's lowest-level modifier before it adds a random one. | https://poe2db.tw/us/Omen_of_Whittling, fetched 2026-10-29 |
| `omen-activation` | documented | An omen works while it is active in the inventory and is used up by the one currency its text names. | https://poe2db.tw/us/Omen_of_Greater_Exaltation and https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `essence-magic-to-rare` | documented | A Lesser, plain or Greater essence makes a magic item rare and adds its modifier; Perfect and corrupted essences work on a rare by replacing a modifier. | https://poe2db.tw/us/Essence, fetched 2026-10-29 |
| `one-crafted-one-desecrated` | documented | Since 0.5 an item has at most one crafted modifier (an essence's among them) and at most one desecrated modifier. Mobalytics' essences guide agrees: one essence modifier per item at a time. In 1.0 poe2db's keyword text states both limits: one crafted modifier, and no second desecration of an item that has a desecrated modifier. | https://poe2db.tw/us/Keywords, fetched 2026-12-17; https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-29; https://mobalytics.gg/poe-2/guides/essences, fetched 2026-10-30 |
| `alloy-counts-as-crafted` | documented | An alloy's modifier is the item's one crafted modifier: the 0.5.0 notes have alloys add crafted modifiers by replacing a modifier already on the item, and an item holds at most one crafted modifier. | https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-30 |
| `side-crystallisation` | documented | Omen of Sinistral (Dextral) Crystallisation makes the next alloy, Perfect essence or corrupted essence remove only a prefix (suffix). The 1.0 notes add alloys to the omens' text and call that a change of description only. Essence of the Abyss is a corrupted essence (poe2db's internal type for it), so both omens apply to it. | https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Omen, fetched 2026-12-17; https://poe2db.tw/us/Essence_of_the_Abyss and https://poe2db.tw/us/Essence, fetched 2026-10-30 |
| `hybrid-one-slot` | documented | A hybrid modifier, one modifier with two stat lines, takes one slot on its side like any other. A community guide adds that the plain tooltip folds its value into a matching single-stat line, so one shown line may be two modifiers summed (not measured here). | https://poe2db.tw/us/Boots_dex, fetched 2026-10-28 (a hybrid is listed as one modifier); https://mobalytics.gg/poe-2/guides/crafting-basics-part-1, fetched 2026-10-30 |
| `fracture-four-mods` | documented | A Fracturing Orb needs a rare item with at least four fracturable modifiers and no fractured modifier, and fractures one, picked at random. Before 1.0 any four modifiers were enough. | https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Fracturing_Orb, fetched 2026-12-17 |
| `breach-contempt-fractured-crafted` | documented | The modifier added by Essence of the Breach, by Potent Liquid Contempt and by Ancient Potent Liquid Contempt is both fractured and crafted (since 1.0). So it never leaves the item, it is the item's one crafted modifier for good (`one-crafted-one-desecrated`), and a Fracturing Orb no longer works on that item (`fracture-four-mods`). GGG's notes call Potent Liquid Contempt "Ancient Liquid Contempt"; poe2db's name is used. | https://pathofexile2.com/community/post/683, https://poe2db.tw/us/Essence and https://poe2db.tw/us/Liquid_Emotions, fetched 2026-12-17 |
| `flux-one-random` | documented | A Blazing, Chilling, Crackling or Void Flux converts one random matching resistance modifier to its own type; before 1.0 it converted every matching one. It can also no longer make several modifiers of one type, which is read here as: an item that already holds a resistance modifier of the flux's own type has nothing it can convert, whatever else it holds. That the flux is then refused is simulator (Craft of Exile 2), not measured in game: Blazing on fire and cold in 100 of 100 tries, Chilling and Crackling on cold and lightning in 200 of 200 each (Void with a chaos resistance was not tried). The sources say only "random": that two matching resistances are equally likely is simulator (Craft of Exile 2), not measured in game (100 and 100 of 200 tries, https://beta.craftofexile.com/?game=poe2). A flux leaves a fractured resistance unchanged: on a fractured cold resistance the simulator changed nothing in 20 of 20 tries and reported the craft a success (simulator (Craft of Exile 2), not measured in game; which flux, and whether another matching resistance was on the item, were not recorded). | https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17 |
| `void-flux-cold-tiers` | simulator | A Void Flux makes of a cold resistance a chaos resistance whose tier follows the cold one's: cold T8 becomes chaos T6, T7 chaos T5, T6 chaos T4, T5 and T4 chaos T3, T3 and T2 chaos T2, T1 chaos T1; 20 tries for each of the eight cold tiers, simulator (Craft of Exile 2), not measured in game. The tries were read by the site's tier index (its key's trailing number, higher is better: a static reading of the site), turned into the app's tiers (T1 best; cold resistance has eight tiers, T1 to T8 at levels 82, 71, 60, 50, 38, 26, 14 and 1, and chaos resistance six, T1 to T6 at levels 81, 68, 56, 44, 30 and 16, in every class that holds them, read in `apps/crafting-helper/data/classes/` 2026-12-21). That the two orders agree was read on the site on 2026-12-21: its cold rows are 8 and its chaos rows 6, with the app's levels and ranges, 0 mismatches in 66 lists. Not recorded: where the value falls inside the new tier, any other flux, and a Void Flux on fire or lightning (one cold T5 that became fire T5 has no recorded number of tries and is left out). | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data); its tier rows read 2026-12-21 |
| `desecrate-adds-unrevealed` | documented | A bone adds one unrevealed desecrated modifier to a rare; the Well of Souls reveals it as one of three offered modifiers. | https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-29 |
| `desecrate-no-free-slot` | documented | A desecration needs no free slot: on a full item it first removes a random modifier. | https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-29 |
| `mark-desecration-removes-mark` | documented | Desecrating an item that holds the Mark of the Abyssal Lord always removes the mark, and the unrevealed desecrated modifier that replaces it is of a higher tier. | https://poe2db.tw/us/Keywords, fetched 2026-12-17 |
| `side-necromancy` | documented | Omen of Sinistral (Dextral) Necromancy makes the next desecration add only a prefix (suffix). | https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `abyssal-echoes` | documented | Omen of Abyssal Echoes rerolls the offered modifiers once at the reveal. | https://poe2db.tw/us/Omen, fetched 2026-10-29 |
| `reveal-offers-base` | documented | A reveal may offer ordinary (non-desecrated) modifiers unless an omen guarantees a named one. | https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-29 |
| `armour-no-desecrated-prefix` | documented | Body armours, gloves, boots and helmets have no desecrated prefixes. | https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-29 |
| `homogenising-standard-only` | documented | The Homogenising Exaltation and Coronation omens stopped dropping in 0.4.0 and since 0.5 are on the Currency Exchange only in Standard. | https://www.pathofexile.com/forum/view-thread/3932540, fetched 2026-10-29 |
| `legacy-omens` | documented | Omen of Greater Annulment and the Sinistral and Dextral Coronation and Alchemy omens have been unobtainable since 0.3.0. The trade site's static item list of 2026-12-17 has an entry for none of the five (nor for Omen of Recombination), which fits but does not prove it: two ids that look like theirs still occur in the Currency Exchange's hourly data. | https://pathofexile2.wiki.fextralife.com/Patch_Notes_040, fetched 2026-10-29; https://www.pathofexile.com/api/trade2/data/static, fetched 2026-12-17 |
| `greater-with-side-omen` | not established | Omen of Greater Exaltation together with a Sinistral or Dextral Exaltation omen on one Exalted Orb adds two modifiers, both on that side (maxroll's crafting guide, the domistae codex and a Mobalytics omen guide say so; GGG publishes no stacking rule). | https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2 and https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html, fetched 2026-10-29 |
| `greater-needs-two-free` | not established | Omen of Greater Exaltation needs two free slots, on the restricted side when a side omen is active too (maxroll's crafting guide states the first half; no source states what happens with one). | https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2, fetched 2026-10-29 |
| `open-side-landing` | not established | An Exalted Orb or Orb of Augmentation with no side omen, on an item whose one side is full, adds to the other side (inferred from the slot limits; maxroll's crafting guide says a Sinistral exalt cannot add to three prefixes). | https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2, fetched 2026-10-29 |
| `whittling-mod-level` | simulator | The modifier Whittling takes is the one with the lowest modifier level (its required item level), not the lowest tier or value (until 2026-12-23 only the domistae codex and maxroll's crafting guide said so). Tried on 200 rings whose one lowest-level modifier was not their one worst-tier modifier: the lowest level went 197 times and the worst tier never; 3 tries were not readable as a single loss. In another 200 tries the lowest level went every time. What happens between equal levels is `whittling-tied-level`. simulator (Craft of Exile 2), not measured in game. | https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html, fetched 2026-10-29; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) |
| `whittling-skips-fractured` | simulator | When the lowest-level modifier is fractured, Whittling leaves it and takes the next lowest: 200 of 200. simulator (Craft of Exile 2), not measured in game. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) |
| `whittling-tied-level` | simulator | When modifiers tie for the lowest level, Whittling takes one of the tied at random: 102 and 97 of 200 on one item with two tied, 1 not readable. simulator (Craft of Exile 2), not measured in game. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) |
| `whittling-with-erasure` | simulator | Omen of Whittling and Omen of Sinistral or Dextral Erasure on one Chaos Orb both apply: the orb takes the lowest-level modifier of the omen's side. Tried on 2026-12-24 on rare Sapphire Rings with two prefixes and two suffixes whose lowest modifier of the omen's side was not the item's lowest, 200 tries each, a new ring each time: with the Sinistral omen the lowest prefix went 200 of 200 (and 200 of 200 more on one ring), with the Dextral one the lowest suffix 200 of 200. Controls on such rings: Whittling alone took the item's lowest 200 of 200, Sinistral Erasure alone took a prefix every time but the lowest one in only 90, and no omen took 94 prefixes and 106 suffixes. Before, on 2026-12-23, the lowest suffix went in 199 of the 199 readable tries of 200 with the Dextral omen. The added modifier is not held to the side (97 prefixes and 103 suffixes after Sinistral Erasure, 85 and 115 after the Dextral one). simulator (Craft of Exile 2), not measured in game. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) and 2026-12-24 (its 1.0.1.1 data) |
| `fractured-not-removed` | documented | A fractured modifier is permanent: nothing removes or alters it, so an Orb of Annulment or a Chaos Orb never takes it, Whittling included. That Whittling passes over a fractured lowest-level modifier to the next one is `whittling-skips-fractured`, a simulator result. | https://poe2db.tw/us/Keywords, fetched 2026-12-17; https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html and https://maxroll.gg/poe2/resources/path-of-exile-2-crafting-overview, fetched 2026-10-29 |
| `omens-active-before-use` | not established | A Necromancy omen must be active before the bone is used and Abyssal Echoes before the reveal (maxroll's Abyss and crafting guides). | https://maxroll.gg/poe2/resources/abyss, fetched 2026-10-29 |
| `necromancy-without-pool` | not established | What Sinistral Necromancy does on a class with no desecrated prefixes (body armour, gloves, boots, helmets): a reveal of ordinary prefixes, by the wiki's observation; no test of it by this project or a named tester is known. | https://poe2db.tw/us/Desecrated_Modifiers, fetched 2026-10-29; https://www.poe2wiki.net/wiki/Desecrated_modifier#Exclusive_desecrated_modifiers, reviewed 2026-10-31 (the owner's copy, issue #50) |
| `removal-equally-likely` | not established | Each modifier an Orb of Annulment may take is equally likely to go (poe2db says only "random"). | https://poe2db.tw/us/Orb_of_Annulment, fetched 2026-10-29 |
| `abyss-mark-unfracturable` | refuted | The claim was that the Mark of the Abyssal Lord, the modifier Essence of the Abyss adds, is never the one a Fracturing Orb picks (Mobalytics' SSF and Lightning Arrow crafting guides, before 1.0). The simulator contradicts it: it picked the mark in 46 of 200 tries on a rare with three other modifiers (simulator (Craft of Exile 2), not measured in game). GGG and poe2db do not say whether the mark is fracturable, so no GGG text outweighs the simulator here. By the owner's rule of 2026-12-21 the routes count the mark like any other modifier; see `abyss-mark-fracturable`. | https://mobalytics.gg/poe-2/guides/ssf-crafting and https://mobalytics.gg/poe-2/guides/lightning-arrow-crafting, fetched 2026-10-30; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `abyss-mark-fracturable` | simulator | The Mark of the Abyssal Lord is one of the modifiers a Fracturing Orb counts towards its four and may pick: on a rare with the mark and three other modifiers the orb could be used and fractured the mark in 46 of 200 tries, about one in four, each modifier as likely (simulator (Craft of Exile 2), not measured in game). So where the item holds the mark, the orb's odds are the targets over every modifier it may pick, the mark included. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `desecrated-unfracturable` | documented | A revealed desecrated modifier cannot be fractured, so a Fracturing Orb never picks it. GGG wins over the simulator here, which picked one in 52 of 200 tries. | https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Keywords, fetched 2026-12-17; https://mobalytics.gg/poe-2/guides/ssf-crafting, fetched 2026-10-30 |
| `unrevealed-unfracturable` | simulator | A Fracturing Orb never picks an unrevealed desecrated modifier: on a rare with three other modifiers it took one of those in all 200 tries (simulator (Craft of Exile 2), not measured in game). The documented rule names desecrated modifiers without saying whether an unrevealed one is meant. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `fracture-count-excludes-unfracturable` | not established | A modifier that cannot be fractured (a desecrated one, revealed or not) does not count towards the four a Fracturing Orb needs. That is GGG's "four fracturable modifiers" read literally. The simulator counts any four explicit modifiers instead, which contradicts that text, so it is not followed. | https://pathofexile2.com/community/post/683, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `full-desecration-same-side` | simulator | On an item whose side is full, a desecration with that side's Necromancy omen removes its random modifier from that side. On 2026-12-17 a bone with Sinistral Necromancy removed a prefix in every try: on three prefixes and one suffix (72, 67 and 61 of 200 over the three prefixes) and on three and three (58, 61 and 81 of 200). simulator (Craft of Exile 2), not measured in game. GGG and poe2db do not name the side; `desecrate-no-free-slot` and `side-necromancy` agree with it, and maxroll's rescue of a full rare relies on it. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data); https://poe2db.tw/us/Desecrated_Modifiers and https://poe2db.tw/us/Omen, fetched 2026-10-29; https://maxroll.gg/poe2/resources/how-to-craft-in-path-of-exile-2, reviewed 2026-10-30 (issue #35) |
| `essence-full-side-removal` | simulator | With no Crystallisation omen, when the side a swap currency's modifier belongs to is full, the modifier it removes comes from that side; when every modifier on that side is fractured, the currency is refused. Before 1.0 only Mobalytics' essences guide said so (the owner states it too, 2026-10-30). On 2026-12-17 the simulator removed only from the added modifier's side in every try: a prefix essence on three prefixes and one suffix (65, 64 and 71 of 200 over the three prefixes), on three and three (77, 60 and 63 of 200), a suffix essence on three and three (suffixes only); with the added side's three modifiers fractured it refused 200 of 200. simulator (Craft of Exile 2), not measured in game; GGG and poe2db say nothing of the side. In-game check 8 would make it measured. | https://mobalytics.gg/poe-2/guides/essences, fetched 2026-10-30; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `essence-takes-desecrated` | not established | An essence swap's removal (a Perfect or corrupted essence used on a rare) may take a revealed desecrated modifier on its side, as it may take an ordinary one; each modifier it may take is then equally likely (`removal-equally-likely`). This is the owner's account of 2026-12-18, of a Talisman whose prefixes were a fractured one, a revealed desecrated one and an ordinary one. No accepted source says either way: GGG's 1.0 notes and poe2db's item texts say only that the removal is random, and the simulator was not tried on it. The route chance follows both takes; the preview shows one (§ "The side-only recovery loop"). | the owner's account, 2026-12-18; https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17 |
| `crystallisation-special-essences` | simulator | Omen of Sinistral (Dextral) Crystallisation acts on Essence of Hysteria, Delirium, Horror, Insanity and the Breach as it does on a Perfect essence: the essence's removal is taken only from the omen's side. Tried on a rare with two prefixes and two suffixes, nothing crafted. Essence of Hysteria on a Sapphire Ring, 200 tries each: 107 prefixes and 93 suffixes went with no omen, 200 prefixes and no suffix with the Sinistral one, no prefix and 200 suffixes with the Dextral one. Delirium, Horror, Insanity and the Breach, 60 tries each on one class each: always 60 of 60 on the omen's side, and a mix with no omen; every Perfect essence, Essence of the Abyss and the 13 alloys gave the same. With the added modifier's side full, an omen for the other side is refused (Hysteria on three suffixes with the Sinistral one failed 100 of 100). What the omen's side may hold, tried on 2026-12-24 on a rare Sapphire Ring with one modifier on that side and two ordinary ones on the other, Essence of Hysteria and Swift Alloy, 200 tries each: a lone Forgemark (either side), a lone Bloodmark (a suffix) and a lone unrevealed desecrated modifier (either side) each went 200 of 200. Controls with Hysteria, 200 each: an ordinary modifier alone there went 200 of 200, and a fractured one alone there had the essence refused 200 of 200; with no omen the prefix or suffix Forgemark went 60 and 72 times, the Bloodmark 56, the unrevealed prefix or suffix 52 and 82, about one in three pooled for the unrevealed one, though its two sides (52 and 82 of 200) differ by more than chance usually gives; whether each is equally likely stays not established. simulator (Craft of Exile 2), not measured in game. The omens name "corrupted" essences, and poe2db's essence page labels none of these five so. Essence of the Sanguar and Bloodbound Essence, new in the game's patch 1.0.1 (2026-12-23), were not among the tries: that the omens act on them the same way is our reading of poe2db's page, which words them as it does Essence of Hysteria (they remove a random modifier from a rare weapon and add their own), not established. | https://poe2db.tw/us/Omen, fetched 2026-12-17; https://poe2db.tw/us/Essence, fetched 2026-10-30; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) and 2026-12-24 (its 1.0.1.1 data) |
| `lord-with-side-omen` | not established | A lord's omen (Omen of the Sovereign for Ulaman, the Liege for Amanamu, the Blackblooded for Kurgal) and a Sinistral or Dextral Necromancy omen used on one desecration both apply: the desecrated modifier is that lord's, on that side (the domistae codex; poe2db documents each omen alone, a lord's omen guaranteeing that lord's modifier on a weapon or jewellery desecration). | https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#tricks and https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#abyss, fetched 2026-10-30; https://poe2db.tw/us/Omen, fetched 2026-10-28 |
| `lord-omen-classes` | not established | The classes a lord's omen works on (poe2db names weapons and jewellery): the jawbone classes but Quivers, and Amulets and Rings. For One Hand Swords, Two Hand Swords, Daggers and Traps it is documented: GGG's notes for the game's patch 1.0.1, read in a copy, say the three lord omens now work on swords, traps and daggers. What stays our reading is Belts and Quivers: whether a Belt or a Quiver counts is not stated, so neither takes one (the owner's default, 2026-10-30). | https://poe2db.tw/us/Omen and https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes (a copy of GGG's notes), fetched 2026-12-24 |
| `catalysing-with-side-omen` | simulator | Omen of Catalysing Exaltation and a Sinistral or Dextral Exaltation omen used on one Exalted Orb both apply: the catalyst's favour and the side restriction. Tried with the Sinistral one at 20% life quality, 300 tries: all 300 landed on a prefix, and 118 of them were life modifiers. That is what the favour gives within the prefixes (39.4%), not the 11.5% without it; both percentages are computed, not counted, from the spawn weights shipped before the game's patch 1.0.1 data of 2026-12-24. The quality was gone after all 300, hit or miss. Tried again on 2026-12-24, 4,000 tries a side: with the Dextral one all 4,000 landed on a suffix and 1,763 were life modifiers (44.1%), with the Sinistral one 4,000 on a prefix and 1,482 (37.1%). The site's own weights of that day give 43.5% and 37.2% with the favour, 13.3% and 10.6% without (computed). Control, the Dextral one at 20% life quality without Omen of Catalysing Exaltation, 1,000 tries: 129 life modifiers, the quality kept. simulator (Craft of Exile 2), not measured in game. Before, only the domistae codex said that omens of different kinds stack. | https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html#omens, fetched 2026-10-30; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) and 2026-12-24 (its 1.0.1.1 data) |
| `catalysing-favour` | simulator | With Omen of Catalysing Exaltation at 20% catalyst quality, a modifier with the quality's tag has five times its spawn weight. On a rare ring with no modifiers, without against with: a plain Exalted Orb gave life 12.8% and 45.4%, and mana 17.1% and 51.0% (1,500 tries each); a Greater one gave life 10.1% and 35.5%, a Perfect one 6.4% and 25.8% (6,000 tries each), a weight factor of 4.9 and 5.1. The quality is gone after a hit and after a miss. The site's formula reads 1 + 0.2 for each point up to 20%, then 0.12 for each point above (7.4 times at 40%): that is a reading, and no other quality was counted. simulator (Craft of Exile 2), not measured in game. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) |
| `catalyst-quality-per-use` | simulator | The quality one catalyst adds falls as the item level rises. Flesh Catalysts from 0% to 20% on a ring, mean of 200 runs: 1.0 at item level 1, 2.0 at 20, 3.0 at 40, 7.0 at 60, 10.0 at 75, 16.8 at 82 and 16.9 at 100. At the top one adds 1%, and 2% about one time in five. Only these seven item levels and this one catalyst were counted. simulator (Craft of Exile 2), not measured in game. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-23 (its 1.0.0.5.2 data) |
| `family-excludes` | simulator | Two explicit modifiers that share any family name exclude each other, a prefix and a suffix included: a random add never brings a modifier sharing a family with one on the item. The family lists are poe2db's, used unchanged; the simulator's own lists matched them on 19 of 19 spot-checked modifiers across eight classes (one difference outside the check, a jewel liquid emotion), and its code applies the same any-shared-name rule. A Bloodforged result follows the rule too: the forge takes every mark off the item, then draws each result through the filter an Exalted Orb's add goes through, which drops a modifier, ordinary or Bloodforged, that shares a family with an explicit modifier then on the item. Its data gives the amulet's `+# to Level of all Warcry Skill Gems` and `+# to Level of all Melee Skills` one family, `IncreaseSocketedGemLevel`, as poe2db does. That part was read in the site's code and data on 2026-12-22, not counted. simulator (Craft of Exile 2), not measured in game. | https://poe2db.tw/us/Boots_dex, fetched 2026-10-28; https://poe2db.tw/us/Amulets, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 and 2026-12-22 (its 1.0.0.5.2 data) |
| `chaos-replacement-family` | simulator | The modifier a Chaos Orb adds may be of the family of the modifier it removed, and is never of a family still on the item after the removal. On boots with four modifiers the removal varied over all four and the new modifier avoided the families that stayed; on a rare with one fractured and one other modifier the other was removed in 200 of 200 tries, and in 2 of them the same modifier came back. simulator (Craft of Exile 2), not measured in game. GGG and poe2db say only that it removes a random modifier and adds a random one. | https://poe2db.tw/us/Chaos_Orb, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `chaos-replacement-side` | not established | The modifier a Chaos Orb adds may land on either side that has a free slot once the removal is made, like an Exalted Orb's add. No source states the side; the simulator's tries were not counted by side, so this is inferred from `exalt-adds-one` and `open-side-landing`. | https://poe2db.tw/us/Chaos_Orb, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `chaos-only-fractured-adds` | simulator | On a rare whose only modifier is fractured, a Chaos Orb adds one modifier and removes none: on boots it did so in 200 of 200 tries (simulator (Craft of Exile 2), not measured in game). It never removes the fractured one (`fractured-not-removed`), and where the add lands is `chaos-replacement-side`'s. The tester then took it for something the site alone does; by the owner's rule of 2026-12-21 the simulator's answer stands. Not tried: an item with two or more modifiers, all fractured; any class but boots; and which Chaos Orb grade the tries used is not recorded. The helper applies the rule to every class and to every grade (a Greater or Perfect Chaos Orb still keeps its Minimum Modifier Level), on this one record. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `swap-family-refused` | simulator | A swap currency (a Perfect or corrupted essence, an alloy or a liquid emotion: it removes a random modifier and adds a known one) is refused while the item holds a modifier sharing a family with the one it adds, at any tier, and the item stays unchanged; nothing is removed to make room. Tried over thirty such cases on 2026-12-17: Essence of Hysteria on eight classes, five Perfect essences, Delirium, Horror, Insanity, the Abyss (its mark on either side), the Breach, seven alloys and a liquid emotion, 100 to 400 tries each, refused in every try, with controls without the family where the removal varied over every modifier. The same when the conflicting modifier is fractured, and when it is on the side a Crystallisation omen excludes. The site's own code drops the candidate before any removal. Perfect Essence of the Infinite, which has three outcomes, was not refused. simulator (Craft of Exile 2), not measured in game. GGG's 1.0 notes and poe2db's item texts say only "remove a random modifier, then add one", which does not contradict the refusal, so by the owner's rule of 2026-12-21 the simulator's answer stands; in-game checks 4 and 5 would make it measured. Essence of the Sanguar and Bloodbound Essence, new in the game's patch 1.0.1 (2026-12-23), were not among the tries: that they are refused the same way is our reading of poe2db's text, worded as Essence of Hysteria's, not established. In the data one other modifier has their family: the Daggers' Bloodforged `Ambushing Hits inflict Corrupted Blood equal to #% of Damage`, so on a dagger this reading decides whether Bloodbound Essence is refused beside it. | https://pathofexile2.com/community/post/683 and https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `crafted-second-refused` | simulator | A second crafted currency (a Perfect or corrupted essence, an alloy, a liquid emotion) on an item that already has a crafted modifier is refused, and the first crafted modifier stays, even when it is fractured: 200 of 200 tries each for Essence of Hysteria and Mystic Alloy after Essence of Horror. The limit of one is documented (`one-crafted-one-desecrated`); refusal rather than replacement is simulator (Craft of Exile 2), not measured in game. In-game check 6 would make it measured. | https://poe2db.tw/us/Keywords, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `fracture-equally-likely` | simulator | A Fracturing Orb picks each modifier it can fracture with equal chance: on a rare with four modifiers its 200 tries fell 50, 51, 44 and 55. simulator (Craft of Exile 2), not measured in game; GGG and poe2db say "random". | https://poe2db.tw/us/Fracturing_Orb, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `fracture-any-class` | simulator | No item class the helper covers is unfracturable: the simulator offers the Fracturing Orb on every equipment class and every jewel (it does not offer it on charms, flasks, relics or strongboxes, which the helper does not cover). simulator (Craft of Exile 2), not measured in game; no GGG or poe2db text names an exception. | https://poe2db.tw/us/Fracturing_Orb, fetched 2026-12-17; https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-17 (its 1.0.0.5.2 data) |
| `bench-mark-frees-place` | simulator | Putting a Forgemark or Bloodmark in place of the item's desecrated modifier, revealed or not, or of its crafted modifier, frees that place at once, before the item is forged: the item no longer counts as desecrated, or as holding a crafted modifier, and can be desecrated, or take a crafted currency, again. simulator (Craft of Exile 2), not measured in game; the number of tries is not recorded. The owner's account of 2026-12-22 says the same. | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data) |
| `bench-mark-fills-slot` | simulator | A Forgemark or Bloodmark fills the prefix or suffix slot of the modifier it replaced, on that modifier's side: an Exalted Orb added nothing to an item holding six marks, which shows that the slots are taken and no more. It carries no modifier family; how the simulator showed that is not recorded. simulator (Craft of Exile 2), not measured in game; the number of tries is not recorded. | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data) |
| `bench-mark-removable` | simulator | A Forgemark or Bloodmark can be lost before the item is forged. On an item with one mark and three modifiers an Orb of Annulment took the mark in 48 of 200 tries and a Chaos Orb in 53 of 200; a bone on a full item with one mark among six took it in 28 of 200. simulator (Craft of Exile 2), not measured in game. Which kind of mark the tries used is not recorded; the counts are taken to hold for a Bloodmark and, since 1.0.5, for a Forgemark too, which is an assumption. The counts fit one chance in four (50 of 200) and in six (33 of 200), which is `removal-equally-likely`, itself not established. | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data) |
| `bench-mark-unfracturable` | simulator | A Fracturing Orb never picks a Forgemark or Bloodmark: 0 of 200 tries, simulator (Craft of Exile 2), not measured in game. Which kind of mark the tries used is not recorded; the count is taken to hold for both. The simulator does count the mark towards the four modifiers the orb needs. The helper does not: GGG's text asks four fracturable modifiers, which wins over the simulator as it does in `fracture-count-excludes-unfracturable`, and the owner decided it so for a mark on 2026-12-22. | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data); https://pathofexile2.com/community/post/683, fetched 2026-12-17 |
| `forge-marks-fractured` | simulator | Forging the item at the Forgemaster's Bench turns every Forgemark and Bloodmark on it at once into a finished modifier, on the mark's side, fractured and not crafted: 600 of 600 marks, simulator (Craft of Exile 2), not measured in game. Which kind of mark those were is not recorded; the count is taken to hold for both. Two forges are measured, both of 2026-12-22: the owner's Magic amulet, whose Bloodmark came out as one fractured suffix, not marked crafted, and the owner's Magic two hand sword, whose Forgemark of the bare wording (its prefix; that it is the plain grade's is inferred, not measured: § "Marks as recovery", "Read back") and Upgrading Forgemark (its suffix) both came out of one forge as fractured modifiers, each on its own side, not marked crafted. The item then holds a fractured modifier, so nothing on it can be marked again (`bench-mark-limits`). | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data) |
| `forgemark-ordinary-pool` | simulator | A forged Forgemark becomes a modifier of the ordinary pool of its side, by that pool's ordinary weights, at or above the mark's minimum modifier level (none for a plain Forgemark, 35 for Greater, 50 for Perfect). That the weights are the ordinary ones was read in the site's code, not counted. Tried: a Perfect Forgemark never gave a modifier below level 50 (the number of tries is not recorded), and the replaced modifier's own group came back in 33 of 200. simulator (Craft of Exile 2), not measured in game. The three levels are documented, and so is that the result is random. Seen once in the game: the Forgemark of the bare wording on the owner's sword of 2026-12-22 (that it is the plain grade's is inferred, not measured: § "Marks as recovery", "Read back") became a fire damage prefix, of another family than the physical one it had replaced, which shows an ordinary modifier and nothing of the weights. An Upgrading Forgemark is not one of these (`forge-upgrading-one-tier`). | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data); https://poe2db.tw/us/Keywords, fetched 2026-12-17 |
| `bench-mark-limits` | simulator | An item with a fractured modifier takes no Forgemark or Bloodmark, and an item holds at most one Bloodmark (both documented, poe2db's keyword text). A Bloodmark replaces a suffix (documented, poe2db's item text). The plain Forgemark currencies for weapons, quivers, armour, belts, amulets and rings work up to item level 64 and a Bloodmark from item level 65, and Forgemarks and one Bloodmark can sit together: simulator (Craft of Exile 2), not measured in game; the number of tries is not recorded. The limit of 64 is read as the plain grade's only, because the simulator's own tries used the Perfect grade at item level 79. Measured, on the owner's items of 2026-12-22: neither kind needs a Rare item (the amulet and the sword are Magic), a Forgemark goes on a prefix or on a suffix, and two Forgemarks of different kinds sit together. Not measured: a Forgemark on a Rare item, or on a desecrated or crafted modifier. | https://beta.craftofexile.com/?game=poe2, fetched 2026-12-22 (its 1.0.0.5.2 data); https://poe2db.tw/us/Keywords and https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17 |
| `forgemark-grade-wording` | not established | A Greater and a Perfect Forgemark copy as `Greater Forgemark — Unscalable Value` and `Perfect Forgemark — Unscalable Value`, under the same empty-named header as the bare `Forgemark` and the Upgrading one. Assumed, not measured: the owner's decision of 2026-12-22. The words are the ones Craft of Exile 2's importer reads; two of its four, the bare `Forgemark` and `Upgrading Forgemark`, are confirmed as the game's by the owner's sword (that the bare one is the plain grade's is inferred, not measured), and its word for a Bloodmark was wrong. A line in any other wording is an unknown mark, never a grade; a higher grade that copied as the bare `Forgemark` would be read as plain at item level 64 or below or on a Jewel, never as an unknown mark; above item level 64 on any other class a bare `Forgemark` has an unknown grade, since the plain grade's currency does not work there (§ "Marks as recovery", "Read back"). | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-22 (its 1.0.0.5.2 data) |
| `forge-upgrading-one-tier` | documented | A forged Upgrading Forgemark becomes the modifier it replaced, one tier higher; it is not random. Seen once in the game: the suffix of the owner's sword of 2026-12-22 was tier 3 before the mark (the owner's account) and came out at tier 2 (its paste). That the result is fractured rests on that paste, not on the keyword text. That tier has modifier level 30 in poe2db's data, above the sword's item level 24, so the result was not held to the item level: seen once, documented nowhere. The copied text of the mark does not say which modifier it stands for (measured, the same sword). | https://poe2db.tw/us/Keywords, fetched 2026-12-17 |
| `bloodforged-pool` | documented | A forged Bloodmark becomes one of the Bloodforged modifiers of the item's class. poe2db's class pages list them apart from the ordinary ones: 194 rows on the pages of 26 classes, every one a suffix named `of Blood` at modifier level 65, with no tiers. The list differs by attribute variant on body armours. Only Quivers and Jewels have none; the rows of Bucklers, Crest Shields, Foci, Sceptres, Targes and Tower Shields came with the game's patch 1.0.1. No weight is known: every row holds the placeholder poe2db writes where it has none. | https://poe2db.tw/us/Amulets and the other class pages `apps/crafting-helper/data/classes/` names in `pages`, fetched 2026-12-24; https://poe2db.tw/us/Keywords, fetched 2026-12-17 |
| `bloodforged-vial-split` | simulator | On an amulet, which takes two vials, the vial decides which of the nine Bloodforged modifiers can come. From the Bloodvial of Rithva only: `Warcries inflict Blind` and `+# to Level of all Warcry Skill Gems`. From the Bloodvial of Sevira only: `Opening Blows Leech #% of Physical Attack Damage as Life` and `Gain # Darkness on Hit with Chaos Skills`. From either: the five that grant Unleash, Impurity, Spellslinger, Sigil of Power and Blood Ground. So each vial may give 7 of the 9. 2026-12-22, 1,000 forges per vial from one marked amulet, simulator (Craft of Exile 2), not measured in game. The counts are not odds: the site gives all nine the same placeholder weight, and Unleash came about twice as often as each other for no reason found. poe2db's faction tags agree on six and name one vial for the other three (Spellslinger and Sigil of Power for Rithva, Blood Ground for Sevira); the simulator wins, and the vial the tags name can give the modifier by both. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-22 (its 1.0.0.5.2 data) |
| `swap-removal-takes-mark` | not established | The removal a swap currency makes (a Perfect or corrupted essence, an alloy, a liquid emotion) may take a Forgemark or Bloodmark. It is counted, as an unrevealed modifier is: the mark is one of the modifiers the removal may take, each equally likely (`removal-equally-likely`). Since 2026-12-24 the simulator agrees for Essence of Hysteria and Swift Alloy on a ring: beside two ordinary modifiers and with no omen, Hysteria took a Forgemark in 60 and 72 of 200 tries and a Bloodmark in 56 of 200, and both took the mark 200 of 200 where a Crystallisation omen left them only that (`crystallisation-special-essences` has the controls; simulator (Craft of Exile 2), not measured in game). A Perfect essence and a liquid emotion were not tried. The label is still the one from before that try, as is the wording on the steps. | https://beta.craftofexile.com/?game=poe2, reviewed 2026-12-24 (its 1.0.1.1 data); https://poe2db.tw/us/Stackable_Currency, fetched 2026-12-17 |
| `whittling-beside-mark` | not established | Which modifier Omen of Whittling's Chaos Orb takes on an item that holds a Forgemark or Bloodmark. The omen takes the lowest-level modifier (`whittling-lowest`), and a mark's modifier level is not known, so a whittle is never certain beside one and the routes do not take it there. | https://poe2db.tw/us/Omen_of_Whittling, fetched 2026-10-29 |
| `rare-jewel-two-two` | not established | A rare jewel holds at most two prefixes and two suffixes (the owner's default of 2026-10-29, which `ch-data`'s affix limits carry). poe2db's 1.0 keyword text gives three and three for a rare and names no exception. In-game check 7 settles it. | https://poe2db.tw/us/Keywords, fetched 2026-12-17 |
| `jawbone-new-weapons` | documented | A Preserved, Ancient or Gnawed Jawbone desecrates One Hand Swords, Two Hand Swords, Daggers and Traps as it does the other weapon classes. poe2db's text says a jawbone desecrates a rare weapon or quiver and names no class; GGG's 1.0.0c notes count Traps as martial weapons. GGG's notes for the game's patch 1.0.1, read in a copy, say the three lord omens now work on swords, traps and daggers; by poe2db's text those omens act only on a desecration, so these classes can be desecrated. Until that patch this was not established and the routes took it on the owner's decision of 2026-12-19; no desecration on these four classes has been seen in the game. | https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes (a copy of GGG's notes; GGG's own post did not load), https://poe2db.tw/us/Stackable_Currency and https://poe2db.tw/us/Omen, fetched 2026-12-24; https://pathofexile2.com/community/post/12865, fetched 2026-12-17 |
| `alchemy-two-two` | not established | An Orb of Alchemy on a normal item leaves two prefixes and two suffixes. The game picks the four modifiers by spawn weight, and no source states how they fall between the two sides; the routes take two a side. What an Orb of Alchemy keeps on a magic item is not stated either, so the routes do not use it there. The in-game check in `patch-1-0.md` § "Not established" settles the split. | https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28 |
| `reveal-exclusive-row` | not established | While the item's class has an exclusive (desecrated-section) modifier on the revealed side at the item's level, at least one of the three offered options is such an exclusive modifier; sometimes two or three are (the wiki's observation; ExileDesk's count of 563 ring reveals found one in about 85%, two in about 14%, three in about 1%). | https://www.poe2wiki.net/wiki/Desecrated_modifier#Exclusive_desecrated_modifiers, reviewed 2026-10-31 (the owner's copy, issue #50); https://exiledesk.com/en/blog/desecration-weights/, fetched 2026-10-31 (the 563-ring count) |
| `reveal-ordinary-exalt-weights` | not established | The offered options that are not exclusive are drawn the way an Exalted Orb draws, by spawn weight over the side's ordinary pool (the wiki's observation and a second tester's numbers in issue #50); whether the draws can repeat is not stated, and the estimate takes them as independent draws that leave exclusive modifiers out. | https://www.poe2wiki.net/wiki/Desecrated_modifier#Exclusive_desecrated_modifiers, reviewed 2026-10-31 (the owner's copy, issue #50); https://github.com/S-Borkowski/ExilePact2/issues/50, reviewed 2026-10-31 (the second tester's numbers) |
| `exclusive-weights-unknown` | not established | The weights among a class's exclusive modifiers are not published and are uneven (ExileDesk's ring count ranges from about 19% to about 1% of offers; poe2db's weight of 1 for each is a placeholder); the estimate takes them as equal. | https://exiledesk.com/en/blog/desecration-weights/, fetched 2026-10-31; https://www.poe2wiki.net/wiki/Desecrated_modifier#Exclusive_desecrated_modifiers, reviewed 2026-10-31 (the owner's copy, issue #50) |
| `ancient-bone-reveal-level` | not established | An Ancient bone's Minimum Modifier Level of 40 carries to the options the Well of Souls offers for the modifier that bone added: each ordinary option is drawn at level 40 or above, as a currency with that minimum draws (`currency-min-level`, its exception for a family whose every reachable tier is below it included). That the Ancient Jawbone, Rib and Collarbone carry the minimum of 40 is documented (poe2db's item text); what a minimum does to a draw is `currency-min-level`; that the bone's minimum reaches the reveal's options at all has no source and no in-game count. The estimate takes it on the owner's decision of 2026-12-20; the in-game check in `patch-1-0.md` § "Not established" settles it. | the owner's decision, 2026-12-20; https://poe2db.tw/us/Stackable_Currency, fetched 2026-10-28 |

### Which blueprint relies on which not-established fact

The simulator rows are listed here too: a simulator result counts as
confirmed game behaviour by the owner's rule of 2026-12-21, but this
project has not observed it in the game, so a route that rests on one
names it. A documented fact needs no naming, so `fractured-not-removed`
and `desecrated-unfracturable` left this table with 1.0, and
`jawbone-new-weapons` with the game's patch 1.0.1. A blueprint that 1.0
made impossible is retired from the app
([`blueprints.md`](../crafting-helper/blueprints.md) says which); a row that
still names it then describes its retired file.

| Fact | Relied on by | Where |
|---|---|---|
| `greater-with-side-omen` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | The side slam (and `close-a-side`'s close) resolves `greater-omen` beside `side-omen`; `weapons-physical-generic`'s two suffixes come from Greater with Dextral Exaltation. The two chaos reroll blueprints end with the same side slam. |
| `greater-needs-two-free` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic`, `body-armours-single-prefix`, `chaos-reroll`, `chaos-reroll-fracture-first` | `greater-omen` resolves only where two slots are free; the two listed blueprints name Omen of Greater Exaltation where two are. |
| `open-side-landing` | `close-a-side`, `magic-augment-essence`, `body-armours-single-prefix`, `weapons-physical-generic`, `amulets-resist-spirit`, `boots-runic-ward`, `caster-cast-speed`, `essence-desecrate-double-slam`, `fracture-first`, `gloves-crit-melee`, `jewellery-catalyst-exalt`, `rare-clean-then-slam`, `rings-flat-attack`, `chaos-reroll`, `chaos-reroll-fracture-first` | `close-a-side`'s slam on the one open side has no side omen; `magic-augment-essence`'s augment lands on the magic item's free side; `body-armours-single-prefix`'s Greater exalt with no side omen adds its two prefixes because the suffixes are full; `weapons-physical-generic`'s augment lands on the magic weapon's free side. Every blueprint whose Exalted Orb action carries a side Exaltation omen (`amulets-resist-spirit`, `boots-runic-ward`, `caster-cast-speed`, `essence-desecrate-double-slam`, `fracture-first`, `gloves-crit-melee`, `jewellery-catalyst-exalt`, `rare-clean-then-slam`, `rings-flat-attack`, the two chaos reroll blueprints, and `close-a-side`, `magic-augment-essence` and `weapons-physical-generic` beside them) leaves that omen out while the other side has no free slot (§ "A side Exaltation omen with the other side full"), so the exalt lands on the open side by this fact (added 2026-10-31, issue #42). |
| `whittling-mod-level` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `chaos-reroll`, `chaos-reroll-fracture-first` | The removal step's whittle alternative is certain only by this reading of "lowest level". |
| `whittling-skips-fractured` | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam` | A whittle, with an Erasure omen or without, is certain of the lowest modifier that is not fractured, a fractured one below it or not (§ "Removals"). |
| `whittling-tied-level` | none | No route takes a whittle at a tie, so nothing rests on it. |
| `whittling-with-erasure` | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam` | The removal step's second whittle is certain only because the Erasure omen keeps it to its side's lowest level (§ "Removals"). |
| `omens-active-before-use` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `fracture-first`, `weapons-physical-generic`, `body-armours-single-prefix`, `full-rare-desecration-rescue`, `fractured-essence-swap`, `jewellery-catalyst-exalt`, `chaos-reroll`, `chaos-reroll-fracture-first` | The desecrations' Necromancy omen and the reveals' Abyssal Echoes; the last-target desecration (§ "The last-target desecration") brings them to the three blueprints that had none, and to the two chaos reroll blueprints. `jewellery-catalyst-exalt`'s Catalysing and side omens are active before each slam. |
| `necromancy-without-pool` | `essence-desecrate-double-slam`, `full-rare-desecration-rescue` | Desecrating for an ordinary prefix target on an armour class. |
| `removal-equally-likely` | `full-rare-desecration-rescue`, `fractured-essence-swap`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | The odds shown for an uncertain removal assume it, and so do the rescue's odds of keeping its targets on a full side and the essence swap's chance that an unrevealed modifier survives, and the route chance that follows the swap's take of a target (§ "The side-only recovery loop"). The chaos reroll's removals down to one modifier and its safe swap show the chance of losing a target by it, and a removal whose possible takes leave different things behind splits into outcomes by it, which decides how often the safe swap is reached (§ "Safe swaps"). Since 1.0.2 every state-ordered blueprint but `fractured-essence-swap` carries the safe swap, and the six others split the removals before it into outcomes by the same fact, though they take it only where its removal is certain (§ "Safe swaps"). |
| `abyss-mark-fracturable` | `fracture-first`, `chaos-reroll-fracture-first` | The mark counts towards the Fracturing Orb's four modifiers and is in the pool the orb's odds are over. |
| `unrevealed-unfracturable` | `fracture-first`, `chaos-reroll-fracture-first` | The Fracturing Orb's odds leave an unrevealed desecrated modifier out. |
| `fracture-count-excludes-unfracturable` | `fracture-first`, `chaos-reroll-fracture-first` | The Fracturing Orb's step asks four modifiers that can be fractured: a desecrated one, revealed or not, is not counted. |
| `full-desecration-same-side` | `full-rare-desecration-rescue` | The rescue desecrates a full side; its random removal is taken from that side. |
| `essence-full-side-removal` | `fractured-essence-swap`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | A swap's removal side with no Crystallisation omen (§ "What each crafting item does to the slots"): `fractured-essence-swap`'s Essence of Hysteria removes from its modifier's full side, and so does a safe swap (§ "Safe swaps"), on every blueprint that carries one. |
| `essence-takes-desecrated` | `fractured-essence-swap` | Its essence swap's removal on a side that holds a revealed desecrated non-target beside another non-target: the route chance follows both takes, each equally likely, so on the owner's Talisman the take of the desecrated modifier fills the prefix side again and the route annuls a prefix before it desecrates (§ "The side-only recovery loop"). |
| `crystallisation-special-essences` | `fractured-essence-swap`, `gloves-crit-melee`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | A safe swap goes with a Crystallisation omen where only the omen makes its removal certain (§ "Safe swaps"), and in the shipped data its currency there is Essence of Hysteria for an ordinary target, or, since 1.0.7, the special essence whose own modifier is the target (Essence of Horror, say). `fractured-essence-swap`'s `essence-crystallised` step adds a lost essence modifier back with the essence and the safe side's Crystallisation omen, and lists Essence of Hysteria and Essence of Horror beside the Perfect essences (§ "The side-only recovery loop"); `gloves-crit-melee`'s `hysteria` step uses Omen of Dextral Crystallisation with Essence of Hysteria. A Perfect essence's step rests on `side-crystallisation`, documented. |
| `lord-with-side-omen` | `amulets-resist-spirit`, `caster-cast-speed`, `close-a-side`, `essence-desecrate-double-slam`, `fracture-first`, `fractured-essence-swap`, `full-rare-desecration-rescue`, `magic-augment-essence`, `rare-clean-then-slam`, `rings-resist-whittle`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | Each desecration that carries `side-omen` also carries `lord-omen` (§ "`lord-omen`"): for one lord's desecrated target it names that lord's omen beside the Necromancy omen. The plain bone `rings-resist-whittle` and `essence-desecrate-double-slam` fall back to when the Necromancy omen is blocked carries `lord-omen` alone, so it names the lord's omen alone (added 2026-10-30). |
| `lord-omen-classes` | `amulets-resist-spirit`, `caster-cast-speed`, `close-a-side`, `essence-desecrate-double-slam`, `fracture-first`, `fractured-essence-swap`, `full-rare-desecration-rescue`, `magic-augment-essence`, `rare-clean-then-slam`, `rings-resist-whittle`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | `lord-omen` resolves only on the lord classes; on the blueprints' armour classes, Belts and Quivers it resolves to nothing. |
| `catalysing-with-side-omen` | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `jewellery-catalyst-exalt` | Each slam names Omen of Catalysing Exaltation beside the side's Exaltation omen; the six general routes since 1.0.7 (§ "Catalysing Exaltation in state order"). |
| `catalysing-favour` | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `jewellery-catalyst-exalt` | A slam with Omen of Catalysing Exaltation counts every modifier with its catalyst's tag five times, in its odds and in the route chance (§ "Catalysing Exaltation in state order"). |
| `catalyst-quality-per-use` | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `jewellery-catalyst-exalt`, `magic-augment-essence`, `rare-clean-then-slam` | One such slam spends the average number of catalysts from 0% to 20% quality at the item's level (§ "Catalysing Exaltation in state order"). |
| `family-excludes` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | The Chaos Orb's replacement and a fractured non-target's family (§ "Chaos reroll"), and the conflict a swap meets (§ "Swap currency and modifier conflicts"), are read by this rule; the six blueprints beside the chaos reroll read it for their safe swap's conflict, and since 1.0.2 `rare-clean-then-slam` and `close-a-side` for their plain Chaos Orb's add as well (§ "Regal, Alchemy and Chaos in state order"). Every one of them but `chaos-reroll-fracture-first` also reads by it whether a mark can become a missing target, a Bloodforged one included (§ "The last-resort mark" and § "A Bloodforged target"). |
| `chaos-replacement-family` | `chaos-reroll`, `chaos-reroll-fracture-first`, `rare-clean-then-slam`, `close-a-side` | The reroll counts a target of the removed modifier's family, its own lower tier included, as one the Chaos Orb can add, and leaves out the families that stay; since 1.0.2 the plain Chaos Orb step of `rare-clean-then-slam` and `close-a-side` does the same for each modifier its removal may take (§ "Regal, Alchemy and Chaos in state order"). |
| `chaos-replacement-side` | `chaos-reroll`, `chaos-reroll-fracture-first`, `rare-clean-then-slam`, `close-a-side` | The reroll counts a target on either side with a free slot once the removal is made; since 1.0.2 the plain Chaos Orb step of `rare-clean-then-slam` and `close-a-side` counts one only where its side has that free slot whichever modifier the removal takes. |
| `chaos-only-fractured-adds` | `close-a-side`, `rare-clean-then-slam` | Since 1.0.3 the plain Chaos Orb step fits a rare whose only modifier is fractured, adds a target on a side with a free slot and removes nothing, and its odds are the add's alone (§ "Regal, Alchemy and Chaos in state order"). |
| `void-flux-cold-tiers` | `close-a-side`, `rare-clean-then-slam`, `essence-desecrate-double-slam`, `magic-augment-essence`, `body-armours-single-prefix`, `chaos-reroll`, `chaos-reroll-fracture-first`, `amulets-resist-spirit` | Since 1.0.3 a Void Flux on cold resistances of a known tier counts the chaos tier each becomes: a match below the target's floor is no hit, and with none at the floor the state-ordered flux does not fit (§ "A flux in state order"); `amulets-resist-spirit`'s listed Void Flux step counts it the same way. |
| `swap-family-refused` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | A safe swap whose modifier's family is on the item is not a candidate (§ "Swap currency and modifier conflicts"). Every swap the engine plans, in listed or state order, follows the same conflict value; the blueprints that name a swap need not name the fact for that. |
| `crafted-second-refused` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `body-armours-single-prefix`, `weapons-physical-generic`, `chaos-reroll`, `chaos-reroll-fracture-first` | A safe swap is not a candidate on an item that holds a crafted modifier. |
| `fracture-equally-likely` | `fracture-first`, `chaos-reroll-fracture-first` | The fracture step's odds are the targets' share of the modifiers it can fracture, in the listed `fracture-first` as in the reroll route. |
| `fracture-any-class` | `fracture-first`, `chaos-reroll-fracture-first` | The fracture step is offered on every class the blueprint names, jewels included; both name all 28 since 1.0.2. |
| `bench-mark-frees-place` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | The `mark-missed` step marks a missed desecrated or crafted modifier so that the desecration or the crafted currency can be used again (§ "Marks as recovery"). |
| `bench-mark-fills-slot` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | The slot accounting counts a mark on its side, so `mark-missed` asks that the side keeps room, and an add's pool loses no family to a mark. |
| `bench-mark-removable` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | An annulment or a plain Chaos Orb before the forge may take the mark, and the step carries that chance. |
| `bench-mark-unfracturable` | `fracture-first`, `chaos-reroll-fracture-first` | The Fracturing Orb's step neither counts a mark towards the four nor has it in the pool its odds are over. |
| `forge-marks-fractured` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | The `forge` step is last and final: every mark becomes a fractured modifier at once. |
| `forgemark-ordinary-pool` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | The forge's odds for a Forgemark, and whether a last-resort mark can become the missing target (§ "The last-resort mark"). |
| `bench-mark-limits` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | Where a mark currency fits: no fractured modifier, one Bloodmark, a suffix, the item level. |
| `forgemark-grade-wording` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | A mark step may place a Greater or a Perfect Forgemark, and the guide reads it back by that wording. |
| `bloodforged-vial-split` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | On an amulet, which vial the mark step takes for a Bloodforged target (§ "A Bloodforged target"). |
| `swap-removal-takes-mark` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | Each has the safe swap; with a mark on the item its removal counts the mark among what it may take. |
| `whittling-beside-mark` | `body-armours-single-prefix`, `chaos-reroll`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `weapons-physical-generic` | A route that can hold a mark takes no whittle while it does. |
| `rare-jewel-two-two` | `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `fracture-first`, `full-rare-desecration-rescue`, `jewellery-catalyst-exalt`, `chaos-reroll`, `chaos-reroll-fracture-first` | On a rare jewel every route that names Jewels counts two slots a side: the reroll routes, and since 1.0.2 the six bone routes and the catalyst route. |
| `alchemy-two-two` | `magic-augment-essence`, `body-armours-single-prefix`, `weapons-physical-generic` | Each one's `alchemy` step, taken on a normal item where no transmutation fits, is projected as a rare with two fillers on each side (§ "Regal, Alchemy and Chaos in state order", added 1.0.2). |
| `reveal-exclusive-row` | none | No route decision rests on it: a reveal step's estimated odds (§ "Reveal odds") name it in their basis, always (added 2026-10-31, issue #49). |
| `reveal-ordinary-exalt-weights` | none | No route decision rests on it: a reveal's estimate names it when an ordinary target counted (added 2026-10-31, issue #49). |
| `exclusive-weights-unknown` | none | No route decision rests on it: a reveal's estimate names it when an exclusive target counted (added 2026-10-31, issue #49). |
| `ancient-bone-reveal-level` | none | No route decision rests on it: a reveal's estimate names it when the bone the route names for the desecration is an Ancient one and an ordinary target counted (§ "Reveal odds", added 1.0.2). |

## Slot accounting

Every rule below reads these numbers, computed per side s (prefix, suffix)
on the item as it stands. The model and the engine compute the same ones.

- **cap**: the side's limit for the item's rarity: Normal 0, Magic 1, Rare
  3, a Rare jewel 2 (`ch-data`'s affix limits; `magic-slots`,
  `rare-slots`, `rare-jewel-two-two`). On a rare, the item's own limits
  when a base implicit or a Contempt liquid emotion changes them; the
  model reads a rare's limits from the case (`limits`, absent: 3 and 3).
- **mods**: the explicit modifiers on s, fractured, desecrated and
  unrevealed ones included.
- **free** = cap - mods.
- **need**: the targets of side s that are not on the item at their floor,
  from both pools (base and desecrated), leaving out an awaited one and a
  Bloodforged one (both below), less one while an unrevealed
  modifier on s waits for the target its desecration was bound to. On a
  Magic item need is at most cap minus the targets already on s (the rest
  wait for the item to turn rare).
- **spare** = free - need.

A side is:

- **blocked** when spare < 0 and s holds a removable non-target (below);
- **reserved** when need > 0, spare = 0 and free > 0;
- **closable** when free > 0, need = 0 and the other side has need > 0;
- **open** when free > 0.

The words overlap: a reserved or closable side is also open.

**Removable** (what a removal step may aim at): a modifier that is not a
target, not fractured (`fractured-not-removed`), not unrevealed, and not
desecrated. A desecrated non-target is aimed at only by Omen of Light with
an Orb of Annulment, which takes nothing else (`light-removes-desecrated`).
A projected filler (§ "Projection") is a removable non-target.

**A Forgemark or Bloodmark on the item** (added 2026-12-22). The accounting
reads it as one explicit modifier:

- It is on the side of the modifier it replaced, counts in **mods** and
  takes from **free** like any other (`bench-mark-fills-slot`, simulator).
- It has no modifier id, no family (it excludes nothing from a pool,
  `bench-mark-fills-slot`; how the simulator showed it is not recorded) and
  no known modifier level.
- It is not desecrated and not crafted. An item whose only desecrated or
  crafted modifier was marked has that place free, so a bone, or a crafted
  currency, fits again (`bench-mark-frees-place`, simulator).
- It is not fractured, never a target and never wanted.
- It is a removable non-target: a side it sits on can be **blocked**, and a
  removal step may aim at it there, only where its side is blocked.
- It carries its kind, Forgemark or Bloodmark, and what its line names: a
  Bloodmark's vial, or a Forgemark's grade (plain, Greater, Perfect or
  Upgrading). The line never names a Forgemark's currency; it is the item
  class's currency of that grade (§ "Marks as recovery", "Which mark currency
  fits"), and an Upgrading one's is not asked, since no route uses it.

Forged (§ "What each crafting item does to the slots"), it is a fractured
modifier and no longer a mark: the target that awaited it when that target
came, and a non-target otherwise.

**Awaited** (added 2026-12-22, § "The last-resort mark"). With the craft's
last resort on, a missing target is awaited when a mark on its side can
become it at the forge:

- a base-pool target awaits a Forgemark whose **forge pool holds it**: the
  mark's grade reaches a tier at or above the target's floor, and no other
  modifier on the item shares the target's family. An Upgrading Forgemark
  never holds a target, nor does a bare one above item level 64, whose grade
  is not known (§ "Marks as recovery", "A grabbed mark");
- a Bloodforged target awaits a Bloodmark whose vial gives it, while no other
  modifier on the item and no other target shares the target's family
  (`family-excludes`; § "A Bloodforged target");
- marks and targets are matched one to one. Targets are taken in target
  order, and one is awaited when a mark can still be found for it and for
  every target awaited before it.

An awaited target is still missing. It needs no free slot, because its slot
is the mark's, so it is not counted in **need**, and no removal is made for
its sake (§ "The last-resort mark"). An add may still place it where a slot is
free. With last resort off nothing is awaited. If the mark is lost, the target
is simply missing again, beside the slot the mark left free.

A **Bloodforged target** is never counted in need, awaited or not: it takes
the slot of a suffix that is already there. It does count among the targets a
side has to hold ("Not fitting", below).

**At risk** (what a removal may actually take, for its odds and for "could
take a target"):

| Removal | May take |
|---|---|
| Orb of Annulment | Every modifier on the item that is not fractured, desecrated and unrevealed ones included (whether an unrevealed one can go is not established, so it is counted), and a Forgemark or Bloodmark (`bench-mark-removable`, simulator). |
| with Omen of Sinistral or Dextral Annulment | The same, on that side only. |
| with Omen of Light | The desecrated modifiers; never a Forgemark or Bloodmark, which is not desecrated. |
| Chaos Orb with Omen of Whittling | The one modifier § "Route rules" finds certain, or else it is not taken; never certain beside a Forgemark or Bloodmark (`whittling-beside-mark`, not established). |
| with Omen of Sinistral or Dextral Erasure beside it | The same, among the modifiers on that side only (`whittling-with-erasure`, simulator). |
| A plain Chaos Orb (§ "Regal, Alchemy and Chaos in state order") | Every modifier on the item that is not fractured, a Forgemark or Bloodmark included (`bench-mark-removable`, simulator). |
| A swap currency (§ "Swap currency and modifier conflicts") | Every modifier that is not fractured on the side its removal comes from, a Forgemark or Bloodmark included (`swap-removal-takes-mark`, not established, so it is counted). |

**Not fitting**: a state-ordered route is rejected (`targets-exceed-slots`,
naming the side) when a side's targets alone are more than its Rare cap.

## What each crafting item does to the slots

Ids are `ch-blueprint`'s (`docs/crafting-helper/blueprints.md`). "Lands"
is the side the added modifier takes; "free there" is checked with the caps
of the rarity the item has after the currency.

| Item | Needs | Does to the slots | Facts |
|---|---|---|---|
| `orb-of-transmutation`, Greater, Perfect | A normal item. | The item turns magic with one modifier, on either side. | `transmute-adds-one`, `currency-min-level` |
| `orb-of-augmentation`, Greater, Perfect | A magic item with a free slot. | One modifier on a free side; with one side full it lands on the other. | `augment-adds-one`, `open-side-landing` |
| `regal-orb`, Greater, Perfect (state order since 1.0.2, § "Regal, Alchemy and Chaos in state order") | A magic item. | The item turns rare with its modifiers kept, plus one modifier on a side with a free slot under the rare caps. | `regal-adds-one`, `rare-slots`, `currency-min-level` |
| `orb-of-alchemy` (state order since 1.0.2) | A normal item. On a magic item what it keeps is not stated, so the routes do not use it there. | The item turns rare with four modifiers; the routes count two on each side. | `alchemy-four-modifiers`, `alchemy-two-two` |
| `exalted-orb`, Greater, Perfect | A rare item with a free slot. | One modifier on an open side; with one side full it lands on the other. | `exalt-adds-one`, `rare-slots`, `open-side-landing` |
| + `omen-of-sinistral-exaltation` / `omen-of-dextral-exaltation` | A free slot on that side. Named only while the other side has a free slot too: with the other side full the exalt lands on the open side without it, so the routes leave it out (§ "A side Exaltation omen with the other side full"). | The modifier lands on that side. | `side-exaltation`, `open-side-landing` |
| + `omen-of-greater-exaltation` | Two free slots (on the restricted side, with a side omen; on the open side when the other side is full and the side omen is left out). | Two modifiers instead of one. | `greater-exaltation-adds-two`, `greater-needs-two-free`, `greater-with-side-omen` |
| + `omen-of-catalysing-exaltation` | A ring or an amulet at 20% quality of a catalyst whose tag a missing target has. | No slot changes: the added modifier is drawn with that tag's weights five times as high (§ "Catalysing Exaltation in state order"). | `catalysing-favour`, `catalysing-with-side-omen`, `catalyst-quality-per-use` |
| Lesser, plain or Greater essence | A magic item with no crafted modifier. | The item turns rare with its modifiers kept, plus the essence's modifier on that modifier's side. | `essence-magic-to-rare`, `one-crafted-one-desecrated` |
| `desecrate` (a bone that fits the class) | A rare item with no desecrated modifier. The routes also ask a free slot on the resolved side, so the game never removes a random modifier for it; a `last-remaining` desecration also asks the class's desecration pool on that side (§ "The last-target desecration"). | One unrevealed desecrated modifier, on the side its omen names. | `desecrate-adds-unrevealed`, `desecrate-no-free-slot`, `one-crafted-one-desecrated` |
| + `omen-of-sinistral-necromancy` / `omen-of-dextral-necromancy` | Active before the bone. | The unrevealed modifier is a prefix (suffix). | `side-necromancy`, `omens-active-before-use`, `necromancy-without-pool` |
| + `omen-of-the-sovereign` / `omen-of-the-liege` / `omen-of-the-blackblooded` (`lord-omen`) | A lord class; active before the bone, beside the Necromancy omen (alone on a plain bone, the Necromancy omen blocked). | No slot changes: the unrevealed modifier is Ulaman's (Amanamu's, Kurgal's). | `reveal-offers-base`, `lord-with-side-omen`, `lord-omen-classes`, `omens-active-before-use` |
| `reveal` | An unrevealed modifier on the item. | It becomes the chosen one of the offered modifiers, in place: no slot changes. | `desecrate-adds-unrevealed`, `reveal-offers-base` |
| + `omen-of-abyssal-echoes` | Active before the reveal. | One reroll of the offer; no slot changes. | `abyssal-echoes`, `omens-active-before-use` |
| `orb-of-annulment` | A magic or rare item with a modifier at risk. | One modifier at risk goes; its slot frees. | `annulment-removes-one`, `fractured-not-removed`, `removal-equally-likely` |
| + `omen-of-sinistral-annulment` / `omen-of-dextral-annulment` | A modifier at risk on that side. | The removal is confined to that side. | `side-annulment` |
| + `omen-of-light` | A desecrated modifier. | The desecrated modifier goes. | `light-removes-desecrated` |
| `chaos-orb` + `omen-of-whittling` | A rare item. | The lowest-level modifier that is not fractured goes, then one random modifier is added, on a side not established. | `whittling-lowest`, `whittling-mod-level`, `whittling-skips-fractured` |
| + `omen-of-sinistral-erasure` / `omen-of-dextral-erasure` (since 2026-12-24) | A rare item with a modifier on that side that is not fractured. | The lowest-level one of that side goes instead. The omen holds the removal only: the added modifier lands on either side with room. | `whittling-with-erasure`, `whittling-skips-fractured` |
| `chaos-orb`, Greater, Perfect (the reroll, § "Chaos reroll") | A rare item whose one unfractured modifier is a non-target, and a missing target the orb can add. | That modifier goes, then one random modifier is added: never of a family that stays, possibly of the removed one's family, on a side with a free slot once the removal is made. | `chaos-replacement-family`, `chaos-replacement-side`, `family-excludes`, `fractured-not-removed`, `currency-min-level` |
| `chaos-orb`, Greater, Perfect (a state-ordered add since 1.0.2, § "Regal, Alchemy and Chaos in state order") | A rare item whose every modifier that is not fractured is a non-target, and a missing target the orb can add whichever of them it removes; or, since 1.0.3, a rare item whose only modifier is fractured, and a missing target of another family on a side with a free slot. | One of those modifiers goes, then one random modifier is added by the reroll's rules. Beside a lone fractured modifier nothing goes: one random modifier is added on a side with a free slot (`chaos-only-fractured-adds`), and a listed Chaos Orb's odds there are the add's alone. | `chaos-replacement-family`, `chaos-replacement-side`, `chaos-only-fractured-adds`, `family-excludes`, `fractured-not-removed`, `currency-min-level` |
| `fracturing-orb` (listed blueprints and `chaos-reroll-fracture-first`) | A rare item with no fractured modifier and at least four explicit modifiers that are not desecrated and not unrevealed (the Mark of the Abyssal Lord counts among them). | No slot changes: one of those modifiers, picked at random, becomes fractured. Its odds for a target are the targets among them over their number (equal chance each is how "random" is read here; the simulator's 200 tries fell 50, 51, 44 and 55). The mark is one of the modifiers it may pick, so where the item holds it the odds are still the targets over the pool: one target among the mark and three others is 1 in 4. A Forgemark or Bloodmark is another thing: it is neither counted among the four nor in the pool. | `fracture-four-mods`, `desecrated-unfracturable`, `unrevealed-unfracturable`, `fracture-count-excludes-unfracturable`, `abyss-mark-fracturable`, `bench-mark-unfracturable`, `fracture-equally-likely`, `fracture-any-class` |
| A Forgemark currency (Crimson, Sanguine and Sovereign Iron; Scarlet, Incurable and Undying Hide; Vermilion, Auric and Eternal Gold; Raw Bloodstone), since 2026-12-22 | A magic or rare item (a Magic one measured, a Rare one not), of the currency's classes and at an item level it works on (§ "Marks as recovery"), with no fractured modifier. | No slot count changes: a modifier the player chooses becomes a Forgemark in its own slot, and a desecrated or crafted place it held is free at once. The modifier is gone the moment it is marked, its effect and tags with it (measured for a Forgemark of the bare wording). An item holds any number. | `bench-mark-frees-place`, `bench-mark-fills-slot`, `bench-mark-limits`, `forgemark-grade-wording` |
| A Bloodvial (of Komaki, Eldra, Rithva, Sevira), since 2026-12-22 | The same, at item level 65 or above, a suffix to replace, and no Bloodmark on the item. | The same: the chosen suffix becomes a Bloodmark. | `bench-mark-frees-place`, `bench-mark-fills-slot`, `bench-mark-limits` |
| The Forgemaster's Bench (`forge`), since 2026-12-22 | An item that holds a Forgemark or Bloodmark. | No slot count changes: every mark becomes at once a fractured modifier, not crafted, in its own slot. A plain, Greater or Perfect Forgemark's is random, from its side's ordinary pool; an Upgrading Forgemark's is the modifier it replaced, one tier higher; a Bloodmark's is one of the class's Bloodforged modifiers. Nothing on the item can be marked afterwards. The bench is no catalogue item, and whether it charges anything is not established, so no cost is counted. | `forge-marks-fractured`, `forgemark-ordinary-pool`, `forge-upgrading-one-tier`, `bloodforged-pool`, `bloodforged-vial-split`, `bench-mark-limits` |
| Perfect and special essences (Hysteria, Delirium, Horror, Insanity, the Abyss, the Breach, the Sanguar and Bloodbound Essence): the essence swap (engine-only in state order) | A rare item, a modifier the removal may take, and room on the added modifier's side once the removal is made. | Like a Chaos Orb whose added modifier is chosen: one modifier goes, then the essence's modifier is added on its side. Essence of the Breach's modifier arrives fractured as well as crafted, so nothing removes it and no later crafted currency fits the item. The removal is taken from the Crystallisation omen's side; with no omen, from the side the essence's modifier belongs to when that side is full; otherwise from either side. It may take any modifier that is not fractured, the Abyss mark and desecrated ones included (they are exclusions of a Fracturing Orb only). Certain when every modifier it may take is a non-target. With a modifier of its modifier's family on the item, the conflict value decides (§ "Swap currency and modifier conflicts"): refused as shipped; forced, the removal is that modifier. With a crafted modifier on the item it is refused. | `essence-magic-to-rare`, `one-crafted-one-desecrated`, `side-crystallisation`, `crystallisation-special-essences`, `essence-full-side-removal`, `essence-takes-desecrated`, `fractured-not-removed`, `removal-equally-likely`, `breach-contempt-fractured-crafted`, `swap-family-refused`, `crafted-second-refused`, `family-excludes` |
| An alloy (listed blueprints, and state order's safe swap) | A rare item with no crafted modifier and a modifier the removal may take. | Like the essence swap: one modifier goes, from the Crystallisation omen's side when one is active, else from its modifier's side when that side is full, then the alloy's crafted modifier is added on its side. A conflict is decided as for the essence swap. | `alloy-counts-as-crafted`, `side-crystallisation`, `fractured-not-removed`, `essence-full-side-removal`, `swap-family-refused`, `crafted-second-refused` |
| A liquid emotion (listed blueprints, and state order's safe swap) | A rare jewel with no crafted modifier and a modifier the removal may take. | Like the alloy. Potent Liquid Contempt and Ancient Potent Liquid Contempt (a Time-Lost jewel for the Ancient one): the liquid's modifier is fractured, crafted, and allows one modifier more on the side it is not on. Nothing takes it off again, so the extra slot stays, the liquid's own slot stays used, and no later liquid emotion or other crafted currency fits the jewel. | `breach-contempt-fractured-crafted`, `one-crafted-one-desecrated`, `fractured-not-removed`, `swap-family-refused`, `crafted-second-refused` |
| `blazing-flux`, `chilling-flux`, `crackling-flux`, `void-flux` | An item with a resistance modifier the flux converts and none of the flux's own type (fire for Blazing, cold for Chilling, lightning for Crackling, chaos for Void). With one of its own type on the item the flux is never planned and has no odds: it cannot make a second, and the simulator refused it in every try (Void was not tried). | No slot changes: one matching resistance modifier, picked at random, becomes the flux's type. When the item meets the condition and no matching modifier is fractured, one matching modifier is certain to be converted; with two, each is one chance in two, the equal chance being the simulator's. A fractured resistance is left unchanged, and a flux can be spent on an item holding one (simulator (Craft of Exile 2), not measured in game, 20 of 20); whether its pick can fall on the fractured one beside one it can alter is not established. The new modifier's tier: since 1.0.3 a Void Flux on a cold resistance of a known tier makes the chaos tier `void-flux-cold-tiers` gives (cold T5 becomes chaos T3), and a match it makes below the target's floor is no hit; for every other flux and source the tier is not recorded and not counted. | `flux-one-random`, `fractured-not-removed`, `void-flux-cold-tiers` |

**The essence swap and an unrevealed modifier** (since 0.2.0, the shipped
`fractured-essence-swap`). The removal in the row above may take an
unrevealed desecrated modifier too. That was owner-stated (2026-10-30);
since 2026-12-24 the simulator does it for Essence of Hysteria and Swift
Alloy (`crystallisation-special-essences`; simulator (Craft of Exile 2), not
measured in game), and it is taken to hold for the other essences and alloys.
Since 1.0.7 an alloy's swap in state order says all of this as an essence's
does; a liquid emotion's does not. When the
removal's side holds one (typically a full side with a fractured modifier,
which `fractured-not-removed` keeps out of the removal), the route shows the
chance that it survives the swap: with n the non-fractured modifiers on the
removal's side (on both sides where the removal is held to neither), (n-1)
in n, by `removal-equally-likely`. On a ring whose full
suffixes are one fractured, one unrevealed and one ordinary modifier it
survives 1 in 2. The add stays certain when every modifier the removal may
take is a non-target, the unrevealed one counted as one. For each outcome the
route names the step state order takes next on the item that outcome leaves (§
"Candidates and the next step"; no rule of its own):

- **It stays**: the projection's own hit, which on the essence's own step
  never takes an unrevealed modifier; its reveal comes next. The hit of a
  safe swap may take it (§ "Safe swaps"): "it stays" is then the item
  without the next modifier the hit would take, for an essence as for an
  alloy.
- **It goes**, where the removal was held to the essence's own full side:
  the essence's modifier took the freed slot, so the side is
  full again and a desecration there is unfit (the `desecrate` row). An
  annulment confined to that side comes first, at the share of non-targets
  among the side's non-fractured modifiers: on that ring 1 in 2, because it
  may take the essence's modifier. If it does, the route plans again when
  the item is read again (state order keeps no miss branch). Otherwise the
  last-target desecration and its reveal follow.

The `desecrate` row and § "The last-target desecration" are unchanged by
this: the swap's route frees the slot before it desecrates. The Python
model has no essence binding swap; its one swap is the safe swap
(§ "Safe swaps").

No v2 route uses a Homogenising omen (`homogenising-standard-only`),
Greater Annulment (`legacy-omens`) or a Fracturing Orb. The Erasure omens
reach one beside Omen of Whittling only (§ "Removals", since 2026-12-24).
A Perfect or corrupted essence, an alloy or a liquid emotion reaches a v2
route only as its safe swap, which every state-ordered blueprint but
`fractured-essence-swap` carries since 1.0.2 (§ "Safe swaps"). The
Crystallisation omens reach a v2 route with that swap alone, where only the
omen makes its removal certain (since 2026-12-23). The four fluxes reach a v2 route through its one
`convert` step, which every state-ordered blueprint whose classes hold a
plain resistance modifier carries since 1.0.2 (§ "A flux in state
order"). A Regal Orb and an Orb of Alchemy reach the three magic-start
routes, and a plain Chaos Orb `rare-clean-then-slam` and `close-a-side`,
each through one step since 1.0.2 (§ "Regal, Alchemy and Chaos in state
order"). The rows above for the rest are for the listed
blueprints that use them, for the engine's state-ordered essence swap
(§ "Certain removals first"), and for the two chaos reroll blueprints,
which use the Fracturing Orb and the Chaos Orb reroll (§ "Chaos reroll").
A mark currency and the Forgemaster's Bench reach seven state-ordered
routes since 2026-12-22, through the recovery mark step and the forge step
(§ "Marks as recovery") and through the last-resort mark step (§ "The
last-resort mark").
The model has those two, the safe swap, the fluxes, the Regal, Alchemy
and plain Chaos steps, and the marks and the forge, and none of the rest. An
alloy's modifier counts as the item's one crafted modifier (`alloy-counts-as-crafted`), and a hybrid modifier takes
one slot (`hybrid-one-slot`), so the accounting above already counts it as
one modifier.

## Route rules

These rules apply to a blueprint with `order = "state"`. The guide (which
step now) and the projection (the preview) use the same ones.

### Candidates and the next step

A step is a **candidate** when, on the item as it stands, all of these
hold:

1. its `guard`, when it has one, holds (the conditions below);
2. its `when` resolves (`when = "bound"`: its binding is made);
3. its goal is not met:
   - `add-wanted`: a target it can place is missing;
   - `fill`: always (its side rule decides);
   - `desecrate`: its bound target is missing and the item has no
     desecrated modifier;
   - `reveal`: an unrevealed modifier is on the item;
   - `remove-unwanted`: a side is blocked;
   - `remove-desecrated`: a desecrated modifier is on the item (where every
     missing target is awaited, only on an awaited target's side: § "The
     last-resort mark");
   - `convert` (since 1.0.2): a missing target it can place is a plain
     resistance one of its fluxes makes (§ "A flux in state order");
   - `mark` (since 2026-12-22): the marks switch is on and the item holds a
     missed modifier (§ "Marks as recovery");
   - `last-resort` (since 2026-12-22): the craft's last resort is on and a
     target is missing (§ "The last-resort mark" and § "A Bloodforged target"
     hold the rest of its conditions);
   - `forge` (since 2026-12-22): the item holds a Forgemark or Bloodmark
     and no target is missing (§ "Marks as recovery"), or every missing one is
     awaited (§ "The last-resort mark");
4. its side rule finds a side (below; a step without `side` needs none);
5. it can be taken: an alternative fits (below), and for an add, a fill or
   an essence a free slot exists where the action lands; for a desecration
   a free slot exists on its resolved side, and for a `last-remaining`
   desecration the pool condition holds (§ "The last-target desecration").

The **next step** is the first candidate in file order, unless § "Certain
removals first" moves a later one ahead of it, and leaving out a
`remove-desecrated` step that waits (§ "A wrong reveal waits for the
same-side exalt"). Two steps are not picked by file order: `swap` (§ "Safe
swaps") and `mark-last-resort`, which is asked last, once the pick without it
is known (§ "The last-resort mark"). With no target missing no step is picked
but the `forge` step, on an item that still holds a Forgemark or Bloodmark.
With a Bloodforged target the only one missing, no step is picked but
`mark-last-resort`, `fill-to-mark` and `forge` (§ "A Bloodforged target"). With
none, the
craft is **done** when no target is missing, and otherwise **stuck**, and
the guide names each step's reason (guard false, goal met, no side, no free
slot, every alternative blocked, no alternative fits).

A target "the step can place": a missing target whose side the action can
land on, from the base pool for an add (a desecrated-pool target is placed
only by a desecration and its reveal), and not the target the route's
`essence` binding claims (an `any-remaining` add leaves that one out).
Bindings (`essence`, `hardest`) are made once and kept across items, as in
listed order; `last-remaining` is not (below).

When a binding is made (a gap the model met; added 2026-10-29): before each
pick, each binding the blueprint uses that is not yet made is made as soon
as the item allows it: `essence` on a magic item, to the first missing
target in target order that an unblocked essence adds; `hardest` while a
target is missing. A binding whose target is later placed stays made, and
the step it binds then has its goal met.

No binding is ever made to a Bloodforged target, and each reads the missing
targets without it, so the last ordinary target is still the last one
(added 2026-12-22). An awaited target counts as missing here.

`last-remaining` in state order (added 2026-10-30) is made afresh before
every pick, on the item as it stands: to the one missing target when
exactly one target is missing, and otherwise not made. It is never kept
from an earlier item: kept like `hardest`, a miss that leaves a second
target missing would keep a desecration bound to a target that is no longer
the last. An unrevealed modifier a `last-remaining` desecration left waits
for that target (§ "Slot accounting", need). A pasted item does not say what
its unrevealed modifier waits for: with the bindings it is tied to the missing
target the blueprint's first bound desecration step names, when that target
belongs on its side.

`hardest` in the model: a missing desecrated-pool target first (its odds
are unknown, so it counts as hardest; a reveal's estimate, § "Reveal
odds", does not change that), the first in target order; else the
case's `hardest` alias when the case gives one; else the first missing
target in target order. The engine computes it from odds as in listed
order; a case whose route depends on it names it.

### Conditions

The four new condition keys, each a bool, true when:

| Key | Holds when |
|---|---|
| `blocked_side` | some side is blocked |
| `closable_side` | some side is closable |
| `one_side_open` | exactly one side is open |
| `desecrated_unwanted` | a revealed desecrated modifier on the item is not a target |

`false` asks for the opposite. The existing keys (`rarity`,
`wanted_at_least`, `essence_binds` and the rest) keep their meaning. The
chaos reroll adds `fractured` and `fracture_fits` (§ "Chaos reroll").

### Side rules

| `side` | Resolves to |
|---|---|
| `prefix`, `suffix` | That side. |
| `target` | The bound target's side; unbound, the open side with the most missing targets the step can place there, ties to the side of the first such target in target order. None when no open side has one. |
| `close` | The closable side. |
| `blocked` | The blocked side; with two, the larger deficit (need - free) first, ties to the side of the first missing target in target order. |
| `unwanted` | A side holding a removable non-target: one whose unfractured modifiers are all non-targets first, then the one with more removable non-targets, ties to the prefix side (§ "Chaos reroll"). |
| `to-mark` | The suffix side, where a Bloodforged target needs a suffix to mark (§ "A Bloodforged target"); otherwise none. |
| `safe` (since 2026-12-23) | The side a swap currency's Crystallisation omen names, and nothing else: the swap's target still lands on its own side. The target's side when that side is safe, else the other side when that one is, else the target's side. A side is safe when a removal kept to it takes at least one modifier and can take no target, and it is the target's own side or the target's side has a free slot (§ "Safe swaps"). The rule never turns to the other side while the removal could take an unrevealed desecrated modifier there: it then gives the target's side (since 2026-12-24; not under a `forced` conflict, whose removal takes the conflicting modifier alone). |

`side-omen` resolves to the currency's Sinistral omen on the prefix side
and its Dextral omen on the suffix side: on a swap currency the
Crystallisation one, and on a liquid emotion, which those omens do not
name, nothing, so an alternative with it does not fit. On an Exalted Orb of any grade
it resolves to nothing while the other side has no free slot (§ "A side
Exaltation omen with the other side full"): the Exaltation omen is named
only while the other side has a free slot.

### The unrestricted exalt

While two sides are open and one of them is reserved, an Exalted Orb of any
grade without a side omen does not fit: the alternative is passed over as
not fitting, and the step falls to its next alternative. An unrestricted
exalt could take the slot the reserved side's target needs.

### A side Exaltation omen with the other side full

On an Exalted Orb of any grade (`exalted-orb`, `greater-exalted-orb`,
`perfect-exalted-orb`), a Sinistral or Dextral Exaltation omen, whether the
action writes it literally or `side-omen` resolves to it, is left out of
the chosen alternative when the side it names has a free slot and the
other side has none, on the item as the step finds it (the projected item
in state order). "Free" is § "Slot accounting"'s: the cap less every
modifier on the side, fractured, desecrated and unrevealed ones counted.
The exalt can only land on the open side (`open-side-landing`), so the
omen would be spent for nothing (issue #42, added 2026-10-31).

- Left out means it is not in the step's omens, and it is never checked
  against the blocked list: a blocked omen that would have been left out
  does not pass the alternative over.
- Everything else stays: the step's side (the open one), Omen of Greater
  Exaltation where two free slots there take two targets or two fillers
  (§ "`greater-omen`"), any other omen the action names, and the step's
  odds (an exalt with no side omen adds on the open side alone).
- While the other side has a free slot the omen is named as before. An
  omen that names the full side itself is not left out: the exalt has no
  free slot where it lands and does not fit.
- Only the two side Exaltation omens. A desecration beside a full side
  keeps its Necromancy omen, an annulment its Annulment omen.

### `greater-omen`

Allowed on an Exalted Orb of any grade only. It resolves to Omen of Greater
Exaltation when all of these hold, and otherwise to nothing (no omen, no
fallback line):

- the step's resolved side has two free slots (with no resolved side, the
  item has two free slots);
- the step can use two: an add has two missing targets there it can place;
  a fill always can;
- `omen-of-greater-exaltation` is not blocked.

### `lord-omen`

Added 2026-10-30 (issue #40, the codex's Trick II). Allowed on a
`desecrate` action only, and not beside an explicit lord omen on the same
action. It resolves to the lord omen of the step's bound target when all
of these hold, and otherwise to nothing (no omen, no fallback line; the
alternative is taken without it):

- the step has a bound target, and that target is from the desecrated
  pool (a base-pool target never gets one: the omen would rule it out of
  the offer, `reveal-offers-base`);
- every tier of that modifier on the item's variant names the same lord
  (`Ulaman's` or `of Ulaman`, `Amanamu's` or `of Amanamu`, `Kurgal's` or
  `of Kurgal`); a modifier whose tiers name two lords, or none, gets
  nothing;
- the item's class is a lord class (`lord-omen-classes`): Wands, One Hand
  Maces, Sceptres, Spears, Bows, Staves, Two Hand Maces, Quarterstaves,
  Crossbows, Talismans, Amulets and Rings, and, since the game's patch
  1.0.1 (added 2026-12-24), One Hand Swords, Two Hand Swords, Daggers and
  Traps;
- the omen is not blocked.

The lord omens: Ulaman's is `omen-of-the-sovereign`, Amanamu's
`omen-of-the-liege`, Kurgal's `omen-of-the-blackblooded`. The resolved
omen is recorded where the action lists `lord-omen` (the blueprints write
it after `side-omen`).

**Without the Necromancy omen.** `lord-omen` needs no `side-omen` beside
it. The plain-bone alternative that `rings-resist-whittle`'s and
`essence-desecrate-double-slam`'s desecrations take when the Necromancy
omen is blocked carries `lord-omen` alone (added 2026-10-30), so a lord's
target still gets its lord's omen there, as the step's only omen; with
the lord omen blocked too, the plain bone has no omen. The single
alternatives (`desecrate-last` and the rest) are unchanged: with the
Necromancy omen blocked they are not taken at all.

**Waiting.** A listed desecration bound to the last target
(`last-remaining`, `when = "bound"`, no `side`: the whittle's) is planned
while several targets are still missing, so it has no bound target yet.
Its `lord-omen` then waits, as its `side-omen` does when those targets lie
on both sides: no omen is named yet, and each remaining target the rule
above would give a lord omen is listed with that omen, for the guide to
name once one target is left. With no such target, nothing waits. (Even
when the remaining targets share a side, so the Necromancy omen is known,
which lord omen applies depends on which target is left.)

The model reads a target's lord from the case (`lord`, absent for a
base-pool target); the engine reads it from the class data's tier names.

### Removals

A `remove-unwanted` step resolves its side with `blocked` and tries its
alternatives in file order:

- **Whittle** (Chaos Orb with Omen of Whittling) fits only when it is
  certain to take a removable non-target on the resolved side **and** the
  first annulment alternative that would otherwise fit could take a target.
  Certain means: among every modifier on the item that is not fractured, the
  lowest level is held by exactly one, that one is a removable non-target on
  the resolved side, none of them is an unrevealed modifier or a projected
  filler, and the item holds no Forgemark or Bloodmark
  (`whittling-beside-mark`): their levels are not known. A target
  the projection placed has an unknown level too (added 2026-10-29), so a
  whittle is never certain after a projected add. A fractured modifier is
  left out of the count, whatever its level: Whittling passes over it to the
  next lowest (`whittling-skips-fractured`, simulator; until 2026-12-24 one at
  or below the lowest level made the whittle uncertain). A tie for the lowest
  level is not certain (`whittling-tied-level`).
- **Whittle with `side-omen`** (added 2026-12-24): the same orb and omen with
  Omen of Sinistral (Dextral) Erasure, which keeps the removal to the
  prefixes (suffixes), so the lowest level of that side goes
  (`whittling-with-erasure`, simulator). It is certain by the rule above read
  over the resolved side alone: what the other side holds does not matter, a
  lower level, a tie, an unrevealed modifier or a projected one there
  included. A Forgemark or Bloodmark still rules it out on either side: no
  whittle was tried beside one. It fits under the plain whittle's own
  condition on the annulment, and it is listed after the plain whittle, so
  the second omen is spent only where the plain whittle is not certain. The
  omen does not hold the added modifier, which is no more projected than the
  plain whittle's. With the Erasure omen of that side on the blocked list the
  step goes on to the annulments, as it did before the omen was added.
- **Annulment with `side-omen`** fits only when the other side holds a
  target an Orb of Annulment could take (a non-fractured target); a side
  omen that protects nothing is not worth naming.
- **Plain annulment** fits on a magic or rare item with a modifier at risk.

A Magic item's removal has no whittle (a Chaos Orb needs a rare).

A step with `side = "blocked"` is a **hit** when a non-target went from a
side that was blocked before it; other outcomes classify as in listed order
(hit, miss, unexpected).

The removal's odds: certain when every modifier it may take is a
non-target; otherwise the share of non-targets among them
(`removal-equally-likely`).

### A target only an essence or alloy adds

Added 2026-12-24. Some modifiers are in no class pool and come from one
currency alone: a Perfect essence's own, a few special essences', and the
alloys' (122 alloy modifiers beside the essences' 93 in the shipped data of
2026-12-24; 80 before the game's patch 1.0.1 added Essence of the Sanguar, on
Staves and Wands, and Bloodbound Essence, on 11 other weapon classes). No exalt, augment, Regal Orb, Chaos Orb, magic-item essence,
desecration or mark brings one, so its currency's swap is the only step that
places it.

- **The general `swap` step aims at it** like at any other target (§ "Safe
  swaps"): with the plain currency where its removal is certain, else with
  the Crystallisation omen of the safe side. That omen is documented for a
  Perfect essence and an alloy (`side-crystallisation`) and simulator for a
  special essence (`crystallisation-special-essences`; for Essence of the
  Sanguar and Bloodbound Essence it is a reading). Until 2026-12-24 the
  step passed such a target over, and a general route could not finish it.
- **The crafted place is kept for it.** An item holds one crafted modifier
  (`one-crafted-one-desecrated`), and an alloy's counts as it
  (`alloy-counts-as-crafted`); a second crafted currency is refused
  (`crafted-second-refused`). So while such a target is missing and its
  currency is not on the blocked list, the `swap` step aims at it before any
  ordinary target, whatever the target order, and an `essence` binding never
  claims an ordinary target. Otherwise the first crafted currency would leave
  the target with no way onto the item. This is our rule. With its currency
  blocked nothing can place it, and both go on as they would without it.
- A craft holds one such target, whichever kind of currency adds it.
- Nothing is loosened for it. Off the chaos reroll, a route with no state
  where the swap is certain does not finish (`route-cannot-finish`); a chaos
  reroll blueprint may take the lowest-loss swap (§ "Safe swaps", "Only where
  it is certain, off the chaos reroll"). A `hardest` or `last-remaining`
  binding never names it.
- `fractured-essence-swap` has no `swap` step. Its own steps list essences
  only, so an alloy's modifier is no target of that route.

In the model such a target's `pool` is `essence`: it names its `swap`
currency, no `essence` and no lord.

### Certain removals first

Added 2026-10-30 (issue #35). Our rule, from the guides' isolation
principle (Mobalytics' isolation and fracturing guides): arrange a random
step so that its exclusions leave one outcome, and leave the gamble for
last. The guide (which step now) and the projection pick by it alike.

The next step is the first candidate in file order, unless that candidate
is not a certain removal and a later candidate is a `remove-unwanted` step
whose chosen alternative is certain. Then the first such later candidate is
the next step.

- A **certain removal** is a candidate whose goal is `remove-unwanted` or
  `remove-desecrated` and whose chosen alternative (the first that fits,
  § "Removals") is certain: every modifier it may take (§ "Slot
  accounting", at risk) is a non-target, or it is a whittle, which fits
  only when certain.
- Only removals count. The model has no pools, so an add's certainty is
  shown in its odds and never reorders.
- The essence swap (engine-only; § "What each crafting item does to the
  slots"): an `add-wanted` step whose chosen alternative is a Perfect or
  special essence counts as a certain removal here when its removal is
  certain, and otherwise keeps its file-order place. It fits in state order
  on a rare when the step's `essence` binding names a missing target the
  essence adds at its floor (the binding is made on a rare as on a magic
  item), the removal's side holds a removable modifier, and the target's
  side has room once the removal is made. Its projection takes the
  non-target the removal would take (§ "Projection", a removal's order)
  and places the target. The model has no essence binding swap, so no case
  covers it. Since 0.2.0 one
  shipped state-ordered blueprint takes a swap, `fractured-essence-swap`;
  `ch-engine`'s `tests/essence_swap.rs` pins it.
- A certain convert (since 1.0.2, § "A flux in state order"): when the
  first candidate is a `convert` step whose odds are certain, it is the
  next step, and no later certain removal moves ahead of it. A removal
  taken first could take the very modifier the flux would turn into the
  target. An uncertain convert keeps its file-order place like any other
  candidate that is not a certain removal.
- Nothing else moves: the other candidates keep file order, and the rule
  is applied afresh before every pick.

### A flux in state order

Added 2026-12-19 (1.0.2). Our rule, on `flux-one-random` (documented),
`fractured-not-removed` (documented) and, since 1.0.3,
`void-flux-cold-tiers` (simulator); the model and the engine both
implement it, the tier the engine alone.

- **The step.** A `convert` step with `bind = "any-remaining"` (the
  validator asks a convert step for a binding); its alternatives are the
  four fluxes in the order Blazing, Chilling, Crackling, Void. Since 1.0.2
  each state-ordered blueprint whose classes hold a plain resistance
  modifier in the data carries one, listed before its `remove` (or
  `remove-down`) step: `close-a-side`, `rare-clean-then-slam`,
  `essence-desecrate-double-slam`, `magic-augment-essence`,
  `body-armours-single-prefix`, `chaos-reroll` and
  `chaos-reroll-fracture-first`. In the data (read 2026-12-19) the eight
  armour classes, Foci, Belts, Amulets, Rings and Jewels hold one; Quivers
  and the weapon classes, Talismans included, hold none, so
  `weapons-physical-generic` has no convert step. `fractured-essence-swap`
  has none either (the owner's question is open).
- **A plain resistance** is a modifier whose one family is fire, cold,
  lightning or chaos resistance. A modifier of several (a resistance with
  chaos, all elemental resistances) is not one; whether a flux counts it
  is not established.
- **Its goal is open** while a missing target the step can place (§
  "Candidates and the next step": base pool, not the one the `essence`
  binding claims) is a plain resistance one of its fluxes makes.
- **An alternative fits** when all of these hold:
  1. the item holds no modifier of the flux's own type (fire for Blazing,
     cold for Chilling, lightning for Crackling, chaos for Void): it
     cannot make a second (`flux-one-random`);
  2. a missing target the step can place is of the flux's own type;
  3. the item holds a plain resistance modifier the flux converts (cold or
     lightning for Blazing, fire or lightning for Chilling, fire or cold
     for Crackling, fire, cold or lightning for Void) that is not a
     target, not fractured and not unrevealed. A flux that could only turn
     a target does not fit, and a fractured resistance is not altered
     (`fractured-not-removed`; the simulator left one unchanged, 20 of 20);
  4. since 1.0.3, for a Void Flux whose matches that are not targets are
     all cold resistances of a known tier: at least one of them becomes a
     chaos tier at the aimed target's floor or better
     (`void-flux-cold-tiers`). Where none does, it does not fit, and the
     reason names the best chaos tier it makes and the floor.

  The first alternative that fits is taken, and it aims at the first
  missing target of its type, in target order.
- **Its odds** are those of the flux's row in § "What each crafting item
  does to the slots", over the plain resistance modifiers it converts on
  the item (its matches): certain with one match, or when no match is a
  target; with k of n matches no target, k in n, the equal chance being
  the simulator's. Unknown, with the reason, when a match is fractured
  (a flux leaves it unchanged, simulator (Craft of Exile 2), not measured
  in game, 20 of 20; whether its pick can fall on the fractured one is not
  established), when a modifier
  of several resistances touches the flux, or when a resistance modifier
  did not join the data. Since 1.0.3 a Void Flux whose matches that are
  not targets are all cold resistances of a known tier counts the tier
  (`void-flux-cold-tiers`, simulator): its hits are those matches whose
  chaos tier is at the target's floor or better, k of n matches, and the
  basis names each cold tier and the chaos tier it becomes. For every
  other flux, a Void Flux with a fire or lightning match, or a cold match
  of no known tier, whether the new modifier reaches the floor is not
  counted, and the basis says which mapping is not recorded (or which
  tier is not known). A convert is **certain** when its odds are.
- **Risk.** When a match is a target, the step names those targets, out
  of its matches that are not fractured, in the form a removal that may
  take a target uses (`Takes a target 1 in 2: ...`).
- **The hit** (§ "Projection"): the first match, in the item's order,
  that is not a target, not fractured and not unrevealed (for a Void Flux
  whose tier is counted, the first of those that reaches the floor)
  becomes the aimed target at its floor, in its own slot. Nothing else changes: a
  convert changes no slot count and adds no crafted modifier.
- **The next step.** A certain convert taken as the first candidate is
  not passed over for a later certain removal (§ "Certain removals
  first"); listed before `remove`, it turns the modifier that removal
  might have taken.
- **Its miss** (§ "Route chance and expected uses"): a certain convert
  cannot miss. An uncertain one turns a target instead, or, for a Void
  Flux whose tier is counted, a cold resistance into a chaos tier below
  the floor, with the share its odds leave. What that leaves is not
  followed: the turned modifier
  is of the aimed type at a tier not established, which is no state the
  chain has. A route that can reach an uncertain convert has an unknown
  route chance, naming that step.
- **The model.** A case's modifier and target may name `resistance`
  (`fire`, `cold`, `lightning` or `chaos`): a plain resistance of that
  type. One that names none is no plain resistance. The model has no
  modifier of several resistances and no modifier that did not join, and
  gives a convert's certainty only, as for a removal. It has no floors,
  so it does not count a tier (`void-flux-cold-tiers` is the engine's
  alone), and each model blueprint with the step names that fact.

### Regal, Alchemy and Chaos in state order

Added 2026-12-19 (1.0.2). Our rules, on `regal-adds-one` and
`alchemy-four-modifiers` (documented), `alchemy-two-two` (not
established) and the Chaos reroll's facts; the model and the engine both
implement them.

- **Where they are listed.** Each after the step it stands in for, so it
  is taken only where that step is no candidate (the owner's default,
  2026-12-19):
  - a `regal` step right after `essence` in `magic-augment-essence`,
    `body-armours-single-prefix` and `weapons-physical-generic`, guarded
    to a magic item: taken where no essence binds or fits;
  - an `alchemy` step right after `transmute` in the same three, guarded
    to a normal item: taken where no transmutation fits;
  - a `chaos` step as the last step of `rare-clean-then-slam` and
    `close-a-side` (but for `mark-last-resort`, `fill-to-mark` and `forge`,
    since 2026-12-22), guarded to a rare item: taken where no exalt or
    earlier step fits.

  None of them has the goal `reroll`, which the route order reads.
- **Regal Orb** (`add-wanted`; Perfect, Greater, then plain Regal Orb, no
  omen):
  - an alternative fits a magic item when a missing target the step can
    place (§ "Candidates and the next step": base pool, not the one the
    `essence` binding claims) is on a side with a free slot under the
    rare caps (`regal-adds-one`, `rare-slots`);
  - it lands like an Exalted Orb with no side omen: on either side with a
    free slot under the rare caps;
  - its odds are those a listed route computes for a Regal Orb: one
    random add on those sides, its minimum modifier level counted
    (`currency-min-level`);
  - the hit makes the item rare, keeps its modifiers and places the first
    missing target it can place where it lands, in target order;
  - a miss leaves a non-target, as an add's does; the route chance does
    not follow it (§ "Route chance and expected uses").
- **Orb of Alchemy** (`fill`, `orb-of-alchemy`):
  - it fits a normal item only. What it keeps on a magic item is not
    stated, so there it does not fit, with that reason;
  - its odds are unknown, with the reason "an Orb of Alchemy adds four
    modifiers at once", as in listed order;
  - the hit makes the item rare with four fillers (non-targets of unknown
    level), two on each side. That split is `alchemy-two-two`, not
    established: the game picks the four by weight, and how they fall
    between the sides is not stated.
- **A plain Chaos Orb** (`add-wanted`; Perfect, Greater, then plain Chaos
  Orb, no omen): the add of § "Chaos reroll" on an item with more than one
  modifier its removal may take. Its removal may take any modifier that is
  not fractured (`fractured-not-removed`), a desecrated or unrevealed one
  included. Since 1.0.3, on a rare whose only modifier is fractured it
  adds one and removes none (`chaos-only-fractured-adds`, simulator (Craft
  of Exile 2), not measured in game); with two or more modifiers, all
  fractured, nothing was recorded and it does not fit.
  - An alternative fits a rare item when every modifier its removal may
    take is a non-target, there is at least one, and a missing target the
    step can place can be added whichever of them it takes: on a side
    with a free slot once that one is gone (`chaos-replacement-side`),
    sharing no family with a modifier that stays (`family-excludes`; the
    removed one's may come back, `chaos-replacement-family`). On a rare
    whose only modifier is fractured it fits for each missing target the
    step can place whose family is not that modifier's and whose side has
    a free slot as the item stands. In the engine, as for the reroll, a tier at or above the target's floor must
    also be at or above the orb's minimum modifier level
    (`currency-min-level`); the model has no floors.
  - It aims at those targets, in target order.
  - Its odds are those a listed route computes for a Chaos Orb's add:
    one random add on the item as it stands, onto the sides with a free
    slot or a modifier the removal may take, times the chance its removal
    takes a non-target, which is certain here. Beside a lone fractured
    modifier there is no removal: the odds are the add's alone, naming
    `chaos-only-fractured-adds`, and so are a listed Chaos Orb's there.
  - The hit removes the first modifier its removal may take, in the order
    a safe swap's removal lists them (prefixes first, fillers last), and
    places its first aim; beside a lone fractured modifier it removes
    nothing and places its first aim.
  - A miss leaves a non-target in that modifier's place; the route chance
    does not follow it.
  - A Chaos Orb with Omen of Whittling stays a removal (§ "Removals"), and
    the reroll's Chaos Orb stays the reroll (§ "Chaos reroll").
- **Divine Orb.** No rule (the owner, 2026-12-19: "No Divine rule"). A
  Divine Orb rerolls values within their tiers, and a target here is a
  tier at its floor, so nothing a state-ordered route reads changes under
  it. It serves only a `manual` step, and a state-ordered route has no
  rule for a `manual` step.
- **The model.** A Regal Orb is `regal`, an Orb of Alchemy `alchemy`,
  and a Chaos Orb on an `add-wanted` step the plain Chaos Orb. The model
  records no odds for them, so no certainty.

### Catalysing Exaltation in state order

Added 2026-12-24 (1.0.7). Our rules, on `catalysing-favour`,
`catalysing-with-side-omen` and `catalyst-quality-per-use` (all simulator
(Craft of Exile 2), not measured in game). The model and the engine both
implement them; the odds and the prices are the engine's.

A *Catalysing slam* is an Exalted Orb used with Omen of Catalysing
Exaltation, on an item first brought to 20% quality with one kind of
catalyst: the omen spends all the quality, and in return the add favours the
modifiers with that catalyst's tag.

- **Where it is listed.** As the first three alternatives of `side-slam` on
  the six blueprints that end with one (`close-a-side`,
  `essence-desecrate-double-slam`, `magic-augment-essence`,
  `rare-clean-then-slam`, `chaos-reroll`, `chaos-reroll-fracture-first`) and
  of `close-a-side`'s `slam-open-side`: a Perfect, a Greater and a plain
  Exalted Orb, each with Omen of Catalysing Exaltation, and with `side-omen`
  on `side-slam`. Never with `greater-omen`: whether the favour covers the
  second modifier was not tried.
- **The switch.** A craft is planned with `catalysing` off, or on one of the
  three orb grades (`exalted-orb`, `greater-exalted-orb`,
  `perfect-exalted-orb`). Off is the default.
- **When an alternative is on offer.** All of these; the rest of its rules
  are an Exalted Orb's (§ "The unrestricted exalt" and what follows):
  1. the switch names its orb;
  2. the class takes catalysts: Amulets and Rings;
  3. a missing target the step can place, on a side the add can land on,
     has the tag of a catalyst that is not blocked;
  4. the chance the add places a target is known (the engine's: the model
     has no weights).

  An alternative that is not on offer, or does not fit, counts as not
  listed: the step reads its other alternatives as if it were not there and
  gives no reason for it. So with the switch off every step picks what it
  picks without these three, and a craft with every other alternative
  blocked is blocked.
- **Which catalyst.** Catalyst to tag: Flesh `life`, Neural `mana`, Carapace
  `defences`, Uul-Netol's `physical`, Xoph's `fire`, Tul's `cold`, Esh's
  `lightning`, Chayula's `chaos`, Reaver `attack`, Sibilant `caster`,
  Skittering `speed`, Adaptive `attribute`, Necrotic `minion`; the refined
  ones alike, for jewels. A modifier's tags are poe2db's, read from its page,
  never worked out from its wording. The engine takes the catalyst that gives
  the step the highest chance, and the first in catalogue order on a tie. In
  the model a target names its catalyst, and the first such target's is
  taken.
- **The favour.** Every modifier in the add's pool with the catalyst's tag
  weighs five times (`catalysing-favour`), a target or not. The orb's minimum
  modifier level narrows the pool first, as without the omen, and what the
  pool's shape alone settles stays certain. The odds shown and the draw the
  route chance follows (§ "Route chance and expected uses") read the same
  pool. The basis names the fact.
- **What one use spends.** The orb, each omen, and the average number of
  catalysts that brings the item from 0% to 20%, by item level
  (`catalyst-quality-per-use`):

  | Item level counted | 1 | 20 | 40 | 60 | 75 | 82 | 100 |
  |---|---|---|---|---|---|---|---|
  | Catalysts, on average | 1.0 | 2.0 | 3.0 | 7.0 | 10.0 | 16.8 | 16.9 |

  An item level between two counted ones takes the higher one's count (70
  takes 10.0, 80 takes 16.8), and one above 100 the last. Nothing is
  interpolated: the count rises with the level where it was counted, so the
  higher level's can only overstate. The step says which counted level it
  used and, where that is not the item's own, that the item's was not
  counted. The seven counts are Flesh Catalysts' and are taken for every
  kind.
- **A miss.** A modifier lands and the quality is gone, as after a hit, so
  every try counts the catalysts again. The item then holds a filler, as
  after any add that misses.
- **The choice.** The three alternatives come first in the step, but whether
  one is worth its catalysts is a question of price, which the route rules do
  not read. So a route is planned four times, with the switch off and on each
  grade, and the plan with the lowest cost per finished item is taken
  ([`crafting-cost-spec.md`](crafting-cost-spec.md) § "The cost per finished
  item and the base price"), the typed base price counted:
  - with no prices, or where the plan with the switch off is not fully
    priced or never finishes, the switch is off;
  - a grade whose plan is not fully priced, or uses no Catalysing slam, is
    left out;
  - a tie (§ "Comparing routes" there) goes to the switch off, then to the
    lower grade.

  A route takes one grade for the whole craft. A craft keeps the switch it
  started with to its end, whatever the prices do meanwhile.
- **On the step.** The player uses the catalysts, then the omens and the
  orb: one step. An item whose quality alone changed is an item before the
  slam, so it moves no guide.
- **Jewels.** Nothing new here. poe2db shows only its placeholder for every
  jewel tier, and Craft of Exile 2 weighs none, so no chance and no cost is
  known. The listed `jewellery-catalyst-exalt` covers them, at unknown odds.
- **`jewellery-catalyst-exalt`** (listed order) has no switch: its manual step
  brings the item to 20% and its slam always names the omen. Its odds count
  the favour of the bound target's catalyst, with either orb grade, and its
  manual step names that catalyst and the average count. On a
  jewel, and for a target no usable catalyst favours, they are a plain slam's
  and say so.
- **Not covered.** The quality already on the item is not read, so on an item
  that has some the count is too high. Belts take no catalyst. No route picks
  one grade for one slam and another for the next. Quality above 20% is a
  reading in `catalysing-favour`, not a count, and no route asks for it.

### The last-target desecration

Added 2026-10-30 (issue #32). When the item is rare, carries no desecrated
modifier (an unrevealed one included) and exactly one target is missing,
the route places that last target with a desecration on its side and a
reveal, instead of an exalt or an essence. It is three blueprint steps,
bound to `last-remaining`, not a hidden rule, so the guide, the outcomes
and the step ids work as for every other step:

| Step | Goal | Bind, `when` | Side | Guard | Alternatives, in order |
|---|---|---|---|---|---|
| `reveal-last` | `reveal` | `last-remaining`, `bound` | none | none | `reveal` with `omen-of-abyssal-echoes`; plain `reveal` |
| `light-last` | `remove-desecrated` | `last-remaining`, `bound` | none | `desecrated_unwanted = true` | `orb-of-annulment` with `omen-of-light` |
| `desecrate-last` | `desecrate` | `last-remaining`, `bound` | `target` | `rarity = ["rare"]` | `desecrate` with `side-omen` |

Where each blueprint has them:

- `close-a-side`: `reveal-last`, `light-last`, `remove`, `desecrate-last`,
  `close`, `slam-open-side`, `side-slam`.
- `rare-clean-then-slam`: `reveal-last`, `light-last`, `remove`,
  `desecrate-last`, `side-slam`.
- `magic-augment-essence`, in its rare phase: `transmute`, `remove-magic`,
  `augment`, `essence`, `reveal-last`, `light-last`, `remove`,
  `desecrate-last`, `side-slam`.
- `essence-desecrate-double-slam`: `desecrate-last` only, right after its
  `desecrate`: `essence`, `reveal`, `light`, `remove`, `desecrate`,
  `desecrate-last`, `side-slam`. Its `reveal` and `light` already take an
  unrevealed modifier and an unwanted desecrated one, whichever binding left
  it. Its own `hardest` desecration is unchanged and still comes first; once
  it has desecrated, the item has a desecrated modifier and the rule cannot
  apply (`one-crafted-one-desecrated`).

Since 1.0.2 each of the four also lists `flux` right before `remove` and
`swap` right after it (§ "A flux in state order", § "Safe swaps"). A flux
that fits is listed before `desecrate-last`, so a last target that is a
plain resistance a flux makes is fluxed, not desecrated.

`desecrate-last` has one alternative. A bone without the side omen could
land on the other side, so with the Necromancy omen (or the bone) on the
player's blocked list the step is not a candidate, and the route takes the
step it took before the rule.

**The pool condition.** A `last-remaining` desecration is a candidate only
when the item's class has at least one desecrated-section modifier on the
target's side at the item's level (the list the craft window's Desecrated
group shows). Any target on that side then qualifies, a base-pool one
included (`reveal-offers-base`), so the rule never relies on
`necromancy-without-pool`. The engine reads the pool from the shipped class
data; the model takes it from the case (§ "Representative crafts"). The
`hardest` desecration of `essence-desecrate-double-slam` does not ask it.

**A wrong reveal.** A reveal that offers no target leaves a revealed
desecrated modifier that is not a target, with the last target still
missing: `light-last` takes it with Omen of Light and an Orb of Annulment
(certain: it takes nothing else), then `desecrate-last` and `reveal-last`
run again. When an exalt on the same side still has a free slot and a
target to add there, Omen of Light waits for it first (§ "A wrong reveal
waits for the same-side exalt").

**The fallback reason** (engine only). When the item is rare, carries no
desecrated modifier and exactly one target is missing, but `desecrate-last`
is not a candidate, the engine attaches why, in words, to the step it picks
instead: no pool (`no desecrated <prefix|suffix> modifier on <class> at
item level <n>`), the bone or the Necromancy omen blocked (`<names>
blocked`), or otherwise the engine's own reason. The model does not compute
it and the parity test does not compare it, as with odds.

**Odds.** A desecration's own odds are unknown, as in listed order (or,
on a full side, the share of its random removal that spares the targets):
which modifier it leaves is decided only at the reveal, so its reason says
that rather than that reveals have no weights. A reveal's odds are the
estimate of § "Reveal odds" (changed 2026-10-31, issue #49; they were
unknown before).

### A wrong reveal waits for the same-side exalt

Added 2026-10-30 (issue #37). A route rule of ours, not a game fact: the
guide (which step now) and the projection pick by it alike.

A `remove-desecrated` step whose guard asks `desecrated_unwanted = true`
(`light`, `light-last`) **waits** while the item holds a revealed
desecrated modifier that is not a target and some `add-wanted` step of the
blueprint is a candidate on that modifier's side with a free slot there: a
candidate whose resolved side is that side, or, for a step without
`side`, one that can place a missing target on that side. A step that
waits is not taken; the next step is picked from the other candidates as
above, and the guide names its reason (it waits for the add). Once that
side is full, or no add-wanted step can place a target there, the step is
taken as before.

Why: the modifier a wrong reveal leaves stays on the item through the
exalt that fills the rest of its side, and the engine's add odds drop from
the pool every family of every revealed modifier on the item, desecrated
ones included (the reading the blocker blueprint `amulets-resist-spirit`
relies on). Keeping it never makes the exalt worse
and can make it better; taking it off first throws that away, and Omen of
Light still comes once the side is done. It applies to every wrong reveal
in a state-ordered route, not only one the player chose on purpose
(the owner's default, reversible). The existing `rare-wrong-reveal` case
(its side full) keeps Light first.

**The blocker advice** (engine only). Because the reveal's three offers
are never read (`desecrate-adds-unrevealed`), the engine names, for a
reveal step whose desecration is followed later in the projection by an
add on the same side with an Exalted Orb of any grade, which desecrated
modifiers to take if no target is offered: the class variant's
desecrated-section modifiers on that side at the item level that are not
targets, each scored by that exalt's chance of a target with the
candidate on the item (its families out of the pool), against the same
exalt with the slot taken by a modifier that excludes nothing. Only those
that raise the chance are named, at most three, best first. Ordinary
modifiers a reveal may offer (`reveal-offers-base`) are left out: which
ones is not known. The model has no pools and does not compute it.

### Marks as recovery

Added 2026-12-22. A Forgemark or Bloodmark put in place of a modifier frees
the desecrated or crafted place that modifier held (`bench-mark-frees-place`,
simulator (Craft of Exile 2), not measured in game), so a missed reveal or a
missed essence can be tried again without being removed first. The mark stays
in its slot until the Forgemaster's Bench turns it into a finished, fractured
modifier. The facts are the `bench-mark-`, `forge-`, `forgemark-` and
`bloodforged-` rows of § "Facts", with `swap-removal-takes-mark` and
`whittling-beside-mark`; when a route marks, and what, is our rule. These
marks are not the Mark of the Abyssal Lord. This section is the recovery
mark, which frees a place and loses nothing the craft wanted. Marking an
unwanted modifier for the forge's roll is § "The last-resort mark".

**The marks switch.** One boolean per craft, off by default. With it off
`mark-missed` is never a candidate, and an item without a mark is planned as
it was before this section. The player turns it on for one craft while guiding.
The forge step does not read it, and it is not the last-resort switch: each is
turned on by itself.

**Which blueprints carry the steps.** The seven state-ordered ones that never
need a fractured modifier: `body-armours-single-prefix`, `chaos-reroll`,
`close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`,
`rare-clean-then-slam` and `weapons-physical-generic`.
`fractured-essence-swap` and `chaos-reroll-fracture-first` carry none of them,
because no mark goes on an item with a fractured modifier
(`bench-mark-limits`), and no listed blueprint does.

| Step | Goal | Bind, `when`, side, guard | Alternative | Where it is listed |
|---|---|---|---|---|
| `mark-missed` | `mark` | none | the placeholder `mark` | directly before the `remove-desecrated` step (`light` or `light-last`) |
| `mark-last-resort` | `last-resort` | none | the placeholder `mark` | directly before `fill-to-mark`; not picked by file order (§ "The last-resort mark") |
| `fill-to-mark` | `fill` | side `to-mark` | `exalted-orb`, `greater-exalted-orb`, `perfect-exalted-orb`, each with `side-omen`; then `orb-of-augmentation`, `greater-orb-of-augmentation`, `perfect-orb-of-augmentation` | directly before `forge` (§ "A Bloodforged target") |
| `forge` | `forge` | none | the placeholder `forge`, the Forgemaster's Bench | last |

The four go together: a blueprint carries all of them or none.

**The recovery mark step, `mark-missed`, is a candidate** on the item as it
stands when all of these hold:

1. The marks switch is on.
2. No modifier on the item is fractured (`bench-mark-limits`).
3. The item holds a **missed modifier**: a revealed desecrated modifier that
   is not a target, or a crafted modifier that is not a target. The
   desecrated one is asked first, and the crafted one where conditions 4 to 6
   do not all hold for it. Nothing else is marked: not a target at its floor,
   a fractured modifier, another mark, an unrevealed modifier (the route
   reveals it first), the modifier Essence of the Abyss adds (not tried), or
   an ordinary modifier, whose marking would free nothing. The game lets the
   player choose any modifier; this limit is the recovery mark's, and ours.
4. A **mark currency fits** the modifier (below).
5. Its side keeps room: with the modifier marked, the side is not blocked
   (§ "Slot accounting"). A mark frees a place, never a slot.
6. The **retry** exists. On the item with that modifier marked, a step that
   adds a missing target through the freed place is a candidate: for a
   desecrated one, a `desecrate` step; for a crafted one, an essence step (a
   magic item) or the `swap` step (a rare). The swap is not picked by file
   order, so for it "a candidate" means that § "Safe swaps" places it on the
   route from that item, there or at a later state.
7. It does not wait. While the item holds a revealed desecrated modifier
   that is not a target and an `add-wanted` step is a candidate on its side
   with a free slot there, the mark step waits for that add, as Omen of
   Light does (§ "A wrong reveal waits for the same-side exalt").

It needs no Rare item (measured on the owner's Magic amulet, 2026-12-22).
Which step comes next follows the ordinary rules. Listed before the
`remove-desecrated` step, the mark step is taken where Omen of Light would
have been. It is not a removal, so a later certain `remove-unwanted` step
goes ahead of it (§ "Certain removals first"), which also keeps that removal
away from the mark.

**Its hit is certain**: the one modifier becomes a mark in its own slot, on
its side, by the rules of § "Slot accounting". The record names goal `mark`,
the modifier's side and the currency the placeholder resolved to.

**Which mark currency fits.** One that names the item's class, works at its
item level (an unknown item level fits none that has a limit), may replace a
modifier on that side and is not on the player's blocked list. The recovery
mark takes the first that fits in this order. What it becomes does not matter,
so the lowest Forgemark grade comes first, and a Bloodvial last:

| Currency | Classes | Grade | Minimum modifier level | Item level |
|---|---|---|---|---|
| `crimson-iron`, `sanguine-iron`, `sovereign-iron` | the 14 weapon classes (Sceptres and Talismans among them) and Quivers | plain, Greater, Perfect | none, 35, 50 | `crimson-iron`: at most 64; `sanguine-iron`: at least 35; `sovereign-iron`: at least 50 |
| `scarlet-hide`, `incurable-hide`, `undying-hide` | the armour classes, Foci and Belts | plain, Greater, Perfect | none, 35, 50 | `scarlet-hide`: at most 64; `incurable-hide`: at least 35; `undying-hide`: at least 50 |
| `vermilion-gold`, `auric-gold`, `eternal-gold` | Amulets, Rings | plain, Greater, Perfect | none, 35, 50 | `vermilion-gold`: at most 64; `auric-gold`: at least 35; `eternal-gold`: at least 50 |
| `raw-bloodstone` | Jewels | plain | none | no limit |
| `bloodvial-of-komaki` | Bows, Crossbows, Daggers, One Hand Maces, One Hand Swords, Quarterstaves, Spears, Staves, Talismans, Traps, Two Hand Maces, Two Hand Swords, Wands, Sceptres | (a Bloodmark) | none | at least 65 |
| `bloodvial-of-eldra` | Body Armours, Boots, Gloves, Helmets, Tower Shields, Crest Shields, Targes, Bucklers, Foci | (a Bloodmark) | none | at least 65 |
| `bloodvial-of-rithva` | Amulets, Rings | (a Bloodmark) | none | at least 65 |
| `bloodvial-of-sevira` | Amulets, Belts | (a Bloodmark) | none | at least 65 |

- A Bloodvial replaces a suffix only, and only while the item holds no
  Bloodmark. A Forgemark goes on either side, and an item holds any number
  (`bench-mark-limits`).
- A Greater currency needs item level 35 and a Perfect one item level 50,
  the minimum modifier level of the mark each leaves. That a currency with a
  Minimum Modifier Level cannot be used on an item whose item level is below
  it is documented (https://poe2db.tw/us/Minimum_Modifier_Level, fetched
  2026-10-28); that this holds for the currencies that place these marks is
  our reading, not measured. The upper limit of the plain currencies is
  `bench-mark-limits`'s (simulator).
- While a Bloodforged target is missing, a recovery mark never takes a
  Bloodvial: the item's one Bloodmark is that target's.
- A last-resort mark reads the same table the other way round, the highest
  grade first (§ "The last-resort mark").
- The classes are read from poe2db's item texts (documented, fetched
  2026-12-17): which class counts as a weapon or as armour is our reading,
  the one the bones use, and a vial's classes are its group's less those
  poe2db lists no Bloodforged modifier for. The game's patch 1.0.1 gave
  shields, bucklers and foci Bloodforged modifiers (documented, its notes as
  copied by patchbot, https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes,
  read 2026-12-24), and poe2db lists two for Sceptres since (a reading,
  fetched 2026-12-24). So Jewels and Quivers are the only classes with no
  vial.
- Sanguar Resin, Thread and Oil (the Upgrading Forgemark's currencies) are in
  no route.

**Read back.** A mark copies as a modifier with an empty affix name, over one
line that names it:

| Line | Mark | Known as |
|---|---|---|
| `Forgemark — Unscalable Value` | a plain Forgemark; above the item level its class's plain currency works at, a Forgemark whose grade is not known ("A grabbed mark", below) | the wording measured, on the prefix of one Magic sword; the grade inferred (below) |
| `Upgrading Forgemark — Unscalable Value` | an Upgrading Forgemark | measured, on the suffix of the same sword |
| `Greater Forgemark — Unscalable Value`, `Perfect Forgemark — Unscalable Value` | a Forgemark of that grade | assumed, not measured (`forgemark-grade-wording`) |
| `Bloodmarked by Rithva — Unscalable Value` | a Bloodmark of the Bloodvial of Rithva | measured, on one Magic amulet |
| the same with Komaki, Eldra or Sevira | a Bloodmark of that vial | the owner's reading, not measured |

- That the bare wording is the plain grade's is inferred, not measured:
  which currency was used was not said. The inference rests on the sword's
  item level, 24. poe2db documents that a currency with a Minimum Modifier
  Level cannot be used on an item whose item level is below it, and gives a
  Greater Forgemark the minimum 35 and a Perfect one 50
  (https://poe2db.tw/us/Minimum_Modifier_Level, fetched 2026-10-28 for the
  rule, 2026-12-17 for the rule and the two marks), so neither could have been
  put on this sword. That the rule holds for the currencies that place those
  two marks is our reading. What the forge made of the mark, a modifier of
  modifier level 16 in poe2db's data, does not tell the grades apart: a family
  whose every reachable tier is below the minimum is excepted from it
  (`currency-min-level`), and whether that carries to a Forgemark is not
  established ("The forge's odds", below).
  The sword does not show that the other two grades do not copy bare. One
  that did would be read as plain at item level 64 or below, and on a Jewel
  at any level, never as an unknown mark. Above item level 64 on any other
  class its grade is not known.
- The mark replaces the modifier whole and keeps nothing of what it was. That
  is measured for a Forgemark of the bare wording on an ordinary modifier: the sword's
  physical prefix was gone and its damage fell with it. On a desecrated or a
  crafted modifier, which is where a recovery mark goes, it is the owner's
  account from play of 2026-12-22, and no copy of such an item is kept.
- **A grabbed mark**, one the item came with, is the same mark as one the
  route placed. A Forgemark's line gives its grade, and the class's currency
  of that grade gives its forge pool. An Upgrading Forgemark's line does not
  say which modifier it stands for, so what it becomes cannot be named: its
  forge outcome is `odds unknown`, with that reason. It is never a target and
  never awaited.
- **A bare `Forgemark` above item level 64** on a class whose plain currency
  stops there, which is every class but Jewels, has an unknown grade (the
  owner's decision, 2026-12-23): a plain Forgemark's currency does not work on
  such an item, so the line may be a higher grade's that copied bare, and
  which one is not guessed. No currency is named for it, its forge outcome is
  `odds unknown` with that reason, no target awaits it, and the player is
  asked to report the line. The item is not refused: the wording is a known
  one, and the mark holds its slot and is forged like any other. The upper
  limit is `bench-mark-limits`'s (simulator), and that it is the plain grade's
  alone is our reading there. An unknown item level fits no currency that has
  a limit, so there the grade is unknown too (model only: the engine refuses
  an item without one). A plain Forgemark the route placed stays plain, since
  its currency worked on the item. At item level 64 or below, and on a Jewel,
  the bare line is read as plain.
- **An unknown mark** is a modifier with an empty affix name whose line is
  none of these. It is never read as the nearest known one. The item is
  refused, and the refusal names the line, so that a wording this table does
  not have is reported and not guessed. The model has no such item.

**The forge step is a candidate** when the item holds at least one mark and
no target is missing, whatever the switches say: an item that came with a
mark still ends at the bench. While a target is missing it is not, but for
the awaited targets of § "The last-resort mark". Its hit is
certain: every mark becomes a fractured non-target on its side at once
(`forge-marks-fractured`), and the craft is done. Our rule is that the forge
is last: afterwards the item holds a fractured modifier, so nothing on it can
be marked, and the route plans nothing more. The simulator still let a forged
item be desecrated or given a Perfect essence; no route uses that.

**Losing a mark before the forge.** A removal that may take any of k
modifiers, n of them marks, takes a mark with chance n in k, by
`removal-equally-likely` over what the removal may take (§ "Slot accounting",
at risk; targets count in k). An annulment (with or without a side omen), a
plain Chaos Orb and a swap's random removal carry it; Omen of Light and a
`forced` swap's removal never do. The chance is not established, because
`removal-equally-likely` is not, and it names `bench-mark-removable`
(simulator) or, for a swap, `swap-removal-takes-mark` (not established)
beside it. The simulator's counts, on marks of a kind not recorded, are its
check, in two shapes: one mark among four modifiers is 1 in 4 (48 and 53 of
200 tries against 50), and one among six is 1 in 6 (28 of 200 against 33).

- A step whose removal may take a mark records `mark_loss`: `marks`, n, and
  `of`, k. A step whose removal cannot has no such key.
- A mark is a non-target, so taking one does not make a removal uncertain or
  count as a miss. The route goes on without it: its slot is free again, and
  so is the place for a Bloodmark. It is not a failed attempt.
- The projection's one take (§ "Projection") is a mark only where nothing
  else may go: in each of its orders the marks come after the fillers. So a
  preview keeps the mark, with the chance beside the step, and the order the
  item lists its modifiers in does not decide it. A mark holds no family, so
  it never splits a removal by itself (§ "Safe swaps").

**The forge's odds** (engine only).

- A Forgemark's result is one modifier of the pool an Exalted Orb of the same
  minimum modifier level would draw from on the mark's side, on the item as
  it stands: the marked modifier is gone, so its own family may come back,
  and every family still on the item is left out (`forgemark-ordinary-pool`,
  simulator). The weights and their label are the shipped ones.
- An Upgrading Forgemark's result has unknown odds: which modifier it raises
  is not in its text ("Read back", above).
- A bare Forgemark's above item level 64, on any class but Jewels, has unknown
  odds: its grade is not known, and with it the minimum modifier level of its
  pool ("A grabbed mark", above). The reason quotes the line and names the
  item level and the limit.
- Two things are not established, and the basis says so. One is whether
  poe2db's exception for a family whose every tier is below the minimum
  (`currency-min-level`) carries to a Forgemark; the exalt's pool is taken as
  it is. The other is how marks forged together exclude each other, so each
  is given as if forged alone. The reading of the simulator in
  `family-excludes` (every mark comes off, then each result is filtered
  against the explicit modifiers then on the item) does not record whether a
  result drawn earlier in the same forge counts as on the item.
- A Bloodmark's result has unknown odds: no weights are known for Bloodforged
  modifiers (`bloodforged-pool`). The step says how many the class has on this
  variant, and how many of them its vial may give where that differs.

**What a mark step says** (engine and app). A mark step, either kind, and the
offer of either say that they are final: the named modifier is gone the moment
it is marked; what the mark becomes at the forge, by kind (§ "What each
crafting item does to the slots"); and that forging finishes every mark at
once, that each result is fractured, and that nothing on the item can be
marked again.

**The parity file.**
`apps/crafting-helper/crates/ch-engine/tests/items/slots/marks-cases.json`
has the form of `cases.json`, and each case records the five of the seven
blueprints the model has: the four v2 ones and `chaos-reroll`. A modifier may
be a `mark` (`bloodmark` or `forgemark`), on the side it is listed on, and
`crafted`. A Forgemark names its `grade` (`plain`, `greater`, `perfect` or
`upgrading`), and a Bloodmark may name its `vial`. A case may turn the switch
on (`marks`) and names the item's level (`item_level`). A difference is
settled here, never by editing the file.

### The last-resort mark

Added 2026-12-22. A Forgemark put on an unwanted modifier frees no slot
(`bench-mark-fills-slot`), so on an ordinary modifier the only thing it buys
is the forge's roll in that slot. That roll is random over the side's pool,
and a miss leaves a fractured modifier there for good. The helper offers it as
a last resort only: where a side is blocked and every other way out is blocked
too or could take a target. The facts are those of § "Marks as recovery"; the
rule is ours.

**The last-resort switch.** One boolean per craft, `last resort`, off by
default, beside the marks switch and independent of it. Only the player turns
it on, by accepting the offer, or by choosing a Bloodforged target (§ "A
Bloodforged target"). With it off, no last-resort mark is ever a candidate and
no target is awaited, so every route is what it is without this section. A
guide saved without the switch loads with it off.

**The step.** `mark-last-resort`, goal `last-resort`, with the placeholder
`mark`. The seven blueprints of § "Marks as recovery" carry it.
`fractured-essence-swap`, `chaos-reroll-fracture-first` and the listed
blueprints do not. It is not picked by file order. Before every pick, the
route's **next step without it** is found first, by every other rule of this
spec, a safe swap included. Then the last-resort step takes that step's place
when all of these hold:

1. Last resort is on.
2. A target is missing that is neither awaited (§ "Slot accounting") nor
   Bloodforged.
3. No modifier on the item is fractured (`bench-mark-limits`).
4. There is a **side to save**:
   - **blocked**: there is no next step without it, and a side is blocked
     (§ "Slot accounting"). This is where the player's blocked list has taken
     every removal. With two such sides, the one the `blocked` side rule
     names is tried first, then the other;
   - **ruin**: the next step without it is a `remove-unwanted` step whose
     chosen alternative has a target among what it may take: the side to save
     is the one it resolved. Or it is a swap (§ "Safe swaps") whose random
     removal has: the side to save is its target's, when that side is blocked.
5. No missing target can go into a free slot of that side: no `add-wanted`
   step (`swap` aside) and no `desecrate` step has its guard, its binding and
   an alternative that fits, with a missing target of that side to place
   there. A step with `side = "target"` and no binding is asked for that side.
6. The side holds a **markable** modifier: one that is not a target at or
   above its floor (a target already hit is never marked), not fractured, not
   unrevealed, not a mark, and not the modifier Essence of the Abyss adds (not
   tried). A desecrated or a crafted one may be marked.
7. A Forgemark currency fits (§ "Marks as recovery", "Which mark currency
   fits") whose forge pool on that side holds a missing target of that side
   that is not awaited, with the markable modifier gone: the grade reaches a
   tier at or above the target's floor, and no other modifier on the item
   shares its family.

**Which modifier, which target, which grade.** The pairs of a markable
modifier and a missing target are tried in this order, and the first for which
a currency fits is taken. First come the pairs that share a family, because
such a modifier keeps its target out of every pool; then every other pair.
Within each group, modifiers go in the item's order (fillers last) and targets
in target order. For the pair, the highest grade that fits and holds the
target is taken (Perfect, Greater, plain): the forge's roll is the point here,
and a higher grade leaves the lower tiers out. A Bloodvial is never a last
resort for an ordinary target, since a Bloodmark becomes a Bloodforged
modifier only.

**What does not start it.** It is never a candidate while a reveal, a certain
removal or a recovery mark is the next step, nor while an add fits a free slot
of the side to save. A Chaos reroll's own gamble does not start it either:
neither its `reroll` nor its uncertain `remove-down` is a `ruin`, since their
odds are what that route is. A full side whose only non-target is desecrated
is not blocked by § "Slot accounting" (Omen of Light's modifier is not
removable), so it does not start it.

**Its hit is certain**: the modifier becomes a Forgemark in its own slot, and
its target is awaited from then on. The record names goal `last-resort`, the
side, the currency, `marked` (the modifier; a projected filler is written
`filler`) and `awaits` (a list with the target it was marked for).

**While targets are awaited** (§ "Slot accounting"):

- No removal is made for an awaited target's sake. It is in no side's need, so
  it blocks none. A safe swap aims at one only where its removal is certain,
  never at the lowest loss, and a plain Chaos Orb never aims at one.
- Where every missing target is awaited or Bloodforged, a `remove-desecrated`
  step is a candidate only when a revealed desecrated non-target sits on the
  side of an awaited target. Taking it is certain and leaves that target a
  free slot to be tried in before the forge.
- An add, a desecration or a reveal that fits a free slot still places it.

**The forge with an awaited target.** The forge step is a candidate when the
item holds a mark and every missing target is awaited. It is listed last, so
it is taken only when no other step is a candidate. It has two outcomes:

- **done**: every awaited target came. Each is on the item, fractured, in its
  mark's slot, and every other mark is a fractured non-target;
- **failed**: any of them did not. A fractured non-target holds the slot for
  good, nothing on the item can be marked again, and the route plans nothing
  more, as after any failed attempt.

While guiding, a Bloodforged target adds a third result, one that could not
be read (§ "A Bloodforged target", "A result that could not be read").

With one awaited target the chance of done is the forge pool's: the target's
tiers at or above its floor over the pool of its mark, with the weights' own
label and `forgemark-ordinary-pool` in the basis. With another mark beside it,
the chance is still its own mark's, as if forged alone, and the basis says so.
That is a limit where two Forgemarks sit on the side of the one missing
target: the chance shown is that of the first mark in the item's order that
can become the target. The other mark's own chance to give it is not counted,
so the number can be a lower grade's while a higher one sits beside it.
With two or more awaited targets the chance is unknown: how marks forged
together exclude each other is not established (§ "Marks as recovery", the
forge's odds). The step records `awaits` (the
awaited targets, in target order) and `miss`, `failed`; the projection follows
the hit.

**The offer** (engine and app). While a craft is guided with last resort off,
the engine asks whether turning it on would make a last-resort mark the next
step. If so the helper offers it. The offer names the modifier that would be
marked, the currency, the target and the chance the forge gives it, what a
miss leaves, and what every mark step says (§ "Marks as recovery"). It is made
on a kept outcome while guiding, never while planning. Accepting turns last
resort on for this craft, and the route is planned again from the item; every
later last-resort mark of the craft is then a step with the same warning,
without a second offer. Dismissing changes nothing. The helper never acts in
the game.

**The parity file.**
`apps/crafting-helper/crates/ch-engine/tests/items/slots/last-resort-cases.json`
has the form of `marks-cases.json` and records the same five blueprints.
Beside its keys:

- a case turns the switch on with `last_resort`;
- a case whose junk is its side's lowest level blocks that side's Erasure omen
  (since 2026-12-24), since the whittle it makes certain is another way out;
  `last-resort-erasure-whittle-first` leaves it unblocked, and nothing is
  marked;
- a base-pool target may name its `forge_pool`: the Forgemark grades whose
  pool on its side holds it at or above its floor, by tier and item level
  alone (absent: all three). The model has no pools and no tiers, so the case
  gives this; the family rule of condition 7 is the model's;
- a Bloodforged target has `pool` `bloodforged` and may name its `vials` and
  its `family` (§ "A Bloodforged target"; absent: it shares a family with
  nothing, as every `Grants Skill` one does);
- a case with the switch off may record the `offer` per blueprint: null, or
  the `side`, `currency`, `marked` and `awaits` of the step it would make
  next. The blueprint's start conditions are left out of it, as they are for a
  craft in progress (§ "A better route while guiding", the remainder).

### A Bloodforged target

Added 2026-12-22. A Bloodforged modifier can be a craft's target. Only a
Bloodmark and the forge place it: never an add, a desecration, an essence or a
swap. The facts are `bloodforged-pool`, `bloodforged-vial-split`,
`family-excludes` and the marks' own; the rule is ours.

**When it can be chosen** (engine and app). The item's class and variant list
it, the item level is known and at least 65, and no other Bloodforged target
is chosen, because an item holds one Bloodmark. No other chosen target shares
its family either: the two can never be on one item (`family-excludes`), and
the picker names the other one. It is a suffix target with no floor: there are
no tiers. An item that already holds it, forged, has the target hit. An item
with any other fractured modifier cannot reach it, and the picker says why.
Choosing it turns the craft's last resort on, since no route to it exists
otherwise; the picker says before the craft starts that it needs a Bloodmark
and that forging is final.

On a Tower Shield, a Crest Shield, a Targe or a Buckler the maximum Block
chance is such a pair: the Bloodforged suffix and Ulaman's desecrated one
have the same line and the same family, so only one of them can be chosen.
The skills some Bloodforged modifiers grant share the family `GrantedSkill`,
which no ordinary, desecrated or essence modifier has, so it excludes nothing
an item with one Bloodmark could hold.

**Marked last.** The `mark-last-resort` step marks for it when all of these
hold:

1. Last resort is on and the Bloodforged target is missing and not awaited.
2. Every other target is on the item or awaited, and no other step is a
   candidate.
3. No modifier on the item is fractured, and it holds no Bloodmark.
4. A vial fits: it names the class, the item level is at least 65, it is not
   blocked and it gives the target (below). And the forge can give it: no
   other target shares its family, and no modifier on the item does, but for
   one markable suffix at most ("A modifier of its family", below).
5. The suffix side holds a markable modifier (§ "The last-resort mark",
   condition 6). The one that shares the target's family is taken where there
   is one; otherwise the first in the item's order, fillers last.

An awaited target may still be missing at condition 2, because one forge
finishes every mark: a Bloodmark could not follow it.

**A modifier of its family.** The forge never gives a modifier that shares a
family with one still on the item (`family-excludes`, simulator (Craft of
Exile 2), not measured in game), so beside such a modifier the chance is zero,
not unknown, and no mark is made for it. An unwanted suffix of the family is
the one to mark, because the mark takes it off the item and holds no family
itself. On an amulet the target `+# to Level of all Warcry Skill Gems` meets
this: the ordinary suffixes to the level of all Melee, Minion, Projectile,
Spell and Trap Skills and the desecrated one to the level of all Skills are of
its family. Where the modifier in the way cannot be the one marked (a target,
a prefix, the suffix Essence of the Abyss adds, or a second one of the family),
condition 4 does not hold: nothing is marked or filled for the target, and the
step's reason names the modifier and says that the forge cannot give the
target while it is on the item. With the target the only one missing that is a
route that cannot finish. The route takes no removal for it ("What else is
picked", below). If the player takes the modifier off, the route is planned
again from the item. A Bloodmark already on the item beside such a modifier
awaits nothing (§ "Slot accounting", "Awaited"), so the forge is no candidate
there either.

**Which vial.** Outside Amulets a class takes one vial. On an amulet the
target decides, by `bloodforged-vial-split` (simulator (Craft of Exile 2), not
measured in game): a target only one vial gives refuses the other, and with
that vial blocked the reason names it. A target either vial gives takes
whichever is not blocked; with both open it takes the one poe2db's tags point
to, and catalogue order (Rithva, then Sevira) when it has both tags. The step
names the fact in its basis. In a case, a target's `vials` lists the vials
that give it, the preferred one first (absent: the class's, in catalogue
order). A Bloodmark already on the item awaits the target only when its vial
gives it and nothing else on the item shares the target's family.

**No suffix to mark.** A Bloodvial replaces a suffix, so there must be one.
Where conditions 1 to 4 hold, the suffix side holds no markable modifier and
has a free slot, the side rule `to-mark` resolves to the suffix side and the
`fill-to-mark` step adds any suffix there, which is then marked. Without
`side-omen`'s Dextral Exaltation an exalt could land on the prefix side, so
where the omen would be named and is blocked the step does not fit. An
augmentation serves a Magic item. With no free slot either, the target cannot
be reached, and the step's reason says that a Bloodvial replaces a suffix and
the item has none to give.

**What else is picked.** While the Bloodforged target is the only one missing,
only `mark-last-resort`, `fill-to-mark` and `forge` are picked: nothing else
could bring it, and a removal or a reveal would only risk what is there.

**The forge** is a candidate as § "The last-resort mark" has it, and so are
its two outcomes: a miss is a failed craft. Its chance is `odds unknown`. The
reason names that no weights are known for Bloodforged modifiers, and how many
the vial may give on this class and variant (7 on an amulet, by the split).
The simulator's weight is the placeholder 1, and a count of its results is not
a chance either. So the route's chance is unknown from that step, and its cost
is the partial total up to it.

**A result that could not be read** (engine only; the model has no such item).
The game's copy is measured for one Bloodforged modifier only, so what the
Bloodmark became may be the target in a wording the data does not have. Where
the target is not on the item and a fractured modifier that joins no data came
on its side, the target is not called missed:

- no other awaited target was missed: the outcome is an unexpected change, and
  the guide stops to plan again. Its reason quotes the modifier as copied, name
  and lines, with the target's beside them, says that whether it is the target
  is not known, and asks for a report;
- another awaited target was missed too: the craft has failed, as above, and
  that reason stands second.

**A blueprint without the steps** cannot place a Bloodforged target and offers
no route to one: in state order it is `route-cannot-finish`, `no-candidate`,
in listed order `bloodforged-target-unplaced` (§ "Rejections").

### Rejections

Checked in this order; the first that applies is the route's rejection, as
the engine serialises it (`kind`, kebab case):

1. `class-not-covered`: the blueprint does not name the item's class.
2. `no-start-fits`: no `[[start]]` alternative holds.
   - `bloodforged-target-unplaced` (2026-12-22; listed order only, and the
     engine's only): a Bloodforged target is missing, and no listed blueprint
     has a mark and a forge step. It is the first check after the start,
     before any step is picked.
3. `targets-exceed-slots` (new): a side's targets alone exceed its Rare cap
   (the item's own rare limit, § "Slot accounting").
   - `fractured-slot-used` (2026-12-17; the chaos reroll blueprints only):
     a fractured modifier that is not a target leaves a side too few slots
     for its targets, or shares a family with a target (§ "Chaos reroll").
4. `desecrated-target-unplaced`: a desecrated-pool target is missing and
   the blueprint has no `desecrate` step. Since every v2 blueprint has
   `desecrate-last` (added 2026-10-30), none of them is rejected this way;
   a desecrated-pool target that no `hardest` desecration binds and that
   never becomes the last missing one ends in `route-cannot-finish`.
5. `route-cannot-finish` (new), with `why`: `no-candidate` (no step is a
   candidate while a target is missing; the reasons name each step's, so a
   step whose every alternative is on the player's blocked list shows up
   here, since it is not a candidate), `no-change` (a step's hit leaves the
   item as it was) or `step-cap` (the cap below is reached), and the step
   concerned when there is one.
6. `weak-magic-start` (new, 2026-10-30; engine-only, both orders: the
   model has no tiers): checked last, after a route is planned. The route
   is rejected when all of these hold: the item is magic; its prefix is a
   target, at any tier; the route has a step, taken while the item is
   magic, whose chosen action makes it rare (a Regal Orb of any grade, or a
   Lesser, plain or Greater essence); and the prefix's tier is worse than
   the second-best tier its modifier can roll on this base variant at the
   item's level. With one reachable tier, the top two is that one tier. It
   does not apply when the item has no item level or the tier is unknown.
   The rejection names the modifier, its tier, the item level and the top
   two tiers. Why: a magic start whose wanted prefix is weak is worth a new
   base, not an upgrade (Mobalytics' campaign martial weapon guide; Boots'
   movement speed reaches T1 at item level 82 and T2 at 65 in the shipped
   data, so a magic level-82 boot with T3 movement speed as a target is
   rejected and one with T2 is not).

`every-alternative-blocked`, `no-alternative-fits`, `cannot-bind` and
`bloodforged-target-unplaced` are listed order's; in state order a step they
would describe is simply not a candidate.

### Listed order (the baseline only)

A blueprint without `order` keeps listed order and is not planned by these
rules. The model reads one only for the baselines: its starts, as written,
and the first fitting action of its first step that applies, as written
(the listed `fill-desecrate-exalt` names a plain `exalted-orb` with no
omen).

## Projection

The route preview of a state-ordered blueprint lists the steps the craft
takes if each one hits, starting from the item as it stands:

1. Stop when no target is missing (done; checked before the pick, added
   2026-10-29) and, on a blueprint with a `forge` step, the item holds no
   Forgemark or Bloodmark (added 2026-12-22). Otherwise pick the next step by the rules above; with none,
   the route is rejected `route-cannot-finish`, `no-candidate`.
2. Record it: its goal, its resolved side (or none), its currency as
   written, and its omens resolved, in the order the action lists them
   (the v2 blueprints write `greater-omen` before `side-omen`, and
   `side-omen` before `lord-omen`).
3. Apply its hit to a copy of the item:
   - an add places the first missing target it can place on its resolved
     side, two with Greater, in target order (a transmute first makes the
     item magic);
   - a fill adds one filler (a non-target of unknown level) to its side,
     two with Greater;
   - an essence makes the item rare and places its bound target;
   - a desecration leaves an unrevealed modifier on its side, waiting for
     its bound target;
   - a reveal turns that modifier into the bound target (desecrated,
     revealed);
   - a removal takes the non-target its action would take: the whittle's
     certain one, otherwise the first removable non-target on the resolved
     side in the item's order (fillers last); Omen of Light takes the
     desecrated non-target. A whittle's added modifier is not projected, with
     an Erasure omen or without.
     Where the modifiers a removal may take leave different things
     behind for a later step, the removal splits into its outcomes
     instead (§ "Safe swaps", added 2026-12-18).
   - a convert turns its first match that is not a target, not fractured
     and not unrevealed into its aimed target at its floor, in place (§ "A
     flux in state order", added 2026-12-19).
   - a Regal Orb makes the item rare and places the first missing target
     it can place where it lands; an Orb of Alchemy makes a normal item
     rare with two fillers on each side; a plain Chaos Orb removes the
     first modifier its removal may take (prefixes first, fillers last)
     and places its first aim (§ "Regal, Alchemy and Chaos in state
     order", added 2026-12-19).
   - a mark step, either kind, turns its modifier into a mark in place; a
     forge turns every mark into a fractured modifier in place, the awaited
     target where one awaited it (its hit, § "The last-resort mark") and a
     non-target otherwise. In every order
     above that ends "fillers last", a Forgemark or Bloodmark comes after
     the fillers (§ "Marks as recovery", added 2026-12-22).
4. Repeat from 1.

The projection assumes every step hits and nothing else changes: no
modifier lands where the step did not aim, no omen is wasted, and every
fact the blueprint relies on holds. A step may appear more than once (a
fill without Greater fills one slot at a time).

**Step cap: 16.** A rare holds six explicit modifiers; the longest honest
route (a normal item transmuted, a magic removal, an augment, an essence,
removals and adds up to the six slots) stays well under it. A projection
that reaches 16 steps without finishing is looping, and the route is
rejected `route-cannot-finish`, `step-cap`. On a route that splits, the
cap counts the steps on one way from the start to an end (added
2026-12-18). A step whose hit leaves the
projected item unchanged is rejected `no-change`.

**Odds.** The first step's odds are computed as in listed order, on the
item. Each later step's odds are computed the same way on the projected
item (the item as it would stand if every earlier step hit), where a
filler takes its slot and excludes no modifier family; they read as "if the
earlier steps hit". A step whose odds cannot be computed there is unknown,
with the reason, as in listed order. The parity test does not compare odds;
the model gives only a removal's certainty, and the reveal's estimate on
the numbers § "Reveal odds" defines, held to the engine through its own
file.

## Reveal odds

Added 2026-10-31 (issue #49; the model is the owner's decision recorded
there, its sources in issue #50). A Well of Souls reveal step shows an
estimated chance that the offered options include a target, instead of
unknown. It is an estimate: every fact it rests on is labelled not
established above. It changes no route: `hardest` still counts a missing
desecrated-pool target as unknown (§ "Candidates and the next step"), and
a desecration's own odds stay as § "The last-target desecration" says.

**The model.** One reveal on side S offers three options:

- while the class has an exclusive modifier on S at the item's level, the
  first is one of those exclusive modifiers (`reveal-exclusive-row`), and
  the other two are each drawn like one Exalted Orb over S's ordinary pool,
  by spawn weight, the exclusive modifiers left out
  (`reveal-ordinary-exalt-weights`);
- otherwise all three are drawn like that (`reveal-ordinary-exalt-weights`;
  what a reveal offers on a class with no exclusive modifier on S is
  `necromancy-without-pool`).

**Which side.** S is the side of the unrevealed modifier on the item as the
step finds it (in state order, the projected item). With none (a listed
preview evaluates every step on the starting item), S is the one side
every target the step aims at is on. Otherwise the side is not known
before the desecration, and the odds are unknown with that reason.

**The numbers.**

- n: the exclusive modifiers that can be offered: the class's
  desecrated-section modifiers of kind S on the item's variant at its item
  level, less any sharing a family with a modifier on the item (the list
  the last-target desecration's pool condition reads). On the shipped data
  every equipment exclusive modifier is level 65 and every jewel one level
  1, so n > 0 means exactly a pool on S and an item level high enough.
- h: the aimed exclusive modifiers among those n, each counting as the
  share of its reachable tiers at or better than its floor (every shipped
  one but one belt modifier has a single tier, so it counts 1). With equal
  weights (`exclusive-weights-unknown`) the first option is an aimed one
  with chance h/n.
- q: the chance one Exalted Orb draw on S adds an aimed ordinary modifier,
  computed as an Exalted Orb's add odds are: spawn weights, families on the
  item left out, at the reveal's draw level. The draw level is the
  Minimum Modifier Level of the bone the reveal assumes (below, **Which
  bone.**) when that bone is an Ancient one, level 40
  (`ancient-bone-reveal-level`), and none otherwise: a Preserved or Gnawed
  bone, the Altered Collarbone and the Preserved Cranium carry no minimum,
  and with no bone resolved there is none either. At level 40 the draw
  keeps only tiers of level 40 or above, a family whose every reachable
  tier is below 40 keeping its best one, as `currency-min-level` says of a
  currency; an item level below 40 makes q unknown, with the minimum
  modifier level 40 as the reason. q is unknown where an Exalted Orb's odds
  are (jewels, placeholder weights), and 0 when no ordinary target is aimed
  on S.

**Which bone.** The item text does not say which bone added an unrevealed
modifier, so a reveal assumes the bone the route names for the
desecration: the one the `desecrate` placeholder resolves to on the item
as it stands, from the item's group, its item level and the player's
blocked list (the first of Preserved, Ancient and Gnawed that fits and is
not blocked; `bones_for` and the action resolver). The reveal reads it
through the same resolver as the desecration, so the two never name
different bones. With no bone resolved (no group, none fits, all blocked)
the draw level is none. The rule is the same in listed and state order
and on a projected item. So the level-40 draw shows only while the
player blocks the class's Preserved bone and not its Ancient one; with
nothing blocked every estimate is what it was before 1.0.2. Known gap,
not fixed: a blueprint that names a bone outright in its desecration is
not followed, the reveal still takes the placeholder's bone; no shipped
blueprint names one. The exclusive options do not change: on the shipped
data every equipment exclusive modifier is level 65, above 40, and no
Ancient bone fits a jewel (jewels take only the Preserved Cranium), so n
and h are the same after any bone.

**One set of options** hits with chance

- p = 1 - (1 - h/n) (1 - q)^2 when n > 0;
- p = 1 - (1 - q)^3 when n = 0.

With Omen of Abyssal Echoes on the reveal's action the options are offered
twice, the second set only when the first holds no target, so the chance
is 1 - (1 - p)^2. The estimate assumes the player rerolls exactly when the
first set holds no target.

**Unknown and zero.** The chance is unknown when q is unknown and an
ordinary target is aimed on S, or when an exclusive target counts and the
equal-weight default below is switched off. It is 0, certain not to hit,
when no target is aimed on S.

**The label.** The odds are shown as known, with a basis that says they are
an estimate: it always contains `estimate` and `rests on`, and names
`reveal-exclusive-row`; it names `reveal-ordinary-exalt-weights` when an
ordinary target counted, `exclusive-weights-unknown` and the word `equal`
when an exclusive target counted, `necromancy-without-pool` when the class
has no exclusive modifier on S at any level, and `Abyssal Echoes` when the
reroll counted. When an ordinary target counted at an Ancient bone's draw
level, it names `ancient-bone-reveal-level` after
`reveal-ordinary-exalt-weights`, and says which bone (its English name, for
example `Ancient Collarbone`) and that the options are drawn at level 40 or
above; with no ordinary target the level moved nothing, and the fact is not
named. When an ordinary target counted, the basis also carries that Exalted
Orb draw's own basis: its weight count and where the weights come from
(poe2db's, from before 1.0 except on a class that came with 1.0, or an
override's source). With only an exclusive target it names no weights. The
estimate as a whole is a formula, not one weighted draw, though it quotes
that draw's count.

**Defaults** for what the sources leave open. Each is reversible, and each
rests on the fact named:

- The two ordinary draws are independent and may repeat
  (`reveal-ordinary-exalt-weights`). Undo: change the two-draw factor to
  draws without replacement in the model's `reveal_chance` and its engine
  twin, then re-derive the parity file from this section.
- Exclusive modifiers are left out of the second and third options
  (`reveal-ordinary-exalt-weights`). So a set with two or three exclusive
  options, which `reveal-exclusive-row`'s count saw in about 15% of
  reveals, is not modelled.
- Exclusive modifiers are equally likely (`exclusive-weights-unknown`):
  the model's switch `EXCLUSIVE_EQUAL_WEIGHT` is on. Off, an exclusive
  target makes the chance unknown. Undo: set the switch off in the model
  and its engine twin, and re-derive the exclusive cases of the parity
  file.
- A lord's omen (Sovereign, Liege, Blackblooded) is not counted as
  narrowing the first option: n is the side's whole exclusive pool.
- The 85/14/1 split of `reveal-exclusive-row` is not used by the formula,
  so how a bone's kind or the item class changes it does not matter here.
  A bone's minimum modifier level is no longer left out: an Ancient bone's
  level 40 sets q's draw level (`ancient-bone-reveal-level`).
- The reveal assumes the bone the route names for the desecration
  (**Which bone.** above), the owner's choice of 2026-12-20, not the bone
  the player actually used, which the item text does not show. Undo:
  change where the engine's `reveal_odds` takes its bone, this section's
  **Which bone.** paragraph and the engine's level-40 target tests.

**The parity file.** The model's `reveal_chance(exclusive_pool,
exclusive_hits, ordinary, echoes)` takes n, h, q (a fraction, or null for
unknown) and whether Abyssal Echoes counts, and returns the chance or null.
`apps/crafting-helper/crates/ch-engine/tests/items/slots/reveal-odds.json`
records, from this section, cases of those four inputs and the chance
(within 1e-9), and both the model's `check` and the engine's tests read
it. Worked values: n 7, h 1, q 0 is 1/7, with the reroll 13/49; n 0, q 0.1
is 0.271, with the reroll 0.468559; n 10, h 0, q 0.1 is 0.19; n 10, h 1,
q 0.2 is 0.424; n 10, h 0, q 0 is 0; n 10, h 0, q unknown is unknown.

The level is not an input of the formula: it moves q, and q is an input on
both sides. What the model and the engine must agree on is which level a
bone gives the ordinary draws, so the file also records `draw_levels`, and
the model's `reveal_draw_level(bone)` is held to it: it takes a catalogue
id, or none, and returns 40 for `ancient-jawbone`, `ancient-rib` and
`ancient-collarbone` and none for every other bone (the Gnawed and
Preserved ones, `altered-collarbone`, `preserved-cranium`), for no bone,
and for an id that is not a bone, even one with a minimum modifier level
of its own (`perfect-exalted-orb`). Each entry gives an `id`, an `about`,
the `bone` (or null) and the `level` (or null); there is one for each
catalogued bone, one with no bone, and that Perfect Exalted Orb control.
The model has no spawn weights, so no case records a chance at level 40:
that number would be copied from the engine. The engine's
`reveal_draw_level` reads the level from the bone's catalogue entry, and
its test fails when a catalogued bone has no entry here.

## Swap currency and modifier conflicts

Added 2026-12-17 (the owner's request for 1.0.1). A **swap currency**
removes a random modifier and then adds a known one: a Perfect essence, a
corrupted essence (Hysteria, Delirium, Horror, Insanity, the Abyss, the
Breach, the Sanguar and Bloodbound Essence), an alloy or a liquid emotion. A
**conflict** is a modifier on the item that shares a family with the modifier
the currency adds (`family-excludes`): any tier of it, the target's own lower
tier included.

**The question and its answer.** The owner's claim was that such a
currency must then remove the conflicting modifier, which would make the
swap certain. GGG's 1.0 notes and poe2db's item texts say only that it
removes a random modifier and adds one; neither mentions a family already
on the item. The simulator refuses every time and leaves the item
unchanged (`swap-family-refused`); its own code drops the candidate before
any removal. By the owner's rule of 2026-12-21 a simulator result counts
as confirmed game behaviour, so the refusal is what ships, labelled `simulator (Craft of Exile 2), not measured in game`, and
in-game checks 4 and 5 (`patch-1-0.md` § "Not established") would make it
measured.

**The conflict value.** There is one value per currency kind:
`perfect-essence`, `corrupted-essence`, `alloy` and `liquid-emotion`. A
single currency may override its kind. The value is `refused` or
`forced`, and each carries its label, source, date and tries. The engine
keeps it in `ch-blueprint`'s catalogue, beside the currencies it describes,
and reads it in listed and in state order. Every shipped value is
`refused`, and a test fails on any other shipped value. No setting,
blueprint key or command reaches it: `forced` is reached only through a
value a test supplies (the model: a case's `conflict`). A positive in-game
result needs two changes and nothing else: flip that kind's value and
relabel the fact measured. Both behaviours are built and tested now.

- **`refused`**: while a conflict is on the item, the swap is not a
  candidate, in listed and in state order. The route says why, what would
  make it usable (remove that modifier first) and the label.
- **`forced`**: the removal is the conflicting modifier, and it is certain.
  The added modifier still needs a free slot on its side once that
  modifier is gone.
- **Either value**: a conflicting modifier that is fractured makes the
  currency unusable on the item for good, and the route says so. A
  conflict on the side a Crystallisation omen excludes is refused
  (`swap-family-refused`), under `forced` too: the omen keeps the removal
  off the one modifier it would have to take.

**The limits**, each a fact with its label:

- One crafted modifier (`one-crafted-one-desecrated`, documented). A swap
  on an item that already holds a crafted modifier is not a candidate,
  even when that modifier is fractured: the second crafted currency is
  refused rather than replacing the first (`crafted-second-refused`,
  in-game check 6).
- One desecrated modifier (`one-crafted-one-desecrated`, documented): a
  bone on a desecrated item is refused (the `desecrate` row above).
- The added modifier's side full. The removal comes from that side
  (`essence-full-side-removal`, in-game check 8). When every modifier on
  that side is fractured, the currency is refused.
- A Crystallisation omen for the other side while the added modifier's side
  is full: the removal would make no room there, so the swap with that omen
  does not fit (`crystallisation-special-essences`: refused 100 of 100).
- Nothing the removal may take, on the side it comes from: every modifier
  there is fractured, or there is none. Such a swap does not fit. The
  currency needs a modifier to remove (the rows of § "What each crafting
  item does to the slots"), so no chance of losing a target is counted
  where nothing can go.

**Recorded, not routed.** Perfect Essence of the Infinite has three
outcomes, and the simulator does not refuse it. No route aims at it.

**The removal's odds.** With no conflict, the removal may take any
modifier that is not fractured on the side it comes from. That side is the
Crystallisation omen's, else the added modifier's side when that side is
full, else either side. Desecrated and unrevealed modifiers and the Abyss
mark count among them. The chance of losing a target is the targets'
share of them (`removal-equally-likely`), and the swap is certain when
that share is 0. A forced removal takes its one modifier.

**In the model.** A family is an abstract tag on a modifier and on a
target (`family`); two equal tags share a family. A target may name the
swap currency that adds it (`swap`) and that currency's kind
(`swap_kind`). A case may name the conflict value its swaps run under
(`conflict`; absent, the kind's shipped value), and a modifier may be
`crafted`. Since 2026-12-23 the model has both Crystallisation omens on its
swap step (§ "Safe swaps").

## Chaos reroll

Added 2026-12-17. A chaos reroll starts from the rare item as it stands.
It removes modifiers down to one unfractured modifier, beside the
fractured one when the item has one, and uses a Chaos Orb until that one
is a target. The steps that place the remaining targets follow. Two
state-ordered blueprints (ADR 0001: only state order starts from the item
as it stands) cover every class the helper crafts between them: the 28 in
`data/index.json`, 1.0's new weapon classes and Jewels included. Their ids
start `chaos-reroll`. They rank after every existing route of the same
item. Since 1.0.2 the six bone routes name all 28 classes too, so the
class count no longer puts them last: routes sort by whether the blueprint
has a `reroll` step (those last), then by whether every step that adds a
target binds the essence while no essence step runs on this item (those
before the reroll routes, after the rest), then by the number of classes a
blueprint names (fewest first), then by load order (file name).

| Blueprint | Starts | Steps, in file order |
|---|---|---|
| `chaos-reroll` | `rarity = ["rare"]` | `reveal-last`, `light-last`, `remove-down`, `swap`, `reroll`, `remove`, `desecrate-last`, `side-slam` |
| `chaos-reroll-fracture-first` | `rarity = ["rare"]`, `fractured = false`, `fracture_fits = true` | `fracture`, then the same |

`reveal-last`, `light-last`, `remove`, `desecrate-last` and `side-slam` are
`rare-clean-then-slam`'s steps (§ "The last-target desecration"). `swap`
is placed by § "Safe swaps", not by file order. Since 2026-12-22
`chaos-reroll` alone also has `mark-missed` before its `light-last` and
`mark-last-resort`, `fill-to-mark` and `forge` as its last steps (§ "Marks as
recovery").

**The three starts.**

- **A fractured target on the item**: `chaos-reroll`. Remove down to the
  fractured modifier and one unfractured one, then use a Chaos Orb until
  that one is a target. A Chaos Orb or an annulment never takes the
  fractured modifier (`fractured-not-removed`).
- **No fractured modifier**: both blueprints, and the route recommends
  one by § "Route chance and expected uses". (a)
  `chaos-reroll-fracture-first` fractures a target first. It starts only
  when the Fracturing Orb fits and a target is among the modifiers it can
  pick. A miss fractures a non-target, which is the third start. (b)
  `chaos-reroll` removes down to one modifier and then uses the Chaos Orb.
  When the modifier it keeps is already a target, no Chaos Orb is needed,
  and the slams follow.
- **A fractured modifier that is not a target**: `chaos-reroll`. The route
  says so and names the side whose slot that modifier holds for good
  (`fractured_slot` in the case file). It goes on only while every target
  still fits: on each side, the targets and the fractured non-targets
  together do not exceed the side's rare limit, and no target shares a
  family with a fractured non-target. Otherwise it is rejected
  `fractured-slot-used` (§ "Rejections"; the two reroll blueprints only).

**The reroll comes before the other targets are added.** When the item
holds unfractured targets, a removal down to one modifier may take one.
That step's odds show the chance (§ "Removals", `removal-equally-likely`),
and the existing route that keeps them is listed first, so nothing is
annulled without that chance shown.

**The new conditions** (starts and guards), each a bool:

| Key | Holds when |
|---|---|
| `fractured` | the item holds a fractured modifier |
| `fracture_fits` | the `fracture` step's Fracturing Orb fits (below) |

**The new goals.**

- **`fracture`**: open while the item holds no fractured modifier. Its one
  alternative is `fracturing-orb`. It fits on a rare with no fractured
  modifier, at least four modifiers it can fracture (not desecrated and
  not unrevealed: `fracture-count-excludes-unfracturable`; the Abyss mark
  counts and may be picked: `abyss-mark-fracturable`) and a target among
  them. Its odds are the targets' share of those modifiers, the mark
  included (`fracture-equally-likely`). The step is certain when every
  modifier it can pick is a target. No class is known to be unfracturable
  (`fracture-any-class`, a simulator reading the route names). Hit: the
  first target among them, in the item's order, becomes fractured.
- **`remove-down`**: open while the item holds at least two unfractured
  modifiers and one of them is a removable non-target (§ "Slot
  accounting"). Its side rule is `unwanted` (below). Its alternatives, in
  order, are an Orb of Annulment with `side-omen` and a plain Orb of
  Annulment, which fit as in § "Removals". There is no whittle: Omen of
  Whittling's Chaos Orb adds a modifier back. Certain and hit are as for
  `remove-unwanted`.
- **`reroll`**: open while the item holds exactly one unfractured
  modifier, that modifier is neither a target nor unrevealed, and a target
  is missing. Its alternatives are `perfect-chaos-orb`,
  `greater-chaos-orb` and `chaos-orb`; the first that fits is taken.
  Whether a grade's minimum modifier level allows the target is the
  engine's floor check; the model has none. A Chaos Orb fits when it can
  add some missing target. That target must be from the base pool, not the
  one the `essence` binding claims, and share no family with a modifier
  that stays. The removed modifier's family may come back
  (`chaos-replacement-family`). It must also land on a side with a free
  slot once the removal is made (`chaos-replacement-side`). Hit: the first
  such target, in target order, replaces the one modifier. Landing another
  target is a hit as well. A miss leaves another non-target, which is the
  same state again.

**With only the fractured modifier left**, the reroll is not open. The
side slam adds first, and a filler from a missed slam is what the reroll
then takes. A Chaos Orb on such an item adds a modifier and removes none
(`chaos-only-fractured-adds`, simulator (Craft of Exile 2), not measured
in game): the plain Chaos Orb step of `rare-clean-then-slam` and
`close-a-side` counts it so (§ "Regal, Alchemy and Chaos in state
order"), and the reroll's own step stays closed there.

**Side rule `unwanted`** (for `remove-down`): a side that holds a
removable non-target. A side whose unfractured modifiers are all
non-targets comes first. Among those that remain, the side with more
removable non-targets wins, and a tie goes to the prefix side. The
annulment with `side-omen` then fits only where the other side holds a
target an annulment could take, as in § "Removals".

**Limits** come from the item (`ch-data`'s `item_affix_limits`): a rare
jewel's two and two (`rare-jewel-two-two`, in-game check 7), a base
implicit's change (the Dusk, Gloam, Penumbra and Tenebrous bases) and a
Contempt liquid emotion's. The model reads them from the case (`limits`).

**Beside a Forgemark or Bloodmark** (added 2026-12-22; a rule of ours).
`remove-down` and `reroll` are not open while the item holds one. Both need
the item down to one unfractured modifier, and the mark is an unfractured
modifier the route keeps for the forge, so going down to one would have to
take it. The route goes on with its other steps (`remove` where a side is
blocked, the last-target desecration, the slams).

**Grades on a jewel.** A jewel's modifiers have one level each, so a grade
with a minimum modifier level only adds cost there. On Jewels such a grade
(Greater and Perfect) does not fit, and the next alternative, the plain
orb, is taken. This is the engine's rule since part 1, now in the model
too. A jewel's pools have no weights, so its reroll's odds are unknown,
with that reason.

**What a hit and a miss lead to.** Every step a reroll route previews says
it (`hit`, `miss` in the case file; § "Route chance and expected uses"
reads them):

| Step | `miss` |
|---|---|
| a removal (`remove-down`, `remove-unwanted`, `remove-desecrated`) or a swap | `none` when certain, else `target-lost` |
| `fracture` | `none` when certain, else `fractured-non-target` |
| `reroll` | `repeat` |
| an add with an Exalted Orb, Augmentation or Transmutation | `filler` |
| a reveal | `wrong-reveal` |
| a fill, a desecration, a magic-to-rare essence, a mark step, a last-resort mark step, the forge with no awaited target | `none` |
| the forge with an awaited target | `failed` |

`hit` is `done` on the last step of a complete route, `split` on a
removal that splits into outcomes (§ "Safe swaps"; the record is defined
in § "The reroll cases"), and `next` otherwise. A split removal's `miss`
follows the table like any removal's: `none` when certain. Inside an
outcome, `hit` is `done` on the last step of a complete outcome and `next`
otherwise. This is our rule for the record, not a fact about the game.

### The reroll cases

`apps/crafting-helper/crates/ch-engine/tests/items/slots/reroll-cases.json`
holds them, in the form `cases.json` uses plus the keys above. For each of
the two blueprints it records the route the model previews, or its
rejection. The engine reproduces each on a constructed item text. A
difference is settled here, never by editing the file.

**The record of a split removal** (added 2026-12-18, our rule for the
record, not a fact about the game). A removal, an annulment's or a swap's,
whose possible takes leave different things behind (§ "Safe swaps") is
recorded as one step with outcomes, not as one fixed take:

- The step records `hit` as `split` and carries `outcomes`. It is the
  last step of the list it is in; what follows it is recorded per
  outcome.
- An outcome has `share`, `leaves`, and the rest of the route from there
  in the form a route already has: `complete` and `steps`, or `rejected`
  with its kind when that outcome cannot finish. Its `steps` may end in a
  split again.
- `share` is the outcome's chance given that the removal took a
  non-target, so the shares of one step sum to 1 (by
  `removal-equally-likely`, not established). It is a number, compared
  within 1e-9 as the numbers of `route-chance.json` are. A share among
  everything the removal may take, a target included, is not used: every
  other step of a preview reads "if the earlier steps hit".
- `leaves` is what the outcome leaves behind, by the two differences §
  "Safe swaps" names, as two lists of missing targets (their aliases, in
  target order): `swap_conflict`, the missing targets whose swap currency
  a modifier left on the item conflicts with, and `family_excludes`, the
  missing targets a later add must bring whose family a modifier left on
  the item holds. Both are empty when nothing is left behind.
- Outcomes come in an order the item's listing cannot change: fewer
  entries in `leaves` first, then `swap_conflict` and then
  `family_excludes` compared by their targets' places in target order.
- A swap step inside an outcome carries `reach`, the product of the
  shares on the way to it. A swap on no outcome has no `reach` key.
- The route's own `complete` is true when every outcome is complete, at
  every depth. `fractured_slot` stays on the route alone.
- A removal whose possible takes all leave the same thing behind records
  what any removal records: no `outcomes`, `hit` `next` or `done`.
- The step cap of § "Projection" counts the steps on one way from the
  start to an end.

- **`reroll-fractured-start`**: a ring with a fractured target and a junk
  prefix and two junk suffixes. A prefix target and a suffix target are
  missing. `chaos-reroll`: two certain plain annulments (the suffix side,
  then the prefix side), the Perfect Chaos Orb loop, then the last-target
  desecration on the suffix side and its reveal. `chaos-reroll-fracture-first`:
  `no-start-fits`.
- **`reroll-unfractured-start`**: the same ring, its prefix target not
  fractured. `chaos-reroll-fracture-first`: the Fracturing Orb (one target
  among four, not certain), then as above. `chaos-reroll`: two certain
  Dextral annulments, a plain annulment on the prefix side that may take
  the target (`target-lost`), then the prefix slam with Sinistral
  Exaltation and the last-target desecration. The target was kept, so no
  Chaos Orb.
- **`reroll-bought-fractured-base`**: a rare dagger with a fractured target
  prefix and one junk suffix, the suffix target missing. `chaos-reroll`:
  the Chaos Orb loop alone. No v2 blueprint names the class.
- **`reroll-jewel-two-two`**: a rare jewel, two slots a side, holding a
  fractured target and a junk prefix and two junk suffixes. Two certain
  annulments, then the plain Chaos Orb.
- **`reroll-fractured-non-target`**: a ring whose fractured prefix is junk
  (`fractured_slot` prefix). One certain annulment, the Chaos Orb loop, the
  prefix slam and the last-target desecration.
- **`reroll-safe-swap`** (refused): a ring with a fractured target prefix;
  its suffixes are the suffix target's lower tier and a junk, and the
  suffix target's swap is Essence of Hysteria. The swap is refused on the
  item as it stands (the lower tier conflicts). A certain annulment (it
  takes no target) takes the lower tier or the junk, one chance in two
  each (`removal-equally-likely`), and the two leave different things
  behind (§ "Safe swaps"), so it splits. The lower tier gone, the swap is
  certain and comes in place of the Chaos Orb loop. The junk gone, the
  lower tier stays and the swap is still refused, so the Chaos Orb loop
  rerolls the lower tier (the target may come back in its family,
  `chaos-replacement-family`). The route's chance and its expected uses
  count both outcomes. Recorded: one step, the plain annulment on the
  suffix side, certain, `hit` `split`, `miss` `none`; first the outcome
  with `share` 1/2 that leaves nothing, the swap with `reach` 1/2, `hit`
  `done`; then the outcome with `share` 1/2 whose `swap_conflict` is the
  suffix target, the Perfect Chaos Orb reroll, `hit` `done`, `miss`
  `repeat`. `route-chance.json`'s chain `swap-replaces-loop` is this
  route.
- **`reroll-safe-swap-order`**: the same ring with its two suffixes listed
  the other way round. Its outcomes, chance and expected uses are those of
  `reroll-safe-swap`: the order the item lists its modifiers in decides
  nothing.
- **`reroll-safe-swap-nested`**: the same ring with a third suffix, a junk
  of a family of its own. The same first step splits three ways and two of
  them leave the same thing behind, so it has two outcomes. The lower tier
  taken, `share` 1/3: the swap at once, certain, `reach` 1/3. Either junk
  taken, `share` 2/3 (their shares summed), `swap_conflict` the suffix
  target: a second certain plain annulment on the suffix side, which
  splits again, 1/2 and 1/2, into the swap with `reach` 1/3 (2/3 times
  1/2) and the Perfect Chaos Orb reroll.
- **`reroll-safe-swap-forced`**: the same ring under `forced`. The swap
  comes first, its removal the lower tier.
- **`reroll-swap-lowest-loss`**: a ring with an unfractured prefix target,
  a junk prefix and a junk suffix, and Essence of Hysteria for the suffix
  target. The plain swap may take the prefix target (one chance in three);
  with Omen of Dextral Crystallisation it can take only the junk suffix, so
  it is certain on the item as it stands (`placed` `certain`). Until
  2026-12-23 it was taken without the omen, at the lowest loss, which the
  id still says; the next case holds that rule.
- **`reroll-swap-both-omens-blocked`**: the same ring with both
  Crystallisation omens blocked. No state makes the swap certain, so it is
  taken on the item as it stands, one chance in three of losing the prefix
  target (`placed` `lowest-loss`): the route from before the omens.
- **`reroll-swap-omen-other-side`**: a ring with an unfractured suffix
  target beside the free slot of the missing one, and two junk prefixes.
  Omen of Sinistral Crystallisation holds the removal to the prefixes, the
  side the swap's modifier does not land on: certain.
- **`reroll-swap-targets-both-sides`**: a ring with an unfractured target
  and a junk on each side, the suffix target's swap Essence of Hysteria. No
  side is safe, so no omen is named and the plain swap is taken where its
  chance of losing a target is lowest. In the fracture-first route the
  Fracturing Orb's hit keeps the prefix target for good, so after it the
  prefix side is safe and the swap goes with Omen of Sinistral
  Crystallisation.

## Safe swaps

Added 2026-12-17. A swap currency whose added modifier is a target is
taken at the first state of the route where every modifier its removal may
take is a non-target. If the route has no such state, a chaos reroll
blueprint (one with a `reroll` step) takes it at the state with the
lowest chance of losing a target, and the step says that chance and why
this point was chosen; any other blueprint does not take it (below,
"Only where it is certain"). The reroll state (a fractured target
and one non-target) is such a state when its non-target does not conflict
with the swap: there the swap is certain and replaces the Chaos Orb loop
for its target. Whether the route reaches that state with such a
non-target is not certain: it depends on which modifier the removals
before it took (below). This extends § "Certain removals first"; it does
not replace it.

**With a Crystallisation omen** (added 2026-12-23, the owner's request).
Omen of Sinistral (Dextral) Crystallisation keeps a swap's removal to the
prefixes (suffixes): `side-crystallisation`, documented, for a Perfect
essence and an alloy; `crystallisation-special-essences`, simulator, for
the single-tier essences. So a swap that might take a target becomes
certain where one side holds something to take and no target that can go.
The `swap` step has two alternatives, in this order: the target's swap
currency alone, and the same currency with `side-omen`, whose side the rule
`safe` gives (§ "Side rules"). Among the alternatives that fit, the step
takes the first whose removal is certain, else the first that fits.

- So the plain swap is taken wherever its own removal is certain (the omen
  costs extra), and the omen only where it alone makes the removal certain.
  It never merely lowers a chance of losing a target: with a target that
  can go on both sides neither side is safe, and the plain swap is what is
  left. This is our rule.
- The omen's side is not where the modifier lands. The target is placed on
  its own side, and the step's side is that one.
- What does not fit: an omen for the other side while the target's side is
  full, a swap with nothing it may take, and under `forced` an omen whose
  side does not hold the conflicting modifier (§ "Swap currency and modifier
  conflicts"). A refused conflict refuses both alternatives.
- **An unrevealed desecrated modifier is left alone** (since 2026-12-24) by
  the `swap` step of every blueprint, whichever target it waits for. Two more
  swaps do not fit: one whose omen would keep the removal to a side holding an
  unrevealed modifier it could take, and one, with or without the omen, whose
  removal has nothing but an unrevealed modifier to take. The route paid for
  that modifier and has yet to reveal it, so on its own it is no reason to
  swap. With another modifier to take, the plain swap is left as it is without
  the omen: the unrevealed one counts among those it may take, as a non-target,
  so the swap can still be certain to place its target and take the
  unrevealed one, 1 time in n with n modifiers to take. An essence's or
  alloy's step says so (above, "The essence swap and an unrevealed modifier"). This is
  our rule, not a game fact: in the simulator the removal does take one
  (`crystallisation-special-essences`).
- A Forgemark or Bloodmark on the omen's side counts among what the removal
  may take (`swap-removal-takes-mark`), as for the plain swap; one on the
  other side is out of its reach.
- With the omen on the blocked list, or with a currency the omens do not
  name (a liquid emotion), only the plain alternative is left, and the
  route is the one planned before the omen was added. The step is then
  taken by its first alternative, so nothing is reported as a fallback.
- A `swap` step that lists the plain alternative alone is still allowed,
  and works as it did.

**Which blueprints carry it.** Since 1.0.2 every state-ordered blueprint
but `fractured-essence-swap` has one `swap` step: the two chaos reroll
blueprints, and `close-a-side`, `rare-clean-then-slam`,
`essence-desecrate-double-slam`, `magic-augment-essence`,
`body-armours-single-prefix` and `weapons-physical-generic`. Each of the
six names the facts the chaos reroll names for its swap
(`removal-equally-likely`, `essence-full-side-removal`, `family-excludes`,
`swap-family-refused`, `crafted-second-refused`). The rules below are the
same on every one but where the next paragraph says otherwise. Where the
step is listed changes nothing about when it is taken; it is listed after
the blueprint's `remove` step (after `light-last` in
`weapons-physical-generic`, which has none), so that an annulment or a
Chaos Orb sits between it and an `essence` step, as `ch-blueprint` asks of
two crafted steps. The swap needs a rare item, so on a magic start it
waits until the item is rare. `fractured-essence-swap` has none: its
essence swap is its own step (§ "The side-only recovery loop"), and the
owner's question about adding one is open.

**Only where it is certain, off the chaos reroll.** Added 2026-12-19. On a
blueprint with no `reroll` step the swap is taken only at a state where
its removal is certain (`placed = certain`); the lowest-loss fallback is
the two chaos reroll blueprints' alone. Such a route always has a way on
that costs no target (a reveal, a slam), where a chaos reroll's
alternative is an open-ended Chaos Orb loop, so a swap that may remove a
target is a worse step there than none. On these blueprints a state where
an unrevealed desecrated modifier waits for the swap's target is no swap
state either, even when every modifier its removal may take is a
non-target: the route desecrated for that target, and its reveal comes
next. (A swap that could take only an unrevealed modifier, or whose omen
would keep it to a side with one, does not fit on the reroll either: above,
"With a Crystallisation omen".) A route that adds rather than removes reaches
a certain state where the swap's side is full of non-targets, where a
Crystallisation omen can hold the removal to a side with a throwaway, no
unrevealed modifier and no target that can go, or where a `forced` conflict's
removal takes a non-target. With the omen that is every item with its targets
that can go on one side, a throwaway and nothing unrevealed on the other, and
room for the swap's modifier once the removal is made; until 2026-12-23,
without it, most items took no swap. This is our rule, a judgement on craft
order, not a game fact. The chaos reroll blueprints place the swap as before.

- **The step**: `swap`, an `add-wanted` step whose alternatives resolve to
  a target's swap currency, alone and with `side-omen` (above, "With a
  Crystallisation omen"). It aims at the first missing
  target, in target order, whose swap currency is not on the blocked list; a
  missing target only an essence or alloy adds goes before the others (§ "A
  target only an essence or alloy adds").
  A currency aims at a target only when the currency's value ranges are
  equal to those of the pool tier the data matches it to, which makes the
  number of lines equal too; line text is never compared. A currency
  matched to a tier whose value ranges differ (a hybrid modifier, or other
  values) aims at nothing, since what it adds is not that target. This is
  our rule. An alternative fits when §
  "Swap currency and modifier conflicts" lets that currency, with its omen,
  be used on the item.
- **A removal split by what it leaves behind.** Which modifier an Orb of
  Annulment, or a swap's removal, takes among those it may take is random,
  each equally likely (`removal-equally-likely`). Where the modifiers it
  may take differ in what they leave behind for a later step, the removal
  is never projected as taking a fixed one. It splits into outcomes, one
  per modifier it may take, each with its share; modifiers that leave the
  same thing behind are one outcome with their shares summed. Two things
  left behind count as different: a modifier sharing a family with a
  missing target's swap currency's modifier (the swap's conflict, §
  "Swap currency and modifier conflicts"), and a modifier that stays on
  the item sharing a family with a missing target a later add must bring
  (`family-excludes`). A modifier a Chaos Orb reroll then replaces does
  not exclude its own family (`chaos-replacement-family`), so before a
  reroll only the swap's conflict splits a removal. Where every modifier
  the removal may take leaves the same thing behind, the projection's one
  take stands (§ "Projection"), and the order the item lists its
  modifiers in changes no result.
- **Where it goes.** It is not picked by file order. Before every pick, the
  route is projected without the swap from the item as it stands (§
  "Projection"), each removal split as above, which gives every state the
  route can reach before each step, the item as it stands first, with the
  chance of reaching it. The swap is the next step when it fits on the
  item as it stands and its removal is certain there. Otherwise it waits
  while a later state of the projection, on any outcome, has it fitting
  with a certain removal; the route goes on with the pick made without
  it, and the swap is picked afresh on each state it reaches. With no such
  state on any outcome, a chaos reroll blueprint takes it at the fitting
  state with the lowest chance of losing a target, the earliest on a tie;
  any other blueprint does not take it, and on one a state where an
  unrevealed desecrated modifier waits for its target is passed over
  (above, "Only where it is certain"). An awaited target never takes the
  lowest-loss state (§ "The last-resort mark"). The walk stops, on
  each outcome, at the first state where its target is no longer missing.
  On an outcome where it fits nowhere it is not taken, and the route goes
  on without it (a Chaos Orb loop for its target, say). Where it fits on
  no outcome it is never taken, and its reason (the conflict, a crafted
  modifier, a full fractured side) is the guide's.
- **The record**: `side`, where the modifier lands; `omens`, the
  Crystallisation omen where it is used; `certain`, and `placed` set to `certain` or
  `lowest-loss`, which is why it was taken there (`lowest-loss` on a
  chaos reroll blueprint only). A swap reached on only
  some outcomes of an earlier removal also records `reach`, the chance of
  reaching it: the product of the outcomes' `share`s on the way to it (§
  "The reroll cases"). A swap on no outcome has no `reach`.
- **Hit**: under `forced` the removal takes the conflicting modifier.
  Otherwise it is a removal like any other: split as above where the
  modifiers it may take leave different things behind, else the first
  non-target it may take, in the item's order (prefixes first, fillers
  last). The target is then placed as the item's crafted modifier.

In the shipped data a swap currency can be aimed at a target in few
places. Essence of Hysteria can, in 12 classes (Amulets, Belts, Body
Armours, Boots, Bucklers, Crest Shields, Foci, Helmets, Quivers, Rings,
Targes, Tower Shields). So can the liquid emotions on Jewels. These are the
targets a class pool holds; the ones no pool holds, the alloys' among them,
are § "A target only an essence or alloy adds"'s. No alloy
can aim at a pool target: the data tool pairs an essence, alloy or liquid
emotion with a tier
only when the tier's value ranges equal the entry's and exactly one tier
of its kind, family and item level does, and no alloy entry meets that.
The Celestial Alloy, for one, adds a hybrid modifier, maximum Mana
at 142 to 188 with one level of all Spell Skills, where the maximum Mana
tier of its item level is 249 to 298 on Staves and 125 to 149 on Wands
and has one line, so it is paired with nothing (until 1.0.1 the tool
paired a lone candidate without comparing values, and matched it to that
tier). 143 essence entries of the Perfect group that are not alloys, and
all 127 alloy entries, match no pool modifier. Of the 1,302 matched
(entry, variant) pairs, none has value ranges that differ from its
tier's. Line text differs on 330, all of essences that remove nothing and
carry a generic line (one that names three attributes, matched to a tier
that names one); among the swap currencies, the ones that remove a
modifier, no line differs. Counted on `data/classes/*.json`, 2026-12-18
(static reading of our data), with:

```sh
py -3 -c "import json,glob;D=[json.load(open(p,encoding='utf-8')) for p in glob.glob('apps/crafting-helper/data/classes/*.json')];P=[(e,v,x,{q['id']:q for q in d['mods']}[x['mod']]) for d in D for e in d['essences']+d['liquid'] for v,x in e['matches'].items() if x];E=[e for d in D for e in d['essences'] if not any(e['matches'].values())];print(len(P),'pairs;',sum([t['values'] for t in q['tiers'][v] if t['tier']==x['tier']]!=[e['values']] for e,v,x,q in P),'unequal;',sum(e['lines']!=q['lines'] for e,v,x,q in P),'other lines;',sum(e['group']=='perfect_essence' and not e['alloy'] for e in E),'Perfect-group and',sum(e['alloy'] for e in E),'alloy entries unmatched')"
```

The engine keeps its own guard all the same: a currency aims only where
its value ranges equal the matched tier's, so a later data refresh that
brings an unequal pair cannot aim it. The rule is written for every kind
of the conflict table, so the engine's state order gains the alloy and
the liquid emotion swap beside the essence swap.

## Route chance and expected uses

Added 2026-12-17. The model and the engine both implement this section:
the model over abstract chains, the engine over its routes.

**The chain.** A state is the slot model's item state: the targets
present, the fillers per side, and the fractured, desecrated and
unrevealed flags, and for each filler the family that matters to the
route, if it has one: shared with a missing target's swap currency's
modifier, or with a missing target a later add must bring (§ "Safe
swaps", a removal split by what it leaves behind). Two fillers that
differ only in a family nothing on the route reads are the same state;
a filler that conflicts and one that does not are not. From each state the route's own next-step pick gives one
step with a distribution of outcomes. A route has three kinds of terminal
state: done; failed (no candidate, or a target can no longer fit); and
unknown (the step's odds are unknown).

**What a miss leads to**, per step kind (the `miss` of § "Chaos reroll"):

- A Chaos Orb reroll of the one free modifier returns to the same state,
  so its average tries are 1/p. Landing another target is a hit for that
  target.
- An add that misses leaves a filler on the side it landed on, the sides
  split by their pool weights.
- An uncertain removal takes a target with the share the removal's odds
  give, and the route goes on from the item without that target. A swap
  is an add after such a removal. A removal split by what it leaves
  behind (§ "Safe swaps") leads to one state per outcome, with its share.
- An essence swap whose removal may take a target (added 2026-12-18):
  each modifier its removal may take is equally likely. Taking a
  non-target is the hit; taking a target leaves the item without it, with
  the essence's own modifier placed, crafted, and the route goes on from
  that item (§ "The side-only recovery loop" below).
- A desecration is certain. A missed reveal leaves a wrong desecrated
  modifier, which Omen of Light removes before the bone is used again, or,
  where the `mark-missed` step is a candidate, a mark currency turns into a
  mark that keeps its slot (§ "Marks as recovery", added 2026-12-22).
- A missed fracture leaves a fractured non-target, never retried; on a
  chaos reroll route one that leaves a target no room ends the attempt
  (§ "A better route while guiding", A step whose miss ends the attempt).
- A certain convert cannot miss; an uncertain one's miss is not followed,
  so the route's chance is unknown (added 2026-12-19, § "A flux in state
  order").
- A Regal Orb or a plain Chaos Orb that misses leaves a non-target; the
  chain does not follow that miss, so a route that reaches one has an
  unknown chance, naming that step. An Orb of Alchemy's odds are unknown,
  so the same holds for a route that reaches one (added 2026-12-19, §
  "Regal, Alchemy and Chaos in state order").
- A manual step is certain and spends no counted currency.
- A mark step, either kind, and a forge with no awaited target are certain: a
  mark step spends one of its currency, the forge no counted currency (added
  2026-12-22).
- A forge with one awaited base-pool target ends the attempt either way: done
  with the chance its forge pool gives, failed with the rest. With two or more
  awaited targets, or a Bloodforged one, its odds are unknown, so the route's
  chance is unknown and its uses are the partial total up to the forge, the
  mark currencies among them (§ "The last-resort mark", added 2026-12-22).
- A removal that takes a Forgemark or Bloodmark is followed like any other
  take of a non-target: the item goes on without the mark. It is not a
  failed attempt (§ "Marks as recovery", added 2026-12-22).

**Solved exactly**, never simulated in the app. The chain is solved as an
absorbing chain. The results are the chance of reaching done, and the
expected uses of every catalogue item over one attempt, which ends at done
or failed. An omen counts once per use of its currency. Each step also
gets its average tries: its expected uses on an attempt that reaches it.
All of these hold within 1e-9. Over a state cap of 1,000 states the
route's chance is unknown with that reason. A chain that can loop for
ever, or whose step's chances do not sum to 1, is an error, not a number.

**Checked by simulation** (the model only). The model runs the same chain
with a fixed seed (20261217) and 20,000 tries. Every exact chance and
expected use must lie within four standard errors of its estimate. The
test is deterministic.

**Unknown never becomes a number.** A route that can reach an unknown step
has an unknown chance. It names that step and its reason: the first
unknown state a breadth-first walk from the start meets, outcomes in their
listed order. It also has a partial total: the expected uses up to the
first time the route reaches an unknown step. A missing price is the cost
workorder's half of the same rule.

**The label.** A route's chance carries its weakest link, weakest first:
unknown; estimate (a reveal, or a counted tier flagged `estimate`);
simulator-sourced weights; poe2db's weights from before 1.0
(`pre-1.0-weights`); poe2db's weights of a class that came with 1.0
(`poe2db-weights`, added 2026-12-24: Tower Shields, Crest Shields, Targes,
One and Two Hand Swords, Daggers and Traps. poe2db had no weight for any of
them on 2026-12-17 and first weighed Daggers by 2026-12-24; the other six
still show only its placeholder, so any weight it gives one of the seven is
from after 1.0). With none of these the route has no label. The engine takes
a label from the data on each chance, never from basis text.

**The recommendation** between the two routes of an unfractured start
(§ "Chaos reroll") is the route with fewer expected currency uses per
finished craft. That number is the expected uses of one attempt, every
catalogue item counted, over the route's chance; a failed attempt is
counted as starting again on a like item, and the app says that
assumption beside the numbers. When either route's chance or uses are
unknown, both are shown with what is missing and nothing is recommended.
A route that never finishes (chance 0) is never recommended, and a tie
recommends nothing. This is our rule (part 1's default 8), not a fact
about the game. The cost workorder compares cost instead once every
price is known.

**Shown**: the chance per try on every step, the average tries on a step
that repeats, and the whole route's chance. Multiplying the per-step
chances is the baseline that the chain differs from on a route with a
loop: the recorded `reroll-fractured-start` chain finishes every time,
while the product of its steps' chances is 0.02.

**The parity file.**
`apps/crafting-helper/crates/ch-engine/tests/items/slots/route-chance.json`
records abstract chains. Each has states, each step's outcomes with their
chances (some unknown), the catalogue items a use spends, and an optional
label. It records the values worked from this section: the chance, the
label, the expected uses, the tries per step, the unknown step and the
partial total. It also records recommendations between pairs of chains.
The model's `check` and the engine's solver both reproduce them. The model
has no weights, so a case gives its chances. The engine's own numbers on
shipped data are pinned by engine tests.

### The side-only recovery loop

Added 2026-12-18 (the owner's rule, folded into 1.0.2). On a full item a
miss on one side is recovered on that side alone: the side is annulled
with that side's omen, or a wrong desecrated modifier is taken with Omen
of Light, and the lost target is added again. The chain above already
holds every step of that loop; what this section adds is the one miss
that was not followed, and the rules that keep the loop within the facts.

**An essence swap's miss.** A Perfect essence (or Essence of Hysteria and
the other special essences) on a full side removes one modifier from that
side and adds its own (`essence-full-side-removal`, simulator). Each
modifier it may take is equally likely (`removal-equally-likely`, not
established); a fractured one is never taken (`fractured-not-removed`,
documented). When the take is a target, the item loses it and holds the
essence's modifier, crafted. That is a state of the chain like any other,
and the route's next pick goes on from it; before 2026-12-18 the engine
called it "not followed" and the route's chance was unknown.

**State order never desecrates a full side.** A desecration asks a free
slot on its side (§ "What each crafting item does to the slots", the
`desecrate` row), so it is never a candidate while that side is full.
When the side holding the missing desecrated target is full, the route
frees a slot first with the blueprint's `remove` step, whose miss (a
target taken) the chain already follows as an uncertain removal. So the
loop's recovery before a desecration is that annulment's miss, not a
desecration's. `full-desecration-same-side` (simulator) is the fact
a full-side desecration would need; the chain does not need it, because no
state-ordered route reaches one, and no blueprint relies on it for this
loop.

**The route's own picks recover.** No new goal or step does the
recovery; the existing ones do, picked afresh from each state:

- the blocked side's annulment: Omen of Sinistral (Dextral) Annulment
  keeps it to the prefixes (suffixes) (`side-annulment`, documented) when
  the other side holds a non-fractured target to protect (§ "Removals"),
  a plain annulment otherwise;
- Omen of Light for a wrong desecrated modifier (`light-removes-desecrated`,
  documented), then the bone again;
- the step that adds the lost target again: the bone for a desecrated
  target (an item holds one desecrated modifier, `one-crafted-one-desecrated`,
  documented), a side exalt, or the essence for its own modifier. The
  essence is used again only once its first modifier is gone: an item holds
  one crafted modifier (`one-crafted-one-desecrated`), and a second crafted
  currency is refused while the first stays (`crafted-second-refused`,
  simulator).

The chain counts each pass of the loop in the route's chance and its
expected uses, so a route that can lose a target and win it back shows how
many essences, annulments, omens and bones it spends on average. The
recorded chains `swap-miss-side-recovery` and
`full-side-desecration-recovery` in `route-chance.json` work the loop by
hand.

**A lost target with no step to add it again is failed**, not a loop: when
no candidate of the route can add it (no essence binding, no bone, no side
exalt for it), the state is the failed terminal state, as before
(`recovery-without-readd`).

**The repeatable step takes the last slot.** When an essence swap that
may take a target and a desecration or a side-omen exalt of the same side
are both candidates, the swap goes first, and the repeatable step (the
bone, whose wrong reveal Light takes off) fills the last slot. In the
shipped state-ordered blueprints the essence step is already listed before
the desecration, and § "Certain removals first" keeps an uncertain swap in
its file-order place, so this is the order the rules give, not a new
reordering.

**An essence-only target** (added 2026-12-18, 1.0.2). A modifier that only
a Perfect or special essence adds, held by no class pool, is placed by no
step but its essence's swap: once the swap's binding holds it, its add is
certain, and its only risk is the swap's removal, which the loop above
follows like any other (`essence-full-side-removal`, simulator;
`removal-equally-likely`, not established; `fractured-not-removed`,
documented). It is the item's one crafted modifier
(`one-crafted-one-desecrated`), so a craft holds one essence-only target,
and an annulment that takes it leaves a lost target like any other:
recovered when a step of the route adds it again, failed otherwise. No
fact is relabelled by it. Since 2026-12-24 an alloy's own modifier is such a
target too, and the general `swap` step places either kind (§ "A target only
an essence or alloy adds").

**Both takes of an essence swap** (added 2026-12-18, the owner's
decision). An essence swap's removal may take a revealed desecrated
non-target as well as an ordinary one (`essence-takes-desecrated`, not
established: the owner's account). The chain follows both: where the swap
is not a safe swap, has a bound target, no `forced` conflict decides its
removal, and its removal's side holds a revealed desecrated non-target
beside at least one other non-target, the hit splits by the number k of
non-targets it may take, each equally likely (`removal-equally-likely`):
the desecrated one is taken 1 time in k, the projection's own take k − 1
times in k, and the outcomes where it takes a target stay as they were.
The projection, the preview and the step view keep their one take. An item
holds one desecrated modifier (`one-crafted-one-desecrated`), so a
revealed and an unrevealed one never meet, and an unrevealed one keeps its
survival handling. On `fractured-essence-swap` the take of the desecrated
modifier leaves its side full again, so the route annuls that side before
it desecrates. When that annulment takes the essence's modifier, its side
has a free slot, and the blueprint's `essence-crystallised` step adds the
modifier back. That step is not tied to the loss: it is picked whenever
the essence target is missing, the target side has a free slot, the
plain essence swap is not certain and the essence with a
Crystallisation omen is certain (its removal can take only non-targets
on the omen's side, or under a `forced` conflict the one conflicting
modifier: the engine's `certain_removal` in `state_order.rs`), whether or
not an earlier essence
placed the modifier, so a rare that never held it opens with the step
too. Since 2026-12-23 the step's side rule is `safe` (§ "Side rules"): the
omen is the target side's where that side holds a throwaway and no other
target that can go, else the other side's where that one does. When neither
side is safe, both swaps are uncertain and the plain `essence` step, first
in file order, runs. The removal is taken from the omen's side only
(`side-crystallisation`, documented, for a Perfect essence;
`crystallisation-special-essences`, simulator, for Essence of
Hysteria and the other special essences). There it can take only a
throwaway, never the fractured modifier (`fractured-not-removed`), so the
re-add is certain and the route goes on to the desecration. After an
annulment that emptied the essence's side of throwaways, the other side's
omen brings the modifier back where that side holds one. The recorded
chain `essence-swap-desecrated-take` works it by hand: on the owner's
Talisman the route is certain, Perfect Essence of Ice is used 1.25 times on
average, Omen of Sinistral Crystallisation 0.25 times and Omen of Sinistral
Annulment 0.5 times.

**The labels.** A chance that follows a swap's miss rests on
`removal-equally-likely` (not established) and `essence-full-side-removal`
(simulator); its basis says so, as the swap's survival basis does. No fact
is relabelled here.

### A better route while guiding

Added 2026-12-20 (the owner's rule, folded into 1.0.2). While the app
guides a craft, an outcome can land a target its step was not planning
on. This section is the app's rule for when it then puts other routes
beside the current one. It is our rule over numbers the chain above
already gives, not a mechanism of the game: it adds no fact to § "Facts"
and relabels none, and the Python slot and cost models are not extended
for it. Each claim says what it rests on.

**The windfall** (our rule). After a hit or a miss, a target the outcome
gained is a windfall when either holds:

1. the step was not aiming at it; or
2. the step aimed at it and at least one other target, and an aimed
   target still missing after the change has a known start weight lower
   than the gained one's: the outcome landed the harder of the two.

"Harder" is the fractured-base note's comparison: each target's start
weight at the floor in force, read from the modifier data with that
data's own label, a higher known weight (a rarer 1 in N) harder, and a
default or unknown weight never harder nor easier. A step that aimed at
one target and gained it is an ordinary hit: no windfall. An unexpected
change raises none: the guide is at re-plan already, and ending the craft
plans from the item, where the fracture offer is shown
([`ui-design.md`](../crafting-helper/ui-design.md) § "Mode planning").

**The remainder** (our rule; its numbers are this section's chain).
Finishing the current route is the guide's own blueprint planned from the
item as it now is, with the blueprint's `[[start]]` conditions skipped: a
route in progress often no longer meets its own start conditions (after
its fracture, a fracture-first route's `fractured = false` fails). Every
check about the item and the targets stays: the class, the targets
fitting their side, a fractured non-target's slot for a reroll route. A
state-ordered blueprint gets its projection, chance and expected uses
from the same code a plan runs after its start check. A listed
blueprint's chance stays unknown, for the reason every listed route's is.
Positive control: at a guide's start, on the item it started on, the
remainder's chance and expected uses equal the planned route's.

**The alternatives** (our rule). With a windfall and the guide still
active, the app plans the item as it now is with the guide's targets and
blocked list, leaves the guide's own blueprint out, and takes at most
two:

- *fracture the gained target*: the best route whose first step is the
  Fracturing Orb, only when the gained target is among the modifiers the
  orb can fracture. The owner's "fracture it onto a new base" is read as
  a Fracturing Orb on the item as it now is, which makes the item itself
  the fractured base, as the "From a fractured base" note uses the word
  (the default in force until the owner answers otherwise; the orb's own
  rule is `fracture-four-mods`, documented);
- *another route from this item*: the best of the other routes.

"Best" within a kind is the fractured-base note's order: the lowest cost
per finished item when the cost is on and every candidate of that kind
has a full number, otherwise the highest known chance; ties go to plan
order.

**The gamble** (`fracture-equally-likely`, simulator). A fracture
alternative carries the orb's odds: the gained target's own share, one
over the modifiers the orb can fracture, and the chance it fractures any
target, the targets among them over their number. Both rest on
`fracture-equally-likely`, so wherever they are shown they carry
`simulator (Craft of Exile 2), not measured in game` and are never called
measured. What the pool leaves out is named with how that is known, as
the `fracturing-orb` row of § "What each crafting item does to the slots"
gives it (`unrevealed-unfracturable`, simulator;
`fracture-count-excludes-unfracturable`, not established). The Mark of
the Abyssal Lord is in the pool like any other modifier, so both stay known
beside it (`abyss-mark-fracturable`, simulator).

**Better** (our rule). An alternative is better than the remainder when
either holds, and the app says which in words, the verdict alone (`More
likely`, `Cheaper` or `More likely and cheaper`; the owner, 2026-12-21:
not the whole sentence; the numbers are the Chance and Cost rows'):

- *more likely*: both chances are known, and the alternative's is higher
  by more than the chain's tolerance (1e-9);
- *cheaper*: the cost is on, both have a full cost per finished item, and
  the alternative's is lower by more than the cost comparison's tie
  tolerance (1e-9 of the larger, [`crafting-cost-spec.md`](crafting-cost-spec.md)
  § "Comparing routes").

With the remainder's chance unknown (a listed route, or a step whose odds
are unknown) nothing can be called better, so nothing is proposed: in
1.0.2 a craft on a listed route never gets a proposal.

**The best first** (our rule, the owner's 2026-12-20). The alternatives
are shown best first, after the remainder: by cost per finished item, the
lower first, when the cost is on, every alternative has a full number and
at least one is cheaper than the remainder; otherwise by chance, the
higher first and an unknown one last. Every alternative is better, so with
none cheaper each is more likely, and the chance is what sets them apart;
ranking those by cost would put a dearer route first. Ties keep plan
order. The first alternative alone is marked with what it is best at:
*Cheapest* when ranked by cost (*Cheapest, less likely* when another
column, an alternative or the remainder, is more likely by more than the
chain's tolerance, so the mark never claims both), *Most likely* when by
chance; and a lead line names it against the remainder, by both totals
per finished item or by both chances.

**The cost basis** (our rule; the prices are the cost spec's). The
remainder and the alternatives are costed as
[`crafting-cost-spec.md`](crafting-cost-spec.md) § "The cost in three
units" has it, each amount shown as one carried amount (its § "The cost as
one carried amount"), with no base price for any of them: the item is already
paid for,
as the fractured-base note's costs also leave the base price out. Per
finished item counts a failed attempt as starting again on a like item,
the assumption § "Route chance and expected uses" states for the
recommendation; the proposal states it beside its numbers. Under that
assumption a failed try can always be repeated, so every column shows
the least it can cost and its average to finish (the attempt over the
chance), each one carried amount. The least is one pass down the hit
path, the route's projection, every step landing on its first use: each
step's currency and its omens once, a manual step nothing, no miss, retry,
fallback or restart (`ch_engine::cost::least_spend`). At a split removal
the projection branches, and the pass goes on along the outcome whose own
pass costs least (fewer unpriced currencies first, then the lower total),
an outcome that cannot finish never taken: the route takes whichever the
game gives, so the least is the cheapest it can be (our rule). A currency
on the path with no price makes it a partial, `at least`. Wherever a step
can miss the least is below the average to finish; they are equal only
when no step can. Its average uses are counted the same way, to finish: one attempt's
expected uses over the chance. The comparisons (*cheaper*, the order, the
lead line) use the averages to finish, the totals per finished item.

**A step whose miss ends the attempt.** A Fracturing Orb's miss is never
retried: the fractured modifier stays. The chain follows each modifier
the orb may pick as equally likely, and the item it leaves goes on; for a
chaos reroll route, a fractured non-target that leaves a target no room
(§ "Chaos reroll", `fractured-slot-used`) is the attempt failing. So a
route whose orb can fracture such a non-target has a chance below
certain, and the proposal's Chance row shows that percent, never `always
finishes`; a fractured non-target that leaves room is followed to the end
and costs nothing in the chance (on `fracture/boots-five.txt` with
Movement Speed, Fire, Cold and Lightning Resistance the targets, the orb
hits three times in five, a fractured Life still finishes, a fractured
Dexterity leaves two suffix slots for three suffix targets: four in five;
`tests/route_chance.rs`
`a_fracture_miss_that_leaves_no_room_ends_the_attempt`, the engine's own
chain, not measured in game).

**The player chooses** (our rule). The proposal is shown only when at
least one alternative is better, side by side with the remainder. The
guide's route never changes unless the player chooses an alternative.
Keeping the current route dismisses the proposal until the next windfall;
the next kept outcome replaces or clears it, and ending the craft clears
it. A chosen alternative starts on the item as it now is with the same
targets, blocked list and base price, and the history is cleared, because
a state-ordered route numbers its steps from it. The overlay shows
nothing of the proposal.

## Representative crafts

Each case is an abstract item (rarity; per side the modifiers, each with an
alias, its role, target or junk, and whether it is fractured, desecrated or
unrevealed, and its level), its ordered targets (alias, side, pool, the
essence that adds it or none) and what must hold for each v2 blueprint.
"Junk" is a modifier that is not a target. `cases.json` writes the full
expected step lists, or only the first steps where spawn weights decide,
and each rejection's `kind`. A removal step there also records `certain`,
whether every modifier it may take is a non-target. Every case names its
`hardest` target, so a route that desecrates does not depend on odds the
model does not have; a target's essence is the essence id the engine's
floor picks, which the model takes as given (added 2026-10-29). A case
may name the sides on which its class has a desecrated modifier at the
item's level (`desecration_pool`, a list of `prefix` and `suffix`; absent,
both), for the last-target desecration's pool condition (added
2026-10-30). A desecrated-pool target may name its lord (`lord`:
`ulaman`, `amanamu` or `kurgal`, the lord every tier of the real modifier
its constructed item holds names), for the `lord-omen` rule, and the
class is then read for `lord-omen-classes` (added 2026-10-30, issue #40).
A difference between this list and the model
is a spec or model defect, never a reason to change the expectation.

- **`rare-2p1s-prefix-missing`** (the owner's craft of 2026-10-29): a rare
  with two target prefixes and one target suffix; a third prefix target is
  missing. The prefix side is reserved, the suffix side closable.
  - `close-a-side`: the last target, so desecrate on the prefix side with
    Omen of Sinistral Necromancy; then reveal with Omen of Abyssal Echoes.
    Done (issue #32's first test; it used to close the suffix side and
    slam).
  - `essence-desecrate-double-slam`: desecrate on the prefix side with Omen
    of Sinistral Necromancy; then reveal with Omen of Abyssal Echoes. Done.
  - `rare-clean-then-slam`: the same desecration and reveal. Done (it used
    to exalt with Sinistral Exaltation).
  - `magic-augment-essence`: rejected, `no-start-fits`.
  - Baseline: the listed `fill-desecrate-exalt` names a plain `exalted-orb`
    with no omen first, and an unrestricted exalt can land in the reserved
    prefix slot.
- **`rare-2p1s-necromancy-blocked`**: the owner's craft with
  `omen-of-sinistral-necromancy` on the blocked list. The last-target
  desecration is not a candidate, so each route is as it was before the
  rule.
  - `close-a-side`: fill the suffix side with an Exalted Orb, Omen of
    Greater Exaltation and Omen of Dextral Exaltation; then add the prefix
    with a Perfect Exalted Orb and no omen (one side open). Done.
  - `essence-desecrate-double-slam`: its `hardest` desecration falls to the
    plain bone, on the prefix side with no omen; then reveal with Abyssal
    Echoes. Done.
  - `rare-clean-then-slam`: add the prefix with a Perfect Exalted Orb and
    Omen of Sinistral Exaltation (one free slot, so no Greater). Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`body-armour-prefix-no-pool`**: the owner's craft on a body armour,
  whose class has no desecrated prefix (`armour-no-desecrated-prefix`;
  `desecration_pool` is suffix only). The last target is a prefix, outside
  the pool.
  - `close-a-side`: fill the suffix side, then add the prefix with a
    Perfect Exalted Orb and no omen, as above. Done.
  - `essence-desecrate-double-slam`: desecrate on the prefix side with
    Sinistral Necromancy, then reveal with Abyssal Echoes (its `hardest`
    desecration does not ask the pool; `necromancy-without-pool`). Done.
  - `rare-clean-then-slam`: add the prefix with a Perfect Exalted Orb and
    Sinistral Exaltation. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-desecrated-target`** (issue #32's second test): a rare whose
  prefixes are a revealed desecrated target and a target, and whose one
  suffix is a target; a third prefix target is missing. The item already
  has its desecrated modifier, so no route desecrates.
  - `close-a-side`: fill the suffix side, then add the prefix with a
    Perfect Exalted Orb and no omen. Done.
  - `essence-desecrate-double-slam`, `rare-clean-then-slam`: add the prefix
    with a Perfect Exalted Orb and Sinistral Exaltation. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-wrong-reveal`**: a rare whose prefixes are two targets and a
  revealed desecrated junk (a reveal that offered no target), and whose one
  suffix is a target; a third prefix target is missing.
  - `close-a-side`, `essence-desecrate-double-slam`,
    `rare-clean-then-slam`: an Orb of Annulment with Omen of Light, odds
    certain; desecrate on the prefix side with Sinistral Necromancy; reveal
    with Abyssal Echoes. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-wrong-reveal-same-side-exalt`** (2026-10-30, issue #37): a rare
  whose prefixes are a target and a revealed desecrated junk (a reveal that
  offered no target), and whose one suffix is a target; a second prefix
  target is missing, and the prefix side has one free slot. Omen of Light
  waits for the prefix exalt (§ "A wrong reveal waits for the same-side
  exalt").
  - `essence-desecrate-double-slam`, `rare-clean-then-slam`: add the prefix
    with a Perfect Exalted Orb and Sinistral Exaltation, the desecrated junk
    kept on the item. Done (Light used to come first).
  - `close-a-side`: the suffix side is closable, so fill it with an Exalted
    Orb, Greater and Dextral Exaltation; then add the prefix with a Perfect
    Exalted Orb and no omen (one side open). Done; Light never comes.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`magic-two-good`**: a magic amulet with a target prefix and a target
  suffix; missing a prefix an essence adds, a desecrated-pool prefix
  (Amanamu's) and two more suffixes.
  - `essence-desecrate-double-slam`: the essence; desecrate on the prefix
    side with Sinistral Necromancy and Omen of the Liege (`lord-omen`);
    reveal with Abyssal Echoes; add the two suffixes with a Perfect
    Exalted Orb and Greater, no side omen: the desecration filled the
    prefixes. Done (it used to name Dextral Exaltation too).
  - `magic-augment-essence`: the essence; add the two suffixes with a
    Perfect Exalted Orb, Greater and Dextral Exaltation; the desecrated
    prefix is then the last target, so desecrate on the prefix side with
    Sinistral Necromancy and Omen of the Liege and reveal with Abyssal
    Echoes. Done (it used to be rejected `desecrated-target-unplaced`; the
    Liege added 2026-10-30).
  - `close-a-side`, `rare-clean-then-slam`: rejected, `no-start-fits`.
- **`rare-fractured`**: a rare whose prefixes are a fractured target and
  two junk, whose one suffix is a target and the item's lowest-level
  modifier; a prefix target is missing. The prefix side is blocked.
  - `close-a-side`, `essence-desecrate-double-slam`,
    `rare-clean-then-slam`: each starts with an Orb of Annulment and Omen
    of Sinistral Annulment on the prefix side, odds certain (the fractured
    target cannot go; the whittle would take the suffix target); then
    desecrate on the prefix side with Sinistral Necromancy and reveal with
    Abyssal Echoes. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-one-target`** (#28): a rare whose prefixes are a target and a
  junk and whose suffixes are two junk, the lowest-level modifier a junk
  suffix; missing two prefixes and a suffix. The prefix side is blocked,
  the suffix side reserved.
  - `rare-clean-then-slam`: a Chaos Orb with Omen of Whittling and Omen of
    Sinistral Erasure on the prefix side, certain: the junk is the lowest of
    the prefixes, and the plain annulment that would otherwise fit may take
    the target (until 2026-12-24 that annulment, and still with the Erasure
    omen blocked); add the two prefixes with
    a Perfect Exalted Orb, Greater and Sinistral Exaltation; the suffix is
    then the last target, so desecrate on the suffix side with Omen of
    Dextral Necromancy and reveal with Abyssal Echoes. Done (it used to
    exalt the suffix with Dextral Exaltation).
  - `close-a-side`: rejected, `no-start-fits` (no side closable, both
    open).
  - `essence-desecrate-double-slam` (pinned in `cases.json`): its last
    step, the two prefixes after the suffix desecration and reveal filled
    the suffixes, names Greater and no side omen (it used to name Sinistral
    Exaltation too).
- **`rare-no-target`** (#28's belt): a rare with two junk prefixes and two
  junk suffixes; two prefix targets and two suffix targets.
  - `rare-clean-then-slam`: a plain annulment on the prefix side, then one
    on the suffix side; then the two prefixes with a Perfect Exalted Orb,
    Greater and Sinistral Exaltation, and the two suffixes with a Perfect
    Exalted Orb and Greater, no side omen: the prefix slam filled the
    prefixes. Done (the suffix slam used to name Dextral Exaltation too).
  - `essence-desecrate-double-slam` (pinned in `cases.json`): its last
    step, the one prefix after the suffix slam filled the suffixes, is a
    Perfect Exalted Orb with no omen (it used to name Sinistral
    Exaltation).
- **`magic-one-good`**: a magic item with a target prefix and an open
  suffix; missing a suffix and a prefix an essence adds.
  - `magic-augment-essence`: augment (the suffix), then the essence. Done.
- **`magic-good-and-bad`**: a magic item with a target prefix and a junk
  suffix; missing a suffix and a prefix an essence adds.
  - `magic-augment-essence`: starts with an Orb of Annulment and Omen of
    Dextral Annulment on the suffix side, odds certain.
  - `essence-desecrate-double-slam`: the same certain annulment first
    (§ "Certain removals first": the essence is the first candidate in file
    order, the removal a later certain one; it used to come after the
    essence); then the essence; desecrate on the suffix side with Dextral
    Necromancy; reveal with Abyssal Echoes. Done. With Omen of Dextral
    Annulment blocked the removal is a plain annulment that may take the
    target prefix, and the essence keeps its place.
- **`rare-certain-removal-first`** (2026-10-30): a rare whose prefixes are
  a fractured target and two junk, and whose suffixes are a target and an
  unrevealed desecrated modifier left by an earlier desecration (waiting
  for no known target); a prefix target and a desecrated-pool suffix
  target, the hardest, are missing. The prefix side is blocked.
  - `essence-desecrate-double-slam`: its `reveal` is the first candidate in
    file order, and its removal, an Orb of Annulment with Omen of Sinistral
    Annulment, is certain (the fractured target cannot go), so the removal
    goes first; then the reveal; then the prefix with a Perfect Exalted Orb
    and Sinistral Exaltation. Done.
  - `close-a-side`, `rare-clean-then-slam`: the removal is already the
    first candidate; then the prefix slam; the hardest is then the last
    target, so the waiting modifier is revealed with Abyssal Echoes. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-uncertain-removal-keeps-order`**: the control, the same item with
  the prefix target not fractured, so the annulment may take it, and
  `omen-of-sinistral-erasure` on the blocked list.
  - `essence-desecrate-double-slam`: the reveal keeps its file-order place;
    then the annulment, odds not certain; then the prefix slam. Done.
  - `close-a-side`, `rare-clean-then-slam`: as above, the annulment not
    certain.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-prefixes-full`** (2026-10-31, issue #42): a rare ring whose
  three prefixes are targets and whose one suffix is a target; two suffix
  targets are missing, one of them the hardest. The prefix side is full,
  so no exalt names a side Exaltation omen (§ "A side Exaltation omen with
  the other side full"). Two targets are missing, so nothing is the last
  target.
  - `rare-clean-then-slam`: add the two suffixes with a Perfect Exalted
    Orb and Greater, no side omen. Done (it used to name Dextral
    Exaltation too).
  - `close-a-side`: its slam on the one open side, the same step. Done
    (unchanged: the control the rule generalises).
  - `essence-desecrate-double-slam`: desecrate the hardest on the suffix
    side with Omen of Dextral Necromancy (the side omen of a desecration is
    kept beside a full side); reveal with Abyssal Echoes; add the last
    suffix with a Perfect Exalted Orb and no omen (one free slot, so no
    Greater). Done (it used to name Dextral Exaltation).
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`rare-prefixes-full-dextral-blocked`**: the same item with
  `omen-of-dextral-exaltation` on the blocked list. Each route is the one
  above: the blocked omen would be left out, so it passes nothing over (it
  used to pass every suffix slam over).
- **`rare-suffixes-full`** (2026-10-31, issue #42): a rare ring whose one
  prefix is a target and whose three suffixes are targets, one of them a
  revealed desecrated one (Ulaman's); a second prefix target, the hardest,
  is missing. The item already has its desecrated modifier, so nothing
  desecrates.
  - `rare-clean-then-slam`, `essence-desecrate-double-slam`: add the prefix
    with a Perfect Exalted Orb and no omen (one target, so no Greater; it
    used to name Sinistral Exaltation). Done.
  - `close-a-side`: its slam on the one open side, the same step. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`dagger-rare-clean-lord-target`** (2026-12-24, § "`lord-omen`"): a rare
  dagger with two target prefixes and one target suffix; Ulaman's desecrated
  prefix is missing.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    desecrate on the prefix side with Sinistral Necromancy and Omen of the
    Sovereign (`lord-omen`); reveal with Abyssal Echoes. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`belt-rare-clean-lord-target`** (2026-12-24): its control on a belt, no
  lord class; Ulaman's desecrated suffix is missing.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    desecrate on the suffix side with Dextral Necromancy alone; reveal with
    Abyssal Echoes. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`whittle-erasure-certain`** (2026-12-24, § "Removals"):
  `rare-uncertain-removal-keeps-order` with nothing blocked. The unrevealed
  suffix keeps the plain whittle uncertain; the prefixes' lowest level is a
  junk's alone.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    a Chaos Orb with Omen of Whittling and Omen of Sinistral Erasure first,
    certain (in `essence-desecrate-double-slam` ahead of the reveal, § "Certain
    removals first"); then as above. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`whittle-over-fractured-lowest`** (2026-12-24, § "Removals"): a rare whose
  prefixes are a target and two junk and whose one suffix is a fractured
  target, the item's lowest level; a prefix target is missing.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    the plain whittle first, certain to pass over the fractured suffix to the
    lowest prefix; then the last target's desecration and reveal. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`alloy-only-target`** (2026-12-24, § "A target only an essence or alloy
  adds"): a rare with a target and a junk prefix and a junk suffix; a suffix
  only Swift Alloy adds is missing.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    Swift Alloy with Omen of Dextral Crystallisation, certain. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.
- **`alloy-only-target-keeps-the-crafted-place`** (2026-12-24): the same item
  with an ordinary suffix target Essence of Hysteria adds listed before the
  alloy's.
  - `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`:
    the same swap first, for the alloy's target; the ordinary one is then the
    last, so it is desecrated for and revealed. Done.
  - `magic-augment-essence`: rejected, `no-start-fits`.

Invariants over every case and every route:

- no Exalted Orb without a side omen while two sides are open and one is
  reserved;
- no side Exaltation omen on an Exalted Orb whose named side has a free
  slot while the other side has none (§ "A side Exaltation omen with the
  other side full");
- Omen of Greater Exaltation only where two free slots fit two placeable
  targets (an add) or two fillers (a fill);
- a side annulment only where the other side holds a target an annulment
  could take;
- a whittle only when it is certain and an annulment could take a target,
  and with an Erasure omen only where the plain one is not certain;
- a fractured modifier is never projected as removed;
- every omen a step needs is in its list (the side omen with Greater
  while both sides are open, the
  Necromancy omen with a side desecration), unless the player blocked it
  and the step took its plain alternative (a reveal without Abyssal
  Echoes, `essence-desecrate-double-slam`'s plain bone); a desecration
  bound to a lord's target lists the lord omen `lord-omen` gives it, on
  the plain bone too, and no other lord omen;
- the last target is desecrated when it can be: on a rare with no
  desecrated modifier and exactly one target missing, whose side has a
  free slot and a desecration pool, with neither the bone nor that side's
  Necromancy omen blocked, the step taken is a desecration on that side
  with its Necromancy omen.

## Not covered

- Spawn weights and costs: the model has no weights; where they decide,
  the cases record only the first steps. It has two odds functions, and
  each takes its chances as given: the reveal's estimate (§ "Reveal
  odds"), which takes its ordinary chance as given, and the route chain
  (§ "Route chance and expected uses"), which takes each step's outcomes
  from an abstract chain in `route-chance.json`. The route rules never
  read either, and the model builds no chain from a route it previews. The
  engine's chain over shipped data, and its numbers, are pinned by engine
  tests.
- Floors and minimum modifier levels: the model treats a target as on the
  item or missing; checking floors and which currency grade meets them is
  the engine's. The one grade rule the model has is the jewel's (§ "Chaos
  reroll", "Grades on a jewel").
- A swap currency's own pool (which classes a swap aims at), Perfect Essence of the Infinite, and the base implicits
  and the Contempt liquid emotion that change a rare's limits: a case
  names the limits, the swap currency and its kind instead.
- The simulator's add-without-removal on an item with only its fractured
  modifier, and a Chaos Orb's replacement on a side with no free slot
  (`chaos-replacement-side`, not established): the reroll is open only
  while a free slot exists on the target's side once the removal is made.
- Modifier groups (an essence refused for a group already on the item) and
  the one-crafted-modifier cap beyond the essence step's "magic item". The
  one-crafted rule (`one-crafted-one-desecrated`, `alloy-counts-as-crafted`)
  is held by `ch-blueprint`'s validator, statically, on the blueprints: no
  two crafted steps without a removal between them, no crafted step that
  repeats on a miss. One exception (1.0.2): in state order, a crafted step
  bound to `essence` that follows a crafted step bound to `essence` is no
  second crafted modifier. Both aim at the one essence binding's target,
  and a step whose target is on the item is no candidate, so the second
  (`fractured-essence-swap`'s `essence-crystallised`) runs only while the
  first one's modifier is gone (§ "The side-only recovery loop").
- What a forged Forgemark or Bloodmark becomes: the forge's weights are the
  engine's (§ "Marks as recovery", The forge's odds). The model forges a
  mark into a fractured non-target, or into the target that awaited it, and
  gives neither odds. Which grades hold a target, and which vials give a
  Bloodforged one, a case says (`forge_pool`, `vials`). An unknown mark, the
  picker's checks on a Bloodforged target and the words of an offer are the
  engine's and the app's. The model has no Mark of
  the Abyssal Lord either, so that one is never marked is the engine's rule
  to hold.
- Tiers, and so the `weak-magic-start` rejection (engine-only).
- The Fracturing Orb in listed order (`fracture-first`); the model has it
  only as the chaos reroll's `fracture` step.
- The essence binding swap of § "Certain removals first" (engine-only,
  tested over the engine's own test blueprints and, since 0.2.0, over the
  shipped `fractured-essence-swap` with the survival of an unrevealed
  modifier), so its use of the `safe` side rule too. The model's one swap is
  the safe swap (§ "Safe swaps"), with its Crystallisation omens since
  2026-12-23.
- What a whittle adds, and a whittle where modifiers tie for the lowest
  level (`whittling-tied-level`: one of them at random): a whittle is
  taken only when certain, and its added modifier is not projected. An
  Erasure omen on a Chaos Orb without Omen of Whittling is on no route. A
  Chaos Orb's replacement is projected only as the reroll's hit (§ "Chaos
  reroll").
- Whether an unrevealed modifier can be annulled, and Putrefaction.
- Class pools: which desecrated modifiers a class has at which level (a
  case names only the sides its pool covers, `desecration_pool`; the
  engine reads the shipped class data), what a desecration without a pool
  does (`necromancy-without-pool`) and which essences fit a class.
- Two desecrated-pool targets on one item: the second finds no step, and
  the route is rejected `route-cannot-finish`.
- Jewels beyond the chaos reroll (no spawn weights; no v2 blueprint names
  them), Homogenising omens, a Catalysing slam's odds, cost and catalyst
  among several (§ "Catalysing Exaltation in state order"), Greater
  Annulment, the Erasure omens beyond the whittle's second alternative (§ "Removals"), Regal,
  Alchemy, Vaal and Divine, and a flux
  beyond the state-ordered `convert` step (§ "A flux in state order");
  Perfect and corrupted essences, alloys, Fracturing Orbs and liquid
  emotions beyond the chaos reroll's fracture and safe swap (the rows of
  § "What each crafting item does to the slots" for these are for the
  engine and the listed blueprints, not the model).
- Listed-order blueprints beyond the baseline reading above.
- The two state-ordered blueprints from the guides,
  `weapons-physical-generic` and `body-armours-single-prefix`: they use only
  the rules above, which the cases already pin, so they are not among the
  model's blueprints and `cases.json` records no route for them. The
  engine's walks pin them instead
  (`apps/crafting-helper/crates/ch-engine/tests/seeds_guides.rs`).
