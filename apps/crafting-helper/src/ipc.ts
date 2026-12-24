// The IPC contract, mirrored from `ch-app`'s `View`
// (`crates/ch-app/src/view.rs`), which `serde` serialises. Field names are
// snake_case exactly as the shell sends them in the `ch:view` event and the
// `get_view` command. The pages render these values; whether a grab passed,
// how many lines it has and what the status says are the app's to decide.
//
// The runtime checker below walks the same field lists the types declare,
// so `ipc.test.ts` holds every fixture under `fixtures/views/` against it,
// and the Rust side writes the same fixtures from `View`, whose types deny
// unknown fields (`fixtures_are_current`): a field either side adds, drops
// or renames fails a test.

export const GRAB_SOURCES = ['shortcut', 'paste'] as const;
/** Where a grab's text came from: the global hotkey's one clipboard read, or a paste into the main window. */
export type GrabSource = (typeof GRAB_SOURCES)[number];

export const STATUS_KINDS = ['info', 'error'] as const;
export type StatusKind = (typeof STATUS_KINDS)[number];

/** The last item text grabbed, kept in memory only. */
export interface GrabView {
  /** The text, normalised by the app: LF line breaks, no trailing blank lines. */
  text: string;
  line_count: number;
  source: GrabSource;
  /** The first line starts like the game's copied item text. */
  looks_like_item: boolean;
}

export interface StatusLine {
  kind: StatusKind;
  text: string;
}

export const THEMES = ['exile', 'claude'] as const;
/** The look every window draws: Exile (the steel/masonry kit) by default, or Claude, the earlier look. */
export type Theme = (typeof THEMES)[number];

export const OVERLAY_POSITIONS = ['top-left', 'top-center', 'top-right', 'bottom-left', 'bottom-center', 'bottom-right'] as const;
/** Where the overlay sits inside the game's client area: an edge's middle or a corner (`top-center` by default). */
export type OverlayPosition = (typeof OVERLAY_POSITIONS)[number];

/** The overlay window's state. */
export interface OverlayView {
  /** True only while a craft is guiding and the game's window is in front; the shell shows or hides the window by it. */
  visible: boolean;
  /** Where it sits, so the page anchors its panel to that edge. */
  position: OverlayPosition;
  /** What it shows: present exactly while a craft is guiding, shown or not. */
  guide: OverlayGuide | null;
}

/** The overlay's content: Rust's copy, rendered as sent (the labels are the page's). */
export interface OverlayGuide {
  status: GuideStatus;
  /** The blueprint's name: kept for Rust's own lines, never drawn (the route is the app's recipe). */
  route_name: string;
  /** The current step's place in the route, from 1, while active or stuck. */
  step_number: number | null;
  /** Which try of that step this is, from 1. */
  try_number: number | null;
  /** The step's instruction; with replan and done, what to do instead. */
  instruction: string;
  /** The currency's name, then each omen's, while active. */
  uses: string[];
  /**
   * The odds in short, while active: the percent or word with the average
   * tries after it (`~12%, on average 8.3 tries`) and, on a step that may take
   * a target, the risk's short form before it (`takes a target 1 in 3; ~33%`).
   * The detail stays in the craft window.
   */
  odds: string | null;
  /** The odds row takes the warning colour: the step may take a target. */
  odds_warning: boolean;
  /** Why it is stuck or must be planned again: the first reason. */
  why: string | null;
  /** `On a hit: …`, while active or stuck. */
  on_hit: string | null;
  /** `On a miss: …`, while active or stuck. */
  on_miss: string | null;
  /** The last observed change; null before the first. */
  last: HistoryEntry | null;
  /** The screen watch's line, the guiding card's own; null with replan and done. */
  watch: WatchLineView | null;
}

/**
 * The screen watch's line (`ui-design.md` § "The screen watch's line"): what
 * the watch sees and what to do, the same in the guiding card and the
 * overlay's Screen row.
 */
export interface WatchLineView {
  text: string;
  /** It asks the player to do something: the warning colour. */
  warning: boolean;
}

/** Everything the main window and the overlay show. */
export interface View {
  /** The look the main window and the overlay draw; a view without one (an older shell) is Exile. */
  theme?: Theme;
  /** The global hotkey, e.g. `Ctrl+Alt+X`. */
  hotkey: string;
  /** The last grab; null until one passes. */
  grab: GrabView | null;
  status: StatusLine | null;
  overlay: OverlayView;
  /** The newer version a check found this run, e.g. `1.3.0`, which the header's Settings button names; null while none is known. */
  update_available: string | null;
  /** The craft window: always present, in one of four modes. */
  craft: CraftView;
  /** The *Find a base on trade* panel: always present; its selection says whether it is open. */
  trade: TradeView;
  /**
   * Where the prices are from, or why there are none: present only with
   * *Show average cost* on and a price request made at this open; absent
   * (not null) otherwise. The page does not draw it yet.
   */
  prices?: PricesView;
}

export const PRICES_STATES = ['asking', 'ready', 'no_trades', 'none'] as const;
export type PricesState = (typeof PRICES_STATES)[number];

/**
 * This open's prices, as Rust words them: `line` is the stamp (`Prices:
 * <league>, the hour to <hh>:00 UTC, <date>.`, with the old league named
 * after a league change), the hour being asked for, or `No prices: <reason>.
 * They are asked for again the next time the helper opens.`
 */
export interface PricesView {
  state: PricesState;
  line: string;
  /** The league the prices are for; null when no answer was read. */
  league: string | null;
  /** The hour asked for (the unix time it starts at); null when nothing was sent. */
  hour: number | null;
  /** The Settings league changed since: these are the old league's prices. */
  league_changed: boolean;
  /** How many catalogue items have a price. */
  priced: number;
}

// ---------------------------------------------------------------------------
// The craft window (`ch-app`'s `craft.rs` builds it). Every string below is
// Rust's: the odds, the fallback line, the floor labels, the branch lines,
// the history summaries and every reason are rendered as sent.

export const CRAFT_MODES = ['none', 'refused', 'planning', 'guiding'] as const;
/** Which part of the craft window shows; the page picks its layout from this alone. */
export type CraftMode = (typeof CRAFT_MODES)[number];

export const MOD_SIDES = ['prefix', 'suffix'] as const;
export type ModSide = (typeof MOD_SIDES)[number];

export const BLOCKED_FROM = ['settings', 'craft'] as const;
/** Where a blocked id of this craft comes from: the Settings list, or this craft alone. */
export type BlockedFrom = (typeof BLOCKED_FROM)[number];

export const GUIDE_STATUSES = ['active', 'stuck', 'replan', 'done'] as const;
export type GuideStatus = (typeof GUIDE_STATUSES)[number];

export const OUTCOME_WORDS = ['hit', 'miss', 'unexpected'] as const;
export type OutcomeWord = (typeof OUTCOME_WORDS)[number];

export const OUTCOME_SOURCES = ['grab', 'screen'] as const;
/** Where an observed change came from: a grab of the item's text, or the screen watch reading the hovered item twice alike. */
export type OutcomeSource = (typeof OUTCOME_SOURCES)[number];

/** The craft part of the view: exactly the part its mode names is set. */
export interface CraftView {
  mode: CraftMode;
  /** Why the last grab cannot be planned, in words (mode refused). */
  refusal: string | null;
  planning: PlanningView | null;
  guiding: GuidingView | null;
  /** *Plan without an item*: what its picker offers and holds; null exactly while guiding, when `plan_base` is refused. */
  plan_base: PlanBaseView | null;
}

/** The picker of *Plan without an item* (`plan_base`): a class, one of its base types and an item level. */
export interface PlanBaseView {
  /** Every item class, as the game writes it, in the data's order. */
  classes: string[];
  /** The chosen class's base types, each name once; empty with no class. */
  bases: string[];
  /** The chosen class; null until one is chosen and after an item is grabbed. */
  class: string | null;
  /** The base type last planned, while its class is the chosen one. */
  base: string | null;
  /** The item level chosen, or the default. */
  item_level: number;
  /** The level at which every tier can roll. */
  default_item_level: number;
}

/** What the planning view says of an item nobody holds. */
export interface ImaginaryView {
  /** That nobody holds it, and that its routes start from a white item. */
  routes_note: string;
  /** Why *Start crafting* is off. */
  start_off: string;
}

/** The parsed item. */
export interface CraftItemView {
  /** A rare item's name; null for a normal or magic one. */
  name: string | null;
  base_type: string | null;
  /** The item class as the game writes it (`Rings`). */
  class: string;
  rarity: string;
  item_level: number | null;
  /** Each explicit modifier, in text order. */
  modifiers: ItemModView[];
}

export interface ItemModView {
  side: ModSide;
  lines: string[];
  /** The data's tier (1 is the best); null when the data has none. */
  tier: number | null;
  fractured: boolean;
  desecrated: boolean;
  unrevealed: boolean;
  /** It is a chosen target at its floor or better. */
  meets_target: boolean;
  /** Since 1.0.5: what a Forgemark or Bloodmark is; absent on every other modifier. */
  mark?: BenchMarkView;
}

/** A Forgemark or Bloodmark on the item (1.0.5), in Rust's words. */
export interface BenchMarkView {
  /** `Forgemark`, by its grade (`Greater Forgemark`), or `Bloodmark`. */
  name: string;
  /** What the Forgemaster's Bench does with it. */
  text: string;
}

export interface FloorOption {
  /** What `set_targets` sends: null for "as high as possible", which the app plans as a flexible floor. */
  floor: number | null;
  /** `As high as possible (T<best>)`, `As high as possible (T<best>, T<floor> accepted)` when a guaranteed currency lowers it, or `At least T<n>`. */
  label: string;
}

/** A modifier the item's base can roll at its item level. */
export interface TargetChoice {
  mod_id: string;
  side: ModSide;
  /** Its lines with each value as `#`, joined by ` / `. */
  text: string;
  best_tier: number;
  /** The default first, then one per reachable tier, best first. */
  floors: FloorOption[];
  /**
   * Null when it can be chosen; otherwise why not, Rust's text and the
   * row's tooltip (`Prefixes full: 2 on the item + 1 chosen = 3 of 3`, or,
   * for a second essence- or alloy-only modifier while one is chosen, that an item
   * holds one crafted modifier). A chosen choice is never disabled.
   */
  disabled: string | null;
  /**
   * The essence (1.0.2) or alloy (1.0.7) that alone adds it (`Perfect
   * Essence of Ice`, `Swift Alloy`), for a choice in the essence group; null
   * for every other.
   */
  essence: string | null;
}

export interface TargetChoices {
  prefixes: TargetChoice[];
  suffixes: TargetChoice[];
  desecrated: TargetChoice[];
  /** Modifiers only an essence (1.0.2) or an alloy (1.0.7) adds, either side, each naming it. A craft holds at most one. */
  essence: TargetChoice[];
  /** Since 1.0.5: the class's Bloodforged modifiers, which only a Bloodmark gives; absent for a class that has none. */
  bloodforged?: BloodforgedChoices;
}

/** The Bloodforged group of the target choices (1.0.5). */
export interface BloodforgedChoices {
  /** That each needs a Bloodmark, that forging is final, and that choosing one turns the last resort on. */
  note: string;
  choices: BloodforgedChoiceView[];
}

/** A Bloodforged modifier of the item's class: one tier, so no floors. */
export interface BloodforgedChoiceView {
  mod_id: string;
  side: ModSide;
  text: string;
  /** `odds unknown`: no source counts how often a Bloodmark becomes which. */
  odds: string;
  /** Null when it can be chosen, or is; otherwise why not, the row's tooltip. */
  disabled: string | null;
}

export interface ChosenTarget {
  mod_id: string;
  side: ModSide;
  desecrated: boolean;
  /** In the essence group: the essence or alloy that alone adds it; null otherwise. */
  essence: string | null;
  text: string;
  /** As chosen: null is "as high as possible". */
  floor: number | null;
  /** The chosen floor; with none, the flexible floor (the best tier, or the tier a usable guaranteed currency adds). */
  floor_in_force: number;
  best_tier: number;
  /** Since 1.0.5, on a Bloodforged target: `odds unknown`, drawn where another has its floor (it has one tier); absent otherwise. */
  odds?: string;
}

export interface CraftBlockedEntry {
  id: string;
  name: string;
  from: BlockedFrom;
}

/** The blocked list this craft plans with. */
export interface CraftBlockedView {
  /** The effective list: the Settings ids first, then this craft's. */
  blocked: CraftBlockedEntry[];
  /** The Settings ids allowed for this craft. */
  allowed: CatalogueEntry[];
}

/** One step of a route, as the preview and the guide show it. */
export interface StepLineView {
  id: string;
  /** Its place in the route, from 1. */
  number: number;
  /**
   * What to do: for a step that places a target, Rust composes it from the
   * step's data (the currency, its omens, the side and the target
   * modifiers); otherwise the blueprint's text.
   */
  instruction: string;
  /** The target modifiers a hit of this step may place, or the forge after a last-resort mark is asked for, as the planning list writes them; empty when it places none. */
  targets: string[];
  /** The currency's name, then each omen's; empty for a manual step. */
  uses: string[];
  /** The odds in short: `~14%`, `~5.0%`, `under 1%`, `certain`, `no chance` or `odds unknown`; null for a manual step. */
  odds: string | null;
  /**
   * What the short form leaves out, opened on demand: a known chance's basis
   * (the weights it counts, their sources and dates, `an estimate`), or why
   * the odds are unknown; null when `odds` is.
   */
  odds_detail: string | null;
  /** Set when an earlier alternative was passed over. */
  fallback: string | null;
  /**
   * On a reveal followed by a same-side exalt: which desecrated modifier to
   * take if the target is not offered, what it keeps out and the exalt's
   * chance before and after, in Rust's words; null on every other step.
   */
  blocker: string | null;
  /**
   * On an essence or alloy swap whose removal may take an unrevealed desecrated
   * modifier: the chance it survives and what to do if it stays and if it
   * goes, in Rust's words; null on every other step.
   */
  survival: string | null;
  /** On a step the route repeats until it lands: `On average <n> tries.`; null otherwise. */
  tries: string | null;
  /**
   * On a removal or swap that may take a target: `Takes a target <h> in <n>:
   * <targets>.` and the route that keeps them, or why this point was chosen;
   * null otherwise.
   */
  risk: string | null;
  /** A fact the step rests on that is a simulator reading, as a sentence with its label; null otherwise. */
  note: string | null;
  /** On a swap inside an outcome of a split removal: `Reached on <p> of attempts.`; null otherwise. */
  reach: string | null;
  /** A split removal's outcomes, each with its line and its steps; empty on every other step. */
  outcomes: OutcomeView[];
  /**
   * With *Show average cost* on and the hour's prices read, on a step whose
   * expected uses the route worked out: `3 Chaos, 5 Exalted on average`, one
   * carried amount, or `no price for <name>`; absent otherwise. The page does not draw it yet.
   */
  cost?: string;
  /**
   * Since 1.0.4: on a step whose removal may take a Forgemark or Bloodmark
   * the item holds, the chance it does, with its labels, and what follows;
   * absent on every other step.
   */
  mark_loss?: string;
  /**
   * Since 1.0.5: on a step that leaves a Forgemark or Bloodmark, what cannot
   * be undone; absent on every other step.
   */
  mark_warning?: string;
  /** Since 1.0.5: what a last-resort mark step gambles on; absent on every other step. */
  last_resort?: LastResortStepView;
  /** Since 1.0.4: what a forge step says beside its instruction; absent on every other step. */
  forge?: ForgeStepView;
}

/** A last-resort mark step's gamble (1.0.5); every line is Rust's. */
export interface LastResortStepView {
  /** `~7.4% that the forge turns it into <target> at tier 3 or better.`, or `odds unknown whether …`. */
  chance: string;
  /** What the chance counts, or why it is unknown, opened on demand. */
  chance_detail: string;
  /** What a miss leaves: the craft has failed. */
  miss: string;
}

/** The Forgemaster's Bench step's own lines (1.0.4). */
export interface ForgeStepView {
  /** That forging is final. */
  warning: string;
  /** One line per Forgemark or Bloodmark on the item: what it may become, or `odds unknown: <reason>.` */
  outcomes: string[];
}

/** One outcome of a split removal (`ui-design.md` § "A split removal"). */
export interface OutcomeView {
  /** `If <modifier> goes (1 in 2, ~50%):`, `… stays (…):` or `Outcome <k> of <n> (…):`. */
  text: string;
  /** The steps from the item this outcome leaves, numbered on from the split. */
  steps: StepLineView[];
  /** Why the route cannot finish from this outcome; `steps` is then empty. */
  rejected: string | null;
}

/** A notice in the route part: Rust's words and whether they warn (the text then starts with `!`). */
export interface NoticeView {
  text: string;
  warning: boolean;
}

/** The recommendation between the two Chaos reroll routes of an item with no fractured modifier. */
export interface RecommendationView {
  /** The recommended route's number; null with a number missing (the label is then "No recommendation"). */
  route: number | null;
  text: string;
  /** Compared by cost per finished item (every currency of both routes priced); absent when by uses. */
  by_cost?: boolean;
}

/**
 * A route's average cost, in Rust's words, only with *Show average cost* on
 * and the hour's prices read; the stamp of where the prices are from is the
 * view's `prices`.
 */
export interface RouteCostView {
  /**
   * The headline in one line: `1 Divine, 3 Chaos, 15 Exalted per finished
   * item` (or `per attempt`), one amount carried between the orbs, `at least
   * …` for a partial total; or why there is no number.
   */
  text: string;
  /** `per finished item` or `per attempt`; null with no number. */
  basis: string | null;
  /** The parts of the headline's one amount that are shown: Divine, Chaos and Exalted, in that order, none of them 0; empty with no number. */
  amounts: CostAmountView[];
  /** The headline is a lower bound: something is left out. */
  at_least: boolean;
  /**
   * The detail, opened on demand, one sentence each: whether the base price is
   * counted, what a partial total leaves out, an orb the amount leaves out and why,
   * and the chance's label in brackets.
   */
  detail: string[];
  /** The breakdown, opened on demand: each currency and omen the headline counts, then the base when it is counted. */
  breakdown: CostShareView[];
  /** Nothing left out, no unknown step. */
  complete: boolean;
  /** Part of the detail: `Thinly traded in the hour: <name> (<n> traded), …`; null with none. */
  thin: string | null;
}

/** One part of a cost's carried amount. */
export interface CostAmountView {
  /** `Divine`, `Chaos` or `Exalted`. */
  unit: string;
  /**
   * How many, a whole number (`1,240`); for a whole amount that rounds to
   * nothing (below half an Exalted Orb), `less than 1` of `Exalted`, or `a
   * fraction of 1` of a partial total (after the page's own `at least`).
   */
  amount: string;
}

/** One line of a route cost's breakdown. */
export interface CostShareView {
  /** The currency's or omen's English name, or `The base`. */
  name: string;
  /** Its average uses on the headline's basis; null for the base. */
  uses: string | null;
  /** Its price: `<p> Exalted Orbs`. */
  price: string;
  /** Its share of the headline: `<s> Exalted Orbs`. */
  share: string;
}

/** The route the preview shows: what it targets and what to do, never the blueprint's notes. */
export interface RouteView {
  blueprint: string;
  /** The blueprint's name: never drawn; the route select says `Route <n>`. */
  name: string;
  /** Where the technique came from (attribution). */
  source: string;
  steps: StepLineView[];
  /** The chance that the craft finishes, misses and loops counted, in short: `~75%`, `certain`, `no chance` or `chance unknown`. */
  chance: string;
  /** The Chance line's words: `chance`, but `always finishes` and why (`(misses are retried)`, `(a missed fracture still leaves room)`) for a certain route. */
  chance_words: string;
  /**
   * What the short form leaves out, opened on demand: that misses and loops
   * are counted and the weakest link's label with the weights' sources, or the
   * step that makes the chance unknown, why, and the partial uses.
   */
  chance_detail: string;
  /** `On average per attempt: <n> <name>, …`; null with the chance unknown. */
  uses: string | null;
  /** The route's average cost; absent with *Show average cost* off or no prices read. */
  cost?: RouteCostView;
}

export interface RouteChoice {
  /** The route's number, from 1: its place in Rust's order, whichever is previewed. */
  number: number;
  blueprint: string;
  name: string;
  /** The route's chance in short: `~34%`, `certain` or `chance unknown`. */
  chance: string;
  /** The reroll recommendation names this route. */
  recommended: boolean;
}

export interface RejectedLine {
  blueprint: string;
  name: string;
  reason: string;
}

export interface PreviewView {
  route: RouteView | null;
  /** The previewed route's number in `routes`. */
  route_number: number | null;
  /** Every applicable route, the previewed one included, in the engine's order. */
  routes: RouteChoice[];
  /** The applicable routes other than the previewed one, in the engine's order. */
  other_routes: RouteChoice[];
  /** Filled only when there is no route. */
  rejected: RejectedLine[];
  /** With no route, the one target floor that, lowered, lets a route exist; null otherwise. */
  relaxation: RelaxationView | null;
  /** A fractured modifier on the item that is not a target: the slot it holds and whether the targets fit. */
  fractured: NoticeView | null;
  /** With both Chaos reroll routes of an unfractured item offered. */
  recommendation: RecommendationView | null;
  /** With a route and no fractured modifier on the item: what the same targets take from a base with one target already fractured. */
  fractured_base: FracturedBaseView | null;
  /**
   * Since 1.0.2: when the plan holds a route whose first step is the
   * Fracturing Orb, the orb on this item as a gamble; absent otherwise.
   */
  fracture_offer?: FractureOfferView;
}

/** The fracture offer (1.0.2): a Fracturing Orb on the item in hand, read as a gamble. Every word is Rust's. */
export interface FractureOfferView {
  /** The chance the orb fractures a target, in the short odds form (`~50%`, `certain`, `odds unknown`). */
  odds: string;
  /** The rest of the answer line after `odds`: `that a Fracturing Orb fractures a target: …`, or why the odds are unknown. */
  text: string;
  /** Opened on demand: each pick taken as equally likely, labelled a simulator reading, and what the orb's pool leaves out. */
  detail: string;
  /** Each target the orb can fracture, in the item's order, with its own share. */
  targets: FractureTargetView[];
  /** `On a miss: <a> or <b> is fractured instead, for good, and holds its slot.`; null when every modifier it can fracture is a target. */
  miss: string | null;
  /** The routes whose first step is the fracture, in route-number order. */
  routes: FractureRouteView[];
}

/** One target the Fracturing Orb can fracture, in the fracture offer. */
export interface FractureTargetView {
  mod_id: string;
  /** The modifier as the item shows it. */
  text: string;
  /** Its own share of the pick, in the short odds form. */
  odds: string;
}

/** A route that begins with the fracture, in the fracture offer. */
export interface FractureRouteView {
  /** Its number in the route select. */
  number: number;
  /** What `choose_route` sends to preview it. */
  blueprint: string;
  /** Its chance in short, as the route select writes it. */
  chance: string;
  /** It is the route previewed now. */
  previewed: boolean;
}

/** The fractured-base note under the route's cost. */
export interface FracturedBaseView {
  /** The hardest target fractured (the highest start weight at its floor); null when no target has a known weight. */
  headline: FracturedBaseEntry | null;
  /** The other targets, in list order, opened on demand. */
  others: FracturedBaseEntry[];
  /** Always: what the note does not count. */
  note: string;
}

/** One target fractured, in the fractured-base note. */
export interface FracturedBaseEntry {
  mod_id: string;
  /** `From a base with <target text> fractured at T<floor>`. */
  text: string;
  /** The cost per finished item, one carried amount, or the route's chance in short, or `no route`. */
  result: string;
  /** The route planned on it; null with no route. */
  route: string | null;
}

/** A tier relaxation: accepting it sends `set_targets` with `mod_id`'s floor changed to `to`. */
export interface RelaxationView {
  /** Rust's words: `Lower <target> from T<from> to T<to>: <currency> adds it at T<to>, which unlocks a route.` */
  text: string;
  mod_id: string;
  /** The floor in force now. */
  from: number;
  /** The floor to send. */
  to: number;
  /** The essence, alloy or liquid emotion's name. */
  currency: string;
}

export interface PlanningView {
  item: CraftItemView;
  choices: TargetChoices;
  /** The chosen targets, in the order chosen; a grab that starts planning ticks the item's own explicit modifiers. */
  targets: ChosenTarget[];
  blocked: CraftBlockedView;
  /** null with no target. */
  preview: PreviewView | null;
  /** `accept_craft` would start: there is a previewed route, and an item in hand to guide it on. */
  can_accept: boolean;
  /** The item is one nobody holds, built by `plan_base`; absent on a grabbed one. */
  imaginary?: ImaginaryView;
  /** The base price typed for this craft (`set_base_price`), as a number in words; absent when none is typed or *Show average cost* is off. */
  base_price?: string;
}

export interface CurrentStepView {
  step: StepLineView;
  /** `On a hit: …` */
  on_hit: string;
  /** `On a miss: …` */
  on_miss: string;
  /** Which try of this step this is, from 1. */
  try_number: number;
}

export interface HistoryEntry {
  number: number;
  step: string;
  instruction: string;
  result: OutcomeWord;
  /** What changed, without the outcome's word (`result` carries it). */
  summary: string;
  source: OutcomeSource;
}

export interface GuidingView {
  /** The item as last grabbed, or as the screen watch last read a hit or a miss. */
  item: CraftItemView;
  blueprint: string;
  /** The blueprint's name: never drawn; the heading is the item's title. */
  route_name: string;
  status: GuideStatus;
  /** The current step, while active or stuck. */
  step: CurrentStepView | null;
  /** Why it is stuck or must be planned again. */
  reasons: string[];
  /** Oldest first. */
  history: HistoryEntry[];
  /** The screen watch's line, while active or stuck; null with replan and done. */
  watch: WatchLineView | null;
  /**
   * Since 1.0.2: after an outcome gained a target its step was not aiming at
   * (or the harder of those it aimed at), with a route from the item now more
   * likely or cheaper than finishing this one; absent otherwise.
   */
  proposal?: RouteProposalView;
  /**
   * Since 1.0.4: after an outcome left a missed desecrated or crafted
   * modifier the route could turn into a Forgemark or Bloodmark next, were
   * the craft's marks switch on; absent otherwise.
   */
  mark_offer?: MarkOfferView;
  /**
   * Since 1.0.5: after an outcome left a modifier the route could gamble on
   * for a missing target, were the craft's last-resort switch on; never
   * beside `mark_offer`, absent otherwise.
   */
  last_resort_offer?: LastResortOfferView;
}

/** The offer to mark a modifier as a last resort (1.0.5); every line is Rust's. */
export interface LastResortOfferView extends LastResortStepView {
  /** What `switch_route` takes to accept it: the guide's own blueprint. */
  blueprint: string;
  /** `<currency> turns <modifier> into a Perfect Forgemark.` */
  lead: string;
  /** That the mark and the forge are final. */
  warning: string;
  /** Finishing with the Forgemark; absent with the cost off or no prices read. */
  marked?: MarkCostView;
  /** Finishing this route without it; absent as `marked` is, or when the engine gives no remainder. */
  kept?: MarkCostView;
  /** With *Show average cost* off, the Cost line in place of the amounts. */
  cost_off?: string;
  /** That nothing is marked unasked, and what accepting does. */
  note: string;
}

/** The offer to mark a missed modifier (1.0.4); every line is Rust's. */
export interface MarkOfferView {
  /** What `switch_route` takes to accept it: the guide's own blueprint. */
  blueprint: string;
  /** `<currency> turns <modifier> into a Greater Forgemark.`, or a Bloodmark. */
  lead: string;
  /** The place that comes free, and that the slot does not. */
  frees: string;
  /** The instruction of the step that uses the freed place. */
  retry: string;
  /** Each later step that could take that mark while every step hits, or one line that none can; never empty. */
  risks: MarkRiskView[];
  /** The Forgemaster's Bench, last. */
  last: string;
  /** Since 1.0.5: that the mark and the forge are final. */
  warning: string;
  /** Finishing with that mark; absent with the cost off or no prices read. */
  marked?: MarkCostView;
  /** Finishing this route without it; absent as `marked` is, or when the engine gives no remainder. */
  kept?: MarkCostView;
  /** With *Show average cost* off, the Cost line in place of the amounts. */
  cost_off?: string;
  /** That nothing is marked unasked, and what accepting does. */
  note: string;
}

/** A line of the offer's Risk part. */
export interface MarkRiskView {
  text: string;
  /** A chance to lose the mark, not the line that none is. */
  warning: boolean;
}

/** What finishing the craft one way costs, in the offer. */
export interface MarkCostView {
  label: string;
  /** One carried amount, or why there is no number. */
  text: string;
  /** What it counts and leaves out, by name. */
  detail: string[];
}

export const PROPOSAL_KINDS = ['fracture', 'route'] as const;
/** What an alternative in a proposal is: a route that fractures the gained target first, or another route. */
export type ProposalKind = (typeof PROPOSAL_KINDS)[number];

/** A better route while guiding (1.0.2): the rest of the current route beside each better alternative. */
export interface RouteProposalView {
  /**
   * The best alternative named: `Best: <title>, <x> against <y> per
   * finished item.`, each one carried amount (ranked by cost), or `Best: <title>, <p>,
   * against <q> to finish this route.` (ranked by chance; `always finishes`
   * for a certain route).
   */
  lead: string;
  /** What was gained and why it counts: `<modifier> (T<n>) landed, and this step was not aiming at it.` */
  text: string;
  /** The targets gained that the step did not plan on. */
  gained: ProposalGainedView[];
  /** Finishing the current route from the item now. */
  current: ProposalColumnView;
  /** The current column's line in the row where an alternative has `better`: `The route you are on.` */
  current_line: string;
  /** One or two alternatives, each better than `current`, the best first (Rust's order). */
  alternatives: ProposalAlternativeView[];
  /** What the numbers leave out and that the route changes only by choice. */
  note: string;
  /** With *Show average cost* off, every column's Cost row: `Off. Turn on Show average cost in Settings to see …`; absent with it on. */
  cost_off?: string;
}

/** A target the outcome gained, in a proposal. */
export interface ProposalGainedView {
  mod_id: string;
  /** The modifier's text, values as `#`. */
  text: string;
}

/** The current route's column in a proposal. */
export interface ProposalColumnView {
  blueprint: string;
  /** `Finish this route`. */
  title: string;
  /** The chance from the item now, in short. */
  chance: string;
  /** The Chance row's words, as the route's `chance_words`. */
  chance_words: string;
  /** What the short chance leaves out, as the route's. */
  chance_detail: string;
  /** The Average uses basis, its summary's `Average uses, <basis>`: `to finish`, or `per try` for a route that never finishes; null with nothing spent. */
  uses_basis: string | null;
  /** Every currency and omen it spends on that basis, in the route's order of first use. */
  average_uses: ProposalUseView[];
  /** The instruction it would take next. */
  first_step: string;
  /** With *Show average cost* on and the hour's prices read: the route's cost with no base price; absent otherwise. */
  cost?: RouteCostView;
  /** With `cost` a number: the Cost row's first line, `If every step lands first time`, the least it can cost (one pass down the hit path); absent otherwise. */
  least?: ProposalCostLineView;
  /** With `cost` a number: the Cost row's `On average, to finish` line; absent otherwise. */
  to_finish?: ProposalCostLineView;
}

/** One labelled line of a proposal column's Cost row. */
export interface ProposalCostLineView {
  /** `If every step lands first time` or `On average, to finish`. */
  label: string;
  /** The whole line: `<label>: 1 Divine, 3 Chaos, 15 Exalted`, or `<label>: <words>`. */
  text: string;
  /** The amounts, as a cost's; empty with `words`. */
  amounts: CostAmountView[];
  /** Something is left out: a lower bound. */
  at_least: boolean;
  /** In place of the amounts: `never, this route does not finish` (a route with no chance's average to finish); null otherwise. */
  words: string | null;
}

/** One currency or omen in a proposal column's Average uses. */
export interface ProposalUseView {
  /** The catalogue name, singular. */
  name: string;
  /** The average count in the tries' form. */
  count: string;
}

/** An alternative's column in a proposal: a column's fields, then what it is and why it is better. */
export interface ProposalAlternativeView extends ProposalColumnView {
  /** `Fracture <modifier>` or `Another route from this item`; `blueprint` is what `switch_route` sends. */
  kind: ProposalKind;
  /** Why it is better, the verdict alone: `More likely`, `Cheaper` or `More likely and cheaper`. */
  better: string;
  /** On the first alternative alone: `Cheapest`, `Cheapest, less likely` or `Most likely`; null on the others. */
  mark: string | null;
  /** For `fracture`: the chance the orb fractures the gained target, in the short odds form; null for `route`. */
  odds: string | null;
  /** For `fracture`: `that a Fracturing Orb fractures <modifier>; <p> that it fractures a target.`; null for `route`. */
  text: string | null;
  /** For `fracture`: the fracture offer's detail; null for `route`. */
  detail: string | null;
}

// ---------------------------------------------------------------------------
// The *Find a base on trade* panel (`ch-app`'s `trade.rs` builds it). The
// class and base names, the modifier texts, the weights, the floor labels,
// the count line, the reasons and the link are Rust's, rendered as sent; the
// page holds no address and builds no link.

export const TRADE_WEIGHT_SOURCES = ['spawn', 'default'] as const;
/** Where a shown weight came from: the data's spawn weights, or the stated default where the data has none. */
export type TradeWeightSource = (typeof TRADE_WEIGHT_SOURCES)[number];

/** One picked modifier, as `set_trade_search` sends it: `floor` null is "Any tier". */
export interface TradePickChoice {
  mod_id: string;
  floor: number | null;
}

export const TRADE_SEARCH_FOR = ['magic', 'fractured', 'craft_start'] as const;
/** *Search for*: a magic base carrying the picks (the default), a rare base with the one pick fractured, or a base to finish the craft whose targets are the picks. */
export type TradeSearchFor = (typeof TRADE_SEARCH_FOR)[number];

export const START_STRENGTHS = ['at_least_one', 'as_good_as_hardest', 'two_or_more'] as const;
/** Of `craft_start`: how much of the picks the base must already carry. `as_good_as_hardest` is the default. */
export type StartStrength = (typeof START_STRENGTHS)[number];

/** The panel's whole selection: what `set_trade_search` takes and what the view sends back. No field names an address. */
export interface TradeSelection {
  /** The panel shows in place of the craft area. */
  open: boolean;
  /** The item class as the data names it (`Rings`); null until chosen. */
  class: string | null;
  /** The base types (`Sapphire Ring`) in the order chosen, at most 10; empty with `any_base`. */
  bases: string[];
  /** Any base type of the class, in place of `bases`. */
  any_base: boolean;
  /** The minimum item level; null for none. */
  item_level: number | null;
  picks: TradePickChoice[];
  /** Of the `magic` search: *Both slots* (the default); false is *At least one*. */
  both_slots: boolean;
  search_for: TradeSearchFor;
  /** Of the `craft_start` search. */
  strength: StartStrength;
}

/** One searchable modifier the base offers. */
export interface TradeModView {
  mod_id: string;
  side: ModSide;
  /** As the data writes it (`+# to maximum Life`). */
  text: string;
  /** `Any tier`, then `At least T<n>` per tier reachable at the item level. */
  floors: FloorOption[];
  picked: boolean;
  /** The pick's floor; null for any tier (and when not picked). */
  floor: number | null;
  /** The rarity weight, one decimal (`12.4`). */
  weight: string;
  weight_source: TradeWeightSource;
  /** For a default weight: why the data has none here. */
  default_reason: string | null;
  /** For a real weight: where and when its weights come from (`weight: pre-1.0, poe2db fetched 2026-12-17`, without the `pre-1.0` for a class that came with 1.0); null for a default. */
  weight_from: string | null;
  /** Why the fractured search cannot take this modifier; null when the trade site lists a fractured stat for it. */
  fractured_reason: string | null;
  /** With several base types, those that cannot roll it; with any base, the kinds of base (`Armour and Evasion`). Empty when all can. */
  lacked_by: string[];
}

/** One base type's search. */
export interface TradeBaseView {
  /** The base type, as `open_trade_base` takes it. */
  base: string;
  /** The link its button opens, shown read-only; never made a link by the page. */
  link: string | null;
  /** Why it has none, as a sentence (`Cannot roll +# to Armour.`); null with a link. */
  why_not: string | null;
  /** In the `craft_start` search, what this link asks for (`Rare only, a sum of 122 or more`); null otherwise, or with no link to say it of. */
  asks: string | null;
}

/** A modifier the base offers that the trade site cannot search for. */
export interface TradeUnsearchableView {
  mod_id: string;
  side: ModSide;
  /** Its lines, joined by ` / `. */
  text: string;
  reason: string;
}

/** The trade panel's part of the view; closed, it carries the selection and the league (with its note) alone. */
export interface TradeView {
  selection: TradeSelection;
  /** Every item class, in the data's order. */
  classes: string[];
  /** The chosen class's base types, in the data's order. */
  bases: string[];
  /** Another base type may be chosen. */
  can_add_base: boolean;
  /** `At most 10 base types in one search.` once 10 are chosen. */
  base_limit: string | null;
  prefixes: TradeModView[];
  suffixes: TradeModView[];
  /** The base's modifiers the site cannot search for, prefixes first. */
  not_searchable: TradeUnsearchableView[];
  /**
   * While the panel's class is the craft item's and the craft has targets: the
   * targets the base offers, rarest first, a default weight last, ties in
   * target order. These rows are not in `prefixes` or `suffixes`. Empty otherwise.
   */
  craft_mods: TradeModView[];
  /** The craft list's help line in the fractured search; null otherwise, or with no list. */
  craft_mods_help: string | null;
  /** Another modifier may be picked. */
  can_pick: boolean;
  /** `At most 8 modifiers in one search.` once 8 are picked. */
  pick_limit: string | null;
  /** What the search asks for, and why, once something is picked. */
  count_line: string | null;
  /**
   * What to know beside it in the `craft_start` search: a rarity left out or a route not found, why no
   * minimum sum is asked for, and what to look at before buying. Empty in the other two.
   */
  search_notes: string[];
  /**
   * The item level the picked floors need (the most demanding floor tier's), or null with no floor
   * picked. The search uses it while the item level field is blank; a typed level wins.
   * In the `craft_start` search every target of the craft counts too.
   */
  suggested_item_level: number | null;
  /** The league the search opens in (Settings, Trade). */
  league: string;
  /** Says the league may have ended, or null while the shipped or the refreshed list holds it. */
  league_note: string | null;
  /**
   * The search of each chosen base type, in the order chosen (of one alone too), and of each that fits
   * where any jewel is asked for and only some do. Empty until something is picked, and for any base in
   * one search.
   */
  searches: TradeBaseView[];
  /** Any base: the kinds of base the site still shows that cannot take every pick, for the player to skip. */
  skip_line: string | null;
  /** The link the search button opens, the only one there is; null with several, each opened by `open_trade_base`. Shown read-only; never made a link by the page. */
  link: string | null;
  /** `open_trade_search` would open the link. */
  can_search: boolean;
  /** Why there is no link at all: info while something is still to choose, an error when the selection cannot make one. */
  why_not: StatusLine | null;
}

// ---------------------------------------------------------------------------
// The catalogue (`get_catalogue`, both windows): every crafting item the
// blocked list may name, grouped by kind, each group sorted by name.

export interface CatalogueEntry {
  id: string;
  /** The English name. */
  name: string;
}

export interface CatalogueGroup {
  /** The kind as the engine serialises it (`currency`, `omen`, ...). */
  kind: string;
  /** The group's heading. */
  label: string;
  entries: CatalogueEntry[];
}

// ---------------------------------------------------------------------------
// Runtime checks: one field spec per type. `Spec<T>` makes the compiler
// refuse a spec that misses or invents a field of its interface, so the
// checks and the types cannot drift apart.

export type Check = (value: unknown, path: string, out: string[]) => void;
export type Spec<T> = { [K in keyof T]-?: Check };

const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === 'object' && v !== null && !Array.isArray(v);

export const str: Check = (v, p, out) => {
  if (typeof v !== 'string') out.push(`${p}: expected a string`);
};
const uint: Check = (v, p, out) => {
  if (typeof v !== 'number' || !Number.isInteger(v) || v < 0) out.push(`${p}: expected an unsigned integer`);
};
const bool: Check = (v, p, out) => {
  if (typeof v !== 'boolean') out.push(`${p}: expected a boolean`);
};
export const oneOf =
  (values: readonly string[]): Check =>
  (v, p, out) => {
    if (typeof v !== 'string' || !values.includes(v)) out.push(`${p}: ${JSON.stringify(v)} is not one of ${values.join('|')}`);
  };
export const nullable =
  (inner: Check): Check =>
  (v, p, out) => {
    if (v !== null) inner(v, p, out);
  };
export const list =
  (inner: Check): Check =>
  (v, p, out) => {
    if (!Array.isArray(v)) {
      out.push(`${p}: expected a list`);
      return;
    }
    v.forEach((item, i) => inner(item, `${p}[${i}]`, out));
  };
/** A field an older shell may leave out: missing is fine, present must pass `inner`. */
export const optional = (inner: Check): Check => Object.assign((v: unknown, p: string, out: string[]) => inner(v, p, out), { optional: true });
const isOptional = (c: Check): boolean => (c as Check & { optional?: boolean }).optional === true;
/** The theme field: `exile` or `claude`, and a missing one is Exile. */
export const theme: Check = optional(oneOf(THEMES));
export function record<T>(spec: Spec<T>): Check {
  return (v, p, out) => {
    if (!isObject(v)) {
      out.push(`${p}: expected an object`);
      return;
    }
    const s = spec as Record<string, Check>;
    for (const key of Object.keys(s)) {
      if (!(key in v)) {
        if (!isOptional(s[key])) out.push(`${p}.${key}: missing`);
      } else s[key](v[key], `${p}.${key}`, out);
    }
    for (const key of Object.keys(v)) {
      if (!(key in s)) out.push(`${p}.${key}: not in the TypeScript types`);
    }
  };
}

const grab = record<GrabView>({ text: str, line_count: uint, source: oneOf(GRAB_SOURCES), looks_like_item: bool });
export const statusLine = record<StatusLine>({ kind: oneOf(STATUS_KINDS), text: str });

const side = oneOf(MOD_SIDES);
const catalogueEntry = record<CatalogueEntry>({ id: str, name: str });
const itemMod = record<ItemModView>({
  side,
  lines: list(str),
  tier: nullable(uint),
  fractured: bool,
  desecrated: bool,
  unrevealed: bool,
  meets_target: bool,
  mark: optional(record<BenchMarkView>({ name: str, text: str })),
});
const item = record<CraftItemView>({
  name: nullable(str),
  base_type: nullable(str),
  class: str,
  rarity: str,
  item_level: nullable(uint),
  modifiers: list(itemMod),
});
const floorOption = record<FloorOption>({ floor: nullable(uint), label: str });
const choice = record<TargetChoice>({
  mod_id: str,
  side,
  text: str,
  best_tier: uint,
  floors: list(floorOption),
  disabled: nullable(str),
  essence: nullable(str),
});
const chosen = record<ChosenTarget>({
  mod_id: str,
  side,
  desecrated: bool,
  essence: nullable(str),
  text: str,
  floor: nullable(uint),
  floor_in_force: uint,
  best_tier: uint,
  odds: optional(str),
});
/** A split removal's outcome holds step lines: checked through this, defined below. */
const outcome: Check = (v, p, out) => outcomeFields(v, p, out);
const stepLine = record<StepLineView>({
  id: str,
  number: uint,
  instruction: str,
  targets: list(str),
  uses: list(str),
  odds: nullable(str),
  odds_detail: nullable(str),
  fallback: nullable(str),
  blocker: nullable(str),
  survival: nullable(str),
  tries: nullable(str),
  risk: nullable(str),
  note: nullable(str),
  reach: nullable(str),
  outcomes: list(outcome),
  cost: optional(str),
  mark_loss: optional(str),
  mark_warning: optional(str),
  last_resort: optional(record<LastResortStepView>({ chance: str, chance_detail: str, miss: str })),
  forge: optional(record<ForgeStepView>({ warning: str, outcomes: list(str) })),
});
const outcomeFields = record<OutcomeView>({ text: str, steps: list(stepLine), rejected: nullable(str) });
const fracturedBaseEntry = record<FracturedBaseEntry>({ mod_id: str, text: str, result: str, route: nullable(str) });
const routeChoice = record<RouteChoice>({ number: uint, blueprint: str, name: str, chance: str, recommended: bool });
const routeCost = record<RouteCostView>({
  text: str,
  basis: nullable(str),
  amounts: list(record<CostAmountView>({ unit: str, amount: str })),
  at_least: bool,
  detail: list(str),
  breakdown: list(record<CostShareView>({ name: str, uses: nullable(str), price: str, share: str })),
  complete: bool,
  thin: nullable(str),
});
const fractureOffer = record<FractureOfferView>({
  odds: str,
  text: str,
  detail: str,
  targets: list(record<FractureTargetView>({ mod_id: str, text: str, odds: str })),
  miss: nullable(str),
  routes: list(record<FractureRouteView>({ number: uint, blueprint: str, chance: str, previewed: bool })),
});
const proposalCostLine = record<ProposalCostLineView>({
  label: str,
  text: str,
  amounts: list(record<CostAmountView>({ unit: str, amount: str })),
  at_least: bool,
  words: nullable(str),
});
const proposalColumn = {
  blueprint: str,
  title: str,
  chance: str,
  chance_words: str,
  chance_detail: str,
  uses_basis: nullable(str),
  average_uses: list(record<ProposalUseView>({ name: str, count: str })),
  first_step: str,
  cost: optional(routeCost),
  least: optional(proposalCostLine),
  to_finish: optional(proposalCostLine),
};
const proposal = record<RouteProposalView>({
  lead: str,
  text: str,
  gained: list(record<ProposalGainedView>({ mod_id: str, text: str })),
  current: record<ProposalColumnView>(proposalColumn),
  current_line: str,
  alternatives: list(
    record<ProposalAlternativeView>({
      ...proposalColumn,
      kind: oneOf(PROPOSAL_KINDS),
      better: str,
      mark: nullable(str),
      odds: nullable(str),
      text: nullable(str),
      detail: nullable(str),
    }),
  ),
  note: str,
  cost_off: optional(str),
});
const markCost = record<MarkCostView>({ label: str, text: str, detail: list(str) });
const markOffer = record<MarkOfferView>({
  blueprint: str,
  lead: str,
  frees: str,
  retry: str,
  risks: list(record<MarkRiskView>({ text: str, warning: bool })),
  last: str,
  warning: str,
  marked: optional(markCost),
  kept: optional(markCost),
  cost_off: optional(str),
  note: str,
});
const lastResortOffer = record<LastResortOfferView>({
  blueprint: str,
  lead: str,
  chance: str,
  chance_detail: str,
  miss: str,
  warning: str,
  marked: optional(markCost),
  kept: optional(markCost),
  cost_off: optional(str),
  note: str,
});
const bloodforged = record<BloodforgedChoices>({
  note: str,
  choices: list(record<BloodforgedChoiceView>({ mod_id: str, side, text: str, odds: str, disabled: nullable(str) })),
});
const planning = record<PlanningView>({
  item,
  choices: record<TargetChoices>({
    prefixes: list(choice),
    suffixes: list(choice),
    desecrated: list(choice),
    essence: list(choice),
    bloodforged: optional(bloodforged),
  }),
  targets: list(chosen),
  blocked: record<CraftBlockedView>({
    blocked: list(record<CraftBlockedEntry>({ id: str, name: str, from: oneOf(BLOCKED_FROM) })),
    allowed: list(catalogueEntry),
  }),
  preview: nullable(
    record<PreviewView>({
      route: nullable(
        record<RouteView>({
          blueprint: str,
          name: str,
          source: str,
          steps: list(stepLine),
          chance: str,
          chance_words: str,
          chance_detail: str,
          uses: nullable(str),
          cost: optional(routeCost),
        }),
      ),
      route_number: nullable(uint),
      routes: list(routeChoice),
      other_routes: list(routeChoice),
      rejected: list(record<RejectedLine>({ blueprint: str, name: str, reason: str })),
      relaxation: nullable(record<RelaxationView>({ text: str, mod_id: str, from: uint, to: uint, currency: str })),
      fractured: nullable(record<NoticeView>({ text: str, warning: bool })),
      recommendation: nullable(record<RecommendationView>({ route: nullable(uint), text: str, by_cost: optional(bool) })),
      fractured_base: nullable(record<FracturedBaseView>({ headline: nullable(fracturedBaseEntry), others: list(fracturedBaseEntry), note: str })),
      fracture_offer: optional(fractureOffer),
    }),
  ),
  can_accept: bool,
  imaginary: optional(record<ImaginaryView>({ routes_note: str, start_off: str })),
  base_price: optional(str),
});
const historyEntry = record<HistoryEntry>({
  number: uint,
  step: str,
  instruction: str,
  result: oneOf(OUTCOME_WORDS),
  summary: str,
  source: oneOf(OUTCOME_SOURCES),
});
const watchLine = record<WatchLineView>({ text: str, warning: bool });
const guiding = record<GuidingView>({
  item,
  blueprint: str,
  route_name: str,
  status: oneOf(GUIDE_STATUSES),
  step: nullable(record<CurrentStepView>({ step: stepLine, on_hit: str, on_miss: str, try_number: uint })),
  reasons: list(str),
  history: list(historyEntry),
  watch: nullable(watchLine),
  proposal: optional(proposal),
  mark_offer: optional(markOffer),
  last_resort_offer: optional(lastResortOffer),
});
const overlay = record<OverlayView>({
  visible: bool,
  position: oneOf(OVERLAY_POSITIONS),
  guide: nullable(
    record<OverlayGuide>({
      status: oneOf(GUIDE_STATUSES),
      route_name: str,
      step_number: nullable(uint),
      try_number: nullable(uint),
      instruction: str,
      uses: list(str),
      odds: nullable(str),
      odds_warning: bool,
      why: nullable(str),
      on_hit: nullable(str),
      on_miss: nullable(str),
      last: nullable(historyEntry),
      watch: nullable(watchLine),
    }),
  ),
});
const craftFields = record<CraftView>({
  mode: oneOf(CRAFT_MODES),
  refusal: nullable(str),
  planning: nullable(planning),
  guiding: nullable(guiding),
  plan_base: nullable(
    record<PlanBaseView>({
      classes: list(str),
      bases: list(str),
      class: nullable(str),
      base: nullable(str),
      item_level: uint,
      default_item_level: uint,
    }),
  ),
});
/** The fields, then the two rules they carry together: the mode names the one part that is set, and the picker is there except while guiding. */
const craft: Check = (v, p, out) => {
  const before = out.length;
  craftFields(v, p, out);
  if (out.length > before) return;
  const c = v as CraftView;
  const set = { refused: c.refusal !== null, planning: c.planning !== null, guiding: c.guiding !== null };
  for (const [part, present] of Object.entries(set)) {
    if (present !== (c.mode === part)) out.push(`${p}.${part === 'refused' ? 'refusal' : part}: ${present ? 'set' : 'missing'} in mode ${c.mode}`);
  }
  if ((c.plan_base === null) !== (c.mode === 'guiding')) out.push(`${p}.plan_base: ${c.plan_base ? 'set' : 'missing'} in mode ${c.mode}`);
};

const tradeMod = record<TradeModView>({
  mod_id: str,
  side,
  text: str,
  floors: list(floorOption),
  picked: bool,
  floor: nullable(uint),
  weight: str,
  weight_source: oneOf(TRADE_WEIGHT_SOURCES),
  default_reason: nullable(str),
  weight_from: nullable(str),
  fractured_reason: nullable(str),
  lacked_by: list(str),
});
const trade = record<TradeView>({
  selection: record<TradeSelection>({
    open: bool,
    class: nullable(str),
    bases: list(str),
    any_base: bool,
    item_level: nullable(uint),
    picks: list(record<TradePickChoice>({ mod_id: str, floor: nullable(uint) })),
    both_slots: bool,
    search_for: oneOf(TRADE_SEARCH_FOR),
    strength: oneOf(START_STRENGTHS),
  }),
  classes: list(str),
  bases: list(str),
  can_add_base: bool,
  base_limit: nullable(str),
  prefixes: list(tradeMod),
  suffixes: list(tradeMod),
  not_searchable: list(record<TradeUnsearchableView>({ mod_id: str, side, text: str, reason: str })),
  craft_mods: list(tradeMod),
  craft_mods_help: nullable(str),
  can_pick: bool,
  pick_limit: nullable(str),
  count_line: nullable(str),
  search_notes: list(str),
  suggested_item_level: nullable(uint),
  league: str,
  league_note: nullable(str),
  searches: list(record<TradeBaseView>({ base: str, link: nullable(str), why_not: nullable(str), asks: nullable(str) })),
  skip_line: nullable(str),
  link: nullable(str),
  can_search: bool,
  why_not: nullable(statusLine),
});

const prices = record<PricesView>({
  state: oneOf(PRICES_STATES),
  line: str,
  league: nullable(str),
  hour: nullable(uint),
  league_changed: bool,
  priced: uint,
});

const view = record<View>({
  theme,
  hotkey: str,
  grab: nullable(grab),
  status: nullable(statusLine),
  overlay,
  update_available: nullable(str),
  craft,
  trade,
  prices: optional(prices),
});

/** Every way `value` differs from a `View`; empty when it is one. */
export function viewProblems(value: unknown): string[] {
  const out: string[] = [];
  view(value, 'view', out);
  return out;
}

const catalogue = list(record<CatalogueGroup>({ kind: str, label: str, entries: list(catalogueEntry) }));

/** Every way `value` differs from `get_catalogue`'s answer; empty when it is one. */
export function catalogueProblems(value: unknown): string[] {
  const out: string[] = [];
  catalogue(value, 'catalogue', out);
  return out;
}

export function isView(value: unknown): value is View {
  return viewProblems(value).length === 0;
}
