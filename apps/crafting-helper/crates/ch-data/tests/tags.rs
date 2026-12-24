//! The catalyst tags of the Amulets, Rings and Jewels files, and a pool that
//! favours the modifiers of one tag (docs/models/crafting-slots-spec.md,
//! "Catalysing Exaltation in state order"). The baselines: no other class
//! has a tag, and a pool nobody favours weighs as it always did.

mod common;

use std::collections::BTreeSet;

use ch_data::{class_data_by_name, index, ClassData, Kind, Odds, Section};
use common::raw_class;

const TAGS: [&str; 13] = [
    "attack", "attribute", "caster", "chaos", "cold", "defences", "fire", "life", "lightning", "mana", "minion",
    "physical", "speed",
];
const TAGGED: [&str; 3] = ["Amulets", "Rings", "Jewels"];
const LIFE: &str = "prefix-to-maximum-life";

fn class(name: &str) -> &'static ClassData {
    class_data_by_name(name).unwrap_or_else(|| panic!("no data for {name}"))
}

fn tagged(data: &ClassData, tag: &str) -> BTreeSet<String> {
    data.mods
        .iter()
        .filter(|m| m.tags.iter().any(|t| t == tag))
        .map(|m| m.id.clone())
        .collect()
}

#[test]
fn the_catalyst_tags_load() {
    for name in TAGGED {
        let data = class(name);
        let raw = raw_class(name);
        let mut seen = BTreeSet::new();
        for row in raw["mods"].as_array().unwrap() {
            let loaded = data.find_mod(row["id"].as_str().unwrap()).unwrap();
            let want: Vec<&str> = row["tags"]
                .as_array()
                .map(|tags| tags.iter().map(|t| t.as_str().unwrap()).collect())
                .unwrap_or_default();
            assert_eq!(loaded.tags, want, "{name} {}", loaded.id);
            assert_eq!(row["section"] == "normal", row.get("tags").is_some(), "{name} {}", loaded.id);
            seen.extend(loaded.tags.iter().cloned());
        }
        assert!(seen.iter().all(|t| TAGS.contains(&t.as_str())), "{name}: {seen:?}");
    }
    let ring = class("Rings").find_mod(LIFE).unwrap();
    assert_eq!(ring.tags, ["life"]);
}

/// Every other class loads with no tag at all, and so does a modifier this
/// crate derives (an essence's own).
#[test]
fn no_other_class_has_a_tag_baseline() {
    for c in index().classes.iter() {
        for m in &class(&c.class).mods {
            if !TAGGED.contains(&c.class.as_str()) || m.section != Section::Normal {
                assert!(m.tags.is_empty(), "{} {}", c.class, m.id);
            }
        }
    }
}

fn counts(odds: &Odds) -> (u64, u64) {
    match odds {
        Odds::Known { hits, total, .. } => (*hits, *total),
        other => panic!("expected known odds, got {other:?}"),
    }
}

/// A favoured pool: every modifier of the tag weighs five times, the target
/// or not, and the rest as before. Counted tier by tier, a placeholder with
/// its override's weight.
#[test]
fn a_favoured_pool_weighs_the_tag_five_times() {
    let rings = class("Rings");
    let life = tagged(rings, "life");
    assert!(life.contains(LIFE) && life.len() > 1, "{life:?}");
    for level in [None, Some(35), Some(50)] {
        let pool = rings.add_pool("all", 82, &[Kind::Prefix, Kind::Suffix], &[], level);
        let rows: Vec<(String, u64)> = pool
            .entries
            .iter()
            .flat_map(|e| e.tiers.iter().map(|t| (e.id.to_string(), u64::from(t.weight.unwrap()))))
            .collect();
        let sum = |keep: &dyn Fn(&str) -> bool| -> u64 {
            rows.iter().filter(|(id, _)| keep(id)).map(|(_, w)| w).sum()
        };
        let weight = |id: &str| sum(&|m| m == id);
        let of_tag = sum(&|m| life.contains(m));
        let whole = sum(&|_| true);
        assert!(weight(LIFE) < of_tag && of_tag < whole);

        // Baseline: nothing favoured, or a favour no modifier has.
        let plain = pool.odds(LIFE, 99);
        assert_eq!(counts(&plain), (weight(LIFE), whole));
        assert_eq!(pool.clone().favouring(5, |_| false).odds(LIFE, 99), plain);

        let favoured = pool.favouring(5, |id| life.contains(id));
        assert_eq!(counts(&favoured.odds(LIFE, 99)), (5 * weight(LIFE), whole + 4 * of_tag));
        // A modifier without the tag weighs as before, in a larger pool.
        let mana = "prefix-to-maximum-mana";
        assert_eq!(counts(&favoured.odds(mana, 99)), (weight(mana), whole + 4 * of_tag));
    }
}

/// What the pool's shape settles stays settled: a pool of the target alone
/// is certain with a favour, and one without it certain not to hit.
#[test]
fn a_favour_changes_no_certainty() {
    let rings = class("Rings");
    let mut pool = rings.add_pool("all", 82, &[Kind::Prefix], &[], None);
    pool.entries.retain(|e| e.id == LIFE);
    let pool = pool.favouring(5, |id| id == LIFE);
    assert_eq!(pool.odds(LIFE, 99).percent(), Some(100.0));
    assert_eq!(pool.certainty("prefix-to-maximum-mana", 99).and_then(|o| o.percent()), Some(0.0));
}
