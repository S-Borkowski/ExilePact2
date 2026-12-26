//! Overlay shell logic without Tauri: app state behind one lock, the worker
//! thread that drains the tailer into the engine and announces a fresh view,
//! the IPC command handlers, mode and click-through state, debounced saves,
//! command-line options and log path discovery.
//!
//! `src-tauri` is glue around this crate: it implements [`Emitter`] (the
//! `qt:view` and `qt:row-change` events, and `qt:app-settings` for the
//! Settings window with the tray's menu and tooltip) and [`Window`]
//! (click-through, zoom, placement, the global shortcut, opening a link, the monitor's metrics
//! for the `auto` scale, the pid of the window in front, showing or
//! hiding the overlay for it, and the exit an installed update restarts
//! through), forwards each IPC
//! command to the [`App`] method of the same name, and makes a quit request
//! ([`App::request_quit`]) from the tray's Quit or a close of the overlay's
//! window before it exits. Keeping the logic here
//! means it tests with a fake emitter, clock and window, without a WebView
//! or a built UI.
//!
//! - [`app`]: [`App`], its threads and its commands (Context "Overlay window
//!   and threads", "IPC contract").
//! - [`cli`]: `--log PATH`, `--data PATH`, `--from-start`.
//! - [`discover`]: which `Client.txt` to follow.
//! - [`diag`]: what the diagnostic log may say.
//! - [`seed`]: the current area read back from the log when a tailer starts.
//! - [`screen`]: the opt-in screen reader's thread, which reads the game's
//!   window through a [`ScreenBackend`] the glue hands [`AppConfig`]
//!   (`qt-capture` on Windows), and its diagnostic lines (Context "Design:
//!   the reader thread").
//! - [`panels`]: the opt-in panel watcher's thread, which hides the overlay
//!   while a game panel is open under it, through a backend of its own the
//!   glue hands [`App::with_panels`] in a [`PanelConfig`] (Context "Design:
//!   the panel watcher").
//! - [`updates`]: the update check, asked only when the user orders it (the
//!   tray's *Check for updates*, the Settings window's *Check now*, or the
//!   opt-in `check_updates` setting, at launch and then daily), and the
//!   in-app install, only from the Settings window's install button
//!   ([`App::install_update`]): the quest tracker's product and tray menu
//!   ([`tray_menu`]), over the update logic both apps share (`ep-update`,
//!   re-exported there: when a check is due, the requests on a thread of
//!   their own through an [`UpdateTransport`] the glue hands
//!   [`App::with_updates`] in an [`UpdateConfig`] (`ep-net` on Windows),
//!   what the release list means, the signature check and the swap of the
//!   exe, and the Settings window's view, [`AppSettingsView`],
//!   `qt:app-settings`). This crate makes no request itself and does not
//!   depend on `ep-net`.

pub mod app;
pub mod cli;
pub mod diag;
pub mod discover;
mod objectives;
pub mod panels;
pub mod screen;
pub mod seed;
pub mod updates;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use qt_engine::QuestData;

pub use app::{
    auto_rescale, overlay_shown, scale_factor, waiting_for_area, App, AppConfig, Clock, Emitter,
    MonitorMetrics, Placement, QuitFrom, SystemClock, Window, DEFAULT_WINDOW_SIZE, HIDDEN_LINE,
    MIN_WINDOW_SIZE, NO_AREA_LINE, PANEL_LINE, SAVE_INTERVAL_MS, SHOWN_LINE, SHUTDOWN_TIMEOUT,
    WORKER_TICK,
};
pub use cli::Options;
pub use panels::PanelConfig;
pub use updates::{
    tray_menu, AppSettingsView, InstallState, TrayAction, TrayItem, TrayMenu, UpdateConfig,
    UpdateState, UpdateTransport, Version,
};
// What the glue names without depending on the library crates itself.
pub use qt_engine::QuestAction;
pub use qt_screen::ScreenBackend;
pub use qt_store::Store;
pub use qt_tailer::DEFAULT_POLL_INTERVAL;
pub use qt_viewmodel::{Frame, Mode, RowChange, View, ViewKind};

/// The quest data built into the executable.
pub const EMBEDDED_DATA: &str = include_str!("../../../data/quests.json");

/// The quest data: the file `path` names, else the data built in. A file
/// that cannot be used falls back to the built-in data, and built-in data
/// that cannot be used (a broken build) to no quests at all; either way the
/// second value is one sentence for the status line.
pub fn load_data(path: Option<&Path>) -> (Arc<QuestData>, Option<String>) {
    let mut note = None;
    if let Some(p) = path {
        match QuestData::load(p) {
            Ok(d) => return (Arc::new(d), None),
            Err(e) => {
                note = Some(format!(
                    "Quest data {} could not be used ({e}); the built-in data is in use.",
                    p.display()
                ))
            }
        }
    }
    match QuestData::parse(EMBEDDED_DATA) {
        Ok(d) => (Arc::new(d), note),
        Err(e) => (
            Arc::new(empty_data()),
            Some(format!("The built-in quest data is broken ({e}); no quests are listed.")),
        ),
    }
}

/// Quest data with no quests, for a build whose own data is broken.
fn empty_data() -> QuestData {
    QuestData {
        schema: qt_engine::SCHEMA,
        game_version: String::new(),
        poe2db_fetched: String::new(),
        source: String::new(),
        source_note: String::new(),
        npcs: Vec::new(),
        system_lines: Vec::new(),
        classes: Vec::new(),
        areas: BTreeMap::new(),
        quests: Vec::new(),
        remarks: Vec::new(),
    }
}
