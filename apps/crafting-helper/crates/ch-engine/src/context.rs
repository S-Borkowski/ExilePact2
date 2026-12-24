//! The item as the engine sees it: the refusals checked up front, the
//! targets with their floors, and each explicit modifier joined to the data
//! and marked wanted, below its floor, unwanted or unrevealed.

use std::fmt;

use ch_blueprint::catalogue::{entry, forgemark_currencies, id_from_name, ConflictValue, MarkKind};
use ch_blueprint::{Condition, Rarity as BpRarity, Side};
use ch_data::{AffixLimits, ClassData, Join, Kind, Section, VariantUnknown};
use ch_item::{Forgemark, Form, Item, Modifier, Rarity};
use serde::{Deserialize, Serialize};

use crate::bloodforged::{self, Other};
use crate::catalysing::ExaltGrade;
use crate::slots::Slots;

/// The fact an essence-only target's limit of one rests on.
const ONE_CRAFTED: &str = "one-crafted-one-desecrated, documented";

/// A modifier the player wants: a data modifier id and the worst tier that
/// still counts (1 is the best). No floor means the best tier the item's
/// level reaches, unless `flexible` is set.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Target {
    pub mod_id: String,
    #[serde(default)]
    pub floor: Option<u32>,
    /// "As high as possible": with no floor, the floor in force is the best
    /// tier a usable guaranteed currency (essence, alloy, liquid emotion)
    /// adds, never better than the best tier the item reaches
    /// ([`flexible_floor`]). Ignored with a floor, and on a desecrated
    /// modifier. The app sets it on every floor-less target it receives;
    /// the engine's tests and the slot model leave it off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flexible: bool,
}

impl Target {
    pub fn new(mod_id: impl Into<String>, floor: Option<u32>) -> Target {
        Target {
            mod_id: mod_id.into(),
            floor,
            flexible: false,
        }
    }

    /// A floor-less target with the flexible floor: "As high as possible".
    pub fn flexible(mod_id: impl Into<String>) -> Target {
        Target {
            mod_id: mod_id.into(),
            floor: None,
            flexible: true,
        }
    }
}

/// The flexible floor of a normal-section modifier: `max(best, t)`, `t`
/// the best tier any usable guaranteed currency of the class adds to it on
/// this variant, or `best` when none does. Usable means what
/// [`Engine::relax`](crate::Engine::relax) counts: an essence, Perfect
/// essence, alloy or liquid emotion whose match on the variant is this
/// modifier, that is not blocked and whose item level fits.
pub fn flexible_floor(
    data: &ClassData,
    variant: &str,
    item_level: u32,
    mod_id: &str,
    best: u32,
    blocked: &[String],
) -> u32 {
    let guaranteed = data
        .essences
        .iter()
        .chain(data.liquid.iter())
        .filter(|e| e.ilvl <= item_level)
        .filter_map(|e| match e.matches.get(variant) {
            Some(Some(m)) if m.mod_id == mod_id => Some((e, m.tier)),
            _ => None,
        })
        .filter(|(e, _)| !blocked.contains(&id_from_name(&e.name)))
        .map(|(_, tier)| tier)
        .min();
    guaranteed.map_or(best, |tier| tier.max(best))
}

/// A target checked against the item, with its floor applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetInfo {
    pub mod_id: String,
    /// The floor in force: the one asked for, or the best reachable tier; 0
    /// on a Bloodforged modifier, which has no tiers.
    pub floor: u32,
    /// The best tier the item's level reaches on its variant; 0 on a
    /// Bloodforged modifier.
    pub best_tier: u32,
    /// The floor in force is the flexible one ([`Target::flexible`] on a
    /// floor-less normal-section target): `floor` may then be worse than
    /// `best_tier`, lowered to what a guaranteed currency adds.
    pub flexible: bool,
    /// The section of the class's modifiers it is in: `desecrated`, only
    /// desecration can place it. `None`: a Bloodforged modifier, which is in
    /// none of them, and only a Bloodmark and the forge place it
    /// (docs/models/crafting-slots-spec.md, "A Bloodforged target").
    pub section: Option<Section>,
    pub side: Kind,
    pub family: Vec<String>,
    pub lines: Vec<String>,
}

impl TargetInfo {
    /// A Bloodforged modifier: a forged Bloodmark, never an add, a
    /// desecration, an essence or a swap.
    pub fn is_bloodforged(&self) -> bool {
        self.section.is_none()
    }

    /// A target of the class's ordinary pool.
    pub(crate) fn is_normal(&self) -> bool {
        self.section == Some(Section::Normal)
    }
}

/// Why the engine will not plan for an item at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "refusal", rename_all = "kebab-case")]
pub enum Refusal {
    /// Not one of the 28 classes of the data.
    ClassOutOfScope {
        class: String,
    },
    /// No base type, or one the data does not have.
    VariantUnknown {
        why: VariantUnknown,
    },
    Corrupted,
    Mirrored,
    Unidentified,
    /// Modifier lines without headers: no tiers to read.
    ShortForm,
    /// It holds a mark in a wording the item reader does not know
    /// (`ch_item::Item::unknown_marks`): what it is, is not guessed.
    UnknownMark {
        /// The mark's line as copied; the first, when there are more.
        line: String,
    },
    /// Not Normal, Magic or Rare.
    Rarity {
        rarity: String,
    },
    NoItemLevel,
    NoTargets,
    /// A target the item cannot roll, or cannot roll at its floor.
    TargetNotValid {
        mod_id: String,
        why: String,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::ClassOutOfScope { class } => {
                write!(f, "{class} is not a class the helper crafts")
            }
            Refusal::VariantUnknown { why } => write!(f, "the item's base is unknown: {why:?}"),
            Refusal::Corrupted => f.write_str("the item is corrupted"),
            Refusal::Mirrored => f.write_str("the item is mirrored"),
            Refusal::Unidentified => f.write_str("the item is unidentified"),
            Refusal::ShortForm => f.write_str("the item text has no modifier headers, so no tiers"),
            Refusal::UnknownMark { line } => write!(
                f,
                "the item holds what looks like a Forgemark or Bloodmark in a wording the helper \
                 does not know: `{line}`"
            ),
            Refusal::Rarity { rarity } => write!(f, "a {rarity} item cannot be crafted"),
            Refusal::NoItemLevel => f.write_str("the item text gives no item level"),
            Refusal::NoTargets => f.write_str("no target modifier was given"),
            Refusal::TargetNotValid { mod_id, why } => write!(f, "target `{mod_id}`: {why}"),
        }
    }
}

/// The refusal of an item with a mark in an unknown wording.
pub(crate) fn unknown_mark(item: &Item) -> Option<Refusal> {
    let line = item.unknown_marks().next()?.to_string();
    Some(Refusal::UnknownMark { line })
}

/// The blueprint's word for an item's rarity, for Normal, Magic and Rare.
pub(crate) fn bp_rarity(rarity: &Rarity) -> Option<BpRarity> {
    match rarity {
        Rarity::Normal => Some(BpRarity::Normal),
        Rarity::Magic => Some(BpRarity::Magic),
        Rarity::Rare => Some(BpRarity::Rare),
        _ => None,
    }
}

pub(crate) fn item_rarity(rarity: BpRarity) -> Rarity {
    match rarity {
        BpRarity::Normal => Rarity::Normal,
        BpRarity::Magic => Rarity::Magic,
        BpRarity::Rare => Rarity::Rare,
    }
}

pub(crate) fn rarity_name(rarity: &Rarity) -> String {
    match rarity {
        Rarity::Other(text) if text.is_empty() => "rarity-less".to_string(),
        Rarity::Other(text) => text.clone(),
        other => format!("{other:?}"),
    }
}

pub(crate) fn kind_of(side: Side) -> Kind {
    match side {
        Side::Prefix => Kind::Prefix,
        Side::Suffix => Kind::Suffix,
    }
}

pub(crate) fn side_of(kind: Kind) -> Side {
    match kind {
        Kind::Prefix => Side::Prefix,
        Kind::Suffix => Side::Suffix,
    }
}

pub(crate) fn side_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Prefix => "prefix",
        Kind::Suffix => "suffix",
    }
}

/// What the player turned on for one craft
/// (docs/models/crafting-slots-spec.md, "Marks as recovery" and "The
/// last-resort mark"), and what its prices chose; all off by default, none
/// changing another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Switches {
    /// A missed desecrated or crafted modifier may become a Forgemark or
    /// Bloodmark, to free its place.
    pub marks: bool,
    /// A modifier no safe way is left to remove may become a Forgemark, for
    /// the forge to turn into a missing target or not.
    pub last_resort: bool,
    /// The orb the route's slams take catalysts with (the same spec,
    /// "Catalysing Exaltation in state order"); `None` is off. Not the
    /// player's to set: [`crate::Engine::plan_priced`] chooses it.
    pub catalysing: Option<ExaltGrade>,
}

/// An item that passed the refusals, its class data and its targets.
#[derive(Clone)]
pub(crate) struct Ctx<'a> {
    pub item: &'a Item,
    pub data: &'static ClassData,
    pub variant: &'static str,
    pub item_level: u32,
    pub targets: Vec<TargetInfo>,
    pub blocked: &'a [String],
    /// The swap currencies' conflict values a test handed the engine;
    /// empty, the shipped ones (`ch_blueprint::catalogue::conflict_value`).
    pub conflicts: &'static [ConflictValue],
    /// The craft's marks switch (docs/models/crafting-slots-spec.md, "Marks
    /// as recovery"): off, no step leaves a Forgemark or Bloodmark. The
    /// forge step does not read it.
    pub marks: bool,
    /// The craft's last-resort switch (the same spec, "The last-resort
    /// mark"): off, no last-resort mark is left and no target is awaited.
    pub last_resort: bool,
    /// The craft's Catalysing switch ([`Switches::catalysing`]): off, no
    /// state-ordered step takes a slam with that omen.
    pub catalysing: Option<ExaltGrade>,
}

impl<'a> Ctx<'a> {
    /// The same context with the craft's switches as given; [`Ctx::new`] has
    /// all of them off.
    pub fn with(self, switches: Switches) -> Ctx<'a> {
        Ctx {
            marks: switches.marks,
            last_resort: switches.last_resort,
            catalysing: switches.catalysing,
            ..self
        }
    }

    /// Checks the refusals, in the order: class, variant, corrupted,
    /// mirrored, unidentified, short form, unknown mark, rarity, item level,
    /// targets.
    pub fn new(
        item: &'a Item,
        targets: &[Target],
        blocked: &'a [String],
        conflicts: &'static [ConflictValue],
    ) -> Result<Ctx<'a>, Refusal> {
        let (data, variant) = ch_data::variant_of(item).map_err(|why| match why {
            VariantUnknown::ClassOutOfScope { class } => Refusal::ClassOutOfScope { class },
            why => Refusal::VariantUnknown { why },
        })?;
        if item.corrupted {
            return Err(Refusal::Corrupted);
        }
        if item.mirrored {
            return Err(Refusal::Mirrored);
        }
        if item.unidentified {
            return Err(Refusal::Unidentified);
        }
        if item.form == Form::Short {
            return Err(Refusal::ShortForm);
        }
        if let Some(refusal) = unknown_mark(item) {
            return Err(refusal);
        }
        if bp_rarity(&item.rarity).is_none() {
            return Err(Refusal::Rarity {
                rarity: rarity_name(&item.rarity),
            });
        }
        let item_level = item
            .item_level
            .as_ref()
            .map(|l| l.value)
            .ok_or(Refusal::NoItemLevel)?;
        if targets.is_empty() {
            return Err(Refusal::NoTargets);
        }

        let mut infos: Vec<TargetInfo> = Vec::new();
        for t in targets {
            let invalid = |why: String| Refusal::TargetNotValid {
                mod_id: t.mod_id.clone(),
                why,
            };
            let Some(m) = data.find_mod(&t.mod_id) else {
                let info = bloodforged_info(data, variant, item_level, &t.mod_id, &infos);
                infos.push(info.map_err(invalid)?);
                continue;
            };
            let best = m
                .tiers_on(variant)
                .iter()
                .filter(|tier| tier.ilvl <= item_level)
                .map(|tier| tier.tier)
                .min();
            let Some(best) = best else {
                return Err(invalid(format!(
                    "no tier of it on {} `{variant}` at item level {item_level}",
                    data.class
                )));
            };
            // An explicit floor is never lowered; a desecrated target has no
            // guaranteed currency, so it is never flexible. An essence-only
            // target (1.0.2) has one tier, which is its floor.
            let flexible = t.flexible && t.floor.is_none() && m.section == Section::Normal;
            let floor = match t.floor {
                _ if m.section == Section::Essence => best,
                Some(floor) => floor,
                None if flexible => {
                    flexible_floor(data, variant, item_level, &m.id, best, blocked)
                }
                None => best,
            };
            if floor < best {
                return Err(invalid(format!(
                    "floor T{floor} is better than the best tier item level {item_level} reaches (T{best})"
                )));
            }
            // An item holds one crafted modifier (`one-crafted-one-desecrated`,
            // documented), and an essence's or alloy's is crafted: one
            // target only either adds at most.
            if m.section == Section::Essence {
                if let Some(other) = infos.iter().find(|o| o.section == Some(Section::Essence)) {
                    return Err(invalid(format!(
                        "only its own essence or alloy adds it, as with the target `{}`, and an \
                         item holds one crafted modifier ({ONE_CRAFTED})",
                        other.mod_id
                    )));
                }
            }
            if let Some(other) = infos
                .iter()
                .find(|o| o.mod_id == m.id || m.shares_family(&o.family))
            {
                return Err(invalid(format!(
                    "it shares a modifier family with the target `{}`",
                    other.mod_id
                )));
            }
            infos.push(TargetInfo {
                mod_id: m.id.clone(),
                floor,
                best_tier: best,
                flexible,
                section: Some(m.section),
                side: m.kind,
                family: m.family.clone(),
                lines: m.lines.clone(),
            });
        }
        Ok(Ctx {
            item,
            data,
            variant,
            item_level,
            targets: infos,
            blocked,
            conflicts,
            marks: false,
            last_resort: false,
            catalysing: None,
        })
    }

    pub fn is_blocked(&self, id: &str) -> bool {
        self.blocked.iter().any(|b| b == id)
    }

    pub fn target_index(&self, mod_id: &str) -> Option<usize> {
        self.targets.iter().position(|t| t.mod_id == mod_id)
    }
}

/// The Bloodforged modifier `id` as a target of an item, or why it cannot be
/// one beside the targets before it. It has no tiers: no floor counts.
fn bloodforged_info(
    data: &ClassData,
    variant: &str,
    item_level: u32,
    id: &str,
    before: &[TargetInfo],
) -> Result<TargetInfo, String> {
    let Some(m) = data.find_bloodforged(id) else {
        return Err(format!("{} has no such modifier", data.class));
    };
    if !m.variants.iter().any(|v| v == variant) {
        return Err(format!("no Bloodmark on {} `{variant}` becomes it", data.class));
    }
    let others: Vec<Other> = before
        .iter()
        .map(|o| Other {
            mod_id: &o.mod_id,
            lines: &o.lines,
            family: &o.family,
            bloodforged: o.is_bloodforged(),
        })
        .collect();
    if let Some(why) = bloodforged::problem(m, Some(item_level), &others) {
        return Err(why);
    }
    Ok(TargetInfo {
        mod_id: m.id.clone(),
        floor: 0,
        best_tier: 0,
        flexible: false,
        section: None,
        side: m.kind,
        family: m.family.clone(),
        lines: m.lines.clone(),
    })
}

/// What one explicit modifier is to the craft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// The target at this position, at its floor or better.
    Wanted(usize),
    /// The target at this position, below its floor: counts as unwanted.
    BelowFloor(usize),
    /// Anything else revealed, joined or not.
    Unwanted,
    /// Not yet revealed.
    Unrevealed,
}

/// Which mark for the Forgemaster's Bench a modifier is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mark {
    pub kind: MarkKind,
    /// The catalogue currency that left it, where that is known.
    pub currency: Option<&'static str>,
    /// An Upgrading Forgemark: only ever read from an item, as no step
    /// leaves one, and its text does not say which modifier it stands for.
    pub upgrading: bool,
    /// A bare Forgemark read from an item the plain grade's currency does not
    /// work on ([`plain_stops`]): which grade it is, is not known.
    pub grade_unknown: bool,
}

/// The highest item level the currency of a plain Forgemark works at on
/// `class`, where an item of `level` is not within it, as an unknown level
/// is not; `None` where it works.
pub(crate) fn plain_stops(class: &str, level: Option<u32>) -> Option<u32> {
    let highest = forgemark_currencies(class).next()?.max_item_level?;
    level.is_none_or(|level| level > highest).then_some(highest)
}

impl Mark {
    /// The mark a modifier of an item of `class` at item level `level` is. A
    /// Bloodmark's line names its vial. A Forgemark's names its grade, and the
    /// class has one currency of each: the copy is measured, that the bare
    /// line is the plain grade's is inferred, and the wording of the Greater
    /// and the Perfect grade is assumed (`forgemark-grade-wording`, not
    /// established). Where the plain grade's currency does not work, the bare
    /// line's grade is not known and no currency is named.
    fn of(m: &Modifier, class: &str, level: Option<u32>) -> Option<Mark> {
        if let Some(vial) = &m.bloodmark {
            return Some(Mark {
                kind: MarkKind::Bloodmark,
                currency: entry(&id_from_name(&format!("Bloodvial of {vial}"))).map(|e| e.id),
                upgrading: false,
                grade_unknown: false,
            });
        }
        let of_grade = |n| forgemark_currencies(class).nth(n).map(|e| e.id);
        let grade = m.forgemark?;
        let grade_unknown = grade == Forgemark::Plain && plain_stops(class, level).is_some();
        Some(Mark {
            kind: MarkKind::Forgemark,
            currency: match grade {
                Forgemark::Plain if grade_unknown => None,
                Forgemark::Plain => of_grade(0),
                Forgemark::Greater => of_grade(1),
                Forgemark::Perfect => of_grade(2),
                Forgemark::Upgrading => None,
            },
            upgrading: grade == Forgemark::Upgrading,
            grade_unknown,
        })
    }
}

/// One explicit (prefix or suffix) modifier of the item.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModInfo {
    /// Its position in `Item::modifiers`.
    pub index: usize,
    pub side: Kind,
    pub fractured: bool,
    pub desecrated: bool,
    pub unrevealed: bool,
    pub crafted: bool,
    /// The data modifier it joined to, a Bloodforged one included.
    pub mod_id: Option<String>,
    pub tier: Option<u32>,
    pub family: Vec<String>,
    /// The lines as shown, and with their values replaced by `#`.
    pub texts: Vec<String>,
    pub templates: Vec<String>,
    pub role: Role,
    /// Its modifier level (the joined tier's item level); `None` when it
    /// did not join, is unrevealed, or was placed by the projection.
    pub level: Option<u32>,
    /// A projected filler: a non-target of unknown level that only takes
    /// a slot (docs/models/crafting-slots-spec.md, "Projection").
    pub filler: bool,
    /// A Forgemark or Bloodmark not forged yet (docs/models/
    /// crafting-slots-spec.md, "Slot accounting"): it fills its slot like
    /// any modifier and is a removable non-target, with no modifier id, no
    /// family (`bench-mark-fills-slot`) and no known level, and is neither
    /// fractured, desecrated nor crafted, so the desecrated or crafted place
    /// of what it replaced is free (`bench-mark-frees-place`).
    pub mark: Option<Mark>,
    /// An unrevealed modifier: the target its desecration was bound to,
    /// when the route knows it.
    pub waits_for: Option<usize>,
}

impl ModInfo {
    /// The same modifier on both items: side, flags and lines as shown.
    pub fn same(&self, other: &ModInfo) -> bool {
        self.side == other.side
            && self.fractured == other.fractured
            && self.desecrated == other.desecrated
            && self.unrevealed == other.unrevealed
            && self.texts == other.texts
    }

    pub fn is_unwanted(&self) -> bool {
        matches!(self.role, Role::Unwanted | Role::BelowFloor(_))
    }

    pub fn shown(&self) -> String {
        self.texts.join(" / ")
    }
}

/// The joined item, or the item as a state-ordered route's projection
/// would leave it.
#[derive(Clone)]
pub(crate) struct State {
    pub join: Join,
    pub mods: Vec<ModInfo>,
    pub limits: AffixLimits,
    pub rarity: Option<BpRarity>,
    /// Changed by the projection: `join` no longer describes `mods`.
    pub projected: bool,
}

impl State {
    pub fn new(item: &Item, targets: &[TargetInfo]) -> State {
        let join = ch_data::join(item);
        let level = item.item_level.as_ref().map(|l| l.value);
        let mods = join
            .mods
            .iter()
            .map(|jm| {
                let m = &item.modifiers[jm.index];
                let matched = jm.matched();
                // A forged Bloodmark: no tier, so the target it is has no
                // floor to miss. Its level is left unknown, as before it
                // joined: nothing says a whittle reads one.
                let forged = jm.bloodforged();
                let role = if jm.unrevealed {
                    Role::Unrevealed
                } else if let Some(forged) = forged {
                    match targets.iter().position(|t| t.mod_id == forged.mod_id) {
                        Some(t) => Role::Wanted(t),
                        None => Role::Unwanted,
                    }
                } else if let Some(found) = matched {
                    match targets.iter().position(|t| t.mod_id == found.mod_id) {
                        Some(t) if found.tier <= targets[t].floor => Role::Wanted(t),
                        Some(t) => Role::BelowFloor(t),
                        None => Role::Unwanted,
                    }
                } else {
                    Role::Unwanted
                };
                ModInfo {
                    index: jm.index,
                    side: jm.kind,
                    fractured: jm.fractured,
                    desecrated: jm.desecrated,
                    unrevealed: jm.unrevealed,
                    crafted: m.crafted,
                    mod_id: matched
                        .map(|f| f.mod_id.clone())
                        .or(forged.map(|f| f.mod_id.clone())),
                    tier: matched.map(|f| f.tier),
                    family: matched
                        .map(|f| f.family.clone())
                        .or(forged.map(|f| f.family.clone()))
                        .unwrap_or_default(),
                    texts: m.lines.iter().map(|l| l.text.clone()).collect(),
                    templates: m.lines.iter().map(|l| l.template.clone()).collect(),
                    role,
                    level: matched.map(|f| f.tier_ilvl),
                    filler: false,
                    mark: Mark::of(m, item.class.as_str(), level),
                    waits_for: None,
                }
            })
            .collect();
        let limits = ch_data::item_affix_limits(item, &item.rarity).unwrap_or(AffixLimits {
            prefixes: 0,
            suffixes: 0,
        });
        State {
            join,
            mods,
            limits,
            rarity: bp_rarity(&item.rarity),
            projected: false,
        }
    }

    /// The target at position `t` is on the item at its floor.
    pub fn present(&self, t: usize) -> bool {
        self.mods.iter().any(|m| m.role == Role::Wanted(t))
    }

    pub fn wanted_mod(&self, t: usize) -> Option<&ModInfo> {
        self.mods.iter().find(|m| m.role == Role::Wanted(t))
    }

    /// The targets not on the item at their floor, in target order.
    pub fn missing(&self, count: usize) -> Vec<usize> {
        (0..count).filter(|t| !self.present(*t)).collect()
    }

    pub fn count(&self, side: Kind) -> usize {
        self.mods.iter().filter(|m| m.side == side).count()
    }

    pub fn free(&self, side: Kind) -> usize {
        self.limits.on(side).saturating_sub(self.count(side))
    }

    /// The `Item::modifiers` positions of the wanted modifiers.
    pub fn wanted_positions(&self) -> Vec<usize> {
        self.mods
            .iter()
            .filter(|m| matches!(m.role, Role::Wanted(_)))
            .map(|m| m.index)
            .collect()
    }

    pub fn has_unrevealed(&self) -> bool {
        self.mods.iter().any(|m| m.unrevealed)
    }

    pub fn has_desecrated(&self) -> bool {
        self.mods.iter().any(|m| m.desecrated)
    }
}

/// Every part of `cond` the item fails, in words; empty when it holds.
/// Whether an essence binds (`essence_binds`, a Normal item counting as
/// Magic) and whether a Fracturing Orb fits (`fracture_fits`) are asked
/// only when the condition names them.
pub(crate) fn condition_failures(cond: &Condition, ctx: &Ctx, st: &State) -> Vec<String> {
    let targets = &ctx.targets;
    let essence_binds = || crate::route::essence_binds_any(ctx, st, true);
    let mut failed = Vec::new();
    let wanted = |side: Option<Kind>| {
        st.mods
            .iter()
            .filter(|m| matches!(m.role, Role::Wanted(_)) && side.is_none_or(|s| m.side == s))
            .count() as u32
    };
    let at_least = |failed: &mut Vec<String>, have: u32, need: Option<u32>, what: &str| {
        if let Some(need) = need {
            if have < need {
                failed.push(format!("{have} {what}, at least {need} needed"));
            }
        }
    };
    let num = |v: &Option<ch_blueprint::Spanned<u32>>| v.as_ref().map(|n| *n.get_ref());
    let flag = |v: &Option<ch_blueprint::Spanned<bool>>| v.as_ref().map(|b| *b.get_ref());

    if let Some(list) = &cond.rarity {
        let list = list.get_ref();
        if !st.rarity.is_some_and(|r| list.contains(&r)) {
            let names: Vec<&str> = list.iter().map(|r| r.name()).collect();
            let is = st.rarity.map_or("of another rarity", |r| r.name());
            failed.push(format!("the item is {is}, not {}", names.join(" or ")));
        }
    }
    at_least(
        &mut failed,
        wanted(None),
        num(&cond.wanted_at_least),
        "wanted modifiers",
    );
    at_least(
        &mut failed,
        wanted(Some(Kind::Prefix)),
        num(&cond.wanted_prefixes_at_least),
        "wanted prefixes",
    );
    at_least(
        &mut failed,
        wanted(Some(Kind::Suffix)),
        num(&cond.wanted_suffixes_at_least),
        "wanted suffixes",
    );
    match flag(&cond.fractured_wanted) {
        Some(true) => {
            let fractured: Vec<&ModInfo> = st.mods.iter().filter(|m| m.fractured).collect();
            if fractured.is_empty() {
                failed.push("no fractured modifier".to_string());
            } else if fractured.iter().any(|m| !matches!(m.role, Role::Wanted(_))) {
                failed.push("a fractured modifier is not a wanted one".to_string());
            }
        }
        Some(false) if st.mods.iter().any(|m| m.fractured) => {
            failed.push("a fractured modifier is present".to_string());
        }
        _ => {}
    }
    let fractured = st.mods.iter().any(|m| m.fractured);
    match flag(&cond.fractured) {
        Some(true) if !fractured => failed.push("no fractured modifier".to_string()),
        Some(false) if fractured => failed.push("a fractured modifier is present".to_string()),
        _ => {}
    }
    if let Some(want) = flag(&cond.fracture_fits) {
        match (crate::fracture::fracture_fits(st), want) {
            (Err(why), true) => failed.push(why),
            (Ok(()), false) => failed.push("a Fracturing Orb fits the item".to_string()),
            _ => {}
        }
    }
    if let Some(most) = num(&cond.unwanted_at_most) {
        let have = st.mods.iter().filter(|m| m.is_unwanted()).count() as u32;
        if have > most {
            failed.push(format!("{have} unwanted modifiers, at most {most} allowed"));
        }
    }
    // Every explicit modifier counts: fractured, desecrated and unrevealed
    // ones too.
    let explicit = st.mods.len() as u32;
    at_least(
        &mut failed,
        explicit,
        num(&cond.modifiers_at_least),
        "modifiers",
    );
    if let Some(most) = num(&cond.modifiers_at_most) {
        if explicit > most {
            failed.push(format!("{explicit} modifiers, at most {most} allowed"));
        }
    }
    if let Some(want) = flag(&cond.essence_binds) {
        let binds = essence_binds();
        if binds != want {
            failed.push(if want {
                "no unblocked essence adds a remaining target at its floor".to_string()
            } else {
                "an essence adds a remaining target at its floor".to_string()
            });
        }
    }
    at_least(
        &mut failed,
        st.free(Kind::Prefix) as u32,
        num(&cond.free_prefixes_at_least),
        "free prefix slots",
    );
    at_least(
        &mut failed,
        st.free(Kind::Suffix) as u32,
        num(&cond.free_suffixes_at_least),
        "free suffix slots",
    );
    if flag(&cond.no_desecrated) == Some(true) && st.has_desecrated() {
        failed.push("a desecrated modifier is present".to_string());
    }
    match flag(&cond.unrevealed) {
        Some(true) if !st.has_unrevealed() => failed.push("no unrevealed modifier".to_string()),
        Some(false) if st.has_unrevealed() => {
            failed.push("an unrevealed modifier is present".to_string())
        }
        _ => {}
    }
    let remaining = st.missing(targets.len()).len() as u32;
    if let Some(most) = num(&cond.wanted_remaining_at_most) {
        if remaining > most {
            failed.push(format!(
                "{remaining} targets remain, at most {most} allowed"
            ));
        }
    }
    if let Some(exactly) = num(&cond.wanted_remaining_exactly) {
        if remaining != exactly {
            failed.push(format!("{remaining} targets remain, not {exactly}"));
        }
    }

    // The slot conditions (docs/models/crafting-slots-spec.md,
    // "Conditions"); `false` asks for the opposite.
    let slots = Slots::new(st, ctx);
    let open = slots.open_count();
    let one_open = format!("{open} sides are open, not one");
    let checks: [(&Option<ch_blueprint::Spanned<bool>>, bool, &str, &str); 4] = [
        (
            &cond.blocked_side,
            slots.any(|s| s.blocked),
            "no side is blocked",
            "a side is blocked",
        ),
        (
            &cond.closable_side,
            slots.any(|s| s.closable),
            "no side is closable",
            "a side is closable",
        ),
        (
            &cond.one_side_open,
            open == 1,
            &one_open,
            "exactly one side is open",
        ),
        (
            &cond.desecrated_unwanted,
            st.mods
                .iter()
                .any(|m| m.desecrated && !m.unrevealed && !matches!(m.role, Role::Wanted(_))),
            "no revealed desecrated modifier is unwanted",
            "a revealed desecrated modifier is not a target",
        ),
    ];
    for (key, holds, when_wanted, when_not) in checks {
        match flag(key) {
            Some(true) if !holds => failed.push(when_wanted.to_string()),
            Some(false) if holds => failed.push(when_not.to_string()),
            _ => {}
        }
    }
    failed
}
