# Whittle items

What `tests/whittle_erasure.rs` plans over: a Chaos Orb with Omen of
Whittling, alone and with an Erasure omen (docs/models/crafting-slots-spec.md,
"Removals"). **Every item text here is constructed**, not copied from the
game, in the measured advanced layout (docs/RUNTIME_DATA_MODELS.md § "Item
text"), with affix names, tiers and value ranges from
`apps/crafting-helper/data/`. All are the Amethyst Ring of `../slots/`, item
level 76. A modifier's level below is its tier's item level. The tests also
read `../slots/rare-whittle-certain.txt`,
`../slots/rare-whittle-fractured-lowest.txt` and
`../slots/rare-no-target.txt`.

| File | What it is |
|---|---|
| `ring-suffix-lowest.txt` | Mana T5 (54), Accuracy Rating T3 (48), Rarity of Items T3 (10); Fire Resistance T8 (1), the lowest on the item. |
| `ring-after-erasure.txt` | The same after the whittle with Omen of Sinistral Erasure: the Rarity went, a Cold Resistance suffix came. |
| `ring-after-erasure-prefix.txt` | The same, but an Evasion Rating prefix came: the omen does not hold what is added. |
| `ring-tied-prefixes.txt` | Accuracy Rating T2 (58), Mana T5 and Evasion Rating T3, both 54; Fire Resistance T8. |
| `ring-fractured-prefix-lowest.txt` | A fractured Life T8 (1), Accuracy Rating T3 (48), Rarity of Items T3 (10); Fire Resistance T8 (1). |
| `ring-forgemark-suffix.txt` | `ring-suffix-lowest` with a Forgemark beside the Fire Resistance. |
