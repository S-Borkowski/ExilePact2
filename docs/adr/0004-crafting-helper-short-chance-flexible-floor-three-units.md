# 0004: Crafting Helper shows short odds with the basis on demand, a flexible "As high as possible" floor, and the cost in three units

## Status

Accepted, 2026-12-18. Ships with Crafting Helper 1.0.2. Refines how
[ADR 0002](0002-crafting-helper-weight-sources.md)'s "every chance says
which weights it counted" is shown; it does not supersede it.

## Context

The owner's review of 1.0.1, 2026-12-18, raised three things about the
craft window:

- Each step's odds and the route's chance carried their whole basis in
  brackets: the weights' sources and dates, `estimate`, the
  not-established facts an estimate rests on, the reason the odds are
  unknown, the uses up to an unknown step. Two or three lines per step;
  the owner: "dont write full report in odds under each step. just the
  percentage/word is enough", and the chance "is convoluted".
- A target left at "As high as possible" was held at the best tier the
  item level reaches, exactly. An essence, alloy or liquid emotion that
  guarantees its modifier at a lower tier could then never be planned for
  it, though the owner reads the option as "maximize tiers of this mods if
  possible, but lower tiers could be acceptable (this should unlock usage
  of essences and other currency giving specific mods)".
- The average cost was one paragraph in Exalted Orbs. The owner asked for
  "a sumup of cost in exalted orbs, chaos orbs, and divine orbs (next to
  each other, incentived) instead of whole paragraph", with a breakdown
  per currency on demand.

ADR 0002 requires that a chance names the weights it counted, so the basis
cannot simply be dropped.

## Options

For the odds and the chance:

1. **Keep the basis in the line.** What the owner asked to change.
2. **Drop the basis.** Breaks ADR 0002: a pre-1.0 or estimated weight
   would look as good as any other.
3. **The short form in the line, the basis in a detail the player opens.**

For "As high as possible":

1. **Keep the exact best tier**, and let `relax` lower a floor only when no
   route exists at all (1.0.1). An essence route stays closed whenever a
   chance route exists, however poor.
2. **Accept any tier.** A T9 roll is not what "maximize" means.
3. **Accept the best tier a usable guaranteed currency gives**, never
   better than the item allows, and count every random step's hit at that
   tier or better.

For the cost:

1. **The total split by which orb is spent.** Most routes spend no Chaos or
   Divine Orb at all; three numbers that are mostly zero say little.
2. **One total, shown in each of the three orbs**, each the Exalted total
   divided by that orb's price in Exalted Orbs for the same hour, with the
   per-currency breakdown on demand.

## Decision

- **Short odds and chance, the basis on demand.** A step's odds are a
  percentage or a word alone (`~14%`, `under 1%`, `certain`, `no chance`,
  `odds unknown`; a removal that may take a target keeps its short
  `takes a target 2 in 3;` prefix), and the route's chance reads as the
  route select does (`~75%`, `chance unknown`). Everything that followed
  moves to separate view fields (`odds_detail`, `chance_detail`), which
  the page shows under a native disclosure the keyboard reaches, never
  by colour alone. ADR 0002's requirement holds through the detail.
- **A flexible floor for "As high as possible".** The app marks each
  target it receives without a floor as flexible; its floor in force is
  the best tier any usable essence (Perfect and corrupted included),
  alloy or liquid emotion gives that modifier on this item (fits the item
  level, matches the modifier, not blocked), never better than the best
  tier the item level reaches; with none, the best tier as before. Every
  step counts a hit at that floor or better. The option says so: `As high
  as possible (T1, T3 accepted)`. An explicit "At least T<n>" is never
  lowered, a desecrated target is never flexible, and the engine's own
  tests and the slot model build targets without the flag and keep the
  old meaning. This is our rule, not the game's.
- **The cost in three units.** One total, per finished item when the
  route's chance is known and below certain and per attempt otherwise, in
  Exalted, Chaos and Divine Orbs side by side; an orb with no price that
  hour is left out with its reason; "at least" starts a partial total. The
  breakdown lists each currency and omen counted with its average uses,
  price and share in Exalted Orbs. The conversion is
  [`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "The cost
  in three units", modelled in `cost_model.py` and held to its cases.

## Consequences

- The step list is about a third shorter, and the figures the player
  compares are the emphasised text of each line
  ([`ui-design.md`](../crafting-helper/ui-design.md) § "Emphasis").
- A reader who wants to know whether a chance rests on pre-1.0 or
  estimated weights now opens its detail; the words there are the same
  as 1.0.1's brackets.
- More routes open on a floor-less target, and a chance route's odds rise
  where a lower tier now counts. A player who wants the best tier only
  chooses "At least T1"; clearing the flag the app sets restores 1.0.1's
  meaning.
- The Chaos and Divine amounts move with those orbs' own Exalted price in
  the hour; a league where one of them did not trade shows two amounts.
- The overlay shows the short odds with the average tries and no detail.

## The side-only recovery (2026-12-18)

The owner's decision of 2026-12-18, folded into 1.0.2 before release. On a
state-ordered route a miss on one side of a full item no longer ends the
attempt or makes the chance unknown: when an essence swap's removal takes a
target, or the side annulment that frees a full side for the desecration
does, the route's own next pick recovers on that side (Omen of Sinistral or
Dextral Annulment where the other side holds a target, a plain annulment
otherwise, Omen of Light for a desecrated modifier) and the step that adds
the lost target comes again. The route chance, its expected uses and the
cost follow that loop; the preview still shows each step hitting and plans
again from the item after a miss. No new goal or blueprint step was added:
the existing removal steps make the recovery once the miss is followed. A
lost target that no step adds again is a failed state. Listed routes keep
an unknown chance. The loop rests on `removal-equally-likely` (not
established) and `essence-full-side-removal` (the simulator's), with the
documented `side-annulment`, `light-removes-desecrated`,
`one-crafted-one-desecrated` and `fractured-not-removed`; it never
desecrates a full side, so it does not rest on
`full-desecration-same-side`
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "The
side-only recovery loop"). The fractured-base note leads with the entry
whose route is best (the lowest cost per finished item, else the highest
known chance), the hardest target only on a tie.

**Essence-only targets (2026-12-18).** A modifier that only a Perfect or
special essence adds, held by no class pool (80 over 20 classes, six on
Talismans), can be chosen as a target under its own group, one per craft
because an item holds one crafted modifier. It is placed only by its
essence's swap, certain once bound; its risk is the swap's removal. The
data gives it one tier, named after its essence, with no weight. Essence of
the Abyss, Essence of the Breach, Perfect Essence of the Infinite and four
entries whose lines equal a pool modifier's are left out. The trade search
leaves such a target out and says why: the shipped stat list has no id for
it. `fractured-essence-swap` widened to 27 classes to aim these essences,
and `gloves-crit-melee`, retired with 1.0 because critical damage no longer
rolls on gloves, ships again aimed at the modifier only Essence of Hysteria
adds there. Routes are ordered by their blueprint's class count, so the
widened blueprint now ranks later in some route lists; the affected view
fixtures are named in the change.

**Both takes of an essence swap (2026-12-18).** The owner's account, not
established (`essence-takes-desecrated`): an essence swap's removal may take
a revealed desecrated modifier on its side as it may take an ordinary one.
The route chance and the uses follow both takes, each as likely as any
other non-target the removal may take; the preview, the step's Risk line
and the next step keep the one take the projection picks. Where the rule
applies, the swap step's basis names the fact with its label.

### Reach of the desecrated take

Measured on 2026-12-18 by running the same instruments before the rule was
written into the engine and after: the four-crate `cargo test` (`ch-data`,
`ch-engine`, `ch-blueprint`, `ch-app`), the view fixtures regenerated with
`CH_FIXTURES=1`, `slot_model check` and `cost_model check`.

- **The fact**: `essence-takes-desecrated`, not established.
- **Tests.** Before, one test failed, as the plan expected:
  `the_owners_talisman_runs_the_perfect_essence_swap` (the engine gave the
  owner's Talisman a certain route, 4.27 of each bone-loop currency). After,
  it passes: a chance of 3 in 4, with one Perfect Essence of Ice, 0.75 Omen
  of Sinistral Annulment, 3.7 Orbs of Annulment, 2.95 Omens of Light and
  3.2 each of the bone, Omen of Sinistral Necromancy, Omen of the
  Blackblooded, Omen of Abyssal Echoes and the reveal. Three tests are new:
  the two baselines that pin the Talisman's route after each take (after
  the ordinary take a certain chance and 64/15 of each loop currency; after
  the desecrated take a chance of 1 in 2), green before and after the rule,
  and `an_essence_swap_may_take_the_revealed_desecrated_modifier`, red
  before and green after. No other test's result or pinned numbers changed
  (599 passed and 1 failed before; 603 passed after).
- **Fixtures.** Only `craft-essence-target` changed its chance or uses: the
  route chance went from `certain` to `~75%`, the uses line as above, and
  the swap step's basis now names the fact. The other 52 views kept their
  chance and uses.
- **Models.** `slot_model check` printed `ok` before and after (after with
  the new hand-worked chain `essence-swap-desecrated-take`, chance 3 in 4);
  `cost_model check` printed `ok` before and after.
- **The prototype.** The run matched the replan's prototype: the
  Talisman's chance and every expected use equal Perfect Essence of Ice's
  one use plus half of each baseline's, as the prototype worked out.
