//! The fractured-base comparison: what the same targets would take from a
//! base with one of them already fractured.
//!
//! For each normal-section target of an item with no fractured modifier,
//! the hypothetical base is the item's class, base type, item level and
//! implicit modifiers, made Rare, with one explicit modifier: that target
//! at its floor in force, fractured. It is built as item text and parsed by
//! `ch-item`, so the engine plans it exactly as it plans a grabbed item, and
//! it is refused unless the parse joins that one modifier, fractured, to the
//! target at its floor. The same targets and blocked list are planned on it
//! and the recommended route (or the first) kept. Neither the base's price
//! nor the currency to clear an item down to it is counted anywhere here.
//!
//! A target whose base cannot be built, or that the engine refuses to plan,
//! keeps its reason ([`FracturedBase::refusal`]) instead of being dropped or
//! shown as having no route.
//!
//! The hardest target is the one whose start weight at its floor
//! (`ch_data::start_weight`, the trade panel's "1 in N") is highest; a
//! default weight is never the hardest, and ties go to list order. The note
//! leads with the best route ([`headline`]): the lowest cost per finished
//! item when every routed entry has a full cost, otherwise the highest
//! known route chance; a tie goes to the hardest, then list order.

use ch_data::{low_high, Kind, Section, WeightSource, WeightSources};
use ch_item::{Item, ModKind};

use crate::context::{Ctx, Refusal, Target, TargetInfo};
use crate::engine::Engine;
use crate::route::Route;

/// The name line of the hypothetical Rare base.
const BASE_NAME: &str = "Planned Base";

/// One target's hypothetical fractured base and what the engine plans on
/// it.
#[derive(Debug, Clone)]
pub struct FracturedBase {
    /// The target's position in the list, from 0.
    pub target: usize,
    pub mod_id: String,
    /// The floor in force the fractured modifier is at.
    pub floor: u32,
    /// The start weight at that floor, a 1-in-N add; `None` for a default
    /// or unknown weight.
    pub weight: Option<f64>,
    /// The base, as parsed from its text; `None` when it could not be
    /// built (`refusal` says why).
    pub item: Option<Item>,
    /// The recommended route on it, else the first; `None` when the engine
    /// plans none, or with a `refusal`.
    pub route: Option<Route>,
    /// Why the base could not be built ([`fractured_base_item`]'s `Err`), or
    /// why the engine refused to plan it; `None` otherwise.
    pub refusal: Option<String>,
}

/// Two route scores closer than this are a tie.
const TIE: f64 = 1e-9;

/// The base text for `item` with only `mod_id` at tier `floor`, fractured;
/// `Err` with the reason when the item has no base type or item level,
/// the modifier has no such tier on the variant, or the parse does not
/// give back exactly that one fractured modifier at that tier.
pub fn fractured_base_item(item: &Item, mod_id: &str, floor: u32) -> Result<Item, String> {
    let (data, variant) =
        ch_data::variant_of(item).map_err(|why| format!("the item's base is unknown: {why:?}"))?;
    let base = item
        .base_type
        .as_deref()
        .ok_or("the item text gives no base type")?;
    let level = item
        .item_level
        .as_ref()
        .map(|l| l.value)
        .ok_or("the item text gives no item level")?;
    let m = data
        .find_mod(mod_id)
        .ok_or_else(|| format!("{} has no modifier {mod_id}", data.class))?;
    let tier = m
        .tiers_on(variant)
        .iter()
        .find(|t| t.tier == floor)
        .ok_or_else(|| format!("{mod_id} has no tier {floor} on `{variant}`"))?;

    let mut text = format!(
        "Item Class: {}\nRarity: Rare\n{BASE_NAME}\n{base}\n--------\nItem Level: {level}\n",
        item.class.as_str()
    );
    let implicits: Vec<_> = item
        .modifiers
        .iter()
        .filter(|im| im.kind == ModKind::Implicit && !im.lines.is_empty())
        .collect();
    if !implicits.is_empty() {
        text.push_str("--------\n");
        for im in implicits {
            text.push_str("{ Implicit Modifier }\n");
            for line in &im.lines {
                text.push_str(&line.text);
                text.push('\n');
            }
        }
    }
    let side = match m.kind {
        Kind::Prefix => "Prefix",
        Kind::Suffix => "Suffix",
    };
    text.push_str(&format!(
        "--------\n{{ Fractured {side} Modifier \"{}\" (Tier: {floor}) }}\n",
        tier.name
    ));
    // Each `#` takes the low end of its range, in order across the lines.
    let mut values = tier.values.iter().map(|v| low_high(*v).0);
    for line in &m.lines {
        let mut out = String::new();
        for (i, part) in line.split('#').enumerate() {
            if i > 0 {
                let v = values
                    .next()
                    .ok_or_else(|| format!("{mod_id} tier {floor}: fewer values than `#`"))?;
                out.push_str(&v.to_string());
            }
            out.push_str(part);
        }
        text.push_str(&out);
        text.push_str(" (fractured)\n");
    }

    let parsed = ch_item::parse(&text).map_err(|e| format!("the base text does not parse: {e}"))?;
    let join = ch_data::join(&parsed);
    match join.mods.as_slice() {
        [one] if one.fractured
            && one
                .matched()
                .is_some_and(|f| f.mod_id == mod_id && f.tier == floor) =>
        {
            Ok(parsed)
        }
        _ => Err(format!(
            "the base text did not give back one fractured {mod_id} at tier {floor}"
        )),
    }
}

/// The hardest of `bases`: the highest known start weight, the first on a
/// tie; `None` when no base has a known weight.
pub fn hardest(bases: &[FracturedBase]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, b) in bases.iter().enumerate() {
        if let Some(w) = b.weight {
            if best.is_none_or(|(_, bw)| w > bw) {
                best = Some((i, w));
            }
        }
    }
    best.map(|(i, _)| i)
}

/// The entry the fractured-base note leads with: the best route. With
/// `cost` (the cost per finished item, `None` when it has no full number)
/// known for every entry with a route, the lowest; otherwise the highest
/// known route chance. Within [`TIE`], the hardest by start weight
/// ([`hardest`]'s rule), then list order. An entry with no route or a
/// refusal never leads; `None` when no entry has a route.
pub fn headline(bases: &[FracturedBase], cost: impl Fn(&FracturedBase) -> Option<f64>) -> Option<usize> {
    let routed: Vec<usize> = bases
        .iter()
        .enumerate()
        .filter(|(_, b)| b.route.is_some() && b.refusal.is_none())
        .map(|(i, _)| i)
        .collect();
    let costs: Vec<Option<f64>> = routed.iter().map(|&i| cost(&bases[i])).collect();
    let by_cost = !costs.is_empty() && costs.iter().all(Option::is_some);
    // Lower is better: the cost, or the chance negated.
    let score = |k: usize| -> Option<f64> {
        if by_cost {
            costs[k]
        } else {
            bases[routed[k]]
                .route
                .as_ref()
                .and_then(|r| r.chance.chance)
                .map(|c| -c)
        }
    };
    let mut best: Option<usize> = None;
    for k in 0..routed.len() {
        let Some(b) = best else {
            best = Some(k);
            continue;
        };
        let better = match (score(k), score(b)) {
            (Some(x), Some(y)) if x < y - TIE => true,
            (Some(x), Some(y)) if (x - y).abs() <= TIE => harder(&bases[routed[k]], &bases[routed[b]]),
            (Some(_), None) => true,
            (None, None) => harder(&bases[routed[k]], &bases[routed[b]]),
            _ => false,
        };
        if better {
            best = Some(k);
        }
    }
    best.map(|k| routed[k])
}

/// `a` is harder than `b`: a known start weight above `b`'s (a default or
/// unknown weight is never harder).
fn harder(a: &FracturedBase, b: &FracturedBase) -> bool {
    match (a.weight, b.weight) {
        (Some(x), Some(y)) => x > y,
        (Some(_), None) => true,
        _ => false,
    }
}

/// A target's start weight at its floor in force, a 1-in-N add (higher is
/// harder); `None` for a default or unknown weight, which is never harder.
/// The rule [`hardest`] and the windfall ([`crate::Windfall`]) both read.
pub(crate) fn known_weight(ctx: &Ctx, info: &TargetInfo) -> Option<f64> {
    known_start(ctx, info).map(|(weight, _)| weight)
}

/// [`known_weight`] with the sources of the weights it counts (its odds'
/// `WeightSources`), for a reader that names them.
pub(crate) fn known_start(ctx: &Ctx, info: &TargetInfo) -> Option<(f64, WeightSources)> {
    ch_data::start_weight(
        ctx.data,
        ctx.variant,
        Some(ctx.item_level),
        &info.mod_id,
        Some(info.floor),
    )
    .ok()
    .filter(|w| w.source != WeightSource::Default && w.weight.is_finite())
    .map(|w| (w.weight, w.odds.weights().cloned().unwrap_or_default()))
}

/// How a fractured base is built: [`fractured_base_item`]'s shape. A test
/// hands [`Engine::fractured_bases_with`] another to see a base that cannot
/// be built, or that the engine refuses, kept with its reason.
pub type BaseBuilder = fn(&Item, &str, u32) -> Result<Item, String>;

impl Engine {
    /// One [`FracturedBase`] per normal-section target, in target order;
    /// empty when the item has a fractured modifier. Refuses what
    /// [`Engine::plan`] refuses. A target whose base cannot be built, or
    /// whose base the engine refuses, is kept with its reason.
    pub fn fractured_bases(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
    ) -> Result<Vec<FracturedBase>, Refusal> {
        self.fractured_bases_with(item, targets, blocked, fractured_base_item)
    }

    /// [`Engine::fractured_bases`] with each base built by `build`.
    pub fn fractured_bases_with(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        build: BaseBuilder,
    ) -> Result<Vec<FracturedBase>, Refusal> {
        let ctx = Ctx::new(item, targets, blocked, self.conflicts())?;
        if item.has_fractured() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for (t, info) in ctx.targets.iter().enumerate() {
            if info.section != Section::Normal {
                continue;
            }
            let weight = known_weight(&ctx, info);
            let (base, route, refusal) = match build(item, &info.mod_id, info.floor) {
                Err(why) => (None, None, Some(why)),
                Ok(base) => match self.plan(&base, targets, blocked) {
                    Err(why) => (Some(base), None, Some(why.to_string())),
                    Ok(plan) => {
                        let recommended = plan
                            .routes
                            .iter()
                            .find_map(|r| r.recommendation.as_ref()?.recommended.clone());
                        let pick = recommended
                            .and_then(|id| plan.routes.iter().position(|r| r.blueprint == id))
                            .unwrap_or(0);
                        (Some(base), plan.routes.into_iter().nth(pick), None)
                    }
                },
            };
            out.push(FracturedBase {
                target: t,
                mod_id: info.mod_id.clone(),
                floor: info.floor,
                weight,
                item: base,
                route,
                refusal,
            });
        }
        Ok(out)
    }
}
