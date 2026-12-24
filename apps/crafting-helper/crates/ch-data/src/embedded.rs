//! The data files, embedded at build time and parsed once, lazily: the index
//! on first use, each class file the first time that class is asked for.

use std::sync::OnceLock;

use ch_item::ItemClass;

use crate::model::{ClassData, Index};
use crate::overrides::WeightOverrides;
use crate::trade::TradeStats;

macro_rules! class_file {
    ($file:literal) => {
        (
            concat!("classes/", $file),
            include_str!(concat!("../../../data/classes/", $file)),
        )
    };
}

const INDEX_JSON: &str = include_str!("../../../data/index.json");

/// `data/trade-stats.json`: the trade site's stat ids for the class files'
/// modifiers (`tools/crafting_helper/trade_stats.py`).
pub const TRADE_STATS_JSON: &str = include_str!("../../../data/trade-stats.json");

const WEIGHT_OVERRIDES_JSON: &str = include_str!("../../../data/weight-overrides.json");

/// Every embedded class file: its path relative to `data/` and its text, in
/// `index.json`'s order.
pub const EMBEDDED_CLASSES: [(&str, &str); 28] = [
    class_file!("gloves.json"),
    class_file!("boots.json"),
    class_file!("helmets.json"),
    class_file!("body-armours.json"),
    class_file!("tower-shields.json"),
    class_file!("crest-shields.json"),
    class_file!("targes.json"),
    class_file!("quivers.json"),
    class_file!("bucklers.json"),
    class_file!("foci.json"),
    class_file!("wands.json"),
    class_file!("one-hand-maces.json"),
    class_file!("one-hand-swords.json"),
    class_file!("daggers.json"),
    class_file!("sceptres.json"),
    class_file!("spears.json"),
    class_file!("bows.json"),
    class_file!("staves.json"),
    class_file!("two-hand-maces.json"),
    class_file!("two-hand-swords.json"),
    class_file!("quarterstaves.json"),
    class_file!("crossbows.json"),
    class_file!("talismans.json"),
    class_file!("traps.json"),
    class_file!("belts.json"),
    class_file!("amulets.json"),
    class_file!("rings.json"),
    class_file!("jewels.json"),
];

static INDEX: OnceLock<Index> = OnceLock::new();
static TRADE_STATS: OnceLock<TradeStats> = OnceLock::new();
static CLASSES: [OnceLock<ClassData>; 28] = [const { OnceLock::new() }; 28];
static WEIGHT_OVERRIDES: OnceLock<WeightOverrides> = OnceLock::new();

/// The parsed `data/index.json`.
///
/// Panics if the embedded file does not parse: it is fixed at build time
/// and `embedded_classes_match_index` parses it.
pub fn index() -> &'static Index {
    INDEX.get_or_init(|| {
        serde_json::from_str(INDEX_JSON)
            .unwrap_or_else(|e| panic!("embedded data/index.json does not parse: {e}"))
    })
}

/// The parsed `data/trade-stats.json`.
///
/// Panics if the embedded file does not parse: it is fixed at build time
/// and the trade tests parse it.
pub fn trade_stats() -> &'static TradeStats {
    TRADE_STATS.get_or_init(|| {
        serde_json::from_str(TRADE_STATS_JSON)
            .unwrap_or_else(|e| panic!("embedded data/trade-stats.json does not parse: {e}"))
    })
}

/// The parsed `data/weight-overrides.json`.
///
/// Panics if the embedded file does not parse: it is fixed at build time
/// and `shipped_weight_overrides_fit_the_class_files` parses it.
pub fn weight_overrides() -> &'static WeightOverrides {
    WEIGHT_OVERRIDES.get_or_init(|| {
        serde_json::from_str(WEIGHT_OVERRIDES_JSON)
            .unwrap_or_else(|e| panic!("embedded data/weight-overrides.json does not parse: {e}"))
    })
}

/// The class file at `position` in [`EMBEDDED_CLASSES`], parsed on first
/// use, with its weight overrides applied and its essence-only modifiers
/// derived ([`ClassData::add_essence_only`]).
///
/// Panics on a file that does not parse or an override that does not fit
/// it: both are fixed at build time and the tests read every one.
pub fn embedded_class(position: usize) -> &'static ClassData {
    CLASSES[position].get_or_init(|| {
        let (file, text) = EMBEDDED_CLASSES[position];
        let mut data: ClassData = serde_json::from_str(text)
            .unwrap_or_else(|e| panic!("embedded data/{file} does not parse: {e}"));
        let overrides = weight_overrides();
        data.apply_overrides(&overrides.patches, &overrides.rows)
            .unwrap_or_else(|e| panic!("embedded data/{file}: {e}"));
        data.add_essence_only();
        data
    })
}

/// The data of `class`, matched on `ItemClass::as_str()` against the
/// index; `None` for `ItemClass::Other`, which is not in scope.
pub fn class_data(class: &ItemClass) -> Option<&'static ClassData> {
    if matches!(class, ItemClass::Other(_)) {
        return None;
    }
    class_data_by_name(class.as_str())
}

/// The data of the class named as the `Item Class:` line writes it.
pub fn class_data_by_name(name: &str) -> Option<&'static ClassData> {
    let entry = index().classes.iter().find(|c| c.class == name)?;
    let position = EMBEDDED_CLASSES
        .iter()
        .position(|(file, _)| *file == entry.file)?;
    Some(embedded_class(position))
}
