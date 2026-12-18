//! The Settings window's league list through `App`, with a fake shell that
//! counts its asks of GGG's exchange data and answers what the test sets (an
//! hour shaped as GGG documents it, a failure, an answer over the cap, a
//! private league, the two `Early Access` names, names that are not names,
//! a slow answer the test releases): nothing is asked for unless
//! `refresh_trade_leagues` is sent (or, with *Show average cost* on, the
//! open's price request, which never touches the list), a refresh asks for
//! the hour the price request would and adds the names the list lacks for
//! this run only, a refused one keeps the list and the league and says why,
//! a second refresh while one runs asks nothing, the saved league is always
//! offered, one in neither the shipped nor the refreshed list is kept and
//! flagged, and the log carries counts only. No test reaches the network;
//! each waits on the Settings view the app sends, never a fixed sleep.

mod common;

use ch_app::{
    Answer, PricesState, SettingsView, StatusKind, TradeSelection, CLOCK_REASON,
    DEFAULT_TRADE_LEAGUE, ENDED_LEAGUE_NOTE, FEED_FLOOR, LEFT_OUT_LEAGUES, MAX_PRICE_BODY,
    MAX_TRADE_LEAGUES, SHIPPED_TRADE_LEAGUES,
};
use common::*;
use serde_json::json;

/// A league that ended with 1.0: the default this app shipped with before it.
const ENDED_LEAGUE: &str = "Forbidden Rites";

fn strings(v: &[&str]) -> Vec<String> {
    lines(v)
}

/// What the list offers after a refresh read [`SITE_LEAGUES`]: the shipped
/// list, the two it lacks, then `saved` when none of them is it.
fn site_and(saved: &str) -> Vec<String> {
    let mut v = strings(&SHIPPED_TRADE_LEAGUES);
    for l in SITE_LEAGUES {
        if !v.iter().any(|x| x == l) {
            v.push(l.to_string());
        }
    }
    if !v.iter().any(|l| l == saved) {
        v.push(saved.to_string());
    }
    v
}

/// The note of a refresh that read [`SITE_LEAGUES`] into the shipped list.
const SITE_NOTE: &str = "Refreshed: 3 leagues, 2 of them added from GGG's exchange data.";

fn note(view: &SettingsView) -> (StatusKind, String) {
    let n = view.trade_league_note.as_ref().expect("a note");
    (n.kind, n.text.clone())
}

fn refused(why: &str) -> (StatusKind, String) {
    (
        StatusKind::Error,
        format!("Not refreshed: {why}. The list and your league are unchanged."),
    )
}

fn body(text: &str) -> Answer {
    Answer {
        status: 200,
        body: text.as_bytes().to_vec(),
    }
}

fn league_lines(dir: &std::path::Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("trade:"))
        .collect()
}

#[test]
fn trade_leagues_are_not_requested_at_startup_or_by_default_baseline() {
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    let h = harness(Setup {
        shell: Some(shell.clone()),
        saved: Some(json!({ "schema": 1, "hotkey": "Ctrl+Alt+X", "check_updates": true })),
        ..Setup::default()
    });
    // Start (with automatic update checks on), open Settings, read both
    // views, every trade command, a settings patch, an update check and two
    // days of ticks: no league request.
    h.app.start();
    h.wait_ended();
    h.app.open_settings().unwrap();
    h.app.get_app_settings();
    h.app.get_view();
    let mut sel = TradeSelection {
        open: true,
        class: Some("Rings".to_string()),
        ..TradeSelection::default()
    };
    h.app.set_trade_search(&sel);
    sel.base = Some("Sapphire Ring".to_string());
    h.app.set_trade_search(&sel);
    sel.picks = vec![ch_app::TradePickChoice {
        mod_id: "prefix-to-maximum-life".to_string(),
        floor: None,
    }];
    h.app.set_trade_search(&sel);
    h.app.open_trade_search();
    sel.open = false;
    h.app.set_trade_search(&sel);
    h.app
        .update_settings(&json!({ "trade_league": "Standard", "screen_watch": false }))
        .unwrap();
    let _ = h.app.update_settings(&json!({ "trade_league": "" }));
    h.manual(list(&[RUNNING], true));
    h.ticks(0, 48 * HOUR);
    h.wait_ended();
    assert_eq!(shell.feed_calls(), 0, "a league request nobody asked for");
    let view = h.app.get_app_settings();
    assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert!(!view.trade_leagues_refreshing);
    assert!(shell
        .rec()
        .app_settings
        .iter()
        .all(|v| !v.trade_leagues_refreshing));

    // Positive control: the same instrument counts the request once asked.
    h.app.refresh_trade_leagues();
    let view = wait_refreshed(&h.app, &shell);
    assert_eq!(shell.feed_calls(), 1);
    assert_eq!(view.trade_leagues, site_and("Standard"));
    h.app.shutdown();

    // A new start offers the shipped list again and asks nothing.
    let again = start(&h.store, &shell);
    assert_eq!(
        again.get_app_settings().trade_leagues,
        SHIPPED_TRADE_LEAGUES
    );
    again.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

#[test]
fn trade_leagues_refresh_offers_new_leagues_this_run_only_baseline() {
    // What does not change with the feed: the refresh returns at once
    // marked refreshing, a league it found is offered and may be taken and
    // saved, and the refreshed names are never saved, so the next start
    // offers the shipped list and the saved league and asks nothing.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    let app = start(tmp.path(), &shell);
    assert_eq!(app.get_app_settings().trade_leagues, SHIPPED_TRADE_LEAGUES);

    // At once: refreshing, the list as it was; the window hears it.
    shell.hold_feed(true);
    let view = app.refresh_trade_leagues();
    assert!(view.trade_leagues_refreshing);
    assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert_eq!(view.trade_league_note, None);
    assert_eq!(shell.rec().app_settings.last(), Some(&view));
    wait_until("the request", || shell.feed_calls() == 1);
    shell.hold_feed(false);

    let view = wait_refreshed(&app, &shell);
    assert!(view.trade_leagues.iter().any(|l| l == "Dawn of the Hunt"));
    assert_eq!(view.trade_league, DEFAULT_TRADE_LEAGUE);
    assert_eq!(shell.rec().app_settings.last(), Some(&view));
    // A league from the new names is taken and saved; the list stays.
    let view = app
        .update_settings(&json!({ "trade_league": "Dawn of the Hunt" }))
        .unwrap();
    assert!(view.trade_leagues.iter().any(|l| l == "HC Dawn of the Hunt"));
    assert_eq!(app.get_view().trade.league, "Dawn of the Hunt");
    app.shutdown();

    let saved = saved_settings(tmp.path());
    assert_eq!(saved["trade_league"], "Dawn of the Hunt");
    assert!(saved.get("trade_leagues").is_none(), "{saved}");
    assert!(!saved.to_string().contains("HC Dawn"), "{saved}");
    let again = start(tmp.path(), &shell);
    let view = again.get_app_settings();
    let mut want = strings(&SHIPPED_TRADE_LEAGUES);
    want.push("Dawn of the Hunt".to_string());
    assert_eq!(view.trade_leagues, want);
    // The shipped list lacks it, so the note says it may have ended.
    assert_eq!(
        note(&view),
        (StatusKind::Info, ENDED_LEAGUE_NOTE.to_string())
    );
    again.shutdown();
    assert_eq!(shell.feed_calls(), 1);
}

#[test]
fn refreshed_leagues_are_added_to_the_shipped_list() {
    // Before the feed a refresh replaced the offered list with the
    // answer's; now its names are added after the shipped list and the
    // saved league, and a league missing from an hour is never removed.
    let tmp = tempfile::tempdir().unwrap();
    save_settings(
        tmp.path(),
        &json!({ "schema": 1, "trade_league": "Settlers of Old" }),
    );
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    // Hardcore had no market in the hour and stays; the two new names
    // follow the shipped four; the saved league stays last.
    assert_eq!(view.trade_leagues, site_and("Settlers of Old"));
    assert_eq!(
        note(&view),
        (StatusKind::Info, format!("{SITE_NOTE} {ENDED_LEAGUE_NOTE}"))
    );

    // A later hour that names one other league and lacks both of the
    // first refresh's adds it and removes nothing.
    shell.answer_feed(Ok(leagues_answer(&["Standard", "Rise of the Abyssal"])));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    let mut want = site_and("Settlers of Old");
    want.insert(want.len() - 1, "Rise of the Abyssal".to_string());
    assert_eq!(view.trade_leagues, want);
    assert_eq!(
        note(&view).1,
        "Refreshed: 2 leagues, 1 of them added from GGG's exchange data. ".to_string()
            + ENDED_LEAGUE_NOTE
    );
    // An hour naming nothing new says so.
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, want);
    assert_eq!(
        note(&view).1,
        "Refreshed: 2 leagues from GGG's exchange data, none of them new. ".to_string()
            + ENDED_LEAGUE_NOTE
    );
    // One name, new.
    shell.answer_feed(Ok(leagues_answer(&["Solo League"])));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert!(note(&view)
        .1
        .starts_with("Refreshed: 1 league, added from GGG's exchange data."));
    app.shutdown();
    assert_eq!(saved_settings(tmp.path())["trade_league"], "Settlers of Old");
}

#[test]
fn refresh_reads_leagues_from_the_feed() {
    // The refresh asks the exchange data for the hour the price request
    // would ask for, and reads the leagues its markets name.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    let app = start(tmp.path(), &shell);
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(shell.feed_hours(), [FAKE_HOUR]);
    assert_eq!(view.trade_leagues, site_and(DEFAULT_TRADE_LEAGUE));
    assert_eq!(note(&view), (StatusKind::Info, SITE_NOTE.to_string()));

    // Another clock, another hour: the latest that ended at least ten
    // minutes before.
    shell.set_utc(FAKE_HOUR + 2 * 3600 + 9 * 60);
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    shell.set_utc(FAKE_HOUR + 2 * 3600 + 10 * 60);
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    assert_eq!(shell.feed_hours(), [FAKE_HOUR, FAKE_HOUR, FAKE_HOUR + 3600]);

    // A clock before the feed's floor sends nothing and says why.
    shell.set_utc(FEED_FLOOR);
    let view = app.refresh_trade_leagues();
    assert!(!view.trade_leagues_refreshing);
    assert_eq!(note(&view), refused(CLOCK_REASON));
    assert_eq!(shell.feed_calls(), 3);
    app.shutdown();
}

#[test]
fn refresh_updates_leagues_and_never_prices() {
    // With the cost switch on, the open's prices are read; a refresh whose
    // hour reads otherwise changes the league list and not one price.
    let tmp = tempfile::tempdir().unwrap();
    save_settings(tmp.path(), &json!({ "schema": 1, "show_cost": true }));
    let shell = FakeShell::default();
    shell.answer_feed(Ok(leagues_answer(&[DEFAULT_TRADE_LEAGUE])));
    let app = start(tmp.path(), &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state == PricesState::Ready)
    });
    let prices = app.get_view().prices;

    // No market of the default league at all in the refresh's hour.
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, site_and(DEFAULT_TRADE_LEAGUE));
    assert_eq!(app.get_view().prices, prices);
    // A refused refresh leaves them too.
    shell.answer_feed(Err("the request timed out".to_string()));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    assert_eq!(app.get_view().prices, prices);
    assert_eq!(shell.feed_calls(), 3);
    app.shutdown();
}

#[test]
fn refresh_with_cost_off_is_the_only_feed_request() {
    let h = harness(Setup {
        saved: Some(json!({ "schema": 1, "check_updates": true, "show_cost": false })),
        ..Setup::default()
    });
    h.shell.answer_feed(Ok(site_leagues()));
    h.app.start();
    h.wait_ended();
    h.app.get_view();
    h.app.open_settings().unwrap();
    h.app
        .update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    h.ticks(0, 48 * HOUR);
    h.wait_ended();
    assert_eq!(h.shell.feed_calls(), 0, "a feed request nobody asked for");
    assert_eq!(h.app.get_view().prices, None);

    // The click is the one request, and it brings no prices.
    h.app.refresh_trade_leagues();
    wait_refreshed(&h.app, &h.shell);
    assert_eq!(h.shell.feed_calls(), 1);
    assert_eq!(h.app.get_view().prices, None);
    h.ticks(48 * HOUR, 96 * HOUR);
    h.wait_ended();
    assert_eq!(h.shell.feed_calls(), 1);
    h.app.shutdown();
}

#[test]
fn trade_leagues_refresh_keeps_the_list_and_saved_league_on_a_failed_fetch() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.update_settings(&json!({ "trade_league": "HC Conquerors of Wraeclast" }))
        .unwrap();

    // No answer: the transport's words, the shipped list and the league kept.
    shell.answer_feed(Err("the server could not be reached".to_string()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(note(&view), refused("the server could not be reached"));
    assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert_eq!(view.trade_league, "HC Conquerors of Wraeclast");

    // A refreshed list survives a later failure, a status other than 200, a
    // redirect and the feed's "not ready" alike; a 429 is a reason, never a
    // retry.
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, site_and("HC Conquerors of Wraeclast"));
    for (code, why) in [
        (503, "GGG's exchange data answered 503"),
        (302, "GGG's exchange data answered 302"),
        (
            404,
            "GGG's exchange data has no answer for that hour yet (it answered 404)",
        ),
        (
            429,
            "GGG's exchange data asked for fewer requests (it answered 429)",
        ),
    ] {
        let mut answer = site_leagues();
        answer.status = code;
        shell.answer_feed(Ok(answer));
        app.refresh_trade_leagues();
        let view = wait_refreshed(&app, &shell);
        assert_eq!(note(&view), refused(why));
        assert_eq!(
            view.trade_leagues,
            site_and("HC Conquerors of Wraeclast"),
            "{code}"
        );
        assert_eq!(view.trade_league, "HC Conquerors of Wraeclast");
    }
    // A shell with nothing to answer is a failure too.
    shell.rec().feed_answer = None;
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(note(&view), refused(NO_FEED_ANSWER));
    assert_eq!(view.trade_league, "HC Conquerors of Wraeclast");
    assert_eq!(shell.feed_calls(), 7);
    app.shutdown();
    assert_eq!(
        saved_settings(tmp.path())["trade_league"],
        "HC Conquerors of Wraeclast"
    );
}

#[test]
fn trade_leagues_refresh_refuses_a_malformed_or_oversized_answer() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // One byte over the cap, though it is a good hour.
    let head = r#"{"markets":[{"league":"Standard"}],"pad":""#;
    let tail = r#""}"#;
    let over = format!(
        "{head}{}{tail}",
        "p".repeat(MAX_PRICE_BODY + 1 - head.len() - tail.len())
    );
    assert_eq!(over.len(), MAX_PRICE_BODY + 1);
    let many: Vec<String> = (0..=MAX_TRADE_LEAGUES)
        .map(|i| format!("League {i}"))
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let not_feed = "the answer is not GGG's exchange data";
    let cases: Vec<(Answer, &str)> = vec![
        (body(&over), "the answer is larger than 16 MiB"),
        (body("not json"), not_feed),
        (body(r#"{"markets":{}}"#), not_feed),
        (body(r#"{"result":[]}"#), not_feed),
        (body(r#"[{"league":"Standard"}]"#), not_feed),
        (body(r#"{"markets":[{"market_id":"a|b"}]}"#), not_feed),
        (body(r#"{"markets":[{"league":7}]}"#), not_feed),
        (
            leagues_answer(&many),
            "the answer names more than 50 leagues",
        ),
        (body(r#"{"markets":[]}"#), "the answer names no public league"),
        (
            leagues_answer(&["Standard (PL123)", "Early Access", "HC Early Access"]),
            "the answer names no public league",
        ),
    ];
    for (answer, why) in cases {
        shell.answer_feed(Ok(answer));
        app.refresh_trade_leagues();
        let view = wait_refreshed(&app, &shell);
        assert_eq!(note(&view), refused(why));
        assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES, "{why}");
        assert_eq!(view.trade_league, DEFAULT_TRADE_LEAGUE);
    }

    // Controls: exactly 50 leagues, and an answer of exactly the cap, are
    // read.
    let fifty: Vec<String> = (0..MAX_TRADE_LEAGUES)
        .map(|i| format!("League {i}"))
        .collect();
    let fifty: Vec<&str> = fifty.iter().map(String::as_str).collect();
    shell.answer_feed(Ok(leagues_answer(&fifty)));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(
        view.trade_leagues.len(),
        SHIPPED_TRADE_LEAGUES.len() + MAX_TRADE_LEAGUES
    );
    let head = r#"{"markets":[{"league":"New League"}],"pad":""#;
    let at_cap = format!(
        "{head}{}{tail}",
        "p".repeat(MAX_PRICE_BODY - head.len() - tail.len())
    );
    assert_eq!(at_cap.len(), MAX_PRICE_BODY);
    shell.answer_feed(Ok(body(&at_cap)));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues.last().unwrap(), "New League");
    app.shutdown();
}

#[test]
fn private_and_early_access_leagues_are_left_out() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let long = "x".repeat(65);
    let names = [
        "Standard",
        "Conquerors of Wraeclast (PL12345)",
        LEFT_OUT_LEAGUES[0],
        LEFT_OUT_LEAGUES[1],
        " Padded ",
        long.as_str(),
        "Tab\tName",
        "Standard",
        "Hardcore",
        "Private (PL7)",
        "Not private (PL)",
    ];
    shell.answer_feed(Ok(leagues_answer(&names)));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    // Kept in the answer's order, each once, after the shipped list: only
    // the one public name the list lacked is added.
    let mut want = strings(&SHIPPED_TRADE_LEAGUES);
    want.push("Not private (PL)".to_string());
    assert_eq!(view.trade_leagues, want);
    assert_eq!(
        note(&view),
        (
            StatusKind::Info,
            "Refreshed: 3 leagues, 1 of them added from GGG's exchange data.".to_string()
        )
    );
    app.shutdown();
    assert!(league_lines(tmp.path())
        .contains(&"trade: leagues refreshed, 3 leagues, 1 added, 7 skipped".to_string()));
}

#[test]
fn trade_leagues_second_refresh_while_running_sends_no_request() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    let app = start(tmp.path(), &shell);

    shell.hold_feed(true);
    let first = app.refresh_trade_leagues();
    assert!(first.trade_leagues_refreshing);
    wait_until("the request in flight", || shell.feed_calls() == 1);
    // Clicks while it runs start nothing and return the view as it is.
    for _ in 0..3 {
        let view = app.refresh_trade_leagues();
        assert!(view.trade_leagues_refreshing);
        assert_eq!(view.trade_leagues, SHIPPED_TRADE_LEAGUES);
    }
    assert_eq!(shell.feed_calls(), 1);
    // The app answers other commands meanwhile: no lock is held across the
    // request.
    app.update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    assert!(app.get_app_settings().trade_leagues_refreshing);
    shell.hold_feed(false);
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, site_and("Standard"));
    assert_eq!(shell.feed_calls(), 1);
    let refreshed = |dir| {
        league_lines(dir)
            .iter()
            .filter(|l| l.starts_with("trade: leagues refreshed"))
            .count()
    };
    assert_eq!(refreshed(tmp.path()), 1);

    // Control: once it ended, a refresh asks again.
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    assert_eq!(shell.feed_calls(), 2);
    app.shutdown();
    assert_eq!(refreshed(tmp.path()), 2);
}

#[test]
fn trade_leagues_offer_the_saved_league_when_the_list_lacks_it() {
    let tmp = tempfile::tempdir().unwrap();
    save_settings(
        tmp.path(),
        &json!({ "schema": 1, "trade_league": "Settlers of Old" }),
    );
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = app.get_app_settings();
    assert_eq!(view.trade_league, "Settlers of Old");
    let mut want = strings(&SHIPPED_TRADE_LEAGUES);
    want.push("Settlers of Old".to_string());
    assert_eq!(view.trade_leagues, want);
    // A refreshed list lacking it still offers it, last; the league stays.
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, site_and("Settlers of Old"));
    assert_eq!(view.trade_league, "Settlers of Old");
    assert_eq!(app.get_view().trade.league, "Settlers of Old");
    // A refused refresh keeps offering it too.
    shell.answer_feed(Err("the request timed out".to_string()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_leagues, site_and("Settlers of Old"));
    app.shutdown();

    // The next start: the shipped list and the saved league, no request.
    let again = start(tmp.path(), &shell);
    assert_eq!(again.get_app_settings().trade_leagues, want);
    again.shutdown();
    assert_eq!(shell.feed_calls(), 2);
}

#[test]
fn trade_leagues_log_lines_carry_counts_only() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.update_settings(&json!({ "trade_league": ENDED_LEAGUE }))
        .unwrap();
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    let mut answer = site_leagues();
    answer.status = 503;
    shell.answer_feed(Ok(answer));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    shell.answer_feed(Err("the request timed out".to_string()));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    shell.answer_feed(Ok(leagues_answer(&["Standard", "Settlers (PL5)"])));
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    app.shutdown();

    assert_eq!(
        league_lines(tmp.path()),
        [
            "trade: leagues refreshed, 3 leagues, 2 added, 0 skipped",
            "trade: league refresh refused: GGG's exchange data answered 503",
            "trade: league refresh refused: the request timed out",
            "trade: leagues refreshed, 1 league, 0 added, 1 skipped",
        ]
    );
    let all = diag_lines(tmp.path()).join("\n");
    for name in SITE_LEAGUES.iter().chain(&SHIPPED_TRADE_LEAGUES).chain(&[
        "Settlers",
        "Forbidden",
        "Wraeclast",
        "Hunt",
    ]) {
        assert!(!all.contains(name), "{name} reached the log:\n{all}");
    }
}

#[test]
fn saved_ended_league_is_kept_baseline() {
    // A copy that saved a league of before 1.0 keeps it: it is the league
    // the search opens in, it is offered, and a save of another setting or
    // a refresh that lacks it changes neither.
    let tmp = tempfile::tempdir().unwrap();
    save_settings(
        tmp.path(),
        &json!({ "schema": 1, "trade_league": ENDED_LEAGUE }),
    );
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = app.get_app_settings();
    assert_eq!(view.trade_league, ENDED_LEAGUE);
    assert!(view.trade_leagues.iter().any(|l| l == ENDED_LEAGUE));
    assert_eq!(app.get_view().trade.league, ENDED_LEAGUE);
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(view.trade_league, ENDED_LEAGUE);
    assert_eq!(view.trade_leagues, site_and(ENDED_LEAGUE));
    app.shutdown();
    assert_eq!(saved_settings(tmp.path())["trade_league"], ENDED_LEAGUE);
}

#[test]
fn saved_ended_league_is_flagged() {
    let tmp = tempfile::tempdir().unwrap();
    save_settings(
        tmp.path(),
        &json!({ "schema": 1, "trade_league": ENDED_LEAGUE }),
    );
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let panel_note = |app: &ch_app::App| app.get_view().trade.league_note;

    // From the start, with no request: the Settings note and the trade
    // panel's league line both say so, the panel closed or open.
    let flag = Some(ENDED_LEAGUE_NOTE.to_string());
    let info = (StatusKind::Info, ENDED_LEAGUE_NOTE.to_string());
    assert_eq!(note(&app.get_app_settings()), info);
    assert_eq!(panel_note(&app), flag);
    let open = app.set_trade_search(&TradeSelection {
        open: true,
        ..TradeSelection::default()
    });
    assert_eq!(open.trade.league_note, flag);
    assert_eq!(shell.feed_calls(), 0);

    // A refresh that lacks it, one that fails and a refused name say what
    // happened, then the flag.
    shell.answer_feed(Ok(site_leagues()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(
        note(&view),
        (
            StatusKind::Info,
            format!("{SITE_NOTE} {ENDED_LEAGUE_NOTE}")
        )
    );
    assert_eq!(panel_note(&app), flag);
    shell.answer_feed(Err("the request timed out".to_string()));
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    let (kind, text) = refused("the request timed out");
    assert_eq!(note(&view), (kind, format!("{text} {ENDED_LEAGUE_NOTE}")));
    assert!(app.update_settings(&json!({ "trade_league": "" })).is_err());
    assert_eq!(
        note(&app.get_app_settings()),
        (
            StatusKind::Error,
            format!("League not saved: the league name is empty. {ENDED_LEAGUE_NOTE}")
        )
    );

    // Choosing a listed league clears it in both windows.
    let view = app
        .update_settings(&json!({ "trade_league": DEFAULT_TRADE_LEAGUE }))
        .unwrap();
    assert_eq!(view.trade_league_note, None);
    assert_eq!(shell.last_view().trade.league_note, None);
    app.shutdown();
}

#[test]
fn a_listed_league_is_not_flagged() {
    // Every shipped league, before a refresh and after one that lacks it.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    let app = start(tmp.path(), &shell);
    let each_shipped = || {
        for league in SHIPPED_TRADE_LEAGUES {
            let view = app
                .update_settings(&json!({ "trade_league": league }))
                .unwrap();
            let said = view.trade_league_note.map(|n| n.text).unwrap_or_default();
            assert!(!said.contains(ENDED_LEAGUE_NOTE), "{league}: {said}");
            assert_eq!(app.get_view().trade.league_note, None, "{league}");
        }
    };
    each_shipped();
    app.refresh_trade_leagues();
    wait_refreshed(&app, &shell);
    each_shipped();
    app.shutdown();

    // A league only the trade site's list holds is flagged until this run's
    // refresh lists it; the main window hears that without being asked.
    let tmp = tempfile::tempdir().unwrap();
    save_settings(
        tmp.path(),
        &json!({ "schema": 1, "trade_league": SITE_LEAGUES[0] }),
    );
    let app = start(tmp.path(), &shell);
    assert!(app.get_view().trade.league_note.is_some());
    app.refresh_trade_leagues();
    let view = wait_refreshed(&app, &shell);
    assert_eq!(
        note(&view).1,
        "Refreshed: 3 leagues, 1 of them added from GGG's exchange data.".to_string()
    );
    assert_eq!(app.get_view().trade.league_note, None);
    assert_eq!(shell.last_view().trade.league, SITE_LEAGUES[0]);
    assert_eq!(shell.last_view().trade.league_note, None);
    app.shutdown();
}
