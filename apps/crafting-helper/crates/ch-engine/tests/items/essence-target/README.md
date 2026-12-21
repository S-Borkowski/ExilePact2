# Essence-only target items

What `tests/essence_target.rs` plans over (docs/models/crafting-slots-spec.md,
"The side-only recovery loop"; an essence-only target is a modifier only an
essence adds, 1.0.2). **Every item text here is constructed**, not copied
from the game: it is written in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers and
value ranges taken from `apps/crafting-helper/data/` so each modifier joins
its data modifier. Perfect Essence of Ice's modifier is written as a crafted
prefix with no affix name, as `ch-data`'s `tests/essence_only.rs` writes it:
the name an item's header shows for it is not established, so the join
decides by its values. The owner's Talisman itself is
`../side-recovery/talisman-owner.txt`.

| File | What it is |
|---|---|
| `talisman-free-prefix.txt` | The owner's Talisman shape without Gleaming: a fractured Cold Damage T6 ("Freezing") and a revealed desecrated Physical Damage and Accuracy T5 ("Mercenary's"), one prefix slot free; the three suffixes full. |
| `talisman-ordinary-take.txt` | The owner's Talisman after Perfect Essence of Ice took Gleaming: Freezing (fractured), Mercenary's (revealed desecrated) and Ice's modifier (crafted, 30%) on the prefixes, the same three suffixes. The desecrated prefix target is missing. |
| `talisman-desecrated-take.txt` | The owner's Talisman after Perfect Essence of Ice took Mercenary's: Freezing (fractured), Ice's modifier (crafted, 30%) and Gleaming on the prefixes, the same three suffixes. The desecrated prefix target is missing, and the prefix side is full again. |
| `talisman-ice-lost.txt` | `talisman-desecrated-take.txt` after the side annulment took Ice's modifier: Freezing (fractured) and Gleaming on the prefixes, one prefix slot free, the same three suffixes. Ice's modifier and the desecrated prefix target are missing; since 1.0.2 the route adds Ice's modifier back with Omen of Sinistral Crystallisation (`essence-crystallised`). |
| `gloves-hysteria-lost.txt` | The suffix-side control of the re-add: a Rare Sirenscale Gloves, item level 81, with maximum Energy Shield T1 (a target) and maximum Mana T1 on the prefixes, a fractured Lightning Resistance T3 (a target) and Cold Resistance T5 (a throwaway) on the suffixes, one suffix slot free, and no Essence of Hysteria modifier. With no omen the essence's removal could take the Energy Shield target; with Omen of Dextral Crystallisation it takes only the Cold Resistance. |
| `gloves-crit-start.txt` | A Rare Sirenscale Gloves, item level 81: maximum Energy Shield T1 and maximum Mana T1 on the prefixes, Lightning Resistance T3 on the suffixes, two suffix slots free, so `gloves-crit-melee` starts at its first step. The real `ch-item` fixture `gloves-rare-rune-desecrated-ctrl-alt-c.txt` parses too, but its sides are full and the listed route starts past the essence. |
