//! Starting a craft from a bought base: how rare each ordinary modifier is to
//! roll on a base (its start weight), the modifiers a base offers a trade
//! search, and the trade site's search query for a pick of them.
//!
//! Pure and offline: the query is a `serde_json::Value`; the address, the
//! league and the link are the app's (`ch-app`), and nothing here talks to
//! the trade site. The stat ids come from `data/trade-stats.json`, written by
//! `tools/crafting_helper/trade_stats.py` from the site's public stat list.
//!
//! Three searches ([`SearchMode`]): a magic item carrying the picks (the
//! default); a rare item with one pick fractured, searched by the pick's
//! fractured stat id as the mapping ships it (never made by renaming the
//! explicit id's prefix); and a base to finish a craft, an unspoilt item
//! already worth at least as much as the hardest pick. Whether a fractured
//! modifier also matches its explicit id is not established. The owner
//! checked on the site, 2026-12-18, that the fractured search's results
//! honour it, for one base.
//!
//! One search names one base type or, with none, any base of the class by
//! the site's category ([`trade_category`]). Several chosen bases are one
//! search each: nothing we read shows a query naming two base types. What a
//! set of bases offers together is a [`TradeScope`]'s to say
//! ([`trade_offer_over`], [`trade_fits`], [`any_base`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::embedded::{class_data_by_name, trade_stats};
use crate::model::{low_high, ClassData, DataMod, Kind, Section, WeightBasis};
use crate::odds::{Odds, Pool};

/// The most modifiers one search may carry.
pub const MAX_TRADE_PICKS: usize = 8;

/// The weight of a modifier whose odds are unknown: every modifier of its
/// side then, as one tier without a real weight leaves the whole side
/// unknown.
pub const DEFAULT_WEIGHT: f64 = 1.0;

/// Each item class's category on the trade site: the id its filter list
/// gives `type_filters.category` (static reading, 2026-12-17; the owner saw
/// `accessory.ring` and `armour.gloves` take effect, 2026-12-23).
const TRADE_CATEGORIES: [(&str, &str); 28] = [
    ("Daggers", "weapon.dagger"),
    ("One Hand Swords", "weapon.onesword"),
    ("One Hand Maces", "weapon.onemace"),
    ("Spears", "weapon.spear"),
    ("Two Hand Swords", "weapon.twosword"),
    ("Two Hand Maces", "weapon.twomace"),
    ("Quarterstaves", "weapon.warstaff"),
    ("Talismans", "weapon.talisman"),
    ("Bows", "weapon.bow"),
    ("Crossbows", "weapon.crossbow"),
    ("Wands", "weapon.wand"),
    ("Sceptres", "weapon.sceptre"),
    ("Staves", "weapon.staff"),
    ("Traps", "weapon.trap"),
    ("Helmets", "armour.helmet"),
    ("Body Armours", "armour.chest"),
    ("Gloves", "armour.gloves"),
    ("Boots", "armour.boots"),
    ("Quivers", "armour.quiver"),
    ("Tower Shields", "armour.towershield"),
    ("Targes", "armour.targe"),
    ("Crest Shields", "armour.crestshield"),
    ("Foci", "armour.focus"),
    ("Bucklers", "armour.buckler"),
    ("Amulets", "accessory.amulet"),
    ("Belts", "accessory.belt"),
    ("Rings", "accessory.ring"),
    ("Jewels", "jewel"),
];

/// The trade site's category id of an item class, as the `Item Class:` line
/// writes the class.
pub fn trade_category(class: &str) -> Option<&'static str> {
    TRADE_CATEGORIES
        .iter()
        .find(|(name, _)| *name == class)
        .map(|(_, id)| *id)
}

/// The defences an armour variant's name stands for: the part of the name,
/// the site's `equipment_filters` key and the word for it (static reading of
/// poe2db's armour cards; the keys are from the site's filter list, and the
/// owner saw an `es` minimum take effect, 2026-12-23).
const DEFENCES: [(&str, &str, &str); 3] = [
    ("str", "ar", "Armour"),
    ("dex", "ev", "Evasion"),
    ("int", "es", "Energy Shield"),
];

/// Whether an armour variant (`str_dex`) has a defence, by the part of the
/// name that stands for it.
fn has_defence(variant: &str, part: &str) -> bool {
    variant.split('_').any(|p| p == part)
}

/// Why a searchable modifier cannot be searched fractured.
pub const NO_FRACTURED_STAT: &str = "no fractured stat for this modifier on the trade site";

/// `data/trade-stats.json`: per class, per modifier id, its trade stat or
/// why it has none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeStats {
    pub schema: u32,
    /// The trade site's stat list the mapping was made from.
    pub source: String,
    /// ISO date of the fetch.
    pub fetched: String,
    pub source_note: String,
    pub classes: BTreeMap<String, BTreeMap<String, TradeStat>>,
}

/// One modifier's entry in the mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TradeStat {
    /// The trade site's text and every id carrying it (a duplicate text
    /// keeps both ids), and, when the site's `fractured` group lists every
    /// one of them, their fractured ids, one for one.
    Mapped {
        text: String,
        ids: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fractured: Option<Vec<String>>,
    },
    /// `hybrid` (more than one line) or `no trade stat`.
    NotSearchable { searchable: bool, reason: String },
}

impl TradeStats {
    pub fn get(&self, class: &str, mod_id: &str) -> Option<&TradeStat> {
        self.classes.get(class)?.get(mod_id)
    }

    /// The stat ids of a mapped modifier.
    pub fn ids(&self, class: &str, mod_id: &str) -> Option<&Vec<String>> {
        match self.get(class, mod_id)? {
            TradeStat::Mapped { ids, .. } => Some(ids),
            TradeStat::NotSearchable { .. } => None,
        }
    }

    /// The trade site's text of a mapped modifier.
    pub fn text(&self, class: &str, mod_id: &str) -> Option<&str> {
        match self.get(class, mod_id)? {
            TradeStat::Mapped { text, .. } => Some(text),
            TradeStat::NotSearchable { .. } => None,
        }
    }

    /// The fractured stat ids of a mapped modifier, parallel to its ids;
    /// `None` when the site lists no fractured id for one of them.
    pub fn fractured_ids(&self, class: &str, mod_id: &str) -> Option<&Vec<String>> {
        match self.get(class, mod_id)? {
            TradeStat::Mapped { fractured, .. } => fractured.as_ref().filter(|f| !f.is_empty()),
            TradeStat::NotSearchable { .. } => None,
        }
    }
}

/// Whether a modifier can be searched for, flattened for a view.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Searchability {
    pub searchable: bool,
    pub text: Option<String>,
    pub ids: Vec<String>,
    /// Its fractured stat ids, for the fractured search; empty when the
    /// site lists none for it (or it is not searchable at all).
    pub fractured: Vec<String>,
    /// Why not, when not.
    pub reason: Option<String>,
}

/// The mapping's answer for one modifier of a class. A modifier of more
/// than one line is a hybrid whatever the mapping says: the site lists
/// each line as its own stat.
pub fn searchability(class: &str, mod_id: &str, lines: usize) -> Searchability {
    let not = |reason: &str| Searchability {
        searchable: false,
        text: None,
        ids: Vec::new(),
        fractured: Vec::new(),
        reason: Some(reason.to_string()),
    };
    if lines > 1 {
        return not("hybrid");
    }
    match trade_stats().get(class, mod_id) {
        Some(TradeStat::Mapped {
            text,
            ids,
            fractured,
        }) if !ids.is_empty() => Searchability {
            searchable: true,
            text: Some(text.clone()),
            ids: ids.clone(),
            fractured: fractured
                .as_ref()
                .filter(|f| f.len() == ids.len())
                .cloned()
                .unwrap_or_default(),
            reason: None,
        },
        Some(TradeStat::NotSearchable { reason, .. }) => not(reason),
        _ => not("not in the trade stat mapping"),
    }
}

/// Where a start weight came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeightSource {
    /// From the data's spawn weights (poe2db's or an override's; its odds
    /// say which, and how old).
    Spawn,
    /// The data has no usable weight; the stated default stands in.
    Default,
}

/// How rare a modifier is to roll on a base, at a floor: a 1-in-N add,
/// higher the rarer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StartWeight {
    pub weight: f64,
    pub source: WeightSource,
    /// The tier number the weight counts down to: the pick's floor, or for
    /// "any tier" the worst reachable tier.
    pub floor: u32,
    /// The odds of one random add on that side rolling the modifier at the
    /// floor or better, or why they are unknown.
    pub odds: Odds,
    /// For a default: why the data gave no weight, and what the default is.
    pub reason: Option<String>,
}

/// The item level that reaches every tier: no item level given.
fn level_or_all(item_level: Option<u32>) -> u32 {
    item_level.unwrap_or(u32::MAX)
}

/// One side's pool on a variant.
struct Side<'a> {
    pool: Pool<'a>,
    /// Why the page itself gives no weight, unless overrides cover the pool.
    no_basis: Option<String>,
}

impl<'a> Side<'a> {
    fn new(data: &'a ClassData, variant: &str, item_level: u32, kind: Kind) -> Side<'a> {
        let pool = data.add_pool(variant, item_level, &[kind], &[], None);
        let spawn = matches!(
            data.page(variant).map(|p| p.weights.normal),
            Some(WeightBasis::Spawn)
        );
        let no_basis = (!spawn && pool.unweighed().is_some())
            .then(|| format!("{} {variant} has no established spawn weights", data.class));
        Side { pool, no_basis }
    }

    fn weight(
        &self,
        data: &ClassData,
        mod_id: &str,
        floor: Option<u32>,
    ) -> Result<StartWeight, String> {
        let Some(entry) = self.pool.entries.iter().find(|e| e.id == mod_id) else {
            return Err(format!(
                "{mod_id} has no reachable tier on this {} base at this item level",
                data.class
            ));
        };
        let worst = entry.tiers.iter().map(|t| t.tier).max().unwrap_or(1);
        let floor = match floor {
            None => worst,
            Some(n) if entry.tiers.iter().any(|t| t.tier == n) => n,
            Some(n) => {
                return Err(format!(
                    "T{n} is not a reachable tier of {mod_id} on this base at this item level"
                ))
            }
        };
        let side = match entry.kind {
            Kind::Prefix => "prefix",
            Kind::Suffix => "suffix",
        };
        let odds = match &self.no_basis {
            Some(reason) => Odds::unknown(reason.clone()),
            None => self.pool.odds(mod_id, floor),
        };
        if let Some(weight) = rarity(&odds) {
            return Ok(StartWeight {
                weight,
                source: WeightSource::Spawn,
                floor,
                odds,
                reason: None,
            });
        }
        let why = match &odds {
            Odds::Unknown { reason } => reason.clone(),
            Odds::Known { .. } => format!("{mod_id} adds with no weight"),
        };
        Ok(StartWeight {
            weight: DEFAULT_WEIGHT,
            source: WeightSource::Default,
            floor,
            odds,
            reason: Some(format!(
                "{why}; the default is {DEFAULT_WEIGHT:.1}, the same for every {side} on this base"
            )),
        })
    }
}

/// A known add with a non-zero chance as a 1-in-N weight.
fn rarity(odds: &Odds) -> Option<f64> {
    match odds {
        Odds::Known { hits, total, .. } if *hits > 0 && *total > 0 => {
            Some(*total as f64 / *hits as f64)
        }
        _ => None,
    }
}

/// The start weight of `mod_id` on `variant` at `floor` (a tier number, 1
/// the best; `None` for any tier): the add pool of its own side, total over
/// the weight of its tiers at the floor or better. Where the data has no
/// usable weight, or any tier of that side has none, the default
/// ([`DEFAULT_WEIGHT`]), labelled, with the reason. No item level reaches
/// every tier. Refused for a modifier that is not in the
/// ordinary pool or has no reachable tier, and for a floor that is not a
/// reachable tier.
pub fn start_weight(
    data: &ClassData,
    variant: &str,
    item_level: Option<u32>,
    mod_id: &str,
    floor: Option<u32>,
) -> Result<StartWeight, String> {
    let m = data
        .find_mod(mod_id)
        .ok_or_else(|| format!("{} has no modifier {mod_id}", data.class))?;
    if m.section != Section::Normal {
        return Err(format!("{mod_id} is not in the ordinary pool"));
    }
    Side::new(data, variant, level_or_all(item_level), m.kind).weight(data, mod_id, floor)
}

/// The bases one panel selection covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeScope {
    /// These base types, by name.
    Bases(Vec<String>),
    /// Any base of the class.
    Any,
}

/// One part of a scope: a chosen base, or for any base a kind of base (the
/// bases sharing one modifier pool).
struct Part {
    /// The base's name, or what the kind is called ([`kind_name`]).
    name: String,
    variant: &'static str,
}

/// What a kind of base is called: an armour's defences (`Armour and
/// Evasion`), a jewel's own name, the class where it has one kind.
fn kind_name(data: &ClassData, variant: &str) -> String {
    let words: Vec<&str> = DEFENCES
        .iter()
        .filter(|(part, ..)| has_defence(variant, part))
        .map(|(.., word)| *word)
        .collect();
    match words.as_slice() {
        [] => data
            .bases
            .iter()
            .find(|b| data.pages.len() > 1 && b.variant == variant)
            .map_or_else(|| data.class.clone(), |b| b.name.clone()),
        [one] => one.to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// A scope's class data and parts, each once. Refused for an unknown class
/// or base, and for no base at all.
fn parts_of(class: &str, scope: &TradeScope) -> Result<(&'static ClassData, Vec<Part>), String> {
    let data = class_of(class)?;
    let mut parts: Vec<Part> = Vec::new();
    match scope {
        TradeScope::Any => parts.extend(data.pages.iter().map(|p| Part {
            name: kind_name(data, &p.variant),
            variant: p.variant.as_str(),
        })),
        TradeScope::Bases(names) => {
            for name in names {
                let (_, base) = base_of(class, name)?;
                if parts.iter().all(|p| p.name != base.name) {
                    parts.push(Part {
                        name: base.name.clone(),
                        variant: base.variant.as_str(),
                    });
                }
            }
        }
    }
    if parts.is_empty() {
        return Err("choose at least one base type".to_string());
    }
    Ok((data, parts))
}

/// The variants of some parts, each once.
fn variants_of<'a>(parts: impl IntoIterator<Item = &'a Part>) -> Vec<&'static str> {
    let mut variants = Vec::new();
    for part in parts {
        if !variants.contains(&part.variant) {
            variants.push(part.variant);
        }
    }
    variants
}

/// The start weight standing for several variants: the lowest 1-in-N, so
/// that no base is asked for more than its own odds give it. A default is no
/// 1-in-N, so it stands only where every variant has nothing else.
fn lowest(weights: Vec<StartWeight>) -> Option<StartWeight> {
    weights.into_iter().min_by(|a, b| {
        let default = |w: &StartWeight| w.source == WeightSource::Default;
        default(a)
            .cmp(&default(b))
            .then(a.weight.total_cmp(&b.weight))
    })
}

/// [`start_weight`] over a scope: the lowest of the variants that reach the
/// modifier at the floor, a real weight before a default one. Refused when
/// none does.
pub fn start_weight_over(
    class: &str,
    scope: &TradeScope,
    item_level: Option<u32>,
    mod_id: &str,
    floor: Option<u32>,
) -> Result<StartWeight, String> {
    let (data, parts) = parts_of(class, scope)?;
    let mut refused = String::new();
    let mut weights = Vec::new();
    for variant in variants_of(&parts) {
        match start_weight(data, variant, item_level, mod_id, floor) {
            Ok(weight) => weights.push(weight),
            Err(why) => refused = why,
        }
    }
    lowest(weights).ok_or(refused)
}

/// One modifier a base offers the search.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferedMod<'a> {
    pub id: &'a str,
    pub kind: Kind,
    pub lines: &'a [String],
    /// The reachable tier numbers, best first.
    pub tiers: Vec<u32>,
    /// The start weight at "any tier"; over several bases the lowest
    /// ([`start_weight_over`]).
    pub weight: StartWeight,
    pub search: Searchability,
    /// Over several bases, the names of those that cannot roll it (for any
    /// base, the kinds: `Armour and Evasion`); empty for one base.
    pub lacked_by: Vec<String>,
}

/// The ordinary-pool modifiers a base offers, each side apart.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TradeOffer<'a> {
    pub class: &'a str,
    pub base: &'a str,
    pub variant: &'a str,
    pub item_level: Option<u32>,
    pub prefixes: Vec<OfferedMod<'a>>,
    pub suffixes: Vec<OfferedMod<'a>>,
}

/// The ordinary-pool modifiers a scope's bases offer between them, each side
/// apart.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TradeOfferOver<'a> {
    pub class: &'a str,
    pub item_level: Option<u32>,
    pub prefixes: Vec<OfferedMod<'a>>,
    pub suffixes: Vec<OfferedMod<'a>>,
}

fn class_of(class: &str) -> Result<&'static ClassData, String> {
    class_data_by_name(class).ok_or_else(|| format!("no data for item class {class}"))
}

fn base_of(
    class: &str,
    base: &str,
) -> Result<(&'static ClassData, &'static crate::model::Base), String> {
    let data = class_of(class)?;
    let found = data
        .bases
        .iter()
        .find(|b| b.name == base)
        .ok_or_else(|| format!("{class} has no base {base}"))?;
    Ok((data, found))
}

/// Every ordinary-pool modifier with a reachable tier on `base` at
/// `item_level` (none: every tier), with its weight and whether it can be
/// searched for.
pub fn trade_offer(
    class: &str,
    base: &str,
    item_level: Option<u32>,
) -> Result<TradeOffer<'static>, String> {
    let (data, found) = base_of(class, base)?;
    let scope = TradeScope::Bases(vec![found.name.clone()]);
    let TradeOfferOver {
        prefixes, suffixes, ..
    } = trade_offer_over(class, &scope, item_level)?;
    Ok(TradeOffer {
        class: data.class.as_str(),
        base: found.name.as_str(),
        variant: found.variant.as_str(),
        item_level,
        prefixes,
        suffixes,
    })
}

/// [`trade_offer`] over a scope: every modifier at least one of its bases
/// offers, in the data's order, each naming the bases or kinds that lack it.
/// A modifier has the same tiers on every variant that rolls it; only its
/// weight differs.
pub fn trade_offer_over(
    class: &str,
    scope: &TradeScope,
    item_level: Option<u32>,
) -> Result<TradeOfferOver<'static>, String> {
    let (data, parts) = parts_of(class, scope)?;
    let level = level_or_all(item_level);
    let side = |kind: Kind| -> Result<Vec<OfferedMod<'static>>, String> {
        let sides: Vec<(&str, Side)> = variants_of(&parts)
            .into_iter()
            .map(|v| (v, Side::new(data, v, level, kind)))
            .collect();
        let mut mods = Vec::new();
        for m in &data.mods {
            let offering: Vec<&(&str, Side)> = sides
                .iter()
                .filter(|(_, side)| side.pool.entries.iter().any(|e| e.id == m.id))
                .collect();
            let weights = offering
                .iter()
                .map(|(_, side)| side.weight(data, &m.id, None))
                .collect::<Result<Vec<_>, _>>()?;
            let (Some((variant, _)), Some(weight)) = (offering.first(), lowest(weights)) else {
                continue;
            };
            let mut tiers: Vec<u32> = m
                .tiers_on(variant)
                .iter()
                .filter(|t| t.ilvl <= level)
                .map(|t| t.tier)
                .collect();
            tiers.sort_unstable();
            mods.push(OfferedMod {
                id: m.id.as_str(),
                kind,
                lines: &m.lines,
                tiers,
                weight,
                search: searchability(&data.class, &m.id, m.lines.len()),
                lacked_by: parts
                    .iter()
                    .filter(|p| offering.iter().all(|(v, _)| *v != p.variant))
                    .map(|p| p.name.clone())
                    .collect(),
            });
        }
        Ok(mods)
    };
    Ok(TradeOfferOver {
        class: data.class.as_str(),
        item_level,
        prefixes: side(Kind::Prefix)?,
        suffixes: side(Kind::Suffix)?,
    })
}

/// One modifier the player wants: a data modifier id and its floor (a tier
/// number; `None` for any tier).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradePick {
    pub id: String,
    pub floor: Option<u32>,
}

/// A magic or fractured search for one base; [`BaseSearch`] takes any base
/// and the search to finish a craft too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeSearch {
    /// As the `Item Class:` line writes it (`Rings`).
    pub class: String,
    /// The base type (`Amethyst Ring`).
    pub base: String,
    pub item_level: Option<u32>,
    pub picks: Vec<TradePick>,
    /// *Both slots*: ask for a prefix and a suffix when the picks have both.
    pub both_slots: bool,
    /// A rare base with the one pick fractured, instead of a magic base
    /// carrying the picks.
    #[serde(default)]
    pub fractured: bool,
}

/// How much of the picks a base to finish a craft must already carry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartStrength {
    /// One pick at its floor.
    AtLeastOne,
    /// One pick at its floor, and a sum no lower than the hardest pick's.
    #[default]
    AsGoodAsHardest,
    /// Two picks at their floors, and the same sum.
    TwoOrMore,
}

/// The rarities a base to finish a craft may have. Which of them have a
/// route is the engine's to say; the caller passes the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartRarity {
    /// Magic and rare (and white, which the count group rules out).
    NonUnique,
    Rare,
    Magic,
}

impl StartRarity {
    /// The site's `rarity` option (`magic` and `rare` measured, `nonunique`
    /// a static reading of the site's filter list, 2026-12-17).
    fn option(self) -> &'static str {
        match self {
            StartRarity::NonUnique => "nonunique",
            StartRarity::Rare => "rare",
            StartRarity::Magic => "magic",
        }
    }
}

/// What a search looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    /// A magic item carrying the picks; [`TradeSearch::both_slots`].
    Magic { both_slots: bool },
    /// A rare item with the one pick fractured.
    Fractured,
    /// A base to finish a craft whose targets are the picks.
    CraftStart {
        strength: StartStrength,
        rarity: StartRarity,
    },
}

/// One search: one link's worth of a selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseSearch {
    /// As the `Item Class:` line writes it (`Rings`).
    pub class: String,
    /// The base type (`Amethyst Ring`); `None` for any base of the class.
    pub base: Option<String>,
    pub item_level: Option<u32>,
    pub picks: Vec<TradePick>,
    pub mode: SearchMode,
}

/// What the query says about one pick.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TradeEntry {
    pub id: String,
    pub kind: Kind,
    pub floor: Option<u32>,
    /// The rarity weight at the floor.
    pub weight: StartWeight,
    /// The floor tier's minimum roll as the site values it (the first `#`'s
    /// minimum; the mean of the minimums for a two-`#` line); `None` for a
    /// modifier without a value. The count group's value floor.
    pub reference: Option<f64>,
    /// The top value: the maximum roll, as the site values it, of the best
    /// tier the pick can have at the item level (tier 1 with no item level);
    /// `None` for a modifier without a value.
    pub top: Option<f64>,
    /// The weight group's weight: the rarity weight over the top value (four
    /// significant digits), so a pick adds at most its rarity weight and no
    /// roll of a commoner modifier outweighs a rarer one at its floor.
    pub trade_weight: f64,
    pub stat_ids: Vec<String>,
}

/// The item level a selection's floors need: the highest item level any
/// pick's floor tier needs on the base's variant (a better tier needs more),
/// so that a search with no minimum of its own can ask for one. `None` with
/// no floor picked, and for an unknown class or base; a pick that is not a
/// modifier of the class, or whose floor is not a tier of the variant, adds
/// nothing.
pub fn suggested_item_level(class: &str, base: &str, picks: &[TradePick]) -> Option<u32> {
    let scope = TradeScope::Bases(vec![base.to_string()]);
    suggested_item_level_over(class, &scope, picks)
}

/// [`suggested_item_level`] over a scope: the highest level any pick's floor
/// needs on any of its variants. A modifier outside the ordinary pool counts
/// too, so a craft's targets no search can carry still raise the level.
pub fn suggested_item_level_over(
    class: &str,
    scope: &TradeScope,
    picks: &[TradePick],
) -> Option<u32> {
    let (data, parts) = parts_of(class, scope).ok()?;
    let variants = variants_of(&parts);
    picks
        .iter()
        .filter_map(|pick| {
            let floor = pick.floor?;
            let m = data.find_mod(&pick.id)?;
            variants
                .iter()
                .flat_map(|v| m.tiers_on(v))
                .filter(|t| t.tier == floor)
                .map(|t| t.ilvl)
                .max()
        })
        .max()
}

/// Whether one base, or one kind of base, can take a selection's picks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TradeFit {
    /// The base, or for any base the kind (`Armour and Evasion`).
    pub name: String,
    pub variant: &'static str,
    /// The picks it cannot roll at their floor at this item level, by id;
    /// empty when it takes them all.
    pub lacks: Vec<String>,
}

/// Which of a scope's bases or kinds can take every pick, with what the
/// others lack: one entry each, in order. Refused for an unknown class, base
/// or modifier, and for a modifier outside the ordinary pool.
pub fn trade_fits(
    class: &str,
    scope: &TradeScope,
    item_level: Option<u32>,
    picks: &[TradePick],
) -> Result<Vec<TradeFit>, String> {
    let (data, parts) = parts_of(class, scope)?;
    let level = level_or_all(item_level);
    let mods = picks
        .iter()
        .map(|p| Ok((ordinary_mod(data, &p.id)?, p.floor)))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(parts
        .into_iter()
        .map(|part| TradeFit {
            lacks: mods
                .iter()
                .filter(|(m, floor)| {
                    !m.tiers_on(part.variant)
                        .iter()
                        .any(|t| t.ilvl <= level && floor.is_none_or(|f| f == t.tier))
                })
                .map(|(m, _)| m.id.clone())
                .collect(),
            name: part.name,
            variant: part.variant,
        })
        .collect())
}

/// How *any base* of a class is searched for a selection's picks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyBase {
    /// One search by the class's category.
    Class {
        /// The variants that take every pick.
        fitting: Vec<&'static str>,
        /// The `equipment_filters` keys asked for: the defences every fitting
        /// kind has. Empty when every kind fits.
        defences: Vec<&'static str>,
        /// The kinds that cannot take every pick and that the site still
        /// shows, for the player to skip: a minimum cannot rule out a hybrid.
        skip: Vec<String>,
    },
    /// One search per base, these: some jewels fit, and no filter tells
    /// jewels apart.
    Each(Vec<String>),
}

/// Works out [`AnyBase`]; refused, with the reason, when no kind of base
/// takes every pick.
pub fn any_base(
    class: &str,
    item_level: Option<u32>,
    picks: &[TradePick],
) -> Result<AnyBase, String> {
    let data = class_of(class)?;
    let fits = trade_fits(class, &TradeScope::Any, item_level, picks)?;
    let (fitting, rest): (Vec<_>, Vec<_>) = fits.into_iter().partition(|f| f.lacks.is_empty());
    if fitting.is_empty() {
        // One pick no kind takes is the whole reason; otherwise they clash.
        let nowhere = picks
            .iter()
            .find(|p| rest.iter().all(|f| f.lacks.contains(&p.id)));
        return Err(match nowhere {
            Some(pick) => format!(
                "no {} base reaches {}{} at this item level",
                data.class,
                ordinary_mod(data, &pick.id)?.lines.join(" / "),
                pick.floor.map_or(String::new(), |f| format!(" at T{f}")),
            ),
            None => format!(
                "no {} base can roll all {} modifiers together: remove one",
                data.class,
                picks.len()
            ),
        });
    }
    let variants: Vec<&'static str> = fitting.iter().map(|f| f.variant).collect();
    if rest.is_empty() {
        return Ok(AnyBase::Class {
            fitting: variants,
            defences: Vec::new(),
            skip: Vec::new(),
        });
    }
    let armour = variants
        .iter()
        .all(|v| DEFENCES.iter().any(|(part, ..)| has_defence(v, part)));
    if !armour {
        let mut names: Vec<String> = Vec::new();
        for b in &data.bases {
            if variants.contains(&b.variant.as_str()) && !names.contains(&b.name) {
                names.push(b.name.clone());
            }
        }
        return Ok(AnyBase::Each(names));
    }
    let shared: Vec<_> = DEFENCES
        .iter()
        .filter(|(part, ..)| variants.iter().all(|v| has_defence(v, part)))
        .collect();
    Ok(AnyBase::Class {
        defences: shared.iter().map(|(_, key, _)| *key).collect(),
        skip: rest
            .into_iter()
            .filter(|f| shared.iter().all(|(part, ..)| has_defence(f.variant, part)))
            .map(|f| f.name)
            .collect(),
        fitting: variants,
    })
}

/// The trade query for a selection, with what it says about each pick.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TradeQuery {
    /// The site's search JSON: what goes after `?q=`, before encoding.
    pub query: Value,
    /// How many of the picks the item must carry.
    pub count: u32,
    /// Why that count, for the panel.
    pub count_line: String,
    pub entries: Vec<TradeEntry>,
    /// A search to finish a craft: the least the weight group's sum may be,
    /// the hardest pick's trade weight times its floor's value, rounded down
    /// to three significant digits. `None` when none is asked for.
    pub minimum_sum: Option<f64>,
    /// Why the strength's minimum sum is not asked for, when it is not.
    pub minimum_note: Option<String>,
    /// Any base: the kinds of base the site still shows that cannot take
    /// every pick ([`AnyBase::Class`]).
    pub skip: Vec<String>,
}

/// One end of a value pair, sorted: poe2db prints some high end first.
#[derive(Clone, Copy)]
enum End {
    Low,
    High,
}

/// A tier's value as the site reads it: one end of the first line's `#`s,
/// averaged when the line has two, as the site's weighted sum and a count
/// group's floor do (both measured on one stat: the owner, 2026-12-23).
fn tier_value(first_line: &str, values: &[[f64; 2]], end: End) -> Option<f64> {
    let hashes = first_line.matches('#').count().min(values.len());
    if hashes == 0 {
        return None;
    }
    let sum: f64 = values[..hashes]
        .iter()
        .map(|v| {
            let (low, high) = low_high(*v);
            match end {
                End::Low => low,
                End::High => high,
            }
        })
        .sum();
    let mean = sum / hashes as f64;
    (mean.abs() > 0.0).then_some(mean.abs())
}

/// The reference value of a tier: its minimum roll.
fn reference_value(first_line: &str, values: &[[f64; 2]]) -> Option<f64> {
    tier_value(first_line, values, End::Low)
}

/// The top value of a tier: its maximum roll.
fn top_value(first_line: &str, values: &[[f64; 2]]) -> Option<f64> {
    tier_value(first_line, values, End::High)
}

fn round_significant(x: f64, digits: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let scale = 10f64.powi(digits - 1 - x.abs().log10().floor() as i32);
    (x * scale).round() / scale
}

/// `x`, positive, rounded down to three significant digits: a minimum that a
/// base exactly at it still passes.
fn round_down(x: f64) -> f64 {
    let places = 2 - x.log10().floor() as i32;
    // The nudge keeps a value that is already round from losing a step to
    // its binary form.
    let cut = |scaled: f64| (scaled * (1.0 + 1e-12)).floor();
    if places >= 0 {
        let scale = 10f64.powi(places);
        cut(x * scale) / scale
    } else {
        let scale = 10f64.powi(-places);
        cut(x / scale) * scale
    }
}

/// A whole number as a JSON integer, so the link stays short.
fn number(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// The modifier `id` of the class, refused outside the ordinary pool.
fn ordinary_mod<'a>(data: &'a ClassData, id: &str) -> Result<&'a DataMod, String> {
    let m = data
        .find_mod(id)
        .ok_or_else(|| format!("{} has no modifier {id}", data.class))?;
    if m.section != Section::Normal {
        return Err(format!("{id} is not in the ordinary pool"));
    }
    Ok(m)
}

/// Each pick's entry on `variants`, every one of which takes it: its tiers
/// are the same on them all, its weight the lowest. `fractured` takes the
/// fractured stat ids.
fn entries_on(
    data: &ClassData,
    variants: &[&str],
    item_level: Option<u32>,
    picks: &[TradePick],
    fractured: bool,
) -> Result<Vec<TradeEntry>, String> {
    let level = level_or_all(item_level);
    let sides = |kind| -> Vec<Side> {
        variants
            .iter()
            .map(|v| Side::new(data, v, level, kind))
            .collect()
    };
    let (prefixes, suffixes) = (sides(Kind::Prefix), sides(Kind::Suffix));
    let mut entries: Vec<TradeEntry> = Vec::new();
    for pick in picks {
        if entries.iter().any(|e| e.id == pick.id) {
            return Err(format!("{} is picked twice", pick.id));
        }
        let m = ordinary_mod(data, &pick.id)?;
        let sides = match m.kind {
            Kind::Prefix => &prefixes,
            Kind::Suffix => &suffixes,
        };
        let weights = sides
            .iter()
            .map(|side| side.weight(data, &m.id, pick.floor))
            .collect::<Result<Vec<_>, _>>()?;
        let weight = lowest(weights).ok_or_else(|| format!("no base takes {}", m.id))?;
        let search_for = searchability(&data.class, &m.id, m.lines.len());
        if !search_for.searchable {
            return Err(format!(
                "{} cannot be searched on the trade site: {}",
                m.id,
                search_for.reason.unwrap_or_default()
            ));
        }
        let stat_ids = if fractured {
            if search_for.fractured.is_empty() {
                return Err(format!("{}: {NO_FRACTURED_STAT}", m.lines.join(" / ")));
            }
            search_for.fractured
        } else {
            search_for.ids
        };
        let tiers = variants.first().map_or(&[][..], |v| m.tiers_on(v));
        let tier = tiers
            .iter()
            .find(|t| t.tier == weight.floor)
            .ok_or_else(|| format!("{} has no tier {}", m.id, weight.floor))?;
        let first_line = m.lines.first();
        let reference = first_line.and_then(|line| reference_value(line, &tier.values));
        // The best tier the item level reaches (every tier with none).
        let best = tiers
            .iter()
            .filter(|t| t.ilvl <= level)
            .min_by_key(|t| t.tier)
            .unwrap_or(tier);
        let top = first_line.and_then(|line| top_value(line, &best.values));
        let trade_weight = round_significant(weight.weight / top.unwrap_or(1.0), 4);
        entries.push(TradeEntry {
            id: m.id.clone(),
            kind: m.kind,
            floor: pick.floor,
            weight,
            reference,
            top,
            trade_weight,
            stat_ids,
        });
    }
    Ok(entries)
}

/// What a query names: one base type, or a class by its category with the
/// defences its bases must have.
enum Target<'a> {
    Base(&'a str),
    Class {
        category: &'static str,
        defences: Vec<&'static str>,
    },
}

impl Target<'_> {
    /// The query on this target: `status`, `rarity`, the item level, the
    /// misc filters, each `true` or `false`, and the stat groups.
    fn query(
        &self,
        status: &str,
        rarity: &str,
        item_level: Option<u32>,
        misc: &[(&str, bool)],
        stats: Vec<Value>,
    ) -> Value {
        let mut type_filters = Map::new();
        type_filters.insert("rarity".to_string(), json!({ "option": rarity }));
        if let Some(level) = item_level {
            type_filters.insert("ilvl".to_string(), json!({ "min": level }));
        }
        let misc: Map<String, Value> = misc
            .iter()
            .map(|(key, on)| (key.to_string(), json!({ "option": on.to_string() })))
            .collect();
        let mut query = json!({
            "status": { "option": status },
            "stats": stats,
        });
        let mut filters = json!({ "misc_filters": { "filters": misc } });
        match self {
            Target::Base(name) => query["type"] = json!(name),
            Target::Class { category, defences } => {
                type_filters.insert("category".to_string(), json!({ "option": category }));
                if !defences.is_empty() {
                    let least: Map<String, Value> = defences
                        .iter()
                        .map(|key| (key.to_string(), json!({ "min": 1 })))
                        .collect();
                    filters["equipment_filters"] = json!({ "filters": least });
                }
            }
        }
        filters["type_filters"] = json!({ "filters": type_filters });
        query["filters"] = filters;
        json!({ "query": query })
    }
}

/// The filters of an entry for a count group: its value floor only where a
/// tier was chosen.
fn count_filters(entry: &TradeEntry) -> impl Iterator<Item = Value> + '_ {
    let floor = entry.floor.and(entry.reference);
    entry.stat_ids.iter().map(move |id| match floor {
        Some(least) => json!({ "id": id, "value": { "min": number(least) } }),
        None => json!({ "id": id }),
    })
}

/// The filters of an entry for a weight group.
fn weight_filters(entry: &TradeEntry) -> impl Iterator<Item = Value> + '_ {
    entry
        .stat_ids
        .iter()
        .map(|id| json!({ "id": id, "value": { "weight": number(entry.trade_weight) } }))
}

/// The magic or fractured search of [`base_query`] for one base.
pub fn trade_query(search: &TradeSearch) -> Result<TradeQuery, String> {
    base_query(&BaseSearch {
        class: search.class.clone(),
        base: Some(search.base.clone()),
        item_level: search.item_level,
        picks: search.picks.clone(),
        mode: if search.fractured {
            SearchMode::Fractured
        } else {
            SearchMode::Magic {
                both_slots: search.both_slots,
            }
        },
    })
}

/// The trade site's search for one base type, or for any base of the class,
/// in one of the three modes ([`SearchMode`]).
///
/// Refused, with the reason, for an unknown class or base, no pick, more
/// than [`MAX_TRADE_PICKS`], a modifier picked twice, one not in the base's
/// ordinary pool, a floor not reachable, or a modifier the site has no stat
/// for; a fractured search also for more than one pick and for a pick the
/// site lists no fractured stat for ([`NO_FRACTURED_STAT`]). Any base is
/// refused when no kind of base takes every pick, and when only some jewels
/// do: those are one search each ([`any_base`]).
pub fn base_query(search: &BaseSearch) -> Result<TradeQuery, String> {
    let data = class_of(&search.class)?;
    let base = match &search.base {
        Some(name) => Some(base_of(&search.class, name)?.1),
        None => None,
    };
    if search.picks.is_empty() {
        return Err("pick at least one modifier".to_string());
    }
    if search.picks.len() > MAX_TRADE_PICKS {
        return Err(format!(
            "at most {MAX_TRADE_PICKS} modifiers per search; {} are picked",
            search.picks.len()
        ));
    }
    let fractured = search.mode == SearchMode::Fractured;
    if fractured && search.picks.len() > 1 {
        return Err(format!(
            "a fractured search takes one modifier: remove {}",
            search.picks.len() - 1
        ));
    }
    let (target, variants, skip) = match base {
        Some(base) => (
            Target::Base(&base.name),
            vec![base.variant.as_str()],
            Vec::new(),
        ),
        None => match any_base(&search.class, search.item_level, &search.picks)? {
            AnyBase::Class {
                fitting,
                defences,
                skip,
            } => {
                let category = trade_category(&data.class)
                    .ok_or_else(|| format!("{} has no trade category", data.class))?;
                (Target::Class { category, defences }, fitting, skip)
            }
            AnyBase::Each(names) => {
                return Err(format!(
                    "only {} can roll these modifiers, and one search names one of them",
                    names.join(", ")
                ))
            }
        },
    };
    let entries = entries_on(data, &variants, search.item_level, &search.picks, fractured)?;
    let query = match search.mode {
        SearchMode::Magic { both_slots } => {
            magic_query(&target, search.item_level, entries, both_slots)
        }
        SearchMode::Fractured => {
            // One pick, checked above; a single-line modifier, as searchable.
            let text = ordinary_mod(data, &entries[0].id)?.lines.join(" / ");
            fractured_query(&target, search.item_level, entries, &text)
        }
        SearchMode::CraftStart { strength, rarity } => {
            craft_start_query(&target, search.item_level, entries, strength, rarity)?
        }
    };
    Ok(TradeQuery { skip, ..query })
}

/// The search for a magic item carrying the picked modifiers: a count group
/// (2 when the picks have a prefix and a suffix and *Both slots* is on, else
/// 1; a value floor only on a pick whose floor is a chosen tier) and a
/// weight group ranking by the trade weights, sorted by it.
fn magic_query(
    target: &Target,
    item_level: Option<u32>,
    entries: Vec<TradeEntry>,
    both_slots: bool,
) -> TradeQuery {
    let has = |kind: Kind| entries.iter().any(|e| e.kind == kind);
    let (count, count_line) = if has(Kind::Prefix) && has(Kind::Suffix) {
        if both_slots {
            (
                2,
                "Both slots: 2 of the chosen modifiers, so the item carries a chosen prefix and a chosen suffix.".to_string(),
            )
        } else {
            (
                1,
                "At least one: 1 of the chosen modifiers; the item may carry only one of them."
                    .to_string(),
            )
        }
    } else {
        let (sides, one) = if has(Kind::Prefix) {
            ("prefixes", "prefix")
        } else {
            ("suffixes", "suffix")
        };
        (
            1,
            format!("1 of the chosen modifiers: they are all {sides}, and a magic item holds one {one}."),
        )
    };
    let stats = vec![
        json!({
            "type": "count",
            "value": { "min": count },
            "filters": entries.iter().flat_map(count_filters).collect::<Vec<_>>(),
        }),
        json!({
            "type": "weight",
            "value": {},
            "filters": entries.iter().flat_map(weight_filters).collect::<Vec<_>>(),
        }),
    ];
    let mut query = target.query(
        "online",
        "magic",
        item_level,
        &[("corrupted", false)],
        stats,
    );
    query["sort"] = json!({ "statgroup.1": "desc" });
    TradeQuery {
        query,
        count,
        count_line,
        entries,
        minimum_sum: None,
        minimum_note: None,
        skip: Vec::new(),
    }
}

/// The search for a rare, fractured, uncorrupted item whose fractured
/// modifier is `entries`' one pick, `text` the pick's text: one stat group
/// over the pick's fractured ids (`and` for one id, a count of one for a
/// text the site lists under several), a value floor only for a chosen tier,
/// sorted by price. No weight group: one pick has nothing to rank. The
/// site's names, read in its filter list (2026-12-17): the `fractured.` stat
/// group, the misc filter `fractured_item` and the rarity `rare`. The owner
/// checked on the site, 2026-12-18, that its results honour this search for
/// one base.
fn fractured_query(
    target: &Target,
    item_level: Option<u32>,
    entries: Vec<TradeEntry>,
    text: &str,
) -> TradeQuery {
    let filters: Vec<Value> = entries.iter().flat_map(count_filters).collect();
    let group = if filters.len() == 1 {
        json!({ "type": "and", "filters": filters })
    } else {
        json!({ "type": "count", "value": { "min": 1 }, "filters": filters })
    };
    let mut query = target.query(
        "online",
        "rare",
        item_level,
        &[("fractured_item", true), ("corrupted", false)],
        vec![group],
    );
    query["sort"] = json!({ "price": "asc" });
    TradeQuery {
        query,
        count: 1,
        count_line: format!("The search asks for a rare item with {text} fractured."),
        entries,
        minimum_sum: None,
        minimum_note: None,
        skip: Vec::new(),
    }
}

/// The item states a base to finish a craft must not be in: spoilt
/// (corrupted, mirrored), or with a one-off the craft may still need already
/// used (static reading of the site's filter list, 2026-12-17; `corrupted`
/// measured).
const SPENT_STATES: [(&str, bool); 5] = [
    ("corrupted", false),
    ("mirrored", false),
    ("fractured_item", false),
    ("crafted", false),
    ("desecrated", false),
];

/// The search for a base to finish a craft whose targets are the picks: a
/// buyout or in-person listing (`available`) of the caller's rarity, in none
/// of [`SPENT_STATES`], with a count group over the picks at their floors
/// and a weight group whose sum has a minimum ([`minimum_sum`]), as the
/// strength asks. No `sort`: two links without one opened cheapest first,
/// the order wanted. That order, `available` and the weight group's minimum
/// are measured on those two links (the owner, 2026-12-23).
///
/// Refused where *two or more* cannot be met: with fewer than two stats
/// picked, or for magic items alone with every pick on one side.
fn craft_start_query(
    target: &Target,
    item_level: Option<u32>,
    entries: Vec<TradeEntry>,
    strength: StartStrength,
    rarity: StartRarity,
) -> Result<TradeQuery, String> {
    let asked = one_per_stat(&entries);
    let count = if strength == StartStrength::TwoOrMore {
        if entries.len() < 2 {
            return Err("two or more needs at least two modifiers picked".to_string());
        }
        if asked.len() < 2 {
            return Err(
                "the trade site reads the picked modifiers as one stat, so it cannot ask for two"
                    .to_string(),
            );
        }
        if rarity == StartRarity::Magic && entries.iter().all(|e| e.kind == entries[0].kind) {
            return Err(
                "two or more needs a prefix and a suffix: the search is for magic items, and one holds one of each"
                    .to_string(),
            );
        }
        2
    } else {
        1
    };
    let (minimum_sum, minimum_note) = match strength {
        StartStrength::AtLeastOne => (None, None),
        _ => match minimum_sum(&asked) {
            Ok(least) => (Some(least), None),
            Err(why) => (None, Some(why)),
        },
    };
    let least = match minimum_sum {
        Some(least) => json!({ "min": number(least) }),
        None => json!({}),
    };
    let stats = vec![
        json!({
            "type": "count",
            "value": { "min": count },
            "filters": asked.iter().flat_map(count_filters).collect::<Vec<_>>(),
        }),
        json!({
            "type": "weight",
            "value": least,
            "filters": asked.iter().flat_map(weight_filters).collect::<Vec<_>>(),
        }),
    ];
    let query = target.query(
        "available",
        rarity.option(),
        item_level,
        &SPENT_STATES,
        stats,
    );
    let carries = if count == 2 {
        "At least two of the chosen modifiers, each at its floor or better"
    } else {
        "At least one of the chosen modifiers, at its floor or better"
    };
    let worth = if minimum_sum.is_some() {
        ", and in all worth at least as much as the hardest one"
    } else {
        ""
    };
    Ok(TradeQuery {
        query,
        count,
        count_line: format!("{carries}{worth}."),
        entries,
        minimum_sum,
        minimum_note,
        skip: Vec::new(),
    })
}

/// The entries with those the site reads as one stat merged: a ring's
/// increased Rarity is a prefix and a suffix under one stat id, and asked
/// for twice, one modifier would count as two and be worth both. The merged
/// entry is either of them: the lower floor and the higher weight.
fn one_per_stat(entries: &[TradeEntry]) -> Vec<TradeEntry> {
    let mut asked: Vec<TradeEntry> = Vec::new();
    for e in entries {
        let Some(same) = asked.iter_mut().find(|a| a.stat_ids == e.stat_ids) else {
            asked.push(e.clone());
            continue;
        };
        if e.trade_weight > same.trade_weight {
            same.trade_weight = e.trade_weight;
        }
        if e.reference < same.reference {
            same.reference = e.reference;
        }
        // Any tier of one of them is no floor at all.
        same.floor = same.floor.and(e.floor);
        if e.weight.source == WeightSource::Default {
            same.weight.source = WeightSource::Default;
        }
    }
    asked
}

/// The least a base's weighted sum may be: the highest, over the picks, of
/// the trade weight times the floor's value, so that the hardest pick at its
/// floor passes alone. `Err` says why there is none: real and default
/// weights are not on one scale, and how the site counts a modifier with no
/// number in its line is not established.
pub fn minimum_sum(asked: &[TradeEntry]) -> Result<f64, String> {
    let default = |e: &TradeEntry| e.weight.source == WeightSource::Default;
    if asked.iter().any(default) && !asked.iter().all(default) {
        return Err("No minimum worth is asked for: some of the chosen modifiers have no known weight, so the hardest one cannot be told.".to_string());
    }
    let mut hardest = 0.0f64;
    for e in asked {
        let value = e.reference.ok_or(
            "No minimum worth is asked for: a chosen modifier has no number the trade site could add up.",
        )?;
        hardest = hardest.max(e.trade_weight * value);
    }
    Ok(round_down(hardest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weight(weight: f64, source: WeightSource) -> StartWeight {
        StartWeight {
            weight,
            source,
            floor: 1,
            odds: Odds::unknown("not under test"),
            reason: None,
        }
    }

    /// No shipped modifier has a real weight on one variant and a default on
    /// another; one that did is weighed by its real ones.
    #[test]
    fn the_lowest_weight_is_a_real_one_where_there_is_one() {
        let of = |weights: &[(f64, WeightSource)]| {
            let weights = weights.iter().map(|(w, s)| weight(*w, *s)).collect();
            lowest(weights).map(|w| (w.weight, w.source))
        };
        let (spawn, default) = (WeightSource::Spawn, WeightSource::Default);
        assert_eq!(
            of(&[(9.0, spawn), (DEFAULT_WEIGHT, default), (4.0, spawn)]),
            Some((4.0, spawn))
        );
        assert_eq!(
            of(&[(DEFAULT_WEIGHT, default)]),
            Some((DEFAULT_WEIGHT, default))
        );
        assert_eq!(of(&[]), None);
    }

    /// Down, never up, and a value already round stays.
    #[test]
    fn a_minimum_rounds_down_to_three_digits() {
        for (x, want) in [
            (133.98, 133.0),
            (0.013579, 0.0135),
            (12_399.0, 12_300.0),
            (0.29, 0.29),
            (1.15, 1.15),
            (100.0, 100.0),
            (99.99, 99.9),
        ] {
            assert_eq!(round_down(x), want, "{x}");
        }
    }
}
