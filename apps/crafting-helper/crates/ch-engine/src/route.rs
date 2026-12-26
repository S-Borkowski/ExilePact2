//! Route choice: for a parsed item, its targets and the blocked ids, which
//! blueprints apply, and for each one the steps with their bound target,
//! chosen action and first-try odds, and the chance of the whole route
//! with each step's average tries (`chance`). Not an optimiser: no cost;
//! the one comparison is the recommendation between the two chaos reroll
//! routes of an unfractured start. The same planning, with a blueprint's
//! `[[start]]` conditions skipped, gives a guide's remainder (the rest of
//! its route from the item as it now is; `crate::better_route`).

use std::collections::BTreeMap;
use std::fmt;

use ch_blueprint::catalogue::{
    self, bones_for, Currency, Effect, Entry, ItemGroup, MarkKind, OmenChange, EXALTED_ORBS,
    GREATER_EXALTATION, GREATER_OMEN, LORD_CLASSES, LORD_OMEN, LORD_OMENS, SIDE_OMEN,
};
use ch_blueprint::{Action, Binding, Goal, Order, Rarity as BpRarity, Side, Spanned, Step, When};
use ch_data::{Kind, Odds, Section};
use ch_item::{Item, Rarity};
use serde::Serialize;

use crate::bloodforged;
use crate::catalogue::data_entries;
use crate::chain::{self, ChanceLabel, Recommendation};
use crate::chance;
use crate::conflict;
use crate::context::{
    condition_failures, kind_of, side_of, side_word, Ctx, Refusal, Role, State, Switches, Target,
    TargetInfo,
};
use crate::engine::{Engine, Resolved};
use crate::flux;
use crate::last_resort::LastResort;
use crate::fracture;
use crate::marks::{ForgeStep, Marking};
use crate::odds::{mark_loss, step_odds, target_difficulty};
use crate::reroll;
use crate::slots::SIDES;
use crate::state_order;
use crate::catalysing::{self, CatalystUse, ExaltGrade};
use crate::swap::EssenceSwap;

/// The jewel class's name in the data.
const JEWELS: &str = "Jewels";

/// The way a step is taken: the first alternative none of whose ids is
/// blocked, with its placeholders resolved.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChosenAction {
    /// Its position among the step's `[[step.action]]`s, from 0.
    pub alternative: usize,
    /// The currency as the blueprint writes it (`desecrate` included).
    pub currency: String,
    /// What to use: the currency id, or the bone `desecrate` resolved to.
    pub uses: String,
    /// Its English name.
    pub name: String,
    /// The omen ids, `side-omen` resolved.
    pub omens: Vec<String>,
    pub omen_names: Vec<String>,
    pub effect: Effect,
    /// The side a Sinistral or Dextral omen restricts the change to.
    pub side: Option<Side>,
    pub min_modifier_level: Option<u32>,
    /// An essence, alloy or liquid emotion.
    pub data_backed: bool,
    /// It removes a modifier before adding its own.
    pub removes: bool,
    /// Its `side-omen` waits for the last target's side: a bound-only
    /// `last-remaining` desecration planned while targets on both sides are
    /// still missing. No omen id stands for it in `omens`; the guide names
    /// the omen once one target is left.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub side_omen_waits: bool,
    /// Its `lord-omen` waits for the last target too, beside a waiting
    /// `side-omen` (docs/models/crafting-slots-spec.md, "`lord-omen`"):
    /// each remaining target that would take a lord omen, with that omen.
    /// Empty otherwise; no omen id stands for it in `omens`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lord_omens_waiting: Vec<WaitingLordOmen>,
    /// The side Exaltation omens the alternative names (literally or by
    /// `side-omen`) and leaves out, because the exalt can only land on the
    /// side they name: it has a free slot and the other side has none
    /// (docs/models/crafting-slots-spec.md, "A side Exaltation omen with
    /// the other side full"). Not in `omens`, never checked against the
    /// blocked list. Empty otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub omens_left_out: Vec<String>,
    /// State order, a slam with Omen of Catalysing Exaltation: the catalysts
    /// that bring the item to 20% first (docs/models/crafting-slots-spec.md,
    /// "Catalysing Exaltation in state order"). `None` on every other step,
    /// a listed one with that omen included: its catalysts are the manual
    /// step before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalyst: Option<CatalystUse>,
}

/// A lord omen a desecration names once `target` is the last one left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WaitingLordOmen {
    /// The target's data modifier id.
    pub target: String,
    /// The omen id.
    pub omen: String,
    /// Its English name.
    pub name: String,
}

/// One step as the player sees it, on a given item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepView {
    pub id: String,
    pub say: String,
    pub goal: Goal,
    /// The side the blueprint names; in a state-ordered route, the side its
    /// side rule resolved to on the item.
    pub side: Option<Side>,
    pub binding: Option<Binding>,
    /// The bound target, when the binding names one.
    pub target: Option<String>,
    /// The targets a hit may produce: the bound one, or every remaining
    /// one of a kind this step places, on either side even where the step
    /// is tied to one ([`crate::Engine::windfalls`] weighs a landed target
    /// against them all). What is shown keeps to the step's side.
    pub targets: Vec<String>,
    /// `None` for a manual step with no action.
    pub action: Option<ChosenAction>,
    /// The first try's odds; `None` for a manual step.
    pub odds: Option<Odds>,
    /// State order: why the last-target desecration was not taken, in
    /// words, when the item is rare with no desecrated modifier and one
    /// target missing and this step was taken in its place (no pool on the
    /// target's side, the bone or the Necromancy omen blocked, or the
    /// engine's own reason; docs/models/crafting-slots-spec.md, "The
    /// last-target desecration"). The app's Fallback line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instead_of_desecration: Option<String>,
    /// State order: an essence's or alloy's swap removal (never a liquid
    /// emotion's), what it may take and, when
    /// that includes an unrevealed desecrated modifier, the chance it
    /// survives and the step the route takes next if it stays and if it
    /// goes (docs/models/crafting-slots-spec.md, "The essence swap and an
    /// unrevealed modifier"). `None` on every other step, and in a listed
    /// route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap: Option<EssenceSwap>,
    /// State order: what the step's hit leads to in the route preview.
    /// `None` in a listed route, and on a step the guide shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit: Option<StepHit>,
    /// State order: what the step's miss leads to (the spec's "Chaos
    /// reroll", the table of what a hit and a miss lead to). `None` in a
    /// listed route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miss: Option<StepMiss>,
    /// State order, a safe swap (the `swap` placeholder): why it is taken
    /// here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placed: Option<Placed>,
    /// State order, a safe swap inside an outcome of a split removal: the
    /// chance of reaching it, the product of the outcomes' shares on the
    /// way to it. `None` on a swap no split comes before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    /// State order: a removal whose possible takes leave different things
    /// behind is never projected as one fixed take; it is the last step of
    /// its list, and each outcome carries its share and the route from
    /// there (docs/models/crafting-slots-spec.md, "Safe swaps" and "The
    /// reroll cases"). Empty on every other step.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outcomes: Vec<SplitOutcome>,
    /// State order, a removal or a swap whose miss takes a target (`miss`
    /// is `target-lost`): what its removal may take, each as likely
    /// (`removal-equally-likely`), the route chance's own reading. `None`
    /// on every other step, and in a listed route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk: Option<StepRisk>,
    /// Either order: a step whose removal may take a Forgemark or Bloodmark
    /// the item holds, with the chance it takes one
    /// (docs/models/crafting-slots-spec.md, "Marks as recovery"). Such a
    /// take is no miss: the mark is not a target. `None` on every other
    /// step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark_loss: Option<MarkLoss>,
    /// State order, a mark step: the missed modifier it marks, what it
    /// becomes and the place that frees. `None` on every other step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marking: Option<Marking>,
    /// State order, a forge step: that it is final, and what each Forgemark
    /// and Bloodmark on the item may become. `None` on every other step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge: Option<ForgeStep>,
    /// State order, a last-resort mark step: the modifier it marks, the
    /// target the forge may turn it into with the chance, and what a miss
    /// leaves (docs/models/crafting-slots-spec.md, "The last-resort mark").
    /// `None` on every other step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_resort: Option<LastResort>,
    /// State order: the missing targets left to a Forgemark on the item, by
    /// data modifier id in target order: on a last-resort mark step the one
    /// it marks for, on the forge step every one, and the forge hits when
    /// all of them come. Empty on every other step.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub awaits: Vec<String>,
    /// State order, in a route's preview: the step's average tries, its
    /// expected uses on an attempt that reaches it, misses and loops
    /// counted (docs/models/crafting-slots-spec.md, "Route chance and
    /// expected uses"); above 1 on a step that repeats. `None` in a listed
    /// route, on a step the guide shows, and where the step's odds or the
    /// route's chain are unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tries: Option<f64>,
    /// With `tries`: the expected uses of every catalogue item this step
    /// spends on an attempt that reaches it (its tries times what one use
    /// spends, an omen once per use of its currency). Inside an outcome of
    /// a split removal, so a cost beside it is a cost on that outcome; the
    /// route's [`RouteChance::uses`] counts each outcome by its share.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub expected_uses: BTreeMap<String, f64>,
}

/// What a removal or a swap that may take a target may take
/// ([`StepView::risk`]): the targets among what it may take, by data
/// modifier id in the item's order, out of how many modifiers it may take
/// in all. Losing a target is `targets.len()` in `of`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepRisk {
    pub targets: Vec<String>,
    pub of: usize,
}

/// A Forgemark or Bloodmark on the item, not forged yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BenchMark {
    pub kind: MarkKind,
    /// The side it fills a slot on: the modifier's it replaced.
    pub side: Side,
    /// The catalogue id of the currency that left it, where that is known:
    /// a Bloodmark's from the vial its line names, a Forgemark's from its
    /// grade and the item's class. `None` for an Upgrading Forgemark, which
    /// no route leaves, and for a bare one above the item level the plain
    /// grade's currency works at, whose grade is not known
    /// ([`crate::unknown_grade`]).
    pub currency: Option<String>,
}

/// The marks a step's removal may take ([`StepView::mark_loss`]): those
/// among what it may take, in the item's order, out of how many modifiers
/// it may take in all, targets counted.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarkLoss {
    pub marks: Vec<BenchMark>,
    pub of: usize,
    /// The chance it takes one of them, its basis naming the facts it rests
    /// on with their labels; unknown with Omen of Whittling
    /// (`whittling-beside-mark`).
    pub odds: Odds,
}

/// What a projected step's hit leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StepHit {
    /// The next step of the list.
    Next,
    /// The craft is finished: the last step of a complete list.
    Done,
    /// The removal splits into outcomes (`StepView::outcomes`).
    Split,
}

/// What a projected step's miss leads to (docs/models/crafting-slots-spec.md,
/// "Route chance and expected uses").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StepMiss {
    /// It cannot miss: a certain removal or swap, a certain fracture, a
    /// fill, a desecration, a magic-to-rare essence.
    None,
    /// The same item again: the reroll's Chaos Orb.
    Repeat,
    /// A non-target on the side it landed on: an add.
    Filler,
    /// A target taken: an uncertain removal or swap.
    TargetLost,
    /// A non-target fractured: an uncertain fracture.
    FracturedNonTarget,
    /// A wrong desecrated modifier: a reveal.
    WrongReveal,
    /// The craft ends unfinished: a forge an awaited target may not come
    /// from. What came instead is fractured and holds the slot for good.
    Failed,
}

/// Why a safe swap is taken where it is (docs/models/crafting-slots-spec.md,
/// "Safe swaps").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placed {
    /// Every modifier its removal may take is a non-target.
    Certain,
    /// No state of the route makes it certain: this one has the lowest
    /// chance of losing a target.
    LowestLoss,
}

/// What an outcome of a split removal leaves behind for a later step: the
/// missing targets, by data modifier id in target order, whose swap
/// currency a modifier left on the item conflicts with, and those a later
/// add must bring whose family a modifier left on the item holds. Both are
/// empty when nothing is left behind.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Leaves {
    pub swap_conflict: Vec<String>,
    pub family_excludes: Vec<String>,
}

/// One outcome of a split removal.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SplitOutcome {
    /// Its chance given that the removal took a non-target; the shares of
    /// one step sum to 1 (`removal-equally-likely`, not established).
    pub share: f64,
    pub leaves: Leaves,
    /// Every outcome of every split below it finishes.
    pub complete: bool,
    /// The route from the item this outcome leaves, as a route's steps;
    /// the last may split again.
    pub steps: Vec<StepView>,
    /// Why the route cannot finish from this outcome, when it cannot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected: Option<Rejection>,
}

/// A step left out of the route on this item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub step: String,
    pub why: String,
}

/// One applicable blueprint, planned on the item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Route {
    pub blueprint: String,
    pub name: String,
    pub source: String,
    pub notes: Option<String>,
    pub classes: Vec<String>,
    /// How the guide picks the next step: by transitions (`listed`) or from
    /// the item (`state`).
    pub order: Order,
    /// The `[[start]]` alternative the item met, from 0.
    pub start: usize,
    /// Listed order: the steps taken, in blueprint order. State order: the
    /// projection, the steps the craft takes if each one hits (a step may
    /// come more than once), each on the item as the earlier ones leave it.
    pub steps: Vec<StepView>,
    pub skipped: Vec<Skipped>,
    /// Step id to the target an `essence` or `hardest` binding chose.
    pub bindings: BTreeMap<String, String>,
    /// State order: every outcome of every split removal reaches an item
    /// with every target. A listed route, which is not projected: `true`.
    pub complete: bool,
    /// A chaos reroll route: the side whose slot a fractured modifier that
    /// is not a target holds for good (docs/models/crafting-slots-spec.md,
    /// "Chaos reroll"). `None` otherwise.
    pub fractured_slot: Option<Side>,
    /// The chance of the whole craft with misses and loops counted, its
    /// label, the expected uses of every catalogue item over one attempt,
    /// or unknown with the step that makes it so and the partial total
    /// (docs/models/crafting-slots-spec.md, "Route chance and expected
    /// uses").
    pub chance: RouteChance,
    /// The two chaos reroll routes of an unfractured start (fracture
    /// first, or annul down): which one has fewer expected currency uses
    /// per finished craft, with the numbers that decided it. The same on
    /// both routes; `None` on every other route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<Recommendation>,
    /// The craft's Catalysing switch this route was planned with
    /// ([`Switches::catalysing`]): what a guide on it starts with. `None`
    /// off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalysing: Option<ExaltGrade>,
}

/// The chance of a whole route ([`Route::chance`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RouteChance {
    /// 0 to 1: the chance one attempt reaches an item with every target.
    /// `None` when a step the route can reach has unknown odds.
    pub chance: Option<f64>,
    /// The weakest link of the reachable steps' odds, read from the data
    /// on each chance (`unknown` when the chance is); `None` when no step
    /// counts a weight or an estimate.
    pub label: Option<ChanceLabel>,
    /// Catalogue item id to its expected uses over one attempt (an attempt
    /// ends at done or failed), every outcome of a split counted by its
    /// share. `None` when the chance is unknown.
    pub uses: Option<BTreeMap<String, f64>>,
    /// The unknown step: the first a breadth-first walk from the item
    /// meets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<UnknownStep>,
    /// With `unknown`: the expected uses up to the first time an attempt
    /// reaches an unknown step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<BTreeMap<String, f64>>,
}

impl RouteChance {
    /// An unknown chance with no step to name.
    pub(crate) fn unknown(reason: impl Into<String>) -> RouteChance {
        RouteChance {
            chance: None,
            label: Some(ChanceLabel::Unknown),
            uses: None,
            unknown: Some(UnknownStep {
                step: None,
                reason: reason.into(),
            }),
            partial: None,
        }
    }
}

/// The step that makes a route's chance unknown, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnknownStep {
    /// The step id; `None` when the reason is the route's own (over the
    /// state cap, a listed route).
    pub step: Option<String>,
    pub reason: String,
}

/// Why a listed route's chance is unknown: it follows the blueprint's
/// transitions, and the chain follows a state-ordered route's next-step
/// pick.
pub(crate) const LISTED_CHANCE: &str = "a listed route follows its blueprint's transitions, and \
     the route chance is worked only for a route that picks its next step from the item";

/// Why a state-ordered route's hit path cannot finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stall {
    /// A target is missing and no step is a candidate.
    NoCandidate,
    /// A step's hit would leave the item as it was.
    NoChange,
    /// The projection reached its step cap without finishing.
    StepCap,
}

impl fmt::Display for Stall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Stall::NoCandidate => "no-candidate",
            Stall::NoChange => "no-change",
            Stall::StepCap => "step-cap",
        })
    }
}

/// Why a blueprint does not apply to the item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Rejection {
    /// The blueprint does not name the item's class.
    ClassNotCovered { class: String },
    /// No `[[start]]` alternative holds: what each one failed.
    NoStartFits { failed: Vec<Vec<String>> },
    /// Every alternative of a step names a blocked id.
    EveryAlternativeBlocked { step: String },
    /// No alternative of a step can be used on the item.
    NoAlternativeFits { step: String, reasons: Vec<String> },
    /// A step's binding cannot be made.
    CannotBind { step: String, why: String },
    /// A `desecrated`-section target no desecrate or reveal step can place.
    DesecratedTargetUnplaced { target: String },
    /// A listed blueprint and a missing Bloodforged target: only a Bloodmark
    /// and the forge place one, and only a state-ordered blueprint has those
    /// steps (docs/models/crafting-slots-spec.md, "A Bloodforged target").
    BloodforgedTargetUnplaced { target: String },
    /// State order: a side's targets alone are more than its Rare cap.
    TargetsExceedSlots {
        side: Side,
        targets: usize,
        slots: usize,
    },
    /// State order: the projection does not reach an item with every
    /// target. `step` is the step concerned (the one that changes nothing);
    /// `reasons` says, for no candidate, why each step is not one.
    RouteCannotFinish {
        why: Stall,
        step: Option<String>,
        reasons: Vec<String>,
    },
    /// The item is Magic, its prefix is a target below the top two tiers
    /// its modifier can roll on this base at the item's level, and the
    /// route spends an upgrade (a Regal Orb or a Lesser, plain or Greater
    /// essence) on it: a new base is worth more
    /// (docs/models/crafting-slots-spec.md, "Rejections").
    WeakMagicStart {
        modifier: String,
        tier: u32,
        item_level: u32,
        /// The best tier, then the second best (one when only one tier is
        /// reachable).
        top: Vec<u32>,
    },
    /// A chaos reroll: a fractured modifier that is not a target leaves the
    /// targets no room (too few slots on its side, or a target of its
    /// family).
    FracturedSlotUsed { why: String },
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rejection::ClassNotCovered { class } => write!(f, "not a blueprint for {class}"),
            Rejection::NoStartFits { failed } => {
                let parts: Vec<String> = failed.iter().map(|f| f.join("; ")).collect();
                write!(f, "no start fits the item ({})", parts.join(" | "))
            }
            Rejection::EveryAlternativeBlocked { step } => {
                write!(f, "step `{step}`: every alternative is blocked")
            }
            Rejection::NoAlternativeFits { step, reasons } => {
                write!(
                    f,
                    "step `{step}`: no alternative fits the item ({})",
                    reasons.join("; ")
                )
            }
            Rejection::CannotBind { step, why } => write!(f, "step `{step}`: {why}"),
            Rejection::DesecratedTargetUnplaced { target } => write!(
                f,
                "`{target}` is a desecrated modifier and no desecrate step can place it"
            ),
            Rejection::BloodforgedTargetUnplaced { target } => write!(
                f,
                "`{target}` is a Bloodforged modifier, and the blueprint has no step that marks \
                 for one and no forge"
            ),
            Rejection::TargetsExceedSlots {
                side,
                targets,
                slots,
            } => write!(
                f,
                "{targets} {} targets, and a rare item has {slots} {} slots",
                side.name(),
                side.name()
            ),
            Rejection::RouteCannotFinish { why, step, reasons } => {
                match why {
                    Stall::NoCandidate => {
                        f.write_str("no step can be taken while a target is missing")?
                    }
                    Stall::NoChange => f.write_str("a step's hit would leave the item as it is")?,
                    Stall::StepCap => write!(
                        f,
                        "the route does not finish within {} steps",
                        state_order::STEP_CAP
                    )?,
                }
                if let Some(step) = step {
                    write!(f, " (step `{step}`)")?;
                }
                if !reasons.is_empty() {
                    write!(f, " ({})", reasons.join("; "))?;
                }
                Ok(())
            }
            Rejection::WeakMagicStart {
                modifier,
                tier,
                item_level,
                top,
            } => {
                let tops: Vec<String> = top.iter().map(|t| format!("T{t}")).collect();
                write!(
                    f,
                    "the magic item's prefix `{modifier}` is T{tier}, below its top tiers at \
                     item level {item_level} ({}): a new base is worth more than an upgrade",
                    tops.join(" and ")
                )
            }
            Rejection::FracturedSlotUsed { why } => {
                write!(
                    f,
                    "the fractured modifier that is not a target leaves no room: {why}"
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rejected {
    pub blueprint: String,
    pub reason: Rejection,
}

/// Every blueprint's verdict on one item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Plan {
    pub class: String,
    pub variant: String,
    pub item_level: u32,
    pub targets: Vec<TargetInfo>,
    /// In this order: a route with a `reroll` step (one that rerolls the
    /// item away) last; before it, an essence-only route (every `add-wanted`
    /// step bound to an essence) none of whose planned steps binds an
    /// essence on this item; otherwise class-specific blueprints first
    /// (fewest classes), then by load order.
    pub routes: Vec<Route>,
    pub rejected: Vec<Rejected>,
}

impl Engine {
    /// Plans every blueprint on the item. Refuses the item up front
    /// (class, variant, corrupted, mirrored, unidentified, short form,
    /// rarity, item level, a target not valid for it). The craft's switches
    /// are off ([`Engine::plan_with`]).
    pub fn plan(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
    ) -> Result<Plan, Refusal> {
        self.plan_with_marks(item, targets, blocked, false)
    }

    /// [`Engine::plan`] with the craft's marks switch
    /// (docs/models/crafting-slots-spec.md, "Marks as recovery"): with
    /// `marks` true a route may leave a Forgemark or Bloodmark in a missed
    /// modifier's place. A mark already on the item ends at the forge step
    /// either way.
    pub fn plan_with_marks(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        marks: bool,
    ) -> Result<Plan, Refusal> {
        let switches = Switches {
            marks,
            ..Switches::default()
        };
        self.plan_with(item, targets, blocked, switches)
    }

    /// [`Engine::plan`] with the craft's switches
    /// ([`Switches::last_resort`]: docs/models/crafting-slots-spec.md, "The
    /// last-resort mark").
    pub fn plan_with(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        switches: Switches,
    ) -> Result<Plan, Refusal> {
        let ctx = self.context(item, targets, blocked, switches)?;
        let mut routes: Vec<(RouteRank, Route)> = Vec::new();
        let mut rejected = Vec::new();
        for (order, resolved) in self.blueprints().iter().enumerate() {
            match route_for(&ctx, resolved) {
                Ok(route) => routes.push((route_rank(resolved, &route, order), route)),
                Err(reason) => rejected.push(Rejected {
                    blueprint: resolved.id().to_string(),
                    reason,
                }),
            }
        }
        routes.sort_by_key(|(rank, _)| *rank);
        let mut routes: Vec<Route> = routes.into_iter().map(|(_, r)| r).collect();
        self.recommend(&mut routes);
        Ok(Plan {
            class: ctx.data.class.clone(),
            variant: ctx.variant.to_string(),
            item_level: ctx.item_level,
            targets: ctx.targets.clone(),
            routes,
            rejected,
        })
    }

    /// The two chaos reroll routes of an unfractured start, when the plan
    /// has both (one fractures first, the other annuls down): each carries
    /// the recommendation between them (docs/models/crafting-slots-spec.md,
    /// "Route chance and expected uses").
    pub(crate) fn recommend(&self, routes: &mut [Route]) {
        let has_goal = |route: &Route, goal: Goal| {
            self.blueprint(&route.blueprint).is_some_and(|r| {
                r.blueprint()
                    .steps
                    .iter()
                    .any(|s| *s.get_ref().goal.get_ref() == goal)
            })
        };
        let rerolls: Vec<usize> = (0..routes.len())
            .filter(|&i| has_goal(&routes[i], Goal::Reroll))
            .collect();
        let [a, b] = rerolls.as_slice() else {
            return;
        };
        let fracturing = [*a, *b]
            .iter()
            .filter(|&&i| has_goal(&routes[i], Goal::Fracture))
            .count();
        if fracturing != 1 {
            return;
        }
        let pair: Vec<chain::Compared> = [*a, *b]
            .iter()
            .map(|&i| {
                let r = &routes[i];
                (
                    r.blueprint.as_str(),
                    r.chance.chance,
                    r.chance.uses.as_ref(),
                )
            })
            .collect();
        let recommendation = chain::recommend(&pair);
        routes[*a].recommendation = Some(recommendation.clone());
        routes[*b].recommendation = Some(recommendation);
    }
}

/// A route's place in [`Plan::routes`], compared in field order.
type RouteRank = (bool, bool, usize, usize);

/// Where a planned route sorts (docs/models/crafting-slots-spec.md, "Chaos
/// reroll"): (has a `reroll` step, essence-only with no essence step on
/// this item, number of classes named, load order).
///
/// A route that rerolls the item away comes last. A route whose only way
/// to add a target is an essence (it has `add-wanted` steps, each bound to
/// an essence) ranks after every route that adds targets its own way when
/// none of its planned steps binds an essence on this item. Both are read
/// from the blueprint's step goals and bindings and the planned steps'
/// `binding`, never from an id. Then fewer classes first, then load order.
fn route_rank(resolved: &Resolved, route: &Route, order: usize) -> RouteRank {
    let steps: Vec<&Step> = resolved
        .blueprint()
        .steps
        .iter()
        .map(|s| s.get_ref())
        .collect();
    let rerolls = steps.iter().any(|s| *s.goal.get_ref() == Goal::Reroll);
    let adds: Vec<&&Step> = steps
        .iter()
        .filter(|s| *s.goal.get_ref() == Goal::AddWanted)
        .collect();
    let essence_only = !adds.is_empty()
        && adds
            .iter()
            .all(|s| s.bind.as_ref().map(|b| *b.get_ref()) == Some(Binding::Essence));
    let no_essence_here = !route
        .steps
        .iter()
        .any(|s| s.binding == Some(Binding::Essence));
    (
        rerolls,
        essence_only && no_essence_here,
        route.classes.len(),
        order,
    )
}

/// The blueprint's classes; refused when they do not name the item's.
fn covered_classes(ctx: &Ctx, resolved: &Resolved) -> Result<Vec<String>, Rejection> {
    let classes: Vec<String> = resolved
        .blueprint()
        .classes
        .get_ref()
        .iter()
        .map(|c| c.get_ref().clone())
        .collect();
    if !classes.contains(&ctx.data.class) {
        return Err(Rejection::ClassNotCovered {
            class: ctx.data.class.clone(),
        });
    }
    Ok(classes)
}

/// The first `[[start]]` alternative the item meets, or what each one
/// failed.
fn start_met(ctx: &Ctx, resolved: &Resolved, st: &State) -> Result<usize, Vec<Vec<String>>> {
    let mut failed = Vec::new();
    for (i, s) in resolved.blueprint().starts.iter().enumerate() {
        let f = condition_failures(s.get_ref(), ctx, st);
        if f.is_empty() {
            return Ok(i);
        }
        failed.push(f);
    }
    Err(failed)
}

/// Plans one blueprint on the item.
pub(crate) fn route_for(ctx: &Ctx, resolved: &Resolved) -> Result<Route, Rejection> {
    let classes = covered_classes(ctx, resolved)?;
    let st = State::new(ctx.item, &ctx.targets);
    let start = start_met(ctx, resolved, &st).map_err(|failed| Rejection::NoStartFits { failed })?;
    route_after_start(ctx, resolved, classes, &st, start)
}

/// The rest of one blueprint from the item as it now is: [`route_for`]
/// with the `[[start]]` conditions skipped (docs/models/crafting-slots-spec.md,
/// "A better route while guiding"). A route in progress often no longer
/// meets its own start (after its fracture, a fracture-first route's
/// `fractured = false` fails). Every check about the item and the targets
/// stays: the class, the targets fitting their side, a fractured
/// non-target's slot for a reroll route, a desecrated-section target with
/// no step to place it, a weak Magic start. [`Route::start`] is the
/// alternative the item meets now, else 0.
pub(crate) fn remainder_for(ctx: &Ctx, resolved: &Resolved) -> Result<Route, Rejection> {
    let classes = covered_classes(ctx, resolved)?;
    let st = State::new(ctx.item, &ctx.targets);
    let start = start_met(ctx, resolved, &st).unwrap_or(0);
    route_after_start(ctx, resolved, classes, &st, start)
}

/// [`route_for`] after its start check, shared with [`remainder_for`].
fn route_after_start(
    ctx: &Ctx,
    resolved: &Resolved,
    classes: Vec<String>,
    st: &State,
    start: usize,
) -> Result<Route, Rejection> {
    let b = resolved.blueprint();
    let route = |steps, skipped, bindings| Route {
        blueprint: resolved.id().to_string(),
        name: b.name.get_ref().clone(),
        source: b.source.get_ref().clone(),
        notes: b.notes.as_ref().map(|n| n.get_ref().clone()),
        classes: classes.clone(),
        order: b.order(),
        start,
        steps,
        skipped,
        bindings,
        complete: true,
        fractured_slot: None,
        chance: RouteChance::unknown(LISTED_CHANCE),
        recommendation: None,
        catalysing: ctx.catalysing.filter(|_| b.order() == Order::State),
    };

    if b.order() == Order::State {
        // A side's targets alone must fit its Rare cap.
        if let Some(rare) = ch_data::item_affix_limits(ctx.item, &Rarity::Rare) {
            for side in SIDES {
                let targets = ctx.targets.iter().filter(|t| t.side == side).count();
                if targets > rare.on(side) {
                    return Err(Rejection::TargetsExceedSlots {
                        side: side_of(side),
                        targets,
                        slots: rare.on(side),
                    });
                }
            }
        }
        // A chaos reroll keeps a fractured non-target for good: it goes on
        // only while the targets still fit beside it.
        let rerolls = b
            .steps
            .iter()
            .any(|s| *s.get_ref().goal.get_ref() == Goal::Reroll);
        let fractured_slot = if rerolls {
            if let Some(why) = reroll::fractured_slot_problem(ctx, &st) {
                return Err(Rejection::FracturedSlotUsed { why });
            }
            reroll::fractured_slot(&st)
        } else {
            None
        };
        // Only a desecration places a desecrated-section target.
        let desecrates = b
            .steps
            .iter()
            .any(|s| *s.get_ref().goal.get_ref() == Goal::Desecrate);
        if let Some(t) = st
            .missing(ctx.targets.len())
            .into_iter()
            .find(|&t| ctx.targets[t].section == Some(Section::Desecrated))
        {
            if !desecrates {
                return Err(Rejection::DesecratedTargetUnplaced {
                    target: ctx.targets[t].mod_id.clone(),
                });
            }
        }
        let mut projection = state_order::project(ctx, &b.steps, &st)?;
        if let Some(weak) = weak_magic_start(ctx, &st, &projection.steps) {
            return Err(weak);
        }
        let chance = chance::route_chance(ctx, &b.steps, &st, rerolls, &mut projection.steps);
        return Ok(Route {
            complete: projection.complete,
            fractured_slot,
            chance,
            ..route(projection.steps, projection.skipped, projection.bindings)
        });
    }

    // Only a Bloodmark and the forge place a Bloodforged target, and a listed
    // blueprint has neither step.
    if let Some(t) = bloodforged::missing(ctx, st) {
        return Err(Rejection::BloodforgedTargetUnplaced {
            target: ctx.targets[t].mod_id.clone(),
        });
    }

    let mut bindings = BTreeMap::new();
    let mut steps = Vec::new();
    let mut skipped = Vec::new();
    for step in &b.steps {
        match pick_step(ctx, &st, step.get_ref(), &b.steps, &mut bindings) {
            StepPick::Skip(why) => skipped.push(Skipped {
                step: step.get_ref().id.get_ref().clone(),
                why,
            }),
            StepPick::Take(view) => steps.push(*view),
            StepPick::Reject(r) => return Err(r),
        }
    }

    // A desecrated-section target only desecration places: some desecrate
    // or reveal step must be bound to it, or take whatever remains.
    for t in st.missing(ctx.targets.len()) {
        let target = &ctx.targets[t];
        if target.section != Some(Section::Desecrated) {
            continue;
        }
        let bound = bindings.values().any(|m| *m == target.mod_id);
        let open = b.steps.iter().any(|s| {
            let s = s.get_ref();
            matches!(s.goal.get_ref(), Goal::Desecrate | Goal::Reveal)
                && !matches!(
                    s.bind.as_ref().map(|b| *b.get_ref()),
                    Some(Binding::Essence | Binding::Hardest)
                )
        });
        if !bound && !open {
            return Err(Rejection::DesecratedTargetUnplaced {
                target: target.mod_id.clone(),
            });
        }
    }
    if let Some(weak) = weak_magic_start(ctx, &st, &steps) {
        return Err(weak);
    }

    Ok(route(steps, skipped, bindings))
}

/// The `weak-magic-start` rejection (docs/models/crafting-slots-spec.md,
/// "Rejections"), checked last on a planned route: the item is Magic, its
/// prefix is a target at any tier, a step of the route makes it Rare (a
/// Regal Orb of any grade, or a Lesser, plain or Greater essence; only a
/// Magic item takes one), and the prefix's tier is worse than the second
/// best its modifier rolls on this base at the item's level. `None` when
/// any of these fails, or the prefix's tier is unknown.
fn weak_magic_start(ctx: &Ctx, st: &State, steps: &[StepView]) -> Option<Rejection> {
    if st.rarity != Some(BpRarity::Magic) {
        return None;
    }
    let upgrades = steps
        .iter()
        .filter_map(|s| s.action.as_ref())
        .any(|a| a.effect == Effect::Upgrade);
    if !upgrades {
        return None;
    }
    let prefix = st.mods.iter().find(|m| {
        m.side == Kind::Prefix && matches!(m.role, Role::Wanted(_) | Role::BelowFloor(_))
    })?;
    let modifier = prefix.mod_id.as_ref()?;
    let tier = prefix.tier?;
    let mut reachable: Vec<u32> = ctx
        .data
        .find_mod(modifier)?
        .tiers_on(ctx.variant)
        .iter()
        .filter(|t| t.ilvl <= ctx.item_level)
        .map(|t| t.tier)
        .collect();
    reachable.sort_unstable();
    reachable.dedup();
    let top: Vec<u32> = reachable.into_iter().take(2).collect();
    let second = *top.last()?;
    (tier > second).then(|| Rejection::WeakMagicStart {
        modifier: modifier.clone(),
        tier,
        item_level: ctx.item_level,
        top,
    })
}

/// What a step is on the item.
pub(crate) enum StepPick {
    Skip(String),
    Take(Box<StepView>),
    Reject(Rejection),
}

/// Resolves one step on the item: its binding (an `essence` or `hardest`
/// one is kept in `bindings`, so later items keep the same target), whether
/// it is skipped, its action and its odds.
pub(crate) fn pick_step(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    steps: &[Spanned<Step>],
    bindings: &mut BTreeMap<String, String>,
) -> StepPick {
    let id = step.id.get_ref().clone();
    let goal = *step.goal.get_ref();
    let binding = step.bind.as_ref().map(|b| *b.get_ref());
    let mut eligible = eligible_missing(ctx, st, goal);
    if binding == Some(Binding::Essence) {
        // An essence-only target (1.0.2) is its essence's to place: the
        // step that binds an essence may aim at it.
        eligible = essence_eligible(ctx, st);
    }
    let bound = bind(ctx, st, step, steps, binding, &eligible, bindings);
    if let (Err(why), Some(_)) = (&bound, &step.when) {
        return StepPick::Skip(format!("its binding did not resolve: {why}"));
    }
    let target = bound.as_ref().ok().copied().flatten();
    if let Some(why) = goal_met(ctx, st, step, goal, target, &eligible) {
        return StepPick::Skip(why);
    }
    if let Err(why) = bound {
        return StepPick::Reject(Rejection::CannotBind { step: id, why });
    }
    let action = if step.actions.is_empty() {
        None
    } else {
        let essence = (binding == Some(Binding::Essence))
            .then_some(target)
            .flatten();
        let side = target
            .map(|t| side_of(ctx.targets[t].side))
            .or_else(|| step.side.as_ref().map(|s| *s.get_ref()));
        let placeable = target.map_or_else(|| eligible.clone(), |t| vec![t]);
        let greater = greater_fits(ctx, st, goal, side.map(kind_of), &placeable);
        let waits = target.is_none() && waits_for_last_target(step, binding);
        let omen_side = match side {
            Some(s) => OmenSide::Known(s),
            None if waits => shared_side(ctx, &eligible),
            None => OmenSide::Unknown,
        };
        let lord = match target {
            Some(t) => LordOmen::of_target(ctx, t),
            None if waits => LordOmen::waiting(ctx, &eligible),
            None => LordOmen::Nothing,
        };
        match choose_action(ctx, st, step, omen_side, greater, &lord, essence) {
            Ok(a) => Some(a),
            Err(ActionProblem::AllBlocked) => {
                return StepPick::Reject(Rejection::EveryAlternativeBlocked { step: id })
            }
            Err(ActionProblem::NoneFits(reasons)) => {
                return StepPick::Reject(Rejection::NoAlternativeFits { step: id, reasons })
            }
        }
    };
    if let (Some(t), Some(Binding::Essence | Binding::Hardest)) = (target, binding) {
        bindings.insert(id.clone(), ctx.targets[t].mod_id.clone());
    }
    let aims: Vec<usize> = match target {
        Some(t) => vec![t],
        // A fracture's hit is a target already on the item.
        None if goal == Goal::Fracture => fracturable_targets(st),
        None => eligible,
    };
    let say = match goal {
        Goal::Manual => catalyst_step_words(ctx, st, &id, steps, bindings),
        _ => None,
    };
    let odds = action
        .as_ref()
        .and_then(|a| step_odds(ctx, st, goal, &aims, a));
    let mark_loss = action.as_ref().and_then(|a| mark_loss(ctx, st, a, target));
    StepPick::Take(Box::new(StepView {
        id,
        say: say.unwrap_or_else(|| step.say.get_ref().clone()),
        goal,
        side: step.side.as_ref().map(|s| *s.get_ref()),
        binding,
        target: target.map(|t| ctx.targets[t].mod_id.clone()),
        targets: aims
            .iter()
            .map(|&t| ctx.targets[t].mod_id.clone())
            .collect(),
        action,
        odds,
        instead_of_desecration: None,
        swap: None,
        hit: None,
        miss: None,
        placed: None,
        reach: None,
        outcomes: Vec::new(),
        risk: None,
        mark_loss,
        marking: None,
        forge: None,
        last_resort: None,
        awaits: Vec::new(),
        tries: None,
        expected_uses: BTreeMap::new(),
    }))
}

/// The words of the manual step `id` when it readies the item for a slam with
/// Omen of Catalysing Exaltation, the step right after it, and a catalyst
/// favours that slam's target ([`catalysing::manual_words`]). `None`
/// otherwise: the step then says what the blueprint wrote.
fn catalyst_step_words(
    ctx: &Ctx,
    st: &State,
    id: &str,
    steps: &[Spanned<Step>],
    bindings: &BTreeMap<String, String>,
) -> Option<String> {
    let at = steps.iter().position(|s| s.get_ref().id.get_ref() == id)?;
    let slam = steps.get(at + 1)?.get_ref();
    if !slam.actions.iter().any(|a| catalysing::is_slam(a.get_ref())) {
        return None;
    }
    let StepPick::Take(next) = pick_step(ctx, st, slam, steps, &mut bindings.clone()) else {
        return None;
    };
    let aims: Vec<usize> = next.targets.iter().filter_map(|m| ctx.target_index(m)).collect();
    let favour = catalysing::favour(ctx, st, next.action.as_ref()?, &aims)?;
    favour.ok().map(|c| catalysing::manual_words(&c))
}

/// The targets on the item a Fracturing Orb could fracture: present, not
/// fractured, not desecrated (revealed or not).
pub(crate) fn fracturable_targets(st: &State) -> Vec<usize> {
    st.mods
        .iter()
        .filter(|m| !m.fractured && !m.desecrated && !m.unrevealed)
        .filter_map(|m| match m.role {
            Role::Wanted(t) => Some(t),
            _ => None,
        })
        .collect()
}

/// The missing targets a step with this goal may place: every one but an
/// essence-only target (1.0.2, its essence's alone) for a desecrate or
/// reveal step, the `normal`-section ones otherwise.
fn eligible_missing(ctx: &Ctx, st: &State, goal: Goal) -> Vec<usize> {
    let desecration = matches!(goal, Goal::Desecrate | Goal::Reveal);
    st.missing(ctx.targets.len())
        .into_iter()
        .filter(|&t| match ctx.targets[t].section {
            Some(Section::Normal) => true,
            Some(Section::Desecrated) => desecration,
            Some(Section::Essence) | None => false,
        })
        .collect()
}

/// The missing targets an essence may place: the `normal`-section ones and
/// the essence-only ones (1.0.2), which only an essence adds.
fn essence_eligible(ctx: &Ctx, st: &State) -> Vec<usize> {
    st.missing(ctx.targets.len())
        .into_iter()
        .filter(|&t| matches!(ctx.targets[t].section, Some(Section::Normal | Section::Essence)))
        .collect()
}

/// The target a step's binding names: `Ok(None)` when it names none (no
/// binding, or `any-remaining`), `Err` when it cannot be made.
fn bind(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    steps: &[Spanned<Step>],
    binding: Option<Binding>,
    eligible: &[usize],
    bindings: &BTreeMap<String, String>,
) -> Result<Option<usize>, String> {
    let Some(binding) = binding else {
        return Ok(None);
    };
    let id = step.id.get_ref();
    if let Some(t) = bindings.get(id).and_then(|m| ctx.target_index(m)) {
        return Ok(Some(t));
    }
    let claimed: Vec<usize> = bindings
        .iter()
        .filter(|(s, _)| *s != id)
        .filter_map(|(_, m)| ctx.target_index(m))
        .collect();
    let free: Vec<usize> = eligible
        .iter()
        .copied()
        .filter(|t| !claimed.contains(t))
        .collect();
    let goal = *step.goal.get_ref();
    match binding {
        Binding::Essence => essence_binding(ctx, st, &step.actions, &free)
            .map(Some)
            .ok_or_else(|| match fracture::permanent_crafted(ctx, st) {
                Some(m) => format!(
                    "the item's crafted modifier, `{}`, is fractured: nothing removes it, and an \
                     item holds one",
                    m.shown()
                ),
                None => "no unblocked essence of the step adds a remaining target at its floor"
                    .to_string(),
            }),
        Binding::Hardest => {
            if goal == Goal::Reveal {
                // The modifier being revealed is the one the desecrate step
                // aimed at.
                let position = steps.iter().position(|s| s.get_ref().id.get_ref() == id);
                let earlier = steps[..position.unwrap_or(steps.len())]
                    .iter()
                    .rev()
                    .filter(|s| *s.get_ref().goal.get_ref() == Goal::Desecrate)
                    .find_map(|s| bindings.get(s.get_ref().id.get_ref()));
                if let Some(t) = earlier.and_then(|m| ctx.target_index(m)) {
                    return Ok(Some(t));
                }
            }
            if matches!(goal, Goal::Desecrate | Goal::Reveal) {
                if let Some(&t) = free
                    .iter()
                    .find(|&&t| ctx.targets[t].section == Some(Section::Desecrated))
                {
                    return Ok(Some(t));
                }
            }
            hardest(ctx, st, &free)
                .map(Some)
                .ok_or_else(|| "no target remains to bind".to_string())
        }
        Binding::AnyRemaining => {
            if eligible.is_empty() {
                Err("no target remains".to_string())
            } else {
                Ok(None)
            }
        }
        // One target left: that one; several: whichever comes, as
        // `any-remaining`.
        Binding::LastRemaining => match eligible {
            [only] => Ok(Some(*only)),
            [] => Err("no target remains".to_string()),
            _ => Ok(None),
        },
    }
}

/// The target with the lowest add odds; unknown odds count as hardest,
/// ties go to target order.
pub(crate) fn hardest(ctx: &Ctx, st: &State, candidates: &[usize]) -> Option<usize> {
    let mut best: Option<(usize, Option<f64>)> = None;
    for &t in candidates {
        let p = target_difficulty(ctx, st, t);
        let harder = match (&best, p) {
            (None, _) => true,
            (Some((_, Some(_))), None) => true,
            (Some((_, Some(b))), Some(a)) => a < *b,
            (Some((_, None)), _) => false,
        };
        if harder {
            best = Some((t, p));
        }
    }
    best.map(|(t, _)| t)
}

/// Whether a data-backed essence's grade fits the item's rarity: Lesser,
/// plain and Greater make a Magic item Rare; Perfect, the special ones,
/// alloys and liquid emotions work on a Rare one. `lenient` lets a Normal
/// item count as Magic (a start condition, before the blueprint's own
/// transmute).
pub(crate) fn essence_fits_rarity(effect: Effect, rarity: Option<BpRarity>, lenient: bool) -> bool {
    match effect {
        Effect::Upgrade => {
            rarity == Some(BpRarity::Magic) || (lenient && rarity == Some(BpRarity::Normal))
        }
        Effect::Swap => rarity == Some(BpRarity::Rare),
        _ => false,
    }
}

/// The tier at which one of `entries` adds target `t` on the item, at its
/// floor or better. An upgrading essence cannot add a modifier whose family
/// is already on the item.
pub(crate) fn essence_adds(
    ctx: &Ctx,
    st: &State,
    entries: &[crate::catalogue::DataEntry],
    effect: Effect,
    t: usize,
) -> Option<u32> {
    let target = &ctx.targets[t];
    // A desecrated target is no essence's; an essence-only one (1.0.2) is
    // only its essence's.
    if !matches!(target.section, Some(Section::Normal | Section::Essence)) {
        return None;
    }
    if effect == Effect::Upgrade
        && st
            .mods
            .iter()
            .any(|m| m.family.iter().any(|f| target.family.contains(f)))
    {
        return None;
    }
    entries.iter().find_map(|e| {
        let m = e.essence.matches.get(ctx.variant)?.as_ref()?;
        (m.mod_id == target.mod_id && m.tier <= target.floor).then_some(m.tier)
    })
}

/// The first target (in the actions' preference order) an unblocked
/// essence among `actions` adds at its floor; none with a crafted modifier
/// on the item that nothing removes.
fn essence_binding(
    ctx: &Ctx,
    st: &State,
    actions: &[Spanned<Action>],
    free: &[usize],
) -> Option<usize> {
    if fracture::permanent_crafted(ctx, st).is_some() {
        return None;
    }
    for action in actions {
        let action = action.get_ref();
        let id = action.currency.get_ref().as_str();
        let Some(Currency::DataBacked(shape)) = Currency::of(id) else {
            continue;
        };
        let omen_blocked = action
            .omens
            .iter()
            .any(|o| o.get_ref() != SIDE_OMEN && ctx.is_blocked(o.get_ref()));
        if ctx.is_blocked(id)
            || omen_blocked
            || !essence_fits_rarity(shape.effect, st.rarity, false)
        {
            continue;
        }
        let entries = data_entries(ctx.data, id);
        if let Some(&t) = free
            .iter()
            .find(|&&t| essence_adds(ctx, st, &entries, shape.effect, t).is_some())
        {
            return Some(t);
        }
    }
    None
}

/// Whether any unblocked essence or liquid emotion of the class adds a
/// remaining target at its floor: a start's `essence_binds`.
pub(crate) fn essence_binds_any(ctx: &Ctx, st: &State, lenient: bool) -> bool {
    if fracture::permanent_crafted(ctx, st).is_some() {
        return false;
    }
    let missing: Vec<usize> = essence_eligible(ctx, st);
    let all = ctx.data.essences.iter().chain(ctx.data.liquid.iter());
    for essence in all {
        let id = catalogue::id_from_name(&essence.name);
        if ctx.is_blocked(&id) {
            continue;
        }
        let Some(Currency::DataBacked(shape)) = Currency::of(&id) else {
            continue;
        };
        if !essence_fits_rarity(shape.effect, st.rarity, lenient) {
            continue;
        }
        let entry = [crate::catalogue::DataEntry { essence }];
        if missing
            .iter()
            .any(|&t| essence_adds(ctx, st, &entry, shape.effect, t).is_some())
        {
            return true;
        }
    }
    false
}

/// Why the step has nothing to do on this item, if it has not.
fn goal_met(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    goal: Goal,
    target: Option<usize>,
    eligible: &[usize],
) -> Option<String> {
    let side = step.side.as_ref().map(|s| kind_of(*s.get_ref()));
    let target_present = target.filter(|&t| st.present(t)).map(|t| {
        format!(
            "`{}` is already on the item at its floor",
            ctx.targets[t].mod_id
        )
    });
    let currencies: Vec<&str> = step
        .actions
        .iter()
        .map(|a| a.get_ref().currency.get_ref().as_str())
        .collect();
    if let Some(m) = fracture::already_placed(ctx, st, &currencies) {
        return Some(format!(
            "its modifier `{}` is already on the item",
            m.shown()
        ));
    }
    match goal {
        Goal::AddWanted => match target {
            Some(_) => target_present,
            None if eligible.is_empty() => Some("no target this step can add remains".to_string()),
            None => None,
        },
        // Skipped when no flux of the step can convert anything here.
        Goal::Convert => target_present.or_else(|| {
            let held: Vec<String> = currencies
                .iter()
                .filter_map(|c| flux::own_type_on(st, c))
                .collect();
            (!held.is_empty() && held.len() == currencies.len()).then(|| held.join("; "))
        }),
        Goal::Reveal => target_present,
        Goal::Desecrate => target_present.or_else(|| {
            st.has_unrevealed()
                .then(|| "an unrevealed desecrated modifier is already on the item".to_string())
        }),
        Goal::RemoveUnwanted => {
            let any = st
                .mods
                .iter()
                .any(|m| m.is_unwanted() && !m.fractured && side.is_none_or(|s| m.side == s));
            (!any).then(|| "no unwanted modifier to remove".to_string())
        }
        Goal::RemoveDesecrated => {
            (!st.has_desecrated()).then(|| "no desecrated modifier".to_string())
        }
        Goal::Fracture => {
            // Another fractured modifier leaves the orb nothing to do, which
            // is no fracture of a target: the orb does not fit (`orb_unfit`).
            let fractured = |wanted: bool| {
                st.mods
                    .iter()
                    .any(|m| m.fractured && matches!(m.role, Role::Wanted(_)) == wanted)
            };
            if fractured(true) {
                Some("a fractured modifier is already on the item".to_string())
            } else if fractured(false) {
                None
            } else if fracturable_targets(st).is_empty() {
                Some("no target is on the item to fracture".to_string())
            } else {
                None
            }
        }
        Goal::Fill => {
            let free = [Kind::Prefix, Kind::Suffix]
                .into_iter()
                .filter(|k| side.is_none_or(|s| s == *k))
                .any(|k| st.free(k) > 0);
            (!free).then(|| "no free slot".to_string())
        }
        Goal::Manual => None,
        // State order only: `ch-blueprint` refuses each in a listed
        // blueprint.
        Goal::RemoveDown | Goal::Reroll | Goal::Mark | Goal::LastResort | Goal::Forge => Some(format!(
            "a listed route has no rule for a `{}` step",
            goal.name()
        )),
    }
}

enum ActionProblem {
    AllBlocked,
    NoneFits(Vec<String>),
}

pub(crate) enum AltProblem {
    Blocked,
    Unfit(String),
}

/// Whether `greater-omen` resolves to Omen of Greater Exaltation
/// (docs/models/crafting-slots-spec.md, "`greater-omen`"): the step's side
/// (the item, with none) has two free slots, the step can use two (a fill
/// always; an add when two of `placeable` are on that side), and the omen
/// is not blocked.
pub(crate) fn greater_fits(
    ctx: &Ctx,
    st: &State,
    goal: Goal,
    side: Option<Kind>,
    placeable: &[usize],
) -> bool {
    if ctx.is_blocked(GREATER_EXALTATION) {
        return false;
    }
    let free = match side {
        Some(s) => st.free(s),
        None => st.free(Kind::Prefix) + st.free(Kind::Suffix),
    };
    if free < 2 {
        return false;
    }
    match goal {
        Goal::Fill => true,
        Goal::AddWanted => {
            placeable
                .iter()
                .filter(|&&t| side.is_none_or(|s| ctx.targets[t].side == s))
                .count()
                >= 2
        }
        _ => false,
    }
}

/// The side a `side-omen` resolves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OmenSide {
    /// The bound target's, the step's `side`, or the side every target it
    /// may place shares.
    Known(Side),
    /// The last target's, not known yet: the targets it may place lie on
    /// both sides.
    WaitsForLastTarget,
    /// None: `side-omen` does not fit.
    Unknown,
}

/// A step whose `side-omen` may take its side from the targets it may
/// place while its binding names none: `when = "bound"` and
/// `bind = "last-remaining"`, no `side` (the whittle's desecration). The
/// guide picks such a step again once one target is left, and its omen is
/// then that target's. A `last-remaining` step without `when` (the rescue,
/// which requires one target missing) keeps an unbound `side-omen` unfit.
fn waits_for_last_target(step: &Step, binding: Option<Binding>) -> bool {
    binding == Some(Binding::LastRemaining)
        && step.when.as_ref().map(|w| *w.get_ref()) == Some(When::Bound)
        && step.side.is_none()
}

/// The side every target in `eligible` shares, or, with targets on both
/// sides, the last one's to come.
fn shared_side(ctx: &Ctx, eligible: &[usize]) -> OmenSide {
    let mut sides = eligible.iter().map(|&t| ctx.targets[t].side);
    match sides.next() {
        Some(first) if sides.all(|k| k == first) => OmenSide::Known(side_of(first)),
        Some(_) => OmenSide::WaitsForLastTarget,
        None => OmenSide::Unknown,
    }
}

/// What `lord-omen` resolves to on a step
/// (docs/models/crafting-slots-spec.md, "`lord-omen`").
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LordOmen {
    /// Nothing: no omen, no fallback line.
    Nothing,
    /// The bound target's lord omen.
    Omen(&'static Entry),
    /// The last target's, not known yet: each remaining target that would
    /// take one, with its omen.
    Waits(Vec<WaitingLordOmen>),
}

impl LordOmen {
    /// For a desecration bound to target `t`: its lord's omen when `t` is
    /// from the desecrated pool and every tier of it on the item's variant
    /// names that one lord, the class is a lord class and the omen is not
    /// blocked; nothing otherwise.
    pub(crate) fn of_target(ctx: &Ctx, t: usize) -> Self {
        lord_omen_of(ctx, t).map_or(Self::Nothing, Self::Omen)
    }

    /// For a desecration waiting for the last of `eligible`: what each
    /// would take. Nothing when none would take one.
    fn waiting(ctx: &Ctx, eligible: &[usize]) -> Self {
        let each: Vec<WaitingLordOmen> = eligible
            .iter()
            .filter_map(|&t| {
                lord_omen_of(ctx, t).map(|e| WaitingLordOmen {
                    target: ctx.targets[t].mod_id.clone(),
                    omen: e.id.to_string(),
                    name: e.name.to_string(),
                })
            })
            .collect();
        if each.is_empty() {
            Self::Nothing
        } else {
            Self::Waits(each)
        }
    }
}

/// The lord omen a desecration bound to target `t` takes, or `None`.
fn lord_omen_of(ctx: &Ctx, t: usize) -> Option<&'static Entry> {
    let target = &ctx.targets[t];
    if target.section != Some(Section::Desecrated) || !LORD_CLASSES.contains(&ctx.data.class.as_str()) {
        return None;
    }
    let tiers = ctx.data.mod_tiers(&target.mod_id, ctx.variant)?;
    let omen = single_lord(tiers.iter().map(|tier| tier.name.as_str()))?;
    catalogue::entry(omen).filter(|e| !ctx.is_blocked(e.id))
}

/// The omen of the one lord every name names (`Ulaman's`, `of Ulaman`), or
/// `None` when a name names no lord, two names name different lords, or
/// there is no name.
fn single_lord<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'static str> {
    let mut lord = None;
    for name in names {
        let omen = tier_lord(name)?;
        if lord.is_some_and(|l| l != omen) {
            return None;
        }
        lord = Some(omen);
    }
    lord
}

/// The lord omen a desecrated tier's name names: its last word, without a
/// possessive `'s`, is the lord.
fn tier_lord(name: &str) -> Option<&'static str> {
    let word = name.split_whitespace().last()?;
    let word = word
        .strip_suffix("'s")
        .or_else(|| word.strip_suffix("\u{2019}s"))
        .unwrap_or(word);
    LORD_OMENS
        .iter()
        .find(|(lord, _)| *lord == word)
        .map(|(_, omen)| *omen)
}

/// The first alternative none of whose ids (placeholders resolved) is
/// blocked and that fits the item.
fn choose_action(
    ctx: &Ctx,
    st: &State,
    step: &Step,
    side: OmenSide,
    greater: bool,
    lord: &LordOmen,
    essence_for: Option<usize>,
) -> Result<ChosenAction, ActionProblem> {
    let mut blocked = 0;
    let mut reasons = Vec::new();
    for (i, action) in step.actions.iter().enumerate() {
        match alternative_on(
            ctx,
            st,
            i,
            action.get_ref(),
            side,
            greater,
            lord,
            essence_for,
        ) {
            Ok(chosen) => return Ok(chosen),
            Err(AltProblem::Blocked) => blocked += 1,
            Err(AltProblem::Unfit(why)) => reasons.push(why),
        }
    }
    if blocked == step.actions.len() {
        Err(ActionProblem::AllBlocked)
    } else {
        Err(ActionProblem::NoneFits(reasons))
    }
}

/// One alternative with its placeholders resolved: `side-omen` to the
/// currency's omen for `side` (the bound target's, or the step's), and
/// `greater-omen` to Omen of Greater Exaltation when `greater` says it
/// fits, else to nothing, and `lord-omen` to `lord`. A side Exaltation
/// omen the exalt lands without is left out first
/// ([`ChosenAction::omens_left_out`]). `Blocked` when an id it uses is
/// blocked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn try_alternative(
    ctx: &Ctx,
    st: &State,
    alternative: usize,
    action: &Action,
    side: Option<Side>,
    greater: bool,
    lord: &LordOmen,
    essence_for: Option<usize>,
) -> Result<ChosenAction, AltProblem> {
    let side = side.map_or(OmenSide::Unknown, OmenSide::Known);
    alternative_on(
        ctx,
        st,
        alternative,
        action,
        side,
        greater,
        lord,
        essence_for,
    )
}

/// Why the `desecrate` placeholder resolves to no bone on the item.
pub(crate) enum BoneMiss {
    /// No bone desecrates the item's class.
    NoGroup,
    /// None of the group's bones fits the item's level.
    NoneFits,
    /// Every bone that fits is blocked.
    Blocked,
}

/// The bone the `desecrate` placeholder resolves to on the item: the first
/// of its group's bones in [`bones_for`]'s order (Preserved, Ancient,
/// Gnawed) that the player has not blocked. A desecration takes it, and a
/// reveal's estimate assumes it (docs/models/crafting-slots-spec.md,
/// "Reveal odds", **Which bone.**): one resolver, so the two never name
/// different bones.
pub(crate) fn desecration_bone(ctx: &Ctx) -> Result<&'static Entry, BoneMiss> {
    let group = ItemGroup::of_class(ctx.data.class.as_str()).ok_or(BoneMiss::NoGroup)?;
    let bones = bones_for(group, ctx.item_level);
    if bones.is_empty() {
        return Err(BoneMiss::NoneFits);
    }
    bones
        .into_iter()
        .find(|b| !ctx.is_blocked(b.id))
        .ok_or(BoneMiss::Blocked)
}

/// [`try_alternative`] with `side-omen`'s side as [`OmenSide`]: when it
/// waits for the last target, the alternative is taken with no omen id for
/// it and `side_omen_waits` set, and is blocked when either of the
/// currency's two side omens is. A lord omen never blocks an alternative:
/// a blocked one resolves to nothing ([`LordOmen`]).
#[allow(clippy::too_many_arguments)]
fn alternative_on(
    ctx: &Ctx,
    st: &State,
    alternative: usize,
    action: &Action,
    side: OmenSide,
    greater: bool,
    lord: &LordOmen,
    essence_for: Option<usize>,
) -> Result<ChosenAction, AltProblem> {
    let written = action.currency.get_ref().as_str();
    let Some(currency) = Currency::of(written) else {
        return Err(AltProblem::Unfit(format!("`{written}` is not a currency")));
    };
    let class = ctx.data.class.as_str();
    let (uses, name, effect, mml, data_backed, removes) = match currency {
        Currency::Static(e) => {
            if ctx.is_blocked(e.id) {
                return Err(AltProblem::Blocked);
            }
            if essence_for.is_some() {
                return Err(AltProblem::Unfit(format!("`{written}` is not an essence")));
            }
            if !e.fits_class(class) {
                return Err(AltProblem::Unfit(format!(
                    "`{written}` is not used on {class}"
                )));
            }
            if e.max_item_level.is_some_and(|max| ctx.item_level > max) {
                return Err(AltProblem::Unfit(format!(
                    "`{written}` is for item level {} or lower",
                    e.max_item_level.unwrap_or_default()
                )));
            }
            // A jewel's modifiers have one level each: a Minimum Modifier
            // Level only adds cost, so the next alternative (the plain orb)
            // is taken.
            if e.min_modifier_level.is_some() && class == JEWELS {
                return Err(AltProblem::Unfit(format!(
                    "`{written}` has a minimum modifier level, which only adds cost on a jewel"
                )));
            }
            let unfit = match e.effect {
                Effect::Fracture => fracture::orb_unfit(st),
                Effect::Convert => flux::own_type_on(st, e.id),
                _ => None,
            };
            if let Some(why) = unfit {
                return Err(AltProblem::Unfit(why));
            }
            (
                e.id.to_string(),
                e.name.to_string(),
                e.effect,
                e.min_modifier_level,
                false,
                false,
            )
        }
        Currency::DataBacked(shape) => {
            if ctx.is_blocked(written) {
                return Err(AltProblem::Blocked);
            }
            let entries = data_entries(ctx.data, written);
            let Some(first) = entries.first() else {
                return Err(AltProblem::Unfit(format!("no `{written}` for {class}")));
            };
            if let Some(m) = fracture::permanent_crafted(ctx, st) {
                return Err(AltProblem::Unfit(format!(
                    "`{written}` adds a crafted modifier, and the item's one, `{}`, is fractured: \
                     nothing removes it",
                    m.shown()
                )));
            }
            if let Some(why) = fracture::no_room_beside(ctx, written) {
                return Err(AltProblem::Unfit(why));
            }
            if let Some(t) = essence_for {
                if !essence_fits_rarity(shape.effect, st.rarity, false)
                    || essence_adds(ctx, st, &entries, shape.effect, t).is_none()
                {
                    return Err(AltProblem::Unfit(format!(
                        "`{written}` does not add `{}` at its floor here",
                        ctx.targets[t].mod_id
                    )));
                }
            }
            let removes = shape.effect == Effect::Swap
                || entries.iter().any(|e| e.essence.removes == Some(true));
            (
                written.to_string(),
                first.essence.name.clone(),
                shape.effect,
                None,
                true,
                removes,
            )
        }
        Currency::Desecrate => {
            let bone = match desecration_bone(ctx) {
                Ok(bone) => bone,
                Err(BoneMiss::NoGroup) => {
                    return Err(AltProblem::Unfit(format!("no bone desecrates {class}")))
                }
                Err(BoneMiss::NoneFits) => {
                    return Err(AltProblem::Unfit(format!(
                        "no bone fits {class} at this item level"
                    )))
                }
                Err(BoneMiss::Blocked) => return Err(AltProblem::Blocked),
            };
            (
                bone.id.to_string(),
                bone.name.to_string(),
                Effect::Desecrate,
                bone.min_modifier_level,
                false,
                false,
            )
        }
        Currency::Reveal => (
            catalogue::REVEAL.to_string(),
            "Reveal at the Well of Souls".to_string(),
            Effect::Reveal,
            None,
            false,
            false,
        ),
        // Resolved for the modifier a mark step marks, and for the bench,
        // in state order alone (`crate::marks`).
        Currency::Mark | Currency::Forge => {
            return Err(AltProblem::Unfit(format!(
                "`{written}` is for a `mark` or `forge` step"
            )))
        }
        // A safe swap: the swap currency of the first missing target one
        // aims at, taken as that currency bound to that target
        // (docs/models/crafting-slots-spec.md, "Safe swaps"), with the omens
        // the alternative names: `side-omen` is then that currency's
        // Crystallisation omen, which a liquid emotion has none of.
        Currency::Swap => {
            let Some((t, id)) = reroll::swap_aim(ctx, st) else {
                return Err(AltProblem::Unfit(
                    "no missing target is added by a swap currency that aims at it and is not \
                     blocked"
                        .to_string(),
                ));
            };
            let resolved = Action {
                currency: Spanned::new(action.currency.span(), id),
                omens: action.omens.clone(),
            };
            return alternative_on(
                ctx,
                st,
                alternative,
                &resolved,
                side,
                greater,
                lord,
                Some(t),
            );
        }
    };

    let mut omens = Vec::new();
    let mut omen_names = Vec::new();
    let mut omen_side = None;
    let mut side_omen_waits = false;
    let mut lord_omens_waiting = Vec::new();
    let mut omens_left_out = Vec::new();
    let side_omen = |s: Side| {
        currency.side_omen(s).ok_or_else(|| {
            AltProblem::Unfit(format!("`{written}` has no {} omen", side_word(kind_of(s))))
        })
    };
    for omen in &action.omens {
        let id = omen.get_ref().as_str();
        if id == GREATER_OMEN && !greater {
            continue;
        }
        if id == LORD_OMEN {
            match lord {
                LordOmen::Omen(entry) => {
                    omens.push(entry.id.to_string());
                    omen_names.push(entry.name.to_string());
                }
                LordOmen::Waits(each) => lord_omens_waiting = each.clone(),
                LordOmen::Nothing => {}
            }
            continue;
        }
        let entry = if id == GREATER_OMEN {
            catalogue::entry(GREATER_EXALTATION)
                .ok_or_else(|| AltProblem::Unfit(format!("unknown omen `{GREATER_EXALTATION}`")))?
        } else if id == SIDE_OMEN {
            match side {
                OmenSide::Known(s) => side_omen(s)?,
                OmenSide::WaitsForLastTarget => {
                    // Either side's omen may be the one used.
                    let both = [side_omen(Side::Prefix)?, side_omen(Side::Suffix)?];
                    if both.iter().any(|e| ctx.is_blocked(e.id)) {
                        return Err(AltProblem::Blocked);
                    }
                    side_omen_waits = true;
                    continue;
                }
                OmenSide::Unknown => {
                    return Err(AltProblem::Unfit(
                        "`side-omen` with no bound target or side".to_string(),
                    ))
                }
            }
        } else {
            catalogue::entry(id).ok_or_else(|| AltProblem::Unfit(format!("unknown omen `{id}`")))?
        };
        if lands_there_anyway(st, currency, entry) {
            omens_left_out.push(entry.id.to_string());
            continue;
        }
        if ctx.is_blocked(entry.id) {
            return Err(AltProblem::Blocked);
        }
        if let Some(s) = entry.omen.and_then(|o| o.side) {
            omen_side = Some(s);
        }
        omens.push(entry.id.to_string());
        omen_names.push(entry.name.to_string());
    }

    // A swap currency: its conflict value, the one-crafted limit and its
    // removal's side decide whether it can be used here (the spec's "Swap
    // currency and modifier conflicts"), in listed and in state order.
    if data_backed && effect == Effect::Swap {
        let side = omen_side.map(kind_of);
        if let Some(why) = conflict::swap_unfit(ctx, st, written, essence_for, side) {
            return Err(AltProblem::Unfit(why));
        }
    }

    Ok(ChosenAction {
        alternative,
        currency: written.to_string(),
        uses,
        name,
        omens,
        omen_names,
        effect,
        side: omen_side,
        min_modifier_level: mml,
        data_backed,
        removes,
        side_omen_waits,
        lord_omens_waiting,
        omens_left_out,
        catalyst: None,
    })
}

/// Whether `omen`, on `currency`, is a side Exaltation omen on an Exalted
/// Orb of any grade whose side has a free slot on `st` while the other side
/// has none: the exalt lands on that side without it, so it is left out
/// (docs/models/crafting-slots-spec.md, "A side Exaltation omen with the
/// other side full"; `open-side-landing`). An omen naming the full side is
/// kept: the exalt then has nowhere to land and does not fit.
fn lands_there_anyway(st: &State, currency: Currency, omen: &Entry) -> bool {
    let Currency::Static(orb) = currency else {
        return false;
    };
    let Some(side) = omen
        .omen
        .filter(|o| o.change == OmenChange::Side)
        .and_then(|o| o.side)
    else {
        return false;
    };
    let side = kind_of(side);
    EXALTED_ORBS.contains(&orb.id) && st.free(side) > 0 && st.free(side.other()) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lord_is_read_from_every_tier_name() {
        assert_eq!(single_lord(["Ulaman's"]), Some("omen-of-the-sovereign"));
        assert_eq!(
            single_lord(["of Amanamu", "Amanamu's"]),
            Some("omen-of-the-liege")
        );
        assert_eq!(single_lord(["of Kurgal"]), Some("omen-of-the-blackblooded"));
        // Two lords (the Belt's flask charges prefix), no lord (a jewel's
        // `Lightless`, the Abyss mark's `of the Abyss`), no tier: nothing.
        assert_eq!(single_lord(["Ulaman's", "Kurgal's"]), None);
        assert_eq!(single_lord(["Lightless"]), None);
        assert_eq!(single_lord(["of the Abyss"]), None);
        assert_eq!(single_lord(["Ulaman's", "Lightless"]), None);
        assert_eq!(single_lord(std::iter::empty::<&str>()), None);
        // A lord's name inside another word is not that lord.
        assert_eq!(single_lord(["Ulamanic"]), None);
    }

    /// The shipped data gives every desecrated modifier of a lord class one
    /// lord, so none there loses its omen without a word. Sceptres have no
    /// desecrated modifier in the data; the classes the game's patch 1.0.1
    /// added to the list have each lord's. A Belt's modifier of two lords is
    /// the control.
    #[test]
    fn every_desecrated_modifier_of_a_lord_class_names_one_lord() {
        let lords = |class: &str| -> Vec<(String, Option<&'static str>)> {
            let data = ch_data::class_data_by_name(class).unwrap_or_else(|| panic!("{class}"));
            let mods = data.mods.iter().filter(|m| m.section == Section::Desecrated);
            mods.flat_map(|m| {
                m.tiers.values().map(|tiers| {
                    let names = tiers.iter().map(|tier| tier.name.as_str());
                    (m.id.clone(), single_lord(names))
                })
            })
            .collect()
        };
        for class in LORD_CLASSES {
            let none: Vec<_> = lords(class).into_iter().filter(|(_, l)| l.is_none()).collect();
            assert!(none.is_empty(), "{class}: {none:?}");
        }
        for class in ["One Hand Swords", "Two Hand Swords", "Daggers", "Traps"] {
            let found = lords(class);
            for (lord, omen) in LORD_OMENS {
                assert!(found.iter().any(|(_, l)| l == &Some(*omen)), "{class}: no {lord}");
            }
        }
        assert!(lords("Belts").iter().any(|(_, l)| l.is_none()));
    }
}
