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
    assert_eq!(r.chance, "~75%");
    assert!(
        r.chance_detail
            .starts_with("That the craft finishes, misses and loops counted ("),
        "{}",
        r.chance_detail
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
    assert_eq!(r.chance_detail, route(&plain).chance_detail);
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
    assert!(cost.complete && !cost.at_least);
    assert!(
        cost.text.starts_with(&format!(
            "{} · ",
            about(HOUR_PRICE * uses / chance)
        )),
        "{}",
        cost.text
    );
    assert!(cost.text.ends_with(" per finished item"), "{}", cost.text);
    assert_eq!(cost.basis.as_deref(), Some("per finished item"));
    assert_eq!(cost.detail[0], "The base is not counted.");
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
    assert_eq!(
        cost.detail[0],
        "The base at 5 Exalted Orbs is counted once per attempt."
    );
    assert_ne!(cost.text, route(&before).cost.as_ref().unwrap().text);
    // The currencies' own shares do not change; the base is a row of its
    // own.
    let unpriced = route(&before).cost.clone().unwrap().breakdown;
    assert_eq!(cost.breakdown[..unpriced.len()], unpriced[..]);
    let base_row = cost.breakdown.last().unwrap();
    assert_eq!(
        (base_row.name.as_str(), base_row.uses.as_deref(), base_row.price.as_str()),
        ("The base", None, "5 Exalted Orbs")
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
    assert_eq!(
        route(&cleared).cost.as_ref().unwrap().detail[0],
        "The base is not counted."
    );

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
            .chance_detail
            .split_once(" counted (")
            .expect("a labelled chance");
        let label = label.strip_suffix('.').unwrap();
        let cost = r.cost.as_ref().unwrap();
        assert_eq!(
            cost.detail.last().map(String::as_str),
            Some(format!("({label}").as_str()),
            "{}",
            r.chance_detail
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
        .detail
        .iter()
        .any(|d| d.starts_with("(an estimate: ")));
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
    assert!(!cost.complete && cost.at_least);
    assert!(cost.text.starts_with("at least "), "{}", cost.text);
    assert!(
        cost.detail.iter().any(|d| d
            == "Not counting 1.1 Omen of Abyssal Echoes (no price) and everything from step 4 (odds unknown)."),
        "{:?}",
        cost.detail
    );
    assert!(cost.text.ends_with(" per attempt"), "{}", cost.text);
    assert_eq!(cost.basis.as_deref(), Some("per attempt"));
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
    assert!(!cost.complete && cost.at_least);
    assert!(
        cost.detail
            .iter()
            .any(|d| d == "Not counting 12 Orb of Annulment (no price)."),
        "{:?}",
        cost.detail
    );
    assert!(cost.text.starts_with("at least "), "{}", cost.text);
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

// --- 1.0.2: the cost in three units, its breakdown on demand --------------

/// The Chaos Orb's price in [`units_hour`], in Exalted Orbs.
const CHAOS_PRICE: f64 = 10.0;
/// The Divine Orb's price in [`units_hour`], in Exalted Orbs.
const DIVINE_PRICE: f64 = 250.0;

/// [`priced_hour`]'s hour, but the Chaos Orb at [`CHAOS_PRICE`] and the
/// Divine Orb at [`DIVINE_PRICE`]; `without` in no market.
fn units_hour(without: &[&str]) -> ch_app::Answer {
    let mut markets = Vec::new();
    for row in ch_app::prices::price_ids().unwrap() {
        let Some(feed) = row.base_item.as_deref() else {
            continue;
        };
        if feed == EXALTED || without.contains(&row.id.as_str()) {
            continue;
        }
        let paid = match row.id.as_str() {
            "chaos-orb" => (CHAOS_PRICE * 100.0) as u64,
            "divine-orb" => (DIVINE_PRICE * 100.0) as u64,
            _ => 300,
        };
        markets.push(market(DEFAULT_TRADE_LEAGUE, feed, EXALTED, 100, paid));
    }
    feed_answer(markets)
}

/// An amount as the cost writes it: one decimal under 10 (`.0` dropped), a
/// whole number from 10 up.
fn form(x: f64) -> String {
    about(x).strip_prefix("about ").unwrap().replace(" Exalted Orbs", "")
}

/// The engine's expected uses of `blueprint` on the reroll ring, reveal
/// left out, and its chance.
fn uses_and_chance(blueprint: &str) -> (Vec<(String, f64)>, f64) {
    let engine = engine_route(blueprint);
    let uses = engine
        .chance
        .uses
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(k, n)| *k != "reveal" && **n > 0.0)
        .map(|(k, n)| (k.clone(), *n))
        .collect();
    (uses, engine.chance.chance.unwrap())
}

fn price_of(id: &str) -> f64 {
    match id {
        "chaos-orb" => CHAOS_PRICE,
        "divine-orb" => DIVINE_PRICE,
        _ => HOUR_PRICE,
    }
}

/// The route's cost per finished item in Exalted, Chaos and Divine Orbs,
/// side by side, from the hour's rates; an orb with no price is left out
/// of the line and says why.
#[test]
fn route_cost_in_exalted_chaos_and_divine() {
    let tmp = tempfile::tempdir().unwrap();
    let app = priced(&tmp.path().join("all"), &FakeShell::default(), units_hour(&[]));
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let (uses, chance) = uses_and_chance(FRACTURE_FIRST);
    assert!(chance > 0.0 && chance < 1.0);
    let exalted: f64 = uses.iter().map(|(id, n)| n * price_of(id)).sum::<f64>() / chance;
    let cost = route(&view).cost.clone().unwrap();
    let amounts: Vec<(&str, Option<&str>)> = cost
        .amounts
        .iter()
        .map(|a| (a.unit.as_str(), a.amount.as_deref()))
        .collect();
    let (ex, ch, dv) = (
        form(exalted),
        form(exalted / CHAOS_PRICE),
        form(exalted / DIVINE_PRICE),
    );
    assert_eq!(
        amounts,
        [
            ("Exalted Orbs", Some(ex.as_str())),
            ("Chaos Orbs", Some(ch.as_str())),
            ("Divine Orbs", Some(dv.as_str())),
        ]
    );
    assert_eq!(
        cost.text,
        format!("about {ex} Exalted Orbs · {ch} Chaos Orbs · {dv} Divine Orbs per finished item")
    );
    assert!(cost.amounts.iter().all(|a| a.missing.is_none()));
    app.shutdown();

    // No Divine Orb market that hour: the line keeps the other two, and the
    // amount says why it is missing.
    let app = priced(
        &tmp.path().join("no-divine"),
        &FakeShell::default(),
        units_hour(&["divine-orb"]),
    );
    let cost = route(&plan_reroll(&app, FRACTURE_FIRST)).cost.clone().unwrap();
    assert_eq!(
        cost.text,
        format!("about {ex} Exalted Orbs · {ch} Chaos Orbs per finished item")
    );
    let divine = &cost.amounts[2];
    assert_eq!(divine.amount, None);
    let why = divine.missing.as_deref().unwrap();
    assert!(why.starts_with("No Divine Orb amount: "), "{why}");
    assert!(cost.detail.iter().any(|d| d == why), "{:?}", cost.detail);
    assert!(cost.complete, "a missing unit leaves the total whole");
    app.shutdown();
}

/// The breakdown on demand: each priced currency the route spends, its
/// uses per finished item, its price and its share, then the base typed;
/// the shares add up to the headline.
#[test]
fn route_cost_breakdown_lists_each_currency() {
    let tmp = tempfile::tempdir().unwrap();
    let app = priced(tmp.path(), &FakeShell::default(), units_hour(&[]));
    plan_reroll(&app, FRACTURE_FIRST);
    let view = app.set_base_price(Some(5.0));
    let (uses, chance) = uses_and_chance(FRACTURE_FIRST);
    let cost = route(&view).cost.clone().unwrap();
    let rows = &cost.breakdown;
    assert_eq!(rows.len(), uses.len() + 1, "{rows:?}");
    // One row per currency, in the engine's id order, then the base.
    for (row, (id, n)) in rows.iter().zip(&uses) {
        assert_eq!(row.uses.as_deref(), Some(form(n / chance).as_str()), "{id}");
        let price = form(price_of(id));
        let orbs = if price == "1" { "Exalted Orb" } else { "Exalted Orbs" };
        assert_eq!(row.price, format!("{price} {orbs}"), "{id}");
        assert!(row.share.ends_with(" Exalted Orbs") || row.share.ends_with(" Exalted Orb"));
    }
    let base = rows.last().unwrap();
    assert_eq!(base.name, "The base");
    assert_eq!(base.uses, None);
    assert_eq!(base.share, format!("{} Exalted Orbs", form(5.0 / chance)));
    // The shares add up to the headline (each rounded as shown).
    let number = |s: &str| s.split(' ').next().unwrap().parse::<f64>().unwrap();
    let sum: f64 = rows.iter().map(|r| number(&r.share)).sum();
    let headline = number(cost.amounts[0].amount.as_deref().unwrap());
    assert!(
        (sum - headline).abs() <= 0.5 * rows.len() as f64,
        "{sum} against {headline}"
    );
    let exalted: f64 =
        (uses.iter().map(|(id, n)| n * price_of(id)).sum::<f64>() + 5.0) / chance;
    assert_eq!(cost.amounts[0].amount.as_deref(), Some(form(exalted).as_str()));
    app.shutdown();
}

// --- 1.0.2: the cost from a base with a target already fractured ----------

fn fractured_base(view: &View) -> Option<&ch_app::FracturedBaseView> {
    view.craft
        .planning
        .as_ref()
        .and_then(|p| p.preview.as_ref())
        .and_then(|p| p.fractured_base.as_ref())
}

/// The reroll ring's targets with their start weights at their floors (the
/// trade panel's "1 in N"), a default weight as none.
fn target_weights() -> Vec<(String, u32, Option<f64>)> {
    let item = ch_app::ch_item::parse(&slots_item(NO_TARGET)).unwrap();
    let (data, variant) = ch_app::ch_data::variant_of(&item).unwrap();
    reroll_targets()
        .into_iter()
        .map(|t| {
            let floor = t.floor.unwrap();
            let w = ch_app::ch_data::start_weight(
                data,
                variant,
                item.item_level.as_ref().map(|l| l.value),
                &t.mod_id,
                Some(floor),
            )
            .unwrap();
            let known = w.source != ch_app::ch_data::WeightSource::Default;
            (t.mod_id, floor, known.then_some(w.weight))
        })
        .collect()
}

/// The note leads with the best route (`ch_engine::headline`); on a tie,
/// the target hardest to roll (the highest known 1-in-N start weight at
/// its floor), fractured at that floor. On the reroll ring every target's
/// fractured base routes with the same chance, so this is the tie case.
/// The note always says what it does not count.
#[test]
fn fractured_base_headline_is_the_hardest_target() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &FakeShell::default(), false);
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let note = fractured_base(&view).expect("the fractured-base note");
    // The tie: every base's route has the same known chance.
    let item = ch_app::ch_item::parse(&slots_item(NO_TARGET)).unwrap();
    let bases = Engine::shipped()
        .unwrap()
        .fractured_bases(&item, &reroll_targets(), &[])
        .unwrap();
    let chances: Vec<Option<f64>> = bases
        .iter()
        .map(|b| b.route.as_ref().and_then(|r| r.chance.chance))
        .collect();
    assert!(
        chances.iter().all(|c| c.is_some() && (c.unwrap() - chances[0].unwrap()).abs() <= 1e-9),
        "{chances:?}"
    );
    let weights = target_weights();
    let mut hardest: Option<&(String, u32, Option<f64>)> = None;
    for w in &weights {
        if w.2.is_some() && hardest.is_none_or(|h| w.2 > h.2) {
            hardest = Some(w);
        }
    }
    let (id, floor, _) = hardest.expect("a target with a known weight");
    let headline = note.headline.as_ref().expect("a headline");
    assert_eq!(&headline.mod_id, id, "{weights:?}");
    assert!(
        headline.text.starts_with("From a base with ")
            && headline.text.ends_with(&format!(" fractured at T{floor}")),
        "{}",
        headline.text
    );
    assert_eq!(note.note, ch_app::craft::FRACTURED_BASE_NOTE);
    assert_eq!(
        note.note,
        "Not counted: the fractured base's price, and the annulments to clear an item down to it."
    );
    app.shutdown();
}

/// Every other target is listed under it, in target order, each fractured
/// at its own floor.
#[test]
fn fractured_base_lists_every_other_target() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &FakeShell::default(), false);
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let note = fractured_base(&view).unwrap();
    let head = &note.headline.as_ref().unwrap().mod_id;
    let others: Vec<(&str, u32)> = note
        .others
        .iter()
        .map(|e| {
            let floor = e.text.rsplit_once(" fractured at T").unwrap().1;
            (e.mod_id.as_str(), floor.parse().unwrap())
        })
        .collect();
    let expected: Vec<(String, u32)> = reroll_targets()
        .into_iter()
        .filter(|t| &t.mod_id != head)
        .map(|t| (t.mod_id, t.floor.unwrap()))
        .collect();
    let expected: Vec<(&str, u32)> = expected.iter().map(|(i, f)| (i.as_str(), *f)).collect();
    assert_eq!(others, expected);
    assert_eq!(note.others.len() + 1, reroll_targets().len());
    app.shutdown();
}

/// An item that already has a fractured modifier gets no note; the same
/// app's unfractured ring, the control, does.
#[test]
fn fractured_base_hidden_when_the_item_has_a_fractured_modifier() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &FakeShell::default(), false);
    assert!(fractured_base(&plan_reroll(&app, FRACTURE_FIRST)).is_some());
    app.grab_text(Some(&slots_item("reroll-fractured-start")));
    let view = app.set_targets(&[
        Target::new("prefix-to-maximum-mana", Some(4)),
        Target::new("suffix-to-fire-resistance", Some(4)),
    ]);
    let preview = view
        .craft
        .planning
        .as_ref()
        .and_then(|p| p.preview.as_ref())
        .expect("a preview");
    assert!(preview.route.is_some(), "the fractured ring has a route");
    assert!(preview.fractured_base.is_none());
    app.shutdown();
}

/// With *Show average cost* off each entry says its route's chance in
/// short (or `no route`); with it on and priced, its cost per finished
/// item in the three units.
#[test]
fn fractured_base_without_cost_shows_the_chance() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(&tmp.path().join("off"), &FakeShell::default(), false);
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let note = fractured_base(&view).unwrap().clone();
    app.shutdown();
    let item = ch_app::ch_item::parse(&slots_item(NO_TARGET)).unwrap();
    let engine = Engine::shipped().unwrap();
    let bases = engine
        .fractured_bases(&item, &reroll_targets(), &[])
        .unwrap();
    let entries: Vec<&ch_app::FracturedBaseEntry> =
        note.headline.iter().chain(&note.others).collect();
    assert_eq!(entries.len(), bases.len());
    let mut routed = 0;
    for e in &entries {
        let b = bases.iter().find(|b| b.mod_id == e.mod_id).unwrap();
        match &b.route {
            Some(r) => {
                routed += 1;
                assert_eq!(e.result, ch_app::craft::chance_short(r), "{}", e.mod_id);
                assert_eq!(e.route.as_deref(), Some(r.name.as_str()));
            }
            None => assert_eq!(e.result, "no route"),
        }
        assert!(!e.result.contains("Exalted"), "{}", e.result);
    }
    assert!(routed > 0, "a fractured base with a route");

    // The control: with cost on, the same entries say a cost.
    let app = priced(
        &tmp.path().join("on"),
        &FakeShell::default(),
        priced_hour(DEFAULT_TRADE_LEAGUE, &[], &[]),
    );
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let on = fractured_base(&view).unwrap();
    let costed = on
        .headline
        .iter()
        .chain(&on.others)
        .filter(|e| e.result.contains(" Exalted Orbs"))
        .count();
    assert_eq!(costed, routed);
    app.shutdown();
}

/// A builder whose base for maximum Life cannot be built, and whose base
/// for Armour the engine refuses (the text says it is corrupted); the
/// third target's base is the shipped one.
fn refusing_builder(
    item: &ch_app::ch_item::Item,
    mod_id: &str,
    floor: u32,
) -> Result<ch_app::ch_item::Item, String> {
    match mod_id {
        "prefix-to-maximum-life" => Err(format!("no base for {mod_id} at tier {floor}")),
        "prefix-to-armour" => {
            let base = ch_app::ch_engine::fractured_base_item(item, mod_id, floor)?;
            let text = format!(
                "Item Class: {}\nRarity: Rare\nPlanned Base\n{}\n--------\nItem Level: {}\n--------\nCorrupted\n",
                base.class.as_str(),
                base.base_type.as_deref().unwrap_or_default(),
                base.item_level.as_ref().map(|l| l.value).unwrap_or_default(),
            );
            ch_app::ch_item::parse(&text).map_err(|e| e.to_string())
        }
        _ => ch_app::ch_engine::fractured_base_item(item, mod_id, floor),
    }
}

/// A base that could not be built, or that the engine refused to plan,
/// shows its reason where `no route` stood, and never leads the note.
#[test]
fn fractured_base_shows_the_refusal_reason() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &FakeShell::default(), false);
    app.set_fractured_base_builder(refusing_builder);
    let view = plan_reroll(&app, FRACTURE_FIRST);
    let note = fractured_base(&view).expect("the note, refusals and all");
    let entries: Vec<&ch_app::FracturedBaseEntry> =
        note.headline.iter().chain(&note.others).collect();
    assert_eq!(entries.len(), reroll_targets().len(), "no target dropped");
    let entry = |id: &str| *entries.iter().find(|e| e.mod_id == id).unwrap();
    let refused = ch_app::craft::FRACTURED_BASE_REFUSED;
    assert_eq!(
        entry("prefix-to-maximum-life").result,
        format!("{refused}no base for prefix-to-maximum-life at tier 4")
    );
    assert_eq!(
        entry("prefix-to-armour").result,
        format!("{refused}the item is corrupted")
    );
    for id in ["prefix-to-maximum-life", "prefix-to-armour"] {
        assert_ne!(entry(id).result, "no route");
        assert_eq!(entry(id).route, None);
    }
    // The base built and planned leads: a refusal never does.
    let head = note.headline.as_ref().expect("a headline");
    assert_eq!(head.mod_id, "prefix-increased-flask-mana-recovery-rate");
    assert!(!head.result.starts_with(refused), "{}", head.result);
    // The control: the shipped builder refuses nothing here.
    let tmp = tempfile::tempdir().unwrap();
    let plain = open(tmp.path(), &FakeShell::default(), false);
    let view = plan_reroll(&plain, FRACTURE_FIRST);
    let note = fractured_base(&view).unwrap();
    assert!(note
        .headline
        .iter()
        .chain(&note.others)
        .all(|e| !e.result.starts_with(refused)));
    plain.shutdown();
    app.shutdown();
}

/// Each refusal writes one `diag.log` line naming the target's modifier id
/// and the reason, once however often the view is built, and never the
/// item's text.
#[test]
fn fractured_base_refusal_is_logged() {
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &FakeShell::default(), false);
    app.set_fractured_base_builder(refusing_builder);
    plan_reroll(&app, FRACTURE_FIRST);
    for _ in 0..3 {
        app.get_view();
    }
    let mut lines: Vec<String> = diag_lines(tmp.path())
        .into_iter()
        .filter(|l| l.starts_with("craft: fractured base for "))
        .collect();
    lines.sort();
    assert_eq!(
        lines,
        [
            "craft: fractured base for prefix-to-armour refused: the item is corrupted",
            "craft: fractured base for prefix-to-maximum-life refused: no base for prefix-to-maximum-life at tier 4",
        ],
        "one line per refusal"
    );
    let all = diag_lines(tmp.path()).join("\n");
    let text = slots_item(NO_TARGET);
    for line in text.lines().filter(|l| l.contains('(') || l.contains("Ring")) {
        assert!(!all.contains(line.trim()), "diag.log holds item text: {line}");
    }
    // The control: no refusal, no line.
    let tmp = tempfile::tempdir().unwrap();
    let plain = open(tmp.path(), &FakeShell::default(), false);
    plan_reroll(&plain, FRACTURE_FIRST);
    assert!(diag_lines(tmp.path())
        .iter()
        .all(|l| !l.starts_with("craft: fractured base for ")));
    plain.shutdown();
    app.shutdown();
}
