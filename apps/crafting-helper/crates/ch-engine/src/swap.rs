//! An essence's or alloy's removal as a state-ordered step tells it
//! (docs/models/crafting-slots-spec.md, "The essence swap and an unrevealed
//! modifier"): what the removal may take on its side, the fractured
//! modifiers it leaves, and, when it may take an unrevealed desecrated
//! modifier, the chance that one survives and the step the route takes
//! next if it stays and if it goes. A liquid emotion's swap carries none.
//!
//! The add's own odds and the order "Certain removals first" gives are not
//! touched here. "Stays" is the projection's hit; where an alloy's hit takes
//! the unrevealed one itself, "stays" is the item without the next modifier
//! in its order instead ([`stayed`]). Each outcome's next step is
//! state order's own pick ([`next_step`]) on the item that outcome leaves;
//! state order keeps no miss branch, so a later step that misses re-plans
//! when the item is read again.

use ch_blueprint::catalogue::{self, Effect, Kind as CurrencyKind};
use ch_blueprint::{Side, Spanned, Step};
use ch_data::Odds;
use serde::Serialize;

use crate::conflict;
use crate::context::{side_of, Ctx, ModInfo, Role, State};
use crate::marks;
use crate::odds::{is_essence_swap, swap_removal_side};
use crate::reroll;
use crate::route::{ChosenAction, StepView};
use crate::state_order::{
    apply_hit, ensure_bindings, mark_waiting, next_step, place, view_with, Bindings, Pick,
};

/// A modifier on the item as the swap's removal sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SwapMod {
    pub side: Side,
    /// Its lines as shown on the item; empty for an unrevealed modifier and
    /// for one an earlier step of the preview placed.
    pub lines: Vec<String>,
    pub desecrated: bool,
    pub unrevealed: bool,
    /// The target it is, at its floor or better.
    pub target: Option<String>,
}

/// The chance an unrevealed desecrated modifier the removal may take
/// survives the swap, and the step taken next on each outcome.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Survival {
    /// The unrevealed modifier's side.
    pub side: Side,
    /// (n-1) in n, n the modifiers the removal may take
    /// (`removal-equally-likely`, not established; that the removal may
    /// take an unrevealed modifier at all is a simulator (Craft of Exile 2)
    /// result for Essence of Hysteria and Swift Alloy, not measured in
    /// game: `crystallisation-special-essences`).
    pub odds: Odds,
    /// The step the route takes next if it stays; `None` when no target is
    /// then missing or no step is a candidate.
    pub stays: Option<Box<StepView>>,
    /// The step the route takes next if it goes and the currency's modifier
    /// is added; `None` as for `stays`.
    pub goes: Option<Box<StepView>>,
}

/// What the removal of an essence's or alloy's swap step does, on the item
/// as the step finds it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EssenceSwap {
    /// The side it removes from: under a `forced` conflict value the
    /// conflicting modifier's; else the Crystallisation omen's, else the
    /// target's when that side is full (`essence-full-side-removal`,
    /// simulator); `None`, either side.
    pub side: Option<Side>,
    /// The modifiers it may take, in the item's order: every one there that
    /// is not fractured (`fractured-not-removed`, documented); under a
    /// `forced` conflict value, the conflicting one alone.
    pub removes: Vec<SwapMod>,
    /// The fractured modifiers there, which it leaves.
    pub fractured: Vec<SwapMod>,
    /// When it may take an unrevealed desecrated modifier.
    pub survival: Option<Survival>,
}

/// Whether the action is an alloy's swap.
fn is_alloy_swap(action: &ChosenAction) -> bool {
    action.data_backed
        && action.effect == Effect::Swap
        && catalogue::data_backed(&action.currency).is_some_and(|d| d.kind == CurrencyKind::Alloy)
}

/// The step's [`EssenceSwap`], or `None` when it is not an essence's or
/// alloy's swap with a bound target. `outcomes` false leaves the survival's next steps
/// out (`stays` and `goes` are `None`).
pub(crate) fn essence_swap(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    pick: &Pick,
    outcomes: bool,
) -> Option<EssenceSwap> {
    if !is_essence_swap(&pick.action) && !is_alloy_swap(&pick.action) {
        return None;
    }
    let t = pick.target?;
    let forced = conflict::forced_removal(ctx, st, &pick.action.uses, Some(t));
    let side = match forced {
        Some(i) => Some(st.mods[i].side),
        None => swap_removal_side(ctx, st, &pick.action, t),
    };
    let there = |m: &&ModInfo| side.is_none_or(|s| s == m.side);
    let named = |m: &ModInfo| SwapMod {
        side: side_of(m.side),
        lines: m.texts.clone(),
        desecrated: m.desecrated,
        unrevealed: m.unrevealed,
        target: match m.role {
            Role::Wanted(w) => Some(ctx.targets[w].mod_id.clone()),
            _ => None,
        },
    };
    // Under a `forced` conflict value the removal takes the conflicting
    // modifier and nothing else.
    let removes: Vec<SwapMod> = st
        .mods
        .iter()
        .enumerate()
        .filter(|(i, m)| forced.is_none_or(|f| f == *i) && there(m))
        .filter(|(_, m)| !m.fractured)
        .map(|(_, m)| named(m))
        .collect();
    let fractured: Vec<SwapMod> = st
        .mods
        .iter()
        .filter(there)
        .filter(|m| m.fractured)
        .map(named)
        .collect();
    let survival = st
        .mods
        .iter()
        .position(|m| m.unrevealed && !m.fractured && side.is_none_or(|s| s == m.side))
        .filter(|_| forced.is_none())
        .map(|unrevealed| {
            let n = removes.len() as u64;
            let odds = Odds::known(
                n - 1,
                n,
                "the unrevealed modifier is not the one removed (each equally likely: \
                 removal-equally-likely, not established; that it can be: \
                 crystallisation-special-essences, simulator (Craft of Exile 2), not measured in \
                 game, tried with Essence of Hysteria and Swift Alloy)",
            );
            let (stays, goes) = if outcomes {
                (
                    (n > 1).then(|| stayed(ctx, st, steps, pick, bindings, t)),
                    Some(taken(ctx, st, unrevealed, t)),
                )
            } else {
                (None, None)
            };
            Survival {
                side: side_of(st.mods[unrevealed].side),
                odds,
                stays: stays.and_then(|after| next_on(ctx, steps, bindings, after)),
                goes: goes.and_then(|after| next_on(ctx, steps, bindings, after)),
            }
        });
    Some(EssenceSwap {
        side: side.map(side_of),
        removes,
        fractured,
        survival,
    })
}

/// The item after the swap took another modifier than the unrevealed one and
/// added target `t`: the projection's hit, or, where an alloy's takes the
/// unrevealed one, the item without the next in its order, a target only
/// when there is nothing else. An essence's keeps the projection's hit, as
/// its lines have read since 0.2.0, even where that takes the unrevealed one.
fn stayed(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    pick: &Pick,
    bindings: &Bindings,
    t: usize,
) -> State {
    let hit = apply_hit(ctx, st, steps, pick, bindings);
    if hit.has_unrevealed() || !is_alloy_swap(&pick.action) {
        return hit;
    }
    let (risk, _) = reroll::swap_at_risk(ctx, st, &pick.action, t);
    let mut others = risk.into_iter().filter(|&i| !st.mods[i].unrevealed);
    let first = others.clone().find(|&i| !matches!(st.mods[i].role, Role::Wanted(_)));
    match first.or_else(|| others.next()) {
        Some(i) => taken(ctx, st, i, t),
        None => hit,
    }
}

/// The item after the swap took the modifier at `i` and added target `t`,
/// the item's crafted modifier.
fn taken(ctx: &Ctx, st: &State, i: usize, t: usize) -> State {
    let mut after = st.clone();
    after.projected = true;
    after.mods.remove(i);
    place(ctx, &mut after, t);
    if let Some(m) = after.mods.last_mut() {
        m.crafted = true;
    }
    after
}

/// The step state order takes next on `st`, its bindings made as the
/// projection makes them; `None` when the craft is finished or no step is a
/// candidate.
fn next_on(
    ctx: &Ctx,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    mut st: State,
) -> Option<Box<StepView>> {
    let mut bindings = bindings.clone();
    ensure_bindings(ctx, &st, steps, &mut bindings);
    mark_waiting(ctx, &mut st, steps, &bindings);
    if marks::craft_done(ctx, &st, steps) {
        return None;
    }
    let pick = next_step(ctx, &st, steps, &bindings).ok()?;
    Some(Box::new(view_with(ctx, &st, steps, &bindings, pick, false)))
}
