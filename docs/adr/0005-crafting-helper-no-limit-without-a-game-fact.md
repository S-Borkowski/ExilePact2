# 0005: Crafting Helper limits no crafting item to a class, blueprint or route mode without a game fact behind it

## Status

Accepted, 2026-12-19. Ships with Crafting Helper 1.0.2. Leaves
[ADR 0001](0001-crafting-helper-route-design.md)'s state order as it was;
it widens which classes and currencies that order reaches.

## Context

On 2026-12-19 the owner asked to "fold in flux" and for a review of every
place the helper limits a crafting item to one class, one blueprint or
one route mode, saying "this shouldnt be a case". A read-only review found
six limits with no game fact behind them:

- the six routes that desecrate with a bone named the 23 equipment
  classes from before 1.0, so One Hand Swords, Two Hand Swords, Daggers,
  Traps and Jewels were left to the two Chaos reroll routes;
- the Fracturing Orb route, one of those six, took neither jewels nor the
  four 1.0 weapon classes, though `fracture-any-class` names no class as
  unfracturable;
- the catalyst route took rings and amulets only, though the Refined
  catalysts add quality to a jewel;
- the target's swap currency was placed safely only on the Chaos reroll
  routes;
- the resistance fluxes had no state-ordered step;
- Regal Orb, Orb of Alchemy and a plain Chaos Orb had no state-ordered
  step.

The review also found limits that are right, because a game fact or a
documented reading stands behind them (the lord omens' classes, the
essence tiers per class, the liquid emotions on jewels only, among
others); those stay. The owner lifted all six. On the bones for the four
1.0 weapon classes no desecration has been seen; the owner's word was
"Trust the jawbone mapping".

Widening the bone routes to all 28 classes also changed the route order.
Routes sorted by the number of classes a blueprint names, then by load
order. At 28 the bone routes tied with the two reroll routes and, by file
name, sorted after them, which broke the promise that the reroll routes
come last.

## Options

For a limit with no fact behind it:

1. **Keep it until the fact is measured.** The player's craft on a new
   class or a jewel gets no route, or only the reroll's, for a reason the
   helper cannot state.
2. **Lift it, and label the fact the route then rests on.** A route that
   reaches the new class names the fact in `relies_on`; one that is not
   established says so, and the patch notes name the in-game check that
   settles it.

For the route order once the bone routes name every class:

1. **Keep the key (class count, load order).** The reroll routes stop
   being last.
2. **A rank field per blueprint**, which changes the blueprint schema and
   every shipped blueprint.
3. **Split each bone route** into a 23-class and a 5-class blueprint,
   which doubles six blueprints.
4. **Put the reroll routes last by their `reroll` step, then an
   essence-only route whose essence step does not run on this item, then
   class count, then load order.**

## Decision

- **No crafting item is limited to a class, blueprint or route mode
  without a game fact behind it**; where the fact is not established, the
  route labels it. The six bone routes name all 28 classes; a jawbone on
  the four 1.0 weapon classes is `jawbone-new-weapons`, not established,
  on the owner's word, and a rare jewel's two prefixes and two suffixes
  are `rare-jewel-two-two`. `fracture-first` names
  `fracture-any-class` and `fracture-equally-likely` and slams a jewel
  with a plain Exalted Orb. The catalyst route takes Jewels with the
  Refined catalysts. Belts stay off it: the documented reading is that a
  plain catalyst adds quality to a ring or amulet, and the catalogue
  grouping Belts with them is our own grouping for the collarbones, not
  a game fact.
- **The route order** is option 4: a blueprint with a `reroll` step sorts
  last; before those, a blueprint whose every target-adding step binds the
  essence, on an item where no essence step of its runs; then fewer
  classes first; then load order (file name). So `fractured-essence-swap`
  (27 classes) comes before the 28-class bone routes only where its
  essence adds a target, and after every route that adds targets its own
  way elsewhere. This is our ordering, not the game's
  ([`crafting-slots-spec.md`](../models/crafting-slots-spec.md)
  § "Chaos reroll").

## Consequences

- The five classes get the ordinary routes, each labelled with the facts
  it rests on; an in-game check that refuses a jawbone on a class takes
  that class out of the bone routes again
  ([`patch-1-0.md`](../crafting-helper/patch-1-0.md) § "Not established").
- Desecrations on the four weapon classes name no lord omen: the lord
  omens' classes are a kept limit (`lord-omen-classes`).
- On an item where the essence swap's essence adds a target, the swap is
  offered before the many-class routes, so their numbers move by one; on
  any other item the order of the old classes' routes is unchanged.
- A dagger's fractured base now leads with `close-a-side`, whose chance is
  unknown, where it led with the essence swap's certain route.

## Reach

Each lift's reach on every shipped route, measured before its blueprint
or engine change and after, with the same instruments.

### Reach of the class lifts

Measured on 2026-12-19, item `classes`: the four-crate `cargo test`
(`ch-data`, `ch-engine`, `ch-blueprint`, `ch-app`, `--no-fail-fast`), one
`CH_FIXTURES=1` run of `ch-app`'s `--test fixtures` with a copy of the
views, `slot_model check` and `cost_model check`, before the blueprints
and `route.rs` changed and after; then every JSON value of every view
diffed against the copy by a script outside the checkout.

- **The facts**: `jawbone-new-weapons`, new and not established;
  `rare-jewel-two-two`, `fracture-any-class` and `fracture-equally-likely`
  now named by more routes.
- **Tests red before**, exactly the item's targets (614 passed, 9 failed):
  `a_sword_rare_clean_route_desecrates_with_a_jawbone`,
  `a_dagger_desecration_names_no_lord_omen`,
  `the_bone_routes_plan_a_trap`,
  `a_jewel_rare_clean_route_desecrates_with_a_cranium`,
  `the_catalyst_route_runs_on_a_jewel`,
  `fracture_first_runs_on_a_two_hand_sword`,
  `fracture_first_slams_a_jewel_with_a_plain_exalted_orb`,
  `the_owners_talisman_ranks_the_essence_swap_first` (before, the
  Talisman's order was `full-rare-desecration-rescue`,
  `fractured-essence-swap`), and `slots.rs`
  `every_case_projects_as_the_model_records` on the two new slot cases
  only (`sword-rare-clean-last-desecration`,
  `jewel-rare-clean-last-desecration`, `class-not-covered` before). The
  baselines were green: `an_amulet_rare_clean_route_is_unchanged_baseline`,
  `the_ring_route_order_is_unchanged_baseline`,
  `a_belt_without_an_essence_ranks_the_swap_after_the_bone_routes_baseline`,
  `the_catalyst_route_refuses_a_belt_baseline`, and
  `reroll_routes_rank_after_the_existing_ones`.
- **After**: 623 passed, none failed. `reroll_routes_rank_after_the_existing_ones`
  green before and after; the ring keeps `rings-flat-attack`,
  `rings-resist-whittle`, `essence-desecrate-double-slam`,
  `fracture-first`, `rare-clean-then-slam`, `chaos-reroll-fracture-first`,
  `chaos-reroll`; on the belt the swap follows every bone route that plans
  and the reroll routes are the tail (`chaos-reroll-fracture-first` does
  not start on a three-modifier belt).
- **Re-pinned tests**, each a move the plan names or derives from one:
  - `reroll.rs` `a_bought_fractured_base_has_no_other_route_baseline`
    (named): the bought dagger's routes besides the reroll's were
    `fractured-essence-swap`; now `close-a-side`,
    `essence-desecrate-double-slam`, `rare-clean-then-slam`,
    `fractured-essence-swap`.
  - Its model twin, `test_baseline_no_reroll_route_for_a_two_modifier_fractured_rare`:
    the four v2 blueprints were all `class-not-covered` on the dagger;
    now the three rare ones complete with a desecration on the suffix
    side and its reveal, and `magic-augment-essence` is `no-start-fits`.
    Its control, the blueprints narrowed to the old classes, still gives
    `class-not-covered`.
  - `fractured_base.rs` `fractured_bases_plan_a_route_for_each_target`
    (derived: a fractured base's route is its plan's first): on both of
    the cleared dagger's fractured bases the route was
    `fractured-essence-swap`, chance certain; now `close-a-side`, chance
    unknown at `slam-open-side` (a missed reveal leaves a desecrated
    modifier whose family the slam depends on).
- **Views.** Three of 54 changed, every value a route order move of the
  consultation's: `craft-essence-target` (the owner's Talisman)
  `fractured-essence-swap` 2 to 1 and `full-rare-desecration-rescue` 1 to
  2, `route_number` 2 to 1; `craft-essence-swap` the swap 5 to 2, the
  routes between renumbered one down, `route_number` 5 to 2;
  `craft-side-recovery` the swap 6 to 3, the routes between renumbered,
  `route_number` 6 to 3. Each moved route kept its own chance (the swap
  `certain`, the others `chance unknown`). `craft-side-full` keeps
  `close-a-side` first and previewed; `craft-swap-refused`,
  `craft-last-desecration`, the reroll and cost views, the fractured-base
  view (a belt) and `fixtures/catalogue.json` did not change. No route's
  steps, chance or uses changed on the 23 old classes, and no reroll
  route's number or `recommendation` moved. `npm --prefix
  apps/crafting-helper test` passed on the regenerated views.
- **Models.** `slot_model check` printed `ok` before and after (after with
  the two new cases); `cost_model check` printed `ok` before and after.

### Reach of the safe swap

Measured on 2026-12-19, item `swap`, with the same instruments as the
class lifts: the four-crate `cargo test --no-fail-fast`, one
`CH_FIXTURES=1` run of `ch-app`'s `--test fixtures` with a copy of the
views, `slot_model check` and `cost_model check`, before the six
blueprints and `state_order.rs` changed and after; then every JSON value
of every view diffed against the copy by a script outside the checkout.
The slot model already had the certain-only rule and the step in its four
v2 blueprints at both runs (the spec and the model come first).

- **The lift**: one `swap` step in `close-a-side`, `rare-clean-then-slam`,
  `essence-desecrate-double-slam`, `magic-augment-essence`,
  `body-armours-single-prefix` and `weapons-physical-generic`, listed
  after `remove` (after `light-last` in the weapon route), each naming
  `removal-equally-likely`, `essence-full-side-removal`,
  `family-excludes`, `swap-family-refused` and `crafted-second-refused`.
  On a blueprint with no `reroll` step the engine takes it only where its
  removal is certain, and not where an unrevealed modifier waits for the
  swap's target (the spec's "Safe swaps", "Only where it is certain"): our
  rule on craft order, not a game fact. `fractured-essence-swap` has
  none. The notes of `fracture-first` and `jewellery-catalyst-exalt` now
  word `jawbone-new-weapons` and `rare-jewel-two-two` as not established
  and `fracture-any-class` and `fracture-equally-likely` as simulator
  readings; no view shows those notes.
- **Tests red before**, exactly the item's targets (626 passed, 4
  failed): `a_rare_clean_route_takes_a_safe_swap` (the three rare routes
  annulled a suffix, desecrated and revealed),
  `an_add_route_takes_no_uncertain_swap` (the test copy of
  `rare-clean-then-slam` desecrated a suffix, then took Essence of
  Hysteria at the lowest loss, one in three to lose Fire Resistance),
  `a_magic_route_takes_no_uncertain_swap_once_rare` (the test copy of
  `magic-augment-essence`: Essence of the Body, the desecration, then
  Essence of Hysteria at the lowest loss), and `slots.rs`
  `every_case_projects_as_the_model_records` on the new case
  `swap-rare-clean-safe` only (the three rare routes did not swap). The
  baselines were green:
  `a_safe_swap_is_not_offered_beside_a_crafted_modifier_baseline`,
  `a_rare_clean_route_without_a_swap_target_is_unchanged_baseline`,
  `the_essence_swap_route_has_no_safe_swap_step_baseline` and
  `the_reroll_swap_still_takes_the_lowest_loss_baseline`. The model's
  `test_v2_blueprints_carry_the_safe_swap` was red on the shipped files
  before the step was added.
- **After**: 629 passed, one failed: `fixtures_are_current`, on the two
  views below, then regenerated. Every target green, every baseline
  green; no test was re-pinned.
- **Views.** Two of 54 changed, four values, each a rejected route's
  reason that lists every step's reason and now ends with the new step's
  (`` `swap`: no missing target is added by a swap currency that aims at
  it and is not blocked ``): `craft-no-route` on `close-a-side`,
  `essence-desecrate-double-slam` and `rare-clean-then-slam`;
  `craft-relaxation` on `magic-augment-essence`. No route's steps,
  chance, uses, order or recommendation moved, and
  `fixtures/catalogue.json` did not change: on none of the view items does
  a swap currency aim at a missing target with a certain removal. `npm
  --prefix apps/crafting-helper test` passed on the regenerated views.
- **Models.** `slot_model check` printed `ok` before and after (with the
  new case `swap-rare-clean-safe`); `cost_model check` printed `ok`
  before and after. No recorded case moved: no earlier case's targets
  carry a swap currency.
