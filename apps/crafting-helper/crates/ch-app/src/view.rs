//! The views the windows render (Context "The IPC contract"): [`View`],
//! which the `ch:view` event carries to the `main` and `overlay` windows and
//! the `get_view` command returns, and [`SettingsView`], which the
//! `ch:app-settings` event carries to the `settings` window and its commands
//! return. `src/ipc.ts` mirrors these types field for field, and the
//! fixtures under `fixtures/` hold one serialised view per state the page
//! tests render (`fixtures_are_current`).
//!
//! The main view carries the craft window's part, [`CraftView`], always
//! present, in one of four modes ([`CraftMode`]); `crate::craft` builds it.
//! It also carries the trade panel's part, [`TradeView`], always present,
//! closed unless its selection says open; `crate::trade` builds it. With
//! *Show average cost* on, and prices asked for at this open, it carries
//! where the prices are from or why there are none ([`PricesView`],
//! `crate::prices`); otherwise the field is absent, not empty.
//!
//! Since 1.0.2 two more fields are absent, not empty, when there is nothing
//! to show, so a view without them serialises as before: the planning
//! preview's fracture offer ([`FractureOfferView`]), when the plan holds a
//! route that begins with the Fracturing Orb, and the guide's better-route
//! proposal ([`RouteProposalView`]), after an outcome that gained a target
//! its step did not plan on, with a better alternative to finishing the
//! route.
//!
//! Every type of the main view denies unknown fields, so a field either
//! side adds, drops or renames fails the fixture test. [`SettingsView`]
//! flattens `ep-update`'s [`AppSettingsView`] in, which serde cannot combine
//! with denying unknown fields; the fixture test compares its JSON instead.

use ep_update::AppSettingsView;
use serde::{Deserialize, Serialize};

pub use crate::trade::{
    StartStrength, TradeBaseView, TradeModView, TradePickChoice, TradeSearchFor, TradeSelection,
    TradeUnsearchableView, TradeView, TradeWeightSource,
};

/// Where a grab's text came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrabSource {
    /// The app's global hotkey read the clipboard once.
    Shortcut,
    /// A paste into the main window; no clipboard was read.
    Paste,
}

/// The last item text grabbed, kept in memory only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrabView {
    /// The text, normalised: LF line breaks, no trailing blank lines.
    pub text: String,
    pub line_count: usize,
    pub source: GrabSource,
    /// The first line starts like the game's copied item text.
    pub looks_like_item: bool,
}

/// Whether the status line reports or warns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    Info,
    Error,
}

/// One status line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusLine {
    pub kind: StatusKind,
    pub text: String,
}

impl StatusLine {
    pub fn info(text: impl Into<String>) -> StatusLine {
        StatusLine {
            kind: StatusKind::Info,
            text: text.into(),
        }
    }

    pub fn error(text: impl Into<String>) -> StatusLine {
        StatusLine {
            kind: StatusKind::Error,
            text: text.into(),
        }
    }
}

/// The look every window draws (`theme` in the settings): Exile, the
/// steel/masonry style, by default, or Claude, the app's earlier look. A
/// saved value is read leniently, as the quest tracker reads its own: any
/// value but `"claude"` (a missing key, `null`, a number, an unknown name)
/// is Exile. A patch is read strictly by [`crate::settings::read_patch`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Exile,
    Claude,
}

impl Theme {
    /// Its name as the settings and the views write it (`exile`).
    pub fn name(self) -> &'static str {
        match self {
            Theme::Exile => "exile",
            Theme::Claude => "claude",
        }
    }

    /// The theme `name` names exactly, or `None`.
    pub fn from_name(name: &str) -> Option<Theme> {
        match name {
            "exile" => Some(Theme::Exile),
            "claude" => Some(Theme::Claude),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Theme {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Theme, D::Error> {
        Ok(match serde_json::Value::deserialize(d)?.as_str() {
            Some("claude") => Theme::Claude,
            _ => Theme::Exile,
        })
    }
}

/// Where the overlay sits inside the game's client area: an edge's middle
/// or a corner (`overlay_position` in the settings, `top-center` by
/// default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    TopLeft,
    #[default]
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl OverlayPosition {
    /// Every position, in the order Settings offers them.
    pub const ALL: [OverlayPosition; 6] = [
        OverlayPosition::TopLeft,
        OverlayPosition::TopCenter,
        OverlayPosition::TopRight,
        OverlayPosition::BottomLeft,
        OverlayPosition::BottomCenter,
        OverlayPosition::BottomRight,
    ];

    /// Its name as the settings and the view write it (`top-center`).
    pub fn name(self) -> &'static str {
        match self {
            OverlayPosition::TopLeft => "top-left",
            OverlayPosition::TopCenter => "top-center",
            OverlayPosition::TopRight => "top-right",
            OverlayPosition::BottomLeft => "bottom-left",
            OverlayPosition::BottomCenter => "bottom-center",
            OverlayPosition::BottomRight => "bottom-right",
        }
    }

    /// The position `name` names exactly, or `None`.
    pub fn from_name(name: &str) -> Option<OverlayPosition> {
        OverlayPosition::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// The overlay window's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayView {
    /// True only while a craft is guiding and the game's window is in
    /// front.
    pub visible: bool,
    /// Where it sits, so the page anchors its panel to that edge.
    pub position: OverlayPosition,
    /// What it shows: present exactly while a craft is guiding, shown or
    /// not.
    pub guide: Option<OverlayGuide>,
}

/// The overlay's content: the guide's current step, where a hit and a miss
/// go and the last outcome (the copy is Rust's; the labels are the page's).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayGuide {
    pub status: GuideStatusView,
    pub route_name: String,
    /// The current step's place in the route, from 1, while active or
    /// stuck.
    pub step_number: Option<usize>,
    /// Which try of that step this is, from 1.
    pub try_number: Option<u32>,
    /// The step's instruction; with replan and done, what to do instead.
    pub instruction: String,
    /// The currency's name, then each omen's, while active; a slam's
    /// catalysts before both.
    pub uses: Vec<String>,
    /// The odds in short, while active: the guiding view's step's percent
    /// or word, with its average tries after it and its risk's short form
    /// before it (`~12%, on average 8.3 tries`, `takes a target 1 in 3;
    /// ~33%`; `crate::craft::overlay_odds`). The detail stays in the
    /// craft window.
    pub odds: Option<String>,
    /// Why it is stuck or must be planned again: the first reason.
    pub why: Option<String>,
    /// `On a hit: …`, while active or stuck.
    pub on_hit: Option<String>,
    /// `On a miss: …`, while active or stuck.
    pub on_miss: Option<String>,
    /// The odds row asks for the warning colour: the step may take a target
    /// (its odds lead with `takes a target <h> in <n>; `).
    pub odds_warning: bool,
    /// The last observed change; `None` before the first.
    pub last: Option<HistoryEntry>,
    /// The screen watch's line, the guiding view's own; `None` with replan
    /// and done.
    pub watch: Option<WatchLineView>,
}

/// The screen watch's line (Rust's copy, `ui-design.md` § "The screen
/// watch's line"): what the watch sees and what to do. The guiding card and
/// the overlay's Screen row show the same one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchLineView {
    pub text: String,
    /// It asks the player to do something: the warning colour.
    pub warning: bool,
}

/// Everything the main window and the overlay show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// The look the main window and the overlay draw.
    pub theme: Theme,
    /// The global hotkey registered now (or wanted, when it was refused).
    pub hotkey: String,
    /// The last grab; `None` until one passes.
    pub grab: Option<GrabView>,
    pub status: Option<StatusLine>,
    pub overlay: OverlayView,
    /// The newer version a check found this run (`1.3.0`), which the
    /// header's *Settings* button names; `None` while none is known.
    pub update_available: Option<String>,
    /// The craft window: always present, in one of four modes.
    pub craft: CraftView,
    /// The *Find a base on trade* panel ([`crate::trade`]): always present;
    /// its selection says whether it is open.
    pub trade: TradeView,
    /// Where the prices are from, or why there are none: only with *Show
    /// average cost* on and a price request made at this open; absent (not
    /// `null`) otherwise, so a view with nothing of cost to show carries no
    /// field of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prices: Option<PricesView>,
}

/// Where this open's prices stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PricesState {
    /// The request is out.
    Asking,
    /// The hour's prices are read.
    Ready,
    /// The league had no trades in the hour: nothing has a price.
    NoTrades,
    /// No prices: the request failed or was refused, or was not sent.
    None,
}

/// The prices' line beside the costs, in the design's words (Rust's): the
/// stamp `Prices: <league>, the hour to <hh>:00 UTC, <date>.`, with
/// `(prices from <old league>; the next open asks for <new league>)` after a
/// league change; `No prices: <reason>. They are asked for again the next
/// time the helper opens.`; or, while asking, which hour is asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PricesView {
    pub state: PricesState,
    /// The line the page shows.
    pub line: String,
    /// The league the prices are for; `None` when no answer was read (a
    /// failure's line names no league).
    pub league: Option<String>,
    /// The hour asked for (the unix time it starts at); `None` when no
    /// request was sent.
    pub hour: Option<u64>,
    /// The Settings league is not the one the prices are for: they are the
    /// old league's until the next open.
    pub league_changed: bool,
    /// How many catalogue items have a price.
    pub priced: u32,
}

// ---------------------------------------------------------------------------
// The craft window (built by `crate::craft`).

/// Which part of the craft window shows. The page picks its layout from
/// this alone and never infers it from the other fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CraftMode {
    /// Nothing grabbed yet.
    None,
    /// The last grab is not an item the engine plans for.
    Refused,
    /// An item, its targets and the route preview.
    Planning,
    /// A route started: the current step and the history.
    Guiding,
}

/// The craft part of the main view. Exactly the part its mode names is
/// present: `refusal` in refused, `planning` in planning, `guiding` in
/// guiding, none in none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftView {
    pub mode: CraftMode,
    /// Why the last grab cannot be planned, in words.
    pub refusal: Option<String>,
    pub planning: Option<PlanningView>,
    pub guiding: Option<GuidingView>,
    /// *Plan without an item*: what its picker offers and holds; `None`
    /// while guiding, when `plan_base` is refused.
    pub plan_base: Option<PlanBaseView>,
}

/// The picker of *Plan without an item* (`plan_base`): a class, one of its
/// base types and an item level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanBaseView {
    /// Every item class, as the game writes it, in the data's order.
    pub classes: Vec<String>,
    /// The chosen class's base types, each name once; empty with no class.
    pub bases: Vec<String>,
    /// The chosen class; `None` until one is chosen and after an item is
    /// grabbed.
    pub class: Option<String>,
    /// The base type last planned, while its class is the chosen one.
    pub base: Option<String>,
    /// The item level chosen, or the default.
    pub item_level: u32,
    /// The level at which every tier can roll: the highest in the data.
    pub default_item_level: u32,
}

/// What the planning view says of an item nobody holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImaginaryView {
    /// That nobody holds it, and that its routes start from a white item.
    pub routes_note: String,
    /// Why *Start crafting* is off.
    pub start_off: String,
}

/// A modifier's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModSide {
    Prefix,
    Suffix,
}

/// The parsed item, as the craft window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftItemView {
    /// A rare item's name; `None` for a normal or magic one.
    pub name: Option<String>,
    pub base_type: Option<String>,
    /// The item class as the game writes it (`Rings`).
    pub class: String,
    /// `Normal`, `Magic` or `Rare`.
    pub rarity: String,
    pub item_level: Option<u32>,
    /// Each explicit (prefix or suffix) modifier, in text order.
    pub modifiers: Vec<ItemModView>,
}

/// One explicit modifier of the item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemModView {
    pub side: ModSide,
    /// Its lines as the item text shows them.
    pub lines: Vec<String>,
    /// The data's tier (1 is the best); `None` when the data has none.
    pub tier: Option<u32>,
    pub fractured: bool,
    pub desecrated: bool,
    pub unrevealed: bool,
    /// It is a chosen target at its floor or better.
    pub meets_target: bool,
    /// Since 1.0.5, what a Forgemark or Bloodmark is. Absent (not `null`) on
    /// every other modifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<BenchMarkView>,
}

/// A Forgemark or Bloodmark on the item (1.0.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BenchMarkView {
    /// `Forgemark`, by its grade (`Greater Forgemark`, `Perfect Forgemark`,
    /// `Upgrading Forgemark`), or `Bloodmark`.
    pub name: String,
    /// What the Forgemaster's Bench does with it.
    pub text: String,
}

/// One option of a target's floor select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorOption {
    /// What `set_targets` sends: `None` for "as high as possible", which the
    /// app plans as a flexible floor (`ch_engine::Target::flexible`).
    pub floor: Option<u32>,
    /// `As high as possible (T<best>)`, `As high as possible (T<best>,
    /// T<floor> accepted)` when a guaranteed currency (an essence, alloy or
    /// liquid emotion) lowers the flexible floor to T<floor>, or `At least
    /// T<n>`.
    pub label: String,
}

/// A modifier the item's base can roll at its item level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetChoice {
    /// The data modifier id `set_targets` sends.
    pub mod_id: String,
    pub side: ModSide,
    /// Its lines with each value as `#`, joined by ` / `.
    pub text: String,
    /// The best tier the item level reaches.
    pub best_tier: u32,
    /// The default first, then one per reachable tier, best first.
    pub floors: Vec<FloorOption>,
    /// `None` when it can be chosen; otherwise why not, the row's tooltip:
    /// `<Prefixes|Suffixes> full: <a> on the item + <b> chosen = <a+b> of
    /// <limit>`, or, for a second essence- or alloy-only modifier while one
    /// is chosen, that an item holds one crafted modifier. A chosen choice is
    /// never disabled.
    pub disabled: Option<String>,
    /// The essence (1.0.2) or alloy (1.0.7) that alone adds it (`Perfect
    /// Essence of Ice`, `Swift Alloy`), for a modifier in the `essence`
    /// group; `None` for every other.
    pub essence: Option<String>,
}

/// The target choices for the item's base, in groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetChoices {
    pub prefixes: Vec<TargetChoice>,
    pub suffixes: Vec<TargetChoice>,
    /// Modifiers only desecration places, either side.
    pub desecrated: Vec<TargetChoice>,
    /// Modifiers only an essence adds (a Perfect essence's own among them,
    /// 1.0.2) or only an alloy (1.0.7), either side, each naming its essence
    /// or alloy. A craft holds at most one: an item holds one crafted
    /// modifier.
    pub essence: Vec<TargetChoice>,
    /// Since 1.0.5, the class's Bloodforged modifiers, which only a Bloodmark
    /// gives, at the Forgemaster's Bench. Absent (not `null`) for a class
    /// that has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bloodforged: Option<BloodforgedChoices>,
}

/// The Bloodforged group of the target choices (1.0.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BloodforgedChoices {
    /// That each needs a Bloodmark, that forging is final, and that choosing
    /// one turns the last resort on.
    pub note: String,
    pub choices: Vec<BloodforgedChoiceView>,
}

/// A Bloodforged modifier of the item's class: one tier, so no floors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BloodforgedChoiceView {
    /// The data modifier id `set_targets` sends, with no floor.
    pub mod_id: String,
    pub side: ModSide,
    /// Its lines with each value as `#`, joined by ` / `.
    pub text: String,
    /// `odds unknown`: no source counts how often a Bloodmark becomes which.
    pub odds: String,
    /// `None` when it can be chosen, or is; otherwise why not, the row's
    /// tooltip: the engine's reason (the item level, a second one, a target
    /// of its family, a fractured modifier), or its side is full.
    pub disabled: Option<String>,
}

/// A chosen target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChosenTarget {
    pub mod_id: String,
    pub side: ModSide,
    /// In the desecrated group.
    pub desecrated: bool,
    /// In the essence group: the essence or alloy that alone adds it;
    /// `None` otherwise.
    pub essence: Option<String>,
    pub text: String,
    /// As chosen: `None` is "as high as possible".
    pub floor: Option<u32>,
    /// The floor in force: the chosen one; with none, the flexible floor
    /// (the best tier, or the tier a usable guaranteed currency adds).
    pub floor_in_force: u32,
    pub best_tier: u32,
    /// Since 1.0.5, on a Bloodforged target: `odds unknown`, where another
    /// target has its floor. It has one tier, so `floor` is `None` and both
    /// tiers are 1. Absent (not `null`) on every other target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds: Option<String>,
}

/// Where a blocked id of this craft comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockedFrom {
    /// The Settings list.
    Settings,
    /// Added for this craft only.
    Craft,
}

/// One id of the effective blocked list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftBlockedEntry {
    pub id: String,
    /// The English name.
    pub name: String,
    pub from: BlockedFrom,
}

/// The blocked list this craft plans with: the Settings list, plus this
/// craft's additions, minus this craft's exceptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftBlockedView {
    /// The effective list: the Settings ids first, then this craft's.
    pub blocked: Vec<CraftBlockedEntry>,
    /// The Settings ids allowed for this craft.
    pub allowed: Vec<crate::settings::CatalogueEntry>,
}

/// One step of a route, as the preview and the guide show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepLineView {
    /// The blueprint's step id.
    pub id: String,
    /// Its place in the route, from 1.
    pub number: usize,
    /// What to do: for a step that places one of the targets, composed from
    /// its data (the currency, its omens, the side and the target
    /// modifiers, `crate::craft::step_instruction`), and on an essence swap
    /// what its removal may take and the fractured modifiers it leaves; for
    /// a removal step, the
    /// currency and the modifier(s) it removes (a whittle-or-annul step as
    /// the app named it by the modifier levels); otherwise the blueprint's
    /// text.
    pub instruction: String,
    /// The texts of the target modifiers a hit of this step may place, as
    /// the planning list writes them; empty for a step that places none
    /// (a removal or a manual step). On a last-resort mark and on the forge
    /// after it, the target the forge is asked for.
    pub targets: Vec<String>,
    /// The currency's name, then each omen's, a slam's catalysts before both
    /// (they go on first); empty for a manual step.
    pub uses: Vec<String>,
    /// The odds in short (`crate::craft::odds_percent`): `~14%`, `~5.0%`,
    /// `under 1%`, `certain`, `no chance` or `odds unknown`; `None` for a
    /// manual step.
    pub odds: Option<String>,
    /// What the short form leaves out, for the page to open on demand
    /// (`crate::craft::odds_detail`): a known chance's basis (the weights it
    /// counts, their sources and dates, `an estimate`), or why the odds are
    /// unknown. `None` when `odds` is.
    pub odds_detail: Option<String>,
    /// Set when an earlier alternative was passed over (never on a step the
    /// app named by the modifier levels), or when a state-ordered step was
    /// taken in place of the last target's desecration, saying why; both
    /// joined by `; `, the desecration's first.
    pub fallback: Option<String>,
    /// On a state-ordered route's reveal followed by a same-side exalt
    /// (`ch_engine::Engine::blocker_advice`), which desecrated modifier to
    /// take if the target is not offered, what it keeps out of the exalt's
    /// pool and the exalt's chance of a target before and after
    /// (`crate::craft::blocker_line`); `None` on every other step.
    pub blocker: Option<String>,
    /// On a state-ordered essence's or alloy's swap that may take an unrevealed
    /// desecrated modifier (`ch_engine::Survival`): the chance it survives
    /// and what to do if it stays and if it goes
    /// (`crate::craft::survival_line`); `None` on every other step.
    pub survival: Option<String>,
    /// On a step the route repeats until it lands: `On average <n> tries.`
    /// (`crate::craft::tries_line`); `None` on a step taken once, a certain
    /// step, one with unknown odds and in a listed route.
    pub tries: Option<String>,
    /// On a removal or a swap that may take a target: `Takes a target <h>
    /// in <n>: <targets>.` and the route that keeps them, or why this point
    /// was chosen (`crate::craft::risk_line`); `None` on every other step.
    pub risk: Option<String>,
    /// A fact the step rests on that is a simulator reading, as a sentence
    /// with its label (`crate::craft::note_line`); `None` otherwise.
    pub note: Option<String>,
    /// On a swap inside an outcome of a split removal: `Reached on <p> of
    /// attempts.`; `None` on every other step.
    pub reach: Option<String>,
    /// A split removal's outcomes, in the engine's order, each with its
    /// line and the steps that follow it; empty on every other step, which
    /// is then never the last of a list it splits.
    pub outcomes: Vec<OutcomeView>,
    /// With *Show average cost* on and the hour's prices read, on a step
    /// whose expected uses the route worked out: `3 Chaos, 5 Exalted on
    /// average`, one carried amount, or, when it spends a currency with no
    /// price, `no price for <name>` instead of a number (`crate::craft::step_cost_line`). Absent
    /// (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Since 1.0.4, on a step whose removal may take a Forgemark or
    /// Bloodmark the item holds: the chance it does, with what it counts and
    /// its labels, and what follows (`crate::marks::mark_loss_line`). Absent
    /// (not `null`) on every other step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark_loss: Option<String>,
    /// Since 1.0.5, on a step that leaves a Forgemark or Bloodmark, of
    /// either kind: the engine's warning that the modifier is gone, what it
    /// becomes and that forging ends all marking. Absent (not `null`) on
    /// every other step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark_warning: Option<String>,
    /// Since 1.0.5, on a last-resort mark step: the chance it gambles on.
    /// Absent (not `null`) on every other step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resort: Option<LastResortStepView>,
    /// Since 1.0.4, on a forge step: that it is final, and what each
    /// Forgemark and Bloodmark on the item may become. Absent (not `null`)
    /// on every other step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forge: Option<ForgeStepView>,
}

/// What a last-resort mark step gambles on (1.0.5,
/// docs/models/crafting-slots-spec.md § "The last-resort mark").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastResortStepView {
    /// `~7.4% that the forge turns it into <target> at tier 3 or better.`,
    /// or `odds unknown whether …` (`crate::marks`).
    pub chance: String,
    /// What the chance counts and its labels, or why it is unknown, opened
    /// on demand (`crate::craft::odds_detail`).
    pub chance_detail: String,
    /// The engine's words for a miss: what came instead is fractured, and
    /// the craft has failed.
    pub miss: String,
}

/// What a forge step says beside its instruction (1.0.4,
/// docs/models/crafting-slots-spec.md § "Marks as recovery").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgeStepView {
    /// The engine's warning that forging is final.
    pub warning: String,
    /// One line per Forgemark or Bloodmark on the item, in the item's order
    /// (`crate::marks::forged_line`): `Bloodmark on a suffix (Bloodvial of
    /// Rithva): odds unknown: <reason>.`
    pub outcomes: Vec<String>,
}

/// One outcome of a split removal (`ui-design.md` § "A split removal").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutcomeView {
    /// `If <modifier> goes (<share>):`, `If <modifier> stays (<share>):`, or
    /// `Outcome <k> of <n> (<share>):` (`crate::craft::outcome_line`).
    pub text: String,
    /// The steps from the item this outcome leaves, numbered on from the
    /// split; the last may split again.
    pub steps: Vec<StepLineView>,
    /// Why the route cannot finish from this outcome; `steps` is then
    /// empty.
    pub rejected: Option<String>,
}

/// A notice in the route part: its words and whether they warn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeView {
    pub text: String,
    /// The warning colour (the text then starts with `!`).
    pub warning: bool,
}

/// The recommendation between the two Chaos reroll routes of an item with
/// no fractured modifier (`crate::craft::recommendation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendationView {
    /// The recommended route's number in the preview's `routes`; `None`
    /// with a number missing or a tie (the page's label is then "No
    /// recommendation").
    pub route: Option<usize>,
    /// Both routes' numbers and the assumption, or what is missing.
    pub text: String,
    /// With *Show average cost* on and a price for every currency of both
    /// routes: compared by cost per finished item, and `text` says so.
    /// Absent when compared by uses.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_cost: bool,
}

/// A route's average cost (`ui-design.md` § "Average cost";
/// `crate::craft::route_cost_view`), only with *Show average cost* on and
/// the hour's prices read. The stamp of the league and the hour they are
/// from is the view's [`PricesView`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteCostView {
    /// The headline in one line: `1 Divine, 3 Chaos, 15 Exalted per
    /// finished item`, one amount carried between the orbs
    /// (`ch_engine::cost::carried`; per finished item when the chance is
    /// known and below certain, `per attempt` otherwise), `at least …` for
    /// a partial total; or why there is no number (`No number: not counting
    /// …`, `No average cost: …`).
    pub text: String,
    /// `per finished item` or `per attempt`; `None` with no number.
    pub basis: Option<String>,
    /// The parts of the headline's one amount that are shown: Divine, Chaos
    /// and Exalted, in that order, none of them 0; empty with no number.
    pub amounts: Vec<CostAmountView>,
    /// The headline is a lower bound: something is left out.
    pub at_least: bool,
    /// The detail, opened on demand, one sentence each: whether the base
    /// price is counted, what a partial total leaves out (`Not counting <n>
    /// <name> (no price) and everything from step <k> (odds unknown).`), an
    /// orb the amount leaves out and why (`No <orb> amount: <why>.`), and
    /// the chance's label in brackets, in the chance's own words.
    pub detail: Vec<String>,
    /// The breakdown, opened on demand: each currency and omen the headline
    /// counts, by catalogue id, then the base when it is counted.
    pub breakdown: Vec<CostShareView>,
    /// Nothing left out, no unknown step.
    pub complete: bool,
    /// Part of the detail: `Thinly traded in the hour: <name> (<n>
    /// traded), …`, the priced items it counts with fewer than 10 traded;
    /// `None` with none.
    pub thin: Option<String>,
}

/// One part of a cost's carried amount.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostAmountView {
    /// `Divine`, `Chaos` or `Exalted`.
    pub unit: String,
    /// How many, a whole number (`1,240`); for a whole amount that rounds
    /// to nothing (below half an Exalted Orb), `less than 1` of `Exalted`, or
    /// `a fraction of 1` of a partial total, which `at_least` puts `at least`
    /// in front of.
    pub amount: String,
}

/// One line of a route cost's breakdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostShareView {
    /// The currency's or omen's English name, or `The base`.
    pub name: String,
    /// Its average uses on the headline's basis, in the tries' form;
    /// `None` for the base.
    pub uses: Option<String>,
    /// Its price: `<p> Exalted Orbs`.
    pub price: String,
    /// Its share of the headline: `<s> Exalted Orbs`.
    pub share: String,
}

/// The route the preview shows: what it targets and what to do, never the
/// blueprint's `notes` (the reasoning behind it); the page shows the chosen
/// targets (`PlanningView::targets`) above the steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteView {
    pub blueprint: String,
    pub name: String,
    /// Where the technique came from (attribution).
    pub source: String,
    pub steps: Vec<StepLineView>,
    /// The chance that the craft finishes, misses and loops counted, in
    /// short (`crate::craft::chance_short`): `~75%`, `certain`, `no chance`
    /// or `chance unknown`, as the route select writes it.
    pub chance: String,
    /// The Chance line's words (`crate::craft::chance_words`): `chance`,
    /// but for a certain route `always finishes` and why: `(misses are
    /// retried)`, `(a missed fracture still leaves room)`, both, or nothing
    /// when no step can miss its first try. A route whose miss can end the
    /// attempt is below certain: its percent, `over 99%` at the top.
    pub chance_words: String,
    /// What the short form leaves out, opened on demand
    /// (`crate::craft::chance_detail`): that misses and loops are counted
    /// and the weakest link's label with the weights' sources and dates, or
    /// the step that makes the chance unknown, why, and the partial uses.
    pub chance_detail: String,
    /// `On average per attempt: <n> <name>, …` over every currency and omen
    /// one attempt spends; `None` with the chance unknown or nothing spent.
    pub uses: Option<String>,
    /// With *Show average cost* on and the hour's prices read: the route's
    /// average cost. Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<RouteCostView>,
}

/// An applicable route, for the route select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteChoice {
    /// The route's number, from 1: its place in the engine's order, the
    /// same whichever route is previewed.
    pub number: usize,
    pub blueprint: String,
    pub name: String,
    /// The route's chance in short: `~34%`, `certain` or `chance unknown`.
    pub chance: String,
    /// The reroll recommendation names this route.
    pub recommended: bool,
}

/// A blueprint that does not apply, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RejectedLine {
    pub blueprint: String,
    pub name: String,
    /// The rejection in words.
    pub reason: String,
}

/// The route preview: a route and the other applicable ones, or, with no
/// route, every blueprint's rejection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewView {
    pub route: Option<RouteView>,
    /// The previewed route's number in `routes`.
    pub route_number: Option<usize>,
    /// Every applicable route, the previewed one included, in the engine's
    /// order.
    pub routes: Vec<RouteChoice>,
    /// The applicable routes other than the previewed one, in the engine's
    /// order, each with its number in `routes`.
    pub other_routes: Vec<RouteChoice>,
    /// Filled only when there is no route.
    pub rejected: Vec<RejectedLine>,
    /// With no route, the one target floor that, lowered to the tier a
    /// currency guarantees, lets a route exist; `None` otherwise.
    pub relaxation: Option<RelaxationView>,
    /// With a fractured modifier on the item that is not a target: which
    /// side's slot it holds for good and whether the targets still fit
    /// (`crate::craft::fractured_notice`), with a route or without.
    pub fractured: Option<NoticeView>,
    /// With both Chaos reroll routes of an unfractured item offered.
    pub recommendation: Option<RecommendationView>,
    /// With a route and no fractured modifier on the item: what the same
    /// targets would take from a base with one target already fractured
    /// (`crate::craft::fractured_base_view`); `None` otherwise.
    pub fractured_base: Option<FracturedBaseView>,
    /// Since 1.0.2: when the engine's plan holds a route whose first step is
    /// the Fracturing Orb, the orb on this item as a gamble
    /// (`crate::craft::fracture_offer_view`). Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fracture_offer: Option<FractureOfferView>,
}

/// The fracture offer (1.0.2): a Fracturing Orb on the item in hand, read as
/// a gamble. Every word is Rust's; the page decides nothing about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FractureOfferView {
    /// The chance the orb fractures a target, in the short odds form
    /// (`~50%`, `certain`, `odds unknown`).
    pub odds: String,
    /// The rest of the answer line after `odds`: `that a Fracturing Orb
    /// fractures a target: <t> of the <n> modifiers it can fracture are
    /// targets, each as likely.`, or why the odds are unknown.
    pub text: String,
    /// Opened on demand: each pick taken as equally likely, labelled a
    /// simulator reading, then what the orb's pool leaves out and how that
    /// is known, or why the odds are unknown; one sentence each.
    pub detail: String,
    /// Each target the orb can fracture, in the item's order, with its own
    /// share.
    pub targets: Vec<FractureTargetView>,
    /// What a miss leaves: `On a miss: <a> or <b> is fractured instead, for
    /// good, and holds its slot.`; `None` when every modifier the orb can
    /// fracture is a target.
    pub miss: Option<String>,
    /// The routes whose first step is the fracture, in route-number order.
    pub routes: Vec<FractureRouteView>,
}

/// One target the Fracturing Orb can fracture, in the fracture offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FractureTargetView {
    pub mod_id: String,
    /// The modifier as the item shows it.
    pub text: String,
    /// Its own share of the pick, in the short odds form: one over the
    /// modifiers the orb can fracture.
    pub odds: String,
}

/// A route that begins with the fracture, in the fracture offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FractureRouteView {
    /// Its number in the route select.
    pub number: usize,
    /// What `choose_route` sends to preview it.
    pub blueprint: String,
    /// Its chance in short, as the route select writes it.
    pub chance: String,
    /// It is the route previewed now.
    pub previewed: bool,
}

/// The fractured-base note under the route's cost: each normal-section
/// target's hypothetical base (the item made Rare with only that target, at
/// its floor in force, fractured) and the route the engine plans on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FracturedBaseView {
    /// The target whose fracture gives the best route
    /// (`ch_engine::headline`): the lowest cost per finished item when
    /// every entry with a route has a full cost, otherwise the highest
    /// known route chance; on a tie, the hardest (the highest start weight
    /// at its floor, the trade panel's "1 in N"), then list order. An entry
    /// with no route, or whose base could not be built or planned, never
    /// leads. `None` when no entry has a route.
    pub headline: Option<FracturedBaseEntry>,
    /// The other targets, in list order, opened on demand.
    pub others: Vec<FracturedBaseEntry>,
    /// Always: what the note does not count.
    pub note: String,
}

/// One target fractured, in the fractured-base note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FracturedBaseEntry {
    pub mod_id: String,
    /// `From a base with <target text> fractured at T<floor>`.
    pub text: String,
    /// What that base takes: with *Show average cost* on and a number, the
    /// cost per finished item, one carried amount (`1 Divine, 3 Chaos per
    /// finished item`); otherwise the route's chance in short (`~75%`, `certain`,
    /// `chance unknown`); `no route` when the engine plans none;
    /// `cannot be planned: <reason>` when the base could not be built or
    /// the engine refused it (`crate::craft::FRACTURED_BASE_REFUSED`).
    pub result: String,
    /// The route planned on it (the recommended one, or the first); `None`
    /// with no route.
    pub route: Option<String>,
}

/// A tier relaxation the preview proposes when no route reaches the targets
/// (`ch_engine::Engine::relax`). Accepting it is an ordinary `set_targets`
/// with the one floor changed to `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelaxationView {
    /// `Lower <target text> from T<from> to T<to>: <currency> adds it at
    /// T<to>, which unlocks a route.`
    pub text: String,
    /// The target whose floor moves.
    pub mod_id: String,
    /// The floor in force now.
    pub from: u32,
    /// The floor `set_targets` sends for it.
    pub to: u32,
    /// The essence, alloy or liquid emotion's name.
    pub currency: String,
}

/// Mode planning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanningView {
    pub item: CraftItemView,
    pub choices: TargetChoices,
    /// The chosen targets, in the order chosen. A grab that starts planning
    /// ticks the item's own explicit modifiers, each at the tier it has.
    pub targets: Vec<ChosenTarget>,
    pub blocked: CraftBlockedView,
    /// `None` with no target.
    pub preview: Option<PreviewView>,
    /// `accept_craft` would start: there is a previewed route, and an item
    /// in hand to guide it on.
    pub can_accept: bool,
    /// The item is one nobody holds, built by `plan_base`; absent (not
    /// `null`) on a grabbed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imaginary: Option<ImaginaryView>,
    /// The base price typed for this craft (`set_base_price`), in Exalted
    /// Orbs, as a number in words (`5`, `12.5`); absent (not `null`) when
    /// none is typed. Kept in memory for the craft, never saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_price: Option<String>,
}

/// Where the guide stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideStatusView {
    Active,
    Stuck,
    Replan,
    Done,
}

/// The step the player is on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurrentStepView {
    pub step: StepLineView,
    /// `On a hit: …`
    pub on_hit: String,
    /// `On a miss: …`
    pub on_miss: String,
    /// Which try of this step this is, from 1.
    pub try_number: u32,
}

/// What one observed change was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeWord {
    Hit,
    Miss,
    Unexpected,
}

/// Where an observed change came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeSource {
    /// A grab of the item's text (the hotkey or a paste).
    Grab,
    /// The screen watch read the hovered item twice alike.
    Screen,
}

/// One observed change, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryEntry {
    /// The step the change was for: its place in the route and its id.
    pub number: usize,
    pub step: String,
    pub instruction: String,
    pub result: OutcomeWord,
    /// What changed, without the outcome's word (`result` carries it).
    pub summary: String,
    pub source: OutcomeSource,
}

/// Mode guiding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuidingView {
    /// The item as last grabbed, or as the screen watch last read a hit or
    /// a miss.
    pub item: CraftItemView,
    pub blueprint: String,
    pub route_name: String,
    pub status: GuideStatusView,
    /// The current step, while active or stuck.
    pub step: Option<CurrentStepView>,
    /// Why it is stuck or must be planned again.
    pub reasons: Vec<String>,
    pub history: Vec<HistoryEntry>,
    /// The screen watch's line, while active or stuck; `None` with replan
    /// and done.
    pub watch: Option<WatchLineView>,
    /// Since 1.0.2: after a hit or a miss gained a target its step was not
    /// aiming at (or the harder of those it aimed at), with a route from the
    /// item now more likely or cheaper than finishing this one
    /// (`crate::craft::proposal_view`). Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal: Option<RouteProposalView>,
    /// Since 1.0.4: after an outcome left a missed desecrated or crafted
    /// modifier the route would turn into a Forgemark or Bloodmark next, were
    /// the craft's marks switch on (`ch_engine::Engine::mark_offer`). Absent
    /// (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark_offer: Option<MarkOfferView>,
    /// Since 1.0.5: after an outcome left a target the route would gamble a
    /// marked modifier on next, were the craft's last-resort switch on
    /// (`ch_engine::Engine::last_resort_offer`), never beside `mark_offer`.
    /// Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_resort_offer: Option<LastResortOfferView>,
}

/// The offer to mark a modifier as a last resort (1.0.5, `ui-design.md` §
/// "Mode guiding", The last-resort offer). `switch_route` with `blueprint`
/// takes it, `keep_route` dismisses it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastResortOfferView {
    /// What `switch_route` takes to turn the last-resort switch on: the
    /// guide's own blueprint.
    pub blueprint: String,
    /// `<currency> turns <modifier> into a <Perfect> Forgemark.`
    pub lead: String,
    /// The step's own chance, its detail and what a miss leaves
    /// ([`LastResortStepView`]).
    pub chance: String,
    pub chance_detail: String,
    pub miss: String,
    /// The engine's warning that the mark and the forge are final.
    pub warning: String,
    /// With *Show average cost* on and prices read: finishing with the
    /// Forgemark, and finishing this route without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked: Option<MarkCostView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<MarkCostView>,
    /// With *Show average cost* off, the Cost line in place of the amounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_off: Option<String>,
    /// That nothing is marked unasked, and what taking the offer does.
    pub note: String,
}

/// The offer to mark a missed modifier (1.0.4, `ui-design.md` § "Mode
/// guiding", The offer to mark a missed modifier). `switch_route` with
/// `blueprint` takes it, `keep_route` dismisses it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkOfferView {
    /// What `switch_route` takes to turn the marks switch on: the guide's
    /// own blueprint.
    pub blueprint: String,
    /// `<currency> turns <modifier> into a Greater Forgemark.`: what it
    /// leaves, a Forgemark by its grade, or a Bloodmark.
    pub lead: String,
    /// The place that comes free, and that the slot does not.
    pub frees: String,
    /// The instruction of the step that uses the freed place.
    pub retry: String,
    /// Each later step that could take that mark while every step hits,
    /// or one line that none can. Never empty.
    pub risks: Vec<MarkRiskView>,
    /// The Forgemaster's Bench, last.
    pub last: String,
    /// Since 1.0.5, the engine's warning that the mark and the forge are
    /// final.
    pub warning: String,
    /// With *Show average cost* on and prices read: finishing with the mark,
    /// and finishing this route without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked: Option<MarkCostView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<MarkCostView>,
    /// With *Show average cost* off, the Cost line in place of the amounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_off: Option<String>,
    /// That nothing is marked unasked, and what taking the offer does.
    pub note: String,
}

/// A line of the offer's Risk part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkRiskView {
    pub text: String,
    /// It is a chance to lose the mark, not the line that none is.
    pub warning: bool,
}

/// What finishing the craft one way costs, in the offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkCostView {
    pub label: String,
    /// The route's cost, one carried amount, or why there is no number
    /// (`crate::craft::route_cost_view`).
    pub text: String,
    /// What the number counts and leaves out: the base, each currency with
    /// no price, the bench, the chance's label.
    pub detail: Vec<String>,
}

/// A better route while guiding (1.0.2, docs/models/crafting-slots-spec.md
/// § "A better route while guiding"): the rest of the current route from
/// the item now beside each better alternative. Shown only with at least
/// one; the guide's route changes only by `switch_route`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteProposalView {
    /// The best alternative named, first: `Best: <title>, <x> against <y>
    /// per finished item.`, each one carried amount, when the alternatives are
    /// ranked by cost, `Best: <title>, <p>, against <q> to finish this
    /// route.` when by chance, `always finishes` for a certain route's
    /// chance (`crate::craft::proposal_view`).
    pub lead: String,
    /// What was gained and why it counts: `<modifier> (T<n>) landed, and
    /// this step was not aiming at it.`, or the harder of two aims.
    pub text: String,
    /// The targets gained that the step did not plan on.
    pub gained: Vec<ProposalGainedView>,
    /// Finishing the current route from the item now.
    pub current: ProposalColumnView,
    /// The current column's line where an alternative has `better`:
    /// `The route you are on.`, so no column's row is left empty.
    pub current_line: String,
    /// One or two alternatives, each better than `current`, the best first:
    /// by cost per finished item when the cost is on, every alternative has
    /// a full one and one of them is cheaper than `current`; otherwise by
    /// chance, the higher first. Ties keep the engine's order.
    pub alternatives: Vec<ProposalAlternativeView>,
    /// What the numbers leave out and that the route changes only by choice.
    pub note: String,
    /// With *Show average cost* off, every column's Cost row in place of
    /// the amounts: `Off. Turn on Show average cost in Settings to see the
    /// least it can cost and the average to finish.` Absent (not `null`)
    /// with it on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_off: Option<String>,
}

/// A target the outcome gained, in a proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalGainedView {
    pub mod_id: String,
    /// The modifier's text, values as `#`.
    pub text: String,
}

/// The current route's column in a proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalColumnView {
    pub blueprint: String,
    /// `Finish this route`.
    pub title: String,
    /// The chance from the item now, in short.
    pub chance: String,
    /// The Chance row's words, as the route's `chance_words`.
    pub chance_words: String,
    /// What the short chance leaves out, as the route's.
    pub chance_detail: String,
    /// The Average uses row's basis, its summary's `Average uses, <basis>`:
    /// `to finish` (one attempt's uses over the chance, a failed try
    /// counted as starting again on a like item), or `per try` for a route
    /// that never finishes; `None` with nothing spent.
    pub uses_basis: Option<String>,
    /// Every currency and omen it spends on that basis, one entry each, in
    /// the route's order of first use; empty with nothing spent.
    pub average_uses: Vec<ProposalUseView>,
    /// The instruction it would take next.
    pub first_step: String,
    /// With *Show average cost* on and the hour's prices read: the route's
    /// cost with no base price, as the route's Cost line has it (its text
    /// with no number, its detail). Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<RouteCostView>,
    /// With `cost` a number: the Cost row's first line, the least it can
    /// cost, every step landing on its first use (one pass down the hit
    /// path, `ch_engine::cost::least_spend`), in amounts; below `to_finish`
    /// whenever a step can miss. Absent (not `null`) otherwise, or with
    /// nothing on that path priced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub least: Option<ProposalCostLineView>,
    /// With `cost` a number: the Cost row's second line, the average cost
    /// to finish (one try's over the chance). Absent (not `null`) otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_finish: Option<ProposalCostLineView>,
}

/// One labelled line of a proposal column's Cost row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalCostLineView {
    /// `If every step lands first time` or `On average, to finish`.
    pub label: String,
    /// The whole line: `<label>: 1 Divine, 3 Chaos, 15 Exalted`, `at least
    /// …` for a partial total, or `<label>: <words>`.
    pub text: String,
    /// The amounts, as [`RouteCostView::amounts`]; empty with `words`.
    pub amounts: Vec<CostAmountView>,
    /// Something is left out: a lower bound.
    pub at_least: bool,
    /// In place of the amounts: `never, this route does not finish`, the
    /// average to finish of a route whose chance is none; `None` on every
    /// other line.
    pub words: Option<String>,
}

/// One currency or omen in a proposal column's Average uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalUseView {
    /// The catalogue name, singular (`Perfect Exalted Orb`).
    pub name: String,
    /// The average count in the tries' form (`8.2`, `11`).
    pub count: String,
}

/// What an alternative in a proposal is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    /// A route from the item now whose first step fractures the gained
    /// target, among others.
    Fracture,
    /// Another route from the item now.
    Route,
}

/// An alternative's column in a proposal: a column's fields, then what it
/// is and why it is better.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalAlternativeView {
    /// What `switch_route` sends to take it.
    pub blueprint: String,
    /// `Fracture <modifier>` or `Another route from this item`.
    pub title: String,
    pub chance: String,
    pub chance_words: String,
    pub chance_detail: String,
    pub uses_basis: Option<String>,
    pub average_uses: Vec<ProposalUseView>,
    pub first_step: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<RouteCostView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub least: Option<ProposalCostLineView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_finish: Option<ProposalCostLineView>,
    pub kind: ProposalKind,
    /// Why it is better, the verdict alone: `More likely`, `Cheaper` or
    /// `More likely and cheaper` (the numbers are the Chance and Cost
    /// rows').
    pub better: String,
    /// On the first alternative alone, what it is best at: `Cheapest`
    /// (`Cheapest, less likely` when another column is more likely) when
    /// the alternatives are ranked by cost, `Most likely` when by chance;
    /// `None` on the others.
    pub mark: Option<String>,
    /// For `fracture`: the chance the orb fractures the gained target, in
    /// the short odds form; `None` for `route`.
    pub odds: Option<String>,
    /// For `fracture`: `that a Fracturing Orb fractures <modifier>; <p>
    /// that it fractures a target.`; `None` for `route`.
    pub text: Option<String>,
    /// For `fracture`: the fracture offer's detail; `None` for `route`.
    pub detail: Option<String>,
}

/// Everything the Settings window shows: `ep-update`'s view of the update
/// check and install, then the theme, the hotkey, the blocked currencies,
/// the overlay's position, the screen watch and the trade search's league
/// with the list offered for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsView {
    #[serde(flatten)]
    pub updates: AppSettingsView,
    /// The look every window draws; the Settings window's Theme select.
    pub theme: Theme,
    pub hotkey: String,
    /// What the last hotkey change, or the start, said about the hotkey.
    pub hotkey_status: Option<StatusLine>,
    pub blocked_currencies: Vec<String>,
    /// Where the overlay sits over the game.
    pub overlay_position: OverlayPosition,
    /// Whether the app reads the hovered item from the screen while a craft
    /// is guiding.
    pub screen_watch: bool,
    /// The league the trade search opens in.
    pub trade_league: String,
    /// The leagues the League select offers, in order: the shipped list
    /// until a refresh this run, then the trade site's; the saved league
    /// always among them (last when the list lacks it).
    pub trade_leagues: Vec<String>,
    /// A refresh of the list is running: the refresh button is busy.
    pub trade_leagues_refreshing: bool,
    /// What the last refresh, or a refused league, said, and that the saved
    /// league may have ended while neither the shipped nor the refreshed
    /// list holds it; `None` with nothing to say.
    pub trade_league_note: Option<StatusLine>,
    /// *Show average cost*: the price request at each open and the costs.
    pub show_cost: bool,
    /// Turned on in this run, with no prices asked for at this open: "Prices
    /// are asked for the next time the helper opens."; `None` otherwise.
    pub show_cost_note: Option<String>,
}
