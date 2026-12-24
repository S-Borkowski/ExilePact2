//! What a step and a route cost (docs/models/crafting-cost-spec.md, "What a
//! step and a route cost" and "Comparing routes"): expected uses times
//! price, in Exalted Orbs, from prices the caller gives by catalogue id. The
//! cost model (`tools/crafting_helper/cost_model.py`) is the twin of this
//! module, and `tests/items/cost/cost-cases.json` and `carry-cases.json` pin
//! both.
//!
//! Pure: no price is read here, none is typed but the base price, and an
//! unknown never becomes a number. A currency with no price is left out of
//! a total and named with its expected uses, never counted as zero; a route
//! with an unknown step gives the total up to it and names it. The headline
//! ([`three_units`]) is that total per finished item (or per attempt) in
//! Exalted Orbs and over the Chaos and Divine Orb's prices, with its
//! per-currency breakdown; an orb without a price is left out. An amount is
//! shown as one amount carried between the three orbs ([`carried`]), the only
//! place a cost is rounded. Routes are compared by cost per finished item
//! only when every currency of every compared route has a price; otherwise
//! by expected uses, as [`chain::recommend`] does, and the comparison says
//! which.

use std::collections::BTreeMap;
use std::fmt;

use ch_blueprint::catalogue::Effect;
use ch_blueprint::Goal;

use crate::chain::{self, ChanceLabel, Recommendation, TOLERANCE};
use crate::route::{RouteChance, StepView, UnknownStep};

/// Uses that name no crafting item and spend nothing: the reveal at the
/// Well of Souls (an omen used with it is counted). The Forgemaster's
/// Bench is no use at all ([`BENCH_NOT_COUNTED`]).
pub const NOT_ITEMS: &[&str] = &["reveal"];

/// What a cost line says of a route that ends at the Forgemaster's Bench
/// ([`forges`]): nothing is counted for it.
pub const BENCH_NOT_COUNTED: &str = "The Forgemaster's Bench is not counted: whether it charges \
     anything is not established.";

/// Whether a step of the route, in any outcome of a split, is the
/// Forgemaster's Bench, so that its cost line carries
/// [`BENCH_NOT_COUNTED`].
pub fn forges(steps: &[StepView]) -> bool {
    steps
        .iter()
        .any(|s| s.goal == Goal::Forge || s.outcomes.iter().any(|o| forges(&o.steps)))
}

/// The largest base price taken, in Exalted Orbs (our bound: far above any
/// base a crafter buys, small enough that a typo is refused).
pub const MAX_BASE_PRICE: f64 = 10_000_000.0;

/// A price or a base price that is not one: an error, never a number.
#[derive(Debug, Clone, PartialEq)]
pub enum CostError {
    /// A price that is not a positive finite number: no volume is no
    /// price, never zero.
    BadPrice { item: String, price: f64 },
    /// A base price that is not a finite number from 0 to
    /// [`MAX_BASE_PRICE`].
    BadBase { price: f64 },
}

impl fmt::Display for CostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CostError::BadPrice { item, price } => {
                write!(f, "the price of {item} is {price}, not a positive number")
            }
            CostError::BadBase { price } => write!(
                f,
                "the base price is {price}, not a number of Exalted Orbs from 0 to {MAX_BASE_PRICE}"
            ),
        }
    }
}

/// Prices in Exalted Orbs by catalogue id, each a positive finite number.
/// An id that is absent has no price.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PriceBook {
    prices: BTreeMap<String, f64>,
}

impl PriceBook {
    /// Refuses the whole book when one price is not a positive finite
    /// number.
    pub fn new(prices: BTreeMap<String, f64>) -> Result<PriceBook, CostError> {
        if let Some((item, &price)) = prices.iter().find(|(_, p)| !(p.is_finite() && **p > 0.0)) {
            return Err(CostError::BadPrice {
                item: item.clone(),
                price,
            });
        }
        Ok(PriceBook { prices })
    }

    /// The price of `item`, when it has one.
    pub fn get(&self, item: &str) -> Option<f64> {
        self.prices.get(item).copied()
    }
}

/// The base price the player typed: a finite number of Exalted Orbs from 0
/// (a price) to [`MAX_BASE_PRICE`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BasePrice(f64);

impl BasePrice {
    pub fn new(price: f64) -> Result<BasePrice, CostError> {
        if price.is_finite() && (0.0..=MAX_BASE_PRICE).contains(&price) {
            Ok(BasePrice(price))
        } else {
            Err(CostError::BadBase { price })
        }
    }

    pub fn value(self) -> f64 {
        self.0
    }
}

/// A currency left out of a total for want of a price, with its expected
/// uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Unpriced {
    pub id: String,
    pub uses: f64,
}

/// What some expected uses cost: the sum over the currencies with a price
/// (`None` when something is spent and none of it has one), and the ones
/// left out, by id.
#[derive(Debug, Clone, PartialEq)]
pub struct Spend {
    pub cost: Option<f64>,
    pub missing: Vec<Unpriced>,
}

/// Expected uses times price, summed over the currencies with a price; the
/// rest named with their uses. A use in [`NOT_ITEMS`] spends nothing.
pub fn spend(uses: &BTreeMap<String, f64>, prices: &PriceBook) -> Spend {
    let mut cost = 0.0;
    let mut priced = 0;
    let mut missing = Vec::new();
    for (id, &n) in uses {
        if NOT_ITEMS.contains(&id.as_str()) {
            continue;
        }
        match prices.get(id) {
            Some(p) => {
                cost += n * p;
                priced += 1;
            }
            None => missing.push(Unpriced {
                id: id.clone(),
                uses: n,
            }),
        }
    }
    Spend {
        cost: (missing.is_empty() || priced > 0).then_some(cost),
        missing,
    }
}

/// What a step costs on an attempt that reaches it: from its expected uses
/// (`StepView::expected_uses`). A step that spends a currency with no price
/// has no number; it names those currencies instead.
#[derive(Debug, Clone, PartialEq)]
pub struct StepCost {
    pub cost: Option<f64>,
    pub missing: Vec<Unpriced>,
}

pub fn step_cost(expected_uses: &BTreeMap<String, f64>, prices: &PriceBook) -> StepCost {
    let s = spend(expected_uses, prices);
    StepCost {
        cost: if s.missing.is_empty() { s.cost } else { None },
        missing: s.missing,
    }
}

/// The least one finished item can cost along `steps` (a route's
/// projection, the steps it takes if each one hits): one pass down the hit
/// path, every step landing on its first use, so each step's currency and
/// omens once, with the catalysts it takes on average (what one use spends in
/// the route chance's chain) and a
/// manual step and the Forgemaster's Bench nothing. No miss, retry, fallback or restart is in it. At a
/// split removal the pass goes on along the outcome whose own pass costs
/// least (fewer currencies left out first, then the lower priced total);
/// an outcome that cannot finish is never taken, and `None` when no
/// outcome of a split can. Priced as [`spend`]: a currency with no price is
/// named with its uses.
pub fn least_spend(steps: &[StepView], prices: &PriceBook) -> Option<Spend> {
    least_uses(steps, prices).map(|uses| spend(&uses, prices))
}

/// The uses of [`least_spend`]'s pass.
fn least_uses(steps: &[StepView], prices: &PriceBook) -> Option<BTreeMap<String, f64>> {
    let mut uses = BTreeMap::new();
    for s in steps {
        if let Some(a) = s.action.as_ref() {
            if s.goal != Goal::Manual && !matches!(a.effect, Effect::Manual | Effect::Forge) {
                for id in std::iter::once(&a.uses).chain(&a.omens) {
                    *uses.entry(id.clone()).or_insert(0.0) += 1.0;
                }
                if let Some(c) = &a.catalyst {
                    *uses.entry(c.id.to_string()).or_insert(0.0) += c.count;
                }
            }
        }
        if !s.outcomes.is_empty() {
            let best = s
                .outcomes
                .iter()
                .filter(|o| o.rejected.is_none())
                .filter_map(|o| least_uses(&o.steps, prices))
                .min_by(|a, b| {
                    let (x, y) = (spend(a, prices), spend(b, prices));
                    x.missing
                        .len()
                        .cmp(&y.missing.len())
                        .then(x.cost.unwrap_or(0.0).total_cmp(&y.cost.unwrap_or(0.0)))
                })?;
            for (id, n) in best {
                *uses.entry(id).or_insert(0.0) += n;
            }
            // A split removal is the last step of its list.
            break;
        }
    }
    Some(uses)
}

/// What one attempt of a route costs, and a finished item.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteCost {
    /// The spend of one attempt over the currencies with a price; of a
    /// route with an unknown step, the spend up to the first time the route
    /// reaches it. `None` when nothing it spends has a price, or with no
    /// total at all.
    pub attempt: Option<f64>,
    /// Nothing left out, no unknown step.
    pub complete: bool,
    pub missing: Vec<Unpriced>,
    /// The unknown step the partial total stops at.
    pub unknown: Option<UnknownStep>,
    /// The route chance's label: the cost carries it, nothing weaker or
    /// stronger.
    pub label: Option<ChanceLabel>,
    pub chance: Option<f64>,
    /// The route always finishes: no per-item line of its own.
    pub certain: bool,
    /// The attempt's cost plus the base price, over the chance; `None`
    /// while the chance is unknown or 0, or the attempt has no number.
    pub per_item: Option<f64>,
    /// A base price was counted in `per_item`.
    pub base_counted: bool,
}

/// The cost of a route from its chance ([`RouteChance`]): the attempt over
/// its expected uses (or its partial total), and per finished item the
/// attempt plus `base` over the chance, a failed attempt counted as
/// starting again on a like item bought at the same price.
pub fn route_cost(chance: &RouteChance, prices: &PriceBook, base: Option<BasePrice>) -> RouteCost {
    let totals = chance.uses.as_ref().or(chance.partial.as_ref());
    let (attempt, missing) = match totals {
        Some(t) => {
            let s = spend(t, prices);
            (s.cost, s.missing)
        }
        None => (None, Vec::new()),
    };
    let p = chance.chance;
    let per_item = match (attempt, p) {
        (Some(a), Some(p)) if p > TOLERANCE => Some((a + base.map_or(0.0, BasePrice::value)) / p),
        _ => None,
    };
    RouteCost {
        attempt,
        complete: chance.unknown.is_none() && missing.is_empty() && attempt.is_some(),
        missing,
        unknown: chance.unknown.clone(),
        label: chance.label,
        chance: p,
        certain: p.is_some_and(|p| p >= 1.0 - TOLERANCE),
        per_item,
        base_counted: base.is_some() && per_item.is_some(),
    }
}

/// The catalogue ids whose prices (their rates in Exalted Orbs) turn a
/// cost into Chaos and Divine Orbs (spec § "The cost in three units").
pub const CHAOS_ORB: &str = "chaos-orb";
pub const DIVINE_ORB: &str = "divine-orb";
/// The catalogue id of the unit itself, whose price is 1.
pub const EXALTED_ORB: &str = "exalted-orb";

/// What a headline cost is counted over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Per {
    /// One finished item: the chance known, above 0 and below certain.
    Item,
    /// One attempt: a certain route, one that never finishes, or one whose
    /// chance is unknown (then the partial total).
    Attempt,
}

/// One currency or omen a headline counts.
#[derive(Debug, Clone, PartialEq)]
pub struct Share {
    pub id: String,
    /// Its average uses on the headline's basis.
    pub uses: f64,
    pub price: f64,
    /// `uses` times `price`, in Exalted Orbs.
    pub share: f64,
}

/// A route's headline cost in three units, with its breakdown ([`three_units`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Units {
    pub per: Per,
    /// In Exalted Orbs, always.
    pub exalted: f64,
    /// Over the Chaos Orb's price; `None` when it has none that hour.
    pub chaos: Option<f64>,
    /// Over the Divine Orb's price; `None` when it has none that hour.
    pub divine: Option<f64>,
    /// The total is not complete (a currency left out, an unknown step):
    /// a lower bound.
    pub at_least: bool,
    /// Each priced currency with expected uses, by id; the reveal is not
    /// one.
    pub breakdown: Vec<Share>,
    /// The typed base price's share, when one is typed.
    pub base: Option<f64>,
}

/// The route's headline cost (spec § "The cost in three units"): per
/// finished item when the chance is known, above 0 and below certain, else
/// per attempt with a typed base counted once; in Exalted Orbs, and over
/// the Chaos and Divine Orb's prices where they have one. The breakdown's
/// shares and the base's sum to the Exalted amount. `None` when the
/// attempt has no number.
pub fn three_units(chance: &RouteChance, prices: &PriceBook, base: Option<BasePrice>) -> Option<Units> {
    let cost = route_cost(chance, prices, base);
    let attempt = cost.attempt?;
    let per_item = cost.per_item.filter(|_| !cost.certain);
    let (per, over, exalted) = match (per_item, cost.chance) {
        (Some(x), Some(p)) => (Per::Item, p, x),
        _ => (
            Per::Attempt,
            1.0,
            attempt + base.map_or(0.0, BasePrice::value),
        ),
    };
    let totals = chance.uses.as_ref().or(chance.partial.as_ref());
    let breakdown = totals
        .into_iter()
        .flatten()
        .filter(|(id, &n)| n > 0.0 && !NOT_ITEMS.contains(&id.as_str()))
        .filter_map(|(id, &n)| {
            let price = prices.get(id)?;
            let uses = n / over;
            Some(Share {
                id: id.clone(),
                uses,
                price,
                share: uses * price,
            })
        })
        .collect();
    let unit = |id: &str| prices.get(id).map(|p| exalted / p);
    Some(Units {
        per,
        exalted,
        chaos: unit(CHAOS_ORB),
        divine: unit(DIVINE_ORB),
        at_least: !cost.complete,
        breakdown,
        base: base.map(|b| b.value() / over),
    })
}

/// Why an orb has no part in a [`Carried`] amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPart {
    /// It has no price that hour.
    NoPrice,
    /// It is worth no more than the orb below it: the Chaos Orb than an
    /// Exalted Orb, the Divine Orb than a Chaos Orb (than an Exalted Orb
    /// when the Chaos Orb has no part either).
    NotAbove,
}

/// An orb with no part in a [`Carried`] amount, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftOut {
    /// [`CHAOS_ORB`] or [`DIVINE_ORB`].
    pub id: &'static str,
    pub why: NoPart,
}

/// A cost written as one amount carried between the three orbs
/// ([`carried`]). Its [`Display`](fmt::Display) is the text shown:
/// `1 Divine, 3 Chaos, 15 Exalted`, or `less than 1 Exalted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    /// Whole Divine Orbs; `None` when the orb is left out.
    pub divine: Option<u64>,
    /// Whole Chaos Orbs; `None` when the orb is left out.
    pub chaos: Option<u64>,
    pub exalted: u64,
    /// The orbs with no part, the Chaos Orb before the Divine Orb. An orb
    /// whose part is 0 is not one of them.
    pub left_out: Vec<LeftOut>,
}

impl Carried {
    /// The parts that are shown, by catalogue id, in the order Divine,
    /// Chaos, Exalted: none is 0, and there is none at all for an amount
    /// that rounds to nothing (below half an Exalted Orb).
    pub fn shown(&self) -> Vec<(&'static str, u64)> {
        [
            (DIVINE_ORB, self.divine.unwrap_or(0)),
            (CHAOS_ORB, self.chaos.unwrap_or(0)),
            (EXALTED_ORB, self.exalted),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .collect()
    }
}

impl fmt::Display for Carried {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = self.shown();
        if shown.is_empty() {
            return f.write_str("less than 1 Exalted");
        }
        for (i, (id, n)) in shown.into_iter().enumerate() {
            let word = match id {
                DIVINE_ORB => "Divine",
                CHAOS_ORB => "Chaos",
                _ => "Exalted",
            };
            let sep = if i == 0 { "" } else { ", " };
            write!(f, "{sep}{} {word}", thousands(n))?;
        }
        Ok(())
    }
}

/// A whole number with a thousands separator past 999.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// An unrounded amount in Exalted Orbs as one amount carried between the
/// three orbs (spec § "The cost as one carried amount"), at the Chaos and
/// the Divine Orb's prices of the same hour, `None` for one without:
/// filled from the top in whole orbs, only the Exalted rest rounded, a half
/// up, and then carried, so that no part shows an amount worth one of the
/// next orb up. What it shows is within half an Exalted Orb of the amount.
/// `None` for an amount that is not above 0: that is no cost line.
pub fn carried(exalted: f64, chaos: Option<f64>, divine: Option<f64>) -> Option<Carried> {
    if !(exalted.is_finite() && exalted > 0.0) {
        return None;
    }
    let mut left_out = Vec::new();
    // The orb's price when it has a part; else it is named with why.
    let mut rung = |id, price: Option<f64>, below: f64| {
        let part = price.filter(|p| *p > below);
        if part.is_none() {
            let why = price.map_or(NoPart::NoPrice, |_| NoPart::NotAbove);
            left_out.push(LeftOut { id, why });
        }
        part
    };
    let c = rung(CHAOS_ORB, chaos, 1.0);
    let d = rung(DIVINE_ORB, divine, c.unwrap_or(1.0));

    // The whole orbs in an amount, and what is left: with no part, all of it.
    let fill = |amount: f64, price: Option<f64>| match price {
        Some(p) => {
            let whole = (amount / p + TOLERANCE).floor();
            (whole, (amount - whole * p).max(0.0))
        }
        None => (0.0, amount),
    };
    let (mut divines, rest) = fill(exalted, d);
    let (mut chaoses, rest) = fill(rest, c);
    let mut exalts = (rest + 0.5 + TOLERANCE).floor();
    if c.is_some_and(|c| exalts + TOLERANCE >= c) {
        (chaoses, exalts) = (chaoses + 1.0, 0.0);
    }
    let below_divine = chaoses * c.unwrap_or(0.0) + exalts;
    if d.is_some_and(|d| below_divine + TOLERANCE >= d) {
        (divines, chaoses, exalts) = (divines + 1.0, 0.0, 0.0);
    }
    Some(Carried {
        divine: d.map(|_| divines as u64),
        chaos: c.map(|_| chaoses as u64),
        exalted: exalts as u64,
        left_out,
    })
}

/// What a comparison of routes rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// Cost per finished item: every currency of every route priced.
    Cost,
    /// Expected currency uses per finished craft, as before prices.
    Uses,
}

/// Routes compared by cost or by uses ([`compare`]).
#[derive(Debug, Clone, PartialEq)]
pub struct CostComparison {
    pub basis: Basis,
    pub recommended: Option<String>,
    /// By cost: each route's cost per finished item (`None` for one that
    /// never finishes). Empty by uses.
    pub per_item: BTreeMap<String, Option<f64>>,
    /// By cost: a typed base price is counted in both.
    pub base_counted: bool,
    /// By uses: [`chain::recommend`]'s result, unchanged.
    pub by_uses: Option<Recommendation>,
    /// By uses with prices given: the currencies whose missing price kept
    /// the comparison on uses.
    pub unpriced: Vec<String>,
}

/// Between routes given as `(id, chance)`: by cost per finished item when
/// `prices` is given and every route's total is complete (which means its
/// chance is known), the lower recommended; otherwise by expected uses,
/// exactly as [`chain::recommend`]. `prices` `None` is the switch off. A
/// route that never finishes is never recommended, and a tie recommends
/// nothing.
pub fn compare(
    routes: &[(&str, &RouteChance)],
    prices: Option<&PriceBook>,
    base: Option<BasePrice>,
) -> CostComparison {
    if let Some(book) = prices {
        let costs: Vec<(&str, RouteCost)> = routes
            .iter()
            .map(|(id, c)| (*id, route_cost(c, book, base)))
            .collect();
        if costs.iter().all(|(_, c)| c.complete) {
            let per_item: BTreeMap<String, Option<f64>> = costs
                .iter()
                .map(|(id, c)| (id.to_string(), c.per_item))
                .collect();
            let mut known: Vec<(f64, &str)> = costs
                .iter()
                .filter_map(|(id, c)| c.per_item.map(|v| (v, *id)))
                .collect();
            known.sort_by(|a, b| a.0.total_cmp(&b.0));
            let recommended = match known.as_slice() {
                [(_, only)] => Some(only.to_string()),
                [(low, id), (next, _), ..] if next - low > TOLERANCE * next.max(1.0) => {
                    Some(id.to_string())
                }
                _ => None,
            };
            return CostComparison {
                basis: Basis::Cost,
                recommended,
                per_item,
                base_counted: base.is_some(),
                by_uses: None,
                unpriced: Vec::new(),
            };
        }
        let mut unpriced: Vec<String> = costs
            .iter()
            .flat_map(|(_, c)| c.missing.iter().map(|m| m.id.clone()))
            .collect();
        unpriced.sort();
        unpriced.dedup();
        return by_uses(routes, unpriced);
    }
    by_uses(routes, Vec::new())
}

fn by_uses(routes: &[(&str, &RouteChance)], unpriced: Vec<String>) -> CostComparison {
    let pair: Vec<chain::Compared> = routes
        .iter()
        .map(|(id, c)| (*id, c.chance, c.uses.as_ref()))
        .collect();
    let rec = chain::recommend(&pair);
    CostComparison {
        basis: Basis::Uses,
        recommended: rec.recommended.clone(),
        per_item: BTreeMap::new(),
        base_counted: false,
        by_uses: Some(rec),
        unpriced,
    }
}
