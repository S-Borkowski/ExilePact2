//! The crafting helper's modifier data, embedded from `apps/crafting-helper/data/`:
//! what a parsed item can roll, which tier a modifier on it is, and the rough
//! single-step odds of a currency outcome, or "unknown" where the weights are
//! not established.
//!
//! - [`index`], [`class_data`]: the embedded files, parsed once, lazily.
//! - [`variant_of`]: the item's variant, from its base type; unknown when the
//!   base type is missing or not in the data, never a guess.
//! - [`ClassData::valid_mods`], [`ClassData::mod_tiers`],
//!   [`ClassData::essences_for`], [`ClassData::liquids_for`]: what a variant
//!   and item level can roll, and which essences add a modifier at a floor.
//! - [`join`]: each explicit modifier of a parsed item matched to its data
//!   modifier and tier, or to its Bloodforged modifier.
//! - [`ClassData::bloodforged_on`], [`ClassData::find_bloodforged`],
//!   [`ClassData::bloodforged_of`]: what a forged Bloodmark may be on a
//!   variant, with no weight and in no pool.
//! - [`ClassData::add_essence_only`], [`essence_only_id`]: the modifiers only
//!   an essence or an alloy adds (a Perfect essence's own among them), loaded
//!   as the [`Section::Essence`] section so a craft can aim at one.
//! - [`add_odds`], [`removal_odds`], [`AFFIX_LIMITS`]: slots, pools and the
//!   chance of one random add or removal. A pool holding a tier with no real
//!   weight is unknown; a known chance says which weights it counted, in
//!   words and as data: poe2db's, from before 1.0 except on the classes 1.0
//!   added ([`CLASSES_SINCE_1_0`]), and another source's where a row of
//!   `weight-overrides.json` stands in for a placeholder or for a weight a
//!   patch changed ([`Pool::unweighed`], [`Pool::share`], [`WeightSources`],
//!   [`weight_overrides`]).
//! - [`start_weight`], [`trade_offer`], [`trade_query`],
//!   [`suggested_item_level`]: how rare a modifier is to roll on a base, what
//!   a base offers a trade search, the trade site's search query for a pick
//!   (no address, no league), and the item level the picked floors need.
//! - [`trade_offer_over`], [`trade_fits`], [`any_base`], [`base_query`]: the
//!   same over several bases or any base of the class, and the search for a
//!   base to finish a craft ([`SearchMode::CraftStart`]).
//!
//! ```
//! let text = "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: 76\n";
//! let item = ch_item::parse(text).unwrap();
//! let options = ch_data::AddOptions {
//!     side: Some(ch_data::Kind::Prefix),
//!     ..Default::default()
//! };
//! let odds = ch_data::add_odds(&item, "prefix-to-maximum-life", 8, &options);
//! assert!((odds.percent().unwrap() - 10.6).abs() < 0.1);
//! ```

mod embedded;
mod essence_only;
mod join;
mod lookup;
mod model;
mod odds;
mod overrides;
mod trade;

pub use embedded::{
    class_data, class_data_by_name, embedded_class, index, trade_stats, weight_overrides,
    EMBEDDED_CLASSES, TRADE_STATS_JSON,
};
pub use essence_only::essence_only_id;
pub use join::{
    join, join_one, BloodforgedMatch, Join, JoinResult, JoinedMod, Matched, TierRule, Unmatched,
};
pub use lookup::{same_lines, variant_of, EssenceFor, ValidMod, ValidMods, VariantUnknown};
pub use model::{
    low_high, Base, BloodforgedMod, ClassData, DataMod, Essence, EssenceMatch, Implicit, Index,
    IndexClass, Kind, Page, PageWeights, Section, Tier, WeightBasis, CLASSES_SINCE_1_0,
    PLACEHOLDER_WEIGHT,
};
pub use odds::{
    add_odds, affix_limits, item_affix_limits, removal_odds, AddOptions, AffixLimits,
    CountedSource, LimitClasses, LimitRow, Odds, Poe2dbWeights, Pool, PoolEntry, Removal,
    WeightSources, AFFIX_LIMITS, CONTEMPT_EXTRA_PREFIX_LINE, CONTEMPT_EXTRA_SUFFIX_LINE,
};
pub use overrides::{OverrideSource, PatchChange, WeightOverride, WeightOverrides, WeightPatch};
pub use trade::{
    any_base, base_query, minimum_sum, searchability, start_weight, start_weight_over,
    suggested_item_level, suggested_item_level_over, trade_category, trade_fits, trade_offer,
    trade_offer_over, trade_query, AnyBase, BaseSearch, OfferedMod, SearchMode, Searchability,
    StartRarity, StartStrength, StartWeight, TradeEntry, TradeFit, TradeOffer, TradeOfferOver,
    TradePick, TradeQuery, TradeScope, TradeSearch, TradeStat, TradeStats, WeightSource,
    DEFAULT_WEIGHT, MAX_TRADE_PICKS, NO_FRACTURED_STAT,
};
