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
  omens' classes are a kept limit (`lord-omen-classes`). (Until 1.0.7; see
  the next section.)
- On an item where the essence swap's essence adds a target, the swap is
  offered before the many-class routes, so their numbers move by one; on
  any other item the order of the old classes' routes is unchanged.
- A dagger's fractured base now leads with `close-a-side`, whose chance is
  unknown, where it led with the essence swap's certain route.

## 2026-12-24: the game's patch 1.0.1 answers the jawbone, for 1.0.7

The notes of the game's patch 1.0.1 (as copied by patchbot; GGG's own post
did not load) say that Omen of the Sovereign, the Liege and the Blackblooded
now work on swords, traps and daggers. That is the game fact this record asks
for, and it moves two things:

- **The lord omens' limit widens.** One Hand Swords, Two Hand Swords, Daggers
  and Traps are in `LORD_CLASSES`, so a desecration there for a lord's
  modifier names that lord's omen beside the Necromancy omen
  (`a_dagger_desecration_names_its_lord_omen`, which replaced
  `a_dagger_desecration_names_no_lord_omen`). Belts and Quivers still take
  none. That is our reading of "weapon or jewellery", so `lord-omen-classes`
  stays not established for them.
- **The jawbone on these classes is documented.** The omens act only on a
  desecration, so the classes can be desecrated, and poe2db's text gives a
  jawbone for any rare weapon. `jawbone-new-weapons` left the list of facts
  not established and every blueprint's `relies_on`; no route warns of it any
  more. Nobody here has seen such a desecration in the game.

The sections below record what 1.0.2 built and measured, and stay as they
were.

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

### Reach of the state-ordered fluxes

Measured on 2026-12-19, item `flux`, with the same instruments as the
class lifts: the four-crate `cargo test --no-fail-fast`, one
`CH_FIXTURES=1` run of `ch-app`'s `--test fixtures` with a copy of the
views, `slot_model check` and `cost_model check`, before the seven
blueprints and `state_order.rs` changed and after; then every JSON value
of every view diffed against the copy by a script outside the checkout.
The spec's "A flux in state order" and the model came first.

- **The lift**: one `flux` convert step (Blazing, Chilling, Crackling and
  Void Flux, `bind = "any-remaining"`) in `close-a-side`,
  `rare-clean-then-slam`, `essence-desecrate-double-slam`,
  `magic-augment-essence`, `body-armours-single-prefix`, `chaos-reroll`
  and `chaos-reroll-fracture-first`, listed before `remove` (or
  `remove-down`): the state-ordered routes whose classes hold a plain
  resistance modifier in the data. A flux fits where no modifier of its
  own type is on the item, a missing target is of its type, and a
  resistance it converts is on the item that is no target and not
  fractured. Its odds are `flux-one-random`'s with the tier left out (how
  a flux maps tiers is not established), and a certain one is not passed
  over for a certain removal, the one change to "Certain removals first".
  `weapons-physical-generic` gets none (no weapon class holds a
  resistance), nor does `fractured-essence-swap` (the owner's question is
  open). The listed `amulets-resist-spirit` is unchanged.
- **Tests red before**, exactly the item's targets (631 passed, 9
  failed): eight in `limits_flux.rs`
  (`a_state_flux_converts_the_one_matching_resistance`,
  `a_state_flux_on_two_matching_resistances_is_one_in_two`,
  `a_state_flux_is_not_used_beside_its_own_type`,
  `a_state_flux_beside_a_fractured_resistance_has_unknown_odds`,
  `a_certain_state_flux_goes_before_a_certain_removal`,
  `a_state_flux_that_may_turn_a_target_names_the_risk`,
  `chilling_and_crackling_fluxes_are_planned_in_state_order`,
  `the_rare_clean_route_fluxes_a_resistance`) and `slots.rs`
  `every_case_projects_as_the_model_records` on the two new cases
  `flux-state-certain` and `flux-state-before-removal` only. The baselines
  `the_listed_flux_route_is_unchanged_baseline` and
  `a_state_route_without_a_resistance_target_is_unchanged_baseline` were
  green. The model's `test_v2_and_reroll_blueprints_carry_the_flux_step`
  was red on the shipped files before the step was added.
- **First after run** (round 3, the step in the seven blueprints, nothing
  blocked or re-pinned): 625 passed, 15 failed. One was a target,
  `the_rare_clean_route_fluxes_a_resistance`, whose route list named
  `chaos-reroll-fracture-first`: its Fracturing Orb needs four modifiers
  it can fracture and the test's rings hold two, so the list was
  corrected. The other 14 moved, and each is the flux's reach and right in
  craft terms (consultation 2): a ring with a resistance that is no target
  and a missing resistance target of another type now fluxes the one into
  the other before it annuls.
  - `ch-engine` `route_chance.rs`
    `product_of_step_chances_on_a_loop_baseline` and
    `unknown_step_makes_the_route_chance_unknown_and_names_it`: before,
    `chaos-reroll` on `slots/reroll-fractured-start.txt` (fractured Mana,
    Accuracy, Cold and Lightning Resistance; Mana, Life and Fire targets)
    annulled down and looped Chaos Orbs; after, it starts with a certain
    Blazing Flux (Cold into Fire) and has no `reroll` step.
  - `ch-engine` `reroll.rs` `reroll_route_parity_with_the_model`: 22
    differences in `reroll-fractured-start`, `reroll-unfractured-start`
    (both chaos routes) and `reroll-fractured-non-target`; before, the
    first strip step was `remove-down` with an Orb of Annulment; after,
    `convert` with Blazing Flux.
  - `ch-engine` `slots.rs` `every_case_projects_as_the_model_records`:
    `rare-one-target` on `essence-desecrate-double-slam` and
    `rare-clean-then-slam`; before, a plain annulment, the desecration of
    Chaos Resistance, its reveal and the slam; after, Void Flux (Cold into
    Chaos), a Sinistral annulment and the Greater, Sinistral slam.
  - `ch-engine` `seeds_v2.rs` `rare_clean_then_slam_hit_and_miss`: the
    first step, before `remove` (Orb of Annulment on the prefixes), after
    `flux` (Void Flux).
  - `ch-app` `remarks.rs` `a_removal_step_names_the_modifier_it_removes`
    (the first step, before `remove`, after `flux`) and
    `the_desecrate_step_names_the_hardest_target` (before, a desecration of
    Chaos Resistance; after, none: Void Flux makes it).
  - `ch-app` `route_chance.rs` `chance_is_shown_without_any_setting` and
    `overlay_odds_are_short`: before, the chaos reroll on
    `reroll-fractured-start` showed two annulments and the Chaos Orb loop;
    after, one step, the flux.
  - `ch-app` `state_order.rs` `a_rare_with_one_target_gets_a_route`,
    `a_removal_step_names_its_side_annulment`,
    `a_state_ordered_step_shows_no_fallback_for_the_engines_own_pick` and
    `full_prefixes_step_names_no_exaltation_omen`: issue #28's ring
    (`rare-one-target`) on `rare-clean-then-slam`; before, a plain
    annulment first; after, Void Flux first.
  - `ch-app` `fixtures.rs` `fixtures_are_current`: the `cost-priced` route
    (the chaos reroll on `reroll-fractured-start`) no longer used the
    Perfect Chaos Orb, so its thin mark was gone; the run stopped there
    before it wrote a view.
- **The strip after a flux.** On the two reroll routes, the strip to the
  reroll start after a flux may now take the target it made
  (`reroll-fractured-start`: 1 in 2), the kind of step
  `reroll-unfractured-start`'s case already had before 1.0.2.
- **Kept by blocking the fluxes, not re-pinned.** A test or view whose
  subject is not the flux keeps every assertion and plans with the four
  flux ids blocked, as a player with no flux does: `ch-engine`
  `route_chance.rs` `fractured_start()` (so
  `product_of_step_chances_on_a_loop_baseline` is unmoved); `seeds_v2.rs`
  `rare_clean_then_slam_hit_and_miss`, in its `block` list and in the
  fresh plan it compares with; `ch-app` `remarks.rs` (two tests),
  `route_chance.rs` (two tests) and `state_order.rs`
  `a_removal_step_names_its_side_annulment`,
  `a_state_ordered_step_shows_no_fallback_for_the_engines_own_pick` and
  `full_prefixes_step_names_no_exaltation_omen`, through
  `set_craft_blocked`; and the `craft-reroll-fractured` and `cost-priced`
  views in `fixtures.rs`, whose Chaos Orb loop and Perfect Chaos Orb thin
  mark `app.test.ts` and `cost.test.ts` pin. Unblocked, those two views
  show round 3's `overlay_odds_are_short` route: one step, the flux. No
  `limits_flux` test and no test that did not fail blocks a flux.
- **One re-pin**: `ch-app` `state_order.rs`
  `a_rare_with_one_target_gets_a_route`. Before: four steps, Orb of
  Annulment; Perfect Exalted Orb with Omen of Greater Exaltation and Omen
  of Sinistral Exaltation; a Collarbone with Omen of Dextral Necromancy;
  the reveal with Omen of Abyssal Echoes; the guide started on `remove`.
  After: three steps, Void Flux; Orb of Annulment with Omen of Sinistral
  Annulment; Perfect Exalted Orb with Omen of Greater Exaltation and Omen
  of Sinistral Exaltation; the guide starts on `flux`.
- **A refusal on a projected state.** The first regenerated views named a
  modifier the projection placed by an empty name (`` `` is on the item,
  and a flux cannot make a second fire resistance modifier``): such a
  modifier has no lines. `flux.rs` now names it by its data id, and
  `a_state_flux_refusal_names_a_projected_modifier` (red without that
  change, green with it) pins it.
- **After**: 641 passed, none failed: every target green, every baseline
  green.
- **Views.** Four of the 53 changed. `craft-no-route` (`chaos-reroll`,
  `close-a-side`, `essence-desecrate-double-slam`, `rare-clean-then-slam`)
  and `craft-relaxation` (`magic-augment-essence`): each rejected route's
  reason, which lists every step's reason, now holds the flux step's
  (`` `flux`: no alternative fits (`suffix-to-fire-resistance` is on the
  item, ...) ``). `craft-reroll-fractured` and `cost-priced`: only the
  craft's blocked list, now the four fluxes; their steps, chance, uses and
  costs did not move. No other route's steps, chance, uses, order or
  recommendation moved, and `fixtures/catalogue.json` did not change.
  `npm --prefix apps/crafting-helper test` passed on the regenerated
  views (141 tests).
- **Models.** `slot_model check` printed `ok` before and after (with the
  new cases `flux-state-certain` and `flux-state-before-removal`);
  `cost_model check` printed `ok` before and after. No recorded case's
  expected value moved: `rare-one-target`, `reroll-fractured-start`,
  `reroll-unfractured-start` and `reroll-fractured-non-target` gained the
  four flux ids in `blocked`, which the model's abstract cases (no
  resistance tagged) do not need and the engine's item texts do.
- **Notes.** `fracture-first` and `jewellery-catalyst-exalt` now word the
  jewel's orb as the helper's choice: the helper offers a jewel no Perfect
  (Greater) orb, since a minimum modifier level only adds cost there. No
  view shows those notes.

### Reach of Regal, Alchemy and Chaos in state order

Measured on 2026-12-19 and 2026-12-20, item `currencies`, with the same
instruments: the four-crate `cargo test --no-fail-fast`, one
`CH_FIXTURES=1` run of `ch-app`'s `--test fixtures` with a copy of the
views, `slot_model check` and `cost_model check`, before the five
blueprints and `state_order.rs` changed and after; then every JSON value
of every view diffed against the copy by a script outside the checkout.
The spec's "Regal, Alchemy and Chaos in state order" and the model came
first.

- **The lift**: a `regal` step (`add-wanted`, Perfect, Greater, then plain
  Regal Orb, no omen, guarded to a magic item) right after `essence`, and
  an `alchemy` step (`fill`, Orb of Alchemy, guarded to a normal item)
  right after `transmute`, in `magic-augment-essence`,
  `weapons-physical-generic` and `body-armours-single-prefix`; a plain
  `chaos` step (`add-wanted`, Perfect, Greater, then plain Chaos Orb, no
  omen, guarded to a rare item) last in `rare-clean-then-slam` and
  `close-a-side`. Each is taken only where the step listed before it is no
  candidate. A Regal Orb fits a magic item where a missing target lands
  under the rare caps (`regal-adds-one`, documented); an Orb of Alchemy a
  normal item only, its odds unknown, its hit projected as four
  non-target fillers, two a side (`alchemy-four-modifiers`, documented;
  `alchemy-two-two`, not established, in the three routes' `relies_on`);
  a plain Chaos Orb a rare item where every modifier its removal may take
  is a non-target and a missing target can be added whichever goes, by the
  reroll's add rules (`chaos-replacement-family` and
  `chaos-replacement-side`, now in the two routes' `relies_on`). A
  whittling Chaos Orb stays a removal, the reroll keeps its own arm, and a
  Divine Orb has no state-ordered rule (the owner, 2026-12-19). No new
  step has the goal `reroll`, so the route order does not move.
- **Tests red before**, exactly the item's targets (644 passed, 10
  failed): nine in `limits_currencies.rs`
  (`a_state_regal_makes_a_magic_item_rare_with_a_target`,
  `a_state_regal_needs_a_magic_item`,
  `the_magic_route_regals_when_no_essence_binds`,
  `a_state_alchemy_makes_a_normal_item_rare_with_four_modifiers`,
  `a_state_alchemy_refuses_a_magic_item`,
  `the_magic_route_alchemises_when_no_transmutation_fits`,
  `a_state_chaos_needs_every_removable_modifier_to_be_a_non_target`,
  `a_state_chaos_adds_a_target_on_a_side_with_room`,
  `the_rare_clean_route_chaoses_when_no_exalt_fits`) and `slots.rs`
  `every_case_projects_as_the_model_records` on the three new cases
  `regal-magic-no-essence`, `alchemy-normal-start` and `chaos-state-add`
  only. The baselines
  `the_magic_route_takes_the_essence_before_the_regal_baseline`,
  `the_magic_route_transmutes_first_baseline`,
  `a_whittling_chaos_is_still_a_removal_baseline` and
  `a_divine_orb_in_state_order_is_refused_baseline` were green.
- **First after run** (round 4, the steps in the five blueprints, nothing
  blocked or re-pinned): 644 passed, 10 failed. Every target was green;
  the ten that moved are the Regal Orb finishing a magic item no essence
  can, the Goal of this lift, and the Orb of Alchemy making a normal item
  rare where no transmutation fits:
  - `ch-engine` `relax.rs` `belt_t2_resistances_have_no_route_baseline`:
    before, no route on the magic belt with T2 fire, cold and lightning
    resistance targets; after, `magic-augment-essence` through its
    `regal` step. `belt_t2_resistances_propose_greater_insulation` and
    `a_blocked_essence_moves_the_relaxation_to_the_next_target`: before,
    a relaxation was proposed; after, none, since the belt already routes
    through the Regal Orb. `a_normal_belt_proposes_greater_thawing`:
    before, no route on the normal belt at T2; after, a route (the belt
    made magic, then the Regal Orb), so its first assertion failed.
  - `ch-engine` `relax.rs` `a_normal_belt_gets_no_relaxation`: before,
    green, no route on a normal belt with every Orb of Transmutation
    blocked; after, `magic-augment-essence` on all four floor sets, its
    steps the Orb of Alchemy, two Orb of Annulment removals, the Perfect
    Exalted Orb's side slam, the last-target desecration with a
    Preserved Collarbone and its reveal (amendment 6).
  - `ch-engine` `flexible_floor.rs`
    `an_explicit_floor_is_not_lowered_baseline` and
    `as_high_as_possible_takes_the_essence_tier`: before, no route at
    the best tier on the magic belt; after, the Regal Orb route.
  - `ch-engine` `seeds_guides.rs` `weapons_physical_generic_start_refuses`:
    see the re-pin below.
  - `ch-app` `craft_window.rs` `no_route_shows_the_tier_relaxation` and
    `fixtures.rs` `fixtures_are_current` (the `craft-relaxation` view):
    before, no route and the tier relaxation; after, a route through the
    Regal Orb, so no relaxation is shown.
- **Kept by blocking the Regal Orbs, not re-pinned.** A test or view whose
  subject is the tier relaxation or the explicit floor keeps every
  assertion and plans with `perfect-regal-orb`, `greater-regal-orb` and
  `regal-orb` blocked, as a player with no Regal Orb does: the five
  `relax.rs` tests above, both `flexible_floor.rs` tests, `ch-app`
  `craft_window.rs` `no_route_shows_the_tier_relaxation` and the
  `craft-relaxation` view in `fixtures.rs`. `a_normal_belt_gets_no_relaxation`
  also blocks `orb-of-alchemy` (amendment 6), since the Orb of Alchemy, not
  the Regal Orb, is what routes its normal belt. So the tier relaxation
  now shows only where the Regal Orbs are blocked or no Regal route
  exists (the item is not magic, or no target lands under the rare
  caps). No `limits_currencies` test and no test that did not fail blocks
  a Regal Orb.
- **One re-pin**: `ch-engine` `seeds_guides.rs`
  `weapons_physical_generic_start_refuses`, its case with no flat Physical
  Damage target. Before: `weapons-physical-generic` rejected with
  `route-cannot-finish` (`NoCandidate`): Greater Essence of Abrasion adds
  nothing and no step made the weapon rare. After: a complete
  `weapons-physical-generic` route, steps `augment`, `regal`,
  `side-slam`.
- **After** (round 6, amendment 6 in): 654 passed, none failed: every
  target green, every baseline green.
- **Views.** Two of the 53 changed. `craft-no-route`: the rejection
  reasons of `close-a-side` and `rare-clean-then-slam`, which list every
  step's reason, now hold the `chaos` step's. `craft-relaxation`: the
  craft's blocked list, now the three Regal Orbs (the input above), and
  `magic-augment-essence`'s rejection reason, which now holds the
  `alchemy` and `regal` steps' reasons. No route's steps, chance, uses,
  order or recommendation moved, and `fixtures/catalogue.json` did not
  change. `npm --prefix apps/crafting-helper test` passed on the
  regenerated views (141 tests).
- **Models.** `slot_model check` printed `ok` before and after (with the
  new cases `regal-magic-no-essence`, `alchemy-normal-start` and
  `chaos-state-add`, worked from the spec by hand); `cost_model check`
  printed `ok` before and after. No recorded case's expected value moved,
  and no existing case changed.
