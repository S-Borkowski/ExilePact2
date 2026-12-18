# Side-only recovery items

What `tests/side_recovery.rs` plans over (docs/models/crafting-slots-spec.md,
"The side-only recovery loop"). **Every item text here is constructed**, not
copied from the game: it is written in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers and
value ranges taken from `apps/crafting-helper/data/` so each modifier joins
its data modifier. The baselines read `../essence-swap/ring-swap.txt` and
`../essence-swap/quiver-swap.txt`, and the full-side case reads
`../essence-swap/ring-swap-goes.txt`.

| File | What it is |
|---|---|
| `ring-side-recovery.txt` | Rare Amethyst Ring, item level 76: maximum Mana T5, Accuracy Rating T4 and Cold Damage T3 (the prefixes full); a fractured Fire Resistance T5, a revealed desecrated Cold and Chaos Resistance T1 and Dexterity T7 (the suffixes full). With Mana Regeneration Rate and the desecrated suffix as targets, Essence of Hysteria's removal takes the desecrated target or Dexterity, each 1 in 2: a miss the route recovers with the side's annulment and the bone. |
| `ring-free-suffix.txt` | The same ring without the desecrated suffix: one suffix slot free, so the bone could fill it; the swap still goes first (the repeatable step takes the last slot). |
| `talisman-owner.txt` | The owner's Talisman shape, Rare Alpha Talisman, item level 80: a fractured Cold Damage T6 ("Freezing"), a revealed desecrated Physical Damage and Accuracy T5 ("Mercenary's") and Physical Damage T5 ("Gleaming") (the prefixes full); Warcries Empower Additional Attacks T1, Intelligence T1 and Level of all Melee Skills T2 (the suffixes full). The owner's warcry rune is left out: the engine does not read runes, and no test here needs it. |
