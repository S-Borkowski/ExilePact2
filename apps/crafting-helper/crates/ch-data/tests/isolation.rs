//! Isolation in the add odds (issue #35, docs/models/crafting-slots-spec.md
//! "Certain removals first"): when a pool's exclusions leave one outcome,
//! the add is certain whatever the weights, so a jewel (no spawn weights)
//! and a placeholder weight still show it. A pool the weights decide keeps
//! its percent.

mod common;

use ch_data::{class_data_by_name, ClassData, Kind, Odds, Pool, PoolEntry, Tier};
use common::{bare_class, counted_basis, counted_rows, hits, raw_tier, total};

fn class(name: &str) -> &'static ClassData {
    class_data_by_name(name).unwrap_or_else(|| panic!("no data for {name}"))
}

/// A jewel modifier's tiers on the Ruby: poe2db prints its placeholder, so
/// there is no weight and the weights decide nothing.
fn jewel_entry<'a>(jewels: &'a ClassData, id: &'a str) -> PoolEntry<'a> {
    let m = jewels
        .find_mod(id)
        .unwrap_or_else(|| panic!("Jewels has no {id}"));
    PoolEntry {
        id: &m.id,
        kind: m.kind,
        tiers: m.tiers_on("ruby").iter().collect(),
        factor: 1,
    }
}

const FIRE: &str = "prefix-increased-fire-damage";
const TOTEMS: &str = "prefix-increased-totem-life";

fn percent(odds: &Odds) -> Option<f64> {
    odds.percent()
}

#[test]
fn a_pool_of_one_is_certain_without_weights() {
    let jewels = class("Jewels");
    let alone = Pool {
        sides: vec![Kind::Prefix],
        fetched: "2026-12-17",
        entries: vec![jewel_entry(jewels, FIRE)],
    };
    let weights: Vec<Option<u32>> = alone.entries[0].tiers.iter().map(|t| t.weight).collect();
    assert!(
        weights.iter().all(|w| w.is_none()),
        "the jewel's weights are placeholders: {weights:?}"
    );
    assert_eq!(raw_tier("Jewels", "ruby", FIRE, 1)["weight"], 1);
    let odds = alone.odds(FIRE, 1);
    assert_eq!(percent(&odds), Some(100.0), "{odds:?}");

    // Negative control: a second modifier in the pool, and the placeholder
    // weight decides again (unknown).
    let two = Pool {
        sides: vec![Kind::Prefix],
        fetched: "2026-12-17",
        entries: vec![jewel_entry(jewels, FIRE), jewel_entry(jewels, TOTEMS)],
    };
    assert!(
        matches!(two.odds(FIRE, 1), Odds::Unknown { .. }),
        "{:?}",
        two.odds(FIRE, 1)
    );

    // A tier below the floor is not a hit: the pool is the target alone
    // but not every roll counts, so the weights decide.
    let life = class("Rings").find_mod("prefix-to-maximum-life").unwrap();
    let tiers: Vec<&Tier> = life.tiers_on("all").iter().collect();
    let worst = tiers.iter().map(|t| t.tier).max().unwrap();
    let life_alone = Pool {
        sides: vec![Kind::Prefix],
        fetched: "2026-12-17",
        entries: vec![PoolEntry {
            id: &life.id,
            kind: life.kind,
            tiers,
            factor: 1,
        }],
    };
    assert_eq!(percent(&life_alone.odds(&life.id, worst)), Some(100.0));
    let part = percent(&life_alone.odds(&life.id, 1)).expect("ring weights are known");
    assert!(part < 100.0, "{part}");
}

#[test]
fn a_pool_without_the_target_is_certain_not_to_hit() {
    let jewels = class("Jewels");
    let without = Pool {
        sides: vec![Kind::Prefix],
        fetched: "2026-12-17",
        entries: vec![jewel_entry(jewels, TOTEMS)],
    };
    // A missing weight in the pool no longer hides the miss.
    let mut missing = without.clone();
    let mut tier: Tier = (*missing.entries[0].tiers[0]).clone();
    tier.weight = None;
    let leaked: &'static Tier = Box::leak(Box::new(tier));
    missing.entries[0].tiers = vec![leaked];
    let odds = missing.odds(FIRE, 1);
    assert_eq!(percent(&odds), Some(0.0), "{odds:?}");
    match odds {
        Odds::Known { basis, .. } => assert!(basis.contains("not in the pool"), "{basis}"),
        other => panic!("expected known odds, got {other:?}"),
    }

    // Control: the target in that same pool, with the missing weight,
    // stays unknown.
    let with = Pool {
        sides: vec![Kind::Prefix],
        fetched: "2026-12-17",
        entries: vec![missing.entries[0].clone(), jewel_entry(jewels, FIRE)],
    };
    assert!(
        matches!(with.odds(FIRE, 1), Odds::Unknown { .. }),
        "{:?}",
        with.odds(FIRE, 1)
    );
}

/// A mixed pool (some tiers with poe2db's placeholder, as the rings' class
/// file holds them without the shipped rows) is unknown, but what its shape
/// alone settles stays certain: the target alone, and the target absent.
#[test]
fn isolation_stays_certain_in_a_mixed_pool() {
    const CAST_SPEED: &str = "suffix-increased-cast-speed";
    const COLD: &str = "suffix-to-cold-resistance";
    let rings = bare_class("Rings");
    let mixed = rings.add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert!(mixed.unweighed().is_some());
    assert_eq!(percent(&mixed.odds(COLD, 1)), None);

    // Absent from the mixed pool: certain not to roll.
    let absent = mixed.odds("prefix-to-maximum-life", 1);
    assert_eq!(percent(&absent), Some(0.0), "{absent:?}");

    // Alone, its tiers without a weight: certain at a floor every tier
    // counts at, unknown at one that leaves a tier out.
    let others: Vec<String> = rings
        .mods
        .iter()
        .filter(|m| m.id != CAST_SPEED)
        .flat_map(|m| m.family.clone())
        .collect();
    let alone = rings.add_pool("all", 82, &[Kind::Suffix], &others, None);
    assert_eq!(alone.entries.len(), 1);
    assert!(alone.unweighed().is_some());
    let worst = alone.entries[0].tiers.iter().map(|t| t.tier).max().unwrap();
    assert_eq!(percent(&alone.odds(CAST_SPEED, worst)), Some(100.0));
    assert_eq!(percent(&alone.odds(CAST_SPEED, worst - 1)), None);
}

/// Pinned before the change: a pool the weights decide keeps its percent,
/// for a target in it and for one left out.
#[test]
fn a_weighed_pool_keeps_its_percent_baseline() {
    let rings = class("Rings");
    let pool = rings.add_pool("all", 82, &[Kind::Prefix], &[], None);
    let rows = counted_rows("Rings", "all", 82, "prefix");
    let (want, whole) = (hits(&rows, "prefix-to-maximum-life", 1), total(&rows));
    match pool.odds("prefix-to-maximum-life", 1) {
        Odds::Known {
            hits, total, basis, ..
        } => {
            assert_eq!((hits, total), (want, whole));
            assert_eq!(basis, counted_basis(want, &rows, pool.fetched));
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    match pool.odds("suffix-to-fire-resistance", 1) {
        Odds::Known {
            hits, total, basis, ..
        } => {
            assert_eq!((hits, total), (0, whole));
            let miss = format!("0 of {whole} weight (the target is not in the pool)");
            assert!(basis.starts_with(&miss), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
}
