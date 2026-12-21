# Equipment seed walks

The item states `tests/seeds_gear.rs` walks the four equipment seed
blueprints over (three shipped in `apps/crafting-helper/blueprints/`, and
`fill-desecrate-exalt`, now a test blueprint), one folder per blueprint
id. **Every file here is constructed**, not copied from the game:
it is written in the measured advanced layout (docs/RUNTIME_DATA_MODELS.md
§ "Item text"), with affix names, tiers and value ranges taken from
`apps/crafting-helper/data/` so each modifier joins its data modifier.
What a reveal offers is not established, and of the flux tier mappings
only the Void Flux's on a cold resistance is recorded
(`void-flux-cold-tiers`, simulator: `03-chaos-cold.txt`'s cold T2 becomes
chaos T2); the flux and reveal results below are picked to exercise the
guide, not measured.

The ring files copy the base, item level 76 and chaos resistance implicit of
`crates/ch-item/fixtures/real/rings-normal-implicit-advanced.txt`, the
owner's Amethyst Ring. It is Normal, so no ring walk starts on it.

A file used twice in a walk is the same item reached again (a miss loop
that lands where it started).

## fill-desecrate-exalt (Amethyst Ring, item level 76)

`fill-desecrate-exalt` is retired from the shipped set: its fixed order
was the reported defect, and the state-ordered blueprints cover its
classes. Its file is kept here, `fill-desecrate-exalt.toml` (the same text
it shipped with, file stem equal to its id), as the listed-order baseline:
`seeds_gear.rs` walks it, `engine.rs` holds it to naming a plain Exalted
Orb on the owner's craft and rejecting a rare with one target
(`legacy-two-prefixes-one-suffix.txt`, `legacy-one-target.txt`),
`slots.rs` keeps it as the listed baseline on the slot cases, and
`ch-app`'s unit tests drive its whittle-or-annul steps. To ship it
again, move the file back to `apps/crafting-helper/blueprints/` and add it
to `tests/shipped.rs`'s list.

Targets, in this order: maximum Life T3, chaos resistance T3, fire and cold
resistance T4. The order matters: one ring suffix has no real weight, so the
odds of every suffix target are unknown and the hardest is the first listed.

| File | State |
|---|---|
| `01-magic.txt` | Magic, maximum Mana T5: an essence can make it Rare. |
| `02-essence-life.txt` | Rare after Essence of the Body: Mana T5, Life T3. |
| `03-fill-fire.txt` | Plus fire resistance T4 (exalt). Also the miss path's start: two targets on a Rare. |
| `04-desecrated.txt` | Plus an unrevealed suffix. |
| `05-revealed-chaos.txt` | Revealed: desecrated chaos resistance T3. |
| `06-slam-cold.txt` | Plus cold resistance T3 (the last slam). |
| `07-fill-miss.txt` | `03` plus Accuracy T3: an exalt that misses. |
| `08-whittled.txt` | Accuracy whittled away, Strength T5 in its place. |
| `09-fill-cold.txt` | Plus cold resistance T3: the suffixes are full. |
| `10-desecrated.txt` | Strength gone, an unrevealed suffix in its place. |
| `11-revealed-wrong.txt` | Revealed as desecrated cold and chaos resistance (not a target). |
| `12-light.txt` | The desecrated one gone (Omen of Light). |
| `13-revealed-chaos.txt` | Revealed again: desecrated chaos resistance T3. |

## rings-resist-whittle (Amethyst Ring, item level 76)

Targets: fire, cold and lightning resistance, each T3.

| File | State |
|---|---|
| `01-start.txt` | Rare: maximum Mana T5, Strength T5. |
| `02-chaos-fire.txt` | Strength chaosed into fire resistance T3. |
| `03-whittle-cold.txt` | Mana whittled into cold resistance T3. |
| `04-desecrated.txt` | Plus an unrevealed suffix. |
| `05-revealed-lightning.txt` | Revealed: desecrated lightning resistance T3. |
| `06-chaos-below-floor.txt` | Strength chaosed into fire resistance T5, below the floor. |
| `07-revealed-wrong.txt` | `04` revealed as desecrated cold and chaos resistance. |
| `08-whittle-lightning.txt` | That one whittled into lightning resistance T3. |

## rings-flat-attack (Amethyst Ring, item level 76)

Targets: physical and lightning damage to attacks, each T5; fire resistance
T4. The quality-cap modifier is fractured and crafted since 1.0
(documented); how the game heads it is not measured, so its header here,
`{ Fractured Crafted Prefix Modifier }`, is ours.

| File | State |
|---|---|
| `01-start.txt` | Rare: physical damage to attacks T4, Strength T5, Mana Regeneration T4, Dexterity T5. |
| `02-breach.txt` | Strength swapped for Essence of the Breach's quality-cap prefix (it joins no data modifier, and stays to the end). |
| `03-catalysts.txt` | The same at 40% quality. |
| `04-chaos-lightning.txt` | Mana Regeneration chaosed into lightning damage to attacks T4. |
| `05-whittle-fire.txt` | Dexterity, the lowest level, whittled into fire resistance T4. |
| `06-chaos-miss.txt` | `03` with Mana Regeneration chaosed into Accuracy T3. |
| `07-whittle-miss.txt` | `04` with Dexterity whittled into lightning resistance T4. |

## amulets-resist-spirit (Jade Amulet, item level 82)

Targets: chaos and fire resistance T2, maximum Life T2, maximum Energy
Shield T3, Spirit T2.

| File | State |
|---|---|
| `01-start.txt` | Rare: maximum Mana T6, Mana Regeneration T4. |
| `02-annulled.txt` | Mana annulled. |
| `03-chaos-cold.txt` | Mana Regeneration chaosed into cold resistance T2. |
| `04-void-chaos.txt` | Void Flux: chaos resistance T2. |
| `05-slam-lightning.txt` | Plus lightning resistance T2 (a suffix slam). |
| `06-blazing-fire.txt` | Blazing Flux: fire resistance T2. |
| `07-desecrate-block.txt` | Plus an unrevealed suffix. |
| `08-blocker-revealed.txt` | Revealed as desecrated Intelligence T1, the blocker. |
| `09-slam-life.txt` | Plus maximum Life T2. |
| `10-slam-es.txt` | Plus maximum Energy Shield T3. |
| `11-light.txt` | The blocker gone. |
| `12-desecrate-spirit.txt` | Plus an unrevealed prefix. |
| `13-spirit.txt` | Revealed: desecrated Spirit T1. |
| `14-void-below-floor.txt` | `03` after a Void Flux that landed chaos resistance T5. |
| `15-slam-miss.txt` | `08` plus maximum Mana T3: the slam misses. |
| `16-spirit-wrong.txt` | `12` revealed as the desecrated global defences prefix. |
