# Chaos reroll items

What `tests/reroll.rs` reads beside the reroll cases of `slots/` (see
`slots/README.md`, "Reroll case items"). Every item text here is
constructed, like those, with affix names, tiers and value ranges from
`apps/crafting-helper/data/`.

| File | What it is |
|---|---|
| `test-chaos-add.toml` | A test blueprint: a listed Chaos Orb for any missing target on a rare ring. Its add chance leaves out every family on the item, the replaced modifier's included (the baseline the reroll's own odds are measured against). |
| `staff-alloy.txt` | Rare Ashen Staff, item level 82: a fractured more Spell Damage prefix; Intelligence T4. Celestial Alloy's hybrid modifier has value ranges no maximum Mana tier on Staves has, so the data matches it to nothing and the alloy aims at nothing. |
| `wand-alloy.txt` | The same on a Volatile Wand. |
