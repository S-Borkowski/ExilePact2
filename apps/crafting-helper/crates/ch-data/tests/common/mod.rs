//! Expected numbers worked from the class files' own JSON text, never
//! through `ch-data`'s model or pools, so a test does not agree with a bug
//! in the code it checks. A data refresh moves them with the data.

#![allow(dead_code)]

use ch_data::{index, EMBEDDED_CLASSES, PLACEHOLDER_WEIGHT};
use serde_json::Value;

/// One tier row of the ordinary pool, as the class file holds it.
#[derive(Debug, Clone)]
pub struct Row {
    pub id: String,
    pub tier: u32,
    pub ilvl: u32,
    pub weight: u64,
}

/// The class file of `name` as JSON.
pub fn raw_class(name: &str) -> Value {
    let file = &index()
        .classes
        .iter()
        .find(|c| c.class == name)
        .unwrap_or_else(|| panic!("no class {name}"))
        .file;
    let (_, text) = EMBEDDED_CLASSES
        .iter()
        .find(|(f, _)| f == file)
        .unwrap_or_else(|| panic!("{file} not embedded"));
    serde_json::from_str(text).unwrap()
}

/// The class file of `name` read as `ch-data` reads it, but with no row of
/// `weight-overrides.json` applied: the pools as poe2db alone weighs them,
/// placeholders and all, for a test of what a placeholder does.
pub fn bare_class(name: &str) -> &'static ch_data::ClassData {
    Box::leak(Box::new(serde_json::from_value(raw_class(name)).unwrap()))
}

/// The fetch date of the page `variant` came from.
pub fn raw_fetched(name: &str, variant: &str) -> String {
    raw_class(name)["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["variant"] == variant)
        .unwrap_or_else(|| panic!("no page {name} {variant}"))["fetched"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The rows a random add on `side` of `variant` can roll at `item_level`.
pub fn raw_rows(name: &str, variant: &str, item_level: u32, side: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for m in raw_class(name)["mods"].as_array().unwrap() {
        if m["section"] != "normal" || m["kind"] != side {
            continue;
        }
        for t in m["tiers"][variant].as_array().into_iter().flatten() {
            let row = Row {
                id: m["id"].as_str().unwrap().to_string(),
                tier: t["tier"].as_u64().unwrap() as u32,
                ilvl: t["ilvl"].as_u64().unwrap() as u32,
                weight: t["weight"].as_u64().unwrap(),
            };
            if row.ilvl <= item_level {
                rows.push(row);
            }
        }
    }
    assert!(!rows.is_empty(), "{name} {variant} {side}");
    rows
}

/// `rows` under a Minimum Modifier Level: the tiers at or above it, and the
/// best tier of a modifier that has none there.
pub fn at_least_level(rows: &[Row], level: u32) -> Vec<Row> {
    rows.iter()
        .filter(|r| {
            let own = || rows.iter().filter(|o| o.id == r.id);
            r.ilvl >= level || (own().all(|o| o.ilvl < level) && own().all(|o| o.tier >= r.tier))
        })
        .cloned()
        .collect()
}

pub fn total(rows: &[Row]) -> u64 {
    rows.iter().map(|r| r.weight).sum()
}

/// The weight of `id`'s tiers at `floor` or better.
pub fn hits(rows: &[Row], id: &str, floor: u32) -> u64 {
    let counted: Vec<u64> = rows
        .iter()
        .filter(|r| r.id == id && r.tier <= floor)
        .map(|r| r.weight)
        .collect();
    assert!(!counted.is_empty(), "no row of {id} at T{floor} or better");
    counted.iter().sum()
}

pub fn placeholders(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|r| r.weight == u64::from(PLACEHOLDER_WEIGHT))
        .count()
}

/// One tier of a modifier on a variant, as the class file holds it.
pub fn raw_tier(name: &str, variant: &str, id: &str, tier: u32) -> Value {
    raw_class(name)["mods"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .unwrap_or_else(|| panic!("{name} has no {id}"))["tiers"][variant]
        .as_array()
        .and_then(|tiers| tiers.iter().find(|t| t["tier"] == tier))
        .unwrap_or_else(|| panic!("{name} {variant} {id} has no T{tier}"))
        .clone()
}

/// The item level a tier needs.
pub fn raw_level(name: &str, variant: &str, id: &str, tier: u32) -> u32 {
    raw_tier(name, variant, id, tier)["ilvl"].as_u64().unwrap() as u32
}

/// The two ends of a tier's first value, as the class file writes them.
pub fn raw_pair(name: &str, variant: &str, id: &str, tier: u32) -> [f64; 2] {
    let pair = &raw_tier(name, variant, id, tier)["values"][0];
    [pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap()]
}

/// The basis of a chance worked from poe2db's weights.
pub fn weight_basis(hits: u64, total: u64, fetched: &str) -> String {
    format!("{hits} of {total} weight, pre-1.0 weights from poe2db fetched {fetched}")
}
