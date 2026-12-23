# Crystallised swap items

What `tests/crystallised_swap.rs` plans over: a swap currency with a
Crystallisation omen (docs/models/crafting-slots-spec.md, "Safe swaps").
**Every item text here is constructed**, not copied from the game: it is
written in the measured advanced layout (docs/RUNTIME_DATA_MODELS.md § "Item
text"), with affix names, tiers and value ranges taken from
`apps/crafting-helper/data/` so each modifier joins its data modifier. The
rings are the Amethyst Ring of `../slots/`, item level 76; Essence of
Hysteria adds Mana Regeneration Rate T2 there. The tests also read
`../slots/reroll-swap-lowest-loss.txt`, `reroll-swap-omen-other-side.txt`
and `reroll-swap-targets-both-sides.txt` beside it, and
`../limits/ring-swap-safe.txt`.

| File | What it is |
|---|---|
| `ring-suffixes-full-one-target.txt` | Mana T4 and Accuracy T3; Fire Resistance T4 (a target), Cold and Lightning Resistance T5: the suffixes full, so a removal from the prefixes makes no room. |
| `ring-lone-fractured.txt` | A fractured Mana T4 alone: a swap has nothing to take. |
| `ring-forgemark-suffix.txt` | Mana T4 (a target) and Accuracy T3; Cold Resistance T5 and a Forgemark: the mark is on the omen's side. |
| `ring-forgemark-prefix.txt` | Mana T4 (a target) and a Forgemark; Cold Resistance T5: the mark is on the side the omen excludes. |
| `ring-after-dextral.txt` | `reroll-swap-lowest-loss` after Essence of Hysteria with Omen of Dextral Crystallisation: the Cold Resistance went, the Mana Regeneration Rate is crafted. |
| `ring-after-sinistral.txt` | `reroll-swap-omen-other-side` after the same essence with the Sinistral omen: the Mana went, the new modifier is a suffix. |
| `jewel-liquid.txt` | A rare Sapphire, item level 82: Spell Damage, a throwaway; Curse Duration, a target. Concentrated Liquid Suffering adds Area of Effect, a prefix, and the omens do not name a liquid emotion. |
| `talisman-own-side-targets.txt` | A rare Alpha Talisman, item level 80: Cold Damage T6 and Physical Damage T5, both targets, one prefix slot free; two throwaway suffixes. Perfect Essence of Ice adds a prefix. |
