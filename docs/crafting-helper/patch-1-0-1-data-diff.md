# What changed in the crafting data

Written by `py -3 -m tools.crafting_helper.poe2db diff`. Old pages from https://poe2db.tw, fetched 2026-12-17; new pages from https://poe2db.tw, fetched 2026-12-24.

Modifiers are matched by their text: a reworded one is one removed and one added. Side flips are modifiers of unchanged text that moved between prefix and suffix. A base is counted once per attribute variant. A placeholder row is a tier whose weight on poe2db is 1, which stands for a weight poe2db does not have; the table counts the ordinary pool only. Essences, liquid emotions, Bloodforged modifiers and a base's own level and modifiers are not compared.

| Class | Modifiers | added | removed | side flips | tier values changed | Bases | added | removed | placeholder rows |
|---|---|---|---|---|---|---|---|---|---|
| Gloves | 58 -> 58 | 0 | 0 | 0 | 0 | 196 -> 197 | 1 | 0 | 30 of 1086 -> 30 of 1086 |
| Boots | 53 -> 53 | 0 | 0 | 0 | 0 | 185 -> 189 | 4 | 0 | 0 of 792 -> 0 of 792 |
| Helmets | 61 -> 61 | 0 | 0 | 0 | 0 | 252 -> 256 | 4 | 0 | 0 of 816 -> 0 of 816 |
| Body Armours | 57 -> 57 | 0 | 0 | 0 | 0 | 354 -> 359 | 7 | 2 | 212 of 1091 -> 212 of 1091 |
| Tower Shields | 37 -> 37 | 0 | 0 | 0 | 0 | 57 -> 57 | 0 | 0 | 123 of 123 -> 123 of 123 |
| Crest Shields | 41 -> 41 | 0 | 0 | 0 | 0 | 45 -> 46 | 1 | 0 | 132 of 132 -> 132 of 132 |
| Targes | 41 -> 41 | 0 | 0 | 0 | 0 | 43 -> 43 | 0 | 0 | 134 of 134 -> 134 of 134 |
| Quivers | 24 -> 24 | 0 | 0 | 0 | 0 | 11 -> 11 | 0 | 0 | 2 of 97 -> 2 of 97 |
| Bucklers | 33 -> 33 | 0 | 0 | 0 | 0 | 49 -> 50 | 1 | 0 | 0 of 118 -> 0 of 118 |
| Foci | 35 -> 35 | 0 | 0 | 0 | 0 | 51 -> 51 | 0 | 0 | 6 of 108 -> 6 of 108 |
| Wands | 46 -> 46 | 0 | 0 | 0 | 0 | 17 -> 17 | 0 | 0 | 51 of 152 -> 51 of 152 |
| One Hand Maces | 44 -> 44 | 0 | 0 | 0 | 0 | 36 -> 36 | 0 | 0 | 17 of 155 -> 17 of 155 |
| One Hand Swords | 45 -> 45 | 0 | 0 | 0 | 0 | 26 -> 28 | 2 | 0 | 161 of 161 -> 161 of 161 |
| Daggers | 43 -> 43 | 0 | 0 | 0 | 0 | 24 -> 27 | 3 | 0 | 157 of 157 -> 0 of 157 |
| Sceptres | 22 -> 23 | 1 | 0 | 0 | 0 | 13 -> 13 | 0 | 0 | 4 of 150 -> 6 of 152 |
| Spears | 43 -> 43 | 0 | 0 | 0 | 0 | 37 -> 37 | 0 | 0 | 10 of 160 -> 10 of 160 |
| Bows | 41 -> 41 | 0 | 0 | 0 | 0 | 36 -> 36 | 0 | 0 | 10 of 144 -> 10 of 144 |
| Staves | 45 -> 45 | 0 | 0 | 0 | 0 | 18 -> 18 | 0 | 0 | 57 of 158 -> 57 of 158 |
| Two Hand Maces | 44 -> 44 | 0 | 0 | 0 | 0 | 40 -> 40 | 0 | 0 | 17 of 155 -> 17 of 155 |
| Two Hand Swords | 45 -> 45 | 0 | 0 | 0 | 0 | 32 -> 32 | 0 | 0 | 161 of 161 -> 161 of 161 |
| Quarterstaves | 35 -> 35 | 0 | 0 | 0 | 0 | 37 -> 37 | 0 | 0 | 7 of 153 -> 7 of 153 |
| Crossbows | 41 -> 41 | 0 | 0 | 0 | 0 | 38 -> 39 | 1 | 0 | 11 of 151 -> 11 of 151 |
| Talismans | 46 -> 46 | 0 | 0 | 0 | 0 | 31 -> 31 | 0 | 0 | 15 of 161 -> 15 of 161 |
| Traps | 41 -> 41 | 1 | 1 | 0 | 0 | 22 -> 22 | 0 | 0 | 149 of 149 -> 149 of 149 |
| Belts | 39 -> 39 | 0 | 0 | 0 | 0 | 18 -> 18 | 0 | 0 | 5 of 140 -> 5 of 140 |
| Amulets | 65 -> 65 | 0 | 0 | 0 | 6 | 24 -> 26 | 2 | 0 | 9 of 212 -> 9 of 212 |
| Rings | 53 -> 53 | 0 | 0 | 0 | 16 | 27 -> 27 | 0 | 0 | 5 of 203 -> 5 of 203 |
| Jewels | 358 -> 358 | 0 | 0 | 0 | 0 | 8 -> 8 | 0 | 0 | 702 of 702 -> 702 of 702 |

## Gloves

- bases added: 1: Runemastered Destroyer Mitts (str)
- placeholder rows, normal, str: 5 of 182 -> 5 of 182
- placeholder rows, normal, dex: 5 of 174 -> 5 of 174
- placeholder rows, normal, int: 5 of 178 -> 5 of 178
- placeholder rows, normal, str_dex: 5 of 184 -> 5 of 184
- placeholder rows, normal, str_int: 5 of 188 -> 5 of 188
- placeholder rows, normal, dex_int: 5 of 180 -> 5 of 180
- placeholder rows, desecrated, str: 8 of 8 -> 8 of 8
- placeholder rows, desecrated, dex, str_dex: 10 of 10 -> 10 of 10
- placeholder rows, desecrated, int, str_int: 11 of 11 -> 11 of 11
- placeholder rows, desecrated, dex_int: 13 of 13 -> 13 of 13

## Boots

- bases added: 4: Runemastered Bold Sabatons (str_dex), Runemastered Frayed Shoes (dex_int), Runemastered Monument Greaves (str), Runemastered Reefsteel Greaves (str)
- placeholder rows, desecrated, str, dex, int, str_dex, str_int, dex_int: 15 of 15 -> 15 of 15

## Helmets

- bases added: 4: Runemastered Closed Helm (str_dex), Runemastered Goliath Greathelm (str), Runemastered Lavish Crown (str_int), Runemastered Shaded Mask (dex_int)
- placeholder rows, desecrated, str, dex_int: 14 of 14 -> 14 of 14
- placeholder rows, desecrated, dex: 13 of 13 -> 13 of 13
- placeholder rows, desecrated, int: 12 of 12 -> 12 of 12
- placeholder rows, desecrated, str_dex: 16 of 16 -> 16 of 16
- placeholder rows, desecrated, str_int: 15 of 15 -> 15 of 15

## Body Armours

- bases added: 7: Runeforged Exquisite Vest (dex), Runemastered Ascetic Garb (dex_int), Runemastered Chieftain Cuirass (str), Runemastered Gladiator Armour (str_dex), Runemastered Lamellar Mail (str_dex), Runemastered Maji Platemail (str_dex), Runemastered Reckoner Jacket (dex_int)
- bases removed: 2: Runeforged Exquisite Vest (dex_int), Runemastered Torment Jacket (dex_int)
- placeholder rows, normal, int: 3 of 141 -> 3 of 141
- placeholder rows, normal, str_int, dex_int: 3 of 152 -> 3 of 152
- placeholder rows, normal, str_dex_int: 203 of 203 -> 203 of 203
- placeholder rows, desecrated, str: 10 of 10 -> 10 of 10
- placeholder rows, desecrated, dex, str_dex: 12 of 12 -> 12 of 12
- placeholder rows, desecrated, int, str_int: 11 of 11 -> 11 of 11
- placeholder rows, desecrated, dex_int, str_dex_int: 13 of 13 -> 13 of 13

## Tower Shields

- placeholder rows, normal, all: 123 of 123 -> 123 of 123
- placeholder rows, desecrated, all: 17 of 17 -> 17 of 17

## Crest Shields

- bases added: 1: Runemastered Deified Crest Shield
- placeholder rows, normal, all: 132 of 132 -> 132 of 132
- placeholder rows, desecrated, all: 19 of 19 -> 19 of 19

## Targes

- placeholder rows, normal, all: 134 of 134 -> 134 of 134
- placeholder rows, desecrated, all: 19 of 19 -> 19 of 19

## Quivers

- placeholder rows, normal, all: 2 of 97 -> 2 of 97
- placeholder rows, desecrated, all: 8 of 8 -> 8 of 8

## Bucklers

- bases added: 1: Runemastered Laminate Buckler
- placeholder rows, desecrated, all: 14 of 14 -> 14 of 14

## Foci

- placeholder rows, normal, all: 6 of 108 -> 6 of 108
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Wands

- placeholder rows, normal, all: 51 of 152 -> 51 of 152
- placeholder rows, desecrated, all: 15 of 15 -> 15 of 15

## One Hand Maces

- placeholder rows, normal, all: 17 of 155 -> 17 of 155
- placeholder rows, desecrated, all: 16 of 16 -> 16 of 16

## One Hand Swords

- bases added: 2: Runeforged Sanctuary Sword, Runeforged Shortsword
- placeholder rows, normal, all: 161 of 161 -> 161 of 161
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Daggers

- tier changes: 0 values, 0 tiers added, 0 removed
  - prefix `#% increased Elemental Damage with Attacks`
    - all: tier 1 (Devastating, ilvl 81): weight 1 -> 500
    - all: tier 2 (Overpowering, ilvl 60): weight 1 -> 500
    - all: tier 3 (Unleashed, ilvl 46): weight 1 -> 500
    - all: tier 4 (Empowering, ilvl 33): weight 1 -> 500
    - all: tier 5 (Infusing, ilvl 16): weight 1 -> 500
    - all: tier 6 (Catalysing, ilvl 4): weight 1 -> 500
  - prefix `#% increased Physical Damage`
    - all: tier 1 (Merciless, ilvl 82): weight 1 -> 25
    - all: tier 2 (Tyrannical, ilvl 75): weight 1 -> 50
    - all: tier 3 (Cruel, ilvl 60): weight 1 -> 100
    - all: tier 4 (Bloodthirsty, ilvl 46): weight 1 -> 200
    - all: tier 5 (Vicious, ilvl 33): weight 1 -> 400
    - all: tier 6 (Wicked, ilvl 16): weight 1 -> 1000
    - all: tier 7 (Serrated, ilvl 8): weight 1 -> 1000
    - all: tier 8 (Heavy, ilvl 1): weight 1 -> 1000
  - prefix `#% increased Physical Damage / +# to Accuracy Rating`
    - all: tier 1 (Dictator's, ilvl 81): weight 1 -> 100
    - all: tier 2 (Emperor's, ilvl 70): weight 1 -> 200
    - all: tier 3 (Conqueror's, ilvl 65): weight 1 -> 400
    - all: tier 4 (Champion's, ilvl 54): weight 1 -> 600
    - all: tier 5 (Mercenary's, ilvl 38): weight 1 -> 1000
    - all: tier 6 (Reaver's, ilvl 23): weight 1 -> 1000
    - all: tier 7 (Journeyman's, ilvl 14): weight 1 -> 1000
    - all: tier 8 (Squire's, ilvl 8): weight 1 -> 1000
  - prefix `+# to Accuracy Rating`
    - all: tier 1 (Amazon's, ilvl 76): weight 1 -> 200
    - all: tier 2 (Ranger's, ilvl 67): weight 1 -> 300
    - all: tier 3 (Hunter's, ilvl 58): weight 1 -> 600
    - all: tier 4 (Steady, ilvl 48): weight 1 -> 600
    - all: tier 5 (Consistent, ilvl 36): weight 1 -> 800
    - all: tier 6 (Deliberate, ilvl 26): weight 1 -> 800
    - all: tier 7 (Focused, ilvl 18): weight 1 -> 800
    - all: tier 8 (Reliable, ilvl 13): weight 1 -> 800
    - all: tier 9 (Precise, ilvl 8): weight 1 -> 800
  - prefix `Adds # to # Cold Damage`
    - all: tier 1 (Crystalising, ilvl 81): weight 1 -> 80
    - all: tier 2 (Entombing, ilvl 75): weight 1 -> 200
    - all: tier 3 (Polar, ilvl 65): weight 1 -> 320
    - all: tier 4 (Glaciated, ilvl 60): weight 1 -> 480
    - all: tier 5 (Frozen, ilvl 54): weight 1 -> 800
    - all: tier 6 (Freezing, ilvl 46): weight 1 -> 800
    - all: tier 7 (Frigid, ilvl 33): weight 1 -> 800
    - all: tier 8 (Icy, ilvl 16): weight 1 -> 800
    - all: tier 9 (Chilled, ilvl 8): weight 1 -> 800
    - all: tier 10 (Frosted, ilvl 1): weight 1 -> 800
  - prefix `Adds # to # Fire Damage`
    - all: tier 1 (Carbonising, ilvl 81): weight 1 -> 90
    - all: tier 2 (Cremating, ilvl 75): weight 1 -> 225
    - all: tier 3 (Blasting, ilvl 65): weight 1 -> 360
    - all: tier 4 (Incinerating, ilvl 60): weight 1 -> 540
    - all: tier 5 (Scorching, ilvl 54): weight 1 -> 900
    - all: tier 6 (Flaming, ilvl 46): weight 1 -> 900
    - all: tier 7 (Burning, ilvl 33): weight 1 -> 900
    - all: tier 8 (Smoking, ilvl 16): weight 1 -> 900
    - all: tier 9 (Smouldering, ilvl 8): weight 1 -> 900
    - all: tier 10 (Heated, ilvl 1): weight 1 -> 900
  - prefix `Adds # to # Lightning Damage`
    - all: tier 1 (Vapourising, ilvl 81): weight 1 -> 110
    - all: tier 2 (Electrocuting, ilvl 75): weight 1 -> 275
    - all: tier 3 (Discharging, ilvl 65): weight 1 -> 440
    - all: tier 4 (Shocking, ilvl 60): weight 1 -> 660
    - all: tier 5 (Arcing, ilvl 54): weight 1 -> 1100
    - all: tier 6 (Sparking, ilvl 46): weight 1 -> 1100
    - all: tier 7 (Crackling, ilvl 33): weight 1 -> 1100
    - all: tier 8 (Snapping, ilvl 16): weight 1 -> 1100
    - all: tier 9 (Buzzing, ilvl 8): weight 1 -> 1100
    - all: tier 10 (Humming, ilvl 1): weight 1 -> 1100
  - prefix `Adds # to # Physical Damage`
    - all: tier 1 (Flaring, ilvl 75): weight 1 -> 100
    - all: tier 2 (Tempered, ilvl 65): weight 1 -> 200
    - all: tier 3 (Razor-sharp, ilvl 60): weight 1 -> 400
    - all: tier 4 (Annealed, ilvl 54): weight 1 -> 600
    - all: tier 5 (Gleaming, ilvl 46): weight 1 -> 1000
    - all: tier 6 (Honed, ilvl 33): weight 1 -> 1000
    - all: tier 7 (Polished, ilvl 16): weight 1 -> 1000
    - all: tier 8 (Burnished, ilvl 8): weight 1 -> 1000
    - all: tier 9 (Glinting, ilvl 1): weight 1 -> 1000
  - suffix `#% increased Attack Speed`
    - all: tier 1 (of Celebration, ilvl 77): weight 1 -> 100
    - all: tier 2 (of Infamy, ilvl 60): weight 1 -> 200
    - all: tier 3 (of Fame, ilvl 45): weight 1 -> 500
    - all: tier 4 (of Acclaim, ilvl 37): weight 1 -> 500
    - all: tier 5 (of Renown, ilvl 30): weight 1 -> 1000
    - all: tier 6 (of Mastery, ilvl 22): weight 1 -> 1000
    - all: tier 7 (of Ease, ilvl 11): weight 1 -> 1000
    - all: tier 8 (of Skill, ilvl 1): weight 1 -> 1000
  - suffix `#% increased Critical Hit Chance`
    - all: tier 1 (of Unmaking, ilvl 73): weight 1 -> 250
    - all: tier 2 (of Ruin, ilvl 59): weight 1 -> 500
    - all: tier 3 (of Calamity, ilvl 44): weight 1 -> 500
    - all: tier 4 (of Disaster, ilvl 30): weight 1 -> 1000
    - all: tier 5 (of Havoc, ilvl 20): weight 1 -> 1000
    - all: tier 6 (of Menace, ilvl 1): weight 1 -> 1000
  - suffix `#% increased Magnitude of Damaging Ailments you inflict`
    - all: tier 1 (of Degeneration, ilvl 70): weight 1 -> 500
    - all: tier 2 (of Slow Demise, ilvl 55): weight 1 -> 500
  - suffix `#% reduced Attribute Requirements`
    - all: tier 1 (of the Proficient, ilvl 60): weight 1 -> 1000
    - all: tier 2 (of the Skilled, ilvl 52): weight 1 -> 1000
    - all: tier 3 (of the Talented, ilvl 40): weight 1 -> 1000
    - all: tier 4 (of the Apt, ilvl 32): weight 1 -> 1000
    - all: tier 5 (of the Worthy, ilvl 24): weight 1 -> 1000
  - suffix `+# to Accuracy Rating / #% increased Light Radius`
    - all: tier 1 (of Radiance, ilvl 30): weight 1 -> 1000
    - all: tier 2 (of Light, ilvl 15): weight 1 -> 1000
    - all: tier 3 (of Shining, ilvl 8): weight 1 -> 1000
  - suffix `+# to Dexterity`
    - all: tier 1 (of the Phantom, ilvl 74): weight 1 -> 500
    - all: tier 2 (of the Jaguar, ilvl 66): weight 1 -> 500
    - all: tier 3 (of the Leopard, ilvl 55): weight 1 -> 500
    - all: tier 4 (of the Panther, ilvl 44): weight 1 -> 500
    - all: tier 5 (of the Falcon, ilvl 33): weight 1 -> 500
    - all: tier 6 (of the Fox, ilvl 22): weight 1 -> 500
    - all: tier 7 (of the Lynx, ilvl 11): weight 1 -> 500
    - all: tier 8 (of the Mongoose, ilvl 1): weight 1 -> 500
  - suffix `+# to Intelligence`
    - all: tier 1 (of the Virtuoso, ilvl 74): weight 1 -> 500
    - all: tier 2 (of the Savant, ilvl 66): weight 1 -> 500
    - all: tier 3 (of the Sage, ilvl 55): weight 1 -> 500
    - all: tier 4 (of the Philosopher, ilvl 44): weight 1 -> 500
    - all: tier 5 (of the Augur, ilvl 33): weight 1 -> 500
    - all: tier 6 (of the Prodigy, ilvl 22): weight 1 -> 500
    - all: tier 7 (of the Student, ilvl 11): weight 1 -> 500
    - all: tier 8 (of the Pupil, ilvl 1): weight 1 -> 500
  - suffix `+# to Level of all Melee Skills`
    - all: tier 1 (of War, ilvl 81): weight 1 -> 50
    - all: tier 2 (of Battle, ilvl 55): weight 1 -> 125
    - all: tier 3 (of Conflict, ilvl 36): weight 1 -> 250
    - all: tier 4 (of Dueling, ilvl 18): weight 1 -> 375
  - suffix `+# to Maximum Darkness`
    - all: tier 1 (of the Eclipse, ilvl 75): weight 1 -> 500
    - all: tier 2 (of Dusk, ilvl 50): weight 1 -> 500
  - suffix `+# to Shade Limit`
    - all: tier 1 (of Nightfall, ilvl 55): weight 1 -> 500
  - suffix `+#% to Critical Damage Bonus`
    - all: tier 1 (of Destruction, ilvl 73): weight 1 -> 125
    - all: tier 2 (of Ferocity, ilvl 59): weight 1 -> 250
    - all: tier 3 (of Fury, ilvl 44): weight 1 -> 500
    - all: tier 4 (of Rage, ilvl 30): weight 1 -> 1000
    - all: tier 5 (of Anger, ilvl 21): weight 1 -> 1000
    - all: tier 6 (of Ire, ilvl 8): weight 1 -> 1000
  - suffix `Causes #% increased Stun Buildup`
    - all: tier 1 (of the Champion, ilvl 74): weight 1 -> 1000
    - all: tier 2 (of the Gladiator, ilvl 58): weight 1 -> 1000
    - all: tier 3 (of the Combatant, ilvl 44): weight 1 -> 1000
    - all: tier 4 (of the Boxer, ilvl 30): weight 1 -> 1000
    - all: tier 5 (of the Brawler, ilvl 20): weight 1 -> 1000
    - all: tier 6 (of the Pugilist, ilvl 5): weight 1 -> 1000
  - suffix `Gain # Life per enemy killed`
    - all: tier 1 (of Legend, ilvl 77): weight 1 -> 750
    - all: tier 2 (of Glory, ilvl 66): weight 1 -> 750
    - all: tier 3 (of Valour, ilvl 55): weight 1 -> 750
    - all: tier 4 (of Vanquishing, ilvl 44): weight 1 -> 750
    - all: tier 5 (of Conquest, ilvl 33): weight 1 -> 750
    - all: tier 6 (of Triumph, ilvl 22): weight 1 -> 750
    - all: tier 7 (of Victory, ilvl 11): weight 1 -> 750
    - all: tier 8 (of Success, ilvl 1): weight 1 -> 750
  - suffix `Gain # Mana per enemy killed`
    - all: tier 1 (of Assimilation, ilvl 78): weight 1 -> 750
    - all: tier 2 (of Devouring, ilvl 67): weight 1 -> 750
    - all: tier 3 (of Siphoning, ilvl 56): weight 1 -> 750
    - all: tier 4 (of Consumption, ilvl 45): weight 1 -> 750
    - all: tier 5 (of Enveloping, ilvl 34): weight 1 -> 750
    - all: tier 6 (of Infusion, ilvl 23): weight 1 -> 750
    - all: tier 7 (of Osmosis, ilvl 12): weight 1 -> 750
    - all: tier 8 (of Absorption, ilvl 1): weight 1 -> 750
  - suffix `Grants # Life per Enemy Hit`
    - all: tier 1 (of Nourishment, ilvl 40): weight 1 -> 1000
    - all: tier 2 (of Regrowth, ilvl 30): weight 1 -> 1000
    - all: tier 3 (of Restoration, ilvl 20): weight 1 -> 1000
    - all: tier 4 (of Rejuvenation, ilvl 8): weight 1 -> 1000
  - suffix `Leeches #% of Physical Damage as Life`
    - all: tier 1 (of the Vampire, ilvl 65): weight 1 -> 1000
    - all: tier 2 (of the Lamprey, ilvl 54): weight 1 -> 1000
    - all: tier 3 (of the Remora, ilvl 38): weight 1 -> 1000
    - all: tier 4 (of the Locust, ilvl 21): weight 1 -> 1000
  - suffix `Leeches #% of Physical Damage as Mana`
    - all: tier 1 (of the Desperate, ilvl 65): weight 1 -> 1000
    - all: tier 2 (of the Drought, ilvl 54): weight 1 -> 1000
    - all: tier 3 (of the Arid, ilvl 38): weight 1 -> 1000
    - all: tier 4 (of the Parched, ilvl 21): weight 1 -> 1000
- bases added: 3: Runeforged Bloodletting Dagger, Runeforged Crone Knife, Runeforged Glass Shank
- placeholder rows, normal, all: 157 of 157 -> 0 of 157
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Sceptres

- modifiers added: 1
  - suffix `#% Surpassing Chance to gain a Puppet Master stack whenever you use a Command Skill`
- placeholder rows, normal, all: 4 of 150 -> 6 of 152

## Spears

- placeholder rows, normal, all: 10 of 160 -> 10 of 160
- placeholder rows, desecrated, all: 17 of 17 -> 17 of 17

## Bows

- placeholder rows, normal, all: 10 of 144 -> 10 of 144
- placeholder rows, desecrated, all: 17 of 17 -> 17 of 17

## Staves

- placeholder rows, normal, all: 57 of 158 -> 57 of 158
- placeholder rows, desecrated, all: 14 of 14 -> 14 of 14

## Two Hand Maces

- placeholder rows, normal, all: 17 of 155 -> 17 of 155
- placeholder rows, desecrated, all: 16 of 16 -> 16 of 16

## Two Hand Swords

- placeholder rows, normal, all: 161 of 161 -> 161 of 161
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Quarterstaves

- placeholder rows, normal, all: 7 of 153 -> 7 of 153
- placeholder rows, desecrated, all: 12 of 12 -> 12 of 12

## Crossbows

- bases added: 1: Runeforged Piercing Crossbow
- placeholder rows, normal, all: 11 of 151 -> 11 of 151
- placeholder rows, desecrated, all: 15 of 15 -> 15 of 15

## Talismans

- placeholder rows, normal, all: 15 of 161 -> 15 of 161
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Traps

- modifiers added: 1
  - desecrated prefix `Skills which Throw Traps have +# Cooldown uses`
- modifiers removed: 1
  - desecrated prefix `Skills which Throw Traps have +# Cooldown Uses`
- placeholder rows, normal, all: 149 of 149 -> 149 of 149
- placeholder rows, desecrated, all: 18 of 18 -> 18 of 18

## Belts

- placeholder rows, normal, all: 5 of 140 -> 5 of 140
- placeholder rows, desecrated, all: 21 of 21 -> 21 of 21

## Amulets

- tier changes: 6 values, 0 tiers added, 0 removed
  - prefix `#% increased Spell Damage`
    - all: tier 1 (Incanter's, ilvl 75): 39 to 45 -> 42 to 48
    - all: tier 2 (Occultist's, ilvl 60): 33 to 38 -> 35 to 41
    - all: tier 3 (Professor's, ilvl 46): 27 to 32 -> 29 to 34
    - all: tier 4 (Scholar's, ilvl 33): 21 to 26 -> 24 to 28
    - all: tier 5 (Adept's, ilvl 16): 15 to 20 -> 19 to 23
    - all: tier 6 (Apprentice's, ilvl 1): 9 to 14 -> 14 to 18
- bases added: 2: Enriched Bloodstone Amulet, Enriched Crimson Amulet
- placeholder rows, normal, all: 9 of 212 -> 9 of 212
- placeholder rows, desecrated, all: 31 of 31 -> 31 of 31

## Rings

- tier changes: 16 values, 0 tiers added, 0 removed
  - prefix `#% increased Chaos Damage`
    - all: tier 3 (Darkened, ilvl 46): 23 to 28 -> 24 to 28
    - all: tier 4 (Clouded, ilvl 33): 18 to 22 -> 19 to 23
    - all: tier 5 (Tainted, ilvl 16): 13 to 17 -> 15 to 18
    - all: tier 6 (Impure, ilvl 8): 8 to 12 -> 12 to 14
  - prefix `#% increased Cold Damage`
    - all: tier 3 (Snowy, ilvl 46): 23 to 28 -> 24 to 28
    - all: tier 4 (Alpine, ilvl 33): 18 to 22 -> 19 to 23
    - all: tier 5 (Biting, ilvl 16): 13 to 17 -> 15 to 18
    - all: tier 6 (Bitter, ilvl 8): 8 to 12 -> 12 to 14
  - prefix `#% increased Fire Damage`
    - all: tier 3 (Cauterising, ilvl 46): 23 to 28 -> 24 to 28
    - all: tier 4 (Blistering, ilvl 33): 18 to 22 -> 19 to 23
    - all: tier 5 (Sizzling, ilvl 16): 13 to 17 -> 15 to 18
    - all: tier 6 (Searing, ilvl 8): 8 to 12 -> 12 to 14
  - prefix `#% increased Lightning Damage`
    - all: tier 3 (Coursing, ilvl 46): 23 to 28 -> 24 to 28
    - all: tier 4 (Bolting, ilvl 33): 18 to 22 -> 19 to 23
    - all: tier 5 (Hissing, ilvl 16): 13 to 17 -> 15 to 18
    - all: tier 6 (Charged, ilvl 8): 8 to 12 -> 12 to 14
- placeholder rows, normal, all: 5 of 203 -> 5 of 203
- placeholder rows, desecrated, all: 22 of 22 -> 22 of 22

## Jewels

- placeholder rows, normal, ruby: 53 of 53 -> 53 of 53
- placeholder rows, normal, emerald: 76 of 76 -> 76 of 76
- placeholder rows, normal, sapphire: 60 of 60 -> 60 of 60
- placeholder rows, normal, diamond, time-lost-diamond: 158 of 158 -> 158 of 158
- placeholder rows, normal, time-lost-ruby: 56 of 56 -> 56 of 56
- placeholder rows, normal, time-lost-emerald: 78 of 78 -> 78 of 78
- placeholder rows, normal, time-lost-sapphire: 63 of 63 -> 63 of 63
- placeholder rows, desecrated, ruby, emerald, sapphire, diamond: 30 of 30 -> 30 of 30
