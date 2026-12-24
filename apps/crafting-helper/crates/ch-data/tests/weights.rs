//! Honest weights (patch 1.0, docs/crafting-helper/patch-1-0.md): poe2db
//! prints a weight of 1 where it has none, and its other weights are from
//! before 1.0. A pool holding a placeholder is unknown, a known chance says
//! how old its weights are, and an override counts and names its source.
//!
//! The shipped `weight-overrides.json` gives Craft of Exile 2's weight to
//! every placeholder tier outside the jewels, so a test of what a
//! placeholder does reads the class file without the rows
//! (`common::bare_class`) and adds rows made for the test, with invented
//! weights from an invented source.

mod common;

use ch_data::{
    class_data_by_name, index, weight_overrides, ClassData, CountedSource, Kind, Odds,
    OverrideSource, PatchChange, Poe2dbWeights, Pool, Section, WeightOverride, WeightOverrides,
    WeightPatch, WeightSources, CLASSES_SINCE_1_0,
};
use common::{
    bare_class, counted_basis, counted_rows, hits, placeholders, raw_class, raw_fetched, raw_rows,
    total,
};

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

    // The change ended it: the same pool, as poe2db alone weighs it, is
    // unknown.
    let pool = bare_class("Rings").add_pool("all", 82, &[Kind::Suffix], &[], None);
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
        let pool = bare_class(name).add_pool("all", 82, &[kind], &[], None);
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
    let rings = bare_class("Rings");
    let cast_speed = rings.find_mod(CAST_SPEED).unwrap();
    let without = rings.add_pool("all", 82, &[Kind::Suffix], &cast_speed.family, None);
    assert_eq!(without.unweighed(), None);
    assert!(without.odds(COLD, 1).percent().is_some());
}

/// Every chance worked from poe2db's weights names their age and the page's
/// fetch date, a miss included, and the rings' names Craft of Exile 2 too,
/// for the weights the game's patch 1.0.1 changed.
#[test]
fn known_odds_say_pre_1_0_weights() {
    for (name, variant) in [("Rings", "all"), ("Boots", "dex"), ("Helmets", "str_int")] {
        let rows = counted_rows(name, variant, 82, "prefix");
        let fetched = raw_fetched(name, variant);
        assert_eq!(rows.iter().any(|r| r.read.is_some()), name == "Rings");
        let pool = class(name).add_pool(variant, 82, &[Kind::Prefix], &[], None);
        match pool.odds(LIFE, 2) {
            Odds::Known { basis, .. } => {
                assert_eq!(basis, counted_basis(hits(&rows, LIFE, 2), &rows, &fetched))
            }
            other => panic!("{name}: expected known odds, got {other:?}"),
        }
        match pool.odds(COLD, 2) {
            Odds::Known { hits, basis, .. } => {
                assert_eq!(hits, 0, "{name}");
                let named = format!("pre-1.0 weights from poe2db fetched {fetched}");
                assert!(basis.contains(&named), "{basis}");
                assert!(name == "Rings" || basis.ends_with(&named), "{basis}");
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
            estimate: false,
            patch: None,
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
    let mut rings = bare_class("Rings").clone();
    rings.apply_overrides(&[], &overrides).unwrap();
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
            read: "2026-12-18".into(),
            estimate: false,
            patch: None,
        })
    );

    // One tier short of every placeholder: still unknown.
    let mut partly = bare_class("Rings").clone();
    partly.apply_overrides(&[], &overrides[1..]).unwrap();
    let pool = partly.add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert_eq!(pool.odds(COLD, 1).percent(), None);

    // A pool of overridden tiers alone does not claim poe2db's weights, and
    // says poe2db has none for it.
    let others: Vec<String> = rings
        .mods
        .iter()
        .filter(|m| m.id != CAST_SPEED)
        .flat_map(|m| m.family.clone())
        .collect();
    let alone = rings.add_pool("all", 82, &[Kind::Suffix], &others, None);
    match alone.odds(CAST_SPEED, 1) {
        Odds::Known { basis, .. } => {
            assert!(!basis.contains("pre-1.0 weights from poe2db"), "{basis}");
            assert!(
                basis.contains("poe2db has no weight for this pool"),
                "{basis}"
            );
            assert!(basis.contains("Test Source"), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
}

/// Before the looked-up weights were imported the shipped file held no row,
/// and the rings' suffixes, cast speed's placeholders among them, read
/// unknown. What stays: the class file read without the rows is that pool,
/// and it is unknown; the rows are what make it known.
#[test]
fn class_file_without_the_rows_leaves_a_mixed_pool_unknown_baseline() {
    let pool = bare_class("Rings").add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert!(pool.unweighed().is_some());
    assert_eq!(pool.odds(COLD, 1).percent(), None);
    // Control: the rows the app ships fill it.
    assert!(weight_overrides()
        .rows
        .iter()
        .any(|r| r.class == "Rings" && r.mod_id == CAST_SPEED));
    let shipped = class("Rings").add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert!(shipped.odds(COLD, 1).percent().is_some());
}

/// A row on one of poe2db's placeholders: the installer puts its weight in
/// place, before and after it learnt to refuse a row over a real weight.
#[test]
fn weight_override_of_a_placeholder_is_accepted_baseline() {
    let row = cast_speed_rows(600).remove(0);
    let mut rings = bare_class("Rings").clone();
    assert_eq!(
        rings.apply_overrides(&[], std::slice::from_ref(&row)),
        Ok(())
    );
    let after = rings
        .find_mod(CAST_SPEED)
        .unwrap()
        .tiers_on("all")
        .iter()
        .find(|t| t.tier == row.tier)
        .unwrap();
    assert_eq!(after.weight, Some(600));
}

/// A row aimed at a tier poe2db has a real weight for: refused by the
/// installer, as every other misfit is, whatever the row says poe2db
/// shows, and the tier keeps poe2db's weight.
#[test]
fn weight_override_of_a_real_weight_is_refused() {
    let tier = &bare_class("Rings").find_mod(COLD).unwrap().tiers_on("all")[0];
    let real = tier.weight.expect("cold resistance has a real weight");
    for poe2db in [real, 1] {
        let row = WeightOverride {
            class: "Rings".into(),
            variant: "all".into(),
            mod_id: COLD.into(),
            tier: tier.tier,
            weight: real + 100,
            source: "Test Source".into(),
            url: "https://example.invalid/rings".into(),
            read: "2026-12-18".into(),
            poe2db,
            estimate: false,
            patch: None,
        };
        let mut rings = bare_class("Rings").clone();
        let error = rings.apply_overrides(&[], &[row]).unwrap_err();
        assert!(error.contains("real poe2db weight"), "{error}");
        assert!(error.contains(COLD), "{error}");
        let after = &rings.find_mod(COLD).unwrap().tiers_on("all")[0];
        assert_eq!((after.weight, &after.weight_source), (Some(real), &None));
    }
    // The shipped rows aim at none: loading every class applies them.
    for c in &index().classes {
        class(&c.class);
    }
}

#[test]
fn weight_override_that_does_not_fit_is_refused() {
    type Change = fn(&mut WeightOverride);
    let good = cast_speed_rows(600).remove(0);
    let apply = |change: Change| {
        let mut row = good.clone();
        change(&mut row);
        bare_class("Rings").clone().apply_overrides(&[], &[row])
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
    let twice = bare_class("Rings")
        .clone()
        .apply_overrides(&[], &[good.clone(), good.clone()])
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
/// extractor recorded for the page. (The shipped rows then give each of the
/// rings' a weight from another source: `shipped_weight_overrides_fit_the_class_files`.)
#[test]
fn a_placeholder_is_no_weight_once_read() {
    let raw = raw_class("Rings");
    let recorded = raw["pages"][0]["placeholders"]["normal"].as_u64().unwrap() as usize;
    assert!(recorded > 0);
    let rings = bare_class("Rings");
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

/// The rings' suffixes with an override for every placeholder: `flag`
/// marks each row an estimate.
fn rings_overridden(flag: bool) -> &'static ClassData {
    let mut rows = cast_speed_rows(600);
    for row in &mut rows {
        row.estimate = flag;
    }
    let mut rings = bare_class("Rings").clone();
    rings.apply_overrides(&[], &rows).unwrap();
    Box::leak(Box::new(rings))
}

/// poe2db's weights from a page fetched on `fetched`, as every class from
/// before 1.0 counts them.
fn pre_1_0(fetched: &str) -> Poe2dbWeights {
    Poe2dbWeights {
        fetched: fetched.to_string(),
        pre_1_0: true,
    }
}

fn test_source() -> CountedSource {
    CountedSource {
        name: "Test Source".into(),
        read: "2026-12-18".into(),
        patched: false,
    }
}

/// A pool that counts poe2db's weights and an override's names both, with
/// their dates, in words and as data; so does the shipped rings' suffix
/// pool, with Craft of Exile 2's.
#[test]
fn overridden_pool_names_both_sources() {
    let fetched = raw_fetched("Rings", "all");
    let pool = rings_overridden(false).add_pool("all", 82, &[Kind::Suffix], &[], None);
    let odds = pool.odds(COLD, 1);
    let Odds::Known { basis, weights, .. } = &odds else {
        panic!("expected known odds, got {odds:?}");
    };
    assert!(
        basis.contains(&format!("pre-1.0 weights from poe2db fetched {fetched}")),
        "{basis}"
    );
    assert!(
        basis.contains("tier weights from Test Source read 2026-12-18"),
        "{basis}"
    );
    assert!(!basis.contains("estimate"), "{basis}");
    assert!(!basis.contains("poe2db has no weight"), "{basis}");
    assert_eq!(
        weights,
        &WeightSources {
            poe2db: Some(pre_1_0(&fetched)),
            overrides: vec![test_source()],
            estimate: false,
        }
    );

    let shipped = class("Rings").add_pool("all", 82, &[Kind::Suffix], &[], None);
    let odds = shipped.odds(COLD, 1);
    let Odds::Known { basis, weights, .. } = &odds else {
        panic!("expected known odds, got {odds:?}");
    };
    // Cast speed's rows stand in for placeholders, life regeneration's for
    // weights the game's patch 1.0.1 changed.
    let rows = counted_rows("Rings", "all", 82, "suffix");
    let missing = placeholders(&raw_rows("Rings", "all", 82, "suffix"));
    let looked_up = rows.iter().filter(|r| r.read.is_some()).count();
    assert!(missing > 0 && looked_up > missing, "{looked_up} {missing}");
    assert_eq!(*basis, counted_basis(hits(&rows, COLD, 1), &rows, &fetched));
    assert!(!basis.contains("game data"), "{basis}");
    assert_eq!(weights.poe2db, Some(pre_1_0(&fetched)));
    assert_eq!(
        weights.overrides,
        [CountedSource {
            name: "Craft of Exile 2".into(),
            read: rows.iter().find_map(|r| r.read.clone()).unwrap(),
            patched: true,
        }]
    );
}

/// Every weight a pool counts is an override: its chance does not claim
/// poe2db's weights, and says poe2db has none for the pool. A test pool
/// (cast speed alone), and the shipped traps, whose every tier poe2db shows
/// only its placeholder for.
#[test]
fn pool_with_only_override_weights_says_poe2db_has_none() {
    let rings = rings_overridden(false);
    let others: Vec<String> = rings
        .mods
        .iter()
        .filter(|m| m.id != CAST_SPEED)
        .flat_map(|m| m.family.clone())
        .collect();
    let alone = rings.add_pool("all", 82, &[Kind::Suffix], &others, None);
    let traps = class("Traps").add_pool("all", 82, &[Kind::Prefix], &[], None);
    assert!(traps
        .entries
        .iter()
        .flat_map(|e| &e.tiers)
        .all(|t| t.weight_source.is_some()));
    for (pool, target) in [(alone, CAST_SPEED), (traps, LIFE)] {
        let odds = pool.odds(target, 1);
        let Odds::Known { basis, weights, .. } = &odds else {
            panic!("{target}: expected known odds, got {odds:?}");
        };
        assert!(
            basis.ends_with(", poe2db has no weight for this pool"),
            "{basis}"
        );
        assert!(!basis.contains("pre-1.0"), "{basis}");
        assert!(weights.poe2db_has_none(), "{weights:?}");
        assert_eq!(weights.poe2db, None);
    }
    // Control: a pool with poe2db's weights in it does not say so.
    let mixed = rings.add_pool("all", 82, &[Kind::Suffix], &[], None);
    let odds = mixed.odds(COLD, 1);
    assert!(!odds.weights().unwrap().poe2db_has_none());
}

/// A chance that counts a row flagged an estimate says so, with how many,
/// in words and as data; the same rows unflagged say nothing of it.
#[test]
fn pool_counting_a_flagged_row_says_estimate() {
    let count = cast_speed_rows(600).len();
    for flag in [true, false] {
        let pool = rings_overridden(flag).add_pool("all", 82, &[Kind::Suffix], &[], None);
        let odds = pool.odds(COLD, 1);
        let Odds::Known { basis, weights, .. } = &odds else {
            panic!("expected known odds, got {odds:?}");
        };
        assert_eq!(weights.estimate, flag);
        assert_eq!(basis.contains("estimate"), flag, "{basis}");
        if flag {
            assert!(
                basis.contains(&format!(
                    "tier weights from Test Source read 2026-12-18, {count} of them an estimate"
                )),
                "{basis}"
            );
        }
    }
    // The shipped file's flagged rows reach a chance the same way.
    let flagged = weight_overrides()
        .rows
        .iter()
        .find(|r| r.estimate && r.class == "Wands")
        .expect("a flagged wand row");
    let side = if flagged.mod_id.starts_with("prefix") {
        Kind::Prefix
    } else {
        Kind::Suffix
    };
    let pool = class("Wands").add_pool("all", 82, &[side], &[], None);
    let odds = pool.odds(&flagged.mod_id, 99);
    assert!(odds.weights().unwrap().estimate, "{odds:?}");
}

/// One placeholder left in a pool keeps it unknown, however many of the
/// others an override fills: one tier short of the rings' rows, and every
/// jewel pool, which no source weighs.
#[test]
fn pool_with_a_placeholder_left_stays_unknown() {
    let rows = cast_speed_rows(600);
    let mut partly = bare_class("Rings").clone();
    partly.apply_overrides(&[], &rows[1..]).unwrap();
    let pool = partly.add_pool("all", 82, &[Kind::Suffix], &[], None);
    assert!(pool.unweighed().is_some());
    assert_eq!(pool.odds(COLD, 1).weights(), None);
    let jewels = class("Jewels");
    assert!(!weight_overrides().rows.iter().any(|r| r.class == "Jewels"));
    for page in &jewels.pages {
        for side in [Kind::Prefix, Kind::Suffix] {
            let pool = jewels.add_pool(&page.variant, 82, &[side], &[], None);
            let reason = pool.unweighed().expect("a jewel pool has no weight");
            assert!(reason.contains("placeholder"), "{reason}");
        }
    }
}

/// A known chance carries which weights it counted; one that counts no
/// weight carries none, an unknown one no data at all, and a product
/// counts the weights of both.
#[test]
fn known_odds_carry_their_weight_sources() {
    let fetched = raw_fetched("Boots", "dex");
    let boots = class("Boots").add_pool("dex", 82, &[Kind::Prefix], &[], None);
    let poe2db_only = boots.odds(LIFE, 2);
    assert_eq!(
        poe2db_only.weights(),
        Some(&WeightSources {
            poe2db: Some(pre_1_0(&fetched)),
            ..Default::default()
        })
    );
    let rings = rings_overridden(true).add_pool("all", 82, &[Kind::Suffix], &[], None);
    let overridden = rings.odds(COLD, 1);
    let product = poe2db_only.times(&overridden);
    assert_eq!(
        product.weights(),
        Some(&WeightSources {
            poe2db: Some(pre_1_0(&fetched)),
            overrides: vec![test_source()],
            estimate: true,
        })
    );
    let modifiers = Odds::known(1, 4, "modifiers, each equally likely");
    assert_eq!(modifiers.weights(), Some(&WeightSources::default()));
    assert!(modifiers.weights().unwrap().is_empty());
    assert_eq!(overridden.times(&modifiers).weights(), overridden.weights());
    assert_eq!(Odds::unknown("no weight").weights(), None);
    assert_eq!(product.times(&Odds::unknown("no weight")).weights(), None);
    // A count of no weight serialises as it did; one of weights carries them.
    let json = serde_json::to_value(&modifiers).unwrap();
    assert!(json.get("weights").is_none(), "{json}");
    let json = serde_json::to_value(&product).unwrap();
    assert_eq!(json["weights"]["overrides"][0]["name"], "Test Source");
}

// --- a real poe2db weight a patch changed ----------------------------------

/// A table of one invented patch: cold resistance on rings rolls 80% as
/// often as before.
fn patches() -> Vec<WeightPatch> {
    vec![WeightPatch {
        patch: "9.9".into(),
        source: "Test notes".into(),
        url: None,
        read: "2026-12-24".into(),
        changes: vec![PatchChange {
            class: "Rings".into(),
            mods: vec![COLD.into()],
            percent: 80,
        }],
    }]
}

/// Rows the table backs, one for every tier of cold resistance.
fn patched_rows() -> Vec<WeightOverride> {
    raw_rows("Rings", "all", 100, "suffix")
        .iter()
        .filter(|r| r.id == COLD)
        .map(|r| {
            assert!(r.weight > 1 && r.weight % 5 == 0, "{r:?}");
            WeightOverride {
                weight: r.weight as u32 / 5 * 4,
                mod_id: COLD.into(),
                tier: r.tier,
                poe2db: r.weight as u32,
                patch: Some("9.9".into()),
                ..cast_speed_rows(600).remove(0)
            }
        })
        .collect()
}

/// The rings' suffix pool with every modifier but `keep` left out.
fn suffixes_of<'a>(rings: &'a ClassData, keep: &[&str]) -> Pool<'a> {
    let others: Vec<String> = rings
        .mods
        .iter()
        .filter(|m| !keep.contains(&m.id.as_str()))
        .flat_map(|m| m.family.clone())
        .collect();
    rings.add_pool("all", 82, &[Kind::Suffix], &others, None)
}

/// A row the patch notes back replaces poe2db's stale weight, and the tier
/// says which patch it rests on.
#[test]
fn a_patch_row_replaces_a_stale_real_weight() {
    let rows = patched_rows();
    let mut rings = bare_class("Rings").clone();
    rings.apply_overrides(&patches(), &rows).unwrap();
    for (row, tier) in rows
        .iter()
        .zip(rings.find_mod(COLD).unwrap().tiers_on("all"))
    {
        assert_eq!((row.tier, Some(row.weight)), (tier.tier, tier.weight));
        assert_ne!(row.weight, row.poe2db);
        let source = tier.weight_source.as_ref().unwrap();
        assert_eq!(source.patch.as_deref(), Some("9.9"));
    }
    // The table alone changes nothing.
    let mut untouched = bare_class("Rings").clone();
    untouched.apply_overrides(&patches(), &[]).unwrap();
    assert_eq!(&untouched, bare_class("Rings"));
}

/// Every link of the proof is needed: each case breaks one, and the row is
/// refused by name with the tier left as poe2db has it.
#[test]
fn a_patch_row_that_does_not_prove_its_change_is_refused() {
    type Change = fn(&mut Vec<WeightPatch>, &mut WeightOverride);
    let refused: [(&str, Change); 14] = [
        ("not in the table", |_, r| r.patch = Some("9.8".into())),
        ("not in the table", |p, _| p.clear()),
        ("0 changes", |p, _| {
            p[0].changes[0].mods = vec![CAST_SPEED.into()]
        }),
        ("0 changes", |p, _| p[0].changes[0].class = "Amulets".into()),
        ("2 changes", |p, _| {
            let again = p[0].changes[0].clone();
            p[0].changes.push(again);
        }),
        // poe2db changed its number: the row no longer matches it.
        ("another one", |_, r| r.poe2db += 100),
        ("another one", |_, r| r.poe2db = 1),
        ("does not change", |p, r| {
            p[0].changes[0].percent = 100;
            r.weight = r.poe2db;
        }),
        ("is not 80%", |_, r| r.weight += 1),
        ("is not 80%", |_, r| r.weight -= 1),
        ("is not 81%", |p, _| p[0].changes[0].percent = 81),
        ("no estimate", |_, r| r.estimate = true),
        ("not a weight", |_, r| r.weight = 1),
        // Without its patch it is any other override of a real weight, even
        // where the table lists the modifier.
        ("real poe2db weight", |_, r| r.patch = None),
    ];
    let good = patched_rows().remove(0);
    let apply = |table: &[WeightPatch], row: WeightOverride| {
        let mut rings = bare_class("Rings").clone();
        let result = rings.apply_overrides(table, &[row]);
        assert_eq!(result.is_err(), &rings == bare_class("Rings"));
        result
    };
    assert_eq!(apply(&patches(), good.clone()), Ok(()));
    for (why, change) in refused {
        let (mut table, mut row) = (patches(), good.clone());
        change(&mut table, &mut row);
        let error = apply(&table, row).unwrap_err();
        assert!(error.contains(why), "{why}: {error}");
        assert!(error.contains("Rings") && error.contains(COLD), "{error}");
    }
    // A patch changes a weight; it gives none to a tier poe2db has none for.
    let mut table = patches();
    table[0].changes[0].mods = vec![CAST_SPEED.into()];
    let mut row = cast_speed_rows(600).remove(0);
    row.patch = Some("9.9".into());
    let error = apply(&table, row).unwrap_err();
    assert!(error.contains("no real weight"), "{error}");
    // Twice is twice, whatever backs the second.
    let twice = bare_class("Rings")
        .clone()
        .apply_overrides(&patches(), &[good.clone(), good])
        .unwrap_err();
    assert!(twice.contains("twice"), "{twice}");
}

/// The file's two shapes: with a table and rows that name a patch, and as
/// it was, with neither key written.
#[test]
fn weight_override_file_reads_with_and_without_patches() {
    let row = r#"{"class": "Rings", "variant": "all", "mod": "m", "tier": 1, "weight": 750,
        "source": "S", "url": "https://example.invalid", "read": "2026-12-24", "poe2db": 500"#;
    let with = format!(
        r#"{{"schema": 1, "source_note": "n", "patches": [{{"patch": "1.0.1", "source": "notes",
        "url": null, "read": "2026-12-24", "changes": [{{"class": "Rings", "mods": ["m"],
        "percent": 150}}]}}], "rows": [{row}, "patch": "1.0.1"}}]}}"#
    );
    let file: WeightOverrides = serde_json::from_str(&with).unwrap();
    assert_eq!(file.patches[0].changes[0].percent, 150);
    assert_eq!(
        (&file.patches[0].url, file.rows[0].estimate),
        (&None, false)
    );
    assert_eq!(file.rows[0].patch.as_deref(), Some("1.0.1"));
    let without = format!(r#"{{"schema": 1, "source_note": "n", "rows": [{row}}}]}}"#);
    let file: WeightOverrides = serde_json::from_str(&without).unwrap();
    assert_eq!((file.patches.len(), &file.rows[0].patch), (0, &None));
    let back = serde_json::to_value(&file).unwrap();
    assert!(back.get("patches").is_none() && back["rows"][0].get("patch").is_none());
    let unknown = with.replace(r#""percent""#, r#""force""#);
    assert!(serde_json::from_str::<WeightOverrides>(&unknown).is_err());
}

/// A pool whose every weight is an override, one of them over a real weight
/// of poe2db's: poe2db does have a weight for it, so nothing says it has
/// none. The same pool over placeholders alone does (the control).
#[test]
fn a_patched_pool_never_says_poe2db_has_no_weight() {
    let mut rows = patched_rows();
    rows.extend(cast_speed_rows(600));
    let mut rings = bare_class("Rings").clone();
    rings.apply_overrides(&patches(), &rows).unwrap();
    for (keep, target, none) in [
        (&[COLD, CAST_SPEED][..], COLD, false),
        (&[COLD][..], COLD, false),
        (&[CAST_SPEED][..], CAST_SPEED, true),
    ] {
        let odds = suffixes_of(&rings, keep).odds(target, 1);
        let Odds::Known { basis, weights, .. } = &odds else {
            panic!("{keep:?}: expected known odds, got {odds:?}");
        };
        assert_eq!(weights.poe2db, None, "{keep:?}");
        assert_eq!(weights.poe2db_has_none(), none, "{keep:?}: {weights:?}");
        assert_eq!(basis.contains("poe2db has no weight"), none, "{basis}");
        // One source, said once, whichever of its weights are patched.
        assert_eq!(basis.matches("Test Source").count(), 1, "{basis}");
        let patched = CountedSource {
            patched: !none,
            ..test_source()
        };
        assert_eq!(weights.overrides, [patched], "{keep:?}");
    }
    // A product counts the source once, and stays patched either way round.
    let of = |keep: &[&str], id| {
        suffixes_of(&rings, keep)
            .odds(id, 1)
            .weights()
            .unwrap()
            .clone()
    };
    let (patched, plain) = (of(&[COLD], COLD), of(&[CAST_SPEED], CAST_SPEED));
    for both in [patched.and(&plain), plain.and(&patched)] {
        assert_eq!(both.overrides.len(), 1);
        assert!(both.overrides[0].patched && !both.poe2db_has_none());
    }
}

/// poe2db had no weight for a class 1.0 added on 2026-12-17 and first weighed
/// Daggers by 2026-12-24 (the other six still show only its placeholder), so
/// a chance on one does not call its weights pre-1.0; every other class's
/// still are.
#[test]
fn a_class_since_1_0_has_no_pre_1_0_weights() {
    for name in CLASSES_SINCE_1_0 {
        assert!(index().classes.iter().any(|c| c.class == name), "{name}");
    }
    for c in &index().classes {
        let since = CLASSES_SINCE_1_0.contains(&c.class.as_str());
        let mut data = bare_class(&c.class).clone();
        let tiers = data.mods.iter_mut().flat_map(|m| m.tiers.values_mut());
        for tier in tiers.flatten() {
            assert_eq!(tier.since_1_0, since, "{}", c.class);
            tier.weight = Some(500);
        }
        let page = &data.pages[0];
        let (variant, fetched) = (page.variant.clone(), page.fetched.clone());
        let pool = data.add_pool(&variant, 82, &[Kind::Prefix], &[], None);
        let odds = pool.odds(pool.entries[0].id, 99);
        let Odds::Known { basis, weights, .. } = &odds else {
            panic!("{}: expected known odds, got {odds:?}", c.class);
        };
        let words = format!("weights from poe2db fetched {fetched}");
        let age = if since { "" } else { "pre-1.0 " };
        assert!(
            basis.ends_with(&format!(" weight, {age}{words}")),
            "{basis}"
        );
        let counted = Poe2dbWeights {
            fetched,
            pre_1_0: !since,
        };
        assert_eq!(weights.poe2db, Some(counted), "{}", c.class);
    }
}

/// The daggers' weights are poe2db's since its fetch of 2026-12-24, after
/// 1.0: every tier is its own weight, none looked up, and a chance names the
/// page without calling it pre-1.0. The control, the rings, still are.
#[test]
fn a_dagger_pool_does_not_call_its_weights_pre_1_0() {
    let daggers = class("Daggers").add_pool("all", 82, &[Kind::Prefix], &[], None);
    let mut tiers = daggers.entries.iter().flat_map(|e| &e.tiers);
    assert!(tiers.all(|t| t.weight.is_some() && t.weight_source.is_none()));
    let odds = daggers.odds("prefix-adds-to-cold-damage", 1);
    let Odds::Known { basis, weights, .. } = &odds else {
        panic!("expected known odds, got {odds:?}");
    };
    let fetched = raw_fetched("Daggers", "all");
    assert!(basis.ends_with(&format!(" weight, weights from poe2db fetched {fetched}")), "{basis}");
    assert!(!weights.poe2db_has_none() && weights.overrides.is_empty());
    assert_eq!(weights.poe2db, Some(Poe2dbWeights { fetched, pre_1_0: false }));

    let rings = class("Rings").add_pool("all", 82, &[Kind::Prefix], &[], None);
    let odds = rings.odds(LIFE, 1);
    assert!(odds.weights().unwrap().poe2db.as_ref().unwrap().pre_1_0);
}

/// The shipped rows of the patch, once poe2db shows the new weight itself:
/// the row no longer matches what it replaces, and the data does not load
/// with it. The control: against today's page every one applies.
#[test]
fn a_patch_row_misfits_once_poe2db_moves() {
    let shipped: WeightOverrides =
        serde_json::from_str(include_str!("../../../data/weight-overrides.json")).unwrap();
    let rows: Vec<WeightOverride> = shipped.rows.into_iter().filter(|r| r.patch.is_some()).collect();
    assert!(!rows.is_empty());
    for row in &rows {
        let one = std::slice::from_ref(row);
        let page = bare_class(&row.class);
        page.clone().apply_overrides(&shipped.patches, one).unwrap();
        let mut moved = page.clone();
        let m = moved.mods.iter_mut().find(|m| m.id == row.mod_id).unwrap();
        let tiers = m.tiers.get_mut(&row.variant).unwrap();
        tiers.iter_mut().find(|t| t.tier == row.tier).unwrap().weight = Some(row.weight);
        let error = moved.apply_overrides(&shipped.patches, one).unwrap_err();
        assert!(error.contains(&row.mod_id) && error.contains("another one"), "{error}");
    }
}
