# 0006: Crafting Helper writes a cost as one amount carried between the orbs

## Status

Accepted, 2026-12-22. Ships with Crafting Helper 1.0.5. Supersedes only the
part of [ADR 0004](0004-crafting-helper-short-chance-flexible-floor-three-units.md)
that shows the cost in three units side by side; its short odds, its flexible
floor and its breakdown on demand stay as they were.

## Context

Since 1.0.2 the **Cost** line gave one total three times: in Exalted, in
Chaos and in Divine Orbs, side by side. The three figures looked like a sum
to pay and were each the whole cost. They also had to be fitted: the orbs'
full names did not fit the narrower panes, so the line switched to short
ones. The owner asked for one amount counted out the way currency is held,
the large orbs first and the rest in small ones, such as `1 Divine, 3 Chaos,
15 Exalted`.

What a cost is did not come into question: expected uses times this league's
price, per finished item where the chance is known and per attempt
otherwise, with *at least* where something has no price or unknown odds.

## Options

- **Keep the three units side by side.** Each figure can be compared with a
  price in that orb. It is the line that was misread, and the longest one.
- **One orb only**, Exalted Orbs or whichever fits the size. The shortest,
  but a craft worth several Divine Orbs reads as a four-figure number, or a
  cheap step as a small decimal of a Divine Orb.
- **One amount carried between the three orbs.** Reads as what to have in the
  stash. It hides the total in any single orb, and it depends on two prices
  being there.

## Decision

The third. The rule is
[`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "The cost as one
carried amount", and in short:

- Whole Divine Orbs first, then whole Chaos Orbs, and the rest in Exalted
  Orbs, rounded once to a whole orb, a half up. A part that rounds up to the
  next orb is carried into it, and a part of zero is left out.
- The Chaos or the Divine Orb has no part when it has no price that hour or
  is worth no more than the orb below it. The detail says which and why;
  nothing is assumed in its place.
- An amount that rounds to nothing, below half an Exalted Orb, reads `less
  than 1 Exalted`, and a lower bound that does `at least a fraction of 1
  Exalted`.
- The orbs go by their first word. The word "about" is gone: the detail says
  that a cost is an average.
- The breakdown and the typed base price stay in Exalted Orbs, the
  breakdown with one decimal under ten: they are the arithmetic behind the amount.
- The engine works it out (`ch-engine`'s `cost::carried`), not the page, so
  the window, the breakdown's detail and the model in
  `tools/crafting_helper/cost_model.py` are held to one case file,
  `carry-cases.json`.

## Consequences

- Every cost on screen is written this way: a step's, a route's, a better
  route's comparison and both offers to mark.
- Each amount is rounded on its own, so the steps' amounts need not add up to
  the route's. An amount is never more than half an Exalted Orb away from
  what was worked out.
- The same cost can be written with other orbs an hour later, when the Divine
  Orb's price has moved. Amounts are comparable within one stamped hour, and
  routes are still compared by the unrounded number.
- The short and the long orb names, and the width check for them, are gone.
  `scripts/cost-line.mjs` still checks that the amount stays on one line in
  its pane.
