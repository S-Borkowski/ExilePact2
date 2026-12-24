//! Shared test support: a recording fake shell, a store in a temporary
//! folder, and the update harness (a fake transport serving a release list
//! and the two release assets, each held on a gate when a test asks, a fake
//! clock and the running exe in a folder of its own), and a fake screen
//! backend (the game's window as the test sets it, its calls counted, a call
//! held in flight on request).
//!
//! The signed release is the shared signature fixture
//! (`apps/shared/fixtures/signing/`): its exe asset is `payload.bin`, signed
//! for 1.3.0 with the test key, so the product here is the crafting helper
//! with that exe name, and the key is injected through `UpdateConfig`.

#![allow(dead_code)]

use std::collections::VecDeque;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use ch_app::ch_item::Rarity;
use ch_app::{
    Answer, App, AppConfig, AssetKind, BeepAttempt, ClientRect, Clock, DownloadError, GameWindow,
    HotkeyError, OcrReadiness, Product, ReadCounts, ScreenBackend, ScreenSetup, SettingsView,
    Shell, Store, TooltipBox, TooltipRead, TransportError, UpdateConfig, UpdateSetup, UpdateState,
    UpdateTransport, Version, View, WatchFailure, CRAFTING_HELPER,
};
use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// The fake shell.

/// What the fake shell saw and holds.
#[derive(Debug, Default)]
pub struct Recorded {
    /// Hotkeys another program holds: registering one is refused.
    pub taken: Vec<String>,
    /// The hotkey registered now.
    pub registered: Option<String>,
    /// Every registration asked for, in order.
    pub register_calls: Vec<String>,
    /// The clipboard's text; `None` is a clipboard with no text.
    pub clipboard: Option<String>,
    /// The clipboard cannot be read: another program holds it.
    pub clipboard_busy: bool,
    /// How often the app read the clipboard.
    pub clipboard_reads: usize,
    pub beeps: usize,
    /// The tone fails as Windows reports a failed call, and the shell falls
    /// back to a second sound (as the Tauri shell does).
    pub tone_fails: bool,
    pub views: Vec<View>,
    /// Every Settings window view sent, in order.
    pub app_settings: Vec<SettingsView>,
    /// Every show (`true`) and hide (`false`) of the overlay, in order.
    pub overlay: Vec<bool>,
    /// Every placement of the overlay's top-left corner, in order.
    pub placed: Vec<(i32, i32)>,
    /// How often the Settings window was asked to open.
    pub settings_opened: usize,
    /// How often the app asked to quit and start again.
    pub restarts: usize,
    /// Every address the app asked the browser to open, in order.
    pub opened: Vec<String>,
    /// Opening the browser fails with this reason.
    pub open_fails: Option<String>,
    /// Every hour the app asked GGG's exchange data for (the price request
    /// and the league refresh alike), in order, and how many of those asks
    /// have returned.
    pub feed_hours: Vec<u64>,
    pub feed_returned: usize,
    /// What the next feed ask returns; `None`: a failure.
    pub feed_answer: Option<Result<Answer, String>>,
    /// A feed ask waits while this is set (a slow answer).
    pub feed_held: bool,
    /// The UTC clock the shell gives, in unix seconds; `None`: [`FAKE_NOW`].
    pub utc_now: Option<u64>,
}

/// What an unanswered feed ask says.
pub const NO_FEED_ANSWER: &str = "the fake shell has no exchange data";

/// The fake shell's UTC clock unless a test sets another: 2026-12-17 19:20
/// UTC, when the hour asked for is [`FAKE_HOUR`].
pub const FAKE_NOW: u64 = 1_797_535_200;
/// 2026-12-17 17:00 UTC: the hour asked for at [`FAKE_NOW`], ended an hour
/// and twenty minutes before.
pub const FAKE_HOUR: u64 = 1_797_526_800;

/// What a busy clipboard's read says, as the glue reports it after its
/// retries.
pub const BUSY: &str = "another program holds the clipboard";

/// A shell whose hotkey registration behaves as Windows' does (a taken
/// combination is refused and the old one stays), with a clipboard that
/// counts its reads, a beep counter whose tone can be made to fail, and an
/// overlay that records each show and hide.
#[derive(Clone, Default)]
pub struct FakeShell {
    pub rec: Arc<Mutex<Recorded>>,
    /// Wakes a feed ask held on `feed_held`.
    pub feed_gate: Arc<Condvar>,
}

impl FakeShell {
    /// The feed asks answer `answer`.
    pub fn answer_feed(&self, answer: Result<Answer, String>) {
        self.rec().feed_answer = Some(answer);
    }

    /// Holds feed asks in flight, or lets them return.
    pub fn hold_feed(&self, held: bool) {
        self.rec().feed_held = held;
        self.feed_gate.notify_all();
    }

    /// How many times the app asked GGG's exchange data for an hour.
    pub fn feed_calls(&self) -> usize {
        self.rec().feed_hours.len()
    }

    pub fn feed_hours(&self) -> Vec<u64> {
        self.rec().feed_hours.clone()
    }

    /// Sets the shell's UTC clock.
    pub fn set_utc(&self, now: u64) {
        self.rec().utc_now = Some(now);
    }

    pub fn with_taken(taken: &[&str]) -> FakeShell {
        let shell = FakeShell::default();
        shell.rec().taken = taken.iter().map(|s| s.to_string()).collect();
        shell
    }

    pub fn with_clipboard(text: &str) -> FakeShell {
        let shell = FakeShell::default();
        shell.set_clipboard(Some(text));
        shell
    }

    pub fn set_clipboard(&self, text: Option<&str>) {
        self.rec().clipboard = text.map(str::to_string);
    }

    pub fn rec(&self) -> std::sync::MutexGuard<'_, Recorded> {
        self.rec.lock().unwrap()
    }

    pub fn reads(&self) -> usize {
        self.rec().clipboard_reads
    }

    pub fn last_view(&self) -> View {
        self.rec().views.last().cloned().expect("a view was sent")
    }
}

impl Shell for FakeShell {
    fn register_hotkey(&self, hotkey: &str) -> Result<(), HotkeyError> {
        let mut r = self.rec();
        r.register_calls.push(hotkey.to_string());
        if hotkey.trim().is_empty() || !hotkey.contains('+') {
            return Err(HotkeyError::Invalid(format!(
                "{hotkey:?} is not a shortcut"
            )));
        }
        if r.taken.iter().any(|t| t == hotkey) {
            return Err(HotkeyError::Taken(format!(
                "HotKey already registered: {hotkey}"
            )));
        }
        r.registered = Some(hotkey.to_string());
        Ok(())
    }

    fn read_clipboard(&self) -> Result<Option<String>, String> {
        let mut r = self.rec();
        r.clipboard_reads += 1;
        if r.clipboard_busy {
            return Err(BUSY.to_string());
        }
        Ok(r.clipboard.clone())
    }

    fn beep(&self) -> Vec<BeepAttempt> {
        let mut r = self.rec();
        r.beeps += 1;
        if r.tone_fails {
            vec![
                BeepAttempt::failed("tone", "no sound device (os error 1)"),
                BeepAttempt::ok("simple beep"),
            ]
        } else {
            vec![BeepAttempt::ok("tone")]
        }
    }

    fn emit_view(&self, view: &View) {
        self.rec().views.push(view.clone());
    }

    fn emit_app_settings(&self, view: &SettingsView) {
        self.rec().app_settings.push(view.clone());
    }

    fn set_overlay_visible(&self, visible: bool) {
        self.rec().overlay.push(visible);
    }

    fn overlay_size(&self) -> Result<(u32, u32), String> {
        Ok(OVERLAY_SIZE)
    }

    fn place_overlay(&self, x: i32, y: i32) {
        self.rec().placed.push((x, y));
    }

    fn open_settings(&self) -> Result<(), String> {
        self.rec().settings_opened += 1;
        Ok(())
    }

    fn restart(&self) {
        self.rec().restarts += 1;
    }

    fn open_in_browser(&self, address: &str) -> Result<(), String> {
        let mut r = self.rec();
        r.opened.push(address.to_string());
        match &r.open_fails {
            Some(why) => Err(why.clone()),
            None => Ok(()),
        }
    }

    fn fetch_exchange_hour(&self, hour: u64) -> Result<Answer, String> {
        let mut r = self.rec();
        r.feed_hours.push(hour);
        while r.feed_held {
            r = self.feed_gate.wait(r).unwrap();
        }
        r.feed_returned += 1;
        r.feed_answer
            .clone()
            .unwrap_or_else(|| Err(NO_FEED_ANSWER.to_string()))
    }

    fn utc_now(&self) -> u64 {
        self.rec().utc_now.unwrap_or(FAKE_NOW)
    }
}

/// The feed ids of the three quote currencies (`data/price-ids.json`'s rows
/// for the Exalted, Chaos and Divine Orb).
pub const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
pub const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";
pub const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";

/// One market of an hour of the exchange data, shaped as GGG documents it:
/// `league`, the pair `a`/`b` with `va` and `vb` of each traded.
pub fn market(league: &str, a: &str, b: &str, va: u64, vb: u64) -> Value {
    json!({
        "league": league,
        "market_id": format!("{a}|{b}"),
        "market_pair": [a, b],
        "volume_traded": { a: va, b: vb },
        "lowest_stock": { a: 0, b: 0 },
        "highest_stock": { a: 0, b: 0 },
        "lowest_ratio": { a: 1, b: 1 },
        "highest_ratio": { a: 1, b: 1 },
    })
}

/// An hour's answer (status 200) holding `markets`.
pub fn feed_answer(markets: Vec<Value>) -> Answer {
    Answer {
        status: 200,
        body: serde_json::to_vec(&json!({ "next_change_id": FAKE_HOUR + 3600, "markets": markets }))
            .unwrap(),
    }
}

/// An hour's answer in which each of `leagues` has one market: the Chaos
/// Orb traded against the Exalted Orb, 12 for 1.
pub fn leagues_answer(leagues: &[&str]) -> Answer {
    feed_answer(
        leagues
            .iter()
            .map(|l| market(l, CHAOS, EXALTED, 10, 120))
            .collect(),
    )
}

/// Leagues of a refresh unlike the shipped list: a new league first, then
/// two of the shipped.
pub const SITE_LEAGUES: [&str; 3] = ["Dawn of the Hunt", "HC Dawn of the Hunt", "Standard"];

/// The price [`priced_hour`] gives each item, in Exalted Orbs.
pub const HOUR_PRICE: f64 = 3.0;

/// An hour in which `league` traded every catalogue item with a feed id
/// (`data/price-ids.json`) but the Exalted Orb against the Exalted Orb, 100
/// of each for 300 Exalted Orbs ([`HOUR_PRICE`] each); the items in
/// `thin` 4 for 12 (thinly traded, the same price); the items in
/// `left_out` in no market (no price). Standard traded the Chaos Orb too.
pub fn priced_hour(league: &str, left_out: &[&str], thin: &[&str]) -> Answer {
    let mut markets = Vec::new();
    for row in ch_app::prices::price_ids().unwrap() {
        let Some(feed) = row.base_item.as_deref() else {
            continue;
        };
        if feed == EXALTED || left_out.contains(&row.id.as_str()) {
            continue;
        }
        let (n, paid) = if thin.contains(&row.id.as_str()) {
            (4, 12)
        } else {
            (100, 300)
        };
        markets.push(market(league, feed, EXALTED, n, paid));
    }
    markets.push(market("Standard", CHAOS, EXALTED, 10, 50));
    feed_answer(markets)
}

/// [`priced_hour`]'s hour in the default league, but the Chaos Orb at
/// `chaos` and the Divine Orb at `divine` Exalted Orbs (to the hundredth),
/// so an amount can hold all three orbs.
pub fn rates_hour(chaos: f64, divine: f64, left_out: &[&str], thin: &[&str]) -> Answer {
    let mut markets = Vec::new();
    for row in ch_app::prices::price_ids().unwrap() {
        let Some(feed) = row.base_item.as_deref() else {
            continue;
        };
        if feed == EXALTED || left_out.contains(&row.id.as_str()) {
            continue;
        }
        let price = match row.id.as_str() {
            "chaos-orb" => chaos,
            "divine-orb" => divine,
            _ => HOUR_PRICE,
        };
        let n = if thin.contains(&row.id.as_str()) { 4 } else { 100 };
        let paid = (price * n as f64).round() as u64;
        markets.push(market(ch_app::DEFAULT_TRADE_LEAGUE, feed, EXALTED, n, paid));
    }
    markets.push(market("Standard", CHAOS, EXALTED, 10, 50));
    feed_answer(markets)
}

/// A carried amount's worth in Exalted Orbs, each part at its orb's rate:
/// the text read on its own, not the engine's number.
pub fn worth(text: &str, chaos: f64, divine: f64) -> f64 {
    text.split(", ")
        .map(|part| {
            let (n, orb) = part.rsplit_once(' ').unwrap_or_else(|| panic!("{text}"));
            let n: f64 = n.replace(',', "").parse().unwrap_or_else(|_| panic!("{text}"));
            n * match orb {
                "Divine" => divine,
                "Chaos" => chaos,
                "Exalted" => 1.0,
                _ => panic!("{text}"),
            }
        })
        .sum()
}

/// An hour in which [`SITE_LEAGUES`] each had a market.
pub fn site_leagues() -> Answer {
    leagues_answer(&SITE_LEAGUES)
}

/// Waits until a league refresh ended: the app is no longer refreshing and
/// the last Settings view it sent says so (the app logs the outcome before
/// it sends that view).
pub fn wait_refreshed(app: &App, shell: &FakeShell) -> SettingsView {
    wait_until("the league refresh to end", || {
        !app.get_app_settings().trade_leagues_refreshing
            && shell
                .rec()
                .app_settings
                .last()
                .is_some_and(|v| !v.trade_leagues_refreshing)
    });
    app.get_app_settings()
}

pub fn app_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An app with its store in `dir` and `shell`, not started, with no screen
/// backend (as M5's: the overlay never shows and nothing is read).
pub fn make(dir: &Path, shell: &FakeShell) -> Arc<App> {
    App::new(AppConfig {
        store: Store::open(dir),
        shell: Box::new(shell.clone()),
        screen: None,
    })
}

/// A started app with its store in `dir` and `shell`.
pub fn start(dir: &Path, shell: &FakeShell) -> Arc<App> {
    let app = make(dir, shell);
    app.start();
    app
}

/// A started app with its store in `dir`, `shell` and `screen` as its
/// screen backend; with `manual` its watch thread ticks only on
/// [`App::tick_watch`], so a test decides when the backend is called.
pub fn start_with_screen(
    dir: &Path,
    shell: &FakeShell,
    screen: &FakeScreen,
    manual: bool,
) -> Arc<App> {
    let backend = screen.backend();
    let app = App::new(AppConfig {
        store: Store::open(dir),
        shell: Box::new(shell.clone()),
        screen: Some(if manual {
            ScreenSetup::manual(backend)
        } else {
            ScreenSetup::new(backend)
        }),
    });
    app.start();
    app
}

/// A started app with `screen` as its backend, ticked by hand, and the
/// watch's clock (milliseconds) the test moves on: the confirmation of a
/// change and the minute line count with it.
pub fn start_watching(
    dir: &Path,
    shell: &FakeShell,
    screen: &FakeScreen,
) -> (Arc<App>, Arc<AtomicU64>) {
    let ms = Arc::new(AtomicU64::new(0));
    let app = App::new(AppConfig {
        store: Store::open(dir),
        shell: Box::new(shell.clone()),
        screen: Some(
            ScreenSetup::manual(screen.backend()).with_clock(Box::new(FakeClock(Arc::clone(&ms)))),
        ),
    });
    app.start();
    (app, ms)
}

/// The tooltip of an item text as the reader would report it, plain (no
/// Alt): the name lines in the header with their rarity's colour, then the
/// lines under them without the `Item Class:` and `Rarity:` lines, the
/// separators, the `{ … }` headers, every `(min-max)` range and the advanced
/// copy's ` — Unscalable Value` marker (a belt's charm slot line). An
/// assumption until the `locator` item reads the owner's screenshots (as
/// `ch-watch`'s own tests say).
pub fn tooltip_of(text: &str) -> TooltipRead {
    let mut rarity = None;
    let mut names: Vec<String> = Vec::new();
    let mut rest: Vec<String> = Vec::new();
    let mut in_names = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("Item Class:") || line.starts_with('{') {
            continue;
        }
        if let Some(r) = line.strip_prefix("Rarity:") {
            rarity = Some(Rarity::from_text(r.trim()));
            in_names = true;
            continue;
        }
        if line == "--------" {
            in_names = false;
            continue;
        }
        if in_names {
            names.push(line.to_string());
        } else {
            let line = line.strip_suffix(" — Unscalable Value").unwrap_or(line);
            rest.push(strip_ranges(line));
        }
    }
    TooltipRead::Boxes(vec![TooltipBox::from_text(&names, &rest, rarity)])
}

/// The line with every `(min-max)` range removed.
fn strip_ranges(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        let is_range = inner.contains('-')
            && inner
                .chars()
                .all(|c| c.is_ascii_digit() || c == '-' || c == '.');
        out.push_str(&rest[..open]);
        if !is_range {
            out.push_str(&rest[open..=open + close]);
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// The fake screen backend.

/// The game's client area the fake screen reports by default: a 2560x1440
/// borderless window at the screen's origin, in physical pixels.
pub const CLIENT: ClientRect = ClientRect {
    left: 0,
    top: 0,
    right: 2560,
    bottom: 1440,
};

/// The overlay's size the fake shell reports, in physical pixels.
pub const OVERLAY_SIZE: (u32, u32) = (420, 160);

/// The game in front, its client area at `client`.
pub fn in_front(client: ClientRect) -> Result<GameWindow, WatchFailure> {
    Ok(GameWindow::InFront {
        handle: 0x1234,
        client,
    })
}

/// What the fake screen reports and saw.
#[derive(Debug)]
pub struct ScreenRec {
    /// What the next call of `game_window` returns.
    pub window: Result<GameWindow, WatchFailure>,
    /// How often the app called `game_window`.
    pub calls: usize,
    /// A call waits while this is set (an OCR call or a copy in flight).
    pub hold: bool,
    /// A call is waiting on `hold`.
    pub in_call: bool,
    /// The backend was dropped: the watch thread ended.
    pub dropped: bool,
    /// What `ocr_readiness` returns; English (`en-US`) by default.
    pub ocr: Result<OcrReadiness, WatchFailure>,
    /// How often the app asked whether the OCR reads English.
    pub ocr_checks: usize,
    /// What the next `read_tooltips` returns; no tooltip by default.
    pub tooltip: Result<TooltipRead, WatchFailure>,
    /// How often the app read the tooltips, and the client areas it read.
    pub reads: usize,
    pub read_areas: Vec<(isize, ClientRect)>,
    /// A read waits while this is set.
    pub hold_read: bool,
    /// A read is waiting on `hold_read`.
    pub in_read: bool,
    /// What `take_counts` returns next (then zero).
    pub counts: ReadCounts,
}

impl Default for ScreenRec {
    fn default() -> ScreenRec {
        ScreenRec {
            window: Ok(GameWindow::NotInFront),
            calls: 0,
            hold: false,
            in_call: false,
            dropped: false,
            ocr: Ok(OcrReadiness::Ready {
                language: "en-US".to_string(),
            }),
            ocr_checks: 0,
            tooltip: Ok(TooltipRead::NoTooltip),
            reads: 0,
            read_areas: Vec::new(),
            hold_read: false,
            in_read: false,
            counts: ReadCounts::default(),
        }
    }
}

/// A screen backend that reports what the test sets, counts its calls,
/// can hold a call or a read in flight and records being dropped.
#[derive(Clone, Default)]
pub struct FakeScreen {
    pub rec: Arc<(Mutex<ScreenRec>, Condvar)>,
}

impl FakeScreen {
    /// The game in front at [`CLIENT`].
    pub fn in_front() -> FakeScreen {
        let screen = FakeScreen::default();
        screen.set(in_front(CLIENT));
        screen
    }

    pub fn backend(&self) -> Box<dyn ScreenBackend> {
        Box::new(FakeBackend(self.clone()))
    }

    pub fn rec(&self) -> std::sync::MutexGuard<'_, ScreenRec> {
        self.rec.0.lock().unwrap()
    }

    pub fn set(&self, window: Result<GameWindow, WatchFailure>) {
        self.rec().window = window;
    }

    pub fn calls(&self) -> usize {
        self.rec().calls
    }

    pub fn dropped(&self) -> bool {
        self.rec().dropped
    }

    pub fn hold(&self, held: bool) {
        self.rec().hold = held;
        self.rec.1.notify_all();
    }

    pub fn hold_read(&self, held: bool) {
        self.rec().hold_read = held;
        self.rec.1.notify_all();
    }

    /// The tooltip the next reads return.
    pub fn show(&self, read: TooltipRead) {
        self.rec().tooltip = Ok(read);
    }

    pub fn reads(&self) -> usize {
        self.rec().reads
    }

    pub fn ocr_checks(&self) -> usize {
        self.rec().ocr_checks
    }
}

struct FakeBackend(FakeScreen);

impl ScreenBackend for FakeBackend {
    fn game_window(&mut self) -> Result<GameWindow, WatchFailure> {
        let (lock, cv) = &*self.0.rec;
        let mut r = lock.lock().unwrap();
        r.calls += 1;
        r.in_call = true;
        while r.hold {
            r = cv.wait(r).unwrap();
        }
        r.in_call = false;
        r.window.clone()
    }

    fn ocr_readiness(&mut self) -> Result<OcrReadiness, WatchFailure> {
        let mut r = self.0.rec();
        r.ocr_checks += 1;
        r.ocr.clone()
    }

    fn read_tooltips(
        &mut self,
        handle: isize,
        client: ClientRect,
    ) -> Result<TooltipRead, WatchFailure> {
        let (lock, cv) = &*self.0.rec;
        let mut r = lock.lock().unwrap();
        r.reads += 1;
        r.read_areas.push((handle, client));
        r.in_read = true;
        while r.hold_read {
            r = cv.wait(r).unwrap();
        }
        r.in_read = false;
        r.tooltip.clone()
    }

    fn take_counts(&mut self) -> ReadCounts {
        std::mem::take(&mut self.0.rec().counts)
    }
}

impl Drop for FakeBackend {
    fn drop(&mut self) {
        self.0.rec().dropped = true;
    }
}

/// Writes `value` as the store's `settings.json`.
pub fn save_settings(dir: &Path, value: &Value) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("settings.json"),
        serde_json::to_vec(value).unwrap(),
    )
    .unwrap();
}

/// The store's `settings.json`.
pub fn saved_settings(dir: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(dir.join("settings.json")).unwrap()).unwrap()
}

/// The lines of `dir`'s `diag.log`, without their time stamps.
pub fn diag_lines(dir: &Path) -> Vec<String> {
    let text = fs::read_to_string(dir.join("diag.log")).unwrap_or_default();
    text.lines()
        .map(|l| {
            // "YYYY-MM-DD HH:MM:SSZ message"
            l.splitn(3, ' ').nth(2).unwrap_or("").to_string()
        })
        .collect()
}

/// An item's text as the game copies it with Ctrl+Alt+C, invented for the
/// tests (CRLF line breaks and a trailing blank line, as a clipboard may
/// hold it).
pub const ITEM_TEXT: &str = "Item Class: Gloves\r\nRarity: Rare\r\nGale Grip\r\nRiveted Mitts\r\n--------\r\nArmour: 52\r\n--------\r\nItem Level: 74\r\n--------\r\n+31 to maximum Life\r\n\r\n";
/// [`ITEM_TEXT`] as a grab keeps it.
pub const ITEM_TEXT_NORMALISED: &str = "Item Class: Gloves\nRarity: Rare\nGale Grip\nRiveted Mitts\n--------\nArmour: 52\n--------\nItem Level: 74\n--------\n+31 to maximum Life";
/// Text that is not an item.
pub const NOT_ITEM_TEXT: &str = "a shopping list\nmilk\neggs\n";

/// An item text file with LF line breaks, whatever the checkout wrote (a
/// Windows checkout with `core.autocrlf` writes CRLF): the tests edit and
/// compare the texts with `\n` line breaks.
fn read_item(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// One state of the whittled ring `ch-engine`'s tests walk
/// (`crates/ch-engine/tests/items/gear/rings-resist-whittle/`): `01-start`
/// is the start, `02-chaos-fire` … `05-revealed-lightning` the hit path,
/// `06-chaos-below-floor`, `07-revealed-wrong` and `08-whittle-lightning`
/// the miss path's other states.
pub fn ring(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items/gear/rings-resist-whittle")
        .join(format!("{name}.txt"));
    read_item(&path)
}

/// The ring's targets: fire, cold and lightning resistance at T3 or better.
pub const RING_TARGETS: [&str; 3] = [
    "suffix-to-fire-resistance",
    "suffix-to-cold-resistance",
    "suffix-to-lightning-resistance",
];

/// [`RING_TARGETS`] at floor 3, as `set_targets` takes them.
pub fn ring_targets() -> Vec<ch_app::ch_engine::Target> {
    RING_TARGETS
        .iter()
        .map(|id| ch_app::ch_engine::Target::new(*id, Some(3)))
        .collect()
}

/// The blueprint the ring's walk follows.
pub const WHITTLE: &str = "rings-resist-whittle";

/// One state of the owner's 2P/1S belt (`tests/items/`, constructed; its
/// README lists them): `belt-2p1s` the start, two target prefixes and a
/// target suffix with the Armour prefix missing; `belt-closed` the suffix
/// side closed; `belt-slam-miss` and `belt-slam-miss-low` the slam on the
/// open prefix side missed, above and at the lowest modifier level;
/// `belt-done` every target on it.
pub fn belt(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-app/tests/items")
        .join(format!("{name}.txt"));
    read_item(&path)
}

/// The belt's targets: maximum Life T2, maximum Mana T2 and Armour T2 (the
/// missing one) on the prefix side, Fire Resistance T3 on the suffix side.
pub fn belt_targets() -> Vec<ch_app::ch_engine::Target> {
    [
        ("prefix-to-maximum-life", 2),
        ("prefix-to-maximum-mana", 2),
        ("prefix-to-armour", 2),
        ("suffix-to-fire-resistance", 3),
    ]
    .iter()
    .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
    .collect()
}

/// The state-ordered route the belt is crafted on: close the finished
/// suffix side, then slam the open prefix side.
pub const CLOSE: &str = "close-a-side";

/// One of the slot cases' items `ch-engine`'s parity test reads
/// (`crates/ch-engine/tests/items/slots/`, constructed): `rare-one-target`
/// is issue #28's ring.
pub fn slots_item(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items/slots")
        .join(format!("{name}.txt"));
    read_item(&path)
}

/// One of `ch-engine`'s whittle items
/// (`crates/ch-engine/tests/items/whittle-erasure/`, constructed).
pub fn whittle_item(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items/whittle-erasure")
        .join(format!("{name}.txt"));
    read_item(&path)
}

/// One of `ch-engine`'s swap conflict items
/// (`crates/ch-engine/tests/items/conflicts/`, constructed): `ring-regen-t4`
/// holds a Mana Regeneration Rate, Essence of Hysteria's family.
pub fn conflicts_item(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items/conflicts")
        .join(format!("{name}.txt"));
    read_item(&path)
}

/// Issue #28's ring's targets (`cases.json`'s `rare-one-target`): maximum
/// Mana T5 (on it), maximum Life T4, Evasion Rating T3 and Chaos Resistance
/// T3 (the hardest).
pub fn one_target_targets() -> Vec<ch_app::ch_engine::Target> {
    [
        ("prefix-to-maximum-mana", 5),
        ("prefix-to-maximum-life", 4),
        ("prefix-to-evasion-rating", 3),
        ("suffix-to-chaos-resistance", 3),
    ]
    .iter()
    .map(|(id, floor)| ch_app::ch_engine::Target::new(*id, Some(*floor)))
    .collect()
}

/// `text` without the modifier whose value line contains `line` (its
/// header and that line): what an annulment of it leaves.
pub fn without_mod(text: &str, line: &str) -> String {
    let rows: Vec<&str> = text.lines().collect();
    let at = rows
        .iter()
        .position(|r| r.contains(line))
        .unwrap_or_else(|| panic!("no line with {line:?}"));
    assert!(
        rows[at - 1].starts_with('{'),
        "{:?} has no header",
        rows[at]
    );
    let mut out: Vec<&str> = rows[..at - 1].to_vec();
    out.extend(&rows[at + 1..]);
    out.join("\n") + "\n"
}

pub fn wait_until(what: &str, pred: impl Fn() -> bool) {
    let start = Instant::now();
    while !pred() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "timed out waiting for {what}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

pub fn lines(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// The four resistance fluxes. Since 1.0.2 a state-ordered route fluxes a
/// resistance that is no target into a missing one before it annuls
/// (`ch-engine/tests/limits_flux.rs`); a test whose subject is another
/// step blocks them for its craft, and plans as a player with no flux.
pub const FLUXES: [&str; 4] = ["blazing-flux", "chilling-flux", "crackling-flux", "void-flux"];

/// Issue #28's ring with its Accuracy Rating at tier 2, a higher modifier
/// level than the Mana's: the prefixes' lowest is then a target, so no
/// whittle is certain, with an Erasure omen (1.0.7) or without, and the
/// prefix side is annulled.
pub fn one_target_ring_to_annul() -> String {
    let text = slots_item("rare-one-target");
    let above = text
        .replace("\"Consistent\" (Tier: 4)", "\"Hunter's\" (Tier: 2)")
        .replace("+150(124-167) to Accuracy Rating", "+300(237-346) to Accuracy Rating");
    assert_ne!(above, text);
    above
}

// ---------------------------------------------------------------------------
// The update harness.

pub const HOUR: u64 = 60 * 60 * 1_000;
pub const MINUTE: u64 = 60 * 1_000;
/// The running version every harness gives the app: synthetic, never the
/// crate's, so a release bump changes nothing here.
pub const RUNNING: Version = Version::new(1, 2, 0);
/// The version the fixture signature names.
pub const NEWER: Version = Version::new(1, 3, 0);
/// The crafting helper, with the exe asset the fixture signature names.
pub const PRODUCT: Product = Product {
    name: CRAFTING_HELPER.name,
    tag_prefix: CRAFTING_HELPER.tag_prefix,
    exe_name: "payload.bin",
};
/// The running exe's bytes, which only a finished install replaces.
pub const RUNNING_BYTES: &[u8] =
    b"the running crafting helper, which a failed install never touches";
/// The running exe's file name in the harness, unless [`Setup::exe_name`]
/// names another: the name a build from 0.2.0 has.
pub const EXE_NAME: &str = "Crafting Helper.exe";
/// The name a 0.1.x copy runs under, which an update keeps (the swap
/// replaces the running file in place).
pub const LEGACY_EXE_NAME: &str = "crafting-helper.exe";

pub fn signing(name: &str) -> Vec<u8> {
    let p = app_root().join("../shared/fixtures/signing").join(name);
    fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

pub fn payload() -> Vec<u8> {
    signing("payload.bin")
}

pub fn test_key() -> String {
    String::from_utf8(signing("test-key.pub"))
        .unwrap()
        .lines()
        .nth(1)
        .unwrap()
        .to_string()
}

pub type Reply = Result<Answer, TransportError>;

/// A 200 release list of `versions`; the newest lists the payload and its
/// signature when `signed`, the payload alone otherwise. Beside them it
/// lists what a real release from 0.2.0 carries: the renamed exe under the
/// name GitHub stores (`CRAFTING_HELPER.exe_name`), the legacy
/// `crafting-helper.exe` for 0.1.x copies, their signatures and
/// `SHA256SUMS.txt`, none of which the harness's product installs.
pub fn list(versions: &[Version], signed: bool) -> Reply {
    let newest = versions.iter().max().copied();
    let entries: Vec<Value> = versions
        .iter()
        .map(|v| {
            let mut assets: Vec<Value> = [
                CRAFTING_HELPER.exe_name.to_string(),
                CRAFTING_HELPER.signature_name(),
                LEGACY_EXE_NAME.to_string(),
                format!("{LEGACY_EXE_NAME}.minisig"),
                "SHA256SUMS.txt".to_string(),
            ]
            .into_iter()
            .map(|name| json!({ "name": name, "size": 1, "state": "uploaded" }))
            .collect();
            assets.push(json!({
                "name": PRODUCT.exe_name, "size": payload().len(), "state": "uploaded",
                "browser_download_url": "https://example.invalid/never-read",
            }));
            if signed {
                assets.push(json!({
                    "name": PRODUCT.signature_name(),
                    "size": signing("payload.bin.minisig").len(),
                    "state": "uploaded",
                }));
            }
            json!({
                "tag_name": PRODUCT.tag(*v),
                "draft": false,
                "prerelease": false,
                "assets": if Some(*v) == newest { assets } else { Vec::new() },
            })
        })
        .collect();
    Ok(Answer {
        status: 200,
        body: serde_json::to_vec(&entries).unwrap(),
    })
}

pub fn signed_newer() -> Reply {
    list(&[NEWER, RUNNING], true)
}

pub fn status(code: u16) -> Reply {
    Ok(Answer {
        status: code,
        body: br#"{"message":"a body that is never shown"}"#.to_vec(),
    })
}

#[derive(Default)]
pub struct Gates {
    /// The release list's request waits while this is true.
    pub list_held: bool,
    /// Each download waits, before it writes anything, while this is true.
    pub downloads_held: bool,
}

/// The transport's shared record and script.
pub struct Wire {
    pub list_calls: AtomicUsize,
    pub list_returned: AtomicUsize,
    pub replies: Mutex<VecDeque<Reply>>,
    pub fallback: Mutex<Reply>,
    /// Every download asked for, in order.
    pub downloads: Mutex<Vec<AssetKind>>,
    pub sig: Mutex<Vec<u8>>,
    pub exe: Mutex<Vec<u8>>,
    /// A download is waiting at the held gate.
    pub download_waiting: AtomicBool,
    pub gates: Mutex<Gates>,
    pub turned: Condvar,
}

impl Wire {
    pub fn new() -> Arc<Wire> {
        Arc::new(Wire {
            list_calls: AtomicUsize::new(0),
            list_returned: AtomicUsize::new(0),
            replies: Mutex::new(VecDeque::new()),
            fallback: Mutex::new(list(&[RUNNING], true)),
            downloads: Mutex::new(Vec::new()),
            sig: Mutex::new(signing("payload.bin.minisig")),
            exe: Mutex::new(payload()),
            download_waiting: AtomicBool::new(false),
            gates: Mutex::new(Gates::default()),
            turned: Condvar::new(),
        })
    }

    pub fn gate(&self, f: impl FnOnce(&mut Gates)) {
        f(&mut self.gates.lock().unwrap());
        self.turned.notify_all();
    }
}

pub struct FakeTransport(pub Arc<Wire>);

impl UpdateTransport for FakeTransport {
    fn fetch_releases(&self) -> Result<Answer, TransportError> {
        let w = &self.0;
        w.list_calls.fetch_add(1, Ordering::SeqCst);
        let mut g = w.gates.lock().unwrap();
        while g.list_held {
            g = w.turned.wait(g).unwrap();
        }
        drop(g);
        let reply = w
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| w.fallback.lock().unwrap().clone());
        w.list_returned.fetch_add(1, Ordering::SeqCst);
        reply
    }

    fn download(
        &self,
        version: Version,
        asset: AssetKind,
        limit: u64,
        sink: &mut dyn Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancel: &AtomicBool,
    ) -> Result<u64, DownloadError> {
        let w = &self.0;
        assert_eq!(version, NEWER, "a download of another version");
        w.downloads.lock().unwrap().push(asset);
        let mut g = w.gates.lock().unwrap();
        while g.downloads_held {
            w.download_waiting.store(true, Ordering::SeqCst);
            if cancel.load(Ordering::SeqCst) {
                w.download_waiting.store(false, Ordering::SeqCst);
                return Err(DownloadError::Cancelled);
            }
            g = w
                .turned
                .wait_timeout(g, Duration::from_millis(10))
                .unwrap()
                .0;
        }
        w.download_waiting.store(false, Ordering::SeqCst);
        drop(g);
        let data = match asset {
            AssetKind::Signature => w.sig.lock().unwrap().clone(),
            AssetKind::Exe => w.exe.lock().unwrap().clone(),
        };
        let total = Some(data.len() as u64);
        let mut written = 0u64;
        for chunk in data.chunks(8 * 1024) {
            if cancel.load(Ordering::SeqCst) {
                return Err(DownloadError::Cancelled);
            }
            if written + chunk.len() as u64 > limit {
                return Err(DownloadError::Transport(TransportError::TooLarge));
            }
            sink.write_all(chunk)
                .map_err(|e| DownloadError::Write(e.kind()))?;
            written += chunk.len() as u64;
            progress(written, total);
        }
        Ok(written)
    }
}

pub struct FakeClock(pub Arc<AtomicU64>);

impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct Setup {
    /// The `settings.json` the store holds when the app is made.
    pub saved: Option<Value>,
    /// The list's request starts held.
    pub list_held: bool,
    /// The fake shell to use; a default one when `None`.
    pub shell: Option<FakeShell>,
    /// The running exe's file name; [`EXE_NAME`] when `None`.
    pub exe_name: Option<&'static str>,
}

pub fn auto_on() -> Setup {
    Setup {
        saved: Some(json!({ "schema": 1, "hotkey": "Ctrl+Alt+X", "check_updates": true })),
        ..Setup::default()
    }
}

pub struct Harness {
    pub _tmp: tempfile::TempDir,
    pub store: PathBuf,
    pub exe: PathBuf,
    pub shell: FakeShell,
    pub wire: Arc<Wire>,
    pub now: Arc<AtomicU64>,
    pub app: Arc<App>,
}

/// An app, not started, with the fake transport, the fake clock at 0, the
/// test key, the running exe in a folder of its own and no ticker thread:
/// the tests tick it themselves.
pub fn harness(setup: Setup) -> Harness {
    let tmp = tempfile::tempdir().unwrap();
    let store = tmp.path().join("store");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(&store).unwrap();
    fs::create_dir_all(&bin).unwrap();
    if let Some(saved) = &setup.saved {
        save_settings(&store, saved);
    }
    let exe = bin.join(setup.exe_name.unwrap_or(EXE_NAME));
    fs::write(&exe, RUNNING_BYTES).unwrap();
    let wire = Wire::new();
    wire.gate(|g| g.list_held = setup.list_held);
    let now = Arc::new(AtomicU64::new(0));
    let shell = setup.shell.unwrap_or_default();
    let app = App::with_updates(
        AppConfig {
            store: Store::open(&store),
            shell: Box::new(shell.clone()),
            screen: None,
        },
        UpdateSetup {
            config: UpdateConfig {
                transport: Some(Box::new(FakeTransport(Arc::clone(&wire)))),
                running: Some(RUNNING),
                exe_path: Some(exe.clone()),
                public_key: Some(test_key()),
            },
            product: PRODUCT,
            clock: Box::new(FakeClock(Arc::clone(&now))),
            tick_every: None,
        },
    );
    Harness {
        _tmp: tmp,
        store,
        exe,
        shell,
        wire,
        now,
        app,
    }
}

impl Harness {
    pub fn calls(&self) -> usize {
        self.wire.list_calls.load(Ordering::SeqCst)
    }

    pub fn downloads(&self) -> Vec<AssetKind> {
        self.wire.downloads.lock().unwrap().clone()
    }

    pub fn reply(&self, reply: Reply) {
        self.wire.replies.lock().unwrap().push_back(reply);
    }

    pub fn hold_list(&self, held: bool) {
        self.wire.gate(|g| g.list_held = held);
    }

    pub fn hold_downloads(&self, held: bool) {
        self.wire.gate(|g| g.downloads_held = held);
    }

    /// One tick of the ticker at `t`, with the clock at `t`.
    pub fn at(&self, t: u64) {
        self.now.store(t, Ordering::SeqCst);
        self.app.tick_updates(t);
    }

    /// Ticks every ten minutes from `from` to `to`, both included.
    pub fn ticks(&self, from: u64, to: u64) {
        let mut t = from;
        while t <= to {
            self.at(t);
            t += 10 * MINUTE;
        }
        self.at(to);
    }

    pub fn wait_calls(&self, n: usize) {
        wait_until(&format!("{n} release list calls"), || self.calls() >= n);
    }

    /// Waits until every started request returned and its check ended: the
    /// last view sent is past checking. The app logs the outcome before it
    /// sends that view, and sends a checking view before any request.
    pub fn wait_ended(&self) -> SettingsView {
        wait_until("the check to end", || {
            self.wire.list_returned.load(Ordering::SeqCst) == self.calls()
                && self.app.get_app_settings().updates.update.state != UpdateState::Checking
                && self
                    .emitted()
                    .last()
                    .is_some_and(|v| v.updates.update.state != UpdateState::Checking)
        });
        self.app.get_app_settings()
    }

    /// A manual check answered with `reply`, waited for.
    pub fn manual(&self, reply: Reply) -> SettingsView {
        self.reply(reply);
        let before = self.calls();
        self.app.check_for_updates();
        self.wait_calls(before + 1);
        self.wait_ended()
    }

    pub fn update_lines(&self) -> Vec<String> {
        diag_lines(&self.store)
            .into_iter()
            .filter(|l| l.starts_with("updates:"))
            .collect()
    }

    pub fn emitted(&self) -> Vec<SettingsView> {
        self.shell.rec().app_settings.clone()
    }

    pub fn main_views(&self) -> Vec<View> {
        self.shell.rec().views.clone()
    }

    pub fn restarts(&self) -> usize {
        self.shell.rec().restarts
    }

    pub fn saved_settings(&self) -> Value {
        saved_settings(&self.store)
    }

    pub fn exe_bytes(&self) -> Vec<u8> {
        fs::read(&self.exe).unwrap()
    }

    /// The running exe's file name.
    pub fn exe_name(&self) -> String {
        self.exe.file_name().unwrap().to_string_lossy().into_owned()
    }

    pub fn folder(&self) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(self.exe.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }
}
