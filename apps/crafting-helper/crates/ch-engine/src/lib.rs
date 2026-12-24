//! The crafting helper's engine: for a parsed item, the target modifiers and
//! the player's blocked currencies, it picks a blueprint route, classifies
//! each next item state as hit, miss or unexpected, and gives the next step
//! with its odds.
//!
//! - [`Engine`]: the blueprints, structurally checked by `ch-blueprint` and
//!   resolved against the data here ([`resolve`]: an essence, alloy or
//!   liquid emotion must exist for one of the blueprint's classes).
//!   [`Engine::shipped`] loads the ones embedded from
//!   `apps/crafting-helper/blueprints/`.
//! - [`Engine::plan`]: refuses an item it cannot plan for ([`Refusal`]),
//!   then lists every applicable [`Route`] (class-specific blueprints first)
//!   and every [`Rejected`] blueprint with its reason.
//! - [`Engine::start`], [`Engine::observe`], [`Engine::current`]: the
//!   guide. Given the item before and after a step, an [`Outcome`] (hit,
//!   miss or unexpected, the wanted modifiers gained and lost) and the
//!   [`Next`] step with its odds.
//! - State order: a blueprint with `order = "state"` has no transitions; the
//!   guide takes the first step that is a candidate on the item as it
//!   stands (a certain removal before a gamble), and its route is the
//!   projection, the steps the craft takes if each one hits
//!   (docs/models/crafting-slots-spec.md). Both read one slot accounting; a
//!   route whose hit path cannot finish is rejected
//!   ([`Rejection::RouteCannotFinish`]).
//! - Either order: a jewel never takes a currency with a Minimum Modifier
//!   Level, and a Magic item whose target prefix is below its top two tiers
//!   is sent back for a new base rather than upgraded
//!   ([`Rejection::WeakMagicStart`]).
//! - [`Engine::relax`]: when the targets plan no route, the one target
//!   whose floor, lowered to the tier an unblocked essence (or alloy, or
//!   liquid emotion) guarantees, then gives a route using that currency
//!   ([`Relaxation`]); `None` when they route already or nothing does.
//! - "As high as possible": a floor-less [`Target::flexible`] target's
//!   floor in force is the best tier a usable guaranteed currency adds,
//!   never better than the item reaches ([`flexible_floor`]); the floor
//!   [`TargetInfo`] reports says so.
//! - [`Engine::fractured_bases`]: for an item with no fractured modifier,
//!   each normal-section target's hypothetical base (the item made Rare
//!   with only that target, at its floor, fractured; [`fractured_base_item`])
//!   and the route planned on it, or why the base could not be built or
//!   planned, with its start weight; [`headline`] picks the entry with the
//!   best route (ties to the rarest, [`hardest`]).
//! - [`planned_item`]: an item nobody holds yet, built from a class, a base
//!   type, an item level, a rarity and the modifiers it carries, parsed from
//!   item text so it plans like a grabbed one; [`default_item_level`] is the
//!   level every tier can roll at. [`Engine::start_kinds`]: which kinds of
//!   base, Magic and Rare, finish the craft from every one of the picks
//!   ([`StartKinds`]), for the trade search, and which picks leave Magic out
//!   only as a weak magic start ([`StartRoutes`]).
//! - [`Engine::fracture_gamble`]: a Fracturing Orb on the item read as a
//!   gamble, when it fits (a rare with no fractured modifier, four it can
//!   fracture and a target among them): the pool, each target in it with
//!   its share, what a miss would fracture, the chance it fractures a
//!   target (the Mark of the Abyssal Lord in the pool like any other
//!   modifier, `abyss-mark-fracturable`) and what the pool leaves out ([`FractureGamble`]; `fracture-equally-likely`, a simulator
//!   reading).
//! - A Forgemark or Bloodmark on the item
//!   (docs/models/crafting-slots-spec.md, "Slot accounting"): it fills its
//!   slot and is a non-target a removal may take, with no family, neither
//!   desecrated nor crafted. A Fracturing Orb neither counts nor picks it,
//!   and Omen of Whittling is never certain beside it. A step whose removal
//!   may take one carries [`StepView::mark_loss`] ([`MarkLoss`]): which
//!   marks, among how many modifiers, and the chance. A Forgemark read
//!   from an item has the grade its line names; one in a wording the item
//!   reader does not know refuses the item ([`Refusal::UnknownMark`]).
//! - Forgemarks and Bloodmarks as recovery (the spec's "Marks as
//!   recovery"), in state order: with the craft's marks switch on
//!   ([`Engine::plan_with_marks`], [`Engine::start_with_marks`],
//!   [`Guide::marks`]; off by default) a mark step marks a missed
//!   desecrated or crafted modifier to free its place
//!   ([`StepView::marking`]), and an item that holds a mark ends at the
//!   Forgemaster's Bench, whatever the switch says ([`ForgeStep`]).
//!   [`Engine::mark_offer`] says what turning the switch on would give
//!   ([`MarkOffer`]). A mark step takes the lowest Forgemark grade that
//!   fits, and a Bloodvial last.
//! - The last-resort mark (the spec's section of that name), in state
//!   order: with the craft's second switch on ([`Switches::last_resort`],
//!   [`Engine::plan_with`], [`Engine::start_with`], [`Guide::last_resort`];
//!   off by default), a modifier no safe way is left to remove becomes a
//!   Forgemark for the forge to turn into a missing target
//!   ([`StepView::last_resort`], [`StepView::awaits`]), of the highest grade
//!   whose pool holds that target. The forge then hits or ends the craft
//!   ([`StepMiss::Failed`]). [`Engine::last_resort_offer`] says when turning
//!   the switch on would make such a mark the next step
//!   ([`LastResortOffer`]), and where it has no route to show, why
//!   ([`NoRemainder`]).
//! - A Bloodforged modifier as a target (the spec's "A Bloodforged
//!   target"), in state order: [`TargetInfo::is_bloodforged`], with no
//!   section and no tier. The same last-resort step leaves its Bloodmark,
//!   last of all, with the Bloodvial that gives it, and only the forge makes
//!   it, at odds unknown. [`bloodforged_choices`] lists an item's for the
//!   target picker, each with why it cannot be chosen
//!   ([`BloodforgedChoice`]), and [`needs_last_resort`] says when the craft's
//!   last-resort switch has to be on.
//! - A better route while guiding (docs/models/crafting-slots-spec.md, "A
//!   better route while guiding"): [`Engine::remainder`], the guide's own
//!   blueprint planned from the item now with its `[[start]]` conditions
//!   skipped (a listed route's chance stays unknown), and
//!   [`Engine::windfalls`], the targets an outcome gained that its step was
//!   not aiming at or that are harder than an aim still missing
//!   ([`Windfall`], the rule [`windfalls_of`]).
//! - [`Engine::blocker_advice`]: for a state-ordered route whose reveal is
//!   followed by an exalt on the same side, the desecrated modifiers to take
//!   if the target is not offered, each with the exalt's chance of a target
//!   before and after ([`BlockerAdvice`]); the route keeps that modifier
//!   through the exalt (Omen of Light waits for it).
//! - State order's essence or alloy swap: a [`StepView`] whose action is a
//!   Perfect or special essence, or an alloy, carries its removal
//!   ([`EssenceSwap`]): what it may take
//!   and, when that includes an unrevealed desecrated modifier, the chance
//!   it survives and the step the route takes next if it stays and if it
//!   goes ([`Survival`]).
//! - Either order: a Well of Souls reveal's odds are an estimate from the
//!   spec's model (docs/models/crafting-slots-spec.md, "Reveal odds"), with
//!   a basis naming the not-established facts it rests on;
//!   [`reveal_chance`] is its pure formula, the slot model's twin, and
//!   [`EXCLUSIVE_EQUAL_WEIGHT`] its equal-weight switch. Its ordinary draws
//!   are at the [`reveal_draw_level`] of the bone the route's desecration
//!   takes (40 for an Ancient bone, not established), also a twin of the
//!   slot model's. A desecration's own odds stay unknown.
//! - [`catalogue`]: every crafting item a blueprint or the blocked list may
//!   name, static and data-backed.
//! - Route chance (docs/models/crafting-slots-spec.md, "Route chance and
//!   expected uses"): a state-ordered route's item states form a chain,
//!   solved exactly ([`chain::solve`], never simulated), so each
//!   [`Route`] carries its [`RouteChance`] (the chance of the whole craft
//!   with misses and loops counted, its weakest-link [`ChanceLabel`], the
//!   expected uses of every catalogue item, or unknown with the step that
//!   makes it so and the partial total) and each projected step its
//!   average tries and expected uses. The two chaos reroll routes of an
//!   unfractured start carry a [`Recommendation`].
//! - [`cost`] (docs/models/crafting-cost-spec.md, "What a step and a route
//!   cost"): pure, given prices by catalogue id ([`cost::PriceBook`]), a
//!   step's and a route's average cost from their expected uses, the cost
//!   per finished item with a typed base price, the partial total naming
//!   what it leaves out, the headline in Exalted, Chaos and Divine Orbs
//!   with its per-currency breakdown ([`cost::three_units`]), an amount as
//!   one carried between the three orbs, which is how a cost is shown
//!   ([`cost::carried`]: `1 Divine, 3 Chaos, 15 Exalted`), and the
//!   routes compared by cost only when every currency of every compared
//!   route has a price, by uses otherwise.
//! - Catalysts with Omen of Catalysing Exaltation
//!   (docs/models/crafting-slots-spec.md, "Catalysing Exaltation in state
//!   order"): [`Switches::catalysing`] names the orb grade a craft slams
//!   with them, off by default, and [`Engine::plan_priced`] picks it per
//!   route by the lowest cost per finished item. Such a step names its
//!   catalyst and the average count ([`CatalystUse`]), and its odds count
//!   the favour, `catalysing-favour`, a simulator reading.
//!
//! Every type M5 renders derives `Serialize`; the guide's state ([`Guide`])
//! derives `Deserialize` too. `ch_data`, `ch_blueprint` and `ch_item` are
//! re-exported.
//!
//! ```
//! use ch_engine::{Engine, Target};
//!
//! let text = r#"
//! id = "slam"
//! name = "Slam"
//! classes = ["Boots"]
//! source = "roadmap"
//!
//! [[start]]
//! rarity = ["rare"]
//!
//! [[step]]
//! id = "slam"
//! say = "Exalt for a target"
//! goal = "add-wanted"
//! bind = "any-remaining"
//! [[step.action]]
//! currency = "exalted-orb"
//! "#;
//! let checked = ch_blueprint::check("blueprints/slam.toml", text).unwrap();
//! let engine = Engine::new(vec![checked]).unwrap();
//!
//! let item = ch_item::parse(
//!     "Item Class: Boots\nRarity: Rare\nDoom Loop\nCavalry Boots\n--------\nItem Level: 76\n",
//! )
//! .unwrap();
//! let targets = [Target::new("prefix-to-maximum-life", Some(8))];
//! let plan = engine.plan(&item, &targets, &[]).unwrap();
//! let first = &plan.routes[0].steps[0];
//! assert_eq!(first.action.as_ref().unwrap().uses, "exalted-orb");
//! // Either side can roll: 8000 life weight over both sides' pools.
//! assert!(first.odds.as_ref().unwrap().percent().unwrap() > 0.0);
//! ```

pub use ch_blueprint;
pub use ch_data;
pub use ch_item;

mod better_route;
mod blocker;
mod bloodforged;
mod catalysing;
mod catalogue;
pub mod chain;
mod chance;
mod conflict;
mod context;
pub mod cost;
mod engine;
mod flux;
mod fracture;
mod fractured_base;
mod guide;
mod last_resort;
mod marks;
mod odds;
mod planned_item;
mod relax;
mod reroll;
mod route;
mod slots;
mod state_order;
mod swap;

pub use better_route::{windfalls_of, Weighed, Windfall, WindfallWhy};
pub use blocker::{BlockerAdvice, BlockerMod, BlockerPick, BLOCKER_LIMIT};
pub use bloodforged::{bloodforged_choices, needs_last_resort, BloodforgedChoice};
pub use catalysing::{
    catalyst_count, catalyst_tag, cheapest, CatalystUse, ExaltGrade, CATALYSING_OMEN,
    CATALYST_FAVOUR, CATALYST_QUALITY,
};
pub use catalogue::{catalogue, catalogue_item, CatalogueItem};
pub use ch_data::Odds;
pub use chain::{ChanceLabel, Recommendation};
pub use conflict::SwapRefusal;
pub use context::{flexible_floor, Refusal, Switches, Target, TargetInfo};
pub use engine::{check_path, resolve, toml_files, Engine, Resolved};
pub use fracture::{FractureGamble, GambleTarget};
pub use fractured_base::{fractured_base_item, hardest, headline, BaseBuilder, FracturedBase};
pub use guide::{
    Guide, GuideError, Next, Outcome, OutcomeKind, Started, Status, WantedMod, PICKED,
};
pub use last_resort::{LastResort, LastResortOffer, NoRemainder};
pub use marks::{
    unknown_grade, ForgeStep, ForgedMark, ForgedMod, FreedPlace, MarkOffer, Marking, LIKELY,
};
pub use odds::{
    reveal_chance, reveal_chance_with, reveal_draw_level, CATALYST_NOTE, EXCLUSIVE_EQUAL_WEIGHT,
};
pub use planned_item::{
    default_item_level, planned_item, CarriedMod, StartKinds, StartRoutes, WeakMagicPick,
};
pub use relax::Relaxation;
pub use route::{
    BenchMark, ChosenAction, Leaves, MarkLoss, Placed, Plan, Rejected, Rejection, Route, RouteChance, Skipped,
    SplitOutcome, Stall, StepHit, StepMiss, StepRisk, StepView, UnknownStep, WaitingLordOmen,
};
pub use state_order::STEP_CAP;
pub use swap::{EssenceSwap, Survival, SwapMod};
