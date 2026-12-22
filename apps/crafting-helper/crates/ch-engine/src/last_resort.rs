//! The last-resort mark in a state-ordered route
//! (docs/models/crafting-slots-spec.md, "The last-resort mark" and "Slot
//! accounting", "Awaited"): with the craft's last-resort switch on, a
//! modifier no safe way is left to remove becomes a Forgemark, and the
//! forge turns it into a missing target or into something else for good.
//! Here are the targets a mark on the item is left to ([`awaited`]), the
//! step itself, asked last and over what every other rule picks ([`pick`]),
//! and the offer to turn the switch on ([`Engine::last_resort_offer`]).
//!
//! The chance shown is one mark's own, as if it were forged alone: how
//! marks forged together exclude each other is not established. With two
//! Forgemarks on one side and one target missing, it is that of the first
//! mark in the item's order that can become the target. The other mark's own
//! chance is not counted, so the number can be a lower grade's while a
//! higher one sits beside it. With two targets waiting the chance is
//! unknown.

use std::collections::HashSet;

use ch_blueprint::catalogue::MarkKind;
use ch_blueprint::{Goal, Order, Side, Spanned, Step};
use ch_data::{Kind, Odds, Section};
use ch_item::Item;
use serde::Serialize;

use crate::context::{side_of, side_word, Ctx, Mark, State, Switches};
use crate::engine::Engine;
use crate::guide::{Guide, GuideError};
use crate::marks;
use crate::reroll::{self, is_swap_step};
use crate::route::{remainder_for, Route, StepView};
use crate::slots::{take_rank, Slots, SIDES, TAKE_RANKS};
use crate::state_order::{self, Bindings, Pick};

/// What a last-resort mark step marks, and for what
/// ([`StepView::last_resort`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LastResort {
    /// The mark it becomes, in its own slot: always a Forgemark for a target
    /// of the class's ordinary pool.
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
    /// were forged alone.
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
}

/// Whether the forge pool of a Forgemark of minimum modifier level `level`
/// holds target `t`, with the modifier at `gone` off the item: a target of
/// the ordinary pool, a tier at its floor or better the level reaches, and
/// no other modifier on the item of its family (`forgemark-ordinary-pool`,
/// `family-excludes`).
fn holds(ctx: &Ctx, st: &State, t: usize, level: Option<u32>, gone: Option<usize>) -> bool {
    let target = &ctx.targets[t];
    let shares = |family: &[String]| family.iter().any(|f| target.family.contains(f));
    target.section == Section::Normal
        && reroll::grade_reaches(ctx, t, level)
        && !st
            .mods
            .iter()
            .enumerate()
            .any(|(i, m)| Some(i) != gone && shares(&m.family))
}

/// Whether the mark can become target `t` at the forge: a Forgemark whose
/// pool holds it. An Upgrading one never does, nor one of a grade no
/// currency of the class leaves; a Bloodmark becomes a Bloodforged modifier
/// only.
fn can_become(ctx: &Ctx, st: &State, mark: &Mark, t: usize) -> bool {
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

/// The missing targets that still ask for a slot, in target order: those
/// that are not awaited.
pub(crate) fn to_place(ctx: &Ctx, st: &State) -> Vec<usize> {
    let mut missing = st.missing(ctx.targets.len());
    let waits = awaited(ctx, st);
    missing.retain(|t| !waits.iter().any(|(w, _)| w == t));
    missing
}

/// The modifiers on `side` a last-resort mark may take the place of, by
/// position in `st.mods`: in the item's order, the projected fillers last.
fn markable(ctx: &Ctx, st: &State, side: Kind) -> Vec<usize> {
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
/// without it, or why it is not taken; `None` where the switch is off or the
/// blueprint has no such step.
pub(crate) fn pick(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    upcoming: Option<&Pick>,
) -> Option<Result<Pick, String>> {
    if !ctx.last_resort {
        return None;
    }
    let index = steps
        .iter()
        .position(|s| *s.get_ref().goal.get_ref() == Goal::LastResort)?;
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

/// A target's lines as the data writes them, or its id.
pub(crate) fn lines_of(ctx: &Ctx, t: usize) -> Vec<String> {
    let id = &ctx.targets[t].mod_id;
    match ctx.data.find_mod(id) {
        Some(m) if !m.lines.is_empty() => m.lines.clone(),
        _ => vec![id.clone()],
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
        let remainder = remainder_for(&ctx, resolved)
            .ok()
            .filter(|r| r.steps.first().is_some_and(|s| s.last_resort == step.last_resort));
        let step = remainder.as_ref().map_or(step, |r| r.steps[0].clone());
        Ok(Some(LastResortOffer { step, remainder }))
    }
}
