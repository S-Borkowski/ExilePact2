# General essence target items

What `tests/essence_general.rs` plans over: a target only an essence or an
alloy adds, on the general routes (docs/models/crafting-slots-spec.md, "A
target only an essence or alloy adds"). **Every item text here is
constructed**, not copied from the game, in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with names, tiers and value
ranges from `apps/crafting-helper/data/`. The tests also read
`../slots/reroll-swap-lowest-loss.txt`,
`../slots/reroll-swap-targets-both-sides.txt`, `../limits/ring-swap-safe.txt`,
`../slots/magic-one-good.txt` and
`../crystallised/talisman-own-side-targets.txt`.

| File | What it is |
|---|---|
| `ring-after-swift-alloy.txt` | `reroll-swap-lowest-loss` after Swift Alloy with Omen of Dextral Crystallisation: the Cold Resistance went, Attack Speed is crafted. Its header carries no affix name: what the game shows there is not established. |
