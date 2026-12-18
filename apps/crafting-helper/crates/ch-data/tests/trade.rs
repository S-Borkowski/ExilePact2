//! The trade module against the embedded data (2026-12-17 extraction) and
//! the embedded trade stat mapping (`data/trade-stats.json`, 2026-12-17):
//! start weights, the modifiers a base offers, and the trade query.

mod common;

use ch_data::{
    class_data_by_name, start_weight, suggested_item_level, trade_offer, trade_query, trade_stats,
    ClassData, Kind, Odds, StartWeight, TradePick, TradeQuery, TradeSearch, WeightSource,
    DEFAULT_WEIGHT, MAX_TRADE_PICKS, NO_FRACTURED_STAT,
};
use common::{bare_class, hits, raw_fetched, raw_level, raw_pair, raw_rows, total, weight_basis};
use serde_json::{json, Value};

fn class(name: &str) -> &'static ClassData {
    class_data_by_name(name).unwrap_or_else(|| panic!("no data for {name}"))
}

fn weight(
    class_name: &str,
    variant: &str,
    level: Option<u32>,
    id: &str,
    floor: Option<u32>,
) -> StartWeight {
    start_weight(class(class_name), variant, level, id, floor)
        .unwrap_or_else(|why| panic!("{class_name} {id}: {why}"))
}

fn pick(id: &str, floor: Option<u32>) -> TradePick {
    TradePick {
        id: id.to_string(),
        floor,
    }
}

fn search(class: &str, base: &str, item_level: Option<u32>, picks: Vec<TradePick>) -> TradeSearch {
    TradeSearch {
        class: class.to_string(),
        base: base.to_string(),
        item_level,
        picks,
        both_slots: true,
        fractured: false,
    }
}

fn fractured(
    class: &str,
    base: &str,
    item_level: Option<u32>,
    picks: Vec<TradePick>,
) -> TradeSearch {
    TradeSearch {
        fractured: true,
        ..search(class, base, item_level, picks)
    }
}

fn query(s: &TradeSearch) -> TradeQuery {
    trade_query(s).unwrap_or_else(|why| panic!("refused: {why}"))
}

fn group(q: &TradeQuery, index: usize) -> &Value {
    &q.query["query"]["stats"][index]
}

fn filter_ids(group: &Value) -> Vec<&str> {
    group["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap())
        .collect()
}

const RING_LIFE: &str = "prefix-to-maximum-life";
const RING_ACCURACY: &str = "prefix-to-accuracy-rating";
const RING_COLD_RES: &str = "suffix-to-cold-resistance";

/// A ring prefix's weight at `floor` or better and the whole side's, at
/// item level 82, from the class file's JSON.
fn ring_weights(id: &str, floor: u32) -> (u64, u64) {
    let rows = raw_rows("Rings", "all", 82, "prefix");
    (hits(&rows, id, floor), total(&rows))
}

/// A tier's lower and higher roll, whichever comes first in the file.
fn rolls(class: &str, variant: &str, id: &str, tier: u32) -> (f64, f64) {
    let [a, b] = raw_pair(class, variant, id, tier);
    (a.min(b), a.max(b))
}

/// The number of the worst ring life tier.
fn worst_life() -> u32 {
    let tiers = class("Rings").mod_tiers(RING_LIFE, "all").unwrap();
    tiers.iter().map(|t| t.tier).max().unwrap()
}

// Baseline -----------------------------------------------------------------

/// Pinned before the trade module existed: the Rings `all` prefix pool at
/// item level 82 and maximum Life at tier 1 of it. The trade module reads
/// this pool and must leave it as it was.
#[test]
fn trade_baseline_add_pool_odds_are_unchanged() {
    let rings = class("Rings");
    let pool = rings.add_pool("all", 82, &[Kind::Prefix], &[], None);
    match pool.odds(RING_LIFE, 1) {
        Odds::Known {
            hits, total, basis, ..
        } => {
            let (want, whole) = ring_weights(RING_LIFE, 1);
            assert_eq!((hits, total), (want, whole));
            let fetched = raw_fetched("Rings", "all");
            assert_eq!(basis, weight_basis(want, whole, &fetched));
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    match pool.odds(RING_ACCURACY, 1) {
        Odds::Known { hits, total, .. } => {
            assert_eq!((hits, total), ring_weights(RING_ACCURACY, 1))
        }
        other => panic!("expected known odds, got {other:?}"),
    }
}

// Start weights -------------------------------------------------------------

#[test]
fn start_weight_is_higher_for_a_rarer_modifier() {
    let accuracy = weight("Rings", "all", Some(82), RING_ACCURACY, Some(1));
    let life = weight("Rings", "all", Some(82), RING_LIFE, Some(1));
    assert_eq!(accuracy.source, WeightSource::Spawn);
    assert_eq!(life.source, WeightSource::Spawn);
    assert!(accuracy.reason.is_none() && life.reason.is_none());
    // A 1-in-N add: total over hits.
    let (life_hits, whole) = ring_weights(RING_LIFE, 1);
    let (accuracy_hits, _) = ring_weights(RING_ACCURACY, 1);
    assert!(accuracy_hits < life_hits);
    let one_in = |hits: u64| whole as f64 / hits as f64;
    assert!((life.weight - one_in(life_hits)).abs() < 1e-9, "{life:?}");
    assert!(
        (accuracy.weight - one_in(accuracy_hits)).abs() < 1e-9,
        "{accuracy:?}"
    );
    // Same side, same pool: rarer by the ratio of the two weights.
    let ratio = life_hits as f64 / accuracy_hits as f64;
    assert!((accuracy.weight / life.weight - ratio).abs() < 1e-9);
}

#[test]
fn start_weight_scales_with_the_floor() {
    let any = weight("Rings", "all", Some(82), RING_LIFE, None);
    let t3 = weight("Rings", "all", Some(82), RING_LIFE, Some(3));
    let t1 = weight("Rings", "all", Some(82), RING_LIFE, Some(1));
    // "Any tier" is the worst reachable tier: every tier counts.
    assert_eq!(any.floor, worst_life());
    let (every, whole) = ring_weights(RING_LIFE, worst_life());
    assert!(
        (any.weight - whole as f64 / every as f64).abs() < 1e-9,
        "{any:?}"
    );
    assert!(any.weight < t3.weight && t3.weight < t1.weight);
    // An item level narrows what is reachable: just below tier 1's level,
    // tier 1 is refused rather than weighed as impossible.
    let below = raw_level("Rings", "all", RING_LIFE, 1) - 1;
    let refused = start_weight(class("Rings"), "all", Some(below), RING_LIFE, Some(1)).unwrap_err();
    assert!(refused.contains("T1"), "{refused}");
    // No item level: every tier reachable, the same as the data's highest
    // tier level.
    let open = weight("Rings", "all", None, RING_LIFE, Some(1));
    assert!((open.weight - t1.weight).abs() < 1e-9);
}

#[test]
fn start_weight_without_spawn_weights_uses_the_default_and_says_why() {
    // Every jewel page is not established: no modifier on the base has a
    // spawn weight, so the default is 1.0, labelled, with the reason.
    let jewels = class("Jewels");
    let variant = jewels.variant_for_base("Sapphire").unwrap();
    let offer = trade_offer("Jewels", "Sapphire", None).unwrap();
    let first = &offer.prefixes[0];
    let jewel = weight("Jewels", variant, None, first.id, None);
    assert_eq!(jewel.source, WeightSource::Default);
    assert_eq!(jewel.weight, 1.0);
    let reason = jewel.reason.as_deref().unwrap();
    assert!(reason.contains("no established spawn weights"), "{reason}");
    assert!(matches!(jewel.odds, Odds::Unknown { .. }));

    // A spawn page where some suffix tiers carry poe2db's placeholder (the
    // rings' class file without the shipped rows): every suffix of the base
    // is unknown, whether the placeholder is its own (cast speed) or
    // another's (cold resistance), and takes the default.
    let bare = bare_class("Rings");
    let cast_speed =
        start_weight(bare, "all", Some(82), "suffix-increased-cast-speed", None).unwrap();
    assert_eq!(cast_speed.source, WeightSource::Default);
    let reason = cast_speed.reason.as_deref().unwrap();
    assert!(reason.contains("no real weight"), "{reason}");
    assert!(reason.contains("the default is 1.0"), "{reason}");
    assert_eq!(cast_speed.weight, DEFAULT_WEIGHT);
    let cold = start_weight(bare, "all", Some(82), RING_COLD_RES, None).unwrap();
    assert_eq!(cold.source, WeightSource::Default);
    assert_eq!(cold.weight, DEFAULT_WEIGHT);
    assert_eq!(cold.reason, cast_speed.reason);
    // The shipped rows give cast speed Craft of Exile 2's weights, so the
    // rings' suffixes, as the app offers them, have spawn weights.
    let rings = trade_offer("Rings", "Amethyst Ring", Some(82)).unwrap();
    let all = |mods: &[ch_data::OfferedMod], source| mods.iter().all(|m| m.weight.source == source);
    assert!(all(&rings.suffixes, WeightSource::Spawn));
    assert!(all(&rings.prefixes, WeightSource::Spawn));

    // Negative control: an ordinary ring modifier is not defaulted.
    let life = weight("Rings", "all", Some(82), RING_LIFE, None);
    assert_eq!(life.source, WeightSource::Spawn);
}

// The offer -------------------------------------------------------------

#[test]
fn trade_offer_lists_the_ordinary_pool_with_its_searchability() {
    let offer = trade_offer("Gloves", "Ancient Mitts", Some(82)).unwrap();
    assert_eq!(offer.variant, "str");
    let gloves = class("Gloves");
    for m in offer.prefixes.iter().chain(&offer.suffixes) {
        let data = gloves.find_mod(m.id).unwrap();
        assert_eq!(data.section, ch_data::Section::Normal, "{}", m.id);
        assert!(!m.tiers.is_empty());
        assert!(m.weight.weight > 0.0);
        assert_eq!(m.search.searchable, !m.search.ids.is_empty(), "{}", m.id);
        assert_eq!(m.search.searchable, m.search.reason.is_none(), "{}", m.id);
    }
    assert!(offer.prefixes.iter().all(|m| m.kind == Kind::Prefix));
    assert!(offer.suffixes.iter().all(|m| m.kind == Kind::Suffix));
    let hybrid = offer
        .prefixes
        .iter()
        .find(|m| m.id == "prefix-increased-armour-2")
        .unwrap();
    assert!(!hybrid.search.searchable);
    assert_eq!(hybrid.search.reason.as_deref(), Some("hybrid"));

    assert!(trade_offer("Gloves", "Amethyst Ring", None).is_err());
    assert!(trade_offer("Not A Class", "Ancient Mitts", None).is_err());
}

// The trade query ----------------------------------------------------------

#[test]
fn trade_query_has_magic_rarity_the_base_and_one_entry_per_modifier() {
    let s = search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, None), pick(RING_COLD_RES, Some(1))],
    );
    let q = query(&s);
    let v = &q.query;
    assert_eq!(v["query"]["status"]["option"], "online");
    assert_eq!(v["query"]["type"], "Amethyst Ring");
    let filters = &v["query"]["filters"];
    assert_eq!(
        filters["type_filters"]["filters"]["rarity"]["option"],
        "magic"
    );
    assert_eq!(filters["type_filters"]["filters"]["ilvl"]["min"], 82);
    assert_eq!(
        filters["misc_filters"]["filters"]["corrupted"]["option"],
        "false"
    );
    assert_eq!(v["sort"], json!({"statgroup.1": "desc"}));
    assert_eq!(v["query"]["stats"].as_array().unwrap().len(), 2);
    assert_eq!(group(&q, 0)["type"], "count");
    assert_eq!(group(&q, 1)["type"], "weight");
    assert_eq!(group(&q, 1)["value"], json!({}));

    let stats = trade_stats();
    let life_ids = stats.ids("Rings", RING_LIFE).unwrap();
    let cold_ids = stats.ids("Rings", RING_COLD_RES).unwrap();
    let expected: Vec<&str> = life_ids
        .iter()
        .chain(cold_ids)
        .map(String::as_str)
        .collect();
    assert_eq!(filter_ids(group(&q, 0)), expected);
    assert_eq!(filter_ids(group(&q, 1)), expected);
    assert_eq!(q.entries.len(), 2);
    assert_eq!(q.entries[0].stat_ids, *life_ids);
    assert_eq!(
        q.entries[0].reference,
        Some(rolls("Rings", "all", RING_LIFE, worst_life()).0),
        "the worst life tier's minimum"
    );
    assert_eq!(q.entries[0].weight.source, WeightSource::Spawn);
    // Cold resistance's pool holds cast speed, weighed by Craft of Exile 2.
    assert_eq!(q.entries[1].weight.source, WeightSource::Spawn);

    // No item level: no ilvl filter.
    let open = query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(RING_LIFE, None)],
    ));
    assert!(open.query["query"]["filters"]["type_filters"]["filters"]
        .get("ilvl")
        .is_none());

    // A duplicate trade text (`# to all Attributes` on rings) keeps every
    // id, in the same group.
    let id = "suffix-to-all-attributes";
    let ids = stats.ids("Rings", id).unwrap();
    assert!(ids.len() > 1, "{ids:?}");
    let q = query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(id, None)],
    ));
    assert_eq!(filter_ids(group(&q, 0)), filter_ids(group(&q, 1)));
    assert_eq!(
        filter_ids(group(&q, 0)),
        ids.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

#[test]
fn trade_query_weights_are_ordered_by_spawn_rarity() {
    let q = query(&search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, Some(1)), pick(RING_ACCURACY, Some(1))],
    ));
    let life = &q.entries[0];
    let accuracy = &q.entries[1];
    // The rarer modifier carries the higher rarity weight.
    assert!(accuracy.weight.weight > life.weight.weight);
    // The trade weight is the rarity weight over the top value (the best
    // reachable tier's maximum roll), so a large-valued modifier is not
    // ranked by its value alone; the reference (the floor tier's minimum
    // roll) stays the count group's value floor.
    for (e, id) in [(life, RING_LIFE), (accuracy, RING_ACCURACY)] {
        let (low, high) = rolls("Rings", "all", id, 1);
        assert_eq!((e.reference, e.top), (Some(low), Some(high)), "{id}");
    }
    for e in [life, accuracy] {
        let expected = e.weight.weight / e.top.unwrap();
        assert!((e.trade_weight - expected).abs() / expected < 1e-3, "{e:?}");
    }
    let weights: Vec<f64> = group(&q, 1)["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["value"]["weight"].as_f64().unwrap())
        .collect();
    assert_eq!(weights, vec![life.trade_weight, accuracy.trade_weight]);

    // Two-# lines: the reference is the mean of the two minimums, the top
    // value the mean of the two maximums.
    let adds = class("Rings")
        .find_mod("prefix-adds-to-cold-damage-to-attacks")
        .unwrap();
    let t1 = &adds.tiers_on("all")[0];
    let q = query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick("prefix-adds-to-cold-damage-to-attacks", Some(t1.tier))],
    ));
    assert_eq!(
        q.entries[0].reference,
        Some((t1.values[0][0] + t1.values[1][0]) / 2.0)
    );
    assert_eq!(
        q.entries[0].top,
        Some((t1.values[0][1] + t1.values[1][1]) / 2.0)
    );

    // Any tier with no item level: the reference is the worst tier's
    // minimum, the top value tier 1's maximum.
    let q = query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(RING_LIFE, None)],
    ));
    let (low, _) = rolls("Rings", "all", RING_LIFE, worst_life());
    let (_, high) = rolls("Rings", "all", RING_LIFE, 1);
    assert_eq!(q.entries[0].reference, Some(low));
    assert_eq!(q.entries[0].top, Some(high));
}

/// poe2db prints some ranges high end first (the "reduced" lines, since
/// 1.0). Either way round, a tier's minimum is its lower end and its maximum
/// the higher one, and a roll between them joins.
#[test]
fn reversed_range_reads_as_its_sorted_pair() {
    const CHARM: &str = "suffix-reduced-charm-charges-used";
    const LIFE: &str = "prefix-to-maximum-life";
    let belts = class("Belts");
    let base = belts.bases[0].name.as_str();
    let t1 = |id: &str| query(&search("Belts", base, None, vec![pick(id, Some(1))]));

    let [first, second] = raw_pair("Belts", "all", CHARM, 1);
    assert!(first > second, "printed high end first: {first} {second}");
    let q = t1(CHARM);
    assert_eq!(q.entries[0].reference, Some(second));
    assert_eq!(q.entries[0].top, Some(first));
    let floor = &group(&q, 0)["filters"][0]["value"]["min"];
    assert_eq!(floor.as_f64(), Some(second));

    // Control: a pair printed low end first reads the same way.
    let [low, high] = raw_pair("Belts", "all", LIFE, 1);
    assert!(low < high);
    let q = t1(LIFE);
    assert_eq!(q.entries[0].reference, Some(low));
    assert_eq!(q.entries[0].top, Some(high));

    // The join, by value alone: no affix name decides it.
    let line = belts.find_mod(CHARM).unwrap().lines[0].replace('#', &format!("{}", first - 1.0));
    let text = format!(
        "Item Class: Belts\nRarity: Rare\nTest Name\n{base}\n--------\nItem Level: 82\n--------\n{{ Suffix Modifier }}\n{line}\n"
    );
    let joined = ch_data::join(&ch_item::parse(&text).unwrap());
    let found = joined.mods[0]
        .matched()
        .unwrap_or_else(|| panic!("{:?}", joined.mods));
    assert_eq!((found.mod_id.as_str(), found.tier), (CHARM, 1));
}

/// Live 2 (2026-10-30): with the weight over the floor's minimum roll, a high
/// roll of a common modifier outranked the rarer one at its floor, so the
/// link's order did not follow the panel's rarity order. Over the top value
/// at the item level, no roll of a commoner pick outweighs a rarer one. On
/// DEX boots, whose two sides are both fully weighted.
#[test]
fn trade_weight_rarer_floor_outranks_commoner_best_rolls() {
    const LIFE: &str = "prefix-to-maximum-life";
    const COLD: &str = "suffix-to-cold-resistance";
    const EVASION: &str = "prefix-to-evasion-rating";
    let level = 75;
    let q = query(&search(
        "Boots",
        "Drakeskin Boots",
        Some(level),
        vec![pick(LIFE, None), pick(COLD, None), pick(EVASION, Some(1))],
    ));
    let life = &q.entries[0];
    let cold = &q.entries[1];
    let evasion = &q.entries[2];
    assert!(q
        .entries
        .iter()
        .all(|e| e.weight.source == WeightSource::Spawn));
    // The panel's rarity order on this base.
    assert!(evasion.weight.weight > cold.weight.weight, "{q:?}");
    assert!(cold.weight.weight > life.weight.weight, "{q:?}");

    // (a) At each pick's floor minimum, the link follows that order.
    let at_floor = |e: &ch_data::TradeEntry| e.trade_weight * e.reference.unwrap();
    assert!(at_floor(evasion) > at_floor(cold), "{q:?}");
    assert!(at_floor(cold) > at_floor(life), "{q:?}");

    // (b) Evasion at its T1 minimum outranks Life at its best roll at this
    // item level (T1's) plus Cold Resistance at its best (T2's: T1 needs
    // more).
    assert!(raw_level("Boots", "dex", LIFE, 1) <= level);
    assert!(raw_level("Boots", "dex", COLD, 1) > level);
    let (evasion_low, _) = rolls("Boots", "dex", EVASION, 1);
    let (_, life_best) = rolls("Boots", "dex", LIFE, 1);
    let (_, cold_best) = rolls("Boots", "dex", COLD, 2);
    assert_eq!(evasion.reference, Some(evasion_low));
    assert!(
        evasion.trade_weight * evasion_low
            > life.trade_weight * life_best + cold.trade_weight * cold_best,
        "{q:?}"
    );
}

#[test]
fn trade_query_counts_two_only_when_both_sides_are_picked() {
    let both = search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, None), pick(RING_COLD_RES, None)],
    );
    let q = query(&both);
    assert_eq!(q.count, 2);
    assert_eq!(group(&q, 0)["value"], json!({"min": 2}));
    assert!(q.count_line.contains("Both slots"), "{}", q.count_line);

    let mut loose = both.clone();
    loose.both_slots = false;
    let q = query(&loose);
    assert_eq!(q.count, 1);
    assert_eq!(group(&q, 0)["value"], json!({"min": 1}));
    assert!(q.count_line.contains("At least one"), "{}", q.count_line);

    let one_side = search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, None), pick(RING_ACCURACY, None)],
    );
    let q = query(&one_side);
    assert_eq!(q.count, 1);
    assert_eq!(group(&q, 0)["value"], json!({"min": 1}));
    assert!(q.count_line.contains("prefixes"), "{}", q.count_line);
}

#[test]
fn trade_query_names_the_local_stat_on_armour_and_weapons() {
    let q = query(&search(
        "Gloves",
        "Ancient Mitts",
        Some(82),
        vec![
            pick("prefix-increased-armour", None),
            pick(RING_ACCURACY, None),
        ],
    ));
    let stats = trade_stats();
    let armour = &q.entries[0];
    let accuracy = &q.entries[1];
    assert_eq!(armour.stat_ids, vec!["explicit.stat_1062208444"]);
    assert!(stats
        .text("Gloves", "prefix-increased-armour")
        .unwrap()
        .ends_with("(Local)"));
    // Gloves' accuracy is global: the same plain id rings use.
    assert_eq!(accuracy.stat_ids, vec!["explicit.stat_803737631"]);
    assert_eq!(
        accuracy.stat_ids,
        *stats.ids("Rings", RING_ACCURACY).unwrap()
    );
    assert!(!stats
        .text("Gloves", RING_ACCURACY)
        .unwrap()
        .contains("(Local)"));
    assert_eq!(
        filter_ids(group(&q, 0)),
        vec!["explicit.stat_1062208444", "explicit.stat_803737631"]
    );
}

#[test]
fn trade_query_refuses_a_modifier_without_a_trade_stat() {
    let hybrid = trade_query(&search(
        "Gloves",
        "Ancient Mitts",
        None,
        vec![
            pick("prefix-increased-armour", None),
            pick("prefix-increased-armour-2", None),
        ],
    ))
    .unwrap_err();
    assert!(hybrid.contains("prefix-increased-armour-2"), "{hybrid}");
    assert!(hybrid.contains("hybrid"), "{hybrid}");

    let stats = trade_stats();
    let unmatched = stats
        .classes
        .iter()
        .flat_map(|(class, mods)| mods.iter().map(move |(id, s)| (class, id, s)))
        .find(|(class, id, s)| {
            matches!(s, ch_data::TradeStat::NotSearchable { reason, .. } if reason == "no trade stat")
                && class_data_by_name(class)
                    .and_then(|d| d.find_mod(id))
                    .is_some_and(|m| m.section == ch_data::Section::Normal)
        })
        .map(|(class, id, _)| (class.clone(), id.clone()))
        .expect("the mapping records an unmatched modifier");
    let (class_name, id) = unmatched;
    let data = class(&class_name);
    let base = data
        .bases
        .iter()
        .find(|b| !data.find_mod(&id).unwrap().tiers_on(&b.variant).is_empty())
        .unwrap();
    let refused = trade_query(&search(
        &class_name,
        &base.name,
        None,
        vec![pick(&id, None)],
    ))
    .unwrap_err();
    assert!(refused.contains("no trade stat"), "{refused}");

    // The other refusals: nothing picked, too many, an unknown base, a
    // desecrated modifier, a modifier picked twice.
    assert!(trade_query(&search("Rings", "Amethyst Ring", None, vec![])).is_err());
    let rings = trade_offer("Rings", "Amethyst Ring", None).unwrap();
    let many: Vec<TradePick> = rings
        .prefixes
        .iter()
        .chain(&rings.suffixes)
        .filter(|m| m.search.searchable)
        .take(MAX_TRADE_PICKS + 1)
        .map(|m| pick(m.id, None))
        .collect();
    assert_eq!(many.len(), MAX_TRADE_PICKS + 1);
    assert!(trade_query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        many[..MAX_TRADE_PICKS].to_vec()
    ))
    .is_ok());
    let too_many = trade_query(&search("Rings", "Amethyst Ring", None, many)).unwrap_err();
    assert!(
        too_many.contains(&MAX_TRADE_PICKS.to_string()),
        "{too_many}"
    );
    assert!(trade_query(&search(
        "Rings",
        "Ancient Mitts",
        None,
        vec![pick(RING_LIFE, None)]
    ))
    .is_err());
    let desecrated = class("Rings")
        .mods
        .iter()
        .find(|m| m.section == ch_data::Section::Desecrated)
        .unwrap();
    assert!(trade_query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(&desecrated.id, None)]
    ))
    .is_err());
    assert!(trade_query(&search(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(RING_LIFE, None), pick(RING_LIFE, Some(1))]
    ))
    .is_err());
}

#[test]
fn trade_query_sets_a_value_floor_only_for_a_chosen_tier() {
    let q = query(&search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, None), pick(RING_COLD_RES, Some(2))],
    ));
    let count = group(&q, 0)["filters"].as_array().unwrap();
    assert!(
        count[0].get("value").is_none(),
        "any tier: no value floor: {}",
        count[0]
    );
    let cold = class("Rings").find_mod(RING_COLD_RES).unwrap();
    let t2 = cold.tiers_on("all").iter().find(|t| t.tier == 2).unwrap();
    assert_eq!(count[1]["value"]["min"].as_f64(), Some(t2.values[0][0]));
    assert_eq!(q.entries[1].reference, Some(t2.values[0][0]));
    // The weight group carries a weight for both, never a minimum.
    for f in group(&q, 1)["filters"].as_array().unwrap() {
        assert!(f["value"]["weight"].as_f64().unwrap() > 0.0);
        assert!(f["value"].get("min").is_none());
    }
}

// The item-level suggestion --------------------------------------------------

const BOOTS_SPEED: &str = "prefix-increased-movement-speed";
const RING_FIRE_RES: &str = "suffix-to-fire-resistance";

/// Before the suggestion: a selection with no floor picked asks for no item
/// level, so its query is the one it always was.
#[test]
fn trade_suggested_item_level_is_none_without_floors_baseline() {
    let picks = vec![pick(RING_LIFE, None), pick(RING_FIRE_RES, None)];
    assert_eq!(suggested_item_level("Rings", "Amethyst Ring", &picks), None);
    assert_eq!(suggested_item_level("Rings", "Amethyst Ring", &[]), None);
    let q = query(&search("Rings", "Amethyst Ring", None, picks));
    assert!(
        q.query["query"]["filters"]["type_filters"]["filters"]
            .get("ilvl")
            .is_none(),
        "no item level: no ilvl filter"
    );
    // Negative control: an unknown base suggests nothing, floor or not.
    let floored = [pick(RING_FIRE_RES, Some(1))];
    assert_eq!(
        suggested_item_level("Rings", "No Such Ring", &floored),
        None
    );
}

/// The suggestion is the item level of the most demanding floor tier.
#[test]
fn trade_suggested_item_level_is_the_highest_floor_tier_level() {
    let base = "Bangled Sandals";
    let variant = class("Boots").variant_for_base(base).unwrap();
    let boots = |floor| suggested_item_level("Boots", base, &[pick(BOOTS_SPEED, floor)]);
    for tier in [1, 2] {
        let level = raw_level("Boots", variant, BOOTS_SPEED, tier);
        assert_eq!(boots(Some(tier)), Some(level));
    }
    assert!(boots(Some(1)) > boots(Some(2)));
    assert_eq!(boots(None), None);
    // Fire resistance at least T1 needs its level; life at any tier nothing.
    let ring = [pick(RING_FIRE_RES, Some(1)), pick(RING_LIFE, None)];
    let top = raw_level("Rings", "all", RING_FIRE_RES, 1);
    assert_eq!(
        suggested_item_level("Rings", "Amethyst Ring", &ring),
        Some(top)
    );
    // Two floors: the higher of the two tier levels, whichever pick it is.
    let life = raw_level("Rings", "all", RING_LIFE, 1);
    let fire = raw_level("Rings", "all", RING_FIRE_RES, 3);
    assert_ne!(life, fire);
    let two = [pick(RING_LIFE, Some(1)), pick(RING_FIRE_RES, Some(3))];
    assert_eq!(
        suggested_item_level("Rings", "Amethyst Ring", &two),
        Some(life.max(fire))
    );
    // The suggested level reaches every floor: the query at it is accepted.
    let q = query(&search("Rings", "Amethyst Ring", Some(top), ring.to_vec()));
    assert_eq!(
        q.query["query"]["filters"]["type_filters"]["filters"]["ilvl"]["min"],
        json!(top)
    );
}

// The magic search, byte for byte --------------------------------------------

/// Pinned before the fractured search existed: the magic search's query for
/// the cases the tests above hold, as the link carries it. The fractured
/// mode must leave every one as it was.
#[test]
fn magic_search_is_unchanged_baseline() {
    let mut loose = search(
        "Rings",
        "Amethyst Ring",
        Some(82),
        vec![pick(RING_LIFE, None), pick(RING_COLD_RES, Some(1))],
    );
    loose.both_slots = false;
    let cases: [(TradeSearch, &str); 4] = [
        (
            search(
                "Rings",
                "Amethyst Ring",
                Some(82),
                vec![pick(RING_LIFE, None), pick(RING_COLD_RES, Some(1))],
            ),
            r#"{"query":{"filters":{"misc_filters":{"filters":{"corrupted":{"option":"false"}}},"type_filters":{"filters":{"ilvl":{"min":82},"rarity":{"option":"magic"}}}},"stats":[{"filters":[{"id":"explicit.stat_3299347043"},{"id":"explicit.stat_4220027924","value":{"min":41}}],"type":"count","value":{"min":2}},{"filters":[{"id":"explicit.stat_3299347043","value":{"weight":0.0625}},{"id":"explicit.stat_4220027924","value":{"weight":2.047}}],"type":"weight","value":{}}],"status":{"option":"online"},"type":"Amethyst Ring"},"sort":{"statgroup.1":"desc"}}"#,
        ),
        (
            loose,
            r#"{"query":{"filters":{"misc_filters":{"filters":{"corrupted":{"option":"false"}}},"type_filters":{"filters":{"ilvl":{"min":82},"rarity":{"option":"magic"}}}},"stats":[{"filters":[{"id":"explicit.stat_3299347043"},{"id":"explicit.stat_4220027924","value":{"min":41}}],"type":"count","value":{"min":1}},{"filters":[{"id":"explicit.stat_3299347043","value":{"weight":0.0625}},{"id":"explicit.stat_4220027924","value":{"weight":2.047}}],"type":"weight","value":{}}],"status":{"option":"online"},"type":"Amethyst Ring"},"sort":{"statgroup.1":"desc"}}"#,
        ),
        (
            search(
                "Rings",
                "Amethyst Ring",
                None,
                vec![pick("suffix-to-all-attributes", None)],
            ),
            r#"{"query":{"filters":{"misc_filters":{"filters":{"corrupted":{"option":"false"}}},"type_filters":{"filters":{"rarity":{"option":"magic"}}}},"stats":[{"filters":[{"id":"explicit.stat_1379411836"},{"id":"explicit.stat_2897413282"}],"type":"count","value":{"min":1}},{"filters":[{"id":"explicit.stat_1379411836","value":{"weight":4.428}},{"id":"explicit.stat_2897413282","value":{"weight":4.428}}],"type":"weight","value":{}}],"status":{"option":"online"},"type":"Amethyst Ring"},"sort":{"statgroup.1":"desc"}}"#,
        ),
        (
            search(
                "Gloves",
                "Ancient Mitts",
                Some(82),
                vec![
                    pick("prefix-increased-armour", None),
                    pick(RING_ACCURACY, None),
                ],
            ),
            r#"{"query":{"filters":{"misc_filters":{"filters":{"corrupted":{"option":"false"}}},"type_filters":{"filters":{"ilvl":{"min":82},"rarity":{"option":"magic"}}}},"stats":[{"filters":[{"id":"explicit.stat_1062208444"},{"id":"explicit.stat_803737631"}],"type":"count","value":{"min":1}},{"filters":[{"id":"explicit.stat_1062208444","value":{"weight":0.091}},{"id":"explicit.stat_803737631","value":{"weight":0.01868}}],"type":"weight","value":{}}],"status":{"option":"online"},"type":"Ancient Mitts"},"sort":{"statgroup.1":"desc"}}"#,
        ),
    ];
    for (s, want) in &cases {
        assert_eq!(query(s).query.to_string(), *want, "{s:?}");
    }
}

// The fractured search -------------------------------------------------------

/// A rare base with the one pick fractured: the pick's fractured stat id
/// from the mapping, never its explicit one, with the floor's value.
#[test]
fn fractured_search_uses_the_fractured_stat_id() {
    let stats = trade_stats();
    let fractured_ids = stats.fractured_ids("Rings", RING_LIFE).unwrap();
    assert_eq!(
        fractured_ids,
        &vec!["fractured.stat_3299347043".to_string()]
    );
    let q = query(&fractured(
        "Rings",
        "Sapphire Ring",
        None,
        vec![pick(RING_LIFE, Some(1))],
    ));
    let stats_groups = q.query["query"]["stats"].as_array().unwrap();
    assert_eq!(stats_groups.len(), 1, "one group, no weight group");
    assert_eq!(group(&q, 0)["type"], "and");
    assert_eq!(filter_ids(group(&q, 0)), vec!["fractured.stat_3299347043"]);
    assert_eq!(
        group(&q, 0)["filters"][0]["value"]["min"],
        json!(rolls("Rings", "all", RING_LIFE, 1).0 as i64),
        "the floor tier's minimum"
    );
    assert_eq!(q.entries.len(), 1);
    assert_eq!(q.entries[0].stat_ids, *fractured_ids);
    assert_eq!(q.count, 1);
    assert_eq!(
        q.count_line,
        "The search asks for a rare item with +# to maximum Life fractured."
    );
    // No explicit id anywhere in the query.
    assert!(!q.query.to_string().contains("explicit."), "{}", q.query);

    // Any tier: no value floor.
    let q = query(&fractured(
        "Rings",
        "Sapphire Ring",
        None,
        vec![pick(RING_LIFE, None)],
    ));
    assert_eq!(group(&q, 0)["filters"][0].get("value"), None);

    // A text listed under two ids: either fractured id will do, so a count of one.
    let id = "suffix-to-all-attributes";
    let q = query(&fractured(
        "Rings",
        "Amethyst Ring",
        None,
        vec![pick(id, None)],
    ));
    assert_eq!(group(&q, 0)["type"], "count");
    assert_eq!(group(&q, 0)["value"], json!({"min": 1}));
    assert_eq!(
        filter_ids(group(&q, 0)),
        vec!["fractured.stat_1379411836", "fractured.stat_2897413282"]
    );

    // A local stat keeps its own fractured id.
    let q = query(&fractured(
        "Gloves",
        "Ancient Mitts",
        Some(82),
        vec![pick("prefix-increased-armour", None)],
    ));
    assert_eq!(filter_ids(group(&q, 0)), vec!["fractured.stat_1062208444"]);
}

/// The fractured search asks for a rare, fractured, uncorrupted item of the
/// base, takes one pick and refuses a modifier with no fractured stat.
#[test]
fn fractured_search_is_rare_and_fractured_only() {
    let q = query(&fractured(
        "Rings",
        "Sapphire Ring",
        Some(82),
        vec![pick(RING_LIFE, None)],
    ));
    let v = &q.query;
    assert_eq!(v["query"]["status"]["option"], "online");
    assert_eq!(v["query"]["type"], "Sapphire Ring");
    let filters = &v["query"]["filters"];
    assert_eq!(
        filters["type_filters"]["filters"]["rarity"]["option"],
        "rare"
    );
    assert_eq!(filters["type_filters"]["filters"]["ilvl"]["min"], 82);
    assert_eq!(
        filters["misc_filters"]["filters"],
        json!({"fractured_item": {"option": "true"}, "corrupted": {"option": "false"}})
    );
    assert_eq!(v["sort"], json!({"price": "asc"}));

    // Negative control: the same pick in the magic search is magic and has
    // no fractured filter.
    let magic = query(&search(
        "Rings",
        "Sapphire Ring",
        Some(82),
        vec![pick(RING_LIFE, None)],
    ));
    let magic_filters = &magic.query["query"]["filters"];
    assert_eq!(
        magic_filters["type_filters"]["filters"]["rarity"]["option"],
        "magic"
    );
    assert!(magic_filters["misc_filters"]["filters"]
        .get("fractured_item")
        .is_none());
    assert!(!magic.query.to_string().contains("fractured."));

    // One pick only; every pick is kept by the caller, so the refusal says
    // how many to remove.
    let two = fractured(
        "Rings",
        "Sapphire Ring",
        Some(82),
        vec![
            pick(RING_LIFE, None),
            pick(RING_COLD_RES, None),
            pick(RING_ACCURACY, None),
        ],
    );
    assert_eq!(
        trade_query(&two).unwrap_err(),
        "a fractured search takes one modifier: remove 2"
    );
    // The same picks search as magic.
    assert!(trade_query(&TradeSearch {
        fractured: false,
        ..two
    })
    .is_ok());

    // A modifier the site lists under no fractured id is refused, with the
    // reason; the magic search still takes it.
    let mana = "suffix-recover-of-maximum-mana-on-kill";
    let stats = trade_stats();
    assert!(stats.ids("Jewels", mana).is_some());
    assert_eq!(stats.fractured_ids("Jewels", mana), None);
    let why = trade_query(&fractured(
        "Jewels",
        "Sapphire",
        None,
        vec![pick(mana, None)],
    ))
    .unwrap_err();
    assert!(why.ends_with(NO_FRACTURED_STAT), "{why}");
    assert!(trade_query(&search("Jewels", "Sapphire", None, vec![pick(mana, None)])).is_ok());
    let offer = trade_offer("Jewels", "Sapphire", None).unwrap();
    let row = offer.suffixes.iter().find(|m| m.id == mana).unwrap();
    assert!(row.search.searchable);
    assert!(row.search.fractured.is_empty());
    let life = trade_offer("Rings", "Sapphire Ring", None).unwrap();
    let life = life.prefixes.iter().find(|m| m.id == RING_LIFE).unwrap();
    assert_eq!(life.search.fractured, vec!["fractured.stat_3299347043"]);

    // A hybrid is refused as in the magic search.
    let hybrid = trade_offer("Gloves", "Ancient Mitts", None)
        .unwrap()
        .prefixes
        .into_iter()
        .find(|m| m.lines.len() > 1)
        .expect("a hybrid glove prefix");
    assert!(trade_query(&fractured(
        "Gloves",
        "Ancient Mitts",
        None,
        vec![pick(hybrid.id, None)]
    ))
    .is_err());
}
