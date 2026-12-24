# ch-blueprint

The crafting helper's blueprint format. A Rust library (`ch_blueprint`, on
`serde` and `toml` alone, no modifier data) that reads a hand-edited TOML
blueprint under `apps/crafting-helper/blueprints/` into a model, checks its
structure, and refuses what is wrong with one line per error naming the
file, line and column. `ch-engine` resolves a checked blueprint against the
data and runs it.

How to write a blueprint, with every key and the seed blueprints, is in
[docs/crafting-helper/blueprints.md](../../../../docs/crafting-helper/blueprints.md).

## The model in brief

`src/model.rs` is the contract with `ch-engine`. Every value a check may
refuse is a `toml::Spanned` (re-exported), so an error can point at it.
Keys are snake case, enumerated values kebab case; every table refuses a key
it does not know.

- **Top level**: `id` (the file stem), `name`, `classes` (data `class`
  strings), `source` (where the technique came from), optional `notes`,
  optional `order` and `relies_on` (below), one or more `[[start]]`
  alternatives and the `[[step]]`s.
- **`order`**: `listed` (the default; `Blueprint::order`) or `state`. A
  listed blueprint runs its steps in file order, moved between by
  transitions. A state-ordered one takes the first step whose `guard`
  holds and whose goal is not met on the item as it stands, so a mid-way
  item starts where it is; the rules are
  [crafting-slots-spec.md](../../../../docs/models/crafting-slots-spec.md),
  "Route rules", and `ch-engine` runs them.
- **`relies_on`**: the not-established facts the route relies on, by their
  id in the spec's facts table. Required, possibly `[]`, when `order =
  "state"`; allowed, and checked, otherwise.
- **`[[start]]`**: a condition on the item. `rarity` (list of `normal`,
  `magic`, `rare`), `wanted_at_least`, `wanted_prefixes_at_least`,
  `wanted_suffixes_at_least`, `fractured_wanted` (true: a fractured
  modifier is present and every one is wanted; false: none is present),
  `unwanted_at_most`, `essence_binds`, `modifiers_at_least` and
  `modifiers_at_most` (since 0.1.4: the number of explicit modifiers,
  fractured, desecrated and unrevealed ones counted), and the four slot
  keys, each a bool
  (`false` asks for the opposite): `blocked_side` (some side is blocked),
  `closable_side` (some side is closable), `one_side_open` (exactly one
  side is open), `desecrated_unwanted` (a revealed desecrated modifier is
  not a target). Blocked, closable and open are the spec's "Slot
  accounting".
- **`[[step]]`**: `id`, `say` (the instruction shown), `goal`, optional
  `side`, `bind`, `requires`, `until` and `guard` (conditions: the start
  keys plus `free_prefixes_at_least`, `free_suffixes_at_least`,
  `no_desecrated`, `unrevealed`, `wanted_remaining_at_most`,
  `wanted_remaining_exactly`), `when = "bound"`, `on_hit`, `on_miss`, and
  its `[[step.action]]` alternatives in preference order.
- **Which order takes which step key**: `requires`, `until`, `on_hit` and
  `on_miss` are listed order's, and refused in a state-ordered blueprint;
  `guard` and the side rules are state order's, and refused in a listed
  one. `side` is `prefix` or `suffix` in either (`Step::side`), or, in
  state order, a rule word (`Step::side_rule`): `target` (the bound
  target's side, or the open side with the most targets the step can
  place), `close` (the closable side), `blocked` (the blocked side),
  `to-mark` (since 1.0.5, on a `fill` step only: the suffix side, where a
  Bloodforged target needs a suffix to mark and the item has none to give).
- **`goal`**: `add-wanted`, `remove-unwanted`, `fill`, `desecrate`,
  `reveal`, `remove-desecrated`, `convert`, `fracture` (since 0.1.4: a
  target became fractured; only a currency of effect `fracture`, the
  Fracturing Orb, serves it), `mark` and `forge` (since 1.0.4, state order
  only: a missed modifier became a Forgemark or Bloodmark, and the
  Forgemaster's Bench finished every one on the item), `last-resort` (since
  1.0.5, state order only: a modifier in a target's way became a mark, for
  the forge to turn into that target), `manual`. A `mark` or `last-resort`
  step has no `side` and no `bind`: the modifier it marks decides both.
- **`bind`**: `essence`, `hardest`, `any-remaining`, `last-remaining`. A
  `reveal` or `convert` step needs one.
- **`[[step.action]]`**: `currency` and optional `omens`. The route takes
  the first action none of whose ids is blocked. Only a `manual` step may
  have no action.
- **Transitions**: `next`, `repeat`, `restart`, `abandon`, `done` or
  `goto:<step id>`. Left out, a hit goes to the next step (or repeats while
  `until` does not hold) and a miss repeats (`Step::hit_transition`,
  `Step::miss_transition`). An unexpected outcome always stops the guide;
  that is the engine's, not the file's.

## The catalogue

`src/catalogue.rs` lists every currency, Greater and Perfect currency,
crafting omen, bone, flux and catalyst from
[crafting-mechanics.md](../../../../docs/crafting-helper/crafting-mechanics.md),
each with its id, name, kind, effect (`transmute`, `augment`, `upgrade`,
`alchemy`, `add`, `swap`, `remove`, `convert`, `desecrate`, `reveal`,
`reroll-values`, `fracture`, `mark`, `manual`), Minimum Modifier Level, the
item groups it applies to, its highest item level (Gnawed bones: 64), its
lowest (the Greater and Perfect Forgemark currencies: 35 and 50; the
Bloodvials: 65) and, for an omen, the currency it modifies, its side and its
change.

- **Mark currencies** (1.0.4): the 14 that leave a known mark carry a
  `MarkSpec`: a Forgemark or a Bloodmark (`MarkKind`), the one side it goes
  on (a Bloodvial replaces a suffix only) and their exact classes, which are
  narrower than their groups; `Entry::fits_class` reads the exact ones. The
  grade is the Minimum Modifier Level (none, 35, 50), and only the plain
  Crimson Iron, Scarlet Hide and Vermilion Gold stop at item level 64
  (simulator). A Greater or Perfect currency's minimum is its lowest item
  level too: poe2db documents that for a currency with a Minimum Modifier
  Level, and that it holds for these is our reading. The
  three Sanguar currencies have no `MarkSpec`, so no blueprint may name them
  on any goal. What one leaves is raised by one tier at the forge, but its
  text does not say which modifier that is.
  The 14 are for a `mark` or a `last-resort` step alone.

- **Ids**: the English name in lower kebab case, apostrophes dropped
  (`Hinekora's Lock` is `hinekoras-lock`; `id_from_name`). The settings'
  blocked list stores these ids.
- **Data-backed ids**: essences, alloys and liquid emotions are not listed;
  their ids come from the data's `name`, and `ch-engine` checks that one
  exists for the blueprint's classes. This crate recognises them by shape
  (`data_backed`: `lesser-`/`greater-`/`perfect-essence-of-…`,
  `essence-of-…`, `…-alloy`, `…liquid-…`; the eight special essences by
  their whole ids, `bloodbound-essence` among them), which also gives their
  effect: Lesser, plain and Greater essences upgrade Magic to Rare; Perfect
  and special essences, alloys and liquids swap.
- **Placeholders**: `desecrate` as a currency is the bones that fit the
  item, tried Preserved, Ancient, Gnawed (`bones_for`); `reveal` is the
  reveal at the Well of Souls, which nothing blocks; `side-omen` among the
  omens is the Sinistral or Dextral omen of the action's currency for the
  bound target's side (`Currency::side_omen`; for a swap currency the
  Crystallisation omen, of the side `side = "safe"` picks since 1.0.7);
  `greater-omen`, on an
  Exalted Orb of any grade only, is Omen of Greater Exaltation where the
  step's side has two free slots and it can use two, and nothing
  otherwise (the spec's "`greater-omen`"). Both may go on one action.
  `lord-omen` (0.2.0, issue #40), on the `desecrate` placeholder only and
  never beside an explicit lord omen, is the lord omen of the step's
  bound target (`LORD_OMENS`: Sovereign for Ulaman, Liege for Amanamu,
  Blackblooded for Kurgal) where that target is a one-lord desecrated
  modifier on a `LORD_CLASSES` class and the omen is not blocked, and
  nothing otherwise (the spec's "`lord-omen`"; the engine resolves it).
  `mark` (1.0.4), on a `mark` step, is the first of `MARK_CURRENCIES` that
  fits the item and the missed modifier's side: the lowest Forgemark grade
  first (since 1.0.5), then the Bloodvials. On a `last-resort` step (1.0.5)
  it is the highest Forgemark grade that fits and can become the target, or
  the Bloodvial that gives a Bloodforged one. `forgemark_currencies(class)`
  gives a class's Forgemark currencies in that order. `forge`, on a `forge` step,
  is the Forgemaster's Bench, which nothing blocks and no cost counts.
- **Fact ids**: `NOT_ESTABLISHED` lists exactly the ids of the rows
  labelled not established or simulator in the spec's facts table, in its
  order; these
  are what `relies_on` may name. `facts_match_the_spec_table` reads the
  table and fails when the two differ, so a relabelled or added row means
  editing this list. 0.1.4 added `abyss-mark-unfracturable`,
  `full-desecration-same-side` and `essence-full-side-removal`; `alloy-counts-as-crafted` is documented,
  so it is not among them. 0.2.0 added `lord-with-side-omen`,
  `lord-omen-classes` and `catalysing-with-side-omen` (issue #40). 1.0 made
  `fractured-not-removed` and `desecrated-unfracturable` documented, so they
  left the list, and added `unrevealed-unfracturable` (labelled `simulator`,
  which `relies_on` may name too) and `fracture-count-excludes-unfracturable`.
  1.0.3 made `abyss-mark-unfracturable` refuted (a `refuted` row is kept in
  the table but is not in the list, so `relies_on` may not name it) and
  added `abyss-mark-fracturable` (simulator) in its place, with
  `void-flux-cold-tiers` (simulator) first, since its row follows the
  documented flux row near the top of the table, and
  `chaos-only-fractured-adds` (simulator) after `chaos-replacement-side`;
  `full-desecration-same-side` became a simulator row and stays.
  1.0.7 relabelled `whittling-mod-level`, `crystallisation-special-essences`
  and `catalysing-with-side-omen` from not established to simulator, which
  keeps them in the list, and added `whittling-skips-fractured`,
  `whittling-tied-level`, `whittling-with-erasure`, `catalysing-favour` and
  `catalyst-quality-per-use` (all simulator).
  Among 1.0.2's additions, `ancient-bone-reveal-level` comes last and no
  blueprint names it: a reveal's estimate does.
- **Readings, not measurements**: which group Sceptres, Foci and Bucklers
  belong to for the bones and the Refined catalysts' spelling are this
  crate's readings. The new weapon classes of 1.0 are in `LORD_CLASSES`
  since 1.0.7: the notes of the game's patch 1.0.1 say that the lord omens
  work on swords, traps and daggers. That Belts and Quivers take none stays
  this crate's reading. Shards are left out: they are not used on an item.

## The error format

Every error is one line, `<path>:<line>:<col>: <message>`, line and column
1-based (the column in characters) from the value's span, or the parser's
for a syntax error. `check(path, text)` and `check_file(path)` report every
error they find, in file order, in three passes, each finishing before the
next starts:

1. TOML syntax.
2. The shape: unknown and missing keys, wrong types, a word that is not one
   of a key's values, a step condition in a `[[start]]`.
3. The meaning: `id` not the file stem, unknown class, unknown currency or
   omen, an omen in the currency's place, an omen that does not modify the
   action's currency (whittling on an exalt), both side omens on one
   action, `side-omen` on a currency with no side omens or on a step with
   no `bind` or `side`, a goal the action cannot produce (an annul for an
   add), a `reveal` or `convert` step with no `bind`, duplicate step ids, a
   `goto:` to a missing step, a step with no action, no start, no step;
   a key the blueprint's order does not take (each at its own line and
   column), `order = "state"` with no `relies_on`, a `relies_on` id that
   is not a known not-established fact or is named twice, `greater-omen`
   on anything but an Exalted Orb or beside Omen of Greater Exaltation,
   `lord-omen` on anything but `desecrate` or beside an explicit lord omen;
   and, in every blueprint, a `say` that promises an omen no action of
   the step carries. A `say` that names an omen (its English name, or the
   name without "Omen of" where two or more words are left, such as
   "Dextral Exaltation") needs an action carrying that omen, and one that
   mentions an omen at all (the word "omen" too) needs an action carrying
   one; `side-omen` counts as its currency's two side omens and
   `greater-omen` as Omen of Greater Exaltation (and `lord-omen` as each
   lord omen). Since 0.2.0 a
   `desecrate` step with a `side`, a side rule or a `bind` needs
   `side-omen` or a Necromancy omen on its first alternative
   (`check_side_desecration`, at that alternative's currency), so the
   desecrated modifier lands on the step's side; a later alternative may
   be the plain bone. Since 0.1.4 pass 3
   also holds the one-crafted rules and the jewel one: a second step
   that places a crafted modifier (an action naming an essence of any
   grade, an alloy or a liquid emotion, the data-backed ids) with no
   step between the two whose actions include an Orb of Annulment or a
   Chaos Orb of any grade (`check_crafted`, at the second step's
   currency; a plausibility check, since the removal may take another
   modifier); in a listed blueprint, a crafted step that is not
   `manual` with an `until`, or whose miss goes to `repeat`, written (at
   its `on_miss`) or by default (at its currency); and, on a blueprint
   whose every class is `Jewels`, a currency with a Minimum Modifier
   Level (`check_jewel_grades`). A `fracture` step whose action cannot
   fracture is the existing goal check (`Effect::serves`). Since 1.0 pass 3
   refuses the class `Shields` with the three names that took its place,
   a Forgemark or Bloodmark currency on any goal but `mark` and `last-resort`
   (1.0.4; and the three Sanguar currencies on those too), a `mark`, `last-resort` or `forge` step in a listed blueprint,
   a `mark` or `last-resort` step with a `side` or a `bind`
   (`check_mark_keys`), `side = "to-mark"` on any goal but `fill` (1.0.5),
   `side = "safe"` on any but an `add-wanted` step of swap currencies that
   names a `side-omen` (`check_safe_side`, 1.0.7), a `swap` step with
   anything but `swap` alone or `swap` then `swap` with `side-omen` and
   `side = "safe"` (`check_swap_alternatives`, 1.0.7), anything crafted or a Fracturing Orb
   after a Breach or Contempt step (`check_permanent_crafted`). Since 1.0.3 the
   orb after Essence of the Abyss is accepted on any start: the mark counts
   towards its four (`abyss-mark-fracturable`).

```text
tests/fixtures/invalid/unknown-currency.toml:15:12: step `slam`: unknown currency `exalted-orbb`
```

A `Checked` blueprint keeps its path and text, and `Checked::at(span,
message)` makes `ch-engine`'s data-backed errors in the same format.

## The shipped blueprints

`build.rs` embeds every `apps/crafting-helper/blueprints/*.toml`, sorted by
file name, and reruns when the folder changes; an empty or missing folder
gives an empty list. `shipped()` returns them as `(file, text)` and
`check_shipped()` checks each as `apps/crafting-helper/blueprints/<file>`.
The owner's command for checking blueprints, structure and data together, is
`ch-engine`'s `check_blueprints` example.

## Tests

```text
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-blueprint
cargo clippy --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-blueprint --all-targets -- -D warnings
```

`tests/format.rs` checks the test blueprints under `tests/fixtures/`:
`valid/` ones it must take (`every-key.toml` uses every key of a listed
blueprint, `state-every-key.toml` every key state order adds), and
`invalid/` ones whose every error it pins to its `file:line:col`
(`say-omen.toml` holds the listed `fill-desecrate-exalt`'s old fill step,
whose text promised an Exaltation omen its action did not carry;
`crafted-twice.toml`, `crafted-repeat.toml`, `jewel-grades.toml` and
`fracture-currency.toml` the 0.1.4 rules, in
`two_crafted_steps_without_a_removal_between_are_refused` (beside it, with
inline blueprints, 1.0.2's state-order exception for two steps bound to
`essence`: `a_crafted_step_with_another_binding_is_refused_in_state_order_baseline`,
`an_essence_bound_readd_step_is_refused_in_listed_order_baseline` and
`an_essence_bound_readd_step_loads_in_state_order`),
`a_crafted_step_that_repeats_on_a_miss_is_refused`,
`greater_and_perfect_currencies_are_refused_on_a_jewel_blueprint` and
`a_fracture_step_needs_a_fracturing_orb`; `desecrate-side-omen.toml`
holds `rings-resist-whittle`'s old desecration, with no Necromancy omen,
in `a_sided_desecration_needs_its_side_omen`; `modifier_count_conditions_parse`
reads the two count keys). It also reads the spec's facts table against
`NOT_ESTABLISHED`, and holds every mark currency's mark, side, classes,
grade and item levels (`each_mark_currency_names_its_classes_and_levels`)
and where one may stand (`a_mark_currency_is_accepted_on_the_mark_goals`,
`a_mark_currency_is_refused_on_every_other_goal`,
`upgrading_forgemark_currencies_stay_refused`,
`mark_and_forge_goals_are_state_order_only`), that `to-mark` is a fill's
side (`to_mark_is_a_fill_steps_side`), and that a shipped blueprint has the
steps for marks all or not at all, in their order
(`the_shipped_mark_steps_go_together`).
