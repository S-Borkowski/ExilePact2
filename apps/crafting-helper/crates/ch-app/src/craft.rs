//! The craft window: its state ([`Craft`], kept in `App`'s state, in memory
//! only, never saved and never logged as text), what a grab does to it, its
//! commands' rules, and the view of it ([`CraftView`]) built from the
//! shipped engine's plan, guide and outcomes.
//!
//! The four modes ([`CraftMode`]): none (nothing grabbed), refused (the last
//! grab is not an item the engine plans for), planning (a grabbed item, or
//! one nobody holds) and guiding.
//!
//! - **A grab** that passes M3's checks, in none, refused or planning,
//!   becomes the planning item when the engine plans for it: the targets
//!   still valid for it are kept, the others dropped, and the item's own
//!   explicit modifiers not already among them are ticked after them, each
//!   with its floor at the tier it has (so each starts met); one the
//!   validity check below refuses, or one with no data modifier yet (an
//!   unrevealed desecrated one), is left out silently. Otherwise the mode is
//!   refused, with the reason in words. While guiding it is the "after" of
//!   the current step: the engine classifies the change from the item the
//!   step was shown on, the history grows and the guide moves on. A grab
//!   whose text equals the item the step was shown on is not an outcome,
//!   and one that is not a plannable item leaves the guide as it is.
//! - **An imaginary item** ([`Craft::plan_base`]): in any mode but guiding,
//!   a class, a base type and an item level become the planning item, a
//!   white one `ch_engine::planned_item` builds, by the rules of a grab: the
//!   targets still valid are kept, the others counted as dropped, and it has
//!   no modifiers of its own to tick. It is planned as any item is, but it
//!   cannot be guided: there is no item to watch. The first item the engine
//!   plans for that is grabbed after it is the base bought for this craft:
//!   it keeps this craft's blocked list, even with a refused grab between,
//!   and its own modifiers are not ticked, as nobody asked for them. Every
//!   later grab is as above. A name with several entries in the data uses
//!   the first. No text is kept of the item, and neither its class nor its
//!   base is logged.
//! - **A change read from the screen** ([`Craft::screen_change`]), with an
//!   active guide: classified the same way; a hit or a miss is kept with
//!   the screen as its source and the read item (which has no copied text)
//!   as the item now; an unexpected change keeps nothing. A grab after it
//!   whose rarity and explicit modifiers (ids and tiers) are the read
//!   item's is not an outcome and replaces it. When either item came from
//!   the screen, both are compared with their explicit lines written from
//!   template and values, since only a grab's lines carry ranges.
//! - **The targets** (`set_targets`): the whole list, each a modifier the
//!   base can roll at the item level with no floor ("as high as possible")
//!   or one of the tiers it reaches; anything else refuses the list whole.
//!   Repeats are dropped. Since 1.0.2 a target with no floor is flexible
//!   (`ch_engine::Target::flexible`): its floor in force is the best tier,
//!   or the lower tier the best usable essence, alloy or liquid emotion adds
//!   with the craft's blocked list ([`resolved_targets`] writes it in for
//!   the engine and every line), and its option says so
//!   (`As high as possible (T1, T3 accepted)`, [`floor_options`]).
//! - **A Bloodforged target** (1.0.5,
//!   docs/models/crafting-slots-spec.md § "A Bloodforged target"): the
//!   class's Bloodforged modifiers are a group of their own, each row with
//!   the engine's reason it cannot be chosen
//!   (`ch_engine::bloodforged_choices`) or its side's limit, and `odds
//!   unknown` where a chance would stand. It has one tier, so it takes no
//!   floor. Choosing one turns the last-resort switch on wherever this
//!   craft is planned ([`switches`]), and the status line says it needs a
//!   Bloodmark. One the item already has fractured is no target by itself,
//!   and the trade search leaves it out.
//! - **A side's limit** ([`side_counts`]): the item's prefix and suffix
//!   limits as a rare, read from the item (a Dusk or Gloam implicit, a
//!   Contempt emotion). A side counts its chosen targets (a desecrated one
//!   on the side its data gives) and the item's modifiers no target names
//!   that a route cannot take off (fractured, unrevealed). Every unchosen
//!   choice on a full side carries why (`Prefixes full: 2 on the item + 1
//!   chosen = 3 of 3`); a chosen one never does, so it can be unticked. A
//!   list past a limit is refused whole (`Prefixes over the limit: ...`),
//!   and a grab keeps the targets in list order while their side has room,
//!   the others counted as dropped, then ticks the item's own modifiers
//!   that still fit.
//! - **The blocked list of a craft** (`set_craft_blocked`): the craft keeps
//!   its own additions to the Settings list and its own exceptions from it,
//!   so the effective list is the Settings list plus the additions minus the
//!   exceptions, and a Settings change made meanwhile still reaches it. Both
//!   clear when a grab or a planned base starts planning from none or
//!   refused (but see the imaginary item).
//! - **The preview**: with targets, the engine's first applicable route, or
//!   the one `choose_route` picked while it still applies, the other
//!   applicable routes, or every blueprint's rejection when none applies.
//!   The route view carries what the route targets and what to do, never
//!   the blueprint's `notes`.
//!   `accept_craft` starts the guide on the previewed route; `end_craft`
//!   goes back to planning on the latest item, targets and blocked changes
//!   kept, history cleared. No status line names the blueprint (the
//!   recipe is the app's); the diag lines name it by id.
//! - **Whittle or annul, by level** ([`annulment_by_level`]): a removal
//!   step that offers Omen of Whittling with a Chaos Orb and then a plain
//!   Orb of Annulment is shown, wherever a step is shown (the route's list,
//!   the current step, the overlay, History), as the whittle when the
//!   engine's whittle is a certain hit (the lowest-level modifier is
//!   unwanted), and otherwise as the annulment, which the engine takes with
//!   Omen of Whittling added to the list: its action and odds are the
//!   engine's, and it has no fallback line. The annulment blocked for the
//!   craft keeps the whittle. Only in a listed blueprint in which every step
//!   that names Whittling is such a step. The result is judged against the
//!   way the app named, on a copy of the guide with the longer list that
//!   gets the guide's own list back before anything is kept; the next step
//!   is decided again on the next item.
//! - **A state-ordered route** (`order = "state"`): the engine picks each
//!   step from the item, and its pick is final (no whittle or annul by
//!   level). The preview is the engine's projection, numbered in its order;
//!   while guiding, "Step <n>" counts the steps in the order the craft takes
//!   them ([`state_step_number`]). The hit line names the projection's next
//!   step, on the item now, and the miss line says the item picks the next
//!   step ([`state_branch_lines`]). A fallback line shows only when a
//!   blocked id passed an earlier alternative over ([`fallback_line`]), or
//!   when the step was taken in place of the last target's desecration,
//!   saying why ([`desecration_fallback_line`]).
//!
//! - **Odds and chance in short** (1.0.2): a step's odds are the percent or
//!   word alone ([`odds_percent`]), the basis, sources and dates or the
//!   unknown reason beside them ([`odds_detail`]); the route's chance is
//!   the route select's form ([`chance_short`]), the rest of
//!   [`chance_line`] beside it ([`chance_detail`]).
//! - **The average cost** (`ui-design.md` § "Average cost"), only with *Show
//!   average cost* on and the hour's prices read ([`Costing`]): each step's
//!   cost ([`step_cost_line`]), the route's, per finished item or per attempt,
//!   `at least` for a partial total, with what it counts and leaves out and a
//!   per-currency breakdown beside it ([`route_cost_view`],
//!   `ch_engine::cost::three_units`), and the reroll routes compared by cost
//!   when every currency of both has a price, all worked by
//!   `ch_engine::cost`. Since 1.0.5 each is written once, as one amount
//!   carried between the Divine, Chaos and Exalted Orb at the view's one
//!   price snapshot ([`Costing::carried`]: `1 Divine, 3 Chaos, 15 Exalted`);
//!   the breakdown and the base price stay in Exalted Orbs.
//! - **From a fractured base** (1.0.2, [`fractured_base_view`]): in planning
//!   with a route, for an item with no fractured modifier, the route and its
//!   cost (or chance) from a base with each target already fractured, the
//!   best route first (ties to the hardest target), a base that could not
//!   be built or planned with its reason, and [`FRACTURED_BASE_NOTE`].
//!   The base price (`set_base_price`) is the craft's, in memory only: a
//!   grab outside guiding or a planned base clears it, and it is never
//!   saved.
//! - **The fracture offer** (1.0.2, [`fracture_offer_view`]): in planning,
//!   when the engine's plan holds a route whose first step is the
//!   Fracturing Orb (`fracture-first`, `chaos-reroll-fracture-first`), the
//!   orb on the item in hand read as a gamble from
//!   `ch_engine::Engine::fracture_gamble`: the odds it fractures a target,
//!   each target's own share, what a miss fractures instead, and a detail
//!   that labels the equal picks a simulator reading
//!   ([`FRACTURE_EQUALLY_LIKELY`]); then those routes with their numbers and
//!   short chances, `choose_route` previewing each. The route order and
//!   the recommendation are untouched. Absent with the orb blocked or with
//!   no such route. An offer that was due but withheld logs `craft:
//!   fracture offer withheld: ` with the engine's refusal of the gamble,
//!   or `gamble does not fit`.
//! - **A better route while guiding** (1.0.2, [`proposal_view`],
//!   docs/models/crafting-slots-spec.md § "A better route while guiding"):
//!   a hit or a miss, from a grab or the screen alike, that gained a target
//!   its step was not aiming at, or the harder of the targets it aimed at
//!   (`ch_engine::Engine::windfalls`), raises a proposal while the guide is
//!   still active; an unexpected change, replan and done raise none. Its
//!   readings of the item now (the remainder of the guide's route, the
//!   other routes, the Fracturing Orb) are worked out once, when it is
//!   raised. It is shown only with at least one alternative better than
//!   finishing the route from the item now: more likely (beyond the
//!   engine's tolerance), or, with the cost on, cheaper per finished item,
//!   no base price counted in either ([`PROPOSAL_NOTE`]). The best route
//!   that fractures first (only when the orb can fracture a gained target)
//!   and the best other route are the alternatives; the fracture column,
//!   titled for the gained target, says its route is better `whichever
//!   target the orb fractures`, since its chance and cost are the route's
//!   over the whole pool. The guide never
//!   switches by itself: [`Craft::switch_route`] starts the chosen route on
//!   the item now, history cleared; [`Craft::keep_route`] dismisses it; the
//!   next outcome replaces it, and a refusal leaves the craft unchanged.
//!   A step's aims are the targets of the step shown, or of the guide's
//!   next step, when its id is the outcome's step; when neither is, the
//!   aims are unknown and no windfall is read (an empty list would call
//!   every gain unaimed). Each kept outcome whose reading found a windfall
//!   logs, after its `craft: <hit|miss> at <step>` line, `craft: windfall
//!   <mod id> <unaimed|harder>[, ...]; ` and what the proposal came to
//!   (`proposal: shown <n>`; `proposal: none better (compared <blueprint
//!   id> by <cost|chance>[, ...])`, the candidate of each kind the
//!   proposal compared, the fracture kind first, as [`best_route`] picked
//!   and ranked it, or `(compared no route)`; `proposal: none better (the
//!   remainder's chance is unknown)`; `remainder refused: <why>`), with
//!   `; fracture gamble refused: <why>` when the orb's reading was
//!   refused; `craft: windfalls refused: <why>` when the engine refused
//!   the reading, and `craft: windfalls not read at <step>: aims unknown`
//!   ([`Craft::windfall_line`]). Mod ids, step ids and the engine's words
//!   only, never item text.
//! - **Catalysts** (1.0.7; docs/models/crafting-slots-spec.md § "Catalysing
//!   Exaltation in state order"): with *Show average cost* on and the prices
//!   read, the preview and the start take the plan
//!   `ch_engine::Engine::plan_priced` picks, which may slam with catalysts
//!   and Omen of Catalysing Exaltation; the guide holds the choice to the
//!   craft's end. The step is one: a grab after the catalysts and before the
//!   orb, whose modifiers are all as they were, changes nothing.
//! - **The offer to mark a modifier** (1.0.4, and 1.0.5 for the last
//!   resort; [`crate::marks`], docs/models/crafting-slots-spec.md § "Marks
//!   as recovery" and § "The last-resort mark"): after a kept outcome that
//!   leaves the guide active or stuck, the engine says whether the craft's
//!   marks switch, or else its last-resort switch, both held by the guide
//!   and off when a craft starts (a Bloodforged target starts it with the
//!   last resort on), would make a mark step the next one.
//!   [`Craft::switch_route`] with the guide's own blueprint takes the offer
//!   (no proposal ever names that blueprint): that switch goes on and the
//!   route is planned again from the item, history cleared.
//!   [`Craft::keep_route`] dismisses it with any proposal shown; the next
//!   kept outcome replaces or clears it. Wherever the guide's blocked list
//!   plans something, its switches do too. An outcome that raised one logs
//!   `craft: mark offered: <currency id>` or `craft: last resort offered:
//!   <currency id>`, one whose reading was refused `craft: mark offer
//!   refused: <why>` ([`Craft::offer_line`]).
//!
//! The copy marked Rust's in `docs/crafting-helper/ui-design.md` §
//! "Rust-produced copy" is made here: a step's instruction and target
//! modifiers ([`step_instruction`], [`step_targets`]), [`odds_words`]
//! (shown split, [`odds_percent`] and [`odds_detail`]), [`chance_short`]
//! and [`chance_detail`], the cost lines, the fracture offer's and the
//! proposal's words ([`fracture_offer_view`], [`proposal_view`]),
//! a reveal step's [`blocker_line`], an essence's or alloy's [`survival_line`], [`fallback_line`], [`desecration_fallback_line`], [`floor_options`], the branch lines
//! ([`branch_lines`], [`state_branch_lines`]) and the history summary
//! ([`summary`]).

use std::collections::BTreeMap;

use ch_engine::ch_blueprint::catalogue::{
    bones_for, Currency, Effect, ItemGroup, OmenChange, OmenFits, EXALTED_ORBS, GREATER_OMEN,
    LORD_OMEN, SIDE_OMEN, SIMULATOR_LABEL,
};
use ch_engine::ch_blueprint::{Blueprint, Goal, Order, Side, Step, Transition};
use ch_engine::ch_data::{
    self, BloodforgedMod, ClassData, JoinedMod, Kind, Odds, Poe2dbWeights, Section, ValidMod, WeightSources,
};
use ch_engine::ch_item::{self, Item, Rarity};
use ch_engine::chain::TOLERANCE;
use ch_engine::cost::{self, BasePrice, Basis, Carried, LeftOut, NoPart, Per, PriceBook, Unpriced, NOT_ITEMS};
use ch_engine::{
    bloodforged_choices, catalogue_item, default_item_level, needs_last_resort, planned_item, BaseBuilder, BlockerAdvice, BlockerMod, BlockerPick, ChanceLabel, ChosenAction, Engine,
    EssenceSwap, FractureGamble, GambleTarget, Guide, Next, Outcome, OutcomeKind, Placed, Plan, Recommendation, Refusal, Route,
    Started, Status, StepMiss, StepView, SwapMod, SwapRefusal, Switches, Target, WantedMod, Windfall, WindfallWhy,
};
use ch_watch::StepChange;

use crate::marks::{self, Offered};
use crate::prices::{NoPrice, Prices};
use crate::settings::CatalogueEntry;
use crate::trade::{CraftPlan, CraftTargets};
use crate::view::{
    BlockedFrom, BloodforgedChoiceView, BloodforgedChoices, ChosenTarget, CostAmountView, CostShareView, CraftBlockedEntry, CraftBlockedView,
    CraftItemView, CraftMode, CraftView, CurrentStepView, FloorOption, GuideStatusView, GuidingView, HistoryEntry,
    FractureOfferView, FractureRouteView, FractureTargetView,
    FracturedBaseEntry, FracturedBaseView, ImaginaryView, ItemModView, ModSide, NoticeView, OutcomeSource, OutcomeView, OutcomeWord, PlanBaseView, PlanningView,
    PreviewView, ProposalAlternativeView, ProposalColumnView, ProposalGainedView, ProposalKind,
    ProposalCostLineView, ProposalUseView, RecommendationView, RejectedLine, RelaxationView, RouteChoice, RouteCostView, RouteProposalView,
    RouteView, StepLineView, TargetChoice, TargetChoices,
};

/// Craft of Exile's Path of Exile 2 calculator, opened in the default
/// browser by `open_craft_of_exile` alone. The only other address the app
/// opens is the trade search link (`crate::trade::TRADE_SEARCH_URL`).
pub const CRAFT_OF_EXILE_URL: &str = "https://beta.craftofexile.com/?game=poe2";

/// The item levels a planned base may have.
const PLAN_LEVELS: std::ops::RangeInclusive<u32> = 1..=100;

/// What the planning view of an item nobody holds says of it.
pub const IMAGINARY_NOTE: &str = "You do not hold this item. These routes start from a white one: a base you buy gets its own routes when you grab it.";

/// Why an item nobody holds cannot be guided, as a refusal's reason.
const NOTHING_TO_GUIDE: &str = "there is no item to guide yet: buy the base, then grab it";

/// An item the engine plans for: grabbed (its text and the item parsed from
/// it), read from the screen, or built from a base (the item alone).
#[derive(Debug, Clone)]
pub(crate) struct Grabbed {
    /// The normalised text (as the grab keeps it); `None` for an item the
    /// screen watch read or `plan_base` built, which has no copied text.
    text: Option<String>,
    item: Item,
}

/// A started route.
#[derive(Debug, Clone)]
pub(crate) struct Guiding {
    guide: Guide,
    route: Route,
    /// The item the current step was shown on: the latest one grabbed, or
    /// the latest hit or miss read from the screen.
    item: Grabbed,
    /// What the engine said to do next, on `item`.
    next: Next,
    history: Vec<HistoryEntry>,
    /// The windfalls of the last kept outcome (1.0.2): what a proposal of a
    /// better route is built from ([`proposal_view`]). The next kept
    /// outcome replaces it, `keep_route` and a switch clear it.
    proposal: Option<Raised>,
    /// What the last kept outcome's windfall reading came to, for its
    /// `diag.log` line ([`Craft::windfall_line`]).
    reading: Reading,
    /// The offer to mark a missed modifier (1.0.4), or one as a last resort
    /// (1.0.5), the last kept outcome raised, or why none can be made. The
    /// next kept outcome replaces it, `keep_route` and a switch clear it.
    offer: Result<Option<Offered>, String>,
}

impl Guiding {
    /// A route just started on `item`, nothing proposed or offered; its
    /// history is empty (a state-ordered route numbers its steps from it).
    fn on(started: Started, item: Grabbed) -> Guiding {
        let Started { guide, route, next } = started;
        Guiding {
            guide,
            route,
            item,
            next,
            history: Vec::new(),
            proposal: None,
            reading: Reading::Quiet,
            offer: Ok(None),
        }
    }
}

/// What a kept outcome's windfall reading came to ([`keep`]), for the line
/// [`Craft::windfall_line`] writes to `diag.log`.
#[derive(Debug, Clone, Default)]
enum Reading {
    /// No windfall found, or none read on a guide no longer active: no
    /// line.
    #[default]
    Quiet,
    /// Neither the step shown nor the guide's next step is the outcome's
    /// step, so the targets it aimed at are unknown: nothing was read.
    AimsUnknown { step: String },
    /// `ch_engine::Engine::windfalls` refused, with its words.
    Refused(String),
    /// Windfalls found: [`Guiding::proposal`] holds them.
    Found,
}

/// A hit or a miss that gained targets its step did not plan on
/// (`ch_engine::Engine::windfalls`), kept until the next outcome, with the
/// engine's readings of the item it left that a proposal compares: worked
/// out once, as the item, the targets and the blocked list do not change
/// until the next outcome. The prices are read when the view is built.
#[derive(Debug, Clone)]
struct Raised {
    windfalls: Vec<Windfall>,
    /// The guide's own blueprint from the item now (`Engine::remainder`).
    rest: Option<Route>,
    /// Why the engine refused the remainder, in its words.
    rest_refused: Option<String>,
    /// The engine's routes for the item now, the guide's blueprint left
    /// out, in plan order.
    others: Vec<Route>,
    /// The Fracturing Orb on the item now, when it fits.
    gamble: Option<FractureGamble>,
    /// Why the engine refused to read the Fracturing Orb on the item now,
    /// in its words.
    gamble_refused: Option<String>,
}

impl Raised {
    /// The readings for `windfalls` on `item`, with `guide`'s targets and
    /// blocked list.
    fn new(engine: &Engine, guide: &Guide, item: &Item, windfalls: Vec<Windfall>) -> Raised {
        let (targets, blocked) = (&guide.targets, &guide.blocked);
        let (rest, rest_refused) = match engine.remainder(guide, item) {
            Ok(route) => (Some(route), None),
            Err(why) => (None, Some(why.to_string())),
        };
        let (gamble, gamble_refused) = match engine.fracture_gamble(item, targets, blocked) {
            Ok(gamble) => (gamble, None),
            Err(why) => (None, Some(why.to_string())),
        };
        Raised {
            windfalls,
            rest,
            rest_refused,
            gamble,
            gamble_refused,
            others: engine
                .plan_with(item, targets, blocked, guide.switches())
                .map(|plan| {
                    plan.routes
                        .into_iter()
                        .filter(|r| r.blueprint != guide.blueprint)
                        .collect()
                })
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) enum Mode {
    #[default]
    None,
    Refused(String),
    Planning(Box<Grabbed>),
    Guiding(Box<Guiding>),
}

/// The craft's state.
#[derive(Debug, Clone, Default)]
pub(crate) struct Craft {
    pub(crate) mode: Mode,
    /// The chosen targets, in the order chosen.
    targets: Vec<Target>,
    /// The route `choose_route` picked; previewed while it applies.
    chosen_route: Option<String>,
    /// This craft's additions to the Settings blocked list.
    added: Vec<String>,
    /// The Settings ids this craft allows.
    excepted: Vec<String>,
    /// The base price typed for this craft (`set_base_price`); cleared by
    /// a grab outside guiding or a planned base, never saved.
    base_price: Option<BasePrice>,
    /// The craft was planned on an item nobody holds, and no item the engine
    /// plans for was grabbed since: in planning, the planning item is that
    /// one. A refused grab leaves it set, so that the bought base is still
    /// known as one.
    imaginary: bool,
    /// What the picker of *Plan without an item* holds; cleared by a grab
    /// that starts planning.
    pick: BasePick,
    /// How the fractured-base note builds its bases: a test's builder
    /// (`crate::App::set_fractured_base_builder`), or `None` for
    /// `ch_engine::fractured_base_item`.
    pub(crate) base_builder: Option<BaseBuilder>,
}

/// The choice in the picker of *Plan without an item*, every part of it
/// checked against the data ([`Craft::plan_base`]).
#[derive(Debug, Clone, Default)]
struct BasePick {
    class: Option<&'static ClassData>,
    /// The base type planned, one of `class`'s.
    base: Option<String>,
    /// `None`: the default level.
    item_level: Option<u32>,
}

impl BasePick {
    fn view(&self) -> PlanBaseView {
        let mut bases: Vec<String> = Vec::new();
        for b in self.class.iter().flat_map(|c| &c.bases) {
            if !bases.contains(&b.name) {
                bases.push(b.name.clone());
            }
        }
        let default = default_item_level();
        PlanBaseView {
            classes: ch_data::index().classes.iter().map(|c| c.class.clone()).collect(),
            bases,
            class: self.class.map(|c| c.class.clone()),
            base: self.base.clone(),
            item_level: self.item_level.unwrap_or(default),
            default_item_level: default,
        }
    }
}

/// What the costs read, with *Show average cost* on: the hour's prices by
/// catalogue id when they were read with trades in them, and how many of
/// each thinly traded item traded.
#[derive(Debug, Clone, Default)]
pub(crate) struct Costing {
    book: Option<PriceBook>,
    thin: BTreeMap<String, u64>,
    /// Why the Chaos or Divine Orb has no price, for the orb a carried
    /// amount leaves out.
    missing: BTreeMap<String, NoPrice>,
}

impl Costing {
    /// From this open's prices; `None`: nothing read, or no trades.
    pub(crate) fn new(prices: Option<&Prices>) -> Costing {
        let Some(p) = prices.filter(|p| p.traded()) else {
            return Costing::default();
        };
        let priced = p.items.iter().filter_map(|(id, ip)| {
            ip.price
                .filter(|x| x.is_finite() && *x > 0.0)
                .map(|x| (id.clone(), x))
        });
        Costing {
            book: PriceBook::new(priced.collect()).ok(),
            thin: p
                .items
                .iter()
                .filter(|(_, ip)| ip.thin && ip.price.is_some())
                .map(|(id, ip)| (id.clone(), ip.traded.unwrap_or(0)))
                .collect(),
            missing: [cost::CHAOS_ORB, cost::DIVINE_ORB]
                .iter()
                .filter_map(|id| {
                    let reason = p.items.get(*id).map_or(Some(NoPrice::NoMarket), |ip| {
                        ip.price.is_none().then_some(ip.reason).flatten()
                    })?;
                    Some((id.to_string(), reason))
                })
                .collect(),
        }
    }

    /// `exalted` as one amount carried between the orbs at this open's
    /// prices (`ch_engine::cost::carried`): the one way a cost of the view
    /// is written, so every amount of a view uses the same rates. `None`
    /// with no prices, and for an amount of 0, which is no cost line.
    fn carried(&self, exalted: f64) -> Option<Carried> {
        let book = self.book.as_ref()?;
        cost::carried(exalted, book.get(cost::CHAOS_ORB), book.get(cost::DIVINE_ORB))
    }
}

/// What a grab did to the craft, for the status line and `diag.log`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GrabEffect {
    /// It is the planning item; how many targets it dropped.
    Planning { dropped: usize },
    /// It cannot be planned: mode refused.
    Refused,
    /// While guiding: the item the step was shown on, again, or that item
    /// with only the quality a slam's catalysts gave it.
    Unchanged,
    /// While guiding: not a plannable item, or the guide is not waiting
    /// for a step's result; the guide is as it was.
    Ignored(String),
    /// While guiding: the item the screen watch read, grabbed: the same
    /// rarity and explicit modifiers (ids and tiers). The grabbed item
    /// replaces it; not an outcome.
    MatchesScreen,
    /// While guiding: the change was classified.
    Observed {
        result: OutcomeWord,
        step: String,
        summary: String,
    },
}

/// What a change the screen watch read twice alike did to the craft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScreenEffect {
    /// Not guiding an active guide, or no engine: nothing changed.
    Ignored,
    /// A hit or a miss, kept as a grab's would be (with the screen as its
    /// source).
    Kept {
        result: OutcomeWord,
        step: String,
        summary: String,
    },
    /// A change the guide did not expect at `step`: nothing kept.
    Unexpected { step: String },
}

/// The result of a craft command: what to log and say, or why it was
/// refused (the craft unchanged).
pub(crate) type CommandResult = Result<Done, String>;

/// A command that went through: its `diag.log` line (no item text) and its
/// status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Done {
    pub(crate) diag: String,
    pub(crate) status: String,
}

/// Why nothing can be planned with no engine.
const NO_ENGINE: &str = "the shipped blueprints did not load, so nothing can be planned";

/// Parses `text` and checks the engine plans for the item.
fn plannable(engine: Option<&Engine>, text: &str) -> Result<Grabbed, String> {
    let engine = engine.ok_or(NO_ENGINE)?;
    let item = ch_item::parse(text)
        .map_err(|_| "the text is not an item copied with Ctrl+Alt+C in the game".to_string())?;
    engine_takes(engine, &item)?;
    Ok(Grabbed {
        text: Some(text.to_string()),
        item,
    })
}

/// The engine's refusals of the item itself, before any target is looked at.
fn engine_takes(engine: &Engine, item: &Item) -> Result<(), String> {
    // With no target the engine checks the item alone and then stops at
    // "no target": any other refusal is the item's.
    match engine.plan(item, &[], &[]) {
        Err(Refusal::NoTargets) | Ok(_) => Ok(()),
        Err(why @ Refusal::UnknownMark { .. }) => {
            Err(format!("{why}. {} {}", marks::UNKNOWN_MARK, marks::REPORT_LINE))
        }
        Err(why) => Err(why.to_string()),
    }
}

/// What the item's base can roll at its item level, and the modifiers only
/// an essence (1.0.2) or an alloy (1.0.7) adds to it there.
fn valid_mods(item: &Item) -> Vec<ValidMod<'static>> {
    let Ok((data, variant)) = ch_data::variant_of(item) else {
        return Vec::new();
    };
    let level = item.item_level.as_ref().map_or(0, |l| l.value);
    let valid = data.valid_mods(variant, level);
    valid
        .normal
        .into_iter()
        .chain(valid.desecrated)
        .chain(valid.essence)
        .collect()
}

/// The name of the essence or alloy that alone adds `m` on the item's
/// variant, for a modifier of the `essence` section. `None` for every other
/// modifier.
fn essence_only_name(item: &Item, m: &ValidMod<'_>) -> Option<String> {
    let (data, _) = ch_data::variant_of(item).ok()?;
    data.only_source(m.id).map(|e| e.name.clone())
}

/// What stands where a chance would that no source gives.
pub const ODDS_UNKNOWN: &str = "odds unknown";

/// Why a second essence- or alloy-only modifier cannot be chosen while
/// `chosen` is: an essence's modifier is crafted, an alloy's too
/// (`alloy-counts-as-crafted`, documented), and an item holds one
/// (`one-crafted-one-desecrated`, documented).
fn second_essence_only(chosen: &str) -> String {
    format!(
        "Only one modifier an essence or alloy alone adds: an item holds one crafted modifier, and {chosen} is chosen"
    )
}

/// The Bloodforged modifier `id` of the item's class and variant (1.0.5);
/// `None` for any other modifier.
fn bloodforged_of(item: &Item, id: &str) -> Option<&'static BloodforgedMod> {
    let (data, variant) = ch_data::variant_of(item).ok()?;
    data.bloodforged_on(variant).find(|m| m.id == id)
}

/// Why the Bloodforged modifier `id` cannot be a target beside `list`, in
/// the engine's words; `None` when it can, and for any other modifier.
fn bloodforged_problem(item: &Item, list: &[Target], id: &str) -> Option<String> {
    bloodforged_choices(item, list).into_iter().find(|c| c.mod_id == id)?.why_not
}

/// The switches a craft of `targets` is planned and started with: the last
/// resort is on when only a Bloodmark gives one of them, and off otherwise
/// until its offer is taken; marking a missed modifier waits for its offer.
fn switches(item: &Item, targets: &[Target]) -> Switches {
    Switches {
        marks: false,
        last_resort: needs_last_resort(item, targets),
        ..Switches::default()
    }
}

/// Whether `target` is one the item can take: a modifier its base rolls at
/// its item level, with no floor or a floor among the tiers it reaches, or a
/// Bloodforged modifier of its class, with no floor (what stands against one
/// beside the rest of the list is [`bloodforged_problem`]).
fn target_problem(item: &Item, valid: &[ValidMod<'_>], target: &Target) -> Option<String> {
    if bloodforged_of(item, &target.mod_id).is_some() {
        return target
            .floor
            .map(|_| format!("`{}` has one tier, so it takes no floor", target.mod_id));
    }
    let Some(m) = valid.iter().find(|m| m.id == target.mod_id) else {
        return Some(format!(
            "`{}` is not a modifier this item can roll",
            target.mod_id
        ));
    };
    match target.floor {
        Some(f) if !m.tiers.iter().any(|t| t.tier == f) => Some(format!(
            "T{f} is not a tier of `{}` this item level reaches",
            target.mod_id
        )),
        _ => None,
    }
}

/// The floor "As high as possible" accepts for `m` with `blocked`: the best
/// tier a usable guaranteed currency (essence, alloy, liquid emotion) adds,
/// never better than the best tier ([`ch_engine::flexible_floor`]); a
/// desecrated modifier's best tier.
fn flexible_floor_of(item: &Item, m: &ValidMod<'_>, blocked: &[String]) -> u32 {
    if m.section != Section::Normal {
        return m.best_tier;
    }
    let Ok((data, variant)) = ch_data::variant_of(item) else {
        return m.best_tier;
    };
    let level = item.item_level.as_ref().map_or(0, |l| l.value);
    ch_engine::flexible_floor(data, variant, level, m.id, m.best_tier, blocked)
}

/// The targets as the engine and every line read them: each flexible
/// floor-less target ("As high as possible", [`Target::flexible`]) with its
/// floor in force written in over this craft's blocked list, the flag
/// kept; every other target as chosen. The engine would work out the same
/// floor; writing it in lets the lines that read a floor from the list
/// agree with it.
fn resolved_targets(item: &Item, targets: &[Target], blocked: &[String]) -> Vec<Target> {
    let valid = valid_mods(item);
    targets
        .iter()
        .map(|t| {
            let mut t = t.clone();
            if t.floor.is_none() && t.flexible {
                if let Some(m) = valid.iter().find(|m| m.id == t.mod_id) {
                    t.floor = Some(flexible_floor_of(item, m, blocked));
                }
            }
            t
        })
        .collect()
}

/// One side's count against its limit, for the target choices.
#[derive(Debug, Clone, Copy)]
struct SideCount {
    /// The chosen targets on the item, and the item's modifiers no target
    /// names that a route cannot take off (fractured, unrevealed).
    on_item: usize,
    /// The chosen targets not on the item.
    chosen: usize,
    limit: usize,
}

impl SideCount {
    fn total(&self) -> usize {
        self.on_item + self.chosen
    }

    /// `<Prefixes|Suffixes> <what>: <a> on the item + <b> chosen = <a+b> of
    /// <limit>`.
    fn words(&self, kind: Kind, what: &str) -> String {
        let side = match kind {
            Kind::Prefix => "Prefixes",
            Kind::Suffix => "Suffixes",
        };
        format!(
            "{side} {what}: {} on the item + {} chosen = {} of {}",
            self.on_item,
            self.chosen,
            self.total(),
            self.limit
        )
    }
}

/// Both sides' counts.
#[derive(Debug, Clone, Copy)]
struct SideCounts {
    prefixes: SideCount,
    suffixes: SideCount,
}

impl SideCounts {
    fn on(&self, kind: Kind) -> &SideCount {
        match kind {
            Kind::Prefix => &self.prefixes,
            Kind::Suffix => &self.suffixes,
        }
    }

    fn on_mut(&mut self, kind: Kind) -> &mut SideCount {
        match kind {
            Kind::Prefix => &mut self.prefixes,
            Kind::Suffix => &mut self.suffixes,
        }
    }

    /// Why an unchosen choice on `kind`'s side is disabled: the side has
    /// reached its limit.
    fn full(&self, kind: Kind) -> Option<String> {
        let c = self.on(kind);
        (c.total() >= c.limit).then(|| c.words(kind, "full"))
    }

    /// Why a list is refused: `kind`'s side is past its limit.
    fn over(&self, kind: Kind) -> Option<String> {
        let c = self.on(kind);
        (c.total() > c.limit).then(|| c.words(kind, "over the limit"))
    }
}

/// Each side's count against the item's limit as a rare (the craft's
/// destination, whatever its rarity now; the engine's `targets-exceed-slots`
/// uses the same): the chosen targets on the side (a desecrated one on the
/// side its data gives), each once, plus the item's explicit modifiers on it
/// that no target names and a route cannot take off with an ordinary
/// removal (fractured, unrevealed). An unrevealed one holds the slot of a
/// chosen target missing from its side (it is revealed as that target), so
/// it counts only past those, as `ch-engine`'s slot count does. `None` when
/// the class has no limits.
fn side_counts(item: &Item, valid: &[ValidMod<'_>], targets: &[Target]) -> Option<SideCounts> {
    let limits = ch_data::item_affix_limits(item, &Rarity::Rare)?;
    let side = |limit| SideCount {
        on_item: 0,
        chosen: 0,
        limit,
    };
    let mut counts = SideCounts {
        prefixes: side(limits.prefixes),
        suffixes: side(limits.suffixes),
    };
    let join = ch_data::join(item);
    let on_item = |id: &str| join.mods.iter().any(|jm| joined_id(jm) == Some(id));
    for t in targets {
        let Some(kind) = kind_of(item, valid, &t.mod_id) else {
            continue;
        };
        let c = counts.on_mut(kind);
        if on_item(&t.mod_id) {
            c.on_item += 1;
        } else {
            c.chosen += 1;
        }
    }
    // The missing chosen targets an unrevealed modifier can still become.
    let mut waiting = [counts.prefixes.chosen, counts.suffixes.chosen];
    for jm in &join.mods {
        let named = joined_id(jm).is_some_and(|id| targets.iter().any(|t| t.mod_id == id));
        if !(jm.fractured || jm.unrevealed) || named {
            continue;
        }
        let open = &mut waiting[usize::from(jm.kind == Kind::Suffix)];
        if jm.unrevealed && *open > 0 {
            *open -= 1;
        } else {
            counts.on_mut(jm.kind).on_item += 1;
        }
    }
    Some(counts)
}

/// The data id of a modifier on the item, a Bloodforged one's among them.
fn joined_id(jm: &JoinedMod) -> Option<&str> {
    (jm.matched().map(|m| m.mod_id.as_str())).or(jm.bloodforged().map(|m| m.mod_id.as_str()))
}

/// The side of a modifier the item can take as a target.
fn kind_of(item: &Item, valid: &[ValidMod<'_>], id: &str) -> Option<Kind> {
    (valid.iter().find(|m| m.id == id).map(|m| m.kind))
        .or_else(|| bloodforged_of(item, id).map(|m| m.kind))
}

/// Whether `t` after `list` keeps its side within the limit. One that
/// names an unremovable modifier on the item adds nothing to the count.
fn has_room(item: &Item, valid: &[ValidMod<'_>], list: &[Target], t: &Target) -> bool {
    let Some(kind) = kind_of(item, valid, &t.mod_id) else {
        return true;
    };
    let mut with = list.to_vec();
    with.push(t.clone());
    match (
        side_counts(item, valid, list),
        side_counts(item, valid, &with),
    ) {
        (Some(without), Some(with)) => {
            let after = with.on(kind);
            after.total() <= after.limit || after.total() <= without.on(kind).total()
        }
        _ => true,
    }
}

impl Craft {
    pub(crate) fn mode(&self) -> CraftMode {
        match self.mode {
            Mode::None => CraftMode::None,
            Mode::Refused(_) => CraftMode::Refused,
            Mode::Planning(_) => CraftMode::Planning,
            Mode::Guiding(_) => CraftMode::Guiding,
        }
    }

    /// The effective blocked list: the Settings ids this craft does not
    /// allow, then this craft's additions.
    pub(crate) fn effective_blocked(&self, settings: &[String]) -> Vec<String> {
        let mut ids: Vec<String> = settings
            .iter()
            .filter(|id| !self.excepted.contains(id))
            .cloned()
            .collect();
        for id in &self.added {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids
    }

    /// A grab that passed M3's checks (see the module doc).
    pub(crate) fn grab(
        &mut self,
        engine: Option<&Engine>,
        text: &str,
        looks_like_item: bool,
    ) -> GrabEffect {
        let checked = if looks_like_item {
            plannable(engine, text)
        } else {
            Err("the text is not an item copied with Ctrl+Alt+C in the game".to_string())
        };
        if let Mode::Guiding(g) = &mut self.mode {
            let Some(engine) = engine else {
                return GrabEffect::Ignored("the shipped blueprints did not load".to_string());
            };
            return observe(engine, g, text, checked);
        }
        match checked {
            Ok(grabbed) => {
                // The base bought for an imaginary item's craft: nobody asked
                // for the modifiers it came with.
                let own = if self.imaginary {
                    Vec::new()
                } else {
                    own_targets(&grabbed.item)
                };
                let dropped = self.start_planning(grabbed, own);
                self.imaginary = false;
                self.pick = BasePick::default();
                GrabEffect::Planning { dropped }
            }
            Err(reason) => {
                self.base_price = None;
                self.mode = Mode::Refused(reason);
                GrabEffect::Refused
            }
        }
    }

    /// Makes `grabbed` the planning item: the targets it can take are kept
    /// in list order while their side has room, then those of `own` that fit
    /// and are not among them are ticked. Returns how many were dropped. The
    /// base price belonged to the craft before; this craft's blocked changes
    /// are kept when it goes on, from planning or from an imaginary item.
    fn start_planning(&mut self, grabbed: Grabbed, own: Vec<Target>) -> usize {
        self.base_price = None;
        if !matches!(self.mode, Mode::Planning(_)) && !self.imaginary {
            self.added.clear();
            self.excepted.clear();
        }
        let item = &grabbed.item;
        let valid = valid_mods(item);
        let before = self.targets.len();
        let mut kept: Vec<Target> = Vec::new();
        for t in std::mem::take(&mut self.targets) {
            if target_problem(item, &valid, &t).is_none()
                && bloodforged_problem(item, &kept, &t.mod_id).is_none()
                && has_room(item, &valid, &kept, &t)
            {
                kept.push(t);
            }
        }
        let dropped = before - kept.len();
        self.targets = kept;
        for own in own {
            let taken = self.targets.iter().any(|t| t.mod_id == own.mod_id);
            if !taken
                && target_problem(item, &valid, &own).is_none()
                && has_room(item, &valid, &self.targets, &own)
            {
                self.targets.push(own);
            }
        }
        self.mode = Mode::Planning(Box::new(grabbed));
        dropped
    }

    /// `plan_base`: a white item of `base` at `item_level` (`None`: the
    /// default) becomes the planning item, one nobody holds (see the module
    /// doc); with no `base` only the picker's class and level change, which
    /// is how the page gets a class's base types. A refusal changes nothing,
    /// and says nothing of what was sent, since it is logged.
    pub(crate) fn plan_base(
        &mut self,
        engine: Option<&Engine>,
        class: &str,
        base: Option<&str>,
        item_level: Option<u32>,
    ) -> CommandResult {
        if matches!(self.mode, Mode::Guiding(_)) {
            return Err("a craft is in progress; end it first".to_string());
        }
        let data =
            ch_data::class_data_by_name(class).ok_or("the helper crafts no such item class")?;
        if item_level.is_some_and(|l| !PLAN_LEVELS.contains(&l)) {
            return Err(format!(
                "an item level is from {} to {}",
                PLAN_LEVELS.start(),
                PLAN_LEVELS.end()
            ));
        }
        let mut pick = BasePick {
            class: Some(data),
            base: None,
            item_level,
        };
        let Some(base) = base else {
            self.pick = pick;
            return Ok(Done {
                diag: "craft: a class chosen to plan a base of".to_string(),
                status: format!("{class}: choose a base type."),
            });
        };
        if !data.bases.iter().any(|b| b.name == base) {
            return Err("this item class has no such base type".to_string());
        }
        let engine = engine.ok_or(NO_ENGINE)?;
        let level = item_level.unwrap_or_else(default_item_level);
        let item = planned_item(class, base, level, Rarity::Normal, &[])?;
        engine_takes(engine, &item)?;
        let dropped = self.start_planning(Grabbed { text: None, item }, Vec::new());
        self.imaginary = true;
        pick.base = Some(base.to_string());
        self.pick = pick;
        let lost = match dropped {
            0 => String::new(),
            n => format!(", {n} target{} dropped", plural(n)),
        };
        Ok(Done {
            diag: format!("craft: a base planned{lost}"),
            status: format!(
                "Planning without an item: {base}, item level {level}.{}",
                dropped_words(dropped)
            ),
        })
    }

    /// The planning item is one nobody holds, built by `plan_base`.
    fn plans_imaginary(&self) -> bool {
        self.imaginary && matches!(self.mode, Mode::Planning(_))
    }

    /// What the trade panel fills from (`crate::trade::CraftTargets`): the
    /// planning or guiding item's class and base type and the targets with
    /// their floors in force, in list order; `None` in none or refused, or
    /// with no target. A Bloodforged one is left out: a base is not looked
    /// for by what only the forge gives it. What the engine plans the craft
    /// with goes along whole.
    pub(crate) fn trade_targets(&self, settings: &[String]) -> Option<CraftTargets> {
        let (item, plan) = match &self.mode {
            Mode::Planning(g) => {
                let blocked = self.effective_blocked(settings);
                let targets = resolved_targets(&g.item, &self.targets, &blocked);
                let switches = switches(&g.item, &targets);
                (
                    &g.item,
                    CraftPlan {
                        targets,
                        blocked,
                        switches,
                    },
                )
            }
            Mode::Guiding(g) => (
                &g.item.item,
                CraftPlan {
                    targets: g.guide.targets.clone(),
                    blocked: g.guide.blocked.clone(),
                    switches: g.guide.switches(),
                },
            ),
            Mode::None | Mode::Refused(_) => return None,
        };
        let mut targets: Vec<(String, u32)> = target_floors(item, &plan.targets);
        targets.retain(|(id, _)| bloodforged_of(item, id).is_none());
        (!targets.is_empty()).then(|| CraftTargets {
            class: item.class.as_str().to_string(),
            base: item.base_type.clone(),
            targets,
            item_level: item.item_level.as_ref().map(|l| l.value),
            imaginary: self.plans_imaginary(),
            plan,
        })
    }

    /// While guiding: the guide's status.
    pub(crate) fn guide_status(&self) -> Option<GuideStatusView> {
        match &self.mode {
            Mode::Guiding(g) => Some(status_view(&g.guide.status)),
            _ => None,
        }
    }

    /// While guiding: the item the current step was shown on, which the
    /// screen watch matches its reads against.
    pub(crate) fn step_item(&self) -> Option<&Item> {
        match &self.mode {
            Mode::Guiding(g) => Some(&g.item.item),
            _ => None,
        }
    }

    /// A change the screen watch read twice alike (`item`: the step's item
    /// with the read rarity and explicit modifiers): with an active guide,
    /// the engine classifies it on a copy of the guide. A hit or a miss is
    /// kept as a grab's is, with the screen as its source, and `item` (no
    /// copied text) becomes the next step's item; an unexpected change keeps
    /// nothing.
    pub(crate) fn screen_change(&mut self, engine: Option<&Engine>, item: Item) -> ScreenEffect {
        let (Mode::Guiding(g), Some(engine)) = (&mut self.mode, engine) else {
            return ScreenEffect::Ignored;
        };
        if g.guide.status != Status::Active {
            return ScreenEffect::Ignored;
        }
        let after = Grabbed { text: None, item };
        let shown = shown_step(Some(engine), g);
        match classify(engine, g, &after, shown.as_ref()) {
            Ok((outcome, _)) if outcome.result == OutcomeKind::Unexpected => {
                ScreenEffect::Unexpected { step: outcome.step }
            }
            Ok((outcome, guide)) => {
                let (result, step, summary) = keep(
                    engine,
                    g,
                    outcome,
                    guide,
                    after,
                    shown.as_ref(),
                    OutcomeSource::Screen,
                );
                ScreenEffect::Kept {
                    result,
                    step,
                    summary,
                }
            }
            Err(_) => ScreenEffect::Ignored,
        }
    }

    /// `set_targets`: the whole list (see the module doc).
    pub(crate) fn set_targets(
        &mut self,
        engine: Option<&Engine>,
        targets: &[Target],
        settings: &[String],
    ) -> CommandResult {
        let grabbed = self.planning_item()?;
        let valid = valid_mods(&grabbed.item);
        let mut list: Vec<Target> = Vec::new();
        for t in targets {
            // No floor is "As high as possible": the flexible floor. A
            // Bloodforged modifier has one tier and none.
            let id = t.mod_id.trim();
            let t = match t.floor {
                Some(floor) => Target::new(id, Some(floor)),
                None if bloodforged_of(&grabbed.item, id).is_some() => Target::new(id, None),
                None => Target::flexible(id),
            };
            if let Some(why) = target_problem(&grabbed.item, &valid, &t) {
                return Err(why);
            }
            if !list.iter().any(|x| x.mod_id == t.mod_id) {
                list.push(t);
            }
        }
        for t in &list {
            if let Some(why) = bloodforged_problem(&grabbed.item, &list, &t.mod_id) {
                return Err(why);
            }
        }
        if let Some(counts) = side_counts(&grabbed.item, &valid, &list) {
            if let Some(why) = counts
                .over(Kind::Prefix)
                .or_else(|| counts.over(Kind::Suffix))
            {
                return Err(why);
            }
        }
        // The engine's own checks of a target list (one per family).
        if let (Some(engine), false) = (engine, list.is_empty()) {
            let blocked = self.effective_blocked(settings);
            let on = switches(&grabbed.item, &list);
            if let Err(why) = engine.plan_with(&grabbed.item, &list, &blocked, on) {
                return Err(why.to_string());
            }
        }
        let n = list.len();
        let mut status = format!("{n} target{} chosen.", plural(n));
        let forged = |t: &&Target| bloodforged_of(&grabbed.item, &t.mod_id);
        if let Some(m) = (list.iter())
            .filter(|t| !self.targets.iter().any(|x| x.mod_id == t.mod_id))
            .find_map(|t| forged(&t))
        {
            status.push_str(&format!(" {} needs a Bloodmark, and forging is final.", mod_text(&m.lines)));
        }
        self.targets = list;
        Ok(Done {
            diag: format!("craft: {n} target{}", plural(n)),
            status,
        })
    }

    /// `set_craft_blocked`: the effective list for this craft, catalogue ids
    /// only (already checked by the caller).
    pub(crate) fn set_blocked(
        &mut self,
        blocked: Vec<String>,
        settings: &[String],
    ) -> CommandResult {
        self.planning_item()?;
        self.added = blocked
            .iter()
            .filter(|id| !settings.contains(id))
            .cloned()
            .collect();
        self.excepted = settings
            .iter()
            .filter(|id| !blocked.contains(id))
            .cloned()
            .collect();
        let n = blocked.len();
        Ok(Done {
            diag: format!("craft: {n} blocked for this craft"),
            status: format!("Blocked for this craft: {n}."),
        })
    }

    /// `set_base_price`: what the planning item's base cost, in Exalted
    /// Orbs, or `None` to clear it. A number that is not finite, is below 0
    /// or past `ch_engine::cost::MAX_BASE_PRICE` is refused. Kept for this
    /// craft in memory, never saved.
    pub(crate) fn set_base_price(&mut self, price: Option<f64>) -> CommandResult {
        self.planning_item()?;
        let checked = price
            .map(|p| {
                BasePrice::new(p).map_err(|_| {
                    format!(
                        "a base price is a number of Exalted Orbs from 0 to {}",
                        cost::MAX_BASE_PRICE
                    )
                })
            })
            .transpose()?;
        self.base_price = checked;
        Ok(match checked {
            Some(b) => Done {
                diag: "craft: base price set".to_string(),
                status: format!("Base price: {}.", orbs(b.value())),
            },
            None => Done {
                diag: "craft: base price cleared".to_string(),
                status: "Base price cleared.".to_string(),
            },
        })
    }

    /// `choose_route`: one of the routes the preview offers.
    pub(crate) fn choose_route(
        &mut self,
        engine: Option<&Engine>,
        blueprint: &str,
        settings: &[String],
    ) -> CommandResult {
        let grabbed = self.planning_item()?;
        let engine = engine.ok_or("the shipped blueprints did not load")?;
        if self.targets.is_empty() {
            return Err("no target is chosen, so there is no route".to_string());
        }
        let blocked = self.effective_blocked(settings);
        let targets = resolved_targets(&grabbed.item, &self.targets, &blocked);
        let on = switches(&grabbed.item, &targets);
        let plan = engine
            .plan_with(&grabbed.item, &targets, &blocked, on)
            .map_err(|why| why.to_string())?;
        if !plan.routes.iter().any(|r| r.blueprint == blueprint) {
            return Err(format!("`{blueprint}` is not a route for this item"));
        }
        self.chosen_route = Some(blueprint.to_string());
        // The blueprint's name is the app's recipe, not the player's: the
        // status line says what happened, the diag line names it by id.
        Ok(Done {
            diag: format!("craft: route {blueprint}"),
            status: "Route chosen.".to_string(),
        })
    }

    /// `accept_craft`: starts the guide on the previewed route; refused on
    /// an item nobody holds, which cannot be watched or grabbed. `costing` is
    /// what the preview read, so the guide starts with that route's own choice
    /// about catalysts and keeps it (`Guide::catalysing`).
    pub(crate) fn accept(
        &mut self,
        engine: Option<&Engine>,
        settings: &[String],
        costing: Option<&Costing>,
    ) -> CommandResult {
        let grabbed = self.planning_item()?.clone();
        if self.plans_imaginary() {
            return Err(NOTHING_TO_GUIDE.to_string());
        }
        let engine = engine.ok_or("the shipped blueprints did not load")?;
        if self.targets.is_empty() {
            return Err("no target is chosen".to_string());
        }
        let blocked = self.effective_blocked(settings);
        let targets = resolved_targets(&grabbed.item, &self.targets, &blocked);
        let on = switches(&grabbed.item, &targets);
        let costing = costing.map(|c| (c, self.base_price));
        let plan = priced_plan(engine, &grabbed.item, &targets, &blocked, on, costing)
            .map_err(|why| why.to_string())?;
        let Some(route) = previewed(&plan.routes, self.chosen_route.as_deref()) else {
            return Err("no route reaches these targets".to_string());
        };
        let id = route.blueprint.clone();
        let on = on_route(on, route);
        let started = engine
            .start_with(&id, &grabbed.item, &targets, &blocked, on)
            .map_err(|e| e.to_string())?;
        self.mode = Mode::Guiding(Box::new(Guiding::on(started, grabbed)));
        Ok(Done {
            diag: format!("craft: accepted {id}"),
            status: "Craft started.".to_string(),
        })
    }

    /// `end_craft`: back to planning on the latest item.
    pub(crate) fn end(&mut self) -> CommandResult {
        let Mode::Guiding(g) = &self.mode else {
            return Err("no craft is in progress".to_string());
        };
        self.mode = Mode::Planning(Box::new(g.item.clone()));
        Ok(Done {
            diag: "craft: ended".to_string(),
            status: "Craft ended: plan again from the last item.".to_string(),
        })
    }

    /// While guiding, a better route is proposed now (with *Show average
    /// cost* on, `costing`): the status line points at it after an outcome.
    pub(crate) fn proposal_shown(&self, engine: Option<&Engine>, costing: Option<&Costing>) -> bool {
        matches!(&self.mode, Mode::Guiding(g) if proposal_view(engine, g, costing).is_some())
    }

    /// While guiding, right after an outcome was kept: the `diag.log` line
    /// of its windfall reading (with *Show average cost* on, `costing`), or
    /// `None` when it found no windfall ([`reading_line`]).
    pub(crate) fn windfall_line(&self, engine: Option<&Engine>, costing: Option<&Costing>) -> Option<String> {
        match &self.mode {
            Mode::Guiding(g) => reading_line(engine, g, costing),
            _ => None,
        }
    }

    /// While guiding with an offer to mark a modifier shown now, the sentence
    /// the status line ends with after an outcome ([`Offered::pointer`]).
    pub(crate) fn offer_pointer(&self) -> Option<String> {
        match &self.mode {
            Mode::Guiding(g) => g.offer.as_ref().ok()?.as_ref().map(Offered::pointer),
            _ => None,
        }
    }

    /// While guiding, right after an outcome was kept: the `diag.log` line
    /// of the offer it raised, of the engine's refusal to say, or of why a
    /// last resort that is next is not offered (it has no usable route,
    /// which is no fault); `None` when there is none to offer. Ids and the
    /// engine's words only, which may name a modifier.
    pub(crate) fn offer_line(&self) -> Option<String> {
        let Mode::Guiding(g) = &self.mode else {
            return None;
        };
        match &g.offer {
            Ok(None) => None,
            Ok(Some(offered)) => Some(offered.raised_line()),
            Err(why) => Some(format!("craft: mark offer refused: {why}")),
        }
    }

    /// While guiding an active step, what that step, as shown, can do to the
    /// item ([`marks::step_change`]); nothing known otherwise.
    pub(crate) fn step_change(&self, engine: Option<&Engine>) -> StepChange {
        match &self.mode {
            Mode::Guiding(g) => shown_step(engine, g)
                .map(|s| marks::step_change(&s.step))
                .unwrap_or_default(),
            _ => StepChange::default(),
        }
    }

    /// While guiding, no hover can give the current step's result: the item
    /// holds a Forgemark or Bloodmark, or the step leaves or finishes one.
    pub(crate) fn grab_only(&self) -> bool {
        let Mode::Guiding(g) = &self.mode else {
            return false;
        };
        let step = match &g.next {
            Next::Step { step } => marks::marks_or_forges(step),
            _ => false,
        };
        step || g.item.item.has_bench_mark()
    }

    /// `switch_route`: only while a proposal is shown, to one of its
    /// alternatives; starts that route on the item now with the guide's
    /// targets, blocked list and switches (the base price is the craft's,
    /// kept), the history cleared. While an offer to mark a modifier is
    /// shown, the guide's own blueprint, which no proposal names, takes the
    /// offer: its switch goes on and the route is planned again from the
    /// item now, the history cleared too. Refused,
    /// the craft unchanged, otherwise or when the engine cannot start it.
    pub(crate) fn switch_route(
        &mut self,
        engine: Option<&Engine>,
        blueprint: &str,
        costing: Option<&Costing>,
    ) -> CommandResult {
        let Mode::Guiding(g) = &mut self.mode else {
            return Err("no craft is in progress".to_string());
        };
        let engine = engine.ok_or("the shipped blueprints did not load")?;
        if let Ok(Some(offered)) = &g.offer {
            if blueprint == g.guide.blueprint {
                let started = offered.take(engine, &g.guide, &g.item.item)?;
                let (diag, status) = offered.taken();
                **g = Guiding::on(started, g.item.clone());
                return Ok(Done {
                    diag: diag.to_string(),
                    status: status.to_string(),
                });
            }
        }
        let proposal =
            proposal_view(Some(engine), g, costing).ok_or("no better route is proposed")?;
        let Some(alt) = proposal.alternatives.iter().find(|a| a.blueprint == blueprint) else {
            return Err(format!("`{blueprint}` is not a route the proposal offers"));
        };
        let started = engine
            .start_with(
                blueprint,
                &g.item.item,
                &g.guide.targets,
                &g.guide.blocked,
                g.guide.switches(),
            )
            .map_err(|e| e.to_string())?;
        let title = alt.title.clone();
        **g = Guiding::on(started, g.item.clone());
        Ok(Done {
            diag: format!("craft: switched to {blueprint}"),
            status: format!("Route switched: {title}. This craft's history is cleared."),
        })
    }

    /// `keep_route`: dismisses the proposal shown, until the next windfall,
    /// and the offer to mark a modifier, until the next outcome that raises
    /// one.
    pub(crate) fn keep_route(&mut self, engine: Option<&Engine>, costing: Option<&Costing>) -> CommandResult {
        let Mode::Guiding(g) = &mut self.mode else {
            return Err("no craft is in progress".to_string());
        };
        let offered = matches!(g.offer, Ok(Some(_)));
        if !offered && proposal_view(engine, g, costing).is_none() {
            return Err("no better route is proposed".to_string());
        }
        g.proposal = None;
        g.offer = Ok(None);
        Ok(Done {
            diag: "craft: kept the route".to_string(),
            status: "Kept the current route.".to_string(),
        })
    }

    /// The planning item, or why a planning command cannot run now.
    fn planning_item(&self) -> Result<&Grabbed, String> {
        match &self.mode {
            Mode::Planning(g) => Ok(g.as_ref()),
            Mode::Guiding(_) => Err("a craft is in progress; end it first".to_string()),
            Mode::None | Mode::Refused(_) => {
                Err("no item is being planned; grab one first".to_string())
            }
        }
    }

    /// The view of the craft, with the Settings blocked list now, and with
    /// *Show average cost* on what the costs read.
    #[cfg(test)]
    pub(crate) fn view(
        &self,
        engine: Option<&Engine>,
        settings: &[String],
        costing: Option<&Costing>,
    ) -> CraftView {
        self.view_logged(engine, settings, costing, &mut Vec::new())
    }

    /// [`Craft::view`], with a `diag.log` line in `diag` for each target
    /// the fractured-base note could not build or plan a base for.
    pub(crate) fn view_logged(
        &self,
        engine: Option<&Engine>,
        settings: &[String],
        costing: Option<&Costing>,
        diag: &mut Vec<String>,
    ) -> CraftView {
        let mut view = CraftView {
            mode: self.mode(),
            refusal: None,
            planning: None,
            guiding: None,
            plan_base: (!matches!(self.mode, Mode::Guiding(_))).then(|| self.pick.view()),
        };
        match &self.mode {
            Mode::None => {}
            Mode::Refused(why) => view.refusal = Some(why.clone()),
            Mode::Planning(g) => {
                view.planning = Some(self.planning_view(engine, g, settings, costing, diag))
            }
            Mode::Guiding(g) => view.guiding = Some(guiding_view(engine, g, costing)),
        }
        view
    }

    fn planning_view(
        &self,
        engine: Option<&Engine>,
        grabbed: &Grabbed,
        settings: &[String],
        costing: Option<&Costing>,
        diag: &mut Vec<String>,
    ) -> PlanningView {
        let item = &grabbed.item;
        let valid = valid_mods(item);
        let counts = side_counts(item, &valid, &self.targets);
        let effective = self.effective_blocked(settings);
        let resolved = resolved_targets(item, &self.targets, &effective);
        let mut choices = TargetChoices {
            prefixes: Vec::new(),
            suffixes: Vec::new(),
            desecrated: Vec::new(),
            essence: Vec::new(),
            bloodforged: bloodforged_group(item, &valid, counts.as_ref(), &self.targets),
        };
        // The essence- or alloy-only target chosen, if any: a craft holds one.
        let essence_chosen = valid.iter().find(|m| {
            m.section == Section::Essence && self.targets.iter().any(|t| t.mod_id == m.id)
        });
        for m in &valid {
            let is_chosen = self.targets.iter().any(|t| t.mod_id == m.id);
            // Disabled only when ticking it would take a full side past
            // its limit: an unticked fractured target already holds its
            // slot, and a missing one can take an unrevealed modifier's.
            let disabled = match &counts {
                Some(counts) if !is_chosen => counts.full(m.kind).filter(|_| {
                    !has_room(item, &valid, &self.targets, &Target::new(m.id, None))
                }),
                _ => None,
            };
            let disabled = match essence_chosen {
                Some(other) if !is_chosen && m.section == Section::Essence => {
                    let name = essence_only_name(item, other)
                        .map_or_else(|| mod_text(other.lines), |e| format!("{e}'s modifier"));
                    Some(second_essence_only(&name))
                }
                _ => disabled,
            };
            let choice = TargetChoice {
                mod_id: m.id.to_string(),
                side: mod_side(m.kind),
                text: mod_text(m.lines),
                best_tier: m.best_tier,
                floors: floor_options(
                    m.best_tier,
                    flexible_floor_of(item, m, &effective),
                    m.tiers.iter().map(|t| t.tier),
                ),
                disabled,
                essence: essence_only_name(item, m),
            };
            match (m.section, m.kind) {
                (Section::Essence, _) => choices.essence.push(choice),
                (Section::Desecrated, _) => choices.desecrated.push(choice),
                (Section::Normal, Kind::Prefix) => choices.prefixes.push(choice),
                (Section::Normal, Kind::Suffix) => choices.suffixes.push(choice),
            }
        }
        let targets: Vec<ChosenTarget> = self
            .targets
            .iter()
            .zip(&resolved)
            .filter_map(|(t, r)| {
                if let Some(m) = bloodforged_of(item, &t.mod_id) {
                    return Some(ChosenTarget {
                        mod_id: t.mod_id.clone(),
                        side: mod_side(m.kind),
                        desecrated: false,
                        essence: None,
                        text: mod_text(&m.lines),
                        floor: None,
                        floor_in_force: 1,
                        best_tier: 1,
                        odds: Some(ODDS_UNKNOWN.to_string()),
                    });
                }
                let m = valid.iter().find(|m| m.id == t.mod_id)?;
                Some(ChosenTarget {
                    mod_id: t.mod_id.clone(),
                    side: mod_side(m.kind),
                    desecrated: m.section == Section::Desecrated,
                    essence: essence_only_name(item, m),
                    text: mod_text(m.lines),
                    floor: t.floor,
                    floor_in_force: r.floor.unwrap_or(m.best_tier),
                    best_tier: m.best_tier,
                    odds: None,
                })
            })
            .collect();
        let floors: Vec<(String, u32)> = targets
            .iter()
            .map(|t| (t.mod_id.clone(), t.floor_in_force))
            .collect();

        let blocked = CraftBlockedView {
            blocked: effective
                .iter()
                .map(|id| CraftBlockedEntry {
                    id: id.clone(),
                    name: currency_name(id),
                    from: if settings.contains(id) {
                        BlockedFrom::Settings
                    } else {
                        BlockedFrom::Craft
                    },
                })
                .collect(),
            allowed: self
                .excepted
                .iter()
                .filter(|id| settings.contains(id))
                .map(|id| CatalogueEntry {
                    id: id.clone(),
                    name: currency_name(id),
                })
                .collect(),
        };

        let preview = match engine {
            Some(engine) if !self.targets.is_empty() => Some(preview(
                engine,
                item,
                &resolved,
                &effective,
                self.chosen_route.as_deref(),
                costing.map(|c| (c, self.base_price)),
                (self.base_builder, diag),
            )),
            _ => None,
        };
        let imaginary = self.plans_imaginary().then(|| ImaginaryView {
            routes_note: IMAGINARY_NOTE.to_string(),
            start_off: sentence(NOTHING_TO_GUIDE),
        });
        let can_accept =
            imaginary.is_none() && preview.as_ref().is_some_and(|p| p.route.is_some());
        PlanningView {
            item: item_view(item, &floors),
            choices,
            targets,
            blocked,
            preview,
            can_accept,
            imaginary,
            base_price: self
                .base_price
                .filter(|_| costing.is_some())
                .map(|b| b.value().to_string()),
        }
    }
}

/// The Bloodforged group of the target choices (1.0.5): every one the item's
/// class and variant list, each with why it cannot be chosen, the engine's
/// reason before its side's limit; `None` where the class has none.
fn bloodforged_group(
    item: &Item,
    valid: &[ValidMod<'_>],
    counts: Option<&SideCounts>,
    targets: &[Target],
) -> Option<BloodforgedChoices> {
    let choices: Vec<BloodforgedChoiceView> = bloodforged_choices(item, targets)
        .into_iter()
        .filter_map(|c| {
            let kind = bloodforged_of(item, &c.mod_id)?.kind;
            let is_chosen = targets.iter().any(|t| t.mod_id == c.mod_id);
            let full = || {
                (counts?.full(kind))
                    .filter(|_| !has_room(item, valid, targets, &Target::new(&c.mod_id, None)))
            };
            let disabled = if is_chosen { None } else { c.why_not.clone().or_else(full) };
            Some(BloodforgedChoiceView {
                side: mod_side(kind),
                text: mod_text(&c.lines),
                odds: ODDS_UNKNOWN.to_string(),
                disabled,
                mod_id: c.mod_id,
            })
        })
        .collect();
    (!choices.is_empty()).then(|| BloodforgedChoices {
        note: marks::BLOODFORGED_NOTE.to_string(),
        choices,
    })
}

/// While guiding, a grab is the result of the current step. A grab whose
/// text equals the grabbed item's the step was shown on is not an outcome;
/// nor is one of the item the screen watch read (no text to compare), when
/// its rarity and explicit modifiers (ids and tiers) are the read item's:
/// the grab then replaces the read item. While the step is a slam with
/// catalysts, an item with the same modifiers is one before the slam: the
/// catalysts are on it, or some of them are, and the exalt is still to come.
/// The item the step was shown on is then kept as it was, since the omen
/// spends the quality and the slam's result has none.
fn observe(
    engine: &Engine,
    g: &mut Guiding,
    text: &str,
    checked: Result<Grabbed, String>,
) -> GrabEffect {
    match (&g.item.text, &checked) {
        (Some(before), _) if before == text => return GrabEffect::Unchanged,
        (None, Ok(after)) if same_key(&g.item.item, &after.item) => {
            g.item = after.clone();
            // A proposal is worked out again on the grabbed item.
            if let Some(raised) = g.proposal.take() {
                g.proposal = Some(Raised::new(engine, &g.guide, &g.item.item, raised.windfalls));
            }
            // So is an offer; one dismissed stays away.
            if matches!(g.offer, Ok(Some(_))) {
                g.offer = Offered::new(engine, &g.guide, &g.item.item);
            }
            return GrabEffect::MatchesScreen;
        }
        _ => {}
    }
    let after = match checked {
        Ok(after) => after,
        Err(why) => return GrabEffect::Ignored(why),
    };
    if g.guide.status != Status::Active {
        return GrabEffect::Ignored(format!(
            "the craft is {}; end it to plan from this item",
            match status_view(&g.guide.status) {
                GuideStatusView::Done => "done",
                GuideStatusView::Stuck => "stuck",
                _ => "waiting to be planned again",
            }
        ));
    }
    let shown = shown_step(Some(engine), g);
    let action = shown.as_ref().and_then(|s| s.step.action.as_ref());
    if action.is_some_and(|a| a.catalyst.is_some()) && same_modifiers(&g.item.item, &after.item) {
        return GrabEffect::Unchanged;
    }
    match classify(engine, g, &after, shown.as_ref()) {
        Ok((outcome, guide)) => {
            let (result, step, summary) = keep(
                engine,
                g,
                outcome,
                guide,
                after,
                shown.as_ref(),
                OutcomeSource::Grab,
            );
            GrabEffect::Observed {
                result,
                step,
                summary,
            }
        }
        Err(why) => GrabEffect::Ignored(why),
    }
}

/// Two items with the same rarity and explicit modifiers (ids and tiers);
/// false when either has a modifier that does not join.
fn same_key(a: &Item, b: &Item) -> bool {
    ch_watch::item_key(a).is_some_and(|k| Some(k) == ch_watch::item_key(b))
}

/// Two items with the same rarity and modifiers: by [`same_key`], or, where a
/// modifier joins nothing, by their lines as shown.
fn same_modifiers(a: &Item, b: &Item) -> bool {
    let lines = |item: &Item| -> Vec<Vec<String>> {
        let texts = |m: &ch_item::Modifier| m.lines.iter().map(|l| l.text.clone()).collect();
        item.modifiers.iter().map(texts).collect()
    };
    same_key(a, b) || (a.rarity == b.rarity && lines(a) == lines(b))
}

/// The engine's outcome of the current step for `after`, run on a copy of
/// the guide, and that copy moved on.
///
/// The engine tells the same modifier on both items by its lines as shown.
/// A grabbed item's lines carry the advanced copy's `(min-max)` ranges and
/// an item read from the screen's do not, so when either item came from the
/// screen both are compared in one form: each explicit modifier line
/// written from its template and values ([`as_read`]). Two grabs are
/// compared as M5 compared them.
///
/// A step the app named by level ([`Shown::by_level`]) is judged against the
/// annulment it named: on a copy of the guide whose blocked list also holds
/// Omen of Whittling. The copy gets the guide's own list back in every
/// outcome, and a next step is taken again with it, so what is kept (the
/// step, its tries, bindings and status, and the step `Guiding::next`
/// holds) is what the craft's own list gives; [`shown_step`] decides again
/// on the next item.
fn classify(
    engine: &Engine,
    g: &Guiding,
    after: &Grabbed,
    shown: Option<&Shown>,
) -> Result<(Outcome, Guide), String> {
    let by_level = shown.is_some_and(|s| s.by_level);
    let mut guide = g.guide.clone();
    if by_level {
        guide.blocked.push(WHITTLING.to_string());
    }
    let (before, after) = if g.item.text.is_some() && after.text.is_some() {
        (g.item.item.clone(), after.item.clone())
    } else {
        (as_read(&g.item.item), as_read(&after.item))
    };
    let observed = engine.observe(&mut guide, &before, &after);
    guide.blocked.clone_from(&g.guide.blocked);
    let mut outcome = observed.map_err(|e| e.to_string())?;
    if by_level {
        if let Next::Step { step } = &mut outcome.next {
            if let Ok(own) = engine.current(&guide, &after) {
                **step = own;
            }
        }
    }
    Ok((outcome, guide))
}

/// The item with each explicit modifier line's text written from its
/// template, each `#` its value, and no range: the form a screen read gives.
/// A line whose template does not hold one `#` per value is left as it is.
fn as_read(item: &Item) -> Item {
    let mut out = item.clone();
    for m in &mut out.modifiers {
        if !matches!(m.kind, ch_item::ModKind::Prefix | ch_item::ModKind::Suffix) {
            continue;
        }
        for line in &mut m.lines {
            let parts: Vec<&str> = line.template.split('#').collect();
            if line.values.is_empty() || parts.len() != line.values.len() + 1 {
                continue;
            }
            let mut text = String::from(parts[0]);
            for (value, part) in line.values.iter().zip(&parts[1..]) {
                let v = value.value;
                if v.fract() == 0.0 {
                    text.push_str(&format!("{}", v as i64));
                } else {
                    text.push_str(&format!("{v}"));
                }
                text.push_str(part);
            }
            line.text = text;
        }
    }
    out
}

/// Keeps an outcome: its history entry (with its source), the guide moved
/// on and `after` as the item the next step is shown on. Returns the result,
/// the step and the summary.
#[allow(clippy::too_many_arguments)]
fn keep(
    engine: &Engine,
    g: &mut Guiding,
    outcome: Outcome,
    guide: Guide,
    after: Grabbed,
    shown: Option<&Shown>,
    source: OutcomeSource,
) -> (OutcomeWord, String, String) {
    let blueprint = engine.blueprint(&guide.blueprint).map(|r| r.blueprint());
    let targets = &g.guide.targets;
    let (number, mut instruction) = guide_place(blueprint, g, &outcome.step);
    // The step as it was shown, on the item it was shown on.
    if let Some(shown) = shown.filter(|s| s.step.id == outcome.step) {
        instruction = step_instruction(&shown.step, &g.item.item, targets);
    }
    let summary = summary(&outcome, &after.item);
    let result = outcome_word(outcome.result);
    // A windfall raises a proposal only while the guide is still active;
    // an unexpected change has none. With the step's aims unknown nothing
    // is read: an empty list would make every gain look unaimed. The next
    // outcome replaces it.
    let (windfalls, reading) = match step_aims(shown, &g.next, &outcome.step) {
        None => (
            Vec::new(),
            Reading::AimsUnknown {
                step: outcome.step.clone(),
            },
        ),
        Some(_) if guide.status != Status::Active => (Vec::new(), Reading::Quiet),
        Some(aims) => match engine.windfalls(&guide, &aims, &outcome, &after.item) {
            Ok(found) if found.is_empty() => (found, Reading::Quiet),
            Ok(found) => (found, Reading::Found),
            Err(why) => (Vec::new(), Reading::Refused(why.to_string())),
        },
    };
    g.proposal = (!windfalls.is_empty()).then(|| Raised::new(engine, &guide, &after.item, windfalls));
    g.reading = reading;
    g.offer = Offered::new(engine, &guide, &after.item);
    g.history.push(HistoryEntry {
        number,
        step: outcome.step.clone(),
        instruction,
        result,
        summary: summary.clone(),
        source,
    });
    g.guide = guide;
    g.item = after;
    g.next = outcome.next;
    (result, outcome.step, summary)
}

/// The targets of the step `step` the change was for: the step as shown
/// when it is that step, else the guide's next step when it is; `None`
/// (aims unknown) when neither is.
fn step_aims(shown: Option<&Shown>, next: &Next, step: &str) -> Option<Vec<String>> {
    shown
        .filter(|s| s.step.id == step)
        .map(|s| s.step.targets.clone())
        .or_else(|| match next {
            Next::Step { step: next } if next.id == step => Some(next.targets.clone()),
            _ => None,
        })
}

/// The `diag.log` line of the last kept outcome's windfall reading on `g`
/// (with *Show average cost* on, `costing`): `craft: windfall <mod id>
/// <unaimed|harder>[, ...]; ` and what the proposal came to (`proposal:
/// shown <n>`; `proposal: none better (compared <blueprint id> by
/// <cost|chance>[, ...])`, the candidate of each kind [`proposal_picks`]
/// compared, the fracture kind first, or `(compared no route)`; `proposal:
/// none better (the remainder's chance is unknown)`; `remainder refused:
/// <why>`), then
/// `; fracture gamble refused: <why>` when the orb's reading was refused;
/// `craft: windfalls refused: <why>` when the engine refused the reading;
/// `craft: windfalls not read at <step>: aims unknown`. `None` when the
/// reading found no windfall. Modifier ids, step ids and the engine's
/// refusal words only: never item text.
fn reading_line(engine: Option<&Engine>, g: &Guiding, costing: Option<&Costing>) -> Option<String> {
    match &g.reading {
        Reading::Quiet => None,
        Reading::AimsUnknown { step } => Some(format!("craft: windfalls not read at {step}: aims unknown")),
        Reading::Refused(why) => Some(format!("craft: windfalls refused: {why}")),
        Reading::Found => {
            let raised = g.proposal.as_ref()?;
            let found: Vec<String> = raised
                .windfalls
                .iter()
                .map(|w| match w.why {
                    WindfallWhy::Unaimed => format!("{} unaimed", w.mod_id),
                    WindfallWhy::Harder { .. } => format!("{} harder", w.mod_id),
                })
                .collect();
            let came_to = match (&raised.rest_refused, proposal_view(engine, g, costing)) {
                (Some(why), _) => format!("remainder refused: {why}"),
                (None, Some(p)) => format!("proposal: shown {}", p.alternatives.len()),
                (None, None) if raised.rest.as_ref().is_some_and(|r| r.chance.chance.is_none()) => {
                    "proposal: none better (the remainder's chance is unknown)".to_string()
                }
                (None, None) => {
                    let picks = proposal_picks(engine, g, costing);
                    format!("proposal: none better ({})", compared_words(picks.as_ref()))
                }
            };
            let mut line = format!("craft: windfall {}; {came_to}", found.join(", "));
            if let Some(why) = &raised.gamble_refused {
                line.push_str(&format!("; fracture gamble refused: {why}"));
            }
            Some(line)
        }
    }
}

/// What a proposal that came to none better compared, for its `diag.log`
/// line: `compared <blueprint id> by <cost|chance>[, ...]`, the fracture
/// kind's candidate first, then the other route's, each as [`best_route`]
/// picked and ranked it; `compared no route` when neither kind had one.
fn compared_words(picks: Option<&Picks>) -> String {
    let entries: Vec<String> = picks
        .into_iter()
        .flat_map(|p| p.fracture.map(|(_, route, ranked)| (route, ranked)).into_iter().chain(p.route))
        .map(|(route, ranked)| format!("{} by {}", route.blueprint, ranked.word()))
        .collect();
    if entries.is_empty() {
        "compared no route".to_string()
    } else {
        format!("compared {}", entries.join(", "))
    }
}

/// The route `chosen` names while it applies, or the engine's first.
fn previewed<'a>(routes: &'a [Route], chosen: Option<&str>) -> Option<&'a Route> {
    chosen
        .and_then(|id| routes.iter().find(|r| r.blueprint == id))
        .or_else(|| routes.first())
}

/// The craft's plan as the preview shows it and as it is started: each route
/// with catalysts where the prices *Show average cost* reads make that
/// cheaper (`Engine::plan_priced`), the typed base price counted. With the
/// cost off, or with no prices, no route takes any.
fn priced_plan(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
    on: Switches,
    costing: Option<(&Costing, Option<BasePrice>)>,
) -> Result<Plan, Refusal> {
    let (prices, base) = match costing {
        Some((c, base)) => (c.book.as_ref(), base),
        None => (None, None),
    };
    engine.plan_priced(item, targets, blocked, on, prices, base)
}

/// `on` with the orb `route` takes catalysts with, if it does.
fn on_route(on: Switches, route: &Route) -> Switches {
    Switches {
        catalysing: route.catalysing,
        ..on
    }
}

fn preview(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
    chosen: Option<&str>,
    costing: Option<(&Costing, Option<BasePrice>)>,
    (builder, diag): (Option<BaseBuilder>, &mut Vec<String>),
) -> PreviewView {
    let on = switches(item, targets);
    let plan = match priced_plan(engine, item, targets, blocked, on, costing) {
        Ok(plan) => plan,
        Err(why) => {
            return PreviewView {
                route: None,
                route_number: None,
                routes: Vec::new(),
                other_routes: Vec::new(),
                rejected: vec![RejectedLine {
                    blueprint: String::new(),
                    name: "Every blueprint".to_string(),
                    reason: why.to_string(),
                }],
                relaxation: None,
                fractured: None,
                recommendation: None,
                fractured_base: None,
                fracture_offer: None,
            }
        }
    };
    let fractured = fractured_notice(item, targets);
    let Some(route) = previewed(&plan.routes, chosen) else {
        return PreviewView {
            route: None,
            route_number: None,
            routes: Vec::new(),
            other_routes: Vec::new(),
            rejected: plan
                .rejected
                .iter()
                .map(|r| RejectedLine {
                    blueprint: r.blueprint.clone(),
                    name: blueprint_name(engine, &r.blueprint),
                    reason: refused_reason(engine, item, targets, &r.reason.to_string()),
                })
                .collect(),
            relaxation: relaxation(engine, item, targets, blocked),
            fractured,
            recommendation: None,
            fractured_base: None,
            fracture_offer: None,
        };
    };
    // The route's own choice about catalysts, for all that is planned again
    // beside it.
    let on = on_route(on, route);
    let blueprint = engine.blueprint(&route.blueprint).map(|r| r.blueprint());
    // The same blueprint's route with Omen of Whittling added to the list,
    // taken once, the first time a step asks for its annulment.
    let mut longer: Option<Option<Route>> = None;
    // The reveal that names a blocker, if the route has one.
    let advised = on_route(Switches::default(), route);
    let advice = engine
        .blocker_advice_with(item, targets, blocked, &route.blueprint, advised)
        .ok()
        .flatten();
    let mut steps = Vec::new();
    for (i, s) in route.steps.iter().enumerate() {
        let named = annulment_by_level(blueprint, s, blocked, |list| {
            longer
                .get_or_insert_with(|| {
                    engine
                        .start_with(&route.blueprint, item, targets, list, on)
                        .ok()
                        .map(|started| started.route)
                })
                .as_ref()?
                .steps
                .iter()
                .find(|x| x.id == s.id)
                .cloned()
        });
        let shown = match named {
            Some(step) => Shown {
                step,
                by_level: true,
            },
            None => Shown {
                step: s.clone(),
                by_level: false,
            },
        };
        // A state-ordered step's pick with another list: the projection
        // made with it, at the same place.
        let without = |list: &[String]| {
            engine
                .start_with(&route.blueprint, item, targets, list, on)
                .ok()
                .and_then(|started| started.route.steps.get(i).cloned())
        };
        let mut line = step_line(blueprint, &shown, i + 1, item, blocked, targets, without);
        line.blocker = advice
            .as_ref()
            .filter(|a| a.position == i && a.step == s.id)
            .map(blocker_line);
        line.outcomes = outcome_views(blueprint, s, i + 1, item, blocked, targets);
        steps.push(line);
    }
    add_keeper(&mut steps, &route.steps, &keeper_sentence(&plan, route));
    if let Some((c, _)) = costing {
        add_costs(&mut steps, &route.steps, c);
    }
    if let Some(refused) = refusal_fallback(engine, item, targets, route) {
        if let Some(first) = steps.first_mut() {
            first.fallback = joined_fallback(first.fallback.take(), Some(refused));
        }
    }
    // With every currency of both reroll routes priced, compared by cost.
    let by_cost = route.recommendation.as_ref().and_then(|rec| {
        let (c, base) = costing?;
        cost_recommendation(engine, &plan, rec, c, base)
    });
    let recommended = match &by_cost {
        Some((best, _)) => best.clone(),
        None => route
            .recommendation
            .as_ref()
            .and_then(|r| r.recommended.clone()),
    };
    let routes: Vec<RouteChoice> = plan
        .routes
        .iter()
        .enumerate()
        .map(|(i, r)| RouteChoice {
            number: i + 1,
            blueprint: r.blueprint.clone(),
            name: r.name.clone(),
            chance: chance_short(r),
            recommended: recommended.as_deref() == Some(r.blueprint.as_str()),
        })
        .collect();
    let recommendation = match by_cost {
        Some((_, view)) => Some(view),
        None => route.recommendation.as_ref().map(|r| {
            let mut view = recommendation_view(engine, &plan, r);
            if let Some((c, base)) = costing {
                view.text.push_str(&uses_kept_words(&plan, r, c, base));
            }
            view
        }),
    };
    PreviewView {
        route: Some(RouteView {
            blueprint: route.blueprint.clone(),
            name: route.name.clone(),
            source: source_line(&route.source),
            chance: chance_short(route),
            chance_words: chance_words(route),
            chance_detail: chance_detail(blueprint, route, &steps),
            uses: route
                .chance
                .uses
                .as_ref()
                .filter(|u| u.values().any(|&n| n > 0.0))
                .map(|u| format!("On average per attempt: {}.", uses_list(u, &route.steps))),
            cost: costing.and_then(|(c, base)| route_cost_view(route, &steps, c, base)),
            steps,
        }),
        // A route's number is its place in the engine's order, so choosing
        // one moves only which is previewed, never its number.
        route_number: routes
            .iter()
            .find(|r| r.blueprint == route.blueprint)
            .map(|r| r.number),
        other_routes: routes
            .iter()
            .filter(|r| r.blueprint != route.blueprint)
            .cloned()
            .collect(),
        routes,
        rejected: Vec::new(),
        relaxation: None,
        fractured,
        recommendation,
        fractured_base: fractured_base_view(
            engine,
            item,
            targets,
            blocked,
            costing.map(|(c, _)| c),
            builder.unwrap_or(ch_engine::fractured_base_item),
            diag,
        ),
        fracture_offer: fracture_offer_view(
            engine,
            item,
            targets,
            blocked,
            &plan,
            &route.blueprint,
            diag,
        ),
    }
}

/// A route whose first planned step is the Fracturing Orb.
fn fractures_first(route: &Route) -> bool {
    route.steps.first().is_some_and(|s| s.goal == Goal::Fracture)
}

/// The sentence every fracture gamble's detail opens with: its odds rest on
/// `fracture-equally-likely`.
pub const FRACTURE_EQUALLY_LIKELY: &str =
    "Each modifier it can fracture is taken as equally likely:";

/// The fracture offer ([`FractureOfferView`]): only when the engine's plan
/// holds a route whose first step is the Fracturing Orb (the engine's own
/// reading of a rare with no fractured modifier, four it can fracture and a
/// target among them, the orb not blocked and the targets fitting), the
/// orb on the item as a gamble (`ch_engine::Engine::fracture_gamble`) and
/// those routes, `previewed` the one shown. `None` otherwise: the condition
/// is never worked out a second way here. An offer that was due (such a
/// route planned) but withheld goes to `diag` as one `diag.log` line,
/// `craft: fracture offer withheld: ` and the engine's refusal of the
/// gamble, or `gamble does not fit` (never item text).
fn fracture_offer_view(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
    plan: &Plan,
    previewed: &str,
    diag: &mut Vec<String>,
) -> Option<FractureOfferView> {
    let routes: Vec<FractureRouteView> = plan
        .routes
        .iter()
        .enumerate()
        .filter(|(_, r)| fractures_first(r))
        .map(|(i, r)| FractureRouteView {
            number: i + 1,
            blueprint: r.blueprint.clone(),
            chance: chance_short(r),
            previewed: r.blueprint == previewed,
        })
        .collect();
    if routes.is_empty() {
        return None;
    }
    let gamble = match engine.fracture_gamble(item, targets, blocked) {
        Ok(Some(gamble)) => gamble,
        Ok(None) => {
            diag.push("craft: fracture offer withheld: gamble does not fit".to_string());
            return None;
        }
        Err(why) => {
            diag.push(format!("craft: fracture offer withheld: {why}"));
            return None;
        }
    };
    let (text, detail) = gamble_words(&gamble);
    let others: Vec<String> = gamble.others.iter().map(|s| pool_text(item, s)).collect();
    Some(FractureOfferView {
        odds: odds_percent(&gamble.odds),
        text,
        detail,
        targets: gamble
            .targets
            .iter()
            .map(|t| FractureTargetView {
                mod_id: t.mod_id.clone(),
                text: mod_text_of(item, &t.mod_id),
                odds: odds_percent(&t.odds),
            })
            .collect(),
        miss: (!others.is_empty()).then(|| {
            format!(
                "On a miss: {} is fractured instead, for good, and holds its slot.",
                word_list(&others, "or")
            )
        }),
        routes,
    })
}

/// A gamble's answer line after its odds, and its detail: `that a
/// Fracturing Orb fractures a target: <t> of the <n> modifiers it can
/// fracture are targets, each as likely.` (or why the odds are unknown),
/// and [`FRACTURE_EQUALLY_LIKELY`] with the simulator's label, then what
/// the pool leaves out, one sentence each.
fn gamble_words(gamble: &FractureGamble) -> (String, String) {
    let text = match &gamble.odds {
        Odds::Unknown { reason } => format!("whether a Fracturing Orb fractures a target: {reason}."),
        Odds::Known { .. } => {
            let t = gamble.targets.len();
            format!(
                "that a Fracturing Orb fractures a target: {t} of the {} modifiers it can fracture {}, each as likely.",
                gamble.pool,
                if t == 1 { "is a target" } else { "are targets" }
            )
        }
    };
    let mut detail = vec![format!("{FRACTURE_EQUALLY_LIKELY} {SIMULATOR_LABEL}.")];
    if let Odds::Unknown { reason } = &gamble.odds {
        detail.push(sentence(&format!("the odds are unknown: {reason}")));
    }
    detail.extend(gamble.left_out.iter().map(|w| sentence(w)));
    (text, detail.join(" "))
}

/// ` Dropped <n> targets this item cannot roll.`, to end the status line of
/// an item that starts planning; nothing for none.
pub(crate) fn dropped_words(dropped: usize) -> String {
    match dropped {
        0 => String::new(),
        n => format!(" Dropped {n} target{} this item cannot roll.", plural(n)),
    }
}

/// `words` as a sentence: its first letter upper case, a full stop after.
fn sentence(words: &str) -> String {
    let mut chars = words.chars();
    let first: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    format!("{first}{}.", chars.as_str())
}

/// A modifier of the orb's pool as the app writes a modifier: its data
/// text (values as `#`) when it joins one, else its lines as the item
/// shows them, without the `(fractured)` marker.
fn pool_text(item: &Item, shown: &str) -> String {
    ch_data::join(item)
        .mods
        .iter()
        .find(|jm| {
            item.modifiers.get(jm.index).is_some_and(|m| {
                m.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" / ") == shown
            })
        })
        .and_then(|jm| jm.matched())
        .map_or_else(|| unmarked(shown), |m| mod_text_of(item, &m.mod_id))
}

/// The words the fractured-base note always carries.
pub const FRACTURED_BASE_NOTE: &str =
    "Not counted: the fractured base's price, and the annulments to clear an item down to it.";

/// The fractured-base note ([`FracturedBaseView`]): for an item with no
/// fractured modifier, each normal-section target fractured alone on the
/// item made Rare (`ch_engine::Engine::fractured_bases`, each base built by
/// `build`), the best route first (`ch_engine::headline`: the lowest cost
/// per finished item when every routed entry has one, else the highest
/// known chance, a tie to the hardest target). Each entry shows its route's
/// cost per finished item, one carried amount, with *Show average cost* on
/// and a number (the base not counted), else the route's chance in short,
/// `no route` when the engine plans none, or [`FRACTURED_BASE_REFUSED`]
/// with the reason when its base could not be built or planned; that
/// reason also goes to `diag` as one `diag.log` line naming the target's
/// modifier id (never item text). `None` with no such target, and with a
/// Bloodforged one: nothing beside a fractured modifier can be marked, so no
/// fractured base leads to it.
pub(crate) fn fractured_base_view(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
    costing: Option<&Costing>,
    build: BaseBuilder,
    diag: &mut Vec<String>,
) -> Option<FracturedBaseView> {
    if needs_last_resort(item, targets) {
        return None;
    }
    let prices = costing.and_then(|c| c.book.as_ref());
    let bases = engine
        .fractured_bases_priced(item, targets, blocked, build, prices)
        .ok()?;
    if bases.is_empty() {
        return None;
    }
    for b in &bases {
        if let Some(why) = &b.refusal {
            diag.push(format!("craft: fractured base for {} refused: {why}", b.mod_id));
        }
    }
    let units = |route: &Route| {
        let c = costing?;
        let book = c.book.as_ref()?;
        Some((cost::three_units(&route.chance, book, None)?, c))
    };
    // The cost per finished item, where it is a full number.
    let per_item = |b: &ch_engine::FracturedBase| {
        let route = b.route.as_ref()?;
        let (u, _) = units(route)?;
        (!u.at_least && route.chance.chance.is_some_and(|p| p > 0.0)).then_some(u.exalted)
    };
    let lead = ch_engine::headline(&bases, per_item);
    let entry = |b: &ch_engine::FracturedBase| {
        let result = match (&b.refusal, &b.route) {
            (Some(why), _) => format!("{FRACTURED_BASE_REFUSED}{why}"),
            (None, None) => "no route".to_string(),
            (None, Some(route)) => units(route)
                .and_then(|(u, c)| Some(headline_words(&u, &c.carried(u.exalted)?)))
                .unwrap_or_else(|| chance_short(route)),
        };
        FracturedBaseEntry {
            mod_id: b.mod_id.clone(),
            text: format!(
                "From a base with {} fractured at T{}",
                mod_text_of(item, &b.mod_id),
                b.floor
            ),
            result,
            route: b.route.as_ref().map(|r| r.name.clone()),
        }
    };
    Some(FracturedBaseView {
        headline: lead.map(|h| entry(&bases[h])),
        others: bases
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i) != lead)
            .map(|(_, b)| entry(b))
            .collect(),
        note: FRACTURED_BASE_NOTE.to_string(),
    })
}

/// What a fractured-base entry shows before the reason its base could not
/// be built or planned.
pub const FRACTURED_BASE_REFUSED: &str = "cannot be planned: ";

/// With no route, the engine's one-target tier relaxation in words: which
/// floor to lower, to what, and the currency that then adds it.
fn relaxation(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
) -> Option<RelaxationView> {
    let relax = engine.relax(item, targets, blocked).ok()??;
    let text = mod_text(&relax.lines);
    Some(RelaxationView {
        text: format!(
            "Lower {text} from T{} to T{}: {} adds it at T{}, which unlocks a route.",
            relax.from, relax.to, relax.name, relax.to
        ),
        mod_id: relax.mod_id,
        from: relax.from,
        to: relax.to,
        currency: relax.name,
    })
}

fn guiding_view(engine: Option<&Engine>, g: &Guiding, costing: Option<&Costing>) -> GuidingView {
    let blueprint = engine
        .and_then(|e| e.blueprint(&g.guide.blueprint))
        .map(|r| r.blueprint());
    let floors: Vec<(String, u32)> = target_floors(&g.item.item, &g.guide.targets);
    let status = status_view(&g.guide.status);
    let reasons = match (&g.guide.status, &g.next) {
        (Status::Stuck { failed, .. }, _) => failed.clone(),
        (Status::Replan { reasons }, _) => reasons.clone(),
        (Status::Abandoned, _) => {
            vec!["the route gives this item up; grab another item to plan again".to_string()]
        }
        _ => Vec::new(),
    };
    let item = &g.item.item;
    let own = &g.guide.targets;
    let step = match (&g.next, shown_step(engine, g)) {
        (Next::Step { .. }, Some(shown)) if status == GuideStatusView::Active => {
            let (number, _) = guide_place(blueprint, g, &shown.step.id);
            // The current step's pick with another list, on the same item.
            let without = |list: &[String]| {
                let mut copy = g.guide.clone();
                copy.blocked = list.to_vec();
                engine?.current(&copy, item).ok()
            };
            let mut line = step_line(
                blueprint,
                &shown,
                number,
                item,
                &g.guide.blocked,
                own,
                without,
            );
            // The current step is the first of the projection made on the
            // item it is shown on: its average tries, and its average cost,
            // are that projection's.
            let first = engine
                .filter(|_| blueprint.is_some_and(|b| b.order() == Order::State))
                .and_then(|engine| {
                    let started = engine
                        .start_with(
                            &g.guide.blueprint,
                            item,
                            own,
                            &g.guide.blocked,
                            g.guide.switches(),
                        )
                        .ok()?;
                    let first = started.route.steps.into_iter().next()?;
                    (first.id == shown.step.id).then_some(first)
                });
            line.tries = first.as_ref().and_then(tries_line);
            line.cost = first
                .as_ref()
                .zip(costing)
                .and_then(|(first, c)| step_cost_line(first, c));
            line.blocker = engine.and_then(|engine| {
                blocker_at(
                    engine,
                    item,
                    own,
                    &g.guide.blocked,
                    &g.guide.blueprint,
                    &shown.step.id,
                    0,
                )
            });
            Some(current_step(engine, blueprint, g, line))
        }
        (Next::Stuck { step, .. }, _) => {
            let (number, instruction) = guide_place(blueprint, g, step);
            let targets = g
                .route
                .steps
                .iter()
                .find(|s| s.id == *step)
                .map(|s| step_targets(s, &g.item.item))
                .unwrap_or_default();
            Some(current_step(
                engine,
                blueprint,
                g,
                StepLineView {
                    id: step.clone(),
                    number,
                    instruction,
                    targets,
                    uses: Vec::new(),
                    odds: None,
                    odds_detail: None,
                    fallback: None,
                    blocker: None,
                    survival: None,
                    tries: None,
                    risk: None,
                    note: None,
                    reach: None,
                    outcomes: Vec::new(),
                    cost: None,
                    mark_loss: None,
                    mark_warning: None,
                    last_resort: None,
                    forge: None,
                },
            ))
        }
        _ => None,
    };
    GuidingView {
        item: item_view(&g.item.item, &floors),
        blueprint: g.guide.blueprint.clone(),
        route_name: g.route.name.clone(),
        status,
        step,
        reasons,
        history: g.history.clone(),
        // The app's: the screen watch's state is not the craft's.
        watch: None,
        proposal: proposal_view(engine, g, costing),
        mark_offer: match &g.offer {
            Ok(Some(offered)) => offered.view(&g.guide, item, costing),
            _ => None,
        },
        last_resort_offer: match &g.offer {
            Ok(Some(offered)) => offered.last_resort_view(&g.guide, costing),
            _ => None,
        },
    }
}

/// What a proposal's note always says.
pub const PROPOSAL_NOTE: &str = "Not counted: the item's base price, already paid. A failed attempt counts as starting again on a like item. The route changes only if you choose; switching clears this craft's history.";

/// The current column's line in the row where an alternative says why it
/// is better: neutral, so the row is never an empty gap under the title.
pub const PROPOSAL_CURRENT_LINE: &str = "The route you are on.";

/// Every column's Cost row with *Show average cost* off (the setting's
/// label as the Settings window shows it): the row stays, saying why it
/// holds no amounts.
pub const PROPOSAL_COST_OFF: &str =
    "Off. Turn on Show average cost in Settings to see the least it can cost and the average to finish.";

/// The sentence the status line ends with after an outcome that raised a
/// proposal: the overlay shows nothing of it.
pub const PROPOSAL_POINTER: &str = "A better route is proposed in the helper's window.";

/// A better route while guiding ([`RouteProposalView`];
/// docs/models/crafting-slots-spec.md § "A better route while guiding"),
/// built from the last kept outcome's windfalls while the guide is active,
/// on the item now with the guide's targets and blocked list. The remainder
/// is the guide's own blueprint from here (`ch_engine::Engine::remainder`);
/// the engine's plan for the item gives the alternatives, the guide's
/// blueprint left out: the best route whose first step is the Fracturing
/// Orb, only when a gained target is among the modifiers the orb can
/// fracture, and the best other route ([`best_route`]). Each is kept only
/// when it is better ([`better_words`]). `None` with no windfall, the
/// remainder's chance unknown, or no alternative better. Every cost leaves
/// the base price out: the item is already paid for.
fn proposal_view(
    engine: Option<&Engine>,
    g: &Guiding,
    costing: Option<&Costing>,
) -> Option<RouteProposalView> {
    let picks = proposal_picks(engine, g, costing)?;
    let (raised, engine) = (g.proposal.as_ref()?, engine?);
    let rest = raised.rest.as_ref()?;
    let item = &g.item.item;
    let targets = &g.guide.targets;
    let column = |route: &Route| {
        let blueprint = engine.blueprint(&route.blueprint).map(|r| r.blueprint());
        let (cost, least, to_finish) = costing.map_or((None, None, None), |c| proposal_cost(route, c));
        let (uses_basis, average_uses) = proposal_uses(route);
        ProposalColumnView {
            blueprint: route.blueprint.clone(),
            title: String::new(),
            chance: chance_short(route),
            chance_words: chance_words(route),
            chance_detail: chance_detail(blueprint, route, &[]),
            uses_basis,
            average_uses,
            first_step: route
                .steps
                .first()
                .map(|s| step_instruction(s, item, targets))
                .unwrap_or_default(),
            cost,
            least,
            to_finish,
        }
    };
    let alternative = |route: &Route, title: String, kind: ProposalKind, better: String| {
        let c = column(route);
        ProposalAlternativeView {
            blueprint: c.blueprint,
            title,
            chance: c.chance,
            chance_words: c.chance_words,
            chance_detail: c.chance_detail,
            uses_basis: c.uses_basis,
            average_uses: c.average_uses,
            first_step: c.first_step,
            cost: c.cost,
            least: c.least,
            to_finish: c.to_finish,
            kind,
            better,
            mark: None,
            odds: None,
            text: None,
            detail: None,
        }
    };

    let mut alternatives = Vec::new();
    // Fracture the gained target: the item itself becomes the fractured
    // base. Only for a gained target the orb can pick.
    if let Some(gamble) = &raised.gamble {
        if let Some((target, route, _)) = picks.fracture {
            if let Some(better) = better_words(route, rest, costing) {
                let name = mod_text_of(item, &target.mod_id);
                let (_, detail) = gamble_words(gamble);
                let mut alt =
                    alternative(route, format!("Fracture {name}"), ProposalKind::Fracture, better);
                alt.odds = Some(odds_percent(&target.odds));
                alt.text = Some(format!(
                    "that a Fracturing Orb fractures {name}; {} that it fractures a target.",
                    odds_percent(&gamble.odds)
                ));
                alt.detail = Some(detail);
                alternatives.push((alt, route));
            }
        }
    }
    if let Some((route, _)) = picks.route {
        if let Some(better) = better_words(route, rest, costing) {
            alternatives.push((
                alternative(
                    route,
                    "Another route from this item".to_string(),
                    ProposalKind::Route,
                    better,
                ),
                route,
            ));
        }
    }
    if alternatives.is_empty() {
        return None;
    }
    // The best first, marked, and named in the lead line.
    let costs: Vec<Option<f64>> = alternatives.iter().map(|(_, r)| per_item_cost(r, costing)).collect();
    let chances: Vec<Option<f64>> = alternatives.iter().map(|(_, r)| r.chance.chance).collect();
    let (order, ranked) = rank_alternatives(&costs, &chances, per_item_cost(rest, costing));
    let best = order[0];
    let others = order[1..].iter().map(|&k| chances[k]).chain([rest.chance.chance]);
    let mark = rank_mark(ranked, chances[best], others);
    let lead = lead_words(ranked, &alternatives[best].0.title, alternatives[best].1, rest, costing);
    let mut slots: Vec<Option<ProposalAlternativeView>> =
        alternatives.into_iter().map(|(alt, _)| Some(alt)).collect();
    let mut alternatives: Vec<ProposalAlternativeView> =
        order.iter().filter_map(|&k| slots[k].take()).collect();
    alternatives[0].mark = Some(mark.to_string());
    let text: Vec<String> = raised
        .windfalls
        .iter()
        .map(|w| windfall_sentence(item, w))
        .collect();
    Some(RouteProposalView {
        lead,
        text: text.join(" "),
        gained: raised
            .windfalls
            .iter()
            .map(|w| ProposalGainedView {
                mod_id: w.mod_id.clone(),
                text: mod_text_of(item, &w.mod_id),
            })
            .collect(),
        current: ProposalColumnView {
            title: "Finish this route".to_string(),
            ..column(rest)
        },
        current_line: PROPOSAL_CURRENT_LINE.to_string(),
        alternatives,
        note: PROPOSAL_NOTE.to_string(),
        cost_off: costing.is_none().then(|| PROPOSAL_COST_OFF.to_string()),
    })
}

/// What was gained, in a sentence: `<modifier> (T<n>) landed, and this step
/// was not aiming at it.`, or `<modifier> (T<n>) landed: the harder of the
/// targets this step aimed at (1 in <a>, against 1 in <b> for <other>;
/// <sources>).`, the sources of both weights named ([`windfall_sources`]).
fn windfall_sentence(item: &Item, w: &Windfall) -> String {
    let name = mod_text_of(item, &w.mod_id);
    let tier = ch_data::join(item)
        .mods
        .iter()
        .filter_map(|jm| jm.matched())
        .find(|m| m.mod_id == w.mod_id)
        .map(|m| format!(" (T{})", m.tier))
        .unwrap_or_default();
    match &w.why {
        WindfallWhy::Unaimed => format!("{name}{tier} landed, and this step was not aiming at it."),
        WindfallWhy::Harder {
            than,
            than_weight,
            than_sources,
        } => format!(
            "{name}{tier} landed: the harder of the targets this step aimed at (1 in {:.1}, against 1 in {than_weight:.1} for {}{}).",
            w.weight.unwrap_or(0.0),
            mod_text_of(item, than),
            windfall_sources(&w.sources, than_sources)
        ),
    }
}

/// The sources of a harder windfall's two weights, as `; <sources>` for the
/// end of its parenthesis: each source once, in order (`weight_sources`'
/// words), with `, some of them an estimate` when either is flagged one.
/// Empty when neither counts a weight.
fn windfall_sources(own: &WeightSources, than: &WeightSources) -> String {
    let mut sources: Vec<String> = Vec::new();
    for source in weight_sources(own).into_iter().chain(weight_sources(than)) {
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    if sources.is_empty() {
        return String::new();
    }
    let estimate = if own.estimate || than.estimate {
        ", some of them an estimate"
    } else {
        ""
    };
    format!("; {}{estimate}", sources.join("; "))
}

/// A route's cost per finished item in Exalted Orbs, with no base price,
/// where it is a full number: nothing left out and a known chance above 0
/// (as the fractured-base note counts it). `None` with the cost off.
fn per_item_cost(route: &Route, costing: Option<&Costing>) -> Option<f64> {
    let book = costing?.book.as_ref()?;
    let u = cost::three_units(&route.chance, book, None)?;
    (!u.at_least && route.chance.chance.is_some_and(|p| p > 0.0)).then_some(u.exalted)
}

/// What [`best_route`] ranked one kind of alternative by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ranked {
    /// The cost per finished item: the cost on, every candidate with a
    /// full number.
    Cost,
    /// The known chance.
    Chance,
}

impl Ranked {
    fn word(self) -> &'static str {
        match self {
            Ranked::Cost => "cost",
            Ranked::Chance => "chance",
        }
    }
}

/// The candidate of each kind of alternative a proposal compares with
/// finishing the route, as [`best_route`] picked it, with what it ranked by.
struct Picks<'a> {
    /// The best route whose first step is the Fracturing Orb, with the
    /// gained target the orb can pick: only with the orb's reading and a
    /// gained target in its pool.
    fracture: Option<(&'a GambleTarget, &'a Route, Ranked)>,
    /// The best other route.
    route: Option<(&'a Route, Ranked)>,
}

/// The candidates [`proposal_view`] compares with finishing the route on
/// `g`, and that the `diag.log` reading names ([`reading_line`]): one code
/// path, so the line cannot drift from the choice. `None` when nothing is
/// compared: no windfall, no engine, the guide no longer active, or the
/// remainder refused or its chance unknown (nothing can be called better).
fn proposal_picks<'a>(engine: Option<&Engine>, g: &'a Guiding, costing: Option<&Costing>) -> Option<Picks<'a>> {
    let raised = g.proposal.as_ref()?;
    engine?;
    if g.guide.status != Status::Active {
        return None;
    }
    raised.rest.as_ref()?.chance.chance?;
    let fracture = raised.gamble.as_ref().and_then(|gamble| {
        let gained = raised
            .windfalls
            .iter()
            .find_map(|w| gamble.targets.iter().find(|t| t.mod_id == w.mod_id))?;
        let kind: Vec<&Route> = raised.others.iter().filter(|r| fractures_first(r)).collect();
        let (route, ranked) = best_route(&kind, costing)?;
        Some((gained, route, ranked))
    });
    let kind: Vec<&Route> = raised.others.iter().filter(|r| !fractures_first(r)).collect();
    Some(Picks {
        fracture,
        route: best_route(&kind, costing),
    })
}

/// The best of one kind of alternative, in the fractured-base note's order
/// (`ch_engine::headline`): the lowest cost per finished item when the cost
/// is on and every candidate has a full number, otherwise the highest known
/// chance; ties within the chain's tolerance go to plan order. With it,
/// which of the two it ranked by. `None` with no candidate, or none with a
/// number to compare.
fn best_route<'a>(candidates: &[&'a Route], costing: Option<&Costing>) -> Option<(&'a Route, Ranked)> {
    let costs: Vec<Option<f64>> = candidates.iter().map(|r| per_item_cost(r, costing)).collect();
    let by_cost = !costs.is_empty() && costs.iter().all(Option::is_some);
    // Lower is better: the cost, or the chance negated.
    let score = |k: usize| {
        if by_cost {
            costs[k]
        } else {
            candidates[k].chance.chance.map(|c| -c)
        }
    };
    let mut best: Option<(usize, f64)> = None;
    for k in 0..candidates.len() {
        let Some(x) = score(k) else {
            continue;
        };
        if best.is_none_or(|(_, b)| x < b - TOLERANCE * b.abs().max(1.0)) {
            best = Some((k, x));
        }
    }
    let ranked = if by_cost { Ranked::Cost } else { Ranked::Chance };
    best.map(|(k, _)| (candidates[k], ranked))
}

/// Why `alt` is better than finishing the route (`rest`), the verdict
/// alone (`More likely`, `Cheaper` or `More likely and cheaper`; the
/// owner, 2026-12-21: the numbers are the Chance and Cost rows'), or
/// `None` when it is not: more likely, both chances known and `alt`'s
/// higher by more than the chain's tolerance; cheaper, the cost on, both
/// with a full cost per finished item and `alt`'s lower by more than the
/// cost comparison's tolerance (`ch_engine::cost::compare`'s).
fn better_words(alt: &Route, rest: &Route, costing: Option<&Costing>) -> Option<String> {
    let likely = match (alt.chance.chance, rest.chance.chance) {
        (Some(a), Some(r)) => a > r + TOLERANCE,
        _ => false,
    };
    let costs = per_item_cost(alt, costing).zip(per_item_cost(rest, costing));
    let cheaper = costs.is_some_and(|(a, r)| cheaper_than(a, r));
    match (likely, cheaper) {
        (true, false) => Some("More likely".to_string()),
        (false, true) => Some("Cheaper".to_string()),
        (true, true) => Some("More likely and cheaper".to_string()),
        (false, false) => None,
    }
}

/// A cost per finished item `a` is cheaper than `r`: lower by more than the
/// cost comparison's tolerance (`ch_engine::cost::compare`'s).
fn cheaper_than(a: f64, r: f64) -> bool {
    r - a > TOLERANCE * r.max(a).max(1.0)
}

/// `<p>, against <q> to finish this route`: `alt`'s chance, then the
/// current route's, each as [`said_chance`] says it; `<p>, against this
/// route, which always finishes` when the current route does.
fn chances_words(alt: &Route, rest: &Route) -> String {
    let (a, r) = (said_chance(alt), said_chance(rest));
    if r == ALWAYS_FINISHES {
        format!("{a}, against this route, which always finishes")
    } else {
        format!("{a}, against {r} to finish this route")
    }
}

/// A sentence's word for a certain route, the Chance row's without its
/// brackets ([`chance_words`]).
const ALWAYS_FINISHES: &str = "always finishes";

/// A route's chance in a proposal sentence: its short chance, but
/// `always finishes` for `certain`.
fn said_chance(route: &Route) -> String {
    let short = chance_short(route);
    if short == "certain" {
        ALWAYS_FINISHES.to_string()
    } else {
        short
    }
}

/// `<x> against <y> per finished item`, each one carried amount. `None` for
/// a cost of 0, which has none.
fn totals_words(a: f64, r: f64, costing: &Costing) -> Option<String> {
    Some(format!(
        "{} against {} per finished item",
        costing.carried(a)?,
        costing.carried(r)?
    ))
}

/// The order [`proposal_view`] shows its alternatives in, best first, as
/// indices into `costs` and `chances` (each alternative's cost per finished
/// item and chance), with what it ranked by: by cost, the lower first, when
/// every alternative has a full cost and one of them is cheaper than
/// finishing the route (`rest_cost`); otherwise by chance, the higher first
/// and an unknown one last. Every alternative is better than finishing the
/// route, so with none cheaper each is more likely, and the chance is what
/// sets them apart. A stable sort: ties keep the engine's order.
fn rank_alternatives(costs: &[Option<f64>], chances: &[Option<f64>], rest_cost: Option<f64>) -> (Vec<usize>, Ranked) {
    let by_cost = costs.iter().all(Option::is_some)
        && rest_cost.is_some_and(|r| costs.iter().flatten().any(|&a| cheaper_than(a, r)));
    let mut order: Vec<usize> = (0..costs.len()).collect();
    if by_cost {
        order.sort_by(|&a, &b| costs[a].unwrap_or(f64::INFINITY).total_cmp(&costs[b].unwrap_or(f64::INFINITY)));
        return (order, Ranked::Cost);
    }
    order.sort_by(|&a, &b| match (chances[a], chances[b]) {
        (Some(x), Some(y)) => y.total_cmp(&x),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    (order, Ranked::Chance)
}

/// The best alternative's mark: `Most likely` when ranked by chance;
/// `Cheapest` when by cost, or `Cheapest, less likely` when another column
/// (an alternative or the current route, `others`' chances) is more likely
/// by more than the chain's tolerance, so the mark never claims it is the
/// best at both.
fn rank_mark(ranked: Ranked, best: Option<f64>, mut others: impl Iterator<Item = Option<f64>>) -> &'static str {
    match ranked {
        Ranked::Chance => "Most likely",
        Ranked::Cost => {
            if others.any(|o| o.is_some_and(|o| best.is_none_or(|b| o > b + TOLERANCE))) {
                "Cheapest, less likely"
            } else {
                "Cheapest"
            }
        }
    }
}

/// The proposal's lead line, naming the best alternative (`title`, its
/// route `best`) against finishing the route: `Best: <title>, <x> against
/// <y> per finished item.` when ranked by cost,
/// `Best: <title>, <p>, against <q> to finish this route.` when by chance
/// ([`chances_words`]).
fn lead_words(ranked: Ranked, title: &str, best: &Route, rest: &Route, costing: Option<&Costing>) -> String {
    let totals = || {
        let (a, r) = per_item_cost(best, costing).zip(per_item_cost(rest, costing))?;
        totals_words(a, r, costing?)
    };
    let by_cost = if ranked == Ranked::Cost { totals() } else { None };
    format!("Best: {title}, {}.", by_cost.unwrap_or_else(|| chances_words(best, rest)))
}

/// The Cost row's first line in a proposal column: the least it can cost,
/// one pass down the hit path (the owner, 2026-12-21: "whats the minimum
/// he will have to pay").
const LEAST_LABEL: &str = "If every step lands first time";

/// The Cost row's second line in a proposal column.
const TO_FINISH_LABEL: &str = "On average, to finish";

/// A proposal column's Average uses ([`ProposalUseView`]): one attempt's
/// expected uses over the chance, `to finish`, as the cost to finish counts
/// them (`ch_engine::cost::three_units`' breakdown: a failed try counted as
/// starting again on a like item); for a route that never finishes, one
/// attempt's, `per try`. In [`uses_list`]'s order. No basis and no entry
/// with nothing spent or the uses unknown.
fn proposal_uses(route: &Route) -> (Option<String>, Vec<ProposalUseView>) {
    let Some(uses) = route.chance.uses.as_ref() else {
        return (None, Vec::new());
    };
    let (basis, over) = match route.chance.chance {
        Some(c) if c > 0.0 => ("to finish", c),
        _ => ("per try", 1.0),
    };
    let entries: Vec<ProposalUseView> = uses_entries(uses, &route.steps)
        .into_iter()
        .map(|(name, n)| ProposalUseView {
            name,
            count: count_form(n / over),
        })
        .collect();
    if entries.is_empty() {
        return (None, entries);
    }
    (Some(basis.to_string()), entries)
}

/// A proposal column's cost with no base price ([`route_cost_view`]) and,
/// with a number, its Cost row's two lines, each one carried amount: `If
/// every step lands first time`, the least it can cost
/// ([`cost::least_spend`]: one pass down the hit path, each step's
/// currency and omens once, no miss, retry or restart), and `On average,
/// to finish`, the route's own total per finished item (the attempt over
/// the chance; for a route that always finishes, the attempt). The two
/// differ whenever a step can miss. A route that never finishes: the
/// average to finish says so in words. No per-attempt figure of its own:
/// the comparisons use the average to finish ([`per_item_cost`]).
#[allow(clippy::type_complexity)]
fn proposal_cost(
    route: &Route,
    costing: &Costing,
) -> (Option<RouteCostView>, Option<ProposalCostLineView>, Option<ProposalCostLineView>) {
    let Some(cost) = route_cost_view(route, &[], costing, None) else {
        return (None, None, None);
    };
    let Some(book) = costing.book.as_ref() else {
        return (Some(cost), None, None);
    };
    if cost.amounts.is_empty() {
        return (Some(cost), None, None);
    }
    let c = cost::route_cost(&route.chance, book, None);
    // A currency with no price: the partial, `at least`, as the other
    // totals; nothing priced on the path, no line.
    let least = cost::least_spend(&route.steps, book).and_then(|s| {
        let least = costing.carried(s.cost?)?;
        let partial = !s.missing.is_empty();
        Some(amounts_line(LEAST_LABEL, amount_views(&least, partial), partial))
    });
    // The headline is per finished item below certain, and one attempt,
    // the whole craft, for a route that always finishes: either way the
    // average to finish. Otherwise the route never finishes.
    let finishes = c.certain || cost.basis.as_deref() == Some(basis_words(Per::Item));
    let to_finish = if finishes {
        amounts_line(TO_FINISH_LABEL, cost.amounts.clone(), cost.at_least)
    } else {
        words_line(TO_FINISH_LABEL, "never, this route does not finish")
    };
    (Some(cost), least, Some(to_finish))
}

/// A proposal Cost line with an amount: `<label>: 1 Divine, 3 Chaos, 15
/// Exalted`, `at least …` for a partial total (its `amounts` then
/// [`amount_views`]'s for one).
fn amounts_line(label: &str, amounts: Vec<CostAmountView>, at_least: bool) -> ProposalCostLineView {
    let shown: Vec<String> = amounts.iter().map(|a| format!("{} {}", a.amount, a.unit)).collect();
    ProposalCostLineView {
        label: label.to_string(),
        text: format!("{label}: {}{}", at_least_words(at_least), shown.join(", ")),
        amounts,
        at_least,
        words: None,
    }
}

/// A proposal Cost line in words: `<label>: <words>`.
fn words_line(label: &str, words: &str) -> ProposalCostLineView {
    ProposalCostLineView {
        label: label.to_string(),
        text: format!("{label}: {words}"),
        amounts: Vec::new(),
        at_least: false,
        words: Some(words.to_string()),
    }
}

fn current_step(
    engine: Option<&Engine>,
    blueprint: Option<&Blueprint>,
    g: &Guiding,
    step: StepLineView,
) -> CurrentStepView {
    let (on_hit, on_miss) = match blueprint {
        Some(b) if b.order() == Order::State => state_branch_lines(engine, g, &step.id),
        Some(b) => branch_lines(b, &g.route.steps, &step.id, &g.item.item, &g.guide.targets),
        None => (
            "On a hit: see the blueprint".to_string(),
            "On a miss: see the blueprint".to_string(),
        ),
    };
    CurrentStepView {
        step,
        on_hit,
        on_miss,
        try_number: g.guide.tries + 1,
    }
}

/// A step as the app shows it: the engine's pick, or the annulment the app
/// named by level in its place ([`annulment_by_level`]).
#[derive(Debug, Clone)]
struct Shown {
    step: StepView,
    /// The app named the annulment where the engine picked the whittle.
    by_level: bool,
}

/// While guiding an active step: that step as shown, decided on the item it
/// is shown on (`Guiding.item`, as kept) with the craft's own list.
fn shown_step(engine: Option<&Engine>, g: &Guiding) -> Option<Shown> {
    let Next::Step { step } = &g.next else {
        return None;
    };
    let named = engine.and_then(|engine| {
        let blueprint = engine.blueprint(&g.guide.blueprint).map(|r| r.blueprint());
        annulment_by_level(blueprint, step, &g.guide.blocked, |list| {
            let mut copy = g.guide.clone();
            copy.blocked = list.to_vec();
            engine.current(&copy, &g.item.item).ok()
        })
    });
    Some(match named {
        Some(step) => Shown {
            step,
            by_level: true,
        },
        None => Shown {
            step: (**step).clone(),
            by_level: false,
        },
    })
}

/// Omen of Whittling: the first way of a whittle-or-annul step.
const WHITTLING: &str = "omen-of-whittling";
/// Orb of Annulment: its later, plain way.
const ANNULMENT: &str = "orb-of-annulment";

fn names_whittling(action: &ch_engine::ch_blueprint::Action) -> bool {
    action.omens.iter().any(|o| o.get_ref() == WHITTLING)
}

/// A removal step one of whose ways names Omen of Whittling and a later one
/// is a plain Orb of Annulment.
fn whittle_or_annul(step: &Step) -> bool {
    if *step.goal.get_ref() != Goal::RemoveUnwanted {
        return false;
    }
    let Some(at) = step
        .actions
        .iter()
        .position(|a| names_whittling(a.get_ref()))
    else {
        return false;
    };
    step.actions[at + 1..].iter().any(|a| {
        let a = a.get_ref();
        a.currency.get_ref() == ANNULMENT && a.omens.is_empty()
    })
}

/// The whittle or the annulment of a whittle-or-annul step, by the
/// modifier levels: `Some` with the annulment's step, as the engine takes
/// it with Omen of Whittling added to the list (`annul` takes the step with
/// the list it is given), where the engine picked the whittle and it is not
/// a certain hit, unless `blocked` (the craft's own list) blocks the
/// annulment. `None` keeps the engine's pick: any step of a state-ordered
/// blueprint (the engine already took the whittle only when it is certain
/// and an annulment could take a target), a step of another kind, a
/// whittle that is a certain hit, a step the craft's own list already moved
/// to the annulment, an annulment that cannot be taken, and any step of a
/// blueprint in which a step names Omen of Whittling without the annulment
/// after it (the longer list could leave that one with every way blocked).
fn annulment_by_level(
    blueprint: Option<&Blueprint>,
    step: &StepView,
    blocked: &[String],
    annul: impl FnOnce(&[String]) -> Option<StepView>,
) -> Option<StepView> {
    let blueprint = blueprint.filter(|b| b.order() == Order::Listed)?;
    let steps = || blueprint.steps.iter().map(|s| s.get_ref());
    let guard = steps()
        .filter(|s| s.actions.iter().any(|a| names_whittling(a.get_ref())))
        .all(whittle_or_annul);
    let own = steps().find(|s| s.id.get_ref() == &step.id)?;
    if !guard || !whittle_or_annul(own) {
        return None;
    }
    let action = step.action.as_ref()?;
    let whittle = action.omens.iter().any(|o| o == WHITTLING);
    let certain = step
        .odds
        .as_ref()
        .and_then(Odds::percent)
        .is_some_and(|p| p >= 100.0);
    if !whittle || certain || blocked.iter().any(|id| id == ANNULMENT) {
        return None;
    }
    let mut list = blocked.to_vec();
    list.push(WHITTLING.to_string());
    let taken = annul(&list)?;
    let a = taken.action.as_ref()?;
    (taken.id == step.id && a.currency == ANNULMENT && a.omens.is_empty()).then_some(taken)
}

/// Each target's floor in force on the item; a Bloodforged one's is its only
/// tier.
fn target_floors(item: &Item, targets: &[Target]) -> Vec<(String, u32)> {
    let valid = valid_mods(item);
    targets
        .iter()
        .filter_map(|t| {
            let best = match valid.iter().find(|m| m.id == t.mod_id) {
                Some(m) => m.best_tier,
                None => bloodforged_of(item, &t.mod_id).map(|_| 1)?,
            };
            Some((t.mod_id.clone(), t.floor.unwrap_or(best)))
        })
        .collect()
}

fn status_view(status: &Status) -> GuideStatusView {
    match status {
        Status::Active => GuideStatusView::Active,
        Status::Done => GuideStatusView::Done,
        Status::Stuck { .. } => GuideStatusView::Stuck,
        // A route that gives the item up cannot go on: plan again.
        Status::Replan { .. } | Status::Abandoned => GuideStatusView::Replan,
    }
}

fn outcome_word(kind: OutcomeKind) -> OutcomeWord {
    match kind {
        OutcomeKind::Hit => OutcomeWord::Hit,
        OutcomeKind::Miss => OutcomeWord::Miss,
        OutcomeKind::Unexpected => OutcomeWord::Unexpected,
    }
}

/// A step's place in the route (from 1; its place in the blueprint when
/// the route left it out) and its instruction on `item`
/// ([`step_instruction`] of the route's step; the blueprint's text for a
/// step the route left out).
fn step_place(
    blueprint: Option<&Blueprint>,
    route: &Route,
    id: &str,
    item: &Item,
    targets: &[Target],
) -> (usize, String) {
    let in_route = route.steps.iter().position(|s| s.id == id);
    let in_blueprint = blueprint.and_then(|b| {
        b.steps
            .iter()
            .position(|s| s.get_ref().id.get_ref() == id)
            .map(|i| (i, b.steps[i].get_ref().say.get_ref().clone()))
    });
    let number = in_route
        .or(in_blueprint.as_ref().map(|(i, _)| *i))
        .map_or(0, |i| i + 1);
    let instruction = route
        .steps
        .iter()
        .find(|s| s.id == id)
        .map(|s| step_instruction(s, item, targets))
        .or(in_blueprint.map(|(_, say)| say))
        .unwrap_or_else(|| id.to_string());
    (number, instruction)
}

/// A step's number and instruction while guiding, on the item the step is
/// shown on: [`step_place`] in a listed route; in a state-ordered one the
/// number is [`state_step_number`], since the projection made at the start
/// no longer says where the craft stands once a step missed.
fn guide_place(blueprint: Option<&Blueprint>, g: &Guiding, id: &str) -> (usize, String) {
    let (number, instruction) = step_place(blueprint, &g.route, id, &g.item.item, &g.guide.targets);
    if blueprint.is_some_and(|b| b.order() == Order::State) {
        (state_step_number(&g.history, id), instruction)
    } else {
        (number, instruction)
    }
}

/// A state-ordered step's number: the steps counted in the order the craft
/// takes them. The first is 1; a step taken again right after itself keeps
/// its number (the try count says which time), and any other step is the
/// next number, wherever it stands in the blueprint.
pub fn state_step_number(history: &[HistoryEntry], id: &str) -> usize {
    match history.last() {
        None => 1,
        Some(last) if last.step == id => last.number,
        Some(last) => last.number + 1,
    }
}

/// One step's line. A step the app named by level has no fallback line:
/// the whittle it passed over is not blocked. A state-ordered step's
/// fallback line asks `without` for the engine's pick of the step with
/// another list ([`state_fallback_line`]), after the line of a desecration
/// it was taken in place of ([`desecration_fallback_line`]).
fn step_line(
    blueprint: Option<&Blueprint>,
    shown: &Shown,
    number: usize,
    item: &Item,
    blocked: &[String],
    targets: &[Target],
    without: impl FnOnce(&[String]) -> Option<StepView>,
) -> StepLineView {
    let step = &shown.step;
    let uses = step
        .action
        .as_ref()
        .map(|a| {
            let catalyst = a.catalyst.iter().map(|c| c.name.to_string());
            catalyst
                .chain(std::iter::once(a.name.clone()))
                .chain(a.omen_names.iter().cloned())
                .collect()
        })
        .unwrap_or_default();
    StepLineView {
        id: step.id.clone(),
        number,
        instruction: step_instruction(step, item, targets),
        targets: step_targets(step, item),
        uses,
        odds: step.odds.as_ref().map(odds_percent),
        odds_detail: step.odds.as_ref().map(odds_detail),
        fallback: joined_fallback(
            desecration_fallback_line(step),
            blueprint
                .filter(|_| !shown.by_level)
                .and_then(|b| match b.order() {
                    Order::State => state_fallback_line(b, step, item, blocked, without),
                    Order::Listed => fallback_line(b, step, item, blocked),
                }),
        ),
        // The caller's: it knows where the step stands in the projection.
        blocker: None,
        survival: survival_line(step, item, targets),
        tries: tries_line(step),
        risk: risk_line(step, item),
        note: blueprint.and_then(|b| note_line(b, step)),
        reach: step
            .reach
            .map(|r| format!("Reached on {} of attempts.", chance_percent(r))),
        // The caller's, as the blocker: a split's outcomes are numbered on
        // from the step's place.
        outcomes: Vec::new(),
        // The caller's: only the preview's projection and the guide's
        // current step know their expected uses.
        cost: None,
        mark_loss: marks::mark_loss_line(step),
        mark_warning: marks::mark_warning(step),
        last_resort: marks::last_resort_step(step, targets),
        forge: marks::forge_view(step),
    }
}

/// The blocker line of the step `id` at `position` in the projection the
/// engine makes for `blueprint` on `item` ([`Engine::blocker_advice`]):
/// `Some` only on the reveal it advises.
fn blocker_at(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    blocked: &[String],
    blueprint: &str,
    id: &str,
    position: usize,
) -> Option<String> {
    let advice = engine
        .blocker_advice(item, targets, blocked, blueprint)
        .ok()??;
    (advice.step == id && advice.position == position).then(|| blocker_line(&advice))
}

/// The fallback line of a state-ordered step taken in place of the last
/// target's desecration (docs/models/crafting-slots-spec.md, "The
/// last-target desecration"): `<used, with its omens> instead of a
/// desecration: <reason>`, the reason the engine's
/// (`StepView::instead_of_desecration`). `None` when the step replaced no
/// desecration.
pub fn desecration_fallback_line(step: &StepView) -> Option<String> {
    let why = step.instead_of_desecration.as_deref()?;
    let used = step
        .action
        .as_ref()
        .map_or_else(|| "this step".to_string(), uses_words);
    Some(format!("{used} instead of a desecration: {why}"))
}

/// A step's one fallback line: the desecration's first, then the passed-over
/// alternative's, joined by `; `.
fn joined_fallback(first: Option<String>, then: Option<String>) -> Option<String> {
    match (first, then) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    }
}

// ---------------------------------------------------------------------------
// The item.

fn item_view(item: &Item, floors: &[(String, u32)]) -> CraftItemView {
    let join = ch_data::join(item);
    let modifiers = join
        .mods
        .iter()
        .map(|jm| {
            let m = &item.modifiers[jm.index];
            let matched = jm.matched();
            let meets_target = matched.is_some_and(|found| {
                floors
                    .iter()
                    .any(|(id, floor)| *id == found.mod_id && found.tier <= *floor)
            }) || jm
                .bloodforged()
                .is_some_and(|found| floors.iter().any(|(id, _)| *id == found.mod_id));
            ItemModView {
                side: mod_side(jm.kind),
                lines: m.lines.iter().map(|l| l.text.clone()).collect(),
                tier: matched.map(|found| found.tier),
                fractured: jm.fractured,
                desecrated: jm.desecrated,
                unrevealed: jm.unrevealed,
                meets_target,
                mark: marks::bench_mark_view(
                    item,
                    m,
                    match jm.kind {
                        Kind::Prefix => "prefix",
                        Kind::Suffix => "suffix",
                    },
                ),
            }
        })
        .collect();
    CraftItemView {
        name: item.name.clone(),
        base_type: item.base_type.clone(),
        class: item.class.as_str().to_string(),
        rarity: match &item.rarity {
            Rarity::Normal => "Normal".to_string(),
            Rarity::Magic => "Magic".to_string(),
            Rarity::Rare => "Rare".to_string(),
            Rarity::Unique => "Unique".to_string(),
            Rarity::Other(word) => word.clone(),
        },
        item_level: item.item_level.as_ref().map(|l| l.value),
        modifiers,
    }
}

/// The item's own explicit modifiers as targets, in text order, each with
/// its floor at the tier it has; a modifier with no data modifier (an
/// unrevealed desecrated one, or one the data does not know) is left out,
/// and so is a Bloodforged one: only the forge gives it, and the item has it
/// for good.
fn own_targets(item: &Item) -> Vec<Target> {
    ch_data::join(item)
        .mods
        .iter()
        .filter_map(|jm| jm.matched())
        .map(|m| Target::new(m.mod_id.as_str(), Some(m.tier)))
        .collect()
}

fn mod_side(kind: Kind) -> ModSide {
    match kind {
        Kind::Prefix => ModSide::Prefix,
        Kind::Suffix => ModSide::Suffix,
    }
}

/// A data modifier's lines, values as `#`, joined by ` / `.
pub(crate) fn mod_text(lines: &[String]) -> String {
    lines.join(" / ")
}

/// A modifier id's text on the item's class, or the id.
fn mod_text_of(item: &Item, id: &str) -> String {
    ch_data::variant_of(item)
        .ok()
        .and_then(|(data, _)| {
            (data.find_mod(id).map(|m| &m.lines))
                .or_else(|| data.find_bloodforged(id).map(|m| &m.lines))
        })
        .map_or_else(|| id.to_string(), |lines| mod_text(lines))
}

/// A catalogue id's English name, or the id.
pub(crate) fn currency_name(id: &str) -> String {
    catalogue_item(id).map_or_else(|| id.to_string(), |c| c.name.clone())
}

/// A blueprint's source line as the route view sends it: without its web
/// addresses (a bracketed one goes with its brackets), so no view carries
/// an address; the blueprint file keeps them.
pub fn source_line(source: &str) -> String {
    let mut kept = String::new();
    let mut rest = source;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')').map(|c| open + c) else {
            break;
        };
        kept.push_str(&rest[..open]);
        if !rest[open..close].contains("://") {
            kept.push_str(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    kept.push_str(rest);
    let words: Vec<&str> = kept
        .split_whitespace()
        .filter(|w| !w.contains("://"))
        .collect();
    words.join(" ").replace(" ,", ",").replace(" ;", ";")
}

fn blueprint_name(engine: &Engine, id: &str) -> String {
    engine
        .blueprint(id)
        .map_or_else(|| id.to_string(), |r| r.blueprint().name.get_ref().clone())
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

// ---------------------------------------------------------------------------
// Rust-produced copy (`ui-design.md` § "Rust-produced copy").

/// Whether a hit of a step with this goal places one of the targets: an
/// added, desecrated, revealed or converted modifier. A removal or fill
/// step's targets are only what its binding names, and a manual step does
/// what the blueprint says.
fn places_a_target(goal: Goal) -> bool {
    matches!(
        goal,
        Goal::AddWanted | Goal::Desecrate | Goal::Reveal | Goal::Convert
    )
}

/// The texts of the target modifiers a hit of `step` may place on `item`,
/// as the planning list writes them; empty for a step that places none. A
/// last-resort mark and a forge name the targets that wait for the forge
/// (`StepView::awaits`). An add or a desecration tied to a side with no
/// bound target names that side's alone: its modifier lands there, while
/// `StepView::targets` holds both sides'.
pub fn step_targets(step: &StepView, item: &Item) -> Vec<String> {
    step_target_ids(step, item)
        .into_iter()
        .map(|id| mod_text_of(item, id))
        .collect()
}

/// The modifier ids [`step_targets`] gives the texts of, in the same order:
/// what a text is paired with, never `StepView::targets`, which may hold
/// more.
fn step_target_ids<'a>(step: &'a StepView, item: &Item) -> Vec<&'a str> {
    let ids = match step.goal {
        Goal::LastResort | Goal::Forge => &step.awaits,
        goal if places_a_target(goal) => &step.targets,
        _ => return Vec::new(),
    };
    let tied = step.side.filter(|_| {
        step.target.is_none() && matches!(step.goal, Goal::AddWanted | Goal::Desecrate)
    });
    ids.iter()
        .map(String::as_str)
        .filter(|id| tied.is_none_or(|side| target_kind(item, id).is_none_or(|k| k == side)))
        .collect()
}

/// A step's instruction. A step with a currency that places one of its
/// targets is composed from its data, never from the blueprint's text: the
/// currency, `with` each omen, the side when the step is tied to one, and
/// the targets it may place, `or` before the last:
///
/// - `Chaos Orb with Omen of Whittling for +#% to Cold Resistance (suffix)
///   or +#% to Lightning Resistance (suffix)`: not tied to a side, so each
///   target says its own;
/// - `Chaos Orb on the suffix side for +#% to Fire Resistance or +#% to
///   Cold Resistance`: tied to a side, named once.
///
/// An Exalted Orb of any grade or a desecration (a bone) never names the
/// side it is tied to ([`names_its_side`]): the item's free slots or its
/// side omen already decide where it lands, and its targets all sit on that
/// side, so none gets a `(suffix)` in its place:
///
/// - `Perfect Exalted Orb with Omen of Greater Exaltation for +#% to Cold
///   Resistance or +#% to Lightning Resistance`.
///
/// A slam with Omen of Catalysing Exaltation names its catalysts first, all
/// one instruction ([`ch_engine::CatalystUse`]):
///
/// - `Flesh Catalysts to 20% quality (16.8 on average), then Greater Exalted
///   Orb with Omen of Catalysing Exaltation for +# to maximum Life`.
///
/// A removal step with a currency names the modifiers it removes
/// ([`removal_instruction`]); `wanted` (the craft's targets) tells which are
/// unwanted. A fill step with a currency names it, `with` each omen, and the
/// side it fills (not for an exalt or a bone), any modifier being its aim:
///
/// - `Exalted Orb with Omen of Greater Exaltation and Omen of Dextral
///   Exaltation, for any modifier`.
///
/// A desecration whose action carries a Necromancy omen says the omen comes
/// first, then the bone, then the side the omen gives the desecrated
/// modifier, and the targets it may place when it has any
/// ([`necromancy_instruction`]).
///
/// A mark step says what it marks and what that becomes
/// ([`marks::mark_instruction`]), the Forgemaster's Bench its `say`; both
/// say to grab the item after them.
///
/// Any other step (no target left, or a manual step) keeps the blueprint's
/// `say`.
pub fn step_instruction(step: &StepView, item: &Item, wanted: &[Target]) -> String {
    if step.goal == Goal::Desecrate {
        if let Some(said) = step
            .action
            .as_ref()
            .and_then(|action| necromancy_instruction(step, action, item))
        {
            return said;
        }
    }
    if let Some(said) = marks::mark_instruction(step) {
        return said;
    }
    if step.goal == Goal::Forge {
        // The watch cannot read what the bench leaves.
        return format!("{}; then grab the item", step.say);
    }
    if step.goal == Goal::RemoveUnwanted {
        if let Some(action) = &step.action {
            return removal_instruction(action, item, wanted);
        }
    }
    if step.goal == Goal::RemoveDown {
        // A reroll's annulment never takes a fractured modifier: it says
        // so in the essence swap's words.
        let fractured: Vec<String> = ch_data::join(item)
            .mods
            .iter()
            .filter(|jm| jm.fractured)
            .map(|jm| item_mod_text(item, jm.index))
            .collect();
        return match fractured.as_slice() {
            [] => step.say.clone(),
            [one] => format!("{}; {one} is fractured and stays", step.say),
            many => format!(
                "{}; {} are fractured and stay",
                step.say,
                word_list(many, "and")
            ),
        };
    }
    if step.goal == Goal::Fill {
        if let Some(action) = &step.action {
            let uses = uses_words(action);
            return match step.side.or(action.side).filter(|_| names_its_side(action)) {
                Some(side) => format!("{uses} on the {} side, for any modifier", side_word(side)),
                None => format!("{uses}, for any modifier"),
            };
        }
    }
    let targets = step_targets(step, item);
    let Some(action) = step.action.as_ref().filter(|_| !targets.is_empty()) else {
        return step.say.clone();
    };
    let uses = match &action.catalyst {
        // One instruction for the whole slam: the catalysts go on first.
        Some(c) => format!(
            "{}s to {}% quality ({}), then {}",
            c.name,
            c.quality,
            c.average(),
            uses_words(action)
        ),
        None => uses_words(action),
    };
    let said = match step.side {
        // Tied to a side, an exalt's or a bone's targets all sit on it: no
        // side, and no `(prefix)` beside each target in its place.
        Some(_) if !names_its_side(action) => {
            format!("{uses} for {}", word_list(&targets, "or"))
        }
        Some(side) => format!(
            "{uses} on the {} side for {}",
            side_word(side),
            word_list(&targets, "or")
        ),
        None => {
            let each: Vec<String> = step_target_ids(step, item)
                .into_iter()
                .zip(&targets)
                .map(|(id, text)| match target_kind(item, id) {
                    Some(kind) => format!("{text} ({})", side_word(kind)),
                    None => text.clone(),
                })
                .collect();
            format!("{uses} for {}", word_list(&each, "or"))
        }
    };
    match step.swap.as_ref().and_then(|swap| swap_words(swap, step, item)) {
        Some(swap) => format!("{said}; {swap}"),
        None => said,
    }
}

/// An essence's or alloy's removal in words ([`EssenceSwap`]): the modifiers it
/// may take, by their text on the item (`one at random` when more than
/// one), then the fractured ones it leaves. `None` when it may take none.
///
/// - `it removes the unrevealed desecrated suffix or +10(9-12) to
///   Dexterity, one at random; +23(21-25)% to Fire Resistance is fractured
///   and stays`;
/// - `it removes +10(9-12) to Dexterity; …` (one candidate: certain);
/// - `it removes +10(9-12) to Dexterity or the Bloodmark, one at random`
///   ([`marks::swap_marks`]; the step's `mark_loss` line gives the chance).
fn swap_words(swap: &EssenceSwap, step: &StepView, item: &Item) -> Option<String> {
    if swap.removes.is_empty() {
        return None;
    }
    let removes: Vec<String> = swap
        .removes
        .iter()
        .zip(marks::swap_marks(&swap.removes, step.mark_loss.as_ref(), item))
        .map(|(m, mark)| mark.unwrap_or_else(|| swap_mod_words(m)))
        .collect();
    let mut said = format!("it removes {}", word_list(&removes, "or"));
    if removes.len() > 1 {
        said.push_str(", one at random");
    }
    let fractured: Vec<String> = swap.fractured.iter().map(swap_mod_words).collect();
    match fractured.as_slice() {
        [] => {}
        [one] => said.push_str(&format!("; {one} is fractured and stays")),
        many => said.push_str(&format!(
            "; {} are fractured and stay",
            word_list(many, "and")
        )),
    }
    Some(said)
}

/// A modifier such a swap may take or leaves, by its text on the item
/// (without the ` (fractured)` marker, which the words after it say); an
/// unrevealed one, or one an earlier step of the preview placed, by what
/// it is.
fn swap_mod_words(m: &SwapMod) -> String {
    let side = side_word(m.side);
    if !m.lines.is_empty() {
        let lines: Vec<&str> = m
            .lines
            .iter()
            .map(|l| l.strip_suffix(" (fractured)").unwrap_or(l))
            .collect();
        lines.join(" / ")
    } else if m.unrevealed {
        format!("the unrevealed desecrated {side}")
    } else {
        format!("the {side} an earlier step adds")
    }
}

/// Such a swap's survival line ([`ch_engine::Survival`]): the chance the
/// unrevealed desecrated modifier its removal may take survives, then the
/// instruction of the step the route takes next if it stays and if it goes
/// ([`step_instruction`], on the item that outcome leaves). An annulment
/// taken on "goes" may take the swap's own modifier: the line gives its
/// chance of sparing it and says the route re-plans if it does not. `None`
/// on a step without one.
///
/// - `The unrevealed desecrated suffix survives the swap 1 in 2 (each
///   modifier it may take equally likely: not established; that it can take
///   this one: simulator (Craft of Exile 2), not measured in game, tried
///   with Essence of Hysteria and Swift Alloy). If it stays, <reveal>. If it goes, Orb of Annulment with Omen of
///   Dextral Annulment to remove +10(9-12) to Dexterity; it takes one
///   modifier at random, so it spares +#% increased Mana Regeneration Rate
///   1 in 2; if it takes it, the route re-plans when the item is read
///   again.`
pub fn survival_line(step: &StepView, item: &Item, wanted: &[Target]) -> Option<String> {
    let swap = step.swap.as_ref()?;
    let survival = swap.survival.as_ref()?;
    let side = side_word(survival.side);
    let mut line = format!(
        "The unrevealed desecrated {side} survives the swap {} (each modifier it may take equally likely: not established; that it can take this one: simulator (Craft of Exile 2), not measured in game, tried with Essence of Hysteria and Swift Alloy).",
        hits_in_total(&survival.odds)
    );
    // "Stays": the removal took the first non-target it may take that is
    // on the item as read, a Forgemark or Bloodmark only when there is no
    // other; "goes":
    // it took the unrevealed one.
    let taken = || {
        swap.removes
            .iter()
            .filter(|m| !m.unrevealed && !m.desecrated && m.target.is_none() && !m.lines.is_empty())
    };
    let stays_item = taken()
        .find(|m| !marks::is_mark_of(item, m))
        .or_else(|| taken().next())
        .map_or_else(
            || item.clone(),
            |taken| without_modifier(item, |m| mod_lines(m) == taken.lines),
        );
    match survival.stays.as_deref() {
        Some(next) => line.push_str(&format!(
            " If it stays, {}.",
            step_instruction(next, &stays_item, wanted)
        )),
        None => line.push_str(" If it stays, read the item again for the next step."),
    }
    let gone_item = without_modifier(item, |m| {
        m.unrevealed && side_of_kind(m.kind) == Some(survival.side)
    });
    match survival.goes.as_deref() {
        Some(next) => {
            line.push_str(&format!(
                " If it goes, {}",
                step_instruction(next, &gone_item, wanted)
            ));
            let spared = step.target.as_deref().map(|id| mod_text_of(item, id));
            match (next.goal, next.odds.as_ref(), spared) {
                (Goal::RemoveUnwanted, Some(odds @ Odds::Known { .. }), Some(spared)) => {
                    line.push_str(&format!(
                        ", so it spares {spared} {}; if it takes it, the route re-plans when the item is read again.",
                        hits_in_total(odds)
                    ));
                }
                _ => line.push('.'),
            }
        }
        None => line.push_str(" If it goes, read the item again for the next step."),
    }
    Some(line)
}

/// Known odds as `<hits> in <total>`; unknown odds in [`odds_percent`]'s
/// form.
pub(crate) fn hits_in_total(odds: &Odds) -> String {
    match odds {
        Odds::Known { hits, total, .. } => format!("{hits} in {total}"),
        Odds::Unknown { .. } => odds_percent(odds),
    }
}

/// A modifier's lines as the item shows them.
fn mod_lines(m: &ch_item::Modifier) -> Vec<String> {
    m.lines.iter().map(|l| l.text.clone()).collect()
}

/// A prefix's or suffix's side; `None` for any other kind.
fn side_of_kind(kind: ch_item::ModKind) -> Option<Side> {
    match kind {
        ch_item::ModKind::Prefix => Some(Side::Prefix),
        ch_item::ModKind::Suffix => Some(Side::Suffix),
        _ => None,
    }
}

/// `item` without its first modifier `which` picks (unchanged when none
/// does): what an outcome that took that modifier leaves to read.
fn without_modifier(item: &Item, which: impl Fn(&ch_item::Modifier) -> bool) -> Item {
    let mut after = item.clone();
    if let Some(at) = after.modifiers.iter().position(which) {
        after.modifiers.remove(at);
    }
    after
}

/// A desecration's instruction when its action carries a Necromancy omen
/// (a Sinistral or Dextral omen of a desecration): the omen, then the bone
/// `with` any other omen, the side the desecrated modifier will be on, and
/// the targets it may place. A target off that side, which a route should
/// not name, says its own. `None` for an action without one.
///
/// - `Use Omen of Dextral Necromancy, then apply the Preserved Collarbone;
///   the desecrated modifier will be a suffix, for +#% to Lightning
///   Resistance`;
/// - `Use Omen of Sinistral Necromancy, then apply the Preserved Jawbone;
///   the desecrated modifier will be a prefix` (no target).
///
/// When the engine left the omen waiting for the last target's side (the
/// targets lie on both sides), it names both omens, each with its side, and
/// each target with its own:
///
/// - `Use Omen of Sinistral Necromancy if the last target is a prefix, or
///   Omen of Dextral Necromancy if it is a suffix, then apply the Preserved
///   Collarbone, for +#% to Fire Resistance (suffix) or …(prefix)`.
///
/// A lord omen (Sovereign, Liege, Blackblooded: the `lord-omen` rule) is
/// named beside the Necromancy omen, both before the bone; one that waits
/// for the last target says which target takes it:
///
/// - `Use Omen of Sinistral Necromancy and Omen of the Sovereign, then
///   apply the Preserved Collarbone; the desecrated modifier will be a
///   prefix, for #% increased Attack Damage while on Low Life`;
/// - `Use Omen of Sinistral Necromancy if the last target is a prefix, or
///   Omen of Dextral Necromancy if it is a suffix, with Omen of the
///   Sovereign if it is #% increased Attack Damage while on Low Life, then
///   apply …`.
fn necromancy_instruction(step: &StepView, action: &ChosenAction, item: &Item) -> Option<String> {
    let necromancy = action.omens.iter().enumerate().find_map(|(at, id)| {
        let omen = catalogue_item(id)?.omen.as_ref()?;
        let necromancy = omen.fits == OmenFits::Desecration && omen.change == OmenChange::Side;
        necromancy
            .then_some(omen.side)
            .flatten()
            .map(|side| (at, side))
    });
    let lord = action.omens.iter().position(|id| {
        catalogue_item(id)
            .and_then(|c| c.omen.as_ref())
            .is_some_and(|o| o.change == OmenChange::Lord)
    });
    let name_at = |at: usize| {
        action
            .omen_names
            .get(at)
            .cloned()
            .unwrap_or_else(|| currency_name(&action.omens[at]))
    };
    let (lead, side) = match necromancy {
        Some((at, side)) => {
            let mut lead = format!("Use {}", name_at(at));
            if let Some(l) = lord {
                lead.push_str(&format!(" and {}", name_at(l)));
            }
            (lead, Some((at, side)))
        }
        None if action.side_omen_waits => {
            let currency = Currency::of(&action.currency)?;
            let name = |side: Side| currency.side_omen(side).map(|e| currency_name(e.id));
            let mut lead = format!(
                "Use {} if the last target is a prefix, or {} if it is a suffix",
                name(Side::Prefix)?,
                name(Side::Suffix)?
            );
            let ids = step_target_ids(step, item);
            for waiting in &action.lord_omens_waiting {
                let text = ids
                    .iter()
                    .find(|id| **id == waiting.target)
                    .map_or_else(|| waiting.target.clone(), |id| mod_text_of(item, id));
                lead.push_str(&format!(", with {} if it is {text}", waiting.name));
            }
            (lead, None)
        }
        None => return None,
    };
    let others: Vec<String> = action
        .omen_names
        .iter()
        .enumerate()
        .filter(|(i, _)| side.is_none_or(|(at, _)| *i != at))
        .filter(|(i, _)| side.is_none() || lord != Some(*i))
        .map(|(_, name)| name.clone())
        .collect();
    let mut said = format!("{lead}, then apply the {}", action.name);
    if !others.is_empty() {
        said.push_str(" with ");
        said.push_str(&word_list(&others, "and"));
    }
    let side = side.map(|(_, side)| side);
    if let Some(side) = side {
        said.push_str(&format!(
            "; the desecrated modifier will be a {}",
            side_word(side)
        ));
    }
    let targets = step_targets(step, item);
    if !targets.is_empty() {
        let each: Vec<String> = step_target_ids(step, item)
            .into_iter()
            .zip(&targets)
            .map(|(id, text)| match target_kind(item, id) {
                Some(kind) if Some(kind) != side => format!("{text} ({})", side_word(kind)),
                _ => text.clone(),
            })
            .collect();
        said.push_str(&format!(", for {}", word_list(&each, "or")));
    }
    Some(said)
}

/// Whether a step with `action` says the side it is tied to: not for an
/// Exalted Orb of any grade ([`EXALTED_ORBS`]) nor a desecration (a bone),
/// whose side the item's free slots or its side omen already decide.
fn names_its_side(action: &ChosenAction) -> bool {
    !(EXALTED_ORBS.contains(&action.uses.as_str()) || action.effect == Effect::Desecrate)
}

/// The currency, `with` each omen.
pub(crate) fn uses_words(action: &ChosenAction) -> String {
    let mut uses = action.name.clone();
    if !action.omen_names.is_empty() {
        uses.push_str(" with ");
        uses.push_str(&word_list(&action.omen_names, "and"));
    }
    uses
}

/// A removal step's instruction: the currency with its omens and the
/// modifier it removes, by its text as the item shows it. A whittle (an
/// omen that removes the lowest-level modifier) names the removable
/// modifier of the lowest level, or each that shares it, and says of which
/// ones it is the lowest: a side's with an Erasure omen, those not fractured
/// where a fractured one is lower still; any other removal
/// names the unwanted removable modifiers and says the orb takes one at
/// random. Fractured modifiers, and those off the action's side, are not
/// removable.
///
/// - `Chaos Orb with Omen of Whittling to remove +45(33-60) to Accuracy
///   Rating, the lowest-level modifier`;
/// - `Chaos Orb with Omen of Whittling and Omen of Sinistral Erasure to
///   remove +45(33-60) to Accuracy Rating, the lowest-level prefix`;
/// - `Orb of Annulment to remove +95(90-104) to maximum Mana or
///   +200(168-236) to Accuracy Rating; it takes one modifier at random`.
fn removal_instruction(action: &ChosenAction, item: &Item, wanted: &[Target]) -> String {
    let uses = uses_words(action);
    let join = ch_data::join(item);
    let side = action.side.map(|s| match s {
        Side::Prefix => Kind::Prefix,
        Side::Suffix => Kind::Suffix,
    });
    let removable: Vec<&JoinedMod> = join
        .mods
        .iter()
        .filter(|m| !m.fractured && side.is_none_or(|s| s == m.kind))
        .collect();
    let shown = |m: &JoinedMod| {
        let lines: Vec<&str> = item.modifiers[m.index]
            .lines
            .iter()
            .map(|l| l.text.as_str())
            .collect();
        lines.join(" / ")
    };
    let whittle = action.omens.iter().any(|id| {
        catalogue_item(id)
            .and_then(|c| c.omen.as_ref())
            .is_some_and(|o| o.change == OmenChange::RemoveLowestLevel)
    });
    if whittle {
        let of = action.side.map_or("modifier", Side::name);
        let levels: Option<Vec<(u32, &JoinedMod)>> = removable
            .iter()
            .map(|m| m.matched().map(|found| (found.tier_ilvl, *m)))
            .collect();
        let lowest = levels
            .as_ref()
            .and_then(|l| l.iter().map(|(level, _)| *level).min());
        return match (levels, lowest) {
            (Some(levels), Some(lowest)) => {
                let at: Vec<String> = levels
                    .iter()
                    .filter(|(level, _)| *level == lowest)
                    .map(|(_, m)| shown(m))
                    .collect();
                let past = join.mods.iter().any(|m| {
                    m.fractured
                        && side.is_none_or(|s| s == m.kind)
                        && m.matched().is_some_and(|found| found.tier_ilvl <= lowest)
                });
                let past = if past { " that is not fractured" } else { "" };
                match at.as_slice() {
                    [one] => format!("{uses} to remove {one}, the lowest-level {of}{past}"),
                    _ => format!(
                        "{uses} to remove the lowest-level {of}{past}: {}",
                        word_list(&at, "or")
                    ),
                }
            }
            _ => format!("{uses} to remove the lowest-level {of}"),
        };
    }
    let floors = target_floors(item, wanted);
    // A Forgemark or Bloodmark is no modifier to be rid of: the step's
    // `mark_loss` line says the removal may take it.
    let unwanted: Vec<String> = removable
        .iter()
        .filter(|m| !item.modifiers[m.index].is_bench_mark())
        .filter(|m| {
            !m.matched().is_some_and(|found| {
                floors
                    .iter()
                    .any(|(id, floor)| *id == found.mod_id && found.tier <= *floor)
            })
        })
        .map(|m| shown(m))
        .collect();
    if unwanted.is_empty() {
        format!("{uses}; it takes one modifier at random")
    } else {
        format!(
            "{uses} to remove {}; it takes one modifier at random",
            word_list(&unwanted, "or")
        )
    }
}

/// A modifier id's side on the item's class.
fn target_kind(item: &Item, id: &str) -> Option<Side> {
    let (data, _) = ch_data::variant_of(item).ok()?;
    let kind = (data.find_mod(id).map(|m| m.kind)).or(data.find_bloodforged(id).map(|m| m.kind))?;
    Some(match kind {
        Kind::Prefix => Side::Prefix,
        Kind::Suffix => Side::Suffix,
    })
}

pub(crate) fn side_word(side: Side) -> &'static str {
    match side {
        Side::Prefix => "prefix",
        Side::Suffix => "suffix",
    }
}

/// `a`, `a <last> b`, `a, b <last> c`.
pub(crate) fn word_list(items: &[String], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., end] => format!("{} {last} {end}", rest.join(", ")),
    }
}

/// The odds in words: `~12% (8000 of 69500 weight)` (an integer percent
/// from 10, one decimal from 1 to under 10, `under 1%` above 0 and under 1),
/// `certain (<basis>)` at 100, `no chance (<basis>)` at 0, and
/// `odds unknown: <reason>`.
pub fn odds_words(odds: &Odds) -> String {
    match odds {
        Odds::Unknown { reason } => format!("odds unknown: {reason}"),
        Odds::Known { basis, .. } => format!("{} ({basis})", odds_percent(odds)),
    }
}

/// The odds' detail, kept beside the short form ([`odds_percent`]) for the
/// page to open on demand: a known chance's basis (its weights, their
/// sources and dates, `an estimate`), or why the odds are unknown.
pub fn odds_detail(odds: &Odds) -> String {
    match odds {
        Odds::Unknown { reason } => reason.clone(),
        Odds::Known { basis, .. } => basis.clone(),
    }
}

/// The odds' percent form, as [`odds_words`] writes it before the basis:
/// `~12%`, `~5.0%`, `under 1%`, `certain`, `no chance`; `odds unknown`
/// for unknown odds.
pub fn odds_percent(odds: &Odds) -> String {
    match odds {
        Odds::Unknown { .. } => ODDS_UNKNOWN.to_string(),
        Odds::Known { percent, .. } => percent_words(*percent),
    }
}

/// A percent from 0 to 100 in [`odds_percent`]'s forms.
fn percent_words(p: f64) -> String {
    if p >= 100.0 {
        "certain".to_string()
    } else if p <= 0.0 {
        "no chance".to_string()
    } else if p < 1.0 {
        "under 1%".to_string()
    } else if p < 10.0 {
        format!("~{p:.1}%")
    } else {
        format!("~{p:.0}%")
    }
}

/// A reveal step's blocker line ([`Engine::blocker_advice`]): `If <target>
/// is not offered, take <modifiers> (keeps out <competitors>): the <side>
/// exalt's chance of a target goes from <before> to <after>`, then `; else
/// <modifiers> (keeps out …): from <before> to <after>` for each further
/// pick, best first, in [`odds_percent`]'s forms. Where the weights those
/// chances count come from ends the line in brackets, each source said
/// once whatever count of its tiers each chance holds, and `some of them
/// an estimate` when a chance counts a flagged weight; a line none of whose
/// chances counts a weight has no brackets.
pub fn blocker_line(advice: &BlockerAdvice) -> String {
    let target = advice
        .target
        .as_ref()
        .map(|t| mod_text(&t.lines))
        .unwrap_or_else(|| "the target".to_string());
    let before = odds_percent(&advice.before);
    let texts =
        |mods: &[BlockerMod]| -> Vec<String> { mods.iter().map(|m| mod_text(&m.lines)).collect() };
    let pick = |p: &BlockerPick| {
        let keeps = texts(&p.keeps_out);
        let mods = word_list(&texts(&p.mods), "or");
        if keeps.is_empty() {
            mods
        } else {
            format!("{mods} (keeps out {})", word_list(&keeps, "and"))
        }
    };
    let mut line = format!("If {target} is not offered, take ");
    for (i, p) in advice.picks.iter().enumerate() {
        let after = odds_percent(&p.after);
        if i == 0 {
            line.push_str(&format!(
                "{}: the {} exalt's chance of a target goes from {before} to {after}",
                pick(p),
                side_word(advice.side)
            ));
        } else {
            line.push_str(&format!("; else {}: from {before} to {after}", pick(p)));
        }
    }
    let mut sources: Vec<String> = Vec::new();
    let mut estimate = false;
    for odds in std::iter::once(&advice.before).chain(advice.picks.iter().map(|p| &p.after)) {
        let Some(weights) = odds.weights() else {
            continue;
        };
        estimate |= weights.estimate;
        for source in weight_sources(weights) {
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    if !sources.is_empty() {
        let estimate = if estimate {
            ", some of them an estimate"
        } else {
            ""
        };
        line.push_str(&format!(" ({}{estimate})", sources.join("; ")));
    }
    line
}

/// Where the weights a chance counts come from, one phrase per source, read
/// from the chance's data (`ch-data`'s `WeightSources`), never from its
/// basis text, which also holds a count of the pool's tiers: poe2db's
/// weights with their fetch date, called pre-1.0 where they are, then each
/// other source with the date it was read. Nothing for a chance that counts
/// no weight.
fn weight_sources(weights: &WeightSources) -> Vec<String> {
    weights
        .poe2db
        .iter()
        .map(Poe2dbWeights::words)
        .chain(
            weights
                .overrides
                .iter()
                .map(|s| format!("weights from {} read {}", s.name, s.read)),
        )
        .collect()
}

/// A target's floor options: `As high as possible (T<best>)`, or `As high
/// as possible (T<best>, T<accepted> accepted)` when a guaranteed currency
/// lowers the flexible floor to `accepted`, then `At least T<n>` per tier
/// the item level reaches, best first.
pub fn floor_options(
    best: u32,
    accepted: u32,
    tiers: impl IntoIterator<Item = u32>,
) -> Vec<FloorOption> {
    let mut tiers: Vec<u32> = tiers.into_iter().collect();
    tiers.sort_unstable();
    tiers.dedup();
    let label = if accepted > best {
        format!("As high as possible (T{best}, T{accepted} accepted)")
    } else {
        format!("As high as possible (T{best})")
    };
    std::iter::once(FloorOption { floor: None, label })
    .chain(tiers.into_iter().map(|t| FloorOption {
        floor: Some(t),
        label: format!("At least T{t}"),
    }))
    .collect()
}

/// The fallback line of a step of a listed blueprint whose chosen way is
/// not the blueprint's first: `<used name> instead of <first alternative's
/// name>: <names> blocked`, or `…: does not fit this item` when no
/// passed-over alternative names a blocked id. `None` when the first way
/// was taken. A state-ordered step's line is [`state_fallback_line`].
pub fn fallback_line(
    blueprint: &Blueprint,
    step: &StepView,
    item: &Item,
    blocked: &[String],
) -> Option<String> {
    let action = step.action.as_ref()?;
    if action.alternative == 0 {
        return None;
    }
    let bp_step = blueprint_step(blueprint, &step.id)?;
    let first = bp_step.actions.first()?.get_ref();
    let first_name = action_name(first.currency.get_ref());
    let sides = side_omen_sides(item, step);
    // A listed step is evaluated on `item` itself.
    let left_out = exaltation_left_out(item);
    let mut names: Vec<String> = Vec::new();
    for passed in bp_step.actions.iter().take(action.alternative) {
        let ids = match sides.as_slice() {
            [] => action_ids(passed.get_ref(), item, None, &left_out),
            _ => sides
                .iter()
                .flat_map(|&side| action_ids(passed.get_ref(), item, Some(side), &left_out))
                .collect(),
        };
        for id in ids {
            if blocked.contains(&id) {
                let name = currency_name(&id);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    let why = if names.is_empty() {
        "does not fit this item".to_string()
    } else {
        format!("{} blocked", names.join(", "))
    };
    Some(format!("{} instead of {first_name}: {why}", action.name))
}

/// The fallback line of a state-ordered step. The engine passes
/// alternatives over by its own rules too (a whittle that is not certain, a
/// side omen with nothing on the other side to protect), and that is no
/// fallback: the line shows only when a blocked id made it pass one over.
/// `without` gives the engine's pick of the same step, on the same item,
/// with a list that leaves out the blocked ids the passed-over alternatives
/// name; when it then takes an earlier alternative, the line is `<used, with
/// its omens> instead of <that alternative, with its omens>: <names>
/// blocked`. `None` otherwise. A side Exaltation omen the engine left out
/// of either pick (`ChosenAction::omens_left_out`, on the item as the
/// projection finds it, which `item` need not be) is in neither half and
/// is no reason.
pub fn state_fallback_line(
    blueprint: &Blueprint,
    step: &StepView,
    item: &Item,
    blocked: &[String],
    without: impl FnOnce(&[String]) -> Option<StepView>,
) -> Option<String> {
    let action = step.action.as_ref()?;
    let used = action.alternative;
    if used == 0 {
        return None;
    }
    let bp_step = blueprint_step(blueprint, &step.id)?;
    let side = target_side(item, step);
    let mut left_out = action.omens_left_out.clone();
    // The blocked ids each passed-over alternative names.
    let named: Vec<Vec<String>> = bp_step
        .actions
        .iter()
        .take(used)
        .map(|a| {
            let mut ids = action_ids(a.get_ref(), item, side, &left_out);
            ids.retain(|id| blocked.contains(id));
            ids
        })
        .collect();
    let mut passed: Vec<String> = Vec::new();
    for id in named.iter().flatten() {
        if !passed.contains(id) {
            passed.push(id.clone());
        }
    }
    if passed.is_empty() {
        return None;
    }
    let list: Vec<String> = blocked
        .iter()
        .filter(|id| !passed.contains(id))
        .cloned()
        .collect();
    let other = without(&list).filter(|s| s.id == step.id)?;
    let other = other.action.as_ref()?;
    let taken = other.alternative;
    if taken >= used {
        return None;
    }
    for id in &other.omens_left_out {
        if !left_out.contains(id) {
            left_out.push(id.clone());
        }
    }
    let reason = |ids: &[String]| -> Vec<String> {
        ids.iter()
            .filter(|id| !left_out.contains(id))
            .cloned()
            .collect()
    };
    // A whittle can be kept from fitting by its annulments being blocked:
    // then the ids it names itself are not the reason, the others are.
    let mut ids = reason(&named[taken]);
    if ids.is_empty() {
        ids = reason(&passed);
    }
    if ids.is_empty() {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for id in &ids {
        let name = currency_name(id);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Some(format!(
        "{} instead of {}: {} blocked",
        uses_words(action),
        alternative_words(bp_step.actions[taken].get_ref(), side, &left_out),
        names.join(", ")
    ))
}

/// The blueprint's step with id `id`.
fn blueprint_step<'a>(blueprint: &'a Blueprint, id: &str) -> Option<&'a Step> {
    blueprint
        .steps
        .iter()
        .map(|s| s.get_ref())
        .find(|s| s.id.get_ref() == id)
}

/// A blueprint action in words: its currency, `with` each omen it names,
/// the side omen resolved for `side`. Omen of Greater Exaltation's
/// placeholder is left out: it names the omen only where two slots are free;
/// so is the lord omen's, which names one only for a lord's target, and a
/// side Exaltation omen in `left_out` ([`exaltation_left_out`]).
fn alternative_words(
    action: &ch_engine::ch_blueprint::Action,
    side: Option<Side>,
    left_out: &[String],
) -> String {
    let written = action.currency.get_ref().as_str();
    let currency = Currency::of(written);
    let exalt = EXALTED_ORBS.contains(&written);
    let omens: Vec<String> = action
        .omens
        .iter()
        .filter_map(|o| match o.get_ref().as_str() {
            SIDE_OMEN => currency
                .zip(side)
                .and_then(|(c, s)| c.side_omen(s))
                .map(|e| e.id),
            GREATER_OMEN | LORD_OMEN => None,
            id => Some(id),
        })
        .filter(|id| !(exalt && left_out.iter().any(|l| l == id)))
        .map(currency_name)
        .collect();
    let mut words = action_name(written);
    if !omens.is_empty() {
        words.push_str(" with ");
        words.push_str(&word_list(&omens, "and"));
    }
    words
}

/// The side a step's omens are for: its bound target's, or its own.
fn target_side(item: &Item, step: &StepView) -> Option<Side> {
    let from_target = step.target.as_deref().and_then(|id| target_kind(item, id));
    from_target.or(step.side)
}

/// The sides a listed step's `side-omen` may resolve to, as the engine
/// resolves it: the bound target's or the step's `side`; else the side
/// every one of the step's targets shares, or both when they lie on both
/// sides (an omen waiting for the last target's side, which either side's
/// omen being blocked passes over). Empty when the step has no target.
fn side_omen_sides(item: &Item, step: &StepView) -> Vec<Side> {
    if let Some(side) = target_side(item, step) {
        return vec![side];
    }
    let mut sides = Vec::new();
    for side in step.targets.iter().filter_map(|id| target_kind(item, id)) {
        if !sides.contains(&side) {
            sides.push(side);
        }
    }
    sides
}

/// The side Exaltation omen an Exalted Orb of any grade lands without on
/// `item`, as the engine leaves it out (`ChosenAction::omens_left_out`):
/// the one naming the side that has a free slot while the other side has
/// none (docs/models/crafting-slots-spec.md, "A side Exaltation omen with
/// the other side full"). A side's free slots are the item's limit for its
/// rarity less its modifiers there, fractured, desecrated and unrevealed
/// ones counted, as the engine counts them. Empty while both sides have
/// room, or neither.
fn exaltation_left_out(item: &Item) -> Vec<String> {
    let Some(limits) = ch_data::item_affix_limits(item, &item.rarity) else {
        return Vec::new();
    };
    let join = ch_data::join(item);
    let free = |kind: Kind| {
        let used = join.mods.iter().filter(|m| m.kind == kind).count();
        limits.on(kind).saturating_sub(used)
    };
    let open = match (free(Kind::Prefix), free(Kind::Suffix)) {
        (0, s) if s > 0 => Side::Suffix,
        (p, 0) if p > 0 => Side::Prefix,
        _ => return Vec::new(),
    };
    Currency::of(EXALTED_ORBS[0])
        .and_then(|c| c.side_omen(open))
        .map(|e| vec![e.id.to_string()])
        .unwrap_or_default()
}

/// Every id a blueprint action names, its placeholders resolved as far as
/// the item allows (every bone `desecrate` may use; the side omen of the
/// target's side), less a side Exaltation omen in `left_out` on an Exalted
/// Orb ([`exaltation_left_out`]): the engine never checks it against the
/// blocked list.
fn action_ids(
    action: &ch_engine::ch_blueprint::Action,
    item: &Item,
    side: Option<Side>,
    left_out: &[String],
) -> Vec<String> {
    let written = action.currency.get_ref().as_str();
    let currency = Currency::of(written);
    let exalt = EXALTED_ORBS.contains(&written);
    let mut ids = Vec::new();
    match currency {
        Some(Currency::Desecrate) => {
            let group = ItemGroup::of_class(item.class.as_str());
            let level = item.item_level.as_ref().map_or(0, |l| l.value);
            if let Some(group) = group {
                ids.extend(bones_for(group, level).iter().map(|b| b.id.to_string()));
            }
        }
        Some(Currency::Reveal) => {}
        _ => ids.push(written.to_string()),
    }
    let kept = |id: &str| !(exalt && left_out.iter().any(|l| l == id));
    for omen in &action.omens {
        let id = omen.get_ref().as_str();
        if id == SIDE_OMEN {
            let resolved = currency.zip(side).and_then(|(c, s)| c.side_omen(s));
            ids.extend(resolved.filter(|e| kept(e.id)).map(|e| e.id.to_string()));
        } else if id == LORD_OMEN {
            // A blocked lord omen resolves to nothing and never passes an
            // alternative over, so it names no id here.
        } else if kept(id) {
            ids.push(id.to_string());
        }
    }
    ids
}

/// A blueprint action's currency, in words.
fn action_name(written: &str) -> String {
    match Currency::of(written) {
        Some(Currency::Desecrate) => "a bone".to_string(),
        Some(Currency::Reveal) => "Reveal at the Well of Souls".to_string(),
        _ => currency_name(written),
    }
}

/// What a miss branch says when it leads to a removal step: the modifier
/// the miss brings does not exist yet, so the step says how once it is
/// shown (whittle or annul, decided then by the modifier levels).
pub const REMOVED_NEXT: &str =
    "the new modifier is removed next; the step says how once it is shown";

/// The two branch lines of a step: `On a hit: …` and `On a miss: …`. The
/// next step is named by its composed instruction ([`step_instruction`] of
/// the route's step, for the targets still missing on `item`); a step the
/// route left out by the blueprint's text. A miss that leads to a removal
/// step says [`REMOVED_NEXT`].
pub fn branch_lines(
    blueprint: &Blueprint,
    route: &[StepView],
    step_id: &str,
    item: &Item,
    targets: &[Target],
) -> (String, String) {
    let steps: Vec<&Step> = blueprint.steps.iter().map(|s| s.get_ref()).collect();
    let Some(index) = steps.iter().position(|s| s.id.get_ref() == step_id) else {
        return (
            "On a hit: see the blueprint".to_string(),
            "On a miss: see the blueprint".to_string(),
        );
    };
    let to = Where {
        steps: &steps,
        index,
        route,
        item,
        targets,
    };
    let step = steps[index];
    let hit = match &step.on_hit {
        Some(t) => to.say(t.get_ref(), false),
        None if step.until.is_some() => format!(
            "this step again until its condition holds, then {}",
            to.say(&Transition::Next, false)
        ),
        None => to.say(&Transition::Next, false),
    };
    let miss = to.say(&step.miss_transition(), true);
    (format!("On a hit: {hit}"), format!("On a miss: {miss}"))
}

/// What a state-ordered route's miss line says: a miss leaves an item the
/// projection did not foresee, and the engine picks the next step from it.
pub const PICKED_AFTER_MISS: &str = "the next step is picked from the item after the miss";

/// What its miss line says on a forge a target waits for (1.0.5): what came
/// instead holds the slot for good, and nothing more can be marked.
pub const FAILED_AFTER_MISS: &str =
    "the craft has failed, and what came instead is fractured for good";

/// What a state-ordered route's hit line says when there is no projection
/// to name the next step from: the route's starts no longer fit the item
/// (both sides full, or a magic route's item made rare), and a step missed
/// since the projection made when the craft started.
pub const PICKED_AFTER_HIT: &str = "the next step is picked from the item after the hit";

/// The two branch lines of a state-ordered route's step `step_id`, on the
/// item it is shown on. The hit line names the projection's next step by
/// its composed instruction ([`step_instruction`]), or says the craft is
/// done when the step is the projection's last. The projection is the route
/// the engine previews from that item with the craft's targets and blocked
/// list; when the engine previews none from it (no start fits the item as
/// it stands), the one made when the craft started, while every step so far
/// hit and the craft stands where it said; else [`PICKED_AFTER_HIT`]. The
/// miss line says [`PICKED_AFTER_MISS`], or, on a forge a target waits for,
/// that a miss ends the craft ([`FAILED_AFTER_MISS`]).
pub(crate) fn state_branch_lines(
    engine: Option<&Engine>,
    g: &Guiding,
    step_id: &str,
) -> (String, String) {
    let item = &g.item.item;
    let targets = &g.guide.targets;
    let starts_here = |steps: &[StepView]| steps.first().is_some_and(|s| s.id == step_id);
    let now = engine
        .and_then(|e| {
            e.start_with(
                &g.guide.blueprint,
                item,
                targets,
                &g.guide.blocked,
                g.guide.switches(),
            )
            .ok()
        })
        .map(|started| started.route.steps)
        .filter(|steps| starts_here(steps));
    let followed = || {
        let at = g.history.len();
        let all_hit = g.history.iter().all(|h| h.result == OutcomeWord::Hit);
        g.route
            .steps
            .get(at..)
            .filter(|steps| all_hit && starts_here(steps))
            .map(<[StepView]>::to_vec)
    };
    let projection = now.or_else(followed);
    let hit = match projection.as_deref() {
        Some([_, next, ..]) => in_a_line(step_instruction(next, item, targets)),
        Some(_) => "the craft is done".to_string(),
        None => PICKED_AFTER_HIT.to_string(),
    };
    let fails = matches!(&g.next, Next::Step { step } if step.id == step_id && step.miss == Some(StepMiss::Failed));
    let miss = if fails { FAILED_AFTER_MISS } else { PICKED_AFTER_MISS };
    (format!("On a hit: {hit}"), format!("On a miss: {miss}"))
}

/// Where a branch goes, from the step at `index`.
struct Where<'a> {
    steps: &'a [&'a Step],
    index: usize,
    route: &'a [StepView],
    item: &'a Item,
    targets: &'a [Target],
}

impl Where<'_> {
    fn say(&self, t: &Transition, miss: bool) -> String {
        let to = match t {
            Transition::Next => self.steps.get(self.index + 1),
            Transition::Goto(id) => match self.steps.iter().find(|s| s.id.get_ref() == id) {
                Some(s) => Some(s),
                None => return id.clone(),
            },
            Transition::Repeat => return "this step again".to_string(),
            Transition::Restart => return "start over".to_string(),
            Transition::Abandon => return "give the item up".to_string(),
            Transition::Done => return "the craft is done".to_string(),
        };
        match to {
            Some(step) => self.name(step, miss),
            None => "the craft is done".to_string(),
        }
    }

    /// A step by its composed instruction on the item, for the targets the
    /// item still misses (all of them when it misses none).
    fn name(&self, step: &Step, miss: bool) -> String {
        if miss && *step.goal.get_ref() == Goal::RemoveUnwanted {
            return REMOVED_NEXT.to_string();
        }
        let Some(view) = self.route.iter().find(|s| s.id == *step.id.get_ref()) else {
            return step.say.get_ref().clone();
        };
        let mut view = view.clone();
        let floors = target_floors(self.item, self.targets);
        let met: Vec<String> = ch_data::join(self.item)
            .mods
            .iter()
            .filter_map(|m| m.matched())
            .filter(|found| {
                floors
                    .iter()
                    .any(|(id, floor)| *id == found.mod_id && found.tier <= *floor)
            })
            .map(|found| found.mod_id.clone())
            .collect();
        if view.targets.iter().any(|id| !met.contains(id)) {
            view.targets.retain(|id| !met.contains(id));
        }
        in_a_line(step_instruction(&view, self.item, self.targets))
    }
}

/// A composed instruction as a branch line names it, after `On a hit:` or
/// `then`: the Necromancy sentence's leading `Use` in lower case
/// (`then use Omen of Dextral Necromancy, then apply the …`). Any other
/// instruction starts with a name and is kept as it is.
fn in_a_line(instruction: String) -> String {
    match instruction.strip_prefix("Use ") {
        Some(rest) => format!("use {rest}"),
        None => instruction,
    }
}

/// The history summary of one outcome: the targets gained or lost with
/// their tier, a roll below its floor, or the reasons. It carries no
/// outcome word: the pages show the result's own beside it, and the status
/// line adds it (`Hit: gained +#% to Fire Resistance (T3).`).
pub fn summary(outcome: &Outcome, item: &Item) -> String {
    let wanted = |w: &WantedMod| {
        // A Bloodforged modifier has one tier, which says nothing.
        if bloodforged_of(item, &w.mod_id).is_some() {
            return mod_text_of(item, &w.mod_id);
        }
        let tier = w
            .tier
            .map_or_else(|| "no tier".to_string(), |t| format!("T{t}"));
        format!("{} ({tier})", mod_text_of(item, &w.mod_id))
    };
    let mut parts: Vec<String> = Vec::new();
    if outcome.result == OutcomeKind::Unexpected && !outcome.reasons.is_empty() {
        parts.push(outcome.reasons.join("; "));
    }
    if !outcome.gained.is_empty() {
        let list: Vec<String> = outcome.gained.iter().map(wanted).collect();
        parts.push(format!("gained {}", list.join(", ")));
    }
    if !outcome.lost.is_empty() {
        let list: Vec<String> = outcome.lost.iter().map(wanted).collect();
        parts.push(format!("lost {}", list.join(", ")));
    }
    for b in &outcome.below_floor {
        parts.push(format!("{} below its floor T{}", wanted(b), b.floor));
    }
    if parts.is_empty() {
        parts.push(
            match outcome.result {
                OutcomeKind::Hit => "the step did what it is for, no target gained or lost",
                _ => "no target gained or lost",
            }
            .to_string(),
        );
    }
    parts.join("; ")
}

/// An outcome's word, as the status line leads with it.
pub fn outcome_title(word: OutcomeWord) -> &'static str {
    match word {
        OutcomeWord::Hit => "Hit",
        OutcomeWord::Miss => "Miss",
        OutcomeWord::Unexpected => "Unexpected",
    }
}

// ---------------------------------------------------------------------------
// Chance, tries and the reroll routes (`ui-design.md` § "Chance, tries and
// the reroll routes", § "A split removal").

/// A chance from 0 to 1 in the odds' percent forms: `certain` at 1 (within
/// rounding), `no chance` at 0, else as [`odds_percent`] writes a percent,
/// but `over 99%` for one short of certain that would round to `~100%`: a
/// route whose tries can still end without the item (a fractured
/// non-target that leaves a target no room) never reads as a sure thing.
fn chance_percent(chance: f64) -> String {
    if chance >= 1.0 - 1e-9 {
        "certain".to_string()
    } else if chance >= 0.995 {
        "over 99%".to_string()
    } else {
        percent_words(chance * 100.0)
    }
}

/// A count of tries or uses: one decimal under 10 (`8.3`, a whole one
/// without its `.0`), a whole number from 10 up with a thousands separator
/// past 999 (`145`, `1,250`).
fn count_form(x: f64) -> String {
    if x < 10.0 {
        let s = format!("{x:.1}");
        return s.strip_suffix(".0").map_or_else(|| s.clone(), str::to_string);
    }
    let whole = format!("{x:.0}");
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A step's average tries: `On average <n> tries.` on a step the route
/// repeats until it lands (the engine's tries above 1). `None` on a step
/// taken once, a certain step, one with unknown odds, and where the engine
/// worked no tries (a listed route).
pub fn tries_line(step: &StepView) -> Option<String> {
    let tries = step.tries?;
    let uncertain = matches!(step.odds, Some(Odds::Known { percent, .. }) if percent < 100.0);
    (uncertain && tries > 1.0 + 1e-9).then(|| format!("On average {} tries.", count_form(tries)))
}

/// A removal's or a swap's risk: `Takes a target <h> in <n>: <targets>.`,
/// and for a swap placed at the least risky point of its route why it is
/// there. The route that keeps the targets is the preview's
/// ([`keeper_sentence`]). `None` on a step that takes no target.
pub fn risk_line(step: &StepView, item: &Item) -> Option<String> {
    let risk = step.risk.as_ref()?;
    let names: Vec<String> = risk.targets.iter().map(|t| mod_text_of(item, t)).collect();
    let mut line = format!(
        "Takes a target {} in {}: {}.",
        risk.targets.len(),
        risk.of,
        word_list(&names, "or")
    );
    if step.placed == Some(Placed::LowestLoss) {
        line.push_str(
            " No point of the route leaves only non-targets for it to take; this one risks least.",
        );
    }
    Some(line)
}

/// A simulator label as the end of a sentence: `simulator reading (Craft of
/// Exile 2), not measured in game`.
fn reading(label: &str) -> String {
    label.replacen("simulator", "simulator reading", 1)
}

/// A step's note: the Fracturing Orb step of a blueprint that relies on
/// `fracture-any-class` (every class taken as fracturable, a simulator
/// reading). `None` otherwise.
pub fn note_line(blueprint: &Blueprint, step: &StepView) -> Option<String> {
    let fractures = step
        .action
        .as_ref()
        .is_some_and(|a| a.effect == Effect::Fracture);
    let relies = blueprint
        .relies_on
        .as_ref()
        .is_some_and(|r| r.get_ref().iter().any(|f| f.get_ref() == "fracture-any-class"));
    (fractures && relies).then(|| {
        format!(
            "That every class can be fractured is a {}.",
            reading(SIMULATOR_LABEL)
        )
    })
}

/// A split removal's outcomes, each with its line and its steps numbered on
/// from `number`, the split's place; a step that splits again carries its
/// own. Empty on a step that does not split.
fn outcome_views(
    blueprint: Option<&Blueprint>,
    split: &StepView,
    number: usize,
    item: &Item,
    blocked: &[String],
    targets: &[Target],
) -> Vec<OutcomeView> {
    let lines = outcome_lines(item, targets, split);
    split
        .outcomes
        .iter()
        .zip(lines)
        .map(|(o, text)| OutcomeView {
            text,
            steps: o
                .steps
                .iter()
                .enumerate()
                .map(|(j, s)| {
                    let shown = Shown {
                        step: s.clone(),
                        by_level: false,
                    };
                    let place = number + 1 + j;
                    let mut line =
                        step_line(blueprint, &shown, place, item, blocked, targets, |_| None);
                    line.outcomes = outcome_views(blueprint, s, place, item, blocked, targets);
                    line
                })
                .collect(),
            rejected: o.rejected.as_ref().map(ToString::to_string),
        })
        .collect()
}

/// Each outcome's line: `If <modifier> goes (<share>):` for the outcome
/// that took the modifier deciding the split, `If <modifier> stays
/// (<share>):` for one that left it (several joined by `and`, which then
/// `go` or `stay`), or `Outcome <k> of <n> (<share>):` when no modifier on
/// the item decides it. The deciding modifiers are those on the item, not
/// meeting a target, that share a family with a target an outcome leaves
/// behind (`Leaves`).
fn outcome_lines(item: &Item, targets: &[Target], split: &StepView) -> Vec<String> {
    let join = ch_data::join(item);
    let data = ch_data::variant_of(item).ok().map(|(data, _)| data);
    let family_of = |id: &str| -> Vec<String> {
        data.and_then(|d| d.find_mod(id))
            .map(|m| m.family.clone())
            .unwrap_or_default()
    };
    let floors = target_floors(item, targets);
    // The item's modifiers that do not meet a target, with their families.
    let others: Vec<(String, Vec<String>)> = join
        .mods
        .iter()
        .filter_map(|jm| {
            let m = jm.matched()?;
            let meets = floors
                .iter()
                .any(|(id, floor)| *id == m.mod_id && m.tier <= *floor);
            (!meets).then(|| (item_mod_text(item, jm.index), m.family.clone()))
        })
        .collect();
    let deciding_for = |ids: &[&String]| -> Vec<String> {
        let families: Vec<String> = ids.iter().flat_map(|id| family_of(id)).collect();
        others
            .iter()
            .filter(|(_, f)| f.iter().any(|x| families.contains(x)))
            .map(|(text, _)| text.clone())
            .collect()
    };
    fn left(o: &ch_engine::SplitOutcome) -> Vec<&String> {
        o.leaves
            .swap_conflict
            .iter()
            .chain(&o.leaves.family_excludes)
            .collect()
    }
    let every: Vec<&String> = split.outcomes.iter().flat_map(left).collect();
    let deciding = deciding_for(&every);
    let n = split.outcomes.len();
    split
        .outcomes
        .iter()
        .enumerate()
        .map(|(k, o)| {
            let share = share_words(o.share);
            let stays = deciding_for(&left(o));
            let verb = |one: &str, many: &str, list: &[String]| {
                if list.len() == 1 { one } else { many }.to_string()
            };
            if !stays.is_empty() {
                let v = verb("stays", "stay", &stays);
                format!("If {} {v} ({share}):", word_list(&stays, "and"))
            } else if !deciding.is_empty() {
                let v = verb("goes", "go", &deciding);
                format!("If {} {v} ({share}):", word_list(&deciding, "and"))
            } else {
                format!("Outcome {} of {n} ({share}):", k + 1)
            }
        })
        .collect()
}

/// A modifier on the item by its lines, joined by ` / `, without its
/// `(fractured)` marker.
fn item_mod_text(item: &Item, index: usize) -> String {
    let lines: Vec<String> = item.modifiers[index]
        .lines
        .iter()
        .map(|l| unmarked(&l.text))
        .collect();
    lines.join(" / ")
}

/// A modifier line without its `(fractured)` marker.
fn unmarked(text: &str) -> String {
    text.trim_end()
        .strip_suffix("(fractured)")
        .map_or(text, str::trim_end)
        .to_string()
}

/// An outcome's share: `<a> in <b>, <p>` when a fraction with a
/// denominator up to 12 is exact, else the percent alone.
fn share_words(share: f64) -> String {
    let percent = chance_percent(share);
    (1..=12u32)
        .find_map(|b| {
            let a = (share * f64::from(b)).round();
            ((a / f64::from(b) - share).abs() < 1e-9 && a >= 1.0)
                .then(|| format!("{a:.0} in {b}, {percent}"))
        })
        .unwrap_or(percent)
}

/// Whether a step of `steps`, or of an outcome below one, may take a
/// target.
fn any_risk(steps: &[StepView]) -> bool {
    steps
        .iter()
        .any(|s| s.risk.is_some() || s.outcomes.iter().any(|o| any_risk(&o.steps)))
}

/// The risk line's second sentence in a preview: `Route <k> keeps them.`
/// naming the first other state-ordered route of the plan that finishes
/// and has no step that may take a target, else `No route keeps them.`
fn keeper_sentence(plan: &Plan, route: &Route) -> String {
    plan.routes
        .iter()
        .enumerate()
        .find(|(_, r)| {
            r.blueprint != route.blueprint
                && r.order == Order::State
                && r.complete
                && !any_risk(&r.steps)
        })
        .map_or_else(
            || "No route keeps them.".to_string(),
            |(i, _)| format!("Route {} keeps them.", i + 1),
        )
}

/// Ends each risk line of `lines` (the preview of `steps`, outcomes
/// included) with `keeper`, except a swap's placed at the least risky
/// point, whose line already says why it is there.
fn add_keeper(lines: &mut [StepLineView], steps: &[StepView], keeper: &str) {
    for (line, step) in lines.iter_mut().zip(steps) {
        if step.placed != Some(Placed::LowestLoss) {
            if let Some(risk) = line.risk.as_mut() {
                risk.push(' ');
                risk.push_str(keeper);
            }
        }
        for (o, so) in line.outcomes.iter_mut().zip(&step.outcomes) {
            add_keeper(&mut o.steps, &so.steps, keeper);
        }
    }
}

/// The catalogue ids a reason names between backticks.
fn named_currencies(reason: &str) -> Vec<&str> {
    reason
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|id| catalogue_item(id).is_some())
        .collect()
}

/// A swap currency's refusal in words (`ui-design.md` § "Rust-produced
/// copy", "Refused swap").
pub fn refusal_words(refusal: &SwapRefusal) -> String {
    let currency = currency_name(&refusal.currency);
    let modifier: Vec<String> = refusal.modifier.split(" / ").map(unmarked).collect();
    let modifier = modifier.join(" / ");
    let label = reading(&refusal.label);
    if refusal.fractured {
        format!(
            "{currency} cannot be used on this item: {modifier} is fractured and shares a \
             family with its modifier. The refusal is a {label}."
        )
    } else {
        format!(
            "{currency} is refused while {modifier} is on the item: they share a family. \
             Remove that modifier first to use it. The refusal is a {label}."
        )
    }
}

/// The refusal a reason rests on (`swap-family-refused`), read again from
/// the engine for a currency the reason names. `None` otherwise.
fn refusal_in(engine: &Engine, item: &Item, targets: &[Target], reason: &str) -> Option<SwapRefusal> {
    if !reason.contains("swap-family-refused") {
        return None;
    }
    named_currencies(reason)
        .into_iter()
        .find_map(|id| engine.swap_refusal(item, targets, id))
}

/// A rejection's reason, a swap currency's refusal said in words.
fn refused_reason(engine: &Engine, item: &Item, targets: &[Target], reason: &str) -> String {
    refusal_in(engine, item, targets, reason).map_or_else(|| reason.to_string(), |r| refusal_words(&r))
}

/// The Fallback line of a route whose swap currency is refused and left
/// out: `<used> instead of <currency>: <refusal>`, on its first step.
fn refusal_fallback(
    engine: &Engine,
    item: &Item,
    targets: &[Target],
    route: &Route,
) -> Option<String> {
    let refusal = route
        .skipped
        .iter()
        .find_map(|s| refusal_in(engine, item, targets, &s.why))?;
    let used = route
        .steps
        .first()?
        .action
        .as_ref()
        .map_or_else(|| "this step".to_string(), uses_words);
    Some(format!(
        "{used} instead of {}: {}",
        currency_name(&refusal.currency),
        refusal_words(&refusal)
    ))
}

/// What a reroll route does, for the recommendation: `fracture a target
/// first` for the one with a fracture step, else `annul down to one
/// modifier`.
fn reroll_words(engine: &Engine, blueprint: &str) -> &'static str {
    let fractures = engine.blueprint(blueprint).is_some_and(|r| {
        r.blueprint()
            .steps
            .iter()
            .any(|s| *s.get_ref().goal.get_ref() == Goal::Fracture)
    });
    if fractures {
        "fracture a target first"
    } else {
        "annul down to one modifier"
    }
}

/// The recommendation between the two Chaos reroll routes, by their numbers
/// in the plan.
fn recommendation_view(engine: &Engine, plan: &Plan, rec: &Recommendation) -> RecommendationView {
    let number = |id: &str| {
        plan.routes
            .iter()
            .position(|r| r.blueprint == id)
            .map_or(0, |i| i + 1)
    };
    let named = |id: &str| format!("Route {}, {}", number(id), reroll_words(engine, id));
    let per = |id: &str| rec.per_craft.get(id).copied().flatten();
    let why = |id: &str| {
        plan.routes
            .iter()
            .find(|r| r.blueprint == id)
            .and_then(|r| r.chance.unknown.as_ref())
            .map_or_else(
                || "it never finishes".to_string(),
                |u| u.reason.trim_end_matches('.').to_string(),
            )
    };
    let [a, b] = rec.routes.as_slice() else {
        return RecommendationView {
            route: None,
            text: rec.assumption.clone(),
            by_cost: false,
        };
    };
    match (&rec.recommended, per(a), per(b)) {
        (Some(best), Some(_), Some(_)) => {
            let other = if best == a { b } else { a };
            RecommendationView {
                route: Some(number(best)),
                text: format!(
                    "{}: on average {} currency uses per finished item, against {} for {}. A \
                     failed attempt counts as starting again on a like item.",
                    named(best),
                    count_form(per(best).unwrap_or_default()),
                    count_form(per(other).unwrap_or_default()),
                    named(other)
                ),
                by_cost: false,
            }
        }
        (None, Some(x), Some(_)) => RecommendationView {
            route: None,
            text: format!(
                "{} and {}: on average {} currency uses per finished item each. A failed \
                 attempt counts as starting again on a like item.",
                named(a),
                named(b),
                count_form(x)
            ),
            by_cost: false,
        },
        (_, known_a, known_b) => {
            let say = |id: &str, known: Option<f64>| match known {
                Some(x) => format!(
                    "Route {}: on average {} currency uses per finished item.",
                    number(id),
                    count_form(x)
                ),
                None => format!("Route {}'s chance is unknown ({}).", number(id), why(id)),
            };
            RecommendationView {
                route: None,
                text: format!("{} {}", say(a, known_a), say(b, known_b)),
                by_cost: false,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The average cost (`ui-design.md` § "Average cost"; the numbers are
// `ch_engine::cost`'s).

/// A number of Exalted Orbs with its unit: `5 Exalted Orbs`, `1 Exalted
/// Orb`, `12.5 Exalted Orbs`, as typed.
fn orbs(x: f64) -> String {
    let n = x.to_string();
    format!("{n} Exalted Orb{}", if n == "1" { "" } else { "s" })
}

/// A catalogue item's English name, else its id.
fn item_name(id: &str) -> String {
    catalogue_item(id).map_or_else(|| id.to_string(), |c| c.name.clone())
}

/// Spends some catalogue item (a reveal at the Well of Souls is none).
fn spends(uses: &BTreeMap<String, f64>) -> bool {
    uses.iter()
        .any(|(id, &n)| n > 0.0 && !NOT_ITEMS.contains(&id.as_str()))
}

/// `<n> <name> (no price)` for each currency left out, its expected uses
/// in the tries' form.
fn unpriced_words(missing: &[Unpriced]) -> Vec<String> {
    missing
        .iter()
        .map(|m| format!("{} {} (no price)", count_form(m.uses), item_name(&m.id)))
        .collect()
}

/// A step's average cost on an attempt that reaches it: `<x> on
/// average`, one carried amount, or `no price for <names>` when it spends a
/// currency with no price. `None` with no prices, or on a step whose
/// expected uses are unknown or spend nothing.
pub(crate) fn step_cost_line(step: &StepView, costing: &Costing) -> Option<String> {
    let book = costing.book.as_ref()?;
    if !spends(&step.expected_uses) {
        return None;
    }
    let c = cost::step_cost(&step.expected_uses, book);
    Some(match c.cost {
        Some(x) => format!("{} on average", costing.carried(x)?),
        None => {
            let names: Vec<String> = c.missing.iter().map(|m| item_name(&m.id)).collect();
            format!("no price for {}", word_list(&names, "and"))
        }
    })
}

/// Sets each line's cost from its step in the preview's projection
/// (outcomes included), as [`add_keeper`] walks them.
fn add_costs(lines: &mut [StepLineView], steps: &[StepView], costing: &Costing) {
    for (line, step) in lines.iter_mut().zip(steps) {
        line.cost = step_cost_line(step, costing);
        for (o, so) in line.outcomes.iter_mut().zip(&step.outcomes) {
            add_costs(&mut o.steps, &so.steps, costing);
        }
    }
}

/// A price or a share of the breakdown, in the tries' form; `under 0.1` for
/// one the form would show as 0.
fn amount_form(x: f64) -> String {
    if x > 0.0 && x < 0.05 {
        "under 0.1".to_string()
    } else {
        count_form(x)
    }
}

/// `<amount> <orb>`, the orb's name plural unless the amount is `1`.
fn amount_words(amount: &str, orb: &str) -> String {
    format!("{amount} {orb}{}", if amount == "1" { "" } else { "s" })
}

/// Why a carried amount leaves an orb out: its price's reason, or that it
/// was worth no more than the orb below it (`below`).
fn left_out_words(orb: &LeftOut, below: &str, costing: &Costing) -> String {
    let reason = match orb.why {
        NoPart::NotAbove => format!("it was worth no more than the {below} that hour"),
        NoPart::NoPrice => match costing.missing.get(orb.id) {
            Some(NoPrice::NoMarket) => "no market against the Exalted Orb in the league that hour",
            Some(NoPrice::NoVolume) => {
                "its market against the Exalted Orb had no trades that hour"
            }
            Some(NoPrice::LeagueNotTraded) => "the league had no trades that hour",
            Some(NoPrice::NoRate) | None => "no price that hour",
        }
        .to_string(),
    };
    format!("No {} amount: {reason}.", item_name(orb.id))
}

/// A line for each orb `carried` leaves out, with why.
fn left_out_lines(carried: &Carried, costing: &Costing) -> Vec<String> {
    let chaos = carried.chaos.is_some();
    carried
        .left_out
        .iter()
        .map(|orb| {
            let below = if chaos { cost::CHAOS_ORB } else { cost::EXALTED_ORB };
            left_out_words(orb, &item_name(below), costing)
        })
        .collect()
}

/// The words of a carried amount. Of a partial total (`at_least`, which the
/// caller writes in front) that rounds to nothing, `a fraction of 1 Exalted`
/// for the engine's `less than 1 Exalted`: it is a lower bound of an unknown
/// cost, and `at least less than 1` reads as a small one
/// (docs/models/crafting-cost-spec.md § "The cost as one carried amount",
/// "At least").
fn carried_words(carried: &Carried, at_least: bool) -> String {
    let words = carried.to_string();
    match words.strip_prefix("less than 1 ") {
        Some(orb) if at_least => format!("a fraction of 1 {orb}"),
        _ => words,
    }
}

/// The parts `carried` shows, read from its own words ([`carried_words`]) so
/// the page's pieces cannot differ from the line: `1` `Divine`, `3` `Chaos`;
/// where it rounds to nothing, `less than 1` `Exalted`, or `a fraction of 1`
/// `Exalted` of a partial total (`at_least`).
fn amount_views(carried: &Carried, at_least: bool) -> Vec<CostAmountView> {
    carried_words(carried, at_least)
        .split(", ")
        .filter_map(|part| part.rsplit_once(' '))
        .map(|(amount, unit)| CostAmountView {
            unit: unit.to_string(),
            amount: amount.to_string(),
        })
        .collect()
}

/// `at least ` in front of a partial total's amount, nothing in front of a
/// full one.
fn at_least_words(at_least: bool) -> &'static str {
    if at_least {
        "at least "
    } else {
        ""
    }
}

fn basis_words(per: Per) -> &'static str {
    match per {
        Per::Item => "per finished item",
        Per::Attempt => "per attempt",
    }
}

/// The headline in one line: `1 Divine, 3 Chaos, 15 Exalted per finished
/// item`, `at least …` for a partial total.
fn headline_words(u: &cost::Units, carried: &Carried) -> String {
    format!(
        "{}{} {}",
        at_least_words(u.at_least),
        carried_words(carried, u.at_least),
        basis_words(u.per)
    )
}

/// The route's average cost (see [`RouteCostView`]): `None` with no
/// prices. The headline is `ch_engine::cost::three_units`'s: per finished
/// item when the chance is known and below certain, per attempt otherwise,
/// written as one carried amount; the detail and the breakdown carry the
/// rest.
pub(crate) fn route_cost_view(
    route: &Route,
    lines: &[StepLineView],
    costing: &Costing,
    base: Option<BasePrice>,
) -> Option<RouteCostView> {
    let book = costing.book.as_ref()?;
    let chance = &route.chance;
    let no_number = |text: String| RouteCostView {
        text,
        basis: None,
        amounts: Vec::new(),
        at_least: false,
        detail: Vec::new(),
        breakdown: Vec::new(),
        complete: false,
        thin: None,
    };
    let Some(totals) = chance.uses.as_ref().or(chance.partial.as_ref()) else {
        return Some(no_number(
            "No average cost: the route's average uses are unknown, as its chance is."
                .to_string(),
        ));
    };
    if chance.unknown.is_none() && !spends(totals) {
        return None;
    }
    let c = cost::route_cost(chance, book, base);
    let mut left_out = unpriced_words(&c.missing);
    if let Some(unknown) = &c.unknown {
        let place = unknown
            .step
            .as_ref()
            .and_then(|id| every_line(lines).into_iter().find(|l| l.id == *id));
        left_out.push(match place {
            Some(l) => format!("everything from step {} (odds unknown)", l.number),
            None => "everything from a step off this list (odds unknown)".to_string(),
        });
    }
    // A total of 0 (a step with unknown odds before anything is spent) is no
    // amount either.
    let headline =
        cost::three_units(chance, book, base).and_then(|u| Some((costing.carried(u.exalted)?, u)));
    let Some((carried, u)) = headline else {
        return Some(no_number(format!(
            "No number: not counting {}",
            word_list(&left_out, "and")
        )));
    };

    let basis = basis_words(u.per);

    let mut detail = Vec::new();
    detail.push(match (base, u.per) {
        (Some(b), Per::Item) => format!(
            "The base at {} is counted once per attempt.",
            orbs(b.value())
        ),
        (Some(b), Per::Attempt) => format!("The base at {} is counted once.", orbs(b.value())),
        (None, _) => "The base is not counted.".to_string(),
    });
    if !left_out.is_empty() {
        detail.push(format!("Not counting {}.", word_list(&left_out, "and")));
    }
    if cost::forges(&route.steps) {
        detail.push(cost::BENCH_NOT_COUNTED.to_string());
    }
    detail.extend(left_out_lines(&carried, costing));
    // A total carries the chance's label, in the chance's own words.
    let label = chance_label(c.label, &route.steps);
    if !label.is_empty() {
        detail.push(format!("({label})"));
    }

    let mut breakdown: Vec<CostShareView> = u
        .breakdown
        .iter()
        .map(|s| CostShareView {
            name: item_name(&s.id),
            uses: Some(count_form(s.uses)),
            price: amount_words(&amount_form(s.price), "Exalted Orb"),
            share: amount_words(&amount_form(s.share), "Exalted Orb"),
        })
        .collect();
    if let (Some(b), Some(share)) = (base, u.base) {
        breakdown.push(CostShareView {
            name: "The base".to_string(),
            uses: None,
            price: orbs(b.value()),
            share: amount_words(&amount_form(share), "Exalted Orb"),
        });
    }

    let thin: Vec<String> = totals
        .iter()
        .filter(|(id, &n)| n > 0.0 && book.get(id).is_some())
        .filter_map(|(id, _)| {
            let traded = costing.thin.get(id)?;
            Some(format!("{} ({traded} traded)", item_name(id)))
        })
        .collect();
    Some(RouteCostView {
        text: headline_words(&u, &carried),
        basis: Some(basis.to_string()),
        amounts: amount_views(&carried, u.at_least),
        at_least: u.at_least,
        detail,
        breakdown,
        complete: c.complete,
        thin: (!thin.is_empty())
            .then(|| format!("Thinly traded in the hour: {}.", thin.join(", "))),
    })
}

/// The base price's part of a comparison by cost.
fn base_words(base: Option<BasePrice>) -> String {
    match base {
        Some(b) => format!("the base at {} counted in both", orbs(b.value())),
        None => "the base not counted".to_string(),
    }
}

/// The two reroll routes compared by cost per finished item, when every
/// currency of both has a price (`ch_engine::cost::compare`): the route
/// recommended and the line; `None` when the comparison stays on uses.
fn cost_recommendation(
    engine: &Engine,
    plan: &Plan,
    rec: &Recommendation,
    costing: &Costing,
    base: Option<BasePrice>,
) -> Option<(Option<String>, RecommendationView)> {
    let book = costing.book.as_ref()?;
    let [a, b] = rec.routes.as_slice() else {
        return None;
    };
    let chance_of = |id: &str| {
        plan.routes
            .iter()
            .find(|r| r.blueprint == id)
            .map(|r| &r.chance)
    };
    let routes = [(a.as_str(), chance_of(a)?), (b.as_str(), chance_of(b)?)];
    let c = cost::compare(&routes, Some(book), base);
    if c.basis != Basis::Cost {
        return None;
    }
    let number = |id: &str| {
        plan.routes
            .iter()
            .position(|r| r.blueprint == id)
            .map_or(0, |i| i + 1)
    };
    let named = |id: &str| format!("Route {}, {}", number(id), reroll_words(engine, id));
    let per = |id: &str| c.per_item.get(id).copied().flatten();
    const AGAIN: &str = "A failed attempt counts as starting again on a like item.";
    let base = base_words(base);
    let amount = |x: Option<f64>| x.and_then(|x| costing.carried(x)).map(|a| a.to_string());
    let text = match (&c.recommended, per(a), per(b)) {
        (Some(best), Some(_), Some(_)) => {
            let other = if best == a { b } else { a };
            format!(
                "{}: {} per finished item, against {} for {}, {base}. {AGAIN}",
                named(best),
                amount(per(best))?,
                amount(per(other))?,
                named(other)
            )
        }
        (Some(best), _, _) => {
            let other = if best == a { b } else { a };
            format!(
                "{}: {} per finished item, {base}; {} never finishes. {AGAIN}",
                named(best),
                amount(per(best))?,
                named(other)
            )
        }
        (None, Some(x), Some(_)) => format!(
            "{} and {}: {} per finished item each, {base}. {AGAIN}",
            named(a),
            named(b),
            amount(Some(x))?
        ),
        (None, _, _) => format!("{} and {} never finish.", named(a), named(b)),
    };
    let route = c.recommended.as_deref().map(number);
    Some((
        c.recommended.clone(),
        RecommendationView {
            route,
            text,
            by_cost: true,
        },
    ))
}

/// With prices read but one missing for a currency of the two reroll
/// routes, the comparison stays on uses and says which: ` Compared by
/// currency uses: no price for <names>.`; empty otherwise.
fn uses_kept_words(
    plan: &Plan,
    rec: &Recommendation,
    costing: &Costing,
    base: Option<BasePrice>,
) -> String {
    let Some(book) = costing.book.as_ref() else {
        return String::new();
    };
    let chances: Vec<(&str, &ch_engine::RouteChance)> = rec
        .routes
        .iter()
        .filter_map(|id| {
            plan.routes
                .iter()
                .find(|r| r.blueprint == *id)
                .map(|r| (id.as_str(), &r.chance))
        })
        .collect();
    let c = cost::compare(&chances, Some(book), base);
    if c.unpriced.is_empty() {
        return String::new();
    }
    let names: Vec<String> = c.unpriced.iter().map(|id| item_name(id)).collect();
    format!(
        " Compared by currency uses: no price for {}.",
        word_list(&names, "and")
    )
}

/// Every step of `steps`, outcomes included, depth first.
fn every_step(steps: &[StepView]) -> Vec<&StepView> {
    let mut all = Vec::new();
    for s in steps {
        all.push(s);
        for o in &s.outcomes {
            all.extend(every_step(&o.steps));
        }
    }
    all
}

/// Every line of `lines`, outcomes included, depth first.
fn every_line(lines: &[StepLineView]) -> Vec<&StepLineView> {
    let mut all = Vec::new();
    for l in lines {
        all.push(l);
        for o in &l.outcomes {
            all.extend(every_line(&o.steps));
        }
    }
    all
}

/// Uses as `<n> <name>, …`, in the route's order of first use (a slam's
/// catalysts, the currency, then its omens), any other after them by id.
fn uses_list(uses: &BTreeMap<String, f64>, steps: &[StepView]) -> String {
    let words: Vec<String> = uses_entries(uses, steps)
        .into_iter()
        .map(|(name, n)| format!("{} {name}", count_form(n)))
        .collect();
    words.join(", ")
}

/// Each catalogue item `uses` counts above 0, by name with its uses, in
/// [`uses_list`]'s order.
fn uses_entries(uses: &BTreeMap<String, f64>, steps: &[StepView]) -> Vec<(String, f64)> {
    let mut order: Vec<&str> = Vec::new();
    for s in every_step(steps) {
        if let Some(a) = &s.action {
            let catalyst = a.catalyst.iter().map(|c| c.id);
            let rest = std::iter::once(&a.uses).chain(&a.omens).map(String::as_str);
            for id in catalyst.chain(rest) {
                if !order.contains(&id) {
                    order.push(id);
                }
            }
        }
    }
    for id in uses.keys() {
        if !order.contains(&id.as_str()) {
            order.push(id);
        }
    }
    order
        .iter()
        .filter_map(|id| {
            let n = *uses.get(*id)?;
            // A catalogue item: a reveal at the Well of Souls is no currency.
            let name = catalogue_item(id)?.name.clone();
            (n > 0.0).then_some((name, n))
        })
        .collect()
}

/// The route's chance in short, as the route select writes it: `~75%`,
/// `certain`, `no chance` or `chance unknown`.
pub fn chance_short(route: &Route) -> String {
    route
        .chance
        .chance
        .map_or_else(|| "chance unknown".to_string(), chance_percent)
}

/// The Chance line's words (the route's and a proposal column's Chance
/// row): the short chance, but `always finishes` and why
/// ([`always_words`]) for a route whose chance is certain. Only a certain
/// chance says it: a route with a step whose miss ends the attempt (a
/// Fracturing Orb that can fracture a non-target leaving a target no room)
/// has a chance below certain, its percent (`over 99%` at the top, never
/// `~100%`). The select keeps the short form (`certain`).
pub fn chance_words(route: &Route) -> String {
    match route.chance.chance {
        Some(c) if chance_percent(c) == "certain" => {
            let missable: Vec<bool> = every_step(&route.steps)
                .into_iter()
                .filter(|s| s.odds.as_ref().is_some_and(|o| odds_percent(o) != "certain"))
                .map(|s| s.goal == Goal::Fracture)
                .collect();
            always_words(&missable).to_string()
        }
        _ => chance_short(route),
    }
}

/// A certain route's Chance words, from `missable`: for each step that can
/// miss its first try (its odds short of certain), whether it is a
/// Fracturing Orb. `always finishes` when none can; `(misses are retried)`
/// for a miss the chance counts retried until the craft finishes; `(a
/// missed fracture still leaves room)` for a Fracturing Orb's, which is
/// never retried (the fractured modifier stays) but which the chance
/// follows to the end: certain, so on this item every modifier it may
/// fracture leaves the targets room.
fn always_words(missable: &[bool]) -> &'static str {
    let fracture = missable.iter().any(|&f| f);
    let other = missable.iter().any(|&f| !f);
    match (fracture, other) {
        (false, false) => "always finishes",
        (false, true) => "always finishes (misses are retried)",
        (true, false) => "always finishes (a missed fracture still leaves room)",
        (true, true) => "always finishes (misses are retried; a missed fracture still leaves room)",
    }
}

/// What the route's short chance leaves out ([`chance_line`] after its
/// percent): `That the craft finishes, misses and loops counted
/// (<label>).`, or the step that makes it unknown with why and the partial
/// uses (`Step 4, …, has odds unknown: <reason>. Up to step 4, on average:
/// …`).
pub fn chance_detail(blueprint: Option<&Blueprint>, route: &Route, lines: &[StepLineView]) -> String {
    let line = chance_line(blueprint, route, lines);
    let rest = match route.chance.chance {
        Some(c) => {
            let rest = line
                .strip_prefix(&chance_percent(c))
                .unwrap_or(&line)
                .trim_start();
            format!("{rest}.")
        }
        None => line
            .strip_prefix("unknown: ")
            .map_or_else(|| "The route's chance is unknown.".to_string(), str::to_string),
    };
    let mut chars = rest.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The route's chance: `~<p> that the craft finishes, misses and loops
/// counted (<label>)`, or `unknown: …` naming the step that makes it so and
/// the partial total. The view shows it split: [`chance_short`], and
/// [`chance_detail`] on demand.
pub fn chance_line(blueprint: Option<&Blueprint>, route: &Route, lines: &[StepLineView]) -> String {
    let chance = &route.chance;
    if let Some(c) = chance.chance {
        let label = chance_label(chance.label, &route.steps);
        let label = if label.is_empty() {
            String::new()
        } else {
            format!(" ({label})")
        };
        return format!(
            "{} that the craft finishes, misses and loops counted{label}",
            chance_percent(c)
        );
    }
    let Some(unknown) = &chance.unknown else {
        return "unknown".to_string();
    };
    let reason = unknown.reason.trim_end_matches('.');
    let place = unknown
        .step
        .as_ref()
        .and_then(|id| every_line(lines).into_iter().find(|l| l.id == *id));
    let mut line = match (&unknown.step, place) {
        (Some(_), Some(l)) => {
            let odds_unknown = l.odds.as_deref().is_some_and(|o| o.starts_with("odds unknown"));
            if odds_unknown {
                format!(
                    "unknown: step {}, {}, has odds unknown: {reason}.",
                    l.number, l.instruction
                )
            } else {
                format!("unknown: step {}, {}: {reason}.", l.number, l.instruction)
            }
        }
        (Some(id), None) => {
            let say = blueprint
                .and_then(|b| blueprint_step(b, id))
                .map_or_else(|| id.clone(), |s| s.say.get_ref().clone());
            format!("unknown: a step off this list ({say}): {reason}.")
        }
        (None, _) => format!("unknown: {reason}."),
    };
    if let Some(partial) = chance.partial.as_ref().filter(|p| p.values().any(|&n| n > 0.0)) {
        let upto = place.map_or_else(|| "there".to_string(), |l| format!("step {}", l.number));
        line.push_str(&format!(
            " Up to {upto}, on average: {}.",
            uses_list(partial, &route.steps)
        ));
    }
    line
}

/// The route chance's label in words: an estimate's what, then where the
/// weights it counts come from (Craft of Exile 2's, then poe2db's), each
/// said once. Empty when no chance counts a weight or an estimate.
fn chance_label(label: Option<ChanceLabel>, steps: &[StepView]) -> String {
    let Some(label) = label.filter(|l| *l != ChanceLabel::Unknown) else {
        return String::new();
    };
    let all = every_step(steps);
    let mut parts: Vec<String> = Vec::new();
    if label == ChanceLabel::Estimate {
        let basis = all.iter().find_map(|s| match &s.odds {
            Some(Odds::Known { basis, .. }) if basis.starts_with("an estimate") => {
                Some(basis.split(" (").next().unwrap_or(basis).to_string())
            }
            _ => None,
        });
        let flagged = all
            .iter()
            .any(|s| s.odds.as_ref().and_then(Odds::weights).is_some_and(|w| w.estimate));
        parts.push(basis.unwrap_or_else(|| {
            if flagged {
                "an estimate: a weight it counts is flagged as one".to_string()
            } else {
                "an estimate: a step reached after a miss has estimated odds".to_string()
            }
        }));
    }
    let weights: Vec<&WeightSources> = all
        .iter()
        .filter_map(|s| s.odds.as_ref().and_then(Odds::weights))
        .collect();
    for w in &weights {
        for s in &w.overrides {
            let source = format!("weights from {} read {}", s.name, s.read);
            if !parts.contains(&source) {
                parts.push(source);
            }
        }
    }
    for w in &weights {
        if let Some(poe2db) = &w.poe2db {
            let source = poe2db.words();
            if !parts.contains(&source) {
                parts.push(source);
            }
        }
    }
    parts.join("; ")
}

/// The notice for a fractured modifier on the item that is not a target:
/// the side whose slot it holds for good, and whether the targets still
/// fit beside it. `None` with no such modifier.
fn fractured_notice(item: &Item, targets: &[Target]) -> Option<NoticeView> {
    let join = ch_data::join(item);
    let floors = target_floors(item, targets);
    let jm = join.mods.iter().find(|jm| {
        jm.fractured
            && jm.matched().is_some_and(|m| {
                !floors
                    .iter()
                    .any(|(id, floor)| *id == m.mod_id && m.tier <= *floor)
            })
    })?;
    let m = jm.matched()?;
    let modifier = item_mod_text(item, jm.index);
    let side = match jm.kind {
        Kind::Prefix => "prefix",
        Kind::Suffix => "suffix",
    };
    let opening = format!("{modifier} is fractured and not a target: it holds a {side} slot for good");
    // A target of its family (its own modifier at a better tier included,
    // since it meets none) can no longer be added.
    let data = ch_data::variant_of(item).ok().map(|(data, _)| data);
    let shared = targets.iter().find(|t| {
        data.and_then(|d| d.find_mod(&t.mod_id))
            .is_some_and(|d| d.family.iter().any(|f| m.family.contains(f)))
    });
    if let Some(t) = shared {
        return Some(NoticeView {
            text: format!(
                "! {opening}, and it shares a family with {}, which can no longer be added.",
                mod_text_of(item, &t.mod_id)
            ),
            warning: true,
        });
    }
    let counts = side_counts(item, &valid_mods(item), targets)?;
    let c = counts.on(jm.kind);
    let sides = match jm.kind {
        Kind::Prefix => "prefixes",
        Kind::Suffix => "suffixes",
    };
    Some(if c.total() > c.limit {
        NoticeView {
            text: format!(
                "! {opening}, and your targets need {} of the {} {sides}, so they no longer fit.",
                c.total(),
                c.limit
            ),
            warning: true,
        }
    } else {
        NoticeView {
            text: format!(
                "{opening}. Your targets still fit: {} of the {} {sides}.",
                c.total(),
                c.limit
            ),
            warning: false,
        }
    })
}

/// The overlay's odds row for a guiding step: the step's short odds with
/// its average tries after the percent (`~12%, on average 8.3 tries`) and
/// its risk's short form before it (`takes a target 1 in 3; ~33%`). A
/// basis still found after the percent (an odds line in words) stays
/// after the tries.
pub fn overlay_odds(step: &StepLineView) -> Option<String> {
    let odds = step.odds.clone()?;
    let mut odds = match step
        .tries
        .as_deref()
        .and_then(|t| t.strip_prefix("On average "))
        .and_then(|t| t.strip_suffix(" tries."))
    {
        Some(n) => match odds.split_once(" (") {
            Some((percent, basis)) => format!("{percent}, on average {n} tries ({basis}"),
            None => format!("{odds}, on average {n} tries"),
        },
        None => odds,
    };
    if let Some(short) = step
        .risk
        .as_deref()
        .and_then(|r| r.split_once(':'))
        .map(|(short, _)| short.replacen("Takes", "takes", 1))
    {
        odds = format!("{short}; {odds}");
    }
    Some(odds)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(hits: u64, total: u64) -> Odds {
        Odds::known(hits, total, "weight")
    }

    #[test]
    fn odds_forms() {
        assert_eq!(
            odds_words(&known(8000, 69500)),
            "~12% (8000 of 69500 weight)"
        );
        assert_eq!(odds_words(&known(5, 100)), "~5.0% (5 of 100 weight)");
        assert_eq!(odds_words(&known(1, 1000)), "under 1% (1 of 1000 weight)");
        assert_eq!(odds_words(&known(0, 10)), "no chance (0 of 10 weight)");
        assert_eq!(
            odds_words(&Odds::certain(true, "the only modifier")),
            "certain (the only modifier)"
        );
        assert_eq!(
            odds_words(&Odds::unknown("no weights for this base")),
            "odds unknown: no weights for this base"
        );
    }

    /// A route whose only weights are poe2db's of a class that came with 1.0
    /// still names their source, without calling them pre-1.0.
    #[test]
    fn a_route_on_a_class_since_1_0_names_poe2dbs_weights() {
        let engine = listed_engine(&fill_blueprint());
        let item = ch_engine::ch_item::parse(&fill_item("01-magic")).unwrap();
        let targets = [Target::new("prefix-to-maximum-life", Some(8))];
        let plan = engine.plan(&item, &targets, &[]).unwrap();
        let mut step = plan.routes[0].steps[0].clone();
        step.outcomes.clear();
        let mut said = |pre_1_0, label| {
            step.odds = Some(known(1, 4).with_weights(WeightSources {
                poe2db: Some(Poe2dbWeights {
                    fetched: "2026-12-24".into(),
                    pre_1_0,
                }),
                ..Default::default()
            }));
            chance_label(Some(label), std::slice::from_ref(&step))
        };
        assert_eq!(
            said(false, ChanceLabel::Poe2dbWeights),
            "weights from poe2db fetched 2026-12-24"
        );
        assert_eq!(
            said(true, ChanceLabel::PreReleaseWeights),
            "pre-1.0 weights from poe2db fetched 2026-12-24"
        );
    }

    /// The retired `fill-desecrate-exalt`'s folder: its test copy, a listed
    /// blueprint whose two clean-up steps are whittle-or-annul steps, and the
    /// ring states `ch-engine`'s seed walk takes on it.
    fn fill_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ch-engine/tests/items/gear/fill-desecrate-exalt")
    }

    /// A state of the ring `ch-engine`'s fill walk takes.
    fn fill_item(name: &str) -> String {
        let path = fill_dir().join(format!("{name}.txt"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The test copy's text.
    fn fill_blueprint() -> String {
        let path = fill_dir().join("fill-desecrate-exalt.toml");
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// An engine of the one listed blueprint `text`.
    fn listed_engine(text: &str) -> Engine {
        let checked =
            ch_engine::ch_blueprint::check("blueprints/fill-desecrate-exalt.toml", text).unwrap();
        Engine::new(vec![checked]).unwrap()
    }

    /// The seed walk's targets: life T3, fire T4, cold T4, chaos T3.
    fn fill_targets() -> Vec<Target> {
        [
            ("prefix-to-maximum-life", 3),
            ("suffix-to-fire-resistance", 4),
            ("suffix-to-cold-resistance", 4),
            ("suffix-to-chaos-resistance", 3),
        ]
        .iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect()
    }

    /// A craft on `engine` started on `03-fill-fire` with `blocked` for the
    /// craft, whose exalt missed (`07-fill-miss`): its current step.
    fn after_the_miss(engine: &Engine, blocked: &[String]) -> StepLineView {
        let mut craft = Craft::default();
        let start = fill_item("03-fill-fire");
        craft.grab(Some(engine), &start, true);
        craft
            .set_targets(Some(engine), &fill_targets(), &[])
            .unwrap();
        if !blocked.is_empty() {
            craft.set_blocked(blocked.to_vec(), &[]).unwrap();
        }
        craft.accept(Some(engine), &[], None).unwrap();
        let effect = craft.grab(Some(engine), &fill_item("07-fill-miss"), true);
        assert!(
            matches!(
                effect,
                GrabEffect::Observed {
                    result: OutcomeWord::Miss,
                    ..
                }
            ),
            "{effect:?}"
        );
        let view = craft.view(Some(engine), &[], None);
        let step = view.guiding.unwrap().step.unwrap().step;
        assert_eq!(step.id, "fill-clean");
        step
    }

    #[test]
    fn a_lone_whittle_elsewhere_keeps_the_whittle() {
        let listed = fill_blueprint();
        // Positive control: the listed blueprint, where only the
        // whittle-or-annul steps name Whittling: the app names the
        // annulment (life, a target, is the lowest).
        let engine = listed_engine(&listed);
        assert_eq!(after_the_miss(&engine, &[]).uses, ["Orb of Annulment"]);

        // The same blueprint with one more step that names Omen of Whittling
        // with no annulment after it: the longer list could leave that step
        // with every alternative blocked, so the whittle stays.
        let lone = format!(
            "{listed}\n[[step]]\nid = \"lone-whittle\"\nsay = \"Whittle the lowest modifier\"\n\
             goal = \"remove-unwanted\"\nbind = \"last-remaining\"\nwhen = \"bound\"\n\n\
             [[step.action]]\ncurrency = \"chaos-orb\"\nomens = [\"omen-of-whittling\"]\n"
        );
        let engine = listed_engine(&lone);
        assert_eq!(
            after_the_miss(&engine, &[]).uses,
            ["Chaos Orb", "Omen of Whittling"]
        );
    }

    /// The listed whittle-or-annul rule (a state-ordered step is the
    /// engine's pick, which takes no whittle while an annulment that fits
    /// could not take a target).
    #[test]
    fn a_blocked_annulment_keeps_the_whittle() {
        let engine = listed_engine(&fill_blueprint());
        // The annulment is blocked for this craft: the whittle stays, with
        // its odds as they are (it would take life, a target).
        let step = after_the_miss(&engine, &["orb-of-annulment".to_string()]);
        assert_eq!(step.uses, ["Chaos Orb", "Omen of Whittling"]);
        assert!(
            step.odds.as_deref().unwrap().starts_with("no chance"),
            "{:?}",
            step.odds
        );
        assert_eq!(step.fallback, None);
    }

    /// `ch-engine`'s listed `test-literal-exalt` (a suffix exalt naming Omen
    /// of Dextral Exaltation literally, Perfect then Greater) on the
    /// `rare-prefixes-full` ring with `blocked`: its slam's fallback line.
    fn literal_slam_fallback(targets: &[Target], blocked: &[&str]) -> Option<String> {
        let tests =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ch-engine/tests/items");
        let read = |path: std::path::PathBuf| {
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        };
        let text = read(tests.join("engine/test-literal-exalt.toml"));
        let checked =
            ch_engine::ch_blueprint::check("blueprints/test-literal-exalt.toml", &text).unwrap();
        let engine = Engine::new(vec![checked]).unwrap();
        let mut craft = Craft::default();
        let item = read(tests.join("slots/rare-prefixes-full.txt"));
        craft.grab(Some(&engine), &item, true);
        craft.set_targets(Some(&engine), targets, &[]).unwrap();
        let list: Vec<String> = blocked.iter().map(|s| s.to_string()).collect();
        craft.set_blocked(list, &[]).unwrap();
        let view = craft.view(Some(&engine), &[], None);
        let route = view.planning.unwrap().preview.unwrap().route.unwrap();
        assert_eq!(route.steps[0].id, "slam");
        route.steps[0].fallback.clone()
    }

    /// A listed step's blocked-id list leaves out a side Exaltation omen the
    /// exalt lands without (issue #42); with room on the other side the
    /// omen still passes the alternative over and says so.
    #[test]
    fn listed_fallback_names_no_left_out_exaltation_omen() {
        let full: Vec<Target> = [
            ("prefix-to-maximum-mana", 4),
            ("prefix-to-maximum-life", 4),
            ("prefix-to-accuracy-rating", 4),
            ("suffix-to-fire-resistance", 4),
            ("suffix-to-cold-resistance", 2),
            ("suffix-to-lightning-resistance", 3),
        ]
        .iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect();
        assert_eq!(
            literal_slam_fallback(
                &full,
                &["perfect-exalted-orb", "omen-of-dextral-exaltation"]
            )
            .as_deref(),
            Some("Greater Exalted Orb instead of Perfect Exalted Orb: Perfect Exalted Orb blocked")
        );

        // The slot count behind it: Dextral on the full-prefix ring; nothing
        // where a prefix is free (Mana and Life only), the control.
        let parsed = |name: &str| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../ch-engine/tests/items/slots/{name}.txt"));
            ch_item::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
        };
        assert_eq!(
            exaltation_left_out(&parsed("rare-prefixes-full")),
            ["omen-of-dextral-exaltation"]
        );
        assert!(exaltation_left_out(&parsed("rare-2p1s-prefix-missing")).is_empty());
    }

    #[test]
    fn floor_option_forms() {
        let labels: Vec<String> = floor_options(2, 2, [4, 2, 3])
            .into_iter()
            .map(|o| o.label)
            .collect();
        assert_eq!(
            labels,
            [
                "As high as possible (T2)",
                "At least T2",
                "At least T3",
                "At least T4"
            ]
        );
        // A guaranteed currency lowers the flexible floor: it is named.
        assert_eq!(
            floor_options(2, 3, [4, 2, 3])[0].label,
            "As high as possible (T2, T3 accepted)"
        );
    }

    /// A constructed item text under `path` (from this crate's folder),
    /// its line ends normalised.
    fn item_at(path: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n")
    }

    /// The step's aims are known only from the step shown or the guide's
    /// next step with the outcome's id; with neither, no windfall is read,
    /// no proposal raised, and the reading says the aims are unknown.
    ///
    /// The quiver of `tests/better_route.rs`, with the omen blocked that
    /// would let the reroll use Essence of Hysteria in place of its slam:
    /// the slam landed Accuracy, the harder of its two aims, which raises a
    /// proposal when the aims are known (the positive control). Through the app's
    /// commands the step shown and the guide's next step always carry the
    /// outcome's step id, so the unknown case is built here: the outcome
    /// classified as the app does, then kept with no step shown and the
    /// guide's next step replaced by one of another id.
    #[test]
    fn no_windfall_is_raised_when_the_steps_aims_are_unknown() {
        let engine = Engine::shipped().unwrap();
        let before = item_at("tests/items/quiver-better-route.txt");
        let after = item_at("../ch-engine/tests/items/essence-swap/quiver-swap.txt");
        let targets: Vec<Target> = [
            ("prefix-to-accuracy-rating", 4),
            ("prefix-increased-damage-with-bow-skills", 6),
            ("suffix-increased-attack-speed", 2),
            ("suffix-to-dexterity", 3),
        ]
        .iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect();
        let blocked = ["omen-of-sinistral-crystallisation".to_string()];
        // Guiding the Chaos reroll on the quiver before its slam, the slam's
        // outcome kept with its aims `known` or not.
        let kept = |known: bool| -> (Guiding, String) {
            let mut craft = Craft::default();
            craft.grab(Some(&engine), &before, true);
            craft.set_targets(Some(&engine), &targets, &blocked).unwrap();
            craft.choose_route(Some(&engine), "chaos-reroll", &blocked).unwrap();
            craft.accept(Some(&engine), &blocked, None).unwrap();
            let Mode::Guiding(mut g) = craft.mode else {
                panic!("not guiding")
            };
            let after = Grabbed {
                text: Some(after.clone()),
                item: ch_item::parse(&after).unwrap(),
            };
            let shown = shown_step(Some(&engine), &g);
            let (outcome, guide) = classify(&engine, &g, &after, shown.as_ref()).unwrap();
            assert_eq!(outcome.result, OutcomeKind::Hit);
            let step = outcome.step.clone();
            let shown = if known {
                shown
            } else {
                let Next::Step { step: next } = &mut g.next else {
                    panic!("no next step: {:?}", g.next)
                };
                next.id = format!("{step}-elsewhere");
                None
            };
            keep(&engine, &mut g, outcome, guide, after, shown.as_ref(), OutcomeSource::Grab);
            (*g, step)
        };

        let (g, _) = kept(true);
        assert!(g.proposal.is_some(), "the control raises a proposal");
        let line = reading_line(Some(&engine), &g, None).unwrap();
        assert!(
            line.starts_with("craft: windfall prefix-to-accuracy-rating harder; proposal: shown "),
            "{line}"
        );

        let (g, step) = kept(false);
        assert_eq!(g.history.len(), 1, "the outcome is kept");
        assert!(g.proposal.is_none(), "no proposal with the aims unknown");
        assert!(proposal_view(Some(&engine), &g, None).is_none());
        let line = reading_line(Some(&engine), &g, None).unwrap();
        assert!(line.contains("aims unknown"), "{line}");
        assert!(line.contains(&step), "{line}");
        assert_eq!(line, format!("craft: windfalls not read at {step}: aims unknown"));
    }

    /// A fracture offer that was due (the plan holds a route that fractures
    /// first) but is withheld says why in `diag.log`: the engine's refusal
    /// of the gamble, or that the gamble does not fit the item. Through the
    /// app's commands the plan and the gamble are read from the same item,
    /// and the engine plans a fracture-first route only where the gamble
    /// fits, so the withheld case is built here: the plan of `tests/
    /// fracture_offer.rs`'s Heavy Belt (four modifiers, `fracture-first`
    /// among its routes) given with another item.
    #[test]
    fn fracture_offer_withheld_is_logged() {
        let engine = Engine::shipped().unwrap();
        let item = |path: &str| ch_item::parse(&item_at(path)).unwrap();
        let four = item("../ch-engine/tests/items/slots/rare-no-target.txt");
        // The owner's belt: a Heavy Belt with three modifiers, one short of
        // what the orb needs.
        let three = item("tests/items/belt-2p1s.txt");
        // A ring: the belt's targets are not a ring's modifiers.
        let ring = item("../ch-engine/tests/items/slots/rare-fractured.txt");
        let targets: Vec<Target> = [
            ("prefix-increased-flask-mana-recovery-rate", 5),
            ("prefix-to-armour", 4),
            ("prefix-to-maximum-life", 4),
        ]
        .iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect();
        let plan = engine.plan(&four, &targets, &[]).unwrap();
        assert!(
            plan.routes.iter().any(fractures_first),
            "the belt's plan holds a route that fractures first"
        );
        let offer = |on: &Item, plan: &Plan| {
            let mut diag = Vec::new();
            let view = fracture_offer_view(&engine, on, &targets, &[], plan, "", &mut diag);
            (view, diag)
        };

        // The positive control: on the belt itself the offer is shown and
        // nothing is logged.
        let (view, diag) = offer(&four, &plan);
        assert!(view.is_some());
        assert!(diag.is_empty(), "{diag:?}");

        // The gamble does not fit an item with three modifiers.
        let (view, diag) = offer(&three, &plan);
        assert!(view.is_none());
        assert_eq!(diag, vec!["craft: fracture offer withheld: gamble does not fit".to_string()]);

        // The engine refuses the gamble on the ring: its refusal's words.
        let (view, diag) = offer(&ring, &plan);
        assert!(view.is_none());
        let refusal = engine.fracture_gamble(&ring, &targets, &[]).unwrap_err();
        assert_eq!(diag, vec![format!("craft: fracture offer withheld: {refusal}")]);

        // The negative control: with no route that fractures first the
        // offer was never due, and nothing is logged.
        let none = engine.plan(&three, &targets, &[]).unwrap();
        assert!(!none.routes.iter().any(fractures_first));
        let (view, diag) = offer(&three, &none);
        assert!(view.is_none());
        assert!(diag.is_empty(), "{diag:?}");
    }

    /// A proposal's alternatives, best first: by cost when every one has a
    /// cost per finished item and one is cheaper than finishing the route,
    /// else by chance with an unknown one last; ties in the engine's order.
    /// A route's chance short of certain is never `~100%`: `over 99%`
    /// from where it would round there, the percent below.
    #[test]
    fn chance_percent_never_rounds_to_certain() {
        assert_eq!(chance_percent(1.0), "certain");
        assert_eq!(chance_percent(1.0 - 1e-10), "certain");
        assert_eq!(chance_percent(0.9999), "over 99%");
        assert_eq!(chance_percent(0.995), "over 99%");
        assert_eq!(chance_percent(0.994), "~99%");
        assert_eq!(chance_percent(0.78), "~78%");
    }

    /// A certain route's Chance words say why: no step can miss, a miss
    /// retried, or a Fracturing Orb's miss that still leaves room; never
    /// `misses are retried` for the orb alone.
    #[test]
    fn always_words_name_a_missed_fracture() {
        assert_eq!(always_words(&[]), "always finishes");
        assert_eq!(always_words(&[false, false]), "always finishes (misses are retried)");
        assert_eq!(always_words(&[true]), "always finishes (a missed fracture still leaves room)");
        assert_eq!(
            always_words(&[false, true]),
            "always finishes (misses are retried; a missed fracture still leaves room)"
        );
    }

    #[test]
    fn proposal_alternatives_rank_best_first() {
        // By cost: the cheapest first, whatever the engine's order.
        let (order, ranked) = rank_alternatives(&[Some(144.0), Some(25.0)], &[Some(1.0), Some(1.0)], Some(222.0));
        assert_eq!((order, ranked), (vec![1, 0], Ranked::Cost));
        // A cost missing: by chance, the higher first.
        let (order, ranked) = rank_alternatives(&[None, Some(25.0)], &[Some(0.6), Some(0.9)], Some(222.0));
        assert_eq!((order, ranked), (vec![1, 0], Ranked::Chance));
        // The cost off: by chance, an unknown one last.
        let (order, ranked) = rank_alternatives(&[None, None, None], &[None, Some(0.7), Some(0.9)], None);
        assert_eq!((order, ranked), (vec![2, 1, 0], Ranked::Chance));
        // Every cost known but none cheaper than finishing the route: each
        // is there for being more likely, so by chance.
        let (order, ranked) = rank_alternatives(&[Some(20.0), Some(30.0)], &[Some(0.9), Some(1.0)], Some(19.0));
        assert_eq!((order, ranked), (vec![1, 0], Ranked::Chance));
        // Ties keep the engine's order, by cost and by chance.
        assert_eq!(rank_alternatives(&[Some(5.0), Some(5.0)], &[Some(1.0), Some(1.0)], Some(9.0)).0, [0, 1]);
        assert_eq!(rank_alternatives(&[None, None], &[Some(1.0), Some(1.0)], None).0, [0, 1]);
    }

    /// The best alternative's mark never claims it is best at both: the
    /// cheapest, less likely than another column, says so.
    #[test]
    fn proposal_mark_says_what_the_best_is_best_at() {
        assert_eq!(rank_mark(Ranked::Chance, Some(1.0), [Some(0.9)].into_iter()), "Most likely");
        assert_eq!(rank_mark(Ranked::Cost, Some(1.0), [Some(1.0), Some(0.85)].into_iter()), "Cheapest");
        // Less likely than the other alternative, or than the current route.
        assert_eq!(rank_mark(Ranked::Cost, Some(0.6), [Some(0.9), Some(0.5)].into_iter()), "Cheapest, less likely");
        assert_eq!(rank_mark(Ranked::Cost, Some(0.6), [Some(0.5), Some(0.8)].into_iter()), "Cheapest, less likely");
        // Within the chain's tolerance is as likely.
        assert_eq!(rank_mark(Ranked::Cost, Some(0.6), [Some(0.6 + TOLERANCE / 2.0)].into_iter()), "Cheapest");
        // An unknown chance elsewhere is no claim against it.
        assert_eq!(rank_mark(Ranked::Cost, Some(0.6), [None].into_iter()), "Cheapest");
    }
}
