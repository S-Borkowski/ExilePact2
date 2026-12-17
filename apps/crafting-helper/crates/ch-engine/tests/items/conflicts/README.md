# Swap conflict items

What `tests/conflicts.rs` plans over: a swap currency on an item that
already holds a modifier of its modifier's family
(docs/models/crafting-slots-spec.md, "Swap currency and modifier
conflicts"). **Every item text here is constructed**, not copied from the
game: it is written in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers and
value ranges taken from `apps/crafting-helper/data/` so each modifier joins
its data modifier. The tests also read `../slots/rare-one-target.txt` (the
same ring with Dexterity T7 where this one has Mana Regeneration Rate, the
baseline with no conflict) and the test blueprints in `../rules/`, and
derive the fractured, crafted and full-side variants from these texts.

| File | What it is |
|---|---|
| `ring-regen-t4.txt` | Rare Amethyst Ring, item level 76: maximum Mana T5 and Accuracy Rating T4; Cold Resistance T5 and Mana Regeneration Rate T4, one suffix slot free. Essence of Hysteria adds Mana Regeneration Rate T2: the T4 one is its own family, a target's lower tier. |
| `test-swap-sinistral.toml` | Listed: Essence of Hysteria with Omen of Sinistral Crystallisation, so its removal comes from the prefixes while the conflict is a suffix. |
