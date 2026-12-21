//! The fracture offer (1.0.2, `crafting-helper-1-0-2-fracture`;
//! docs/crafting-helper/ui-design.md § "Mode planning"): in planning, when
//! the engine's plan for the item holds a route whose first step is the
//! Fracturing Orb, the preview carries `fracture_offer`, the orb on this
//! item read as a gamble (`ch_engine::Engine::fracture_gamble`) with the
//! routes that begin with it. Absent otherwise. It changes nothing else of
//! the preview. Over constructed items (`tests/items/README.md`, and
//! `ch-engine`'s slot and fracture items).

mod common;

use ch_app::ch_engine::ch_blueprint::catalogue::SIMULATOR_LABEL;
use ch_app::ch_engine::ch_blueprint::Goal;
use ch_app::ch_engine::{Engine, Target};
use ch_app::{FractureOfferView, PreviewView, View};
use common::*;

/// The Fracturing Orb's catalogue id.
const FRACTURING_ORB: &str = "fracturing-orb";

fn preview(view: &View) -> &PreviewView {
    view.craft
        .planning
        .as_ref()
        .expect("planning")
        .preview
        .as_ref()
        .expect("a preview")
}

fn offer(view: &View) -> Option<&FractureOfferView> {
    preview(view).fracture_offer.as_ref()
}

fn targets(list: &[(&str, u32)]) -> Vec<Target> {
    list.iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect()
}

/// `rare-no-target`'s Heavy Belt (four modifiers, none fractured) with
/// three prefix targets, one of them on it: the plan holds `fracture-first`
/// and `chaos-reroll-fracture-first` (the fixture `craft-reroll-choice`).
fn reroll_belt() -> (String, Vec<Target>) {
    (
        slots_item("rare-no-target"),
        targets(&[
            ("prefix-increased-flask-mana-recovery-rate", 5),
            ("prefix-to-armour", 4),
            ("prefix-to-maximum-life", 4),
        ]),
    )
}

/// An app with `text` grabbed, `list` set as the targets and `blocked`
/// blocked for the craft; the view after the last command.
fn planned(
    dir: &std::path::Path,
    text: &str,
    list: &[Target],
    blocked: &[&str],
) -> (std::sync::Arc<ch_app::App>, View) {
    let shell = FakeShell::default();
    let app = start(dir, &shell);
    app.grab_text(Some(text));
    let mut view = app.set_targets(list);
    if !blocked.is_empty() {
        view = app.set_craft_blocked(&lines(blocked));
    }
    (app, view)
}

/// Baseline: the owner's belt holds three modifiers (two target prefixes
/// and a target suffix), fewer than the four a Fracturing Orb needs, so no
/// route begins with it and nothing is offered.
#[test]
fn offer_is_absent_without_four_fracturable_modifiers_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let (app, view) = planned(tmp.path(), &belt("belt-2p1s"), &belt_targets(), &[]);
    assert!(preview(&view).route.is_some(), "the belt has a route");
    assert_eq!(offer(&view), None);
    // Absent, not null: the view serialises as it did before 1.0.2's offer.
    let json = serde_json::to_value(preview(&view)).unwrap();
    assert!(json.get("fracture_offer").is_none(), "{json}");
    app.shutdown();
}

/// Baseline: a ring with a fractured modifier takes no Fracturing Orb.
#[test]
fn offer_is_absent_on_an_item_with_a_fractured_modifier_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let (app, view) = planned(
        tmp.path(),
        &slots_item("reroll-fractured-start"),
        &targets(&[
            ("prefix-to-maximum-mana", 4),
            ("suffix-to-fire-resistance", 4),
        ]),
        &FLUXES,
    );
    assert!(preview(&view).route.is_some());
    assert_eq!(offer(&view), None);
    app.shutdown();
}

/// Baseline, held after the change too: the offer changes no route's
/// place, which route is previewed first, nor the recommendation.
#[test]
fn offer_leaves_the_route_order_unchanged_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, view) = planned(tmp.path(), &text, &list, &[]);
    let p = preview(&view);
    let order: Vec<&str> = p.routes.iter().map(|r| r.blueprint.as_str()).collect();
    assert_eq!(
        order,
        [
            "close-a-side",
            "essence-desecrate-double-slam",
            "fracture-first",
            "rare-clean-then-slam",
            "chaos-reroll-fracture-first",
            "chaos-reroll",
        ]
    );
    // The engine's own order, and its first route previewed.
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&text).unwrap();
    let plan = engine.plan(&item, &list, &[]).unwrap();
    let engine_order: Vec<&str> = plan.routes.iter().map(|r| r.blueprint.as_str()).collect();
    assert_eq!(order, engine_order);
    assert_eq!(p.route.as_ref().unwrap().blueprint, plan.routes[0].blueprint);
    assert_eq!(p.route_number, Some(1));
    assert!(p.fractured.is_none());
    // The fractured-base note is there, as before.
    assert!(p.fractured_base.is_some());
    // Chose the Chaos reroll: the recommendation compares the two reroll
    // routes as before.
    let view = app.choose_route("chaos-reroll");
    let p = preview(&view);
    let rec = p.recommendation.as_ref().expect("the recommendation");
    assert_eq!(rec.route, Some(5));
    assert!(rec.text.starts_with("Route 5, fracture a target first"), "{}", rec.text);
    let recommended: Vec<usize> = p.routes.iter().filter(|r| r.recommended).map(|r| r.number).collect();
    assert_eq!(recommended, [5]);
    app.shutdown();
}

/// The odds, the count sentence, each target with its own share and what a
/// miss leaves, in Rust's words: the belt's one target among the four
/// modifiers the orb can fracture.
#[test]
fn offer_names_the_odds_and_each_target() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, view) = planned(tmp.path(), &text, &list, &[]);
    let o = offer(&view).expect("the fracture offer");
    assert_eq!(o.odds, "~25%");
    assert_eq!(
        o.text,
        "that a Fracturing Orb fractures a target: 1 of the 4 modifiers it can fracture is a target, each as likely."
    );
    assert_eq!(o.targets.len(), 1, "{:?}", o.targets);
    let t = &o.targets[0];
    assert_eq!(t.mod_id, "prefix-increased-flask-mana-recovery-rate");
    assert_eq!(t.text, "#% increased Flask Mana Recovery rate");
    assert_eq!(t.odds, "~25%");
    let miss = o.miss.as_deref().expect("a miss line");
    assert!(miss.starts_with("On a miss: "), "{miss}");
    assert!(
        miss.ends_with(" is fractured instead, for good, and holds its slot."),
        "{miss}"
    );
    for other in ["Charm Effect Duration", "Stun Threshold", "Life Regeneration"] {
        assert!(miss.contains(other), "{miss}");
    }
    assert!(!miss.contains("Flask Mana"), "{miss}");
    // Its numbers are the engine's reading of the orb on this item.
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&text).unwrap();
    let gamble = engine.fracture_gamble(&item, &list, &[]).unwrap().unwrap();
    assert_eq!(gamble.pool, 4);
    assert_eq!(o.odds, ch_app::craft::odds_percent(&gamble.odds));

    // Every modifier the orb can fracture a target: certain, and no miss.
    let all = targets(&[
        ("prefix-increased-charm-effect-duration", 3),
        ("prefix-increased-flask-mana-recovery-rate", 5),
        ("suffix-to-stun-threshold", 5),
        ("suffix-life-regeneration-per-second", 5),
    ]);
    let view = app.set_targets(&all);
    if let Some(o) = offer(&view) {
        assert_eq!(o.odds, "certain");
        assert_eq!(o.miss, None);
        assert_eq!(o.targets.len(), 4);
    }
    app.shutdown();
}

/// The detail says each pick is taken as equally likely and labels it a
/// simulator reading, never measured.
#[test]
fn offer_detail_says_the_odds_are_a_simulator_reading() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, view) = planned(tmp.path(), &text, &list, &[]);
    let o = offer(&view).expect("the fracture offer");
    assert!(o.detail.contains("equally likely"), "{}", o.detail);
    assert!(o.detail.contains(SIMULATOR_LABEL), "{}", o.detail);
    assert!(!o.detail.contains("measured in game.") || o.detail.contains("not measured in game"));
    app.shutdown();
}

/// The Fracturing Orb blocked for the craft: no route begins with it, so
/// nothing is offered; unblocked again, the offer is back.
#[test]
fn offer_is_absent_when_the_fracturing_orb_is_blocked() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, view) = planned(tmp.path(), &text, &list, &[FRACTURING_ORB]);
    assert!(preview(&view).route.is_some());
    // The engine plans no route that begins with the orb (the fracture-first
    // Chaos reroll, still planned, then starts without it).
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&text).unwrap();
    let plan = engine.plan(&item, &list, &lines(&[FRACTURING_ORB])).unwrap();
    assert!(
        plan.routes
            .iter()
            .all(|r| r.steps.first().map(|s| s.goal) != Some(Goal::Fracture)),
        "{:?}",
        plan.routes.iter().map(|r| &r.blueprint).collect::<Vec<_>>()
    );
    assert_eq!(offer(&view), None);
    // Control: the same craft with nothing blocked.
    let view = app.set_craft_blocked(&[]);
    assert!(offer(&view).is_some());
    app.shutdown();
}

/// Each route that begins with the fracture, with its number and short
/// chance as the route select has them; none previewed yet.
#[test]
fn offer_lists_the_routes_that_fracture_first() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, view) = planned(tmp.path(), &text, &list, &[]);
    let p = preview(&view);
    let o = offer(&view).expect("the fracture offer");
    let listed: Vec<(usize, &str, bool)> = o
        .routes
        .iter()
        .map(|r| (r.number, r.blueprint.as_str(), r.previewed))
        .collect();
    assert_eq!(
        listed,
        [
            (3, "fracture-first", false),
            (5, "chaos-reroll-fracture-first", false),
        ]
    );
    for r in &o.routes {
        let choice = p.routes.iter().find(|c| c.number == r.number).unwrap();
        assert_eq!(choice.blueprint, r.blueprint);
        assert_eq!(choice.chance, r.chance);
    }
    app.shutdown();
}

/// A Preview control sends the existing `choose_route`: the route is
/// previewed, the offer says so, and nothing else moves.
#[test]
fn choosing_the_offers_route_previews_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = reroll_belt();
    let (app, before) = planned(tmp.path(), &text, &list, &[]);
    let blueprint = offer(&before).unwrap().routes[1].blueprint.clone();
    let view = app.choose_route(&blueprint);
    assert_eq!(view.status.as_ref().unwrap().text, "Route chosen.");
    let p = preview(&view);
    assert_eq!(p.route.as_ref().unwrap().blueprint, blueprint);
    assert_eq!(p.route_number, Some(5));
    let o = offer(&view).expect("still offered");
    let previewed: Vec<&str> = o
        .routes
        .iter()
        .filter(|r| r.previewed)
        .map(|r| r.blueprint.as_str())
        .collect();
    assert_eq!(previewed, [blueprint.as_str()]);
    // The rest of the offer is the same.
    let was = offer(&before).unwrap();
    assert_eq!((&o.odds, &o.text, &o.targets, &o.miss), (&was.odds, &was.text, &was.targets, &was.miss));
    let places = |p: &PreviewView| -> Vec<(usize, String, String)> {
        p.routes
            .iter()
            .map(|r| (r.number, r.blueprint.clone(), r.chance.clone()))
            .collect()
    };
    assert_eq!(places(p), places(preview(&before)));
    app.shutdown();
}
