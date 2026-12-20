# Better-route test items and blueprints

What `tests/better_route.rs` plans and guides over: the remainder of a
route from the item as it now is, and the windfall, a target an outcome
gained that its step was not aiming at or that is harder than an aim still
missing (docs/models/crafting-slots-spec.md, "A better route while
guiding"). **Every item text here is constructed**, not copied from the
game, in the measured advanced layout (docs/RUNTIME_DATA_MODELS.md § "Item
text"), with affix names, tiers and value ranges taken from
`apps/crafting-helper/data/` so each modifier joins its data modifier.

The tests also use `tests/items/engine/ring-rare-mana-fire.txt` (the start:
Mana T5 prefix, Fire Resistance T5 suffix), `ring-rare-life-hit.txt` (the
start plus Life T4), `ring-rare-fire-swapped.txt` (Fire Resistance replaced
by Cold Resistance: an unexpected change) and `test-slam.toml` (a listed
route). The targets are Life, Fire Resistance and Cold Resistance, each at
T5; on this Amethyst Ring at item level 76 Cold Resistance has the higher
start weight, so it is the harder of the two missing. The shipped case,
`chaos-reroll-fracture-first` past its fracture, is planned on
`tests/items/slots/reroll-fractured-start.txt` with the targets and blocked
fluxes `tests/route_chance.rs` uses.

## Items (constructed)

| File | What it is |
|---|---|
| `ring-mana-fire-cold.txt` | `engine/ring-rare-mana-fire.txt` plus Cold Resistance T5 (suffix): an exalt that landed Cold Resistance. |

## Test blueprints

Valid blueprints for the tests only (never shipped), checked and resolved
the same way as the shipped ones:

- `test-better-slam.toml` (Rings, state order): a plain Exalted Orb for any
  missing target, started only on a rare with two modifiers or fewer, so
  after its first hit its own start no longer holds and only the
  remainder still plans it. Its step aims at every missing target.
- `test-better-hardest.toml` (Rings, state order): a plain Exalted Orb bound
  to the hardest missing target, so its step aims at that one alone and an
  exalt that lands another target gains one it was not aiming at.
