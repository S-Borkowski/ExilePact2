//! Slots, pools and the rough single-step odds of a currency outcome. Never
//! a simulation: one step, from the data's weights, or "unknown" with the
//! reason when the weights are not established.

use std::collections::BTreeMap;

use ch_item::{Item, ItemClass, Rarity};
use serde::Serialize;

use crate::join::{join, Join};
use crate::lookup::variant_of;
use crate::model::{ClassData, Kind, Section, Tier, WeightBasis, PLACEHOLDER_WEIGHT};
use crate::overrides::is_false;

/// The lines a Contempt liquid emotion adds (data `jewels.json`, family
/// `MaxPrefixMaxSuffix`): as a prefix it allows one more suffix, as a suffix
/// one more prefix.
pub const CONTEMPT_EXTRA_SUFFIX_LINE: &str = "+# Suffix Modifier allowed";
pub const CONTEMPT_EXTRA_PREFIX_LINE: &str = "+# Prefix Modifier allowed";

/// How many prefixes and suffixes an item may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AffixLimits {
    pub prefixes: usize,
    pub suffixes: usize,
}

impl AffixLimits {
    pub fn on(&self, side: Kind) -> usize {
        match side {
            Kind::Prefix => self.prefixes,
            Kind::Suffix => self.suffixes,
        }
    }
}

/// Which classes a row of [`AFFIX_LIMITS`] covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LimitClasses {
    Any,
    Jewels,
    NotJewels,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LimitRow {
    pub rarity: &'static str,
    pub classes: LimitClasses,
    pub limits: AffixLimits,
}

/// The affix limits, in one table. Not established in the docs: the
/// owner's default (2026-10-29): Magic 1 and 1, Rare 3 and 3, Rare jewels 2
/// and 2. A Contempt liquid emotion on the item adds one on the other side
/// ([`item_affix_limits`]).
pub const AFFIX_LIMITS: [LimitRow; 4] = [
    LimitRow {
        rarity: "Normal",
        classes: LimitClasses::Any,
        limits: AffixLimits {
            prefixes: 0,
            suffixes: 0,
        },
    },
    LimitRow {
        rarity: "Magic",
        classes: LimitClasses::Any,
        limits: AffixLimits {
            prefixes: 1,
            suffixes: 1,
        },
    },
    LimitRow {
        rarity: "Rare",
        classes: LimitClasses::NotJewels,
        limits: AffixLimits {
            prefixes: 3,
            suffixes: 3,
        },
    },
    LimitRow {
        rarity: "Rare",
        classes: LimitClasses::Jewels,
        limits: AffixLimits {
            prefixes: 2,
            suffixes: 2,
        },
    },
];

/// The limits for a rarity and class from [`AFFIX_LIMITS`]; `None` for a
/// unique or any other rarity.
pub fn affix_limits(rarity: &Rarity, class: &ItemClass) -> Option<AffixLimits> {
    let rarity = match rarity {
        Rarity::Normal => "Normal",
        Rarity::Magic => "Magic",
        Rarity::Rare => "Rare",
        _ => return None,
    };
    let jewel = *class == ItemClass::Jewels;
    AFFIX_LIMITS
        .iter()
        .find(|row| {
            row.rarity == rarity
                && match row.classes {
                    LimitClasses::Any => true,
                    LimitClasses::Jewels => jewel,
                    LimitClasses::NotJewels => !jewel,
                }
        })
        .map(|row| row.limits)
}

/// The limits of `item` were it of `rarity`, changed by every "Prefix/Suffix
/// Modifier allowed" line on it, implicit or explicit, with its sign: a
/// Contempt liquid emotion, or a base implicit such as the Dusk, Gloam and
/// Distorted bases'. A side never goes below 0.
pub fn item_affix_limits(item: &Item, rarity: &Rarity) -> Option<AffixLimits> {
    let base = affix_limits(rarity, &item.class)?;
    let (mut prefixes, mut suffixes) = (base.prefixes as i64, base.suffixes as i64);
    for m in &item.modifiers {
        for line in &m.lines {
            let Some((side, delta)) = limit_change(&line.template, line.values.first()) else {
                continue;
            };
            match side {
                Kind::Prefix => prefixes += delta,
                Kind::Suffix => suffixes += delta,
            }
        }
    }
    Some(AffixLimits {
        prefixes: prefixes.max(0) as usize,
        suffixes: suffixes.max(0) as usize,
    })
}

/// The side a "Prefix/Suffix Modifier allowed" line changes, and by how
/// much. `ch-item` keeps a leading `+` in the template (`+# Prefix Modifier
/// allowed`, value 1) but reads a leading `-` as the number's sign (`#
/// Suffix Modifier allowed`, value -1); a `-` left in the template (the
/// data's own `-# ...` form) negates the value. No value counts as 1.
fn limit_change(template: &str, value: Option<&ch_item::Value>) -> Option<(Kind, i64)> {
    let (sign, rest) = match template.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, template.strip_prefix('+').unwrap_or(template)),
    };
    let side = match rest {
        "# Prefix Modifier allowed" => Kind::Prefix,
        "# Suffix Modifier allowed" => Kind::Suffix,
        _ => return None,
    };
    let amount = value.map_or(1, |v| v.value.round() as i64);
    Some((side, sign * amount))
}

/// poe2db's weights, as a chance counts them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Poe2dbWeights {
    /// The ISO date the page was fetched.
    pub fetched: String,
    /// They are from before 1.0. Not so for a class that came with 1.0
    /// ([`crate::CLASSES_SINCE_1_0`]).
    pub pre_1_0: bool,
}

impl Poe2dbWeights {
    /// `pre-1.0 weights from poe2db fetched <date>`, or without the
    /// `pre-1.0`: how a basis and the craft window name them.
    pub fn words(&self) -> String {
        let age = if self.pre_1_0 { "pre-1.0 " } else { "" };
        format!("{age}weights from poe2db fetched {}", self.fetched)
    }
}

/// An override source a chance counted: its name and the date it was read.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct CountedSource {
    pub name: String,
    pub read: String,
    /// A weight counted from it replaces a real one of poe2db's that a game
    /// patch changed (`WeightOverride::patch`).
    #[serde(skip_serializing_if = "is_false")]
    pub patched: bool,
}

/// Which weights a known chance counted, as data beside its basis text, so
/// a reader never has to take them out of the words. Empty for a chance
/// that counts no weight (modifiers, a certainty).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WeightSources {
    /// The poe2db weights the chance counts; `None` when it counts none of
    /// poe2db's.
    pub poe2db: Option<Poe2dbWeights>,
    /// Each other source whose weights it counts, in name and date order.
    pub overrides: Vec<CountedSource>,
    /// A counted tier is flagged an estimate (`weight-overrides.json`'s
    /// `estimate`).
    pub estimate: bool,
}

impl WeightSources {
    /// Counts no weight at all.
    pub fn is_empty(&self) -> bool {
        self.poe2db.is_none() && self.overrides.is_empty()
    }

    /// Every weight it counts is an override of a placeholder: poe2db has no
    /// weight for the pool. An override a patch backs replaces a weight
    /// poe2db does have, so with one counted this is not so.
    pub fn poe2db_has_none(&self) -> bool {
        self.poe2db.is_none()
            && !self.overrides.is_empty()
            && !self.overrides.iter().any(|s| s.patched)
    }

    /// The weights of both: a product of two chances counts each.
    pub fn and(&self, other: &WeightSources) -> WeightSources {
        let mut overrides = self.overrides.clone();
        for source in &other.overrides {
            match overrides
                .iter_mut()
                .find(|s| s.name == source.name && s.read == source.read)
            {
                Some(own) => own.patched |= source.patched,
                None => overrides.push(source.clone()),
            }
        }
        overrides.sort();
        WeightSources {
            poe2db: self.poe2db.clone().or_else(|| other.poe2db.clone()),
            overrides,
            estimate: self.estimate || other.estimate,
        }
    }
}

/// A rough single-step chance: known, with its basis, or unknown, with the
/// reason.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "odds", rename_all = "kebab-case")]
pub enum Odds {
    Known {
        /// 0 to 100.
        percent: f64,
        hits: u64,
        total: u64,
        /// What `hits` and `total` count (`8000 of 69500 weight`).
        basis: String,
        /// Which weights it counted; what `basis` says of them in words.
        #[serde(skip_serializing_if = "WeightSources::is_empty")]
        weights: WeightSources,
    },
    Unknown {
        reason: String,
    },
}

impl Odds {
    pub fn known(hits: u64, total: u64, unit: &str) -> Odds {
        let percent = if total == 0 {
            0.0
        } else {
            hits as f64 * 100.0 / total as f64
        };
        Odds::Known {
            percent,
            hits,
            total,
            basis: format!("{hits} of {total} {unit}"),
            weights: WeightSources::default(),
        }
    }

    /// The same chance, saying it counted `weights` (a reveal's estimate
    /// over an exalt's draw). An unknown chance stays as it is.
    pub fn with_weights(self, weights: WeightSources) -> Odds {
        match self {
            Odds::Known {
                percent,
                hits,
                total,
                basis,
                ..
            } => Odds::Known {
                percent,
                hits,
                total,
                basis,
                weights,
            },
            unknown => unknown,
        }
    }

    /// Which weights a known chance counted; `None` for an unknown one.
    pub fn weights(&self) -> Option<&WeightSources> {
        match self {
            Odds::Known { weights, .. } => Some(weights),
            Odds::Unknown { .. } => None,
        }
    }

    /// Certain to happen (`true`) or certain not to (`false`).
    pub fn certain(yes: bool, basis: impl Into<String>) -> Odds {
        Odds::Known {
            percent: if yes { 100.0 } else { 0.0 },
            hits: u64::from(yes),
            total: 1,
            basis: basis.into(),
            weights: WeightSources::default(),
        }
    }

    /// A chance worked from a formula, not counted in one weighted draw
    /// (a reveal's estimate): `fraction`, 0 to 1, clamped. `hits` of
    /// `total` is the fraction in millionths, rounded, so it never
    /// overflows and stays within 0.0001 percentage points of `percent`;
    /// `basis` says what the formula rests on.
    pub fn estimate(fraction: f64, basis: impl Into<String>) -> Odds {
        const MILLIONTHS: u64 = 1_000_000;
        let fraction = if fraction.is_nan() {
            0.0
        } else {
            fraction.clamp(0.0, 1.0)
        };
        Odds::Known {
            percent: fraction * 100.0,
            hits: (fraction * MILLIONTHS as f64).round() as u64,
            total: MILLIONTHS,
            basis: basis.into(),
            weights: WeightSources::default(),
        }
    }

    pub fn unknown(reason: impl Into<String>) -> Odds {
        Odds::Unknown {
            reason: reason.into(),
        }
    }

    pub fn percent(&self) -> Option<f64> {
        match self {
            Odds::Known { percent, .. } => Some(*percent),
            Odds::Unknown { .. } => None,
        }
    }

    /// Both known: their product (an add times a removal factor), counting
    /// the weights of both. Unknown if either is.
    pub fn times(&self, other: &Odds) -> Odds {
        match (self, other) {
            (
                Odds::Known {
                    percent: a,
                    hits: ha,
                    total: ta,
                    basis: ba,
                    weights: wa,
                },
                Odds::Known {
                    percent: b,
                    hits: hb,
                    total: tb,
                    basis: bb,
                    weights: wb,
                },
            ) => Odds::Known {
                percent: a * b / 100.0,
                hits: ha * hb,
                total: ta * tb,
                basis: format!("({ba}) times ({bb})"),
                weights: wa.and(wb),
            },
            (Odds::Unknown { reason }, _) | (_, Odds::Unknown { reason }) => {
                Odds::unknown(reason.clone())
            }
        }
    }
}

/// One modifier a random add can roll, with the tiers it can roll.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoolEntry<'a> {
    pub id: &'a str,
    pub kind: Kind,
    pub tiers: Vec<&'a Tier>,
    /// How many times each of its weights counts: 1, or more where
    /// something favours it ([`Pool::favouring`]).
    pub factor: u32,
}

impl PoolEntry<'_> {
    /// Its weight at tier `floor` or better (`None`: every tier it can
    /// roll), times its [`PoolEntry::factor`]. A tier without a weight adds
    /// nothing: [`Pool::unweighed`] says when there is one.
    pub fn weight(&self, floor: Option<u32>) -> u64 {
        let weight: u64 = self
            .tiers
            .iter()
            .filter(|t| floor.is_none_or(|f| t.tier <= f))
            .filter_map(|t| t.weight)
            .map(u64::from)
            .sum();
        weight * u64::from(self.factor)
    }
}

/// What a currency adding one random modifier can roll.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pool<'a> {
    pub sides: Vec<Kind>,
    pub entries: Vec<PoolEntry<'a>>,
    /// The ISO date the poe2db page the weights came from was fetched.
    pub fetched: &'a str,
}

impl Pool<'_> {
    /// The pool with every modifier `favoured` names, by id, weighing
    /// `times` as much: a favour never adds or removes one, so what is
    /// certain from the pool's shape stays certain.
    pub fn favouring(mut self, times: u32, favoured: impl Fn(&str) -> bool) -> Self {
        for entry in self.entries.iter_mut().filter(|e| favoured(e.id)) {
            entry.factor *= times;
        }
        self
    }

    fn tiers(&self) -> impl Iterator<Item = (&str, &Tier)> {
        self.entries
            .iter()
            .flat_map(|e| e.tiers.iter().map(move |t| (e.id, *t)))
    }

    /// Why the pool's weights decide nothing: how many of its tiers have no
    /// real weight, and one of them. Counting such a tier as anything would
    /// make every other modifier's chance a number made from an unknown.
    /// `None` when every tier that can roll has a weight.
    pub fn unweighed(&self) -> Option<String> {
        let mut without = self.tiers().filter(|(_, t)| t.weight.is_none());
        let (id, tier) = without.next()?;
        Some(format!(
            "no real weight for {} of the {} tiers the add can roll, such as {id} tier {} \
             (poe2db shows its placeholder {PLACEHOLDER_WEIGHT})",
            without.count() + 1,
            self.tiers().count(),
            tier.tier
        ))
    }

    /// `hits` of the pool's whole weight, saying where the weights come
    /// from, as data ([`WeightSources`]) and in its basis: poe2db's are from
    /// before 1.0 (whether they still hold is not established) except on a
    /// class that came with 1.0, an override names its own source and date
    /// and how many of its weights are flagged an estimate, and, when every
    /// weight counted overrides a placeholder, that poe2db has none for the
    /// pool. For a pool [`Pool::unweighed`] finds nothing in.
    pub fn share(&self, hits: u64) -> Odds {
        self.share_of(hits, "weight")
    }

    fn share_of(&self, hits: u64, unit: &str) -> Odds {
        let total = self.entries.iter().map(|e| e.weight(None)).sum();
        let rows = self.tiers().count();
        // Per source: its tiers in the pool, how many are estimates, and
        // whether one replaces a real weight.
        let mut from: BTreeMap<(&str, &str), (usize, usize, bool)> = BTreeMap::new();
        for source in self.tiers().filter_map(|(_, t)| t.weight_source.as_ref()) {
            let counts = from.entry((&source.name, &source.read)).or_default();
            counts.0 += 1;
            counts.1 += usize::from(source.estimate);
            counts.2 |= source.patch.is_some();
        }
        let mut weights = WeightSources::default();
        let mut unit = unit.to_string();
        let mut own = self
            .tiers()
            .filter(|(_, t)| t.weight_source.is_none())
            .peekable();
        if own.peek().is_some() {
            let poe2db = Poe2dbWeights {
                fetched: self.fetched.to_string(),
                pre_1_0: own.any(|(_, t)| !t.since_1_0),
            };
            unit += &format!(", {}", poe2db.words());
            weights.poe2db = Some(poe2db);
        }
        for ((name, read), (count, estimates, patched)) in from {
            unit += &format!(", {count} of {rows} tier weights from {name} read {read}");
            if estimates > 0 {
                unit += &format!(", {estimates} of them an estimate");
                weights.estimate = true;
            }
            weights.overrides.push(CountedSource {
                name: name.to_string(),
                read: read.to_string(),
                patched,
            });
        }
        if weights.poe2db_has_none() {
            unit += ", poe2db has no weight for this pool";
        }
        Odds::known(hits, total, &unit).with_weights(weights)
    }

    /// Certain to hit when the pool is `target` alone and each of its tiers
    /// counts at `floor`: the exclusions leave one outcome, whatever the
    /// weights. `None` otherwise.
    fn certain_hit(&self, target: &str, floor: u32) -> Option<Odds> {
        let [only] = self.entries.as_slice() else {
            return None;
        };
        (only.id == target && only.tiers.iter().all(|t| t.tier <= floor)).then(|| {
            Odds::certain(
                true,
                format!("{target} is the only modifier the add can roll"),
            )
        })
    }

    /// Certain from the pool's shape alone, weights aside: certain to hit
    /// when the exclusions leave `target` alone (each tier counting at
    /// `floor`), certain not to when they leave it out. `None` when the
    /// weights decide.
    pub fn certainty(&self, target: &str, floor: u32) -> Option<Odds> {
        if let Some(hit) = self.certain_hit(target, floor) {
            return Some(hit);
        }
        (!self.entries.iter().any(|e| e.id == target))
            .then(|| Odds::certain(false, format!("{target} is not in the pool")))
    }

    /// The chance the add rolls `target` at tier `floor` or better: the
    /// target's counting weight over the pool's. Certain, weights aside,
    /// when the pool is the target alone and each of its tiers counts, and
    /// certain not to hit when the target is not in the pool. Otherwise
    /// unknown when any tier in the pool has no real weight
    /// ([`Pool::unweighed`]).
    pub fn odds(&self, target: &str, floor: u32) -> Odds {
        if let Some(hit) = self.certain_hit(target, floor) {
            return hit;
        }
        if let Some(reason) = self.unweighed() {
            return self
                .certainty(target, floor)
                .unwrap_or_else(|| Odds::unknown(reason));
        }
        let Some(entry) = self.entries.iter().find(|e| e.id == target) else {
            return self.share_of(0, "weight (the target is not in the pool)");
        };
        self.share(entry.weight(Some(floor)))
    }
}

impl ClassData {
    /// The add pool: `normal`-section modifiers on `variant` of the given
    /// sides, minus any sharing a family in `excluded_families`, each with
    /// its tiers at or below `item_level`. With a Minimum Modifier Level,
    /// only tiers at or above it, except that a modifier whose every
    /// reachable tier is below it keeps its highest reachable tier.
    pub fn add_pool(
        &self,
        variant: &str,
        item_level: u32,
        sides: &[Kind],
        excluded_families: &[String],
        min_modifier_level: Option<u32>,
    ) -> Pool<'_> {
        let entries = self
            .mods
            .iter()
            .filter(|m| {
                m.section == Section::Normal
                    && sides.contains(&m.kind)
                    && !m.shares_family(excluded_families)
            })
            .filter_map(|m| {
                let reachable: Vec<&Tier> = m
                    .tiers_on(variant)
                    .iter()
                    .filter(|t| t.ilvl <= item_level)
                    .collect();
                let best = reachable.iter().min_by_key(|t| t.tier).copied()?;
                let tiers = match min_modifier_level {
                    None => reachable,
                    Some(level) => {
                        let above: Vec<&Tier> =
                            reachable.into_iter().filter(|t| t.ilvl >= level).collect();
                        if above.is_empty() {
                            vec![best]
                        } else {
                            above
                        }
                    }
                };
                Some(PoolEntry {
                    id: &m.id,
                    kind: m.kind,
                    tiers,
                    factor: 1,
                })
            })
            .collect();
        Pool {
            sides: sides.to_vec(),
            entries,
            fetched: self.page(variant).map_or("", |p| p.fetched.as_str()),
        }
    }
}

/// How a currency adding one random modifier is used (an input, not
/// rendered: `ch_item::Rarity` has no serde).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddOptions {
    /// A side omen's side; `None` lets either side with a free slot roll.
    pub side: Option<Kind>,
    /// Greater and Perfect currencies, Ancient bones.
    pub min_modifier_level: Option<u32>,
    /// The rarity whose limits apply when it differs from the item's (a
    /// regal makes a Magic item Rare, then adds).
    pub rarity: Option<Rarity>,
}

/// The chance that one random add on `item` rolls `target` (a data
/// modifier id) at tier `floor` or better.
pub fn add_odds(item: &Item, target: &str, floor: u32, options: &AddOptions) -> Odds {
    let (data, variant) = match variant_of(item) {
        Ok(found) => found,
        Err(why) => return Odds::unknown(format!("the item's variant is unknown: {why:?}")),
    };
    let spawn = matches!(
        data.page(variant).map(|p| p.weights.normal),
        Some(WeightBasis::Spawn)
    );
    let no_spawn = || {
        Odds::unknown(format!(
            "{} {variant} has no established spawn weights",
            data.class
        ))
    };
    let Some(item_level) = item.item_level.as_ref().map(|l| l.value) else {
        return Odds::unknown("the item has no item level");
    };
    if let Some(level) = options.min_modifier_level {
        if item_level < level {
            return Odds::unknown(format!(
                "item level {item_level} is below the currency's minimum modifier level {level}"
            ));
        }
    }
    if data.find_mod(target).is_none() {
        return Odds::unknown(format!("{} has no modifier {target}", data.class));
    }
    let joined = join(item);
    let rarity = options.rarity.as_ref().unwrap_or(&item.rarity);
    let Some(limits) = item_affix_limits(item, rarity) else {
        return Odds::unknown("no affix limits for this rarity");
    };
    let mut families: Vec<String> = Vec::new();
    for m in &joined.mods {
        match m.matched() {
            Some(found) => families.extend(found.family.iter().cloned()),
            None if m.bloodforged().is_some() => {
                return Odds::unknown(
                    "what a Bloodforged modifier on the item excludes is not established",
                )
            }
            None => {
                return Odds::unknown(format!(
                    "modifier {:?} on the item did not join: {:?}",
                    m.affix_name, m.result
                ))
            }
        }
    }
    let sides: Vec<Kind> = [Kind::Prefix, Kind::Suffix]
        .into_iter()
        .filter(|side| options.side.is_none_or(|s| s == *side))
        .filter(|side| count_side(&joined, *side) < limits.on(*side))
        .collect();
    if sides.is_empty() {
        return Odds::unknown("no free slot on the allowed side");
    }
    let pool = data.add_pool(
        variant,
        item_level,
        &sides,
        &families,
        options.min_modifier_level,
    );
    if spawn {
        return pool.odds(target, floor);
    }
    // Without spawn weights, a pool whose exclusions leave one outcome is
    // still certain, and one whose every tier is overridden has weights.
    if let Some(certain) = pool.certainty(target, floor) {
        return certain;
    }
    if pool.unweighed().is_some() {
        return no_spawn();
    }
    pool.odds(target, floor)
}

fn count_side(joined: &Join, side: Kind) -> usize {
    joined.mods.iter().filter(|m| m.kind == side).count()
}

/// Which modifier a removal takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Removal {
    /// A random removable one (chaos, annulment, perfect essence, liquid).
    Random,
    /// The lowest modifier level (Omen of Whittling with chaos).
    Whittle,
    /// The desecrated one (Omen of Light with annulment).
    Desecrated,
}

/// The chance the removed modifier is not a wanted one. `wanted` holds
/// positions in `Item::modifiers` (as `JoinedMod::index` does); `side`
/// narrows the removal to one side. A fractured modifier is never removed.
pub fn removal_odds(joined: &Join, wanted: &[usize], side: Option<Kind>, rule: Removal) -> Odds {
    let removable: Vec<_> = joined
        .mods
        .iter()
        .filter(|m| !m.fractured && side.is_none_or(|s| s == m.kind))
        .collect();
    let is_wanted = |index: usize| wanted.contains(&index);
    match rule {
        Removal::Random => {
            if removable.is_empty() {
                return Odds::unknown("no removable modifier");
            }
            let hits = removable.iter().filter(|m| !is_wanted(m.index)).count() as u64;
            Odds::known(
                hits,
                removable.len() as u64,
                "removable modifiers are not wanted",
            )
        }
        Removal::Whittle => {
            let mut levels = Vec::new();
            for m in &removable {
                match m.matched() {
                    Some(found) => levels.push((found.tier_ilvl, m.index)),
                    None => {
                        return Odds::unknown(format!(
                            "modifier {:?} did not join, so its level is unknown",
                            m.affix_name
                        ))
                    }
                }
            }
            let Some(lowest) = levels.iter().map(|(level, _)| *level).min() else {
                return Odds::unknown("no removable modifier");
            };
            let at_lowest: Vec<usize> = levels
                .iter()
                .filter(|(level, _)| *level == lowest)
                .map(|(_, index)| *index)
                .collect();
            match at_lowest.as_slice() {
                [only] => Odds::certain(
                    !is_wanted(*only),
                    format!("the lowest modifier level ({lowest}) is unique"),
                ),
                _ => Odds::unknown(format!(
                    "{} modifiers share the lowest modifier level {lowest}",
                    at_lowest.len()
                )),
            }
        }
        Removal::Desecrated => {
            let desecrated: Vec<_> = removable.iter().filter(|m| m.desecrated).collect();
            match desecrated.as_slice() {
                [] => Odds::unknown("no desecrated modifier"),
                [only] => Odds::certain(!is_wanted(only.index), "the one desecrated modifier"),
                several => {
                    let hits = several.iter().filter(|m| !is_wanted(m.index)).count() as u64;
                    Odds::known(
                        hits,
                        several.len() as u64,
                        "desecrated modifiers are not wanted",
                    )
                }
            }
        }
    }
}
