# What Path of Exile 2 1.0 changed for crafting

Every crafting item, omen, essence, alloy, liquid emotion, item class, base
and modifier that GGG's posts from 1.0.0 to 1.0.0c Hotfix 3 add, remove or
change, in our own words, one row each with its source and date. Where GGG and
poe2db differ, the row gives both and says which one the Crafting Helper uses.
It is the list the helper's data, catalogue and rules were updated from, and
the model for the next patch's list.

What each item does now is in [`crafting-mechanics.md`](crafting-mechanics.md);
the rules the routes follow are in
[`crafting-slots-spec.md`](../models/crafting-slots-spec.md). The tier-by-tier
difference between the helper's old and new data, which is much longer than
GGG's list, is in [`patch-1-0-data-diff.md`](patch-1-0-data-diff.md).

What the game's patch 1.0.1 of 2026-12-23 changed after that has a page of
its own, [`patch-1-0-1.md`](patch-1-0-1.md). The rows below are as they were
read on 2026-12-17; where 1.0.1 answered one, the row says so.

## Sources and versions

Read on 2026-12-17, when the newest version was 1.0.0c Hotfix 3. Accepted
sources: GGG's own sites, poe2db, and Craft of Exile 2. GGG wins a
disagreement about a rule. Modifier values, tiers and sides in the data files
are poe2db's, because GGG gives only some of them; the rows below say where
the two differ. A Craft of Exile 2 result is labelled
`simulator (Craft of Exile 2), not measured in game`.

The dates in the tables are the day GGG posted, or the day the other page was
read. GGG edited the 1.0.0 notes until 2026-12-11.

| What was posted | Posted | Changes crafting? | Source |
|---|---|---|---|
| 1.0.0 | 2026-12-08 | Yes: almost everything below. | https://pathofexile2.com/community/post/683 |
| 1.0.0 Hotfix | 2026-12-11 | No. | https://pathofexile2.com/community/post/1956 |
| 1.0.0 Hotfix 2 | 2026-12-12 | No. | https://pathofexile2.com/community/post/2301 |
| 1.0.0 Hotfix 3 | 2026-12-12 | No. | https://pathofexile2.com/community/post/2591 |
| 1.0.0 Hotfix 4 | 2026-12-12 | No. | https://pathofexile2.com/community/post/2895 |
| 1.0.0 Hotfix 5 | 2026-12-12 | No. | https://pathofexile2.com/community/post/2941 |
| 1.0.0 Hotfix 6 | 2026-12-13 | No. | https://pathofexile2.com/community/post/4349 |
| 1.0.0 Hotfix 7 | 2026-12-13 | No (modifiers of Prospero's Coins only). | https://pathofexile2.com/community/post/4505 |
| 1.0.0 Hotfix 8 | 2026-12-14 | No. | https://pathofexile2.com/community/post/6360 |
| 1.0.0 Hotfix 9 | 2026-12-14 | No. | https://pathofexile2.com/community/post/7232 |
| 1.0.0b | 2026-12-14 | No (a Currency Exchange crash fix). | https://pathofexile2.com/community/post/8442 |
| 1.0.0b Hotfix | 2026-12-15 | No. | https://pathofexile2.com/community/post/8957 |
| 1.0.0b Hotfix 2 | 2026-12-15 | No. | https://pathofexile2.com/community/post/9380 |
| 1.0.0b Hotfix 3 | 2026-12-15 | No. | https://pathofexile2.com/community/post/10735 |
| 1.0.0c | 2026-12-17 | Yes: three renamed currencies, essences on Traps, alloys from maps, one modifier's sign. | https://pathofexile2.com/community/post/12865 |
| 1.0.0c Hotfix | 2026-12-17 | No. | https://pathofexile2.com/community/post/13080 |
| 1.0.0c Hotfix 2 | 2026-12-17 | No. | https://pathofexile2.com/community/post/13417 |
| 1.0.0c Hotfix 3 | 2026-12-17 | No. | https://pathofexile2.com/community/post/13854 |

None of the eighteen posts mentions a change to the Chaos Orb, Orb of
Annulment, Exalted Orb, Regal Orb, Orb of Alchemy or Divine Orb, to Greater and
Perfect currency, to bones, to what catalysts do, to the Homogenising omens, to
recombination, or to how many prefixes and suffixes an item holds. That is "not
mentioned", not "checked in the game"; poe2db's 1.0 texts for the Chaos Orb
and the Orb of Annulment say the same as before.

## Crafting currency and omens

| Item | What 1.0 changed | GGG against poe2db, and which is used | Source and date |
|---|---|---|---|
| Fracturing Orb | Needs a rare with at least four modifiers that can be fractured; before, any four. | poe2db adds that it cannot be used on an item that already has a fractured modifier; GGG does not contradict it. Both used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Fracturing Orb](https://poe2db.tw/us/Fracturing_Orb), 2026-12-17 |
| Desecrated modifiers | The item text now says they cannot be fractured. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Fractured modifiers | The keyword text calls them permanent: never removed or altered. | poe2db only; used. | [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Crafted modifiers | An item can show a modifier that is both crafted and fractured, with its own look. One crafted modifier per item stays the limit. | GGG gives the look, poe2db the limit. Both used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Mark of the Abyssal Lord | The keyword text says a desecration always removes the mark and leaves an unrevealed modifier of a higher tier. | poe2db only; used. Not called a change by GGG. | [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Blazing Flux | Converts one random cold or lightning resistance; before, all of them. No longer makes several modifiers of one type. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Chilling Flux | The same, for one random fire or lightning resistance. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Crackling Flux | The same, for one random fire or cold resistance. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Void Flux | The same, for one random fire, cold or lightning resistance, to chaos. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Omen of Sinistral Crystallisation | Its text now names alloys beside Perfect and corrupted essences. GGG: a change of description only. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-17 |
| Omen of Dextral Crystallisation | The same. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-17 |
| Omen of Sanctification | The multiplier is 78% to 122%; a bug had made it 80% to 120%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Quality on items (whetstones, scraps, etchers, catalysts) | The hard cap on an item's own quality is 50%; before, 40%. | GGG only; used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Vaal Orb and other corruption | Corrupting no longer rerolls stats that do not scale (a bug fix). Corruption is outside the helper. | GGG only. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Omens of Chaotic Rarity, Quantity, Monsters and Effectiveness | No longer obtainable. They act on waystones, which the helper does not cover. | poe2db still lists them; GGG's word is used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-17 |
| Abyssal omens | Drop less often at base and scale with item quantity; Amanamu's Void no longer always drops its omens. Their effects are unchanged. | GGG only. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Omen of Recombination | Not mentioned. Still listed with no effect text, so no route can use it. | poe2db only; the trade site's item list has no entry for it. | [poe2db Omen of Recombination](https://poe2db.tw/us/Omen_of_Recombination), 2026-12-17; [trade site static list](https://www.pathofexile.com/api/trade2/data/static), 2026-12-17 |
| Using a stack repeatedly | Uses up one stack before starting the next. | GGG only; no effect on a route. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Reforging Bench | Renamed the Forgemaster's Bench. | poe2db still says Reforging Bench; GGG's name is used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Reforging Bench](https://poe2db.tw/us/Reforging_Bench), 2026-12-17 |

New currency of the Conquerors of Wraeclast league. Forgemark currencies put a
mark in place of a modifier the player chooses, and the Forgemaster's Bench
turns the mark into a random fractured modifier (an Upgrading Forgemark into
the modifier it replaced, one tier higher; a Bloodmark into a Bloodforged
one). Since 1.0.4 seven of the
helper's routes can use a Bloodvial to recover from a missed reveal or essence,
once the player accepts the offer, and end at the bench
([`README.md`](README.md) § "Overview"). Since 1.0.5 the same routes use the
Forgemark currencies too, to recover or as a last resort, and a Bloodvial for
a Bloodforged target: how the game copies a plain and an Upgrading Forgemark
was measured on 2026-12-22, and how it copies a Greater and a Perfect one is
assumed. The three Sanguar currencies stay out of every route, and
Bloodstone of Sevira was one no route used until poe2db stopped listing it
(2026-12-24).

| Item | What 1.0 changed | GGG against poe2db, and which is used | Source and date |
|---|---|---|---|
| Crimson Iron | New: a Forgemark on a weapon or quiver. | GGG describes the kind, poe2db each item. poe2db's text is used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Sanguine Iron | New: a Greater Forgemark (modifier level 35 and up), weapon or quiver. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Sovereign Iron | New: a Perfect Forgemark (modifier level 50 and up), weapon or quiver. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Scarlet Hide | New: a Forgemark on armour or a belt. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Incurable Hide | New: a Greater Forgemark on armour or a belt. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Undying Hide | New: a Perfect Forgemark on armour or a belt. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Vermilion Gold | New: a Forgemark on an amulet or ring. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Auric Gold | New: a Greater Forgemark on an amulet or ring. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Eternal Gold | New: a Perfect Forgemark on an amulet or ring. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Raw Bloodstone | New: a Forgemark on a jewel. | GGG describes the kind, poe2db each item. poe2db's text is used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Sanguar Resin | New: an Upgrading Forgemark on a weapon or quiver, which raises the chosen modifier by one tier; item level 35 at most. Called Crimson Copper until 1.0.0c. | Agree on the name; the effect and the level limit are poe2db's. | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Sanguar Thread | The same for armour and belts. Called Crimson Leather until 1.0.0c. | As above. | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Sanguar Oil | The same for amulets and rings. Called Crimson Silver until 1.0.0c. | As above. | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Bloodvial of Komaki | New: a Bloodmark in place of a chosen suffix on a weapon; one Bloodmark per item. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17; [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Bloodvial of Eldra | New: the same on armour. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Bloodvial of Rithva | New: the same on an amulet or ring. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Bloodvial of Sevira | New: the same on an amulet or belt. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Bloodstone of Sevira | New, with no effect text. Its use line asks for a rare jewel. | poe2db only. Effect not established. Gone from poe2db's lists on 2026-12-24, and from the helper's. | [poe2db Bloodstone of Sevira](https://poe2db.tw/us/Bloodstone_of_Sevira), 2026-12-17 |

## Essences, alloys and liquid emotions

| Item | What 1.0 changed | GGG against poe2db, and which is used | Source and date |
|---|---|---|---|
| Essence of the Breach | Its +20% maximum quality is now a fractured modifier. | poe2db says fractured and crafted. Both used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Essence of Hysteria | On quivers, 36-40% increased damage with bow skills (43-50% before). Its gloves modifier, critical damage, is now the only source of it there. | GGG does not itemise it; poe2db's values are used. | [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Essences for martial weapons | Some could not be used on Traps; fixed in 1.0.0c. | Agree: poe2db names Traps for Perfect Essence of Battle (+3 levels). | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Lesser, plain and Greater Essence of Seeking | On martial weapons, 17-26%, 27-36% and 37-46% increased critical hit chance; before, a flat +1.51% to +3.8%. | GGG announces the modifier's new form, poe2db the essences' values. Used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Lesser, plain and Greater Essence of Sorcery | "More" spell damage with lower values: wand 24-26, 32-36, 42-46%; focus 13-15, 16-17, 18-19%; staff 38-43, 51-57, 67-76%. | The ranges equal GGG's for the matching tiers. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Perfect Essence of Sorcery | Its spell skill levels are now a prefix: +3 on a staff (+5 before), +2 on a wand (+3 before). | GGG does not itemise it; poe2db's values are used. It fits GGG's side change. | [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Plain and Greater Essence of the Body | More life: 80-99 and 100-119 on amulets, boots, gloves and (plain only) rings, 100-119 and 120-139 on belts, body armour, helmets and shields. | GGG does not itemise it; poe2db's values are used. | [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Lesser, plain and Greater Essence of Alacrity | Less cast speed: wand and focus 13-15, 16-18, 22-24%; staff 19-23, 24-28, 34-37%. | GGG announces lower cast speed; poe2db's values are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Lesser, plain and Greater Essence of Abrasion, Flames, Ice and Electricity | About 9% less added damage on two-handed weapons and crossbows. | GGG gives the 9%, poe2db the values. Used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Celestial Alloy | On martial weapons, 5-8% increased critical hit chance beside the accuracy; before, 5-8% attack speed. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Swift Alloy | Nothing on belts any more; before, flask charges per second. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Transcendent Alloy | The two caster lines swapped their order. Same stats and values. | poe2db only; used, because the helper matches lines in order. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Mystic Alloy | The quiver line is reworded: projectile attacks have a 25-35% chance to chain. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| The Runebinder's Alloy | Sceptres 3-4 Puppet Master stacks (4-5 before); the crossbow line is reworded as a ballista totem limit. | poe2db only; used. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Alloys in general | Commanders can bring them back from maps run with Expedition Tablets. | GGG only; no effect on a route. | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17 |
| Diluted Liquid Ire | Range 12-18% (10-20% before). | GGG says only that most jewel modifiers have a smaller range. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Diluted Liquid Guilt | Range 8-12% (5-15% before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Diluted Liquid Greed | Range 8-12% (5-15%, chaos 7-13%, before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Liquid Paranoia | Ruby attack damage 8-12% (5-15% before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Liquid Envy | Sapphire spell damage 8-12% (5-15% before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Liquid Disgust | Ruby life regeneration rate 6-9% (5-10% before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Liquid Despair | Sapphire: 6-9% skill effect duration, a suffix. Emerald: 8-12% ailment magnitude, now a prefix. Before: spell and attack critical hit chance, suffixes. | GGG names only the Ancient liquid; poe2db shows the change on both. poe2db used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Ancient Liquid Despair | The same change, for notable passives in radius: 3-5% and 4-6%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Concentrated Liquid Fear | 12-18% critical damage bonus on Ruby, Sapphire and Emerald; before, warcry speed, spell or attack critical damage by colour. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Ancient Concentrated Liquid Fear | The same for notable passives in radius, 6-9%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Ancient Potent Liquid Melancholy | Upgrades the radius to Large (Very Large before) and now makes small passives in it 25% less effective. | Agree. A crafted modifier in both. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Potent Liquid Contempt | Its modifier that allows one more prefix or suffix is now fractured. | GGG writes "Ancient Liquid Contempt"; poe2db's name is used. poe2db says crafted as well. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Ancient Potent Liquid Contempt | The same. | Agree; poe2db says crafted as well. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |

## Item classes and bases

| Item class or base | What 1.0 changed | GGG against poe2db, and which is used | Source and date |
|---|---|---|---|
| Shields | Split into three item classes: Tower Shields, Crest Shields and Targes. Existing items moved. All three, and Bucklers, still count as shields. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Tower Shields](https://poe2db.tw/us/Tower_Shields), 2026-12-17 |
| Tower Shields | New class: the strength shields. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Tower Shields](https://poe2db.tw/us/Tower_Shields), 2026-12-17 |
| Crest Shields | New class: the strength and intelligence shields. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crest Shields](https://poe2db.tw/us/Crest_Shields), 2026-12-17 |
| Targes | New class: the strength and dexterity shields. They grant Parry instead of Raise Shield. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Targes](https://poe2db.tw/us/Targes), 2026-12-17 |
| One Hand Swords | New class. | GGG: over 20 bases; poe2db lists 27. poe2db's list is used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Swords](https://poe2db.tw/us/One_Hand_Swords), 2026-12-17 |
| Two Hand Swords | New class. | GGG: over 20 bases; poe2db lists 35. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Two Hand Swords](https://poe2db.tw/us/Two_Hand_Swords), 2026-12-17 |
| Daggers | New class. | GGG: over 20 bases; poe2db lists 24. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Daggers](https://poe2db.tw/us/Daggers), 2026-12-17 |
| Traps | New class. Traps count as martial weapons (1.0.0c's essence fix). | GGG: over 20 bases; poe2db lists 22. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Traps](https://poe2db.tw/us/Traps), 2026-12-17 |
| New bases of the older classes | GGG: over 120 new bases in all, not listed. poe2db adds, besides rune-forged forms: Scarlet Pendant; Loaded Belt; Adorned Coat, Belted Coat, Maji Platemail, Overclad Armour, Reckoner Jacket, Scholar's Raiment, Umbral Garb; Destroyer Mitts; Plumed Cap; Oracular Focus, Radiant Focus; Chronal Sceptre; Searing Wand; Druidic Staff, Rotwood Oar; Chieftain Bow, Warbow; Conscripted Instrument, Extravagant, Infernal and Intricate Crossbow; Aeonic and Pious Quarterstaff; Temple Spear. | poe2db's list is used, without its two placeholder entries marked unused. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Items](https://poe2db.tw/us/Items), 2026-12-17 |
| Sword Spear | Renamed Bladed Spear, with a new implicit. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Bases gone from poe2db | Armoured Vest, Devout Garb, Mail Coat, Plated Raiment, Slayer Armour, Torment Jacket; Steeltoe Boots; Grand Mitts; Armoured Cap; Elegant Focus, Magus Focus; Pious Sceptre; Spriggan Staff; Wyrm Quarterstaff; and some rune-forged forms. | GGG announces none of it and still names Wyrm Quarterstaff (level 61). poe2db's list is used; whether they were renamed or removed is not established. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Items](https://poe2db.tw/us/Items), 2026-12-17 |
| Stout Crossbow | No longer obtainable. | poe2db still lists it. GGG's word holds; the data keeps the base because older items exist. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Belts | Implicit charm slots 1-2 (1-3 before). | poe2db still shows 1-3. The helper reads no charm slots. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Fine Belt | Flasks gain 0.25-0.33 charges per second (0.17 before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Rawhide Belt | 30-40% life recovery from flasks (20-30% before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Linen Belt | 30-40% mana recovery from flasks (20-30% before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Lament, Portent and Absent Amulets | No longer equally common: Lament most, Absent least. With Corona Amulets, no longer always Normal from the Genesis Tree. | GGG only. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Serrated Quiver | Implicit: 15-20% chance to maim (bleeding chance before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Toxic Quiver | Implicit: 15-25% poison magnitude (poison chance before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Crescent and Lunar Quarterstaff | New implicit: a freeze can be consumed once more. | Taken from poe2db in the data. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quarterstaves](https://poe2db.tw/us/Quarterstaves), 2026-12-17 |
| Slicing and Razor Quarterstaff | New implicit: fissures branch once more. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quarterstaves](https://poe2db.tw/us/Quarterstaves), 2026-12-17 |
| Smooth and Dreaming Quarterstaff | New implicit: 50% Broken Stance magnitude. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quarterstaves](https://poe2db.tw/us/Quarterstaves), 2026-12-17 |
| Artillery and Obliterator Bow | New implicit: 50% more bow rain projectiles (an increase). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Tribal Bow | New implicit: one more poison at a time on a target. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Double Limb Bow | New implicit: 20-25% chance for repeatable attacks to repeat. | Taken from poe2db in the data. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Heavy Bow | New implicit: one more mark. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Dyad, Twin and Gemini Crossbow | New implicit: rain skills fire one more projectile (one more bolt loaded before). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Construct, Bleak and Desolate Crossbow | New implicit: 15-25% cooldown recovery. | Taken from poe2db in the data. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Piercing and Elegant Crossbow | New implicit: bolts pierce one more target (a chance to pierce before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Varnished and Engraved Crossbow | New implicit: one more bolt loaded. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Alloy Crossbow | New implicit: 10-15% less movement penalty while using skills. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Blackfire Crossbow | New implicit: 20% longer ignites; its base damage is now fire. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Trarthan Cannon | A second implicit: 25-35% cooldown recovery for grenades. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Forked and Pronged Spear | New implicit: final strikes happen twice. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Seaglass and Akoyan Spear | New implicit: an ancestrally boosted strike every 6 seconds at most. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Striking Spear | New implicit: 20 Spirit. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Helix Spear | New implicit: physical hit damage is lucky. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Spiked Club | Gains an implicit: 25% melee strike range, the rune-forged form too. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Plated, Marching and Crown Mace | Gain an implicit: 20-25% chance of an aftershock on empowered slams. | Taken from poe2db in the data. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Brigand and Marauding Mace | Gain an implicit: hits break 15-25 and 150-250 armour. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Morning Star | Gains an implicit: 15-20% chance to sunder fully broken armour. | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Construct and Fortified Hammer | New implicit: 25% chance for slams to leave jagged ground (daze chance before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Jade and Akoyan Club | New implicit: 1 Glory per kill (always hits before). | As above. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Level 61 (65 before) | Blacksteel Tower Shield, Death Mask, Dueling Wand, Engraved Bracers, Exquisite Vest, Giant Maul, Havoc Raiment, Heavy Bow, Helix Spear, Heroic Armour, Magus Tiara, Ornate Gauntlets, Revered Vestments, Torment Club, Utility Wraps, Wyrm Quarterstaff. | Agree, except that Wyrm Quarterstaff is not on poe2db. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Items](https://poe2db.tw/us/Items), 2026-12-17 |
| Level 67 | Flexed Crossbow (77 before); Conqueror Plate, Corvus Mantle and Enlightened Robe (68 before). | Agree on the first three. poe2db has Enlightened Robe at 73; GGG's 67 is the authoritative level, and the data file keeps poe2db's. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Items](https://poe2db.tw/us/Items), 2026-12-17 |
| Other required levels | Tense Crossbow 5 (4), Sanctified Staff 58 (56), Execratus Hammer 57 (55), Paralysing Staff 54 (52), Stratified Targe and Voltfang Talisman 45 (46). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Items](https://poe2db.tw/us/Items), 2026-12-17 |
| Martial weapon bases | Many changed attack speed, critical hit chance, reload time or base damage; two-handed weapons deal about 1.3 times a one-handed one's damage (1.4 before). | Not compared: the helper stores no such stat. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Runes, soul cores and idols | Many values changed, Vision Runes are no longer obtainable, and some runes were added or renamed. Augments are outside the helper. | Not compared. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |

## Modifiers

| What the modifier is | What 1.0 changed | GGG against poe2db, and which is used | Source and date |
|---|---|---|---|
| All spell skill levels, staves | Now a prefix (a suffix before), up to +4 (+6). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Staves](https://poe2db.tw/us/Staves), 2026-12-17 |
| One type's spell skill levels, staves | Now a prefix, up to +5 (+7). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Staves](https://poe2db.tw/us/Staves), 2026-12-17 |
| All spell skill levels, wands | Now a prefix, up to +3 (+4). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| One type's spell skill levels, wands | Now a prefix, up to +4 (+5). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Spell skill levels, foci | Now a prefix, +1 (up to +2). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Foci](https://poe2db.tw/us/Foci), 2026-12-17 |
| Minion skill levels, sceptres | Now a prefix. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Sceptres](https://poe2db.tw/us/Sceptres), 2026-12-17 |
| Amanamu's minion levels, foci (desecrated) | A prefix of +1 replaces the suffix of +1-2. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Foci](https://poe2db.tw/us/Foci), 2026-12-17 |
| Spell damage, staves, wands and foci | "More" instead of "increased", with lower values: up to 88-99% on staves, 52-57% on wands, 20-21% on foci; the form with mana up to 35-40% and 25-28%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Damage of one type, staves, wands and foci | GGG: "more" instead of "increased". | poe2db lists no such prefix in either form. Its list is used, because a target needs a tier; which is right is not established. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Curse effect, wands and staves | New suffix, 13-18% and 19-25%. | Agree on the values; poe2db words it as curse magnitudes. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Decay inflicted, wands and staves | New suffix, 31-37% and 41-57%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Chance of two more spell projectiles, wands and staves | New suffix, 10-15% and 16-20%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Maximum elemental infusions, wands and staves | New suffix, +1 and +2. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Exposure effect, wands and staves | New suffix, 25-40% and 41-55%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Withered magnitude, wands and staves | New suffix, 19-29% and 31-37%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Chance of one more power charge, wands and staves | New suffix, 30-50%. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Puppet Master stacks, sceptres | New suffix, 20-35% and 36-50% surpassing chance on a command skill. | GGG only on 2026-12-17: poe2db's sceptre page did not list it. It does since 2026-12-24, after the game's patch 1.0.1, and the data has the target. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Sceptres](https://poe2db.tw/us/Sceptres), 2026-12-17 |
| New weapon suffixes | 18 new ones that GGG does not name. | poe2db's class pages are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Critical hit chance, martial weapons | Now an increase local to the weapon, 57-66% at the best tier; before, a flat +4.41-5%. Existing items keep theirs. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Critical hit chance "of Unmaking", amulets | 35-40% (35-38%). | GGG names no item; poe2db has 35-40% on amulets and other values under the same name elsewhere. poe2db's values are used per class. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-17 |
| The "of Unmaking" guaranteed modifier | Every weapon type can get it as a Corrupted Precursor Beacon reward. | GGG only; the helper covers no beacon reward. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Added damage, two-handed weapons | About 9% lower. | poe2db's values are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Two Hand Maces](https://poe2db.tw/us/Two_Hand_Maces), 2026-12-17 |
| Critical damage bonus, gloves | Can no longer roll. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Gloves](https://poe2db.tw/us/Gloves_dex), 2026-12-17 |
| Critical hit chance, gloves | Can now roll. | Agree; poe2db has 30-34% at the best tier. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Gloves](https://poe2db.tw/us/Gloves_dex), 2026-12-17 |
| Maximum life, armour | 225-250 at the best body armour tier (200-214), lower tiers adjusted. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Body Armours](https://poe2db.tw/us/Body_Armours_str), 2026-12-17 |
| Flask charges per second, belts | New prefix. | GGG: 0.56-0.62 at the best tier; poe2db: 0.57-0.62. The data file has poe2db's row; GGG's lower end is the authoritative one. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Spell damage, amulets | 39-45% at the best tier (27-30%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-17 |
| Fire damage, rings | 35-40% at the best tier (27-30%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Cold damage, rings | 35-40% at the best tier (27-30%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Lightning damage, rings | 35-40% at the best tier (27-30%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Chaos damage, rings | 35-40% at the best tier (27-30%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Cast speed, jewellery | 21-24% at the best tier (25-28%). | Amulets agree. poe2db's best ring tier is 19-20%; its tiers are used per class. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Cast speed, wands and foci | 28-30% at the best tier (33-35%). | Wands agree. poe2db's best focus tier is 25-27%; its tiers are used per class. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Foci](https://poe2db.tw/us/Foci), 2026-12-17 |
| Cast speed, staves | 43-48% at the best tier (50-52%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Staves](https://poe2db.tw/us/Staves), 2026-12-17 |
| Added fire, cold and lightning damage, quivers | The Cremating, Entombing and Electrocuting tiers can no longer roll. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Projectile speed, quivers | 36-40% at the best tier (42-46%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Damage with bow skills, quivers | 41-45% at the best tier (51-58%). | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Stun duration, maces, quarterstaves, spears and talismans | Not announced. | The suffix is gone from poe2db. poe2db used. | [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Reduced movement penalty while using skills | It gave an increase by mistake; fixed in 1.0.0c. GGG calls it a desecrated modifier. | poe2db lists one as an ordinary suffix on bows, crossbows and spears. poe2db's row is used. | [GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17; [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Bleeding magnitude, wands (desecrated) | Replaced by 74-89% increased damage over time. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Chance to inflict incision (desecrated) | Can no longer roll. | Agree on the classes checked: gloves, rings and the ranged weapons. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Desecrated Modifiers](https://poe2db.tw/us/Desecrated_Modifiers), 2026-12-17 |
| Chance to inflict bleeding | Can no longer roll on jewels or as a desecrated modifier, nor by corrupting a mace. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Desecrated Modifiers](https://poe2db.tw/us/Desecrated_Modifiers), 2026-12-17 |
| Chance to daze, gloves of Amanamu (desecrated) | Can no longer roll. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Gloves](https://poe2db.tw/us/Gloves_dex), 2026-12-17 |
| Most jewel modifiers | Smaller ranges. | poe2db's values are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Ruby](https://poe2db.tw/us/Ruby), 2026-12-17 |
| Critical hit chance, jewels | Can no longer roll. | Agree for the character's own; poe2db keeps one for minions on Time-Lost Sapphires. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Time-Lost Sapphire](https://poe2db.tw/us/Time-Lost_Sapphire), 2026-12-17 |
| Critical damage bonus, jewels | The plain form and the effect of ailments from critical hits can roll on every jewel type; the forms for one weapon or skill type are gone. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Ruby](https://poe2db.tw/us/Ruby), 2026-12-17 |
| Chance to blind, daze, incise or poison, jewels | Can no longer roll. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Emerald](https://poe2db.tw/us/Emerald), 2026-12-17 |
| Attack speed with one weapon type, jewels | Gone; only attack speed for all weapons rolls. | Agree. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Emerald](https://poe2db.tw/us/Emerald), 2026-12-17 |
| New jewel modifiers | 16 for jewels and 14 for Time-Lost jewels, not named by GGG. | poe2db's jewel pages are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Ruby](https://poe2db.tw/us/Ruby), 2026-12-17 |
| Time-Lost damage with crossbows and with bows | 1-2% (2-3%). | poe2db's values are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Time-Lost Emerald](https://poe2db.tw/us/Time-Lost_Emerald), 2026-12-17 |
| Time-Lost life regeneration for notable passives | 0.1-0.15% per second (0.03-0.07%). | poe2db's values are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Time-Lost Ruby](https://poe2db.tw/us/Time-Lost_Ruby), 2026-12-17 |
| Jewel radius | 30% smaller on every jewel with a radius, existing ones too. | GGG only; the helper stores no radius. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08 |
| Modifiers per player level | Now count per two levels. | poe2db's lines are used. | [GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08; [poe2db Modifiers](https://poe2db.tw/us/Modifiers), 2026-12-17 |
| Spawn weights | Not announced. | poe2db shows the numbers it showed before 1.0, and the placeholder 1 for new or moved modifiers. Known chances say when they count those pre-1.0 weights. For the ordinary placeholder tiers outside the jewels (1,485 then, 1,330 since the data of 2026-12-24) the helper counts Craft of Exile 2's weight instead, row by row, and a chance that counts one names that source with its date; 85 of them (98 then), a flat 500 that may be the site's default, are flagged as an estimate. A jewel pool, where neither source has a weight, and a desecrated pool are unknown. | [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17; [Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data patch 1.0.0.5.2, 2026-12-17 |

## Is each poe2db page 1.0

poe2db prints no version on these pages, so each verdict rests on a value or a
name that exists only since 1.0. No page the helper's data comes from still
shows the old version.

| What page | Verdict | What shows it | Source |
|---|---|---|---|
| Stackable Currency | 1.0.0c or later | Sanguar Resin and Thread, names that exist only since 1.0.0c. | [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17 |
| Omen | 1.0 | The Crystallisation omens name alloys. | [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-17 |
| Essence | 1.0 | Essence of the Breach adds a fractured crafted modifier. | [poe2db Essence](https://poe2db.tw/us/Essence), 2026-12-17 |
| Liquid Emotions | 1.0 | Contempt fractured, Melancholy Large. | [poe2db Liquid Emotions](https://poe2db.tw/us/Liquid_Emotions), 2026-12-17 |
| Desecrated Modifiers | 1.0 | Says they cannot be fractured. | [poe2db Desecrated Modifiers](https://poe2db.tw/us/Desecrated_Modifiers), 2026-12-17 |
| Keywords | 1.0 | Describes Forgemarks and Bloodmarks. | [poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17 |
| Minimum Modifier Level | 1.0 | Names the Greater and Perfect Forgemarks. | [poe2db Minimum Modifier Level](https://poe2db.tw/us/Minimum_Modifier_Level), 2026-12-17 |
| Catalysts | Cannot be told | Nothing on it is new in 1.0, and GGG announces no change to it. | [poe2db Catalysts](https://poe2db.tw/us/Catalysts), 2026-12-17 |
| Amulets | 1.0 | Spell damage 39-45% at the best tier. | [poe2db Amulets](https://poe2db.tw/us/Amulets), 2026-12-17 |
| Belts | 1.0 | The flask charge prefix. | [poe2db Belts](https://poe2db.tw/us/Belts), 2026-12-17 |
| Rings | 1.0 | Fire damage 35-40% at the best tier. | [poe2db Rings](https://poe2db.tw/us/Rings), 2026-12-17 |
| Quivers | 1.0.0c or later | Bow damage 41-45% at the best tier; names Sanguar Resin. | [poe2db Quivers](https://poe2db.tw/us/Quivers), 2026-12-17 |
| Body Armours (7 pages) | 1.0 | Life 225-250 at the best tier. | [poe2db Body Armours](https://poe2db.tw/us/Body_Armours_str), 2026-12-17 |
| Boots (6 pages) | 1.0 | Bloodforged rows and the new life values. | [poe2db Boots](https://poe2db.tw/us/Boots_dex), 2026-12-17 |
| Gloves (6 pages) | 1.0 | Critical hit chance rolls, critical damage does not. | [poe2db Gloves](https://poe2db.tw/us/Gloves_dex), 2026-12-17 |
| Helmets (6 pages) | 1.0 | Bloodforged rows and the new life values. | [poe2db Helmets](https://poe2db.tw/us/Helmets_dex), 2026-12-17 |
| Bucklers | 1.0 | Life 180-199 at the best tier, as on Tower Shields. | [poe2db Bucklers](https://poe2db.tw/us/Bucklers), 2026-12-17 |
| Tower Shields | 1.0 | The class is new. | [poe2db Tower Shields](https://poe2db.tw/us/Tower_Shields), 2026-12-17 |
| Crest Shields | 1.0 | The class is new. | [poe2db Crest Shields](https://poe2db.tw/us/Crest_Shields), 2026-12-17 |
| Targes | 1.0 | The class is new. | [poe2db Targes](https://poe2db.tw/us/Targes), 2026-12-17 |
| Foci | 1.0 | Spell skill levels are a prefix. | [poe2db Foci](https://poe2db.tw/us/Foci), 2026-12-17 |
| Wands | 1.0 | Spell skill levels are a prefix. | [poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17 |
| Staves | 1.0 | Spell skill levels are a prefix. | [poe2db Staves](https://poe2db.tw/us/Staves), 2026-12-17 |
| Sceptres | 1.0 | Minion skill levels are a prefix. | [poe2db Sceptres](https://poe2db.tw/us/Sceptres), 2026-12-17 |
| Bows | 1.0 | Critical hit chance 57-66% increased at the best tier. | [poe2db Bows](https://poe2db.tw/us/Bows), 2026-12-17 |
| Crossbows | 1.0 | The same. | [poe2db Crossbows](https://poe2db.tw/us/Crossbows), 2026-12-17 |
| Spears | 1.0 | The same; lists Bladed Spear. | [poe2db Spears](https://poe2db.tw/us/Spears), 2026-12-17 |
| Quarterstaves | 1.0 | The same. | [poe2db Quarterstaves](https://poe2db.tw/us/Quarterstaves), 2026-12-17 |
| One Hand Maces | 1.0 | The same. | [poe2db One Hand Maces](https://poe2db.tw/us/One_Hand_Maces), 2026-12-17 |
| Two Hand Maces | 1.0 | The same. | [poe2db Two Hand Maces](https://poe2db.tw/us/Two_Hand_Maces), 2026-12-17 |
| Talismans | 1.0 | The same. | [poe2db Talismans](https://poe2db.tw/us/Talismans), 2026-12-17 |
| One Hand Swords | 1.0 | The class is new. | [poe2db One Hand Swords](https://poe2db.tw/us/One_Hand_Swords), 2026-12-17 |
| Two Hand Swords | 1.0 | The class is new. | [poe2db Two Hand Swords](https://poe2db.tw/us/Two_Hand_Swords), 2026-12-17 |
| Daggers | 1.0 | The class is new. | [poe2db Daggers](https://poe2db.tw/us/Daggers), 2026-12-17 |
| Traps | 1.0 | The class is new. | [poe2db Traps](https://poe2db.tw/us/Traps), 2026-12-17 |
| Ruby, Emerald, Sapphire, Diamond | 1.0 | Critical hit chance, bleeding, daze and poison chance are gone. | [poe2db Ruby](https://poe2db.tw/us/Ruby), 2026-12-17 |
| Time-Lost Ruby, Emerald, Sapphire, Diamond | 1.0 | The same, and the new Duelist and Shadow rows. | [poe2db Time-Lost Ruby](https://poe2db.tw/us/Time-Lost_Ruby), 2026-12-17 |
| Crafting | Before 1.0; not used | A wiki text whose Crystallisation omens do not name alloys. | [poe2db Crafting](https://poe2db.tw/us/Crafting), 2026-12-17 |
| Reforging Bench | Name from before 1.0; not used | GGG renamed the bench. | [poe2db Reforging Bench](https://poe2db.tw/us/Reforging_Bench), 2026-12-17 |

The spawn weights on these pages are the exception. Of the 5,947 ordinary
equipment tiers that kept their text, name and item level, 5,943 show the
weight they had before 1.0. That fits poe2db not having refreshed them, and it
fits weights the game did not change; which it is is not established (see the
last row of the modifier table).

## Not established

What no accepted source answers. Each row says what the helper does until it is
settled, and the cheapest check. The checks marked "in game" need the owner.

| What is open | What the helper does | What would settle it | What the sources say |
|---|---|---|---|
| Does a desecrated modifier count towards the Fracturing Orb's four? | Does not count it. | In game: hold the orb over a rare with three ordinary modifiers and one desecrated one, without clicking. Usable means it counts. | Read literally, GGG says no ([GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08). The simulator counts any four ([Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), 2026-12-17). By the owner's rule of 2026-12-21 GGG's own text wins over the simulator, so this stays open and the helper follows GGG's reading. |
| The text after "Item Class:" for the seven new classes | Uses poe2db's plural names. `Two Hand Swords` is measured (the owner's copied sword, 2026-12-22); the other six are open. | In game: copy one item of each of the six. | poe2db's names only ([poe2db Items](https://poe2db.tw/us/Items), 2026-12-17). |
| Which bones, lord omens and item groups cover the new classes | Follows the group poe2db lists the class's essences under. | In game: the item on a Trap, Dagger, Sword and each shield. | The item texts say only weapon, armour or jewellery ([poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17; [poe2db Omen](https://poe2db.tw/us/Omen), 2026-12-17). |
| How the game writes a modifier that is fractured and crafted | Reads both tags. | In game: copy an item after Essence of the Breach or Liquid Contempt. | GGG says only that its look is distinct ([GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08). |
| A jawbone on One Hand Swords, Two Hand Swords, Daggers and Traps (`jawbone-new-weapons`) | Since 1.0.2 the six bone routes cover these classes, and every desecration there resolves to a jawbone, on the owner's decision of 2026-12-19. Answered on 2026-12-24 by the notes of the game's patch 1.0.1 ([`patch-1-0-1.md`](patch-1-0-1.md)): the lord omens, which act only on a desecration, work on these classes. Since 1.0.7 the routes no longer name the fact, and a lord's omen is named there. | In game: a Preserved Jawbone on a rare One Hand Sword, Two Hand Sword, Dagger and Trap, each with a free slot. Accepted, with a desecrated modifier added, settles it for that class; refused with nothing spent is the measurement against it, and the class leaves the bone routes again. | poe2db's text says a jawbone desecrates a rare weapon or quiver and names no class ([poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-10-28); GGG's essence fix counts Traps as martial weapons ([GGG 1.0.0c](https://pathofexile2.com/community/post/12865), 2026-12-17). No desecration on these classes has been seen. |
| Two prefixes and two suffixes on a rare jewel | Plans with two and two. | In game: copy a full rare jewel. | The keyword text gives three and three for a rare and names no exception ([poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17). |
| How an Orb of Alchemy splits its four modifiers between the sides (`alchemy-two-two`) | Since 1.0.2 the three magic-start routes take an Orb of Alchemy on a normal item where no transmutation fits, and project two prefixes and two suffixes; its odds are unknown. It is not used on a magic item, where what it keeps is not stated. | In game: an Orb of Alchemy on five spare normal rings, each copied after. Two and two every time supports the projection; three and one on any is the measurement against it. | The item text says four random modifiers and names no split ([poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-10-28); the game picks them by weight, so a three-and-one split is possible on its face. |
| Whether an Ancient bone's Minimum Modifier Level of 40 reaches the options the Well of Souls offers for its modifier (`ancient-bone-reveal-level`) | Since 1.0.2 a reveal's estimate draws its ordinary options at level 40 or above when the bone the route names for the desecration is an Ancient one (only while the class's Preserved bone is blocked), and says it rests on this fact; after a Preserved or Gnawed bone, and for the exclusive options, nothing changes. It is the owner's decision of 2026-12-20. | In game: on spare rares of item level 40 or more, desecrate with an Ancient bone and reveal, and note each ordinary option's tier and its level from the data, about ten reveals; then the same count after a Preserved bone as the control. No ordinary option below level 40 after the Ancient bone while the Preserved reveals show some supports the fact; any ordinary option below level 40 after the Ancient bone is the measurement against it, and the estimate goes back to drawing with no level. If the Preserved reveals show no option below level 40 either, the check cannot tell. | The item text gives the Ancient bones a Minimum Modifier Level of 40 and says nothing of the reveal's options ([poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-10-28). No source and no count was found that says whether the level carries to them. |
| "More" damage of one type on caster weapons | Uses poe2db's list, which has none. | In game: copy a caster weapon that has one. | GGG says it exists ([GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08); poe2db does not list it ([poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17). |
| Whether the weights from before 1.0 still hold, and the weights of new modifiers | Says when a chance counts poe2db's weights from before 1.0. Counts Craft of Exile 2's weight for the placeholder tiers outside the jewels (1,485 then, 1,330 since 2026-12-24), naming that source, and says "estimate" where a counted tier is one of its flat 500s (98 then, 85 now). What the game's patch 1.0.1 changed is in [`patch-1-0-1.md`](patch-1-0-1.md). Calls a jewel pool and a desecrated pool unknown. | poe2db refreshing its numbers, or a large count of rolls. | poe2db shows old numbers and placeholders ([poe2db Wands](https://poe2db.tw/us/Wands), 2026-12-17). Craft of Exile 2 gives a value for 1,485 of the placeholder tiers and credits community-gathered data for them; on the tiers poe2db does weigh in the 24 pools where poe2db's weights have gaps, it gives poe2db's value (342 of 342), and for the three-attribute body armours, Daggers, the swords and Traps nothing checks it ([Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), data patch 1.0.0.5.2, 2026-12-17). It gives every jewel modifier 1. |
| How a flux maps tiers and values, but for a Void Flux's tier on a cold resistance, and whether its pick can fall on a fractured resistance beside one it can alter | Gives a flux's chance to convert, not the tier it lands on, except a Void Flux on a cold resistance (since 1.0.3, `void-flux-cold-tiers`, below). Since 1.0.2 the state-ordered routes flux too and, where the tier is not counted, assume the new modifier reaches the target's floor; a flux that may turn a target leaves the route's chance unknown, and so does one beside a fractured match. | In game: one flux on a known tier, copied before and after; a Blazing Flux on a ring with a fractured cold and an unfractured lightning resistance, several times. | "Equivalent" is all the text says ([poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency), 2026-12-17). The simulator left a fractured resistance unchanged (below, "Settled by the owner's simulator rule"). |
| How the game copies a Greater and a Perfect Forgemark (`forgemark-grade-wording`), by what weights a Bloodforged modifier is picked, and which Bloodvial gives which on an amulet in the game (brought up to date 2026-12-23) | Since 1.0.5 reads and plans them by the assumed words `Greater Forgemark` and `Perfect Forgemark`, and reports a mark in any other wording instead of guessing. Takes a bare `Forgemark` above item level 64, except on a Jewel, for one of unknown grade, with its outcome `odds unknown`, and asks for the line. Gives a Bloodmark's forge outcome, and a Bloodforged target's chance, as `odds unknown`. Picks the amulet's Bloodvial by the simulator's split (`bloodforged-vial-split`). Plans no Sanguar currency: the mark's text does not say which modifier it stands for. | In game: the copy of an item with a Greater or a Perfect Forgemark on it, before forging; for the weights and the split, a large count. | Answered on 2026-12-22 by three copies of the owner's Magic two hand sword (measured, one item): a plain Forgemark (the grade is inferred) and an Upgrading one copy as `Forgemark` and `Upgrading Forgemark`, and one forge left both fractured, the upgraded modifier one tier higher. Also answered on 2026-12-22: a Forgemark rolls from the ordinary pool by its ordinary weights (read in the site's code), and forging leaves every mark fractured and not crafted, 600 of 600, which kind of mark not recorded ([Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), 2026-12-22: simulator (Craft of Exile 2), not measured in game). One Bloodmark is measured: the owner's amulet, copied before and after forging, 2026-12-22 ([`crafting-mechanics.md`](crafting-mechanics.md) § "Forgemarks and Bloodmarks"). The rest is not stated ([poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17). |
| What Bloodstone of Sevira does | Listed it, no more, until 1.0.7. poe2db no longer has it (2026-12-24), so the helper does not either. | In game: its item text, if it still exists. | No effect text ([poe2db Bloodstone of Sevira](https://poe2db.tw/us/Bloodstone_of_Sevira), 2026-12-17). |
| Whether the bases gone from poe2db were renamed or removed | Leaves them out. | A later poe2db page or GGG text. | GGG confirms only Sword Spear ([GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08). |

### Settled by the owner's simulator rule

On 2026-12-21 the owner ruled that a Craft of Exile 2 result counts as
confirmed game behaviour, with GGG's own text still winning over it. These
questions were open here until then; the simulator answered each, and no
GGG or poe2db text contradicts it, so each now rests on a simulator fact
(label: simulator (Craft of Exile 2), not measured in game;
[Craft of Exile 2](https://beta.craftofexile.com/?game=poe2), tries of
2026-12-17 on its 1.0.0.5.2 data). The in-game check beside each would make
the fact measured; a contrary result would reverse it.

- **Whether the orb can pick the Mark of the Abyssal Lord, and whether the
  mark counts** (`abyss-mark-fracturable`, settled 2026-12-21). The guides
  from before 1.0 said it is never picked; the simulator could use the orb
  on a rare with the mark and three other modifiers and picked the mark 46
  times in 200. Since 1.0.3 the helper counts the mark towards the four and
  in the orb's pool, and gives the orb's odds where the mark is on the
  item. In game: hold the orb over a rare with the mark and three other
  modifiers; if usable, one click on a spare item.
- **Whether the orb can pick an unrevealed desecrated modifier**
  (`unrevealed-unfracturable`, settled 2026-12-21). Never picked in 200
  tries; the helper never picks it. In game: one click on a spare rare with
  three ordinary modifiers and an unrevealed one, if the orb is usable.
- **The item classes a Fracturing Orb works on** (`fracture-any-class`,
  settled 2026-12-21). No source names an exception, and the simulator
  offers the orb on all equipment and jewels; the helper treats every class
  it covers as fracturable. In game: GGG text, or the orb held over an item
  of a class not yet seen.
- **A swap currency (a Perfect or corrupted essence, an alloy, a liquid
  emotion) on an item that holds a modifier of its family**
  (`swap-family-refused`, settled 2026-12-21). GGG's notes and the item
  text say only that it removes a random modifier and adds one
  ([GGG 1.0.0](https://pathofexile2.com/community/post/683), 2026-12-08;
  [poe2db Stackable Currency](https://poe2db.tw/us/Stackable_Currency),
  2026-12-17), which does not contradict the simulator: it refused every
  time, over thirty conflict cases of every kind at 100 to 400 tries each,
  the item left unchanged. Perfect Essence of the Infinite, with three
  outcomes, is not refused there, and no route aims at it. The helper
  refuses such a currency while the family is on the item, at any tier, in
  listed and in state order, and says to remove that modifier first; with
  that modifier fractured, the currency is unusable on the item for good.
  The behaviour is one value per kind, every one shipped as refused; the
  other value, a certain removal of that modifier, is built and tested
  behind it. In game: Essence of Hysteria on spare boots with movement
  speed and three more modifiers, or on a ring with mana regeneration; then
  the Celestial Alloy on a weapon with accuracy and a liquid emotion on a
  jewel holding its family. Refused with nothing spent is the measurement;
  applied, note what left, three to five times.
- **A second crafted modifier: refused, or the first one goes**
  (`crafted-second-refused`, settled 2026-12-21). The limit is one
  ([poe2db Keywords](https://poe2db.tw/us/Keywords), 2026-12-17); the
  simulator refuses the second. The helper plans no second crafted
  currency. In game: a Perfect essence or an alloy on an item with a
  crafted modifier.
- **A Chaos Orb on a rare whose only modifier is fractured**
  (`chaos-only-fractured-adds`, settled 2026-12-21). It adds one modifier
  and removes none, 200 of 200 tries on boots; the tester then took it for
  something the site alone does. Since 1.0.3 the helper counts a Chaos Orb
  there as an add alone. Not tried: two or more modifiers, all fractured.
  In game: a Chaos Orb on a spare rare whose only modifier is fractured,
  copied before and after.
- **How a Void Flux maps a cold resistance's tier**
  (`void-flux-cold-tiers`, settled 2026-12-21). Cold T8 becomes chaos T6,
  T7 T5, T6 T4, T5 and T4 T3, T3 and T2 T2, T1 T1, 20 tries per tier; the
  site's cold and chaos tier rows were read against the app's on
  2026-12-21. Since 1.0.3 the helper counts that tier. The other fluxes,
  a Void Flux on fire or lightning and the value inside the tier stay in
  the table above. In game: a Void Flux on a spare item's cold
  resistance of a known tier, copied before and after.
- **Whether a flux can be spent on a fractured resistance** (settled
  2026-12-21, the flux row of the slot spec's table). It leaves it
  unchanged and reports success, 20 of 20 tries; whether its pick can fall
  on the fractured one beside one it can alter stays open, in the table
  above. In game: a flux on a spare item whose one matching resistance is
  fractured, copied before and after.
- **The side that loses a modifier when the added modifier's side is
  full** (`essence-full-side-removal`, settled 2026-12-21). No text covers
  it; the simulator takes it from that side, and the helper does too. In
  game: a prefix Perfect essence on a rare with three prefixes and one
  suffix, three times.
