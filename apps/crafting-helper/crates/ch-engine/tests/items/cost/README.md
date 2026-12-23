# Cost cases

The contract between the cost model (`tools/crafting_helper/cost_model.py`)
and the engine, both built from
[`docs/models/crafting-cost-spec.md`](../../../../../../../docs/models/crafting-cost-spec.md).
The model's side owns these files; the engine's tests never edit them. A
difference is settled by the spec, never by editing an expectation.

- `price-cases.json`: from one hand-written answer of the exchange feed and
  one league, the price of each item asked about (spec § "From the answer
  to a price").
- `cost-cases.json`: what a route costs, over chains of
  [`../slots/route-chance.json`](../slots/route-chance.json) named by id,
  with prices written for the case (spec § "What a step and a route cost"
  and § "Comparing routes").
- `carry-cases.json`: how an amount in Exalted Orbs is written as one amount
  carried between Divine, Chaos and Exalted Orbs, at rates written for the
  case (spec § "The cost as one carried amount").

Each case's `expect` is what the model computes
(`py -3 -m tools.crafting_helper.cost_model show`), and
`py -3 -m tools.crafting_helper.cost_model check` holds the files against
the model, numbers within 1e-9.

**No answer here is a real hour, and no price here is a market price.**
Every market is written by hand for its case, a few markets long, in the
shape GGG documents for the feed. The quote currencies are named by feed id
in `price-cases.json`'s `quotes`, and the model and the engine take them
from there; `CaseItemA`, `CaseItemB` and `CaseItemC` are identifiers made up
for the cases. The league names are the shipped league's and a private
league written for the case.

## Price kinds

| Kind | What it shows |
|---|---|
| `pooled` | An item traded against all three quotes: its price is everything paid for it, in Exalted Orbs at the Chaos and Divine Orb's rates, over the units of it traded; a market against a non-quote item is not read. The Exalted Orb is 1, the Chaos and Divine Orb their rates. |
| `one-quote` | An item traded against the Exalted Orb alone. |
| `quote-without-rate` | A Divine Orb with no market against the Exalted Orb, or one listed with no volume: it has no rate and no price, its markets are left out of every price, and an item traded only against it has no price (`no-rate`). |
| `zero-volume` | An item whose quote markets are listed with no volume (`no-volume`), and one in no market of the league (`no-market`): no price, never zero. |
| `other-league` | The same item traded in Standard and in the hardcore league at other prices: only the chosen league's market counts. |
| `private-league` | A private league whose name holds the chosen league's is another league; and a private league chosen in Settings reads its own markets only. |
| `thin` | 9 traded is thinly traded, exactly 10 is not; the mark changes no price. |
| `no-market-in-league` | The chosen league has no market, or only markets with no volume: nothing has a price, the Exalted Orb included (`league-not-traded`). |

## Cost kinds

| Kind | What it shows |
|---|---|
| `all-priced` | Every currency priced: one attempt's cost and the cost per finished item, the base not counted. |
| `missing-price` | A currency with no price is left out of the total and named with its expected uses, and its step names it instead of a number; with nothing priced there is no number at all. |
| `unknown-step` | A route that reaches a step with unknown odds: the partial total up to it, the step named, no chance and no cost per finished item. |
| `certain-route` | A route that always finishes: no per-item line of its own (`certain`); the reveal at the Well of Souls spends nothing, its omen does. |
| `with-base-price` | A typed base price (10, and 0, which is a price) counted once per attempt in the cost per finished item. |
| `no-base-price` | The base price field empty: the cost per finished item leaves the base out and says so (`base_counted` false). |
| `compare-by-cost` | Every currency of both routes priced: compared by cost per finished item; with a cheap Fracturing Orb, cost recommends the route uses do not, and a larger base tips it back; a route that never finishes is never recommended. |
| `compare-falls-back-to-uses` | A missing price (named in `unpriced`), an unknown route, or the switch off (`prices` null): compared by expected uses exactly as before. |
| `three-units` | A case with `units` true: the headline in Exalted Orbs (per finished item below certain, per attempt on a certain route), the same over the Chaos and Divine Orb's prices, and the breakdown by currency with the typed base's share; the shares sum to the headline. |
| `unit-without-price` | The Chaos or Divine Orb with no price: its amount is null and the other units still show; a partial total (an unpriced omen, an unknown step) is "at least". |

## Carry kinds

| Kind | What it shows |
|---|---|
| `filled` | Whole Divine Orbs first, then whole Chaos Orbs, the rest in Exalted Orbs. |
| `zero-part` | A part of zero is left out, at the end or in the middle. |
| `rounded` | Only the Exalted rest is rounded, once, a half up, and with a tolerance for a sum's last binary digit; a rounded rest that is not worth the next orb does not carry. |
| `carried` | A rounded rest worth a Chaos Orb becomes one; Chaos and Exalted Orbs together worth a Divine Orb become one, also right after the first carry; without a Chaos part the rest carries straight into the Divine Orb. |
| `below-one` | Nothing left after rounding: `less than 1 Exalted`. |
| `left-out` | An orb with no price (`no-price`), or worth no more than the orb below it (`not-above`), has no part and is named with why; a thousands separator past 999. |
