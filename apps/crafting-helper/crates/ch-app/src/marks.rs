//! Forgemarks and Bloodmarks in the craft window
//! (docs/models/crafting-slots-spec.md, "Marks as recovery";
//! docs/crafting-helper/ui-design.md § "Mode guiding"): the offer to turn a
//! missed modifier into one, the words of the steps that leave, risk and
//! finish them, and what the screen watch is told of a step. What is
//! offered, risked and forged is the engine's; only the words are made
//! here. These marks are not the Mark of the Abyssal Lord, so no line says
//! a bare "the mark".
//!
//! - **The offer** ([`Offered`]): after a kept outcome, while the guide is
//!   active or stuck, `ch_engine::Engine::mark_offer` says whether the
//!   craft's marks switch, off when a craft starts, would make a mark step
//!   the next one. Taking it ([`Offered::take`]) turns the switch on in the
//!   guide itself, so it holds for this craft alone.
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
    catalogue_item, ChosenAction, Engine, ForgeStep, ForgedMark, FreedPlace, Guide, MarkOffer,
    Marking, Next, Route, Started, Status, StepView, SwapMod,
};
use ch_engine::{BenchMark, MarkLoss};
use ch_watch::{MostChange, StepChange};

use crate::craft::{
    currency_name, hits_in_total, mod_text, odds_percent, route_cost_view, side_word,
    step_instruction, uses_words, word_list, Costing,
};
use crate::view::{ForgeStepView, MarkCostView, MarkOfferView, MarkRiskView};

/// The sentence the status line ends with after an outcome that raised the
/// offer: the overlay shows nothing of it.
pub const OFFER_POINTER: &str = "A Bloodmark is offered in the helper's window.";

/// The status line once the offer is taken.
pub const MARKS_ON: &str = "Bloodmarks are on for this craft. This craft's history is cleared.";

/// The offer's Risk line when no later step of its route could take one.
/// That route assumes every step hits, so a removal only a miss leads to is
/// not in it; the step itself says so when the guide reaches it.
pub const NO_RISK: &str = "If every step hits, no later step can take the Bloodmark. A step after a miss might, and says so when it comes.";

/// What the offer's note always says.
pub const OFFER_NOTE: &str = "Nothing is marked unless you choose. Choosing it holds for this craft only: the route is planned again from this item, and this craft's history is cleared.";

/// The offer's Cost line with *Show average cost* off.
pub const OFFER_COST_OFF: &str =
    "Off. Turn on Show average cost in Settings to see what finishing costs with the Bloodmark and without it.";

/// The offer raised by the last kept outcome, with the rest of the guide's
/// own route from the same item for its cost.
#[derive(Debug, Clone)]
pub(crate) struct Offered {
    offer: MarkOffer,
    rest: Option<Route>,
}

impl Offered {
    /// What turning the marks switch on gives `guide` on `item`: `None` on a
    /// guide that waits for no step, and where the engine offers nothing.
    pub(crate) fn new(engine: &Engine, guide: &Guide, item: &Item) -> Result<Option<Offered>, String> {
        if !matches!(guide.status, Status::Active | Status::Stuck { .. }) {
            return Ok(None);
        }
        let offer = engine.mark_offer(guide, item).map_err(|e| e.to_string())?;
        // Kept only when it can be shown whole: what is pointed at is there.
        let whole = |o: &MarkOffer| {
            o.step.marking.is_some() && o.step.action.is_some() && forge_of(&o.remainder.steps).is_some()
        };
        Ok(offer.filter(whole).map(|offer| Offered {
            offer,
            rest: engine.remainder(guide, item).ok(),
        }))
    }

    /// The currency the offer spends, by id, for `diag.log`.
    pub(crate) fn currency(&self) -> &str {
        self.offer.step.action.as_ref().map_or("none", |a| a.uses.as_str())
    }

    /// The guide with the marks switch on, planned again from the item: the
    /// offer's route, on its mark step. Not `Engine::start_with_marks`: a
    /// route that starts on a Magic item no longer starts on the Rare one it
    /// made. The engine's refusal of the step, in its words, otherwise.
    pub(crate) fn take(&self, engine: &Engine, guide: &Guide, item: &Item) -> Result<Started, String> {
        let mut guide = guide.clone();
        guide.marks = true;
        guide.step.clone_from(&self.offer.step.id);
        guide.tries = 0;
        // The offer's route binds afresh.
        guide.bindings.clear();
        guide.status = Status::Active;
        let step = engine.current(&guide, item).map_err(|e| e.to_string())?;
        Ok(Started {
            guide,
            route: self.offer.remainder.clone(),
            next: Next::Step {
                step: Box::new(step),
            },
        })
    }

    /// The offer in the page's words, with *Show average cost* on the cost
    /// of both ways to finish (`costing`).
    pub(crate) fn view(&self, guide: &Guide, item: &Item, costing: Option<&Costing>) -> Option<MarkOfferView> {
        let marking = self.offer.step.marking.as_ref()?;
        let action = self.offer.step.action.as_ref()?;
        let kind = kind_word(marking.leaves);
        let frees = match marking.frees {
            FreedPlace::Desecrated => "one desecrated place, so a bone fits again",
            FreedPlace::Crafted => {
                "one crafted place, so an essence, an alloy or a liquid emotion fits again"
            }
        };
        let mut risks = Vec::new();
        later_risks(self.offer.remainder.steps.get(1..).unwrap_or_default(), &mut risks);
        if risks.is_empty() {
            risks.push(MarkRiskView {
                text: NO_RISK.to_string(),
                warning: false,
            });
        }
        let bench = forge_of(&self.offer.remainder.steps)?;
        let cost = |label: &str, route: Option<&Route>| {
            let c = route_cost_view(route?, &[], costing?, None)?;
            Some(MarkCostView {
                label: label.to_string(),
                text: c.text,
                detail: c.detail.into_iter().chain(c.thin).collect(),
            })
        };
        Some(MarkOfferView {
            blueprint: guide.blueprint.clone(),
            lead: format!("{} turns {} into a {kind}.", uses_words(action), marked_words(marking)),
            frees: format!(
                "The item's {frees}. The {kind} keeps the {} slot.",
                side_word(marking.side)
            ),
            retry: format!("{}.", step_instruction(&self.offer.retry, item, &guide.targets)),
            risks,
            last: format!("{}. {}", bench.0, bench.1.warning),
            marked: cost(&format!("With the {kind}"), Some(&self.offer.remainder)),
            kept: cost("This route without it", self.rest.as_ref()),
            cost_off: costing.is_none().then(|| OFFER_COST_OFF.to_string()),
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
/// side, what it leaves, and the grab after it, since the watch reads no
/// Forgemark or Bloodmark (`Bloodvial of Rithva on 10(8-12)% increased
/// Cooldown Recovery Rate (suffix), which becomes a Bloodmark; then grab the
/// item`). `None` on any other step.
pub(crate) fn mark_instruction(step: &StepView) -> Option<String> {
    let marking = step.marking.as_ref()?;
    let action = step.action.as_ref()?;
    let what = marked_words(marking);
    let side = if marking.lines.is_empty() {
        String::new()
    } else {
        format!(" ({})", side_word(marking.side))
    };
    Some(format!(
        "{} on {what}{side}, which becomes a {}; then grab the item",
        uses_words(action),
        kind_word(marking.leaves)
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

/// The fallback line of a step taken in a Forgemark's place: `<used, with
/// its omens> instead of a Forgemark: <reason>`, the reason the engine's
/// (`StepView::instead_of_forgemark`). `None` when none would have been
/// left.
pub fn forgemark_fallback_line(step: &StepView) -> Option<String> {
    let why = step.instead_of_forgemark.as_deref()?;
    let used = step
        .action
        .as_ref()
        .map_or_else(|| "this step".to_string(), uses_words);
    Some(format!("{used} instead of a Forgemark: {why}"))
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

/// Whether `m` is a Bloodmark on `item`, by its lines.
pub(crate) fn is_mark_of(item: &Item, m: &SwapMod) -> bool {
    !m.lines.is_empty()
        && item.modifiers.iter().any(|x| {
            x.bloodmark.is_some() && x.lines.iter().map(|l| &l.text).eq(m.lines.iter())
        })
}

/// Whether the step leaves a Forgemark or Bloodmark, or finishes them: a
/// hover tells nothing after it.
pub(crate) fn marks_or_forges(step: &StepView) -> bool {
    matches!(step.goal, Goal::Mark | Goal::Forge)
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
    use ch_engine::{ForgedMod, Target};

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
    const S_MARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";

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

    /// A step taken where a Forgemark would have been left says why, in the
    /// Fallback line's words.
    #[test]
    fn a_step_in_a_forgemarks_place_says_why() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[
            (MANA, Some(2)),
            ("desecrated-prefix-increased-attack-damage-while-on-low-life", Some(1)),
            (FIRE, Some(5)),
        ]);
        let missed = rare(&[P_MANA, P_WRONG, S_FIRE]);
        let start = |marks| {
            engine
                .start_with_marks("rare-clean-then-slam", &missed, &list, &[], marks)
                .unwrap()
        };
        let line = forgemark_fallback_line(first(&start(true))).expect("a line");
        assert!(line.contains(" instead of a Forgemark: how the game copies a Forgemark"), "{line}");
        assert_eq!(forgemark_fallback_line(first(&start(false))), None);
        // No Forgemark is offered either.
        assert!(Offered::new(&engine, &start(false).guide, &missed).unwrap().is_none());
    }

    /// After a missed essence the retry's own removal can take the
    /// Bloodmark, which the preview left and the item does not hold: the
    /// offer names the chance, and the swap's words name it.
    #[test]
    fn a_swap_names_the_bloodmark_it_may_take() {
        let engine = Engine::shipped().unwrap();
        let list = targets(&[(REGEN, Some(2))]);
        let missed = rare(&[P_ACCURACY, S_CRAFTED]);
        let own = engine.start("rare-clean-then-slam", &missed, &list, &[]).unwrap();
        let offered = Offered::new(&engine, &own.guide, &missed).unwrap().expect("an offer");
        let view = offered.view(&own.guide, &missed, None).unwrap();
        assert!(view.frees.starts_with("The item's one crafted place"), "{}", view.frees);
        assert!(
            view.retry.contains("it removes +150(124-167) to Accuracy Rating or the Bloodmark, one at random"),
            "{}",
            view.retry
        );
        assert_eq!(view.risks.len(), 1);
        let risk = &view.risks[0];
        assert!(risk.warning && risk.text.contains("may take the Bloodmark 1 in 2 (~50%): "), "{}", risk.text);
        assert!(risk.text.contains("swap-removal-takes-mark: not established"), "{}", risk.text);

        // The same on the item that holds it.
        let marked = rare(&[P_ACCURACY, S_MARK]);
        let started = engine.start("rare-clean-then-slam", &marked, &list, &[]).unwrap();
        let said = step_instruction(first(&started), &marked, &list);
        assert!(said.contains("or the Bloodmark, one at random"), "{said}");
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
        for goal in [Goal::Mark, Goal::Forge] {
            let mut step = step.clone();
            step.goal = goal;
            assert!(step_change(&step).marks_or_forges, "{goal:?}");
        }
    }
}
