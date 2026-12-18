//! The cost switch and the price request through `App`, with a fake shell
//! that counts its asks of GGG's exchange data, answers what the test sets
//! (an hour shaped as GGG documents it, a few markets long and written here,
//! a failure, a status other than 200, a malformed body, a slow answer the
//! test releases) and gives the UTC clock the test sets: *Show average
//! cost* is off by default and with it off nothing is asked; with it on one
//! request per open, for the latest hour that ended at least an hour
//! before, and none on a league change, after a failure, on a timer or when
//! the switch is turned on mid-run; the request holds no lock and a closed
//! app drops its answer; the answer is read for the league of the moment,
//! by our rule (held here to the spec's price cases), and never touches the
//! league list. No test reaches the network.

mod common;

use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use ch_app::prices::price_ids;
use ch_app::{
    hour_to_ask, price_table, Answer, App, PricesState, PricesView, Quotes, CLOCK_REASON,
    DEFAULT_TRADE_LEAGUE, FEED_FLOOR, SHIPPED_TRADE_LEAGUES, SHOW_COST_NOTE,
};
use common::*;
use serde_json::{json, Value};

/// The tail of every "No prices" line.
const AGAIN: &str = "They are asked for again the next time the helper opens.";

/// The stamp of [`FAKE_HOUR`]'s prices for `league`.
fn stamp(league: &str) -> String {
    format!("Prices: {league}, the hour to 18:00 UTC, 2026-12-17.")
}

/// An hour in which `league` traded the Chaos Orb (12 Exalted Orbs each),
/// the Divine Orb (240 each) and the Orb of Annulment (30 for 3 Exalted
/// Orbs: 10 each, thinly traded) against the Exalted Orb, and Standard
/// traded at other rates.
fn hour_for(league: &str) -> Answer {
    let annul = ch_app::prices::feed_id("orb-of-annulment").unwrap();
    feed_answer(vec![
        market(league, CHAOS, EXALTED, 100, 1200),
        market(league, DIVINE, EXALTED, 5, 1200),
        market(league, annul, EXALTED, 3, 30),
        market("Standard", CHAOS, EXALTED, 10, 50),
    ])
}

fn body(text: &str) -> Answer {
    Answer {
        status: 200,
        body: text.as_bytes().to_vec(),
    }
}

/// A started app with *Show average cost* saved as `on` (and nothing else)
/// in `dir`.
fn open(dir: &std::path::Path, shell: &FakeShell, on: bool) -> Arc<App> {
    save_settings(dir, &json!({ "schema": 1, "show_cost": on }));
    start(dir, shell)
}

/// The prices the main view carries now.
fn prices(app: &App) -> Option<PricesView> {
    app.get_view().prices
}

/// Waits until the open's request ended (the view is past asking).
fn wait_prices(app: &App) -> PricesView {
    wait_until("the price request to end", || {
        prices(app).is_some_and(|p| p.state != PricesState::Asking)
    });
    prices(app).unwrap()
}

fn price_lines(dir: &std::path::Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("prices:") || l.starts_with("cost:"))
        .collect()
}

#[test]
fn no_request_at_open_baseline() {
    // A start with default settings (no file at all) sends no request of any
    // kind: no update check, no league list, no price request.
    let h = harness(Setup::default());
    h.app.start();
    h.app.get_view();
    h.app.get_app_settings();
    h.ticks(0, 48 * HOUR);
    h.app.shutdown();
    assert_eq!(h.calls(), 0, "an update check nobody asked for");
    assert_eq!(h.shell.feed_calls(), 0, "a feed request nobody asked for");
}

#[test]
fn cost_is_off_by_default() {
    // No file, a file without the key and any value but `true`: off, with
    // no field of cost in the main view and nothing asked.
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    for saved in [
        None,
        Some(json!({ "schema": 1 })),
        Some(json!({ "schema": 1, "show_cost": "true" })),
        Some(json!({ "schema": 1, "show_cost": 1 })),
        Some(json!({ "schema": 1, "show_cost": null })),
        Some(json!({ "schema": 1, "show_cost": false })),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        if let Some(s) = &saved {
            save_settings(tmp.path(), s);
        }
        let app = start(tmp.path(), &shell);
        let settings = app.get_app_settings();
        assert!(!settings.show_cost, "{saved:?}");
        assert_eq!(settings.show_cost_note, None);
        let view = serde_json::to_value(app.get_view()).unwrap();
        assert!(view.get("prices").is_none(), "{saved:?}: {view}");
        // A save of another setting writes it, off.
        app.update_settings(&json!({ "theme": "claude" })).unwrap();
        app.shutdown();
        assert_eq!(saved_settings(tmp.path())["show_cost"], false, "{saved:?}");
    }
    assert_eq!(shell.feed_calls(), 0);

    // Control: saved `true` is on, and asks.
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &shell, true);
    assert!(app.get_app_settings().show_cost);
    wait_prices(&app);
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);
    assert_eq!(saved_settings(tmp.path())["show_cost"], true);

    // A patch that is not true or false is refused whole.
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &shell);
    for bad in [json!("on"), json!(1), json!(null)] {
        assert!(app
            .update_settings(&json!({ "show_cost": bad, "theme": "claude" }))
            .is_err());
        assert!(!app.get_app_settings().show_cost);
    }
    app.shutdown();
}

#[test]
fn cost_off_sends_no_price_request() {
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    let h = harness(Setup {
        saved: Some(json!({ "schema": 1, "check_updates": true, "show_cost": false })),
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    h.wait_ended();
    h.app.grab_text(Some(&ring("01-start")));
    h.app.set_targets(&ring_targets());
    h.app
        .update_settings(&json!({ "trade_league": "Standard", "theme": "claude" }))
        .unwrap();
    h.app.open_settings().unwrap();
    h.manual(list(&[RUNNING], true));
    h.ticks(0, 48 * HOUR);
    h.wait_ended();
    assert_eq!(shell.feed_calls(), 0, "a price request with the switch off");
    assert_eq!(h.app.get_view().prices, None);
    assert!(h.main_views().iter().all(|v| v.prices.is_none()));
    h.app.shutdown();
    assert!(price_lines(&h.store).is_empty(), "{:?}", price_lines(&h.store));

    // Positive control: the same instrument counts the open's request once
    // the switch is on.
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &shell, true);
    wait_prices(&app);
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

#[test]
fn prices_are_fetched_once_per_open() {
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    let h = harness(Setup {
        saved: Some(json!({ "schema": 1, "check_updates": true, "show_cost": true })),
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    let p = wait_prices(&h.app);
    assert_eq!(p.state, PricesState::Ready);
    assert_eq!(p.line, stamp(DEFAULT_TRADE_LEAGUE));
    assert_eq!(p.league.as_deref(), Some(DEFAULT_TRADE_LEAGUE));
    assert_eq!(p.hour, Some(FAKE_HOUR));
    assert!(!p.league_changed);
    // The Exalted, Chaos and Divine Orb and the Orb of Annulment.
    assert_eq!(p.priced, 4);
    assert_eq!(shell.feed_hours(), [FAKE_HOUR]);

    // Commands, the Settings window, an update check and two days of the
    // ticker ask nothing more.
    h.app.grab_text(Some(&ring("01-start")));
    h.app.set_targets(&ring_targets());
    h.app.open_settings().unwrap();
    h.app.get_app_settings();
    h.app
        .update_settings(&json!({ "theme": "claude", "screen_watch": false }))
        .unwrap();
    h.manual(list(&[RUNNING], true));
    h.ticks(0, 48 * HOUR);
    h.wait_ended();
    assert_eq!(shell.feed_calls(), 1);
    assert_eq!(prices(&h.app).unwrap(), p);
    h.app.shutdown();
    let lines = price_lines(&h.store);
    assert_eq!(
        lines,
        [
            "prices: asking for one hour",
            "prices: read, 4 items priced, 3 of 3 markets traded"
        ]
    );

    // The next open asks once more.
    let again = start(&h.store, &shell);
    wait_prices(&again);
    again.shutdown();
    assert_eq!(shell.feed_hours(), [FAKE_HOUR, FAKE_HOUR]);
}

#[test]
fn no_fetch_on_a_league_change() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    let app = open(tmp.path(), &shell, true);
    wait_prices(&app);
    for league in ["Standard", "Hardcore", "Private (PL1)", DEFAULT_TRADE_LEAGUE] {
        app.update_settings(&json!({ "trade_league": league }))
            .unwrap();
    }
    assert_eq!(shell.feed_calls(), 1);
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

#[test]
fn no_fetch_after_a_failure() {
    let shell = FakeShell::default();
    shell.answer_feed(Err("the server could not be reached".to_string()));
    let h = harness(Setup {
        saved: Some(json!({ "schema": 1, "show_cost": true })),
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    let p = wait_prices(&h.app);
    assert_eq!(p.state, PricesState::None);
    // A good answer later is not asked for: not by the ticker, a command
    // or the switch turned off and on.
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    h.ticks(0, 48 * HOUR);
    h.app.update_settings(&json!({ "show_cost": false })).unwrap();
    h.app.update_settings(&json!({ "show_cost": true })).unwrap();
    h.app.grab_text(Some(&ring("01-start")));
    assert_eq!(shell.feed_calls(), 1);
    assert_eq!(prices(&h.app).unwrap(), p);
    h.app.shutdown();
}

#[test]
fn no_fetch_when_the_switch_is_turned_on_mid_run() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    let app = start(tmp.path(), &shell);
    let view = app.update_settings(&json!({ "show_cost": true })).unwrap();
    assert!(view.show_cost);
    assert_eq!(view.show_cost_note.as_deref(), Some(SHOW_COST_NOTE));
    assert_eq!(shell.rec().app_settings.last(), Some(&view));
    // Nothing of cost in the main view this run, and nothing asked.
    assert_eq!(app.get_view().prices, None);
    assert_eq!(shell.last_view().prices, None);
    // Off again: the note goes with it.
    let off = app.update_settings(&json!({ "show_cost": false })).unwrap();
    assert!(!off.show_cost && off.show_cost_note.is_none());
    app.update_settings(&json!({ "show_cost": true })).unwrap();
    assert_eq!(shell.feed_calls(), 0);
    app.shutdown();
    assert_eq!(saved_settings(tmp.path())["show_cost"], true);
    assert_eq!(
        price_lines(tmp.path()),
        ["cost: on", "cost: off", "cost: on"]
    );

    // The next open asks, and the note is gone.
    let again = start(tmp.path(), &shell);
    assert_eq!(again.get_app_settings().show_cost_note, None);
    assert_eq!(wait_prices(&again).state, PricesState::Ready);
    again.shutdown();
    assert_eq!(shell.feed_calls(), 1);

    // Turned off mid-run, the prices of this open leave the main view.
    let tmp = tempfile::tempdir().unwrap();
    let app = open(tmp.path(), &shell, true);
    wait_prices(&app);
    app.update_settings(&json!({ "show_cost": false })).unwrap();
    assert_eq!(app.get_view().prices, None);
    assert_eq!(shell.last_view().prices, None);
    // And back on: this open's prices again, with no request and no note.
    let view = app.update_settings(&json!({ "show_cost": true })).unwrap();
    assert_eq!(view.show_cost_note, None);
    assert_eq!(prices(&app).unwrap().state, PricesState::Ready);
    app.shutdown();
    assert_eq!(shell.feed_calls(), 2);
}

#[test]
fn the_first_ten_minutes_of_an_hour_ask_the_hour_before_the_last_baseline() {
    // From hh:00:00 to hh:09:59 the hour asked for is the one that ended
    // 60 to 70 minutes before, by the old margin and by the
    // hour-before-last rule alike.
    let at = |h: u64, m: u64, s: u64| FAKE_HOUR - 17 * 3600 + h * 3600 + m * 60 + s;
    for (now, want) in [
        (at(18, 0, 0), FAKE_HOUR - 3600),
        (at(18, 5, 0), FAKE_HOUR - 3600),
        (at(18, 9, 59), FAKE_HOUR - 3600),
        (at(19, 0, 0), FAKE_HOUR),
        (at(19, 9, 59), FAKE_HOUR),
        (at(20, 0, 0), FAKE_HOUR + 3600),
    ] {
        assert_eq!(hour_to_ask(now), Some(want), "{now}");
    }
}

#[test]
fn the_hour_asked_is_ended_and_never_the_running_one() {
    // FAKE_HOUR is 17:00 UTC; the hour from 16:00 is FAKE_HOUR - 3600.
    let at = |h: u64, m: u64, s: u64| FAKE_HOUR - 17 * 3600 + h * 3600 + m * 60 + s;
    for (now, want) in [
        // On the hour: 17:00 ended this instant, too recently.
        (at(18, 0, 0), FAKE_HOUR - 3600),
        // The margin's two sides: 17:00 is asked once it has been over
        // for an hour.
        (at(18, 59, 59), FAKE_HOUR - 3600),
        (at(19, 0, 0), FAKE_HOUR),
        (at(19, 59, 59), FAKE_HOUR),
        (at(20, 0, 0), FAKE_HOUR + 3600),
    ] {
        assert_eq!(hour_to_ask(now), Some(want), "{now}");
    }
    // Every seventh second of a day and a bit: a whole hour, ended at least
    // an hour before, and the latest such.
    let mut now = FAKE_HOUR;
    while now < FAKE_HOUR + 26 * 3600 {
        let hour = hour_to_ask(now).unwrap();
        assert_eq!(hour % 3600, 0, "{now}");
        assert!(hour + 2 * 3600 <= now, "{now}: {hour} has not been over for an hour");
        assert!(hour + 3 * 3600 > now, "{now}: {hour} is not the latest");
        now += 7;
    }

    // Through the app: the shell's clock decides, and the hour is the only
    // thing asked.
    for (now, want) in [(at(18, 59, 59), FAKE_HOUR - 3600), (at(19, 0, 0), FAKE_HOUR)] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        shell.set_utc(now);
        shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
        let app = open(tmp.path(), &shell, true);
        let p = wait_prices(&app);
        assert_eq!(p.hour, Some(want));
        app.shutdown();
        assert_eq!(shell.feed_hours(), [want]);
    }
}

#[test]
fn a_clock_before_the_feed_began_asks_nothing() {
    // The floor's own hour is asked once it has been over for an hour.
    assert_eq!(hour_to_ask(FEED_FLOOR + 2 * 3600), Some(FEED_FLOOR));
    for now in [FEED_FLOOR + 2 * 3600 - 1, FEED_FLOOR, 3600, 0] {
        assert_eq!(hour_to_ask(now), None, "{now}");
    }
    for now in [FEED_FLOOR + 2 * 3600 - 1, 0] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        shell.set_utc(now);
        shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
        let app = open(tmp.path(), &shell, true);
        let p = prices(&app).unwrap();
        assert_eq!(p.state, PricesState::None);
        assert_eq!(p.line, format!("No prices: {CLOCK_REASON}. {AGAIN}"));
        assert_eq!((p.hour, p.league), (None, None));
        // The league refresh asks nothing either.
        app.refresh_trade_leagues();
        app.shutdown();
        assert_eq!(shell.feed_calls(), 0, "{now}");
        assert_eq!(
            price_lines(tmp.path()),
            [format!("prices: not asked: {CLOCK_REASON}")]
        );
    }
}

#[test]
fn the_fetch_runs_without_the_app_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    shell.hold_feed(true);
    let app = open(tmp.path(), &shell, true);
    wait_until("the request in flight", || shell.feed_calls() == 1);
    let p = prices(&app).unwrap();
    assert_eq!(p.state, PricesState::Asking);
    assert_eq!(
        p.line,
        "Prices: asking GGG's exchange data for the hour to 18:00 UTC, 2026-12-17."
    );
    assert_eq!(p.hour, Some(FAKE_HOUR));

    // A grab, a settings patch and both views answer while the request is
    // held: no lock is held across it.
    let (tx, rx) = mpsc::channel();
    let worker = Arc::clone(&app);
    std::thread::spawn(move || {
        let view = worker.grab_text(Some(&ring("01-start")));
        worker
            .update_settings(&json!({ "theme": "claude" }))
            .unwrap();
        worker.get_app_settings();
        let _ = tx.send(view);
    });
    let view = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("a grab waited on the price request");
    assert!(view.grab.is_some());
    assert_eq!(prices(&app).unwrap().state, PricesState::Asking);
    assert_eq!(shell.rec().feed_returned, 0);

    shell.hold_feed(false);
    assert_eq!(wait_prices(&app).state, PricesState::Ready);
    // The answer's view reaches the window without being asked for.
    wait_until("the view with the prices", || {
        shell
            .last_view()
            .prices
            .is_some_and(|p| p.state == PricesState::Ready)
    });
    app.shutdown();
}

#[test]
fn a_closed_app_drops_its_answer() {
    // Dropped: the request's thread holds the app weakly.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    shell.hold_feed(true);
    let app = open(tmp.path(), &shell, true);
    wait_until("the request in flight", || shell.feed_calls() == 1);
    let weak = Arc::downgrade(&app);
    app.shutdown();
    drop(app);
    assert!(weak.upgrade().is_none(), "the request kept the app alive");
    let views = shell.rec().views.len();
    shell.hold_feed(false);
    wait_until("the request to return", || shell.rec().feed_returned == 1);

    // Shut down but alive: the answer changes nothing.
    let tmp2 = tempfile::tempdir().unwrap();
    let shell2 = FakeShell::default();
    shell2.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    shell2.hold_feed(true);
    let app2 = open(tmp2.path(), &shell2, true);
    wait_until("the request in flight", || shell2.feed_calls() == 1);
    app2.shutdown();
    let views2 = shell2.rec().views.len();
    shell2.hold_feed(false);
    wait_until("the request to return", || shell2.rec().feed_returned == 1);
    // Give the request's thread time to reach the app, then look.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(prices(&app2).unwrap().state, PricesState::Asking);
    assert_eq!(shell2.rec().views.len(), views2);
    assert_eq!(shell.rec().views.len(), views);
    for dir in [tmp.path(), tmp2.path()] {
        assert_eq!(price_lines(dir), ["prices: asking for one hour"]);
    }
}

#[test]
fn a_failed_fetch_leaves_the_app_working_and_says_why() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::with_clipboard(&ring("01-start"));
    shell.answer_feed(Err("the request timed out".to_string()));
    let app = open(tmp.path(), &shell, true);
    let p = wait_prices(&app);
    assert_eq!(p.state, PricesState::None);
    assert_eq!(
        p.line,
        format!("No prices: the request timed out. {AGAIN}")
    );
    assert_eq!(p.league, None);
    assert_eq!(p.hour, Some(FAKE_HOUR));
    assert_eq!(p.priced, 0);
    // Everything else works: the hotkey's grab plans, the Settings window
    // answers, the league refresh asks for its own list.
    app.hotkey_pressed();
    let view = app.set_targets(&ring_targets());
    assert!(view.craft.planning.is_some());
    assert!(app.get_app_settings().show_cost);
    shell.answer_feed(Ok(leagues_answer(&["Standard"])));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    app.shutdown();
    assert_eq!(
        price_lines(tmp.path()),
        [
            "prices: asking for one hour",
            "prices: none: the request timed out"
        ]
    );
    let all = diag_lines(tmp.path()).join("\n");
    assert!(!all.contains("Wraeclast"), "{all}");
}

#[test]
fn a_malformed_answer_gives_no_prices_and_says_why() {
    let not_feed = "the answer is not GGG's exchange data";
    let good = hour_for(DEFAULT_TRADE_LEAGUE);
    let with_status = |status: u16| Answer {
        status,
        ..good.clone()
    };
    let bad_market = feed_answer(vec![json!({
        "league": DEFAULT_TRADE_LEAGUE,
        "market_id": "a|b",
        "market_pair": [CHAOS],
        "volume_traded": {},
    })]);
    let bad_volume = feed_answer(vec![json!({
        "league": DEFAULT_TRADE_LEAGUE,
        "market_id": "a|b",
        "market_pair": [CHAOS, EXALTED],
        "volume_traded": { CHAOS: -1, EXALTED: 3 },
    })]);
    for (answer, why) in [
        (with_status(404), "GGG's exchange data has no answer for that hour yet (it answered 404)"),
        (with_status(429), "GGG's exchange data asked for fewer requests (it answered 429)"),
        (with_status(503), "GGG's exchange data answered 503"),
        (with_status(301), "GGG's exchange data answered 301"),
        (body("not json"), not_feed),
        (body(r#"{"next_change_id":1}"#), not_feed),
        (body(r#"{"markets":{}}"#), not_feed),
        (body(r#"[]"#), not_feed),
        (bad_market, not_feed),
        (bad_volume, not_feed),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        shell.answer_feed(Ok(answer));
        let app = open(tmp.path(), &shell, true);
        let p = wait_prices(&app);
        assert_eq!(p.state, PricesState::None, "{why}");
        assert_eq!(p.line, format!("No prices: {why}. {AGAIN}"));
        assert_eq!(p.league, None);
        app.shutdown();
        // Once, never retried.
        assert_eq!(shell.feed_calls(), 1, "{why}");
        assert_eq!(
            price_lines(tmp.path()),
            ["prices: asking for one hour".to_string(), format!("prices: none: {why}")]
        );
    }
    // A market of another league that is not the feed's shape is not read.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let mut markets: Vec<Value> = vec![
        market(DEFAULT_TRADE_LEAGUE, CHAOS, EXALTED, 100, 1200),
        json!({ "league": "Standard", "market_pair": "x" }),
    ];
    markets.push(market(DEFAULT_TRADE_LEAGUE, DIVINE, EXALTED, 1, 240));
    shell.answer_feed(Ok(feed_answer(markets)));
    let app = open(tmp.path(), &shell, true);
    assert_eq!(wait_prices(&app).state, PricesState::Ready);
    app.shutdown();
}

#[test]
fn prices_keep_their_league_after_a_league_change() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(hour_for(DEFAULT_TRADE_LEAGUE)));
    let app = open(tmp.path(), &shell, true);
    let read = wait_prices(&app);
    app.update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    let p = prices(&app).unwrap();
    assert_eq!(p.state, PricesState::Ready);
    assert_eq!(p.league.as_deref(), Some(DEFAULT_TRADE_LEAGUE));
    assert!(p.league_changed);
    assert_eq!(p.priced, read.priced);
    assert_eq!(
        p.line,
        "Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17 (prices from Conquerors of Wraeclast; the next open asks for Standard)."
    );
    // The window hears it with the patch.
    assert_eq!(shell.last_view().prices, Some(p));
    // Back to the league they are for: the stamp alone.
    app.update_settings(&json!({ "trade_league": DEFAULT_TRADE_LEAGUE }))
        .unwrap();
    assert_eq!(prices(&app).unwrap(), read);
    app.update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    app.shutdown();
    assert_eq!(shell.feed_calls(), 1);

    // The next open reads the same hour for the new league.
    let again = start(tmp.path(), &shell);
    let p = wait_prices(&again);
    again.shutdown();
    assert_eq!(p.league.as_deref(), Some("Standard"));
    assert_eq!(p.line, stamp("Standard"));
    assert!(!p.league_changed);
    // Standard traded only the Chaos Orb: it and the Exalted Orb.
    assert_eq!(p.priced, 2);
}

#[test]
fn a_league_with_no_market_in_the_hour_has_no_prices_and_says_so() {
    let no_market = feed_answer(vec![market("Standard", CHAOS, EXALTED, 10, 50)]);
    let no_volume = feed_answer(vec![
        market(DEFAULT_TRADE_LEAGUE, CHAOS, EXALTED, 0, 0),
        market("Standard", CHAOS, EXALTED, 10, 50),
    ]);
    for answer in [no_market, no_volume] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        shell.answer_feed(Ok(answer));
        let app = open(tmp.path(), &shell, true);
        let p = wait_prices(&app);
        assert_eq!(p.state, PricesState::NoTrades);
        assert_eq!(
            p.line,
            format!(
                "No prices: there were no trades in Conquerors of Wraeclast in the hour to 18:00 UTC, 2026-12-17. {AGAIN}"
            )
        );
        assert_eq!(p.league.as_deref(), Some(DEFAULT_TRADE_LEAGUE));
        assert_eq!(p.hour, Some(FAKE_HOUR));
        assert_eq!(p.priced, 0);
        app.shutdown();
        // Not an error, and the log names no league.
        assert_eq!(
            price_lines(tmp.path()),
            [
                "prices: asking for one hour",
                "prices: none: the league had no trades in that hour"
            ]
        );
    }
}

#[test]
fn open_fetch_updates_prices_and_not_the_league_list() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let mut markets = vec![
        market(DEFAULT_TRADE_LEAGUE, CHAOS, EXALTED, 100, 1200),
        market(DEFAULT_TRADE_LEAGUE, DIVINE, EXALTED, 5, 1200),
    ];
    for l in SITE_LEAGUES {
        markets.push(market(l, CHAOS, EXALTED, 10, 100));
    }
    shell.answer_feed(Ok(feed_answer(markets)));
    let app = open(tmp.path(), &shell, true);
    assert_eq!(wait_prices(&app).state, PricesState::Ready);
    let view = app.get_app_settings();
    assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert_eq!(view.trade_league_note, None);
    assert!(!view.trade_leagues_refreshing);
    assert!(shell
        .rec()
        .app_settings
        .iter()
        .all(|v| v.trade_leagues == SHIPPED_TRADE_LEAGUES && v.trade_league_note.is_none()));
    app.shutdown();
    assert!(!diag_lines(tmp.path())
        .iter()
        .any(|l| l.starts_with("trade:")));
}

#[test]
fn price_matches_the_model_cases() {
    let path = app_root().join("crates/ch-engine/tests/items/cost/price-cases.json");
    let data: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let q = &data["quotes"];
    let quotes = Quotes {
        exalted: q["exalted"].as_str().unwrap(),
        chaos: q["chaos"].as_str().unwrap(),
        divine: q["divine"].as_str().unwrap(),
    };
    // The case file's quotes are the app's own ids.
    assert_eq!(quotes.exalted, EXALTED);
    assert_eq!(quotes.chaos, CHAOS);
    assert_eq!(quotes.divine, DIVINE);
    let close = |got: Option<f64>, want: &Value, what: &str| match want.as_f64() {
        None => assert!(want.is_null() && got.is_none(), "{what}: {got:?}, not {want}"),
        Some(w) => {
            let g = got.unwrap_or_else(|| panic!("{what}: none, not {w}"));
            assert!((g - w).abs() <= 1e-9, "{what}: {g}, not {w}");
        }
    };
    let cases = data["cases"].as_array().unwrap();
    assert!(cases.len() >= 11);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let items: Vec<&str> = case["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let answer = json!({ "markets": case["markets"] });
        let table = price_table(&answer, case["league"].as_str().unwrap(), &quotes, &items)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let want = &case["expect"];
        assert_eq!(table.markets as u64, want["markets"].as_u64().unwrap(), "{id}");
        assert_eq!(
            table.traded_markets as u64,
            want["traded_markets"].as_u64().unwrap(),
            "{id}"
        );
        close(table.chaos_rate, &want["rates"]["chaos"], &format!("{id} chaos"));
        close(table.divine_rate, &want["rates"]["divine"], &format!("{id} divine"));
        let expected = want["items"].as_object().unwrap();
        assert_eq!(table.items.len(), expected.len(), "{id}");
        for (item, e) in expected {
            let got = &table.items[item];
            let what = format!("{id} {item}");
            close(got.price, &e["price"], &what);
            assert_eq!(got.traded, e["traded"].as_u64(), "{what}");
            assert_eq!(got.thin, e["thin"].as_bool().unwrap(), "{what}");
            assert_eq!(
                got.reason.map(|r| r.name()),
                e["reason"].as_str(),
                "{what}"
            );
            // No volume, no price: never zero.
            assert!(got.price.is_none_or(|p| p > 0.0), "{what}");
        }
    }
}

#[test]
fn every_catalogue_item_has_a_price_id_row() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let catalogue: Vec<String> = app
        .get_catalogue()
        .into_iter()
        .flat_map(|g| g.entries.into_iter().map(|e| e.id))
        .collect();
    app.shutdown();
    assert!(catalogue.len() > 200, "{}", catalogue.len());
    let rows = price_ids().expect("price-ids.json loads");
    for id in &catalogue {
        let n = rows.iter().filter(|r| &r.id == id).count();
        assert_eq!(n, 1, "{id}: {n} rows");
    }
    for row in rows {
        assert!(catalogue.contains(&row.id), "{}: not a catalogue id", row.id);
        match &row.base_item {
            Some(b) => assert!(b.starts_with("Metadata/Items/"), "{}: {b}", row.id),
            None => assert!(
                row.why.as_deref().is_some_and(|w| !w.trim().is_empty()),
                "{}: no id and no reason",
                row.id
            ),
        }
    }
    // The three quotes have ids, each its own.
    let quotes: Vec<&str> = ["exalted-orb", "chaos-orb", "divine-orb"]
        .iter()
        .map(|id| ch_app::prices::feed_id(id).unwrap())
        .collect();
    assert_eq!(quotes, [EXALTED, CHAOS, DIVINE]);
}
