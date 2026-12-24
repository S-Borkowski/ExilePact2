# What Path of Exile 2 1.0.1 changed for crafting

Every change patch 1.0.1 of 2026-12-23 makes to crafting items, modifiers and
bases, in our own words, one row each with its sources, what the Crafting
Helper does about it, and a label for how well it is known. It follows
[`patch-1-0.md`](patch-1-0.md), which covers 1.0.0 to 1.0.0c Hotfix 3.

"1.0.1" on this page is the game's patch. The helper has a version 1.0.1 of
its own, which is older and has nothing to do with it; the helper follows this
patch since its version 1.0.7.

What each item does now is in [`crafting-mechanics.md`](crafting-mechanics.md);
the rules the routes follow are in
[`crafting-slots-spec.md`](../models/crafting-slots-spec.md); why one site's
weight is used over another's is in
[ADR 0002](../adr/0002-crafting-helper-weight-sources.md). The difference
between the helper's old and new data, tier by tier, is in
[`patch-1-0-1-data-diff.md`](patch-1-0-1-data-diff.md).

## Sources and versions

All read on 2026-12-24. GGG's own post did not load, so its notes were read in
a copy; every "notes" below means the notes as copied by patchbot.

| Source | Dated | How it was read | Address |
|---|---|---|---|
| GGG's 1.0.1 notes, as copied by patchbot | 2026-12-23 | The whole text. Used for every row that cites the notes. | https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes |
| The same notes, as copied by allthings.how | read 2026-12-24 | Compared with patchbot's copy: the same on every modifier line. | https://allthings.how/path-of-exile-2-1-0-1-patch-notes/ |
| The same notes, as copied by titanquisitor | 2026-12-23 | The same. | https://titanquisitor.com/2026/12/23/path-of-exile-2-update-1-0-1-patch-notes/ |
| GGG's own post | 2026-12-23 | Not read: its text did not load. | https://pathofexile2.com/community/post/24252 |
| poe2db | fetched 2026-12-24 | 61 pages, compared with those of 2026-12-17. | https://poe2db.tw/us/ |
| Craft of Exile 2 | data patch 1.0.1.1, read 2026-12-24 | Its data file, compared with that of data patch 1.0.0.5.2. | https://beta.craftofexile.com/?game=poe2 |

The labels:

- **documented**: GGG's notes say it, read in the copy.
- **reading (poe2db)**: poe2db's pages show it and the notes do not.
- **simulator (Craft of Exile 2), not measured in game**: the simulator's
  number. By the owner's rule it counts as confirmed, but nobody here saw it in
  the game.
- **not established**: no source settles it.

Nothing on this page was measured in the game.

## How often modifiers roll

poe2db took over the patch's new values but not its new weights. So for the
first two rows the helper replaces a real poe2db weight, which it does only
where the patch notes back the change.

| What | What 1.0.1 changed | Which sources agree | What the helper does | Source and date | Label |
|---|---|---|---|---|---|
| Increased Fire, Cold, Lightning and Chaos Damage, rings | Rolls about 50% more often. | The notes and the simulator agree: 500 to 750 on all 24 tiers. poe2db has the new values but still weighs them 500. | Uses 750, a change the notes back, in place of poe2db's 500. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-24 | documented (the change); simulator (Craft of Exile 2), not measured in game (the number) |
| Life Regeneration, rings and amulets | Rolls 20% less often. | The notes and the simulator agree: 1000 to 800 on the 7 ring tiers and the 10 amulet tiers. poe2db still says 1000. | Uses 800 on both, in place of poe2db's 1000. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-24; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24 | documented (the change); simulator (Craft of Exile 2), not measured in game (the number) |
| Cast Speed, amulets | Rolls 25% more often. | The notes and the simulator agree: 800 to 1000. poe2db shows only its placeholder. | Uses 1000. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24 | documented (the change); simulator (Craft of Exile 2), not measured in game (the number) |
| Cast Speed, rings | Rolls 25% more often, by the notes. | They disagree: the simulator shows 1000 before and after the patch. poe2db shows only its placeholder. | Keeps 1000, the only number a source gives. See "Not established". | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-24 | not established |
| Every ordinary modifier on daggers | Not in the notes. poe2db now has a weight for all 157 tiers; before, it had none. | poe2db and the simulator agree on 124 tiers and differ on 33. | Uses poe2db's weights, and no longer the simulator's, on daggers. | [poe2db Daggers](https://poe2db.tw/us/Daggers), 2026-12-24; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24 | reading (poe2db); the 33 are not established |

Together, on an empty rare ring of item level 82, the chance that one added
modifier is a life modifier goes from 13.30% to 12.09% (computed from the two
data sets). Craft of Exile 2's own weights of data 1.0.1.1 give the same 12.09%,
also computed, not counted in its simulator.

## Modifier values and pools

| What | What 1.0.1 changed | Which sources agree | What the helper does | Source and date | Label |
|---|---|---|---|---|---|
| Increased Fire, Cold, Lightning and Chaos Damage, rings | The lower four tiers roll 12-14, 15-18, 19-23 and 24-28% (8-12, 13-17, 18-22 and 23-28% before). The top two are unchanged. An item that already has one changes only when a Divine Orb is used on it. | The notes and poe2db agree. | Uses the new ranges. An older ring's modifier is still recognised by its name when the copied text shows names; without names, a roll of 8-11% fits no tier, and one of 13-14, 18 or 23% reads one tier lower than it was. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-24 | documented |
| Increased Spell Damage, amulets | All six tiers roll higher: 14-18, 19-23, 24-28, 29-34, 35-41 and 42-48% (9-14, 15-20, 21-26, 27-32, 33-38 and 39-45% before). The same rule for older items. | The notes and poe2db agree. | Uses the new ranges. Without names in the copied text, an older roll of 9-13% fits no tier, and one of 15-18, 21-23, 27-28, 33-34 or 39-41% reads one tier lower than it was. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24 | documented |
| Puppet Master, sceptres | Two modifiers join the ordinary pool. | The notes count two. poe2db and the simulator show one suffix with two tiers: a chance to gain a Puppet Master stack on using a command skill, 20-35% from level 55 and 36-50% from level 75. The simulator weighs each 500; poe2db shows its placeholder. | Has it as one modifier of two tiers, and says "estimate" where a chance counts one of its flat 500s. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Sceptres](https://poe2db.tw/us/Sceptres), 2026-12-24; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24 | documented (that it rolls); simulator (Craft of Exile 2), not measured in game (the weights) |
| Trap cooldown uses | Not in the notes. poe2db now writes "uses" with a small letter in a desecrated prefix of traps and in the implicits of the Clockwork Trap and the Mechanised Trap. The grenade line keeps its capital. | poe2db only. | Reads the line in either spelling. | [poe2db Traps](https://poe2db.tw/us/Traps), 2026-12-24 | reading (poe2db); the game's spelling is not established |
| "Of Reloading", Time-Lost Emerald | Nothing, as far as known. poe2db's page now shows the modifier with no text. | poe2db's Time-Lost Diamond page still has the same row with its text. | Keeps the modifier unchanged, with the text taken from the Diamond page. | [poe2db Time-Lost Emerald](https://poe2db.tw/us/Time-Lost_Emerald), 2026-12-24; [poe2db Time-Lost Diamond](https://poe2db.tw/us/Time-Lost_Diamond), 2026-12-24 | reading (poe2db) |

## Crafting currency and omens

| What | What 1.0.1 changed | Which sources agree | What the helper does | Source and date | Label |
|---|---|---|---|---|---|
| Bloodvial of Eldra | Also has Bloodforged modifiers for shields, bucklers and foci. | The notes name the kinds, poe2db the modifiers, all suffixes: one more summoned totem, 20-30% cooldown recovery, hits against you have 75-100% reduced critical damage bonus, and, not on foci, +2-4% maximum block chance. | Offers the vial on Tower Shields, Crest Shields, Targes, Bucklers and Foci, and accepts these modifiers as targets there. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Tower Shields](https://poe2db.tw/us/Tower_Shields), 2026-12-24; [poe2db Bucklers](https://poe2db.tw/us/Bucklers), 2026-12-24; [poe2db Foci](https://poe2db.tw/us/Foci), 2026-12-24 | documented (the kinds); reading (poe2db) (the modifiers) |
| Bloodvial of Komaki on sceptres | The notes fix sceptres that carry its Bloodmark and could not be reforged. | The notes give the fix. poe2db now lists two Bloodforged suffixes for sceptres: 20-30% increased Puppet Master effect, and allies in your presence regenerating 3 Rage per second after you gained Rage recently. | Offers the vial on sceptres, and accepts the two modifiers as targets there. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Sceptres](https://poe2db.tw/us/Sceptres), 2026-12-24 | documented (the fix); reading (poe2db) (the modifiers) |
| Bloodforged modifiers that grant a skill | Not in the notes. Ten of them (four on amulets, three on belts, two on body armours, one on boots) now have a modifier family on poe2db; before, they had none. | poe2db only. | Stores the family. No ordinary, desecrated or essence modifier has it, so it rules nothing out. | [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-24 | reading (poe2db) |
| Omen of the Blackblooded, Omen of the Sovereign and Omen of the Liege | Now work on swords, traps and daggers. | The notes only. | Names a lord's omen when it desecrates a One Hand Sword, Two Hand Sword, Dagger or Trap for that lord's modifier. An omen acts only on a desecration, so this also documents that these classes can be desecrated. The helper uses a jawbone, which poe2db's text gives for any rare weapon; nobody here has seen it used on these classes. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-24; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-24 | documented (the omens work on these classes); reading (poe2db) (that they act on a desecration, and that the jawbone is the currency) |
| Sanguar Resin, Sanguar Thread and Sanguar Oil | Forgemaster Challenge items now change with them. | The notes only. | Uses them in no route, as before. See "Not established". | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23 | documented (the change); its effect is not established |
| Bloodstone of Sevira | Not in the notes. Gone from poe2db's item lists. | poe2db only. | No longer lists it. No route ever used it. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-24 | reading (poe2db) |
| Runeforging | An item with a modifier that grants a skill keeps the skill, and an Exquisite Vest no longer gains Energy Shield. | The notes. poe2db fits the second: its Runeforged Exquisite Vest is now an evasion base. | Plans no Runeforging. It uses the vest's new kind. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Body Armours](https://poe2db.tw/us/Body_Armours_dex), 2026-12-24 | documented |

On shields and bucklers the Bloodforged block chance has the same line as a
desecrated modifier (+1-2%), and on Targes the critical damage line is shared
with an ordinary suffix (21-54%). The helper tells them apart by whether the
modifier is fractured, by its name, and then by its value.

## Essences

| What | What 1.0.1 changed | Which sources agree | What the helper does | Source and date | Label |
|---|---|---|---|---|---|
| Essence of the Sanguar | New. Removes a random modifier from a rare staff or wand and adds a suffix: empowered spells inflict Corrupted Blood for 20-30% of the damage dealt. | The notes name it; the effect is poe2db's. | Uses it in routes as a corrupted essence, like Essence of Hysteria. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-24 | documented (that it exists); reading (poe2db) (what it does) |
| Bloodbound Essence | New. The same on a rare bow, crossbow, dagger, mace, sword, quarterstaff, spear, talisman or trap: critical hits with the weapon inflict Corrupted Blood for 21-27% of the damage dealt. | The notes name it; the effect is poe2db's. | As above. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-24 | documented (that it exists); reading (poe2db) (what it does) |

Both are suffixes of modifier level 63.

## Bases

| What | What 1.0.1 changed | Which sources agree | What the helper does | Source and date | Label |
|---|---|---|---|---|---|
| Enriched Crimson Amulet | New, level 65: regenerates 1.5-3% of maximum life per second. | The notes name it; level and implicit are poe2db's. | Has it as a base. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24 | documented (that it exists); reading (poe2db) (level and implicit) |
| Enriched Bloodstone Amulet | New, level 65: 5-7% increased maximum life. | As above. | Has it as a base. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-24 | documented (that it exists); reading (poe2db) (level and implicit) |
| Body armours of level 54 | Need about 8% less of their attributes. | The notes only. | Nothing changes: it stores no attribute requirement. | [notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23 | documented |
| New Runeforged bases | Not in the notes. Daggers: Bloodletting Dagger, Crone Knife, Glass Shank. One Hand Swords: Sanctuary Sword, Shortsword. Crossbows: Piercing Crossbow. | poe2db only. | Has them as bases. | [poe2db Daggers](https://poe2db.tw/us/Daggers), 2026-12-24; [poe2db One Hand Swords](https://poe2db.tw/us/One_Hand_Swords), 2026-12-24; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-24 | reading (poe2db) |
| New Runemastered body armours | Not in the notes. Ascetic Garb, Chieftain Cuirass, Gladiator Armour, Lamellar Mail, Maji Platemail, Reckoner Jacket. | poe2db only. | Has them as bases. | [poe2db Body Armours (strength)](https://poe2db.tw/us/Body_Armours_str), 2026-12-24; [poe2db Body Armours (strength and dexterity)](https://poe2db.tw/us/Body_Armours_str_dex), 2026-12-24; [poe2db Body Armours (dexterity and intelligence)](https://poe2db.tw/us/Body_Armours_dex_int), 2026-12-24 | reading (poe2db) |
| Other new Runemastered armour | Not in the notes. Boots: Bold Sabatons, Frayed Shoes, Monument Greaves, Reefsteel Greaves. Gloves: Destroyer Mitts, and a second entry for Spiral Wraps, at level 48 beside the one at 55. Helmets: Closed Helm, Goliath Greathelm, Lavish Crown, Shaded Mask. Shields: Deified Crest Shield, Laminate Buckler. | poe2db only. | Has them as bases. | [poe2db Boots](https://poe2db.tw/us/Boots_str), 2026-12-24; [poe2db Gloves](https://poe2db.tw/us/Gloves_str), 2026-12-24; [poe2db Helmets](https://poe2db.tw/us/Helmets_str), 2026-12-24; [poe2db Crest Shields](https://poe2db.tw/us/Crest_Shields), 2026-12-24; [poe2db Bucklers](https://poe2db.tw/us/Bucklers), 2026-12-24 | reading (poe2db) |
| Runemastered Torment Jacket | Not in the notes. Gone from poe2db. Its implicit and level are those of the new Runemastered Reckoner Jacket; whether it was renamed is not stated. | poe2db only. | Leaves it out. | [poe2db Body Armours (dexterity and intelligence)](https://poe2db.tw/us/Body_Armours_dex_int), 2026-12-24 | reading (poe2db) |

## In the helper's data

Counted in the files the helper ships since 1.0.7, against those of
2026-12-17:

- **Weights from Craft of Exile 2**: 1,371 tiers, 1,485 before. 1,330 stand in
  for poe2db's placeholder, and 41 replace a real poe2db weight on the word of
  the patch notes: the first two rows of "How often modifiers roll". 157 rows
  went, all on daggers, which poe2db weighs now. 85 tiers are marked as an
  estimate, 98 before.
- **The two sites against each other**
  ([`weight-comparison.md`](weight-comparison.md)): of the 5,891 tiers both
  weigh, 5,817 agree, 41 are the ones the notes back, and 33, all on daggers,
  differ.
- **Modifiers**: one more in the ordinary pools (the sceptres' Puppet Master
  suffix, two tiers); 111 Bloodforged modifiers on 26 classes, 90 on 20
  before; 93 modifiers that only an essence adds, 80 before.
- **Bases**: 1,800 entries, counted once per attribute page, 1,775 before.
- **The trade search**: 924 of the 1,057 ordinary modifiers can be searched.
  The one more is the sceptres' suffix. The trade site's stat list used for
  this is still that of 2026-12-17.
- **Prices**: both new essences have the id the exchange prices need, so a
  price shows once they trade in the hour the helper reads.

## What did not change

The notes say nothing about alloys, liquid emotions, catalysts, bones, the
Well of Souls, fracturing, corruption or recombinators. That is "not
mentioned", not "checked in the game". poe2db agrees where it can be compared:
between 2026-12-17 and 2026-12-24 no alloy, liquid emotion or older essence
changed its modifiers, and no modifier went away. Its desecrated modifiers
changed only in the trap line above. In the simulator no weight moved besides
those above.

## Not established

What no source settles, what the helper does until then, and the cheapest
check. The checks marked "in game" need the owner.

| What is open | What the helper does | What would settle it | What the sources say |
|---|---|---|---|
| How often Cast Speed rolls on rings | Counts 1000. At 1250 the ring life chance above would be 12.00% instead of 12.09%. | poe2db giving ring Cast Speed a real weight, the simulator changing its number, or a large count of rolls in the game. | The notes say 25% more often on rings too ([notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23). The simulator shows 1000 before and after, so either it had the new number already or it missed the change ([Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24). 1250 would be our own sum on a number that may already include it. |
| Which weight is right on 33 dagger tiers | Uses poe2db's, by the standing rule that a real poe2db weight stays unless the patch notes back another. | The two sites agreeing after a refresh, or a large count of rolls in the game. | Against the simulator, poe2db is 0.8 times on added cold damage (10 tiers), 1.125 times on added fire (9), 1.1 times on added lightning (10) and half on the level of all melee skills (4) ([poe2db Daggers](https://poe2db.tw/us/Daggers), 2026-12-24; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data 1.0.1.1, 2026-12-24). |
| Whether the game writes the trap cooldown line with "uses" or "Uses" | Reads both. | In game: copy a Clockwork Trap or a Mechanised Trap. | poe2db changed its spelling between 2026-12-17 and 2026-12-24 ([poe2db Traps](https://poe2db.tw/us/Traps), 2026-12-24). The notes do not mention it. |
| How the game copies the second line of the two new essences' modifiers | Expects two lines, as poe2db shows them. If the game copies one line, the modifier is not recognised. | In game: copy a weapon after using either essence. | poe2db breaks the sentence after "on" ([poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-24). |
| Whether the two new essences behave as the older corrupted ones with an Omen of Sinistral or Dextral Crystallisation, or when the item already has a modifier of the same family | Assumes they do: the omen limits the removal to its side, and a family conflict refuses the essence. | The same tries in the simulator with the two new essences, or a handful of tries of each kind in the game. | poe2db describes them in the same words as Essence of Hysteria ([poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-24). The simulator tries behind both rules used the older essences, not these two ([spec](../models/crafting-slots-spec.md), `crystallisation-special-essences` and `swap-family-refused`). |
| What it means that Forgemaster Challenge items change with Sanguar Resin, Thread and Oil | Plans none of the three and no Challenge item. | GGG text that says what changes, or in game: copy a Challenge item before and after one of them. | The notes say only that the items change ([notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23). |
| Whether the notes' fix for reforging marked sceptres is about forging the mark at the Forgemaster's Bench | Assumes a sceptre's Bloodmark forges as on any other weapon. | In game: forge a sceptre marked with a Bloodvial of Komaki. | The notes use the word reforge and do not name the step ([notes, copy](https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes), 2026-12-23). |
| Whether Hotfixes 1 to 4 of 1.0.1 change anything about item modifiers | Assumes they do not. | Reading the four posts again and keeping their addresses. | They were read on 2026-12-24 and no modifier change was noticed, but their dates and addresses were not kept, so nobody can check it here. |
| Whether GGG's own post says the same as the copies | Follows the copies. | Reading the post. | [GGG 1.0.1](https://pathofexile2.com/community/post/24252) did not load on 2026-12-24. Three copies agree on every modifier line. |
