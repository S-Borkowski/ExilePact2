//! Forgemarks and Bloodmarks in the craft window
//! (docs/models/crafting-slots-spec.md, "Marks as recovery", "The
//! last-resort mark" and "A Bloodforged target";
//! docs/crafting-helper/ui-design.md § "Mode guiding"): the offers to turn a
//! modifier into one, the words of the steps that leave, risk and finish
//! them, how one on a grabbed item is named, and what the screen watch is
//! told of a step. What is offered, risked and forged is the engine's, and so
//! is every warning that a mark is final; only the other words are made here.
//! These marks are not the Mark of the Abyssal Lord, so no line of the app's
//! says a bare "the mark".
//!
//! - **The offers** ([`Offered`]): after a kept outcome, while the guide is
//!   active or stuck, `ch_engine::Engine::mark_offer` says whether the
//!   craft's marks switch, off when a craft starts, would make a mark step
//!   the next one; where it would not, `Engine::last_resort_offer` (1.0.5)
//!   asks the same of the last-resort switch. One is up at a time, the
//!   recovery first: it frees a place, and the last resort is a gamble that
//!   ends the craft on a miss. Taking one ([`Offered::take`]) turns its
//!   switch on in the guide itself, so it holds for this craft alone. A last
//!   resort without a route is not offered, and `diag.log` holds the engine's
//!   reason (`ch_engine::NoRemainder`): the route is planned again once it is
//!   taken, and there would be none, or one that begins with another step.
//! - **A mark on a grabbed item** ([`bench_mark_view`]): a Forgemark by its
//!   grade, a Bloodmark, and what the forge does with it. One in a wording
//!   `ch-item` does not know refuses the item ([`UNKNOWN_MARK`]). A
//!   bare Forgemark whose grade the engine does not know
//!   (`ch_engine::unknown_grade`) is planned with, and says so with the same
//!   request to report its line.
//! - **What the watch is told** ([`step_change`]): the most explicit
//!   modifiers the step can add and remove, from its chosen action, as the
//!   guide itself expects them (`ch-engine`'s `effect_misfit`), so a hover
//!   whose lines read more than one way is settled by what the step can do.
//!   A hover settled so assumes the player took the step shown; a grab
//!   always reads the item itself.

use ch_engine::ch_blueprint::catalogue::{Effect, MarkKind, OmenChange};
use ch_engine::ch_blueprint::{Goal, Side};
use ch_engine::ch_data::Odds;
use ch_engine::ch_item::Item;
use ch_engine::{
    catalogue_item, unknown_grade, ChosenAction, Engine, ForgeStep, ForgedMark, FreedPlace, Guide, LastResort,
    MarkOffer, Marking, Next, Route, Started, Status, StepView, SwapMod, Target,
};
use ch_engine::{BenchMark, MarkLoss};
use ch_engine::ch_item::{Forgemark, Modifier};
use ch_watch::{MostChange, StepChange};

use crate::craft::{
    currency_name, hits_in_total, mod_text, odds_detail, odds_percent, route_cost_view, side_word,
    step_instruction, uses_words, word_list, Costing,
};
use crate::view::{
    BenchMarkView, ForgeStepView, LastResortOfferView, LastResortStepView, MarkCostView,
    MarkOfferView, MarkRiskView,
};

/// The status line once the offer to mark a missed modifier is taken.
pub const MARKS_ON: &str =
    "Marking missed modifiers is on for this craft. This craft's history is cleared.";

/// The status line once the last-resort offer is taken (1.0.5).
pub const LAST_RESORT_ON: &str = "Last resort is on for this craft. This craft's history is cleared.";

/// What the note of the offer to mark a missed modifier always says.
pub const OFFER_NOTE: &str = "Nothing is marked unless you choose. Choosing it holds for this craft only: the route is planned again from this item, and this craft's history is cleared.";

/// What the last-resort offer's note always says.
pub const LAST_RESORT_NOTE: &str = "Nothing is marked unless you choose. Choosing it holds for this craft only: the route is planned again from this item, a later last resort is a step of it without a second offer, and this craft's history is cleared.";

/// Beside the picker's Bloodforged rows (1.0.5): how one is made, and that
/// the choice turns the craft's last-resort switch on
/// (`ch_engine::needs_last_resort`).
pub const BLOODFORGED_NOTE: &str = "Each needs a Bloodmark: with every other target in place, a Bloodvial marks one suffix, and the Forgemaster's Bench turns it into one of these at random. Forging is final. Choosing one turns the last resort on for this craft.";

/// The request to report a mark's line that has just been quoted, and where
/// (1.0.5): after a wording `ch-item` does not know, and after a bare
/// Forgemark whose grade is not known.
pub const REPORT_LINE: &str = "Please report that line, so the helper can learn it: github.com/S-Borkowski/ExilePact2/issues";

/// After the engine's refusal of an item with a mark in a wording `ch-item`
/// does not know, which quotes the line (1.0.5): what that means;
/// [`REPORT_LINE`] follows it. The Greater and the Perfect Forgemark's wordings are
/// assumed, so one that copies in words `ch-item` does not know ends here;
/// one that copied as the bare `Forgemark` would be read as plain instead at
/// item level 64 or below and on a Jewel, and as of an unknown grade above it
/// ([`bench_mark_view`]).
pub const UNKNOWN_MARK: &str = "Nothing is planned on this item, because the helper would have to guess what the forge makes of it.";

/// The offer raised by the last kept outcome, with the rest of the guide's
/// own route from the same item for its cost.
#[derive(Debug, Clone)]
pub(crate) struct Offered {
    kind: Offer,
    /// The mark step that would be next.
    step: StepView,
    /// The route from it to the forge.
    remainder: Route,
    rest: Option<Route>,
}

/// Which switch the offer turns on.
#[derive(Debug, Clone)]
enum Offer {
    /// The marks switch: a missed modifier is marked, and `retry` is the
    /// step that uses the place it frees.
    Missed { retry: Box<StepView> },
    /// The last-resort switch.
    LastResort,
}

impl Offered {
    /// What turning the marks switch on gives `guide` on `item`, else what
    /// the last-resort switch does: `None` on a guide that waits for no step,
    /// and where the engine offers nothing.
    pub(crate) fn new(engine: &Engine, guide: &Guide, item: &Item) -> Result<Option<Offered>, String> {
        if !matches!(guide.status, Status::Active | Status::Stuck { .. }) {
            return Ok(None);
        }
        let raised = |kind, step, remainder| {
            Ok(Some(Offered {
                kind,
                step,
                remainder,
                rest: engine.remainder(guide, item).ok(),
            }))
        };
        // Kept only when it can be shown whole: what is pointed at is there.
        let whole = |o: &MarkOffer| {
            o.step.marking.is_some() && o.step.action.is_some() && forge_of(&o.remainder.steps).is_some()
        };
        let missed = engine.mark_offer(guide, item).map_err(|e| e.to_string())?;
        if let Some(o) = missed.filter(whole) {
            return raised(Offer::Missed { retry: Box::new(o.retry) }, o.step, o.remainder);
        }
        let Some(o) = engine.last_resort_offer(guide, item).map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let Some(remainder) = o.remainder else {
            let why = o.no_remainder.map_or("it has no route".to_string(), |why| why.to_string());
            return Err(format!("a last resort is next, but {why}"));
        };
        if o.step.last_resort.is_none() || o.step.action.is_none() {
            return Err("a last resort is next, but its step names no modifier or no currency".to_string());
        }
        raised(Offer::LastResort, o.step, remainder)
    }

    /// The `diag.log` line of the outcome that raised it: the currency by id.
    pub(crate) fn raised_line(&self) -> String {
        let currency = self.step.action.as_ref().map_or("none", |a| a.uses.as_str());
        match self.kind {
            Offer::Missed { .. } => format!("craft: mark offered: {currency}"),
            Offer::LastResort => format!("craft: last resort offered: {currency}"),
        }
    }

    /// The sentence the status line ends with after an outcome that raised
    /// the offer: the overlay shows nothing of it.
    pub(crate) fn pointer(&self) -> String {
        let last = match self.kind {
            Offer::Missed { .. } => "",
            Offer::LastResort => "last-resort ",
        };
        format!("A {last}{} is offered in the helper's window.", self.kind_word())
    }

    /// Once it is taken, the `diag.log` line and the status line.
    pub(crate) fn taken(&self) -> (&'static str, &'static str) {
        match self.kind {
            Offer::Missed { .. } => ("craft: marks on", MARKS_ON),
            Offer::LastResort => ("craft: last resort on", LAST_RESORT_ON),
        }
    }

    /// `Forgemark` or `Bloodmark`: what its step leaves.
    fn kind_word(&self) -> &'static str {
        let leaves = (self.step.marking.as_ref().map(|m| m.leaves))
            .or(self.step.last_resort.as_ref().map(|l| l.leaves));
        kind_word(leaves.unwrap_or(MarkKind::Forgemark))
    }

    /// The guide with the offer's switch on, planned again from the item: the
    /// offer's route, on its mark step. Not `Engine::start_with`: a
    /// route that starts on a Magic item no longer starts on the Rare one it
    /// made. The engine's refusal of the step, in its words, otherwise.
    pub(crate) fn take(&self, engine: &Engine, guide: &Guide, item: &Item) -> Result<Started, String> {
        let mut guide = guide.clone();
        match self.kind {
            Offer::Missed { .. } => guide.marks = true,
            Offer::LastResort => guide.last_resort = true,
        }
        guide.step.clone_from(&self.step.id);
        guide.tries = 0;
        // The offer's route binds afresh.
        guide.bindings.clear();
        guide.status = Status::Active;
        let step = engine.current(&guide, item).map_err(|e| e.to_string())?;
        Ok(Started {
            guide,
            route: self.remainder.clone(),
            next: Next::Step {
                step: Box::new(step),
            },
        })
    }

    /// With *Show average cost* on (`costing`), what finishing costs with
    /// the offer's mark and without it.
    fn costs(&self, costing: Option<&Costing>) -> [Option<MarkCostView>; 2] {
        let cost = |label: String, route: Option<&Route>| {
            let c = route_cost_view(route?, &[], costing?, None)?;
            Some(MarkCostView {
                label,
                text: c.text,
                detail: c.detail.into_iter().chain(c.thin).collect(),
            })
        };
        [
            cost(format!("With the {}", self.kind_word()), Some(&self.remainder)),
            cost("This route without it".to_string(), self.rest.as_ref()),
        ]
    }

    /// The Cost line with *Show average cost* off.
    fn cost_off(&self, costing: Option<&Costing>) -> Option<String> {
        costing.is_none().then(|| {
            format!(
                "Off. Turn on Show average cost in Settings to see what finishing costs with the {} and without it.",
                self.kind_word()
            )
        })
    }

    /// The last-resort offer in the page's words, with *Show average cost*
    /// on the cost of both ways to finish (`costing`); `None` on the other
    /// offer.
    pub(crate) fn last_resort_view(
        &self,
        guide: &Guide,
        costing: Option<&Costing>,
    ) -> Option<LastResortOfferView> {
        let Offer::LastResort = self.kind else {
            return None;
        };
        let mark = self.step.last_resort.as_ref()?;
        let action = self.step.action.as_ref()?;
        let forge = last_resort_step(&self.step, &guide.targets)?;
        let [marked, kept] = self.costs(costing);
        Some(LastResortOfferView {
            blueprint: guide.blueprint.clone(),
            lead: format!(
                "{} turns {} into a {}.",
                uses_words(action),
                last_resort_words(mark),
                mark_name(mark.leaves, action)
            ),
            chance: forge.chance,
            chance_detail: forge.chance_detail,
            miss: forge.miss,
            warning: mark.warning.clone(),
            marked,
            kept,
            cost_off: self.cost_off(costing),
            note: LAST_RESORT_NOTE.to_string(),
        })
    }

    /// The offer to mark a missed modifier in the page's words, with *Show
    /// average cost* on the cost of both ways to finish (`costing`); `None`
    /// on the last-resort offer.
    pub(crate) fn view(&self, guide: &Guide, item: &Item, costing: Option<&Costing>) -> Option<MarkOfferView> {
        let Offer::Missed { retry } = &self.kind else {
            return None;
        };
        let marking = self.step.marking.as_ref()?;
        let action = self.step.action.as_ref()?;
        let kind = kind_word(marking.leaves);
        let frees = match marking.frees {
            FreedPlace::Desecrated => "one desecrated place, so a bone fits again",
            FreedPlace::Crafted => {
                "one crafted place, so an essence, an alloy or a liquid emotion fits again"
            }
        };
        let mut risks = Vec::new();
        later_risks(self.remainder.steps.get(1..).unwrap_or_default(), &mut risks);
        if risks.is_empty() {
            // The route assumes every step hits, so a removal only a miss
            // leads to is not in it; the step itself says so when the guide
            // reaches it.
            risks.push(MarkRiskView {
                text: format!(
                    "If every step hits, no later step can take the {kind}. A step after a miss might, and says so when it comes."
                ),
                warning: false,
            });
        }
        let (bench, _) = forge_of(&self.remainder.steps)?;
        let [marked, kept] = self.costs(costing);
        Some(MarkOfferView {
            blueprint: guide.blueprint.clone(),
            lead: format!(
                "{} turns {} into a {}.",
                uses_words(action),
                marked_words(marking),
                mark_name(marking.leaves, action)
            ),
            frees: format!(
                "The item's {frees}. The {kind} keeps the {} slot.",
                side_word(marking.side)
            ),
            retry: format!("{}.", step_instruction(retry, item, &guide.targets)),
            risks,
            last: format!("{bench}."),
            warning: marking.warning.clone(),
            marked,
            kept,
            cost_off: self.cost_off(costing),
            note: OFFER_NOTE.to_string(),
        })
    }
}

/// The forge step of a route with what it says to do, in any outcome of a
/// split.
fn forge_of(steps: &[StepView]) -> Option<(&str, &ForgeStep)> {
    steps.iter().find_map(|s| {
        s.forge
            .as_ref()
            .map(|f| (s.say.as_str(), f))
            .or_else(|| s.outcomes.iter().find_map(|o| forge_of(&o.steps)))
    })
}

/// Each step of `steps`, in any outcome of a split, that may take a
/// Forgemark or Bloodmark, by what it uses; the same line once.
fn later_risks(steps: &[StepView], out: &mut Vec<MarkRiskView>) {
    for s in steps {
        if let Some(loss) = &s.mark_loss {
            let used = s
                .action
                .as_ref()
                .map_or_else(|| "The step after it".to_string(), uses_words);
            let line = MarkRiskView {
                text: format!("{used} {}.", loss_words(loss)),
                warning: true,
            };
            if !out.contains(&line) {
                out.push(line);
            }
        }
        for o in &s.outcomes {
            later_risks(&o.steps, out);
        }
    }
}

/// `Forgemark` or `Bloodmark`.
fn kind_word(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Forgemark => "Forgemark",
        MarkKind::Bloodmark => "Bloodmark",
    }
}

/// The mark a currency leaves, a Forgemark by its grade: the currency's
/// minimum modifier level tells it, as the engine tells it
/// (`forgemark-grade-wording`): none for the plain one, 50 for the Perfect.
fn mark_name(kind: MarkKind, action: &ChosenAction) -> &'static str {
    match (kind, action.min_modifier_level) {
        (MarkKind::Bloodmark, _) => "Bloodmark",
        (MarkKind::Forgemark, None) => "Forgemark",
        (MarkKind::Forgemark, Some(50..)) => "Perfect Forgemark",
        (MarkKind::Forgemark, Some(_)) => "Greater Forgemark",
    }
}

/// A Forgemark or Bloodmark `m` on `item` as its panel names it, and what the
/// forge does with it; `None` for any other modifier. A bare Forgemark whose
/// grade the engine does not know says why, and asks to report the line. A
/// mark in an unknown wording is none here: the item that holds one is
/// refused.
pub(crate) fn bench_mark_view(item: &Item, m: &Modifier, side: &str) -> Option<BenchMarkView> {
    let mut random = format!("The forge turns it into a random {side}, fractured.");
    if let Some(why) = unknown_grade(item, m) {
        random.push_str(&format!(" Odds unknown: {why}. {REPORT_LINE}"));
    }
    let (name, text) = match m.forgemark {
        Some(Forgemark::Plain) => ("Forgemark", random),
        Some(Forgemark::Greater) => ("Greater Forgemark", random),
        Some(Forgemark::Perfect) => ("Perfect Forgemark", random),
        Some(Forgemark::Upgrading) => (
            "Upgrading Forgemark",
            "The forge raises the modifier it stands for by one tier; the copied text does not say which modifier that is.".to_string(),
        ),
        None if m.bloodmark.is_some() => (
            "Bloodmark",
            "The forge turns it into one of the item class's Bloodforged modifiers, fractured.".to_string(),
        ),
        None => return None,
    };
    Some(BenchMarkView {
        name: name.to_string(),
        text,
    })
}

/// The modifier a last-resort step marks, by its text on the item, or by its
/// side when an earlier step of the preview left it.
fn last_resort_words(mark: &LastResort) -> String {
    if mark.lines.is_empty() {
        format!("the {} an earlier step leaves", side_word(mark.side))
    } else {
        mod_text(&mark.lines)
    }
}

/// What a last-resort step gambles on: the forge's chance of the target it is
/// for, at its floor among `wanted`, and what a miss leaves. `None` on any
/// other step.
///
/// - `~7.4% that the forge turns it into +# to Accuracy Rating at tier 3 or
///   better.`;
/// - `odds unknown whether the forge turns it into Grants Skill: Unleash.` (a
///   Bloodforged target has one tier and no known chance).
pub(crate) fn last_resort_step(step: &StepView, wanted: &[Target]) -> Option<LastResortStepView> {
    let mark = step.last_resort.as_ref()?;
    let floor = (wanted.iter().find(|t| t.mod_id == mark.target))
        .and_then(|t| t.floor)
        .map(|f| format!(" at tier {f} or better"))
        .unwrap_or_default();
    let that = match mark.chance {
        Odds::Known { .. } => "that",
        Odds::Unknown { .. } => "whether",
    };
    Some(LastResortStepView {
        chance: format!(
            "{} {that} the forge turns it into {}{floor}.",
            odds_percent(&mark.chance),
            mod_text(&mark.target_lines)
        ),
        chance_detail: odds_detail(&mark.chance),
        miss: mark.miss.clone(),
    })
}

/// What cannot be undone on a mark step, either kind, in the engine's words;
/// `None` on any other step.
pub fn mark_warning(step: &StepView) -> Option<String> {
    let warning = (step.marking.as_ref().map(|m| &m.warning))
        .or(step.last_resort.as_ref().map(|l| &l.warning));
    warning.cloned()
}

/// The missed modifier a mark step marks, by its text on the item, or by
/// its side when an earlier step of the preview left it.
fn marked_words(marking: &Marking) -> String {
    if marking.lines.is_empty() {
        format!("the missed {}", side_word(marking.side))
    } else {
        mod_text(&marking.lines)
    }
}

/// A mark step's instruction: the currency, the modifier it goes on with its
/// side, what it leaves (for a last-resort one, and the target it is for),
/// and the grab after it, since the watch reads no Forgemark or Bloodmark:
///
/// - `Auric Gold on 10(8-12)% increased Cooldown Recovery Rate (suffix),
///   which becomes a Greater Forgemark; then grab the item`;
/// - `Eternal Gold on +150(142-174) to Evasion Rating (prefix), which becomes a
///   Perfect Forgemark for +# to Accuracy Rating; then grab the item`.
///
/// `None` on any other step.
pub(crate) fn mark_instruction(step: &StepView) -> Option<String> {
    let action = step.action.as_ref()?;
    let (what, on, side, leaves, target) = if let Some(m) = &step.marking {
        (marked_words(m), &m.lines, m.side, m.leaves, String::new())
    } else {
        let m = step.last_resort.as_ref()?;
        let target = format!(" for {}", mod_text(&m.target_lines));
        (last_resort_words(m), &m.lines, m.side, m.leaves, target)
    };
    let side = if on.is_empty() {
        String::new()
    } else {
        format!(" ({})", side_word(side))
    };
    Some(format!(
        "{} on {what}{side}, which becomes a {}{target}; then grab the item",
        uses_words(action),
        mark_name(leaves, action)
    ))
}

/// The marks a removal may take, named: `the Bloodmark`, `a Forgemark`, `a
/// Forgemark or Bloodmark`.
fn marks_words(marks: &[BenchMark]) -> String {
    match marks {
        [one] => format!("the {}", kind_word(one.kind)),
        many if many.iter().all(|m| m.kind == MarkKind::Forgemark) => "a Forgemark".to_string(),
        _ => "a Forgemark or Bloodmark".to_string(),
    }
}

/// What a removal does to a Forgemark or Bloodmark it may take: `may take
/// the Bloodmark 1 in 4 (~25%): <what the chance counts, with its labels>`,
/// `takes the Bloodmark, certain: …`, or `may take the Bloodmark, odds
/// unknown: <reason>`.
fn loss_words(loss: &MarkLoss) -> String {
    let marks = marks_words(&loss.marks);
    match &loss.odds {
        Odds::Unknown { reason } => format!("may take {marks}, odds unknown: {reason}"),
        Odds::Known { percent, basis, .. } if *percent >= 100.0 => {
            format!("takes {marks}, certain: {basis}")
        }
        Odds::Known { basis, .. } => format!(
            "may take {marks} {} ({}): {basis}",
            hits_in_total(&loss.odds),
            odds_percent(&loss.odds)
        ),
    }
}

/// A step's `mark_loss` line: `May take the Bloodmark 1 in 4 (~25%): <what
/// it counts, with its labels>. If it goes, its slot is free again and the
/// craft goes on.` `None` on a step that can take none.
pub fn mark_loss_line(step: &StepView) -> Option<String> {
    let words = loss_words(step.mark_loss.as_ref()?);
    let (first, rest) = words.split_at(1);
    Some(format!(
        "{}{rest}. If it goes, its slot is free again and the craft goes on.",
        first.to_uppercase()
    ))
}

/// A forge step's warning and outcomes; `None` on any other step.
pub fn forge_view(step: &StepView) -> Option<ForgeStepView> {
    let forge = step.forge.as_ref()?;
    Some(ForgeStepView {
        warning: forge.warning.clone(),
        outcomes: forge.marks.iter().map(forged_line).collect(),
    })
}

/// What one Forgemark or Bloodmark may become: `Bloodmark on a suffix
/// (Bloodvial of Rithva): odds unknown: <reason>.`; a Forgemark's pool,
/// `Forgemark on a prefix (<currency>): one of <n> modifiers, likeliest
/// <modifier> ~12%, <modifier> ~9.0% and <modifier> ~8.1% (<basis>).`
pub fn forged_line(forged: &ForgedMark) -> String {
    let mark = &forged.mark;
    let mut line = format!("{} on a {}", kind_word(mark.kind), side_word(mark.side));
    if let Some(id) = &mark.currency {
        line.push_str(&format!(" ({})", currency_name(id)));
    }
    let Some(pool) = forged.pool.filter(|_| forged.unknown.is_none()) else {
        let why = forged.unknown.as_deref().unwrap_or("what it may become is not known");
        return format!("{line}: odds unknown: {why}.");
    };
    line.push_str(&format!(": one of {pool} modifier{}", if pool == 1 { "" } else { "s" }));
    let likely: Vec<String> = forged
        .likely
        .iter()
        .map(|m| format!("{} {}", mod_text(&m.lines), odds_percent(&m.odds)))
        .collect();
    if !likely.is_empty() {
        line.push_str(&format!(", likeliest {}", word_list(&likely, "and")));
    }
    if let Some(basis) = &forged.basis {
        line.push_str(&format!(" ({basis})"));
    }
    line.push('.');
    line
}

/// For each modifier an essence swap may take, the Forgemark or Bloodmark
/// it is, in words, or `None`. One on `item` is known by its lines; one an
/// earlier step of the preview left has none, as any modifier such a step
/// placed, so those of its side the engine counts in `loss` and `item` does
/// not hold stand first among them.
pub(crate) fn swap_marks(removes: &[SwapMod], loss: Option<&MarkLoss>, item: &Item) -> Vec<Option<String>> {
    let mut left: Vec<&BenchMark> = loss.map(|l| l.marks.iter().collect()).unwrap_or_default();
    let mut take = |side: Side| {
        let at = left.iter().position(|m| m.side == side)?;
        Some(format!("the {}", kind_word(left.remove(at).kind)))
    };
    let mut named: Vec<Option<String>> = removes
        .iter()
        .map(|m| is_mark_of(item, m).then(|| take(m.side)).flatten())
        .collect();
    for (m, name) in removes.iter().zip(&mut named) {
        let placed = m.lines.is_empty() && !m.unrevealed && !m.desecrated && m.target.is_none();
        if name.is_none() && placed {
            *name = take(m.side);
        }
    }
    named
}

/// Whether `m` is a Forgemark or Bloodmark on `item`, by its lines.
pub(crate) fn is_mark_of(item: &Item, m: &SwapMod) -> bool {
    !m.lines.is_empty()
        && item.modifiers.iter().any(|x| {
            x.is_bench_mark() && x.lines.iter().map(|l| &l.text).eq(m.lines.iter())
        })
}

/// Whether the step leaves a Forgemark or Bloodmark, or finishes them: a
/// hover tells nothing after it.
pub(crate) fn marks_or_forges(step: &StepView) -> bool {
    matches!(step.goal, Goal::Mark | Goal::LastResort | Goal::Forge)
}

/// What the step can do to the item, for the watch. The most it can add and
/// remove is `ch-engine`'s own expectation of its action; no bound for a
/// transmutation, an alchemy, a desecration, a reveal, a fracture, a manual
/// step, or one that leaves or finishes a Forgemark or Bloodmark.
pub(crate) fn step_change(step: &StepView) -> StepChange {
    StepChange {
        most: step.action.as_ref().and_then(most_change),
        marks_or_forges: marks_or_forges(step),
    }
}

fn most_change(action: &ChosenAction) -> Option<MostChange> {
    let two = |change: OmenChange| {
        let named = action.omens.iter().any(|id| {
            catalogue_item(id)
                .and_then(|c| c.omen.as_ref())
                .is_some_and(|o| o.change == change)
        });
        if named {
            2
        } else {
            1
        }
    };
    let (adds, removes) = match action.effect {
        Effect::Add => (two(OmenChange::AddTwo), 0),
        Effect::Augment | Effect::Upgrade => (1, 0),
        Effect::Swap | Effect::Convert => (1, 1),
        Effect::Remove => (0, two(OmenChange::RemoveTwo)),
        Effect::RerollValues => (0, 0),
        Effect::Transmute
        | Effect::Alchemy
        | Effect::Desecrate
        | Effect::Reveal
        | Effect::Fracture
        | Effect::Manual
        | Effect::Omen
        | Effect::Mark
        | Effect::Forge => return None,
    };
    Some(MostChange { adds, removes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ch_engine::ch_item;
    use ch_engine::{ForgedMod, NoRemainder};

    const MANA: &str = "prefix-to-maximum-mana";
    const FIRE: &str = "suffix-to-fire-resistance";
    const REGEN: &str = "suffix-increased-mana-regeneration-rate";
    const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";

    const P_MANA: &str = "{ Prefix Modifier \"Zaffre\" (Tier: 2) — Mana }\n+170(165-179) to maximum Mana\n";
    const P_ACCURACY: &str =
        "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
    const S_FIRE: &str =
        "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance\n";
    /// A missed reveal, on either side, and a missed essence.
    const S_WRONG: &str =
        "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";
    const P_WRONG: &str =
        "{ Desecrated Prefix Modifier \"Amanamu's\" (Tier: 1) — Remnant }\nRemnants you create have 12(8-15)% increased effect\n";
    const S_CRAFTED: &str =
        "{ Crafted Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
    /// The Greater one: at item level 76 the plain grade's currency does not
    /// fit.
    const S_MARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nGreater Forgemark — Unscalable Value\n";

    fn item(rarity: &str, names: &str, mods: &[&str]) -> Item {
        ch_item::parse(&format!(
            "Item Class: Rings\nRarity: {rarity}\n{names}\n--------\nItem Level: 76\n--------\n{}",
            mods.concat()
        ))
        .unwrap()
    }

    fn rare(mods: &[&str]) -> Item {
        item("Rare", "Doom Loop\nAmethyst Ring", mods)
    }

    fn targets(list: &[(&str, Option<u32>)]) -> Vec<Target> {
        list.iter().map(|(id, floor)| Target::new(*id, *floor)).collect()
    }

    fn first(started: &Started) -> &StepView {
        match &started.next {
            Next::Step { step } => step,
            other => panic!("{other:?}"),
        }
    }

    /// Taking the offer gives the guide a craft started again with the
    /// switch on would have, but for bindings the engine makes afresh; and
    /// it takes it where that start no longer fits: a Magic route's item,
    /// made Rare since.
    #[test]
    fn taking_the_offer_starts_again_with_marks_on() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[(MANA, Some(2)), (FIRE, Some(5)), (SKILL_SPEED, None)]);
        let after = rare(&[P_MANA, S_FIRE, S_WRONG]);
        let take = |guide: &Guide| {
            let offered = Offered::new(&engine, guide, &after).unwrap().expect("an offer");
            offered.take(&engine, guide, &after).unwrap()
        };
        let own = engine.start("rare-clean-then-slam", &after, &list, &[]).unwrap();
        let taken = take(&own.guide);
        let again = engine
            .start_with_marks("rare-clean-then-slam", &after, &list, &[], true)
            .unwrap();
        assert_eq!((&taken.route, &taken.next), (&again.route, &again.next));
        let mut guide = taken.guide.clone();
        guide.bindings.clone_from(&again.guide.bindings);
        assert_eq!(guide, again.guide);

        let magic = item("Magic", "Zaffre Amethyst Ring", &[P_MANA]);
        let own = engine.start("magic-augment-essence", &magic, &list, &[]).unwrap();
        let refused = engine.start_with_marks("magic-augment-essence", &after, &list, &[], true);
        assert!(refused.is_err(), "the start fits a Rare item: {refused:?}");
        let taken = take(&own.guide);
        assert!(taken.guide.marks);
        assert_eq!(first(&taken).goal, Goal::Mark);
        // The guide goes on from it.
        let mut guide = taken.guide.clone();
        let marked = rare(&[P_MANA, S_FIRE, S_MARK]);
        let outcome = engine.observe(&mut guide, &after, &marked).unwrap();
        assert_eq!(outcome.result, ch_engine::OutcomeKind::Hit, "{:?}", outcome.reasons);
    }

    /// A missed prefix is offered a Forgemark, as a missed suffix is (until
    /// 1.0.5 its copy was not known, and none was); with its currency blocked,
    /// the next grade's, by its name.
    #[test]
    fn a_missed_prefix_is_offered_a_forgemark_by_its_grade() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[
            (MANA, Some(2)),
            ("desecrated-prefix-increased-attack-damage-while-on-low-life", Some(1)),
            (FIRE, Some(5)),
        ]);
        let missed = rare(&[P_MANA, P_WRONG, S_FIRE]);
        let lead = |blocked: &[String]| {
            let own = engine.start("rare-clean-then-slam", &missed, &list, blocked).unwrap();
            let offered = Offered::new(&engine, &own.guide, &missed).unwrap().expect("an offer");
            assert!(offered.last_resort_view(&own.guide, None).is_none());
            offered.view(&own.guide, &missed, None).unwrap().lead
        };
        // Item level 76: the plain grade's currency goes no higher than 64.
        let greater = lead(&[]);
        assert!(greater.starts_with("Auric Gold turns ") && greater.ends_with(" into a Greater Forgemark."), "{greater}");
        let perfect = lead(&["auric-gold".to_string()]);
        assert!(perfect.starts_with("Eternal Gold turns ") && perfect.ends_with(" into a Perfect Forgemark."), "{perfect}");
    }

    /// A last resort without a route is not offered, and `diag.log` holds
    /// the engine's own reason: its route does not finish, or it does and,
    /// planned afresh, begins with another step.
    #[test]
    fn a_last_resort_without_a_route_is_refused_for_the_reason_that_applies() {
        const ACCURACY: &str = "prefix-to-accuracy-rating";
        let engine = Engine::shipped().unwrap();
        // The prefixes are full and an accuracy prefix is missing.
        let full = rare(&[
            "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n",
            "{ Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }\n+150(142-174) to Evasion Rating\n",
            "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n",
            "{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }\n+13(11-15)% to Fire Resistance\n",
        ]);
        let list = targets(&[
            (MANA, Some(5)),
            ("prefix-to-maximum-life", Some(4)),
            (ACCURACY, Some(3)),
            (FIRE, Some(7)),
        ]);
        let ids = |list: &[&str]| list.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let start = |blueprint: &str| engine.start(blueprint, &full, &list, &[]).unwrap().guide;
        let refused = |guide: &Guide| {
            let made = engine.last_resort_offer(guide, &full).unwrap().expect("a last resort is next");
            assert!(made.remainder.is_none());
            let why = made.no_remainder.expect("the engine says why");
            let said = Offered::new(&engine, guide, &full).expect_err("no offer is shown");
            assert!(said.contains(&why.to_string()), "{said}\nengine: {why}");
            (why, said)
        };

        // The control: the same item with its removals blocked is offered it.
        let mut guide = start("essence-desecrate-double-slam");
        guide.blocked = ids(&["orb-of-annulment", "omen-of-whittling"]);
        assert!(Offered::new(&engine, &guide, &full).unwrap().is_some());

        // A desecrated suffix is wanted too. With its desecration bound to
        // the full side the mark is next; bound afresh, the route begins with
        // the desecration, and finishes.
        guide.targets.extend(targets(&[(SKILL_SPEED, None)]));
        guide.bindings = ["desecrate", "reveal", "light"].map(|s| (s.to_string(), ACCURACY.to_string())).into();
        let (why, said) = refused(&guide);
        assert!(matches!(why, NoRemainder::BeginsElsewhere { .. }), "{why:?}");
        assert!(!said.contains("does not finish"), "{said}");

        // With every bone blocked nothing ever places it.
        let mut guide = start("rare-clean-then-slam");
        guide.targets.extend(targets(&[(SKILL_SPEED, None)]));
        guide.blocked = ids(&["preserved-collarbone", "ancient-collarbone", "gnawed-collarbone"]);
        guide.bindings.clear();
        let (why, said) = refused(&guide);
        assert!(matches!(why, NoRemainder::CannotFinish { .. }), "{why:?}");
        assert!(said.contains("does not finish from this item: "), "{said}");
    }

    /// After a missed essence the retry's own removal can take the
    /// Forgemark, which the preview left and the item does not hold: the
    /// offer names the chance, and the swap's words name it.
    #[test]
    fn a_swap_names_the_forgemark_it_may_take() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[(REGEN, Some(2))]);
        let missed = rare(&[P_ACCURACY, S_CRAFTED]);
        let own = engine.start("rare-clean-then-slam", &missed, &list, &[]).unwrap();
        let offered = Offered::new(&engine, &own.guide, &missed).unwrap().expect("an offer");
        let view = offered.view(&own.guide, &missed, None).unwrap();
        assert!(view.frees.starts_with("The item's one crafted place"), "{}", view.frees);
        assert!(
            view.retry.contains("it removes +150(124-167) to Accuracy Rating or the Forgemark, one at random"),
            "{}",
            view.retry
        );
        assert_eq!(view.risks.len(), 1);
        let risk = &view.risks[0];
        assert!(risk.warning && risk.text.contains("may take the Forgemark 1 in 2 (~50%): "), "{}", risk.text);
        assert!(risk.text.contains("swap-removal-takes-mark: not established"), "{}", risk.text);

        // The same on the item that holds it.
        let marked = rare(&[P_ACCURACY, S_MARK]);
        let started = engine.start("rare-clean-then-slam", &marked, &list, &[]).unwrap();
        let said = step_instruction(first(&started), &marked, &list);
        assert!(said.contains("or the Forgemark, one at random"), "{said}");
    }

    #[test]
    fn loss_and_forge_words() {
        let mark = |kind, side| BenchMark {
            kind,
            side,
            currency: None,
        };
        let blood = mark(MarkKind::Bloodmark, Side::Suffix);
        let forge = mark(MarkKind::Forgemark, Side::Prefix);
        let loss = |marks: &[&BenchMark], odds| MarkLoss {
            marks: marks.iter().map(|m| (*m).clone()).collect(),
            of: 4,
            odds,
        };
        assert_eq!(
            loss_words(&loss(&[&blood, &forge], Odds::unknown("no level"))),
            "may take a Forgemark or Bloodmark, odds unknown: no level"
        );
        assert_eq!(
            loss_words(&loss(&[&forge, &forge], Odds::known(1, 3, "pairs"))),
            "may take a Forgemark 1 in 3 (~33%): 1 of 3 pairs"
        );
        assert!(loss_words(&loss(&[&blood], Odds::known(1, 1, "modifiers")))
            .starts_with("takes the Bloodmark, certain: "));

        let forged = ForgedMark {
            mark: BenchMark {
                currency: Some("bloodvial-of-rithva".to_string()),
                ..forge
            },
            pool: Some(23),
            likely: vec![ForgedMod {
                mod_id: MANA.to_string(),
                lines: vec!["+# to maximum Mana".to_string()],
                odds: Odds::known(12, 100, "weight"),
            }],
            basis: Some("as if forged alone".to_string()),
            unknown: None,
        };
        assert_eq!(
            forged_line(&forged),
            "Forgemark on a prefix (Bloodvial of Rithva): one of 23 modifiers, likeliest +# to maximum Mana ~12% (as if forged alone)."
        );
    }

    /// What the watch is told matches what the guide accepts of each action.
    #[test]
    fn a_steps_change_is_read_from_its_action() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[(MANA, Some(2))]);
        let started = engine
            .start("rare-clean-then-slam", &rare(&[P_ACCURACY]), &list, &[])
            .unwrap();
        let step = first(&started);
        let with = |effect, omens: &[&str]| {
            let mut step = step.clone();
            let action = step.action.as_mut().unwrap();
            action.effect = effect;
            action.omens = omens.iter().map(|o| o.to_string()).collect();
            step_change(&step).most.map(|m| (m.adds, m.removes))
        };
        for (effect, omens, most) in [
            (Effect::Add, &[][..], Some((1, 0))),
            (Effect::Add, &["omen-of-sinistral-exaltation"], Some((1, 0))),
            (Effect::Add, &["omen-of-greater-exaltation"], Some((2, 0))),
            (Effect::Augment, &[], Some((1, 0))),
            (Effect::Upgrade, &[], Some((1, 0))),
            (Effect::Swap, &[], Some((1, 1))),
            (Effect::Convert, &[], Some((1, 1))),
            (Effect::Remove, &[], Some((0, 1))),
            (Effect::Remove, &["omen-of-greater-annulment"], Some((0, 2))),
            (Effect::RerollValues, &[], Some((0, 0))),
            (Effect::Transmute, &[], None),
            (Effect::Alchemy, &[], None),
            (Effect::Desecrate, &[], None),
            (Effect::Reveal, &[], None),
            (Effect::Fracture, &[], None),
            (Effect::Manual, &[], None),
            (Effect::Mark, &[], None),
            (Effect::Forge, &[], None),
        ] {
            assert_eq!(with(effect, omens), most, "{effect:?} {omens:?}");
        }
        assert!(!step_change(step).marks_or_forges);
        for goal in [Goal::Mark, Goal::LastResort, Goal::Forge] {
            let mut step = step.clone();
            step.goal = goal;
            assert!(step_change(&step).marks_or_forges, "{goal:?}");
        }
    }
}
