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
