//! The last-resort mark in a state-ordered route
//! (docs/models/crafting-slots-spec.md, "The last-resort mark" and "Slot
//! accounting", "Awaited"): with the craft's last-resort switch on, a
//! modifier no safe way is left to remove becomes a Forgemark, and the
//! forge turns it into a missing target or into something else for good.
//! Here are the targets a mark on the item is left to ([`awaited`]), the
//! step itself, asked last and over what every other rule picks ([`pick`]),
//! and the offer to turn the switch on ([`Engine::last_resort_offer`]).
//!
//! The same step leaves the Bloodmark of a Bloodforged target ("A
//! Bloodforged target"), once every other target is in place and no other
//! step is one; which vial and what stands in its way are
//! [`crate::bloodforged`]'s.
//!
//! The chance shown is one mark's own, as if it were forged alone: how
//! marks forged together exclude each other is not established. With two
//! Forgemarks on one side and one target missing, it is that of the first
//! mark in the item's order that can become the target. The other mark's own
//! chance is not counted, so the number can be a lower grade's while a
//! higher one sits beside it. With two targets waiting the chance is
//! unknown.

use std::collections::HashSet;
use std::fmt;

use ch_blueprint::catalogue::MarkKind;
use ch_blueprint::{Goal, Order, Side, Spanned, Step};
use ch_data::{Kind, Odds};
use ch_item::Item;
use serde::Serialize;

use crate::bloodforged;
use crate::context::{side_of, side_word, Ctx, Mark, State, Switches};
use crate::engine::Engine;
use crate::guide::{Guide, GuideError};
use crate::marks;
use crate::reroll::{self, is_swap_step};
use crate::route::{remainder_for, Rejection, Route, StepView};
use crate::slots::{take_rank, Slots, SIDES, TAKE_RANKS};
use crate::state_order::{self, Bindings, Pick};

/// What a last-resort mark step marks, and for what
/// ([`StepView::last_resort`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LastResort {
    /// The mark it becomes, in its own slot: a Forgemark for a target of the
    /// class's ordinary pool, a Bloodmark for a Bloodforged one.
    pub leaves: MarkKind,
    pub side: Side,
    /// The marked modifier's lines as shown on the item; for one an earlier
    /// step of the preview left, what is known of it, or empty.
    pub lines: Vec<String>,
    /// The missing target the forge may turn it into, by data modifier id,
    /// and its lines.
    pub target: String,
    pub target_lines: Vec<String>,
    /// The chance the forge gives it at its floor or better, as if the mark
    /// were forged alone; unknown for a Bloodforged one.
    pub chance: Odds,
    /// What cannot be undone, in words: the modifier is gone at once, what
    /// it becomes, and that the forge ends all marking.
    pub warning: String,
    /// What a forge that does not give the target leaves, in words.
    pub miss: String,
}

/// What turning the craft's last-resort switch on would give
/// ([`Engine::last_resort_offer`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LastResortOffer {
    /// The last-resort mark step, the next step then: what it marks, the
    /// currency, the target with the forge's chance, what a miss leaves and
    /// the warning ([`StepView::last_resort`]).
    pub step: StepView,
    /// The guide's route planned from the item with the switch on, for its
    /// chance and cost beside [`Engine::remainder`]'s without it. `None`
    /// where that route cannot finish, or, its bindings made afresh, does
    /// not begin with this step.
    pub remainder: Option<Route>,
    /// Which of the two it is where there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_remainder: Option<NoRemainder>,
}

/// Why an offer has no route ([`LastResortOffer::remainder`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum NoRemainder {
    /// With the switch on the route does not finish from the item.
    CannotFinish { rejection: Rejection },
    /// It finishes, but planned afresh its first step is not the offered
    /// mark: `step` is that step's id, the last-resort step's own where it
    /// marks something else.
    BeginsElsewhere { step: String },
}

impl fmt::Display for NoRemainder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoRemainder::CannotFinish { rejection } => {
                write!(f, "its route does not finish from this item: {rejection}")
            }
            NoRemainder::BeginsElsewhere { step } => {
                write!(f, "its route, planned afresh, begins with `{step}` and not with this mark")
            }
        }
    }
}

/// Why the step is not one while its switch is off.
pub(crate) const SWITCH_OFF: &str = "the craft's last-resort switch is off";

/// Whether the forge pool of a Forgemark of minimum modifier level `level`
/// holds target `t`, with the modifier at `gone` off the item: a target of
/// the ordinary pool, a tier at its floor or better the level reaches, and
/// no other modifier on the item of its family (`forgemark-ordinary-pool`,
/// `family-excludes`).
fn holds(ctx: &Ctx, st: &State, t: usize, level: Option<u32>, gone: Option<usize>) -> bool {
    let target = &ctx.targets[t];
    let shares = |family: &[String]| family.iter().any(|f| target.family.contains(f));
    target.is_normal()
        && reroll::grade_reaches(ctx, t, level)
        && !st
            .mods
            .iter()
            .enumerate()
            .any(|(i, m)| Some(i) != gone && shares(&m.family))
}

/// Whether the mark can become target `t` at the forge: a Forgemark whose
/// pool holds it, or for a Bloodforged target a Bloodmark whose vial gives
/// it, with nothing of its family on the item (`family-excludes`). An
/// Upgrading Forgemark never does, nor one whose grade is not known, nor one
/// of a grade no currency of the class leaves.
fn can_become(ctx: &Ctx, st: &State, mark: &Mark, t: usize) -> bool {
    if ctx.targets[t].is_bloodforged() {
        return mark.kind == MarkKind::Bloodmark
            && bloodforged::gives(ctx, mark.currency, &ctx.targets[t].mod_id)
            && bloodforged::of_its_family(ctx, st, t).is_empty();
    }
    let currency = mark.currency.and_then(ch_blueprint::catalogue::entry);
    mark.kind == MarkKind::Forgemark
        && !mark.upgrading
        && currency.is_some_and(|e| holds(ctx, st, t, e.min_modifier_level, None))
}

/// The awaited targets in target order, each with the position in `st.mods`
/// of the mark it is left to: marks and targets on one side matched one to
/// one, a target awaited when a mark can still be found for it and for every
/// one awaited before it. Empty with last resort off.
pub(crate) fn awaited(ctx: &Ctx, st: &State) -> Vec<(usize, usize)> {
    if !ctx.last_resort || !marks::any(st) {
        return Vec::new();
    }
    let on: Vec<(usize, &Mark)> = st
        .mods
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.mark.as_ref().map(|mark| (i, mark)))
        .collect();
    // For each target, the marks that can become it, as positions in `on`.
    let fits = |t: usize| -> Vec<usize> {
        (0..on.len())
            .filter(|&i| {
                let (at, mark) = on[i];
                st.mods[at].side == ctx.targets[t].side && can_become(ctx, st, mark, t)
            })
            .collect()
    };
    fn find(
        t: usize,
        fits: &dyn Fn(usize) -> Vec<usize>,
        held: &mut [Option<usize>],
        seen: &mut HashSet<usize>,
    ) -> bool {
        for i in fits(t) {
            if !seen.insert(i) {
                continue;
            }
            if held[i].is_none_or(|other| find(other, fits, held, seen)) {
                held[i] = Some(t);
                return true;
            }
        }
        false
    }
    let mut held: Vec<Option<usize>> = vec![None; on.len()];
    let missing = st.missing(ctx.targets.len());
    for &t in &missing {
        find(t, &fits, &mut held, &mut HashSet::new());
    }
    missing
        .into_iter()
        .filter_map(|t| {
            let i = held.iter().position(|h| *h == Some(t))?;
            Some((t, on[i].0))
        })
        .collect()
}

/// The missing targets that are not awaited, in target order.
pub(crate) fn unawaited(ctx: &Ctx, st: &State) -> Vec<usize> {
    let mut missing = st.missing(ctx.targets.len());
    let waits = awaited(ctx, st);
    missing.retain(|t| !waits.iter().any(|(w, _)| w == t));
    missing
}

/// The missing targets that still ask for a slot, in target order: neither
/// awaited nor Bloodforged, which takes the slot of the suffix it is marked
/// on.
pub(crate) fn to_place(ctx: &Ctx, st: &State) -> Vec<usize> {
    let mut missing = unawaited(ctx, st);
    missing.retain(|&t| !ctx.targets[t].is_bloodforged());
    missing
}

/// The modifiers on `side` a last-resort mark may take the place of, by
/// position in `st.mods`: in the item's order, the projected fillers last.
pub(crate) fn markable(ctx: &Ctx, st: &State, side: Kind) -> Vec<usize> {
    TAKE_RANKS
        .into_iter()
        .flat_map(|rank| {
            (0..st.mods.len()).filter(move |&i| {
                let m = &st.mods[i];
                m.side == side && take_rank(m) == rank && marks::may_mark(ctx, m)
            })
        })
        .collect()
}

/// The sides a last-resort mark may save, given the next step without it
/// (the spec's condition 4): with none, a blocked side; with a removal of a
/// wrong modifier or a safe swap that may take a target, the side that
/// takes it from.
fn sides_to_save(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &[Spanned<Step>],
    upcoming: Option<&Pick>,
) -> Vec<Kind> {
    let Some(next) = upcoming else {
        let first = state_order::blocked_side(ctx, st, slots);
        let mut sides: Vec<Kind> =
            SIDES.into_iter().filter(|&s| slots.on(s).blocked).collect();
        sides.sort_by_key(|&s| Some(s) != first);
        return sides;
    };
    let step = steps[next.index].get_ref();
    if *step.goal.get_ref() == Goal::RemoveUnwanted
        && !state_order::certain_removal(ctx, st, Goal::RemoveUnwanted, next)
    {
        return next.side.into_iter().collect();
    }
    if is_swap_step(step) {
        return next
            .target
            .filter(|&t| reroll::swap_loss(ctx, st, &next.action, t).0 > 0)
            .map(|t| ctx.targets[t].side)
            .filter(|&s| slots.on(s).blocked)
            .into_iter()
            .collect();
    }
    Vec::new()
}

/// The last-resort step on the item as it stands, given the next step
/// without it, or why it is not taken; `None` where the blueprint has no such
/// step, or the switch is off and no Bloodforged target asks for it.
pub(crate) fn pick(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    upcoming: Option<&Pick>,
) -> Option<Result<Pick, String>> {
    let index = steps
        .iter()
        .position(|s| *s.get_ref().goal.get_ref() == Goal::LastResort)?;
    if !ctx.last_resort {
        return bloodforged::missing(ctx, st).map(|_| Err(SWITCH_OFF.to_string()));
    }
    Some(pick_at(ctx, st, steps, index, bindings, upcoming))
}

fn pick_at(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    index: usize,
    bindings: &Bindings,
    upcoming: Option<&Pick>,
) -> Result<Pick, String> {
    if let Some(why) = state_order::guard_fails(ctx, st, steps[index].get_ref()) {
        return Err(why);
    }
    let want = to_place(ctx, st);
    let blood = bloodforged::missing(ctx, st)
        .filter(|t| want.is_empty() && !awaited(ctx, st).iter().any(|(w, _)| w == t));
    if blood.is_some() {
        return bloodmark(ctx, st, steps, index, upcoming);
    }
    if want.is_empty() {
        return Err("no target is missing but those left to the forge".to_string());
    }
    if st.mods.iter().any(|m| m.fractured) {
        return Err(marks::BESIDE_FRACTURED.to_string());
    }
    let slots = Slots::new(st, ctx);
    let sides = sides_to_save(ctx, st, &slots, steps, upcoming);
    if sides.is_empty() {
        return Err("another way out is left".to_string());
    }
    let mut whys: Vec<String> = Vec::new();
    for side in sides {
        if let Some(add) = state_order::places_on(ctx, st, &slots, steps, bindings, side) {
            whys.push(format!("`{add}` fits a free {} slot", side_word(side)));
            continue;
        }
        let here: Vec<usize> =
            want.iter().copied().filter(|&t| ctx.targets[t].side == side).collect();
        let mut pairs: Vec<(usize, usize)> = markable(ctx, st, side)
            .into_iter()
            .flat_map(|at| here.iter().map(move |&t| (at, t)))
            .collect();
        // The modifiers that keep their target out of every pool first.
        pairs.sort_by_key(|&(at, t)| {
            !st.mods[at].family.iter().any(|f| ctx.targets[t].family.contains(f))
        });
        // Every Forgemark currency that fits, the highest grade first.
        let mut grades = Vec::new();
        for (alternative, action) in steps[index].get_ref().actions.iter().enumerate() {
            let written = action.get_ref().currency.get_ref();
            for fits in marks::currencies(ctx, st, written, side) {
                match fits {
                    Ok((entry, mark)) if mark.kind == MarkKind::Forgemark => {
                        grades.push((alternative, entry, mark))
                    }
                    Ok(_) => {}
                    Err(why) => whys.push(why),
                }
            }
        }
        grades.sort_by_key(|(_, entry, _)| std::cmp::Reverse(entry.min_modifier_level));
        let found = pairs.iter().find_map(|&(at, t)| {
            grades
                .iter()
                .find(|(_, entry, _)| holds(ctx, st, t, entry.min_modifier_level, Some(at)))
                .map(|grade| (at, t, grade))
        });
        if let Some((at, t, &(alternative, entry, mark))) = found {
            return Ok(Pick {
                index,
                side: Some(side),
                target: None,
                aims: Vec::new(),
                action: marks::chosen(
                    alternative,
                    entry.id,
                    entry.name,
                    entry.effect,
                    entry.min_modifier_level,
                ),
                mark: Some((at, mark)),
                awaits: vec![t],
            });
        }
        whys.push(format!(
            "no Forgemark that fits can put a missing target in place of a {} the item can give",
            side_word(side)
        ));
    }
    Err(whys.join("; "))
}

/// The step at `index` for the Bloodforged target, the one target left (the
/// spec's "A Bloodforged target", "Marked last"): the suffix of its family
/// where there is one, else the first the item can give, marked with the vial
/// that gives it; or why not.
fn bloodmark(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    index: usize,
    upcoming: Option<&Pick>,
) -> Result<Pick, String> {
    let (t, vials) = bloodforged::ready(ctx, st)?;
    if let Some(next) = upcoming {
        return Err(format!("it waits for `{}`", steps[next.index].get_ref().id.get_ref()));
    }
    let mut suffixes = markable(ctx, st, Kind::Suffix);
    let family = bloodforged::of_its_family(ctx, st, t);
    suffixes.sort_by_key(|at| !family.contains(at));
    let Some(&at) = suffixes.first() else {
        return Err(bloodforged::NO_SUFFIX.to_string());
    };
    // What the step's alternatives stand for on a suffix, by the vials'
    // order.
    let mut fits = Vec::new();
    let mut whys = Vec::new();
    for (alternative, action) in steps[index].get_ref().actions.iter().enumerate() {
        let written = action.get_ref().currency.get_ref();
        for found in marks::currencies(ctx, st, written, Kind::Suffix) {
            match found {
                Ok((entry, mark)) => fits.push((alternative, entry, mark)),
                Err(why) => whys.push(why),
            }
        }
    }
    let found = vials.iter().find_map(|v| fits.iter().find(|(_, entry, _)| entry.id == v.id));
    let Some(&(alternative, entry, mark)) = found else {
        return Err(format!("no alternative fits ({})", whys.join("; ")));
    };
    Ok(Pick {
        index,
        side: Some(Kind::Suffix),
        target: None,
        aims: Vec::new(),
        action: marks::chosen(
            alternative,
            entry.id,
            entry.name,
            entry.effect,
            entry.min_modifier_level,
        ),
        mark: Some((at, mark)),
        awaits: vec![t],
    })
}

/// A target's lines as the data writes them, or its id.
pub(crate) fn lines_of(ctx: &Ctx, t: usize) -> Vec<String> {
    let target = &ctx.targets[t];
    if target.lines.is_empty() {
        vec![target.mod_id.clone()]
    } else {
        target.lines.clone()
    }
}

/// What a last-resort step's pick marks, for its view; `None` for every
/// other step.
pub(crate) fn marking(ctx: &Ctx, st: &State, pick: &Pick) -> Option<LastResort> {
    let (at, mark) = pick.mark?;
    let t = *pick.awaits.first()?;
    let m = &st.mods[at];
    let chance = marks::target_chance(ctx, &marks::marked(st, at, mark), at, t);
    Some(LastResort {
        leaves: mark.kind,
        side: side_of(m.side),
        lines: m.texts.clone(),
        target: ctx.targets[t].mod_id.clone(),
        target_lines: lines_of(ctx, t),
        warning: marks::warning(ctx, m, &mark, Some((t, &chance))),
        miss: format!(
            "Any other result is fractured and holds the {} slot for good, and the craft has \
             failed.",
            side_word(m.side)
        ),
        chance,
    })
}

/// Why the route plans nothing more once a forge missed a target it was
/// awaited from: `missed` those that did not come.
pub(crate) fn missed_forge(ctx: &Ctx, missed: &[usize]) -> String {
    let names: Vec<String> =
        missed.iter().map(|&t| format!("`{}`", lines_of(ctx, t).join(" / "))).collect();
    format!(
        "the craft failed: the forge did not give {}, and what came instead is fractured and \
         holds the slot for good",
        names.join(" and ")
    )
}

impl Engine {
    /// For a guide whose last-resort switch is off: the last-resort mark
    /// that turning it on would make the next step on the item (the spec's
    /// "The offer"), the blueprint's start conditions left out, as for a
    /// craft in progress. `None` when it is on already, the guide's route
    /// has no such step, or another step comes first.
    pub fn last_resort_offer(
        &self,
        guide: &Guide,
        item: &Item,
    ) -> Result<Option<LastResortOffer>, GuideError> {
        let resolved =
            self.blueprint(&guide.blueprint)
                .ok_or_else(|| GuideError::UnknownBlueprint {
                    blueprint: guide.blueprint.clone(),
                })?;
        let blueprint = resolved.blueprint();
        let steps = &blueprint.steps;
        if guide.last_resort || blueprint.order() != Order::State {
            return Ok(None);
        }
        let switches = Switches {
            last_resort: true,
            ..guide.switches()
        };
        let ctx = self
            .context(item, &guide.targets, &guide.blocked, switches)
            .map_err(|refusal| GuideError::Refused { refusal })?;
        let mut st = State::new(item, &ctx.targets);
        let mut bindings = guide.bindings.clone();
        state_order::ensure_bindings(&ctx, &st, steps, &mut bindings);
        state_order::mark_waiting(&ctx, &mut st, steps, &bindings);
        let next = match state_order::next_step(&ctx, &st, steps, &bindings) {
            Ok(pick) if *steps[pick.index].get_ref().goal.get_ref() == Goal::LastResort => pick,
            _ => return Ok(None),
        };
        let step = state_order::view(&ctx, &st, steps, &bindings, next);
        // The route binds afresh, so its own first step is asked too: the
        // same one, carrying its place in that route.
        let (remainder, no_remainder) = match remainder_for(&ctx, resolved) {
            Err(rejection) => (None, Some(NoRemainder::CannotFinish { rejection })),
            Ok(r) => match r.steps.first() {
                Some(s) if s.last_resort == step.last_resort => (Some(r), None),
                // A target is missing, so there is a first step.
                first => {
                    let step = first.map(|s| s.id.clone()).unwrap_or_default();
                    (None, Some(NoRemainder::BeginsElsewhere { step }))
                }
            },
        };
        let step = remainder.as_ref().map_or(step, |r| r.steps[0].clone());
        Ok(Some(LastResortOffer {
            step,
            remainder,
            no_remainder,
        }))
    }
}
