# fracture-first walk items

What `tests/seeds_guides.rs` walks `fracture-first` over (issue #35).
**Every item text here is constructed**, not copied from the game, in the
measured advanced layout (docs/RUNTIME_DATA_MODELS.md § "Item text"), with
affix names, tiers and value ranges taken from `apps/crafting-helper/data/`
so each modifier joins its data modifier.

The base is a Cavalry Boots (a Dexterity base) at item level 82. The
targets are Movement Speed T2 (prefix, on the item), Evasion Rating T3
(prefix), Fire Resistance T3 and Chaos Resistance T3 (suffixes; Chaos,
spawn weight 250, is the hardest).

| File | What it is |
|---|---|
| `rare-four.txt` | Movement Speed T2, Life T3; Dexterity T3, Lightning Resistance T3. The start. |
| `rare-five.txt` | `rare-four` and a Cold Resistance T3 suffix: five modifiers, no start fits. |
| `rare-four-desecrated.txt` | `rare-four` with a revealed desecrated Chaos Resistance T3 in Lightning Resistance's place: three the orb can fracture. |
| `fractured.txt` | `rare-four` with Movement Speed fractured: the orb's hit. |
| `fractured-other.txt` | `rare-four` with Life fractured: the miss. |
| `annulled-once.txt` | `fractured` less Dexterity. |
| `annulled-twice.txt` | `annulled-once` less Life: the fractured target and one more. |
| `chaos.txt` | A Chaos Orb turned Lightning Resistance into Fire Resistance T3. |
| `desecrated.txt` | `chaos` with an unrevealed desecrated suffix. |
| `revealed.txt` | The reveal offered Chaos Resistance T3. |
| `complete.txt` | `revealed` with Evasion Rating T3 from a Sinistral Perfect exalt. |
