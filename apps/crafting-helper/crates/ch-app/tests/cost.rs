//! The average cost in the craft window (docs/models/crafting-cost-spec.md,
//! `ui-design.md` § "Average cost"), through `App` with a fake shell whose
//! hour of GGG's exchange data is written here, a few markets long: with
//! *Show average cost* off no cost exists in the view and the chance reads
//! as before; with it on and the hour read, each step's cost, the route's
//! cost per attempt and per finished item, the partial total naming what it
//! leaves out, the thin mark and the chance's own label, beside the stamp of
//! the league and the hour; the base price typed for the craft and never
//! saved. No test reaches the network.

mod common;

use std::path::Path;
use std::sync::Arc;

use ch_app::ch_engine::{Engine, Target};
use ch_app::{App, PricesState, RouteView, StatusKind, StepLineView, View, DEFAULT_TRADE_LEAGUE};
use common::*;
use serde_json::json;

/// The ring with no target on it: both Chaos reroll routes apply, and
/// fracturing first has a chance below certain.
const NO_TARGET: &str = "rare-no-target";
const FRACTURE_FIRST: &str = "chaos-reroll-fracture-first";
const ANNUL_DOWN: &str = "chaos-reroll";

fn reroll_targets() -> Vec<Target> {
    [
        ("prefix-increased-flask-mana-recovery-rate", 5),
        ("prefix-to-armour", 4),
        ("prefix-to-maximum-life", 4),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect()
}

/// A started app with *Show average cost* saved as `on` in `dir`.
fn open(dir: &Path, shell: &FakeShell, on: bool) -> Arc<App> {
    save_settings(dir, &json!({ "schema": 1, "show_cost": on }));
    start(dir, shell)
}

/// The reroll ring planned with its targets, previewing `route`.
fn plan_reroll(app: &App, route: &str) -> View {
    app.grab_text(Some(&slots_item(NO_TARGET)));
    app.set_targets(&reroll_targets());
    app.choose_route(route)
}

fn route(view: &View) -> &RouteView {
    view.craft
        .planning
        .as_ref()
        .and_then(|p| p.preview.as_ref())
        .and_then(|p| p.route.as_ref())
        .expect("a previewed route")
}

/// Baseline, kept: with the switch off the route's chance and its average
/// uses read as they always have, and no field of cost is in the view.
#[test]
fn chance_is_shown_with_cost_off() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = open(tmp.path(), &shell, false);
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let r = route(&view);
    assert!(
        r.chance
            .starts_with("~75% that the craft finishes, misses and loops counted ("),
        "{}",
        r.chance
    );
    assert!(r
        .uses
        .as_deref()
        .is_some_and(|u| u.starts_with("On average per attempt: ")));
    let text = serde_json::to_string(&view).unwrap();
    assert!(!text.contains("Exalted Orbs"), "{text}");
    assert!(!text.contains("\"prices\""), "{text}");
    assert_eq!(shell.feed_calls(), 0);
    app.shutdown();
}

/// A started app with the switch on whose open read `answer`.
fn priced(dir: &Path, shell: &FakeShell, answer: ch_app::Answer) -> Arc<App> {
    shell.answer_feed(Ok(answer));
    let app = open(dir, shell, true);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state != PricesState::Asking)
    });
    app
}

/// Every step line, outcomes included.
fn all_lines(lines: &[StepLineView]) -> Vec<&StepLineView> {
    let mut out = Vec::new();
    for l in lines {
        out.push(l);
        for o in &l.outcomes {
            out.extend(all_lines(&o.steps));
        }
    }
    out
}

/// `about <n> Exalted Orbs`, the number as the tries' form writes it: one
/// decimal under 10, a whole number from 10 up.
fn about(x: f64) -> String {
    let n = if x < 10.0 {
        let s = format!("{x:.1}");
        s.strip_suffix(".0").map_or(s.clone(), str::to_string)
    } else {
        format!("{x:.0}")
    };
    format!("about {n} Exalted Orbs")
}

/// The shipped engine's route `blueprint` on the reroll ring.
fn engine_route(blueprint: &str) -> ch_app::ch_engine::Route {
    let item = ch_app::ch_item::parse(&slots_item(NO_TARGET)).unwrap();
    let plan = Engine::shipped()
        .unwrap()
        .plan(&item, &reroll_targets(), &[])
        .unwrap();
    plan.routes
        .into_iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap()
}

/// With the switch off no cost exists: no step's, no route's, no base
/// price, even one typed; no comparison by cost; and nothing is asked.
#[test]
fn cost_off_draws_no_cost() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[])));
    let app = open(tmp.path(), &shell, false);
    plan_reroll(&app, FRACTURE_FIRST);
    let view = app.set_base_price(Some(5.0));
    assert_eq!(
        view.status.as_ref().unwrap().text,
        "Base price not changed: Show average cost is off in Settings."
    );
    let planning = view.craft.planning.as_ref().unwrap();
    assert_eq!(planning.base_price, None);
    let r = route(&view);
    assert!(r.cost.is_none());
    assert!(all_lines(&r.steps).iter().all(|l| l.cost.is_none()));
    let rec = planning
        .preview
        .as_ref()
        .unwrap()
        .recommendation
        .as_ref()
        .unwrap();
    assert!(!rec.by_cost);
    let text = serde_json::to_string(&view).unwrap();
    for absent in [
        "Exalted Orbs",
        "\"cost\"",
        "base_price",
        "by_cost",
        "\"prices\"",
    ] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
    app.shutdown();
    assert_eq!(shell.feed_calls(), 0);
}

/// With the switch on and the hour read: each step's cost, the route's per
/// attempt and per finished item (expected uses times price, over the
/// chance), and the reroll routes compared by cost, beside the stamp of
/// the league and the hour the prices are from. The chance reads as it
/// does with the switch off.
#[test]
fn cost_lines_name_the_league_and_the_hour() {
    let tmp = tempfile::tempdir().unwrap();
    let off = open(&tmp.path().join("off"), &FakeShell::default(), false);
    let plain = plan_reroll(&off, FRACTURE_FIRST);
    off.shutdown();

    let shell = FakeShell::default();
    let app = priced(
        &tmp.path().join("on"),
        &shell,
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    let view = plan_reroll(&app, FRACTURE_FIRST);
    assert_eq!(
        view.prices.as_ref().unwrap().line,
        "Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17."
    );
    let r = route(&view);
    assert_eq!(r.chance, route(&plain).chance);
    assert_eq!(r.uses, route(&plain).uses);

    // Every currency at 3 Exalted Orbs: the attempt is 3 times its uses.
    let engine = engine_route(FRACTURE_FIRST);
    let uses: f64 = engine
        .chance
        .uses
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(k, _)| *k != "reveal")
        .map(|(_, n)| n)
        .sum();
    let chance = engine.chance.chance.unwrap();
    assert!(chance > 0.0 && chance < 1.0);
    let cost = r.cost.as_ref().expect("the route's cost");
    assert!(cost.complete);
    assert!(
        cost.text.starts_with(&format!(
            "{} per attempt; {} per finished item, the base not counted (",
            about(HOUR_PRICE * uses),
            about(HOUR_PRICE * uses / chance)
        )),
        "{}",
        cost.text
    );
    // Each step with expected uses says its own.
    let costed: Vec<&str> = all_lines(&r.steps)
        .iter()
        .filter_map(|l| l.cost.as_deref())
        .collect();
    assert!(!costed.is_empty());
    assert!(
        costed
            .iter()
            .all(|c| c.starts_with("about ") && c.ends_with(" Exalted Orbs on average")),
        "{costed:?}"
    );
    // Both reroll routes priced: compared by cost, and the line says so.
    let preview = view
        .craft
        .planning
        .as_ref()
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    let rec = preview.recommendation.as_ref().unwrap();
    assert!(rec.by_cost, "{}", rec.text);
    assert!(
        rec.text
            .contains("Exalted Orbs per finished item, against about "),
        "{}",
        rec.text
    );
    assert!(rec.text.contains("the base not counted"), "{}", rec.text);
    let marked: Vec<usize> = preview
        .routes
        .iter()
        .filter(|c| c.recommended)
        .map(|c| c.number)
        .collect();
    assert_eq!(marked, rec.route.into_iter().collect::<Vec<_>>());
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

/// The base price is typed for the craft at hand: checked, counted once
/// per finished item, kept in memory until the next grab and never
/// written to the settings file.
#[test]
fn base_price_is_typed_and_never_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = priced(
        tmp.path(),
        &shell,
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    // Nothing to price before an item is planned.
    let early = app.set_base_price(Some(5.0));
    assert_eq!(early.status.as_ref().unwrap().kind, StatusKind::Error);
    let before = plan_reroll(&app, FRACTURE_FIRST);
    assert_eq!(before.craft.planning.as_ref().unwrap().base_price, None);

    let view = app.set_base_price(Some(5.0));
    assert_eq!(
        view.status.as_ref().unwrap().text,
        "Base price: 5 Exalted Orbs."
    );
    assert_eq!(
        view.craft.planning.as_ref().unwrap().base_price.as_deref(),
        Some("5")
    );
    let cost = route(&view).cost.clone().unwrap();
    assert!(
        cost.text
            .contains(" per finished item with the base at 5 Exalted Orbs"),
        "{}",
        cost.text
    );
    // The attempt's own cost does not change.
    let attempt = |t: &str| t.split(" per attempt").next().unwrap().to_string();
    assert_eq!(
        attempt(&cost.text),
        attempt(&route(&before).cost.as_ref().unwrap().text)
    );
    let rec = view
        .craft
        .planning
        .as_ref()
        .unwrap()
        .preview
        .as_ref()
        .unwrap()
        .recommendation
        .clone()
        .unwrap();
    assert!(
        rec.text
            .contains("the base at 5 Exalted Orbs counted in both"),
        "{}",
        rec.text
    );

    // Refused whole: not a number from 0 up to the bound.
    for bad in [-1.0, f64::NAN, f64::INFINITY, 1e12] {
        let v = app.set_base_price(Some(bad));
        let status = v.status.unwrap();
        assert_eq!(status.kind, StatusKind::Error, "{bad}");
        assert!(
            status.text.starts_with("Base price not changed: "),
            "{}",
            status.text
        );
        assert_eq!(
            v.craft.planning.as_ref().unwrap().base_price.as_deref(),
            Some("5")
        );
    }
    // 0 is a price; none clears it.
    let zero = app.set_base_price(Some(0.0));
    assert_eq!(
        zero.craft.planning.as_ref().unwrap().base_price.as_deref(),
        Some("0")
    );
    let cleared = app.set_base_price(None);
    assert_eq!(cleared.craft.planning.as_ref().unwrap().base_price, None);
    assert!(route(&cleared)
        .cost
        .as_ref()
        .unwrap()
        .text
        .contains("the base not counted"));

    // Gone with the next grab.
    app.set_base_price(Some(12.5));
    let again = app.grab_text(Some(&slots_item(NO_TARGET)));
    assert_eq!(again.craft.planning.as_ref().unwrap().base_price, None);

    // Never written: the settings file and the log carry no base price.
    app.set_base_price(Some(12.5));
    app.flush();
    app.shutdown();
    let saved = serde_json::to_string(&saved_settings(tmp.path())).unwrap();
    assert!(
        !saved.contains("base") && !saved.contains("12.5"),
        "{saved}"
    );
    assert!(diag_lines(tmp.path()).iter().all(|l| !l.contains("12.5")));
}

/// An item with fewer than 10 traded in the hour is marked beside the
/// route's cost; its price counts as any other. 10 traded is not thin.
#[test]
fn a_thinly_traded_item_is_marked() {
    let tmp = tempfile::tempdir().unwrap();
    let thin = priced(
        &tmp.path().join("thin"),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &["orb-of-annulment"]),
    );
    let view = plan_reroll(&thin, ANNUL_DOWN);
    let cost = route(&view).cost.clone().unwrap();
    assert_eq!(
        cost.thin.as_deref(),
        Some("Thinly traded in the hour: Orb of Annulment (4 traded).")
    );
    thin.shutdown();
    // The control: the same hour with every item 100 traded marks none.
    let plenty = priced(
        &tmp.path().join("plenty"),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    let control = route(&plan_reroll(&plenty, ANNUL_DOWN))
        .cost
        .clone()
        .unwrap();
    assert_eq!(control.thin, None);
    // Same price, so the same number.
    assert_eq!(control.text, cost.text);
    plenty.shutdown();
}

/// A cost resting on an estimate, on simulator weights or on weights from
/// before 1.0 says so in the chance's own words.
#[test]
fn a_cost_says_estimate_and_pre_1_0_weights_as_its_chance_does() {
    let tmp = tempfile::tempdir().unwrap();
    let app = priced(
        tmp.path(),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    for blueprint in [ANNUL_DOWN, FRACTURE_FIRST] {
        let view = plan_reroll(&app, blueprint);
        let r = route(&view);
        let (_, label) = r
            .chance
            .split_once(" counted (")
            .expect("a labelled chance");
        let cost = r.cost.as_ref().unwrap();
        assert!(
            cost.text.ends_with(&format!(" ({label}")),
            "{} / {}",
            cost.text,
            r.chance
        );
        assert!(
            label.contains("pre-1.0 weights from poe2db fetched "),
            "{label}"
        );
    }
    let annul = plan_reroll(&app, ANNUL_DOWN);
    assert!(route(&annul)
        .cost
        .as_ref()
        .unwrap()
        .text
        .contains("(an estimate: "));
    app.shutdown();
}

/// After a league change the costs stay the old league's until the next
/// open, and the stamp beside them says so; nothing is asked again.
#[test]
fn old_league_prices_are_labelled_after_a_league_change() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = priced(
        tmp.path(),
        &shell,
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    let before = plan_reroll(&app, FRACTURE_FIRST);
    app.update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    let after = app.get_view();
    let p = after.prices.as_ref().unwrap();
    assert!(p.league_changed);
    assert_eq!(
        p.line,
        "Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17 (prices from Conquerors of Wraeclast; the next open asks for Standard)."
    );
    assert_eq!(route(&after).cost, route(&before).cost);
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

/// A route that reaches a step with unknown odds and spends an item with
/// no price: the total up to that step, naming the item with its uses and
/// the step; no number per finished item.
#[test]
fn a_partial_total_names_the_unpriced_item_and_the_unknown_step() {
    let tmp = tempfile::tempdir().unwrap();
    let app = priced(
        tmp.path(),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &["omen-of-abyssal-echoes"], &[]),
    );
    let view = plan_blocker(&app);
    let r = route(&view);
    let cost = r.cost.as_ref().unwrap();
    assert!(!cost.complete);
    assert!(
        cost.text.contains(" Exalted Orbs, not counting 1.1 Omen of Abyssal Echoes (no price) and everything from step 4 (odds unknown)"),
        "{}",
        cost.text
    );
    assert!(!cost.text.contains("per finished item"));
    // The steps before it have their costs.
    assert_eq!(
        r.steps[0].cost.as_deref(),
        Some("about 3 Exalted Orbs on average")
    );
    app.shutdown();

    // A step that spends an unpriced item names it instead of a number,
    // and the reroll routes stay compared by uses, saying why.
    let app = priced(
        &tmp.path().join("annul"),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &["orb-of-annulment"], &[]),
    );
    let view = plan_reroll(&app, ANNUL_DOWN);
    let r = route(&view);
    assert_eq!(
        r.steps[0].cost.as_deref(),
        Some("no price for Orb of Annulment")
    );
    let cost = r.cost.as_ref().unwrap();
    assert!(!cost.complete);
    assert!(
        cost.text
            .contains(" per attempt, not counting 12 Orb of Annulment (no price)"),
        "{}",
        cost.text
    );
    let rec = view
        .craft
        .planning
        .as_ref()
        .unwrap()
        .preview
        .as_ref()
        .unwrap()
        .recommendation
        .clone()
        .unwrap();
    assert!(!rec.by_cost);
    assert!(
        rec.text
            .starts_with("Route 5, fracture a target first: on average 31 currency uses"),
        "{}",
        rec.text
    );
    assert!(
        rec.text
            .ends_with(" Compared by currency uses: no price for Orb of Annulment."),
        "{}",
        rec.text
    );
    app.shutdown();
}

/// The magic belt of `ch-engine`'s relaxation tests, its three resistances
/// at T2 with fire relaxed to T3, previewing the route whose reveal comes
/// before a suffix exalt with unknown odds.
fn plan_blocker(app: &App) -> View {
    let path = app_root().join("crates/ch-engine/tests/items/relax/belt-magic-life.txt");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    app.grab_text(Some(&text));
    let mut targets: Vec<Target> = RING_TARGETS
        .iter()
        .map(|id| Target::new(*id, Some(2)))
        .collect();
    targets[0].floor = Some(3);
    app.set_targets(&targets);
    app.choose_route("essence-desecrate-double-slam")
}
