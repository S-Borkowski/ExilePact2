//! Catalysts and Omen of Catalysing Exaltation
//! (docs/models/crafting-slots-spec.md, "Catalysing Exaltation in state
//! order"): which catalyst a slam uses, how many of them one use spends, and
//! the choice, by price, between a route's plan with such slams and without.
//!
//! Every number is Craft of Exile 2's, not measured in game
//! (`catalysing-favour`, `catalyst-quality-per-use`,
//! `catalysing-with-side-omen`).

use ch_blueprint::catalogue::{self, Entry, ItemGroup, OmenChange};
use ch_blueprint::Action;
use ch_item::Item;
use serde::{Deserialize, Serialize};

use crate::context::{Ctx, Refusal, State, Switches, Target};
use crate::chain::TOLERANCE;
use crate::cost::{route_cost, BasePrice, PriceBook, RouteCost};
use crate::engine::Engine;
use crate::odds::{add_chance_favoured, add_sides, has_omen_change};
use crate::route::{ChosenAction, Plan, Route};

/// The omen that spends an item's catalyst quality on one Exalted Orb.
pub const CATALYSING_OMEN: &str = "omen-of-catalysing-exaltation";
/// How many times a modifier with the catalyst's tag weighs at 20% quality
/// (`catalysing-favour`).
pub const CATALYST_FAVOUR: u32 = 5;
/// The quality every such slam is made at.
pub const CATALYST_QUALITY: u32 = 20;
/// The classes a state-ordered route uses catalysts on.
const CLASSES: &[&str] = &["Amulets", "Rings"];
const JEWELS: &str = "Jewels";

/// Each catalyst's modifier tag, a Refined one's id without its `refined-`.
const TAGS: &[(&str, &str)] = &[
    ("flesh-catalyst", "life"),
    ("neural-catalyst", "mana"),
    ("carapace-catalyst", "defences"),
    ("uul-netols-catalyst", "physical"),
    ("xophs-catalyst", "fire"),
    ("tuls-catalyst", "cold"),
    ("eshs-catalyst", "lightning"),
    ("chayulas-catalyst", "chaos"),
    ("reaver-catalyst", "attack"),
    ("sibilant-catalyst", "caster"),
    ("skittering-catalyst", "speed"),
    ("adaptive-catalyst", "attribute"),
    ("necrotic-catalyst", "minion"),
];

/// The average number of catalysts from 0% to 20% quality, by the item level
/// it was counted at (`catalyst-quality-per-use`).
const COUNTS: &[(u32, f64)] = &[
    (1, 1.0),
    (20, 2.0),
    (40, 3.0),
    (60, 7.0),
    (75, 10.0),
    (82, 16.8),
    (100, 16.9),
];

/// The orb a craft's Catalysing slams are made with: the switch
/// [`Switches::catalysing`], written as the orb's catalogue id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExaltGrade {
    #[serde(rename = "exalted-orb")]
    Plain,
    #[serde(rename = "greater-exalted-orb")]
    Greater,
    #[serde(rename = "perfect-exalted-orb")]
    Perfect,
}

impl ExaltGrade {
    /// Lowest first: the order a tie between two is settled in.
    pub const ALL: [ExaltGrade; 3] = [Self::Plain, Self::Greater, Self::Perfect];

    /// The orb's catalogue id.
    pub const fn orb(self) -> &'static str {
        match self {
            Self::Plain => "exalted-orb",
            Self::Greater => "greater-exalted-orb",
            Self::Perfect => "perfect-exalted-orb",
        }
    }
}

/// The catalysts one Catalysing slam uses first
/// ([`ChosenAction::catalyst`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CatalystUse {
    /// The catalyst's catalogue id.
    pub id: &'static str,
    pub name: &'static str,
    /// The modifier tag its quality favours.
    pub tag: &'static str,
    /// The quality the item is brought to, in percent.
    pub quality: u32,
    /// How many that takes on average from 0%, at `counted_level`.
    pub count: f64,
    /// The item level `count` was counted at.
    pub counted_level: u32,
    /// The item's own level. Where it is not `counted_level`, the count at
    /// the item's level is not known.
    pub item_level: u32,
}

impl CatalystUse {
    /// `16.8 on average`, the average as the simulator gave it.
    pub fn average(&self) -> String {
        let count = format!("{:.1}", self.count);
        format!("{} on average", count.strip_suffix(".0").unwrap_or(&count))
    }

    /// Which item level the average was counted at, where it is not the
    /// item's own.
    pub fn counted_elsewhere(&self) -> Option<String> {
        (self.counted_level != self.item_level).then(|| {
            format!(
                "counted at item level {}, not at this item's {}",
                self.counted_level, self.item_level
            )
        })
    }
}

/// The average number of catalysts from 0% to 20% quality at `item_level`,
/// and the level it was counted at: the lowest counted one not below it, or
/// the last one. Nothing is interpolated.
pub fn catalyst_count(item_level: u32) -> (f64, u32) {
    let (level, count) = COUNTS
        .iter()
        .find(|(level, _)| *level >= item_level)
        .unwrap_or(&COUNTS[COUNTS.len() - 1]);
    (*count, *level)
}

/// The modifier tag a catalyst's quality favours; `None` for any other id.
pub fn catalyst_tag(id: &str) -> Option<&'static str> {
    let plain = id.strip_prefix("refined-").unwrap_or(id);
    TAGS.iter().find(|(c, _)| *c == plain).map(|(_, tag)| *tag)
}

/// The unblocked catalysts for the item's class, in catalogue order; none on
/// a jewel, whose modifiers have no weight a favour could count on.
fn usable<'c>(ctx: &'c Ctx) -> impl Iterator<Item = (&'static Entry, &'static str)> + 'c {
    let group = ItemGroup::of_class(&ctx.data.class);
    let takes = CLASSES.contains(&ctx.data.class.as_str());
    catalogue::CATALOGUE
        .iter()
        .filter(move |e| takes && group.is_some_and(|g| e.groups.contains(&g)))
        .filter(|e| !ctx.is_blocked(e.id))
        .filter_map(|e| catalyst_tag(e.id).map(|tag| (e, tag)))
}

/// Whether target `t`'s modifier has `tag`.
fn has_tag(ctx: &Ctx, t: usize, tag: &str) -> bool {
    ctx.data
        .find_mod(&ctx.targets[t].mod_id)
        .is_some_and(|m| m.tags.iter().any(|x| x == tag))
}

/// The catalyst that gives one add of `action` the highest chance to place
/// one of `aims`, the first in catalogue order on a tie. `None` where no
/// usable catalyst has the tag of an aim the add can place, or the chance is
/// not known.
fn best(ctx: &Ctx, st: &State, action: &ChosenAction, aims: &[usize]) -> Option<CatalystUse> {
    let sides = add_sides(ctx, st, action);
    let aims: Vec<usize> = aims
        .iter()
        .copied()
        .filter(|&t| sides.contains(&ctx.targets[t].side))
        .collect();
    let mut best: Option<(f64, &'static Entry, &'static str)> = None;
    for (entry, tag) in usable(ctx) {
        if !aims.iter().any(|&t| has_tag(ctx, t, tag)) {
            continue;
        }
        let level = action.min_modifier_level;
        let chance = add_chance_favoured(ctx, st, &aims, &sides, level, Some(tag)).percent()?;
        if best.is_none_or(|(b, _, _)| chance > b + TOLERANCE) {
            best = Some((chance, entry, tag));
        }
    }
    let (_, entry, tag) = best?;
    let (count, counted_level) = catalyst_count(ctx.item_level);
    Some(CatalystUse {
        id: entry.id,
        name: entry.name,
        tag,
        quality: CATALYST_QUALITY,
        count,
        counted_level,
        item_level: ctx.item_level,
    })
}

/// Whether a blueprint's alternative is a Catalysing slam.
pub(crate) fn is_slam(action: &Action) -> bool {
    action.omens.iter().any(|o| o.get_ref() == CATALYSING_OMEN)
}

/// Whether the craft's switch names the alternative's orb, on a class that
/// takes catalysts.
pub(crate) fn switched_on(ctx: &Ctx, action: &Action) -> bool {
    ctx.catalysing
        .is_some_and(|grade| grade.orb() == action.currency.get_ref())
        && CLASSES.contains(&ctx.data.class.as_str())
}

/// A state-ordered Catalysing slam that fits, with its catalyst; `None`
/// where it is not on offer.
pub(crate) fn offered(
    ctx: &Ctx,
    st: &State,
    action: ChosenAction,
    aims: &[usize],
) -> Option<ChosenAction> {
    let catalyst = best(ctx, st, &action, aims)?;
    Some(ChosenAction {
        catalyst: Some(catalyst),
        ..action
    })
}

/// Why a slam's favour is not counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotCounted {
    Jewel,
    NoCatalyst,
}

impl NotCounted {
    pub(crate) fn words(self) -> &'static str {
        match self {
            Self::Jewel => "no jewel modifier has an established weight",
            Self::NoCatalyst => "no catalyst you use favours this target",
        }
    }
}

/// What a listed blueprint's manual step says when the slam after it names
/// the omen and a catalyst favours the slam's target: that catalyst, by name,
/// and how many of it.
pub(crate) fn manual_words(c: &CatalystUse) -> String {
    let elsewhere = c
        .counted_elsewhere()
        .map_or(String::new(), |note| format!(" ({note})"));
    format!(
        "Bring the item to {}% quality with {}s, {}{elsewhere}: they favour the target of the next \
         slam",
        c.quality,
        c.name,
        c.average()
    )
}

/// The favour of a slam with the omen: its own catalyst's, or on a listed
/// step, whose catalysts are the manual step before it, the one that is best
/// for `aims`. `None` for an action without the omen.
pub(crate) fn favour(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    aims: &[usize],
) -> Option<Result<CatalystUse, NotCounted>> {
    if !has_omen_change(action, OmenChange::Catalysing) {
        return None;
    }
    let used = action
        .catalyst
        .clone()
        .or_else(|| best(ctx, st, action, aims));
    Some(used.ok_or(if ctx.data.class == JEWELS {
        NotCounted::Jewel
    } else {
        NotCounted::NoCatalyst
    }))
}

/// The switch a route is planned with, from the cost per finished item of
/// its plan with the switch off and with each grade (`None`: not fully
/// priced, never finishing, or no Catalysing slam in it): the lowest, a tie
/// going to off and then to the lower grade; off where the off plan has no
/// cost to beat.
pub fn cheapest(off: Option<f64>, grades: &[(ExaltGrade, Option<f64>)]) -> Option<ExaltGrade> {
    let mut low = off?;
    let mut chosen = None;
    let mut grades = grades.to_vec();
    grades.sort_by_key(|(grade, _)| *grade);
    for (grade, cost) in grades {
        if let Some(cost) = cost {
            if low - cost > TOLERANCE * low.max(1.0) {
                (low, chosen) = (cost, Some(grade));
            }
        }
    }
    chosen
}

/// Whether the route takes a Catalysing slam anywhere its chance is counted.
fn slams(route: &Route) -> bool {
    let uses = route.chance.uses.as_ref();
    uses.is_some_and(|u| u.get(CATALYSING_OMEN).is_some_and(|n| *n > 0.0))
}

/// The cost [`cheapest`] compares.
fn cost_of(route: &Route, prices: &PriceBook, base: Option<BasePrice>) -> Option<f64> {
    let RouteCost {
        complete, per_item, ..
    } = route_cost(&route.chance, prices, base);
    per_item.filter(|_| complete)
}

impl Engine {
    /// [`Engine::plan_with`], each route with catalysts where that makes a
    /// finished item cheaper (the spec's "Catalysing Exaltation in state
    /// order", "The choice"): planned with the switch off and on each orb
    /// grade, the cheapest plan kept and its grade written on it
    /// ([`Route::catalysing`]), to start the guide with. `prices` `None`,
    /// or nothing for a catalyst to favour: exactly the plan with the switch
    /// off, whatever `switches` says of it.
    pub fn plan_priced(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        switches: Switches,
        prices: Option<&PriceBook>,
        base: Option<BasePrice>,
    ) -> Result<Plan, Refusal> {
        let off = Switches {
            catalysing: None,
            ..switches
        };
        let mut plan = self.plan_with(item, targets, blocked, off)?;
        let Some(prices) = prices else {
            return Ok(plan);
        };
        let grades = self.worth_planning(item, targets, blocked, prices)?;
        let mut plans = Vec::new();
        for grade in grades {
            let on = Switches {
                catalysing: Some(grade),
                ..switches
            };
            plans.push((grade, self.plan_with(item, targets, blocked, on)?.routes));
        }
        if plans.is_empty() {
            return Ok(plan);
        }
        for route in &mut plan.routes {
            let with = |routes: &[Route]| {
                let same = routes.iter().find(|r| r.blueprint == route.blueprint);
                same.filter(|r| slams(r)).cloned()
            };
            let mut others: Vec<(ExaltGrade, Option<Route>)> =
                plans.iter().map(|(g, routes)| (*g, with(routes))).collect();
            let costs: Vec<(ExaltGrade, Option<f64>)> = others
                .iter()
                .map(|(g, r)| (*g, r.as_ref().and_then(|r| cost_of(r, prices, base))))
                .collect();
            let Some(grade) = cheapest(cost_of(route, prices, base), &costs) else {
                continue;
            };
            let kept = others.iter_mut().find(|(g, _)| *g == grade);
            if let Some(taken) = kept.and_then(|(_, r)| r.take()) {
                *route = taken;
            }
        }
        self.recommend(&mut plan.routes);
        Ok(plan)
    }

    /// The grades whose plan can end up chosen: on a class that takes
    /// catalysts, with one that favours a target, and the omen, the orb and
    /// a catalyst priced and not blocked. Planning is the slow part, so the
    /// others are not planned at all.
    fn worth_planning(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        prices: &PriceBook,
    ) -> Result<Vec<ExaltGrade>, Refusal> {
        let ctx = self.context(item, targets, blocked, Switches::default())?;
        let priced = |id: &str| prices.get(id).is_some() && !ctx.is_blocked(id);
        let favoured = usable(&ctx).any(|(entry, tag)| {
            priced(entry.id) && (0..ctx.targets.len()).any(|t| has_tag(&ctx, t, tag))
        });
        if !favoured || !priced(CATALYSING_OMEN) {
            return Ok(Vec::new());
        }
        Ok(ExaltGrade::ALL
            .into_iter()
            .filter(|g| priced(g.orb()))
            .collect())
    }
}
