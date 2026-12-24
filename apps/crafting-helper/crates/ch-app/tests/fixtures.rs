//! The IPC contract's fixtures: one serialised view per state the window
//! pages render, built here by driving the app and compared with the files
//! under `fixtures/` (`fixtures/app-settings/`, the Settings window's
//! `SettingsView`; `fixtures/views/`, the main and overlay windows' `View`),
//! and `fixtures/catalogue.json`, the `get_catalogue` answer. The page tests
//! render the same files and hold them against the TypeScript types, so the
//! two sides cannot drift apart.
//!
//! With `CH_FIXTURES=1` set the test rewrites the files instead; review the
//! diff. A JSON file in either folder that is not in the lists fails it.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use ch_app::{
    CatalogueGroup, CraftMode, GameWindow, GuideStatusView, InstallState, OcrReadiness,
    OutcomeSource, OutcomeWord, OverlayPosition, PricesState, SettingsView, StatusKind,
    TradePickChoice, TradeSearchFor, SHOW_COST_NOTE,
    TradeSelection, TradeWeightSource, Version, View, DEFAULT_TRADE_LEAGUE, SHIPPED_TRADE_LEAGUES,
};
use common::*;
use serde_json::{json, Value};

fn rewrite() -> bool {
    std::env::var("CH_FIXTURES").is_ok_and(|v| v == "1")
}

/// One Settings window view per check state and per install state, from
/// runs of the app through the fake transport (the install states' names
/// start `install-`), then the hotkey refused, a blocked list and the
/// overlay's settings changed.
fn app_settings_views() -> Vec<(&'static str, SettingsView)> {
    let h = harness(Setup::default());
    h.app.start();
    let mut out = vec![("idle", h.app.get_app_settings())];
    h.hold_list(true);
    h.reply(signed_newer());
    out.push(("checking", h.app.check_for_updates()));
    h.hold_list(false);
    h.wait_calls(1);
    h.wait_ended();
    // Turned on, the setting starts nothing here: a check started at 0.
    h.app
        .update_settings(&json!({ "check_updates": true }))
        .unwrap();
    out.push(("available", h.app.get_app_settings()));
    out.push(("failed", h.manual(status(500))));
    out.push((
        "up-to-date",
        h.manual(list(&[RUNNING, Version::new(1, 0, 0)], true)),
    ));
    out.push(("no-release", h.manual(list(&[], true))));
    out.push(("install-unsigned", h.manual(list(&[NEWER], false))));
    assert_eq!(h.calls(), 5);
    h.app.shutdown();

    // Downloading, verifying, restarting: one install that succeeds.
    let h = harness(Setup::default());
    h.app.start();
    h.manual(signed_newer());
    h.hold_downloads(true);
    out.push(("install-downloading", h.app.install_update().unwrap()));
    h.hold_downloads(false);
    wait_until("the restart request", || h.restarts() == 1);
    let verifying = h
        .emitted()
        .into_iter()
        .find(|v| v.updates.install.state == InstallState::Verifying)
        .expect("a verifying view was sent");
    out.push(("install-verifying", verifying));
    out.push(("install-restarting", h.app.get_app_settings()));
    h.app.shutdown();

    // Failed: a signature by another key.
    let h = harness(Setup::default());
    *h.wire.sig.lock().unwrap() = signing("another-key.minisig");
    h.app.start();
    h.manual(signed_newer());
    h.app.install_update().unwrap();
    wait_until("the install to fail", || {
        h.app.get_app_settings().updates.install.state == InstallState::Failed
    });
    out.push(("install-failed", h.app.get_app_settings()));
    h.app.shutdown();

    // The hotkey refused, and a blocked list.
    let h = harness(Setup::default());
    h.app.start();
    out.push(("hotkey-refused", h.app.set_hotkey("Ctrl+Alt+C")));
    h.app.shutdown();
    let h = harness(Setup::default());
    h.app.start();
    out.push((
        "blocked-currencies",
        h.app
            .update_settings(
                &json!({ "blocked_currencies": ["divine-orb", "chaos-orb", "exalted-orb"] }),
            )
            .unwrap(),
    ));
    h.app.shutdown();

    // The overlay's position other than the default, and the screen watch
    // off.
    let h = harness(Setup::default());
    h.app.start();
    out.push((
        "overlay-settings",
        h.app
            .update_settings(&json!({ "overlay_position": "bottom-right", "screen_watch": false }))
            .unwrap(),
    ));
    h.app.shutdown();

    // The Trade section: a league other than the default, the shipped list;
    // a refresh running (held in flight); a refresh refused (the site
    // answered 503), the list and the league kept.
    let h = harness(Setup::default());
    h.app.start();
    out.push((
        "trade-league",
        h.app
            .update_settings(&json!({ "trade_league": "HC Conquerors of Wraeclast" }))
            .unwrap(),
    ));
    h.app.shutdown();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(site_leagues()));
    shell.hold_feed(true);
    let h = harness(Setup {
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    out.push(("trade-league-refreshing", h.app.refresh_trade_leagues()));
    shell.hold_feed(false);
    // The refresh's note: the names added to the shipped list.
    out.push(("trade-league-refreshed", wait_refreshed(&h.app, &shell)));
    h.app.shutdown();
    let shell = FakeShell::default();
    let mut answer = site_leagues();
    answer.status = 503;
    shell.answer_feed(Ok(answer));
    let h = harness(Setup {
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    h.app.refresh_trade_leagues();
    out.push((
        "trade-league-refresh-refused",
        wait_refreshed(&h.app, &shell),
    ));
    h.app.shutdown();

    // The Cost section: *Show average cost* saved on (the open asked for
    // prices), and turned on in this run (asked for at the next open).
    let shell = FakeShell::default();
    shell.answer_feed(Ok(cost_answer()));
    let h = harness(Setup {
        saved: Some(json!({ "schema": 1, "show_cost": true })),
        shell: Some(shell.clone()),
        ..Setup::default()
    });
    h.app.start();
    out.push(("cost-on", h.app.get_app_settings()));
    h.app.shutdown();
    let h = harness(Setup::default());
    h.app.start();
    out.push((
        "cost-turned-on",
        h.app.update_settings(&json!({ "show_cost": true })).unwrap(),
    ));
    h.app.shutdown();
    out
}

/// An hour of the exchange data in which the default league traded the
/// Chaos Orb (12 Exalted Orbs each) and the Divine Orb (240 each) against
/// the Exalted Orb, and another league traded too.
fn cost_answer() -> ch_app::Answer {
    feed_answer(vec![
        market(DEFAULT_TRADE_LEAGUE, CHAOS, EXALTED, 100, 1200),
        market(DEFAULT_TRADE_LEAGUE, DIVINE, EXALTED, 5, 1200),
        market("Standard", CHAOS, EXALTED, 10, 100),
    ])
}

/// The Chaos and the Divine Orb's rates in the `cost-*` views' hour, in
/// Exalted Orbs: far enough apart that an amount can hold all three orbs.
const CHAOS_RATE: f64 = 8.0;
const DIVINE_RATE: f64 = 100.0;

/// The `cost-*` views' hour ([`rates_hour`]).
fn cost_hour(left_out: &[&str], thin: &[&str]) -> ch_app::Answer {
    rates_hour(CHAOS_RATE, DIVINE_RATE, left_out, thin)
}

/// A started app with *Show average cost* saved on, whose open's price
/// request `shell` answers.
fn cost_app(dir: &Path, shell: &FakeShell) -> std::sync::Arc<ch_app::App> {
    save_settings(dir, &json!({ "schema": 1, "show_cost": true }));
    start(dir, shell)
}

/// The trade panel's selection, open, as the page sends it.
fn trade_selection(
    class: &str,
    base: &str,
    item_level: Option<u32>,
    picks: &[&str],
) -> Vec<TradeSelection> {
    let class_only = TradeSelection {
        open: true,
        class: Some(class.to_string()),
        ..TradeSelection::default()
    };
    let with_base = TradeSelection {
        bases: vec![base.to_string()],
        item_level,
        ..class_only.clone()
    };
    let with_picks = TradeSelection {
        picks: picks
            .iter()
            .map(|id| TradePickChoice {
                mod_id: id.to_string(),
                floor: None,
            })
            .collect(),
        ..with_base.clone()
    };
    vec![class_only, with_base, with_picks]
}

/// The magic Heavy Belt `ch-engine`'s relaxation tests read
/// (`crates/ch-engine/tests/items/relax/belt-magic-life.txt`, constructed):
/// maximum Life T2, no suffix.
fn relax_belt() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/relax/belt-magic-life.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// One main view per state the main window and the overlay render.
fn main_views() -> Vec<(&'static str, View)> {
    let mut out = Vec::new();
    let tmp = tempfile::tempdir().unwrap();

    let shell = FakeShell::with_clipboard(ITEM_TEXT);
    let app = start(&tmp.path().join("a"), &shell);
    out.push(("empty", app.get_view()));
    app.hotkey_pressed();
    out.push(("grabbed-item", app.get_view()));
    shell.set_clipboard(Some(""));
    app.hotkey_pressed();
    out.push(("grab-refused", app.get_view()));
    out.push(("grabbed-not-item", app.grab_text(Some(NOT_ITEM_TEXT))));
    app.shutdown();

    let shell = FakeShell::with_taken(&["Ctrl+Alt+X"]);
    let app = start(&tmp.path().join("b"), &shell);
    out.push(("hotkey-taken", app.get_view()));
    app.shutdown();

    // The craft window, over `ch-engine`'s whittled ring: each state from
    // an app of its own, planning the ring's start with its three targets
    // on the whittling route.
    let planned = |dir: &str| {
        let shell = FakeShell::default();
        let app = start(&tmp.path().join(dir), &shell);
        app.grab_text(Some(&ring("01-start")));
        app.set_targets(&ring_targets());
        app.choose_route(WHITTLE);
        app
    };
    let app = planned("planning");
    out.push(("craft-planning", app.get_view()));
    app.shutdown();
    // "As high as possible" (since 1.0.2): the ring's three resistances
    // sent with no floor, each held at the tier its best usable essence
    // adds, the label naming it.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("flexible"), &shell);
    app.grab_text(Some(&ring("01-start")));
    let flexible: Vec<_> = RING_TARGETS
        .iter()
        .map(|id| ch_app::ch_engine::Target::new(*id, None))
        .collect();
    out.push(("craft-flexible", app.set_targets(&flexible)));
    app.shutdown();
    // Planning without an item: a Sapphire Ring at the default level, then
    // the ring's three targets on it.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("imaginary"), &shell);
    out.push((
        "craft-imaginary",
        app.plan_base("Rings", Some("Sapphire Ring"), None),
    ));
    out.push(("craft-imaginary-targets", app.set_targets(&ring_targets())));
    app.shutdown();
    // Right after the grab of the ring's start, before any target is
    // changed: its own two modifiers ticked, each at its tier.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("prefilled"), &shell);
    out.push(("craft-prefilled", app.grab_text(Some(&ring("01-start")))));
    app.shutdown();
    let app = planned("fallback");
    out.push((
        "craft-fallback",
        app.set_craft_blocked(&lines(&["omen-of-whittling"])),
    ));
    app.shutdown();
    let app = planned("no-route");
    out.push((
        "craft-no-route",
        app.set_craft_blocked(&lines(&["chaos-orb", "orb-of-annulment"])),
    ));
    app.shutdown();
    // No route for another reason: the magic belt's three resistances at
    // T2, one tier past its Greater essences, so the preview proposes
    // lowering fire to T3. The Regal Orbs are blocked: since 1.0.2 one
    // finishes this belt.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("relaxation"), &shell);
    app.grab_text(Some(&relax_belt()));
    app.set_craft_blocked(&lines(&["perfect-regal-orb", "greater-regal-orb", "regal-orb"]));
    let resistances: Vec<_> = RING_TARGETS
        .iter()
        .map(|id| ch_app::ch_engine::Target::new(*id, Some(2)))
        .collect();
    out.push(("craft-relaxation", app.set_targets(&resistances)));
    app.shutdown();
    // The relaxation accepted (fire at T3) on the route whose reveal comes
    // before the suffix exalt: the reveal step names the blocker.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("blocker"), &shell);
    app.grab_text(Some(&relax_belt()));
    let mut relaxed = resistances.clone();
    relaxed[0].floor = Some(3);
    app.set_targets(&relaxed);
    out.push((
        "craft-blocker",
        app.choose_route("essence-desecrate-double-slam"),
    ));
    app.shutdown();
    // The fractured essence swap on `ch-engine`'s ring (copied into
    // `tests/items/`): the essence step names what it removes and the
    // fractured suffix it leaves, and its survival line the unrevealed
    // suffix's chance and the step on each outcome.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("essence-swap"), &shell);
    app.grab_text(Some(&belt("ring-essence-swap")));
    app.set_targets(&[
        ch_app::ch_engine::Target::new("prefix-to-maximum-mana", Some(5)),
        ch_app::ch_engine::Target::new("suffix-increased-mana-regeneration-rate", Some(2)),
        ch_app::ch_engine::Target::new("desecrated-suffix-to-cold-and-chaos-resistances", None),
    ]);
    out.push((
        "craft-essence-swap",
        app.choose_route("fractured-essence-swap"),
    ));
    app.shutdown();
    // The side-only recovery loop (1.0.2) on `ch-engine`'s recovery ring
    // (copied into `tests/items/`): its suffixes a fractured Fire
    // Resistance target, a revealed desecrated target and Dexterity, its
    // prefixes three throwaways. Essence of Hysteria's removal may take the
    // desecrated target, 1 in 2; the route follows that miss, so its chance
    // is known.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("side-recovery"), &shell);
    app.grab_text(Some(&belt("ring-side-recovery")));
    app.set_targets(&[
        ch_app::ch_engine::Target::new("suffix-to-fire-resistance", Some(5)),
        ch_app::ch_engine::Target::new("suffix-increased-mana-regeneration-rate", Some(2)),
        ch_app::ch_engine::Target::new("desecrated-suffix-to-cold-and-chaos-resistances", None),
    ]);
    out.push((
        "craft-side-recovery",
        app.choose_route("fractured-essence-swap"),
    ));
    app.shutdown();
    // An essence-only target (1.0.2) on the owner's Talisman (copied from
    // `ch-engine`'s `side-recovery/` into `tests/items/`): Freezing
    // fractured, Mercenary's (revealed desecrated) and Gleaming on the
    // prefixes, three suffix targets. Perfect Essence of Ice aims at its own
    // modifier, a target only an essence adds; the essence group names it.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("essence-target"), &shell);
    app.grab_text(Some(&belt("talisman-owner")));
    app.set_targets(&[
        ch_app::ch_engine::Target::new("prefix-adds-to-cold-damage", Some(6)),
        ch_app::ch_engine::Target::new("essence-prefix-perfect-essence-of-ice", None),
        ch_app::ch_engine::Target::new(
            "desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance",
            None,
        ),
        ch_app::ch_engine::Target::new("suffix-warcries-empower-additional-attacks", Some(1)),
        ch_app::ch_engine::Target::new("suffix-to-intelligence", Some(1)),
        ch_app::ch_engine::Target::new("suffix-to-level-of-all-melee-skills", Some(2)),
    ]);
    out.push((
        "craft-essence-target",
        app.choose_route("fractured-essence-swap"),
    ));
    app.shutdown();

    // The Chaos reroll routes (since 1.0.1), on `ch-engine`'s slot cases
    // (`crates/ch-engine/tests/items/slots/`, constructed): each previews
    // the route that carries the new lines. A non-empty `blocked` is
    // blocked for the craft before the route is chosen.
    let reroll = |dir: &str, text: &str, targets: &[(&str, u32)], route: &str, blocked: &[&str]| {
        let shell = FakeShell::default();
        let app = start(&tmp.path().join(dir), &shell);
        app.grab_text(Some(text));
        let list: Vec<_> = targets
            .iter()
            .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
            .collect();
        app.set_targets(&list);
        if !blocked.is_empty() {
            app.set_craft_blocked(&lines(blocked));
        }
        let view = app.choose_route(route);
        app.shutdown();
        view
    };
    // A fractured target: the annulments name it as staying, the Chaos Orb
    // its average tries, the route its chance and average uses. The fluxes
    // are blocked: with one, the route fluxes the Cold Resistance into the
    // missing Fire one first (since 1.0.2), and this view is the Chaos Orb
    // loop's.
    out.push((
        "craft-reroll-fractured",
        reroll(
            "reroll-fractured",
            &slots_item("reroll-fractured-start"),
            &[
                ("prefix-to-maximum-mana", 4),
                ("suffix-to-fire-resistance", 4),
            ],
            "chaos-reroll",
            &FLUXES,
        ),
    ));
    // No fractured modifier: both reroll routes, the recommendation, and on
    // the annul-down route the removal that may take a target.
    out.push((
        "craft-reroll-choice",
        reroll(
            "reroll-choice",
            &slots_item("rare-no-target"),
            &[
                ("prefix-increased-flask-mana-recovery-rate", 5),
                ("prefix-to-armour", 4),
                ("prefix-to-maximum-life", 4),
            ],
            "chaos-reroll",
            &[],
        ),
    ));
    // A split removal: the annulment may take the lower Mana Regeneration
    // Rate (Essence of Hysteria next) or leave it (the Chaos Orb next).
    out.push((
        "craft-reroll-split",
        reroll(
            "reroll-split",
            &slots_item("reroll-safe-swap"),
            &[
                ("prefix-to-maximum-mana", 4),
                ("suffix-increased-mana-regeneration-rate", 2),
            ],
            "chaos-reroll",
            &[],
        ),
    ));
    // Essence of Hysteria refused while a Mana Regeneration Rate of its
    // family is on the ring: the route's first step says it was taken
    // instead, and why.
    out.push((
        "craft-swap-refused",
        reroll(
            "swap-refused",
            &conflicts_item("ring-regen-t4"),
            &[
                ("prefix-to-maximum-mana", 5),
                ("suffix-to-cold-resistance", 5),
                ("suffix-increased-mana-regeneration-rate", 2),
            ],
            "fractured-essence-swap",
            &[],
        ),
    ));

    let shell = FakeShell::default();
    let app = start(&tmp.path().join("refused"), &shell);
    let corrupted = format!("{}\n--------\nCorrupted", ring("01-start").trim_end());
    out.push(("craft-refused", app.grab_text(Some(&corrupted))));
    app.shutdown();

    // Guiding: one hit taken; a miss; an unexpected change; done.
    let guided = |dir: &str, files: &[&str]| {
        let app = planned(dir);
        app.accept_craft();
        let mut view = app.get_view();
        for file in files {
            view = app.grab_text(Some(&ring(file)));
        }
        app.shutdown();
        view
    };
    out.push(("craft-guiding", guided("guiding", &["02-chaos-fire"])));
    out.push(("craft-miss", guided("miss", &["06-chaos-below-floor"])));
    out.push(("craft-replan", guided("replan", &["03-whittle-cold"])));
    out.push((
        "craft-done",
        guided(
            "done",
            &[
                "02-chaos-fire",
                "03-whittle-cold",
                "04-desecrated",
                "05-revealed-lightning",
            ],
        ),
    ));
    // A better route while guiding (since 1.0.2): the quiver's slam on the
    // Chaos reroll landed Accuracy, the harder of its two aims, and a route
    // from the quiver now is more likely than finishing the reroll. One omen
    // is blocked: with it the reroll swaps rather than slams there.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("better-route"), &shell);
    app.grab_text(Some(&better_route_quiver()));
    let list: Vec<_> = BETTER_ROUTE_TARGETS
        .iter()
        .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
        .collect();
    app.set_targets(&list);
    app.set_craft_blocked(&lines(&NO_SAFE_SWAP));
    app.choose_route("chaos-reroll");
    app.accept_craft();
    out.push((
        "craft-better-route",
        app.grab_text(Some(&better_route_quiver_after())),
    ));
    app.shutdown();

    // A mark on a missed modifier (since 1.0.4, `tests/marks.rs`'s ring):
    // the reveal of its last target missed, and the offer to turn the miss
    // into a Forgemark; the offer taken, its step the current one; and a
    // ring whose only target it holds, a Bloodmark left to finish.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("marks"), &shell);
    app.grab_text(Some(&mark_ring("before")));
    let list: Vec<_> = MARK_TARGETS
        .iter()
        .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, *floor))
        .collect();
    app.set_targets(&list);
    app.choose_route(MARK_ROUTE);
    app.accept_craft();
    out.push(("craft-mark-offer", app.grab_text(Some(&mark_ring("missed")))));
    out.push(("craft-mark-step", app.switch_route(MARK_ROUTE)));
    app.end_craft();
    app.grab_text(Some(&mark_ring("marked")));
    app.set_targets(&list[..1]);
    app.choose_route(MARK_ROUTE);
    out.push(("craft-forge", app.accept_craft()));
    app.shutdown();

    // The last resort (since 1.0.5, `tests/marks.rs`'s ring): two slams
    // filled the prefixes with a target still missing, and the offer to
    // gamble the unwanted one; the offer taken; and the Forgemark on the
    // ring, the forge the target waits for next.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("last-resort"), &shell);
    app.grab_text(Some(&last_resort_ring("before")));
    let list: Vec<_> = LAST_RESORT_TARGETS
        .iter()
        .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
        .collect();
    app.set_targets(&list);
    app.choose_route(MARK_ROUTE);
    app.accept_craft();
    out.push(("craft-last-resort-offer", app.grab_text(Some(&last_resort_ring("full")))));
    out.push(("craft-last-resort-step", app.switch_route(MARK_ROUTE)));
    out.push(("craft-forge-awaited", app.grab_text(Some(&last_resort_ring("marked")))));
    app.shutdown();

    // A Bloodforged modifier chosen as a target (since 1.0.5): the picker's
    // group, its chance unknown, the route that marks last.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("bloodforged"), &shell);
    app.grab_text(Some(&bloodforged_amulet()));
    out.push((
        "craft-bloodforged-target",
        app.set_targets(&[
            ch_app::ch_engine::Target::new("prefix-to-maximum-mana", Some(6)),
            ch_app::ch_engine::Target::new("bloodforged-suffix-grants-skill-unleash", None),
        ]),
    ));
    app.shutdown();

    // An item with a mark in a wording the item reader does not know (since
    // 1.0.5; the word is made up): refused, the line named.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("unknown-mark"), &shell);
    out.push(("grab-unknown-mark", app.grab_text(Some(&mark_ring("unknown")))));
    app.shutdown();

    // The owner's 2P/1S belt on the state-ordered `close-a-side`: planned
    // (the suffix side closed first, with Greater and Dextral Exaltation);
    // then started, the suffix side closed and the slam on the open prefix
    // side missed: on `remove`, the engine's annulment kept to the prefix
    // side (mana, a target, is the lowest, so a whittle would take it).
    // Omen of Sinistral Necromancy is blocked for the craft, so the last
    // prefix is slammed rather than desecrated (each planned step's
    // Fallback line says so): the close and the clean-up are these views'
    // subject.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("close-side"), &shell);
    app.grab_text(Some(&belt("belt-2p1s")));
    app.set_targets(&belt_targets());
    app.set_craft_blocked(&lines(&["omen-of-sinistral-necromancy"]));
    out.push(("craft-close-side", app.choose_route(CLOSE)));
    app.accept_craft();
    app.grab_text(Some(&belt("belt-closed")));
    out.push((
        "craft-miss-clean",
        app.grab_text(Some(&belt("belt-slam-miss"))),
    ));
    app.shutdown();
    // The same belt planned with nothing blocked: Armour, the last target
    // missing on a rare with no desecrated modifier, is desecrated on the
    // prefix side and revealed (issue #32).
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("last-desecration"), &shell);
    app.grab_text(Some(&belt("belt-2p1s")));
    app.set_targets(&belt_targets());
    out.push(("craft-last-desecration", app.choose_route(CLOSE)));
    app.shutdown();
    // The belt's prefix side full: Life and Mana on it, Armour chosen
    // beyond them; every other prefix choice is disabled with the reason.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("side-full"), &shell);
    app.grab_text(Some(&belt("belt-2p1s")));
    out.push(("craft-side-full", app.set_targets(&belt_targets())));
    app.shutdown();

    // The overlay: guiding after one hit, the game's window in front (shown)
    // or not (hidden), the watch ticked once by hand.
    let overlay = |dir: &str, window| {
        let shell = FakeShell::default();
        let screen = FakeScreen::default();
        screen.set(window);
        let app = start_with_screen(&tmp.path().join(dir), &shell, &screen, true);
        app.grab_text(Some(&ring("01-start")));
        app.set_targets(&ring_targets());
        app.choose_route(WHITTLE);
        app.accept_craft();
        app.grab_text(Some(&ring("02-chaos-fire")));
        app.tick_watch();
        let view = app.get_view();
        app.shutdown();
        view
    };
    out.push(("overlay-active", overlay("overlay", in_front(CLIENT))));
    out.push((
        "overlay-not-in-front",
        overlay("not-in-front", Ok(GameWindow::NotInFront)),
    ));

    // The screen watch: guiding from the ring's start with the game in
    // front, the settings patched first, then `reads` ticks by hand, 400 ms
    // apart on the watch's clock.
    let watching = |dir: &str, screen: &FakeScreen, settings: Option<Value>, reads: usize| {
        let shell = FakeShell::default();
        let (app, ms) = start_watching(&tmp.path().join(dir), &shell, screen);
        if let Some(patch) = settings {
            app.update_settings(&patch).unwrap();
        }
        app.grab_text(Some(&ring("01-start")));
        app.set_targets(&ring_targets());
        app.choose_route(WHITTLE);
        app.accept_craft();
        for _ in 0..reads {
            app.tick_watch();
            ms.fetch_add(400, Ordering::SeqCst);
        }
        let view = app.get_view();
        app.shutdown();
        view
    };
    let screen = FakeScreen::in_front();
    out.push(("craft-watching", watching("watching", &screen, None, 1)));
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    out.push(("craft-screen-hit", watching("screen-hit", &screen, None, 2)));
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("03-whittle-cold")));
    out.push((
        "craft-screen-unexpected",
        watching("screen-unexpected", &screen, None, 2),
    ));
    let screen = FakeScreen::in_front();
    out.push((
        "craft-watch-off",
        watching(
            "watch-off",
            &screen,
            Some(json!({ "screen_watch": false })),
            1,
        ),
    ));
    let screen = FakeScreen::in_front();
    screen.rec().ocr = Ok(OcrReadiness::NoEnglish);
    out.push((
        "craft-watch-unavailable",
        watching("watch-unavailable", &screen, None, 1),
    ));

    // The trade panel opened over the planning ring craft fills from it
    // (since 1.0.2): its class, base type and targets at their floors, the
    // craft's targets a list of their own.
    let app = planned("trade-from-craft");
    out.push((
        "trade-from-craft",
        app.set_trade_search(&TradeSelection {
            open: true,
            ..TradeSelection::default()
        }),
    ));
    app.shutdown();
    // The other panel states, over the same craft: opened (and so filled)
    // first, then each selection as the page sends it.
    let trade = |dir: &str, steps: &[TradeSelection]| {
        let app = planned(dir);
        app.set_trade_search(&TradeSelection {
            open: true,
            ..TradeSelection::default()
        });
        let mut view = app.get_view();
        for sel in steps {
            view = app.set_trade_search(sel);
        }
        (app, view)
    };
    let (app, view) = trade(
        "trade-empty",
        &[TradeSelection {
            open: true,
            ..TradeSelection::default()
        }],
    );
    out.push(("trade-empty", view));
    app.shutdown();
    let picking = trade_selection(
        "Rings",
        "Sapphire Ring",
        Some(75),
        &["prefix-to-maximum-life", "suffix-to-fire-resistance"],
    );
    let (app, view) = trade("trade-picking", &picking);
    out.push(("trade-picking", view));
    // A base the class does not have: refused, the selection kept.
    let mut wrong = picking[2].clone();
    wrong.bases = vec!["Iron Mitts".to_string()];
    out.push(("trade-refused", app.set_trade_search(&wrong)));
    app.shutdown();
    let (app, view) = trade(
        "trade-one-side",
        &trade_selection(
            "Rings",
            "Sapphire Ring",
            Some(75),
            &["suffix-to-fire-resistance", "suffix-to-cold-resistance"],
        ),
    );
    out.push(("trade-one-side", view));
    app.shutdown();
    // A jewel: no spawn weights, so every weight is the default.
    let jewel = trade_selection("Jewels", "Sapphire", None, &[]);
    let (app, view) = trade("trade-default-weight", &jewel);
    let first = |rows: &[ch_app::TradeModView]| rows[0].mod_id.clone();
    let mut sel = jewel[2].clone();
    sel.picks = [first(&view.trade.prefixes), first(&view.trade.suffixes)]
        .iter()
        .map(|id| TradePickChoice {
            mod_id: id.clone(),
            floor: None,
        })
        .collect();
    out.push(("trade-default-weight", app.set_trade_search(&sel)));
    app.shutdown();
    // A floor picked with the item level blank: the view suggests the level
    // the floor tier needs, and the search uses it.
    let mut floor = trade_selection(
        "Boots",
        "Bangled Sandals",
        None,
        &["prefix-increased-movement-speed"],
    );
    floor[2].picks[0].floor = Some(2);
    let (app, view) = trade("trade-floor", &floor);
    out.push(("trade-floor", view));
    app.shutdown();
    // The fractured search (since 1.0.1): a jewel base, its first prefix
    // picked fractured; the one suffix the site lists no fractured stat for
    // stays in the list with its reason, for the page to disable.
    let (app, view) = trade("trade-fractured", &jewel);
    let mut sel = jewel[2].clone();
    sel.search_for = TradeSearchFor::Fractured;
    sel.picks = vec![TradePickChoice {
        mod_id: first(&view.trade.prefixes),
        floor: None,
    }];
    out.push(("trade-fractured", app.set_trade_search(&sel)));
    app.shutdown();
    // The panel opened over a craft planned on an item nobody holds: its
    // targets, in the search for a base to finish it. The four have no route
    // from every magic base with one of them, so rare ones are asked for.
    let shell = FakeShell::default();
    let app = start(&tmp.path().join("trade-craft-start"), &shell);
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    let four: Vec<_> = [
        "prefix-to-maximum-life",
        "prefix-adds-to-physical-damage-to-attacks",
        "suffix-to-chaos-resistance",
        "suffix-to-fire-resistance",
    ]
    .iter()
    .map(|id| ch_app::ch_engine::Target::new(*id, Some(3)))
    .collect();
    app.set_targets(&four);
    out.push((
        "trade-craft-start",
        app.set_trade_search(&TradeSelection {
            open: true,
            ..TradeSelection::default()
        }),
    ));
    app.shutdown();
    // Several base types: a link for each, but for the one that cannot roll
    // a pick.
    let mut several = trade_selection(
        "Gloves",
        "Ancient Mitts",
        None,
        &["prefix-to-maximum-life", "prefix-increased-armour"],
    );
    for sel in &mut several[1..] {
        sel.bases = ["Ancient Mitts", "Bolstered Mitts", "Barbed Bracers"]
            .map(str::to_string)
            .to_vec();
    }
    let (app, view) = trade("trade-several-bases", &several);
    out.push(("trade-several-bases", view));
    app.shutdown();
    // Any base type: one link by the class, the kinds to skip named; then
    // two picks no kind can take together.
    let any = |picks: &[&str]| {
        let mut sels = trade_selection("Gloves", "", None, picks);
        for sel in &mut sels[1..] {
            sel.bases.clear();
            sel.any_base = true;
        }
        sels
    };
    let (app, view) = trade(
        "trade-any-base",
        &any(&["prefix-to-maximum-life", "prefix-increased-armour"]),
    );
    out.push(("trade-any-base", view));
    app.shutdown();
    let (app, view) = trade(
        "trade-any-none-fits",
        &any(&["prefix-increased-armour", "prefix-increased-evasion-rating"]),
    );
    out.push(("trade-any-none-fits", view));
    app.shutdown();

    // The prices with *Show average cost* on: being asked for (the request
    // held in flight), read, and none (the request failed).
    let shell = FakeShell::default();
    shell.answer_feed(Ok(cost_answer()));
    shell.hold_feed(true);
    let app = cost_app(&tmp.path().join("prices-asking"), &shell);
    out.push(("prices-asking", app.get_view()));
    shell.hold_feed(false);
    app.shutdown();
    let shell = FakeShell::default();
    shell.answer_feed(Ok(cost_answer()));
    let app = cost_app(&tmp.path().join("prices-ready"), &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state == PricesState::Ready)
    });
    out.push(("prices-ready", app.get_view()));
    app.shutdown();
    let shell = FakeShell::default();
    shell.answer_feed(Err("the request timed out".to_string()));
    let app = cost_app(&tmp.path().join("prices-none"), &shell);
    wait_until("no prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state == PricesState::None)
    });
    out.push(("prices-none", app.get_view()));
    app.shutdown();

    // The average cost (`crafting-helper-1-0-cost`), with the switch on:
    // each from an app of its own whose open read `answer`, planning
    // `text` with `targets` on `route`; `costed_blocked` blocks a non-empty
    // `blocked` for the craft before the route is chosen.
    let costed_blocked = |dir: &str,
                          answer: ch_app::Answer,
                          text: &str,
                          targets: &[(&str, u32)],
                          route: &str,
                          blocked: &[&str]| {
        let shell = FakeShell::default();
        shell.answer_feed(Ok(answer));
        let app = cost_app(&tmp.path().join(dir), &shell);
        wait_until("the prices", || {
            app.get_view()
                .prices
                .is_some_and(|p| p.state != PricesState::Asking)
        });
        app.grab_text(Some(text));
        let list: Vec<_> = targets
            .iter()
            .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
            .collect();
        app.set_targets(&list);
        if !blocked.is_empty() {
            app.set_craft_blocked(&lines(blocked));
        }
        app.choose_route(route);
        app
    };
    let costed =
        |dir: &str, answer: ch_app::Answer, text: &str, targets: &[(&str, u32)], route: &str| {
            costed_blocked(dir, answer, text, targets, route, &[])
        };
    let no_target = slots_item("rare-no-target");
    let reroll_targets = [
        ("prefix-increased-flask-mana-recovery-rate", 5),
        ("prefix-to-armour", 4),
        ("prefix-to-maximum-life", 4),
    ];
    let priced = || cost_hour(&[], &[]);
    // A fully priced route that always finishes: its cost per attempt,
    // each step's, and one thinly traded currency marked. The fluxes are
    // blocked, as in `craft-reroll-fractured`: this view prices the Chaos
    // Orb loop.
    let app = costed_blocked(
        "cost-priced",
        cost_hour(&[], &["perfect-chaos-orb"]),
        &slots_item("reroll-fractured-start"),
        &[
            ("prefix-to-maximum-mana", 4),
            ("suffix-to-fire-resistance", 4),
        ],
        "chaos-reroll",
        &FLUXES,
    );
    out.push(("cost-priced", app.get_view()));
    app.shutdown();
    // Both reroll routes priced: compared by cost, the base not counted.
    let app = costed(
        "cost-compared",
        priced(),
        &no_target,
        &reroll_targets,
        "chaos-reroll",
    );
    out.push(("cost-compared", app.get_view()));
    app.shutdown();
    // A base price typed: counted once per finished item, in the
    // comparison too.
    let app = costed(
        "cost-base-price",
        priced(),
        &no_target,
        &reroll_targets,
        "chaos-reroll-fracture-first",
    );
    out.push(("cost-base-price", app.set_base_price(Some(5.0))));
    app.shutdown();
    // A partial total: an omen with no price and a step with unknown odds.
    // The Divine Orb had no market either, so the amount leaves it out and
    // the detail says why.
    let mut relaxed: Vec<(&str, u32)> = RING_TARGETS.iter().map(|id| (*id, 2)).collect();
    relaxed[0].1 = 3;
    let app = costed(
        "cost-partial",
        cost_hour(&["omen-of-abyssal-echoes", "divine-orb"], &[]),
        &relax_belt(),
        &relaxed,
        "essence-desecrate-double-slam",
    );
    out.push(("cost-partial", app.get_view()));
    app.shutdown();
    // The league traded nothing in the hour: no prices, no cost, and the
    // line says so.
    let app = costed(
        "cost-no-trades",
        feed_answer(vec![market("Standard", CHAOS, EXALTED, 10, 50)]),
        &no_target,
        &reroll_targets,
        "chaos-reroll-fracture-first",
    );
    out.push(("cost-no-trades", app.get_view()));
    app.shutdown();
    // The Settings league changed after the prices were read: the costs
    // stay the old league's, and the stamp says so.
    let app = costed(
        "cost-old-league",
        priced(),
        &no_target,
        &reroll_targets,
        "chaos-reroll-fracture-first",
    );
    app.update_settings(&json!({ "trade_league": "Standard" }))
        .unwrap();
    out.push(("cost-old-league", app.get_view()));
    app.shutdown();
    // The cost from a base with a target already fractured (since 1.0.2):
    // the hardest target first, the others under it, each one carried
    // amount.
    let app = costed(
        "cost-fractured-base",
        priced(),
        &no_target,
        &reroll_targets,
        "chaos-reroll-fracture-first",
    );
    out.push(("cost-fractured-base", app.get_view()));
    app.shutdown();
    // A better route while guiding (since 1.0.2), with the cost on: the
    // quiver's slam on the Chaos reroll landed Accuracy, the harder of its
    // two aims; each column with its cost, the base price left out.
    let app = costed(
        "cost-better-route",
        priced(),
        &better_route_quiver(),
        &BETTER_ROUTE_TARGETS,
        "chaos-reroll",
    );
    app.set_craft_blocked(&lines(&NO_SAFE_SWAP));
    app.accept_craft();
    out.push((
        "cost-better-route",
        app.grab_text(Some(&better_route_quiver_after())),
    ));
    app.shutdown();
    // The same with a fracture column (since 1.0.2): the boots' slam on the
    // Chaos reroll landed Fire Resistance, a target the Fracturing Orb can
    // pick on them now, and fracturing first is cheaper per finished item
    // than finishing the reroll (`tests/better_route.rs`
    // `a_cheaper_fracture_is_proposed_with_its_gamble`).
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced()));
    let app = cost_app(&tmp.path().join("cost-better-route-fracture"), &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state != PricesState::Asking)
    });
    app.grab_text(Some(&fracture_boots_before()));
    app.set_targets(&fracture_boots_targets());
    app.choose_route("chaos-reroll");
    app.accept_craft();
    out.push((
        "cost-better-route-fracture",
        app.grab_text(Some(&fracture_boots_after())),
    ));
    app.shutdown();
    // A step whose miss ends the attempt (since 1.0.2): the boots guided on
    // fracturing first, whose Chaos Orb took Life and added Cold
    // Resistance. Finishing means the Fracturing Orb on boots that still
    // hold Dexterity, a non-target whose fracture leaves the suffix targets
    // no room, so the current column's chance is below certain and its two
    // cost lines differ (`tests/better_route.rs`
    // `a_fracture_that_can_miss_onto_a_non_target_never_always_finishes`).
    let shell = FakeShell::default();
    shell.answer_feed(Ok(priced()));
    let app = cost_app(&tmp.path().join("cost-better-route-destructive"), &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state != PricesState::Asking)
    });
    app.grab_text(Some(&destructive_boots_before()));
    app.set_targets(&destructive_boots_targets());
    app.choose_route("chaos-reroll-fracture-first");
    app.accept_craft();
    out.push((
        "cost-better-route-destructive",
        app.grab_text(Some(&destructive_boots_after())),
    ));
    app.shutdown();
    out
}

/// The boots `cost-better-route-fracture` guides the Chaos reroll on after
/// its slam: `ch-engine`'s `fracture/boots-five.txt` (constructed), Movement
/// Speed T2 and Life T3; Fire, Cold Resistance and Dexterity T3.
fn fracture_boots_after() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/fracture/boots-five.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The boots before the slam: Fire Resistance not yet on them.
fn fracture_boots_before() -> String {
    without_mod(&fracture_boots_after(), "to Fire Resistance")
}

/// Each modifier on the boots after at its tier, then increased Evasion
/// Rating as high as possible, missing (as `tests/better_route.rs`'s boots).
fn fracture_boots_targets() -> Vec<ch_app::ch_engine::Target> {
    let item = ch_app::ch_item::parse(&fracture_boots_after()).unwrap();
    let mut list: Vec<_> = ch_app::ch_data::join(&item)
        .mods
        .iter()
        .filter(|m| !m.fractured && !m.desecrated && !m.unrevealed)
        .filter_map(|m| {
            m.matched()
                .map(|x| ch_app::ch_engine::Target::new(x.mod_id.as_str(), Some(x.tier)))
        })
        .collect();
    list.push(ch_app::ch_engine::Target::flexible(
        "prefix-increased-evasion-rating",
    ));
    list
}

/// The boots `cost-better-route-destructive` guides fracturing first on:
/// `ch-engine`'s `fracture/boots-four.txt` (constructed), Movement Speed T2
/// and Life T3; Fire Resistance and Dexterity T3.
fn destructive_boots_before() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/fracture/boots-four.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The boots after its Chaos Orb took Life and added Cold Resistance (its
/// two lines as `boots-five.txt` has them): Dexterity the one non-target.
fn destructive_boots_after() -> String {
    let five = fracture_boots_after();
    let rows: Vec<&str> = five.lines().collect();
    let at = rows.iter().position(|r| r.contains("to Cold Resistance")).unwrap();
    format!(
        "{}{}\n{}\n",
        without_mod(&destructive_boots_before(), "to maximum Life"),
        rows[at - 1],
        rows[at]
    )
}

/// Movement Speed and Fire Resistance at their tiers, and increased Evasion
/// Rating, maximum Mana, Cold and Lightning Resistance as high as possible:
/// three targets a side (as `tests/better_route.rs`'s six).
fn destructive_boots_targets() -> Vec<ch_app::ch_engine::Target> {
    use ch_app::ch_engine::Target;
    vec![
        Target::new("prefix-increased-movement-speed", Some(2)),
        Target::flexible("prefix-increased-evasion-rating"),
        Target::flexible("prefix-to-maximum-mana"),
        Target::new("suffix-to-fire-resistance", Some(3)),
        Target::flexible("suffix-to-cold-resistance"),
        Target::flexible("suffix-to-lightning-resistance"),
    ]
}

/// Blocked for the quiver's craft: since 1.0.7 the Chaos reroll would use
/// Essence of Hysteria with this omen there, in place of the slam that lands
/// Accuracy (`tests/better_route.rs`).
const NO_SAFE_SWAP: [&str; 1] = ["omen-of-sinistral-crystallisation"];

/// The quiver the better-route views guide the Chaos reroll on
/// (`tests/items/quiver-better-route.txt`, constructed): `ch-engine`'s
/// `essence-swap/quiver-swap.txt` without its Accuracy.
fn better_route_quiver() -> String {
    belt("quiver-better-route")
}

/// The quiver after the Chaos reroll's slam landed Accuracy: `ch-engine`'s
/// `essence-swap/quiver-swap.txt` (constructed).
fn better_route_quiver_after() -> String {
    let path = app_root().join("crates/ch-engine/tests/items/essence-swap/quiver-swap.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The quiver's targets: Accuracy T4, Damage with Bow Skills T6 (missing),
/// Attack Speed T2 and Dexterity T3.
const BETTER_ROUTE_TARGETS: [(&str, u32); 4] = [
    ("prefix-to-accuracy-rating", 4),
    ("prefix-increased-damage-with-bow-skills", 6),
    ("suffix-increased-attack-speed", 2),
    ("suffix-to-dexterity", 3),
];

/// `s` is a percent as the short forms write it: `~<n>%` or `~<n.n>%`.
fn is_percent(s: &str) -> bool {
    s.strip_prefix('~')
        .and_then(|p| p.strip_suffix('%'))
        .is_some_and(|n| {
            let (whole, frac) = n.split_once('.').unwrap_or((n, "0"));
            !whole.is_empty()
                && whole.chars().all(|c| c.is_ascii_digit())
                && frac.len() == 1
                && frac.chars().all(|c| c.is_ascii_digit())
        })
}

/// The step odds' short form: `[takes a target N in M; ](~N% | ~N.N% |
/// under 1% | certain | no chance | odds unknown)[, on average N tries]`.
fn is_short_odds(s: &str) -> bool {
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let number = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',');
    let mut rest = s;
    if let Some(r) = rest.strip_prefix("takes a target ") {
        let Some((risk, after)) = r.split_once("; ") else {
            return false;
        };
        let Some((n, m)) = risk.split_once(" in ") else {
            return false;
        };
        if !digits(n) || !digits(m) {
            return false;
        }
        rest = after;
    }
    if let Some((odds, tries)) = rest.split_once(", on average ") {
        let ok = tries.strip_suffix(" tries").is_some_and(number);
        if !ok {
            return false;
        }
        rest = odds;
    }
    is_percent(rest) || ["under 1%", "certain", "no chance", "odds unknown"].contains(&rest)
}

/// The marks views' route and targets, the first one held by every ring.
const MARK_ROUTE: &str = "rare-clean-then-slam";
const MARK_TARGETS: [(&str, Option<u32>); 4] = [
    ("prefix-to-maximum-mana", Some(5)),
    ("prefix-to-maximum-life", Some(4)),
    ("suffix-to-fire-resistance", Some(5)),
    ("desecrated-suffix-increased-skill-speed", None),
];

/// The marks views' ring, constructed as `tests/marks.rs`'s: `before` the
/// reveal, the reveal `missed`, or `marked` with its Bloodmark in the
/// measured form.
fn mark_ring(state: &str) -> String {
    let last = match state {
        "before" => "{ Unrevealed Desecrated Suffix Modifier }\n",
        "missed" => "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n",
        "marked" => "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n",
        "unknown" => "{ Suffix Modifier \"\" (Tier: 1) }\nGrand Forgemark — Unscalable Value\n",
        other => panic!("no ring `{other}`"),
    };
    format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: 76\n--------\n\
         {{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }}\n+95(90-104) to maximum Mana\n\
         {{ Prefix Modifier \"Rapturous\" (Tier: 3) — Life }}\n+90(85-99) to maximum Life\n\
         {{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }}\n+23(21-25)% to Fire Resistance\n{last}"
    )
}

/// The last-resort views' targets, `tests/marks.rs`'s.
const LAST_RESORT_TARGETS: [(&str, u32); 4] = [
    ("prefix-to-maximum-mana", 5),
    ("prefix-to-maximum-life", 4),
    ("prefix-to-accuracy-rating", 3),
    ("suffix-to-fire-resistance", 7),
];

/// The last-resort views' ring, constructed as `tests/marks.rs`'s: `before`
/// the slams, the prefixes `full` with one nobody asked for, or that one
/// `marked` (the Perfect Forgemark's wording is assumed).
fn last_resort_ring(state: &str) -> String {
    const LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n";
    let prefixes = match state {
        "before" => String::new(),
        "full" => format!("{{ Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }}\n+150(142-174) to Evasion Rating\n{LIFE}"),
        "marked" => format!("{{ Prefix Modifier \"\" (Tier: 1) }}\nPerfect Forgemark — Unscalable Value\n{LIFE}"),
        other => panic!("no ring `{other}`"),
    };
    format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: 82\n--------\n\
         {{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }}\n+95(90-104) to maximum Mana\n{prefixes}\
         {{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }}\n+13(11-15)% to Fire Resistance\n"
    )
}

/// The Bloodforged view's amulet, `tests/marks.rs`'s: a target it holds and
/// one suffix to mark.
fn bloodforged_amulet() -> String {
    "Item Class: Amulets\nRarity: Rare\nDoom Loop\nJade Amulet\n--------\nItem Level: 82\n--------\n\
     { Prefix Modifier \"Gentian\" (Tier: 6) — Mana }\n+95(90-104) to maximum Mana\n\
     { Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n"
        .to_string()
}

/// Every `odds` key under `v` is the short odds, every `chance` key the
/// route's short chance, or on a last resort a sentence that starts with a
/// short one.
fn short_forms(name: &str, v: &Value) {
    match v {
        Value::Object(map) => {
            for (k, x) in map {
                match (k.as_str(), x) {
                    ("odds", Value::String(s)) => {
                        assert!(is_short_odds(s), "{name}: odds {s:?}")
                    }
                    ("chance", Value::String(s)) if s.contains(" the forge turns it into ") => {
                        let short = s.split_once(" that ").or(s.split_once(" whether "));
                        assert!(short.is_some_and(|(odds, _)| is_short_odds(odds)), "{name}: {s:?}");
                    }
                    ("chance", Value::String(s)) => assert!(
                        is_percent(s)
                            || ["under 1%", "certain", "no chance", "chance unknown"]
                                .contains(&s.as_str()),
                        "{name}: chance {s:?}"
                    ),
                    _ => short_forms(name, x),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|x| short_forms(name, x)),
        _ => {}
    }
}

fn json_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".json"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Compares (or, with `CH_FIXTURES=1`, writes) one folder's files; returns
/// the names whose file differs.
fn compare(dir: &Path, views: &[(&'static str, Value)]) -> Vec<&'static str> {
    if rewrite() {
        fs::create_dir_all(dir).unwrap();
        for (name, value) in views {
            let text = serde_json::to_string_pretty(value).unwrap();
            fs::write(dir.join(format!("{name}.json")), text + "\n").unwrap();
        }
    }
    let mut want: Vec<String> = views.iter().map(|(n, _)| format!("{n}.json")).collect();
    want.sort();
    assert_eq!(
        json_files(dir),
        want,
        "{} holds exactly one file per state",
        dir.display()
    );
    let mut stale = Vec::new();
    for (name, value) in views {
        let path = dir.join(format!("{name}.json"));
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e} (run with CH_FIXTURES=1)", path.display()));
        let on_disk: Value = serde_json::from_str(&text).unwrap();
        if on_disk != *value {
            stale.push(*name);
        }
    }
    stale
}

fn fixture_dir(name: &str) -> PathBuf {
    app_root().join("fixtures").join(name)
}

#[test]
fn fixtures_are_current() {
    let settings = app_settings_views();
    let views = main_views();

    // Each Settings view is the state it is named for, from the synthetic
    // versions, and carries no URL.
    for (name, view) in &settings {
        let (part, state) = match name.strip_prefix("install-") {
            Some(s) => (serde_json::to_value(view.updates.install.state).unwrap(), s),
            None => (
                serde_json::to_value(view.updates.update.state).unwrap(),
                *name,
            ),
        };
        if !matches!(
            *name,
            "hotkey-refused"
                | "blocked-currencies"
                | "overlay-settings"
                | "trade-league"
                | "trade-league-refreshing"
                | "trade-league-refreshed"
                | "trade-league-refresh-refused"
                | "cost-on"
                | "cost-turned-on"
        ) {
            assert_eq!(part, json!(state), "{name}");
        }
        assert_eq!(view.updates.version, RUNNING.to_string());
        let text = serde_json::to_string(view).unwrap();
        assert!(!text.contains("://"), "{name}: {text}");
    }
    let by = |n: &str| &settings.iter().find(|(name, _)| *name == n).unwrap().1;
    assert_eq!(by("available").updates.install.state, InstallState::Ready);
    assert_eq!(
        by("failed").updates.update.newer.as_deref(),
        Some("1.3.0"),
        "failed keeps the newer"
    );
    assert_eq!(by("idle").updates.install.state, InstallState::None);
    let refused = by("hotkey-refused");
    assert_eq!(refused.hotkey, "Ctrl+Alt+X");
    assert_eq!(
        refused.hotkey_status.as_ref().unwrap().kind,
        StatusKind::Error
    );
    assert_eq!(by("blocked-currencies").blocked_currencies.len(), 3);
    assert_eq!(
        by("overlay-settings").overlay_position,
        OverlayPosition::BottomRight
    );
    assert!(!by("overlay-settings").screen_watch);
    assert!(settings
        .iter()
        .filter(|(n, _)| *n != "overlay-settings")
        .all(|(_, v)| v.screen_watch && v.overlay_position == OverlayPosition::TopCenter));
    // The Trade section: the default league and the shipped list everywhere
    // but its own states.
    assert_eq!(
        by("trade-league").trade_league,
        "HC Conquerors of Wraeclast"
    );
    assert_eq!(by("trade-league").trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert!(by("trade-league").trade_league_note.is_none());
    assert!(by("trade-league-refreshing").trade_leagues_refreshing);
    let refused = by("trade-league-refresh-refused");
    assert!(!refused.trade_leagues_refreshing);
    assert_eq!(refused.trade_leagues, SHIPPED_TRADE_LEAGUES);
    assert_eq!(
        refused.trade_league_note.as_ref().unwrap().kind,
        StatusKind::Error
    );
    let refreshed = by("trade-league-refreshed");
    assert!(!refreshed.trade_leagues_refreshing);
    assert_eq!(refreshed.trade_leagues.len(), SHIPPED_TRADE_LEAGUES.len() + 2);
    assert_eq!(
        refreshed.trade_league_note.as_ref().unwrap().text,
        "Refreshed: 3 leagues, 2 of them added from GGG's exchange data."
    );
    for (name, v) in &settings {
        if *name != "trade-league" {
            assert_eq!(v.trade_league, DEFAULT_TRADE_LEAGUE, "{name}");
        }
        if *name != "trade-league-refreshed" {
            assert_eq!(v.trade_leagues, SHIPPED_TRADE_LEAGUES, "{name}");
        }
        if !name.starts_with("trade-league-") {
            assert!(
                !v.trade_leagues_refreshing && v.trade_league_note.is_none(),
                "{name}"
            );
        }
    }

    // The Cost section: off everywhere but its own two states; the note
    // only where the switch was turned on in this run.
    assert!(by("cost-on").show_cost && by("cost-on").show_cost_note.is_none());
    assert!(by("cost-turned-on").show_cost);
    assert_eq!(
        by("cost-turned-on").show_cost_note.as_deref(),
        Some(SHOW_COST_NOTE)
    );
    for (name, v) in &settings {
        if !name.starts_with("cost-") {
            assert!(!v.show_cost && v.show_cost_note.is_none(), "{name}");
        }
    }

    // Each main view shows what it is named for.
    let view = |n: &str| &views.iter().find(|(name, _)| *name == n).unwrap().1;
    // Planning without an item: the two views and the trade panel's over
    // such a craft alone are marked, with a route to see and none to start; the picker holds their base, and is
    // there in every view but a guiding one.
    for (name, v) in &views {
        let imaginary = name.starts_with("craft-imaginary") || *name == "trade-craft-start";
        let planning = v.craft.planning.as_ref();
        assert_eq!(
            planning.is_some_and(|p| p.imaginary.is_some()),
            imaginary,
            "{name}"
        );
        assert_eq!(
            v.craft.plan_base.is_none(),
            v.craft.mode == CraftMode::Guiding,
            "{name}"
        );
        if let Some(pick) = &v.craft.plan_base {
            assert_eq!(pick.base.is_some(), imaginary, "{name}");
        }
    }
    let imagined = view("craft-imaginary").craft.planning.as_ref().unwrap();
    assert!(imagined.targets.is_empty() && imagined.preview.is_none());
    let imagined = view("craft-imaginary-targets");
    let imagined = imagined.craft.planning.as_ref().unwrap();
    assert_eq!(imagined.targets.len(), 3);
    assert!(imagined.preview.as_ref().unwrap().route.is_some());
    assert!(!imagined.can_accept);
    // The prices: in their three states alone; every other view, made
    // with the switch off, carries no field of them.
    for (name, state) in [
        ("prices-asking", PricesState::Asking),
        ("prices-ready", PricesState::Ready),
        ("prices-none", PricesState::None),
    ] {
        assert_eq!(view(name).prices.as_ref().unwrap().state, state, "{name}");
    }
    assert_eq!(
        view("prices-ready").prices.as_ref().unwrap().line,
        "Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17."
    );
    assert_eq!(
        view("prices-none").prices.as_ref().unwrap().line,
        "No prices: the request timed out. They are asked for again the next time the helper opens."
    );
    for (name, v) in &views {
        if !name.starts_with("prices-") && !name.starts_with("cost-") {
            assert!(v.prices.is_none(), "{name}");
            let value = serde_json::to_value(v).unwrap();
            assert!(value.get("prices").is_none(), "{name}");
            // No field of cost in a view made with the switch off.
            let text = value.to_string();
            for field in ["\"cost\"", "\"amounts\"", "\"by_cost\"", "\"base_price\"", "Exalted Orbs"] {
                assert!(!text.contains(field), "{name}: {field}");
            }
        }
    }
    // The average cost, in its six states.
    let route_cost = |n: &str| {
        view(n)
            .craft
            .planning
            .as_ref()
            .and_then(|p| p.preview.as_ref())
            .and_then(|p| p.route.as_ref())
            .and_then(|r| r.cost.clone())
    };
    let recommendation = |n: &str| {
        view(n)
            .craft
            .planning
            .as_ref()
            .and_then(|p| p.preview.as_ref())
            .and_then(|p| p.recommendation.clone())
            .unwrap()
    };
    let priced = route_cost("cost-priced").unwrap();
    assert!(
        priced.complete
            && priced.basis.as_deref() == Some("per attempt")
            && priced.text.ends_with(" per attempt"),
        "{}",
        priced.text
    );
    assert!(!priced.amounts.is_empty());
    assert!(!priced.breakdown.is_empty());
    assert_eq!(
        priced.thin.as_deref(),
        Some("Thinly traded in the hour: Perfect Chaos Orb (4 traded).")
    );
    let compared = route_cost("cost-compared").unwrap();
    assert!(compared.complete);
    let rec = recommendation("cost-compared");
    assert!(
        rec.by_cost && rec.text.contains("the base not counted"),
        "{}",
        rec.text
    );
    let based = route_cost("cost-base-price").unwrap();
    assert_eq!(
        based.detail[0],
        "The base at 5 Exalted Orbs is counted once per attempt."
    );
    assert!(based.text.ends_with(" per finished item"), "{}", based.text);
    assert_eq!(based.breakdown.last().unwrap().name, "The base");
    assert_eq!(
        view("cost-base-price")
            .craft
            .planning
            .as_ref()
            .unwrap()
            .base_price
            .as_deref(),
        Some("5")
    );
    assert!(recommendation("cost-base-price")
        .text
        .contains("the base at 5 Exalted Orbs counted in both"));
    let partial = route_cost("cost-partial").unwrap();
    assert!(!partial.complete && partial.at_least);
    assert!(partial.text.starts_with("at least "), "{}", partial.text);
    assert!(
        partial.detail.iter().any(|d| d == "Not counting 1.1 Omen of Abyssal Echoes (no price) and everything from step 4 (odds unknown)."),
        "{:?}",
        partial.detail
    );
    assert!(
        partial.detail.iter().any(|d| d.starts_with("No Divine Orb amount: ")),
        "{:?}",
        partial.detail
    );
    assert!(partial.amounts.iter().all(|a| a.unit != "Divine"), "{}", partial.text);
    assert_eq!(route_cost("cost-no-trades"), None);
    assert_eq!(
        view("cost-no-trades").prices.as_ref().unwrap().state,
        PricesState::NoTrades
    );
    assert!(view("cost-no-trades")
        .prices
        .as_ref()
        .unwrap()
        .line
        .starts_with("No prices: "));
    let old = view("cost-old-league").prices.as_ref().unwrap();
    assert!(
        old.league_changed
            && old
                .line
                .contains("(prices from Conquerors of Wraeclast; the next open asks for Standard)")
    );
    // The old league's prices still give the costs.
    let kept = route_cost("cost-old-league").unwrap();
    assert!(
        kept.complete && kept.detail[0] == "The base is not counted.",
        "{:?}",
        kept.detail
    );
    // The fractured-base note: the hardest target first, the others under
    // it, each one carried amount; the words of what it leaves out.
    let note = view("cost-fractured-base")
        .craft
        .planning
        .as_ref()
        .and_then(|p| p.preview.as_ref())
        .and_then(|p| p.fractured_base.clone())
        .expect("the fractured-base note");
    let head = note.headline.as_ref().unwrap();
    assert!(head.text.starts_with("From a base with "), "{}", head.text);
    assert_eq!(note.others.len(), 2);
    for e in note.headline.iter().chain(&note.others) {
        assert!(
            e.result == "no route" || e.result.ends_with(" per finished item") || e.result.ends_with(" per attempt"),
            "{}",
            e.result
        );
    }
    assert_eq!(note.note, ch_app::craft::FRACTURED_BASE_NOTE);
    assert!(view("empty").grab.is_none() && view("empty").status.is_none());
    assert!(view("grabbed-item").grab.as_ref().unwrap().looks_like_item);
    assert!(
        !view("grabbed-not-item")
            .grab
            .as_ref()
            .unwrap()
            .looks_like_item
    );
    assert_eq!(view("grab-refused").grab, view("grabbed-item").grab);
    assert_eq!(
        view("grab-refused").status.as_ref().unwrap().kind,
        StatusKind::Error
    );
    assert_eq!(
        view("hotkey-taken").status.as_ref().unwrap().kind,
        StatusKind::Error
    );
    // The overlay shows in the views with the game in front: the active
    // overlay and the screen watch's.
    const IN_FRONT: [&str; 6] = [
        "overlay-active",
        "craft-watching",
        "craft-screen-hit",
        "craft-screen-unexpected",
        "craft-watch-off",
        "craft-watch-unavailable",
    ];
    for (name, v) in &views {
        assert_eq!(v.overlay.visible, IN_FRONT.contains(name), "{name}");
    }
    // Both overlay views guide; only the game in front shows it. Every
    // guiding view carries the overlay's content, and no other does.
    for n in ["overlay-active", "overlay-not-in-front"] {
        assert_eq!(view(n).craft.mode, CraftMode::Guiding, "{n}");
        let guide = view(n).overlay.guide.as_ref().unwrap();
        assert_eq!(guide.last.as_ref().unwrap().result, OutcomeWord::Hit);
    }
    for (name, v) in &views {
        assert_eq!(
            v.overlay.guide.is_some(),
            v.craft.mode == CraftMode::Guiding,
            "{name}"
        );
    }

    // The three views of a missed modifier's mark: the offer alone in the
    // first, the step taken from it, the forge step with its warning and
    // outcome; the last resort's three the same.
    let guide = |n: &str| view(n).craft.guiding.as_ref().unwrap();
    let current = |n: &str| &guide(n).step.as_ref().unwrap().step;
    assert!(guide("craft-mark-offer").mark_offer.is_some());
    assert_eq!(current("craft-mark-step").id, "mark-missed");
    let forge = current("craft-forge").forge.as_ref().unwrap();
    assert!(forge.outcomes.len() == 1 && forge.outcomes[0].contains("odds unknown"), "{forge:?}");
    let with = |part: &str| -> Vec<&str> {
        views
            .iter()
            .filter(|(_, v)| serde_json::to_string(v).unwrap().contains(part))
            .map(|(name, _)| *name)
            .collect()
    };
    assert_eq!(with("\"mark_offer\""), ["craft-mark-offer"]);
    // The belt's missed slam filled its open side with a modifier whose
    // removal may take a target, so it is offered one too.
    assert_eq!(with("\"last_resort_offer\""), ["craft-last-resort-offer", "craft-miss-clean"]);
    // The Bloodforged route marks, and ends at the forge, as well.
    assert_eq!(with("\"forge\":{"), ["craft-forge", "craft-forge-awaited", "craft-bloodforged-target"]);
    assert_eq!(with("\"mark_warning\""), ["craft-mark-step", "craft-last-resort-step", "craft-bloodforged-target"]);
    assert!(guide("craft-last-resort-offer").last_resort_offer.is_some());
    let gamble = current("craft-last-resort-step");
    assert_eq!(gamble.id, "mark-last-resort");
    assert!(gamble.last_resort.as_ref().unwrap().chance.starts_with('~'));
    let awaited = current("craft-forge-awaited");
    assert_eq!((awaited.id.as_str(), awaited.targets.len()), ("forge", 1));
    assert!(awaited.odds.as_deref().is_some_and(|o| o.starts_with('~')), "{awaited:?}");
    let bloodforged = view("craft-bloodforged-target").craft.planning.as_ref().unwrap();
    assert_eq!(bloodforged.targets[1].odds.as_deref(), Some("odds unknown"));
    assert_eq!(bloodforged.choices.bloodforged.as_ref().unwrap().choices.len(), 9);
    assert_eq!(view("grab-unknown-mark").craft.mode, CraftMode::Refused);

    // Each craft view is the mode and state it is named for.
    assert_eq!(view("empty").craft.mode, CraftMode::None);
    let plan = |n: &str| view(n).craft.planning.as_ref().unwrap();
    let preview = |n: &str| plan(n).preview.as_ref().unwrap();
    let route = preview("craft-planning").route.as_ref().unwrap();
    // A ring suffix has only poe2db's placeholder weight, and Craft of
    // Exile 2's stands in for it: the orbs' odds are known and name both
    // sources. The desecration's own odds stay unknown: this is the view
    // the pages read `odds unknown` from (fixtures README).
    assert!(route.steps[0]
        .odds
        .as_deref()
        .is_some_and(|o| o.starts_with('~')));
    assert!(route.steps[0]
        .odds_detail
        .as_deref()
        .is_some_and(|o| o.contains("tier weights from Craft of Exile 2 read")));
    let unknown: Vec<&str> = route
        .steps
        .iter()
        .filter(|s| s.odds.as_deref() == Some("odds unknown"))
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(unknown, ["desecrate"]);
    assert!(plan("craft-planning").can_accept);
    // No route carries the blueprint's notes; every step line carries its
    // target modifiers.
    assert!(route.steps.iter().all(|s| !s.targets.is_empty()));
    // "As high as possible": no floor chosen, the essence's tier in force,
    // and the label names it.
    let flexible = plan("craft-flexible");
    assert_eq!(flexible.targets.len(), 3);
    assert!(flexible.targets.iter().all(|t| t.floor.is_none()));
    let fire = flexible
        .targets
        .iter()
        .find(|t| t.mod_id == "suffix-to-fire-resistance")
        .unwrap();
    assert!(fire.floor_in_force > fire.best_tier);
    let label = &flexible
        .choices
        .suffixes
        .iter()
        .find(|c| c.mod_id == "suffix-to-fire-resistance")
        .unwrap()
        .floors[0]
        .label;
    assert_eq!(
        label,
        &format!(
            "As high as possible (T{}, T{} accepted)",
            fire.best_tier, fire.floor_in_force
        )
    );
    let prefilled = plan("craft-prefilled");
    assert_eq!(prefilled.targets.len(), 2);
    assert!(prefilled.item.modifiers.iter().all(|m| m.meets_target));
    assert!(preview("craft-fallback")
        .route
        .as_ref()
        .unwrap()
        .steps
        .iter()
        .any(|s| s.fallback.is_some()));
    assert!(preview("craft-no-route").route.is_none());
    assert!(!preview("craft-no-route").rejected.is_empty());
    assert!(!plan("craft-no-route").can_accept);
    assert!(preview("craft-no-route").relaxation.is_none());
    // No route on the magic belt's T2 resistances, and the one floor to
    // lower in its place.
    assert!(preview("craft-relaxation").route.is_none());
    assert!(!plan("craft-relaxation").can_accept);
    let relax = preview("craft-relaxation").relaxation.as_ref().unwrap();
    assert!(relax
        .text
        .starts_with("Lower +#% to Fire Resistance from T2 to T3"));
    assert_eq!((relax.from, relax.to), (2, 3));
    // The reveal names the blocker; no other step of any route does.
    let blocker = preview("craft-blocker").route.as_ref().unwrap();
    assert_eq!(blocker.blueprint, "essence-desecrate-double-slam");
    // Every belt suffix has a real weight: the exalt's odds, the reveal's
    // estimate and its blocker line are known, and all three say the weights
    // are from before 1.0.
    let exalt = blocker.steps.last().unwrap();
    assert!(exalt.odds.as_deref().unwrap().starts_with('~'));
    let detail = exalt.odds_detail.as_deref().unwrap();
    assert!(detail.contains("pre-1.0 weights from poe2db"), "{detail}");
    let reveal = &blocker.steps[2];
    for said in [&reveal.odds_detail, &reveal.blocker] {
        let said = said.as_deref().unwrap();
        assert!(said.contains("pre-1.0 weights from poe2db"), "{said}");
    }
    for (name, v) in &views {
        let steps = v
            .craft
            .planning
            .as_ref()
            .and_then(|p| p.preview.as_ref())
            .and_then(|p| p.route.as_ref())
            .map(|r| r.steps.clone())
            .unwrap_or_default();
        for s in steps {
            // `cost-partial` previews the blocker's route with the costs.
            let named = matches!(*name, "craft-blocker" | "cost-partial") && s.id == "reveal";
            assert_eq!(s.blocker.is_some(), named, "{name} {}", s.id);
            let swap = *name == "craft-essence-swap" && s.id == "essence";
            assert_eq!(s.survival.is_some(), swap, "{name} {}", s.id);
        }
    }
    assert!(blocker.steps[2]
        .blocker
        .as_deref()
        .unwrap()
        .starts_with("If +#% to Cold Resistance is not offered, take +# to Strength and Dexterity or +# to Strength and Intelligence (keeps out +# to Strength)"));
    assert_eq!(view("craft-refused").craft.mode, CraftMode::Refused);
    let guide = |n: &str| view(n).craft.guiding.as_ref().unwrap();
    assert_eq!(guide("craft-guiding").status, GuideStatusView::Active);
    assert_eq!(guide("craft-guiding").history.len(), 1);
    assert_eq!(guide("craft-miss").history[0].result, OutcomeWord::Miss);
    assert_eq!(guide("craft-miss").step.as_ref().unwrap().try_number, 2);
    let clean = guide("craft-miss-clean").step.as_ref().unwrap();
    assert_eq!(clean.step.id, "remove");
    assert_eq!(
        clean.step.uses,
        ["Orb of Annulment", "Omen of Sinistral Annulment"]
    );
    assert!(clean.step.fallback.is_none());
    let close = preview("craft-close-side").route.as_ref().unwrap();
    assert_eq!(close.blueprint, CLOSE);
    assert_eq!(
        close.steps[0].uses,
        [
            "Exalted Orb",
            "Omen of Greater Exaltation",
            "Omen of Dextral Exaltation"
        ]
    );
    assert!(plan("craft-close-side").can_accept);
    // With the Necromancy omen blocked, each step says it was taken
    // instead of the desecration, and why.
    for s in &close.steps {
        let fallback = s.fallback.as_deref().unwrap_or_default();
        assert!(
            fallback.ends_with("instead of a desecration: Omen of Sinistral Necromancy blocked"),
            "{}: {fallback}",
            s.id
        );
    }
    // Nothing blocked: the route's last two steps are the desecration on
    // the prefix side, odds unknown, and the reveal, an estimate that names
    // Craft of Exile 2's weight for the belt prefix poe2db has none for; no
    // fallback line.
    let last = preview("craft-last-desecration").route.as_ref().unwrap();
    assert_eq!(last.blueprint, CLOSE);
    let ids: Vec<&str> = last.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["desecrate-last", "reveal-last"]);
    assert_eq!(last.steps[0].uses[1], "Omen of Sinistral Necromancy");
    assert_eq!(last.steps[1].uses[1], "Omen of Abyssal Echoes");
    let odds: Vec<&str> = last
        .steps
        .iter()
        .map(|s| s.odds.as_deref().unwrap_or_default())
        .collect();
    assert_eq!(odds[0], "odds unknown");
    assert!(odds[1].starts_with('~'), "{}", odds[1]);
    let detail = last.steps[1].odds_detail.as_deref().unwrap_or_default();
    assert!(
        detail.contains("an estimate") && detail.contains("tier weights from Craft of Exile 2 read"),
        "{detail}"
    );
    for s in &last.steps {
        assert_eq!(s.fallback, None, "{}", s.id);
    }
    assert!(plan("craft-last-desecration").can_accept);
    // The belt's prefix side full: the chosen prefixes selectable, every
    // other prefix disabled with the reason, every suffix selectable.
    let full = plan("craft-side-full");
    let chosen = [
        "prefix-to-maximum-life",
        "prefix-to-maximum-mana",
        "prefix-to-armour",
    ];
    for c in &full.choices.prefixes {
        let want = (!chosen.contains(&c.mod_id.as_str()))
            .then_some("Prefixes full: 2 on the item + 1 chosen = 3 of 3");
        assert_eq!(c.disabled.as_deref(), want, "{}", c.mod_id);
    }
    assert!(full.choices.suffixes.iter().all(|c| c.disabled.is_none()));
    assert_eq!(guide("craft-replan").status, GuideStatusView::Replan);
    assert_eq!(guide("craft-done").status, GuideStatusView::Done);

    // The screen watch's views: the watch line each names, the hit from the
    // screen kept, the unexpected change not.
    let line = |n: &str| guide(n).watch.clone().unwrap_or_else(|| panic!("{n}"));
    assert_eq!(
        line("craft-watching").text,
        "Watching: after the step, hover the item in the game."
    );
    let hit = guide("craft-screen-hit").history.last().unwrap();
    assert_eq!(
        (hit.result, hit.source),
        (OutcomeWord::Hit, OutcomeSource::Screen)
    );
    assert!(guide("craft-screen-unexpected").history.is_empty());
    assert!(line("craft-screen-unexpected").warning);
    assert!(line("craft-screen-unexpected")
        .text
        .contains("did not expect"));
    assert!(line("craft-watch-off")
        .text
        .starts_with("Screen reading is off"));
    assert!(line("craft-watch-unavailable").warning);
    assert!(line("craft-watch-unavailable")
        .text
        .contains("(no English OCR)"));
    // Without a backend the guide says the screen is not read; replan and
    // done carry no line; the overlay's line is the guiding view's.
    assert!(line("craft-guiding")
        .text
        .starts_with("Screen reading is not available"));
    assert_eq!(guide("craft-replan").watch, None);
    assert_eq!(guide("craft-done").watch, None);
    // A better route (since 1.0.2): in its four views alone, each with at
    // least one better alternative, a cost in every column with the cost
    // on and none with it off; the guide never switched by itself.
    for (name, v) in &views {
        let proposal = v.craft.guiding.as_ref().and_then(|g| g.proposal.as_ref());
        let own = *name == "craft-better-route"
            || *name == "cost-better-route"
            || *name == "cost-better-route-fracture"
            || *name == "cost-better-route-destructive";
        assert_eq!(proposal.is_some(), own, "{name}");
        if let Some(p) = proposal {
            let guided = if *name == "cost-better-route-destructive" {
                "chaos-reroll-fracture-first"
            } else {
                "chaos-reroll"
            };
            assert_eq!(guide(name).blueprint, guided, "{name}");
            assert!(!p.alternatives.is_empty(), "{name}");
            let costed = name.starts_with("cost-");
            assert_eq!(p.current.cost.is_some(), costed, "{name}");
            assert!(p.alternatives.iter().all(|a| a.cost.is_some() == costed), "{name}");
            assert!(v
                .status
                .as_ref()
                .is_some_and(|s| s.text.ends_with(ch_app::craft::PROPOSAL_POINTER)));
        }
    }
    // The fracture column: second in `cost-better-route-fracture`, after
    // the cheaper other route marked `Cheapest`, with its gamble; the
    // quiver's views have none (its Projectile Speed is fractured).
    let fracture = guide("cost-better-route-fracture").proposal.as_ref().unwrap();
    assert_eq!(fracture.alternatives[0].kind, ch_app::ProposalKind::Route);
    assert_eq!(fracture.alternatives[0].mark.as_deref(), Some("Cheapest"));
    assert_eq!(fracture.alternatives[1].kind, ch_app::ProposalKind::Fracture);
    assert_eq!(fracture.alternatives[1].mark, None);
    assert!(fracture.alternatives[1].odds.is_some() && fracture.alternatives[1].detail.is_some());
    assert!(fracture.lead.ends_with(" per finished item."), "{}", fracture.lead);
    for name in ["craft-better-route", "cost-better-route", "cost-better-route-destructive"] {
        let p = guide(name).proposal.as_ref().unwrap();
        assert!(p.alternatives.iter().all(|a| a.kind == ch_app::ProposalKind::Route), "{name}");
    }
    // A Fracturing Orb ahead that can fracture a non-target: never `always
    // finishes`; the chance is its percent, and the least it can cost is
    // below the average to finish. Every column with the cost on has both
    // lines as one carried amount, the least (one pass down the hit path) the
    // lower wherever a step can miss, as in every column here.
    let destructive = guide("cost-better-route-destructive").proposal.as_ref().unwrap();
    let cur = &destructive.current;
    assert!(cur.average_uses.iter().any(|u| u.name == "Fracturing Orb"));
    assert_eq!(cur.chance_words, cur.chance);
    assert!(cur.chance.starts_with('~'), "{}", cur.chance);
    assert_ne!(
        cur.least.as_ref().unwrap().amounts,
        cur.to_finish.as_ref().unwrap().amounts
    );
    // The least is the plain sum along the hit path, every item priced 3
    // Exalted Orbs here: finishing the Chaos reroll is one Perfect Exalted
    // Orb that lands, the other route a Preserved Rib with Omen of
    // Sinistral Necromancy then the reveal's Omen of Abyssal Echoes (the
    // reveal itself spends nothing), the fracture the Fracturing Orb then
    // the Perfect Exalted Orb.
    let fracture = guide("cost-better-route-fracture").proposal.as_ref().unwrap();
    let least: Vec<_> = std::iter::once(&fracture.current)
        .map(|c| &c.least)
        .chain(fracture.alternatives.iter().map(|a| &a.least))
        .map(|l| l.as_ref().unwrap().text.clone())
        .collect();
    assert_eq!(
        least,
        ["3 Exalted", "1 Chaos, 1 Exalted", "6 Exalted"].map(|x| format!("If every step lands first time: {x}"))
    );
    for name in ["cost-better-route", "cost-better-route-fracture", "cost-better-route-destructive"] {
        let p = guide(name).proposal.as_ref().unwrap();
        for c in std::iter::once(&p.current).map(|c| (&c.least, &c.to_finish)).chain(
            p.alternatives.iter().map(|a| (&a.least, &a.to_finish)),
        ) {
            for line in [c.0, c.1] {
                let line = line.as_ref().unwrap();
                assert!(!line.amounts.is_empty() && line.words.is_none(), "{name}: {}", line.text);
            }
            let ex = |l: &Option<ch_app::ProposalCostLineView>| -> f64 {
                let l = l.as_ref().unwrap();
                worth(l.text.strip_prefix(&format!("{}: ", l.label)).unwrap(), CHAOS_RATE, DIVINE_RATE)
            };
            assert!(ex(c.0) < ex(c.1), "{name}: {} / {}", c.0.as_ref().unwrap().text, c.1.as_ref().unwrap().text);
        }
    }
    // The fracture offer (since 1.0.2): only in a planning view whose plan
    // holds a route that begins with the Fracturing Orb.
    for (name, v) in &views {
        let Some(p) = v.craft.planning.as_ref().and_then(|p| p.preview.as_ref()) else {
            continue;
        };
        let fracture_first = p
            .routes
            .iter()
            .any(|r| r.blueprint == "fracture-first" || r.blueprint == "chaos-reroll-fracture-first");
        if let Some(o) = &p.fracture_offer {
            assert!(fracture_first, "{name}");
            assert!(!o.routes.is_empty(), "{name}");
            for r in &o.routes {
                let choice = p.routes.iter().find(|c| c.number == r.number).unwrap();
                assert_eq!((&choice.blueprint, &choice.chance), (&r.blueprint, &r.chance), "{name}");
            }
        }
    }
    assert!(view("craft-reroll-choice")
        .craft
        .planning
        .as_ref()
        .and_then(|p| p.preview.as_ref())
        .is_some_and(|p| p.fracture_offer.is_some()));
    for (name, v) in &views {
        if let (Some(g), Some(o)) = (&v.craft.guiding, &v.overlay.guide) {
            assert_eq!(g.watch, o.watch, "{name}");
        }
    }
    for (name, v) in &views {
        let mode = v.craft.mode;
        let parts = (
            v.craft.refusal.is_some(),
            v.craft.planning.is_some(),
            v.craft.guiding.is_some(),
        );
        let want = match mode {
            CraftMode::None => (false, false, false),
            CraftMode::Refused => (true, false, false),
            CraftMode::Planning => (false, true, false),
            CraftMode::Guiding => (false, false, true),
        };
        assert_eq!(parts, want, "{name}: exactly the part of its mode");
        let text = serde_json::to_string(&v.craft).unwrap();
        assert!(!text.contains("://"), "{name}: {text}");
    }

    // The trade panel: closed in every view but its own, each of which is
    // the state it is named for; the craft underneath is the planning ring.
    for (name, v) in &views {
        assert_eq!(v.trade.selection.open, name.starts_with("trade-"), "{name}");
        if !v.trade.selection.open {
            assert!(
                v.trade.classes.is_empty() && v.trade.link.is_none(),
                "{name}"
            );
        }
    }
    let trade = |n: &str| &view(n).trade;
    for n in [
        "trade-from-craft",
        "trade-empty",
        "trade-picking",
        "trade-one-side",
        "trade-default-weight",
        "trade-refused",
        "trade-floor",
        "trade-fractured",
        "trade-craft-start",
        "trade-several-bases",
        "trade-any-base",
        "trade-any-none-fits",
    ] {
        assert_eq!(view(n).craft.mode, CraftMode::Planning, "{n}");
    }
    // Filled from the craft: the ring's class and base type, its three
    // targets at their floors, its targets as their own list.
    let filled = trade("trade-from-craft");
    assert_eq!(filled.selection.class.as_deref(), Some("Rings"));
    assert_eq!(filled.selection.bases, ["Amethyst Ring"]);
    let picks: Vec<(&str, Option<u32>)> = filled
        .selection
        .picks
        .iter()
        .map(|p| (p.mod_id.as_str(), p.floor))
        .collect();
    assert_eq!(
        picks,
        RING_TARGETS.iter().map(|id| (*id, Some(3))).collect::<Vec<_>>()
    );
    assert_eq!(
        view("trade-from-craft").status.as_ref().unwrap().text,
        "Filled from the craft: 3 modifiers at their floors."
    );
    assert_eq!(filled.craft_mods.len(), 3);
    assert!(filled
        .prefixes
        .iter()
        .chain(&filled.suffixes)
        .all(|r| !RING_TARGETS.contains(&r.mod_id.as_str())));
    for (name, v) in &views {
        if *name != "trade-from-craft" && v.trade.selection.class.as_deref() != Some("Rings") {
            assert!(v.trade.craft_mods.is_empty(), "{name}");
        }
    }
    assert_eq!(trade("trade-empty").selection.class, None);
    assert!(!trade("trade-empty").can_search);
    assert_eq!(
        trade("trade-empty").why_not.as_ref().unwrap().text,
        "Choose an item class."
    );
    let picking = trade("trade-picking");
    assert!(picking.can_search && picking.link.is_some());
    assert_eq!(
        picking.count_line.as_deref(),
        Some("The search asks for two: one prefix and one suffix.")
    );
    assert!(!picking.not_searchable.is_empty());
    let one_side = trade("trade-one-side");
    assert!(one_side.link.is_some());
    assert_eq!(
        one_side.count_line.as_deref(),
        Some("Your picks are all suffixes and a magic item holds one, so the search asks for one.")
    );
    let jewel = trade("trade-default-weight");
    assert!(jewel
        .prefixes
        .iter()
        .chain(&jewel.suffixes)
        .all(|r| r.weight_source == TradeWeightSource::Default && r.default_reason.is_some()));
    assert_eq!(jewel.selection.picks.len(), 2);
    // Only a floor picked suggests an item level; the blank field searches
    // with it.
    let floor = trade("trade-floor");
    assert_eq!(floor.selection.item_level, None);
    assert_eq!(floor.selection.picks[0].floor, Some(2));
    assert_eq!(floor.suggested_item_level, Some(65));
    assert!(floor.can_search);
    let floor_link = floor.link.as_deref().unwrap();
    // `"ilvl":{"min":65}`, percent-encoded in the link.
    assert!(
        floor_link.contains("%22ilvl%22%3A%7B%22min%22%3A65%7D"),
        "{floor_link}"
    );
    // The fill picks every target at its floor, so it suggests a level too.
    assert_eq!(trade("trade-from-craft").suggested_item_level, Some(60));
    for (name, v) in &views {
        if !["trade-floor", "trade-from-craft", "trade-craft-start"].contains(name) {
            assert_eq!(v.trade.suggested_item_level, None, "{name}");
        }
    }
    // Only the fractured view searches for a rare base with its one pick
    // fractured; a row with no fractured stat says why.
    let fractured = trade("trade-fractured");
    assert_eq!(fractured.selection.search_for, TradeSearchFor::Fractured);
    assert!(fractured.can_search && fractured.link.is_some());
    assert_eq!(fractured.selection.picks.len(), 1);
    assert!(
        fractured
            .count_line
            .as_deref()
            .is_some_and(|l| l.starts_with("The search asks for a rare item with ")
                && l.ends_with(" fractured.")),
        "{:?}",
        fractured.count_line
    );
    assert!(fractured
        .suffixes
        .iter()
        .any(|r| r.fractured_reason.as_deref()
            == Some("no fractured stat for this modifier on the trade site")));
    for (name, v) in &views {
        let want = match *name {
            "trade-fractured" => TradeSearchFor::Fractured,
            "trade-craft-start" => TradeSearchFor::CraftStart,
            _ => TradeSearchFor::Magic,
        };
        assert_eq!(v.trade.selection.search_for, want, "{name}");
    }
    // The search for a base to finish a craft, filled from one nobody holds:
    // rare bases, the level the hardest target needs, and what to know.
    let craft_start = trade("trade-craft-start");
    assert_eq!(craft_start.selection.bases, ["Sapphire Ring"]);
    assert_eq!(craft_start.selection.picks.len(), 4);
    assert_eq!(craft_start.suggested_item_level, Some(60));
    assert!(craft_start.can_search && craft_start.link.is_some());
    assert_eq!(craft_start.search_notes.len(), 2);
    assert!(craft_start.searches[0]
        .asks
        .as_deref()
        .is_some_and(|a| a.starts_with("Rare only, a sum of ")));
    // Several base types: a link each and no one link; the one that lacks a
    // pick says so.
    let several = trade("trade-several-bases");
    let linked: Vec<bool> = several.searches.iter().map(|s| s.link.is_some()).collect();
    assert_eq!(linked, [true, true, false]);
    assert!(several.searches[2].why_not.is_some());
    assert!(several.link.is_none() && !several.can_search && several.why_not.is_none());
    // Any base type: one link and what to skip; or none, and why.
    let any_base = trade("trade-any-base");
    assert!(any_base.selection.any_base && any_base.searches.is_empty());
    assert!(any_base.can_search && any_base.skip_line.is_some());
    let none_fits = trade("trade-any-none-fits");
    assert!(none_fits.selection.any_base && !none_fits.can_search);
    assert_eq!(
        none_fits.why_not.as_ref().unwrap().text,
        "No Gloves base can roll all 2 modifiers together: remove one."
    );
    let refused_trade = trade("trade-refused");
    assert_eq!(refused_trade.selection, picking.selection);
    assert_eq!(refused_trade.link, picking.link);
    assert_eq!(
        view("trade-refused").status.as_ref().unwrap().kind,
        StatusKind::Error
    );

    // Every `odds` and `chance` is the short form (since 1.0.2); the basis
    // is in the detail beside it.
    for (name, v) in &views {
        short_forms(name, &serde_json::to_value(v).unwrap());
    }

    // Every view reads back into its type and writes the same JSON; the
    // main view refuses an added and a dropped field.
    for (name, v) in &views {
        let value = serde_json::to_value(v).unwrap();
        let back: View = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(back).unwrap(), value, "{name}");
        let mut extra = value.clone();
        extra["overlay"]["extra"] = Value::Bool(true);
        assert!(serde_json::from_value::<View>(extra).is_err(), "{name}");
        let mut dropped = value.clone();
        dropped["overlay"]
            .as_object_mut()
            .unwrap()
            .remove("visible");
        assert!(serde_json::from_value::<View>(dropped).is_err(), "{name}");
        let mut extra = value.clone();
        extra["craft"]["extra"] = Value::Bool(true);
        assert!(serde_json::from_value::<View>(extra).is_err(), "{name}");
        let mut extra = value.clone();
        extra["trade"]["selection"]["extra"] = Value::Bool(true);
        assert!(serde_json::from_value::<View>(extra).is_err(), "{name}");
    }
    for (name, v) in &settings {
        let value = serde_json::to_value(v).unwrap();
        let back: SettingsView = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(back).unwrap(), value, "{name}");
        let mut dropped = value.clone();
        dropped
            .as_object_mut()
            .unwrap()
            .remove("blocked_currencies");
        assert!(
            serde_json::from_value::<SettingsView>(dropped).is_err(),
            "{name}"
        );
    }

    let settings: Vec<(&'static str, Value)> = settings
        .iter()
        .map(|(n, v)| (*n, serde_json::to_value(v).unwrap()))
        .collect();
    let views: Vec<(&'static str, Value)> = views
        .iter()
        .map(|(n, v)| (*n, serde_json::to_value(v).unwrap()))
        .collect();
    assert_eq!(settings.len(), 20);
    assert_eq!(views.len(), 71);
    let mut stale = compare(&fixture_dir("app-settings"), &settings);
    stale.extend(compare(&fixture_dir("views"), &views));
    assert!(
        stale.is_empty(),
        "stale fixtures {stale:?}: run with CH_FIXTURES=1 and review the diff"
    );
}

/// `fixtures/catalogue.json`: the `get_catalogue` answer, which both pages'
/// tests and previews read for their pickers.
#[test]
fn catalogue_fixture_is_current() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let groups = app.get_catalogue();
    app.shutdown();
    assert!(!groups.is_empty());

    // It reads back into its type and writes the same JSON; an added field
    // is refused.
    let value = serde_json::to_value(&groups).unwrap();
    let back: Vec<CatalogueGroup> = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(back).unwrap(), value);
    let mut extra = value.clone();
    extra[0]["entries"][0]["extra"] = Value::Bool(true);
    assert!(serde_json::from_value::<Vec<CatalogueGroup>>(extra).is_err());

    let path = app_root().join("fixtures").join("catalogue.json");
    if rewrite() {
        let text = serde_json::to_string_pretty(&value).unwrap();
        fs::write(&path, text + "\n").unwrap();
    }
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (run with CH_FIXTURES=1)", path.display()));
    let on_disk: Value = serde_json::from_str(&text).unwrap();
    assert!(
        on_disk == value,
        "stale {}: run with CH_FIXTURES=1 and review the diff",
        path.display()
    );
}
