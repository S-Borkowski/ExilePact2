# Reveal odds items and blueprints

What `tests/reveal_odds.rs` plans over (issue #49;
docs/models/crafting-slots-spec.md, "Reveal odds"), beside the owner's belt
in `../last-desecration/`, the rings in `../engine/` and `../lord-omen/` and
the boots in `../fracture/`. **Every item text
here is constructed**, not copied from the game, in the measured advanced
layout (docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers
and value ranges taken from `apps/crafting-helper/data/` so each modifier
joins its data modifier.

## Items (constructed)

| File | What it is |
|---|---|
| `ring-unrevealed-prefix.txt` | `../lord-omen/ring-2p1s.txt` with an unrevealed desecrated prefix: every ring prefix has a real weight, so an ordinary target's reveal has an estimate (a belt's has none: one belt prefix has only poe2db's placeholder). |
| `ring-unrevealed-prefix-level-64.txt` | The same at item level 64: below every ring exclusive modifier's level 65, so its reveal is three exalt-like draws. |
| `ring-unrevealed-prefix-level-30.txt` | The same ring at item level 30, its Mana, Life and Fire Resistance at tiers a level-30 ring rolls (Mana T9, Life T5, Fire Resistance T6): below an Ancient bone's level 40, so with the Preserved Collarbone blocked its reveal's odds are unknown (`ancient-bone-reveal-level`, added 1.0.2). |
| `body-armour-unrevealed-prefix.txt` | `../slots/body-armour-prefix-no-pool.txt` with an unrevealed desecrated prefix: body armours have no exclusive prefix at any level (`necromancy-without-pool`). |
| `jewel-unrevealed-prefix.txt` | `../engine/jewels-rare-sapphire.txt` with an unrevealed desecrated prefix: a jewel's ordinary target has no spawn weight, its exclusive one needs none. |

## Test blueprints

Valid blueprints for the tests only (never shipped), listed order:

- `test-reveal.toml`: one plain reveal, aimed at every remaining target.
- `test-reveal-echoes.toml`: the same reveal with Omen of Abyssal Echoes.
- `test-prefix-exalt.toml`: one Exalted Orb with Omen of Sinistral
  Exaltation, the prefix exalt chance an ordinary reveal draw is compared
  with.
