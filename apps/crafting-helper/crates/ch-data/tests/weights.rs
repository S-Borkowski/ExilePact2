//! Honest weights (patch 1.0, docs/crafting-helper/patch-1-0.md): poe2db
//! prints a weight of 1 where it has none, and its other weights are from
//! before 1.0. A pool holding a placeholder is unknown, a known chance says
//! how old its weights are, and an override counts and names its source.

mod common;

use ch_data::{
    class_data_by_name, index, weight_overrides, ClassData, Kind, Odds, OverrideSource, Section,
    WeightOverride,
};
use common::{hits, placeholders, raw_class, raw_fetched, raw_rows, total, weight_basis};

const LIFE: &str = "prefix-to-maximum-life";
const COLD: &str = "suffix-to-cold-resistance";
const CAST_SPEED: &str = "suffix-increased-cast-speed";

fn class(name: &str) -> &'static ClassData {
    class_data_by_name(name).unwrap_or_else(|| panic!("no data for {name}"))
}

/// A pool with a real weight on every row: the target's weight over the
/// pool's, for each side of DEX boots. Written against the data and code
/// from before 1.0; the refresh and the honest weights leave the sum as it
/// was.
#[test]
fn fully_weighted_pool_odds_unchanged_baseline() {
    let boots = class("Boots");
    for (side, kind, id, floor) in [
        ("prefix", Kind::Prefix, LIFE, 1),
        ("prefix", Kind::Prefix, "prefix-increased-movement-speed", 2),
        ("suffix", Kind::Suffix, "suffix-to-fire-resistance", 3),
    ] {
        let rows = raw_rows("Boots", "dex", 82, side);
        assert_eq!(placeholders(&rows), 0, "boots dex {side} is fully weighted");
        let pool = boots.add_pool("dex", 82, &[kind], &[], None);
        assert_eq!(pool.unweighed(), None);
        match pool.odds(id, floor) {
            Odds::Known {
                percent,
                hits: h,
                total: t,
                ..
            } => {
                let (want_hits, want_total) = (hits(&rows, id, floor), total(&rows));
                assert_eq!((h, t), (want_hits, want_total), "{id}");
                assert!((percent - want_hits as f64 * 100.0 / want_total as f64).abs() < 1e-9);
            }
            other => panic!("{id}: expected known odds, got {other:?}"),
        }
    }
}

/// The rule until 1.0's honest weights, worked here from the file: a
/// placeholder beside the target counted as 1, the least it could be, so
/// the chance read as known and too high.
#[test]
fn mixed_pool_counts_the_placeholder_as_one_baseline() {
    let rows = raw_rows("Rings", "all", 82, "suffix");
    let missing = placeholders(&rows);
    assert!(missing > 0, "rings hold placeholder suffix rows");
    let real: u64 = rows.iter().map(|r| r.weight).filter(|w| *w != 1).sum();
    assert_eq!(total(&rows), real + missing as u64, "each counted as 1");
    let target = hits(&rows, COLD, 1) as f64;
    let old_rule = target / total(&rows) as f64;
    // Were the missing weights as large as the others are on average:
    let average = real as f64 / (rows.len() - missing) as f64;
    assert!(old_rule > target / (real as f64 + average * missing as f64));

    // The change ended it: the same pool is unknown.
    let pool = class("Rings").add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert_eq!(pool.odds(COLD, 1).percent(), None);
}

#[test]
fn mixed_pool_is_unknown_with_its_reason() {
    for (name, side, kind, target) in [
        ("Rings", "suffix", Kind::Suffix, COLD),
        ("Wands", "prefix", Kind::Prefix, "prefix-to-maximum-mana"),
    ] {
        let rows = raw_rows(name, "all", 82, side);
        let missing = placeholders(&rows);
        assert!(missing > 0 && missing < rows.len(), "{name} is mixed");
        // The target's own tiers all have a real weight, so it is the rest
        // of the pool that makes the chance unknown.
        assert!(rows.iter().filter(|r| r.id == target).all(|r| r.weight > 1));
        let pool = class(name).add_pool("all", 82, &[kind], &[], None);
        let reason = match pool.odds(target, 1) {
            Odds::Unknown { reason } => reason,
            known => panic!("{name}: expected unknown odds, got {known:?}"),
        };
        assert!(
            reason.contains(&format!("{missing} of the {} tiers", rows.len())),
            "{reason}"
        );
        assert!(
            rows.iter()
                .any(|r| r.weight == 1 && reason.contains(&format!("{} tier {} ", r.id, r.tier))),
            "{reason}"
        );
        assert!(reason.contains("placeholder"), "{reason}");
    }
    // Control: the same ring's prefixes are all weighted, so they stay known.
    assert_eq!(placeholders(&raw_rows("Rings", "all", 82, "prefix")), 0);
    let prefixes = class("Rings").add_pool("all", 82, &[Kind::Prefix], &[], None);
    assert!(prefixes.odds(LIFE, 1).percent().is_some());
    // It is the pool that can roll that counts, not the page: with the
    // placeholders' modifier left out, the rest is known.
    let cast_speed = class("Rings").find_mod(CAST_SPEED).unwrap();
    let without = class("Rings").add_pool("all", 82, &[Kind::Suffix], &cast_speed.family, None);
    assert_eq!(without.unweighed(), None);
    assert!(without.odds(COLD, 1).percent().is_some());
}

/// Every chance worked from poe2db's weights names their age and the page's
/// fetch date, a miss included.
#[test]
fn known_odds_say_pre_1_0_weights() {
    for (name, variant) in [("Rings", "all"), ("Boots", "dex"), ("Helmets", "str_int")] {
        let rows = raw_rows(name, variant, 82, "prefix");
        let fetched = raw_fetched(name, variant);
        let pool = class(name).add_pool(variant, 82, &[Kind::Prefix], &[], None);
        match pool.odds(LIFE, 2) {
            Odds::Known { basis, .. } => assert_eq!(
                basis,
                weight_basis(hits(&rows, LIFE, 2), total(&rows), &fetched)
            ),
            other => panic!("{name}: expected known odds, got {other:?}"),
        }
        match pool.odds(COLD, 2) {
            Odds::Known { hits, basis, .. } => {
                assert_eq!(hits, 0, "{name}");
                assert!(basis.contains("pre-1.0 weights from poe2db"), "{basis}");
                assert!(basis.ends_with(&fetched), "{basis}");
            }
            other => panic!("{name}: expected known odds, got {other:?}"),
        }
    }
}

/// An override for every placeholder row of the rings' suffixes. The weight
/// is invented: nothing here is a value of any site.
fn cast_speed_rows(weight: u32) -> Vec<WeightOverride> {
    raw_rows("Rings", "all", 100, "suffix")
        .iter()
        .filter(|r| r.id == CAST_SPEED)
        .map(|r| WeightOverride {
            class: "Rings".into(),
            variant: "all".into(),
            mod_id: r.id.clone(),
            tier: r.tier,
            weight,
            source: "Test Source".into(),
            url: "https://example.invalid/rings".into(),
            read: "2026-12-18".into(),
            poe2db: r.weight as u32,
        })
        .collect()
}

#[test]
fn weight_override_counts_and_names_its_source() {
    let rows = raw_rows("Rings", "all", 82, "suffix");
    let overrides = cast_speed_rows(600);
    assert_eq!(
        overrides.len(),
        placeholders(&rows),
        "cast speed is every placeholder"
    );
    let mut rings = class("Rings").clone();
    rings.apply_overrides(&overrides).unwrap();
    let real: u64 = rows.iter().map(|r| r.weight).filter(|w| *w != 1).sum();
    let want_total = real + 600 * overrides.len() as u64;
    let pool = rings.add_pool("all", 82, &[Kind::Suffix], &[], None);
    for (id, want) in [(COLD, hits(&rows, COLD, 1)), (CAST_SPEED, 600)] {
        match pool.odds(id, 1) {
            Odds::Known {
                hits, total, basis, ..
            } => {
                assert_eq!((hits, total), (want, want_total), "{id}");
                assert!(basis.contains("pre-1.0 weights from poe2db"), "{basis}");
                let named = format!(
                    "{} of {} tier weights from Test Source read 2026-12-18",
                    overrides.len(),
                    rows.len()
                );
                assert!(basis.contains(&named), "{basis}");
            }
            other => panic!("{id}: expected known odds, got {other:?}"),
        }
    }
    let t1 = &rings.find_mod(CAST_SPEED).unwrap().tiers_on("all")[0];
    assert_eq!(
        t1.weight_source,
        Some(OverrideSource {
            name: "Test Source".into(),
            url: "https://example.invalid/rings".into(),
            read: "2026-12-18".into()
        })
    );

    // One tier short of every placeholder: still unknown.
    let mut partly = class("Rings").clone();
    partly.apply_overrides(&overrides[1..]).unwrap();
    let pool = partly.add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert_eq!(pool.odds(COLD, 1).percent(), None);

    // A pool of overridden tiers alone does not claim poe2db's weights.
    let others: Vec<String> = rings
        .mods
        .iter()
        .filter(|m| m.id != CAST_SPEED)
        .flat_map(|m| m.family.clone())
        .collect();
    let alone = rings.add_pool("all", 82, &[Kind::Suffix], &others, None);
    match alone.odds(CAST_SPEED, 1) {
        Odds::Known { basis, .. } => {
            assert!(!basis.contains("poe2db"), "{basis}");
            assert!(basis.contains("Test Source"), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
}

#[test]
fn weight_override_that_does_not_fit_is_refused() {
    type Change = fn(&mut WeightOverride);
    let good = cast_speed_rows(600).remove(0);
    let apply = |change: Change| {
        let mut row = good.clone();
        change(&mut row);
        class("Rings").clone().apply_overrides(&[row])
    };
    assert_eq!(apply(|_| ()), Ok(()));
    let refused: [(&str, Change); 7] = [
        ("no such tier", |r| r.mod_id = "suffix-no-such".into()),
        ("no such tier", |r| r.variant = "str".into()),
        ("no such tier", |r| r.tier = 99),
        ("not a weight", |r| r.weight = 1),
        ("not a weight", |r| r.weight = 0),
        ("where and when", |r| r.source.clear()),
        ("another one", |r| r.poe2db = 500),
    ];
    for (why, change) in refused {
        let error = apply(change).unwrap_err();
        assert!(error.contains(why), "{why}: {error}");
        assert!(error.contains("Rings"), "{error}");
    }
    let twice = class("Rings")
        .clone()
        .apply_overrides(&[good.clone(), good.clone()])
        .unwrap_err();
    assert!(twice.contains("twice"), "{twice}");
}

/// The shipped file parses, names only classes of the index, and each row
/// fits its class file (loading a class applies its rows, and panics on one
/// that does not fit).
#[test]
fn shipped_weight_overrides_fit_the_class_files() {
    let shipped = weight_overrides();
    assert_eq!(shipped.schema, 1);
    for row in &shipped.rows {
        assert!(
            index().classes.iter().any(|c| c.class == row.class),
            "{row:?}"
        );
        assert!(row.url.starts_with("https://"), "{row:?}");
    }
    let overridden = index()
        .classes
        .iter()
        .flat_map(|c| &class(&c.class).mods)
        .flat_map(|m| m.tiers.values().flatten())
        .filter(|t| t.weight_source.is_some())
        .count();
    assert_eq!(overridden, shipped.rows.len());
}

/// The placeholder does not survive reading: a tier poe2db prints 1 for has
/// no weight, so no consumer can count it, and there are as many as the
/// extractor recorded for the page.
#[test]
fn a_placeholder_is_no_weight_once_read() {
    let raw = raw_class("Rings");
    let recorded = raw["pages"][0]["placeholders"]["normal"].as_u64().unwrap() as usize;
    assert!(recorded > 0);
    let rings = class("Rings");
    assert_eq!(rings.pages[0].placeholders["normal"] as usize, recorded);
    let without = rings
        .mods
        .iter()
        .filter(|m| m.section == Section::Normal)
        .flat_map(|m| m.tiers_on("all"))
        .filter(|t| t.weight.is_none())
        .count();
    assert_eq!(without, recorded);
}
