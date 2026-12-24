//! A slam with catalysts and Omen of Catalysing Exaltation in the craft
//! window (docs/models/crafting-slots-spec.md, "Catalysing Exaltation in
//! state order"), through `App` with a fake shell whose hour of GGG's
//! exchange data is written here: the preview, the started guide and the step
//! after a miss make the same choice and name the same catalysts; with *Show
//! average cost* off no route takes any; and the catalysts on their own move
//! no guide. No test reaches the network.

mod common;

use std::path::Path;
use std::sync::Arc;

use ch_app::ch_engine::Target;
use ch_app::{
    App, CurrentStepView, GuideStatusView, PricesState, RouteView, View, DEFAULT_TRADE_LEAGUE,
};
use common::*;
use serde_json::json;

const ROUTE: &str = "rare-clean-then-slam";
const OMEN: &str = "Omen of Catalysing Exaltation";

/// The ring with full suffixes whose Life is missing.
fn ring_text() -> String {
    slots_item("rare-suffixes-full")
}

fn list() -> Vec<Target> {
    [
        ("prefix-to-maximum-mana", 4),
        ("prefix-to-maximum-life", 4),
        ("suffix-to-fire-resistance", 4),
        ("suffix-to-cold-resistance", 5),
        ("desecrated-suffix-increased-skill-speed", 1),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect()
}

/// An hour in which every item with a feed id traded at 3 Exalted Orbs, but
/// the catalysts at 30 for one and the Perfect Exalted Orb at 90: catalysts
/// are worth using.
fn cheap_catalysts() -> ch_app::Answer {
    let mut markets = Vec::new();
    for row in ch_app::prices::price_ids().unwrap() {
        let Some(feed) = row.base_item.as_deref().filter(|f| *f != EXALTED) else {
            continue;
        };
        let (n, paid) = match row.id.as_str() {
            id if id.ends_with("-catalyst") => (3000, 100),
            "perfect-exalted-orb" => (100, 9000),
            _ => (100, 300),
        };
        markets.push(market(DEFAULT_TRADE_LEAGUE, feed, EXALTED, n, paid));
    }
    feed_answer(markets)
}

/// The ring planned on [`ROUTE`], with *Show average cost* `on`.
fn planned(dir: &Path, shell: &FakeShell, on: bool) -> (Arc<App>, View) {
    shell.answer_feed(Ok(cheap_catalysts()));
    save_settings(dir, &json!({ "schema": 1, "show_cost": on }));
    let app = start(dir, shell);
    if on {
        wait_until("the prices", || {
            let prices = app.get_view().prices;
            prices.is_some_and(|p| p.state != PricesState::Asking)
        });
    }
    app.grab_text(Some(&ring_text()));
    app.set_targets(&list());
    let view = app.choose_route(ROUTE);
    (app, view)
}

fn route(view: &View) -> &RouteView {
    let planning = view.craft.planning.as_ref().expect("planning");
    let preview = planning.preview.as_ref().expect("a preview");
    preview.route.as_ref().expect("a route")
}

fn current(view: &View) -> &CurrentStepView {
    let guiding = view.craft.guiding.as_ref().expect("guiding");
    assert_eq!(guiding.status, GuideStatusView::Active, "{:?}", guiding.reasons);
    guiding.step.as_ref().expect("a step")
}

/// The ring's text with `line` before its suffixes, a missed prefix.
fn with_miss(text: &str) -> String {
    let at = text.find("{ Suffix Modifier").unwrap();
    let miss = "{ Prefix Modifier \"Hoarder's\" (Tier: 3) — }\n\
                12(11-14)% increased Rarity of Items found\n";
    format!("{}{miss}{}", &text[..at], &text[at..])
}

#[test]
fn a_catalysing_slam_names_its_catalysts() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, view) = planned(tmp.path(), &shell, true);
    let r = route(&view);
    let slam = &r.steps[0];
    // One instruction: the catalyst by name, how many and to what quality,
    // then the orb with its omen, then the target.
    let orb = slam.uses[1].clone();
    assert!(orb.ends_with("Exalted Orb"), "{:?}", slam.uses);
    assert_eq!(slam.uses, ["Flesh Catalyst", orb.as_str(), OMEN]);
    assert_eq!(
        slam.instruction,
        format!(
            "Flesh Catalysts to 20% quality (16.8 on average), then {orb} with {OMEN} for +# to \
             maximum Life"
        )
    );
    // The detail says where the count is from, and that it is a simulator's.
    let detail = slam.odds_detail.as_deref().unwrap();
    assert!(
        detail.contains("counted at item level 82, not at this item's 76"),
        "{detail}"
    );
    assert!(detail.contains("not measured in game"), "{detail}");
    assert!(slam.cost.is_some(), "{slam:?}");
    let uses = r.uses.as_deref().unwrap();
    assert!(uses.contains("Flesh Catalyst") && uses.contains(OMEN), "{uses}");
    let (previewed, odds) = (slam.instruction.clone(), slam.odds.clone());

    // The start, and the step after a miss, make the same choice.
    let view = app.accept_craft();
    assert_eq!(current(&view).step.instruction, previewed);
    assert_eq!(current(&view).step.odds, odds);
    let view = app.grab_text(Some(&with_miss(&ring_text())));
    let again = current(&view);
    assert_eq!(again.step.uses, ["Flesh Catalyst", orb.as_str(), OMEN]);
    assert_eq!(again.step.instruction, previewed);
    app.shutdown();

    // Control: with the cost off there is no price to choose by, so the
    // route slams without them, previewed and started.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, view) = planned(tmp.path(), &shell, false);
    let plain = "Perfect Exalted Orb for +# to maximum Life";
    assert_eq!(route(&view).steps[0].instruction, plain);
    let view = app.accept_craft();
    assert_eq!(current(&view).step.instruction, plain);
    app.shutdown();
}

/// Grabbing the item after its catalysts and before the exalt changes no
/// step: the quality is on it and no modifier is.
#[test]
fn catalysts_alone_move_no_guide() {
    for quality in ["Quality (Life Modifiers): +20% (augmented)", "Quality: +20% (augmented)"] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let (app, _) = planned(tmp.path(), &shell, true);
        let before = app.accept_craft();
        assert_eq!(current(&before).step.uses[0], "Flesh Catalyst");
        let text = ring_text();
        let with = text.replacen("--------\n", &format!("--------\n{quality}\n--------\n"), 1);
        assert_ne!(with, text);
        let after = app.grab_text(Some(&with));
        assert_eq!(current(&after), current(&before), "{quality}");
        let history = |v: &View| v.craft.guiding.as_ref().unwrap().history.len();
        assert_eq!(history(&after), history(&before), "{quality}");
        // The slam then lands as from the item without the quality.
        let missed = app.grab_text(Some(&with_miss(&text)));
        assert_eq!(history(&missed), history(&before) + 1, "{quality}");
        assert_eq!(current(&missed).try_number, 2, "{quality}");
        app.shutdown();
    }
}
