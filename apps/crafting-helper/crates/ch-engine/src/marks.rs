//! Forgemarks and Bloodmarks as recovery in a state-ordered route
//! (docs/models/crafting-slots-spec.md, "Marks as recovery"): which missed
//! modifier a mark step marks and with what, the Forgemaster's Bench that
//! ends the craft with what each mark may become, and the offer to turn the
//! craft's marks switch on. These marks are not the Mark of the Abyssal
//! Lord.
//!
//! `state_order` asks this module about its `mark` and `forge` steps; a
//! mark step's own rules ask `state_order` back whether another step of the
//! route could use the place the mark frees.

use ch_blueprint::catalogue::{self, Effect, Entry, MarkKind, FORGE, MARK, MARK_CURRENCIES};
use ch_blueprint::{Goal, Order, Side, Spanned, Step};
use ch_data::{Kind, Odds};
use ch_item::Item;
use serde::Serialize;

use crate::context::{side_of, side_word, Ctx, Mark, ModInfo, Role, State};
use crate::engine::Engine;
use crate::fracture;
use crate::guide::{Guide, GuideError};
use crate::route::{remainder_for, BenchMark, ChosenAction, Route, StepView};
use crate::slots::{Slots, SIDES};
use crate::state_order::{self, Bindings, Pick};

/// Why no Forgemark is planned, in the words a step taken in its place
/// carries.
pub(crate) const FORGEMARK_UNREAD: &str = "how the game copies a Forgemark has not been measured, \
     so the helper could not read the item afterwards";

/// The forge step's warning.
const FINAL: &str = "Forging is final: every Forgemark and Bloodmark on the item is finished at \
     once, each becomes a fractured modifier, and nothing on the item can be marked afterwards.";

/// The English name of what the placeholder `forge` stands for.
const BENCH: &str = "Forgemaster's Bench";

/// The place a marked modifier held, free again once it is a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FreedPlace {
    /// The item's one desecrated modifier: a bone fits again.
    Desecrated,
    /// The item's one crafted modifier: an essence, alloy or liquid emotion
    /// fits again.
    Crafted,
}

/// What a mark step marks ([`StepView::marking`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marking {
    /// The mark it becomes, in its own slot.
    pub leaves: MarkKind,
    pub side: Side,
    /// The missed modifier's lines as shown on the item; for one an earlier
    /// step of the preview left, what is known of it, or empty.
    pub lines: Vec<String>,
    pub frees: FreedPlace,
}

/// One modifier a Forgemark may become, with its chance.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ForgedMod {
    pub mod_id: String,
    pub lines: Vec<String>,
    /// Any of its tiers in the pool.
    pub odds: Odds,
}

/// What one mark may become at the Forgemaster's Bench.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ForgedMark {
    pub mark: BenchMark,
    /// How many modifiers it may become; `None` where that is not known.
    pub pool: Option<usize>,
    /// The most likely of them, at most [`LIKELY`], the likeliest first.
    pub likely: Vec<ForgedMod>,
    /// What the pool rests on, with labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// Why there are no chances.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<String>,
}

/// How many modifiers a [`ForgedMark`] names.
pub const LIKELY: usize = 3;

/// What a forge step does ([`StepView::forge`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ForgeStep {
    /// That it is final, in words.
    pub warning: String,
    /// Every mark on the item, in the item's order, each as if forged
    /// alone.
    pub marks: Vec<ForgedMark>,
}

/// What turning the craft's marks switch on would give
/// ([`Engine::mark_offer`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarkOffer {
    /// The mark step, the next step then.
    pub step: StepView,
    /// The step that uses the freed place after it.
    pub retry: StepView,
    /// The guide's route planned from the item with the switch on: its
    /// steps carry the chance of losing the mark
    /// ([`StepView::mark_loss`]), its chance the uses a cost is read from.
    pub remainder: Route,
}

fn has_goal(steps: &[Spanned<Step>], goal: Goal) -> bool {
    steps.iter().any(|s| *s.get_ref().goal.get_ref() == goal)
}

/// Whether the item holds a Forgemark or Bloodmark.
pub(crate) fn any(st: &State) -> bool {
    st.mods.iter().any(|m| m.mark.is_some())
}

/// Whether the craft is finished on the item: no target missing and no mark
/// waiting for the blueprint's forge step.
pub(crate) fn craft_done(ctx: &Ctx, st: &State, steps: &[Spanned<Step>]) -> bool {
    st.missing(ctx.targets.len()).is_empty() && !(any(st) && has_goal(steps, Goal::Forge))
}

/// Whether the step has nothing to say on the item: a mark step while the
/// switch is off, a forge step while it is off and no mark is on the item.
/// Such a step is never passed over in words, so a craft without marks
/// reads as it did before there were any.
pub(crate) fn silent(ctx: &Ctx, st: &State, step: &Step) -> bool {
    match *step.goal.get_ref() {
        Goal::Mark => !ctx.marks,
        Goal::Forge => !ctx.marks && !any(st),
        _ => false,
    }
}

/// The missed modifiers a mark step may mark, by position in `st.mods`, the
/// revealed desecrated one first, then the crafted one: neither a target at
/// its floor, a fractured modifier, a mark, an unrevealed modifier, nor the
/// one Essence of the Abyss adds (not tried).
pub(crate) fn missed(ctx: &Ctx, st: &State) -> Vec<usize> {
    let may = |m: &ModInfo| {
        !matches!(m.role, Role::Wanted(_))
            && !m.fractured
            && !m.unrevealed
            && m.mark.is_none()
            && !fracture::added_by(ctx, &["essence-of-the-abyss"], m)
    };
    let placed = |take: &dyn Fn(&ModInfo) -> bool| -> Vec<usize> {
        SIDES
            .into_iter()
            .flat_map(|side| (0..st.mods.len()).filter(move |&i| st.mods[i].side == side))
            .filter(|&i| may(&st.mods[i]) && take(&st.mods[i]))
            .collect()
    };
    let mut found = placed(&|m| m.desecrated);
    found.extend(placed(&|m| m.crafted && !m.desecrated));
    found
}

/// The mark currency that fits a modifier on `side` of the item: the first
/// of `written`'s (the placeholder's in its order, or the one currency the
/// alternative names), or why none does. A Forgemark's is refused unless
/// the engine's test switch is on.
fn currency_for(
    ctx: &Ctx,
    st: &State,
    written: &str,
    side: Kind,
) -> Result<(&'static Entry, Mark), String> {
    let class = ctx.data.class.as_str();
    let mut whys: Vec<String> = Vec::new();
    let mut unread = false;
    let tried = MARK_CURRENCIES
        .iter()
        .copied()
        .filter(|id| written == MARK || *id == written)
        .filter_map(catalogue::entry);
    for e in tried {
        let Some(spec) = e.mark.filter(|_| e.fits_class(class)) else {
            continue;
        };
        if let Some(low) = e.min_item_level.filter(|&low| ctx.item_level < low) {
            whys.push(format!("{} needs item level {low} or higher", e.name));
        } else if let Some(high) = e.max_item_level.filter(|&high| ctx.item_level > high) {
            whys.push(format!("{} is for item level {high} or lower", e.name));
        } else if spec.side.is_some_and(|s| s != side_of(side)) {
            whys.push(format!("{} does not replace a {}", e.name, side_word(side)));
        } else if spec.leaves == MarkKind::Bloodmark
            && st
                .mods
                .iter()
                .any(|m| m.mark.is_some_and(|mark| mark.kind == MarkKind::Bloodmark))
        {
            whys.push(format!("{}: an item holds one Bloodmark", e.name));
        } else if ctx.is_blocked(e.id) {
            whys.push(format!("{} blocked", e.name));
        } else if spec.leaves == MarkKind::Forgemark && !ctx.forgemarks {
            unread = true;
        } else {
            return Ok((
                e,
                Mark {
                    kind: spec.leaves,
                    currency: Some(e.id),
                },
            ));
        }
    }
    if unread {
        whys.insert(0, format!("no Forgemark is left: {FORGEMARK_UNREAD}"));
    }
    if whys.is_empty() {
        whys.push(format!(
            "no currency leaves a Forgemark or Bloodmark on {class}"
        ));
    }
    Err(whys.join("; "))
}

/// The item with the modifier at `at` turned into `mark` in its own slot.
pub(crate) fn marked(st: &State, at: usize, mark: Mark) -> State {
    let mut after = st.clone();
    after.projected = true;
    after.mods[at] = ModInfo {
        mark: Some(mark),
        ..state_order::projected_mod(st.mods[at].side, Role::Unwanted)
    };
    after
}

/// The item with every mark finished: a fractured non-target in its slot
/// (`forge-marks-fractured`).
pub(crate) fn forged(st: &State) -> State {
    let mut after = st.clone();
    after.projected = true;
    for m in after.mods.iter_mut().filter(|m| m.mark.is_some()) {
        m.mark = None;
        m.fractured = true;
    }
    after
}

/// The step that adds a missing target through the freed place, as a
/// candidate on the marked item `after`: a desecration after a desecrated
/// miss; an essence, or a safe swap the spec places on the route from here,
/// after a crafted one. The mark step's condition 6.
fn retry(
    ctx: &Ctx,
    after: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    frees: FreedPlace,
) -> Option<(State, Bindings, Pick)> {
    let mut after = after.clone();
    let mut bindings = bindings.clone();
    state_order::ensure_bindings(ctx, &after, steps, &mut bindings);
    state_order::mark_waiting(ctx, &mut after, steps, &bindings);
    let slots = Slots::new(&after, &ctx.targets);
    let pick = (0..steps.len()).find_map(|i| {
        let step = steps[i].get_ref();
        let goal = match frees {
            FreedPlace::Desecrated => Goal::Desecrate,
            FreedPlace::Crafted => Goal::AddWanted,
        };
        if *step.goal.get_ref() != goal {
            return None;
        }
        let pick = state_order::evaluate(ctx, &after, &slots, steps, i, &bindings).ok()?;
        let adds = frees == FreedPlace::Desecrated
            || pick.action.data_backed
                && (!crate::reroll::is_swap_step(step)
                    || state_order::swap_spot(ctx, &after, steps, &bindings, i).is_some());
        adds.then_some(pick)
    })?;
    Some((after, bindings, pick))
}

fn frees(m: &ModInfo) -> FreedPlace {
    if m.desecrated {
        FreedPlace::Desecrated
    } else {
        FreedPlace::Crafted
    }
}

/// The mark step at `index` as a candidate, its switch on and a missed
/// modifier on the item (the goal's own conditions), or why it is not one.
pub(crate) fn mark_pick(
    ctx: &Ctx,
    st: &State,
    slots: &Slots,
    steps: &[Spanned<Step>],
    index: usize,
    bindings: &Bindings,
) -> Result<Pick, String> {
    if st.mods.iter().any(|m| m.fractured) {
        return Err(
            "a fractured modifier is on the item, and nothing beside one can be marked \
             (bench-mark-limits)"
                .to_string(),
        );
    }
    if let Some(add) = state_order::same_side_add(ctx, st, slots, steps, bindings) {
        return Err(format!(
            "it waits for `{add}`, an add on the revealed desecrated modifier's side"
        ));
    }
    let mut whys: Vec<String> = Vec::new();
    for at in missed(ctx, st) {
        let missed = &st.mods[at];
        let mut fits = Err(String::new());
        for (alternative, action) in steps[index].get_ref().actions.iter().enumerate() {
            fits = currency_for(ctx, st, action.get_ref().currency.get_ref(), missed.side)
                .map(|(entry, mark)| (alternative, entry, mark));
            if fits.is_ok() {
                break;
            }
        }
        let (alternative, entry, mark) = match fits {
            Ok(found) => found,
            Err(why) => {
                whys.push(why);
                continue;
            }
        };
        let after = marked(st, at, mark);
        if Slots::new(&after, &ctx.targets).on(missed.side).blocked {
            whys.push(format!(
                "the {} side keeps no room: a Forgemark or Bloodmark frees the desecrated or \
                 crafted place, never a slot",
                side_word(missed.side)
            ));
        } else if retry(ctx, &after, steps, bindings, frees(missed)).is_none() {
            whys.push("no step could use the freed place".to_string());
        } else {
            return Ok(Pick {
                index,
                side: Some(missed.side),
                target: None,
                aims: Vec::new(),
                action: chosen(
                    alternative,
                    entry.id,
                    entry.name,
                    entry.effect,
                    entry.min_modifier_level,
                ),
                mark: Some((at, mark)),
            });
        }
    }
    Err(format!("no alternative fits ({})", whys.join("; ")))
}

/// The forge step at `index`, its goal open.
pub(crate) fn forge_pick(index: usize) -> Pick {
    Pick {
        index,
        side: None,
        target: None,
        aims: Vec::new(),
        action: chosen(0, FORGE, BENCH, Effect::Forge, None),
        mark: None,
    }
}

fn chosen(
    alternative: usize,
    id: &str,
    name: &str,
    effect: Effect,
    mml: Option<u32>,
) -> ChosenAction {
    ChosenAction {
        alternative,
        currency: id.to_string(),
        uses: id.to_string(),
        name: name.to_string(),
        omens: Vec::new(),
        omen_names: Vec::new(),
        effect,
        side: None,
        min_modifier_level: mml,
        data_backed: false,
        removes: false,
        side_omen_waits: false,
        lord_omens_waiting: Vec::new(),
        omens_left_out: Vec::new(),
    }
}

/// What the pick marks, for its view.
pub(crate) fn marking(st: &State, pick: &Pick) -> Option<Marking> {
    let (at, mark) = pick.mark?;
    let m = &st.mods[at];
    Some(Marking {
        leaves: mark.kind,
        side: side_of(m.side),
        lines: m.texts.clone(),
        frees: frees(m),
    })
}

/// Why no Forgemark was left, when the step taken stands in a Forgemark's
/// place: with the switch on, the route would mark with a Forgemark here if
/// the helper could read one back.
pub(crate) fn instead_of_forgemark(
    ctx: &Ctx,
    st: &State,
    steps: &[Spanned<Step>],
    bindings: &Bindings,
    pick: &Pick,
) -> Option<String> {
    if !ctx.marks || ctx.forgemarks || pick.mark.is_some() || missed(ctx, st).is_empty() {
        return None;
    }
    let could = ctx.clone().with_marks(true, true);
    let other = state_order::next_step(&could, st, steps, bindings).ok()?;
    let (_, mark) = other.mark?;
    (mark.kind == MarkKind::Forgemark).then(|| FORGEMARK_UNREAD.to_string())
}

/// What the forge step does on the item (the spec's "The forge's odds").
pub(crate) fn forge_step(ctx: &Ctx, st: &State) -> ForgeStep {
    ForgeStep {
        warning: FINAL.to_string(),
        marks: st
            .mods
            .iter()
            .filter_map(|m| m.mark.map(|mark| forged_mark(ctx, st, m.side, mark)))
            .collect(),
    }
}

/// What one mark may become. A Forgemark's pool is the one an Exalted Orb
/// of the same minimum modifier level draws from on the mark's side: the
/// marked modifier is gone, so its family may come back, and every family
/// still on the item is left out.
fn forged_mark(ctx: &Ctx, st: &State, side: Kind, mark: Mark) -> ForgedMark {
    let result = |pool, likely, basis, unknown| ForgedMark {
        mark: BenchMark {
            kind: mark.kind,
            side: side_of(side),
            currency: mark.currency.map(str::to_string),
        },
        pool,
        likely,
        basis,
        unknown,
    };
    let unknown = |why: String| result(None, Vec::new(), None, Some(why));
    if mark.kind == MarkKind::Bloodmark {
        return unknown(
            "the data has no weights for the Bloodforged modifiers a Bloodmark may become"
                .to_string(),
        );
    }
    let Some(entry) = mark.currency.and_then(catalogue::entry) else {
        return unknown("which currency left the Forgemark is not known".to_string());
    };
    let level = entry.min_modifier_level;
    if let Some(level) = level.filter(|&level| ctx.item_level < level) {
        return unknown(format!(
            "item level {} is below the minimum modifier level {level}",
            ctx.item_level
        ));
    }
    let mut families: Vec<String> = Vec::new();
    // As an add's: a filler and a mark exclude no family.
    for m in st
        .mods
        .iter()
        .filter(|m| !m.unrevealed && !m.filler && m.mark.is_none())
    {
        if m.mod_id.is_none() {
            return unknown(format!(
                "the modifier `{}` did not join the data",
                m.shown()
            ));
        }
        families.extend(m.family.iter().cloned());
    }
    let pool = ctx
        .data
        .add_pool(ctx.variant, ctx.item_level, &[side], &families, level);
    let size = pool.entries.len();
    let basis = format!(
        "the pool an Exalted Orb {}draws from on the {} side (forgemark-ordinary-pool: simulator \
         (Craft of Exile 2), not measured in game); whether a modifier whose every tier is below \
         the minimum level stays in it, as it does for the orb, is not established for a \
         Forgemark; given as if forged alone: how marks forged together exclude each other is \
         not established",
        level.map_or(String::new(), |l| format!("of minimum modifier level {l} ")),
        side_word(side)
    );
    if let Some(reason) = pool.unweighed() {
        return result(Some(size), Vec::new(), Some(basis), Some(reason));
    }
    let mut weighed: Vec<(u64, &str)> = pool
        .entries
        .iter()
        .map(|e| {
            let weight = e.tiers.iter().filter_map(|t| t.weight).map(u64::from).sum();
            (weight, e.id)
        })
        .collect();
    // The likeliest first; the data's order on a tie.
    weighed.sort_by_key(|(weight, _)| std::cmp::Reverse(*weight));
    let likely = weighed
        .into_iter()
        .take(LIKELY)
        .map(|(weight, id)| ForgedMod {
            mod_id: id.to_string(),
            lines: ctx
                .data
                .find_mod(id)
                .map(|m| m.lines.clone())
                .unwrap_or_default(),
            odds: pool.share(weight),
        })
        .collect();
    result(Some(size), likely, Some(basis), None)
}

/// The first step, on the way the route takes, that uses the place a mark
/// freed.
fn retry_in(steps: &[StepView], frees: FreedPlace) -> Option<&StepView> {
    steps.iter().find_map(|s| {
        let uses = match frees {
            FreedPlace::Desecrated => s.goal == Goal::Desecrate,
            FreedPlace::Crafted => {
                s.goal == Goal::AddWanted && s.action.as_ref().is_some_and(|a| a.data_backed)
            }
        };
        if uses {
            Some(s)
        } else {
            s.outcomes.iter().find_map(|o| retry_in(&o.steps, frees))
        }
    })
}

impl Engine {
    /// For a guide whose marks switch is off: what turning it on gives, when
    /// a mark step would then be the next step on the item. `None` when the
    /// switch is on already, the guide's route has no mark step, another
    /// step comes first, or the route planned with it on does not finish.
    pub fn mark_offer(&self, guide: &Guide, item: &Item) -> Result<Option<MarkOffer>, GuideError> {
        let resolved =
            self.blueprint(&guide.blueprint)
                .ok_or_else(|| GuideError::UnknownBlueprint {
                    blueprint: guide.blueprint.clone(),
                })?;
        let blueprint = resolved.blueprint();
        let steps = &blueprint.steps;
        if guide.marks || blueprint.order() != Order::State || !has_goal(steps, Goal::Mark) {
            return Ok(None);
        }
        let ctx = self
            .context(item, &guide.targets, &guide.blocked, true)
            .map_err(|refusal| GuideError::Refused { refusal })?;
        let mut st = State::new(item, &ctx.targets);
        let mut bindings = guide.bindings.clone();
        state_order::ensure_bindings(&ctx, &st, steps, &mut bindings);
        state_order::mark_waiting(&ctx, &mut st, steps, &bindings);
        let Ok(pick) = state_order::next_step(&ctx, &st, steps, &bindings) else {
            return Ok(None);
        };
        let Some((at, mark)) = pick.mark else {
            return Ok(None);
        };
        let freed = frees(&st.mods[at]);
        let Ok(remainder) = remainder_for(&ctx, resolved) else {
            return Ok(None);
        };
        // The route a craft started again with the switch on takes: it binds
        // afresh, so its first step is asked too.
        let Some((step, rest)) = remainder.steps.split_first() else {
            return Ok(None);
        };
        if step.goal != Goal::Mark {
            return Ok(None);
        }
        let step = step.clone();
        let after = marked(&st, at, mark);
        let retry = retry_in(rest, freed).cloned().or_else(|| {
            let (after, bindings, pick) = retry(&ctx, &after, steps, &bindings, freed)?;
            Some(state_order::view(&ctx, &after, steps, &bindings, pick))
        });
        Ok(retry.map(|retry| MarkOffer {
            step,
            retry,
            remainder,
        }))
    }
}
