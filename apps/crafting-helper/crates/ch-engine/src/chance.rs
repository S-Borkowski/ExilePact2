//! A state-ordered route's chain on the item (docs/models/crafting-slots-spec.md,
//! "Route chance and expected uses"): from the item as it stands, the
//! route's own next-step pick gives one step per item state, and that
//! step's outcomes lead to the next states. [`route_chance`] builds the
//! chain, solves it ([`chain::solve`]) and writes each projected step's
//! average tries and expected uses beside it.
//!
//! What a step's outcomes are, per kind (the spec's "What a miss leads
//! to"):
//!
//! - The reroll's Chaos Orb: each target it can add, by its weight, and
//!   otherwise the same item again.
//! - A random add (an Exalted Orb, twice with Omen of Greater Exaltation):
//!   each target it can add, by its weight, and otherwise a filler on the
//!   side it landed on, the sides split by their pool weights.
//! - A removal: a split removal's outcomes with their shares, or its one
//!   take; a miss takes a target, each it may take as likely
//!   (`removal-equally-likely`), and the route goes on without it. A swap
//!   is an add after such a removal; an essence swap's miss leaves its
//!   own modifier placed, crafted, and the route's next picks annul that
//!   side and add the lost target again (the spec's "The side-only
//!   recovery loop").
//!   A Forgemark or Bloodmark it may take is its own outcome: no miss, and
//!   the route goes on without it (the spec's "Losing a mark before the
//!   forge").
//! - A Fracturing Orb: each modifier it may pick, as likely.
//! - A mark step and the forge are certain; the forge spends nothing and
//!   ends the craft.
//! - A desecration and a manual step are certain. A reveal's miss leaves a
//!   wrong desecrated modifier, whose kind nobody knows.
//!
//! An item state is the slot model's: the same modifiers with the same
//! flags, roles, families and levels, the same rarity and limits and the
//! same bindings are one state, wherever on the item the modifiers are
//! listed.

use std::collections::{BTreeMap, HashMap, VecDeque};

use ch_blueprint::catalogue::{Effect, OmenChange};
use ch_blueprint::{Goal, Rarity as BpRarity, Spanned, Step};
use ch_data::{Kind, Odds};

use crate::chain::{self, Chain, ChainState, ChanceLabel, To, STATE_CAP, TOLERANCE};
use crate::context::{Ctx, ModInfo, Role, State};
use crate::fracture;
use crate::marks;
use crate::odds::{add_draw, add_sides, full_side_desecration_odds, has_omen_change, step_odds};
use crate::reroll::{self, is_swap_step};
use crate::route::{RouteChance, StepMiss, StepView, UnknownStep};
use crate::state_order::{self, Bindings, Pick};

/// What the chain calls the desecrated modifier a missed reveal leaves.
const WRONG_REVEAL: &str = "the desecrated modifier a missed reveal leaves";

/// Why a step's odds are unknown beside that modifier: which one the reveal
/// offers, and so its family, is not known before the reveal.
pub(crate) const WRONG_REVEAL_UNKNOWN: &str = "a missed reveal leaves a desecrated modifier the \
     route cannot know before the reveal, and this step's odds depend on its family";

fn is_wrong_reveal(m: &ModInfo) -> bool {
    m.desecrated && !m.unrevealed && m.mod_id.is_none() && m.texts == [WRONG_REVEAL]
}

/// One state of the route's chain as it is built.
struct Node {
    state: State,
    bindings: Bindings,
    /// The step taken there; taken out when the node is expanded.
    pick: Option<Pick>,
    /// Its step id.
    step: String,
    /// Where the projection goes from here: the hit's item, or each
    /// outcome's of a split removal, in the preview's order.
    follow: Vec<To>,
}

struct Builder<'a, 'c> {
    ctx: &'a Ctx<'c>,
    steps: &'a [Spanned<Step>],
    /// A chaos reroll route: a fractured non-target that leaves the targets
    /// no room fails it.
    rerolls: bool,
    nodes: Vec<Node>,
    states: Vec<ChainState>,
    memo: HashMap<String, To>,
    queue: VecDeque<usize>,
    over_cap: bool,
}

/// The chance of the route `steps` from `start`, and each step of the
/// projection `views` (its preview from the same item) with its average
/// tries and expected uses.
pub(crate) fn route_chance(
    ctx: &Ctx,
    steps: &[Spanned<Step>],
    start: &State,
    rerolls: bool,
    views: &mut [StepView],
) -> RouteChance {
    let mut b = Builder {
        ctx,
        steps,
        rerolls,
        nodes: Vec::new(),
        states: Vec::new(),
        memo: HashMap::new(),
        queue: VecDeque::new(),
        over_cap: false,
    };
    let first = b.lead_to(start.clone(), Bindings::new());
    let start = match first {
        To::Done => {
            return RouteChance {
                chance: Some(1.0),
                label: None,
                uses: Some(BTreeMap::new()),
                unknown: None,
                partial: None,
            }
        }
        To::Failed if !b.over_cap => {
            return RouteChance {
                chance: Some(0.0),
                label: None,
                uses: Some(BTreeMap::new()),
                unknown: None,
                partial: None,
            }
        }
        To::Failed => return over_cap(),
        To::State(i) => i,
    };
    while let Some(i) = b.queue.pop_front() {
        b.expand(i);
        if b.over_cap {
            return over_cap();
        }
    }
    let chain = Chain {
        start,
        states: b.states,
    };
    let solved = match chain::solve(&chain) {
        Ok(solved) => solved,
        Err(error) => return RouteChance::unknown(error.to_string()),
    };
    let count = ctx.targets.len();
    let missing: Vec<Vec<usize>> = b.nodes.iter().map(|n| n.state.missing(count)).collect();
    annotate(
        views,
        To::State(start),
        &b.nodes,
        &missing,
        &chain,
        &solved.tries,
    );
    RouteChance {
        chance: solved.chance.map(|c| c.clamp(0.0, 1.0)),
        label: solved.label,
        uses: solved.uses,
        unknown: solved.unknown.map(|u| UnknownStep {
            step: u.state.map(|s| b.nodes[s].step.clone()),
            reason: u.reason,
        }),
        partial: solved.partial,
    }
}

fn over_cap() -> RouteChance {
    let solved = chain::over_cap();
    RouteChance {
        chance: None,
        label: solved.label,
        uses: None,
        unknown: solved.unknown.map(|u| UnknownStep {
            step: None,
            reason: u.reason,
        }),
        partial: None,
    }
}

/// Writes each projected step's average tries and expected uses on an
/// attempt that reaches it, walking the projection beside the chain: the
/// first step is the start's, and each next one the state its hit (or its
/// split's outcome) leads to.
///
/// A step's tries are its uses at its stage of the route: from its state,
/// every use of the same step until the item gains or loses a target, the
/// attempt ends, or it reaches the state of the preview's next step when
/// that is the same step again (two annulments down are two steps, each
/// tried once; so is an annulment after a split one). Unknown (`None`)
/// when the stage can reach a step whose odds are unknown. So a slam retried after a clean-up counts every slam,
/// though the clean-up leaves a different item; a desecration is counted
/// again after a missed reveal. Within one state this is the chain's own
/// tries ([`chain::solve`]).
fn annotate(
    views: &mut [StepView],
    mut at: To,
    nodes: &[Node],
    missing: &[Vec<usize>],
    chain: &Chain,
    tries: &BTreeMap<usize, f64>,
) {
    for view in views.iter_mut() {
        let To::State(n) = at else { return };
        if nodes[n].step != view.id || !tries.contains_key(&n) {
            return;
        }
        let next: Vec<usize> = nodes[n]
            .follow
            .iter()
            .filter_map(|to| match to {
                To::State(m) if nodes[*m].step == view.id => Some(*m),
                _ => None,
            })
            .collect();
        let stops = |s: usize| missing[s] != missing[n] || next.contains(&s);
        // Unknown when the stage can reach a step whose odds are unknown.
        if let Some(visits) = chain::visits_from(chain, n, &stops) {
            let mut used = 0.0;
            let mut spent: BTreeMap<String, f64> = BTreeMap::new();
            for (&s, &v) in &visits {
                if nodes[s].step != view.id {
                    continue;
                }
                used += v;
                for (item, count) in &chain.states[s].uses {
                    *spent.entry(item.clone()).or_insert(0.0) += v * count;
                }
            }
            view.tries = Some(used);
            view.expected_uses = spent;
        }
        if !view.outcomes.is_empty() {
            for (outcome, &to) in view.outcomes.iter_mut().zip(&nodes[n].follow) {
                annotate(&mut outcome.steps, to, nodes, missing, chain, tries);
            }
            return;
        }
        at = nodes[n].follow.first().copied().unwrap_or(To::Failed);
    }
}

/// The key one item state has wherever the item lists its modifiers.
fn key_of(st: &State, bindings: &Bindings) -> String {
    let mut mods: Vec<String> = st
        .mods
        .iter()
        .map(|m| {
            format!(
                "{:?}|{}{}{}{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}",
                m.side,
                u8::from(m.fractured),
                u8::from(m.desecrated),
                u8::from(m.unrevealed),
                u8::from(m.crafted),
                m.role,
                m.mod_id,
                m.tier,
                m.family,
                m.level,
                u8::from(m.filler),
                m.mark,
                m.waits_for
            )
        })
        .collect();
    mods.sort();
    format!(
        "{:?}|{}/{}|{}|{:?}",
        st.rarity,
        st.limits.prefixes,
        st.limits.suffixes,
        mods.join(";"),
        bindings
    )
}

/// Spends what one use of the step spends: its currency and each omen
/// once, and the catalysts a Catalysing slam takes on average; nothing for a
/// manual step, nor at the Forgemaster's Bench.
fn uses_of(goal: Goal, pick: &Pick) -> BTreeMap<String, f64> {
    let action = &pick.action;
    let mut uses = BTreeMap::new();
    if goal == Goal::Manual || matches!(action.effect, Effect::Manual | Effect::Forge) {
        return uses;
    }
    *uses.entry(action.uses.clone()).or_insert(0.0) += 1.0;
    for omen in &action.omens {
        *uses.entry(omen.clone()).or_insert(0.0) += 1.0;
    }
    if let Some(c) = &action.catalyst {
        *uses.entry(c.id.to_string()).or_insert(0.0) += c.count;
    }
    uses
}

/// The weakest link of a step's odds, read from the data on its chance: a
/// reveal or a counted tier flagged `estimate` is an estimate; an override
/// source's weights are a simulator's; poe2db's are from before 1.0, or, on
/// a class that came with it, not.
fn label_of(action_effect: Effect, odds: Option<&Odds>) -> Option<ChanceLabel> {
    if action_effect == Effect::Reveal {
        return Some(ChanceLabel::Estimate);
    }
    let weights = odds?.weights()?;
    if weights.estimate {
        Some(ChanceLabel::Estimate)
    } else if !weights.overrides.is_empty() {
        Some(ChanceLabel::SimulatorWeights)
    } else {
        weights.poe2db.as_ref().map(|poe2db| {
            if poe2db.pre_1_0 {
                ChanceLabel::PreReleaseWeights
            } else {
                ChanceLabel::Poe2dbWeights
            }
        })
    }
}

/// A non-target the chain places: a filler on `side`.
fn filler(side: Kind) -> ModInfo {
    ModInfo {
        filler: true,
        ..state_order::projected_mod(side, Role::Unwanted)
    }
}

impl Builder<'_, '_> {
    /// Where an item state leads: done with every target (and every
    /// Forgemark and Bloodmark forged, where the route forges), failed when no
    /// step can be taken or (a chaos reroll) a fractured non-target leaves
    /// no room, else its state, made on first sight.
    fn lead_to(&mut self, mut st: State, mut bindings: Bindings) -> To {
        let ctx = self.ctx;
        state_order::ensure_bindings(ctx, &st, self.steps, &mut bindings);
        state_order::mark_waiting(ctx, &mut st, self.steps, &bindings);
        if marks::craft_done(ctx, &st, self.steps) {
            return To::Done;
        }
        if self.rerolls && reroll::fractured_slot_problem(ctx, &st).is_some() {
            return To::Failed;
        }
        let key = key_of(&st, &bindings);
        if let Some(&to) = self.memo.get(&key) {
            return to;
        }
        if self.nodes.len() >= STATE_CAP {
            self.over_cap = true;
            return To::Failed;
        }
        let to = match state_order::next_step(ctx, &st, self.steps, &bindings) {
            Err(_) => To::Failed,
            Ok(pick) => {
                let i = self.nodes.len();
                let step = self.steps[pick.index].get_ref().id.get_ref().clone();
                self.nodes.push(Node {
                    state: st,
                    bindings,
                    pick: Some(pick),
                    step: step.clone(),
                    follow: Vec::new(),
                });
                self.states.push(ChainState {
                    id: step.clone(),
                    step,
                    uses: BTreeMap::new(),
                    label: None,
                    outcomes: Err(String::new()),
                });
                self.queue.push_back(i);
                To::State(i)
            }
        };
        self.memo.insert(key, to);
        to
    }

    fn expand(&mut self, i: usize) {
        let Some(pick) = self.nodes[i].pick.take() else {
            return;
        };
        let st = self.nodes[i].state.clone();
        let bindings = self.nodes[i].bindings.clone();
        let ctx = self.ctx;
        let steps = self.steps;
        let step = steps[pick.index].get_ref();
        let goal = *step.goal.get_ref();
        let manual = goal == Goal::Manual || pick.action.effect == Effect::Manual;
        let odds = if manual {
            None
        } else if let Some(t) = is_swap_step(step).then_some(pick.target).flatten() {
            Some(reroll::swap_odds(ctx, &st, &pick.action, t))
        } else {
            step_odds(ctx, &st, goal, &pick.aims, &pick.action)
        };
        // A step whose odds read the modifier a missed reveal left says so.
        let odds = match odds {
            Some(Odds::Unknown { .. }) if st.mods.iter().any(is_wrong_reveal) => {
                Some(Odds::unknown(WRONG_REVEAL_UNKNOWN))
            }
            odds => odds,
        };
        self.states[i].uses = uses_of(goal, &pick);
        self.states[i].label = label_of(pick.action.effect, odds.as_ref());

        // Where the projection goes: the split's outcomes, or the hit.
        let split = state_order::removal_split(ctx, &st, self.steps, &pick);
        self.nodes[i].follow = match &split {
            Some(outcomes) => outcomes
                .iter()
                .map(|o| self.lead_to(o.state.clone(), bindings.clone()))
                .collect(),
            None => {
                let hit = state_order::apply_hit(ctx, &st, self.steps, &pick, &bindings);
                vec![self.lead_to(hit, bindings.clone())]
            }
        };

        let outcomes = self.outcomes(i, &st, &bindings, step, &pick, odds.as_ref());
        self.states[i].outcomes = outcomes.map(|list| {
            list.into_iter()
                .filter(|&(_, chance)| chance > 0.0)
                .collect()
        });
    }

    /// The step's outcomes on `st`, or why they are unknown.
    fn outcomes(
        &mut self,
        i: usize,
        st: &State,
        bindings: &Bindings,
        step: &Step,
        pick: &Pick,
        odds: Option<&Odds>,
    ) -> Result<Vec<(To, f64)>, String> {
        let ctx = self.ctx;
        let action = &pick.action;
        let goal = *step.goal.get_ref();
        let manual = goal == Goal::Manual || action.effect == Effect::Manual;
        // The chance the step hits on one try.
        let p = if manual {
            1.0
        } else if action.effect == Effect::Desecrate {
            if full_side_desecration_odds(st, action).is_some() {
                return Err(
                    "a desecration on a full side first removes a modifier there, and the route \
                     chance does not follow that removal"
                        .to_string(),
                );
            }
            1.0
        } else {
            match odds {
                Some(Odds::Unknown { reason }) => return Err(reason.clone()),
                Some(known) => known.percent().unwrap_or(0.0) / 100.0,
                None => 1.0,
            }
        };
        let p = p.clamp(0.0, 1.0);

        if let Some(split) = state_order::removal_split(ctx, st, self.steps, pick) {
            let mut out: Vec<(To, f64)> = Vec::new();
            for o in split {
                let each = p * o.share / o.takes as f64;
                let rest = p * o.share - each * o.mark_takes.len() as f64;
                out.push((self.lead_to(o.state, bindings.clone()), rest));
                for taken in o.mark_takes {
                    out.push((self.lead_to(taken, bindings.clone()), each));
                }
            }
            if 1.0 - p > TOLERANCE {
                out.extend(self.target_lost(st, bindings, step, pick, 1.0 - p)?);
            }
            return Ok(out);
        }
        if goal == Goal::Reroll {
            return self.reroll(i, st, bindings, pick);
        }
        if goal == Goal::Fracture {
            return Ok(self.fracture(st, bindings));
        }
        let random_add = goal == Goal::AddWanted
            && !action.data_backed
            && !is_swap_step(step)
            && matches!(
                action.effect,
                Effect::Add | Effect::Augment | Effect::Transmute
            );
        if random_add {
            return self.add(st, bindings, pick);
        }

        let hit = state_order::apply_hit(ctx, st, self.steps, pick, bindings);
        // An essence swap's removal may take the revealed desecrated
        // non-target on its side as well as the projection's one take
        // (`essence-takes-desecrated`, not established): the hit splits, 1
        // time in k to that take, the essence's target placed, crafted.
        let desecrated_take = pick
            .target
            .filter(|_| !is_swap_step(step))
            .and_then(|t| {
                state_order::essence_desecrated_take(ctx, st, action, t).map(|(i, k)| (t, i, k))
            });
        let mut out = match desecrated_take {
            Some((t, i, k)) => {
                let share = 1.0 / k as f64;
                let mut taken = st.clone();
                taken.projected = true;
                taken.mods.remove(i);
                state_order::place(ctx, &mut taken, t);
                if let Some(m) = taken.mods.last_mut() {
                    m.crafted = true;
                }
                vec![
                    (self.lead_to(hit, bindings.clone()), p * (1.0 - share)),
                    (self.lead_to(taken, bindings.clone()), p * share),
                ]
            }
            None => vec![(self.lead_to(hit, bindings.clone()), p)],
        };
        // A Forgemark or Bloodmark it may take instead: out of the
        // projection's take, one share each.
        for (taken, share) in state_order::mark_takes(ctx, st, self.steps, pick) {
            out[0].1 -= p * share;
            out.push((self.lead_to(taken, bindings.clone()), p * share));
        }
        let q = 1.0 - p;
        if q <= TOLERANCE {
            return Ok(out);
        }
        match state_order::miss_kind(step, action, false) {
            StepMiss::TargetLost => out.extend(self.target_lost(st, bindings, step, pick, q)?),
            StepMiss::WrongReveal => {
                let mut wrong = st.clone();
                wrong.projected = true;
                let Some(m) = wrong.mods.iter_mut().find(|m| m.unrevealed) else {
                    return Err("a reveal with no unrevealed modifier".to_string());
                };
                // Some desecrated modifier that is not a target: which one
                // is not known, so it joins no data modifier.
                m.unrevealed = false;
                m.waits_for = None;
                m.role = Role::Unwanted;
                m.mod_id = None;
                m.tier = None;
                m.family = Vec::new();
                m.level = None;
                m.texts = vec![WRONG_REVEAL.to_string()];
                m.templates = Vec::new();
                out.push((self.lead_to(wrong, bindings.clone()), q));
            }
            // A forge without the target it was awaited from ends the attempt.
            StepMiss::Failed => out.push((To::Failed, q)),
            _ => {
                return Err(format!(
                    "what a miss of `{}` leads to is not followed by the route chance",
                    step.id.get_ref()
                ))
            }
        }
        Ok(out)
    }

    /// A removal's miss: it takes a target, each it may take as likely, and
    /// the route goes on without it; a swap then adds its own target.
    fn target_lost(
        &mut self,
        st: &State,
        bindings: &Bindings,
        step: &Step,
        pick: &Pick,
        q: f64,
    ) -> Result<Vec<(To, f64)>, String> {
        let ctx = self.ctx;
        let (risk, adds) = state_order::removal_risk(ctx, st, step, pick)?;
        let lost: Vec<usize> = risk
            .into_iter()
            .filter(|&i| matches!(st.mods[i].role, Role::Wanted(_)))
            .collect();
        if lost.is_empty() {
            return Err(format!(
                "`{}` may miss, and no target is among what it may take",
                step.id.get_ref()
            ));
        }
        let share = q / lost.len() as f64;
        let mut out = Vec::new();
        for i in lost {
            let mut after = st.clone();
            after.projected = true;
            after.mods.remove(i);
            if let Some(t) = adds {
                state_order::place(ctx, &mut after, t);
                if let Some(m) = after.mods.last_mut() {
                    m.crafted = true;
                }
            }
            out.push((self.lead_to(after, bindings.clone()), share));
        }
        Ok(out)
    }

    /// The reroll's Chaos Orb: each target it can add, by its weight, else
    /// the same item again.
    fn reroll(
        &mut self,
        i: usize,
        st: &State,
        bindings: &Bindings,
        pick: &Pick,
    ) -> Result<Vec<(To, f64)>, String> {
        let ctx = self.ctx;
        let Some(removed) = reroll::reroll_one(st) else {
            return Err("the item holds more than one unfractured modifier".to_string());
        };
        let sides = reroll::chaos_sides(st, removed);
        let mut after = st.clone();
        after.projected = true;
        after.mods.remove(removed);
        let draw = add_draw(
            ctx,
            &after,
            &pick.aims,
            &sides,
            pick.action.min_modifier_level,
            None,
        )?;
        let mut out = Vec::new();
        let mut hit = 0.0;
        for (t, chance) in draw.hits {
            let mut placed = after.clone();
            state_order::place(ctx, &mut placed, t);
            out.push((self.lead_to(placed, bindings.clone()), chance));
            hit += chance;
        }
        out.push((To::State(i), (1.0 - hit).max(0.0)));
        Ok(out)
    }

    /// A Fracturing Orb: each modifier it may pick, as likely.
    fn fracture(&mut self, st: &State, bindings: &Bindings) -> Vec<(To, f64)> {
        let picks: Vec<usize> = fracture::fracturable(st)
            .into_iter()
            .filter_map(|m| st.mods.iter().position(|x| std::ptr::eq(x, m)))
            .collect();
        let share = 1.0 / picks.len().max(1) as f64;
        let mut out = Vec::new();
        for i in picks {
            let mut after = st.clone();
            after.projected = true;
            after.mods[i].fractured = true;
            out.push((self.lead_to(after, bindings.clone()), share));
        }
        out
    }

    /// A random add, twice with Omen of Greater Exaltation: each target it
    /// can add, by its weight, else a filler on the side it landed on.
    fn add(
        &mut self,
        st: &State,
        bindings: &Bindings,
        pick: &Pick,
    ) -> Result<Vec<(To, f64)>, String> {
        let ctx = self.ctx;
        let action = &pick.action;
        let count = if has_omen_change(action, OmenChange::AddTwo) {
            2
        } else {
            1
        };
        let mut start = st.clone();
        start.projected = true;
        if action.effect == Effect::Transmute {
            state_order::set_rarity(ctx, &mut start, BpRarity::Magic);
        }
        let mut frontier: Vec<(State, f64)> = vec![(start, 1.0)];
        for _ in 0..count {
            let mut next = Vec::new();
            for (item, weight) in frontier {
                let sides = add_sides(ctx, &item, action);
                if sides.is_empty() {
                    next.push((item, weight));
                    continue;
                }
                let missing = item.missing(ctx.targets.len());
                let aims: Vec<usize> = pick
                    .aims
                    .iter()
                    .copied()
                    .filter(|t| missing.contains(t))
                    .collect();
                let level = action.min_modifier_level;
                let tag = action.catalyst.as_ref().map(|c| c.tag);
                let draw = add_draw(ctx, &item, &aims, &sides, level, tag)?;
                for (t, chance) in draw.hits {
                    let mut placed = item.clone();
                    state_order::place(ctx, &mut placed, t);
                    next.push((placed, weight * chance));
                }
                for (side, chance) in draw.misses {
                    let mut missed = item.clone();
                    missed.mods.push(filler(side));
                    next.push((missed, weight * chance));
                }
            }
            frontier = next;
        }
        Ok(frontier
            .into_iter()
            .map(|(item, weight)| (self.lead_to(item, bindings.clone()), weight))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use ch_data::{CountedSource, Poe2dbWeights, WeightSources};

    use super::*;

    /// A chance's label is read from the weights it counts, the weakest of
    /// them; poe2db's say themselves whether they are from before 1.0.
    #[test]
    fn a_chance_is_labelled_by_the_weakest_weights_it_counts() {
        let label = |weights: &WeightSources| {
            let odds = Odds::known(1, 4, "weight").with_weights(weights.clone());
            label_of(Effect::Swap, Some(&odds))
        };
        let poe2db = |pre_1_0| WeightSources {
            poe2db: Some(Poe2dbWeights {
                fetched: "2026-12-24".into(),
                pre_1_0,
            }),
            ..Default::default()
        };
        assert_eq!(label(&poe2db(true)), Some(ChanceLabel::PreReleaseWeights));
        assert_eq!(label(&poe2db(false)), Some(ChanceLabel::Poe2dbWeights));
        let mut mixed = poe2db(false);
        mixed.overrides.push(CountedSource::default());
        assert_eq!(label(&mixed), Some(ChanceLabel::SimulatorWeights));
        mixed.estimate = true;
        assert_eq!(label(&mixed), Some(ChanceLabel::Estimate));
        assert_eq!(label(&WeightSources::default()), None);
        // Weakest first, each under the name the chain file uses.
        let mut order = [
            ChanceLabel::Poe2dbWeights,
            ChanceLabel::PreReleaseWeights,
            ChanceLabel::SimulatorWeights,
            ChanceLabel::Estimate,
            ChanceLabel::Unknown,
        ];
        order.sort();
        assert_eq!(
            order.map(ChanceLabel::name),
            ["unknown", "estimate", "simulator-weights", "pre-1.0-weights", "poe2db-weights"]
        );
        for label in order {
            assert_eq!(ChanceLabel::from_name(label.name()), Some(label));
        }
    }
}
