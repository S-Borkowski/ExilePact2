//! A better route while guiding (1.0.2, `crafting-helper-1-0-2-fracture`;
//! docs/models/crafting-slots-spec.md § "A better route while guiding",
//! docs/crafting-helper/ui-design.md § "Mode guiding"): after a hit or a
//! miss that gained a target its step was not aiming at, or the harder of
//! those it aimed at, the guiding view carries `proposal` when a route from
//! the item now is more likely or cheaper than finishing this one; the
//! guide's route changes only by `switch_route`, and `keep_route`
//! dismisses it. Over constructed items (`tests/items/README.md`).

mod common;

use std::sync::Arc;

use ch_app::ch_engine::{Engine, Next, OutcomeKind, Target};
use ch_app::craft::{PROPOSAL_COST_OFF, PROPOSAL_CURRENT_LINE, PROPOSAL_NOTE, PROPOSAL_POINTER};
use ch_app::{App, GuidingView, OutcomeSource, OutcomeWord, PricesState, ProposalKind, StatusKind, View};
use common::*;
use serde_json::json;

fn guiding(view: &View) -> &GuidingView {
    view.craft.guiding.as_ref().expect("guiding")
}

fn status(view: &View) -> String {
    view.status.as_ref().map(|s| s.text.clone()).unwrap_or_default()
}

/// What the status line adds after an outcome that raised a proposal.
const POINTER: &str = "A better route is proposed in the helper's window.";

/// The Chaos reroll, guided on the quiver.
const REROLL: &str = "chaos-reroll";

/// `ch-engine`'s constructed Broadhead Quiver
/// (`crates/ch-engine/tests/items/essence-swap/quiver-swap.txt`): a
/// fractured Projectile Speed, an unrevealed desecrated prefix, Accuracy
/// T4; Attack Speed T2 and Dexterity T3. The item after a side slam that
/// landed Accuracy.
fn quiver_after() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/essence-swap/quiver-swap.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The same quiver without its Accuracy (`tests/items/quiver-better-route.txt`):
/// the item the Chaos reroll's side slam is taken on.
fn quiver_before() -> String {
    belt("quiver-better-route")
}

/// Accuracy T4, Attack Speed T2 and Dexterity T3 (as on the quiver after),
/// and increased Damage with Bow Skills T6, missing. On this quiver the
/// Chaos reroll's side slam aims at Accuracy and the Bow Skills damage, and
/// Accuracy has the higher known start weight: landing it is landing the
/// harder of the two, and finishing the route from there is ~85% likely.
fn quiver_targets() -> Vec<Target> {
    [
        ("prefix-to-accuracy-rating", 4),
        ("prefix-increased-damage-with-bow-skills", 6),
        ("suffix-increased-attack-speed", 2),
        ("suffix-to-dexterity", 3),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect()
}

/// An app guiding the Chaos reroll on the quiver before its slam.
fn guided(app: &Arc<App>) -> View {
    app.grab_text(Some(&quiver_before()));
    app.set_targets(&quiver_targets());
    app.choose_route(REROLL);
    let view = app.accept_craft();
    assert_eq!(guiding(&view).blueprint, REROLL, "{:?}", view.status);
    view
}

/// A started app guiding the quiver, the cost off.
fn quiver_app(dir: &std::path::Path) -> Arc<App> {
    let shell = FakeShell::default();
    let app = start(dir, &shell);
    guided(&app);
    app
}

/// The quiver after the slam with its Dexterity gone too: no single slam
/// does that.
fn quiver_unexpected() -> String {
    without_mod(&quiver_after(), "to Dexterity")
}

/// The engine's own reading of the quiver's slam, as a control: the step
/// it aims, the outcome, its windfalls and the remainder's chance.
fn engine_reading(before: &str, after: &str, list: &[Target], blueprint: &str) -> (Vec<String>, OutcomeKind, usize, Option<f64>) {
    let engine = Engine::shipped().unwrap();
    let before = ch_app::ch_item::parse(before).unwrap();
    let after = ch_app::ch_item::parse(after).unwrap();
    let started = engine.start(blueprint, &before, list, &[]).unwrap();
    let Next::Step { step } = &started.next else {
        panic!("no step: {:?}", started.next)
    };
    let mut guide = started.guide.clone();
    let out = engine.observe(&mut guide, &before, &after).unwrap();
    let found = engine.windfalls(&guide, &step.targets, &out, &after).unwrap();
    let rest = engine.remainder(&guide, &after).unwrap();
    (step.targets.clone(), out.result, found.len(), rest.chance.chance)
}

/// Baseline: a step that aimed at the target it landed is an ordinary hit,
/// on a listed route (the whittled ring's first Chaos Orb) and on a
/// state-ordered one (the owner's belt, its suffix side closed).
#[test]
fn aimed_hit_raises_no_proposal_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("ring"), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(g.history[0].result, ch_app::OutcomeWord::Hit);
    assert_eq!(g.proposal, None);
    let json = serde_json::to_value(g).unwrap();
    assert!(json.get("proposal").is_none(), "{json}");
    assert!(!status(&view).contains(POINTER), "{}", status(&view));
    app.shutdown();

    let app = start(&tmp.path().join("belt"), &shell);
    app.grab_text(Some(&belt("belt-2p1s")));
    app.set_targets(&belt_targets());
    app.set_craft_blocked(&lines(&["omen-of-sinistral-necromancy"]));
    app.choose_route(CLOSE);
    app.accept_craft();
    let view = app.grab_text(Some(&belt("belt-closed")));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(g.history[0].result, ch_app::OutcomeWord::Hit);
    assert_eq!(g.proposal, None);
    assert!(!status(&view).contains(POINTER), "{}", status(&view));
    app.shutdown();
}

/// The slam landed Accuracy, the harder of its two aims, and a route from
/// the quiver now is more likely than finishing the Chaos reroll: the
/// proposal, the current route beside each better one, and the status
/// line pointing at it.
#[test]
fn windfall_with_a_better_route_raises_the_proposal() {
    // The control: the engine reads a windfall and a remainder below
    // certain.
    let (aims, result, windfalls, rest) =
        engine_reading(&quiver_before(), &quiver_after(), &quiver_targets(), REROLL);
    assert_eq!(aims, ["prefix-to-accuracy-rating", "prefix-increased-damage-with-bow-skills"]);
    assert_eq!(result, OutcomeKind::Hit);
    assert_eq!(windfalls, 1);
    assert!(rest.is_some_and(|c| c < 0.9), "{rest:?}");

    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(g.history[0].result, OutcomeWord::Hit);
    let p = g.proposal.as_ref().expect("the proposal");
    assert!(
        p.text.starts_with("+# to Accuracy Rating (T4) landed: the harder of the targets this step aimed at (1 in "),
        "{}",
        p.text
    );
    assert!(
        p.text.contains("for #% increased Damage with Bow Skills; pre-1.0 weights from poe2db fetched 20"),
        "{}",
        p.text
    );
    assert!(p.text.ends_with(")."), "{}", p.text);
    let gained: Vec<&str> = p.gained.iter().map(|x| x.mod_id.as_str()).collect();
    assert_eq!(gained, ["prefix-to-accuracy-rating"]);
    assert_eq!(p.current.blueprint, REROLL);
    assert_eq!(p.current.title, "Finish this route");
    assert_eq!(p.current.chance, "~85%");
    assert!(!p.current.first_step.is_empty());
    // The average uses listed, one entry a currency or omen, to finish.
    assert_eq!(p.current.uses_basis.as_deref(), Some("to finish"));
    assert!(!p.current.average_uses.is_empty());
    assert_eq!(p.current.chance_words, "~85%");
    assert!(!p.alternatives.is_empty() && p.alternatives.len() <= 2);
    // A fractured Projectile Speed: no Fracturing Orb, so no fracture column.
    for alt in &p.alternatives {
        assert_eq!(alt.kind, ProposalKind::Route);
        assert_eq!(alt.title, "Another route from this item");
        assert_ne!(alt.blueprint, REROLL);
        assert_eq!(alt.chance, "certain");
        // The Chance row says why a route is certain; the short form stays.
        assert_eq!(alt.chance_words, "always finishes (misses are retried)");
        // The sentence says what the Chance row says, without its brackets.
        assert_eq!(alt.better, "More likely: always finishes, against ~85% to finish this route.");
        assert_eq!((&alt.odds, &alt.text, &alt.detail), (&None, &None, &None));
    }
    assert_eq!(p.note, PROPOSAL_NOTE);
    // The current column's `better` row holds a neutral line, never empty;
    // with the cost off every column's Cost row says it is off and where
    // to turn it on (the Settings label, *Show average cost*).
    assert_eq!(p.current_line, PROPOSAL_CURRENT_LINE);
    assert_eq!(p.current_line, "The route you are on.");
    assert_eq!(p.cost_off.as_deref(), Some(PROPOSAL_COST_OFF));
    assert_eq!(
        PROPOSAL_COST_OFF,
        "Off. Turn on Show average cost in Settings to see the least it can cost and the average to finish."
    );
    let line = view.status.as_ref().unwrap();
    assert_eq!(line.kind, StatusKind::Info);
    assert!(line.text.starts_with("Hit: "), "{}", line.text);
    assert!(line.text.ends_with(&format!(". {PROPOSAL_POINTER}")), "{}", line.text);
    assert_eq!(PROPOSAL_POINTER, POINTER);
    // The overlay shows nothing of it.
    let overlay = serde_json::to_string(&view.overlay).unwrap();
    assert!(!overlay.contains("Another route"), "{overlay}");
    app.shutdown();
}

/// A windfall with no route from the item now more likely than finishing
/// this one: nothing is proposed. The amulet of `ch-engine`'s gear walk
/// landed Chaos Resistance, the harder of the Chaos reroll slam's two aims,
/// and every route from there is as likely as finishing it.
#[test]
fn windfall_with_nothing_better_raises_none() {
    let after_path = app_root().join("crates/ch-engine/tests/items/gear/amulets-resist-spirit/10-slam-es.txt");
    let after = std::fs::read_to_string(&after_path).unwrap().replace("\r\n", "\n");
    let before = without_mod(&after, "to Chaos Resistance");
    let list = own_targets_plus(&after, ("prefix-increased-armour", None));
    let (_, result, windfalls, rest) = engine_reading(&before, &after, &list, REROLL);
    assert_ne!(result, OutcomeKind::Unexpected);
    assert_eq!(windfalls, 1, "the control reads a windfall");
    assert!(rest.is_some(), "the remainder's chance is known");

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&before));
    app.set_targets(&list);
    app.choose_route(REROLL);
    app.accept_craft();
    let view = app.grab_text(Some(&after));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(g.proposal, None);
    assert!(!status(&view).contains(POINTER), "{}", status(&view));
    app.shutdown();
}

/// The targets on `text` at their tiers (fractured, desecrated and
/// unrevealed ones left out), then `extra`.
fn own_targets_plus(text: &str, extra: (&str, Option<u32>)) -> Vec<Target> {
    let item = ch_app::ch_item::parse(text).unwrap();
    let mut list: Vec<Target> = ch_app::ch_data::join(&item)
        .mods
        .iter()
        .filter(|m| !m.fractured && !m.desecrated && !m.unrevealed)
        .filter_map(|m| m.matched().map(|x| Target::new(x.mod_id.as_str(), Some(x.tier))))
        .collect();
    list.push(match extra.1 {
        Some(floor) => Target::new(extra.0, Some(floor)),
        None => Target::flexible(extra.0),
    });
    list
}

/// A windfall while finishing the route has no known chance: nothing can
/// be called better, so nothing is proposed. The amulet's Chaos
/// Resistance landed on `04-void-chaos`, where the Chaos reroll's chance
/// from there is unknown.
#[test]
fn unknown_remainder_raises_none() {
    let after_path = app_root().join("crates/ch-engine/tests/items/gear/amulets-resist-spirit/04-void-chaos.txt");
    let after = std::fs::read_to_string(&after_path).unwrap().replace("\r\n", "\n");
    let before = without_mod(&after, "to Chaos Resistance");
    let list = own_targets_plus(&after, ("prefix-increased-armour", None));
    let (_, result, windfalls, rest) = engine_reading(&before, &after, &list, REROLL);
    assert_ne!(result, OutcomeKind::Unexpected);
    assert_eq!(windfalls, 1, "the control reads a windfall");
    assert_eq!(rest, None, "the remainder's chance is unknown");

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&before));
    app.set_targets(&list);
    app.choose_route(REROLL);
    app.accept_craft();
    let view = app.grab_text(Some(&after));
    assert_eq!(guiding(&view).history.len(), 1);
    assert_eq!(guiding(&view).proposal, None);
    assert!(!status(&view).contains(POINTER));
    app.shutdown();
}

/// A change the slam cannot make (Accuracy landed and Dexterity gone) is
/// unexpected: the guide goes to re-plan and nothing is proposed.
#[test]
fn an_unexpected_change_raises_no_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_unexpected()));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(g.history[0].result, OutcomeWord::Unexpected);
    assert_eq!(g.proposal, None);
    assert!(!status(&view).contains(POINTER));
    app.shutdown();
}

/// The proposal never moves the guide: its blueprint, step and history are
/// the engine's for the outcome, across further views, until a switch.
#[test]
fn proposal_never_switches_by_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    assert!(guiding(&view).proposal.is_some());
    // What the engine says comes next after this outcome, on this route.
    let engine = Engine::shipped().unwrap();
    let before = ch_app::ch_item::parse(&quiver_before()).unwrap();
    let after = ch_app::ch_item::parse(&quiver_after()).unwrap();
    let mut guide = engine.start(REROLL, &before, &quiver_targets(), &[]).unwrap().guide;
    let out = engine.observe(&mut guide, &before, &after).unwrap();
    let Next::Step { step } = &out.next else {
        panic!("{:?}", out.next)
    };
    for view in [view.clone(), app.get_view(), app.get_view()] {
        let g = guiding(&view);
        assert_eq!(g.blueprint, REROLL);
        assert_eq!(g.history.len(), 1);
        assert_eq!(g.step.as_ref().unwrap().step.id, step.id);
        assert!(g.proposal.is_some());
    }
    app.shutdown();
}

/// `switch_route` to an alternative the proposal shows: that route starts
/// on the quiver as it now is, the history is cleared, the status line says
/// so, and the proposal goes.
#[test]
fn switch_route_starts_the_chosen_route_on_the_item_now() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    let alt = guiding(&view).proposal.as_ref().unwrap().alternatives[0].clone();
    let view = app.switch_route(&alt.blueprint);
    let line = view.status.as_ref().unwrap();
    assert_eq!(line.kind, StatusKind::Info);
    assert_eq!(
        line.text,
        format!("Route switched: {}. This craft's history is cleared.", alt.title)
    );
    let g = guiding(&view);
    assert_eq!(g.blueprint, alt.blueprint);
    assert!(g.history.is_empty());
    assert_eq!(g.proposal, None);
    // On the item now: the engine's start of that route on the quiver after.
    let engine = Engine::shipped().unwrap();
    let after = ch_app::ch_item::parse(&quiver_after()).unwrap();
    let started = engine.start(&alt.blueprint, &after, &quiver_targets(), &[]).unwrap();
    let Next::Step { step } = &started.next else {
        panic!("{:?}", started.next)
    };
    assert_eq!(g.step.as_ref().unwrap().step.id, step.id);
    assert_eq!(g.item.modifiers.len(), guiding(&app.get_view()).item.modifiers.len());
    let accuracy = g.item.modifiers.iter().any(|m| m.lines.iter().any(|l| l.contains("Accuracy")));
    assert!(accuracy, "the item now holds the Accuracy that landed");
    app.shutdown();
}

/// With no proposal shown, `switch_route` is refused and the craft is as
/// it was.
#[test]
fn switch_route_is_refused_without_a_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let before = app.get_view();
    let view = app.switch_route("close-a-side");
    let line = view.status.as_ref().unwrap();
    assert_eq!(line.kind, StatusKind::Error);
    assert_eq!(line.text, "Can't switch route: no better route is proposed.");
    assert_eq!(view.craft, before.craft);
    // Nor in planning.
    let view = app.end_craft();
    let view2 = app.switch_route("close-a-side");
    assert_eq!(view2.status.as_ref().unwrap().text, "Can't switch route: no craft is in progress.");
    assert_eq!(view2.craft, view.craft);
    app.shutdown();
}

/// A route the proposal does not show is refused, the proposal and the
/// guide unchanged.
#[test]
fn switch_route_is_refused_for_a_route_not_proposed() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let shown = app.grab_text(Some(&quiver_after()));
    let p = guiding(&shown).proposal.clone().unwrap();
    for other in [REROLL, "rings-resist-whittle", "no-such-blueprint"] {
        assert!(p.alternatives.iter().all(|a| a.blueprint != other));
        let view = app.switch_route(other);
        let line = view.status.as_ref().unwrap();
        assert_eq!(line.kind, StatusKind::Error);
        assert_eq!(
            line.text,
            format!("Can't switch route: `{other}` is not a route the proposal offers.")
        );
        assert_eq!(view.craft, shown.craft);
    }
    app.shutdown();
}

/// `keep_route` dismisses the proposal: the guide stays, and it is not
/// shown again until another windfall. With none shown it is refused.
#[test]
fn keep_route_dismisses_the_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let shown = app.grab_text(Some(&quiver_after()));
    assert!(guiding(&shown).proposal.is_some());
    let view = app.keep_route();
    assert_eq!(view.status.as_ref().unwrap().text, "Kept the current route.");
    let g = guiding(&view);
    assert_eq!(g.proposal, None);
    assert_eq!(g.blueprint, REROLL);
    assert_eq!(g.history, guiding(&shown).history);
    assert_eq!(g.step, guiding(&shown).step);
    assert_eq!(guiding(&app.get_view()).proposal, None);
    let view = app.keep_route();
    let line = view.status.as_ref().unwrap();
    assert_eq!(line.kind, StatusKind::Error);
    assert_eq!(line.text, "Can't keep route: no better route is proposed.");
    app.shutdown();
}

/// The next kept outcome replaces the proposal or clears it; ending the
/// craft clears it too.
#[test]
fn the_next_outcome_clears_the_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    assert!(guiding(&view).proposal.is_some());
    // The next grab is a change the step did not expect: kept, no windfall.
    let view = app.grab_text(Some(&quiver_unexpected()));
    let g = guiding(&view);
    assert_eq!(g.history.len(), 2);
    assert_eq!(g.proposal, None);
    assert!(!status(&view).contains(POINTER));

    // Ending the craft clears it: a new craft starts with none.
    let app = quiver_app(&tmp.path().join("end"));
    let view = app.grab_text(Some(&quiver_after()));
    assert!(guiding(&view).proposal.is_some());
    let view = app.end_craft();
    assert!(view.craft.guiding.is_none());
    app.set_targets(&quiver_targets());
    app.choose_route(REROLL);
    let view = app.accept_craft();
    assert_eq!(guiding(&view).proposal, None);
    app.shutdown();
}

/// A started app with *Show average cost* on, the hour priced.
fn cost_quiver_app(dir: &std::path::Path) -> Arc<App> {
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced_hour(ch_app::DEFAULT_TRADE_LEAGUE, &[], &[])));
    save_settings(dir, &json!({ "schema": 1, "show_cost": true }));
    let app = start(dir, &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state != PricesState::Asking)
    });
    app
}

/// With the cost on, every column's cost leaves the base price out, even
/// with one typed for the craft: the item is already paid for.
#[test]
fn proposal_costs_leave_the_base_price_out() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_quiver_app(tmp.path());
    app.grab_text(Some(&quiver_before()));
    app.set_targets(&quiver_targets());
    app.set_base_price(Some(5.0));
    app.choose_route(REROLL);
    app.accept_craft();
    let view = app.grab_text(Some(&quiver_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    let mut costs = vec![p.current.cost.clone().expect("the current route's cost")];
    for alt in &p.alternatives {
        costs.push(alt.cost.clone().expect("an alternative's cost"));
    }
    for c in &costs {
        assert!(c.detail.iter().any(|d| d == "The base is not counted."), "{:?}", c.detail);
        assert!(c.breakdown.iter().all(|b| b.name != "The base"), "{:?}", c.breakdown);
        assert!(!c.amounts.is_empty(), "{c:?}");
    }
    assert!(p.note.starts_with("Not counted: the item's base price, already paid."));
    app.shutdown();
}

/// With the cost off the proposal compares by chance alone: no column
/// carries a cost, and every alternative is better by being more likely.
#[test]
fn cost_off_compares_by_chance_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    assert_eq!(p.current.cost, None);
    let json = serde_json::to_value(&p).unwrap();
    assert!(json["current"].get("cost").is_none(), "{json}");
    for alt in &p.alternatives {
        assert_eq!(alt.cost, None);
        assert!(alt.better.starts_with("More likely: "), "{}", alt.better);
        assert!(!alt.better.contains("Exalted"), "{}", alt.better);
    }
    app.shutdown();
}

/// With the cost off the alternatives are ranked by chance, the most likely
/// first and marked so, the lead line naming it with both chances; no
/// column has a cost line.
#[test]
fn cost_off_marks_the_most_likely_first() {
    let tmp = tempfile::tempdir().unwrap();
    let app = quiver_app(tmp.path());
    let view = app.grab_text(Some(&quiver_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    let best = &p.alternatives[0];
    assert_eq!(best.mark.as_deref(), Some("Most likely"));
    assert!(p.alternatives.iter().skip(1).all(|a| a.mark.is_none()), "{:?}", p.alternatives);
    assert_eq!(best.chance, "certain");
    assert_eq!(p.lead, "Best: Another route from this item, always finishes, against ~85% to finish this route.");
    // No cost lines with the cost off; the average uses are there all the
    // same, to finish.
    assert_eq!((&p.current.least, &p.current.to_finish), (&None, &None));
    assert!(p.alternatives.iter().all(|a| a.least.is_none() && a.to_finish.is_none()));
    let json = serde_json::to_value(&p).unwrap();
    assert!(json["current"].get("least").is_none(), "{json}");
    assert!(json["current"].get("to_finish").is_none(), "{json}");
    assert!(json["alternatives"][0]["mark"].is_string(), "{json}");
    for c in std::iter::once((&p.current.uses_basis, &p.current.average_uses))
        .chain(p.alternatives.iter().map(|a| (&a.uses_basis, &a.average_uses)))
    {
        assert_eq!(c.0.as_deref(), Some("to finish"));
        assert!(!c.1.is_empty());
    }
    app.shutdown();
}

/// The amount of Exalted Orbs a cost line or a cost carries.
fn exalted(amounts: &[ch_app::CostAmountView]) -> f64 {
    assert_eq!(amounts[0].unit, "Exalted Orbs");
    amounts[0].amount.as_deref().expect("an Exalted amount").parse().unwrap()
}

/// With the cost on, every column's Cost row has two labelled lines, each in
/// the three units: `If every step lands first time: …`, the least it can
/// cost (one pass down the hit path, `ch_engine::cost::least_spend`), and
/// `On average, to finish: …`, the route's own total per finished item,
/// misses, retries and restarts counted. Every column here has a step that
/// can miss, so the least is below the average in each, the certain
/// alternative too (owner, 2026-12-21: the least is what a lucky pass
/// costs). The average uses are listed to finish: each one attempt's over
/// the chance. No alternative is cheaper than finishing the route (the certain
/// one costs a little more to finish), so they are ranked by chance: `Cost`
/// cannot claim a column that costs more than the current route is the
/// cheapest.
#[test]
fn every_column_shows_the_least_and_the_cost_to_finish() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_quiver_app(tmp.path());
    guided(&app);
    let view = app.grab_text(Some(&quiver_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    assert_eq!(p.current.chance, "~85%");
    assert_eq!(p.current.chance_words, "~85%");
    // With the cost on, no cost-off line, absent rather than `null`.
    assert_eq!(p.cost_off, None);
    assert!(serde_json::to_value(&p).unwrap().get("cost_off").is_none());
    assert_eq!(p.current_line, PROPOSAL_CURRENT_LINE);
    let cost = p.current.cost.clone().expect("the current route's cost");
    let one = p.current.least.clone().expect("the least it can cost");
    let all = p.current.to_finish.clone().expect("the cost to finish");
    assert_eq!(one.label, "If every step lands first time");
    assert_eq!(all.label, "On average, to finish");
    assert_eq!(one.words, None);
    assert_eq!(all.words, None);
    assert!(one.text.starts_with("If every step lands first time: about "), "{}", one.text);
    assert!(all.text.starts_with("On average, to finish: about "), "{}", all.text);
    for line in [&one, &all] {
        // `1 Chaos Orb` in the singular, as the amounts write one.
        assert!(line.text.contains(" Exalted Orb") && line.text.contains(" Chaos Orb"), "{}", line.text);
        assert!(line.text.contains(" Divine Orb"), "{}", line.text);
        assert_eq!(line.amounts.len(), 3);
        assert!(!line.at_least);
    }
    // To finish is the route's own total per finished item.
    assert_eq!(cost.basis.as_deref(), Some("per finished item"));
    assert_eq!(all.amounts, cost.amounts);
    let (least_ex, all_ex) = (exalted(&one.amounts), exalted(&all.amounts));
    assert!(least_ex < all_ex, "{least_ex} at least against {all_ex} to finish");
    // The average uses to finish: more of each than one try spends.
    assert_eq!(p.current.uses_basis.as_deref(), Some("to finish"));
    let first = &p.current.average_uses[0];
    assert_eq!(first.name, "Essence of Hysteria");
    assert!(first.count.parse::<f64>().unwrap() > 1.0, "{first:?}");
    for alt in &p.alternatives {
        assert_eq!(alt.chance, "certain");
        assert_eq!(alt.chance_words, "always finishes (misses are retried)");
        let one = alt.least.as_ref().expect("an alternative's least");
        let all = alt.to_finish.as_ref().expect("an alternative's cost to finish");
        // Both lines priced in the three orbs; certain, but a step can miss
        // (its reveal), so the lucky pass costs less than the average.
        assert_eq!(one.words, None);
        assert!(one.text.starts_with("If every step lands first time: about "), "{}", one.text);
        assert!(one.text.contains(" Divine Orb"), "{}", one.text);
        assert_eq!(one.amounts.len(), 3);
        assert!(exalted(&one.amounts) < exalted(&all.amounts), "{} / {}", one.text, all.text);
        assert_eq!(all.amounts, alt.cost.as_ref().unwrap().amounts);
        assert!(all.text.starts_with("On average, to finish: about "), "{}", all.text);
        assert!(alt.better.starts_with("More likely: "), "{}", alt.better);
        assert_eq!(alt.uses_basis.as_deref(), Some("to finish"));
    }
    assert_eq!(p.alternatives[0].mark.as_deref(), Some("Most likely"));
    assert!(p.lead.ends_with(", always finishes, against ~85% to finish this route."), "{}", p.lead);
    app.shutdown();
}

/// With the cost on and every alternative with a full cost per finished
/// item, the boots' alternatives are ranked by it, the cheapest first: the
/// other route (about 25 Exalted Orbs) before fracturing first (about 144),
/// against about 222 for finishing the Chaos reroll. The cheapest alone is
/// marked, and the lead line names it with both totals.
#[test]
fn the_cheapest_route_comes_first_and_is_marked() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_boots_app(tmp.path());
    let view = app.grab_text(Some(&boots_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    assert_eq!(p.alternatives.len(), 2);
    let kinds: Vec<ProposalKind> = p.alternatives.iter().map(|a| a.kind).collect();
    assert_eq!(kinds, [ProposalKind::Route, ProposalKind::Fracture]);
    let best = &p.alternatives[0];
    assert_eq!(best.title, "Another route from this item");
    assert_eq!(best.mark.as_deref(), Some("Cheapest"));
    assert_eq!(p.alternatives[1].mark, None);
    // The totals per finished item, as each column's `better` says them.
    let total = |better: &str| -> f64 {
        better
            .split("about ")
            .nth(1)
            .and_then(|s| s.split(' ').next())
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("no total in {better}"))
    };
    let totals: Vec<f64> = p.alternatives.iter().map(|a| total(&a.better)).collect();
    assert!(totals[0] < totals[1], "{totals:?}");
    let cheaper = best.better.strip_prefix("Cheaper: ").expect(&best.better);
    assert_eq!(p.lead, format!("Best: {}, {cheaper}", best.title));
    assert!(
        p.lead.starts_with("Best: Another route from this item, about ")
            && p.lead.ends_with(" Exalted Orbs per finished item."),
        "{}",
        p.lead
    );
    // Every column here always finishes, but each has a step that can miss:
    // the least, one lucky pass, is below the average to finish.
    let columns = std::iter::once((&p.current.chance_words, &p.current.least, &p.current.to_finish))
        .chain(p.alternatives.iter().map(|a| (&a.chance_words, &a.least, &a.to_finish)));
    for (words, one, all) in columns {
        assert_eq!(words, "always finishes (misses are retried)");
        assert!(all.as_ref().is_some_and(|l| l.words.is_none() && l.amounts.len() == 3), "{all:?}");
        let one = one.as_ref().expect("the least");
        assert!(one.words.is_none() && one.amounts.len() == 3, "{one:?}");
        assert!(exalted(&one.amounts) < exalted(&all.as_ref().unwrap().amounts), "{one:?}");
    }
    let to_finish = |c: &Option<ch_app::ProposalCostLineView>| exalted(&c.as_ref().unwrap().amounts);
    assert!(to_finish(&best.to_finish) < to_finish(&p.alternatives[1].to_finish));
    assert!(to_finish(&p.alternatives[1].to_finish) < to_finish(&p.current.to_finish));
    app.shutdown();
}

/// `ch-engine`'s constructed Cavalry Boots (`crates/ch-engine/tests/items/fracture/boots-five.txt`):
/// Movement Speed T2 and Life T3; Fire, Cold Resistance and Dexterity T3,
/// nothing fractured, desecrated or unrevealed. The item after a Chaos
/// reroll's slam that landed Fire Resistance.
fn boots_after() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/fracture/boots-five.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The boots before the slam: Fire Resistance not yet on them.
fn boots_before() -> String {
    without_mod(&boots_after(), "to Fire Resistance")
}

/// Each modifier on the boots after at its tier, and increased Evasion
/// Rating as high as possible, missing.
fn boots_targets() -> Vec<Target> {
    own_targets_plus(&boots_after(), ("prefix-increased-evasion-rating", None))
}

/// With the cost on, the boots guided on the Chaos reroll up to the slam.
fn cost_boots_app(dir: &std::path::Path) -> Arc<App> {
    let app = cost_quiver_app(dir);
    app.grab_text(Some(&boots_before()));
    app.set_targets(&boots_targets());
    app.choose_route(REROLL);
    let view = app.accept_craft();
    assert_eq!(guiding(&view).blueprint, REROLL, "{:?}", view.status);
    app
}

/// The slam landed Fire Resistance, a target the Fracturing Orb can pick on
/// the boots now; with the cost on, fracturing first is cheaper per
/// finished item than finishing the Chaos reroll, so the proposal carries
/// a fracture column with its gamble, labelled a simulator reading.
#[test]
fn a_cheaper_fracture_is_proposed_with_its_gamble() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_boots_app(tmp.path());
    let view = app.grab_text(Some(&boots_after()));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    let gained: Vec<&str> = p.gained.iter().map(|x| x.mod_id.as_str()).collect();
    assert_eq!(gained, ["suffix-to-fire-resistance"]);
    // Ranked by cost (`the_cheapest_route_comes_first_and_is_marked`): the
    // fracture column is wherever its total puts it.
    let fracture = p
        .alternatives
        .iter()
        .find(|a| a.kind == ProposalKind::Fracture)
        .expect("a fracture column");
    assert_eq!(fracture.blueprint, "chaos-reroll-fracture-first");
    assert_eq!(fracture.title, "Fracture +#% to Fire Resistance");
    assert!(fracture.better.starts_with("Cheaper: about "), "{}", fracture.better);
    // The column's route is worked whichever target the orb fractures, not
    // only the one its title names.
    assert!(
        fracture
            .better
            .ends_with(" Exalted Orbs per finished item, whichever target the orb fractures."),
        "{}",
        fracture.better
    );
    // A route column's sentence keeps its own ending.
    for alt in p.alternatives.iter().filter(|a| a.kind == ProposalKind::Route) {
        assert!(!alt.better.contains("whichever target"), "{}", alt.better);
    }
    // Five modifiers the orb can fracture, every one a target.
    assert_eq!(fracture.odds.as_deref(), Some("~20%"));
    assert_eq!(
        fracture.text.as_deref(),
        Some("that a Fracturing Orb fractures +#% to Fire Resistance; certain that it fractures a target.")
    );
    let detail = fracture.detail.as_deref().unwrap();
    assert!(detail.contains(ch_app::ch_engine::ch_blueprint::catalogue::SIMULATOR_LABEL), "{detail}");
    assert!(fracture.cost.is_some());
    assert!(p.current.cost.is_some());
    // Never more than one column a kind.
    assert!(p.alternatives.len() <= 2);
    assert_eq!(p.alternatives.iter().filter(|a| a.kind == ProposalKind::Fracture).count(), 1);
    // The same windfall with the cost off: the routes are as likely, so
    // nothing is proposed.
    let off = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app2 = start(off.path(), &shell);
    app2.grab_text(Some(&boots_before()));
    app2.set_targets(&boots_targets());
    app2.choose_route(REROLL);
    app2.accept_craft();
    let view = app2.grab_text(Some(&boots_after()));
    assert_eq!(guiding(&view).history.len(), 1);
    assert_eq!(guiding(&view).proposal, None);
    app2.shutdown();
    // Switching takes the fracture route on the boots as they are.
    let view = app.switch_route("chaos-reroll-fracture-first");
    let g = guiding(&view);
    assert_eq!(g.blueprint, "chaos-reroll-fracture-first");
    assert!(g.history.is_empty());
    assert_eq!(
        view.status.as_ref().unwrap().text,
        "Route switched: Fracture +#% to Fire Resistance. This craft's history is cleared."
    );
    app.shutdown();
}

/// The same windfall read from the screen raises a proposal, and the
/// status line points at it. The boots (the screen watch reads no item
/// with a fractured or unrevealed modifier), with the cost on.
#[test]
fn a_screen_read_windfall_raises_the_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("screen");
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced_hour(ch_app::DEFAULT_TRADE_LEAGUE, &[], &[])));
    save_settings(&dir, &json!({ "schema": 1, "show_cost": true }));
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&boots_after()));
    let (app, ms) = start_watching(&dir, &shell, &screen);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state != PricesState::Asking)
    });
    app.grab_text(Some(&boots_before()));
    app.set_targets(&boots_targets());
    app.choose_route(REROLL);
    assert_eq!(guiding(&app.accept_craft()).blueprint, REROLL);
    for _ in 0..2 {
        app.tick_watch();
        ms.fetch_add(400, std::sync::atomic::Ordering::SeqCst);
    }
    let view = app.get_view();
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1, "{:?} {:?}", view.status, g.watch);
    assert_eq!(g.history[0].source, OutcomeSource::Screen);
    let p = g.proposal.as_ref().expect("the proposal");
    assert!(!p.alternatives.is_empty());
    assert_eq!(p.gained[0].mod_id, "suffix-to-fire-resistance");
    assert_eq!(g.blueprint, REROLL, "never switched");
    let line = status(&view);
    assert!(line.ends_with(&format!("Read from the screen. {POINTER}")), "{line}");
    // The screen read logs the windfall reading as a grab does.
    let log = windfall_lines(&dir);
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].contains("suffix-to-fire-resistance"), "{}", log[0]);
    assert!(log[0].contains("proposal: shown "), "{}", log[0]);
    app.shutdown();
}

/// The `diag.log` lines of `dir` that say what an outcome's windfall
/// reading did (`craft: windfall ...`, `craft: windfalls ...`).
fn windfall_lines(dir: &std::path::Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("craft: windfall"))
        .collect()
}

/// `diag.log` holds no item text: none of `text`'s lines past its header
/// (the item's name, base and modifier lines).
fn no_item_text(dir: &std::path::Path, text: &str) {
    let log = std::fs::read_to_string(dir.join("diag.log")).unwrap();
    for line in text.lines().skip(2).filter(|l| !l.starts_with('-') && !l.starts_with('{') && l.len() > 4) {
        let words = line.split('(').next().unwrap().trim();
        assert!(!log.contains(words), "diag.log holds the item's text: {words}");
    }
}

/// The boots' slam landed Fire Resistance and the proposal is shown: after
/// the outcome's own `craft: hit at` line, one line names the windfall by
/// its modifier id and how many alternatives the proposal shows.
#[test]
fn windfall_diag_line_names_the_proposal_shown() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_boots_app(tmp.path());
    assert_eq!(windfall_lines(tmp.path()), Vec::<String>::new(), "nothing kept yet");
    let view = app.grab_text(Some(&boots_after()));
    let shown = guiding(&view).proposal.as_ref().expect("the proposal").alternatives.len();
    app.shutdown();
    let log = diag_lines(tmp.path());
    let at = log
        .iter()
        .position(|l| l.starts_with("craft: hit at ") || l.starts_with("craft: miss at "))
        .expect("the outcome's line");
    let lines = windfall_lines(tmp.path());
    assert_eq!(lines.len(), 1, "{log:?}");
    assert_eq!(log[at + 1], lines[0], "{log:?}");
    let line = &lines[0];
    assert!(line.starts_with("craft: windfall "), "{line}");
    assert!(line.contains("suffix-to-fire-resistance"), "{line}");
    assert!(line.contains(" unaimed") || line.contains(" harder"), "{line}");
    assert!(line.contains(&format!("proposal: shown {shown}")), "{line}");
    no_item_text(tmp.path(), &boots_after());
}

/// The same windfall with the cost off: every route from the boots now is
/// as likely as finishing the Chaos reroll, so the line says none is
/// better, and what was compared: each kind's candidate, ranked by chance
/// with the cost off. Negative control: a hit on the target its step aimed
/// at reads no windfall and writes no line.
#[test]
fn windfall_diag_line_says_none_better() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let dir = tmp.path().join("boots");
    let app = start(&dir, &shell);
    app.grab_text(Some(&boots_before()));
    app.set_targets(&boots_targets());
    app.choose_route(REROLL);
    app.accept_craft();
    let view = app.grab_text(Some(&boots_after()));
    assert_eq!(guiding(&view).history.len(), 1);
    assert_eq!(guiding(&view).proposal, None);
    app.shutdown();
    let lines = windfall_lines(&dir);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("craft: windfall "), "{}", lines[0]);
    assert!(lines[0].contains("suffix-to-fire-resistance"), "{}", lines[0]);
    assert!(lines[0].contains("proposal: none better (compared "), "{}", lines[0]);
    assert!(lines[0].contains(" by chance"), "{}", lines[0]);
    assert!(!lines[0].contains(" by cost"), "{}", lines[0]);
    no_item_text(&dir, &boots_after());

    let dir = tmp.path().join("ring");
    let app = start(&dir, &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    assert_eq!(guiding(&view).history[0].result, OutcomeWord::Hit);
    app.shutdown();
    assert!(diag_lines(&dir).iter().any(|l| l.starts_with("craft: hit at ")));
    assert_eq!(windfall_lines(&dir), Vec::<String>::new());
}

/// With the cost on, a windfall whose proposal comes to none better logs
/// what was compared ranked by cost. The amulet of
/// `windfall_with_nothing_better_raises_none`, guided with *Show average
/// cost* on and the hour priced: its fracture-first candidates all have a
/// full cost per finished item, so that kind is ranked by cost.
#[test]
fn windfall_diag_line_says_compared_by_cost() {
    let after_path = app_root().join("crates/ch-engine/tests/items/gear/amulets-resist-spirit/10-slam-es.txt");
    let after = std::fs::read_to_string(&after_path).unwrap().replace("\r\n", "\n");
    let before = without_mod(&after, "to Chaos Resistance");
    let list = own_targets_plus(&after, ("prefix-increased-armour", None));
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_quiver_app(tmp.path());
    app.grab_text(Some(&before));
    app.set_targets(&list);
    app.choose_route(REROLL);
    app.accept_craft();
    let view = app.grab_text(Some(&after));
    assert_eq!(guiding(&view).history.len(), 1);
    assert_eq!(guiding(&view).proposal, None);
    app.shutdown();
    let lines = windfall_lines(tmp.path());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("proposal: none better (compared "), "{}", lines[0]);
    assert!(lines[0].contains(" by cost"), "{}", lines[0]);
    no_item_text(tmp.path(), &after);
}

/// `ch-engine`'s constructed Cavalry Boots `fracture/boots-four.txt`:
/// Movement Speed T2 and Life T3; Fire Resistance and Dexterity T3.
fn boots_four() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/fracture/boots-four.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The boots after the fracture route's Chaos Orb took Life and added Cold
/// Resistance (its two lines as `boots-five.txt` has them): Movement Speed;
/// Fire, Cold Resistance and Dexterity, Dexterity the one non-target.
fn boots_four_chaos_cold() -> String {
    let five = boots_after();
    let rows: Vec<&str> = five.lines().collect();
    let at = rows.iter().position(|r| r.contains("to Cold Resistance")).unwrap();
    format!("{}{}\n{}\n", without_mod(&boots_four(), "to maximum Life"), rows[at - 1], rows[at])
}

/// Movement Speed and Fire Resistance at their tiers, and increased Evasion
/// Rating, maximum Mana, Cold and Lightning Resistance as high as possible:
/// six targets, three a side, so a fractured Dexterity leaves the suffixes
/// no room.
fn boots_six_targets() -> Vec<Target> {
    vec![
        Target::new("prefix-increased-movement-speed", Some(2)),
        Target::flexible("prefix-increased-evasion-rating"),
        Target::flexible("prefix-to-maximum-mana"),
        Target::new("suffix-to-fire-resistance", Some(3)),
        Target::flexible("suffix-to-cold-resistance"),
        Target::flexible("suffix-to-lightning-resistance"),
    ]
}

/// A Fracturing Orb that can fracture a non-target is never `always
/// finishes`: with the cost on, the boots guided on fracturing first had
/// their Chaos Orb take Life and add Cold Resistance, a target. Finishing
/// this route now means another Chaos Orb on Dexterity and then the orb,
/// and a fractured Dexterity ends the attempt (two suffix slots left for
/// three suffix targets): the engine's chance is ~78%, so the Chance row
/// says ~78%, and the least it can cost (one lucky pass) is below the
/// average to finish, which counts the tries that end that way. The other route always finishes.
#[test]
fn a_fracture_that_can_miss_onto_a_non_target_never_always_finishes() {
    let tmp = tempfile::tempdir().unwrap();
    let app = cost_quiver_app(tmp.path());
    app.grab_text(Some(&boots_four()));
    app.set_targets(&boots_six_targets());
    app.choose_route("chaos-reroll-fracture-first");
    let view = app.accept_craft();
    assert_eq!(guiding(&view).blueprint, "chaos-reroll-fracture-first", "{:?}", view.status);
    let view = app.grab_text(Some(&boots_four_chaos_cold()));
    assert!(status(&view).starts_with("Hit: gained +#% to Cold Resistance (T3)."), "{}", status(&view));
    let p = guiding(&view).proposal.clone().expect("the proposal");
    let cur = &p.current;
    assert_eq!(cur.blueprint, "chaos-reroll-fracture-first");
    // The orb is still ahead, and not every try of it is the last.
    let orb = cur.average_uses.iter().find(|u| u.name == "Fracturing Orb").expect("a Fracturing Orb ahead");
    assert!(orb.count.parse::<f64>().unwrap() > 1.0, "{orb:?}");
    assert_eq!(cur.chance, "~78%");
    assert_eq!(cur.chance_words, "~78%");
    assert!(!cur.chance_words.contains("always finishes"));
    let (one, all) = (cur.least.clone().unwrap(), cur.to_finish.clone().unwrap());
    for line in [&one, &all] {
        assert_eq!(line.amounts.len(), 3, "{}", line.text);
        assert_eq!(line.words, None);
    }
    let (least_ex, all_ex) = (exalted(&one.amounts), exalted(&all.amounts));
    assert!(least_ex < all_ex, "{least_ex} at least against {all_ex} to finish");
    // The other route always finishes, and its sentence says so.
    let alt = &p.alternatives[0];
    assert_eq!(alt.chance_words, "always finishes (misses are retried)");
    assert!(
        alt.better.starts_with("More likely and cheaper: always finishes, against ~78% to finish this route, and about "),
        "{}",
        alt.better
    );
    app.shutdown();
}
