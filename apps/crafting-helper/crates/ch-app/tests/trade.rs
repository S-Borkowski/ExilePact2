//! The *Find a base on trade* panel through `App`, with a recording fake
//! shell and the shipped data: closed and opening nothing by default, the
//! selection's rules, the link built from the app's own state (the fixed
//! address, the league percent-encoded into one path segment, the query),
//! the length cap, the craft untouched underneath, several base types and
//! any base, the search for a base to finish a craft, and the `trade:` log
//! lines, which carry counts and kinds only. No test contacts the trade
//! site: the expected links are literals here.

mod common;

use ch_app::ch_data::{trade_query, TradePick, TradeSearch, MAX_TRADE_PICKS, NO_FRACTURED_STAT};
use ch_app::{
    percent_encode, trade_link, App, CraftMode, GuideStatusView, StartStrength, StatusKind,
    TradeBaseView, TradeModView, TradePickChoice, TradeSearchFor, TradeSelection,
    TradeWeightSource, View, ALLOY_ONLY_NO_SEARCH_ID, CRAFT_START_CHECK, DEFAULT_TRADE_LEAGUE, ESSENCE_ONLY_NO_SEARCH_ID,
    MAX_TRADE_BASES, MAX_TRADE_LINK_CHARS, TRADE_SEARCH_URL,
};
use common::*;
use serde_json::{json, Value};

const RINGS: &str = "Rings";
const SAPPHIRE_RING: &str = "Sapphire Ring";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";

fn status(view: &View) -> (StatusKind, String) {
    let s = view.status.as_ref().expect("a status line");
    (s.kind, s.text.clone())
}

fn pick(id: &str, floor: Option<u32>) -> TradePickChoice {
    TradePickChoice {
        mod_id: id.to_string(),
        floor,
    }
}

/// Opens the panel and chooses `class`, then `base` at `item_level`, then
/// the picks, each as the page sends it: the whole selection.
fn choose(
    app: &App,
    class: &str,
    base: &str,
    item_level: Option<u32>,
    picks: &[TradePickChoice],
) -> View {
    let mut sel = app.get_view().trade.selection;
    sel.open = true;
    sel.class = Some(class.to_string());
    app.set_trade_search(&sel);
    sel.bases = vec![base.to_string()];
    sel.item_level = item_level;
    app.set_trade_search(&sel);
    sel.picks = picks.to_vec();
    app.set_trade_search(&sel)
}

/// The two picks of the ring search: life (prefix) and fire resistance
/// (suffix), any tier.
fn ring_picks() -> Vec<TradePickChoice> {
    vec![pick(LIFE, None), pick(FIRE, None)]
}

/// `s` with each `%XX` read back as its byte.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// The link's league segment and its query, decoded.
fn split_link(link: &str) -> (String, Value) {
    let rest = link
        .strip_prefix(TRADE_SEARCH_URL)
        .unwrap_or_else(|| panic!("{link} is not the trade search"));
    let (league, query) = rest.split_once("?q=").expect("a ?q= query");
    (
        league.to_string(),
        serde_json::from_str(&percent_decode(query)).unwrap(),
    )
}

fn trade_lines(dir: &std::path::Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("trade:"))
        .collect()
}

#[test]
fn trade_panel_is_closed_and_opens_nothing_by_default_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Baseline: with no trade command sent, the panel is closed, carries the
    // default selection and no link, and nothing is opened, whatever else
    // happens.
    let view = app.get_view();
    assert_eq!(view.trade.selection, TradeSelection::default());
    assert!(!view.trade.selection.open);
    assert!(view.trade.selection.both_slots, "Both slots is the default");
    assert_eq!(view.trade.league, DEFAULT_TRADE_LEAGUE);
    assert!(view.trade.link.is_none() && !view.trade.can_search);
    assert!(view.trade.classes.is_empty() && view.trade.prefixes.is_empty());
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    app.open_settings().unwrap();
    assert!(shell.rec().opened.is_empty());
    assert!(!app.get_view().trade.selection.open);
    assert!(trade_lines(tmp.path()).is_empty());
    // Every view the shell was sent carried the closed panel.
    assert!(shell.rec().views.iter().all(|v| !v.trade.selection.open));

    // Positive control: the same instrument records an opened search.
    choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    app.open_trade_search();
    assert_eq!(shell.rec().opened.len(), 1);
    app.shutdown();
}

#[test]
fn open_trade_search_opens_only_the_trade_address_built_from_the_state() {
    assert_eq!(
        TRADE_SEARCH_URL,
        "https://www.pathofexile.com/trade2/search/poe2/"
    );
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    let trade = &view.trade;
    assert!(trade.selection.open);
    assert_eq!(trade.selection.picks, ring_picks());
    assert!(
        trade.classes.iter().any(|c| c == RINGS) && trade.classes.iter().any(|c| c == "Jewels")
    );
    assert!(trade.bases.iter().any(|b| b == SAPPHIRE_RING));
    // Each base type once, though the data lists some more than once.
    let mut bases = trade.bases.clone();
    bases.dedup();
    assert_eq!(bases.len(), trade.bases.len());
    assert_eq!(
        trade.count_line.as_deref(),
        Some("The search asks for two: one prefix and one suffix.")
    );
    let link = trade.link.clone().expect("a link");
    assert!(trade.can_search && trade.why_not.is_none());

    // The link: the fixed prefix, the league, and the query ch-data builds
    // for the same selection.
    let (league, query) = split_link(&link);
    assert_eq!(league, "Conquerors%20of%20Wraeclast");
    let want = trade_query(&TradeSearch {
        class: RINGS.to_string(),
        base: SAPPHIRE_RING.to_string(),
        item_level: Some(75),
        picks: vec![
            TradePick {
                id: LIFE.to_string(),
                floor: None,
            },
            TradePick {
                id: FIRE.to_string(),
                floor: None,
            },
        ],
        both_slots: true,
        fractured: false,
    })
    .unwrap();
    assert_eq!(query, want.query);
    assert_eq!(query["query"]["type"], SAPPHIRE_RING);
    assert_eq!(
        query["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"],
        "magic"
    );
    assert_eq!(query["query"]["stats"][0]["value"]["min"], 2);

    // Every row shows its weight; the picked rows are marked.
    for row in trade.prefixes.iter().chain(&trade.suffixes) {
        assert!(row.weight.parse::<f64>().unwrap() > 0.0, "{row:?}");
        assert_eq!(row.weight.split('.').nth(1).map(str::len), Some(1));
        assert_eq!(row.picked, [LIFE, FIRE].contains(&row.mod_id.as_str()));
        assert_eq!(row.floors[0].label, "Any tier");
        assert_eq!(row.floors[0].floor, None);
        assert!(row.floors[1..]
            .iter()
            .all(|f| f.label.starts_with("At least T")));
    }
    assert!(trade
        .prefixes
        .iter()
        .all(|r| r.weight_source == TradeWeightSource::Spawn));

    // Nothing opened yet; the button opens exactly that link.
    assert!(shell.rec().opened.is_empty());
    let view = app.open_trade_search();
    assert_eq!(shell.rec().opened, [link.clone()]);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Opened the trade search in your browser.".to_string()
        )
    );

    // A stricter floor raises the pick's weight and sets a value floor.
    let before = view
        .trade
        .prefixes
        .iter()
        .find(|r| r.mod_id == LIFE)
        .unwrap()
        .weight
        .parse::<f64>()
        .unwrap();
    let mut sel = view.trade.selection.clone();
    let best = view
        .trade
        .prefixes
        .iter()
        .find(|r| r.mod_id == LIFE)
        .unwrap()
        .floors[1]
        .floor
        .unwrap();
    sel.picks[0].floor = Some(best);
    let view = app.set_trade_search(&sel);
    let life = view
        .trade
        .prefixes
        .iter()
        .find(|r| r.mod_id == LIFE)
        .unwrap();
    assert_eq!(life.floor, Some(best));
    assert!(life.weight.parse::<f64>().unwrap() > before);
    let (_, query) = split_link(view.trade.link.as_deref().unwrap());
    assert!(query["query"]["stats"][0]["filters"][0]["value"]["min"].is_number());

    // A failure to open says why, in the status line and the log.
    shell.rec().open_fails = Some("no default browser".to_string());
    let view = app.open_trade_search();
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Couldn't open the browser: no default browser.".to_string()
        )
    );
    assert_eq!(shell.rec().opened.len(), 2);
    // Every address opened is the trade search's.
    assert!(shell
        .rec()
        .opened
        .iter()
        .all(|a| a.starts_with(TRADE_SEARCH_URL)));
    app.shutdown();
    let log = trade_lines(tmp.path());
    assert!(
        log.contains(&"trade: opened, 2 modifiers, at least 2".to_string()),
        "{log:?}"
    );
    assert!(
        log.contains(&"trade: open failed: no default browser".to_string()),
        "{log:?}"
    );

    // A shell that cannot open a browser refuses by default.
    struct NoBrowser;
    impl ch_app::Shell for NoBrowser {
        fn register_hotkey(&self, _: &str) -> Result<(), ch_app::HotkeyError> {
            Ok(())
        }
        fn read_clipboard(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn beep(&self) -> Vec<ch_app::BeepAttempt> {
            Vec::new()
        }
        fn emit_view(&self, _: &View) {}
        fn set_overlay_visible(&self, _: bool) {}
    }
    let tmp = tempfile::tempdir().unwrap();
    let app = App::new(ch_app::AppConfig {
        store: ch_app::Store::open(tmp.path()),
        shell: Box::new(NoBrowser),
        screen: None,
    });
    choose(&app, RINGS, SAPPHIRE_RING, None, &ring_picks());
    let view = app.open_trade_search();
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Couldn't open the browser: this shell cannot open a web browser.".to_string()
        )
    );
    app.shutdown();
}

#[test]
fn trade_league_is_percent_encoded_into_one_path_segment() {
    // Only A-Z a-z 0-9 - . _ ~ stay literal.
    assert_eq!(
        percent_encode("Conquerors of Wraeclast"),
        "Conquerors%20of%20Wraeclast"
    );
    assert_eq!(percent_encode("../x?y#z"), "..%2Fx%3Fy%23z");
    assert_eq!(percent_encode("a/b\\c&d=e+f%"), "a%2Fb%5Cc%26d%3De%2Bf%25");
    assert_eq!(percent_encode("Liga é"), "Liga%20%C3%A9");

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    for (league, segment) in [
        (
            "HC Conquerors of Wraeclast",
            "HC%20Conquerors%20of%20Wraeclast",
        ),
        ("../x?y#z", "..%2Fx%3Fy%23z"),
        ("a/b/../../c", "a%2Fb%2F..%2F..%2Fc"),
        ("50% off & more", "50%25%20off%20%26%20more"),
    ] {
        app.update_settings(&json!({ "trade_league": league }))
            .unwrap();
        let view = app.get_view();
        assert_eq!(view.trade.league, league);
        let link = view.trade.link.clone().expect("a link");
        let (got, _) = split_link(&link);
        assert_eq!(got, segment, "{league}");
        // One path segment: nothing in it ends the path or starts a query
        // or a fragment, and it decodes back to the league.
        assert!(!got.contains(['/', '?', '#', '\\']), "{got}");
        assert_eq!(percent_decode(&got), league);
        // The query holds no raw delimiter either.
        let q = link.split_once("?q=").unwrap().1;
        assert!(!q.contains(['/', '?', '#', '&', '=', ' ', '"']), "{q}");
        app.open_trade_search();
        assert_eq!(shell.rec().opened.last(), Some(&link));
    }

    // A league that would be a dot segment of its own makes no link.
    for league in [".", ".."] {
        app.update_settings(&json!({ "trade_league": league }))
            .unwrap();
        let view = app.get_view();
        assert!(view.trade.link.is_none(), "{league}");
        assert_eq!(view.trade.why_not.as_ref().unwrap().kind, StatusKind::Error);
        let opened = shell.rec().opened.len();
        app.open_trade_search();
        assert_eq!(shell.rec().opened.len(), opened, "{league}");
    }
    app.shutdown();
}

#[test]
fn trade_search_refuses_an_unknown_base_and_keeps_the_state() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let good = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    let link = good.trade.link.clone().unwrap();
    let kept = good.trade.selection.clone();

    let refused = |change: &dyn Fn(&mut TradeSelection), want: &str| {
        let mut sel = kept.clone();
        change(&mut sel);
        let view = app.set_trade_search(&sel);
        assert_eq!(
            status(&view),
            (
                StatusKind::Error,
                format!("Trade search not changed: {want}.")
            ),
            "{sel:?}"
        );
        assert_eq!(view.trade.selection, kept, "{want}");
        assert_eq!(view.trade.link.as_deref(), Some(link.as_str()), "{want}");
    };
    refused(
        &|s| s.bases = vec!["Iron Mitts".to_string()],
        "Rings has no base type Iron Mitts",
    );
    refused(
        &|s| s.class = Some("Shoes".to_string()),
        "Shoes is not an item class the helper knows",
    );
    for level in [0, 101] {
        refused(
            &|s| s.item_level = Some(level),
            "the minimum item level is a whole number from 1 to 100",
        );
    }
    refused(
        &|s| s.picks.push(pick("prefix-increased-armour", None)),
        "prefix-increased-armour is not a modifier this base offers at this item level",
    );
    refused(
        &|s| s.picks.push(pick(LIFE, Some(1))),
        "a modifier is picked twice",
    );
    refused(
        &|s| s.picks[0].floor = Some(99),
        "T99 is not a tier of +# to maximum Life this base reaches at this item level",
    );
    refused(
        &|s| {
            s.picks = (0..=MAX_TRADE_PICKS)
                .map(|i| pick(&format!("m{i}"), None))
                .collect()
        },
        "at most 8 modifiers in one search",
    );
    // A modifier the site cannot search is refused too.
    let hybrid = good.trade.not_searchable[0].clone();
    refused(
        &|s| s.picks.push(pick(&hybrid.mod_id, None)),
        &format!(
            "{} cannot be searched on the trade site: {}",
            hybrid.text, hybrid.reason
        ),
    );

    // A change Rust takes clears the refusal's line.
    let mut sel = kept.clone();
    sel.both_slots = false;
    let view = app.set_trade_search(&sel);
    assert!(view.status.is_none(), "{:?}", view.status);
    assert_eq!(
        view.trade.count_line.as_deref(),
        Some("The search asks for at least one of your picks.")
    );
    assert_eq!(view.trade.selection.picks, kept.picks);

    // A new base keeps what it offers; a new class starts over and says how
    // many picks went.
    sel.bases = vec!["Ruby Ring".to_string()];
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks, kept.picks);
    sel.class = Some("Amulets".to_string());
    let view = app.set_trade_search(&sel);
    assert!(view.trade.selection.bases.is_empty());
    assert!(view.trade.selection.picks.is_empty());
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Item class changed: 2 picks cleared.".to_string()
        )
    );
    assert!(shell.rec().opened.is_empty());
    app.shutdown();
    let log = trade_lines(tmp.path());
    for line in [
        "trade: refused: unknown base type",
        "trade: refused: unknown item class",
        "trade: refused: item level out of range",
        "trade: refused: a modifier the base does not offer",
        "trade: refused: a modifier picked twice",
        "trade: refused: a floor the base does not reach",
        "trade: refused: too many picks",
        "trade: refused: a modifier the trade site cannot search",
    ] {
        assert!(log.contains(&line.to_string()), "{line}: {log:?}");
    }
}

#[test]
fn open_trade_search_without_a_searchable_pick_opens_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    let mut sel = TradeSelection {
        open: true,
        ..TradeSelection::default()
    };
    let expect = |view: &View, why: &str, status_text: &str| {
        assert!(view.trade.link.is_none() && !view.trade.can_search);
        let line = view.trade.why_not.as_ref().expect("why there is no link");
        assert_eq!((line.kind, line.text.as_str()), (StatusKind::Info, why));
        let opened = app.open_trade_search();
        assert_eq!(
            status(&opened),
            (StatusKind::Error, status_text.to_string())
        );
    };
    let view = app.set_trade_search(&sel);
    assert!(view.trade.selection.open);
    assert!(view.trade.count_line.is_none());
    expect(
        &view,
        "Choose an item class.",
        "Trade search not opened: choose an item class.",
    );
    sel.class = Some(RINGS.to_string());
    let view = app.set_trade_search(&sel);
    assert!(view.trade.prefixes.is_empty() && !view.trade.bases.is_empty());
    expect(
        &view,
        "Choose a base type.",
        "Trade search not opened: choose a base type.",
    );
    sel.bases = vec![SAPPHIRE_RING.to_string()];
    let view = app.set_trade_search(&sel);
    assert!(!view.trade.prefixes.is_empty() && !view.trade.not_searchable.is_empty());
    expect(
        &view,
        "Pick at least one modifier.",
        "Trade search not opened: pick at least one modifier.",
    );

    // Only modifiers the site cannot search: refused, nothing picked.
    let hybrid = view.trade.not_searchable[0].clone();
    assert_eq!(
        hybrid.reason,
        "more than one line; the trade site lists each line as its own stat"
    );
    sel.picks = vec![pick(&hybrid.mod_id, None)];
    let view = app.set_trade_search(&sel);
    assert!(view.trade.selection.picks.is_empty());
    expect(
        &view,
        "Pick at least one modifier.",
        "Trade search not opened: pick at least one modifier.",
    );
    assert!(shell.rec().opened.is_empty());
    app.shutdown();
    let log = trade_lines(tmp.path());
    for line in [
        "trade: refused: no item class",
        "trade: refused: no base type",
        "trade: refused: no modifier picked",
    ] {
        assert!(log.contains(&line.to_string()), "{line}: {log:?}");
    }
    assert!(
        !log.iter().any(|l| l.starts_with("trade: opened")),
        "{log:?}"
    );
}

#[test]
fn trade_panel_leaves_the_craft_untouched() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let app = start_with_screen(tmp.path(), &shell, &screen, true);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    app.tick_watch();
    let before = app.get_view();
    assert_eq!(before.craft.mode, CraftMode::Guiding);
    assert!(before.overlay.visible);
    let shows = shell.rec().overlay.len();
    let reads = screen.calls();

    // Open the panel, pick, open the search, close it: the craft, its guide
    // and the overlay are as they were.
    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    assert_eq!(view.craft, before.craft);
    assert_eq!(view.overlay, before.overlay);
    let view = app.open_trade_search();
    assert_eq!(view.craft, before.craft);
    assert_eq!(
        shell.rec().overlay.len(),
        shows,
        "the overlay was not touched"
    );
    assert_eq!(screen.calls(), reads, "no watch call was caused");

    // A grab goes to the craft while the panel is open; the panel stays.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let guiding = view.craft.guiding.as_ref().unwrap();
    assert_eq!(guiding.history.len(), 1);
    assert_eq!(guiding.status, GuideStatusView::Active);
    assert!(view.trade.selection.open);
    assert_eq!(view.trade.selection.picks, ring_picks());
    let craft = view.craft.clone();

    let mut sel = view.trade.selection.clone();
    sel.open = false;
    let view = app.set_trade_search(&sel);
    assert_eq!(view.craft, craft);
    assert!(!view.trade.selection.open);
    // Closed, the selection is kept, and reopening shows it as it was.
    sel.open = true;
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks, ring_picks());
    assert_eq!(view.trade.selection.bases, [SAPPHIRE_RING]);
    assert_eq!(view.craft, craft);
    // Never saved, though the settings are.
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    app.shutdown();
    let saved = saved_settings(tmp.path()).to_string();
    assert!(
        !saved.contains(SAPPHIRE_RING) && !saved.contains(LIFE),
        "{saved}"
    );
}

#[test]
fn trade_link_over_the_length_cap_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = choose(&app, RINGS, SAPPHIRE_RING, None, &[]);
    // Eight picks, each at its best tier (a value floor apiece), in a
    // league of 64 characters that each encode to six.
    let picks: Vec<TradePickChoice> = view
        .trade
        .prefixes
        .iter()
        .take(4)
        .chain(view.trade.suffixes.iter().take(4))
        .map(|r| pick(&r.mod_id, r.floors[1].floor))
        .collect();
    assert_eq!(picks.len(), MAX_TRADE_PICKS);
    let league = "é".repeat(64);
    app.update_settings(&json!({ "trade_league": league }))
        .unwrap();
    let mut sel = view.trade.selection.clone();
    sel.picks = picks.clone();
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks, picks);
    assert_eq!(
        view.trade.pick_limit.as_deref(),
        Some("At most 8 modifiers in one search.")
    );
    assert!(!view.trade.can_pick);
    assert!(view.trade.link.is_none() && !view.trade.can_search);
    let why = view.trade.why_not.clone().unwrap();
    assert_eq!(
        (why.kind, why.text.as_str()),
        (
            StatusKind::Error,
            "Too many modifiers for one link: remove one."
        )
    );
    // The count line still says what the search would ask for.
    assert!(view.trade.count_line.is_some());
    let view = app.open_trade_search();
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Trade search not opened: too many modifiers for one link: remove one.".to_string()
        )
    );
    assert!(shell.rec().opened.is_empty());

    // Control: fewer picks make a link under the cap, which opens.
    sel.picks.truncate(2);
    let view = app.set_trade_search(&sel);
    let link = view.trade.link.clone().expect("a link under the cap");
    assert!(link.len() <= MAX_TRADE_LINK_CHARS);
    app.open_trade_search();
    assert_eq!(shell.rec().opened, [link]);

    // The builder itself: the cap is on the whole link.
    let small = json!({ "q": "x" });
    assert!(trade_link("Standard", &small).is_ok());
    let big = json!({ "q": "x".repeat(MAX_TRADE_LINK_CHARS) });
    assert_eq!(
        trade_link("Standard", &big).unwrap_err().log,
        "the link is too long"
    );
    app.shutdown();
    assert!(trade_lines(tmp.path()).contains(&"trade: refused: the link is too long".to_string()));
}

#[test]
fn trade_log_lines_carry_counts_only() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let league = "Secret League";
    app.update_settings(&json!({ "trade_league": league }))
        .unwrap();
    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &[pick(COLD, None)]);
    let link = view.trade.link.clone().unwrap();
    app.open_trade_search();
    // A refusal naming a base, and one naming a modifier.
    let mut sel = view.trade.selection.clone();
    sel.bases = vec!["Iron Mitts".to_string()];
    app.set_trade_search(&sel);
    let mut sel = view.trade.selection.clone();
    sel.picks.push(pick("prefix-increased-armour", None));
    app.set_trade_search(&sel);
    // A failure whose error quotes the link.
    shell.rec().open_fails = Some(format!("cannot open {link}"));
    let view = app.open_trade_search();
    assert_eq!(
        status(&view).1,
        "Couldn't open the browser: cannot open the trade search."
    );
    app.shutdown();

    let log = trade_lines(tmp.path());
    assert_eq!(
        log,
        [
            "trade: opened, 1 modifier, at least 1",
            "trade: refused: unknown base type",
            "trade: refused: a modifier the base does not offer",
            "trade: open failed: cannot open the trade search",
        ]
    );
    let all = diag_lines(tmp.path()).join("\n");
    for secret in [
        league,
        "Secret",
        RINGS,
        SAPPHIRE_RING,
        "Iron Mitts",
        COLD,
        "Cold Resistance",
        "prefix-increased-armour",
        "pathofexile",
        "?q=",
        "explicit.stat",
    ] {
        assert!(!all.contains(secret), "{secret} reached the log:\n{all}");
    }
}

// The item-level suggestion ------------------------------------------------

const BOOTS: &str = "Boots";
const BANGLED_SANDALS: &str = "Bangled Sandals";
const SPEED: &str = "prefix-increased-movement-speed";

/// The query ch-data builds for one pick on the sandals at `item_level`.
fn sandals_query(item_level: Option<u32>, floor: Option<u32>) -> Value {
    trade_query(&TradeSearch {
        class: BOOTS.to_string(),
        base: BANGLED_SANDALS.to_string(),
        item_level,
        picks: vec![TradePick {
            id: SPEED.to_string(),
            floor,
        }],
        both_slots: true,
        fractured: false,
    })
    .unwrap()
    .query
}

fn ilvl_filter(query: &Value) -> &Value {
    &query["query"]["filters"]["type_filters"]["filters"]["ilvl"]
}

#[test]
fn trade_search_with_a_blank_item_level_uses_the_suggestion() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Baseline: no floor picked, nothing suggested, and the query is the one
    // a blank field always built (no item-level filter).
    let view = choose(&app, BOOTS, BANGLED_SANDALS, None, &[pick(SPEED, None)]);
    assert_eq!(view.trade.suggested_item_level, None);
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(query, sandals_query(None, None));
    assert!(ilvl_filter(&query).is_null(), "{query}");

    // Movement speed at least T2 needs item level 65: the blank field
    // searches with it, as if it had been typed.
    let mut sel = view.trade.selection.clone();
    sel.picks = vec![pick(SPEED, Some(2))];
    let view = app.set_trade_search(&sel);
    assert_eq!(
        view.trade.selection.item_level, None,
        "the field stays blank"
    );
    assert_eq!(view.trade.suggested_item_level, Some(65));
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(query, sandals_query(Some(65), Some(2)));
    assert_eq!(ilvl_filter(&query)["min"], 65);

    // At least T1 needs 82.
    sel.picks = vec![pick(SPEED, Some(1))];
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.suggested_item_level, Some(82));
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(ilvl_filter(&query)["min"], 82);

    // The link opened is the one the view shows.
    let shown = view.trade.link.clone().unwrap();
    app.open_trade_search();
    assert_eq!(shell.rec().opened, vec![shown]);

    // A ring: fire resistance at least T1 and life at any tier gives 82.
    let view = choose(
        &app,
        RINGS,
        SAPPHIRE_RING,
        None,
        &[pick(FIRE, Some(1)), pick(LIFE, None)],
    );
    assert_eq!(view.trade.suggested_item_level, Some(82));
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(ilvl_filter(&query)["min"], 82);
    app.shutdown();
}

#[test]
fn trade_search_keeps_a_typed_item_level() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // A typed 70 with movement speed at least T2: the suggestion (65) is
    // still shown, and the query searches with the typed level.
    let view = choose(
        &app,
        BOOTS,
        BANGLED_SANDALS,
        Some(70),
        &[pick(SPEED, Some(2))],
    );
    assert_eq!(view.trade.selection.item_level, Some(70));
    assert_eq!(view.trade.suggested_item_level, Some(65));
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(query, sandals_query(Some(70), Some(2)));
    assert_eq!(ilvl_filter(&query)["min"], 70);

    // A typed level above the suggestion on a ring wins too.
    let view = choose(
        &app,
        RINGS,
        SAPPHIRE_RING,
        Some(90),
        &[pick(FIRE, Some(1)), pick(LIFE, None)],
    );
    assert_eq!(view.trade.suggested_item_level, Some(82));
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(ilvl_filter(&query)["min"], 90);

    // Clearing the field goes back to the suggestion.
    let mut sel = view.trade.selection.clone();
    sel.item_level = None;
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks.len(), 2, "both picks kept");
    let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
    assert_eq!(ilvl_filter(&query)["min"], 82);

    // The panel closed carries no suggestion, as it carries no link.
    sel.open = false;
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.suggested_item_level, None);
    assert!(view.trade.link.is_none());
    app.shutdown();
}

// The fractured search (since 1.0.1) -----------------------------------------

const JEWELS: &str = "Jewels";
const SAPPHIRE: &str = "Sapphire";
/// The one mapped modifier the site lists under no fractured id.
const MANA_ON_KILL: &str = "suffix-recover-of-maximum-mana-on-kill";

fn row<'a>(view: &'a View, id: &str) -> &'a TradeModView {
    view.trade
        .prefixes
        .iter()
        .chain(&view.trade.suffixes)
        .find(|r| r.mod_id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

#[test]
fn trade_fractured_search_takes_one_pick_and_keeps_the_rest() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Baseline: the magic search is the default.
    assert_eq!(TradeSelection::default().search_for, TradeSearchFor::Magic);
    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    assert_eq!(view.trade.selection.search_for, TradeSearchFor::Magic);
    let magic_link = view.trade.link.clone().expect("the magic link");

    // Switching with two picks keeps both, and says how many to remove.
    let mut sel = view.trade.selection.clone();
    set_fractured(&mut sel, true);
    let view = app.set_trade_search(&sel);
    assert_ne!(
        view.status.as_ref().map(|s| s.kind),
        Some(StatusKind::Error)
    );
    assert_eq!(view.trade.selection.search_for, TradeSearchFor::Fractured);
    assert_eq!(view.trade.selection.picks, ring_picks());
    assert!(view.trade.link.is_none() && !view.trade.can_search);
    let why = view.trade.why_not.as_ref().unwrap();
    assert_eq!(
        (why.kind, why.text.as_str()),
        (
            StatusKind::Error,
            "A fractured search takes one modifier: remove 1."
        )
    );
    let opened = app.open_trade_search();
    assert_eq!(status(&opened).0, StatusKind::Error);
    assert!(shell.rec().opened.is_empty());

    // One pick: a rare item with it fractured, the link ch-data's.
    sel.picks = vec![pick(LIFE, None)];
    let view = app.set_trade_search(&sel);
    assert_eq!(
        view.trade.count_line.as_deref(),
        Some("The search asks for a rare item with +# to maximum Life fractured.")
    );
    assert!(view.trade.can_search && view.trade.why_not.is_none());
    let (league, query) = split_link(view.trade.link.as_deref().unwrap());
    assert_eq!(league, "Conquerors%20of%20Wraeclast");
    let want = trade_query(&TradeSearch {
        class: RINGS.to_string(),
        base: SAPPHIRE_RING.to_string(),
        item_level: Some(75),
        picks: vec![TradePick {
            id: LIFE.to_string(),
            floor: None,
        }],
        both_slots: true,
        fractured: true,
    })
    .unwrap();
    assert_eq!(query, want.query);
    assert_eq!(
        query["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"],
        "rare"
    );
    assert_eq!(
        query["query"]["stats"][0]["filters"][0]["id"],
        "fractured.stat_3299347043"
    );
    let view = app.open_trade_search();
    assert_eq!(shell.rec().opened.len(), 1);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Opened the trade search in your browser.".to_string()
        )
    );

    // Back to the magic search with both picks: the link as it was.
    set_fractured(&mut sel, false);
    sel.picks = ring_picks();
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.link.as_deref(), Some(magic_link.as_str()));
    assert_eq!(
        view.trade.count_line.as_deref(),
        Some("The search asks for two: one prefix and one suffix.")
    );
    app.shutdown();
}

#[test]
fn trade_fractured_mode_marks_a_modifier_without_a_fractured_stat() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    let view = choose(&app, JEWELS, SAPPHIRE, None, &[]);
    // Every row says whether it can be searched fractured, in either mode.
    assert_eq!(
        row(&view, MANA_ON_KILL).fractured_reason.as_deref(),
        Some(NO_FRACTURED_STAT)
    );
    assert_eq!(
        NO_FRACTURED_STAT,
        "no fractured stat for this modifier on the trade site"
    );
    let others: Vec<&TradeModView> = view
        .trade
        .prefixes
        .iter()
        .chain(&view.trade.suffixes)
        .filter(|r| r.mod_id != MANA_ON_KILL)
        .collect();
    assert!(!others.is_empty());
    assert!(others.iter().all(|r| r.fractured_reason.is_none()));

    // In the fractured mode a new pick of it is refused, nothing changed.
    let mut sel = view.trade.selection.clone();
    set_fractured(&mut sel, true);
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.search_for, TradeSearchFor::Fractured);
    sel.picks = vec![pick(MANA_ON_KILL, None)];
    let view = app.set_trade_search(&sel);
    assert!(view.trade.selection.picks.is_empty());
    let (kind, text) = status(&view);
    assert_eq!(kind, StatusKind::Error);
    assert!(text.ends_with(&format!("{NO_FRACTURED_STAT}.")), "{text}");

    // Control: the magic search takes it.
    set_fractured(&mut sel, false);
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks, vec![pick(MANA_ON_KILL, None)]);
    assert!(view.trade.can_search);

    // Switching to the fractured mode with it picked keeps it, and says why
    // there is no link.
    set_fractured(&mut sel, true);
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.selection.picks, vec![pick(MANA_ON_KILL, None)]);
    assert!(view.trade.link.is_none() && !view.trade.can_search);
    let why = view.trade.why_not.as_ref().unwrap();
    assert_eq!(why.kind, StatusKind::Error);
    assert_eq!(
        why.text,
        format!("Recover #% of maximum Mana on Kill: {NO_FRACTURED_STAT}.")
    );
    app.shutdown();
    let log = trade_lines(tmp.path());
    assert!(
        log.contains(&"trade: refused: a modifier with no fractured stat".to_string()),
        "{log:?}"
    );
}

#[test]
fn trade_rows_say_where_their_weight_comes_from() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    // Both sides hold tiers weighed by Craft of Exile 2: the prefixes the
    // damage modifiers the game's patch 1.0.1 changed, the suffixes also
    // tiers poe2db shows only its placeholder for.
    for id in [LIFE, FIRE] {
        let said = row(&view, id).weight_from.clone().unwrap();
        let dates = said
            .strip_prefix("weight: pre-1.0, poe2db fetched ")
            .and_then(|d| d.split_once("; Craft of Exile 2 read "))
            .unwrap_or_else(|| panic!("{said}"));
        assert_eq!((dates.0.len(), dates.1.len()), (10, 10), "ISO dates: {said}");
    }
    // Every real weight says where it comes from; a default says why instead.
    for r in view.trade.prefixes.iter().chain(&view.trade.suffixes) {
        assert_eq!(
            r.weight_from.is_some(),
            r.weight_source == TradeWeightSource::Spawn,
            "{r:?}"
        );
    }
    let view = choose(&app, JEWELS, SAPPHIRE, None, &[]);
    assert!(view
        .trade
        .prefixes
        .iter()
        .chain(&view.trade.suffixes)
        .all(|r| r.weight_from.is_none() && r.default_reason.is_some()));
    app.shutdown();
}

/// Every weight of a dagger is poe2db's own, from after 1.0: its rows name
/// the page and neither an age nor a second source. The control: the
/// prefixes of gloves, poe2db's alone too, are from before 1.0.
#[test]
fn a_dagger_row_names_poe2db_without_pre_1_0() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let view = choose(&app, "Daggers", "Cinquedea", None, &[]);
    let rows: Vec<&TradeModView> = view.trade.prefixes.iter().chain(&view.trade.suffixes).collect();
    assert!(rows.len() > 20, "{}", rows.len());
    for r in rows {
        let said = r.weight_from.as_deref().unwrap_or_else(|| panic!("{r:?}"));
        let date = said.strip_prefix("weight: poe2db fetched ").unwrap_or_else(|| panic!("{said}"));
        assert_eq!(date.len(), 10, "an ISO date: {said}");
    }
    let view = choose(&app, GLOVES, "Adherent Cuffs", None, &[]);
    let life = row(&view, LIFE).weight_from.clone().unwrap();
    let date = life.strip_prefix("weight: pre-1.0, poe2db fetched ").unwrap_or_else(|| panic!("{life}"));
    assert_eq!(date.len(), 10, "an ISO date: {life}");
    app.shutdown();
}

// --- 1.0.2: filled from the craft, the craft's modifiers first -------------

/// The whittled ring's base type (`01-start`).
const AMETHYST_RING: &str = "Amethyst Ring";
/// A desecrated prefix rings take: never searchable on the site.
const DESECRATED: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";

/// The closed panel's selection opened, as the page sends it.
fn open_panel(app: &App) -> View {
    let mut sel = app.get_view().trade.selection;
    sel.open = true;
    app.set_trade_search(&sel)
}

fn close_panel(app: &App) -> View {
    let mut sel = app.get_view().trade.selection;
    sel.open = false;
    app.set_trade_search(&sel)
}

/// Baseline, kept: with no craft (nothing grabbed, or an item with no
/// target) opening the panel stores what the page sent, as in 1.0.1, and
/// no craft list exists.
#[test]
fn trade_fill_baseline_without_a_craft() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let view = open_panel(&app);
    let mut want = TradeSelection::default();
    want.open = true;
    assert_eq!(view.trade.selection, want);
    assert!(view.trade.craft_mods.is_empty() && view.trade.craft_mods_help.is_none());
    close_panel(&app);
    // An item grabbed, its targets cleared: still nothing filled.
    app.grab_text(Some(&ring("01-start")));
    let set = app.set_targets(&[]);
    assert!(set.craft.planning.as_ref().unwrap().targets.is_empty());
    let view = open_panel(&app);
    assert_eq!(view.trade.selection, want);
    assert!(view.trade.craft_mods.is_empty());
    // A selection made by hand reads as before.
    let view = choose(&app, RINGS, SAPPHIRE_RING, Some(75), &ring_picks());
    assert_eq!(view.trade.selection.picks, ring_picks());
    assert_eq!(view.trade.selection.bases, [SAPPHIRE_RING]);
    assert!(view.trade.craft_mods.is_empty());
    app.shutdown();
}

/// Opening the closed panel while the craft plans with targets fills it:
/// the item's class and base type, one pick per target the base offers at
/// its floor in force, no item level, *Search for* and *Match* as sent;
/// the status line counts what was filled and what was left out.
#[test]
fn trade_opens_filled_from_the_craft() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    let mut targets = ring_targets();
    targets.push(ch_app::ch_engine::Target::new(DESECRATED, None));
    let set = app.set_targets(&targets);
    assert_eq!(
        set.craft.planning.as_ref().unwrap().targets.len(),
        4,
        "{:?}",
        set.status
    );
    // Sent with the fractured search on and Both slots off: both kept.
    let mut sel = app.get_view().trade.selection;
    sel.open = true;
    sel.both_slots = false;
    set_fractured(&mut sel, true);
    sel.item_level = Some(80);
    let view = app.set_trade_search(&sel);
    let got = &view.trade.selection;
    assert!(got.open);
    assert_eq!(got.class.as_deref(), Some(RINGS));
    assert_eq!(got.bases, [AMETHYST_RING]);
    assert_eq!(got.item_level, None);
    assert!(!got.both_slots && got.search_for == TradeSearchFor::Fractured);
    let want: Vec<TradePickChoice> = RING_TARGETS.iter().map(|id| pick(id, Some(3))).collect();
    assert_eq!(got.picks, want);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Filled from the craft: 3 modifiers at their floors. Left out: 1 desecrated."
                .to_string()
        )
    );
    // The panel shows the craft's targets as their own list.
    assert_eq!(view.trade.craft_mods.len(), 3);

    // A flexible target is filled at its floor in force, not "any tier".
    close_panel(&app);
    let view = app.set_targets(&[ch_app::ch_engine::Target::new(FIRE, None)]);
    let in_force = view.craft.planning.as_ref().unwrap().targets[0].floor_in_force;
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks, [pick(FIRE, Some(in_force))]);
    assert_eq!(
        status(&view).1,
        "Filled from the craft: 1 modifier at its floor."
    );
    app.shutdown();
}

/// After a fill the selection is the user's: edited, closed and reopened,
/// it stays as edited while the craft is the same; a changed craft fills
/// it again.
#[test]
fn trade_reopen_keeps_an_edited_selection() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let filled = open_panel(&app).trade.selection;
    assert_eq!(filled.picks.len(), 3);
    // Edited: one pick removed, an item level typed.
    let mut edited = filled.clone();
    edited.picks.pop();
    edited.item_level = Some(70);
    app.set_trade_search(&edited);
    close_panel(&app);
    let view = open_panel(&app);
    assert_eq!(view.trade.selection, edited, "the edit survives a reopen");
    assert!(view
        .status
        .as_ref()
        .is_none_or(|s| !s.text.starts_with("Filled from the craft")));
    // While open, the craft changing does not touch the selection...
    let mut lower = ring_targets();
    lower[0].floor = Some(4);
    app.set_targets(&lower);
    assert_eq!(app.get_view().trade.selection, edited);
    // ...and the next open fills from the changed craft.
    close_panel(&app);
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks[0], pick(RING_TARGETS[0], Some(4)));
    assert_eq!(view.trade.selection.picks.len(), 3);
    assert_eq!(view.trade.selection.item_level, None);
    app.shutdown();
}

/// The start weight (1 in N) the craft list ranks `id` by: at its floor in
/// force on the planning view, at the item level of `text`; `None` for a
/// default weight.
fn craft_rank(view: &View, text: &str, id: &str) -> Option<f64> {
    let item = ch_app::ch_engine::ch_item::parse(text).unwrap();
    let level = item.item_level.as_ref().map(|l| l.value);
    let floor = view
        .craft
        .planning
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .find(|t| t.mod_id == id)
        .map(|t| t.floor_in_force);
    let data = ch_app::ch_data::class_data_by_name(RINGS).unwrap();
    ch_app::ch_data::start_weight(data, "all", level, id, floor)
        .ok()
        .filter(|w| w.source != ch_app::ch_data::WeightSource::Default)
        .map(|w| w.weight)
}

/// The craft's targets the base offers are a list of their own, rarest
/// first (the highest 1-in-N start weight at the craft's floor in force),
/// a default weight last; they leave the Prefixes and Suffixes lists, and
/// keep their rows' fields. In the fractured search the list has its help
/// line.
#[test]
fn trade_craft_mods_lead_by_weight() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    // A prefix and the three resistances: both sides.
    let mut targets = vec![ch_app::ch_engine::Target::new(LIFE, Some(3))];
    targets.extend(ring_targets());
    app.set_targets(&targets);
    let view = open_panel(&app);
    let t = &view.trade;
    let ids: Vec<&str> = t.craft_mods.iter().map(|r| r.mod_id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    let mut want: Vec<&str> = targets.iter().map(|t| t.mod_id.as_str()).collect();
    want.sort_unstable();
    assert_eq!(sorted, want);
    // Rarest first, a default weight last, ties in target order.
    let text = ring("01-start");
    let planned = app.get_view();
    let key = |r: &TradeModView| {
        let w = craft_rank(&planned, &text, &r.mod_id);
        (w.is_none(), -w.unwrap_or(0.0))
    };
    for pair in t.craft_mods.windows(2) {
        let (a, b) = (key(&pair[0]), key(&pair[1]));
        assert!(a.0 < b.0 || (a.0 == b.0 && a.1 <= b.1), "{ids:?}");
        if a == b {
            let place = |id: &str| targets.iter().position(|t| t.mod_id == id).unwrap();
            assert!(place(&pair[0].mod_id) < place(&pair[1].mod_id), "{ids:?}");
        }
    }
    // Out of the side lists; the rows are the side lists' rows.
    assert!(t
        .prefixes
        .iter()
        .chain(&t.suffixes)
        .all(|r| !ids.contains(&r.mod_id.as_str())));
    let row = t.craft_mods.iter().find(|r| r.mod_id == LIFE).unwrap();
    assert!(row.picked && !row.text.is_empty() && !row.floors.is_empty());
    assert!(t.craft_mods_help.is_none(), "no help line in the magic search");
    // The fractured search: the help line.
    let mut sel = t.selection.clone();
    set_fractured(&mut sel, true);
    sel.picks.truncate(1);
    let view = app.set_trade_search(&sel);
    assert_eq!(
        view.trade.craft_mods_help.as_deref(),
        Some(ch_app::CRAFT_MODS_FRACTURED_HELP)
    );
    // The control: another class has no craft list, and its rows are all
    // in the side lists.
    let mut other = view.trade.selection.clone();
    other.class = Some("Belts".to_string());
    other.bases.clear();
    other.picks.clear();
    let view = app.set_trade_search(&other);
    assert!(view.trade.craft_mods.is_empty() && view.trade.craft_mods_help.is_none());
    app.shutdown();
}

/// The craft list ranks by the start weight at the craft's floor in force,
/// not by the row's shown weight: a pick edited to another floor (or
/// unpicked) changes the shown weight and leaves the order alone, so the
/// list cannot disagree with the craft window's measure.
#[test]
fn trade_craft_mods_rank_by_the_floor_in_force() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let text = ring("01-start");
    app.grab_text(Some(&text));
    let mut targets = vec![ch_app::ch_engine::Target::new(LIFE, Some(3))];
    targets.extend(ring_targets());
    app.set_targets(&targets);
    let view = open_panel(&app);
    let order = |v: &View| -> Vec<String> {
        v.trade.craft_mods.iter().map(|r| r.mod_id.clone()).collect()
    };
    let before = order(&view);
    let planned = app.get_view();
    let ranks: Vec<Option<f64>> = before.iter().map(|id| craft_rank(&planned, &text, id)).collect();
    for pair in ranks.windows(2) {
        let key = |w: Option<f64>| (w.is_none(), -w.unwrap_or(0.0));
        let (a, b) = (key(pair[0]), key(pair[1]));
        assert!(a.0 < b.0 || (a.0 == b.0 && a.1 <= b.1), "{before:?} {ranks:?}");
    }
    // The last row's pick edited to its best tier, the first unpicked: the
    // shown weights move, the order does not.
    let mut sel = view.trade.selection.clone();
    let last = before.last().unwrap().clone();
    let first = before[0].clone();
    for p in sel.picks.iter_mut() {
        if p.mod_id == last {
            p.floor = Some(1);
        }
    }
    sel.picks.retain(|p| p.mod_id != first);
    let edited = app.set_trade_search(&sel);
    let shown = |v: &View, id: &str| {
        v.trade.craft_mods.iter().find(|r| r.mod_id == id).unwrap().weight.clone()
    };
    assert_ne!(shown(&edited, &last), shown(&view, &last), "the shown weight moved");
    assert_eq!(order(&edited), before);
    app.shutdown();
}

/// In the fractured search the craft list's help line no longer tells the
/// player to fracture the rarest: it says the list leads with the rarest
/// and points at the craft window's fractured-base note for the best route.
#[test]
fn trade_fractured_help_points_at_the_note() {
    let help = ch_app::CRAFT_MODS_FRACTURED_HELP;
    assert!(!help.contains("Fracture the rarest one"), "{help}");
    assert!(help.contains("rarest"), "{help}");
    assert!(help.contains("fractured-base note") && help.contains("best route"), "{help}");
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let mut sel = open_panel(&app).trade.selection;
    set_fractured(&mut sel, true);
    sel.picks.truncate(1);
    let view = app.set_trade_search(&sel);
    assert_eq!(view.trade.craft_mods_help.as_deref(), Some(help));
    app.shutdown();
}

// --- Essence-only targets (1.0.2) ---------------------------------------------

const TALISMANS: &str = "Talismans";
const ICE: &str = "essence-prefix-perfect-essence-of-ice";
const T_COLD: &str = "prefix-adds-to-cold-damage";
const T_INT: &str = "suffix-to-intelligence";

/// The owner's Talisman (`tests/items/talisman-owner.txt`), planned with the
/// fractured Cold Damage, Intelligence and, with `ice`, Perfect Essence of
/// Ice's essence-only modifier.
fn talisman_craft(app: &App, ice: bool) {
    app.grab_text(Some(&belt("talisman-owner")));
    let mut list = vec![
        ch_app::ch_engine::Target::new(T_COLD, Some(6)),
        ch_app::ch_engine::Target::new(T_INT, None),
    ];
    if ice {
        list.insert(1, ch_app::ch_engine::Target::new(ICE, None));
    }
    let set = app.set_targets(&list);
    assert_eq!(set.craft.planning.as_ref().unwrap().targets.len(), list.len(), "{:?}", set.status);
}

/// A fill leaves an essence-only target out, as its own part of the "Left
/// out:" line: no stat id searches for it. The control: without it the line
/// has no such part.
#[test]
fn trade_fill_leaves_out_an_essence_only_target() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    talisman_craft(&app, true);
    let view = open_panel(&app);
    let got = &view.trade.selection;
    assert_eq!(got.class.as_deref(), Some(TALISMANS));
    let picked: Vec<&str> = got.picks.iter().map(|p| p.mod_id.as_str()).collect();
    assert_eq!(picked, [T_COLD, T_INT]);
    let (kind, line) = status(&view);
    assert_eq!(kind, StatusKind::Info);
    assert!(line.contains("Left out: 1 only an essence adds."), "{line}");
    app.shutdown();

    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    talisman_craft(&app, false);
    let view = open_panel(&app);
    let line = status(&view).1;
    assert!(!line.contains("only an essence"), "{line}");
    assert_eq!(line, "Filled from the craft: 2 modifiers at their floors.");
    app.shutdown();
}

/// While the panel's class is the craft's, an essence-only target is a
/// `not_searchable` row whose reason says the trade site's stat list has no
/// id for it; it is no pick row and not in the craft's list. The control:
/// the craft's ordinary targets are not in `not_searchable`.
#[test]
fn trade_essence_only_row_says_it_has_no_search_id() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    talisman_craft(&app, true);
    let view = open_panel(&app);
    app.shutdown();
    let rows: Vec<_> = view.trade.not_searchable.iter().filter(|r| r.mod_id == ICE).collect();
    assert_eq!(rows.len(), 1, "{:?}", view.trade.not_searchable);
    assert_eq!(rows[0].reason, ESSENCE_ONLY_NO_SEARCH_ID);
    assert!(ESSENCE_ONLY_NO_SEARCH_ID.to_lowercase().contains("essence"));
    assert!(ESSENCE_ONLY_NO_SEARCH_ID.contains("no id"));
    assert_eq!(rows[0].text, "Gain #% of Damage as Extra Cold Damage");
    let everywhere = view
        .trade
        .prefixes
        .iter()
        .chain(&view.trade.suffixes)
        .chain(&view.trade.craft_mods);
    assert!(everywhere.clone().all(|r| r.mod_id != ICE));
    assert!(view.trade.not_searchable.iter().all(|r| r.mod_id != T_COLD && r.mod_id != T_INT));
    // The craft's two ordinary targets lead as the craft's list.
    assert_eq!(view.trade.craft_mods.len(), 2, "{:?}", view.trade.craft_mods);
}

/// The same for a target only an alloy adds (1.0.7), which the "Left out:"
/// line and the row's reason call an alloy's.
#[test]
fn trade_names_an_alloy_only_target_as_an_alloys() {
    let swift = "essence-suffix-swift-alloy";
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&slots_item("reroll-swap-lowest-loss")));
    app.set_targets(&[
        ch_app::ch_engine::Target::new("prefix-to-maximum-mana", Some(4)),
        ch_app::ch_engine::Target::new(swift, None),
    ]);
    let view = open_panel(&app);
    app.shutdown();
    let line = status(&view).1;
    assert!(line.contains("Left out: 1 only an alloy adds."), "{line}");
    let rows: Vec<_> = view.trade.not_searchable.iter().filter(|r| r.mod_id == swift).collect();
    assert_eq!(rows.len(), 1, "{:?}", view.trade.not_searchable);
    assert_eq!(rows[0].reason, ALLOY_ONLY_NO_SEARCH_ID);
    assert!(rows[0].reason.starts_with("Only an alloy adds it") && rows[0].reason.contains("no id"));
}

// --- Several bases, any base and a base to finish a craft ---------------------

/// Puts the selection in the fractured search, or back in the magic one.
fn set_fractured(sel: &mut TradeSelection, on: bool) {
    sel.search_for = if on {
        TradeSearchFor::Fractured
    } else {
        TradeSearchFor::Magic
    };
}

/// The links of one chosen base, both searches, as the released app opened
/// them, byte for byte but for the magic one's two weights, worked out again
/// on 2026-12-24 from the weights of the game's patch 1.0.1.
#[test]
fn trade_one_base_links_are_unchanged_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let picks = [pick(LIFE, Some(3)), pick(FIRE, None)];
    let view = choose(&app, RINGS, SAPPHIRE_RING, None, &picks);
    let magic = view.trade.link.clone().unwrap();
    assert_eq!(magic, "https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast?q=%7B%22query%22%3A%7B%22filters%22%3A%7B%22misc_filters%22%3A%7B%22filters%22%3A%7B%22corrupted%22%3A%7B%22option%22%3A%22false%22%7D%7D%7D%2C%22type_filters%22%3A%7B%22filters%22%3A%7B%22ilvl%22%3A%7B%22min%22%3A38%7D%2C%22rarity%22%3A%7B%22option%22%3A%22magic%22%7D%7D%7D%7D%2C%22stats%22%3A%5B%7B%22filters%22%3A%5B%7B%22id%22%3A%22explicit.stat_3299347043%22%2C%22value%22%3A%7B%22min%22%3A80%7D%7D%2C%7B%22id%22%3A%22explicit.stat_3372524247%22%7D%5D%2C%22type%22%3A%22count%22%2C%22value%22%3A%7B%22min%22%3A2%7D%7D%2C%7B%22filters%22%3A%5B%7B%22id%22%3A%22explicit.stat_3299347043%22%2C%22value%22%3A%7B%22weight%22%3A0.4242%7D%7D%2C%7B%22id%22%3A%22explicit.stat_3372524247%22%2C%22value%22%3A%7B%22weight%22%3A0.535%7D%7D%5D%2C%22type%22%3A%22weight%22%2C%22value%22%3A%7B%7D%7D%5D%2C%22status%22%3A%7B%22option%22%3A%22online%22%7D%2C%22type%22%3A%22Sapphire%20Ring%22%7D%2C%22sort%22%3A%7B%22statgroup.1%22%3A%22desc%22%7D%7D");
    app.open_trade_search();
    let mut sel = view.trade.selection;
    sel.item_level = Some(75);
    set_fractured(&mut sel, true);
    app.set_trade_search(&sel);
    sel.picks.truncate(1);
    let view = app.set_trade_search(&sel);
    let fractured = view.trade.link.clone().unwrap();
    assert_eq!(fractured, "https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast?q=%7B%22query%22%3A%7B%22filters%22%3A%7B%22misc_filters%22%3A%7B%22filters%22%3A%7B%22corrupted%22%3A%7B%22option%22%3A%22false%22%7D%2C%22fractured_item%22%3A%7B%22option%22%3A%22true%22%7D%7D%7D%2C%22type_filters%22%3A%7B%22filters%22%3A%7B%22ilvl%22%3A%7B%22min%22%3A75%7D%2C%22rarity%22%3A%7B%22option%22%3A%22rare%22%7D%7D%7D%7D%2C%22stats%22%3A%5B%7B%22filters%22%3A%5B%7B%22id%22%3A%22fractured.stat_3299347043%22%2C%22value%22%3A%7B%22min%22%3A80%7D%7D%5D%2C%22type%22%3A%22and%22%7D%5D%2C%22status%22%3A%7B%22option%22%3A%22online%22%7D%2C%22type%22%3A%22Sapphire%20Ring%22%7D%2C%22sort%22%3A%7B%22price%22%3A%22asc%22%7D%7D");
    app.open_trade_search();
    assert_eq!(shell.rec().opened, [magic, fractured]);
    app.shutdown();
}

/// A fill from a grabbed item leaves *Search for* as it was, in either mode.
#[test]
fn trade_grabbed_craft_keeps_the_search_mode_baseline() {
    for on in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let app = start(tmp.path(), &FakeShell::default());
        app.grab_text(Some(&ring("01-start")));
        app.set_targets(&ring_targets());
        let mut sent = app.get_view().trade.selection;
        sent.open = true;
        set_fractured(&mut sent, on);
        let view = app.set_trade_search(&sent);
        assert!(status(&view).1.starts_with("Filled from the craft"));
        let mut want = sent.clone();
        set_fractured(&mut want, on);
        want.picks = view.trade.selection.picks.clone();
        want.class = view.trade.selection.class.clone();
        want.bases = view.trade.selection.bases.clone();
        assert_eq!(view.trade.selection, want, "{on}");
        assert_eq!(want.picks.len(), 3);
        app.shutdown();
    }
}

const RUBY_RING: &str = "Ruby Ring";
const GLOVES: &str = "Gloves";
const ARMOUR: &str = "prefix-increased-armour";
const EVASION: &str = "prefix-increased-evasion-rating";
const PHYS: &str = "prefix-adds-to-physical-damage-to-attacks";
const CHAOS: &str = "suffix-to-chaos-resistance";
/// Three targets a ring can be finished with from a magic and from a rare
/// base that has one of them, and four only from a rare one.
const THREE: [(&str, u32); 3] = [(LIFE, 2), (CHAOS, 3), (FIRE, 3)];
const FOUR: [(&str, u32); 4] = [(LIFE, 3), (PHYS, 3), (CHAOS, 3), (FIRE, 3)];

fn floors(list: &[(&str, u32)]) -> Vec<TradePickChoice> {
    list.iter().map(|(id, f)| pick(id, Some(*f))).collect()
}

fn wanted(list: &[(&str, u32)]) -> Vec<ch_app::ch_engine::Target> {
    list.iter()
        .map(|(id, f)| ch_app::ch_engine::Target::new(*id, Some(*f)))
        .collect()
}

/// The open panel's selection for `class` with every base type of `bases`,
/// or any with none, and `picks`.
fn over(class: &str, bases: &[&str], picks: &[TradePickChoice]) -> TradeSelection {
    TradeSelection {
        open: true,
        class: Some(class.to_string()),
        bases: bases.iter().map(|b| b.to_string()).collect(),
        any_base: bases.is_empty(),
        picks: picks.to_vec(),
        ..TradeSelection::default()
    }
}

/// Sends `sel` as the page builds it up: the class alone, then the bases,
/// then the rest.
fn send(app: &App, sel: &TradeSelection) -> View {
    let class_only = TradeSelection {
        bases: Vec::new(),
        any_base: false,
        picks: Vec::new(),
        ..sel.clone()
    };
    app.set_trade_search(&class_only);
    app.set_trade_search(&TradeSelection {
        picks: Vec::new(),
        ..sel.clone()
    });
    app.set_trade_search(sel)
}

fn app_notes(app: &App, sel: &TradeSelection) -> Vec<String> {
    app.set_trade_search(sel).trade.search_notes
}

fn rarity_asked(link: &str) -> String {
    let (_, query) = split_link(link);
    let filters = &query["query"]["filters"]["type_filters"]["filters"];
    filters["rarity"]["option"].as_str().unwrap().to_string()
}

fn why(view: &View) -> (StatusKind, String) {
    let why = view.trade.why_not.as_ref().expect("why there is no link");
    (why.kind, why.text.clone())
}

fn searched(view: &View) -> Vec<&str> {
    view.trade
        .searches
        .iter()
        .map(|s| s.base.as_str())
        .collect()
}

#[test]
fn trade_several_bases_give_one_link_each() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let names = [SAPPHIRE_RING, RUBY_RING, "Gold Ring"];
    for mode in [TradeSearchFor::Magic, TradeSearchFor::CraftStart] {
        // Each base alone: one search and its link, the one the button opens.
        let mut alone: Vec<TradeBaseView> = Vec::new();
        for name in names {
            let mut sel = over(RINGS, &[name], &ring_picks());
            sel.search_for = mode;
            let view = send(&app, &sel);
            assert_eq!(searched(&view), [name]);
            assert_eq!(view.trade.link, view.trade.searches[0].link);
            assert!(view.trade.can_search);
            alone.push(view.trade.searches[0].clone());
        }
        // Together: the same three, in the order chosen, a repeat once.
        let mut sel = over(RINGS, &names, &ring_picks());
        sel.search_for = mode;
        sel.bases.push(RUBY_RING.to_string());
        let view = send(&app, &sel);
        assert_eq!(view.trade.selection.bases, names);
        assert_eq!(view.trade.searches, alone);
        for (s, name) in view.trade.searches.iter().zip(names) {
            assert_eq!(s.why_not, None);
            let (_, query) = split_link(s.link.as_deref().unwrap());
            assert_eq!(query["query"]["type"], name);
        }
        assert!(view.trade.count_line.is_some());
        // No one link, and nothing wrong: each base has its button.
        assert_eq!((&view.trade.link, view.trade.can_search), (&None, false));
        assert_eq!(view.trade.why_not, None);
        let view = app.open_trade_search();
        assert_eq!(
            status(&view),
            (
                StatusKind::Error,
                "Trade search not opened: each base type has its own search: open one of them."
                    .to_string()
            )
        );
    }
    assert!(shell.rec().opened.is_empty());
    app.shutdown();
}

#[test]
fn trade_open_base_opens_only_a_link_the_app_built() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    // Nothing chosen yet.
    app.open_trade_base(RUBY_RING);
    assert!(shell.rec().opened.is_empty());

    let view = send(
        &app,
        &over(RINGS, &[SAPPHIRE_RING, RUBY_RING], &ring_picks()),
    );
    let link = view.trade.searches[1].link.clone().unwrap();
    // Any value but a chosen base's name opens nothing and is not repeated.
    for other in [
        "https://example.com/",
        TRADE_SEARCH_URL,
        link.as_str(),
        "Gold Ring",
        "ruby ring",
        "Ruby Ring ",
        "",
    ] {
        let view = app.open_trade_base(other);
        assert_eq!(
            status(&view),
            (
                StatusKind::Error,
                "Trade search not opened: that base type is not one of the searches.".to_string()
            ),
            "{other}"
        );
    }
    assert!(shell.rec().opened.is_empty());

    // Control: the chosen one opens the link the view shows, and no other.
    let view = app.open_trade_base(RUBY_RING);
    assert_eq!(status(&view).0, StatusKind::Info);
    assert_eq!(shell.rec().opened, [link.clone()]);
    // An error that quotes the link is not repeated either.
    shell.rec().open_fails = Some(format!("cannot open {link}"));
    let view = app.open_trade_base(RUBY_RING);
    assert_eq!(
        status(&view).1,
        "Couldn't open the browser: cannot open the trade search."
    );
    app.shutdown();
    let log = trade_lines(tmp.path());
    assert!(log.contains(&"trade: refused: not a base type of the searches".to_string()));
    let all = diag_lines(tmp.path()).join("\n");
    assert!(
        !all.contains("example.com") && !all.contains("Ring"),
        "{all}"
    );
}

#[test]
fn trade_a_base_that_lacks_a_pick_is_named_and_not_opened() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    // Armour, Armour and Evasion gloves.
    let (mitts, bracers) = ("Ancient Mitts", "Barbed Bracers");
    let two = [pick(LIFE, None), pick(ARMOUR, None)];
    let mut sel = over(GLOVES, &[mitts, "Bolstered Mitts", bracers], &two);
    let view = send(&app, &sel);
    assert_eq!(view.trade.selection.picks, two, "the pick is not dropped");
    assert_eq!(row(&view, ARMOUR).lacked_by, [bracers]);
    assert!(row(&view, LIFE).lacked_by.is_empty());
    let greyed = &view.trade.searches[2];
    assert_eq!(
        (
            greyed.base.as_str(),
            &greyed.link,
            greyed.why_not.as_deref()
        ),
        (bracers, &None, Some("Cannot roll #% increased Armour."))
    );
    assert!(view.trade.searches[..2].iter().all(|s| s.link.is_some()));
    let view = app.open_trade_base(bracers);
    assert_eq!(
        status(&view).1,
        "Trade search not opened: cannot roll #% increased Armour."
    );
    assert!(shell.rec().opened.is_empty());

    // One base left that fits: the search button has one link to open.
    sel.bases.remove(1);
    let view = app.set_trade_search(&sel);
    assert!(view.trade.can_search);
    assert_eq!(view.trade.link, view.trade.searches[0].link);
    app.open_trade_search();
    assert_eq!(shell.rec().opened.last(), view.trade.link.as_ref());

    // None fits: each says what it lacks.
    sel.picks.push(pick(EVASION, None));
    let view = app.set_trade_search(&sel);
    assert_eq!(
        why(&view),
        (
            StatusKind::Error,
            "None of the chosen base types can roll every pick.".to_string()
        )
    );
    let whys: Vec<_> = view
        .trade
        .searches
        .iter()
        .map(|s| s.why_not.clone().unwrap())
        .collect();
    assert_eq!(
        whys,
        [
            "Cannot roll #% increased Evasion Rating.",
            "Cannot roll #% increased Armour."
        ]
    );
    let opened = shell.rec().opened.len();
    app.open_trade_search();
    assert_eq!(shell.rec().opened.len(), opened);

    app.shutdown();
}

#[test]
fn trade_more_than_ten_bases_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let all = send(&app, &over(RINGS, &[SAPPHIRE_RING], &ring_picks()))
        .trade
        .bases;
    assert_eq!(MAX_TRADE_BASES, 10);
    let mut sel = over(RINGS, &[], &ring_picks());
    sel.any_base = false;
    sel.bases = all[..10].to_vec();
    let ten = app.set_trade_search(&sel);
    assert_eq!(ten.trade.searches.len(), 10);
    assert!(!ten.trade.can_add_base);
    assert_eq!(
        ten.trade.base_limit.as_deref(),
        Some("At most 10 base types in one search.")
    );
    sel.bases = all[..11].to_vec();
    let view = app.set_trade_search(&sel);
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Trade search not changed: at most 10 base types in one search.".to_string()
        )
    );
    assert_eq!(view.trade, ten.trade, "nothing changed");
    // Nine leave room for one.
    sel.bases = all[..9].to_vec();
    let view = app.set_trade_search(&sel);
    assert!(view.trade.can_add_base && view.trade.base_limit.is_none());
    // An unknown one among several refuses them whole.
    sel.bases.push("Iron Mitts".to_string());
    let refused = app.set_trade_search(&sel);
    assert_eq!(refused.trade, view.trade);
    app.shutdown();
    assert!(trade_lines(tmp.path()).contains(&"trade: refused: too many base types".to_string()));
}

#[test]
fn trade_any_base_gives_one_class_link() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let category = |view: &View| {
        let (_, query) = split_link(view.trade.link.as_deref().expect("a link"));
        assert_eq!(query["query"].get("type"), None);
        let filters = &query["query"]["filters"];
        (
            filters["type_filters"]["filters"]["category"]["option"].clone(),
            filters["equipment_filters"].clone(),
        )
    };
    // Any ring: the class, one link, nothing to skip. A base sent with *any*
    // is not kept.
    let mut sel = over(RINGS, &[], &ring_picks());
    sel.bases = vec![RUBY_RING.to_string()];
    let view = send(&app, &sel);
    assert!(view.trade.selection.any_base && view.trade.selection.bases.is_empty());
    assert_eq!(category(&view), (json!("accessory.ring"), Value::Null));
    assert!(view.trade.searches.is_empty() && view.trade.skip_line.is_none());
    assert!(view.trade.can_search);
    app.open_trade_search();
    assert_eq!(shell.rec().opened.last(), view.trade.link.as_ref());
    // It has no base type's search to open.
    app.open_trade_base(RUBY_RING);
    assert_eq!(shell.rec().opened.len(), 1);

    // Gloves only some kinds of which fit: the site is asked for armour, and
    // the hybrids it still shows are named.
    let view = send(
        &app,
        &over(GLOVES, &[], &[pick(LIFE, None), pick(ARMOUR, None)]),
    );
    assert_eq!(
        category(&view),
        (
            json!("armour.gloves"),
            json!({ "filters": { "ar": { "min": 1 } } })
        )
    );
    assert_eq!(
        view.trade.skip_line.as_deref(),
        Some("Skip these in the results, which cannot roll every pick: Armour and Evasion; Armour and Energy Shield.")
    );
    assert!(row(&view, ARMOUR)
        .lacked_by
        .contains(&"Evasion".to_string()));

    // No kind fits: refused with the reason.
    let view = send(
        &app,
        &over(GLOVES, &[], &[pick(ARMOUR, None), pick(EVASION, None)]),
    );
    assert_eq!(
        why(&view),
        (
            StatusKind::Error,
            "No Gloves base can roll all 2 modifiers together: remove one.".to_string()
        )
    );
    assert!(view.trade.link.is_none() && view.trade.searches.is_empty());
    app.open_trade_search();
    assert_eq!(shell.rec().opened.len(), 1);

    // Jewels only some of which fit: one link for each that does.
    let view = send(
        &app,
        &over(JEWELS, &[], &[pick("prefix-to-maximum-rage", None)]),
    );
    assert_eq!(searched(&view), ["Diamond", "Ruby"]);
    assert!(view.trade.link.is_none() && view.trade.why_not.is_none());
    app.open_trade_base("Ruby");
    assert_eq!(
        shell.rec().opened.last(),
        view.trade.searches[1].link.as_ref()
    );
    app.open_trade_base("Emerald");
    assert_eq!(shell.rec().opened.len(), 2);
    app.shutdown();
}

/// A craft planned on an item nobody holds opens the panel on its base, in
/// the search for a base to finish it; so does the same craft filled before
/// from a grabbed item.
#[test]
fn trade_imaginary_craft_opens_in_craft_start_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    app.set_targets(&wanted(&THREE));
    let view = open_panel(&app);
    let want = TradeSelection {
        search_for: TradeSearchFor::CraftStart,
        strength: StartStrength::AsGoodAsHardest,
        ..over(RINGS, &[SAPPHIRE_RING], &floors(&THREE))
    };
    assert_eq!(view.trade.selection, want);
    assert_eq!(
        status(&view).1,
        "Filled from the craft: 3 modifiers at their floors."
    );
    assert_eq!(
        view.trade.count_line.as_deref(),
        Some("The search asks for a magic or rare base with at least one of your picks at its floor or better, worth at least as much as the hardest of them alone: a weighted sum of 257 or more. The hardest is the pick worth the most at its floor. Results come cheapest first.")
    );
    assert_eq!(view.trade.search_notes, [CRAFT_START_CHECK]);
    assert_eq!(
        view.trade.searches[0].asks.as_deref(),
        Some("Magic or rare, a sum of 257 or more")
    );

    // The strengths: their counts and whether a sum is asked for.
    for (strength, count, sum) in [
        (StartStrength::AtLeastOne, 1, false),
        (StartStrength::TwoOrMore, 2, true),
    ] {
        let mut sel = want.clone();
        sel.strength = strength;
        let view = app.set_trade_search(&sel);
        let (_, query) = split_link(view.trade.link.as_deref().unwrap());
        let stats = &query["query"]["stats"];
        assert_eq!(stats[0]["value"]["min"], count);
        assert_eq!(stats[1]["value"].get("min").is_some(), sum);
        let line = view.trade.count_line.unwrap();
        assert_eq!(line.contains("weighted sum"), sum, "{line}");
        assert_eq!(
            line.contains("at least two of your picks"),
            count == 2,
            "{line}"
        );
        assert!(line.ends_with("Results come cheapest first."), "{line}");
    }

    // The bought base grabbed: a fill leaves the mode as it was.
    close_panel(&app);
    let mut magic = app.get_view().trade.selection;
    magic.search_for = TradeSearchFor::Magic;
    app.set_trade_search(&magic);
    app.grab_text(Some(&ring("01-start")));
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.search_for, TradeSearchFor::Magic);
    assert_eq!(view.trade.selection.bases, [AMETHYST_RING]);
    // The same base and targets with no item: the new search again.
    close_panel(&app);
    let targets = app.get_view().craft.planning.unwrap().targets.len();
    app.plan_base(RINGS, Some(AMETHYST_RING), None);
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks.len(), targets);
    assert_eq!(view.trade.selection.search_for, TradeSearchFor::CraftStart);
    app.shutdown();
}

/// The item level asked for covers every target of the craft, those no
/// search can carry included, in the new search alone.
#[test]
fn trade_craft_start_level_covers_targets_left_out() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    // Life T3 needs item level 38, the desecrated prefix's one tier 65.
    app.set_targets(&wanted(&[(LIFE, 3), (DESECRATED, 1)]));
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks, floors(&[(LIFE, 3)]));
    assert!(status(&view).1.contains("Left out: 1 desecrated."));
    let asked = |view: &View| {
        let (_, query) = split_link(view.trade.link.as_deref().unwrap());
        (
            view.trade.suggested_item_level,
            ilvl_filter(&query)["min"].as_u64(),
        )
    };
    assert_eq!(asked(&view), (Some(65), Some(65)));
    // A typed level wins, and the magic search asks for its picks' alone.
    let mut sel = view.trade.selection.clone();
    sel.item_level = Some(70);
    assert_eq!(asked(&app.set_trade_search(&sel)), (Some(65), Some(70)));
    sel.item_level = None;
    sel.search_for = TradeSearchFor::Magic;
    assert_eq!(asked(&app.set_trade_search(&sel)), (Some(38), Some(38)));
    // Another class's craft says nothing of the level.
    let mut belt = over("Belts", &["Heavy Belt"], &[pick(LIFE, None)]);
    belt.search_for = TradeSearchFor::CraftStart;
    assert_eq!(send(&app, &belt).trade.suggested_item_level, None);
    app.shutdown();
}

/// The rarities asked for are those the engine finds a route from, asked
/// again when the craft or the picks change.
#[test]
fn trade_craft_start_asks_for_the_kinds_with_a_route() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    app.set_targets(&wanted(&THREE));
    let link = |view: &View| view.trade.link.clone().expect("a link");
    let view = open_panel(&app);
    assert_eq!(rarity_asked(&link(&view)), "nonunique");

    // Life and physical damage at T3, below their two best tiers: a magic
    // start with either is a weak one, which the engine does not make rare.
    close_panel(&app);
    app.set_targets(&wanted(&FOUR));
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks, floors(&FOUR));
    assert_eq!(rarity_asked(&link(&view)), "rare");
    assert_eq!(view.trade.search_notes, [WEAK_BOTH, CRAFT_START_CHECK]);
    assert!(view
        .trade
        .count_line
        .as_ref()
        .unwrap()
        .contains("asks for a rare base with"));
    assert!(view.trade.searches[0]
        .asks
        .as_ref()
        .unwrap()
        .starts_with("Rare only, "));

    // The craft changes under the open panel. Nothing left to craft with:
    // every rarity, and the panel says so.
    let every: Vec<String> = app
        .get_catalogue()
        .iter()
        .flat_map(|g| g.entries.iter().map(|e| e.id.clone()))
        .collect();
    let view = app.set_craft_blocked(&every);
    assert_eq!(rarity_asked(&link(&view)), "nonunique");
    assert!(
        view.trade.search_notes[0].starts_with("No route was found"),
        "{:?}",
        view.trade.search_notes
    );

    // With no craft of the class the picks are the targets.
    let tmp = tempfile::tempdir().unwrap();
    let bare = start(tmp.path(), &FakeShell::default());
    for (list, rarity) in [(&THREE[..], "nonunique"), (&FOUR[..], "rare")] {
        // One base, several, and any: each gives the same answer on a ring.
        for bases in [&[SAPPHIRE_RING][..], &[SAPPHIRE_RING, RUBY_RING], &[]] {
            let mut sel = over(RINGS, bases, &floors(list));
            sel.search_for = TradeSearchFor::CraftStart;
            let view = send(&bare, &sel);
            let links = view.trade.link.iter();
            let each = view.trade.searches.iter().filter_map(|s| s.link.as_ref());
            let asked: Vec<String> = links.chain(each).map(|l| rarity_asked(l)).collect();
            assert!(
                !asked.is_empty() && asked.iter().all(|a| a == rarity),
                "{bases:?} {asked:?}"
            );
        }
    }
    // A magic Gloam Ring holds no prefix, so it alone is asked for as rare.
    let mut sel = over(RINGS, &[SAPPHIRE_RING, "Gloam Ring"], &floors(&THREE));
    sel.search_for = TradeSearchFor::CraftStart;
    let view = send(&bare, &sel);
    let asked: Vec<String> = view
        .trade
        .searches
        .iter()
        .map(|s| rarity_asked(s.link.as_ref().unwrap()))
        .collect();
    assert_eq!(asked, ["nonunique", "rare"]);
    assert_eq!(view.trade.search_notes[0], format!("Gloam Ring: {LEFT}"));
    assert!(view
        .trade
        .count_line
        .unwrap()
        .starts_with("The search asks for a base with"));
    // A base that cannot have one of the craft's targets: the question
    // cannot be asked of it, and the panel says so instead of naming a
    // rarity.
    bare.plan_base(GLOVES, Some("Ancient Mitts"), None);
    bare.set_targets(&wanted(&[(LIFE, 3), (ARMOUR, 3)]));
    let mut sel = over(GLOVES, &["Barbed Bracers"], &floors(&[(LIFE, 3)]));
    sel.search_for = TradeSearchFor::CraftStart;
    let view = send(&bare, &sel);
    assert_eq!(rarity_asked(&link(&view)), "nonunique");
    assert!(
        view.trade.search_notes[0].contains("could not be checked: "),
        "{:?}",
        view.trade.search_notes
    );
    sel.bases = vec!["Ancient Mitts".to_string()];
    let notes = app_notes(&bare, &sel);
    assert!(
        notes.iter().all(|n| !n.contains("could not be checked")),
        "{notes:?}"
    );
    bare.shutdown();
    app.shutdown();
}

/// Magic left out for any reason but a weak magic start alone.
const LEFT: &str =
    "Magic bases are left out: not every one of your picks can start this craft on one.";
/// Magic left out for a weak magic start alone, by [`FOUR`]'s two prefixes.
const WEAK_BOTH: &str = "Magic bases are left out: the helper does not make a magic base rare when its wanted prefix is below its two best tiers. Ask for T2 or better on +# to maximum Life and Adds # to # Physical Damage to Attacks to include them.";

/// The one cause a better floor cures: the note names each prefix pick
/// concerned and the tier that would do, and asking for it does.
#[test]
fn trade_craft_start_names_the_tier_that_brings_magic_back() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    app.set_targets(&wanted(&FOUR));
    let view = open_panel(&app);
    assert_eq!(view.trade.search_notes, [WEAK_BOTH, CRAFT_START_CHECK]);
    // The panel's own names: each stands in a row.
    for id in [LIFE, PHYS] {
        let row = view.trade.craft_mods.iter().find(|r| r.mod_id == id);
        assert!(WEAK_BOTH.contains(&row.expect("a row").text), "{id}");
    }

    // The tier it names, asked for in the panel, brings magic bases back;
    // on one of the two alone the other is still named.
    let picked = |list: &[(&str, u32)]| {
        let mut sel = view.trade.selection.clone();
        sel.picks = floors(list);
        app.set_trade_search(&sel)
    };
    let one = picked(&[(LIFE, 2), (PHYS, 3), (CHAOS, 3), (FIRE, 3)]);
    assert_eq!(rarity_asked(one.trade.link.as_ref().unwrap()), "rare");
    assert_eq!(
        one.trade.search_notes[0],
        "Magic bases are left out: the helper does not make a magic base rare when its wanted prefix is below its two best tiers. Ask for T2 or better on Adds # to # Physical Damage to Attacks to include them."
    );
    let both = picked(&[(LIFE, 2), (PHYS, 2), (CHAOS, 3), (FIRE, 3)]);
    assert_eq!(rarity_asked(both.trade.link.as_ref().unwrap()), "nonunique");
    assert_eq!(both.trade.search_notes, [CRAFT_START_CHECK]);

    // Any base of the class: the same answer, from each kind it covers.
    let mut any = over(RINGS, &[], &floors(&FOUR));
    any.search_for = TradeSearchFor::CraftStart;
    assert_eq!(
        app.set_trade_search(&any).trade.search_notes,
        [WEAK_BOTH, CRAFT_START_CHECK]
    );

    // A craft at item level 70, where the best two of the damage are T2 and
    // T3. The search lists higher bases too, on which T3 is a weak start, so
    // the tier named is still T2: T3 leaves magic out, T2 brings it back.
    app.plan_base(RINGS, Some(SAPPHIRE_RING), Some(70));
    let low = [(LIFE, 3), (PHYS, 4), (CHAOS, 3), (FIRE, 3)];
    app.set_targets(&wanted(&low));
    let asked = |list: &[(&str, u32)]| {
        let mut sel = over(RINGS, &[SAPPHIRE_RING], &floors(list));
        sel.search_for = TradeSearchFor::CraftStart;
        app.set_trade_search(&sel).trade
    };
    let trade = asked(&low);
    assert_eq!(rarity_asked(trade.link.as_ref().unwrap()), "rare");
    assert_eq!(trade.search_notes, [WEAK_BOTH, CRAFT_START_CHECK]);
    let third = asked(&[(LIFE, 2), (PHYS, 3), (CHAOS, 3), (FIRE, 3)]);
    assert_eq!(rarity_asked(third.link.as_ref().unwrap()), "rare");
    let second = asked(&[(LIFE, 2), (PHYS, 2), (CHAOS, 3), (FIRE, 3)]);
    assert_eq!(rarity_asked(second.link.as_ref().unwrap()), "nonunique");
    assert_eq!(second.search_notes, [CRAFT_START_CHECK]);
    app.shutdown();
}

/// Any other cause, or a weak magic start beside one, keeps the general
/// note: a better tier alone would not bring magic bases back.
#[test]
fn trade_craft_start_keeps_the_general_note_for_other_causes() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    // A magic Gloam Ring has no room for a prefix. A magic Dusk Ring has
    // none for a suffix, and life at T3 on it is a weak start besides.
    for (base, list) in [("Gloam Ring", &THREE[..]), ("Dusk Ring", &FOUR[..])] {
        let mut sel = over(RINGS, &[base], &floors(list));
        sel.search_for = TradeSearchFor::CraftStart;
        let view = send(&app, &sel);
        assert_eq!(rarity_asked(view.trade.link.as_ref().unwrap()), "rare");
        assert_eq!(view.trade.search_notes, [LEFT, CRAFT_START_CHECK], "{base}");
    }
    // The control: on a ring with room for each, the weak start alone.
    let mut sel = over(RINGS, &[SAPPHIRE_RING, "Dusk Ring"], &floors(&FOUR));
    sel.search_for = TradeSearchFor::CraftStart;
    let notes = send(&app, &sel).trade.search_notes;
    assert_eq!(notes[0], format!("Sapphire Ring: {WEAK_BOTH}"));
    assert_eq!(notes[1], format!("Dusk Ring: {LEFT}"));
    app.shutdown();
}

/// The two links the owner opened on the site on 2026-12-23, from the panel:
/// any ring, and any gloves with Energy Shield. The gloves' is byte for byte
/// the one opened. The ring's is the one opened but for its numbers, the
/// three weights and the least sum: they were worked out again on 2026-12-24
/// from the weights of the game's patch 1.0.1 (0.25, 7.639, 1.098 and 122
/// when it was opened), and nobody has opened the link with the new ones.
#[test]
fn trade_craft_start_links_are_the_two_checked_on_the_site() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let mut sel = over(RINGS, &[], &floors(&THREE));
    sel.search_for = TradeSearchFor::CraftStart;
    sel.item_level = Some(75);
    let view = send(&app, &sel);
    assert_eq!(view.trade.link.as_deref(), Some(LINK_ANY_RING));
    let gloves = [
        ("prefix-to-maximum-energy-shield", 2),
        ("suffix-increased-attack-speed", 2),
        (FIRE, 3),
    ];
    let mut sel = over(GLOVES, &[], &floors(&gloves));
    sel.search_for = TradeSearchFor::CraftStart;
    sel.item_level = Some(75);
    let view = send(&app, &sel);
    assert_eq!(view.trade.link.as_deref(), Some(LINK_ANY_ES_GLOVES));
    app.shutdown();
}

const LINK_ANY_RING: &str = "https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast?q=%7B%22query%22:%7B%22filters%22:%7B%22misc_filters%22:%7B%22filters%22:%7B%22corrupted%22:%7B%22option%22:%22false%22%7D,%22crafted%22:%7B%22option%22:%22false%22%7D,%22desecrated%22:%7B%22option%22:%22false%22%7D,%22fractured_item%22:%7B%22option%22:%22false%22%7D,%22mirrored%22:%7B%22option%22:%22false%22%7D%7D%7D,%22type_filters%22:%7B%22filters%22:%7B%22category%22:%7B%22option%22:%22accessory.ring%22%7D,%22ilvl%22:%7B%22min%22:75%7D,%22rarity%22:%7B%22option%22:%22nonunique%22%7D%7D%7D%7D,%22stats%22:%5B%7B%22filters%22:%5B%7B%22id%22:%22explicit.stat_3299347043%22,%22value%22:%7B%22min%22:100%7D%7D,%7B%22id%22:%22explicit.stat_2923486259%22,%22value%22:%7B%22min%22:16%7D%7D,%7B%22id%22:%22explicit.stat_3372524247%22,%22value%22:%7B%22min%22:31%7D%7D%5D,%22type%22:%22count%22,%22value%22:%7B%22min%22:1%7D%7D,%7B%22filters%22:%5B%7B%22id%22:%22explicit.stat_3299347043%22,%22value%22:%7B%22weight%22:0.2716%7D%7D,%7B%22id%22:%22explicit.stat_2923486259%22,%22value%22:%7B%22weight%22:7.517%7D%7D,%7B%22id%22:%22explicit.stat_3372524247%22,%22value%22:%7B%22weight%22:1.081%7D%7D%5D,%22type%22:%22weight%22,%22value%22:%7B%22min%22:120%7D%7D%5D,%22status%22:%7B%22option%22:%22available%22%7D%7D%7D";
const LINK_ANY_ES_GLOVES: &str = "https://www.pathofexile.com/trade2/search/poe2/Conquerors%20of%20Wraeclast?q=%7B%22query%22:%7B%22filters%22:%7B%22equipment_filters%22:%7B%22filters%22:%7B%22es%22:%7B%22min%22:1%7D%7D%7D,%22misc_filters%22:%7B%22filters%22:%7B%22corrupted%22:%7B%22option%22:%22false%22%7D,%22crafted%22:%7B%22option%22:%22false%22%7D,%22desecrated%22:%7B%22option%22:%22false%22%7D,%22fractured_item%22:%7B%22option%22:%22false%22%7D,%22mirrored%22:%7B%22option%22:%22false%22%7D%7D%7D,%22type_filters%22:%7B%22filters%22:%7B%22category%22:%7B%22option%22:%22armour.gloves%22%7D,%22ilvl%22:%7B%22min%22:75%7D,%22rarity%22:%7B%22option%22:%22nonunique%22%7D%7D%7D%7D,%22stats%22:%5B%7B%22filters%22:%5B%7B%22id%22:%22explicit.stat_4052037485%22,%22value%22:%7B%22min%22:42%7D%7D,%7B%22id%22:%22explicit.stat_210067635%22,%22value%22:%7B%22min%22:11%7D%7D,%7B%22id%22:%22explicit.stat_3372524247%22,%22value%22:%7B%22min%22:31%7D%7D%5D,%22type%22:%22count%22,%22value%22:%7B%22min%22:1%7D%7D,%7B%22filters%22:%5B%7B%22id%22:%22explicit.stat_4052037485%22,%22value%22:%7B%22weight%22:0.5208%7D%7D,%7B%22id%22:%22explicit.stat_210067635%22,%22value%22:%7B%22weight%22:4.672%7D%7D,%7B%22id%22:%22explicit.stat_3372524247%22,%22value%22:%7B%22weight%22:0.9344%7D%7D%5D,%22type%22:%22weight%22,%22value%22:%7B%22min%22:51.3%7D%7D%5D,%22status%22:%7B%22option%22:%22available%22%7D%7D%7D";

/// Six picks, a full rare's worth, fit one link as the new search writes it;
/// with the old searches' encoding and order they would not.
#[test]
fn trade_craft_start_with_six_picks_fits_the_link() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let mana = "prefix-to-maximum-mana";
    let six = [
        (LIFE, 3),
        (PHYS, 3),
        (mana, 3),
        (CHAOS, 3),
        (FIRE, 3),
        (COLD, 3),
    ];
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    app.set_targets(&wanted(&six));
    let view = open_panel(&app);
    assert_eq!(view.trade.selection.picks.len(), 6);
    let link = view.trade.link.clone().expect("a link");
    assert!(link.len() <= MAX_TRADE_LINK_CHARS, "{}", link.len());
    let q = link.split_once("?q=").unwrap().1;
    assert!(q.contains(':') && q.contains(','));
    // Nothing that would end the query, and it reads back whole.
    assert!(!q.contains(['/', '?', '#', '&', '=', ' ', '"', '{']), "{q}");
    let (_, mut query) = split_link(&link);
    assert_eq!(
        query["query"]["stats"][0]["filters"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    query["sort"] = json!({ "statgroup.1": "desc" });
    assert_eq!(
        trade_link(DEFAULT_TRADE_LEAGUE, &query).unwrap_err().log,
        "the link is too long"
    );
    app.shutdown();
}

#[test]
fn trade_craft_start_logs_counts_only() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.plan_base(RINGS, Some(SAPPHIRE_RING), None);
    app.set_targets(&wanted(&THREE));
    let view = open_panel(&app);
    app.open_trade_search();
    let mut sel = view.trade.selection.clone();
    sel.bases.push(RUBY_RING.to_string());
    app.set_trade_search(&sel);
    app.open_trade_base(RUBY_RING);
    app.open_trade_search();
    app.open_trade_base("Gold Ring");
    sel.any_base = true;
    app.set_trade_search(&sel);
    app.open_trade_search();
    assert_eq!(shell.rec().opened.len(), 3);
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    app.shutdown();
    assert_eq!(
        trade_lines(tmp.path()),
        [
            "trade: opened, 3 modifiers, at least 1, a base to finish a craft",
            "trade: opened, 3 modifiers, at least 1, a base to finish a craft, one of 2 base types",
            "trade: refused: more than one search",
            "trade: refused: not a base type of the searches",
            "trade: opened, 3 modifiers, at least 1, a base to finish a craft, any base",
        ]
    );
    let all = diag_lines(tmp.path()).join("\n") + &saved_settings(tmp.path()).to_string();
    for secret in [
        RINGS,
        "Ring",
        "Sapphire",
        "Ruby",
        LIFE,
        "maximum Life",
        "pathofexile",
        "?q=",
        "explicit.stat",
        "accessory",
        "Wraeclast?q",
    ] {
        assert!(!all.contains(secret), "{secret} reached the disk:\n{all}");
    }
}
