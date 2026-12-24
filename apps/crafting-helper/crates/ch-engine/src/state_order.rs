//! State order (docs/models/crafting-slots-spec.md, "Route rules" and
//! "Projection"): for a blueprint with `order = "state"`, the next step is
//! the first in file order that is a candidate on the item as it stands
//! (its guard holds, its binding is made, its goal is not met, its side
//! rule finds a side and an alternative fits), unless a later candidate is a
//! certain removal and the first is not ("Certain removals first"), and
//! leaving out an Omen of Light step that waits for an add on its side ("A
//! wrong reveal waits for the same-side exalt"); the route preview is the
//! projection, the steps the craft takes if each one hits.
//!
//! Every number here is [`Slots`]'s. Listed blueprints never come here.

use std::collections::{BTreeMap, VecDeque};

use ch_blueprint::catalogue::{
    bones_for, entry, Currency, Effect, ItemGroup, OmenChange, GREATER_OMEN, SIDE_OMEN,
};
use ch_blueprint::{Action, Binding, Goal, Rarity as BpRarity, SideRule, Spanned, Step, When};
use ch_data::{Kind, Odds, Section};

use crate::bloodforged;
use crate::catalysing;
use crate::catalogue::data_entries;
use crate::conflict;
use crate::context::{
    condition_failures, item_rarity, kind_of, side_of, Ctx, Mark, ModInfo, Role, State,
};
use crate::flux;
use crate::last_resort::{self, LastResort};
use crate::marks;
use crate::odds::{
    add_sides, has_omen_change, is_essence_swap, mark_loss, step_odds, swap_removal_side,
    with_basis_note,
};
use crate::reroll::{self, is_swap_step};
use crate::route::{
    essence_adds, essence_fits_rarity, greater_fits, hardest, try_alternative, AltProblem,
    ChosenAction, Leaves, LordOmen, MarkLoss, Placed, Rejection, Skipped, SplitOutcome, Stall, StepHit,
    StepMiss, StepRisk, StepView,
};
use crate::slots::{
    at_risk, removable, take_rank, whittle_certain, Slots, Takes, SIDES, TAKE_RANKS,
};
use crate::swap;

/// A projection that reaches this many steps without finishing is looping
/// (the spec's "Step cap").
pub const STEP_CAP: usize = 16;

/// Step id to the target id its `essence`, `hardest` or `last-remaining`
/// binding chose.
pub(crate) type Bindings = BTreeMap<String, String>;

/// The position `Item::modifiers` gives a modifier the projection placed:
/// none.
const PROJECTED: usize = usize::MAX;

/// A step that is a candidate, as it would be taken.
pub(crate) struct Pick {
    /// Its position in the blueprint's steps.
    pub index: usize,
    /// The side its side rule resolved to; `None` for a step without one.
    pub side: Option<Kind>,
    /// The target its `essence`, `hardest` or `last-remaining` binding
    /// names.
    pub target: Option<usize>,
    /// The targets a hit may produce.
    pub aims: Vec<usize>,
    pub action: ChosenAction,
    /// A mark step of either kind: the position in the state's `mods` of the
    /// modifier it marks, and what it becomes.
    pub mark: Option<(usize, Mark)>,
    /// A last-resort mark step: the target it marks for. A forge step:
    /// every target left to a mark on the item, in target order.
    pub awaits: Vec<usize>,
}

/// The route preview: the steps, those never taken (with why, on the item
/// as it stands), and the bindings the projection made.
pub(crate) struct Projection {
    /// The steps up to the end, or up to a split removal, the last step
    /// then, whose outcomes carry the rest (`StepView::outcomes`).
    pub steps: Vec<StepView>,
    /// The item as each of `steps` finds it, one per step.
    pub states: Vec<State>,
    pub skipped: Vec<Skipped>,
    pub bindings: Bindings,
    /// Every outcome of every split removal finishes.
    pub complete: bool,
}

fn binding_of(step: &Step) -> Option<Binding> {
    step.bind.as_ref().map(|b| *b.get_ref())
}

/// The target the route's `kind` binding names, when it is made. Every step
/// with that binding shares it.
fn bound(ctx: &Ctx, steps: &[Spanned<Step>], bindings: &Bindings, kind: Binding) -> Option<usize> {
    steps
        .iter()
        .map(|s| s.get_ref())
        .filter(|s| binding_of(s) == Some(kind))
        .find_map(|s| bindings.get(s.id.get_ref()))
        .and_then(|m| ctx.target_index(m))
}

/// The target a step's own `essence`, `hardest` or `last-remaining` binding
/// names.
fn step_target(ctx: &Ctx, step: &Step, bindings: &Bindings) -> Option<usize> {
    match binding_of(step) {
        Some(Binding::Essence | Binding::Hardest | Binding::LastRemaining) => bindings
            .get(step.id.get_ref())
            .and_then(|m| ctx.target_index(m)),
        _ => None,
    }
}

fn bind_all(steps: &[Spanned<Step>], bindings: &mut Bindings, kind: Binding, mod_id: &str) {
    for s in steps.iter().map(|s| s.get_ref()) {
        if binding_of(s) == Some(kind) {
            bindings.insert(s.id.get_ref().clone(), mod_id.to_string());
        }
    }
}

/// Makes each binding the blueprint uses as soon as the item allows it, and
/// keeps one once made: `essence` on a Magic item (or a Rare one, for a
/// Perfect or special essence), to the first missing
/// target (in target order) an unblocked essence of the essence step adds
/// at its floor; `hardest` while a target is missing, to a missing
/// desecrated-section target first, else the one with the lowest add odds
/// (leaving out the essence's). `last-remaining` is made afresh on every
/// item, to the one missing target when exactly one is missing: kept like
/// `hardest`, a miss that leaves a second target missing would keep a
/// desecration bound to a target that is no longer the last. None is made to
/// a Bloodforged target, which only a Bloodmark places, nor does one count.
pub(crate) fn ensure_bindings(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &mut Bindings,
) {
    let uses = |kind: Binding| steps.iter().any(|s| binding_of(s.get_ref()) == Some(kind));
    let missing = bloodforged::missing_ordinary(ctx, st);
    // While a target only an essence or alloy adds is missing the item's one
    // crafted place is its (the spec's "A target only an essence or alloy
    // adds"): no other target takes an essence, and a claim made while it was
    // on the item is dropped.
    let kept = reroll::crafted_place_kept_for(ctx, st);
    if kept.is_some() {
        let held = bound(ctx, steps, bindings, Binding::Essence);
        if held.is_some_and(|t| Some(t) != kept && missing.contains(&t)) {
            for s in steps.iter().map(|s| s.get_ref()) {
                if binding_of(s) == Some(Binding::Essence) {
                    bindings.remove(s.id.get_ref());
                }
            }
        }
    }
    // On a Rare item only a Perfect or special essence (a swap) adds.
    if uses(Binding::Essence)
        && bound(ctx, steps, bindings, Binding::Essence).is_none()
        && matches!(st.rarity, Some(BpRarity::Magic | BpRarity::Rare))
    {
        let actions: Vec<&Action> = steps
            .iter()
            .map(|s| s.get_ref())
            .filter(|s| binding_of(s) == Some(Binding::Essence))
            .flat_map(|s| s.actions.iter().map(|a| a.get_ref()))
            .collect();
        // A normal target an essence also adds, or an essence-only one
        // (1.0.2), which nothing but its essence places: that one alone
        // while the crafted place is kept for it.
        let found = missing.iter().copied().find(|&t| {
            matches!(ctx.targets[t].section, Some(Section::Normal | Section::Essence))
                && kept.is_none_or(|k| k == t)
                && actions.iter().any(|a| essence_action_adds(ctx, st, a, t))
        });
        if let Some(t) = found {
            bind_all(
                steps,
                bindings,
                Binding::Essence,
                &ctx.targets[t].mod_id.clone(),
            );
        }
    }
    if uses(Binding::Hardest)
        && bound(ctx, steps, bindings, Binding::Hardest).is_none()
        && !missing.is_empty()
    {
        let claimed = bound(ctx, steps, bindings, Binding::Essence);
        // An essence-only target (1.0.2) is its essence's alone: no other
        // binding claims it.
        let own: Vec<usize> = missing
            .iter()
            .copied()
            .filter(|&t| ctx.targets[t].section != Some(Section::Essence))
            .collect();
        let free: Vec<usize> = own
            .iter()
            .copied()
            .filter(|&t| Some(t) != claimed)
            .collect();
        let pool = if free.is_empty() { &own } else { &free };
        let chosen = pool
            .iter()
            .copied()
            .find(|&t| ctx.targets[t].section == Some(Section::Desecrated))
            .or_else(|| hardest(ctx, st, pool));
        if let Some(t) = chosen {
            bind_all(
                steps,
                bindings,
                Binding::Hardest,
                &ctx.targets[t].mod_id.clone(),
            );
        }
    }
    if uses(Binding::LastRemaining) {
        for s in steps.iter().map(|s| s.get_ref()) {
            if binding_of(s) == Some(Binding::LastRemaining) {
                bindings.remove(s.id.get_ref());
            }
        }
        // An essence-only target (1.0.2) is its essence's alone: the last
        // target's desecration, reveal and Light never claim it.
        if let [last] = missing.as_slice() {
            if ctx.targets[*last].section == Some(Section::Essence) {
                return;
            }
            bind_all(
                steps,
                bindings,
                Binding::LastRemaining,
                &ctx.targets[*last].mod_id.clone(),
            );
        }
    }
}

/// Whether `action` is an unblocked essence that adds target `t` to the item
/// at its floor.
fn essence_action_adds(ctx: &Ctx, st: &State, action: &Action, t: usize) -> bool {
    let id = action.currency.get_ref().as_str();
    let Some(Currency::DataBacked(shape)) = Currency::of(id) else {
        return false;
    };
    let omen_blocked = action.omens.iter().any(|o| {
        let o = o.get_ref();
        o != SIDE_OMEN && o != GREATER_OMEN && ctx.is_blocked(o)
    });
    !ctx.is_blocked(id)
        && !omen_blocked
        && essence_fits_rarity(shape.effect, st.rarity, false)
        && essence_adds(ctx, st, &data_entries(ctx.data, id), shape.effect, t).is_some()
}

/// The missing targets the step could place: for the essence step, its
/// bound target; otherwise the normal-section ones, less the one the
/// route's essence binding claims.
pub(crate) fn placeable(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
) -> Vec<usize> {
    let missing = st.missing(ctx.targets.len());
    let claimed = bound(ctx, steps, bindings, Binding::Essence);
    // The safe swap places the target its currency aims at.
    if is_swap_step(step) {
        return reroll::swap_aim(ctx, st)
            .map(|(t, _)| t)
            .into_iter()
            .collect();
    }
    if binding_of(step) == Some(Binding::Essence) {
        return claimed
            .filter(|t| missing.contains(t))
            .into_iter()
            .collect();
    }
    missing
        .into_iter()
        .filter(|&t| ctx.targets[t].is_normal() && Some(t) != claimed)
        .collect()
}

/// `Err` with why when the step's goal is met (or it has none here).
fn goal_open(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    step: &Step,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
) -> Result<(), String> {
    let missing = st.missing(ctx.targets.len());
    let (open, why) = match *step.goal.get_ref() {
        Goal::AddWanted if is_swap_step(step) => (
            !placeable(ctx, st, step, steps, bindings).is_empty(),
            "no missing target is added by a swap currency that aims at it and is not blocked",
        ),
        Goal::AddWanted => (
            !placeable(ctx, st, step, steps, bindings).is_empty(),
            "no target it can place is missing",
        ),
        Goal::Fill => (true, ""),
        // A flux (the spec's "A flux in state order"): a missing target it
        // can place is a plain resistance one of its fluxes makes.
        Goal::Convert => {
            let can = placeable(ctx, st, step, steps, bindings);
            (
                step.actions
                    .iter()
                    .any(|a| flux::aim(ctx, a.get_ref().currency.get_ref(), &can).is_some()),
                "no missing target it can place is a resistance one of its fluxes makes",
            )
        }
        Goal::Desecrate if st.has_desecrated() => {
            (false, "a desecrated modifier is already on the item")
        }
        Goal::Desecrate => (
            step_target(ctx, step, bindings).is_some_and(|t| missing.contains(&t)),
            "its bound target is on the item",
        ),
        Goal::Reveal => (st.has_unrevealed(), "no unrevealed modifier"),
        Goal::RemoveUnwanted => (slots.any(|s| s.blocked), "no side is blocked"),
        // Every target missing is left to the forge: worth it only where it
        // frees a slot for one of them to be tried in first (the spec's
        // "While targets are awaited").
        Goal::RemoveDesecrated
            if !missing.is_empty() && last_resort::to_place(ctx, st).is_empty() =>
        {
            (
                st.mods.iter().any(|m| {
                    m.desecrated
                        && !m.unrevealed
                        && !matches!(m.role, Role::Wanted(_))
                        && missing.iter().any(|&t| {
                            // A Bloodforged target is never tried in a slot.
                            !ctx.targets[t].is_bloodforged() && ctx.targets[t].side == m.side
                        })
                }),
                "every missing target is left to the forge, and no wrong desecrated modifier \
                 holds a slot on its side",
            )
        }
        Goal::RemoveDesecrated => (st.has_desecrated(), "no desecrated modifier"),
        Goal::Fracture => (
            !st.mods.iter().any(|m| m.fractured),
            "a fractured modifier is on the item",
        ),
        // A Forgemark or Bloodmark is an unfractured modifier the route
        // keeps for the forge, so the item is never brought down to one
        // modifier nor rerolled beside it (the spec's "Marks as recovery").
        Goal::RemoveDown | Goal::Reroll if marks::any(st) => (
            false,
            "a Forgemark or Bloodmark is on the item, kept for the Forgemaster's Bench",
        ),
        Goal::Mark if !ctx.marks => (false, "the craft's marks switch is off"),
        Goal::Mark => (
            !marks::missed(ctx, st).is_empty(),
            "no missed desecrated or crafted modifier to mark",
        ),
        Goal::Forge if !marks::any(st) => (false, "no Forgemark or Bloodmark on the item"),
        Goal::Forge => (
            last_resort::unawaited(ctx, st).is_empty(),
            "a target is missing, and nothing can be marked after the forge",
        ),
        Goal::LastResort if !ctx.last_resort => (false, last_resort::SWITCH_OFF),
        Goal::LastResort => (!missing.is_empty(), "no target is missing"),
        Goal::RemoveDown => {
            let left = reroll::unfractured(st);
            if left.len() < 2 {
                (false, "at most one unfractured modifier is left")
            } else {
                (
                    left.iter().any(|&i| removable(&st.mods[i])),
                    "no unfractured modifier a removal may aim at",
                )
            }
        }
        Goal::Reroll => match reroll::reroll_one(st) {
            None => (false, "the item holds no single unfractured modifier"),
            Some(i) if matches!(st.mods[i].role, Role::Wanted(_)) => {
                (false, "its one unfractured modifier is a target")
            }
            Some(i) if st.mods[i].unrevealed => {
                (false, "its one unfractured modifier is unrevealed")
            }
            Some(_) => (!missing.is_empty(), "no target is missing"),
        },
        other => {
            return Err(format!(
                "a state-ordered route has no rule for a `{}` step",
                other.name()
            ))
        }
    };
    if open {
        Ok(())
    } else {
        Err(why.to_string())
    }
}

/// The side the step's side rule resolves to; `Ok(None)` for a step
/// without `side`.
fn resolve_side(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    step: &Step,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
) -> Result<Option<Kind>, String> {
    if let Some(side) = &step.side {
        return Ok(Some(kind_of(*side.get_ref())));
    }
    let Some(rule) = step.side_rule.as_ref().map(|r| *r.get_ref()) else {
        return Ok(None);
    };
    // Of `sides`, the side of the first of `targets` on one of them.
    let first_side = |targets: &[usize], sides: &[Kind]| {
        targets
            .iter()
            .map(|&t| ctx.targets[t].side)
            .find(|s| sides.contains(s))
    };
    match rule {
        SideRule::Target => {
            if let Some(t) = step_target(ctx, step, bindings) {
                return Ok(Some(ctx.targets[t].side));
            }
            let can = placeable(ctx, st, step, steps, bindings);
            let counts = SIDES.map(|s| {
                if slots.on(s).open {
                    can.iter().filter(|&&t| ctx.targets[t].side == s).count()
                } else {
                    0
                }
            });
            let best = counts.into_iter().max().unwrap_or(0);
            if best == 0 {
                return Err("no open side has a target it can place".to_string());
            }
            let tied: Vec<Kind> = SIDES
                .into_iter()
                .zip(counts)
                .filter(|(_, n)| *n == best)
                .map(|(s, _)| s)
                .collect();
            Ok(first_side(&can, &tied))
        }
        SideRule::Close => SIDES
            .into_iter()
            .find(|&s| slots.on(s).closable)
            .map(Some)
            .ok_or_else(|| "no side is closable".to_string()),
        SideRule::Blocked => blocked_side(ctx, st, slots)
            .map(Some)
            .ok_or_else(|| "no side is blocked".to_string()),
        // A side holding a removable non-target: one whose unfractured
        // modifiers are all non-targets first, then the one with more
        // removable non-targets, then the prefix side.
        SideRule::Unwanted => SIDES
            .into_iter()
            .enumerate()
            .filter_map(|(order, side)| {
                let on: Vec<&ModInfo> = st.mods.iter().filter(|m| m.side == side).collect();
                let count = on.iter().filter(|m| removable(m)).count();
                let holds_target = on
                    .iter()
                    .any(|m| !m.fractured && matches!(m.role, Role::Wanted(_)));
                (count > 0).then_some(((holds_target, usize::MAX - count, order), side))
            })
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, side)| Some(side))
            .ok_or_else(|| "no side holds a removable non-target".to_string()),
        // Only a Bloodforged target asks for one (the spec's "A Bloodforged
        // target"): a Bloodvial replaces a suffix.
        SideRule::ToMark => {
            bloodforged::suffix_to_mark(ctx, st).map(|()| Some(Kind::Suffix))
        }
        // The side of the swap's Crystallisation omen, not where its
        // modifier lands ([`lands_on`]).
        SideRule::Safe => {
            let aim = if is_swap_step(step) {
                reroll::swap_aim(ctx, st)
            } else {
                step_target(ctx, step, bindings).map(|t| {
                    let adds = step
                        .actions
                        .iter()
                        .map(|a| a.get_ref())
                        .find(|a| essence_action_adds(ctx, st, a, t));
                    let id = adds.map_or(String::new(), |a| a.currency.get_ref().clone());
                    (t, id)
                })
            };
            aim.map(|(t, id)| Some(omen_side(ctx, st, &id, t)))
                .ok_or_else(|| "no missing target a swap currency adds".to_string())
        }
    }
}

/// The side `safe` gives the Crystallisation omen of `currency`, adding
/// target `t`: [`reroll::safe_side`]'s, but never the other side while the
/// removal could take an unrevealed desecrated modifier there
/// ([`swap_on_unrevealed`] says why). Under a `forced` conflict the removal
/// takes the conflicting modifier alone.
fn omen_side(ctx: &Ctx, st: &State, currency: &str, t: usize) -> Kind {
    let own = ctx.targets[t].side;
    let side = reroll::safe_side(ctx, st, currency, t);
    let unrevealed = || {
        at_risk(st, Takes::Any(Some(side)))
            .into_iter()
            .any(|i| st.mods[i].unrevealed)
    };
    if side != own && conflict::forced_removal(ctx, st, currency, Some(t)).is_none() && unrevealed()
    {
        return own;
    }
    side
}

/// The side the step's modifier lands on, `resolved` being what its side
/// rule gave: under `safe` its target's, since that rule names the omen's
/// side only (the spec's "Side rules").
fn lands_on(ctx: &Ctx, step: &Step, resolved: Option<Kind>, target: Option<usize>) -> Option<Kind> {
    match step.side_rule.as_ref().map(|r| *r.get_ref()) {
        Some(SideRule::Safe) => target.map(|t| ctx.targets[t].side),
        _ => resolved,
    }
}

/// The side the `blocked` side rule names: of the blocked ones the shortest
/// of slots, then the first missing target's.
pub(crate) fn blocked_side(ctx: &Ctx, st: &State, slots: &Slots) -> Option<Kind> {
    let blocked: Vec<Kind> = SIDES.into_iter().filter(|&s| slots.on(s).blocked).collect();
    let deficit = |s: Kind| slots.on(s).need as isize - slots.on(s).free as isize;
    let best = blocked.iter().map(|&s| deficit(s)).max()?;
    let tied: Vec<Kind> = blocked.into_iter().filter(|&s| deficit(s) == best).collect();
    st.missing(ctx.targets.len())
        .into_iter()
        .map(|t| ctx.targets[t].side)
        .find(|s| tied.contains(s))
        .or(tied.first().copied())
}

/// Whether the item's class has a desecrated-section modifier on `side` at
/// the item's level (the craft window's Desecrated group): the
/// last-target desecration's pool condition.
fn has_desecration_pool(ctx: &Ctx, side: Kind) -> bool {
    ctx.data
        .valid_mods(ctx.variant, ctx.item_level)
        .desecrated
        .iter()
        .any(|m| m.kind == side)
}

fn no_desecration_pool(ctx: &Ctx, side: Kind) -> String {
    format!(
        "no desecrated {} modifier on {} at item level {}",
        side_of(side).name(),
        ctx.data.class.as_str(),
        ctx.item_level
    )
}

/// The names of what the player blocked that the step's alternatives need
/// for a desecration on `side`: every bone that fits the item, and each
/// omen (`side-omen` as that side's Necromancy omen).
fn blocked_names(ctx: &Ctx, step: &Step, side: Kind) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    let mut add = |name: &'static str| {
        if !names.contains(&name) {
            names.push(name);
        }
    };
    for action in step.actions.iter().map(|a| a.get_ref()) {
        let id = action.currency.get_ref().as_str();
        let currency = Currency::of(id);
        match currency {
            Some(Currency::Desecrate) => {
                let bones = ItemGroup::of_class(ctx.data.class.as_str())
                    .map(|g| bones_for(g, ctx.item_level))
                    .unwrap_or_default();
                if !bones.is_empty() && bones.iter().all(|b| ctx.is_blocked(b.id)) {
                    bones.iter().for_each(|b| add(b.name));
                }
            }
            Some(Currency::Static(e)) if ctx.is_blocked(e.id) => add(e.name),
            _ => {}
        }
        for omen in action.omens.iter().map(|o| o.get_ref().as_str()) {
            let resolved = if omen == SIDE_OMEN {
                currency.and_then(|c| c.side_omen(side_of(side)))
            } else {
                entry(omen)
            };
            if let Some(e) = resolved.filter(|e| ctx.is_blocked(e.id)) {
                add(e.name);
            }
        }
    }
    names
}

/// `a`, `a and b`, `a, b and c`.
fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Why the last-target desecration is not the step taken, in words, when
/// the rule applies (a rare with no desecrated modifier, unrevealed ones
/// included, and exactly one target missing) and the step at `picked`
/// comes after the blueprint's `last-remaining` desecration, so was taken
/// in its place (docs/models/crafting-slots-spec.md, "The last-target
/// desecration"): no pool on the target's side, the bone or the
/// Necromancy omen blocked, or the engine's own reason. `None` otherwise;
/// the steps before it (a reveal, Omen of Light, a removal) clear the way
/// for it rather than replace it.
fn desecration_passed_over(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    picked: usize,
) -> Option<String> {
    if st.rarity != Some(BpRarity::Rare) || st.has_desecrated() {
        return None;
    }
    let missing = bloodforged::missing_ordinary(ctx, st);
    let [last] = missing.as_slice() else {
        return None;
    };
    let index = steps.iter().position(|s| {
        let s = s.get_ref();
        *s.goal.get_ref() == Goal::Desecrate && binding_of(s) == Some(Binding::LastRemaining)
    })?;
    if picked <= index {
        return None;
    }
    let slots = Slots::new(st, ctx);
    let why = evaluate(ctx, st, &slots, steps, index, bindings).err()?;
    let side = ctx.targets[*last].side;
    if !has_desecration_pool(ctx, side) {
        return Some(no_desecration_pool(ctx, side));
    }
    let blocked = blocked_names(ctx, steps[index].get_ref(), side);
    if !blocked.is_empty() {
        return Some(format!("{} blocked", and_list(&blocked)));
    }
    Some(why)
}

/// What a removal alternative takes.
pub(crate) fn takes(action: &ChosenAction) -> Takes {
    if has_omen_change(action, OmenChange::DesecratedOnly) {
        Takes::Desecrated
    } else {
        Takes::Any(action.side.map(kind_of))
    }
}

fn is_whittle(action: &ChosenAction) -> bool {
    has_omen_change(action, OmenChange::RemoveLowestLevel)
}

/// The modifier the whittle `action` of a step on `side` is certain to
/// take, by the Erasure omen beside it when it has one ([`whittle_certain`]).
fn whittled(st: &State, side: Option<Kind>, action: &ChosenAction) -> Option<usize> {
    whittle_certain(st, side, action.side.map(kind_of))
}

/// Whether the alternative is a plain Chaos Orb's add on an `add-wanted`
/// step (the spec's "Regal, Alchemy and Chaos in state order"): neither a
/// whittle, the reroll nor a swap currency.
fn is_chaos_add(step: &Step, action: &ChosenAction) -> bool {
    action.effect == Effect::Swap
        && !action.data_backed
        && !is_whittle(action)
        && *step.goal.get_ref() == Goal::AddWanted
}

/// Why the safe swap `action`, adding target `t`, does not fit over an
/// unrevealed desecrated modifier, whichever target that one waits for: its
/// Crystallisation omen would keep the removal to a side with one, or, with
/// or without the omen, the removal has nothing else to take. That modifier
/// was paid for and is yet to be revealed, so on its own it is no
/// reason to swap. That the removal can take one is a
/// simulator (Craft of Exile 2) result, not measured in game (the spec's
/// `crystallisation-special-essences`). With another modifier to take, the
/// plain alternative is left as it is without the omen: the unrevealed one
/// then counts as a non-target, and the step's `swap` says it may go.
fn swap_on_unrevealed(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    t: usize,
) -> Option<&'static str> {
    let (risk, _) = reroll::swap_at_risk(ctx, st, action, t);
    let unrevealed = risk.iter().filter(|&&i| st.mods[i].unrevealed).count();
    if unrevealed == 0 {
        None
    } else if action.side.is_some() {
        Some("its omen would keep the removal to a side with an unrevealed modifier")
    } else {
        (unrevealed == risk.len())
            .then_some("its removal has only an unrevealed modifier to take")
    }
}

/// Whether alternative `index` fits the item (the spec's "Fitting" rules on
/// top of the blocked list and the placeholders).
#[allow(clippy::too_many_arguments)]
fn fit(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    step: &Step,
    index: usize,
    side: Option<Kind>,
    target: Option<usize>,
    essence_for: Option<usize>,
    can: &[usize],
) -> Result<ChosenAction, AltProblem> {
    let goal = *step.goal.get_ref();
    let action = step.actions[index].get_ref();
    let greater = greater_fits(ctx, st, goal, side, can);
    // A state-ordered desecration is bound (`hardest`, `last-remaining`);
    // its lord omen never waits.
    let lord = target.map_or(LordOmen::Nothing, |t| LordOmen::of_target(ctx, t));
    let chosen = try_alternative(
        ctx,
        st,
        index,
        action,
        side.map(side_of),
        greater,
        &lord,
        essence_for,
    )?;
    let unfit = |why: &str| Err(AltProblem::Unfit(format!("`{}`: {why}", chosen.currency)));
    let rarity = st.rarity;
    match chosen.effect {
        Effect::Upgrade if chosen.data_backed => {
            let Some(t) = essence_for else {
                return unfit("an essence needs the step's essence binding");
            };
            if rarity != Some(BpRarity::Magic) {
                return unfit("an essence needs a magic item");
            }
            let side = ctx.targets[t].side;
            let rare = ch_data::item_affix_limits(ctx.item, &item_rarity(BpRarity::Rare));
            if rare.is_none_or(|l| l.on(side) <= st.count(side)) {
                return unfit("no free slot where its modifier lands");
            }
            Ok(chosen)
        }
        // The safe swap: the currency of the target it aims at, whose
        // conflict and the one-crafted limit `try_alternative` checked
        // (the spec's "Safe swaps").
        Effect::Swap if chosen.data_backed && is_swap_step(step) => {
            if rarity != Some(BpRarity::Rare) {
                return unfit("a swap currency needs a rare item");
            }
            // `can` is the one target it aims at.
            let misfit = |&t: &usize| {
                reroll::swap_misfit(ctx, st, &chosen, t)
                    .or_else(|| swap_on_unrevealed(ctx, st, &chosen, t))
            };
            match can.first().and_then(misfit) {
                Some(why) => unfit(why),
                None => Ok(chosen),
            }
        }
        // The reroll's Chaos Orb replaces the one unfractured modifier (the
        // spec's "Chaos reroll").
        Effect::Swap if !chosen.data_backed && goal == Goal::Reroll => {
            if rarity != Some(BpRarity::Rare) {
                return unfit("it needs a rare item");
            }
            let adds = reroll::chaos_placeable(ctx, st, can);
            if adds.is_empty() {
                return unfit("no missing target it can add");
            }
            if !adds
                .iter()
                .any(|&t| reroll::grade_reaches(ctx, t, chosen.min_modifier_level))
            {
                return unfit(
                    "its minimum modifier level is above every tier it could add a target at",
                );
            }
            Ok(chosen)
        }
        Effect::Fracture => match crate::fracture::fracture_fits(st) {
            Ok(()) => Ok(chosen),
            Err(why) => unfit(&why),
        },
        // A flux (the spec's "A flux in state order"): none of its own type
        // on the item (`try_alternative` refused that), a missing target of
        // its type, and a match it may turn that is no target.
        Effect::Convert if goal == Goal::Convert => {
            let Some(aim) = flux::aim(ctx, &chosen.uses, can) else {
                return unfit("no missing target it can place is the resistance it makes");
            };
            if let Some(why) = flux::below_floor(ctx, st, &chosen.uses, aim) {
                return unfit(&why);
            }
            if flux::turned(ctx, st, &chosen.uses, aim).is_none() {
                return unfit(
                    "no resistance it converts is on the item but a target or a fractured one",
                );
            }
            Ok(chosen)
        }
        // A Perfect or special essence on a Rare item: it removes a
        // modifier, like a Chaos Orb, then adds its own (the spec's
        // "Certain removals first", engine-only).
        Effect::Swap if is_essence_swap(&chosen) => {
            let Some(t) = essence_for else {
                return unfit("an essence needs the step's essence binding");
            };
            if rarity != Some(BpRarity::Rare) {
                return unfit("a Perfect or special essence needs a rare item");
            }
            let Some(taken) = swap_takes(ctx, st, &chosen, t) else {
                return unfit("no modifier its removal could take on its side");
            };
            let side = ctx.targets[t].side;
            let left = st.count(side) - usize::from(st.mods[taken].side == side);
            if left >= st.limits.on(side) {
                return unfit("no room for its modifier once the removal is made");
            }
            Ok(chosen)
        }
        // A Regal Orb lands like an exalt under the rare caps once the
        // item turns rare (the spec's "Regal, Alchemy and Chaos in state
        // order", `regal-adds-one`).
        Effect::Add | Effect::Augment | Effect::Transmute | Effect::Upgrade
            if !chosen.data_backed =>
        {
            let needs = match chosen.effect {
                Effect::Add => BpRarity::Rare,
                Effect::Augment | Effect::Upgrade => BpRarity::Magic,
                _ => BpRarity::Normal,
            };
            if rarity != Some(needs) {
                return unfit(&format!("it needs a {} item", needs.name()));
            }
            if chosen.effect == Effect::Add
                && chosen.side.is_none()
                && slots.two_open_one_reserved()
            {
                return unfit("an exalt without a side omen could take the reserved side's slot");
            }
            let lands: Vec<Kind> = add_sides(ctx, st, &chosen)
                .into_iter()
                .filter(|s| side.is_none_or(|r| r == *s))
                .collect();
            if lands.is_empty() {
                return unfit("no free slot where it lands");
            }
            if goal == Goal::AddWanted && !can.iter().any(|&t| lands.contains(&ctx.targets[t].side))
            {
                return unfit("no target it can place where it lands");
            }
            Ok(chosen)
        }
        Effect::Desecrate => {
            if rarity != Some(BpRarity::Rare) {
                return unfit("it needs a rare item");
            }
            match side {
                None => unfit("it needs a side"),
                Some(s) if slots.on(s).free == 0 => unfit("no free slot on its side"),
                Some(s)
                    if binding_of(step) == Some(Binding::LastRemaining)
                        && !has_desecration_pool(ctx, s) =>
                {
                    unfit(&no_desecration_pool(ctx, s))
                }
                Some(_) => Ok(chosen),
            }
        }
        Effect::Reveal => {
            if st.has_unrevealed() {
                Ok(chosen)
            } else {
                unfit("nothing to reveal")
            }
        }
        Effect::Remove if !chosen.data_backed => {
            if !matches!(rarity, Some(BpRarity::Magic | BpRarity::Rare)) {
                return unfit("it needs a magic or rare item");
            }
            if has_omen_change(&chosen, OmenChange::RemoveTwo) {
                return unfit("a state-ordered route has no rule for removing two");
            }
            if let Some(omen_side) = chosen.side.map(kind_of) {
                let protects = st.mods.iter().any(|m| {
                    m.side == omen_side.other() && !m.fractured && matches!(m.role, Role::Wanted(_))
                });
                if !protects {
                    return unfit("the other side holds no target to protect");
                }
            }
            if at_risk(st, takes(&chosen)).is_empty() {
                return unfit("nothing it could take");
            }
            Ok(chosen)
        }
        Effect::Swap if !chosen.data_backed && is_whittle(&chosen) => {
            if whittled(st, side, &chosen).is_none() {
                return unfit(if st.mods.iter().any(|m| m.mark.is_some()) {
                    "the whittle is not certain beside a Forgemark or Bloodmark \
                     (whittling-beside-mark: not established)"
                } else {
                    "the whittle is not certain"
                });
            }
            // The first annulment after it that fits decides: the whittle
            // is worth it only when that annulment could take a target.
            for later in index + 1..step.actions.len() {
                let currency = step.actions[later].get_ref().currency.get_ref().as_str();
                if !matches!(Currency::of(currency), Some(Currency::Static(e)) if e.effect == Effect::Remove)
                {
                    continue;
                }
                let Ok(annul) = fit(ctx, st, slots, step, later, side, target, essence_for, can)
                else {
                    continue;
                };
                let risks = at_risk(st, takes(&annul))
                    .into_iter()
                    .any(|i| matches!(st.mods[i].role, Role::Wanted(_)));
                return if risks {
                    Ok(chosen)
                } else {
                    unfit("no annulment that fits could take a target")
                };
            }
            unfit("no annulment that fits could take a target")
        }
        // An Orb of Alchemy makes a normal item rare with four modifiers
        // (`alchemy-four-modifiers`); what it keeps on a magic one is not
        // stated, so it is not used there (the spec's "Regal, Alchemy and
        // Chaos in state order").
        Effect::Alchemy => match rarity {
            Some(BpRarity::Normal) => Ok(chosen),
            Some(BpRarity::Magic) => unfit("what it keeps on a magic item is not stated"),
            _ => unfit("it needs a normal item"),
        },
        // A plain Chaos Orb on an `add-wanted` step, the reroll's add
        // generalised: every modifier its removal may take is a non-target,
        // and a missing target can be added whichever it takes (the spec's
        // "Regal, Alchemy and Chaos in state order"). The whittle and the
        // reroll keep their own arms above.
        Effect::Swap if !chosen.data_backed && goal == Goal::AddWanted => {
            if rarity != Some(BpRarity::Rare) {
                return unfit("it needs a rare item");
            }
            // A lone fractured modifier: the orb adds and removes nothing
            // (`chaos-only-fractured-adds`).
            let risk = reroll::unfractured(st);
            if risk.is_empty() && !reroll::only_fractured(st) {
                return unfit("nothing its removal could take");
            }
            if let Some(t) = risk.iter().find_map(|&i| match st.mods[i].role {
                Role::Wanted(t) => Some(t),
                _ => None,
            }) {
                return unfit(&format!(
                    "its removal may take a target (`{}`)",
                    ctx.targets[t].mod_id
                ));
            }
            let adds = reroll::chaos_add_placeable(ctx, st, can);
            if adds.is_empty() {
                return unfit("no missing target it can add whichever modifier its removal takes");
            }
            if !adds
                .iter()
                .any(|&t| reroll::grade_reaches(ctx, t, chosen.min_modifier_level))
            {
                return unfit(
                    "its minimum modifier level is above every tier it could add a target at",
                );
            }
            Ok(chosen)
        }
        _ => unfit("a state-ordered route has no rule for it"),
    }
}

/// Why the step's guard does not hold on the item, or `None`.
pub(crate) fn guard_fails(ctx: &Ctx, st: &State, step: &Step) -> Option<String> {
    let failed = condition_failures(step.guard.as_ref()?.get_ref(), ctx, st);
    (!failed.is_empty()).then(|| format!("its guard does not hold ({})", failed.join("; ")))
}

/// The target the step at `index` is bound to when its guard, its binding
/// and its goal let it be taken, before its side and its alternatives are
/// asked.
fn step_open(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &[Spanned<Step>],
    index: usize,
    bindings: &Bindings,
) -> Result<Option<usize>, String> {
    let step = steps[index].get_ref();
    if let Some(why) = guard_fails(ctx, st, step) {
        return Err(why);
    }
    let target = step_target(ctx, step, bindings);
    let binds_one = matches!(
        binding_of(step),
        Some(Binding::Essence | Binding::Hardest | Binding::LastRemaining)
    );
    if step.when.as_ref().map(|w| *w.get_ref()) == Some(When::Bound)
        && binds_one
        && target.is_none()
    {
        return Err("its binding is not made".to_string());
    }
    goal_open(ctx, st, slots, step, steps, bindings)?;
    Ok(target)
}

/// [`fit`], with a slam that names Omen of Catalysing Exaltation read as not
/// listed (`None`) unless it fits and is on offer, its catalyst then chosen
/// for `aims` (the spec's "Catalysing Exaltation in state order").
#[allow(clippy::too_many_arguments)]
fn fit_listed(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    step: &Step,
    index: usize,
    side: Option<Kind>,
    target: Option<usize>,
    essence_for: Option<usize>,
    can: &[usize],
) -> Option<Result<ChosenAction, AltProblem>> {
    let action = step.actions[index].get_ref();
    let fits = || fit(ctx, st, slots, step, index, side, target, essence_for, can);
    if !catalysing::is_slam(action) {
        return Some(fits());
    }
    if !catalysing::switched_on(ctx, action) {
        return None;
    }
    let aims = target.map_or_else(|| can.to_vec(), |t| vec![t]);
    catalysing::offered(ctx, st, fits().ok()?, &aims).map(Ok)
}

/// The id of the first step that can put a missing target of `side` into a
/// free slot there: an `add-wanted` step (the safe swap aside) or a
/// `desecrate` one, one with `side = "target"` and no binding asked for that
/// side (the spec's "The last-resort mark", condition 5).
pub(crate) fn places_on<'a>(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &'a [Spanned<Step>],
    bindings: &Bindings,
    side: Kind,
) -> Option<&'a str> {
    if st.rarity == Some(BpRarity::Rare) && slots.on(side).free == 0 {
        return None;
    }
    let fits = |index: usize| -> bool {
        let step = steps[index].get_ref();
        let goal = *step.goal.get_ref();
        if !matches!(goal, Goal::AddWanted | Goal::Desecrate) || is_swap_step(step) {
            return false;
        }
        let Ok(target) = step_open(ctx, st, slots, steps, index, bindings) else {
            return false;
        };
        let mut can = placeable(ctx, st, step, steps, bindings);
        can.retain(|&t| ctx.targets[t].side == side);
        let here = match goal {
            Goal::Desecrate => target.is_some_and(|t| ctx.targets[t].side == side),
            _ => !can.is_empty(),
        };
        let asked = step.side_rule.as_ref().map(|r| *r.get_ref()) == Some(SideRule::Target);
        let at = if asked && target.is_none() {
            Some(side)
        } else {
            match resolve_side(ctx, st, slots, step, steps, bindings) {
                Ok(at) => at,
                Err(_) => return false,
            }
        };
        let essence_for = (binding_of(step) == Some(Binding::Essence)).then_some(target).flatten();
        here && lands_on(ctx, step, at, target).is_none_or(|s| s == side)
            && (0..step.actions.len())
                .filter_map(|i| fit_listed(ctx, st, slots, step, i, at, target, essence_for, &can))
                .any(|chosen| chosen.is_ok())
    };
    (0..steps.len())
        .find(|&i| fits(i))
        .map(|i| steps[i].get_ref().id.get_ref().as_str())
}

/// The step at `index` as a candidate on the item, or why it is not one. The
/// last-resort mark never is one here: [`next_step`] asks it over what the
/// other steps give.
pub(crate) fn evaluate(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &[Spanned<Step>],
    index: usize,
    bindings: &Bindings,
) -> Result<Pick, String> {
    let step = steps[index].get_ref();
    let target = step_open(ctx, st, slots, steps, index, bindings)?;
    match *step.goal.get_ref() {
        Goal::Mark => return marks::mark_pick(ctx, st, slots, steps, index, bindings),
        Goal::LastResort => {
            return Err("it is asked last, over the step the others give".to_string())
        }
        Goal::Forge => return Ok(marks::forge_pick(ctx, st, index)),
        _ => {}
    }
    let side = resolve_side(ctx, st, slots, step, steps, bindings)?;
    let essence_for = (binding_of(step) == Some(Binding::Essence))
        .then_some(target)
        .flatten();
    let can = placeable(ctx, st, step, steps, bindings);
    let mut blocked = 0;
    let mut listed = 0;
    let mut reasons = Vec::new();
    // The safe swap's alternatives that fit: the first whose removal is
    // certain, else the first (the spec's "Safe swaps", "With a
    // Crystallisation omen").
    let mut swap: Option<ChosenAction> = None;
    for i in 0..step.actions.len() {
        let Some(chosen) = fit_listed(ctx, st, slots, step, i, side, target, essence_for, &can)
        else {
            continue;
        };
        listed += 1;
        match chosen {
            Ok(action) if is_swap_step(step) => {
                let certain = can
                    .first()
                    .is_some_and(|&t| reroll::swap_loss(ctx, st, &action, t).0 == 0);
                if certain {
                    swap = Some(action);
                    break;
                }
                swap.get_or_insert(action);
            }
            // The reroll aims at the targets its Chaos Orb can add.
            Ok(action) if *step.goal.get_ref() == Goal::Reroll => {
                let aims = reroll::chaos_placeable(ctx, st, &can)
                    .into_iter()
                    .filter(|&t| reroll::grade_reaches(ctx, t, action.min_modifier_level))
                    .collect();
                return Ok(Pick {
                    index,
                    side,
                    target,
                    aims,
                    action,
                    mark: None,
                    awaits: Vec::new(),
                });
            }
            // A plain Chaos Orb's add aims at the targets it can add
            // whichever modifier its removal takes, in target order.
            Ok(action) if is_chaos_add(step, &action) => {
                let aims = reroll::chaos_add_placeable(ctx, st, &can)
                    .into_iter()
                    .filter(|&t| reroll::grade_reaches(ctx, t, action.min_modifier_level))
                    .collect();
                return Ok(Pick {
                    index,
                    side,
                    target,
                    aims,
                    action,
                    mark: None,
                    awaits: Vec::new(),
                });
            }
            // A flux aims at the first missing target of its type.
            Ok(action) if *step.goal.get_ref() == Goal::Convert => {
                let aims = flux::aim(ctx, &action.uses, &can).into_iter().collect();
                return Ok(Pick {
                    index,
                    side,
                    target,
                    aims,
                    action,
                    mark: None,
                    awaits: Vec::new(),
                });
            }
            Ok(action) => {
                let aims = target.map_or(can, |t| vec![t]);
                return Ok(Pick {
                    index,
                    side: lands_on(ctx, step, side, target),
                    target,
                    aims,
                    action,
                    mark: None,
                    awaits: Vec::new(),
                });
            }
            Err(AltProblem::Blocked) => blocked += 1,
            Err(AltProblem::Unfit(why)) => reasons.push(why),
        }
    }
    // It aims at its target, on that target's side, whichever side its omen
    // keeps the removal to.
    if let Some(action) = swap {
        return Ok(Pick {
            index,
            side: can.first().map(|&t| ctx.targets[t].side),
            target: can.first().copied(),
            aims: can,
            action,
            mark: None,
            awaits: Vec::new(),
        });
    }
    if step.actions.is_empty() {
        Err("it has no action".to_string())
    } else if listed == 0 {
        Err("no alternative is on offer".to_string())
    } else if blocked == listed {
        Err("every alternative is blocked".to_string())
    } else {
        Err(format!("no alternative fits ({})", reasons.join("; ")))
    }
}

/// Why the `remove-desecrated` step at `index`, guarded by
/// `desecrated_unwanted = true`, waits (the spec's "A wrong reveal waits for
/// the same-side exalt"), or `None`: an add on its side can still be made
/// ([`same_side_add`]). Keeping that modifier through the add keeps its
/// families out of the add's pool; Omen of Light comes once the side is
/// done.
fn light_waits(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &[Spanned<Step>],
    index: usize,
    bindings: &Bindings,
) -> Option<String> {
    let step = steps[index].get_ref();
    let guarded = step
        .guard
        .as_ref()
        .and_then(|g| g.get_ref().desecrated_unwanted.as_ref())
        .is_some_and(|b| *b.get_ref());
    if *step.goal.get_ref() != Goal::RemoveDesecrated || !guarded {
        return None;
    }
    same_side_add(ctx, st, slots, steps, bindings).map(|add| {
        format!("it waits for `{add}`, an add on the revealed desecrated modifier's side")
    })
}

/// What an Omen of Light step and a mark step both wait for: the id of the
/// first `add-wanted` step that is a candidate on the side of a revealed
/// desecrated modifier that is not a target, with a free slot there (a step
/// without a side: one that can place a missing target there).
pub(crate) fn same_side_add<'a>(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &'a [Spanned<Step>],
    bindings: &Bindings,
) -> Option<&'a str> {
    let open: Vec<Kind> = st
        .mods
        .iter()
        .filter(|m| m.desecrated && !m.unrevealed && !matches!(m.role, Role::Wanted(_)))
        .map(|m| m.side)
        .filter(|&s| slots.on(s).free > 0)
        .collect();
    if open.is_empty() {
        return None;
    }
    steps.iter().enumerate().find_map(|(i, s)| {
        if *s.get_ref().goal.get_ref() != Goal::AddWanted {
            return None;
        }
        let pick = evaluate(ctx, st, slots, steps, i, bindings).ok()?;
        let there = match pick.side {
            Some(side) => open.contains(&side),
            None => pick
                .aims
                .iter()
                .any(|&t| open.contains(&ctx.targets[t].side)),
        };
        there.then(|| s.get_ref().id.get_ref().as_str())
    })
}

/// The next step, or every step's reason (`` `id`: why ``): the first
/// candidate in file order, unless it is not a certain removal (nor a
/// certain convert, the spec's "A flux in state order") and a later
/// candidate is a `remove-unwanted` step (or an essence swap) that is; then
/// the first such later one (the spec's "Certain removals first"). An Omen
/// of Light step that waits for a same-side add is passed over. The safe
/// swap is not picked by file order: it is the next step when the item as
/// it stands is where the spec's "Safe swaps" places it ([`safe_swap`]).
/// With no target missing only the forge step is picked (the spec's "Marks
/// as recovery"), and with a Bloodforged one alone missing only it and the
/// fill that gives a Bloodvial a suffix: nothing else could bring that
/// target, and a removal would only risk what is there. A step [`marks::silent`] on the item gives no reason. The
/// last-resort mark is asked last, and takes the place of what all of this
/// gives where the spec's "The last-resort mark" says so
/// ([`last_resort::pick`]).
pub(crate) fn next_step(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
) -> Result<Pick, Vec<String>> {
    next_step_with(ctx, st, steps, bindings, true)
}

/// [`next_step`]; `swaps` false leaves the safe swap out (the projection
/// [`swap_spot`] walks).
fn next_step_with(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    swaps: bool,
) -> Result<Pick, Vec<String>> {
    let without = next_without_last_resort(ctx, st, steps, bindings, swaps);
    match last_resort::pick(ctx, st, steps, bindings, without.as_ref().ok()) {
        Some(Ok(pick)) => Ok(pick),
        Some(Err(why)) => without.map_err(|mut reasons| {
            reasons.extend(
                steps
                    .iter()
                    .map(|s| s.get_ref())
                    .find(|s| *s.goal.get_ref() == Goal::LastResort)
                    .map(|s| format!("`{}`: {why}", s.id.get_ref())),
            );
            reasons
        }),
        None => without,
    }
}

/// [`next_step_with`], but for the last-resort mark.
fn next_without_last_resort(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    swaps: bool,
) -> Result<Pick, Vec<String>> {
    let slots = Slots::new(st, ctx);
    let mut reasons = Vec::new();
    let mut first: Option<Pick> = None;
    let mut picked: Option<Pick> = None;
    let finished = st.missing(ctx.targets.len()).is_empty();
    // Only a Bloodforged target is left.
    let blood = !finished && bloodforged::missing_ordinary(ctx, st).is_empty();
    for index in 0..steps.len() {
        let step = steps[index].get_ref();
        if is_swap_step(step) || marks::silent(ctx, st, step) {
            continue;
        }
        let goal = *step.goal.get_ref();
        if goal == Goal::LastResort || finished && goal != Goal::Forge {
            continue;
        }
        if blood && goal != Goal::Forge && !marks::fills_to_mark(step) {
            continue;
        }
        let candidate = evaluate(ctx, st, &slots, steps, index, bindings).and_then(|pick| {
            match light_waits(ctx, st, &slots, steps, index, bindings) {
                Some(why) => Err(why),
                None => Ok(pick),
            }
        });
        match candidate {
            Ok(pick) if first.is_none() => {
                // A certain convert taken first is not passed over either
                // (the spec's "A flux in state order").
                if certain_removal(ctx, st, goal, &pick) || certain_convert(ctx, st, goal, &pick) {
                    picked = Some(pick);
                    break;
                }
                first = Some(pick);
            }
            Ok(pick) => {
                let moves = goal == Goal::RemoveUnwanted || is_essence_swap(&pick.action);
                if moves && certain_removal(ctx, st, goal, &pick) {
                    picked = Some(pick);
                    break;
                }
            }
            Err(why) => reasons.push(format!("`{}`: {why}", steps[index].get_ref().id.get_ref())),
        }
    }
    if swaps && !finished && !blood {
        if let Some(index) = steps.iter().position(|s| is_swap_step(s.get_ref())) {
            match safe_swap(ctx, st, steps, bindings, index) {
                Ok(pick) => return Ok(pick),
                Err(why) => {
                    reasons.push(format!("`{}`: {why}", steps[index].get_ref().id.get_ref()))
                }
            }
        }
    }
    picked.or(first).ok_or(reasons)
}

/// The safe swap at `index` when it is the next step on the item as it
/// stands, else why not: it fits here and [`swap_spot`] places it here.
fn safe_swap(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    index: usize,
) -> Result<Pick, String> {
    let slots = Slots::new(st, ctx);
    let pick = evaluate(ctx, st, &slots, steps, index, bindings)?;
    match swap_spot(ctx, st, steps, bindings, index) {
        Some(0) => Ok(pick),
        Some(later) => Err(format!(
            "it waits for a later state of the route, {later} steps on, where its removal is safer"
        )),
        None if !rerolls(steps) => {
            Err("no state of the route has it fitting with a certain removal".to_string())
        }
        None => Err("no state of the route has it fitting".to_string()),
    }
}

/// Whether the blueprint has a `reroll` step: a chaos reroll route, the one
/// kind that takes the safe swap at its lowest loss.
fn rerolls(steps: &[Spanned<Step>]) -> bool {
    steps
        .iter()
        .any(|s| *s.get_ref().goal.get_ref() == Goal::Reroll)
}

/// Where the spec's "Safe swaps" places the swap at `index` on the route
/// from this item, as the number of steps from it (this item is 0). The
/// route is projected without the swap, every removal split by what it
/// leaves behind, so the states it reaches form a tree; on each way through
/// it the walk stops at the first state the swap aims at nothing. The
/// earliest state, on any outcome, where the swap fits and its removal is
/// certain; with none, the fitting state with the lowest chance of losing a
/// target, the earliest on a tie; `None` when it fits nowhere. On a
/// blueprint with no `reroll` step (the spec's "Only where it is certain"),
/// and for a target left to a Forgemark on the item, there is no lowest-loss
/// fallback, and a state where an unrevealed
/// modifier waits for the swap's target is no swap state. On every blueprint
/// the swap does not fit where its removal has only an unrevealed modifier
/// to take, nor with its Crystallisation omen where that would keep the
/// removal to a side with one ([`swap_on_unrevealed`]).
pub(crate) fn swap_spot(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    index: usize,
) -> Option<usize> {
    let rerolls = rerolls(steps);
    let mut certain: Option<usize> = None;
    // The lowest chance of losing a target so far, as (lost, of), with its
    // state.
    let mut best: Option<((u64, u64), usize)> = None;
    let mut frontier = VecDeque::from([(0usize, st.clone(), bindings.clone())]);
    while let Some((depth, mut st, mut bindings)) = frontier.pop_front() {
        if reroll::swap_aim(ctx, &st).is_none() {
            continue;
        }
        let slots = Slots::new(&st, ctx);
        if let Ok(pick) = evaluate(ctx, &st, &slots, steps, index, &bindings) {
            let waits = |t: usize| {
                st.mods
                    .iter()
                    .any(|m| m.unrevealed && m.waits_for == Some(t))
            };
            if let Some(t) = pick.target.filter(|&t| rerolls || !waits(t)) {
                let (lost, of) = reroll::swap_loss(ctx, &st, &pick.action, t);
                if lost == 0 {
                    certain = Some(certain.map_or(depth, |c| c.min(depth)));
                } else if rerolls
                    && !last_resort::awaited(ctx, &st).iter().any(|&(w, _)| w == t)
                    && best.is_none_or(|((l, o), d)| {
                        let (mine, theirs) = (lost * o, l * of);
                        mine < theirs || (mine == theirs && depth < d)
                    })
                {
                    best = Some(((lost, of), depth));
                }
            }
        }
        if depth >= STEP_CAP || certain.is_some() {
            continue;
        }
        ensure_bindings(ctx, &st, steps, &mut bindings);
        mark_waiting(ctx, &mut st, steps, &bindings);
        if st.missing(ctx.targets.len()).is_empty() {
            continue;
        }
        let Ok(pick) = next_step_with(ctx, &st, steps, &bindings, false) else {
            continue;
        };
        if let Some(split) = removal_split(ctx, &st, steps, &pick) {
            for outcome in split {
                frontier.push_back((depth + 1, outcome.state, bindings.clone()));
            }
            continue;
        }
        let after = apply_hit(ctx, &st, steps, &pick, &bindings);
        if after.mods != st.mods || after.rarity != st.rarity {
            frontier.push_back((depth + 1, after, bindings));
        }
    }
    certain.or(best.map(|(_, depth)| depth))
}

/// The step as the player sees it. On an item the projection changed, the
/// odds are read off it and say "if the earlier steps hit". Taken in place
/// of the last-target desecration, it carries why; an essence's or alloy's
/// swap carries its removal and, when that may take an unrevealed modifier, the step
/// taken next on each outcome ([`swap::essence_swap`]).
pub(crate) fn view(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    pick: Pick,
) -> StepView {
    view_with(ctx, st, steps, bindings, pick, true)
}

/// [`view`]; `outcomes` false leaves such a swap's outcomes out (the
/// view of a step an outcome leads to).
pub(crate) fn view_with(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    pick: Pick,
    outcomes: bool,
) -> StepView {
    let swap = swap::essence_swap(ctx, st, steps, bindings, &pick, outcomes);
    let step = steps[pick.index].get_ref();
    let goal = *step.goal.get_ref();
    let safe_swap = is_swap_step(step).then_some(pick.target).flatten();
    let odds = match safe_swap {
        Some(t) => Some(reroll::swap_odds(ctx, st, &pick.action, t)),
        None => step_odds(ctx, st, goal, &pick.aims, &pick.action),
    };
    let on_projection = |o: Odds| {
        if st.projected {
            with_basis_note(o, "if the earlier steps hit")
        } else {
            o
        }
    };
    let odds = odds.map(on_projection);
    let instead_of_desecration = desecration_passed_over(ctx, st, steps, bindings, pick.index);
    let marking = marks::marking(ctx, st, &pick);
    let last_resort = (goal == Goal::LastResort)
        .then(|| last_resort::marking(ctx, st, &pick))
        .flatten()
        .map(|mark| LastResort {
            chance: on_projection(mark.chance),
            ..mark
        });
    let awaits = pick
        .awaits
        .iter()
        .map(|&t| ctx.targets[t].mod_id.clone())
        .collect();
    let forge = (goal == Goal::Forge).then(|| marks::forge_step(ctx, st));
    let certain = step_certain(ctx, st, step, &pick);
    let miss = miss_kind(step, &pick.action, certain);
    let risk = step_risk(ctx, st, step, &pick, miss);
    let mark_loss = mark_loss(ctx, st, &pick.action, pick.target).map(|loss| MarkLoss {
        odds: on_projection(loss.odds),
        ..loss
    });
    let placed = safe_swap.map(|_| {
        if certain {
            Placed::Certain
        } else {
            Placed::LowestLoss
        }
    });
    StepView {
        id: step.id.get_ref().clone(),
        say: step.say.get_ref().clone(),
        goal,
        side: pick.side.map(side_of),
        binding: binding_of(step),
        target: pick.target.map(|t| ctx.targets[t].mod_id.clone()),
        targets: pick
            .aims
            .iter()
            .map(|&t| ctx.targets[t].mod_id.clone())
            .collect(),
        action: Some(pick.action),
        odds,
        instead_of_desecration,
        last_resort,
        awaits,
        swap,
        hit: None,
        miss: Some(miss),
        placed,
        reach: None,
        outcomes: Vec::new(),
        risk,
        mark_loss,
        marking,
        forge,
        tries: None,
        expected_uses: BTreeMap::new(),
    }
}

/// What a removal or a swap may take, by position in `st.mods`, and the
/// target a swap adds after it (docs/models/crafting-slots-spec.md, "Route
/// chance and expected uses", what a miss leads to): a safe swap's
/// removal, an essence swap's (its forced take alone under a `forced`
/// conflict), or a removal goal's. `Err` for any other step. The route
/// chance's miss and the step's [`StepView::risk`] both read this.
pub(crate) fn removal_risk(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    pick: &Pick,
) -> Result<(Vec<usize>, Option<usize>), String> {
    let action = &pick.action;
    let goal = *step.goal.get_ref();
    if is_swap_step(step) {
        let t = pick.target.ok_or("a safe swap aims at no target")?;
        return Ok((reroll::swap_at_risk(ctx, st, action, t).0, Some(t)));
    }
    if is_essence_swap(action) {
        let t = pick.target.ok_or("an essence swap aims at no target")?;
        let risk = match conflict::forced_removal(ctx, st, &action.uses, Some(t)) {
            Some(i) => vec![i],
            None => at_risk(st, Takes::Any(swap_removal_side(ctx, st, action, t))),
        };
        return Ok((risk, Some(t)));
    }
    if matches!(
        goal,
        Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown
    ) {
        return Ok((at_risk(st, takes(action)), None));
    }
    Err(format!(
        "what a miss of `{}` leads to is not followed by the route chance",
        step.id.get_ref()
    ))
}

/// The step's [`StepRisk`]: with `miss` a lost target, the targets among
/// what its removal may take, out of how many it may take; for a flux, the
/// targets among the matches it may turn, out of how many it may turn.
fn step_risk(ctx: &Ctx, st: &State, step: &Step, pick: &Pick, miss: StepMiss) -> Option<StepRisk> {
    if miss != StepMiss::TargetLost {
        return None;
    }
    let (risk, of) = if *step.goal.get_ref() == Goal::Convert {
        flux::turn_risk(st, &pick.action.uses)?
    } else {
        let (risk, _) = removal_risk(ctx, st, step, pick).ok()?;
        let of = risk.len();
        (risk, of)
    };
    let targets: Vec<String> = risk
        .iter()
        .filter_map(|&i| match st.mods[i].role {
            Role::Wanted(t) => Some(ctx.targets[t].mod_id.clone()),
            _ => None,
        })
        .collect();
    (!targets.is_empty()).then_some(StepRisk { targets, of })
}

/// Whether the step cannot miss: a removal that may take only non-targets
/// (a whittle fits only when certain), a safe swap or an essence swap whose
/// removal may, a fracture whose every pick is a target.
fn step_certain(ctx: &Ctx, st: &State, step: &Step, pick: &Pick) -> bool {
    let goal = *step.goal.get_ref();
    if is_swap_step(step) {
        return pick
            .target
            .is_some_and(|t| reroll::swap_loss(ctx, st, &pick.action, t).0 == 0);
    }
    match goal {
        Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown => {
            certain_removal(ctx, st, goal, pick)
        }
        Goal::AddWanted if is_essence_swap(&pick.action) => certain_removal(ctx, st, goal, pick),
        Goal::Fracture => crate::fracture::fracture_odds(st).percent() == Some(100.0),
        Goal::Convert => certain_convert(ctx, st, goal, pick),
        // The player picks the modifier to mark, and the bench finishes
        // every mark (`forge-marks-fractured`), a target waiting for one or
        // not.
        Goal::Mark | Goal::LastResort => true,
        Goal::Forge => pick.awaits.is_empty(),
        _ => false,
    }
}

/// Whether the candidate is a convert whose flux odds are certain (the
/// spec's "A flux in state order"): its one match, or matches none of
/// which is a target.
fn certain_convert(ctx: &Ctx, st: &State, goal: Goal, pick: &Pick) -> bool {
    goal == Goal::Convert
        && flux::flux_odds(ctx, st, &pick.aims, &pick.action).percent() == Some(100.0)
}

/// What a miss of the step leads to (docs/models/crafting-slots-spec.md,
/// "Chaos reroll", the table of what a hit and a miss lead to, and "The
/// side-only recovery loop"): an uncertain removal, safe swap or essence
/// swap takes a target, and the route goes on without it.
pub(crate) fn miss_kind(step: &Step, action: &ChosenAction, certain: bool) -> StepMiss {
    let goal = *step.goal.get_ref();
    let removal = matches!(
        goal,
        Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown
    );
    if removal || is_swap_step(step) || is_essence_swap(action) {
        return if certain {
            StepMiss::None
        } else {
            StepMiss::TargetLost
        };
    }
    match (goal, action.effect) {
        // A flux that may turn a target (the spec's "A flux in state
        // order"); the route chance does not follow it.
        (Goal::Convert, _) if certain => StepMiss::None,
        (Goal::Convert, _) => StepMiss::TargetLost,
        (Goal::Fracture, _) if certain => StepMiss::None,
        (Goal::Fracture, _) => StepMiss::FracturedNonTarget,
        (Goal::Reroll, _) => StepMiss::Repeat,
        // A forge a target waits for: what comes instead is fractured, and
        // nothing beside it can be marked.
        (Goal::Forge, _) if certain => StepMiss::None,
        (Goal::Forge, _) => StepMiss::Failed,
        (Goal::Fill, _) => StepMiss::None,
        // A Regal Orb's or a plain Chaos Orb's add that misses leaves a
        // non-target, as an exalt's does; the route chance does not follow
        // it (the spec's "Regal, Alchemy and Chaos in state order").
        (_, Effect::Add | Effect::Augment | Effect::Transmute | Effect::Upgrade)
            if !action.data_backed =>
        {
            StepMiss::Filler
        }
        (Goal::AddWanted, Effect::Swap) if !action.data_backed && !is_whittle(action) => {
            StepMiss::Filler
        }
        (_, Effect::Reveal) => StepMiss::WrongReveal,
        _ => StepMiss::None,
    }
}

pub(crate) fn set_rarity(ctx: &Ctx, st: &mut State, rarity: BpRarity) {
    st.rarity = Some(rarity);
    if let Some(limits) = ch_data::item_affix_limits(ctx.item, &item_rarity(rarity)) {
        st.limits = limits;
    }
}

/// A modifier the projection adds: a target (at its floor, level unknown),
/// a filler, or an unrevealed desecrated one.
pub(crate) fn projected_mod(side: Kind, role: Role) -> ModInfo {
    ModInfo {
        index: PROJECTED,
        side,
        fractured: false,
        desecrated: false,
        unrevealed: false,
        crafted: false,
        mod_id: None,
        tier: None,
        family: Vec::new(),
        texts: Vec::new(),
        templates: Vec::new(),
        role,
        level: None,
        filler: false,
        mark: None,
        waits_for: None,
    }
}

pub(crate) fn place(ctx: &Ctx, st: &mut State, t: usize) {
    let target = &ctx.targets[t];
    st.mods.push(ModInfo {
        mod_id: Some(target.mod_id.clone()),
        tier: Some(target.floor),
        family: target.family.clone(),
        ..projected_mod(target.side, Role::Wanted(t))
    });
}

/// The position in `st.mods` of the modifier a removal takes if it hits:
/// the whittle's certain one; with Omen of Light the revealed desecrated
/// non-target; otherwise the first removable non-target on the resolved
/// side (both sides, prefix first, with none) in [`take_rank`]'s order.
fn removal_takes(st: &State, pick: &Pick) -> Option<usize> {
    if is_whittle(&pick.action) {
        return whittled(st, pick.side, &pick.action);
    }
    if takes(&pick.action) == Takes::Desecrated {
        return st.mods.iter().position(|m| {
            m.desecrated && !m.unrevealed && !m.fractured && !matches!(m.role, Role::Wanted(_))
        });
    }
    first_removable(st, pick.side)
}

/// The first removable non-target on `side` (both sides, prefix first, with
/// none) in the item's order, fillers and then Forgemarks and Bloodmarks
/// last: what a random removal's hit takes in the projection.
fn first_removable(st: &State, side: Option<Kind>) -> Option<usize> {
    let sides: Vec<Kind> = side.map_or(SIDES.to_vec(), |s| vec![s]);
    sides.into_iter().find_map(|side| {
        TAKE_RANKS.into_iter().find_map(|rank| {
            st.mods
                .iter()
                .position(|m| m.side == side && take_rank(m) == rank && removable(m))
        })
    })
}

/// The position in `st.mods` of the non-target an essence swap adding
/// target `t` takes if it hits, on its removal's side.
/// Under a `forced` conflict value, the conflicting modifier
/// ([`conflict::forced_removal`]).
fn swap_takes(ctx: &Ctx, st: &State, action: &ChosenAction, t: usize) -> Option<usize> {
    conflict::forced_removal(ctx, st, &action.uses, Some(t))
        .or_else(|| first_removable(st, swap_removal_side(ctx, st, action, t)))
}

/// What an essence swap adding target `t` may take besides the
/// projection's one take: the position in `st.mods` of the revealed
/// desecrated non-target on its removal's side, and k, the non-targets its
/// removal may take there (docs/models/crafting-slots-spec.md, "The
/// side-only recovery loop", both takes of an essence swap;
/// `essence-takes-desecrated`, not established: the owner's account).
/// `Some` only when no `forced` conflict decides the removal and that side
/// holds such a modifier beside at least one other non-target. The route
/// chance follows that take 1 time in k (`removal-equally-likely`); the
/// projection, the preview and the step view keep their one take. An item
/// holds one desecrated modifier, so an unrevealed one never meets it.
pub(crate) fn essence_desecrated_take(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    t: usize,
) -> Option<(usize, usize)> {
    if !is_essence_swap(action) || conflict::forced_removal(ctx, st, &action.uses, Some(t)).is_some()
    {
        return None;
    }
    let others: Vec<usize> = at_risk(st, Takes::Any(swap_removal_side(ctx, st, action, t)))
        .into_iter()
        .filter(|&i| !matches!(st.mods[i].role, Role::Wanted(_)))
        .collect();
    let desecrated = others
        .iter()
        .copied()
        .find(|&i| st.mods[i].desecrated && !st.mods[i].unrevealed)?;
    (others.len() >= 2).then_some((desecrated, others.len()))
}

/// The position in `st.mods` of the modifier the safe swap's removal takes
/// if it hits: under `forced` the conflicting one; otherwise the first
/// non-target it may take, in the item's order (prefixes first, fillers
/// last), else the first it may take.
fn swap_fixed_take(ctx: &Ctx, st: &State, action: &ChosenAction, t: usize) -> Option<usize> {
    let (risk, _) = reroll::swap_at_risk(ctx, st, action, t);
    risk.iter()
        .copied()
        .find(|&i| !matches!(st.mods[i].role, Role::Wanted(_)))
        .or(risk.first().copied())
}

/// One outcome of a split removal before it is projected on.
pub(crate) struct Split {
    pub share: f64,
    pub leaves: Leaves,
    pub state: State,
    /// How many takes leave this behind.
    pub takes: usize,
    /// The items its takes of a Forgemark or Bloodmark leave, where
    /// `state` is another take's: the same thing left behind, without the
    /// mark. The route chance follows each.
    pub mark_takes: Vec<State>,
}

/// The items a hit of the step's removal leaves when it takes a Forgemark
/// or Bloodmark rather than the projection's one take, each with its chance
/// given the hit: one in the non-targets the removal may take
/// (`removal-equally-likely`). A mark is a non-target, so taking one is no
/// miss, and the route goes on without it (the spec's "Losing a mark before
/// the forge"). Empty where no mark is at risk; a split removal's are in
/// [`Split::mark_takes`].
pub(crate) fn mark_takes(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    pick: &Pick,
) -> Vec<(State, f64)> {
    if !marks::any(st) {
        return Vec::new();
    }
    let step = steps[pick.index].get_ref();
    let Ok((risk, adds)) = removal_risk(ctx, st, step, pick) else {
        return Vec::new();
    };
    let others: Vec<usize> = risk
        .into_iter()
        .filter(|&i| !matches!(st.mods[i].role, Role::Wanted(_)))
        .collect();
    let taken = match adds {
        Some(t) if is_swap_step(step) => swap_fixed_take(ctx, st, &pick.action, t),
        Some(t) => swap_takes(ctx, st, &pick.action, t),
        None => removal_takes(st, pick),
    };
    let share = 1.0 / others.len().max(1) as f64;
    others
        .into_iter()
        .filter(|&i| st.mods[i].mark.is_some() && Some(i) != taken)
        .map(|i| (without(ctx, st, i, adds), share))
        .collect()
}

/// The item once a removal took the modifier at `i`, a swap's target `adds`
/// then placed as its crafted modifier.
fn without(ctx: &Ctx, st: &State, i: usize, adds: Option<usize>) -> State {
    let mut after = st.clone();
    after.projected = true;
    after.mods.remove(i);
    if let Some(t) = adds {
        place(ctx, &mut after, t);
        if let Some(m) = after.mods.last_mut() {
            m.crafted = true;
        }
    }
    after
}

/// Every non-target a removal may take, in the order its one fixed take is
/// chosen from (the spec's "Projection", [`take_rank`]): a removal step's
/// Orb of Annulment (its side first, by rank on each side) or the safe
/// swap's removal (by rank, prefixes first). `None` for any other step, and
/// for a removal whose take is fixed (a whittle, Omen of Light, a forced
/// swap).
fn possible_takes(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    pick: &Pick,
) -> Option<Vec<usize>> {
    let step = steps[pick.index].get_ref();
    let goal = *step.goal.get_ref();
    let action = &pick.action;
    let ordered: Vec<usize> = if action.data_backed && is_swap_step(step) {
        let (risk, forced) = reroll::swap_at_risk(ctx, st, action, pick.target?);
        if forced {
            return None;
        }
        risk
    } else if action.effect == Effect::Remove
        && !action.data_backed
        && takes(action) != Takes::Desecrated
        && matches!(
            goal,
            Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown
        )
    {
        let risk = at_risk(st, takes(action));
        let sides = pick.side.map_or(SIDES.to_vec(), |s| vec![s, s.other()]);
        let mut ordered = Vec::with_capacity(risk.len());
        for side in sides {
            for rank in TAKE_RANKS {
                ordered.extend(
                    risk.iter()
                        .copied()
                        .filter(|&i| st.mods[i].side == side && take_rank(&st.mods[i]) == rank),
                );
            }
        }
        ordered
    } else {
        return None;
    };
    Some(
        ordered
            .into_iter()
            .filter(|&i| !matches!(st.mods[i].role, Role::Wanted(_)))
            .collect(),
    )
}

/// The outcomes of a removal whose possible takes leave different things
/// behind (docs/models/crafting-slots-spec.md, "Safe swaps"), or `None`
/// when its one take stands. Each modifier it may take is as likely
/// (`removal-equally-likely`); takes that leave the same thing behind are
/// one outcome with their shares summed, its item the one the first of
/// them leaves. Fewer entries in `leaves` first, then by their targets'
/// places in target order: never by the item's listing.
pub(crate) fn removal_split(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    pick: &Pick,
) -> Option<Vec<Split>> {
    let takes = possible_takes(ctx, st, steps, pick)?;
    let step = steps[pick.index].get_ref();
    let before_reroll = *step.goal.get_ref() == Goal::RemoveDown;
    let swap_target = is_swap_step(step).then_some(pick.target).flatten();
    let mut groups: Vec<Split> = Vec::new();
    for &i in &takes {
        let after = without(ctx, st, i, swap_target);
        let leaves = reroll::leaves_behind(ctx, &after, before_reroll);
        match groups.iter_mut().find(|g| g.leaves == leaves) {
            Some(group) => {
                group.takes += 1;
                if st.mods[i].mark.is_some() {
                    group.mark_takes.push(after);
                }
            }
            None => groups.push(Split {
                share: 0.0,
                leaves,
                state: after,
                takes: 1,
                mark_takes: Vec::new(),
            }),
        }
    }
    if groups.len() < 2 {
        return None;
    }
    let places = |ids: &[String]| -> Vec<usize> {
        ids.iter()
            .map(|id| ctx.target_index(id).unwrap_or(usize::MAX))
            .collect()
    };
    groups.sort_by_key(|Split { leaves: l, .. }| {
        (
            l.swap_conflict.len() + l.family_excludes.len(),
            places(&l.swap_conflict),
            places(&l.family_excludes),
        )
    });
    let total = takes.len() as f64;
    for group in &mut groups {
        group.share = group.takes as f64 / total;
    }
    Some(groups)
}

/// Whether the candidate is a certain removal (the spec's "Certain removals
/// first"): a removal whose chosen alternative may take only non-targets
/// (a whittle fits only when certain), or an essence swap whose removal
/// may take only non-targets (under a `forced` conflict, the one
/// conflicting modifier).
pub(crate) fn certain_removal(ctx: &Ctx, st: &State, goal: Goal, pick: &Pick) -> bool {
    let only_non_targets = |takes: Takes| {
        at_risk(st, takes)
            .into_iter()
            .all(|i| !matches!(st.mods[i].role, Role::Wanted(_)))
    };
    match goal {
        Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown => {
            is_whittle(&pick.action) || only_non_targets(takes(&pick.action))
        }
        Goal::AddWanted if is_essence_swap(&pick.action) => pick.target.is_some_and(|t| {
            match conflict::forced_removal(ctx, st, &pick.action.uses, Some(t)) {
                Some(i) => !matches!(st.mods[i].role, Role::Wanted(_)),
                None => only_non_targets(Takes::Any(swap_removal_side(ctx, st, &pick.action, t))),
            }
        }),
        _ => false,
    }
}

/// The item as the step's hit would leave it (the spec's "Projection",
/// step 3).
pub(crate) fn apply_hit(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    pick: &Pick,
    bindings: &Bindings,
) -> State {
    let step = steps[pick.index].get_ref();
    let action = &pick.action;
    let mut new = st.clone();
    new.projected = true;
    let count = if has_omen_change(action, OmenChange::AddTwo) {
        2
    } else {
        1
    };
    match action.effect {
        // The modifier becomes a mark in its own slot, and every mark a
        // fractured modifier in its own (the spec's "Marks as recovery"),
        // the target that waited for it where one did.
        Effect::Mark => {
            if let Some((at, mark)) = pick.mark {
                return marks::marked(st, at, mark);
            }
        }
        Effect::Forge => return marks::forged(ctx, st),
        // The safe swap: its removal's one take, then its target placed as
        // the item's crafted modifier (`one-crafted-one-desecrated`).
        Effect::Swap if action.data_backed && is_swap_step(step) => {
            if let Some(t) = pick.target {
                if let Some(i) = swap_fixed_take(ctx, st, action, t) {
                    new.mods.remove(i);
                }
                place(ctx, &mut new, t);
                if let Some(m) = new.mods.last_mut() {
                    m.crafted = true;
                }
            }
        }
        // The reroll: the first target its Chaos Orb can add replaces the
        // one unfractured modifier.
        Effect::Swap if !action.data_backed && *step.goal.get_ref() == Goal::Reroll => {
            if let (Some(i), Some(&t)) = (reroll::reroll_one(st), pick.aims.first()) {
                new.mods.remove(i);
                place(ctx, &mut new, t);
            }
        }
        // The first target the orb may pick, in the item's order, becomes
        // fractured.
        Effect::Fracture => {
            if let Some(i) = crate::fracture::first_target(st) {
                new.mods[i].fractured = true;
            }
        }
        // A flux: the first match it may turn, in the item's order (for a
        // Void Flux whose tier is counted, the first that reaches the
        // floor), becomes its target at the floor, in place (no slot
        // changes; the spec's "A flux in state order").
        Effect::Convert => {
            let aim = pick.aims.first().copied();
            if let (Some(t), Some(i)) = (aim, aim.and_then(|t| flux::turned(ctx, st, &action.uses, t))) {
                let target = &ctx.targets[t];
                let m = &mut new.mods[i];
                m.role = Role::Wanted(t);
                m.mod_id = Some(target.mod_id.clone());
                m.tier = Some(target.floor);
                m.family = target.family.clone();
                m.level = None;
                m.crafted = false;
                // No longer the item's modifier: its text is not this one's.
                m.index = PROJECTED;
                m.texts = Vec::new();
                m.templates = Vec::new();
            }
        }
        Effect::Upgrade if action.data_backed => {
            set_rarity(ctx, &mut new, BpRarity::Rare);
            if let Some(t) = pick.target {
                place(ctx, &mut new, t);
            }
        }
        Effect::Swap if is_essence_swap(action) => {
            if let Some(t) = pick.target {
                if let Some(i) = swap_takes(ctx, st, action, t) {
                    new.mods.remove(i);
                }
                place(ctx, &mut new, t);
                // The swap's modifier is the item's one crafted modifier
                // (`one-crafted-one-desecrated`).
                if let Some(m) = new.mods.last_mut() {
                    m.crafted = true;
                }
            }
        }
        // A plain Chaos Orb's add: its removal's first take in the safe
        // swap's order goes, and its first aim is placed (the spec's
        // "Regal, Alchemy and Chaos in state order"); beside a lone
        // fractured modifier nothing goes (`chaos-only-fractured-adds`).
        Effect::Swap if is_chaos_add(step, action) => {
            let take = reroll::chaos_add_take(st);
            if let Some(&t) = pick.aims.first() {
                if let Some(i) = take {
                    new.mods.remove(i);
                    place(ctx, &mut new, t);
                } else if reroll::only_fractured(st) {
                    place(ctx, &mut new, t);
                }
            }
        }
        // An Orb of Alchemy: rare, with four non-target fillers, two on
        // each side as far as the rare caps allow (`alchemy-two-two`, not
        // established).
        Effect::Alchemy => {
            set_rarity(ctx, &mut new, BpRarity::Rare);
            for side in SIDES {
                let room = new.limits.on(side).saturating_sub(new.count(side));
                for _ in 0..room.min(2) {
                    new.mods.push(ModInfo {
                        filler: true,
                        ..projected_mod(side, Role::Unwanted)
                    });
                }
            }
        }
        Effect::Add | Effect::Augment | Effect::Transmute | Effect::Upgrade => {
            if action.effect == Effect::Transmute {
                set_rarity(ctx, &mut new, BpRarity::Magic);
            }
            // A Regal Orb: rare, then one add under the rare caps.
            if action.effect == Effect::Upgrade {
                set_rarity(ctx, &mut new, BpRarity::Rare);
            }
            let lands = |st: &State| -> Vec<Kind> {
                add_sides(ctx, st, action)
                    .into_iter()
                    .filter(|s| pick.side.is_none_or(|r| r == *s))
                    .collect()
            };
            for _ in 0..count {
                let landing = lands(&new);
                if *step.goal.get_ref() == Goal::Fill {
                    let Some(&side) = landing.first() else {
                        break;
                    };
                    new.mods.push(ModInfo {
                        filler: true,
                        ..projected_mod(side, Role::Unwanted)
                    });
                } else {
                    let can = placeable(ctx, &new, step, steps, bindings);
                    let Some(&t) = can
                        .iter()
                        .find(|&&t| landing.contains(&ctx.targets[t].side))
                    else {
                        break;
                    };
                    place(ctx, &mut new, t);
                }
            }
        }
        Effect::Desecrate => {
            if let Some(side) = pick.side {
                new.mods.push(ModInfo {
                    desecrated: true,
                    unrevealed: true,
                    waits_for: pick.target,
                    ..projected_mod(side, Role::Unrevealed)
                });
            }
        }
        Effect::Reveal => {
            if let Some(m) = new.mods.iter_mut().find(|m| m.unrevealed) {
                if let Some(t) = m.waits_for.or(pick.target) {
                    let target = &ctx.targets[t];
                    m.unrevealed = false;
                    m.waits_for = None;
                    m.level = None;
                    m.role = Role::Wanted(t);
                    m.mod_id = Some(target.mod_id.clone());
                    m.tier = Some(target.floor);
                    m.family = target.family.clone();
                }
            }
        }
        _ => {
            if let Some(i) = removal_takes(st, pick) {
                new.mods.remove(i);
            }
        }
    }
    new
}

/// Ties each unrevealed modifier on the item to the missing target a
/// desecration of the route is bound to (`hardest` or `last-remaining`, in
/// file order), when that target belongs on its side.
pub(crate) fn mark_waiting(
    ctx: &Ctx,
    st: &mut State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
) {
    let missing = st.missing(ctx.targets.len());
    let desecration = steps
        .iter()
        .map(|s| s.get_ref())
        .filter(|s| *s.goal.get_ref() == Goal::Desecrate)
        .filter_map(|s| step_target(ctx, s, bindings))
        .find(|t| missing.contains(t));
    for m in st
        .mods
        .iter_mut()
        .filter(|m| m.unrevealed && m.waits_for.is_none())
    {
        m.waits_for = desecration.filter(|&t| ctx.targets[t].side == m.side);
    }
}

/// The route preview from the item as it stands (the spec's
/// "Projection"), or the rejection when its hit path cannot finish. A
/// removal that splits ends the list, and each of its outcomes is
/// projected on ([`removal_split`]).
pub(crate) fn project(
    ctx: &Ctx,
    steps: &[Spanned<Step>],
    item: &State,
) -> Result<Projection, Rejection> {
    let mut bindings = Bindings::new();
    let mut first_reasons: Option<Vec<String>> = None;
    let listed = project_list(
        ctx,
        steps,
        item.clone(),
        &mut bindings,
        0,
        None,
        &mut first_reasons,
    )?;
    let mut taken: Vec<&str> = Vec::new();
    taken_ids(&listed.steps, &mut taken);
    let skipped = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            !taken.contains(&s.get_ref().id.get_ref().as_str())
                && !marks::silent(ctx, item, s.get_ref())
        })
        .map(|(i, s)| Skipped {
            step: s.get_ref().id.get_ref().clone(),
            why: first_reasons
                .as_ref()
                .map_or_else(|| "no target is missing".to_string(), |r| r[i].clone()),
        })
        .collect();
    Ok(Projection {
        steps: listed.steps,
        states: listed.states,
        skipped,
        bindings,
        complete: listed.complete,
    })
}

/// The ids of the steps a projection takes, at every depth of its
/// outcomes.
fn taken_ids<'a>(views: &'a [StepView], out: &mut Vec<&'a str>) {
    for v in views {
        out.push(&v.id);
        for o in &v.outcomes {
            taken_ids(&o.steps, out);
        }
    }
}

/// One list of a projection: the steps from an item to the end or to a
/// split removal, the item each finds, and whether every way on finishes.
struct Listed {
    steps: Vec<StepView>,
    states: Vec<State>,
    complete: bool,
}

/// The steps from `st`, `depth` steps after the start (the step cap counts
/// the steps on one way from the start to an end). `reach` is the chance of
/// reaching `st` through the splits before it, `None` before any.
fn project_list(
    ctx: &Ctx,
    steps: &[Spanned<Step>],
    mut st: State,
    bindings: &mut Bindings,
    depth: usize,
    reach: Option<f64>,
    first_reasons: &mut Option<Vec<String>>,
) -> Result<Listed, Rejection> {
    let mut views: Vec<StepView> = Vec::new();
    let mut states: Vec<State> = Vec::new();
    let complete = loop {
        ensure_bindings(ctx, &st, steps, bindings);
        mark_waiting(ctx, &mut st, steps, bindings);
        if marks::craft_done(ctx, &st, steps) {
            break true;
        }
        if depth + views.len() >= STEP_CAP {
            return Err(Rejection::RouteCannotFinish {
                why: Stall::StepCap,
                step: None,
                reasons: Vec::new(),
            });
        }
        if first_reasons.is_none() {
            let slots = Slots::new(&st, ctx);
            // Off, the last-resort step is silent and its reason unread, but
            // for a Bloodforged target's.
            let asked = ctx.last_resort || bloodforged::missing(ctx, &st).is_some();
            let last_resort = asked.then(|| {
                let next = next_without_last_resort(ctx, &st, steps, bindings, true).ok();
                last_resort::pick(ctx, &st, steps, bindings, next.as_ref())
            });
            let mut last_resort = last_resort.flatten();
            *first_reasons = Some(
                (0..steps.len())
                    .map(|i| {
                        let goal = *steps[i].get_ref().goal.get_ref();
                        let asked = match goal {
                            Goal::LastResort => last_resort.take(),
                            _ => None,
                        };
                        let pick = asked
                            .unwrap_or_else(|| evaluate(ctx, &st, &slots, steps, i, bindings));
                        match pick {
                            Ok(_) => light_waits(ctx, &st, &slots, steps, i, bindings)
                                .unwrap_or_else(|| "not needed on the hit path".to_string()),
                            Err(why) => why,
                        }
                    })
                    .collect(),
            );
        }
        let pick = next_step(ctx, &st, steps, bindings).map_err(|reasons| {
            Rejection::RouteCannotFinish {
                why: Stall::NoCandidate,
                step: None,
                reasons,
            }
        })?;
        if let Some(split) = removal_split(ctx, &st, steps, &pick) {
            let mut view = view(ctx, &st, steps, bindings, pick);
            view.hit = Some(StepHit::Split);
            let below = depth + views.len() + 1;
            let mut all = true;
            for outcome in split {
                let mut own = bindings.clone();
                let share = outcome.share;
                let reached = reach.unwrap_or(1.0) * share;
                let projected = project_list(
                    ctx,
                    steps,
                    outcome.state,
                    &mut own,
                    below,
                    Some(reached),
                    first_reasons,
                );
                view.outcomes.push(match projected {
                    Ok(listed) => {
                        all &= listed.complete;
                        SplitOutcome {
                            share,
                            leaves: outcome.leaves,
                            complete: listed.complete,
                            steps: listed.steps,
                            rejected: None,
                        }
                    }
                    Err(rejection) => {
                        all = false;
                        SplitOutcome {
                            share,
                            leaves: outcome.leaves,
                            complete: false,
                            steps: Vec::new(),
                            rejected: Some(rejection),
                        }
                    }
                });
            }
            views.push(view);
            states.push(st);
            break all;
        }
        let after = apply_hit(ctx, &st, steps, &pick, bindings);
        if after.mods == st.mods && after.rarity == st.rarity {
            return Err(Rejection::RouteCannotFinish {
                why: Stall::NoChange,
                step: Some(steps[pick.index].get_ref().id.get_ref().clone()),
                reasons: Vec::new(),
            });
        }
        views.push(view(ctx, &st, steps, bindings, pick));
        states.push(st);
        st = after;
    };
    let last = views.len().saturating_sub(1);
    for (i, v) in views.iter_mut().enumerate() {
        if v.hit.is_none() {
            v.hit = Some(if i == last && complete {
                StepHit::Done
            } else {
                StepHit::Next
            });
        }
        // A safe swap reached through a split carries the chance of
        // reaching it.
        if v.placed.is_some() {
            v.reach = reach;
        }
    }
    Ok(Listed {
        steps: views,
        states,
        complete,
    })
}

#[cfg(test)]
mod tests {
    use ch_blueprint::Side;

    use crate::{Engine, Placed, Plan, Route, StepView, Target};

    const MANA: &str = "prefix-to-maximum-mana";
    const FIRE: &str = "suffix-to-fire-resistance";
    /// Essence of Hysteria's modifier on rings, at T2.
    const REGEN: &str = "suffix-increased-mana-regeneration-rate";
    const OMENS: [&str; 2] = [
        "omen-of-sinistral-crystallisation",
        "omen-of-dextral-crystallisation",
    ];
    /// The blueprints with a `swap` step that start on a rare ring with no
    /// fractured modifier.
    const ON_A_RARE_RING: [&str; 4] = [
        "chaos-reroll",
        "close-a-side",
        "essence-desecrate-double-slam",
        "rare-clean-then-slam",
    ];
    /// Rare ring: Mana T4 and Accuracy Rating T3; Fire Resistance T4.
    const RING: &str = include_str!("../tests/items/slots/reroll-swap-omen-other-side.txt");
    const MANA_LINES: &str = "{ Prefix Modifier \"Chalybeous\" (Tier: 4) }\n+114(105-124) to maximum Mana\n";
    const ACCURACY_LINES: &str = "{ Prefix Modifier \"Steady\" (Tier: 3) }\n+202(168-236) to Accuracy Rating\n";
    const UNREVEALED: &str = "{ Unrevealed Desecrated Prefix Modifier }\n";
    const FIRE_LINES: &str =
        "{ Suffix Modifier \"of the Furnace\" (Tier: 4) }\n+27(26-30)% to Fire Resistance";
    const FIRE_FRACTURED: &str = "{ Fractured Suffix Modifier \"of the Furnace\" (Tier: 4) }\n\
         +27(26-30)% to Fire Resistance (fractured)";
    /// The modifier only Swift Alloy adds on rings.
    const SWIFT: &str = "essence-suffix-swift-alloy";

    /// The plan for Mana, Fire Resistance and Mana Regeneration Rate on
    /// [`RING`] with `prefixes` for its own two.
    fn plan(prefixes: &str, blocked: &[&str]) -> Plan {
        plan_for(prefixes, FIRE_LINES, Target::new(REGEN, Some(2)), blocked)
    }

    /// The plan for Mana, Fire Resistance and `third` on [`RING`] with
    /// `prefixes` and `suffix` for its own.
    fn plan_for(prefixes: &str, suffix: &str, third: Target, blocked: &[&str]) -> Plan {
        let own = [MANA_LINES, ACCURACY_LINES].concat();
        let text = RING.replace("\r\n", "\n");
        assert!(text.contains(&own) && text.contains(FIRE_LINES), "{text}");
        let text = text.replace(&own, prefixes).replace(FIRE_LINES, suffix);
        let item = ch_item::parse(&text).expect("item text");
        let targets = [Target::new(MANA, Some(4)), Target::new(FIRE, Some(4)), third];
        let blocked: Vec<String> = blocked.iter().map(|s| s.to_string()).collect();
        Engine::shipped()
            .expect("the shipped blueprints load")
            .plan(&item, &targets, &blocked)
            .expect("a ring the engine plans")
    }

    fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
        plan.routes
            .iter()
            .find(|r| r.blueprint == blueprint)
            .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
    }

    /// Every step of the route, each outcome of a split removal included.
    fn every_step<'a>(steps: &'a [StepView], out: &mut Vec<&'a StepView>) {
        for s in steps {
            out.push(s);
            for o in &s.outcomes {
                every_step(&o.steps, out);
            }
        }
    }

    /// The route's steps as (id, omens, percent), or `None` with no route.
    fn told(plan: &Plan, blueprint: &str) -> Option<Vec<(String, Vec<String>, Option<f64>)>> {
        let route = plan.routes.iter().find(|r| r.blueprint == blueprint)?;
        let mut steps = Vec::new();
        every_step(&route.steps, &mut steps);
        let of = |s: &&StepView| {
            let omens = s.action.as_ref().map(|a| a.omens.clone()).unwrap_or_default();
            (s.id.clone(), omens, s.odds.as_ref().and_then(|o| o.percent()))
        };
        Some(steps.iter().map(of).collect())
    }

    /// The bone's unrevealed prefix waits for Mana, and the swap aims at Mana
    /// Regeneration Rate: Omen of Sinistral Crystallisation would hold the
    /// removal to the side of the modifier just paid for. Alone there or
    /// beside a throwaway, every route is the one planned with the omens
    /// blocked.
    #[test]
    fn the_omen_never_holds_the_removal_to_an_unrevealed_modifier() {
        for prefixes in [UNREVEALED.to_string(), [ACCURACY_LINES, UNREVEALED].concat()] {
            let with = plan(&prefixes, &[]);
            let without = plan(&prefixes, &OMENS);
            let planned = ON_A_RARE_RING.iter().filter(|bp| told(&with, bp).is_some()).count();
            assert_eq!(planned, 3, "all but close-a-side, whose start needs a closable side");
            for bp in ON_A_RARE_RING {
                assert_eq!(told(&with, bp), told(&without, bp), "{bp}: {prefixes}");
            }
        }
        // Control: with a throwaway in its place the omen is taken at once.
        let control = plan(ACCURACY_LINES, &[]);
        for bp in ["chaos-reroll", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
            let step = &route(&control, bp).steps[0];
            let action = step.action.as_ref().unwrap();
            assert_eq!(step.id, "swap", "{bp}");
            assert_eq!(action.omens, [OMENS[0]], "{bp}");
            assert_eq!(action.side, Some(Side::Prefix), "{bp}");
            assert_eq!(step.placed, Some(Placed::Certain), "{bp}");
        }
    }

    /// A target only an alloy adds is never what the bone's modifier waits
    /// for. With nothing else its removal can take, no route swaps before
    /// the reveal, with the omen or, beside a fractured modifier, without:
    /// the bone would only feed the alloy.
    #[test]
    fn no_swap_has_only_an_unrevealed_modifier_to_take() {
        for prefixes in ["", UNREVEALED] {
            for suffix in [FIRE_LINES, FIRE_FRACTURED] {
                let hidden = plan_for(prefixes, suffix, Target::new(SWIFT, None), &[]);
                for bp in ON_A_RARE_RING {
                    for (i, (id, omens, percent)) in told(&hidden, bp).into_iter().flatten().enumerate() {
                        let sure = id == "swap" && percent == Some(100.0);
                        assert!(!sure, "{bp}: step {i} {omens:?}: {prefixes}{suffix}");
                    }
                }
                // The one way this route had was the swap that ate the bone.
                assert_eq!(told(&hidden, "essence-desecrate-double-slam"), None, "{prefixes}{suffix}");
            }
        }
        // The same for an ordinary target the unrevealed one does not wait for.
        let regen = plan_for(UNREVEALED, FIRE_FRACTURED, Target::new(REGEN, Some(2)), &[]);
        assert_ne!(route(&regen, "rare-clean-then-slam").steps[0].id, "swap");
        // Control: with a throwaway in its place the swap is taken at once.
        let control = plan_for(ACCURACY_LINES, FIRE_FRACTURED, Target::new(SWIFT, None), &[]);
        for bp in ["chaos-reroll", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
            let step = &route(&control, bp).steps[0];
            assert_eq!((step.id.as_str(), step.placed), ("swap", Some(Placed::Certain)), "{bp}");
        }
    }

    /// With a throwaway beside the unrevealed modifier the plain swap still
    /// places its target for certain and takes either, one in two: an alloy's
    /// step says so as an essence's does, with the chance the unrevealed one
    /// survives and the step taken next on each outcome.
    #[test]
    fn an_alloy_swap_says_it_may_take_an_unrevealed_modifier() {
        let prefixes = [ACCURACY_LINES, UNREVEALED].concat();
        let alloy = plan_for(&prefixes, FIRE_FRACTURED, Target::new(SWIFT, None), &[]);
        for bp in ["chaos-reroll", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
            let step = &route(&alloy, bp).steps[0];
            let action = step.action.as_ref().unwrap();
            assert_eq!((step.id.as_str(), action.uses.as_str()), ("swap", "swift-alloy"), "{bp}");
            assert_eq!((&action.omens[..], step.placed), (&[][..], Some(Placed::Certain)), "{bp}");
            let swap = step.swap.as_ref().unwrap_or_else(|| panic!("{bp}: the step says nothing"));
            let removes: Vec<(bool, &str)> = swap
                .removes
                .iter()
                .map(|m| (m.unrevealed, m.lines.first().map_or("", String::as_str)))
                .collect();
            assert_eq!(removes, [(false, "+202(168-236) to Accuracy Rating"), (true, "")], "{bp}");
            assert_eq!((swap.side, swap.fractured.len()), (None, 1), "{bp}");
            let survival = swap.survival.as_ref().unwrap_or_else(|| panic!("{bp}: no survival"));
            assert_eq!(survival.side, Side::Prefix, "{bp}");
            assert_eq!(survival.odds.percent(), Some(50.0), "{bp}");
            assert!(survival.stays.is_some() && survival.goes.is_some(), "{bp}: {survival:?}");
        }
        // Control: with the throwaway alone there the removal is named, and
        // nothing survives or not.
        let control = plan_for(ACCURACY_LINES, FIRE_FRACTURED, Target::new(SWIFT, None), &[]);
        for bp in ["chaos-reroll", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
            let step = &route(&control, bp).steps[0];
            assert_eq!((step.id.as_str(), step.placed), ("swap", Some(Placed::Certain)), "{bp}");
            let swap = step.swap.as_ref().unwrap_or_else(|| panic!("{bp}: the step says nothing"));
            assert_eq!((swap.removes.len(), swap.survival.is_none()), (1, true), "{bp}");
        }
    }

    /// The preview's own hit may take the unrevealed modifier (the prefixes
    /// come first): "stays" is told on the item that keeps it all the same,
    /// for an alloy as for an essence.
    #[test]
    fn stays_keeps_the_unrevealed_modifier_the_projection_takes() {
        const COLD_LINES: &str = "{ Suffix Modifier \"of the Yeti\" (Tier: 5) }\n\
             +23(21-25)% to Cold Resistance\n";
        let suffixes = [COLD_LINES, FIRE_FRACTURED].concat();
        for (third, uses) in [
            (Target::new(SWIFT, None), "swift-alloy"),
            (Target::new(REGEN, Some(2)), "essence-of-hysteria"),
        ] {
            let plan = plan_for(UNREVEALED, &suffixes, third, &[]);
            let step = &route(&plan, "chaos-reroll").steps[0];
            assert_eq!(step.action.as_ref().unwrap().uses, uses);
            let survival = step.swap.as_ref().and_then(|s| s.survival.as_ref()).expect(uses);
            assert_eq!(survival.odds.percent(), Some(50.0), "{uses}");
            let next = |s: &Option<Box<StepView>>| s.as_deref().map(|s| (s.id.clone(), s.goal));
            assert_ne!(next(&survival.stays), next(&survival.goes), "{uses}");
        }
    }

    /// The limit the guide names: a liquid emotion's step says nothing of
    /// what it removes, though on a jewel whose prefixes are a throwaway and
    /// an unrevealed modifier its removal takes one of the two.
    #[test]
    fn a_liquid_emotions_step_does_not_name_its_removal() {
        const THROWAWAY: &str = "10(8-12)% increased Spell Damage\n";
        let text = include_str!("../tests/items/crystallised/jewel-liquid.txt").replace("\r\n", "\n");
        assert!(text.contains(THROWAWAY), "{text}");
        let text = text.replace(THROWAWAY, &[THROWAWAY, UNREVEALED].concat());
        let item = ch_item::parse(&text).expect("item text");
        let targets = [
            Target::new("suffix-increased-curse-duration", Some(1)),
            Target::new("prefix-increased-area-of-effect", Some(1)),
        ];
        let engine = Engine::shipped().expect("the shipped blueprints load");
        let plan = engine.plan(&item, &targets, &[]).expect("a jewel the engine plans");
        let step = &route(&plan, "chaos-reroll").steps[0];
        assert_eq!(step.action.as_ref().unwrap().uses, "concentrated-liquid-suffering");
        assert_eq!(step.placed, Some(Placed::Certain));
        match step.odds.as_ref() {
            Some(ch_data::Odds::Known { hits, total, .. }) => assert_eq!((*hits, *total), (2, 2)),
            other => panic!("{other:?}"),
        }
        assert_eq!(step.swap, None);
    }

    /// A pasted unrevealed suffix is tied to the one missing target, the
    /// swap's own (`mark_waiting`): off the chaos reroll the route reveals
    /// it before it swaps, though the plain swap could take no target.
    #[test]
    fn a_swap_waits_for_the_reveal_of_its_own_target() {
        let first = |hidden: &str| {
            let own = [MANA_LINES, ACCURACY_LINES].concat();
            let text = RING.replace("\r\n", "\n").replace(&own, ACCURACY_LINES);
            let text = text.replace(FIRE_LINES, &[hidden, FIRE_FRACTURED].concat());
            let item = ch_item::parse(&text).expect("item text");
            let targets = [Target::new(FIRE, Some(4)), Target::new(REGEN, Some(2))];
            let engine = Engine::shipped().expect("the shipped blueprints load");
            let plan = engine.plan(&item, &targets, &[]).expect("a ring the engine plans");
            route(&plan, "rare-clean-then-slam").steps[0].id.clone()
        };
        assert_ne!(first("{ Unrevealed Desecrated Suffix Modifier }\n"), "swap");
        // Control: with nothing unrevealed the swap goes at once.
        assert_eq!(first(""), "swap");
    }

    /// `fractured-essence-swap`'s crystallised step shares the side rule: it
    /// does not turn to the other side for an unrevealed modifier either.
    #[test]
    fn the_essence_swap_leaves_the_other_sides_unrevealed_modifier() {
        let bp = "fractured-essence-swap";
        let prefixes = [ACCURACY_LINES, UNREVEALED].concat();
        let with = told(&plan(&prefixes, &[]), bp);
        assert!(with.is_some());
        assert_eq!(with, told(&plan(&prefixes, &OMENS), bp));
        // Control: with the throwaway alone there, it does.
        let control = plan(ACCURACY_LINES, &[]);
        let step = &route(&control, bp).steps[0];
        let action = step.action.as_ref().unwrap();
        assert_eq!(step.id, "essence-crystallised");
        assert_eq!(action.omens, [OMENS[0]]);
        assert_eq!(action.side, Some(Side::Prefix));
    }
}
