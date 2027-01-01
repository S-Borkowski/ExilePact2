# Quest tracker

Design: the Exile theme is built from the [neutral steel/masonry kit](design/steel-masonry-kit/HANDOFF.md): its two finished rasters, its diamond status marks and its control treatments. The Quest Tracker's Exile theme is wired to this kit (2026-11-01/02, see [review-approved-ui](design/review-approved-ui.md)); the kit's "design assets only / deferred wiring" status (HANDOFF.md and the kit README) and its next-session sections are kept unchanged as provenance. The rejected warm palette is gone, and `npm --prefix apps/quest-tracker run corner-safety` measures that no text, mark or control paints over the frame artwork at any size, scale, text size or scroll position ([review](design/review-approved-ui.md)).

A small always-on-top overlay for Path of Exile 2 that lists the campaign
quests, says which ones are worth doing and why, and keeps each character's
progress. It learns that progress from the game's `Client.txt` log and from
nothing else, unless you turn on the opt-in *Read the screen* setting, which
also reads selected parts of the game's window with Windows OCR
("How detection works" › "Reading the screen"). In play mode over the game
it also copies small patches of the game's window, to hide the overlay
while a game panel is open under it, and reads no text ("How detection
works" › "Hiding under game panels"); that is always on since 0.1.1.

- Design brief (what the overlay shows, frames, icons, tokens, the export
  contract): [`ui-design-brief.md`](ui-design-brief.md)
- Research note (which quest steps leave a trace in the log, measured and
  labelled): [`quest-tracker-research.md`](quest-tracker-research.md)
- Facts about the log every mod can use:
  [`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Client log
  (Client.txt)"
- Harvested design (reference screenshots, component spec, reviews):
  [`design/`](design/)

## Overview

What it is:

- **Two visual themes, the same tracker.** Exile is the default: thin weathered
  steel rails and knot corners around a quiet dark field, a compact Quest Tracker /
  current Act bar, flat gold serif quest titles and white serif objectives.
  Character/class/level, worth headings and reward labels remain visible in play;
  six diamond fill/outline/pattern treatments show quest status without inner
  icons: in progress filled ivory inside its steel ring, hollow double-outline gold available, thin muted
  outline not yet available, silver-filled double outline done, hatched skipped,
  and dotted unknown. Existing status labels remain accessible and in tooltips.
  A small footer shows the
  configured edit shortcut. Buttons, toggles and sliders use the kit's steel greys; keyboard focus is a 2 px inset ivory ring. Select
  **Claude** to restore the previous visual theme. Use *Theme* in overlay
  Settings (edit mode), or *Appearance → Theme* in the tray's ordinary Settings
  window. The choice is saved and updates both windows; it changes no progress,
  mode, open frame, opacity, scale or saved window bounds. Switching modes
  changes interaction and controls, never the selected theme or its material. See the
  [22-feature preservation map](design/approved-ui-preservation.md) and
  [rendered review](design/review-approved-ui.md). In edit/settings mode, drag
  the functional header to move it; a fixed top-rail grab area stays
  available while the inset Settings content scrolls. Controls and resize edges
  keep their own actions. Exile has no separate Campaign journal artwork/header;
  its custom art frame is the only outer border, without the legacy CSS ring.

- **One window, `Quest Tracker.exe`.** The build's name since 0.2.0; a
  release download is `quest-tracker.exe`, the same program. A Tauri app:
  the log tailer, parser, quest engine, view-model and per-character store are Rust crates; the UI is
  Svelte and TypeScript in a transparent, undecorated, always-on-top window
  that stays off the taskbar. In play mode it never takes focus from the
  game; edit mode does, so its fields take typing.
- **Shown only over the game.** In play mode the overlay is visible only
  while the game's window or the overlay's own is in front; switch to a
  browser or the desktop and it hides, switch back and it shows again,
  without taking focus. From the game's start until a character is in an
  area it stays hidden, so it does not cover the login and
  character-select screens. In edit mode it is always shown.
- **A campaign quest list** (Acts 1 to 6 as poe2db numbers them, 101 quests in
  this version): each quest's status (locked, available, in progress, done,
  skipped, unknown), whether it is worth doing (`yes` for permanent stats such
  as passive points, spirit and resistances, `optional` for unlocks, gems and
  lasting items, `no` for story-only or currency-only content) and the reason,
  its rewards, its current step, and a link to its poe2db page.
- **Two modes.** *Play* is click-through: the mouse goes to the game and the
  panel shows no controls, and the window never takes focus from the game.
  *Edit* takes clicks and keyboard focus (so the Settings fields can be
  typed in): tick steps, mark quests done or skipped, switch or pin a
  character, open settings, move the window by dragging the panel's
  header (outside its buttons), and resize it by dragging the panel's
  edges and corners, as any Windows window. The global shortcut (default
  `Ctrl+Alt+Q`) switches between them. Back in play mode the panel shows
  the quest list: Settings, the character picker and a quest's detail
  close (since 0.1.1).
- **A window you size, a scale that zooms.** The window keeps the size you
  gave it by its edges in edit mode, across restarts; the *Scale* setting
  zooms the panel's contents and never resizes the window (since 0.1.1).
- **Two views.** *Next up* lists only what is available or in progress now,
  grouped by worth; *All* lists every act's quests under the act's header.
- **Skip sets a quest aside without losing it.** Any quest can be skipped
  in edit mode, one not picked up yet included, and so can the quests of a
  character still shown as "New character". A skipped quest stays
  tracked: the log keeps moving it, *Show skipped quests* lists it with the
  step it has reached, and Unskip shows it exactly where that progress is.
- **A find-it tip under a step.** A short "how to find it" hint, in
  the owner's own words or paraphrased from the community leveling guides
  (credited in the data), shows under the step it helps with, from a `tip`
  field in the quest data that can be extended by hand ("Quest data").
- **A tray icon.** The app's icon sits in the notification area, tooltip
  "Quest Tracker", with three menu entries: *Check for updates*,
  *Settings* and, under a separator, *Quit Quest Tracker*, the way to
  close the overlay even while play mode has it hidden. Closing its window
  quits too. While a newer version is known, a fourth entry, *Update
  available: X*, sits at the top and opens the Settings window, where the
  install button is.
- **A Settings window of its own**, opened from the tray, separate from
  the panel's settings frame. *Appearance → Theme* selects Exile or Claude.
  It also holds *Automatically check for updates*, off by default, a
  *Check now* button with the last check result, installation of a newer
  version, and the line "Created by ST4H".
- **An update check, only when you ask.** *Check for updates* in the tray,
  or *Check now* in the Settings window, asks GitHub once whether a newer
  Quest Tracker release is published; with *Automatically check for
  updates* on, it also asks once at launch and then once a day. The
  setting only checks: a newer version is announced in the window and the
  tray, and nothing is downloaded until you press the install button.
- **Install a newer version in the app.** The Settings window's *Install
  X and restart* button downloads the release's `quest-tracker.exe`,
  checks its signature against the key built into the app, puts it in
  place of the running exe and restarts into it, with the download's
  progress and *Cancel* meanwhile. When a step
  fails, the window says why in one line, with *Try again*, and the running
  app is untouched; a newer release that is not signed says it cannot be
  installed and offers no button. No update opens a release page or a
  browser. How it works and why the signature is the check:
  [`docs/app-updates.md`](../app-updates.md).
- **The row itself changes** when a quest becomes available, is started,
  has a step done or is done, while you play: the row is highlighted in its
  new status colour for about 2.5 s, the completed step fades out and the
  next one fades in, and a screen reader hears one sentence saying what
  changed. The highlight shows with Windows' animation effects off too;
  only the fades stop. Lines read as catch-up change rows without either.
- **Read the screen, off by default.** With this setting on, the overlay
  also reads the game's window: while the game is in front and a quest
  step the screen can finish is open in the current area, it copies up to
  three regions of the window (the boss bar's band, the lower-left list of
  voiced lines and the dialogue window) and reads them with Windows' own
  OCR, in memory. A boss's bar going ticks The Bloated Miller's slaying
  step and, since 1.0.2, finishes Beira of the Rotten Pack, Blackjaw, the
  Remnant and Tribal Vengeance (the bar-gone done gate); a QUEST COMPLETE
  banner in Servi's or Kaimana's window finishes The Slithering Dead and
  Tribal Medicine (the QUEST COMPLETE done gate, since 1.0.2); the character's
  remark at a boss's death ticks the slaying step of the Miller, Blackjaw
  and fourteen other bosses, and its remarks at 22 other quest
  moments tick 20 steps (first seeing the Tree of Souls ends "Search the
  Grelwood", for one), for each class poe2db gives a remark; and the
  QUEST COMPLETE banner in Renly's window ticks "Take Renly's
  reward". With Russian selected, the reader also checks the right-hand
  objective list, even between encounters. See [Russian client](#russian-client)
  for controls and [Privacy](#privacy) for the saved progress fields.
- **Hide under game panels, always on.** The overlay hides itself in play
  mode while one of seven game panels is open
  under its window (the inventory, the passive tree, the shop on M, the
  options on O, the world map on U, the stash and a merchant's trade
  window), and shows again once the panel closes. The Escape menu does not
  hide the overlay. That is the owner's choice of 2026-10-27, made after a
  live session had seen it hide: with the game's menu open, the tracker
  stays in view. It
  tells a panel is open by the colour of a few small patches of the game's
  window where that panel draws its frame, measured in a live session, and
  stores, logs and shows no pixel. Since 0.1.1 it has no setting: its
  toggle is gone, and a 0.1.0 settings file that turned it off no longer
  does.
- **A replay CLI**, `quest-tracker-replay`, that runs the same engine over a
  saved log without the game, the screen reader's trackers over a kept
  research capture (`screen`), and the panel check over one (`panels`).
- **A developer-only Python tool**, `py -3 -m tools.quest_tracker.poe2db`,
  that fetches poe2db.tw's quest pages to rebuild the quest data after a
  patch.

What it is not:

- It does not read game memory, hook, inject, send input to the game or talk
  to Grinding Gear Games. It reads one log file and draws its own window;
  only with *Read the screen* on does it also copy regions of the game's
  window from the screen, as a screenshot would, and read them with
  Windows' OCR; and, to hide under game panels, it copies small patches of
  that window in play mode and compares their colour, reading no text.
- It tracks campaign progress for your own characters. The supported log
  languages are English and Russian. See "Russian client" below for limits.
- It is not an installer: there is no setup, Authenticode code signing or
  bundled WebView2 runtime. It never updates on its own: a newer version
  is installed only when you press the Settings window's install button,
  and then it replaces only its own exe, keeping that exe's file name.
- It makes no network request unless you ask it to check for updates (the
  tray's *Check for updates*, the Settings window's *Check now*, or
  *Automatically check for updates* turned on) or to install one, and then
  only the requests to GitHub that "Privacy" › Network describes. The one
  link it opens, a quest's poe2db page, opens in your default browser.

## Platforms and prerequisites

- **Windows 10 or 11, 64-bit.**
- **The Microsoft Edge WebView2 runtime.** Windows 11 ships it, and most
  Windows 10 machines have it through Edge. The tracker does not
  bundle it; without it the window cannot start.
- **The game in windowed or borderless windowed fullscreen.** The game
  records the display mode in `Documents\My Games\Path of Exile 2\poe2_production_Config.ini`;
  the overlay needs `fullscreen=false` with
  `borderless_windowed_fullscreen=true` (or plain windowed).
- **Exclusive fullscreen cannot work.** In exclusive fullscreen the game owns
  the display output and the desktop compositor does not draw other windows
  over it, so an always-on-top window is hidden behind it or makes the game
  drop out of fullscreen. No setting of the overlay changes that.
- **For *Read the screen* only, use a 16:9 window and Windows OCR.**
  Install the Windows OCR pack matching the chosen interface language
  (`en-US` for English, `ru-RU` for Русский). If the pack is missing,
  screen reading stops with a warning. Log tracking and manual ticks
  still work. The regions it reads are fractions of the
  game's client area, measured on one setup: a 2560×1440 borderless
  window, English client, at the in-game UI scale used then. A window that
  is not 16:9 is refused while it lasts; other 16:9 sizes and other UI
  scales are untested (Known limitations).
- **For hiding under game panels: a 16:9 window,** as for *Read the
  screen*, though hiding is always on and needs no setting. The patches it copies are fractions of the game's client area,
  measured on the same setup (2560×1440 borderless, English client). While
  the window is not 16:9 it pauses, with the status line "Hiding under game
  panels is paused while the game's window is not 16:9 (<w>x<h>).", and the
  overlay is not hidden for a panel. It needs no OCR.
- **A `Client.txt` the game is writing.** The standalone client's is
  `C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt`
  (measured). For Steam, the tracker reads where Steam is installed (the
  registry values `HKCU\Software\Valve\Steam` `SteamPath` and
  `HKLM\SOFTWARE\WOW6432Node\Valve\Steam` `InstallPath`), reads Steam's
  list of libraries, `<Steam folder>\steamapps\libraryfolders.vdf`, and
  looks for `<library>\steamapps\common\Path of Exile 2\logs\Client.txt` in
  each library, on any drive, then in Steam's default folder. The registry
  values and the list's place and one-library shape were measured on a
  machine with Steam but no Steam copy of the game; its text format is
  Valve's own (`KeyValues.h`). The game's folder under `steamapps\common`,
  a second library's entry in the list, and that the Steam build writes its
  log there are reported, not measured on a Steam install
  ([research](quest-tracker-research.md#steam-installs-where-the-log-is)).
  When several logs exist, the one written to most recently is followed.
  Elsewhere, or if discovery picks the wrong one, pass `--log` or set the
  log path in Settings.

To build it from this checkout you also need the Rust toolchain for the MSVC
target (`cargo`; it was built here with cargo 1.98.1), the Visual Studio C++
build tools, and Node.js with npm. Every crate and npm package is pinned
exactly; build with `--locked` and `npm ci`.

## Command reference

All commands run from the checkout root.

### `Quest Tracker.exe`

The overlay. A build makes `target/release/Quest Tracker.exe` (since 0.2.0);
a release download is `quest-tracker.exe`, the same program, and the options
below are the same under either name.

```text
usage: quest-tracker [--log PATH] [--data PATH] [--from-start]
```

| Option | What it does |
|---|---|
| `--log PATH` | Follow this log. Ahead of the Settings log path and of discovery. Taken as given even if the file does not exist yet (the tracker waits for it). |
| `--data PATH` | Use this quest data file instead of the `data/quests.json` built into the executable. A file that fails validation falls back to the built-in data with a status line saying why. |
| `--from-start` | Read the whole existing log as catch-up, ignoring the saved position. Useful once after a fresh install with an existing log; catch-up lines never play a row transition. |

Each option also takes the `--name=value` form. An unknown argument is not
fatal: the overlay starts without options and says so in its status line and
diagnostic log. A second launch while one is running is refused (single
instance).

To quit, choose *Quit Quest Tracker* from the tray icon's menu (it works
while the overlay is hidden), or close the overlay's window (a close
request, `WM_CLOSE`, ends it shown or hidden). Either writes one `quit:`
line to the diagnostic log and then stops the tracker as on any exit,
saving progress first (`stop: ...`).

The tray icon's menu, top to bottom: *Update available: X* (only while a
newer version X is known: opens or focuses the Settings window, where the
install button is; no tray entry installs), *Check for updates* (opens or focuses the Settings window and
starts a check), *Settings* (opens or focuses the Settings window), a
separator, and *Quit Quest Tracker*. Its tooltip is `Quest Tracker`, or
`Quest Tracker (X available)` while a newer version is known. A left click
opens the menu too.

**The Settings window**, titled "Quest Tracker Settings", is an ordinary
window, decorated, dark and not resizable (420 by 328 at 1x, centred,
in the taskbar while open), separate from the panel's settings frame and
reached only from the tray. It is made the first time it is asked for and
destroyed when closed; asked for again while open, it is shown and
focused. It holds one section, *Updates*, and the line "Created by ST4H"
at the bottom; later settings are new sections. *Updates* has:

- **Automatically check for updates** (off), with the helper text "Asks
  GitHub once a day whether a newer version is out. Downloads nothing.
  Off: Quest Tracker never connects unless you ask it to check."
  `settings.json` stores it as `"check_updates"`; a file written before
  it existed loads it off. With it on, a check runs when the app starts
  (on the worker's first tick), then once a day after the last check
  started, and an hour after an automatic check failed. When checks
  happen is not stored: each launch with it on checks once.
- What the last check said: `Not checked yet.`, `Checking for updates…`,
  `You have the latest version (<running>).`, `Quest Tracker <new> is
  available. You have <running>.`, `No Quest Tracker release is published
  yet.` or `Could not check for updates: <reason>.`, the reason being one
  of `GitHub did not answer in time`, `GitHub could not be reached`, `the
  connection to GitHub was not secure`, `GitHub refused the check for now
  (rate limit), try again later` (status 403 or 429), `GitHub answered
  <status>`, `GitHub's answer was too large`, `GitHub's answer could not
  be read`, `the request stopped unexpectedly` (the request's own thread
  ended without an answer), `the request failed (error <code>)` or `this
  build cannot check for updates`.
- The install's line, under the check's, and its one button: **Install
  <new> and restart** while a newer, signed version is known;
  `Downloading Quest Tracker <new>…` with a progress bar, the amount
  received (`<n> KB of <total> MB`) and **Cancel**, which goes back to the
  install button; `Checking the signature of Quest Tracker <new>…`;
  `Quest Tracker <new> is installed. Restarting…`; `Could not install
  Quest Tracker <new>: <reason>.` with **Try again**, which runs the
  install again; or `<new> is available but cannot be installed: the
  release is not signed.` with no button (the release has no
  `quest-tracker.exe` or no `quest-tracker.exe.minisig`). The install's
  reasons: `the app's folder cannot be written (<error>)`, `the
  signature: <download reason>`, `the release's signature could not be
  read`, `the release's signature has an unsupported format`, `the update
  is signed with another key`, `the signature is for another file`, `the
  signature is for another version`, `the downloaded file does not match
  its signature`, `the downloaded file could not be read back (<error>)`,
  `the release's exe has an unexpected size (<n> bytes)`, `the download's
  size does not match the release (<n> of <total> bytes)`, `the running
  app could not be moved aside (<error>)`, `the new version could not be
  put in place (<error>)` (the running exe is moved back), `the new version
  could not be put in place, and the running app was left as .old
  (<error>)` (not expected: both renames are in one folder; said so it is
  never silent), `the app's update key could not be read`, `the release
  is not signed`, `this build
  cannot install updates` or `the install could not start (<error>)`, or a
  download's: `GitHub answered <status>`, `the download was redirected to
  an unexpected place`, `the download was redirected twice`, `the
  download ended early`, `the download was larger than the release
  lists`, `the download could not be saved (<error>)`, `this build cannot
  download updates` and the check's network reasons above.
- **Check now**, disabled while a check or an install runs; under the
  buttons, the running version.

A check never holds up the panel, the commands or the tracker's worker:
its one request runs on a thread of its own, and one check or install runs
at a time (a second request while one runs starts nothing). The newest
release is the highest published, non-prerelease release tagged
`quest-tracker-v<major>.<minor>.<patch>`; drafts, prereleases and other
tags are skipped. It is compared with the running build's version: newer
is announced, equal or older is up to date. In play mode, with the
Settings window in front, the overlay hides as it does for any other
window that is not the game's.

An install starts only from the install button (the command
`install_update`), never from the tray, the setting or a tick. It runs on
a thread of its own: it creates `quest-tracker.exe.download` beside the
exe, downloads the release's `quest-tracker.exe.minisig` and then its
`quest-tracker.exe` into that file (exactly the size the release lists),
checks the signature against the key built into the app, renames the
running exe to `quest-tracker.exe.old` and the download to
`quest-tracker.exe`, and then quits as the tray's *Quit* does (writing
`quit: restarting into the update` and saving progress) and starts the new
exe with the same arguments. A failure or a *Cancel* deletes the download
and leaves the running exe in place. At every start, a background thread
removes `quest-tracker.exe.old` and a stale `quest-tracker.exe.download`.
These names are for an exe that runs as `quest-tracker.exe`, as a release
download does: the `.download` and `.old` files, and the swapped-in exe,
take the running exe's own name, so a build that runs as
`Quest Tracker.exe` gets `Quest Tracker.exe.old`.
The whole flow, and the release key it checks against:
[`docs/app-updates.md`](../app-updates.md).

Which log it follows: `--log`, else the Settings log path, else discovery.
Discovery tries the standalone path above, then for each Steam folder the
registry names (`SteamPath` and `InstallPath`, the same folder counted
once) the log under that folder and under every library its
`steamapps\libraryfolders.vdf` lists, then Steam's default path. Of those
whose file exists it follows the one whose last line carries the newest
timestamp; a tie keeps that order. One `log: discovery` line in the
diagnostic log says which it chose and why (Platforms and prerequisites;
the Steam layout is reported, not measured on a Steam install). With none,
the panel shows the "no log found" state. The registry values and the
library lists are read once, when the app starts, and make the
candidates; clearing the log path setting chooses again among the same
candidates (reading each one's last line anew), so a Steam library added
while the app runs is found only after a restart.

A log path set or changed in Settings applies at once, with the game and
the tracker running: the old log's session ends (its character, and any
lines still waiting for one, are dropped), and the new log is followed
from its end, with the area and the character read back from its existing
history ("How detection works" › "The current area on start" and "The
character on start"). None of that history's quest progress is applied.

Settings (edit mode, the settings frame) and their defaults:

- **Theme** `exile`: Exile (new UI) or Claude (previous UI), in both Settings
  surfaces, saved as `settings.json`'s `"theme"`. Missing/invalid stored values
  use Exile without discarding other preferences. Invalid theme patches are
  refused as a unit. Theme changes no game setting.
- **Language** defaults to English. Select *Русский* in either the
  overlay's Settings or the tray's *Settings → Appearance*. Changes apply
  immediately, including to an open quest. The choice is saved as
  `"language": "ru"` in `settings.json`. English omits the field. Older
  preferences and unknown language values default to English.
- **Opacity** `0.9`, a slider from 0 to 1 in 0.05 steps. It is the panel
  background's opacity only: at 0 the background is gone, while text,
  icons, the panel's border and the edit-mode accent stay fully opaque,
  so edit mode is still told apart. It applies while the slider is
  dragged (at most one update per animation frame, the last value always
  sent), not only on release.
- **Scale** `auto`: an *Auto scale* switch, plus a slider for a fixed
  factor from 0.75 to 2 in 0.05 steps, applied as the webview zoom (see
  below). Since 0.1.1 it zooms the panel's contents only and never resizes
  the window, whose size is yours (below); the panel's frame fills the
  window at every scale (seen live at 0.75, 1.5 and 2, Live 14, after a
  first build left its margin zooming with the content). Moving the slider turns Auto off. It too applies while dragged:
  since each step rezooms the page under the pointer, the value follows
  the pointer's travel since the press, in screen pixels, over the track's
  width at the press, so the zoom changing does not move it; the arrow
  keys still step it. `settings.json` stores
  `"auto"` or the factor as a number; the earlier `"1"`, `"1.33"` and
  `"2"` load as those factors, and a malformed or out-of-range value loads
  as Auto.
- **Show skipped quests** (off): with it on, a skipped quest is shown
  whatever *Only worth-it* says: in *All* always, and in *Next up* when its
  tracked progress is available or in progress, after the unskipped rows of
  its worth group. It keeps its skipped mark and shows the step that
  progress has reached. With it off, no skipped quest is listed. **Only
  worth-it quests** (off) hides the quests that are not worth it and not
  skipped. Neither changes an act's counts.
- **Log path** (unset: discovery) and **hotkey** `Ctrl+Alt+Q` (the
  global-shortcut plugin's accelerator syntax).
- **Read the screen** (off) is under *Only worth-it quests*. In Russian,
  it also checks the current objectives and map journal ("How
  detection works" › "Reading the screen"). `settings.json` stores it as
  `"screen_reading"`. Turning it on starts the screen reader at once, and
  turning it off stops it (`screen: off` in the diagnostic log); an
  overlay started with it on starts the reader too. On a Windows without
  the selected OCR pack it refuses (Platforms and prerequisites).

Two switches of 0.1.0 are gone from the settings frame in 0.1.1, in both
modes. *Click-through (play mode)*: play mode is click-through and edit
mode takes clicks, as before, and the shortcut or the edit footer's way
back switches between them. *Hide under game panels*: play mode always
hides the overlay while one of the game panels in "How detection works" ›
"Hiding under game panels" is open under the overlay's window, and shows
it again once the panel closes, on a 16:9 game window (Platforms and
prerequisites). The panel watcher starts with the overlay on Windows
(`panels: on` at every start) and runs until it exits. A
`"hide_under_panels"` key in a 0.1.0 `settings.json`, on or off, is
ignored on load and gone after the next save, and a settings change that
names it is refused as unknown.

**The window's size is yours.** In edit mode the window is resizable:
each of the panel's four edges and four corners is a resize handle, a
band a few pixels wide straddling its border that shows the matching
resize cursor and draws nothing, and a left-button press on it resizes
the window from that edge or corner, as any Windows window. The panel
fills the window and its body scrolls. In the Claude theme a 12 px
transparent margin around it holds its shadow, and each handle straddles
the panel's border; in the Exile theme the panel and its steel frame reach
the window's edge, with no margin, and each handle lies just inside that
edge. In play mode the window is not resizable
and no handle is there, so the whole window stays click-through; the
collapsed badge has none. A resize made in edit mode is kept like a move,
in `settings.json`'s `"window"` object beside `"x"` and `"y"`, as
`"width"` and `"height"` in whole logical pixels, so a DPI change keeps
the panel's apparent size; it is applied at the next start. A resize in
play mode is not kept. The smallest window is 320 by 240 logical pixels,
whatever the zoom; content and controls remain reachable by scrolling. A
saved size below it loads as that minimum. With no saved size, the
window opens at 364 by 384 logical pixels (in Claude, 340 by 360 paint
plus the 12 px margin on each side; in Exile, all of it paint) times the
starting zoom, never below the minimum, and that
size is not saved until you resize. Seen live (Live 14, 2026-10-28): the
resize cursor at the left edge, the bottom edge and the bottom-left
corner, the window resized from each, its size and place kept across a
restart, and in play mode a click just inside the left edge reached the
game.

There is no dock side. A window with no saved position goes to the right
side of its monitor, below the game's minimap; in edit mode you drag it by the panel's header
(outside its buttons) and the position is saved. A `dock` key in an older
`settings.json` is ignored on load, and a settings change that names it is
refused as unknown. A hotkey that cannot be registered keeps the
old one working and says so in the status line. If the shortcut cannot be
registered at launch, the overlay starts in edit mode instead of play
mode, since without a shortcut play mode could not be left: the status line
says so, and the diagnostic log names the `settings.json` whose `"hotkey"`
you can change.

Scale `auto` picks the zoom by the monitor the window is on (the zoom only;
the window keeps its size): 1x below
1440 px of monitor height, 1.33x from 1440 and 2x from 2160 (physical
pixels), divided by Windows' DPI scale for that monitor (which the webview
already applies), and never below 1. So a 1440p screen at 100% gets 1.33x,
a 4K screen at 150% gets 1.33x and at 200% gets 1x, and a 1080p screen at
150% stays at Windows' 150%. Auto is worked out at start, after the
window is placed (so from the monitor it was placed on), when the scale
setting changes, and again whenever the window moves to another monitor or
that monitor's DPI scale changes; the zoom is applied only when it differs
from the one already applied, and a window at its default place (never
dragged) is placed again after it. A fixed scale never reads the monitor. The diagnostic log records what
Auto chose from (`scale auto: monitor … px high at DPI scale … -> zoom …`
at start, `scale auto: the window is now on a monitor … -> zoom …` after a
move or a DPI change).

**What the diagnostic log says.** `overlay.log`, in the store folder
("Privacy"), records the tracker's decisions, never a line of the game's
log. It never names a character: where a line below shows `<name>`, the
log writes `character #<token>` for one of yours (six hex digits that stand
for one name until the overlay exits, so its lines can be followed within a
run, and are drawn at random each run, so a shared log cannot be checked
against a guessed name), `an unconfirmed character` for one only a level-up
named, or `none`. The lines to look for when a quest did not advance:

- `area from log: <area code>`: the current area, read back from the log
  before the position the tailer starts at ("How detection works"). When
  it found none: `area from log: none (no area line in the <n> bytes before
  offset <offset>)` or `area from log: none (a session marker follows the
  last area line)`. When it did not look: `area from log: not read (the
  tailer reads the log from offset 0)` or `area from log: not read (the log
  does not exist yet)`. When the read failed: `error: area from log:
  <error>; the area is unknown`.
- `character from log: <name> (level <n>, from the newest session; rule
  history)`: the character read back from the same lines and made current
  without any of their quest progress, when the tailer starts at the end
  of a log with no saved position (a first run, or a log path set or
  changed in Settings) or resumes from a saved position (a relaunch).
  `from an earlier session than the newest` when the
  newest session names nobody. In a session that has only entered The
  Riverbank the rule names the branch taken: `rule riverbank-history`,
  `rule riverbank-stage` (the one stored character at The Riverbank's
  stage), `none (... <name> stays pinned; rule riverbank-pinned)` or
  `none (... <n> stored characters at its stage, none until a level-up
  names one; rule riverbank-none)`. With no evidence: `character from log:
  none (no level-up or reward line in the lines read back; rule
  no-evidence)`, or `character from log: none (only level-ups of names seen
  joining or leaving; rule no-evidence)` when every level-up read back
  belongs to a name seen joining or leaving in its session. When the read
  back failed: `character from log: none (the log could not be read:
  <error>)`. When it did not look: `character from log: not read (the
  new character from its record stays current)` (an unnamed new character
  reopened at app start, which a read character would hide), `not read
  (the tailer reads the log from offset 0)` or `not read (the log does not
  exist yet)`; `character from log: none (the log is empty)` for an empty
  log.
- `session start` on a live log opening or an INFO connection to the
  login server. A connection to an instance server during ordinary travel
  does not start a session. Catch-up lines are summarised instead. If you
  return to login without a pin, see "Returning to login without a pin".
- `character from log: not read (waiting for login confirmation)` on
  resuming a saved login check. The area can still be read back. If
  *Tracking paused* appears, select the character you are playing in
  edit mode (see "A pin after login" below).
- `log: discovery chose <path> (<why>)`, then `; also found <path> (last
  line <timestamp>)` for every other log found, `; no log at <paths>` for
  the candidates with no log (a Steam library without the game among
  them), and what reading Steam's registry values and library lists found:
  `Steam at <folder>: library list read, <n> libraries`, `Steam at
  <folder>: no library list at <path>`, `... library list <path> is
  malformed (<why>)` or `... library list <path> unreadable (<error>)`, the
  last three followed by `; only the Steam folder is tried`; `Steam: the
  registry value <value> could not be read (Win32 error <code>)` for each
  value whose read failed (access denied, a value that is not a plain
  string); and, when no value names a folder, `Steam: not installed by the
  registry (neither SteamPath nor InstallPath is set)` if both are not set,
  or else `Steam: no folder from the registry (...)`, naming each value
  that was read as not set or as set but empty (a blank value or a failed
  read does not show that Steam is absent).
  A log that exists but could not be opened or read is named
  `<path> (unreadable: <error>)`, chosen or also found, in place of its
  last line. `<why>` is `the only log found`, `its last line is the
  newest, <timestamp>`, a tie, or no readable timestamp.
  Written each time discovery runs; `log: discovery found no log` when
  nothing exists.
- `log: the log path changed: the old log's session ended`: a log path set
  or changed while the tracker runs.
- `area unknown: refused <quest id>`: a signal of that quest, tied to an
  area, arrived while the area was unknown and was not counted.
- `catch-up: <n> lines read, character <name>, area <code|unknown>`: after
  each batch of catch-up lines, the character and the area the catch-up
  left the tracker in (the area may have changed without a live area
  line); the character reads `a new character (The Riverbank)` while the
  new character has no name yet.
- What happened to the new character from The Riverbank ("How detection
  works"), written for catch-up lines as well as live ones, so a pin given
  up or kept while catching up is explained too. A level-1 entry to The
  Riverbank writes nothing itself: it opens a 5 s relog window, and these
  lines are written from what the window decides when it closes:
  - `character: a new character (The Riverbank)` when the relog window
    closes without a relog and a new character starts, and
    `character: the new character resumed (The Riverbank)` when it closes
    on an entry to the same instance as a parked one; either is followed
    by `character: pin on <name> released for the new character` when it
    released a pin. They come when the next line closes the window, or,
    on a quiet log, when the overlay's clock does: at most about 7.5 s
    after the entry (6 s counted from the log's whole-second timestamps,
    up to 1 s of offset between a line's stamp and when it was written,
    and two 250 ms polls);
  - `character: <name> relogged in The Riverbank, kept` when the character
    build line named a stored character in time: a relog, not a new
    character. A relog writes only this line: no new-character, pin or
    resumed line comes before or after it;
  - `character: the new character parked at a session start` (with `, pin
    on <name> restored` when it gave a pin back);
  - `character: a parked new character replaced by another instance of The
    Riverbank, <n> events dropped`;
  - `character: the new character named <name> by a level-up`, or
    `character: the new character's progress given to <name>, pinned` when
    you pinned a character while it was open.
- At start, when `new-character.json` holds a record: `character: the new
  character reopened from its record` or `character: a parked new
  character loaded from its record`; `character: the new character's
  record could not be read and was set aside` (quarantined) or `error: the
  new character's record: <error>` when it cannot be used.
- `character: <from> -> <to>` whenever the current character changes.
- `row change <id> <kind> (<quest id>)` for each live change sent to a
  row (`available`, `step_done` or `quest_done`; a quest started by its
  `start` signal is a `step_done` with no step completed).
- `visibility: hidden (the window in front is neither the overlay nor the
  game pid from the log)` when play mode hides the overlay because neither
  the game's window nor the overlay's own is in front, and `visibility:
  shown` when it shows again (or edit mode shows it). Each change is
  written once; no window title, other program's name or other pid is
  ever written. The game's window is told by its process id, the `<pid>`
  in the `[<LEVEL> Client <pid>]` header of the newest log line read (at
  start, read back from the log before the start position with the
  current area). Until a line with that header has been read, the overlay
  stays shown.
- `visibility: hidden (no character in an area yet this session)` when
  play mode hides the overlay after a session marker (a log opening or
  login-server connection), whatever window is in front, so it does not
  cover the login and
  character-select screens. It is written once per hide; a launch that
  writes the marker again only restarts the wait. The session's first area
  line (`Generating level <n> area ...`) lifts it, with `visibility: shown`,
  or the hidden line above when another program's window is in front. At
  start, the marker and area lines read back from the log count the same
  way, so a last session with an area line starts with the hide lifted.
  The hide holds only while the game pid from the log is trusted: once
  that pid is not used to hide the overlay (below), it shows as before.
  Edit mode is always shown, so the hotkey still reaches the settings.
- `visibility: hidden (a game panel is open under the overlay)` when play
  mode hides the overlay because the panel watcher reads a game panel
  open under it, and `visibility: shown` once the panel closes (or the
  watcher pauses or stops). The other two hides come first: with no
  character in an area yet, or another program's window in front, the
  line names that reason and the watcher does not read.
- The game pid it compares with, each time it changes: `game pid: <pid>
  (from <source>)`, the source being `a live line's header`, `a catch-up
  line's header` or `the log before the tailer's start`. A pid from a live
  line is the running game's. One read only from catch-up or from before
  the start may be an old log's, so it is trusted for 10 s: `game pid:
  <pid> confirmed (its window is in front)` when a window of that pid comes
  to the front within them, or `game pid: <pid> not used to hide the
  overlay (no live line and no window of it in front for 10 s: the log may
  be one the running game does not write to)` when none does. From then on
  that pid hides nothing, and only a live line with it trusts it again (a
  window in front does not, since Windows reuses pids).
- `tray: icon shown` at start, or `error: tray icon: <reason>` when the
  tray icon could not be made; the overlay then runs on without it (quit by
  closing its window). `error: tray menu: <reason>` when its menu could not
  be brought up to date.
- `updates: ...` lines: `updates: automatic checks turned on` and
  `updates: automatic checks turned off` when the setting changes;
  `updates: check started (manual)` or `updates: check started
  (automatic)`; then one of `updates: up to date (running <cur>, latest
  <new>)`, `updates: <new> available (running <cur>)`, `updates: no
  release published` and `updates: check failed: <reason>` (the reasons of
  the Settings window above); `error: the update check thread did not
  start: <reason>` on that failure. For an install: `updates: install of
  <new> started`, `updates: signature of <new> checked`, `updates:
  replaced the running exe with <new>, restarting`, then `quit: restarting
  into the update`, the `stop: ...` line and `updates: restarted into the
  new exe`; or `updates: install failed: <reason>` (the install's reasons
  above), `updates: install cancelled`, `updates: install refused:
  <reason>` (`a check is running`, `an install is running`, `the app is
  restarting`, `the app is closing`, `no newer version is known` or `the
  release is not signed`) and `updates: the partial download could not be
  removed (<error>)`. At every start one `updates: cleanup: nothing to
  remove`, or `updates: cleanup: removed quest-tracker.exe.old` (each file
  removed, and `could not remove <file> (<error>)` for one still held
  after about 30 s). On the restart's and the cleanup's failures: `error:
  freeing the shortcut before the restart: <reason>`, `error: restart:
  the new exe did not start (<error>)`, `error: restart: the app's own path
  is unknown`, `error: the app's own path is unknown (<error>); updates
  cannot be installed` and `error: the update cleanup thread did not start:
  <reason>`. No URL is ever logged. Of GitHub's answers a line
  can hold the version they name, the status of one the app cannot use and,
  when an install fails over the exe's size, the size listed and how much
  arrived ([`docs/app-updates.md`](../app-updates.md)).
- `quit: from the tray` or `quit: the window was closed`: the first quit
  request (a second writes nothing), followed by the `stop: ...` line of
  the shutdown. With the screen reader running, that line names it too
  (`stop: tailer, worker and screen reader ended, progress saved`), and so
  with the panel watcher (`stop: tailer, worker, screen reader and panel
  watcher ended, progress saved` with both, `stop: tailer, worker and
  panel watcher ended, progress saved` with the watcher alone).
- `screen: ...` lines, with *Read the screen* on: when the reader starts,
  idles, reads, is refused or covered, sees a bar go or a banner, and once
  a minute. Every form is in "How detection works" › "Reading the screen".
- `panels: ...` lines, on Windows from every start: `panels: on` (since
  0.1.1 there is no `panels: off`: the watcher stops only with the
  overlay, on the `stop: ...` line); `panels: idle (<reason>)` and `panels: paused (<reason>)`,
  `panels: resumed` and `panels: stopped after an error`; `panels: overlay
  at x <a> to <b>, y <c> to <d>`, the overlay's place over the game's
  window; `panels: <entry> open`, `panels: <entry> closed` and `panels:
  <entry> unseen under the overlay`; and once a minute `panels: minute:
  <n> reads, <n> copies, <n> open, <n> black copies, busy <n> ms`,
  followed by one `panels: <entry> best read: <r> of <n> probes read, <c>
  in colour, <s> within spread, <m> match, <k> needed` line per entry read
  in that minute, which says in counts why an entry kept reading closed.
  An error's detail goes on an `error: panel watcher: ` line. Every form,
  and how to read a best-read line, is in "How detection works" › "Hiding
  under game panels".

Build it:

```sh
npm --prefix apps/quest-tracker ci            # only when apps/quest-tracker/node_modules is missing
npm --prefix apps/quest-tracker run release   # tauri build --no-bundle, then the replay CLI
# -> apps/quest-tracker/target/release/Quest Tracker.exe
# -> apps/quest-tracker/target/release/quest-tracker-replay.exe
```

`npm run release` builds both executables: `tauri build --no-bundle` for
the overlay, then `cargo build --release -p qt-replay --locked` for the
replay CLI. The overlay's name comes from `mainBinaryName` in
`src-tauri/tauri.conf.json`. The release workflow copies it to
`quest-tracker.exe`, the asset name every installed copy's update asks for
and the name its signature is made for.

### `quest-tracker-replay`

The same engine over a saved log, without the game or a window.
`npm run release` builds it as
`apps/quest-tracker/target/release/quest-tracker-replay.exe`; on its own,
build it with `cargo build --manifest-path apps/quest-tracker/Cargo.toml -p
qt-replay --locked --release`, or run it in place:

```sh
cargo run --manifest-path apps/quest-tracker/Cargo.toml -p qt-replay --locked -q -- state path/to/Client.txt
```

```text
Usage: quest-tracker-replay <command> <log> [--data PATH] [--json] [--speakers NAMES]
```

| Command | Prints |
|---|---|
| `events` | One recognised event per line (never chat, unknown speakers or other players' names). |
| `state` | The engine over the whole log, no store: a summary line (`<n> lines, client <version>, <h> events held, <d> dropped before any character, <x> dropped with a replaced new character, <r> refused`), then per own character its class, level and quests by status per act. The class is the one the log last gave, which is the ascendancy's name once the character has ascended; `base_class` (in `--json`, and as `<class>, a <base class>` in the text form when the two differ, e.g. `Master at Arms, a Duelist`) is the class the data's `classes` table resolves it to, `null` for a name the table does not have. `dropped` counts events that came before any character and went to none (including those held when a new character from The Riverbank started); `dropped_new_character` counts, apart from it, the events of an unnamed new character that a level-1 entry to another instance of The Riverbank replaced; `refused` counts area-tied signals refused while the area was unknown, so a quest that did not advance because the area was unknown is told apart from a signal that never matched. A level-1 entry to The Riverbank whose relog window is still open at the end of the log is decided as the overlay would decide it on a quiet log, 6 s after the last line, and the summary then adds `a relog window was still open: closed at the end of the log, as the overlay would 6 s after the last line`. With `--json`, one object `{"lines", "client_version", "held", "dropped", "dropped_new_character", "refused", "relog_window_closed_at_end", "characters": [{"name", "class", "base_class", "level", "own", "active", "quests": {<id>: <status>}, "acts"}], "new_character"}` (`new_character`: the unnamed new character's class, base class, level, event count, quests and acts, or `null`). |
| `import` | `state`, then written to the store (`QUEST_TRACKER_DIR`, else `%LOCALAPPDATA%\ExilePact2\quest-tracker`) with the position at the end of the log, so the overlay resumes from there. Running it twice leaves the same files. |
| `scan` | Per area code: display name, entries, reward lines, points lines, allowlisted speakers and system lines, as counts (no chat, no character names). The input for building the quest data. |
| `screen` | The screen reader's trackers over a kept research capture instead of a log (below). |
| `panels` | Hiding under game panels over a kept research capture: `measure` (the panels' footprints and probe candidates) and `detect` (the shipped panel table's test per frame); and two research commands for the raw copies the app reads, `grab` and `probe` (below). |

| Option | What it does |
|---|---|
| `--data PATH` | Quest data file (default: the `data/quests.json` built in). |
| `--json` | JSON output (`events`: one object per line). |
| `--speakers NAMES` | Extra speakers to allowlist for `events` and `scan`, comma-separated; may be repeated. |
| `-h`, `--help` | The usage text. |

The log is opened read-only. Exit codes: `0` done, `1` error, `2` no such log
file (for `panels`, a capture folder without its index), `64` usage error.

**`quest-tracker-replay screen`** runs the same trackers the overlay's
screen reader uses over a research session's kept capture, without the
game or a screen:

```text
Usage: quest-tracker-replay screen --live FOLDER [--bar NAME]... [--dialogue NPC]...
                                   [--class CLASS [--data PATH]]
```

| Option | What it does |
|---|---|
| `--live FOLDER` | The kept live folder (required). It reads `FOLDER\i3\frames.jsonl`, the capture's index, and `FOLDER\i3\ocr.jsonl`, its OCR cache ([`outside-instruments.md`](outside-instruments.md) § "Instrument 3: screen capture, OCR and the marker"). |
| `--bar NAME` | A boss whose bar going is `bar_gone`; may be repeated. |
| `--dialogue NPC` | An NPC whose QUEST COMPLETE banner is `quest_complete`; may be repeated. |
| `--class CLASS` | Read `kill_remark` for every boss the quest data has a kill-remark text of that class for (the `remarks` table, "Quest data"). |
| `--data PATH` | The quest data file for `--class` (default: the one built in). |
| `-h`, `--help` | The usage text. |

Each region is observed from the frames of the smallest captured band that
contains it, and each frame becomes one read as the reader would make it:
a frame the capture skipped, one taken with the game not in front, and a
black copy are hidden reads; any other frame with cached OCR is a visible
read of the lines whose box lies wholly inside the region (the heading
strip, for a shut read of the dialogue window); a frame with no cached OCR
is skipped, never counted absent. The overlay's reader copies only the
region, so it would read a line across the region's edge clipped; the cache
holds that line whole, so the replay drops it and the summary counts it in
the region's `straddling`. It prints one JSON object per event, `{"event",
"target", "at"}` (its kind, the boss or NPC, and when, in UTC; a
`bar_gone` adds `"last_present"`), then a summary line `{"summary":
{"frames", "ocr_cached", "regions", "bar": {"present", "absent",
"covered"}, "events"}}`, where each region's object holds `"band"`,
`"visible"`, `"hidden"`, `"no_ocr"` and `"straddling"`. It prints no OCR
text and writes nothing. Exit codes: `0` done, `1` a missing or unreadable
index, `64` usage error. The kept captures of Lives 6 and 8 are what the trackers'
numbers were settled against; they stay outside the repository.

**`quest-tracker-replay panels`** runs the probe test of hiding under game panels
over a kept capture, measures where each panel draws, and, for a
developer checking the table, copies the game's window once and reports
each probe on that copy:

```text
Usage: quest-tracker-replay panels measure --live FOLDER --windows FILE
       quest-tracker-replay panels detect  --live FOLDER [--windows FILE]
       quest-tracker-replay panels grab    --pid PID --out FILE
       quest-tracker-replay panels probe   --frame FILE [--overlay X0,Y0,X1,Y1]
```

| Option | What it does |
|---|---|
| `--live FOLDER` | The kept live folder (`measure`, `detect`). It reads `FOLDER\i3\frames.jsonl` and decodes its whole-client frames (band `bottom`, with a path, `rect` equal to `client`) from their JPEGs; every other line is skipped and counted. A folder without the index is refused with exit `2` and one line naming the missing file. |
| `--windows FILE` | The windows file (required by `measure`, optional for `detect`): one window per line, `<panel-id> <round> <open-utc> <close-utc>`, the open press made once the panel is fully open and the close press once it has closed; `#` starts a comment. A window's frames are those from 0.5 s after its open press to 0.5 s before its close press. |
| `--pid PID` | The game's process id (`grab`). |
| `--out FILE` | The frame `grab` writes, outside every git checkout. |
| `--frame FILE` | The frame `probe` reads: a grab's `.bmp` or a kept capture's `.jpg`. |
| `--overlay X0,Y0,X1,Y1` | The overlay's rect as fractions of the client rect, as the watcher's `panels: overlay at` line gives them; `probe` reads none of the probes touching it, as the watcher reads none while the overlay is visible. |
| `-h`, `--help` | The usage text. |

What each prints, as JSON lines:

- **`measure`**, one line per panel id in the windows file, `{"panel",
  "windows", "frames", "footprint", "candidates", "probes",
  "suspect_closed"}`: each window's frames, closed reference frames and
  footprint, their union, and the ranked probe candidates, each with its
  `rect`, `bgr`, `spread`, `luma_std`, `margin`, `least`, `closed_near` and
  `outside_reach` (outside the default overlay's reach, x 0.78 to 1.0,
  y 0.30 to 0.97); then `{"summary": {"frames", "skipped", "black",
  "background", "closed", "panels"}}`. A footprint is the bounding box of
  the grid cells (32 px at 2560 wide) whose colour changed from the
  window's closed reference in 90% of its frames; a candidate is a 16 px
  patch stable in the panel's open frames and far from itself in every
  closed one, ranked by that margin. `suspect_closed` names closed frames
  near most candidates: a panel open outside every window.
- **`detect`**, per frame `{"utc", "foreground", "open": [<entry ids>]}`,
  the shipped table's raw test (no tracker, no overlay); with `--windows`,
  per window `{"window", "round", "from", "to", "frames", "detected",
  "covered"}` (`detected`: the window's frames with an entry open whose
  `opens_for` holds the window's panel; `covered`: whether any entry
  stands for it) and once `{"outside": {"frames", "detected": {<entry>:
  <n>}}}` over the frames more than 3 s before or 2 s after every window;
  last `{"summary": {"frames", "skipped", "black", "table": {<entry>:
  [<opens_for>]}}}`.
- **`grab`** (research) copies the game's whole client area once, through
  the same GDI route the panel watcher copies through, with the process
  made DPI-aware first, and writes it losslessly as an uncompressed 32-bit
  BMP. Before any screen call it refuses, with exit `1` and one line
  saying why, a `FILE` that exists and a folder inside a git checkout (a
  `.git` in it or in any parent): a frame is research data kept beside a
  session's capture, never in a repository. It prints `{"grab": <path>,
  "utc", "client": [<w>, <h>]}`; the client size says whether the copy is
  in physical pixels. The app never writes a frame.
- **`probe`** (research), for each entry of the shipped table, per probe
  `{"entry", "probe", "readable", "mean_bgr", "luma_std", "in_colour",
  "within_spread", "match"}` and per entry `{"entry", "read", "counts":
  {"read", "in_colour", "within_spread", "match", "needed"}}`, then
  `{"summary": {"frame", "client"}}`. It cuts each probe at the pixel rect
  the watcher copies for the frame's size, and its counts and verdict are
  the watcher's own, so an entry's counts are the ones a `best read:` line
  would give for a read of that frame.

Nothing but `grab` writes, and numbers go to stdout only: no pixel array,
crop or image. `measure` and `detect` read the quality-90 JPEG frames of
the research capture, `probe` a raw grab as the watcher reads it, which is
how a table tuned on JPEG frames is checked against raw copies.

### `py -3 -m tools.quest_tracker.poe2db` (developer-only)

The only network code in this feature besides the app's update check and
install ("Privacy" › Network), and it only asks poe2db.tw. Standard
library only.

| Command | Options | What it does |
|---|---|---|
| `fetch` | `--cache DIR`, `--delay S` (default 3, refused under 2), `--only SLUG ...`, `--max-age DAYS` (default 7), `--include-endgame` | Reads `robots.txt` and skips what it disallows, then fetches the quest index and the campaign quest pages one at a time, `--delay` seconds apart, with a User-Agent naming the tool and this repository. Pages cached within `--max-age` days are left alone. Act 10 and act-less MasterMission quests only with `--include-endgame`. |
| `fetch-classes` | `CLASS ...` (e.g. `Warrior Mercenary Ranger Huntress Witch Sorceress Monk Druid`, the eight classes whose pages carry campaign remarks; `Ascendancy_class` is fetched the same way for the `classes` table), `--cache DIR`, `--delay S`, `--max-age DAYS` | Fetches the named poe2db class pages into the cache, politely and under the same robots.txt and delay rules as `fetch`, for their remarks. |
| `extract` | `--cache DIR`, `--out FILE` (default `<cache>\quests-draft.json`), `--with-dialogue` | Drafts one JSON entry per cached quest page (slug, URL, fetch date, name, type, act, rewards, steps; NPC dialogue only with `--with-dialogue`). A page without a steps table is drafted with zero steps and named on stderr; an index with no quest, a malformed steps table, or no steps table in any page stops with a non-zero exit naming the slug. |
| `remarks` | `--cache DIR`, `--data FILE` (default `apps/quest-tracker/data/quests.json`), `--class CLASS ...` | Prints a draft of the cached class pages' kill-remark rows whose boss the quest data names (`remarks` table entries), never a whole table. |
| `remarks --keys` | `--part P` (required; `act1`, `act2`, `act3`, `act4`, `act5` or `act6`), `--cache DIR`, `--data FILE` | For curating the remark ledger: one JSON line per campaign key of part P, in page order, with its sound tags, each class's texts after the text rules, the keys sharing a text, and up to five candidate `quest/step` ids. Stdout only. |
| `remarks --ledger DIR --check` | `--part P`, `--ledger-only`, `--cache DIR`, `--data FILE` | Checks the remark ledger ("Quest data" › "The remark ledger") against the eight cached class pages and, unless `--ledger-only`, the quest data's `remarks` rows and `remark`/`kill_remark` signals. Prints each class gap (`gap: ...`) and finding (`finding: ...`), one per line, then a `summary:` line with the key, attachment, per-code skip, row, dropped-text and gap counts; exits 0 only with no finding. With `--part`, only that part's file is read. All eight classes must be cached. |
| `remarks --ledger DIR --apply` | `--cache DIR`, `--data FILE` | Rewrites only the data file's `remarks` array with the ledger's rows (parts in order, entries in file order, classes Warrior to Druid), keeping every other byte and the file's line endings; a second run changes nothing. Writes nothing if the ledger alone has a finding. It adds no signal: a new attachment's `remark` signal is added to its step by hand. |
| `coverage` | `--log LOG` (required, read-only), `--cache DIR` | Per cached page, how many dialogue snippets match a logged line of the same NPC exactly, by containment, or by a shared 4-word run. Counts only, never text. |

The cache defaults to `%LOCALAPPDATA%\ExilePact2\quest-tracker\poe2db-cache\`;
both the cache and `--out` are refused inside a git checkout, because raw
pages are never tracked. `--help` on the tool and on each command prints the
same options.

### `tools/quest_tracker/outside/` (developer-only)

Research instruments that watch the game from outside its process, built
for Live 6's question whether Beira's wordless death cry can be seen at
all: a file-I/O trace of the game's reads of `Content.ggpk`, a
process-loopback recording of the game's audio, and screen captures read by
OCR afterwards, with the session analysis that checks them. The tracker
does not use them. Every command and script, the live folder, the one step
that needs an admin prompt and what never leaves the machine are in
[`outside-instruments.md`](outside-instruments.md). Live 8's on-screen
text session (the boss bar under each panel, the character's kill remark,
Renly's dialogue window and the `output_all_dialogue_to_chat` option) is
checked by the `screentext` session analysis,
`py -3 -m tools.quest_tracker.outside.screentext`, described there.

Separately, `py -3 -m tools.quest_tracker.outside.datc64 FILE
--schema|--find|--fk` is a static reader of an extracted
`data/balance/*.datc64` table from the local ggpk extract (no game process);
the format and the field-to-table/column map are in
[`RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Balance data tables".

On that reader, `py -3 -m tools.quest_tracker.outside.classlines` reads the
classes' remark texts and ascendancies from the game's own tables
(`charactertextaudio.datc64` and its two link tables, `characters.datc64`,
`ascendancy.datc64`), for the two classes whose poe2db pages carry no
campaign remark. Every result is a static reading of the extract, never a
measurement; it prints no whole table, refuses an extract or an output
inside a git checkout, and exits 2 naming the table when one is missing.

| Command | What it does |
|---|---|
| `classes [--data FILE]` | Each class and its ascendancies; with `--data`, compared with the data's `classes` table (exit 1 on a difference). |
| `control --data FILE` | The positive control for the join: rebuilds the `remarks` rows the data ships from poe2db's pages and prints, per class, how many came back with the same class, key and text, and each one that did not by class and key, never by text. Its last line starts `control: <n> shipped rows,`; fewer than 246 reproduced is exit 1. |
| `remarks --class NAME ... --data FILE --client VERSION [--read DATE] [--out FILE]` | Drafts the named classes' rows for the keys the data already ships, under the data's text rules, with the table and client version as `source`; a key with no usable line is a `gap:` line, never an invented text. |
| `lines --data FILE` | The table keys of every exact NPC `line` signal of the data; a key naming a class marks that class's variant of the line, which must not be an exact-line signal (exit 1). |

`--extract DIR` names the extract's root (default
`%LOCALAPPDATA%\ExilePact2\quest-tracker\ggpk-extract\extracted`). To add
or refresh the Duelist's and the Shadow's rows: `control`, then `remarks
--class Duelist Shadow --out <a file outside the repository>`, put the
drafted rows after the eight classes' rows in `remarks`, and run `poe2db
remarks --ledger ... --apply`, which keeps them byte for byte.

### npm scripts

Run as `npm --prefix apps/quest-tracker run <script>` (`test` also as
`npm --prefix apps/quest-tracker test`).

| Script | What it runs |
|---|---|
| `dev` | The Vite dev server on `http://127.0.0.1:1420`: the browser preview (below). |
| `build` | `svelte-check`, then `vite build` into `apps/quest-tracker/dist/`. |
| `test` | `vitest run` over `src/*.test.ts` in jsdom. |
| `tauri` | The Tauri CLI. |
| `start` | `tauri dev`: the real overlay against the dev server, rebuilt on change. |
| `release` | `tauri build --no-bundle`, then `cargo build --release -p qt-replay --locked`: `apps/quest-tracker/target/release/Quest Tracker.exe` and `quest-tracker-replay.exe`. |
| `corner-safety` | `node scripts/corner-safety.mjs`: renders every Exile preview in the installed Microsoft Edge (headless, through `playwright-core`; no browser download) at 364×384 and 320×240 (Settings 420×328), scales 0.75, 1, 1.33 and 2 and text 200%, at the top, middle and end of each scroller, and fails when any text, mark or control covers a frame pixel, a box can never be fully seen, play has a control, edit's drag strip is covered or a focused control is clipped. It also checks that the frame is flush: its art within 2 px of every window edge, no art pixel cut off by the window, and in edit each of the eight resize handles hit 2 px inside its edge or corner (the summary line counts these cases). Readability: every text run on screen must render at least 14 px for quest names and titles, 13 px for objectives, tips and detail text and 12 px for everything else, reach 4.5:1 contrast against the worst pixel behind it (read from a render with the text made transparent; a disabled control's text is exempt), and use no faux small caps, no caps face under 13 px, no weight under 400 and no wide tracking at small sizes. Play scrollbar: in play every overflowing scroller shows no scrollbar and still scrolls, while edit and both Settings surfaces keep theirs; the browser is started without Playwright's headless `--hide-scrollbars` switch so scrollbars are drawn as in the app. Sections: on every Exile case showing two or more Next up sections, each section must be labelled by a visible heading, no separator may sit under a section's last quest, every section after the first needs exactly one section break above its heading, a separator between two quests of one section must draw no diamond and stay at most half a break's height, and is reported `separator not inset` when it starts left of its row's quest name (0.5 px tolerance), its row shows no name, or it is not narrower than the narrowest section break, and no heading may touch a separator or break; the overlay matrix includes the dev-only three-section view `/?frame=next-up-sections` (`src/preview.ts`) in play and edit, and the summary line ends `sections checked on <s> cases`. The summary line counts the cases each of these ran on. A probe over a real frame knot must be detected on every run. `--self-check` runs the kit frame alone (no app), including a 12 px-margin frame that must be reported not flush and a flush one that must pass, four text runs (9 px, the disabled colour, small caps: each must be reported; a compliant one must pass), a play scroller with its bar shown (reported) and hidden (passes), and a two-section Next up laid out as the old flat list (reported), as sections with a full-width line between two quests of one section (reported `separator not inset`) and as sections with that line inset to the quest name (passes); `--only <text>`, `--root <app dir>`, `--screenshots <dir>` and `--full` are described at the top of the script. Limitation: an edit-mode quest row whose wrapped text is taller than the reading well is checked line by line (each line and mark must fit), not as a whole. |

**Browser preview.** Outside Tauri, `npm --prefix apps/quest-tracker run dev`
serves the UI over one of the serialised views in `fixtures/viewmodels/`,
chosen by query: `http://127.0.0.1:1420/?frame=quest-detail&mode=play&scale=2`.
`frame` is a frame id of the brief (default `panel-next-up`), `mode` is
`play`|`edit`, `scale` is `0.75`|`1`|`1.33`|`2` (any other value is ignored;
the Settings window's preview, `/settings.html`, takes the same scales). `frame=next-up-sections`
is a dev-only Next up with all three worth sections and two quests in each, built from the
campaign fixture's rows, for checking the section layout. Commands are logged to the console,
not acted on. The fixtures are reached only in the dev server; the release
bundle carries none of them.

## How detection works

### Russian client

For the Russian interface, press **Ctrl+Alt+Q**, open the gear and choose
**Language → Русский**. In Russian, use **Настройки → Язык** to switch back.
The settings window in the system tray offers the same choice.

The tracker recognizes English and Russian log messages regardless of UI
language. Level-ups, area codes, known NPC lines and passive point awards
feed the same quest rules. As you enter new areas, watch **Сейчас** for
newly available quests and the next step. **Все** lists the current act.
Use edit mode to tick steps the tracker cannot see. A language switch
keeps character records, manual ticks and the current log position.

**Matching the Russian game.** Select *Русский* and enable *Читать экран*
with the Windows Russian OCR pack installed. Keep the game in front at
16:9 and leave its objective list visible on the right. Move the overlay
to the left if it overlaps the list. Two matching reads normally show the
current objectives under *Цели из игры* in a few seconds. Click a quest in
edit mode to see its steps. The current instruction is still to do.

Several stages can share an instruction. For example, *Победите Яманру*
appears three times in Act II's *След Порчи*. The overlay shows the shared
title and waits for separate evidence before advancing the step or marking
the quest complete.

For a completion check, open the map with **U**, select the character's
current act and expand **Задания**. Pause for about three seconds per
page as you scroll. A dim title with the completion message confirms a
finished quest. The overlay may hide under the map. Close the map to see
the usual view again. The HUD gives more detail than the map for supply
quests, including separate destinations and counts. Reaching a supply
target does not finish the quest.

The reader matches known catalogue entries. It cannot infer a completion
from an absent row. Unreadable text, a different UI layout or unlisted
content can require a manual check. Switching languages restarts only an
enabled reader. Some rewards, including stat gains and losses, still lack
confirmed Russian log patterns.

**Ominous Altars (Зловещие алтари).** Only one of the three possible
closing lines for the King in the Mists has a verified Russian match.
If the quest stays open after the fight, check the Act I map journal.
If the game marks it complete and the tracker misses it, tick it by hand
in edit mode.

The tracker follows `Client.txt` the way `tail -f` would, but without holding
it open: every 250 ms it checks the file's size and a fingerprint of its
first kilobyte, and only when something changed does it open the file
read-only, read the new bytes and close it again. On start it resumes from
the saved position when the same file is still there (catch-up), and
otherwise starts at the end (live) unless `--from-start`. That start
position is decided once, by the tailer, before it starts reading, so the
area read below and the catch-up agree on where the log was entered. A
truncated, rewritten or rotated file is read again from its start. When
you change the log path in Settings, lines the old file's reader had
already queued are dropped (`log: <n> events of a stopped log reader
dropped` in the diagnostic log): they never reach the quests or the new
file's saved position.

**The current area on start.** A quest's reward or points signal counts
only in the area the quest data names for it, and the area is otherwise
known only from an area line read in this run. So whenever it starts following a log at a
position other than its start (a resume, or a first start at the end), the
tracker first reads back, read-only, at most 8 MiB of the log before that
position for the last area line, and takes it as the current area unless a
session marker follows it (the new session's area is unknown). The
diagnostic log says what it found (`area from log: …`, every form in the
Command reference). When no area line is within that window, or a marker
follows it, the area stays unknown until the next zone's area line.

**The character on start.** A login connection does not name the selected
character. A tailer starting mid-log can miss the lines that did. Before
1.0.3 the panel showed nobody until the next level-up. When the
tailer starts at the end of a log with no saved position (a first run, or
a log path set or changed in Settings while the game runs), or resumes
from a saved position (a relaunch of the tracker: the store keeps the
characters and the pin, not which one was current), the same bytes read
back for the area also say who is playing, by the rules of "Characters"
below: a
session starts at each session marker; a name seen joining or leaving in a
session is not yours there, even for a level-up written before the join;
the newest level-up of a name not so excluded, or `has received` / `has
lost` line, names the character, with the class and level of its newest
level-up, yours when a reward line names it, else unconfirmed. When the
newest session names nobody, an earlier session's character is taken (the
diagnostic line says so). That character is made current with **none of
the history's quest progress**: no line of it is applied, so its stored
progress is what it was (empty for a character the tracker had not seen),
and only what its level makes available changes. A pinned character stays
current and the read character becomes the active one behind it. On
resuming an unresolved login check the tracker skips that character
read, so an earlier identity cannot override the check.
For an unconfirmed return to login without a pin, the saved position
stays just before the login line. On resume the tracker can read the
previous name from history and replay the login and pending log events.
A start from offset 0 reads every line itself. When an unnamed new
character reopened from its record is open at app start, nothing is read
back: it stays current, as it would have before 1.0.3, since a read
character would hide it. A log path change first ends
the old log's session, so nothing of the old log (its character, its held
lines, the names seen joining) carries over to the new one. The
diagnostic log says what was read and by which rule (`character from log:
…`, every form in the Command reference).

In a session that has only entered The Riverbank (its newest area line is
`G1_1`, and nothing in it names anyone), a fresh character no line names
yet is standing there, so an earlier character that has progressed beyond
The Riverbank is never shown in its place. A character has progressed
beyond it when its stored progress holds a signal tied to any other area
(or to none), or its level is above the quest data's own Riverbank
level-up (level 2 today, Reaching Clearfell). The character the history
names has also progressed when the lines show it: the session holding
its newest level-up or reward line has an area line, and its newest one
is not The Riverbank (a session whose area lines lie before the bytes
read back does not say, and the other two tests decide). The history's
character, once it has progressed by any of these tests, is not taken as
the stored one at The Riverbank's stage either, even when its stored
level lags the level the lines show. Then, in order: the
history's character when it has not progressed beyond The Riverbank;
else the pinned character, if any, stays current and nothing is read;
else the one stored character still at The Riverbank's stage; else
nobody, and no character shows until the first level-up names one (Known
limitations).

**Refused signals.** While the area is unknown, a signal tied to an area
is refused: it is not counted, and you tick the quest by hand if it was
its `done`. A refusal is logged as `area unknown: refused <quest id>` and
counted in the status line ("<n> quest signals came before the area was
known and were not counted") and in the replay CLI's summary
(`refused`). Only a quest that could have changed is refused: one already
done or skipped for the character the event goes to is not, and an event
that goes to no character refuses nothing. A signal that does not count
because you are in a different, known area is the normal case and is not
logged.

Each complete line is parsed into an event: an area being generated, an NPC
line from an allowlisted speaker (quest givers and bosses), a system line, a
reward or loss line (`has received`, `has lost`), a passive or weapon-set
points line, a level-up (`is now level`), a party member joining or leaving,
a death, a session start, the client version. Chat and anything not recognised are dropped at the parser.

The quest data (`apps/quest-tracker/data/quests.json`) gives each quest
signal lists: `unlock`, `start`, per-step signals, `done`, and
`window_closes` (the point after which the log can no longer show the
quest being done, such as entering the next act's town). Status, first
match wins: skipped by you; done (by you, or a `done` signal fired);
unknown (the window closed, it is not done, and the log cannot tell); in
progress (a step fired or was ticked, or a `start` signal fired);
available (unlocked); locked. A fired `start` makes a quest in progress
with no step reached, so its first step is the current one; the row
changes once, saying the quest started. Applying the same line twice
changes nothing, so re-reading a log is safe.

**Skipped quests stay tracked.** Skipping is an override on top of the
quest's evidence, not a stop: the log's signals keep being recorded for a
skipped quest, and the engine keeps its *tracked* status, the one the rules
above give with the skip left out. A skipped row keeps its skipped mark and
muted style, but carries the step that tracked progress reaches, as an
in-progress row does, and its detail shows the steps done and current. With
*Show skipped quests* on, Next up lists a skipped quest whose tracked
status is available or in progress (whatever *Only worth-it* says, after
the unskipped rows of its worth group), and All lists every skipped quest.
Progress on a skipped quest plays no row change and is not announced.
Unskip shows exactly the status and step the evidence gives. An act's
counts and whether it is done do not change.

**Quest actions on the new character.** Mark done, Skip, Unskip, Reset and
a step's tick apply to the character the panel shows: the pinned one, else
the active one, else the unnamed new character from The Riverbank (below).
The new character's overrides are kept in its record, so they survive a
restart of the overlay, and pass to the character it becomes when a
level-up names it or a pin takes its progress. A quest command is refused
(`no character yet`) only when there is no character at all.

**Slay the Bloated Miller.** Since 0.1.1 Reaching Clearfell's "Slay the
Bloated Miller" ticks at his death, by whichever of three routes comes
first:

1. **The level-up to 2 in The Riverbank** (`G1_1`), with or without *Read
   the screen*: a `level_up` signal ("Quest data"). The game logs a new
   character's first level-up at the kill: in one player's log every
   Riverbank visit with a level-up had one, to level 2, after the Miller's
   first line and 0 to 9 s after his last (17 of 17, read on 2026-10-28).
   It fires only on the level-up line itself, for the character the
   engine takes it as (the new character it names, or yours), so a
   character already level 2 or more, or one loaded at start, never
   counts it. Seen live (Live 14, 2026-10-28, a new Warrior, *Read the
   screen* off): the step ticked in the same second as the level-up and
   the Miller's last line, 77 s before Mortimer's thanks, which then did
   not tick it again.
2. **With *Read the screen* on, his boss bar going or the character's kill
   remark** in The Riverbank, for any class the `remarks` table has a text for
   ("Reading the screen"). At the kill they come about 2 and 3 s after
   the level-up (a replay of Live 8's capture), so in practice the
   level-up has already ticked the step and the reader has stopped looking
   for him; they are the route for a level-up the engine did not take as
   the character's.
3. **Mortimer's "Well done! Please come inside."** there, when neither of
   those came: still the step's first signal. The log records it after the
   kill, before you enter the encampment (Live 13: the row moved on 15 s
   after his death); it came after the Miller's last line in all 13 of its
   occurrences in one player's log, 14 to 20 s after it in the three
   2026-10-27 sessions. Where it does not come either, entering Clearfell
   Encampment still completes the step.

The Miller's own lines do not tick it: they start with the fight ("Saw
you in half!"), and when they were the signal the row showed "Enter town"
while he was still alive (two live sessions, 2026-10-27). Mortimer is on
the speaker allowlist for that line alone: his signal names The Riverbank
and the exact line, so his gambling and farewell lines in the encampment
move nothing. Walking away from the living Miller with *Read the screen*
on can tick the step early (Known limitations).

**Secrets in the Dark, The Mysterious Shade and Una's Grelwood lines.**
Renly gives Secrets in the Dark in a talk the log does not record, so the
quest has a `start` signal instead: Reaching Clearfell being done, which
happens on entering Clearfell (`G1_2`), the earliest evidence of that talk.
It is an inference, written in the quest's notes; without it the quest
stayed *available* from Clearfell and showed in progress only from the
Grelwood (measured in Live 2). In the Grelwood (`G1_4`), Una's lines move
the quest on: her first line there, "What happened here...?", comes when
you summon her at the Tree of Souls and completes "Search the Grelwood",
leaving "Ask Una for help" current. With *Read the screen* on, the
character's remark on first seeing the tree (`SinTreeSeenComment`, every
class's) completes it earlier, before she is summoned ("Reading the
screen" › "The remark rule (`remark`)"); the remark is not in the log.
Seen live for a Ranger (Live 15, 2026-10-28): the remark showed in the
voiced-lines list on reaching the tree and ticked the step 2 min 11 s
before Una's first line, which then did not tick it again; for the other
classes, that it plays there is read from poe2db. "I'll wait here. The old magicks will
protect me.", which came a few seconds later in the sessions where the
player talked to her, completes "Ask Una for help" and leaves "Find the
Red Vale" current (that it follows the talk is inferred). Where that line
never comes, entering the Red Vale completes the steps before it. Her
"Good. Now the others!" there completes "Use the Rune Spikes" (an
inference from where it falls, after the Red Vale). In the
Grim Tangle (`G1_6`), her "The old magicks still thrive! The way is
open. Please, hurry." completes The Mysterious Shade's "Speak to Una
about the roots". The Mysterious Shade is no longer started by entering
the Grelwood: that entry comes on the way to Secrets in the Dark, before
The Mysterious Shade unlocks, and had shown it in progress too early.
Una's town lines move nothing, because each of her signals names its
area and its exact line. Measurements:
[`quest-tracker-research.md`](quest-tracker-research.md) § "Per-quest
detection".

**Characters.** The log has no "logged in as" line, so the active character
is inferred: a name in a `has received` or `has lost` line is yours; a name
seen joining or leaving the area is a party member for the rest of that
session; a level-up of yours makes it active and records class and level; a
level-up of an unknown name makes it active but *unconfirmed* until a reward
line or you confirm it in the character picker. Events before any active
character are held for the first one that becomes active in that session,
and dropped and counted in the status line if none does, or if a new
character from The Riverbank starts first (below). A character you pin
in the picker takes priority over the active one. Two exceptions are a
login check and a new character from The Riverbank (below).

**Returning to login without a pin.** If you return to the login screen
without restarting the game, the header can show your previous character
with a warning when you enter an area. The name is a suggestion. The
tracker hides that character's quests, ignores late screen readings and
holds new log events until a reward, a level-up or your choice in the
picker identifies who should receive them. A character build line can
also confirm the suggested name if it already belongs to you. Press
**Ctrl+Alt+Q** (default) and click the name to select the right character.
A fresh `LOG FILE OPENING` clears the suggestion. Unclaimed events expire
at the next session boundary.

**A pin after login.** Both `LOG FILE OPENING` and a client INFO line
such as `Async connecting to ams.login.pathofexile2.com:21263` start a
session. The tracker remembers the last known act from areas it assigned
to the pinned character, including travel read during catch-up with screen
reading off. Until it has such an act it falls back to the saved journal
act. With a known act, tracking waits for the first area after login.
An area in that act or one whose act is unknown
allows tracking to continue. A different known act clears *Next up* and
shows *Act changed at login. Tracking paused.* Ordinary travel between
acts does not trigger this check. A level-1 entry to The Riverbank follows
its own rules below.

Press **Ctrl+Alt+Q** (default), click the name in the header and select
the character you are playing, even if already pinned. **Unpin** returns
to automatic detection. **Mine** only confirms ownership. A level-up or character
build line naming the pinned character can also clear the check. Choosing
a character during a pause or assigning a pending area entry in the picker
records that area's act for the next login. Pinning a character before
switching to it leaves its previous act unchanged. A new
session starts a fresh check. Travelling back to the original act or
restarting the tracker at the saved log position does not clear a
conflict. The tracker discards quest signals and screen observations
while waiting, so they cannot be assigned to the wrong character later.

**A new character from The Riverbank.** A new character's first area is
The Riverbank (`G1_1`), an area of level 1. The area's level says nothing
about the character, and a character relogging inside The Riverbank enters
`G1_1` again, with the same instance (the same seed), so the entry alone
cannot tell a new character from a relog. Two things can: the seed of the
character's Riverbank instance, and a name line inside a short window.

- **A relog by the seed.** Each stored character keeps the seed of the
  Riverbank instance it was last decided to be in (in its
  `characters/<name>.json`). A level-1 `G1_1` entry whose seed is that of
  exactly one stored character, and of no parked new character, is that
  character's relog, decided at the entry with no wait: it becomes active,
  a pin stays, and the diagnostic log says `character: <name> relogged in
  The Riverbank, kept` (the character by its token, "What the diagnostic
  log says"). A character gets its seed when a decision puts it in
  that Riverbank instance: the new character's seed passes to the name its
  level-up gives it, or to the character a pin hands its progress to, and a
  relog records the entry's seed. An event routed to a pinned character
  never does. Two characters with one seed, or a seed no character has, go
  to the window below.

Otherwise an entry to `G1_1` at area level 1, when no new character is
already open, first opens a *relog window* of 5 s and changes nothing
else: the active character and the pin
stay, nothing is written, and the events that come meanwhile wait. The
window closes on the first of a character build line that makes the entry
a relog (below), another area entry, any line more than 5 s after the
entry, a level-up, a session marker, your pin in the character picker
(which decides it for the pinned character: no new character starts, and
the window's events go to it), or, on a quiet log, the overlay's clock
passing 5 s of log time after the entry. On a quiet log the decision
comes at most about 7.5 s after the entry: 6 s counted from the log's
whole-second timestamps, up to 1 s of offset between a line's stamp and
when it was written, and two 250 ms polls. While the window is open, the
saved log position stays at the start of the entry line, so an overlay
closed inside the window reads the entry again on its next start and
decides it then. Only when it closes
without a relog does the entry start a *new character* for the session,
with no pick: the window's events go to it, so Act 1 progress shows from
the first step. Events held from before the entry are not its own (a new
character's first area is The Riverbank; they are another character's,
played earlier in the session and never named, such as one you switched
away from at the character select), so they are dropped and counted, never
given to it. Until something names it, the header shows "New character"
at level 1, and it is not in the character picker. If a character was
pinned, the pin is released then, not at the entry (the diagnostic log
says so).

- **A relog by the name line.** When the client's character build line
  (`Character <name> has unknown build of path: None`) comes no more than
  5 s after that
  entry, before any other area entry, and names a character the tracker
  already stores, the entry was a relog: the relog window closes having
  changed nothing, so no new character starts and no pin is released;
  that character is active, and the events of the window go where they
  would have gone with the pin and that character (`character: <name>
  relogged in The Riverbank, kept`, the only line written). A relog never
  shows "New character". An unknown name or a late line cannot decide
  the relog. Outside this window the same line can confirm an existing
  pin during a login check or confirm an already owned name suggested
  after returning to login without a pin.
  The client wrote that line on some relogs and not on others, so a relog
  the seed does not decide and the line does not follow still starts a new
  character once the window closes (Known limitations).
- **Named.** The first level-up after the entry, from a name not seen
  joining or leaving the area, names it: that name becomes your character,
  active, with the progress so far, and is stored; if the entry released a
  pin, the named character is pinned in its place. Pinning a character
  yourself while the new one is still unnamed gives that character the
  progress, and a pin while the relog window is still open closes the
  window for that character.
- **Saved across a relaunch.** Until it is named, the new character is one
  provisional record in `new-character.json` ("Privacy"), kept apart from
  your characters, so it never appears in the picker. Closing and
  restarting the overlay mid-session reopens it, with its rows. A session
  marker *parks* it instead of dropping it, and gives
  back the pin it released. A later level-1 entry to the **same** instance
  of The Riverbank resumes it (`character: the new character resumed (The
  Riverbank)`); an entry to another instance replaces it, and the replaced
  one's events are counted as dropped, apart from the events dropped
  before any character (status line and replay summary). A level-up
  naming it, a relog, or your pin closes it and removes the file.

Measurements and reasons:
[`quest-tracker-research.md`](quest-tracker-research.md) § "Character
detection".

**Talking to NPCs in town.** A quest talk was not observed in the log: the
talk happens in a dialogue window, whose text was not seen in `Client.txt`
(one measured visit to Clearfell Encampment in which the player talked to
its NPCs logged no NPC line), and the voiced lines Clearfell Encampment's
NPCs did log are vendor, gambling and farewell lines; Live 3's visit, in
which the player picked up Treacherous Ground from Renly, logged no NPC
line either. That is not proof
that a talk is never logged, but the tracker cannot count on it, so a talk
step does not advance from the talk itself. Where the game
can only produce the next recorded signal after the talk (for example
entering Clearfell after talking to Renly in Clearfell Encampment), that
signal completes the talk step too, and the quest's notes say `inferred`;
a player who skips the talk is then shown done too early. Where nothing
recorded follows the talk (the reward talks of Treacherous Ground and
Finding the Forge, for instance), the step stays a manual tick. A quest
given in town is shown from the town entry where the giver stands:
Treacherous Ground, which Renly gives in Clearfell Encampment, is
available from the `G1_town` entry, as Finding the Forge is, and in
progress from the Clearfell entry as before (that the town entry stands
for the pickup is inferred). With *Read the screen* on, one reward talk
is seen on the screen instead: the QUEST COMPLETE banner in Renly's
dialogue window ticks Reaching Clearfell's "Take Renly's reward" ("Reading
the screen" below). See
[`quest-tracker-research.md`](quest-tracker-research.md) § "Town dialogue".

**A boss: find it, defeat it, use the item it dropped.** Beira of the
Rotten Pack's steps are "Reach Clearfell" (the `G1_2` entry), "Find Beira
of the Rotten Pack" (any of her lines in Clearfell, the first of which
comes when she is met), "Defeat Beira of the Rotten Pack" and "Use the item
it dropped". No line marking her defeat is known: Live 4 timed one kill
and the log held nothing at it (one controlled kill, nothing in the log;
[`quest-tracker-research.md`](quest-tracker-research.md) § "Rewards after
a boss kill"), so the defeat step has no log signal: **tick it by hand**
when she falls, and the row then shows "Use the item it dropped". With
*Read the screen* on, her boss bar going in Clearfell ticks it instead
("Reading the screen" below).
Until then her lines leave "Defeat Beira of the Rotten Pack" current,
whatever area comes next. Her reward line comes only after you use the
item she dropped, which can be minutes after the kill (seen once, in Live
1), and finishes the quest in any area, from either step: using the item
at once needs no tick. Blackjaw, the Remnant has the same split: its
lines reach "Find …", "Defeat …" is
ticked by hand (or by its bar going, with *Read the screen* on), and
its last step is "Use any item left after the
fight", worded as a hint, since whether it drops an item to use is not
established. A character saved by an older build, when a boss's lines were
its fight step, shows the step its other evidence reaches: that stored
line matches no signal now and is ignored. See
[`quest-tracker-research.md`](quest-tracker-research.md) § "Rewards after a
boss kill".

**"Probably done".** Some quests are shown done because of a later event
the log recorded, not their own completion: Reaching Clearfell (done on
entering Clearfell), Secrets in the Dark (done on entering the Cemetery of
the Eternals) and The Mad Wolf of Ogham (done on entering Vastiri
Outskirts) carry `done_inferred` in the quest data. Such a row, and any
step shown done although its own signal never fired and you did not tick
it (the "Use ..." step of a boss quest finished by its reward line, for
instance), shows a small dashed ring beside the done mark: the
"probably done" mark, with the tooltip and accessible text "Probably
done: inferred from a later step the log recorded." It differs from the done mark in
shape, not only colour. It is a mark, not a control: the row's
manual-tick marker is unchanged, and a quest you marked done yourself
never shows it. An inferred step has no tick-by-hand toggle in edit mode
either: its leading mark is plain, and clicking it does nothing. A step
you ticked yourself is not inferred and keeps its toggle, and the quest's
Mark done / Unmark done stays, to correct the inference when it is wrong.

**What needs a manual tick.** Each quest carries a `detection` value, and
the row shows the manual-tick marker for the last two:

- `auto` (36 quests in this version): its `done` signal was measured in a
  real log; the tracker finishes it on its own. Eighteen of them are marked
  "probably done" (`done_inferred`): their done is a later line or area
  entry standing for steps the log does not record.
- `partial` (39): some unlock or step signal was measured, `done` was not;
  the tracker shows progress, and once the window closes without a `done`
  the quest goes to *unknown* until you tick it.
- `manual` (21): nothing measured; tick it yourself in edit mode (open the
  quest, tick steps or mark it done).

**Acts 5 and 6** (since 1.0.2) are measured on a real 1.0 log (one
character, 2026-12-13): every one of their 26 areas, and for nine of their
seventeen quests the line that ends them. A quest that ends in a fight is
never finished by entering the fight's area: The Siege of Oriath finishes
on the Countess's line after Lumerius falls or on entering All That
Remains, the three dream quests and The Edge of Oblivion on the lines that
follow their last fight, Dear Veronica and Pleasure and Pain on their
passive points line. Act 4's Siege of Oriath finishes on entering Oriath
Harbour, which is what unlocks Act 5's side quests. Three Act 5 quests
show progress only and five have no signal at all; they close on entering
All That Remains.

**Rewards the 1.0 client no longer logs.** Up to client 0.5.5 the game
logged a line when a permanent reward was granted, and fourteen quests of
Acts 1 to 4 finished on it. On 1.0.0 that line was not observed (one
character through the whole campaign, 2026-12-13), so since 1.0.2 each of
those quests has a **1.0 workaround** where the log or the screen offers
one, and says so in its notes:

- Ominous Altars, Candlemass, Sisters of Garukhan, Tawhoa's, Tasalio's and
  Ngamahu's Test and Navali's Rest finish on an NPC line that stands in for
  the reward: the King in the Mists' last line of his fight, the Countess's
  line at the Geonor fight, Jamanra's line in the Spires, and Hinekora's
  line at the end of each test and in the Eye. They are marked "probably
  done", because the line is not the reward itself: the quest can show done
  before the item is picked up or used, and Candlemass and the Sisters, who
  have no line of their own, show done even if you skipped them.
- Beira of the Rotten Pack, Blackjaw, the Remnant and Tribal Vengeance
  finish on the **bar-gone done gate**: with *Read the screen* on, the
  boss's bar going in the boss's area finishes the quest ("Reading the
  screen"). With it off, tick them.
- Abandoned Prison also finishes on the Voice of the Emperor's line at the
  altar, which before 1.0 came with the reward line; on 1.0 that line was
  not observed in three visits, so it may wait for your tick.
- The Slithering Dead and Tribal Medicine finish on the **QUEST COMPLETE
  done gate**: with *Read the screen* on, the QUEST COMPLETE banner in
  Servi's window (Ziggurat Encampment) or Kaimana's (Kingsmarch or
  Ngakanu) finishes the quest. With it off, tick them.
- Ancient Vows has no other signal and waits for your tick.

An older log, or a client that logs the reward line again, still finishes
all of them. Measurements:
[`quest-tracker-research.md`](quest-tracker-research.md) § "Rewards the 1.0
client no longer logs".

Which signals were measured, and which are static readings of poe2db, is
argued per quest in [`quest-tracker-research.md`](quest-tracker-research.md)
§ "Per-quest detection".

### Reading the screen

*Read the screen* (off by default, Command reference) adds one source
beside the log: a reader thread that copies parts of the game's window and
reads them with Windows' own OCR (`Windows.Media.Ocr`, en-US or ru-RU). It ticks a
step only through a `screen` signal in the quest data ("Quest data"), and
a log line never fires one. The measurements behind every number below
are in [`quest-tracker-research.md`](quest-tracker-research.md) § "What
the screen shows of each source".

**The demand.** After every batch that changed the tracker's state, the
worker publishes what the screen could finish now: the `screen` signals of
the character a screen event would go to, in the current area, on an open
step of an available or in-progress quest, and the game's process id once
a live line or its window in front has confirmed it. The demand is empty
while the area is unknown, while a Riverbank relog window is open, or with
no character. The reader takes the newest demand at each tick without
waiting for it, and copies nothing while the game's pid is unconfirmed,
the game's window is missing or minimized, neither the ordinary demand
nor the Russian objective reader needs a region, or the
game's window is not in front; it then looks again at most every 100 ms.
Its line names the first of these that held, in that order: `screen: idle
(pid unconfirmed)`, `(no game window)`, `(minimized)`, `(no demand)` or
`(not in front)`, written again only when the reason changes. The game's
window is the largest visible top-level window of that pid, and its
client area is read in physical pixels.

**Russian objectives.** With screen reading enabled and Russian selected,
an owned character in a known act can also request the right-hand band.
The reader checks it at most once per 1.15 seconds. The map can be read
while the overlay is hidden. Losing foreground or covering the list
interrupts confirmation. A shorter HUD list needs three matching reads.
Twelve empty HUD samples retire the selection without awarding progress.
An area entry invalidates pending reads even when the area code repeats.
The selection follows the current zone once new objectives are visible.
Manual steps, skips and explicit completion settings still take precedence.

**The three boss and dialogue regions,** as fractions of the game's client area (left to
right, top to bottom), each read only while a demanded signal needs it:

| Region | Where | Read | For |
|---|---|---|---|
| boss bar | x 0.25 to 0.75, y 0 to 0.14 | twice a second | `bar_gone` |
| voiced lines | x 0 to 0.45, y 0.35 to 0.80 | twice a second | `kill_remark`, `remark` |
| dialogue window | x 0.22 to 0.70, y 0.20 to 0.85 | once a second | `quest_complete` |

A read is a GDI copy of the region, upscaled 2 times (less when that would
pass the OCR engine's largest image) and read by the OCR, its lines' boxes
mapped back to fractions of the client area. A name matches a line by the
research instruments' fuzzy match, ported with the same scores: a score of
at least 0.8 for the name against any stretch of the line of about the
name's length. So a short name, such as "Blackjaw", matches a longer bar
title that contains it. Before each read the reader checks the window's
shape (16:9 within 1%), that it can find the overlay's own window, and
whether that window lies over a region; a region the overlay covers is
not read, and counts as a covered read. While the overlay's own window
cannot be found, nothing is copied or read at all, and each due read
counts as covered (the overlay-window pause, Status lines below). A missed
read is skipped, never caught up.

**The bar rule (`bar_gone`).** Each read of the band is, for the boss:

- *present*: the boss's name matches a line anywhere in the band. Its place
  is not checked, since the inventory moves the name left;
- *covered*: the band could not be seen (the overlay over it, the
  overlay's own window not found, the game not in front or minimized, a
  failed or black copy, a failed OCR), or a line
  that is not the name lies over the name's column (x 0.40 to 0.60, its top
  at most y 0.08). The passive tree's title, the world map's headings and an
  ordinary monster's name sit there, and the bar under them cannot be
  seen;
- *absent*: neither. Other text in the band, such as a CHECKPOINT label,
  does not cover.

After at least 2 present reads, 6 absent reads in a row (3 s) with no
covered read since the last present one mean the bar went: one `bar_gone`
event, carrying the time of the last present read, and the tracker then
waits for the bar to show again. Brightness is never used: it does not
tell a band with the bar from one without. The worker then drops a
`bar_gone` whose last present read came before an area entry, or before a
`has been slain` line of the character, that it had received
(`not counted (after an area change)`, `not counted (after a death)`), so
leaving the area or dying does not tick the fight.

A death with the bar up is caught by the reader too. The demand counts the
character's live deaths, and when the count changes, each demanded boss
whose bar is up (seen present, its going not yet reported) has its next
going not counted, with the same `not counted (after a death)` line. That
holds whether the bar goes at the death or stays up through the death
screen and goes on the walk back, when its last present read is after the
death. The bar must then show again (2 present reads) before a going
counts. A boss whose bar was not up at the death is not marked, so dying
to ordinary monsters before the fight costs nothing. The worker's check
stays, for a going the reader had already reported when the death line
came. Walking away from a living boss is not caught (Known limitations).

A bar's going fires the `bar_gone` signal that names the boss in the
current area. On a step it ticks the step (the Miller's). In a quest's
`done` list it is a **bar-gone done gate** (since 1.0.2): it finishes the
quest, whatever step the quest has reached, while the quest is available or
in progress. Three quests ship one, because the 1.0 client logs nothing at
their boss's death or at the reward: Beira of the Rotten Pack in Clearfell,
Blackjaw in Jiquani's Machinarium and Ignagduk (Tribal Vengeance) in The
Azak Bog. The diagnostic lines name such a read `<quest>/done`.

**The QUEST COMPLETE rule (`quest_complete`).** The NPC's window is open
while a read of the dialogue window shows the NPC's name as a heading: a
line matching the name and no more than a fifth longer than it, so an
`<NPC>: ...` line is not taken for it. A line matching "QUEST COMPLETE"
whose box lies in x 0.35 to 0.65, y 0.72 to 0.84, within 10 s after a read
with the heading, is one `quest_complete` event. Reads of the banner less
than 5 s apart are the same banner and fire once. The next quest's
banner, its objective in capitals in the same place, does not match.

A banner fires the `quest_complete` signal that names the NPC in the
current area. On a step it ticks the step (Renly's). In a quest's `done`
list it is a **QUEST COMPLETE done gate** (since 1.0.2), which finishes
the quest the way a bar-gone done gate does. Two quests ship one, because
the 1.0 client logs no reward line for them and nothing else in the log
marks the reward: The Slithering Dead in Servi's window in Ziggurat
Encampment, and Tribal Medicine in Kaimana's in Kingsmarch or Ngakanu. The
banner reads only who handed something in, not which quest: Servi also
rewards Tribal Vengeance, so her banner for that quest finishes The
Slithering Dead if it is still open (Known limitations).

**The dialogue window gate.** A read of the whole dialogue window costs
about 276 ms of OCR, and in town nobody talks for most of a minute. So
the dialogue window is read through its heading strip (x 0.22 to 0.70,
y 0.24 to 0.31, about a tenth of the window, where the window draws the
NPC's name) until the NPC's heading shows there. While the gate is shut,
a read copies and reads the heading strip alone, and that read is the
window's read for the rule above. A strip read that shows a demanded
NPC's heading opens the gate, and the whole window is read at once, in
the same tick; the gate stays open while the last heading read in the
strip, by either kind of read, is less than 10 s old. It cannot miss a
banner the whole-window reads would catch: a banner counts only within
10 s after a read with the heading, and that heading opened the gate. The
NPC's name over him in the world (y 0.461 to 0.484 for Renly) is outside
the strip and opens nothing. On the live crop the strip read Renly's
heading in 23 of 57 reads in the minute before his banner, enough to open
the gate, and the banner was caught (Live 10); other NPCs' headings in the
strip are not measured.

**The remark rule (`kill_remark`).** A line of the voiced-lines list of
the form `<speaker>: <text>` whose text matches a known kill-remark text
for the boss (the quest data's `remarks` table, every class's texts) is
one `kill_remark` event. The speaker, the character's own name, is not
checked: only the text tells a kill remark from the character's other
shouts. A line counts only when it is new: the read shows more lines
reading as the remark than any read 1 s to 5 s before it did, and a read
with no read in that span is not judged, so a remark already on screen
when reading starts never counts. A boss with no text demands nothing.
Since 0.1.1 the table holds the remarks of sixteen bosses for each
class poe2db gives one (the Miller's for all eight classes whose pages
carry campaign remarks), since 1.0.2 with the Duelist's and the Shadow's
from the game's text table, and
a `kill_remark` signal sits on each of those bosses' slaying steps
("Quest data"); a step with a remark and no bar still demands the
voiced-lines region, as Blackjaw's does.

**The remark rule (`remark`).** The same rule, for a remark at any other
quest moment: a `remark` signal names a poe2db key instead of a boss, and
each demanded key gets its own voiced-lines tracker, whose texts are every
class's rows of that key in the `remarks` table. A new `<speaker>: <text>`
line matching one of them, by the same 1 s to 5 s look-back, is one
`remark` event for the key. Since 0.1.3, 22 keys sit on 20 steps ("Quest
data" › "The remark ledger"), the first being the remark on first seeing
the Tree of Souls (`SinTreeSeenComment`), which ends Secrets in the Dark's
"Search the Grelwood" in the Grelwood (`G1_4`) before Una is summoned
there. Before it, nothing on the screen was demanded in the Grelwood, so
the reader stayed idle and only Una's first line moved the quest.

**What a screen event ticks.** It goes to the character an NPC line would
go to and is live, so its row changes as for a log line. Before a
level-up has named a character from The Riverbank, that is the unnamed
new character, which keeps the step once the level-up names it (the
Miller's bar or remark coming before his level-up). Once a step is
reached, by whatever route, the reader stops looking for its signals, as
for the Miller's once his level-up ticked it. It fires a
`screen` signal when the current area is known and is the signal's, the
signal sits on an open step (any step after the furthest one reached),
and the quest's tracked status is available or in progress; at most one
quest fires, the first in data order. With the area unknown it is refused
and counted with the log's refusals (`area unknown: refused <quest id>`).
It never reads or moves the log's time.

**Status lines.** The screen reader is one source of the overlay's status
line, and the panel watcher ("Hiding under game panels", below) is
another. The most severe line shows; between equals, the screen reader's
comes after every source but the panel watcher's, and the panel
watcher's last. Each change of what the reader says has its diagnostic
line (below), and nothing behind it retries in a loop:

- "Screen reading is off: Windows has no English OCR." The reader ends.
  The Russian warning asks for the Russian Windows OCR pack instead.
- "Screen reading is paused while the game's window is not 16:9
  (<w>x<h>)." While it lasts.
- "Screen reading is paused: the overlay cannot find its own window."
  While it lasts; a copy would hold the overlay's own rows, which name the
  bar's boss.
- "The overlay covers the boss bar; move it to let screen reading see it."
  (or the regions it covers, named together). Nothing moves the overlay
  for you. The overlap is checked every tick the reader is on, demand or
  not.
- "Screen reading cannot copy the game's window (the capture failed 10
  times in a row)." Failed copies before that count as covered reads only.
  A black copy is not a failed one and does not count toward it.
- "Screen reading sees the game's window copied black (10 times in a
  row); a dark scene or a loading screen looks the same." A near-black copy
  stays a covered read; its run counts apart from the failed copies', and
  each run ends at a copy of the other kind or a good copy.
- "Screen reading stopped after an error; turn it off and on to retry."
  The cause goes on an `error: screen reader: ` line.

**Diagnostic lines.** Every reader line is `screen: ` and one of:

- `on (OCR en-US)` or `on (OCR ru-RU)`, `off`;
- `idle (<reason>)`, the reason being `pid unconfirmed`, `no game window`,
  `minimized`, `no demand` or `not in front` (The demand, above);
- `refused: <reason>`: `no English OCR`, `no Russian OCR`, `the game window is not 16:9
  (<w>x<h>)`, `the capture failed <n> times in a row` or `stopped after an
  error`;
- `reading <regions> for <quest>/<step>[, <quest>/<step>]...`;
- `covered: <region> by the overlay` and `uncovered: <region>`;
- `overlay check off (no overlay window)`, when the overlay's own window
  cannot be found, once until it is found again, and then
  `overlay check on`. While it is off, screen reading pauses: nothing is
  copied or read (the dialogue window's heading strip included), each due
  read counts as covered so no going fires across the pause, and the status
  line says so (Status lines, above);
- `black: <n> copies in a row`, at the black-copy status's limit;
- `bar of <boss> gone (last seen <hh:mm:ss.mmm>Z): <outcome>`,
  `quest complete in <npc>'s window (<hh:mm:ss.mmm>Z): <outcome>`,
  `kill remark for <boss> (<hh:mm:ss.mmm>Z): <outcome>` and
  `remark <key> (<hh:mm:ss.mmm>Z): <outcome>`, where the outcome
  is `ticked <quest>/<step>` or `not counted (<why>)`, `<why>` being
  `after a death`, `after an area change`, `area unknown` or `no open
  step`;
- `minute: <n> frames, <n> present, <n> absent, <n> covered,
  <n> black copies, <n> OCR failures, busy <n> ms`, once a minute. The
  black copies are every region's; a black copy of the boss bar is in
  `covered` too;
- `minute: dialogue window gate, <n> full reads, <n> skipped`, with it, in
  a minute the dialogue window was read: reads of the whole window, and
  reads of its heading strip alone. A read the window was hidden for is in
  neither; frames and busy time count both kinds;
- `minute: voiced lines, kill remark for <boss> in <n> of <m> reads, <k>
  new` and `minute: voiced lines, remark <key> in <n> of <m> reads, <k>
  new`, with it, one per tracker that read in that minute: how many of its
  reads showed a line reading as one of its texts, and how many of those
  were new.

A region is `boss bar`, `voiced lines` or `dialogue window`; boss and NPC
names come from the quest data, never from what was read.

**Shutdown.** The reader stops with the tailer and the worker, by the same
deadline; an OCR call in flight is not interrupted, and a reader past the
deadline is logged as not ended, like the others.

### Hiding under game panels

Hiding under game panels is always on since 0.1.1 (in 0.1.0 it was the
*Hide under game panels* setting, off by default; Command reference). A
panel watcher, a thread of its own (`qt-panels`) beside the screen
reader, runs from the overlay's start to its shutdown on Windows. It
copies a few small patches of the game's window where a game panel draws
its frame, compares their colour with the colour measured for that panel,
and tells the worker when a panel is open under the overlay; the worker
then hides the overlay. It reads no text and uses no OCR. It copies only
in play mode, with the overlay over the game's window and shown or hidden
by a panel alone (its `panels: idle` lines below). The measurements
behind the table are in [`quest-tracker-research.md`](quest-tracker-research.md)
§ "Live 12: the game panels' footprints".

**The panel table.** Each entry is one panel frame: an id, `opens_for`
(the panels whose windows it stands for), a footprint (the part of the
client area the panel covers, as fractions, a dimmed area included), its
probes and `min_match`. The shipped table (`qt-screen`'s
`shipped_panels()`), measured at 2560×1440:

| Entry | `opens_for` | Footprint | Probes | `min_match` |
|---|---|---|---|---|
| `inventory` | `inventory`, `stash`, `merchant` | x 0.65 to 1.0, y 0 to 0.845 (the inventory's panel) | 6, on its header plate | 3 |
| `passive-tree` | `passive-tree` | the whole client | 5, on its title plate and its right frame | 3 |
| `key-m` | `key-m` (M: the shop) | the whole client | 7, on its left column and top right | 3 |
| `key-o` | `key-o` (O: the options) | x 0 to 0.345, y 0 to 0.8 | 5, on its header and its foot | 3 |
| `key-u` | `key-u` (U: the world map) | the whole client | 6, on its title plate and its frame | 3 |

The stash's and a merchant's windows open the inventory beside their own
window on the left, so the inventory's entry stands for them through
`opens_for`; their own left-hand windows have no entry (Known
limitations). The Escape menu, the character panel (C), the map overlay
(Tab) and any other panel have none and never hide the overlay. The Escape
menu does not hide the overlay. Live 12 measured it and the first table
had an entry for it, which Live 13 saw hide the overlay; the owner then
chose, on 2026-10-27, to keep the tracker shown while the game's menu is
open, and the entry left the table. Its measured footprint (the whole
client, which it dims) and its five probes on the top of the menu box stay
as data, under `not_shipped` in the fixture
(`fixtures/panels/shipped_panels.json`) and in the research note's Live 12.

**The probe test.** A probe is one patch of a 160 × 90 grid of the client
area (16 px square at 2560 wide), with an expected mean blue, green and
red, a tolerance per channel and a largest luma spread. A copy of the
patch matches when each channel's mean is within its tolerance and its
luma spread is at most the largest. While the overlay is visible, a probe
that touches the overlay's rect is not read (the copy would hold the
overlay); while it is hidden every probe is read. Per read, an entry is:

- *Open*: at least `min_match` probes read, and at least `min_match` of
  them match;
- *Closed*: at least `min_match` read, fewer matching;
- *Unseen*: fewer than `min_match` read;
- *Black*: every probe read came back black (the capture got nothing). A
  black copy among others simply does not match.

Unseen and Black reads change nothing. Only entries whose footprint
intersects the overlay's rect are judged; the others are not copied.

A probe whose largest luma spread is above 127.5 tests colour only: the
luma of an 8-bit copy lies in 0 to 255, so its spread can never exceed
127.5 and the spread limit never fails. The shipped table has one such
probe, key-o's at cell 27, 67 (largest spread 174); its best-read counts
always show it within spread, and its colour tolerance alone decides
whether it matches.

**When it reads.** Only in play mode, while the overlay is shown or hidden
by a panel alone, with the game's pid confirmed, its window found and not
minimized. Otherwise it idles, looking again at most every 100 ms, and
writes `panels: idle (<reason>)`, the first that held of `edit mode`,
`overlay hidden` (no character in an area yet, or another program in
front), `pid unconfirmed`, `no game window` and `minimized`, again only
when the reason changes. Reading, it ticks at most every 250 ms: the
game's window by pid, its shape (16:9 only), the overlay's own rect, the
entries under it, one copy of each readable probe of those entries, the
test and the trackers. A tick that overruns skips the ones it missed.

**The hide and the show.** An entry opens after 1 Open read and closes
after 2 Closed reads in a row (`PANEL_OPEN_READS`, `PANEL_CLOSED_READS`),
so the overlay hides at the first read that sees the panel and shows
again about half a second after it closes. The worker applies the hide as
soon as the watcher's message arrives. The order of the hides is: no
character in an area yet, then another program's window in front, then a
game panel, else shown; edit mode is always shown and the watcher idles
in it. **It fails open:** idle, paused or stopped, the watcher forgets
what it read and tells the worker no panel is open, so it never keeps the
overlay hidden. The screen reader needs nothing new: it already treats a
hidden overlay as covering nothing.

**Status lines,** its own source, after the screen reader's (Reading the
screen › Status lines):

- "Hiding under game panels is paused: the overlay cannot find its own
  window." Without the overlay's rect it cannot tell which panels are
  under it.
- "Hiding under game panels is paused while the game's window is not 16:9
  (<w>x<h>)."
- "Hiding under game panels cannot copy the game's window (the capture
  failed 10 times in a row)."
- "Hiding under game panels stopped after an error; turn it off and on to
  retry." The cause goes on an `error: panel watcher: ` line.

**Diagnostic lines.** Every watcher line is `panels: ` and one of:

- `on`, `off`, `resumed`, `stopped after an error`;
- `idle (<reason>)`, the reasons above;
- `paused (<reason>)`: `paused (no overlay window)`, `paused (the game
  window is not 16:9 (<w>x<h>))` or `paused (the capture failed 10 times in
  a row)`, each with its status line; `resumed` when it ends;
- `overlay at x <a> to <b>, y <c> to <d>`: the overlay's rect as fractions
  of the game's client rect, two decimals, written when an edge moves by
  0.01 or more;
- `<entry> open`, `<entry> closed`, and `<entry> unseen under the overlay`
  (once per stretch: the overlay over too many of its probes);
- `minute: <n> reads, <n> copies, <n> open, <n> black copies, busy <n>
  ms`, once a minute with reads in it;
- `<entry> best read: <r> of <n> probes read, <c> in colour, <s> within
  spread, <m> match, <k> needed`, right after each `minute:` line, one per
  entry read in that minute, in table order. `<n>` is the entry's probe
  count and `<k>` its `min_match`; the others count, for the minute's
  best read of the entry (the most matching, then the most in colour,
  then the most within spread, then the most read), the probes read,
  those whose colour was within tolerance, those within the luma spread,
  and those that did both.

When the watcher stops with reads not yet in a `minute:` line, it writes
that part minute's lines first. With the panel hide, the visibility line
is `visibility: hidden (a game panel is open under the overlay)`. No
line, status or error carries a colour, a pixel value or a probe's
numbers.

**Reading a best-read line.** For an entry whose panel was open under the
overlay while the overlay stayed shown (no `panels: <entry> open` line):

- `<r>` below `<k>`: the probes it needs were not read (the overlay over
  them, or outside the client), as the `unseen under the overlay` line
  says. The fix is the probes' places, not a colour number.
- `<r>` at least `<k>`, `<c>` below `<k>`: a colour miss, the copies'
  means outside the tolerance. The fix is the expected colour or the
  tolerance, from a raw grab of the open panel (`quest-tracker-replay
  panels probe`).
- `<c>` at least `<k>`, `<s>` below `<k>`: a spread miss, the raw copy's
  spread above the largest luma spread tuned on JPEG frames. The fix is
  that limit, from the grab's spreads.
- `<c>` and `<s>` at least `<k>`, `<m>` below `<k>`: the probes in colour
  are not the ones within spread. The fix is the probe choice, or both
  limits.
- `<m>` at least `<k>` and still no `open` line: not a table number. Look
  at the minute line's `black copies` and at `idle` or `paused` lines in
  the same stretch.

The best read is the minute's, so in a minute that also held closed reads
it may be one of those; the order puts an open read first whenever it
matches or colours more probes.

**Where the numbers come from** (Live 12, a no-kill session in a town,
2026-10-27): each panel opened and closed twice over two backgrounds, and
`quest-tracker-replay panels measure` over the capture. Each footprint is
the panel's own extent as its frames show it. Each probe's tolerance is
the larger of 3 × its spread and 6 levels per channel, never more than half
its distance to the closed frames; its largest luma spread is 2 × its
measured spread + 8, at least 16; no probe's colour less its largest
tolerance is darker than luma 16, so a black copy never matches; and at
least 3 probes of each entry lie outside the default
overlay's reach (x 0.78 to 1.0, y 0.30 to 0.97). Every number comes from
quality-90 JPEG frames, while the watcher compares raw copies: those
margins are this version's allowance for the difference, which Live 13
measured on the inventory's probes: under a level per channel, the
spreads within 1.4% (Known limitations). Over Live 12's capture every window of the
shipped panels reads open from its first frame, the character panel's
windows read nothing open, and nothing reads open outside the windows
but three stretches where the inventory was open before its press. Over
Live 8's capture, a session the table was not chosen on, the inventory
and the passive tree are found (and the Escape menu was, by the entry it
had before it left the table) and its 464 foreground play frames read
nothing open.

**Shutdown.** The watcher stops with the others, by the same deadline;
when it ran, the `stop:` line names the panel watcher among the threads.

## Privacy

What is read:

- `Client.txt`, read-only, in short opens with full sharing, never held,
  locked, moved or truncated. To choose among several, discovery also reads
  the last 64 KiB of each candidate log that exists, the same way, when the
  app starts, and again over the same candidates when the log path setting
  is cleared.
- To find a Steam install: two registry values, `SteamPath` under
  `HKCU\Software\Valve\Steam` and `InstallPath` under
  `HKLM\SOFTWARE\WOW6432Node\Valve\Steam`, and Steam's list of libraries,
  `steamapps\libraryfolders.vdf` in that folder, all read-only. Nothing is
  written to the registry or to Steam's folders, and only the library
  folders' paths are taken from the list (they appear in the diagnostic
  log as discovery's candidates). Nothing else of the game's or Steam's is
  opened.
- With *Read the screen* on, Windows OCR runs locally while the game
  is in front. The tracker checks the boss bar, voiced lines and dialogue
  window when a relevant quest step is open. In Russian it also samples
  the right-hand objective band, including the expanded map journal.
  Pixels and raw OCR strings stay in memory. The panel uses catalogue text
  and validated counters. Journal diagnostics contain the source type and
  aggregate counts. Turning the option off stops the OCR reader.
- Whenever the overlay is in play mode over the game (hiding under game
  panels is always on since 0.1.1, with no setting): small patches of the
  game's window (16 px squares at 2560 wide, at most 34 per read),
  copied the same way, only while the overlay is shown or hidden by a
  panel ("How detection works" › "Hiding under game panels"). In edit
  mode, or while the overlay is hidden for another reason, nothing is
  copied. A copy lives only for the read that took it, and its colour
  reaches nothing but the probe test: only counts, entry ids, reasons and
  the overlay's place as fractions are logged, and no pixel or colour is
  written, shown or put in an error.
- `quest-tracker-replay panels grab` is a developer's research command,
  not part of the overlay: it copies the game's window once and writes
  that frame only outside every git checkout, refusing any folder inside
  one. The overlay never saves a frame.

What is stored, and where:

- The store folder is `QUEST_TRACKER_DIR` when that environment variable is
  set and non-empty, else `%LOCALAPPDATA%\ExilePact2\quest-tracker\`. It is
  refused (progress is then not saved, and the status line says so) when it
  is inside the game's install or a `Grinding Gear Games` folder, or inside
  a git checkout.
- `settings.json`; `position.json` (the log's path, fingerprint and read
  offset, plus the expected act or a conflict flag during a login check);
  `characters.json` (your character names with class, level, own
  or unconfirmed, pinned); `characters/<name>.json` (one character's quest
  evidence, overrides and ticks, the last known act while pinned and
  the seed of the Riverbank instance it
  was last in, a number the game generated); `new-character.json` (only while a new
  character from The Riverbank has no name yet: its progress, its event
  count, the pin it released, the seed of its Riverbank instance and
  whether it is open; it has no name of its own, and it is removed once a level-up,
  a relog or your pin closes it); `overlay.log`, the diagnostic log, rotated
  at 1 MB into `overlay.log.1`. JSON files are written atomically (a
  temporary file, synced, renamed over the old one); one that cannot be read
  back is renamed `<file>.corrupt-<timestamp>` and the status line says so.
- Only your own and unconfirmed-active character names are ever written
  (the pin `new-character.json` keeps is one of yours), and only to the
  JSON files above: `overlay.log` writes no character name, yours
  included, only a token per character that changes every run ("What the
  diagnostic log says").
  Names seen in join or leave lines (party members) live in memory for one
  session and are never written to disk or to the diagnostic log.
- Chat is ignored: chat lines are dropped by the parser, and no chat text,
  other player's name or account name reaches the store, the diagnostic log,
  the replay CLI's output or the UI.
- A step the screen ticked is stored as any fired signal is, by its signal
  id (`step/<step id>/<i>`) in the character's evidence; no frame and no
  OCR text is ever stored. The optional per-character `journal` field
  contains an act and area code, catalogue IDs for active objectives,
  matched steps and completed quests, a supply flag and numeric counters.
  A fresh match is required to prioritise a saved list after restart.

Network:

- The app makes two kinds of network request, the update check and the
  install, and only when you order them. A check: the tray's *Check for
  updates*, the Settings window's *Check now*, or *Automatically check for
  updates* turned on (off by default; then a check at launch, once a day,
  and an hour after a failed automatic check). An install: the Settings
  window's install button, and nothing else. A default install, with the
  setting off and no check clicked, sends and receives nothing.
- Measured in the built app on 2026-10-27: version 0.1.0 ran with a store
  folder of its own while a sampler listed, every 200 ms, the TCP
  connections of `quest-tracker.exe` and of every process it started.
  With the defaults (the setting off, no check clicked),
  `quest-tracker.exe` itself opened no connection in the five minutes
  from launch to turning the setting on, nor in the minute and a half
  after a relaunch with the setting turned off again. The same sampler
  saw each check's own connection: the automatic check's, to
  `api.github.com` on port 443, within a second of its `updates: check
  started` line, then the manual check's and the next launch's automatic
  check's. So the quiet stretches are a measured silence, at the
  sampler's 200 ms resolution, not a blind instrument. The WebView2
  processes that draw the windows did connect, with the setting off as
  well: that is Microsoft's runtime, not the app's code ("Known
  limitations").
- A check is one `GET
  https://api.github.com/repos/S-Borkowski/ExilePact2/releases?per_page=30`,
  port 443 only, made from Rust through Windows' own WinHTTP, with three
  headers: `Accept: application/vnd.github+json`, `X-GitHub-Api-Version:
  2022-11-28` and `User-Agent: ExilePact2-quest-tracker` (no version, no
  machine detail). No cookie is sent (each check opens a WinHTTP session
  of its own, with cookies off, and closes it), no credential is sent, no
  redirect is followed, and the proxy is the system's. GitHub sees your
  IP address and those headers; nothing else leaves. The answer is read
  up to 2 MiB within 20 s, used only to find the newest release, and
  never stored or logged. A check downloads nothing.
- An install, the install button only, makes two downloads, the
  signature, then the exe: `GET
  https://github.com/S-Borkowski/ExilePact2/releases/download/quest-tracker-v<version>/quest-tracker.exe.minisig`
  and the same path ending `quest-tracker.exe`, port 443 only, through the
  same WinHTTP code, each with two headers, `Accept:
  application/octet-stream` and `User-Agent: ExilePact2-quest-tracker`.
  GitHub answers each with a redirect to a signed address on its asset
  host, `release-assets.githubusercontent.com`; the app follows exactly
  that one redirect, only over HTTPS on port 443 and only to that host or
  `objects.githubusercontent.com` (GitHub's earlier asset host), with the
  same two headers, and never logs, stores or shows the address. Cookies,
  credentials and the proxy are as for a check. Each download stops at the
  size the release lists (at most 64 MiB for the exe, 4 KiB for the
  signature), after 30 s without a byte, or after 15 minutes in all.
  GitHub sees your IP address, those headers and which release you
  download; nothing else leaves. The download was not part of the
  measured session above; its requests are pinned by the tests and the
  network guard.
- An install writes beside `quest-tracker.exe`, in its own folder:
  `quest-tracker.exe.download` while it downloads (deleted when the install
  fails or is cancelled), and `quest-tracker.exe.old`, the replaced exe,
  which the next start removes. Nothing else outside the store folder.
- The rest of the app stays offline. Its content security policy allows
  only the bundled page and Tauri's own IPC (`default-src 'self'`, no
  remote script, style, font, image or connection source), its
  capabilities grant only core event and window permissions (the
  overlay's `capabilities/default.json` grants four: `core:event:default`,
  `core:window:default`, `core:window:allow-start-dragging` and, since
  0.1.1, `core:window:allow-start-resize-dragging`, for the edit-mode
  resize handles; the Settings window's `capabilities/settings.json`
  grants `core:event:default` alone), and no Rust source of the app or of
  the shared update workspace (`apps/shared/`) outside `ep-net`, the
  transport crate, uses HTTP or socket code; no update source names a
  release page; `tests.test_quest_tracker_network` checks all of
  that from the files. Its name checks cover std's and tokio's sockets,
  Winsock through the `windows` crates, WinHTTP, WinINet, urlmon's
  `URLDownloadToFile`, the HTTP client crates and a webview on a remote
  page (`WebviewUrl::External`); its UI check reads every root `*.html`
  entry page (the overlay's and the Settings window's) beside `src/`. It
  also reads the compiled dependency graph (`cargo tree -i`, skipped when
  cargo is not installed), because `Cargo.lock` already lists HTTP crates
  Tauri can link but does not compile today: no HTTP client, socket, TLS
  or WebSocket crate is compiled into the app, except `socket2` through
  tokio, Tauri's async runtime. Fonts and icons are bundled. The poe2db link
  opens in your default browser, through the opener plugin, from Rust; no
  update opens a page. The screen reader's OCR is Windows' own, run on this
  machine.
- The global shortcut is a system hotkey registration: no keyboard hook, and
  nothing is sent to the game.
- Apart from the update check and the install, the only network code in
  this feature is the developer-only poe2db tool, which you run yourself.

## Quest data

The Russian display catalogue lives in
[`locales/ru/quests.json`](../../apps/quest-tracker/locales/ru/quests.json).
Keys are the original quest and step IDs. An English source title guards
each entry against reuse of the same ID. Unknown or changed titles fall
back to the original. Keep `data/quests.json` and engine signals canonical.
After a data refresh, update the catalogue and run
`cargo test --locked -p qt-viewmodel --test russian` from `apps/quest-tracker`.

The remaining locale data are separate. `locales/ru/log.json` maps known
speakers, phrases and class names to engine values. `locales/ru/voice.json`
holds short OCR cues by original class and remark key. `src/locales/ru.ts`
contains interface strings, with English fallback for unknown text. Russian
game terminology and cues were checked against the [Russian PoE2DB pages](https://poe2db.tw/ru/).
The translation is AI-assisted. Corrections from players are welcome.

Each entry in `quests.json` carries the Russian `source_url` and UTC
`fetched` date. An `english_match` identifies the page used to align rows by
their English text. When a dedicated Russian page was unavailable, the link
opens the campaign index. `translated_name` and `translated_steps` identify
labels or instructions adapted from the bundled English catalogue.
An `act_table` identifies later numbered tables on the two pages that
share a name across multiple acts. Keep their quest IDs separate, even
where step numbers and short descriptions repeat.

[`locales/ru/sources.json`](../../apps/quest-tracker/locales/ru/sources.json)
records the remaining sources and dates. Look up `voice.json` by class,
`log.json` by canonical speaker (including the English page for paired
lines), and areas or rewards by the English key. The `classes` entry covers
both directions of the class lookup. The Kaimana entry under speakers
also covers the Russian dialogue heading and quest giver. For the Hooded
One, match the event key as well as the words. The Act VI completion cue
is `HoodedMentor_GV_Beast`. The similar line for `Mentor_A6_BeastPostFight_B1_Wild`
belongs to a different event. The editorial groups and entries marked
`kind: translation` use AI-assisted translations of the pinned English
catalogue. Refresh these records with the locale. The coverage tests check
the keys, URLs and dates.

`apps/quest-tracker/data/quests.json` is compiled into both executables
(`--data` overrides it). Schema 1 includes 101 campaign quests and 1,021
steps over Acts 1 to 6. The 1.0.0 catalogue was supplemented on 2026-12-26
with five act-specific tables and the two Abyss area codes observed on
1.0.1. The file now contains 104 measured areas, 46
allowlisted speakers and ten classes. The validator in `qt-engine` fails, naming
the quest and field, on a duplicate id, a value outside an enum, a bad URL
or date, an unknown signal kind or field, or a signal naming a quest,
speaker, system line or area the file does not define.

Each quest carries its poe2db `source_url` and `fetched` date. Quest names,
step text, NPC names and reward text are game text by Grinding Gear Games,
quoted as short strings for matching and display under the owner's decision
of 2026-10-24; worth reasons are written in our own words. Raw poe2db pages
are never tracked. The file's `source_note` says the same.

The file is curated by hand from a draft, not generated. To rebuild it after
a patch:

1. `py -3 -m tools.quest_tracker.poe2db fetch` (about 70 pages at 3 s, a few
   minutes), then `py -3 -m tools.quest_tracker.poe2db extract` into a draft
   outside the repository.
2. Run `quest-tracker-replay scan <your Client.txt> --speakers <the draft's
   NPC names and the bosses its step titles name>` over a log that reached
   the changed content.
3. Update `areas` from the scan (code and display name, evidence
   `measured`), adding poe2db area names the log lacks as `static`.
4. Per quest: `done` from its reward line and area where the log shows one
   (`measured`); `unlock` from the first area of its zone or the quest
   before it; steps from area entries and NPC or boss speakers in an area;
   `window_closes` from entering the next act's town for `partial` and
   `manual` quests; NPC `line` signals only for lines actually seen in the
   log. Set `detection` and `evidence` to what was measured.
5. Bump `game_version` and `poe2db_fetched`, run the engine's tests
   (`cargo test --manifest-path apps/quest-tracker/Cargo.toml -p qt-engine
   --locked`, which validates the shipped file), and `quest-tracker-replay
   state` over the log to see that quests still advance.

**The level-up signal (`level_up`, since 0.1.1).** A log signal that fires
on a level-up line, not on the character's level:

```json
{"kind": "level_up", "level": 2, "area": "G1_1"}
```

Both fields are required: `level`, the new level the line reports, at
least 2 (no level-up reaches level 1), and `area`, a known area code. It
fires when a level-up line to exactly `level` comes while the current
area is `area`, and is kept as evidence of the character the engine takes
the level-up as: the new character from The Riverbank it names, the
pinned character's own level-up, an own or active character's, or an
unknown name made active as unconfirmed (which loses it with the rest of
its state if a join or leave line revokes it). A party member's level-up,
or another name's while a character is pinned, fires nothing. With the
area unknown it does not fire and is refused and counted, as every
area-tied log signal is. Unlike `level` (`{"kind": "level", "min": n}`,
read from the character's level whenever a status is computed, in any
area), it is never read from state, so a character already past `level`
never fires it. One step uses it: "Slay the Bloated Miller", the level-up
to 2 in The Riverbank ("How detection works" › "Slay the Bloated Miller").

**Screen signals.** A signal of kind `screen` is what *Read the screen*
can tick ("How detection works" › "Reading the screen"). It sits on a
step, or, for a `bar_gone` or a `quest_complete` only, as a signal of a
quest's `done` list (the bar-gone and QUEST COMPLETE done gates, below); a
screen signal anywhere else, and any other `what` in `done`, fails
validation, and no step may be called `done`. It
needs `what` and `area`, and names a `boss`, an `npc` or a `key` by its
`what`:

- `bar_gone`, with a `boss`: the boss's name left the boss bar's band;
- `quest_complete`, with an `npc`: the QUEST COMPLETE banner showed in the
  NPC's dialogue window;
- `kill_remark`, with a `boss`: a new line in the list of voiced lines
  carried one of the boss's kill-remark texts from `remarks` (below); a
  `kill_remark` whose boss has no text there fails validation;
- `remark`, with a `key` (a poe2db class page's key, never a `boss` or an
  `npc`): a new line in the list of voiced lines carried one of the texts
  of the `remarks` rows with that key. A `remark` with no key, an empty
  key, a key no row has, or a boss or an npc fails validation, and the
  other three `what`s never take a `key`.

```json
{"kind": "screen", "what": "bar_gone", "boss": "Beira of the Rotten Pack", "area": "G1_2"}
{"kind": "screen", "what": "remark", "key": "SinTreeSeenComment", "area": "G1_4"}
```

The fire rule: a screen event fires a screen signal when the current area
is known and equals the signal's `area`, the signal sits on an open step
(any step after the furthest one reached), and the quest's tracked status
is available or in progress; at most one quest fires per event, the first
in data order. An unknown area refuses the event and counts it. A log line
never fires a screen signal, and a screen event fires nothing else.

A `bar_gone` in a quest's `done` list, the **bar-gone done gate**, or a
`quest_complete` there, the **QUEST COMPLETE done gate**, is open
whenever the quest's tracked status is available or in progress, with no
step-order condition (a `done` signal never had one). The same area rule
holds. A match is kept as evidence under its `done/<i>` id, so the quest
is done by the ordinary status rule; the outcome and the demand name the
reserved step id `done`. It goes last in the list, after the reward
signals, so their stored ids stay; and the boss's bar is not also kept on a
step, where the same event would fire whichever came first. A quest may
list one banner per area its NPC gives the reward in.

```json
"done": [
  {"kind": "reward", "text": "+10% to Fire Resistance", "area": "G3_6_1"},
  {"kind": "screen", "what": "bar_gone", "boss": "Blackjaw", "area": "G3_6_1"}
]
```

This version ships two step signals of the first two kinds: `bar_gone` on
Reaching Clearfell's "Slay the Bloated Miller" (`G1_1`, his bar's going at
the kill read in a replay of Live 8's capture) and `quest_complete` for
Renly in `G1_town` on Reaching Clearfell's "Take Renly's reward" (the
banner seen in Live 8). And three bar-gone done gates, a 1.0 workaround
for quests whose reward line the 1.0 client no longer logs: Beira of the
Rotten Pack (`G1_2`, the bar text measured in Live 6, before 1.0),
Blackjaw (`G3_6_1`) and Tribal Vengeance's `Ignagduk` (`G3_7`), the last
two with bar texts not measured on any client and short names that match
a full title by containment. And two QUEST COMPLETE done gates, the same
workaround: Servi in `G3_town` for The Slithering Dead, and Kaimana in
`G4_town`, `G4_11_1a` and `G4_11_1b` for Tribal Medicine, neither banner
measured in that NPC's window. Beira's and Blackjaw's bars sat on their
"Defeat …" steps before 1.0.2; progress an older build stored on those
step signals matches no signal now and is ignored. Beside them, 18
`kill_remark` signals, one on each slaying step of the sixteen bosses
whose kill remark the `remarks` table holds (below; Asinia and Draven on
two steps each), each new one appended after the signals its step had, since
saved progress names a step's signals by position. The Miller's step
lists Mortimer's line, his `bar_gone`, his `kill_remark` and then his
`level_up`, in that order. And 23 `remark` signals on 20 steps, one per
attachment of the remark ledger (below), appended the same way: on
Secrets in the Dark's "Search the Grelwood" (`SinTreeSeenComment`, `G1_4`)
after Una's line; two keys each on "Retrieve Una's Lute" and "Pick up the
Verisium Ingots"; one on each of two areas (`G4_8a`, `G4_8b`) for
Torvian's step; and on Asinia's and Draven's step-4 and step-14 beside
their `kill_remark`, for the remark when the other still lives.

**The `classes` table.** An optional top-level array, one entry per
class with ascendancies: `{"name", "ascendancies", "source_url",
"fetched"}`. A level-up line gives the ascendancy's name once a character
has ascended (`Master at Arms` for a Duelist), and this table is what
resolves it: `QuestData::base_class` returns the class for a class's or
an ascendancy's exact name and nothing for any other. Nothing in the
engine depends on it; `quest-tracker-replay state` reports it. This
version lists ten classes from poe2db's Ascendancy page
(`https://poe2db.tw/us/Ascendancy_class`, fetched 2026-12-13), in its
order; the game's own table agrees name for name (static reading). A name
used twice, an empty list entry, a bad URL or date fails validation.

**The `remarks` table.** An optional top-level array of a class's
remark texts, each `{"class", "boss", "key", "text", "source_url",
"fetched"}` or, for a row read from the game's own tables, `{"class",
"boss", "key", "text", "source", "fetched"}`: `key` is the poe2db class
page's name for the moment that plays the remark, `text` the short spoken
line, stored verbatim, and `source_url` and `fetched` are validated as a
quest's are (a `https://poe2db.tw/us/<page>` URL and a date). `source`
names a game table and the client version it was read from (`game table
data/balance/charactertextaudio.datc64, client 1.0.0`); a row has one of
the two, never both and never neither. `boss` is there only on the
rows of a `kill_remark` boss, and must then be the boss of a shipped
`bar_gone` signal (on a step or in a `done` list) or a name in `npcs`; the
other rows leave it out. A
kill remark reaches the reader through a `kill_remark` signal of its boss,
any other remark through a `remark` signal of its key; the reader looks
for every class's texts for that boss or key, so a row needs no code. A
row with no `boss` whose key no `remark` signal names fails validation.

Since 0.1.3 the table holds 282 texts, written by `poe2db remarks --ledger
... --apply` from the remark ledger (below): the 118 kill-remark texts and
164 texts of the 22 `remark` keys. Since 1.0.2 it holds 70 more, 352 in
all: the Duelist's 36 and the Shadow's 34, for the same keys, read from
the game's text table (below). The kill rows hold the kill remarks of sixteen bosses
for the eight classes whose poe2db pages carry campaign remarks (Warrior,
Mercenary, Ranger, Huntress, Witch, Sorceress, Monk and Druid, read
2026-10-28). The Warrior's and the
Mercenary's pages were fetched on 2026-10-27 and the other six on
2026-10-28, with `poe2db fetch-classes <class ...>`; `poe2db remarks`
prints a draft of the class pages' kill rows whose boss the data names,
never a whole table. Texts are stored as plain text: markup removed,
whitespace collapsed, trimmed. A page's row was mapped to a step of the
data only on evidence: the row's key names the boss or the step's area,
or a class's line names one, *and* the line's audio file is from the
step's act (`_a<n>_` for act n). Only a step whose signals already carry an area
qualifies, since a signal needs one. Two bosses on one step (Ekbab and
Iktab) take one label, the step's own npc.

| Boss | Quest › step | Area | Key | Classes |
|---|---|---|---|---|
| The Bloated Miller | reaching-clearfell › step-2 | `G1_1` | `MillerKillComment` | all eight |
| Blackjaw | blackjaw-the-remnant › fight | `G3_6_1` | `BlackjawKilled` | all but Warrior and Ranger |
| The Rust King | secrets-in-the-dark › step-19 | `G1_5` | `RedValeBossSlainComment` | all eight |
| Asinia, the Praetor's Consort | sorrow-among-stones › step-4, step-19 | `G1_9` | `WifeSlainComment` | all eight |
| Draven, the Eternal Praetor | sorrow-among-stones › step-9, step-14 | `G1_8` | `HusbandSlainComment` | all eight |
| The Executioner | the-trail-of-corruption › step-5 | `G1_13_2` | `ExecutionerSlainComment` | all eight |
| Geonor, the Putrid Wolf | the-mad-wolf-of-ogham › step-5 | `G1_15` | `IronCountKilledComment` | all eight |
| Kabala, Constrictor Queen | kabala-constrictor-queen › fight | `G2_4_1` | `KethKabalaBossSlain` | all eight |
| Iktab, the Deathlord | a-theft-of-ivory › step-4 | `G2_5_2` | `BonePitsBothBossesSlain` | all eight |
| Ignagduk, the Bog Witch | tribal-vengeance › step-3 | `G3_7` | `IgnagdukKilled` | all but Ranger |
| Queen of Filth | legacy-of-the-vaal › step-36 | `G3_11` | `AggoratOvergrownQueenOfFilthKilled` | all eight |
| Ketzuli, High Priest of the Sun | legacy-of-the-vaal › step-42 | `G3_12` | `SunWorshipperKilled` | all eight |
| Viper Napuatzi | legacy-of-the-vaal › step-50 | `G3_14` | `ViperNapuatziKilled` | all but Huntress |
| Diamora, the Song of Death | whakapanu-island › step-4 | `G4_3_2` | `SingingCavernsSirenKilled` | all eight |
| Yama The White | trial-of-the-ancestors › step-12 | `G4_4_2` | `HallsOfDeadYamaDefeated` | all eight |
| Captain Hartlin | dark-mists › step-8 | `G4_2_2` | `CaptainHartlinKilled` | Huntress and Monk |

The Miller's rows were the replay's control before 0.1.1
(`quest-tracker-replay screen --class Warrior` over Live 8's captures);
since 0.1.1 his step reads them. Not established, so nothing is added
(Known limitations): Blackjaw for the Warrior and the Ranger (their
`RavineBlackjawBossDefeated` lines are a different fight than the data's
Act 3 one), Ignagduk for the Ranger
(no row), Viper Napuatzi for the Huntress (her line is three letters, too
short to tell from other speech; a row under 12 letters is never added),
Captain Hartlin for the other six classes (their
`TempleSandHartlinBossDefeated` is a different fight), Beira of the
Rotten Pack (no row on any page), the bosses whose step no key ties to by
the rule above (Azarian, Benedictus and Tavakai), and
every boss step with no area in the data. The deaths of The King in the
Mists, Mektul, Krutog and The Prisoner, not tied to a step before 0.1.3,
now are, by a `remark` signal of their key (the ledger below). The
Marauder's and the Templar's pages are not used: neither class has an
ascendancy.

**The Duelist's and the Shadow's rows** (since 1.0.2; static reading,
2026-12-13). Both are playable in 1.0 (poe2db's Ascendancy page lists
ascendancies for them), but their poe2db pages carry no campaign remark
(167 and 91 rows, none with a kill key or an act sound). The game's own
tables have their lines: `tools.quest_tracker.outside.classlines` joins
`characteraudioevents.datc64`, `charactereventtextaudio.datc64` and
`charactertextaudio.datc64` of a local extract, and its `control` command
proved the join first, by rebuilding 262 of the 282 poe2db rows with the
same class, key and text. The 70 rows are its draft for the keys the data
already ships, under the same text rules; a key the table has no usable
line for has no row (the Duelist lacks `CaptainHartlinKilled` and
`IronCountKilledComment`; the Shadow those two, `ArastasGuardBosskilled`
and `TreasureIslandEncampmentSeen`). They sit after the eight classes'
rows, and `poe2db remarks --ledger ... --check` and `--apply` leave them
alone: the ledger owns only the eight classes' rows. Extracted tables
never enter the repository; only these short texts do, each with its
source.

The boss kill lines the class pages still carry under the old interlude
tags (`_i1_`/`_p1_`/`_i2_`/`_p2_`/`_i3_`/`_p3_`) were dropped with the
removed `interludes` part. The quests those fights belonged to are not in
1.0 (their poe2db pages answer 404 and the game's 1.0 quest table does
not have them, 2026-12-13), so they left the data in 1.0.2 and those lines
have no step to attach to.

**The remark ledger** (`apps/quest-tracker/data/remark-ledger/`). Every
campaign remark key of the eight class pages, one entry each, with the
step it is attached to or the reason it is not, so none is left
unconsidered. A campaign key is one that at least one page has a row of
with a campaign-act sound; its part is that sound's tag: `act1` (`_a1_`),
`act2`, `act3`, `act4`, `act5` and `act6`, one `<part>.json` per
part, the first part in that order when a
key's sounds span two. Rows with no sound file (the older voice sets) and
sounds of no campaign act (wild, endgame and league lines) are not
campaign keys. A file is `{"schema": 1, "part": "<part>", "keys": [...]}`,
UTF-8 and LF, one entry per line:

```json
{"key": "SinTreeSeenComment", "attach": [{"quest": "secrets-in-the-dark", "step": "step-2", "area": "G1_4"}], "why": "..."}
{"key": "PickUpSkillGem", "skip": "no-step", "why": "..."}
```

An attached entry lists each `quest`, `step` and `area` it ends (a moment
that ends steps in alternative orders lists each) and, for the sixteen
kill keys only, the `boss` of its `kill_remark`; every other attachment is
a `remark` signal of the key. A skipped entry gives its code: `log-covers`
(a log signal on the step already marks the moment), `no-step` (no step
of the data is that moment: side content, a bark mid-fight, a reply in a
conversation), `no-area` (the step is known but not its area),
`not-established` (more than one step fits, or none can be told from the
key, the lines and the sound) or `too-short` (every class's text is under
12 letters or `[DNT]`). `why` is one short sentence of our own; the ledger
names keys, quests and steps, never a line. A key is attached only on
evidence: its words or a class's line name the moment that ends the step
(a sighting ends a find or search step, never a fight step), its sound is
from the quest's act, and the area is an existing signal's or one the
step, key or line names. A text is used with markup removed and
whitespace collapsed, and dropped when under 12 letters, `[DNT]`, or the
same as a text of a key attached elsewhere.

The counts, as `poe2db remarks --ledger apps/quest-tracker/data/remark-ledger
--check` prints them over the pages fetched 2026-12-11:

| Part | Keys | Attached | `log-covers` | `no-step` | `no-area` | `not-established` | `too-short` | Rows |
|---|---|---|---|---|---|---|---|---|
| `act1` | 116 | 12 | 16 | 73 | 3 | 10 | 2 | 95 |
| `act2` | 120 | 4 | 11 | 81 | 12 | 12 | 0 | 31 |
| `act3` | 173 | 9 | 20 | 126 | 15 | 2 | 1 | 66 |
| `act4` | 176 | 13 | 18 | 112 | 14 | 19 | 0 | 90 |
| `act5` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `act6` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 585 | 38 | 65 | 392 | 44 | 43 | 3 | 282 |

The 38 attached keys are the 16 kill keys and the 22 `remark` keys, 41
attachments in all. Seven texts were dropped (two short, five shared with
another key's), and 22 class gaps are reported: an attached key with no
usable line for a class, which is not established and never written by
hand (Known limitations). `--check` exits 0 only when every campaign key
is in exactly one entry of its part's file, every entry is well formed and
its quest, step and area exist, and the data's `remarks` rows and
`remark`/`kill_remark` signals equal what the ledger gives; `qt-engine`'s
`shipped_data` tests pin the signals to the ledger the same way.

**Find-it tips.** A step may carry a `"tip"`: a short "how to find it"
hint, shown on its own line under the step in the row (when it is the step
the row shows, a skipped row included) and under the step's text in the
quest detail. Each tip is in our own words: either the owner's, or a
paraphrase of a Visual Cue note in the community Path of Exile 2 leveling
guides for Acts 1 to 3 (domistae's poe2-leveling pages,
`https://domistae.github.io/poe2-leveling/poe2_act1_guide.html` and its
`act2` and `act3` siblings, fetched 2026-10-30), which the data's
`source_note` credits by URL. The guides carry no license, so no guide
text is copied; a new tip from them is reworded until it shares no run of
five or more words with the guide, place names aside. poe2db's `extract` never
writes one, and the file is curated by hand, so a rebuild keeps them. To
add one, find the quest by its `id`, then the step by its `title`, and add
a field after `text`:

```json
{
  "id": "step-2",
  "title": "Slay the Bloated Miller",
  "text": "...",
  "tip": "Follow up river.",
  "signals": [...]
}
```

A tip is one line, not empty after trimming, and at most 120 characters;
anything else fails validation naming the quest, the step and the field
(`qt-engine`'s tests validate the shipped file; a `--data` file that fails
falls back to the built-in data, as for any invalid file). The shipped
file is compiled in, so rebuild after the edit, or pass the edited file
with `--data` to see it at once. In 0.2.0, 20 steps carry a tip, all in
Acts 1 to 3: five are the owner's (Slay the Bloated Miller, Find the Mud
Burrow, Find Beira of the Rotten Pack, Travel to the Grelwood and Return
to the Grelwood), and 15 paraphrase the guides' Visual Cue notes. Where
one note fits two neighbouring steps that have no signal (The Mysterious
Shade's "Find the Grim Tangle" and "Travel to the Grim Tangle", A Crown of
Stone's "Find a way into the Titan Grotto" and "Find and activate
additional Ancient Seals"), both carry the same tip, so it shows whichever
of them the ticks leave next.

The data contract (every field, signal kind and reward category) is the
validator in `apps/quest-tracker/crates/qt-engine/`.

## Working on the app

Layout (`apps/quest-tracker/` is both the Cargo workspace and the npm
project):

| Path | What |
|---|---|
| `crates/qt-logline/` | Parser: one log line to one typed event. |
| `crates/qt-tailer/` | Log follower thread (poll, fingerprint, never holds the file). |
| `crates/qt-store/` | App-data folder, atomic JSON, quarantine, diagnostic log. |
| `crates/qt-engine/` | Quest data contract and validator (`data`), the per-character state machine with character detection, the new character from The Riverbank and the refused-signal count (`engine`), and the area read back from the log before a tailer's start (`area`: `area_from_log`, `LogArea`, seeded with `Engine::seed_area`), and who the same lines say is playing (`history`: `history_from_log`, chosen by `Engine::seed_choice` and seeded without evidence by `Engine::seed_character`; tested in `tests/history.rs`). |
| `crates/qt-viewmodel/` | `View` and `RowChange`: what the panel shows and what changed in a row, built in Rust. |
| `crates/qt-screen/` | *Read the screen*'s pure logic: the regions and geometry, the fuzzy match (parity with the research instruments, `fixtures/screen/fuzzy_parity.json`), the dialogue window's heading gate, and the bar, QUEST COMPLETE and remark trackers (a boss's kill remark, or a `remark` signal's key) behind a backend trait. *Hide under game panels*' too: the panel table type, the probe test and its counts, and the panel tracker (`panels`), and the shipped table (`panel_table`, its numbers in `fixtures/panels/shipped_panels.json`). |
| `crates/qt-capture/` | The Windows backend for `qt-screen`: GDI copy of a client-area region and `Windows.Media.Ocr` (en-US or ru-RU) in memory, through the `windows` crate. Also the JPEG decode of a kept capture's frames through WinRT's bitmap decoder (`decode`), and the call that makes a process DPI-aware, for `quest-tracker-replay panels`. |
| `crates/qt-replay/` | The `quest-tracker-replay` CLI (`src/main.rs`), with `screen` (`src/screen.rs`) and `panels` (`src/panels.rs`: `measure`, `detect`, `grab`, `probe`); it depends on `qt-capture` for the decode and the grab. |
| `crates/qt-app/` | Shell logic without Tauri: state lock, worker thread, commands, modes, debounced saves, command line, log discovery (`discover.rs`: the standalone folder and every Steam library from the registry and `libraryfolders.vdf`, the newest log chosen; the registry read is Windows-only through `windows-sys`, and `tests/discover.rs` replaces it), the screen reader thread and its demand (`screen`), and the panel watcher thread (`panels`), and the quest tracker's part of the update check and install (`updates.rs`: its product and tray menu over the shared `ep-update`, re-exported there; the commands `check_for_updates`, `install_update` and `cancel_update` in `app.rs`; tested in `tests/updates.rs` with a recording fake transport and a temporary folder). Tested with a fake window, emitter and clock. |
| `src-tauri/` | Tauri glue: the `overlay` window (its capability `capabilities/default.json`: core events, core window, `allow-start-dragging` and `allow-start-resize-dragging`), `WS_EX_NOACTIVATE`, click-through, edit mode's resizing and the window's minimum size, the shortcut, single instance, the tray icon and its menu, the Settings window (label `settings`, its capability `capabilities/settings.json`), the update transport over the shared `ep-net`, the restart into an installed update and the start-up cleanup, the close request, the command wrappers. |
| `../shared/` (`apps/shared/`) | Not part of this workspace: the update code the apps share, a Cargo workspace of its own that `qt-app` and `src-tauri` take as path dependencies. `ep-net` is the app's only network code (the release list and a release's two fixed assets over HTTPS through Windows' WinHTTP, no caller-given URL, unsupported elsewhere than Windows; its tests talk only to a server on `127.0.0.1`); it also holds the request for one hour of GGG's Currency Exchange feed, which only the crafting helper and the expedition helper send; `ep-update` is the check, the install, the signature check, the swap and the Settings window's view and texts. See [`docs/app-updates.md`](../app-updates.md). |
| `src/` | The Svelte 5 + TypeScript UI and its `*.test.ts`. The Settings window's page is `settings.html` with its own entry under `src/settings/` (`main.ts`, `SettingsWindow.svelte`, one component per section listed in `sections.ts`, `UpdatesSection.svelte`, its view type `view.ts`, bridge and browser preview `settings.html?state=<state>`). |
| `theme/` | The harvested design: `theme.json`, `tokens.css`, `icons/<id>.svg`, `fonts/`. |
| `data/quests.json` | The shipped quest data. |
| `data/remark-ledger/` | The remark ledger: one `<part>.json` per part (`act1` to `act6`), naming every campaign key of poe2db's eight class pages with the step it is attached to or the reason it is not ("Quest data" › "The remark ledger"). Not compiled in: `poe2db remarks --ledger ... --check` reads it against the class pages and `quests.json`, `--apply` writes `quests.json`'s `remarks` rows from it, and `qt-engine`'s `shipped_data` tests pin the shipped `remark` and `kill_remark` signals to its attachments. |
| `fixtures/` | Synthetic logs, sessions (`sessions/act5_6.txt` is the 1.0 route through Acts 5 and 6), minimal quest data, serialised views shared by the Rust and UI tests, and Steam library lists (`steam/`, the measured one-library shape and a two-library one built from Valve's format); every name and value in them is invented. |

Tests:

```sh
cargo test --manifest-path apps/quest-tracker/Cargo.toml --locked -p qt-engine   # one crate
cargo test --manifest-path apps/shared/Cargo.toml --locked --workspace           # ep-net against 127.0.0.1 only, ep-update with a fake transport
cargo test --manifest-path apps/quest-tracker/Cargo.toml --locked -p qt-app --test updates  # the update check and install, fake transport
cargo test --manifest-path apps/quest-tracker/Cargo.toml --locked -p qt-app --test discover # log discovery: temporary Steam folders, the registry replaced
cargo test --manifest-path apps/quest-tracker/Cargo.toml --locked -p qt-app --test shell log_switch  # a log path change: the character from history
npm --prefix apps/quest-tracker run build                                        # needed before the workspace build
cargo test --manifest-path apps/quest-tracker/Cargo.toml --locked --workspace    # every crate
npm --prefix apps/quest-tracker test                                             # the UI, in jsdom
py -3 -m unittest tests.test_quest_tracker_poe2db                                # the poe2db tool, no network
py -3 -m unittest tests.test_quest_tracker_network                               # no network door but the update check and install
py -3 -m unittest tests.test_app_updates_guard                                   # the shared update crates, from the files
py -3 -m unittest tests.test_quest_tracker_outside_datc64 tests.test_quest_tracker_outside_classlines   # the static table readers, synthetic tables only
```

`src-tauri` embeds the built UI at compile time, so anything that builds the
`quest-tracker` package (the workspace test run included) needs
`npm --prefix apps/quest-tracker run build` first. No test opens a window or
reads a real `Client.txt`.

**IPC.** Rust decides and the UI renders. After every change of what the
panel shows, the shell pushes a freshly built view; the UI never re-derives
state and never polls. Events, Rust to the `overlay` window:

- `qt:view` with a `View` (frame, mode, view kind, status line, characters,
  acts, next-up rows, quest detail, settings).
- `qt:row-change` with a `RowChange`, one per **live** quest transition (a
  quest becomes available, a step is reached, a quest is started by its
  `start` signal (a `step_done` with `step_done` null), a quest is done;
  catch-up sends none): `id` (increasing), `kind`
  (`available`|`step_done`|`quest_done`), `quest_id`, `step_done` (the
  title of the step just completed, or null), `step_next` (the title of the
  step now current, or null) and `text` (one sentence for the screen
  reader). There is no queue, cap or expiry. The row whose `id` is
  `quest_id` plays it (`src/components/QuestRow.svelte`,
  `src/rowchange.ts`): the completed step fades out over 150 ms, then the
  step now current fades in from 0.2 opacity, rising 5 px, over 220 ms,
  ease-out. Every change also highlights the row, motion or not: a tint
  of the row's new status colour comes on at once, holds 2.5 s
  (`ROW_HIGHLIGHT_MS`) and fades out by opacity over 220 ms; in the
  collapsed badge the same highlight tints the badge. A second change to
  the same row restarts the transition and the hold. A
  row not on screen (its act collapsed, or filtered out) does not play it.
  `src/App.svelte` announces every change's `text` in a polite live
  region, shown row or not.

Commands, UI to Rust: `get_view`, `set_mode`, `set_view_kind`,
`set_collapsed`, `toggle_act`, `open_detail`, `open_frame`, `quest_action`
(`mark_done`|`unmark_done`|`skip`|`unskip`|`reset`), `tick_step`,
`select_character`, `pin_character`, `confirm_character`, `update_settings`,
`open_source`. The Settings window has its own: it is sent
`qt:app-settings` with an `AppSettingsView` (the running version, the
`check_updates` setting, the update state, text and newer version, the theme, and the
install's state, text and progress; Quest Tracker's local flat type, serialised in
`fixtures/app-settings/`), and calls `get_app_settings`,
`check_for_updates` (starts a check and answers at once),
`install_update` (starts the install and answers at once; the only way one
starts), `cancel_update` and `update_settings` (for `check_updates` or `theme`). The
flat Settings snapshot is Quest-Tracker-local; the shared updater type stays
unchanged. A theme patch emits both existing views without starting update work.
Field names in events are snake_case exactly as `serde`
writes them; command argument keys are camelCase on the JavaScript side
(`questId`, `stepId`), Tauri's default. `src/ipc.ts` mirrors the Rust types,
and `src/ipc.test.ts` holds every file in `fixtures/viewmodels/` against
them, so a field added, dropped or renamed on one side fails a test.

The view fixtures are written by `qt-viewmodel`'s tests; after a deliberate
change to the types, regenerate and review the diff:

```sh
QT_UPDATE_FIXTURES=1 cargo test --manifest-path apps/quest-tracker/Cargo.toml -p qt-viewmodel --locked
```

The Settings window's fixtures, one `AppSettingsView` per update state in
`fixtures/app-settings/` and one per install state in
`fixtures/app-settings/install/`, are written the same way by `qt-app`'s `updates`
test, and `src/settings/settings-window.test.ts` renders each one:

```sh
QT_UPDATE_FIXTURES=1 cargo test --manifest-path apps/quest-tracker/Cargo.toml -p qt-app --locked --test updates
```

`fixtures/updates/releases.json` is the release list that test feeds the
update check: written by hand in the shape of GitHub's answer, never
fetched (its `README.md` says which entry takes which path).

**Adding a command:**

1. Add the method to `App` in `crates/qt-app/src/app.rs`. If it changes
   state, it persists (debounced) and emits `qt:view` before it returns. Test
   it there, against the fakes.
2. Add a wrapper in `src-tauri/src/lib.rs`: `#[tauri::command(async)]` if it
   can touch disk (none calls `block_on`), a plain `#[tauri::command]` only
   for a memory read; add it to `tauri::generate_handler![...]`.
3. Add its arguments to `CommandArgs` in `src/bridge.ts` (camelCase keys)
   and call it through the bridge; the browser preview logs it.
4. Grant no new capability for it: app commands need none, and
   `src-tauri/capabilities/default.json` stays at core event and window
   permissions.
5. Update the command list in this guide.

**Dependencies** are pinned exactly in `[workspace.dependencies]` and
`package.json`; build with `--locked` and `npm ci`. A new crate or npm
package is a decision, not a side effect of a change. A Windows API
feature is a dependency too: the `Win32_Networking_WinHttp` feature of
`windows-sys` is turned on in the shared `apps/shared/crates/ep-net/Cargo.toml`
alone, never in a workspace's list, so no other crate compiles WinHTTP. The
network guard (`tests/test_quest_tracker_network.py`) depends on that: it
allows WinHTTP names only in `ep-net`'s sources, and a network crate in a
manifest or in the compiled graph fails it, so turning on a network
feature (Tauri's HTTP client, Winsock) is a decision for the guard too.

**The look.** The original Claude design is the owner's, made in Figma from
[`ui-design-brief.md`](ui-design-brief.md) and harvested once into `theme/`
and [`design/`](design/). UI work reads those files, never Figma, and uses
only the brief's icon ids, frame ids and token keys, plus the extras the
harvest lists in [`design/harvest.md`](design/harvest.md). The picture to
match for Claude is `design/frames/` and `design/component-spec.md`;
`design/reference/*.tsx` is reference only and never imported.

The UI's CSS comes in three layers, loaded by `src/main.ts` in this order:

- `src/defaults.css`: a plain value for every custom property the UI
  reads, contract keys and the harvest's extras alike. Without
  `theme/tokens.css`, or with a key missing from it, the UI renders from
  these; a missing icon SVG falls back to a text glyph (`src/theme.ts`).
- `theme/tokens.css`: the harvested values and the `@font-face` rules for
  the bundled Alegreya Sans faces. Paired manually with `theme/theme.json`;
  there is no generator. Its values remain identical across all three apps.
- `src/styled.css`: the shared rules every component uses: the cut-corner
  shape (`.cut`: a `clip-path` plus an `::after` ring for the border), the
  buttons, toggles, slider, dropdowns, keycaps, group labels and countdown
  bars. Each component keeps its own layout in its `<style>` block.

Cut corners clip an element's own `box-shadow`, so the panel and the badge
take their shadow from `filter: var(--drop-panel)` on a wrapper.
`src/theme.ts` derives it from the harvested `shadow.panel` at start-up
(`applyDerivedTokens`). Motion (a row's transition, the countdown bar,
control transitions) stops under `prefers-reduced-motion: reduce`
(Windows' "Animation effects" off): a row's step change is then instant,
and still highlighted (the highlight is colour and opacity only, with no
movement) and announced. The transition's design check is
[`design/review-row-transition.md`](design/review-row-transition.md), and
the Settings window's is
[`design/review-settings-window.md`](design/review-settings-window.md).
`src/styled.test.ts` checks that every contract token and icon id is
harvested, that every custom property the UI reads has a plain default and
comes from the harvest (no token invented in code), and that fonts and
assets load only from the bundle.

Exile adds a separate, manually paired `theme/exile.json` / `theme/exile.css`,
scoped to the root's received theme, and `src/approved.css` for its material,
type, layout and control states. Original component/shared CSS stays intact for
Claude. `theme.ts` switches derived shadows too. Cinzel and original raster material
provenance are in [harvest](design/harvest.md), and the kit rasters' provenance is in
[ART-PROVENANCE](design/steel-masonry-kit/ART-PROVENANCE.md); the concept PNG is never runtime
art. The fixed material frame surrounds a separately scrolling inset content well,
so lower rails do not float over text or controls. Exile removes the decorative
Campaign journal/crest header and synthetic outer CSS ring/inset shadows; the
functional header and fixed edit-mode drag rail remain. The custom art frame is
the only outer border. New stores start at364×384 native pixels before existing first-start zoom;
in Exile the panel paints the whole window, its frame flush with the window edge
(Claude keeps340×360 paint inside a 12 px transparent margin). Saved bounds and the
320×240 minimum are preserved; selecting a theme never resizes the window.

To preview a frame in a browser, run `npm --prefix apps/quest-tracker run
dev` and open `http://127.0.0.1:1420/?frame=<frame id>&mode=play|edit`
(`&scale=2` for the 2× zoom, `&theme=exile` or `&theme=claude` for the theme);
the ordinary Settings preview accepts the same theme query. Commands log only;
use a fake bridge or the local app to verify persistence. See `src/preview.ts`.

**Cutting a release.** A release is the annotated tag
`quest-tracker-v<version>` on the tip of `main`. The version is the one in
`package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, the
workspace's `Cargo.toml` and `Cargo.lock`. These must agree, and "Release
notes" below needs a `### <version>` section for it:

1. Bump the version in those files (build once so `Cargo.lock` follows),
   and write the version's release notes. Land both on `main` through a
   pull request.
2. On an up-to-date `main`:

   ```sh
   py -3 -m tools.quest_tracker.release check            # every version agrees; the notes exist
   py -3 -m tools.quest_tracker.release notes 0.1.0      # the release body, as it will read
   py -3 -m tools.quest_tracker.release cut --push       # tag HEAD and push the tag
   ```

   `cut` refuses uncommitted changes to tracked files, a HEAD that is not
   the tip of `origin/main`, and a tag that already exists here or on the
   remote. Without `--push` it only creates the tag and prints the push
   command.
3. The pushed tag starts `.github/workflows/quest-tracker-release.yml`. It
   checks the tag against the files, builds with Rust 1.98.1 and Node
   24.19.0 on a Windows runner, signs `quest-tracker.exe` with the release
   key, and creates a **draft** release. The draft holds
   `quest-tracker.exe`, `quest-tracker-replay.exe`, `SHA256SUMS.txt`,
   `quest-tracker.exe.minisig` (the signature the app checks before it
   installs an update) and the body from step 2. Without the
   `TAURI_SIGNING_PRIVATE_KEY` secret the sign step fails the run and no
   release is made ([`docs/app-updates.md`](../app-updates.md)).
4. Open the draft on GitHub, check it, publish it, and tick "Set as the
   latest release". The workflow never publishes.

To rebuild a tag, for a failed run or a lost asset, run the workflow by
hand (Actions › Quest Tracker Release › Run workflow) with the tag. If the
release already exists, only its assets are replaced.

## Known limitations

- **Party play.** Only your own characters are tracked. While in a party, a
  party member's level-up is excluded once they have been seen joining or
  leaving the area; a level-up seen before that can make them the active
  character as *unconfirmed* until their join or leave line arrives, which
  hands what was attributed to them back to the hold.
- **Empty-state text.** With no character, the panel says "Enter any zone
  and the character is picked up from the log." That is not what the
  tracker does: a character is named by a level-up or reward line, or read
  back from the log's history when the tracker starts or the log path
  changes. Entering a zone alone names nobody, except a brand-new
  character's entry to The Riverbank.
- **Character detection.** The log never says which character you logged
  in as. A switch to another character in the same act can go unnoticed
  even with a pin. Check the name in the picker after switching. Without
  a pin, events wait for identification (see "Returning to login without
  a pin"). At session end any still waiting are dropped and counted in
  the status line. Switching characters within a session is
  noticed only at the new character's first reward or level-up. Pin the
  character in the picker when this matters. A brand-new character is the
  exception: its entry to The Riverbank (an area of level 1) starts it as
  soon as the 5 s relog window after the entry closes without a relog
  (How detection works). The entry line alone cannot tell a new character
  from one re-entering The Riverbank; its seed can. A stored character
  relogging into the Riverbank instance it was last in is recognised by
  that seed at once, and otherwise when the client's character build line
  names it within 5 s of the entry. Both rest on one player's log: every
  one of its 6 relogs came back to the same seed, and no new instance was a
  stored character's return; the build line followed only 3 of those
  relogs, all by one character, so it is not a general signal. What is
  left: a stored character returning to The Riverbank in a **fresh
  instance** (its old one closed), or one the tracker stored before it had
  a seed, still starts a "New character" (not observed in the log); its
  next level-up hands the progress back to it by name (and takes over a pin
  the entry released). A character relogging before its first level-up has
  no name stored: there each session that ends parks the new character
  rather than dropping it, and the next entry to the same instance resumes
  it.
- **The character read back from history** when a log path is set or
  changed, on a first run, or on a relaunch ("How detection works" › "The
  character on start"), is whoever the newest level-up or reward line names, possibly
  in an earlier session than the newest: if you switched characters since
  and the new one has not levelled up or earned a reward yet, the old one
  is shown until it does. Pin the character to be sure. In a session that
  has only entered The Riverbank, a character that has progressed beyond
  The Riverbank is never shown, including one whose own session in that
  history ends in another area; when there is no pin and not exactly one
  stored character still at The Riverbank's stage, **no character shows
  until the first level-up** names the fresh one. The unnamed new
  character a session marker parked does not count as a stored character
  there. Only identity is read from history, never quest progress: a quest
  finished in the lines before the switch is not shown done.
- **"Probably done" is an inference.** A row or step with the
  "probably done" mark was finished by a later signal, not its own, so a player who
  skipped that step is shown it done too early. Secrets in the Dark's
  start on entering Clearfell is an inference of the same kind.
- **Character remarks are not read from the log.** Your character's own voiced
  remarks (poe2db lists each class's, keyed by the moment that plays them,
  such as killing a quest boss) were not observed in `Client.txt`: none
  of the Mercenary's or the Warrior's remark texts was found in the whole
  of one player's log, with a speaker or without, while the same search
  found Una's lines; no speaker is named after a class; and the minute
  after a Mercenary killed The Bloated Miller held no remark; nor did a
  Ranger's Grelwood visit hold the remark on first seeing the Tree of
  Souls (2026-10-28). So no quest
  moves on a remark from the log; *Read the screen* reads them instead. That is "not observed", not "never
  logged" ([`quest-tracker-research.md`](quest-tracker-research.md) §
  "Character remarks"). The remarks do show on screen, which *Read the
  screen*'s remark rule reads (its limit is below).
- **Shown until the game's process is known.** Play mode hides the
  overlay when another program's window is in front, telling the game's
  window by the process id in the log lines' `Client <pid>` header. Until
  the overlay has read a line with that header (at start it reads back
  the lines before its start position), it does not know the game's id
  and stays shown over every window. An id read only from catch-up or from
  the log before the start position is trusted for 10 s: if no live line
  and no window of that id comes to the front by then, it hides nothing
  until a live line confirms it (`game pid: … not used to hide the
  overlay` in the diagnostic log). So after the game restarts, when the id
  read back is the previous launch's, the overlay is hidden over the new
  game's window for at most 10 s, or until the new client writes its first
  line. The same bound covers the wrong log: a log discovery chose that the
  running game does not write to (it follows the most recently written
  one, which is the running game's once it has written a line, but at
  start it may be another install's), or a `log_path` setting naming
  a log the running game does not write to, hides the overlay for at most
  10 s, and it is then shown over every window, the game's or not, until
  the right log is set. If the window in front cannot be told, it is shown
  too.
- **Character select.** In play mode a log opening or a login-server
  connection hides the overlay until a character enters an area.
  Returning to character select without either marker can leave it
  visible. With no running game writing the log (its pid no longer
  trusted), the overlay shows, as when the game's process is unknown.
- **The area after a start mid-zone.** The read-back for the current area
  covers at most 8 MiB of the log before the start position. That is a
  bound, not a guarantee: a zone's area line is normally well inside it,
  but this was not measured. When the last area line is further back, or a
  session marker follows it, the area stays unknown until the next zone,
  and an area-tied step in the current zone needs a manual tick (the
  diagnostic log names each refused quest).
- **Town talk.** Talking to an NPC in a dialogue window was not observed
  in the log (one measured visit; not proof that it is never logged), so
  the tracker does not rely on it. A talk step is completed by the next
  recorded signal only where the game cannot produce that signal without
  the talk; otherwise it is a manual tick ("How detection works").
- **A boss's defeat is ticked by hand.** No log line marking the defeat of
  Beira of the Rotten Pack is known: over 9 sessions with her lines,
  nothing but chat, window-focus and client lines came between her last
  line and the next area or her reward. Live 4 timed one kill and the log
  held nothing at it: one controlled negative, so still "not observed",
  not "never logged".
  Her "Defeat Beira of the Rotten Pack", and Blackjaw's
  "Defeat …" step, have no log signal: tick them when the boss falls, let
  the reward line finish the quest, or turn on *Read the screen*, whose
  bar rule ticks them, and since 0.1.1 the remark rule for most classes
  (with the limits below). Without either the row
  keeps showing the defeat step after the boss's lines.
- **Rewards on 1.0: seven quests are finished by a stand-in, one waits
  for a tick.** The 1.0 client was not observed to log permanent rewards
  ("How detection works" › "Rewards the 1.0 client no longer logs"). The
  seven quests with a 1.0 workaround line can show done before the reward
  is taken, and Candlemass and Sisters of Garukhan show done on a later
  boss's line even if you skipped them. Ancient Vows has no stand-in:
  tick it. Abandoned Prison's altar
  line was not observed on 1.0. With no reward line, nothing in the log
  confirms a character as yours either: one whose start in The Riverbank
  the tracker did not see (a character made before the tracker first ran
  on a log that no longer holds its start) stays *unconfirmed* until you
  confirm it in the character picker.
- **Read the screen: the bar-gone done gate.** Beira of the Rotten Pack,
  Blackjaw and Tribal Vengeance finish when the reader sees the boss's bar
  go. With *Read the screen* off, nothing on 1.0 finishes them: tick them.
  Walking away from the living boss also takes the bar off the screen, and
  that now finishes the quest early, not just a step; "Unmark done" in edit
  mode undoes it. Only Beira's bar was read in a session, before 1.0;
  Blackjaw's and Ignagduk's bar texts are not measured on any client, and
  nothing about any bar is measured on 1.0. The quest shows done at the
  kill, before any item the boss left is used.
- **Read the screen: the QUEST COMPLETE done gate.** The Slithering Dead
  and Tribal Medicine finish when the reader sees the QUEST COMPLETE banner
  in Servi's or Kaimana's window; with *Read the screen* off, tick them.
  The banner is measured in Renly's window only, not in theirs. It does
  not say which quest it is for: Servi also rewards Tribal Vengeance, so
  handing that one in while The Slithering Dead is still open finishes The
  Slithering Dead ("Unmark done" undoes it).
- **Acts 5 and 6: one run.** Their signals were measured once, on one
  Duelist's 1.0 log. Eight of their quests are still ticked by hand, and
  the quests marked "probably done" finish on a line or an entry that
  stands for a last talk or reward the log does not show.
- **Duelist and Shadow remarks are static readings.** Their remark texts
  come from the game's text table, not from a page or a screen: no remark
  of either class has been seen on screen by the reader. Six of the shipped
  keys have no usable line for one or both of them, and the Warrior's
  texts, which are poe2db's, differ from the table's for eighteen keys (not
  established which a 1.0 client speaks).
- **Read the screen: walking away ticks early.** The boss bar also goes
  when you walk out of a living boss's range. The reader cannot tell that
  from a kill, so staying out of range for 3 s ticks the defeat step and
  the row shows the next step early; only an area entry or your death
  cancels it (the owner's choice, 2026-10-26). Since 0.1.1 this holds for
  The Bloated Miller too (the owner's choice, 2026-10-28): with *Read the
  screen* on, walking away from him while he lives can tick "Slay the
  Bloated Miller" early, as a replay of Live 8's capture showed twice for
  a first run in which the player walked away. An area entry cancels a
  going whose bar was last seen before it. A death cancels the next going
  of each bar that was up at the death, and the bar must show again
  before a going counts. Whether the bar stays up through the
  death screen is not measured; the rule covers both cases, a bar that
  goes at the death and one that goes on the walk back.
- **Read the screen: panels that hide the bar.** The passive tree and the
  world map draw their own titles over the bar's name; the bar then counts
  as not visible, and a kill while one of them is open is not seen
  (tick it by hand, or let the reward line finish the quest). The
  inventory, the character panel, the Escape menu and the map overlay
  leave the name readable. Live 9 opened the passive tree for about 12.5 s
  during Beira's fight: no going was reported while it was open, her name
  read again once it closed, and the going came at the kill.
- **Read the screen: dark scenes.** A near-black copy of a region is a
  covered read, with its own status line after 10 in a row; it is not
  taken for a failed copy. So a band dark enough to copy black can leave
  a bar's going unseen, as a panel does. Beira's arena was read in a
  session; Blackjaw's arena is not measured.
- **Read the screen: Blackjaw's and Ignagduk's bars are not measured.**
  Only Beira's bar text was read in a session. Their signals use the short
  names `Blackjaw` and `Ignagduk`, matched by containment against a full
  bar title or the bare name, by analogy with hers.
- **Read the screen: kill remarks.** The remark rule ticks a step only for
  a boss and class the quest data's `remarks` table has a text for. Since
  0.1.1 that is sixteen bosses' slaying steps for the eight classes whose
  poe2db pages carry campaign remarks ("Quest data" › "The `remarks`
  table"), with these not
  established and so not ticked by a remark: Blackjaw for the Warrior and
  the Ranger, Ignagduk for the Ranger, Viper Napuatzi for the Huntress,
  Captain Hartlin for every class but the Huntress and the Monk, Beira of
  the Rotten Pack for every class, the bosses no poe2db key ties to their
  step (Azarian, Benedictus and Tavakai), and every boss
  step with no area in the data. Since 0.1.3 five more bosses' deaths
  (The King in the Mists, Mektul, Krutog, The Prisoner and Torvian) tick their steps
  by a `remark` signal instead (the next item). Where
  a boss has a bar signal the bar still ticks its step (the Miller) or
  finishes its quest (Beira, Blackjaw, Ignagduk). No boss's remark has been seen ticking a step live: the
  texts are proved by the matcher's tests, and by the Warrior's Miller
  remark in a replay of Live 8's capture. The Miller's remark will rarely
  tick his step live, because his level-up at the kill ticks it first and
  the reader then stops looking.
- **Read the screen: remarks at quest moments.** Since 0.1.3 a `remark`
  signal ticks 20 steps on 22 poe2db keys (Secrets in the Dark's "Search
  the Grelwood" on `SinTreeSeenComment` among them), for each class the
  `remarks` table has a text for. Of the 585 campaign keys on the eight
  class pages, 38 are attached (the 16 kill keys included) and 547 are
  not, each with its reason in the remark ledger ("Quest data" › "The
  remark ledger"): 65 because a log signal already marks the moment, 392
  because no step of the data is that moment, 44 because the step's area
  is not in the data, 3 because every class's line is too short, and 43
  not established (more than one step fits, or none can be told). These
  attached keys have no usable line for some classes, so a remark does not
  tick their step for that class (not established, nothing written by
  hand): `CanopyKillRitualBoss` (The King in the Mists) for the Druid,
  `BonePitsMastodonTusksHeld` and `ForgottenTempleQuestComplete` for the
  Monk, `MachinariumLowerPowerSecondGenerator` and
  `SingingCavernsSinTakingSpearComment` for the Ranger,
  `JourneysEndVerisiumObtainedNotKnown` for the Witch (her
  `JourneysEndVerisiumObtained` still ticks the step), `JourneysEndUseSpikes`
  for the Warrior, the Ranger, the Witch and the Sorceress. That each remark plays at the moment its
  key names is read from poe2db, not measured, except the Tree of Souls
  remark for the Ranger, seen live on reaching the tree (Live 15). The
  OCR of the voiced lines was measured for the Miller's remark in The
  Riverbank, in a replay of Live 8's capture, and live for the Ranger's
  tree remark in the Grelwood (Live 15, matched at the first read that
  showed it; the reader stopped at the tick, so how many reads would have
  caught it is not measured); their reading in the other areas (a busier or darker lower
  left) is not measured. One remark at a quest moment has been seen
  ticking a step live: the Ranger's at the Tree of Souls ticked "Search
  the Grelwood" before Una was summoned (Live 15); the other classes and
  the other 21 keys have not.
- **Slay the Bloated Miller: a first level-up before his death.** The
  step ticks on the character's level-up to 2 in The Riverbank, which in
  one player's log came at the Miller's kill every time (17 of 17). A
  character whose first level-up comes in The Riverbank before he dies
  would tick the step early; not observed in that log.
- **Read the screen: one measured setup.** The regions were measured on a
  2560×1440 borderless window, English client, at one in-game UI scale.
  A window that is not 16:9 is refused; other 16:9 resolutions, other UI
  scales and other client languages are untested. The replay settles the
  trackers, but it reads cached OCR of a wider band, while the live crop
  is OCR'd on its own and can split or clip a line differently. On the
  live crop, Live 9 read Beira's bar to her kill (its last read 1.4 s
  before a press made as she died), and Lives 9 to 11 caught Renly's
  QUEST COMPLETE banner once in each session (0.75 s and 0.5 s before a
  press made as it showed, in Lives 10 and 11); the heading strip read
  Renly's name well enough to open the dialogue window's gate (Live 10).
- **Read the screen: OCR time.** Each minute line's `busy` is the time
  the reader spent copying and reading that minute, measured on one
  machine. Waiting in town for Renly's step with no window open, the
  heading gate shut, it was about 1.9 to 2.0 s a minute at 60 reads
  (Live 10; 16.6 s before the gate, Live 9). With Renly's window open it
  rose to 10.2 s (Live 10) and 10.5 s (Live 11) in the minute of the talk.
  During Beira's fight, with only the bar's band read, it was 5.5 to 8.0
  s a minute at 120 reads (Live 9). Other machines are not measured.
- **Read the screen: keep the overlay off the regions.** A region the
  overlay's window lies over is not read, and its status line says so;
  nothing moves the overlay for you. In Russian, keep the right edge clear
  for the objective list. In either language the bar's band spans
  x 0.25 to 0.75 of the game's window at the top, the dialogue window
  x 0.22 to 0.70, the voiced lines x 0 to 0.45 at the lower left.
- **Hide under game panels: confirmed in the game on three panels.** The
  table's numbers come from quality-90 JPEG frames of a research capture
  (Live 12), while the watcher compares raw GDI copies, so the tolerances
  and spread limits carry margins for raw copies. Live 13 saw the overlay
  hide under the inventory, the passive tree and the stash and come back
  once each closed, and a raw copy of the inventory's six patches sat
  within 0.8 levels per channel of the JPEG numbers, its spreads 0.989 to
  1.014 times theirs, far inside those margins. The other panels' raw
  copies were not grabbed, and the shop (M), the options (O), the world
  map (U) and a merchant's window are replayed over JPEG frames, not seen
  in the game.
- **Hide under game panels: copy time.** Each `panels: minute:` line's
  `busy` is the time the watcher spent copying and testing that minute,
  measured on one machine: about 34.4 s at 120 reads (2 a second, about
  29 copies each), whether a panel was open or not, and 29.3 s at 102
  reads in the busiest minute of the panel cases (Live 13). Other
  machines are not measured.
- **Hide under game panels: only the owner's seven game panels.** The
  inventory, the passive tree, M (the shop), O (the options), U (the world
  map), the stash and a merchant's trade window. The Escape menu does not
  hide the overlay. It was measured and once had an entry, but the owner
  chose on 2026-10-27 to keep the tracker shown while the game's menu is
  open. The character panel (C), the map overlay (Tab) and every other
  panel leave the overlay shown too. The stash and a merchant share the inventory's
  entry, found on the inventory they open on the right; their own windows
  on the left have no entry, so an overlay moved to the left of the screen
  does not hide under a merchant's window. Over Live 12's capture the
  options' entry also read open whenever the stash was, the stash's window
  drawing its header where the options panel draws its own, so an overlay
  over the options' place hides under the stash too (a replay reading,
  not seen live).
- **Hide under game panels: a panel whose probes the overlay covers.**
  While the overlay is shown, a probe under its window is not read, and an
  entry with fewer than 3 probes read is unseen: it neither hides nor
  shows the overlay, and the log says `<entry> unseen under the overlay`.
  Each entry keeps at least 3 probes outside the default place's reach
  (x 0.78 to 1.0, y 0.30 to 0.97 of the game's window); an overlay moved
  or scaled over a panel's probes may not hide under that panel.
- **Hide under game panels: a brief show when the game comes back in
  front.** While another program is in front the watcher does not read
  and forgets what it read, so when the game comes back in front with a
  panel open the overlay shows until the watcher's next read, which comes
  within about one 250 ms tick, and then hides again. Live 13 saw it
  once: under 2 s by the log's whole-second times.
- **Hide under game panels: dark spots.** A probe whose copy is black (a
  dark spot of the scene, a loading screen) does not match. When every
  copy of a read is black, the read changes nothing, so a panel opened or
  closed during it is seen only at the next read with colour. Each entry
  keeps one probe that was never black in a closed frame of either
  session, so a dark scene alone does not make a whole read black.
- **Hide under game panels: one measured setup.** The patches were
  measured on a 2560×1440 borderless window, English client, at one
  in-game UI scale. A window that is not 16:9 pauses the watcher with a
  status line; other 16:9 sizes, other UI scales and other client
  languages are untested, and exclusive fullscreen cannot show the
  overlay at all.
- **Una's wait line.** "Ask Una for help" moves on Una's "I'll wait here.
  The old magicks will protect me.", which the log recorded only from
  December 2025 on (older clients' sessions never have it) and only, as far
  as measured, after a talk with her. Where it does not come, the quest
  shows "Ask Una for help" until you enter the Red Vale, which completes
  it.
- **The "Use" step after Blackjaw.** Only Beira's reward was
  seen to come on using an item she dropped. That Blackjaw, the Remnant
  works the same way is an inference from
  its reward line coming seconds after the fight, not a measurement, so
  its last step only suggests using any item left where the boss fell.
- **Patch changes.** The parser reads English and Russian templates and the quest data
  keys on area codes; a patch that changes either makes quests stop
  advancing rather than crash. The shipped data mixes poe2db's current
  patch with signals measured on clients up to 0.5.5 (Acts 1 to 4) and on
  one 1.0.0 run (Acts 5 and 6 and the reward stand-ins). See
  [`quest-tracker-research.md`](quest-tracker-research.md) § "Patch
  sensitivity".
- **A deleted log.** Deleting or rotating `Client.txt` while the tracker runs
  is safe (it never holds the file); it waits for the game to write it again
  and reads the new file from its start. Progress already saved stays, but
  anything the game logged into a file that was deleted before the tracker
  read it is not seen and needs a manual tick.
- **No blur behind the panel.** CSS `backdrop-filter` sees only the page's
  own pixels, not the game behind the window, so a frosted panel would blur
  nothing; window-level acrylic over a topmost window is not established.
  The panel uses transparency, gradients and shadows instead.
- **Hover only in edit mode.** Play mode passes the mouse to the game.
- **Parts of the comps the view does not carry yet.** The design shows
  four rebindable hotkeys (F8 edit mode, F7 collapse, F6 switch view, F1
  icon key), an icon-key panel, Browse… and Retry on the missing-log
  state, a "New character" button, a log-idle header ("No log update · 5
  min") with stale rows, and a footer counting hidden quests. The shell has
  one hotkey (`Ctrl+Alt+Q` by default, toggling edit mode) and no command
  or `View` field for the rest, so the styled UI shows the one hotkey from
  the settings, "Open settings" instead of Browse…/Retry, the character
  picker instead of "New character", and the status line for log trouble.
- **Exclusive fullscreen** cannot show the overlay (see "Platforms and
  prerequisites").
- **The Steam layout** is reported, not measured on a Steam install.
  Discovery reads the registry values and Steam's library list as measured
  on a machine with Steam but no Steam copy of the game, and looks for
  `steamapps\common\Path of Exile 2\logs\Client.txt` in each library: the
  folder name comes from a player's report, and that the Steam build
  writes its log there, or how a second library is written in the list,
  was never measured. If a Steam install's log is not found, set the log
  path in Settings. A library path with non-ASCII characters is read as
  UTF-8, which is not established either. Other launchers (Epic) are not
  looked for.
- **The update check reads the 30 most recent releases** of the
  repository, all its tools' together. A Quest Tracker release older than
  the 30 newest is not seen, so when the repository has published more
  than 30 releases since the last Quest Tracker one, a check says no
  release is published. The check uses Windows' own network stack and
  its proxy settings: a network that needs a proxy Windows is not set up
  for, or blocks `api.github.com`, makes it fail with a one-line reason.
  GitHub answers at most 60 unauthenticated requests an hour from one IP
  address (GitHub's documentation, not measured here); past that a check
  says so. It runs on Windows only.
- **WebView2 connects on its own.** The WebView2 processes the app starts
  to draw its windows are Microsoft's runtime, outside the app's code but
  under its name, and they open connections of their own. In the
  measured session ("Privacy" › Network) they held connections on port
  443 from 3 s after launch until the quit, with *Automatically check for
  updates* off as well as on: 5 WebView2 processes over three launches,
  to 5 addresses, all in IPv6 ranges registered to Microsoft
  (`2603:1026:…` and `2620:1ec:33::11`), seen in 1394 sampler lines over
  about ten minutes. Which Microsoft services they are, and what they
  send, was not established. The app sets no WebView2 arguments today; a
  later change could, while the content security policy already keeps the
  page itself from reaching any remote source.
- **The install needs a folder it can write.** It downloads into
  `quest-tracker.exe.download` beside the exe and renames the running exe
  to `quest-tracker.exe.old`; in a folder the app cannot write (under
  `Program Files`, for example) it fails at once with "the app's folder
  cannot be written", before any download. A network that blocks
  `github.com` or GitHub's asset host makes the install fail with a
  one-line reason, as for the check.
- **The `.old` file stays until the next start.** Windows does not let a
  running exe be deleted, so the replaced exe is left as
  `quest-tracker.exe.old` and removed by the next start (the restart
  itself, normally), which retries for about 30 s while the old process
  ends. While it is there, to roll back by hand: quit the app, rename
  `quest-tracker.exe` away and `quest-tracker.exe.old` back to
  `quest-tracker.exe`. After that, an older version is the earlier
  release's `quest-tracker.exe`, downloaded by hand.
- **An unsigned release cannot be installed.** A newer release without
  `quest-tracker.exe` and `quest-tracker.exe.minisig` shows "<version> is
  available but cannot be installed: the release is not signed." with no
  button; the release workflow refuses to make such a release (its sign
  step fails without the key). The 0.1.x releases carry no signature, but
  they are older than every build with the in-app install, so they are
  never offered.
- **Antivirus and SmartScreen behaviour is not established.** The exe has
  no Authenticode signature, and how an antivirus treats an exe that
  downloads and renames its own file was not measured.
- **The install has not yet run from a real release.** It is proven by
  `ep-update`'s tests (the swap on a running copy of a test binary
  included), by fakes and by loopback servers; the first in-app install
  from a signed, published release is still to be measured, and so is
  whether the new process always gets the global shortcut back (the old
  one frees it before starting it).
- **Not covered:** endgame and Atlas quests, other client languages, an
  installer, updating `quest-tracker-replay.exe` (download it by hand), and
  installing an update without the button.

## Maintenance triggers

Revisit this feature when:

- **A game patch lands**: run `quest-tracker-replay scan` and `state` over a
  fresh log; update the parser fixtures if a log template changed, and the
  quest data if quests, rewards or area codes moved ("Quest data" above).
- **A patch moves the game's UI** (the boss bar, the list of voiced lines,
  the dialogue window or its QUEST COMPLETE banner) or changes their text:
  capture a fresh session with the research instruments
  ([`outside-instruments.md`](outside-instruments.md)), run
  `quest-tracker-replay screen` over it, and retune the regions and the
  trackers' constants in `qt-screen` until it gives one event per kill or
  banner again and none under the covering panels.
- **A patch moves or redraws a game panel** (one of *Hide under game
  panels*' seven): capture a no-kill session that opens and closes each
  panel with the research instruments, as Live 12 did, run
  `quest-tracker-replay panels measure` over it with its windows file,
  retune the panel table in `qt-screen` (`panel_table.rs` and its fixture)
  until `quest-tracker-replay panels detect` finds each window and nothing
  outside them, and then check it on the raw route: `panels grab` the game
  with each retuned panel open and closed, and `panels probe` each grab.
- **A patch adds or changes a class's voiced remarks** (or poe2db's class
  pages change): refetch the eight pages with `poe2db fetch-classes`, run
  `poe2db remarks --ledger apps/quest-tracker/data/remark-ledger --check`,
  curate each key it names in its part's ledger file ("Quest data" › "The
  remark ledger"), append a `remark` signal for each new attachment to its
  step by hand, then `--apply` the rows and `--check` again until it
  reports no finding. The Duelist's and the Shadow's rows come from the
  game's tables instead: re-extract the character tables from the new
  client, run `classlines control` (it must still reproduce at least 246 of
  the eight classes' rows; fewer means the tables' layout moved), redraft
  the two classes' rows with `classlines remarks` and replace them, with
  the new client version in their `source`. A patch that adds a class or an
  ascendancy means refetching poe2db's Ascendancy page and updating the
  `classes` table (`classlines classes --data` compares it with the game's).
- **The client logs permanent rewards again** (a `has received` line on a
  1.0 or later client): the fourteen reward quests' 1.0 workarounds can go
  back to their reward signals ("How detection works" › "Rewards the 1.0
  client no longer logs").
- **poe2db changes its page structure**: `extract` fails loudly naming the
  slug; fix the extractor and its synthetic fixture under
  `tests/fixtures/quest_tracker/poe2db/`.
- **`qt-screen` or `qt-capture` changes** (a type, a call's shape, the
  capture, the OCR or a dependency): both are built into the crafting
  helper by path, unchanged (`apps/crafting-helper/crates/ch-watch` takes
  `qt-screen`, and `qt-capture` for its screenshot tests; the crafting
  helper's glue takes both). Run its `ch-watch` tests and their real-shot
  run, its `ch-app` `watch` and `overlay` tests and its guard
  (`tests.test_crafting_helper_guard`, which walks both crates), with
  `qt-capture`'s own tests and OCR self-test (`-- --include-ignored`), as
  the crafting helper's guide says
  ([`docs/crafting-helper/README.md`](../crafting-helper/README.md) §
  "Maintenance triggers"). Both are built into the expedition helper by path
  too, unchanged: its `eh-core` (the name match), `eh-watch` and `eh-app` take
  `qt-screen`, its glue takes both, and `eh-watch` takes `qt-capture` for its
  screenshot tests. Run its `eh-core`, `eh-watch` and `eh-app` tests, the
  `eh-watch` ones over the real shots too (`EH_SHOTS`, `-- --include-ignored`),
  and its guard (`tests.test_expedition_helper_guard`), as its guide says
  ([`docs/expedition-helper/README.md`](../expedition-helper/README.md) §
  "Maintenance triggers").
- **A Rust type behind `View` or `RowChange` changes**: regenerate the view
  fixtures, update `src/ipc.ts`, and update the brief if a frame, icon or
  status changes.
- **The brief's export contract changes** (icon ids, frame ids, token keys):
  update `theme/`, `qt-viewmodel` and the UI together.
- **A dependency is bumped**: keep `tauri`, its plugins, `@tauri-apps/api`
  and `@tauri-apps/cli` on the same minor line, refresh both lock files, and
  re-check the CSP and capabilities.
- **GitHub changes its API** (the "List releases" endpoint, its fields
  `tag_name`, `draft`, `prerelease` and `assets`, its headers or
  `api.github.com` itself), **its release-asset download** (the
  `/releases/download/` redirect, or its asset host,
  `release-assets.githubusercontent.com` today), **or the repository, the
  `quest-tracker-v` tag prefix, the asset names or the release flow
  changes**: update the shared `ep-net` (its hosts, paths, headers and
  redirect allowlist) and `ep-update` (the products and what counts as a
  release), `tests/test_quest_tracker_network.py` and
  `tests/test_app_updates_guard.py` together, and keep them in step with
  `tools/quest_tracker/release.py`'s `TAG_PREFIX` and `REPO_URL`
  ([`docs/app-updates.md`](../app-updates.md)).
- **The signing key changes** (rotated or lost): follow
  [`docs/app-updates.md`](../app-updates.md) § "Rotating the key"; copies
  built with the old key cannot install a release signed with the new one.
- **A Steam player reports where the log is** (or that it is not found),
  or Valve changes `steamapps\libraryfolders.vdf` or the registry values
  `SteamPath` / `InstallPath`: update `crates/qt-app/src/discover.rs`, the
  fixtures in `fixtures/steam/`, this guide and
  [`quest-tracker-research.md`](quest-tracker-research.md) § "Steam
  installs: where the log is", and turn each link a reading closes from
  "reported, not measured on a Steam install" into measured. A different
  layout is a follow-up change; reading Steam's app manifest for the
  game's folder is its first option.
- **A new display mode or Windows version** behaves differently over the
  game: record it under "Known limitations".

## Release notes

### 1.0.4

- **Quest Tracker speaks Russian.** Choose *Русский* under *Language* in
  either Settings window. The overlay, Settings, the tray menu, quest
  names, steps and rewards are translated, and quest links open PoE2DB's
  Russian page where one exists. English stays the default, and switching
  keeps your characters, manual ticks and log position. The translation is
  AI-assisted, checked against PoE2DB where it has the text. Contributed by
  [Monstrus69](https://github.com/Monstrus69).
- **A Russian game client is tracked.** Russian `Client.txt` lines
  (level-ups, deaths, passive points, party notices and NPC lines) are
  recognised with either display language. Some rewards, stat gains and
  losses among them, have no confirmed Russian log line yet, so their
  quests can need a manual tick.
- **The game's own objectives in Next up, in Russian.** With *Read the
  screen* on and Russian selected, the tracker reads the objective list on
  the right of the game's window and shows it as *Цели из игры*, with
  supply counts. Opening the current act's quests on the world map also
  marks the ones the game shows as finished. It needs Windows' Russian OCR
  pack, a 16:9 window and the overlay kept clear of that list. It runs on
  your machine; what is saved is quest progress, never a picture or the
  text read. Checked in the game on one Act 2 session at 2560x1440 so far.
- **Five quests that share a name across acts are listed**: The Trail of
  Corruption in Act 2 and A Call to Arms in Acts 2 to 5. The campaign is
  101 quests. The Well of Souls' two Abyss areas are recognised.
- **Known gap:** on a Russian client, Ominous Altars can stay open after
  the King in the Mists, because only one of the three lines that can end the
  fight has a confirmed Russian text. Tick it by hand if it does.

### 1.0.3

- **The tracker looks for a Steam install in every Steam library, on any
  drive**, with no log path to set. It reads where Steam is installed (two
  registry values, read-only), reads Steam's list of libraries
  (`steamapps\libraryfolders.vdf`) and looks for the game's `Client.txt` in
  each library beside the standalone folder. When more than one log
  exists it follows the one written to most recently, and the diagnostic
  log says which it chose and why (`log: discovery …`), including a
  registry value or a log it could not read, with the error. The Steam
  layout is reported, not measured on a Steam install: if your Steam log
  is not found, set the log path in Settings, and tell us where it is.
- **Setting or changing the log path in Settings applies at once**, with
  the game running: the tracker now shows your character at once, read
  back from the new log's existing history as the area already was,
  instead of waiting for the next level-up. Only who is playing is read,
  never the history's quest progress, and nothing of the old log's
  session carries over. A first run on an existing log does the same.
- **A relaunch shows your character too.** Quitting and restarting the
  tracker while you play reads the character back from the lines before
  the saved position, the same way, instead of showing nobody until the
  next level-up. An unnamed new character reopened from its record stays
  current.
- **A fresh character in The Riverbank is not shown as an earlier one.**
  When the newest session has only entered The Riverbank, a character that
  has progressed beyond it (by its stored progress, its stored level, or
  the level the log shows for the character it last names, or its own
  session in the log ending in another area) is never the one shown: the
  pinned character stays, or the one stored character still at The
  Riverbank's stage is shown, or no character until the first level-up
  names the new one.
- The Settings help under the Log file field now reads "Empty: found
  automatically, in the standalone folder and every Steam library. A
  change applies at once."

### 1.0.2

- **Acts 5 and 6 are tracked from a real 1.0 log.** Their areas and
  signals were measured on client 1.0.0 (2026-12-13). The main quests, the
  three dream quests, Dear Veronica, Pleasure and Pain, The Blighted and
  Restoring the Supply now finish on their own, on the line or the points
  that follow their end and never on entering a fight's area. Act 4's Siege
  of Oriath finishes on entering Oriath Harbour, so Act 5's side quests
  unlock; before, they stayed locked.
- **The five interlude quests are gone**, as they are from the game:
  Clearing the Way, Howling Winds and Recruit the Ezomytes, the Maraketh
  and the Vaal. The campaign is 96 quests. Progress saved for them is
  ignored.
- **Duelist and Shadow are recognised.** Their remarks are read like the
  other classes', from texts taken from the game's own tables; these have
  not yet been seen on screen.
- **Ascended characters.** After ascending, the game logs the ascendancy
  as the class (`Master at Arms`, `Titan`, `Lich`). The tracker has always
  kept such a character as one; the quest data now also records which
  class each ascendancy belongs to, and `quest-tracker-replay state`
  reports the base class.
- **Permanent rewards are no longer logged by the 1.0 client**, so the
  quests that finished on that line needed another way. Ominous Altars,
  Candlemass, Sisters of Garukhan, Tawhoa's, Tasalio's and Ngamahu's Test
  and Navali's Rest now finish on another signal (a boss's last line, a
  line of Hinekora's, a later line) and are marked "probably done"
  (inferred), which can show them done before the item is used. Beira of
  the Rotten Pack, Blackjaw, the Remnant and Tribal Vengeance finish when
  *Read the screen* sees the boss's bar go; with it off, tick them. Walking
  away from one of those bosses can finish its quest early ("Unmark done"
  undoes it). The Slithering Dead and Tribal Medicine finish when *Read
  the screen* sees the QUEST COMPLETE banner in Servi's or Kaimana's
  window; with it off, tick them. Ancient Vows waits for your tick.
- Three Act 5 rewards the data showed split or with a development marker
  are corrected (Pleasure and Pain, The Blighted, No Rest for the
  Blighted).

### 1.0.1

- Quest data refreshed for Path of Exile 2's 1.0 release (poe2db fetched
  2026-12-11, client 1.0.0): the campaign is now Acts 1 to 6 (101 quests over
  102 areas), the new Acts 5 and 6 (`G5_*`, `G6_*`) are added, and the
  interludes (the old Act 6, `P1_*`/`P2_*`/`P3_*`) are removed. Act 7's three
  optional league ritual quests are excluded. Eleven of the new acts' quests
  now partially detect: their unlock and done gates are read statically from
  the game's balance tables (2026-12-11) — not measured in a live log — so they
  unlock and finish on area entry with a "probably done" mark; the rest are
  ticked by hand. Nothing is claimed the data cannot prove, and the Shadow and
  Duelist kill remarks stay unrecorded rather than guessed. The remark ledger gained the `act5`/`act6`
  parts (empty for now) and dropped `interludes`: the act 5 and 6 boss kill
  lines remain on the class pages under the old interlude tags
  (`_i1_`/`_p1_`/`_i2_`/`_p2_`/`_i3_`/`_p3_`), so they were dropped with the
  removed part rather than re-mapped to act 5/6, pending re-measurement. The
  `remarks` table was re-derived from the 1.0 class pages (their Text Audio
  row shape changed; the extractor now reads the key from before the class
  name and skips the leading intro row).

### 1.0.0

- The Exile theme now uses the finished steel/masonry kit: a neutral steel
  nine-slice frame (48 px corners, the same size on screen at every scale)
  that reaches the window's edge in the overlay and the Settings window,
  with no transparent margin, around a charcoal masonry well, a neutral grey palette with
  gold kept for the title bar, quest titles and worth headings, and the kit's
  six diamond status marks (in progress, available, locked, done, skipped,
  unknown) in rows and quest detail. Buttons, toggles, selects, sliders,
  checkboxes, text fields, scrollbars and focus rings in the overlay and the
  Settings window follow the kit. Claude keeps its look and its status icons;
  status names and meanings are unchanged.
- Corner-safe scrolling: the compact title bar and the footer sit between the
  frame's corner knots and only the quest list scrolls, inside the rails, so
  no text, mark or control slides under the frame's corners at any scroll
  position. When the window is small, the scale large or the text enlarged,
  the whole content scrolls instead, in a well that stays clear of the knots.
  The edit drag strip stays fixed and reachable, and the eight resize
  handles lie along the window's outer edge.
- Readable at every scale: text no longer shrinks below 14 px on screen for
  quest names and titles, 13 px for objectives, tips and detail text, and
  12 px for everything else, whatever the scale setting; the caps face is
  kept to 13 px and up; every text run keeps at least 4.5:1 contrast over the
  masonry well.
- Status diamonds: the in-progress and done colours fill only the inside of
  the diamond, inside its steel ring, with a gap of the well between them.
- No scrollbar in play: play is click-through, so its scrollbar is hidden
  there (the list still scrolls to follow the game); edit and Settings keep
  the kit's scrollbar.
- Next up sections: in Exile, Worth it, Optional and Not worth it each read as
  one section, under a gold heading led by that group's worth icon. The kit's
  diamond divider now separates the sections, and quests inside one section
  are separated only by a fine steel line, so no divider sits right above a
  heading. That line is inset: it starts under the quest name, after the
  status diamond, and stops at the row's right padding, so only the section
  break runs the full width. Claude's Next up and the All view's act
  sections are unchanged.
- Character/class/level, worth headings and reward labels remain visible in
  play; the footer shows the configured hotkey.
- Switching play/edit or opening Settings keeps the selected Exile/Claude
  theme. Mode changes controls and click-through behavior, not materials.
- Theme in overlay Settings and ordinary Settings Appearance selects Exile or
  the previous Claude UI, persists, and updates both windows without changing
  quest behavior, other preferences or saved bounds. All22 existing feature
  groups remain; new-store native size is364×384, existing saved size wins.
- No game-setting, native quest-list, detection or updater behavior change.

### 0.2.0

- A build from source is now `Quest Tracker.exe` (in
  `apps/quest-tracker/target/release/`). The release download is still
  `quest-tracker.exe`, the same program; renaming it to
  `Quest Tracker.exe` is fine. An in-app update keeps the installed file's
  own name, whichever it is, so 0.1.x installs update to 0.2.0 as before.
- Acts 1 to 3 gained find-it tips on 15 steps, paraphrased in our own
  words from the Visual Cue notes of the community Path of Exile 2
  leveling guides (domistae's poe2-leveling pages for Acts 1 to 3,
  credited by URL in the quest data, fetched 2026-10-30). They are on The
  Mysterious Shade, Finding the Forge, Ominous Altars, The Trail of
  Corruption, The Crowbell, A Crown of Stone, Ascent to Power, The Well of
  Souls and Legacy of the Vaal, and two replace earlier tips (below).
- The Crowbell gained a "Find The Crowbell" step, with a tip, after
  "Reach Hunting Grounds". No quest or NPC line naming The Crowbell was
  observed in the one log checked (2026-10-30), so the step is ticked by
  hand; the quest is still done on the passive points line in Hunting
  Grounds, and its statuses on a replay are unchanged.
- Secrets in the Dark: the tips on "Search the Grelwood" (now: follow the
  faintly glowing roots to the Tree of Souls) and "Find the Red Vale" (now:
  follow the river upstream to the Red Vale entrance) were replaced.
- The Mysterious Shade: "Find the Grim Tangle" and "Travel to the Grim
  Tangle" share one tip (mushroom clusters mark the way in), shown on
  whichever of the two you have not ticked yet.

### 0.1.3

- With *Read the screen* on, the character's remark on first seeing the
  Tree of Souls ticks Secrets in the Dark's "Search the Grelwood", for
  every playable class, so the row shows "Ask Una for help" at once.
  Before, nothing on the screen was read in the Grelwood, and the step
  waited for Una's first line there, which only comes once you summon her
  at the tree.
- With *Read the screen* on, the character's remarks at other quest
  moments tick their steps too, for each class whose remark poe2db's class
  pages give: 26 remarks on 24 steps, the tree's among them. They include
  picking up Una's lute, entering the Ardura Caravan, finding the
  Ziggurat, the second of the two generators, the Mastodon Tusks
  and the Verisium Ingots, and the deaths of nine bosses no remark ticked
  before (The King in the Mists, Mektul, Torvian, Krutog, The Prisoner,
  Heldra and Isolde, Azmadi, Stormgore and Oswin). Every campaign remark
  on the eight class pages was looked at, act by act; the ones not tied to
  a step, and the classes with no usable line, are in Known limitations.
- Two new find-it tips in Secrets in the Dark: "Find the Red Vale" says to
  follow the river up, and "Return to the Grelwood" says to follow the
  mushrooms to the Grim Tangle, where more of them means you are closer.
- Seen live once: on a new Ranger, the remark at the Tree of Souls ticked
  "Search the Grelwood" before Una was summoned, and her line did not
  tick it again. For the other classes and moments, the matching of their
  texts is tested; that the game plays them there is read from poe2db,
  not seen live (Known limitations, "Read the screen: remarks at quest
  moments").

### 0.1.2

- A newer version installs in the app: the Settings window's *Install X
  and restart* downloads it, checks its signature against the key built
  into the app, replaces the running exe and restarts, with the download's
  progress and *Cancel*. A failure says why, with *Try again*, and leaves
  the app as it was. The *Open the release page* button is gone, and the
  tray's *Update available: X* now opens the Settings window.
- *Automatically check for updates* stays off by default, and only
  checks: nothing is downloaded until you press the button.
- Each release now carries `quest-tracker.exe.minisig`, the exe's
  signature.

### 0.1.1

- Hiding under game panels is always on: in play mode the overlay hides
  while the inventory, the passive tree, the stash or another of the seven
  game panels is open under it, and shows again once it closes. Its
  *Hide under game panels* toggle is gone from Settings, and a 0.1.0
  settings file that turned it off no longer does.
- Scale zooms the panel's contents and never resizes the window. In edit
  mode the window resizes by dragging the panel's edges and corners, like
  any Windows window, down to 320 by 240; the size you give it is kept
  across restarts (`"width"` and `"height"` in `settings.json`'s
  `"window"`). In play mode the window cannot be resized and stays
  click-through.
- The click-through toggle is gone from Settings. Play mode is still
  click-through, and edit mode still takes clicks.
- Leaving edit mode shows the quest list: Settings, the character picker
  and a quest's detail close on the way back to play mode.
- "Slay the Bloated Miller" ticks at his death instead of 10 to 20 s later
  on Mortimer's line: on the character's first level-up, to 2 in The
  Riverbank, with or without *Read the screen*, and, with it on, also on
  his boss bar going or the character's kill remark (not yet seen live,
  below), for every playable class. Mortimer's line still ticks it when none of those came. With
  *Read the screen* on, walking away from the living Miller can tick it
  early, as for the other bosses with a bar.
- With *Read the screen* on, the character's kill remark ticks the slaying
  step of Blackjaw, Lythara and sixteen more bosses (The Rust King,
  Asinia, Draven, the Executioner, Geonor, Kabala, Iktab, Ignagduk, the
  Queen of Filth, Ketzuli, Viper Napuatzi, Diamora, Yama, Captain Hartlin,
  Thane Wulfric and Zolin), for each class whose remark poe2db's class
  pages give. The bosses and classes with no established remark are in
  Known limitations.
- The kill-remark route is not yet seen live: no boss's remark has ticked
  a step in a live session. The texts are poe2db's, checked against the
  screen for the Warrior's Miller remark only, in a replay of Live 8's
  capture (Known limitations, "Read the screen: kill remarks").

### 0.1.0 (first version)

- The overlay, `quest-tracker.exe`: a transparent, always-on-top Tauri
  window with play (click-through) and edit modes, toggled by
  `Ctrl+Alt+Q`; *Next up* and *All* views; quest detail with steps,
  rewards, worth reason and the poe2db link; character picker with confirm
  and pin; settings for opacity, scale, filters, log path and hotkey.
- In play mode the overlay is shown only while the game's window or its
  own is in front, and hidden over any other program (`visibility:`
  lines in the diagnostic log); edit mode always shows it. It stays shown
  until it has read the game's process id from a log line. An id read only
  from an older part of the log hides it for at most 10 s unless the game
  confirms it, so a wrong log (an old standalone `Client.txt`, or a wrong
  log path) leaves the overlay shown over every window instead of hidden
  over the game.
- In play mode the overlay stays hidden from the game's start until a
  character is in an area (the session's first area line), so it does not
  cover the login and character-select screens; edit mode still shows it.
- A tray icon (the app's icon, tooltip "Quest Tracker") with *Check for
  updates*, *Settings* and *Quit Quest Tracker*, which closes the overlay
  cleanly even while play mode has it hidden; closing the overlay's
  window quits the same way. Each writes a `quit:` line, then progress is
  saved and the tracker stops.
- *Check for updates*: the tray's entry, or *Check now* in a new Settings
  window opened from the tray, asks GitHub's API once whether a newer
  Quest Tracker release is published, and announces one in the window and
  the tray (*Update available: X*), with a way to open its release page in
  your browser. Nothing is downloaded or installed. *Automatically check
  for updates* in that window, off by default, checks at launch and once a
  day. With it off and no check clicked, the app's own code makes no
  network request (WebView2, Microsoft's runtime that draws its windows,
  connects on its own: see Known limitations).
  The window also carries the line "Created by ST4H".
- In edit mode the window moves by dragging the panel's header, and the
  position is kept; there is no dock side.
- When a quest becomes available, is started, has a step done or is done
  while you play, its own row changes in place: it is highlighted in its
  new status colour for about 2.5 s, the completed step fades out, then
  the next step fades in from low opacity with a small upward move (about
  150 ms and 220 ms). When the step done is the quest's last one and the
  quest is not done yet, the completed step fades out and no next step
  comes in. A second change restarts it; a row that is not on
  screen does not play it, and the collapsed badge is highlighted the same
  way. With reduced motion (Windows' animation effects off) the step
  change is instant and the highlight still shows. Every change is
  announced to a screen reader in one sentence naming the quest and what
  changed.
- Settings: opacity from 0 to 1 (at 0 only the panel's background goes;
  text, icons, the border and the edit accent stay opaque), scale as an
  Auto switch plus a slider for a fixed factor from 0.75x to 2x, both
  applied while dragged, not only on release; "Show skipped quests", which
  shows skipped quests even with "Only worth-it" on, in Next up as well as
  All; and "Only worth-it quests". Settings files from before load as they
  were: their `1`, `1.33` or `2` scale as that factor, and their dock side
  ignored.
- Skip works on any quest, one not picked up yet included, and on the
  quests of the unnamed "New character", whose overrides pass to the
  character it becomes. A skipped quest stays tracked: the log keeps moving
  it, its row shows the step it has reached, and Unskip shows it where its
  progress is.
- *Read the screen*, a setting off by default: with it on, the overlay
  copies up to three regions of the game's window (the boss bar's band,
  the lower-left list of voiced lines and the dialogue window), only while
  the game is in front and a step the screen can finish is open in the
  current area, and reads them with Windows' own OCR, in memory. Beira of
  the Rotten Pack's defeat step ticks when her bar goes (seen live);
  Blackjaw's and Lythara's are set up the same way by analogy, not yet
  seen. A Mercenary's "Defeat Blackjaw, the Remnant" also ticks on the
  character's kill remark (not yet seen on screen). "Take Renly's reward"
  ticks when the QUEST COMPLETE banner shows in his window. The passive tree or world map over the bar ticks
  nothing; neither does the overlay over a region, a missing English OCR,
  a window that is not 16:9, or the overlay when it cannot find its own
  window (reading then pauses, with the status line "Screen reading is
  paused: the overlay cannot find its own window."), and the status line
  says which. Nothing read is stored, logged or shown.
  `quest-tracker-replay screen` runs the same trackers over a kept
  capture.
- *Hide under game panels*, a setting off by default: with it on, play
  mode hides the overlay while one of seven game panels (the inventory,
  the passive tree, the shop on M, the options on O, the world map on U,
  the stash and a merchant's trade window) is open under it, and shows it
  again once the panel closes, by the colour of a few small patches of
  the game's window where the panel draws its frame. The Escape menu does
  not hide the overlay. It pauses, with a status line, on a window that
  is not 16:9 or when the overlay cannot find its own window, and never
  keeps the overlay hidden while paused. Nothing it copies is stored,
  logged or shown. Measured over a research capture and replayed;
  confirmed in the game on the inventory, the passive tree and the stash
  (Live 13). `quest-tracker-replay panels` measures the panels and runs
  the same test over a kept capture, and its `grab` and `probe` check the
  table on a raw copy.
- A find-it tip under a step: the owner's short "how to find it" hints,
  from a `tip` field in the quest data, shown under the step they help
  with in the row and the quest detail; five in this version, more added
  by hand.
- Play mode never takes focus from the game; edit mode takes keyboard
  focus, so the Settings fields accept typing. A shortcut that cannot be
  registered at launch leaves the overlay in edit mode, with the reason in
  the status line, instead of stuck in click-through play mode.
- The owner's design: Alegreya Sans bundled (no web font), 45° cut corners
  on the panel, buttons and badge, soft shadows inside the
  window's transparent margin, and the background-only opacity setting.
- Play mode: the character, class and level, and the view, with no
  control. Edit mode: the accent border, a teal-tinted header with an EDIT
  chip, the character name that opens the picker, a Next up / All switch,
  collapse and settings buttons, a visible hover outline on rows, and a
  footer line back to play mode.
- Quest rows on one line (status mark, name, manual-tick marker, short
  reward labels such as "Spirit" or "Passive · Cold res" with the game's
  full reward text on hover, worth star), the next step under an
  in-progress quest on the active band with a blue bar, finished rows
  compact and muted, skipped ones struck through. Each act's header shows
  how many of its quests are done; only an expanded act's header also
  shows how many are available, and a collapsed one keeps the mark alone.
  Next up groups its rows under "Worth it", "Optional" and "Not worth it".
- Quest detail with steps (empty box, in progress, done) whose leading mark
  is, in edit mode, the step's one tick-by-hand toggle, except on a step
  shown "probably done", which has none; reward chips, the
  worth reason, the poe2db link, and Mark done / Skip / Reset buttons;
  Reset's confirm shows a 3 s countdown. Settings as label-and-control
  rows with toggles and two sliders. Empty states with a glyph,
  the fix in edit mode, and the hotkey on a keycap in play mode. The
  collapsed badge shows the worth-it count in gold, or a warning when the
  log is in trouble.
- Scale Auto sizes the panel by the monitor: 1x, 1.33x from 1440 px of
  height, 2x from 2160, after Windows' own DPI scale. It is worked out at
  start after the window is placed, when the setting changes, and when the
  window moves to another monitor or its DPI scale changes (Command
  reference).
- Motion is limited to a row's transition, the Reset countdown bar and
  control transitions, and stops under reduced motion
  (`prefers-reduced-motion: reduce`); a row's highlight is colour only and
  stays.
- Progress per character from `Client.txt` alone (plus the screen, with
  *Read the screen* on), resumed across restarts
  from the saved log position, stored under `%LOCALAPPDATA%` (or
  `QUEST_TRACKER_DIR`); on start the current area is read back from the
  log before that position (How detection works).
- A new character is picked up when it enters The Riverbank, with no
  pick: once the 5 s relog window after the entry closes without a relog
  (at most about 7.5 s after the entry on a quiet log), Act 1 progress shows
  under "New character", and its first level-up names it and stores it. A
  pinned character's pin passes to the new one then, not at the entry. A
  named character's relog into The Riverbank is told apart by the seed of
  its Riverbank instance, at the entry, or when the client's character
  build line names a stored character within that window: that character
  and its pin are kept, nothing else changes, and "New character" never
  shows (Known limitations says when it is not told apart). Events held
  from before its entry (another character's, never named this session)
  are dropped and counted, never given to it, so a new character no longer
  starts with an earlier character's Act 2 progress.
- The diagnostic log `overlay.log` never names a character: it writes
  `character #<token>`, a token that changes every run.
- The unnamed new character is saved in `new-character.json`: a relaunch
  of the overlay mid-session shows it again with its rows, a game restart
  parks it (and gives a released pin back), and a later entry to the same
  Riverbank instance resumes it. Events of a new character that another
  one replaced are counted apart from those that came before any
  character, in the status line and the replay summary.
- A quest or step shown done because of a later signal, not its own,
  carries a "probably done" mark (a dashed ring beside the done mark) with
  a tooltip and the same words as accessible text; it is not a control,
  and such a step cannot be ticked by hand.
- Secrets in the Dark shows in progress from Clearfell (a start inferred
  from Reaching Clearfell). Summoning Una in the Grelwood ends "Search the
  Grelwood", her wait line after the talk ends "Ask Una for help", so "Find
  the Red Vale" shows after the talk, not at the summon; her later line
  ends "Use the Rune Spikes". Her Grim Tangle line completes The
  Mysterious Shade's "Speak to Una about the roots", which no longer shows
  in progress on the way through the Grelwood.
- Treacherous Ground shows from Clearfell Encampment, where Renly gives it,
  not only from Clearfell.
- Signals tied to an area that arrive while the area is unknown are
  refused, logged per quest and counted in the status line; only quests
  that could still change for that character count.
- Quest data for 87 campaign quests, Acts 1 to 6, from poe2db.tw (fetched
  2026-10-25), with signals measured against a real log of client 4.5.3:
  32 detected automatically, 42 partly, 13 by manual tick. Talk steps the
  log cannot show are completed by the next signal the game can only
  produce after them where the order is supported, and otherwise stay a
  tick. Beira of the Rotten Pack's steps are find her (her lines), defeat
  her (ticked by hand, or by her bar going with *Read the screen* on: no
  log line marks the defeat as far as measured)
  and "Use the item it dropped", since her reward came when that item was
  used; the reward finishes the quest in any area. Blackjaw, the Remnant
  and Lythara, the Wayward Spear get the same find and defeat steps and end
  with "Use any item left after the fight", a hint, since that they work
  the same way is inferred, not observed.
- Slay the Bloated Miller ticks after his death, on Mortimer's "Well done!
  Please come inside." in The Riverbank, not on the Miller's first line:
  before, the row showed "Enter town" while he was still alive (two live
  sessions). Where Mortimer's line does not come, entering Clearfell
  Encampment still completes the step.
- `quest-tracker-replay` (`events`, `state`, `import`, `scan`, `screen`, `panels`; the summary
  counts held events, the two kinds of dropped event and refused signals,
  and decides a relog window still open at the end of the log as the
  overlay would) and the developer-only `py -3 -m
  tools.quest_tracker.poe2db` (`fetch`, `fetch-classes`, `extract`,
  `remarks`, `coverage`).
  `npm run release` builds both `quest-tracker.exe` and
  `quest-tracker-replay.exe`.
