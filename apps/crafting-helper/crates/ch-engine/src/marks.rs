//! Forgemarks and Bloodmarks as recovery in a state-ordered route
//! (docs/models/crafting-slots-spec.md, "Marks as recovery"): which missed
//! modifier a mark step marks and with what, the Forgemaster's Bench that
//! ends the craft with what each mark may become, and the offer to turn the
//! craft's marks switch on. These marks are not the Mark of the Abyssal
//! Lord.
//!
//! `state_order` asks this module about its `mark` and `forge` steps; a
//! mark step's own rules ask `state_order` back whether another step of the
//! route could use the place the mark frees. The mark put on a modifier
//! nothing else can safely remove, and the target it waits for, are
//! [`crate::last_resort`]'s; the forge step here reads that target.

use ch_blueprint::catalogue::{self, Effect, Entry, MarkKind, FORGE, MARK, MARK_CURRENCIES};
use ch_blueprint::{Goal, Order, Side, SideRule, Spanned, Step};
use ch_data::{Kind, Odds, Pool};
use ch_item::{Forgemark, Item, Modifier};
use serde::Serialize;

use crate::bloodforged;
use crate::context::{plain_stops, side_of, side_word, Ctx, Mark, ModInfo, Role, State, Switches};
use crate::engine::Engine;
use crate::fracture;
use crate::guide::{Guide, GuideError};
use crate::last_resort;
use crate::odds::with_basis_note;
use crate::route::{remainder_for, BenchMark, ChosenAction, Route, StepView};
use crate::slots::{Slots, SIDES};
use crate::state_order::{self, Bindings, Pick};

/// The modifier level a Perfect Forgemark's result starts at.
const PERFECT_LEVEL: u32 = 50;

/// The forge step's warning.
const FINAL: &str = "Forging is final: every Forgemark and Bloodmark on the item is finished at \
     once, each becomes a fractured modifier, and nothing on the item can be marked afterwards.";

/// What the forge step's warning adds where a target waits for it.
const MAY_FAIL: &str = "If it does not give every target waiting for it, the craft has failed: what \
     comes instead holds the slot for good.";

/// Why nothing is marked beside a fractured modifier.
pub(crate) const BESIDE_FRACTURED: &str =
    "a fractured modifier is on the item, and nothing beside one can be marked (bench-mark-limits)";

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
    /// What cannot be undone, in words: the modifier is gone at once, what
    /// it becomes, and that the forge ends all marking.
    pub warning: String,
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
    /// That it is final, in words, and where a target waits for it, that a
    /// miss ends the craft.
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

/// The bare Forgemark's line, as the game copies it.
const BARE: &str = "Forgemark — Unscalable Value";

/// Why the grade of `m`, a Forgemark on `item`, is not known, in words that
/// quote its line and name the item level and the limit: it is a bare one, and
/// the currency of the plain grade does not work at that level (the spec's "A
/// grabbed mark"). `None` for any other modifier, a mark of a known grade and
/// an Upgrading Forgemark included.
pub fn unknown_grade(item: &Item, m: &Modifier) -> Option<String> {
    if m.forgemark != Some(Forgemark::Plain) {
        return None;
    }
    grade_not_known(item.class.as_str(), item.item_level.as_ref()?.value)
}

/// [`unknown_grade`]'s words for a bare Forgemark on an item of `class` at item
/// level `level`; `None` where the plain grade's currency works.
fn grade_not_known(class: &str, level: u32) -> Option<String> {
    let highest = plain_stops(class, Some(level))?;
    let plain = catalogue::forgemark_currencies(class).next()?;
    Some(format!(
        "its grade is not known: the line `{BARE}` is taken to be the plain grade's, but {}, which \
         leaves that one, works up to item level {highest}, and this item is item level {level}",
        plain.name
    ))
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

/// Whether the step is the fill that gives a Bloodvial a suffix to mark,
/// which only a Bloodforged target asks for.
pub(crate) fn fills_to_mark(step: &Step) -> bool {
    step.side_rule.as_ref().is_some_and(|r| *r.get_ref() == SideRule::ToMark)
}

/// Whether the step has nothing to say on the item: a mark step of either
/// kind while its own switch is off, a forge step while both are off and no
/// mark is on the item, and the fill before a Bloodvial ([`fills_to_mark`]).
/// While a Bloodforged target is missing its own two steps speak, the switch
/// on or off: there is no route without them. A silent step is never passed
/// over in words, so a craft without marks reads as it did before there were
/// any.
pub(crate) fn silent(ctx: &Ctx, st: &State, step: &Step) -> bool {
    let blood = bloodforged::missing(ctx, st).is_some();
    if fills_to_mark(step) {
        return !blood;
    }
    match *step.goal.get_ref() {
        Goal::Mark => !ctx.marks,
        Goal::LastResort => !ctx.last_resort && !blood,
        Goal::Forge => !ctx.marks && !ctx.last_resort && !any(st),
        _ => false,
    }
}

/// Whether a Forgemark or Bloodmark may take the modifier's place: neither
/// a target at its floor, a fractured modifier, a mark, an unrevealed
/// modifier, nor the one Essence of the Abyss adds (not tried).
pub(crate) fn may_mark(ctx: &Ctx, m: &ModInfo) -> bool {
    !matches!(m.role, Role::Wanted(_))
        && !m.fractured
        && !m.unrevealed
        && m.mark.is_none()
        && !fracture::added_by(ctx, &["essence-of-the-abyss"], m)
}

/// The missed modifiers a mark step may mark, by position in `st.mods`, the
/// revealed desecrated one first, then the crafted one ([`may_mark`]).
pub(crate) fn missed(ctx: &Ctx, st: &State) -> Vec<usize> {
    let placed = |take: &dyn Fn(&ModInfo) -> bool| -> Vec<usize> {
        SIDES
            .into_iter()
            .flat_map(|side| (0..st.mods.len()).filter(move |&i| st.mods[i].side == side))
            .filter(|&i| may_mark(ctx, &st.mods[i]) && take(&st.mods[i]))
            .collect()
    };
    let mut found = placed(&|m| m.desecrated);
    found.extend(placed(&|m| m.crafted && !m.desecrated));
    found
}

/// The mark currency that fits a modifier on `side` of the item: the first
/// of `written`'s (the placeholder's in its order, or the one currency the
/// alternative names), or why none does. Never a Bloodvial while a
/// Bloodforged target is missing: the item holds one Bloodmark, and that one
/// is the target's.
fn currency_for(
    ctx: &Ctx,
    st: &State,
    written: &str,
    side: Kind,
) -> Result<(&'static Entry, Mark), String> {
    let mut whys: Vec<String> = Vec::new();
    let kept_for = bloodforged::missing(ctx, st);
    for fits in currencies(ctx, st, written, side) {
        match fits {
            Ok((entry, mark)) if mark.kind == MarkKind::Bloodmark && kept_for.is_some() => {
                whys.push(format!(
                    "{}: the item's one Bloodmark is kept for the Bloodforged target",
                    entry.name
                ));
            }
            Ok(found) => return Ok(found),
            Err(why) => whys.push(why),
        }
    }
    if whys.is_empty() {
        whys.push(format!(
            "no currency leaves a Forgemark or Bloodmark on {}",
            ctx.data.class
        ));
    }
    Err(whys.join("; "))
}

/// Every mark currency `written` stands for on the item's class, in the
/// placeholder's order: what it leaves on a modifier of `side`, or why it
/// does not fit (the spec's "Which mark currency fits").
pub(crate) fn currencies<'a>(
    ctx: &'a Ctx,
    st: &'a State,
    written: &'a str,
    side: Kind,
) -> impl Iterator<Item = Result<(&'static Entry, Mark), String>> + 'a {
    MARK_CURRENCIES
        .iter()
        .copied()
        .filter(move |id| written == MARK || *id == written)
        .filter_map(catalogue::entry)
        .filter(|e| e.fits_class(ctx.data.class.as_str()))
        .filter_map(move |e| {
            let spec = e.mark?;
            if let Some(low) = e.min_item_level.filter(|&low| ctx.item_level < low) {
                return Some(Err(format!("{} needs item level {low} or higher", e.name)));
            }
            if let Some(high) = e.max_item_level.filter(|&high| ctx.item_level > high) {
                return Some(Err(format!("{} is for item level {high} or lower", e.name)));
            }
            if spec.side.is_some_and(|s| s != side_of(side)) {
                return Some(Err(format!("{} does not replace a {}", e.name, side_word(side))));
            }
            let blood = |m: &ModInfo| m.mark.is_some_and(|k| k.kind == MarkKind::Bloodmark);
            if spec.leaves == MarkKind::Bloodmark && st.mods.iter().any(blood) {
                return Some(Err(format!("{}: an item holds one Bloodmark", e.name)));
            }
            if ctx.is_blocked(e.id) {
                return Some(Err(format!("{} blocked", e.name)));
            }
            Some(Ok((
                e,
                Mark {
                    kind: spec.leaves,
                    currency: Some(e.id),
                    upgrading: false,
                    grade_unknown: false,
                },
            )))
        })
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

/// The item the forge's hit leaves: every mark a fractured modifier in its
/// slot (`forge-marks-fractured`), the target that waited for it where one
/// did and a non-target otherwise.
pub(crate) fn forged(ctx: &Ctx, st: &State) -> State {
    let mut after = st.clone();
    after.projected = true;
    for (t, at) in last_resort::awaited(ctx, st) {
        let target = &ctx.targets[t];
        after.mods[at] = ModInfo {
            mod_id: Some(target.mod_id.clone()),
            tier: (!target.is_bloodforged()).then_some(target.floor),
            family: target.family.clone(),
            fractured: true,
            ..state_order::projected_mod(target.side, Role::Wanted(t))
        };
    }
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
    let slots = Slots::new(&after, ctx);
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
        return Err(BESIDE_FRACTURED.to_string());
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
        if Slots::new(&after, ctx).on(missed.side).blocked {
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
                awaits: Vec::new(),
            });
        }
    }
    Err(format!("no alternative fits ({})", whys.join("; ")))
}

/// The forge step at `index`, its goal open: with a target waiting for a
/// mark, it hits when every such target comes.
pub(crate) fn forge_pick(ctx: &Ctx, st: &State, index: usize) -> Pick {
    Pick {
        index,
        side: None,
        target: None,
        aims: Vec::new(),
        action: chosen(0, FORGE, BENCH, Effect::Forge, None),
        mark: None,
        awaits: last_resort::awaited(ctx, st).into_iter().map(|(t, _)| t).collect(),
    }
}

pub(crate) fn chosen(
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
        catalyst: None,
    }
}

/// The words of every mark step and of the offer of one (the spec's "What a
/// mark step says"): `what` the modifier it names, `becomes` what the forge
/// makes of the mark.
fn mark_warning(what: &str, becomes: &str) -> String {
    format!(
        "{what} is gone the moment it is marked. {becomes} \
         Forging finishes every mark on the item at once, each result is fractured, and after it \
         nothing on the item can be marked again."
    )
}

/// The modifier at `at` as a mark step's words name it.
fn named(m: &ModInfo) -> String {
    if m.texts.is_empty() {
        format!("The {} an earlier step leaves", side_word(m.side))
    } else {
        format!("`{}`", m.texts.join(" / "))
    }
}

/// The name of the Forgemark a currency leaves, by its grade.
fn grade_name(mark: &Mark) -> &'static str {
    match mark.currency.and_then(catalogue::entry).and_then(|e| e.min_modifier_level) {
        Some(level) if level >= PERFECT_LEVEL => "Perfect Forgemark",
        Some(_) => "Greater Forgemark",
        None => "Forgemark",
    }
}

/// [`mark_warning`] for the modifier at `at` turned into `mark`: a
/// Forgemark's result is random, `chance` that it is the target it is
/// marked for; a Bloodmark's one of the class's Bloodforged modifiers, and
/// with a target how many it may be.
pub(crate) fn warning(
    ctx: &Ctx,
    m: &ModInfo,
    mark: &Mark,
    chance: Option<(usize, &Odds)>,
) -> String {
    let side = side_word(m.side);
    let becomes = match (mark.kind, chance) {
        (MarkKind::Bloodmark, Some((t, _))) => bloodforged::becomes(ctx, mark.currency, t),
        (MarkKind::Bloodmark, None) => "The Bloodmark becomes one of the item class's Bloodforged \
             modifiers at the forge, each one's chance unknown."
            .to_string(),
        (MarkKind::Forgemark, None) => {
            format!("The {} becomes a random {side} at the forge.", grade_name(mark))
        }
        (MarkKind::Forgemark, Some((t, odds))) => format!(
            "The {} becomes a random {side} at the forge, `{}` at tier {} or better {}.",
            grade_name(mark),
            last_resort::lines_of(ctx, t).join(" / "),
            ctx.targets[t].floor,
            match odds.percent() {
                Some(percent) => format!("{percent:.1}% of the time"),
                None => "at a chance that is not known".to_string(),
            }
        ),
    };
    mark_warning(&named(m), &becomes)
}

/// What a recovery mark step marks, for its view; a last-resort mark frees
/// no place, and has [`crate::last_resort::LastResort`] instead.
pub(crate) fn marking(ctx: &Ctx, st: &State, pick: &Pick) -> Option<Marking> {
    let (at, mark) = pick.mark.filter(|_| pick.awaits.is_empty())?;
    let m = &st.mods[at];
    Some(Marking {
        leaves: mark.kind,
        side: side_of(m.side),
        lines: m.texts.clone(),
        frees: frees(m),
        warning: warning(ctx, m, &mark, None),
    })
}

/// What the forge step does on the item (the spec's "The forge's odds").
pub(crate) fn forge_step(ctx: &Ctx, st: &State) -> ForgeStep {
    let waits = !last_resort::awaited(ctx, st).is_empty();
    ForgeStep {
        warning: if waits {
            format!("{FINAL} {MAY_FAIL}")
        } else {
            FINAL.to_string()
        },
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
    if mark.kind == MarkKind::Bloodmark {
        let (count, why) = bloodforged::pool(ctx, mark.currency);
        return result(count, Vec::new(), None, Some(why));
    }
    let (pool, basis) = match forge_pool(ctx, st, side, mark) {
        Ok(found) => found,
        Err(why) => return result(None, Vec::new(), None, Some(why)),
    };
    let size = pool.entries.len();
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

/// The chance the forge turns the mark at `at` into target `t` at its floor
/// or better, as if that mark were forged alone (the spec's "The forge with
/// an awaited target").
pub(crate) fn target_chance(ctx: &Ctx, st: &State, at: usize, t: usize) -> Odds {
    let m = &st.mods[at];
    let Some(mark) = m.mark else {
        return Odds::unknown("the modifier is no mark");
    };
    match forge_pool(ctx, st, m.side, mark) {
        Ok((pool, basis)) => {
            let target = &ctx.targets[t];
            with_basis_note(pool.odds(&target.mod_id, target.floor), &basis)
        }
        Err(why) => Odds::unknown(why),
    }
}

/// The forge step's odds: certain with no target waiting for it, the one
/// waiting target's own chance, and unknown with two or more.
pub(crate) fn forge_odds(ctx: &Ctx, st: &State) -> Odds {
    match last_resort::awaited(ctx, st).as_slice() {
        [] => Odds::certain(
            true,
            "every Forgemark and Bloodmark becomes a fractured modifier at once \
             (forge-marks-fractured: simulator (Craft of Exile 2), not measured in game)",
        ),
        [(t, at)] => target_chance(ctx, st, *at, *t),
        more => {
            let blood = more.iter().find(|(t, _)| ctx.targets[*t].is_bloodforged());
            let weights = blood.and_then(|(_, at)| st.mods[*at].mark).map_or(String::new(), |m| {
                format!("; {}", bloodforged::pool(ctx, m.currency).1)
            });
            Odds::unknown(format!(
                "{} targets wait for one forge, and how marks forged together exclude each other is not established{weights}",
                more.len()
            ))
        }
    }
}

/// The pool a Forgemark on `side` draws its result from, with what that
/// rests on, or why it is not known.
fn forge_pool<'a>(
    ctx: &'a Ctx,
    st: &State,
    side: Kind,
    mark: Mark,
) -> Result<(Pool<'a>, String), String> {
    let unknown = |why: String| Err(why);
    if mark.kind == MarkKind::Bloodmark {
        return unknown(bloodforged::pool(ctx, mark.currency).1);
    }
    if mark.upgrading {
        return unknown(
            "an Upgrading Forgemark raises the modifier it replaced by one tier, and its text \
             does not say which modifier that was"
                .to_string(),
        );
    }
    if mark.grade_unknown {
        if let Some(why) = grade_not_known(ctx.data.class.as_str(), ctx.item_level) {
            return unknown(why);
        }
    }
    let Some(entry) = mark.currency.and_then(catalogue::entry) else {
        return unknown(format!(
            "no currency the helper knows leaves a Forgemark of that grade on {}",
            ctx.data.class
        ));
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
        if let Some(why) = bloodforged::pool_unknown(ctx, m) {
            return unknown(why);
        }
        families.extend(m.family.iter().cloned());
    }
    let pool = ctx
        .data
        .add_pool(ctx.variant, ctx.item_level, &[side], &families, level);
    let basis = format!(
        "the pool an Exalted Orb {}draws from on the {} side (forgemark-ordinary-pool: simulator \
         (Craft of Exile 2), not measured in game); whether a modifier whose every tier is below \
         the minimum level stays in it, as it does for the orb, is not established for a \
         Forgemark; given as if forged alone: how marks forged together exclude each other is \
         not established; {}",
        level.map_or(String::new(), |l| format!("of minimum modifier level {l} ")),
        side_word(side),
        if level.is_some() {
            "the words a Greater and a Perfect Forgemark are told by on the item are assumed \
             (forgemark-grade-wording: not established)"
        } else {
            "that a Forgemark whose line names no grade is the plain one is inferred, not measured"
        }
    );
    Ok((pool, basis))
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
        let switches = Switches {
            marks: true,
            ..guide.switches()
        };
        let ctx = self
            .context(item, &guide.targets, &guide.blocked, switches)
            .map_err(|refusal| GuideError::Refused { refusal })?;
        let mut st = State::new(item, &ctx.targets);
        let mut bindings = guide.bindings.clone();
        state_order::ensure_bindings(&ctx, &st, steps, &mut bindings);
        state_order::mark_waiting(&ctx, &mut st, steps, &bindings);
        let Ok(pick) = state_order::next_step(&ctx, &st, steps, &bindings) else {
            return Ok(None);
        };
        let Some((at, mark)) = pick.mark.filter(|_| pick.awaits.is_empty()) else {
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
