# Class lift items

What `tests/limits_classes.rs` plans over: the bone routes on One Hand
Swords, Two Hand Swords, Daggers, Traps and Jewels, which they name since
1.0.2 (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md;
docs/models/crafting-slots-spec.md, Facts `jawbone-new-weapons`,
documented since the game's patch 1.0.1, and `rare-jewel-two-two`). **Every item text here is constructed**, not copied
from the game: it is written in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers and
value ranges taken from `apps/crafting-helper/data/` so each modifier joins
its data modifier. That a grab of these classes reads at all rests on
poe2db's class names, which no copy from the game has confirmed. The tests
also read `../last-desecration/`, `../gear/`, `../slots/` and
`../side-recovery/` items, for the baselines and the owner's Talisman.

| File | What it is |
|---|---|
| `sword-rare-clean-last-desecration.txt` | Rare Sabre (One Hand Swords), item level 82: increased Physical Damage T3 ("Cruel") and adds Physical Damage T4 ("Annealed"); increased Attack Speed T3 ("of Fame"). One prefix target missing, so the rare-clean route desecrates for it with a jawbone; with each lord's desecrated prefix as that target, it names that lord's omen (since 1.0.7). Also the slot model's case `sword-rare-clean-last-desecration`. |
| `jewel-rare-clean-last-desecration.txt` | Rare Sapphire (Jewels), item level 82: maximum Energy Shield T1 ("Shimmering"); Curse Duration T1 ("of Continuation") and Mana Regeneration T1 ("of Energy"), the suffixes full at two. One prefix target missing, so the rare-clean route desecrates for it with the Cranium; the catalyst route plans on it too. Also the slot model's case `jewel-rare-clean-last-desecration`. |
| `dagger-desecrated-target-missing.txt` | Rare Cinquedea (Daggers), item level 82: Cruel and Annealed; increased Critical Hit Chance T3 ("of Calamity"). The test aims a desecrated-only prefix (increased Damage with Ambushing skills) at the free prefix: the desecration takes a jawbone and names Sinistral Necromancy and, since 1.0.7, Omen of the Sovereign beside it, Daggers being a lord class since the game's patch 1.0.1. |
| `trap-rare-prefix-missing.txt` | Rare Lethal Trap (Traps), item level 82: Cruel and Razor-sharp T3; of Calamity. A prefix target is missing, and the bone routes plan on it; a missing desecrated prefix names its lord's omen, as on the sword. |
| `two-hand-sword-four-modifiers.txt` | Rare Lithe Blade (Two Hand Swords), item level 82: Cruel and Accuracy Rating T3 ("Hunter's"); of Fame and Strength T3 ("of the Goliath"). Four modifiers, so `fracture-first` starts on it. |
| `jewel-four-modifiers.txt` | Rare Sapphire (Jewels), item level 82: Shimmering and increased Spell Damage T1 ("Mystic"); of Continuation and of Energy. Full at two and two; `fracture-first` starts on it and slams with a plain Exalted Orb. |

## The safe swap (item swap)

What `tests/limits_swap.rs` plans over: Essence of Hysteria, the one swap
currency the ring data matches to a modifier (increased Mana Regeneration
Rate T2), on every state-ordered route that carries the `swap` step since
1.0.2. The items are constructed the same way.

| File | What it is |
|---|---|
| `ring-swap-safe.txt` | Rare Amethyst Ring, item level 76: maximum Mana T4 ("Chalybeous"); Fire Resistance T4 ("of the Furnace"), Cold Resistance T5 ("of the Yeti") and Lightning Resistance T5 ("of the Thunderhead"), the suffixes full of non-targets. With Mana Regeneration missing, the swap's removal is certain at the item as it stands. Also the slot model's case `swap-rare-clean-safe`. |
| `ring-add-route-swap.txt` | Rare Amethyst Ring, item level 76: maximum Mana T5 ("Gentian"); Fire Resistance T5 ("of the Kiln") and Lightning Resistance T5 ("of the Thunderhead"). With Mana Regeneration missing, no state of the rare route has the swap's removal certain. |
| `ring-magic-hysteria.txt` | Magic Amethyst Ring, item level 76: maximum Mana T2 ("Blue") and Fire Resistance T2 ("of Magma"), each a top-two tier there. Essence of the Body adds Life as it turns rare; Mana Regeneration stays missing. |

## The fluxes in state order (item flux)

What `tests/limits_flux.rs` plans over: Blazing, Chilling, Crackling and
Void Flux in the one `convert` step every state-ordered route whose
classes hold resistances carries since 1.0.2. The items are constructed
the same way; the tests swap the lightning suffix of
`ring-flux-certain.txt` for other resistance suffixes (a fire one below the
floor, a fractured cold one) in the text.

| File | What it is |
|---|---|
| `ring-flux-certain.txt` | Rare Amethyst Ring, item level 76: maximum Mana T4 ("Chalybeous"); Lightning Resistance T5 ("of the Thunderhead"), no target. With Fire Resistance missing, Blazing Flux has one match and is certain. Also the slot model's case `flux-state-certain`. |
| `ring-flux-before-removal.txt` | The same ring with its suffixes full: Cold Resistance T5 ("of the Yeti"), Lightning Resistance T5 ("of the Thunderhead") and Dexterity T7 ("of the Lynx"), the lowest level. With Fire Resistance missing, the suffix side is blocked and `remove` is a certain removal; the certain flux goes first. Also the slot model's case `flux-state-before-removal`. |

## Regal, Alchemy and Chaos in state order (item currencies)

What `tests/limits_currencies.rs` plans over: the `regal` and `alchemy`
steps of the three magic-start routes and the plain `chaos` step that ends
`rare-clean-then-slam` and `close-a-side` since 1.0.2. The items are
constructed the same way; the magic ring is `ring-magic-hysteria.txt`
above (also the slot model's case `regal-magic-no-essence`), and the tests swap the rare ring's prefix for others (a target, a
fractured one, Evasion, Cold Damage) in the text.

| File | What it is |
|---|---|
| `ring-normal.txt` | Normal Amethyst Ring, item level 76, no modifier. With every Orb of Transmutation blocked, the magic route's `alchemy` step makes it rare. Also the slot model's case `alchemy-normal-start`. |
| `ring-chaos-state.txt` | Rare Amethyst Ring, item level 76: increased Rarity of Items found T3 ("Magpie's"); Dexterity T4 ("of the Panther"), neither a target. With Mana and Chaos Resistance missing and every Exalted Orb blocked, the `chaos` step fits. Also the slot model's case `chaos-state-add`. |

## Test blueprints

| File | What it tests |
|---|---|
| `test-rare-clean-swap.toml` | The shipped `rare-clean-then-slam` with the `swap` step after `remove`, as item swap adds it: the add-route target plans over it, red on the engine before the certain-only rule. |
| `test-magic-augment-swap.toml` | The shipped `magic-augment-essence` with the same step: the magic-start target plans over it. |
| `test-rare-clean-flux.toml` | The shipped `rare-clean-then-slam` with the `flux` convert step before `remove`, as item flux adds it: the flux targets plan over it, red on the engine before the state-ordered convert rule. |
| `test-magic-augment-currencies.toml` | The shipped `magic-augment-essence` with the `alchemy` step after `transmute` and the `regal` step after `essence`, as item currencies adds them: the Regal and Alchemy targets plan over it, red on the engine before their rules. |
| `test-rare-clean-chaos.toml` | The shipped `rare-clean-then-slam` with the plain `chaos` step last: the Chaos Orb targets plan over it, red on the engine before its rule. |
| `test-state-unguarded.toml` | The three new steps with no guard, then a side slam, on rings: each rule's own refusal on the wrong rarity is what the route reports. |
| `test-state-divine.toml` | A Divine Orb on a `manual` step, then a side slam, on rings: the baseline that a Divine Orb has no state-ordered rule. |
