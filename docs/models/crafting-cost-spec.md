# Crafting cost: a price from the exchange feed, and what a route costs

This spec writes down, in our own words, how the Crafting Helper turns one
hour of GGG's public Currency Exchange feed into a price for each crafting
item, and a route's expected currency uses into an average cost. The stdlib
model (`tools/crafting_helper/cost_model.py`) is built from this file alone,
and the engine (`ch-engine`) is held to the model through three shared case
files under `apps/crafting-helper/crates/ch-engine/tests/items/cost/`
(§ "The case files"): `price-cases.json` for the price, `cost-cases.json`
for the cost, `carry-cases.json` for how an amount is shown. The chance and
the expected uses a cost is built on are the slot spec's
([`crafting-slots-spec.md`](crafting-slots-spec.md) § "Route chance and
expected uses"); nothing here changes them.

A gap this spec does not answer is fixed here, with a label, before the
model or the engine guesses it.

## Labels

Each claim carries one label:

| Label | Means |
|---|---|
| documented | Stated by GGG's developer reference for the Currency Exchange (https://www.pathofexile.com/developer/docs/reference#currencyexchange, read 2026-12-17). |
| measured | Observed by this project in one answer of the feed, with the hour and the league named. |
| our rule | A choice this project made about how to use the feed. It is not a fact about the game or the market, and a later decision may change it. |
| not established | Answered by no source and no measurement. |

The one capture every measured claim below rests on: the answer for the
hour that starts 15:00 UTC on 2026-12-17 (id `1797519600`), asked at 17:43
UTC that day, read for the league Conquerors of Wraeclast. One hour, one
league: none of its numbers is a rule. The capture stays on the
researcher's machine; no answer of the feed is in this repository, and the
case files' answers are written by hand (§ "The case files").

## What the feed's answer holds

- **documented**: the address is
  `https://web.poecdn.com/api/currency-exchange/poe2/<id>`, `<id>` the unix
  time an hour starts at. The answer is history only: the running hour
  cannot be had, and old hours may be removed later.
- **documented**: the body has `next_change_id` (an hour's unix time) and
  `markets`, a list. A market has `league`, `market_id` (the two item ids
  joined by a pipe), `market_pair` (the two item ids), and the dictionaries
  `volume_traded`, `lowest_stock`, `highest_stock`, `lowest_ratio` and
  `highest_ratio`, each keyed by the pair's item ids. An item id is the
  game's base item id (`Metadata/Items/Currency/...`), not an English name.
- **documented**: one answer covers every league. **measured**: the
  capture held 3,779 markets over 9 leagues, private leagues among them,
  each named `<name> (PL<number>)`.
- **not established** in GGG's words: what a number in `volume_traded` counts.
  **measured**: in each of the 1,980 Conquerors of Wraeclast markets with
  any volume, both sides had volume, and the ratio of the two volumes lay
  between the market's lowest and highest ratio. That is what "the number
  of each item that changed hands in the hour" predicts, and this spec
  reads it so (**our rule**, resting on that measurement).
- **documented**: a market that saw activity in the hour is listed.
  **measured**: 1,047 of the league's 3,027 markets were listed with no
  volume on either side and zero ratios. A listed market is therefore not
  a traded one.

## From the answer to a price

Every step here is **our rule**.

1. **The league.** Only markets whose `league` equals the league chosen in
   Settings, character for character, are read. Another league's markets,
   a hardcore twin's and a private league's whose name merely contains the
   chosen one (`Conquerors of Wraeclast (PL12345)`) are left out.
2. **The unit.** Every price is in Exalted Orbs. The Exalted Orb's own
   price is 1.
3. **The quotes.** The Exalted Orb, the Chaos Orb and the Divine Orb are the
   three quote currencies, each known by its feed id (the app takes them
   from `price-ids.json`; a case file names them in its `quotes`). The
   Chaos Orb and the Divine Orb are each worth what their own market
   against the Exalted Orb traded at in the same answer and league: the
   Exalted Orbs traded in it over the Chaos (or Divine) Orbs traded in it.
   A quote with no such market, or with no volume in it, has **no rate**,
   and every market against it is left out of every price.
4. **An item's price** is the value of everything traded for it against the
   quotes that have a rate, over the number of the item traded against
   them: for each such market, the units of the quote traded times the
   quote's rate, summed, over the units of the item traded, summed. The
   three markets are pooled by volume, never one picked alone. A market
   between the item and anything but a quote is not read.
5. **Not used**: `lowest_ratio` and `highest_ratio` are extremes of the
   hour, not prices; `lowest_stock` and `highest_stock` say nothing about
   a price. None of them enters a price.

Why pool: **measured**, a Divine Orb traded at about 243 Exalted Orbs and a
Chaos Orb at about 11.8. The quotes disagree about the same item: over the
329 items with both a traded Exalted Orb market and a traded Divine Orb
market, the price the Divine Orb market implies was a median of about 2.1
times the Exalted Orb one (quartiles about 1.3 and 4.7). Picking one quote
would pick one of those answers; pooling by volume weighs each by how much
actually traded, and the number traded is shown beside the price.

### What has no price

**our rule**: no volume, no price. A price is never zero and never free.
An item has no price, with the reason named, when:

- the league traded nothing in the hour (no market of it has volume):
  then nothing has a price, the Exalted Orb included, and the app says
  the league had no trades that hour (`league-not-traded`);
- no market of the league pairs it with a quote (`no-market`);
- its markets with the quotes are listed but none has volume
  (`no-volume`);
- it traded only against a quote that has no rate (`no-rate`).

A Chaos or Divine Orb without a rate has no price for the same reasons
(`no-market` or `no-volume` of its market with the Exalted Orb).

### Thinly traded

Beside each price the number of the item traded is shown: the units its
price is built from (for the Chaos and Divine Orb, the units traded in
their market with the Exalted Orb; the Exalted Orb has none). **our rule**
(the planner's default): an item with fewer than 10 traded in the hour is
marked **thinly traded**. The mark changes no number; it says the price
rests on few trades. **measured**: 57 of the 663 items that traded against
a quote in the capture (the three quotes not counted) were thinly traded.

## What a step and a route cost

All **our rule**, built on the slot spec's expected uses.

- **A use** spends each catalogue item its state names as many times as the
  state says: once each for the currency, an omen (once per use of its
  currency) and a bone (once per desecration). The one item a use spends
  several of is a catalyst: a Catalysing slam spends the average number that
  brings the item from 0% to 20% quality (the slot spec's "Catalysing
  Exaltation in state order"), so 16.8 of them beside one orb and one omen at
  item level 82. An average need not be a whole number, and it is multiplied
  by the price like any other count. The reveal at the
  Well of Souls names no catalogue item and spends nothing (the slot
  spec's and `blueprints.md`'s `reveal`); an omen used with it is counted.
- **A step's cost** is, for each currency it spends, its expected uses on an
  attempt that reaches it (the step's average tries times the number one
  use spends) times its price, summed. A step that spends a currency with
  no price shows no number: it names that currency instead.
- **A route's cost for one attempt** is, for each currency in the route's
  expected uses over one attempt, the expected uses times its price,
  summed. An attempt ends at done or failed, as in the slot spec.
- Numbers are kept unrounded; the app rounds only to show them: a cost as
  § "The cost as one carried amount" says, the uses and the breakdown in the
  tries' form of `ui-design.md`.

### The cost per finished item and the base price

- **The base price** is a number the player types, in Exalted Orbs, from 0
  up: what the base item cost. It is kept for the craft in memory and
  never saved, and it is the only price that is typed. Empty means no base
  price.
- **The cost per finished item** is the attempt's cost plus the base price,
  over the route's chance: a failed attempt is counted as starting again
  on a like item, bought at the same price, the slot spec's assumption.
  With the base price empty it is the attempt's cost over the chance, and
  the line says it leaves the base out.
- It is shown only when the route's chance is known and below certain. On a
  certain route it equals the attempt's cost plus the base price and is
  not shown on its own line. A route that never finishes (chance 0) and a
  route whose chance is unknown have no cost per finished item.

### What a partial total leaves out and names

- **A currency with no price** is left out of the total and named, with its
  expected uses. When every currency the route spends lacks a price, there
  is no number at all, only the names.
- **An unknown step**: a route that can reach a step whose odds are unknown
  gives the total up to the first time the route reaches that step (the
  slot spec's partial total) and names the step. It has no chance and so
  no cost per finished item.
- **A label**: a total built on a chance labelled an estimate, or on
  poe2db's weights (from before 1.0, or of a class that came with 1.0) or
  the simulator's, says so in the chance's own words. The cost carries the
  route's label and nothing weaker or stronger.
- A total that leaves nothing out and has no unknown step is **complete**.

### The cost in three units

All **our rule** (1.0.2; how it is shown, 1.0.5). The route's cost is one
headline total, worked out in Exalted Orbs and over the Chaos and Divine
Orb's prices, with what it counts listed on demand. It is **shown** once,
as the carried amount of the next section, never as the same total in
several units side by side.

- **The basis.** The headline is **per finished item** when the route's
  chance is known, above 0 and below certain: the cost per finished item
  above. Otherwise it is **per attempt**: the attempt's cost (of a route
  with an unknown step, the partial total). A route that never finishes, a
  certain route and a route whose chance is unknown are per attempt.
- **The base price** is counted in the headline whenever one is typed: on
  the per-item basis as above (once per attempt, over the chance), on the
  per-attempt basis once, since every attempt starts on a bought base.
- **No headline** when the attempt has no number (nothing it spends has a
  price, or the route has no total at all).
- **The three units.** The headline in Exalted Orbs is always given, and is
  the number the carried amount is made from. In Chaos Orbs it is the
  Exalted amount over the Chaos Orb's price, in Divine Orbs over the Divine
  Orb's price, each that orb's rate under § "From the answer to a price",
  item 3 (catalogue ids `chaos-orb` and `divine-orb`).
  An orb with no price that hour has no amount: it is left out, with the
  reason its price has none, and the other units still stand.
- **At least.** A headline whose total is not complete (a currency left out
  for want of a price, or an unknown step) is a lower bound and says "at
  least"; the detail names what it leaves out, as § "What a partial total
  leaves out and names" does.
- **The breakdown**, on demand, lists each currency and omen the headline
  counts, in catalogue-id order: its average uses on the headline's basis
  (its expected uses over one attempt, divided by the chance on the
  per-item basis), its price, and its share in Exalted Orbs (uses times
  price). A currency with no expected use, and the reveal at the Well of
  Souls, are not listed. When the base price is counted, its share is
  listed too (the base over the chance on the per-item basis, the base
  itself per attempt). The shares sum to the headline in Exalted Orbs. The
  thinly-traded mark and the weights' sources are part of the detail, not
  the headline.

### The cost as one carried amount

All **our rule** (1.0.5). A cost is shown as one amount carried between the
three orbs, as coins are counted out: `1 Divine, 3 Chaos, 15 Exalted`. This
is only how a cost is written down. What it is (expected uses times price,
unrounded, in Exalted Orbs), its basis and its "at least" are the sections'
above.

It is worked out from three numbers of one price snapshot: the amount in
Exalted Orbs, unrounded and above 0, and the Chaos Orb's and the Divine
Orb's prices in Exalted Orbs, each of which may be absent (no price that
hour).

1. **Which orbs have a part.** The Exalted Orb always. The Chaos Orb when it
   has a price above 1. The Divine Orb when it has a price above that of the
   orb below it: the Chaos Orb's price when the Chaos Orb has a part, else 1.
   An orb without a part is left out and named with why: it has no price, or
   it is worth no more than the orb below it this hour.
2. **Fill from the top.** As many whole Divine Orbs as the amount holds, then
   as many whole Chaos Orbs as what is left holds; the rest is in Exalted
   Orbs.
3. **Round once, at the bottom.** The Exalted rest is rounded to the nearest
   whole orb, a half up. No part has decimals.
4. **Carry.** No part shows an amount worth one or more of the next orb up.
   When the rounded Exalted part is worth at least one Chaos Orb it becomes
   one more Chaos Orb and no Exalted Orbs. Then, when the Chaos and the
   Exalted part together are worth at least one Divine Orb, they become one
   more Divine Orb and nothing else. Where the Chaos Orb has no part, the
   Exalted part carries straight into the Divine Orb.
5. **Write it.** The parts in the order Divine, Chaos, Exalted, each its
   whole number (a thousands separator past 999) and the orb's first word,
   joined by a comma and a space. A part of zero is left out: `1 Divine` when
   that is the whole amount.
6. **Below one.** An amount whose every part is zero after rounding is
   written `less than 1 Exalted`. An amount of exactly 0 is no cost line and
   has no carried amount: a step that spends nothing shows none.

What is shown is therefore never more than half an Exalted Orb away from the
unrounded amount. Whether an amount holds a whole orb, reaches a half or
carries is read with a tolerance of 1e-9 orbs, so that the last binary digit of
a sum never writes two Chaos Orbs as `1 Chaos, 8 Exalted`.

- **Each amount is rounded on its own**, from its own unrounded number, so
  the step amounts on screen need not add up to the route's.
- **One snapshot.** Every amount of one view is converted with the prices of
  the one hour that view names. A new hour changes them all together.
- **At least** goes in front of the amount, for a total that leaves something
  out. Where the counted part rounds to nothing (rule 6: it is below half an
  Exalted Orb) such a total is written `at least a fraction of 1 Exalted`, not
  `at least less than 1 Exalted`: it is a lower bound of a cost that is not
  known, not a small cost. A full total that rounds to nothing stays `less
  than 1 Exalted`. "At least" is no input of the carried amount: whoever writes
  it in front changes the words. A step that spends a currency with no price
  still shows no amount and names the currency.
- When the league traded nothing that hour nothing has a price, the Exalted
  Orb included: there is no total, and so no carried amount.
- The breakdown and the typed base price stay in Exalted Orbs: they are the
  arithmetic behind the amount.

## Comparing routes

**our rule** (part 1's default 8, extended). Between the two routes of an
unfractured start:

- With *Show average cost* on and a price for every currency of every
  compared route (so every total is complete, which also means every
  route's chance is known), the routes are compared by **cost per finished
  item**, the base price counted when one is typed and left out of both
  when not, and the line says it compares cost. The lower is recommended;
  a tie (within 1e-9 of the larger) recommends nothing, and a route that
  never finishes is never recommended.
- Otherwise, as before this workorder: by expected currency uses per
  finished craft (the slot model's `recommend`), and the currencies whose
  missing price kept the comparison on uses are named.
- With the switch off nothing about the comparison changes.

**Among the plans of one route** (1.0.7; the slot spec's "Catalysing
Exaltation in state order", "The choice"): the plan without a Catalysing slam
and the plan with each of the three orb grades are compared by cost per
finished item too, the base price counted when one is typed. The plan without
one is kept unless it is fully priced and another, fully priced as well, is
lower by more than the tie's 1e-9; between two grades that tie, the lower
grade is taken. There is no comparison by uses here: a stack of catalysts
against one orb is no measure of which is dearer. The routes above are then
compared each in the plan it took.

## The case files

The three files live in
`apps/crafting-helper/crates/ch-engine/tests/items/cost/`, with a README
saying what each kind of case is. Each is `{spec, about, cases}`
(`price-cases.json` also has `quotes`), and each case has an `id`, a
`kind`, an `about`, its input and `expect`, the output the model computes
(`py -3 -m tools.crafting_helper.cost_model show`). `check` holds all three
files against the model; an expectation is never edited to match the model
or the engine: a difference is a spec or model defect. Numbers agree within
1e-9.

- **`price-cases.json`**: `quotes` names the feed ids of the three quote
  currencies. A case gives the league asked for, the item ids asked about
  and a hand-written answer of a few markets. `expect` gives the number of
  the league's markets, how many traded, the Chaos and Divine Orb's rates
  (null without one), and per item its price (null with the reason), the
  number traded and the thin mark. The kinds: `pooled`, `one-quote`,
  `quote-without-rate`, `zero-volume`, `other-league`, `private-league`,
  `thin`, `no-market-in-league`.
- **`cost-cases.json`**: a case names chains of the slot spec's
  `route-chance.json` by id, gives prices written for the case by
  catalogue id (an id left out has no price), an optional base price, and
  whether its routes are compared. `expect` gives per route the attempt's
  cost, whether it is complete, the missing currencies with their uses, the
  unknown step, the label, the chance, whether the route is certain, the
  cost per finished item and whether the base was counted, and per state
  whose odds are known its step's cost and missing currencies; for a case
  that compares, the comparison. A case with `units` true also gives per
  route its headline in three units (§ "The cost in three units"): the
  basis, the amounts in Exalted, Chaos and Divine Orbs (null for an orb
  with no price), whether it is "at least", the breakdown and the base's
  share. The kinds: `all-priced`,
  `missing-price`, `unknown-step`, `certain-route`, `with-base-price`,
  `no-base-price`, `compare-by-cost`, `compare-falls-back-to-uses`,
  `three-units`, `unit-without-price`.
- **`carry-cases.json`**: a case gives an amount in Exalted Orbs and the
  Chaos and the Divine Orb's prices (null without one). `expect` gives the
  carried amount (§ "The cost as one carried amount"): each orb's part (null
  for an orb without one), the text, and the orbs left out with why
  (`no-price`, or `not-above`: worth no more than the orb below it). The
  kinds: `filled`, `zero-part`, `rounded`, `carried`, `below-one`,
  `left-out`.

No answer in these files is a real hour, and no price in them is a market
price.

**Checked by simulation** (the model only): for every route of
`cost-cases.json`, a walk of the chain with the slot spec's seed (20261217)
and 20,000 tries spends each currency at its price, try by try, ends an
attempt at done, failed or an unknown step, and counts finished items. The
closed form's cost of an attempt, chance and cost per finished item must
lie within four standard errors of the walk's. A test also gives the
closed form a deliberately wrong price and sees the check fail.

## What the model cannot show

- **Whether an hour's volumes are a fair price is a judgement, not a
  fact.** One hour may be thin, moved by one trader, or out of step with the
  next; the thin mark and the number traded show how much the price rests
  on, not whether it is right.
- What a player will actually pay: the exchange's order book at the moment
  of buying, and prices in another league or hour, are not in the answer.
- Whether the item ids the app maps to its catalogue are the right ones:
  that rests on `price-ids.json` and its sources, not on this model.
- Which hour the app asks for and when it is ready: the app's request rule
  (`docs/crafting-helper/price-feed-research.md`), not a price rule.
- Anything about the odds: the chance and the expected uses are the slot
  spec's, and a cost is only as good as the chance it rests on, whose
  label it carries.
