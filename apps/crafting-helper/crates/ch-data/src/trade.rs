//! Starting a craft from a bought base: how rare each ordinary modifier is to
//! roll on a base (its start weight), the modifiers a base offers a trade
//! search, and the trade site's search query for a pick of them.
//!
//! Pure and offline: the query is a `serde_json::Value`; the address, the
//! league and the link are the app's (`ch-app`), and nothing here talks to
//! the trade site. The stat ids come from `data/trade-stats.json`, written by
//! `tools/crafting_helper/trade_stats.py` from the site's public stat list.
//!
//! Two searches: a magic item carrying the picks (the default), and a rare
//! item with one pick fractured, searched by the pick's fractured stat id as
//! the mapping ships it (never made by renaming the explicit id's prefix).
//! Whether a fractured modifier also matches its explicit id is not
//! established; that the fractured search returns what it should is not
//! verified on the site's results.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::embedded::{class_data_by_name, trade_stats};
use crate::model::{low_high, ClassData, Kind, Section, WeightBasis};
use crate::odds::{Odds, Pool};

/// The most modifiers one search may carry.
pub const MAX_TRADE_PICKS: usize = 8;

/// The weight of a modifier whose odds are unknown: every modifier of its
/// side then, as one tier without a real weight leaves the whole side
/// unknown.
pub const DEFAULT_WEIGHT: f64 = 1.0;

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
    /// From the data's spawn weights (poe2db's, from before 1.0, or an
    /// override's).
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

/// One modifier a base offers the search.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferedMod<'a> {
    pub id: &'a str,
    pub kind: Kind,
    pub lines: &'a [String],
    /// The reachable tier numbers, best first.
    pub tiers: Vec<u32>,
    /// The start weight at "any tier".
    pub weight: StartWeight,
    pub search: Searchability,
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

fn base_of(
    class: &str,
    base: &str,
) -> Result<(&'static ClassData, &'static crate::model::Base), String> {
    let data =
        class_data_by_name(class).ok_or_else(|| format!("no data for item class {class}"))?;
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
    let variant = found.variant.as_str();
    let level = level_or_all(item_level);
    let mut offer = TradeOffer {
        class: data.class.as_str(),
        base: found.name.as_str(),
        variant,
        item_level,
        prefixes: Vec::new(),
        suffixes: Vec::new(),
    };
    for kind in [Kind::Prefix, Kind::Suffix] {
        let side = Side::new(data, variant, level, kind);
        let mut mods = Vec::new();
        for entry in &side.pool.entries {
            let Some(m) = data.find_mod(entry.id) else {
                continue;
            };
            let mut tiers: Vec<u32> = entry.tiers.iter().map(|t| t.tier).collect();
            tiers.sort_unstable();
            mods.push(OfferedMod {
                id: m.id.as_str(),
                kind,
                lines: &m.lines,
                tiers,
                weight: side.weight(data, entry.id, None)?,
                search: searchability(&data.class, entry.id, m.lines.len()),
            });
        }
        match kind {
            Kind::Prefix => offer.prefixes = mods,
            Kind::Suffix => offer.suffixes = mods,
        }
    }
    Ok(offer)
}

/// One modifier the player wants: a data modifier id and its floor (a tier
/// number; `None` for any tier).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradePick {
    pub id: String,
    pub floor: Option<u32>,
}

/// The panel's selection, as the query needs it.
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
    let (data, base) = base_of(class, base).ok()?;
    picks
        .iter()
        .filter_map(|pick| {
            let floor = pick.floor?;
            let m = data.find_mod(&pick.id)?;
            m.tiers_on(&base.variant)
                .iter()
                .find(|t| t.tier == floor)
                .map(|t| t.ilvl)
        })
        .max()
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
}

/// One end of a value pair, sorted: poe2db prints some high end first.
#[derive(Clone, Copy)]
enum End {
    Low,
    High,
}

/// A tier's value as the site reads it: one end of the first line's `#`s,
/// averaged when the line has two.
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

/// A whole number as a JSON integer, so the link stays short.
fn number(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// The trade site's search for a magic item of the selection's base
/// carrying the picked modifiers: a count group (2 when the picks have a
/// prefix and a suffix and *Both slots* is on, else 1; a value floor only on
/// a pick whose floor is a chosen tier) and a weight group ranking by the
/// trade weights, sorted by it. Refused, with the reason, for an unknown
/// class or base, no pick, more than [`MAX_TRADE_PICKS`], a modifier picked
/// twice, one not in the base's ordinary pool, a floor not reachable, or a
/// modifier the site has no stat for.
///
/// With [`TradeSearch::fractured`], the search is [`fractured_query`]'s
/// instead: the same checks, one pick only, and a pick the site lists no
/// fractured stat for is refused ([`NO_FRACTURED_STAT`]).
pub fn trade_query(search: &TradeSearch) -> Result<TradeQuery, String> {
    let (data, base) = base_of(&search.class, &search.base)?;
    if search.picks.is_empty() {
        return Err("pick at least one modifier".to_string());
    }
    if search.picks.len() > MAX_TRADE_PICKS {
        return Err(format!(
            "at most {MAX_TRADE_PICKS} modifiers per search; {} are picked",
            search.picks.len()
        ));
    }
    if search.fractured && search.picks.len() > 1 {
        return Err(format!(
            "a fractured search takes one modifier: remove {}",
            search.picks.len() - 1
        ));
    }
    let variant = base.variant.as_str();
    let level = level_or_all(search.item_level);
    let prefixes = Side::new(data, variant, level, Kind::Prefix);
    let suffixes = Side::new(data, variant, level, Kind::Suffix);
    let mut entries: Vec<TradeEntry> = Vec::new();
    for pick in &search.picks {
        if entries.iter().any(|e| e.id == pick.id) {
            return Err(format!("{} is picked twice", pick.id));
        }
        let m = data
            .find_mod(&pick.id)
            .ok_or_else(|| format!("{} has no modifier {}", data.class, pick.id))?;
        if m.section != Section::Normal {
            return Err(format!("{} is not in the ordinary pool", pick.id));
        }
        let side = match m.kind {
            Kind::Prefix => &prefixes,
            Kind::Suffix => &suffixes,
        };
        let weight = side.weight(data, &m.id, pick.floor)?;
        let search_for = searchability(&data.class, &m.id, m.lines.len());
        if !search_for.searchable {
            return Err(format!(
                "{} cannot be searched on the trade site: {}",
                m.id,
                search_for.reason.unwrap_or_default()
            ));
        }
        let stat_ids = if search.fractured {
            if search_for.fractured.is_empty() {
                return Err(format!("{}: {NO_FRACTURED_STAT}", m.lines.join(" / ")));
            }
            search_for.fractured
        } else {
            search_for.ids
        };
        let tier = m
            .tiers_on(variant)
            .iter()
            .find(|t| t.tier == weight.floor)
            .ok_or_else(|| format!("{} has no tier {} on {variant}", m.id, weight.floor))?;
        let first_line = m.lines.first();
        let reference = first_line.and_then(|line| reference_value(line, &tier.values));
        // The best tier the item level reaches (every tier with none).
        let best = m
            .tiers_on(variant)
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
    if search.fractured {
        // One pick, checked above; a single-line modifier, as searchable.
        let text = data
            .find_mod(&entries[0].id)
            .map(|m| m.lines.join(" / "))
            .unwrap_or_default();
        return Ok(fractured_query(
            &base.name,
            search.item_level,
            entries,
            &text,
        ));
    }

    let has = |kind: Kind| entries.iter().any(|e| e.kind == kind);
    let (count, count_line) = if has(Kind::Prefix) && has(Kind::Suffix) {
        if search.both_slots {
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

    let mut count_filters = Vec::new();
    let mut weight_filters = Vec::new();
    for e in &entries {
        for id in &e.stat_ids {
            let mut filter = Map::new();
            filter.insert("id".to_string(), json!(id));
            if let (Some(_), Some(reference)) = (e.floor, e.reference) {
                filter.insert("value".to_string(), json!({ "min": number(reference) }));
            }
            count_filters.push(Value::Object(filter));
            weight_filters.push(json!({ "id": id, "value": { "weight": number(e.trade_weight) } }));
        }
    }
    let mut type_filters = Map::new();
    type_filters.insert("rarity".to_string(), json!({ "option": "magic" }));
    if let Some(level) = search.item_level {
        type_filters.insert("ilvl".to_string(), json!({ "min": level }));
    }
    let query = json!({
        "query": {
            "status": { "option": "online" },
            "type": base.name,
            "stats": [
                { "type": "count", "value": { "min": count }, "filters": count_filters },
                { "type": "weight", "value": {}, "filters": weight_filters },
            ],
            "filters": {
                "type_filters": { "filters": type_filters },
                "misc_filters": { "filters": { "corrupted": { "option": "false" } } },
            },
        },
        "sort": { "statgroup.1": "desc" },
    });
    Ok(TradeQuery {
        query,
        count,
        count_line,
        entries,
    })
}

/// The trade site's search for a rare, fractured, uncorrupted item of the
/// base whose fractured modifier is `entries`' one pick, `text` the pick's
/// text: one stat group over the pick's fractured ids (`and` for one id, a
/// count of one for a text the site lists under several), a value floor only
/// for a chosen tier, sorted by price. No weight group: one pick has nothing
/// to rank. The site's names, read in its filter list (2026-12-17): the
/// `fractured.` stat group, the misc filter `fractured_item` and the rarity
/// `rare`. The owner checked on the site, 2026-12-18, that its results
/// honour this search.
fn fractured_query(
    base: &str,
    item_level: Option<u32>,
    entries: Vec<TradeEntry>,
    text: &str,
) -> TradeQuery {
    let entry = &entries[0];
    let filters: Vec<Value> = entry
        .stat_ids
        .iter()
        .map(|id| {
            let mut filter = Map::new();
            filter.insert("id".to_string(), json!(id));
            if let (Some(_), Some(reference)) = (entry.floor, entry.reference) {
                filter.insert("value".to_string(), json!({ "min": number(reference) }));
            }
            Value::Object(filter)
        })
        .collect();
    let group = if filters.len() == 1 {
        json!({ "type": "and", "filters": filters })
    } else {
        json!({ "type": "count", "value": { "min": 1 }, "filters": filters })
    };
    let mut type_filters = Map::new();
    type_filters.insert("rarity".to_string(), json!({ "option": "rare" }));
    if let Some(level) = item_level {
        type_filters.insert("ilvl".to_string(), json!({ "min": level }));
    }
    let query = json!({
        "query": {
            "status": { "option": "online" },
            "type": base,
            "stats": [group],
            "filters": {
                "type_filters": { "filters": type_filters },
                "misc_filters": { "filters": {
                    "fractured_item": { "option": "true" },
                    "corrupted": { "option": "false" },
                } },
            },
        },
        "sort": { "price": "asc" },
    });
    TradeQuery {
        query,
        count: 1,
        count_line: format!("The search asks for a rare item with {text} fractured."),
        entries,
    }
}
