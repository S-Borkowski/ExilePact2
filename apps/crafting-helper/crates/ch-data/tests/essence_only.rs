//! Essence- and alloy-only modifiers: a Perfect essence's own modifier, an
//! alloy's, and the other modifiers only an essence adds, loaded as class
//! modifiers of the `essence` section so a craft can aim at one.
//!
//! The rule (our own, from the shipped data): an essence entry (an alloy is
//! one) is essence-only when it removes a modifier, is not
//! Essence of the Abyss or of the Breach, matches no class modifier on any
//! variant it lists, has at least one value, is the only entry of its name
//! and side in the class, and no class modifier on its side has exactly its
//! lines. Each becomes one modifier, `essence-<side>-<the essence's id>`,
//! with one tier (tier 1) per listed variant, and its essence's match points
//! at it. The baseline compares every pool and match with the class files
//! parsed raw, so the derivation can add the new section and change nothing
//! else.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use ch_data::{
    class_data_by_name, index, join, ClassData, JoinResult, Kind, Section, TierRule,
    EMBEDDED_CLASSES,
};
use common::raw_class;
use serde_json::Value;

/// Every class name and variant the index lists.
fn classes() -> Vec<(String, Vec<String>)> {
    index()
        .classes
        .iter()
        .map(|c| (c.class.clone(), c.variants.clone()))
        .collect()
}

fn loaded(name: &str) -> &'static ClassData {
    class_data_by_name(name).unwrap_or_else(|| panic!("no class {name}"))
}

/// The ids of the raw file's `section` modifiers on `kind` with a tier on
/// `variant` at or below `item_level`.
fn raw_ids(raw: &Value, variant: &str, item_level: u32, section: &str, kind: Option<&str>) -> BTreeSet<String> {
    raw["mods"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["section"] == section && kind.is_none_or(|k| m["kind"] == k))
        .filter(|m| {
            m["tiers"][variant]
                .as_array()
                .is_some_and(|ts| ts.iter().any(|t| t["ilvl"].as_u64().unwrap() <= u64::from(item_level)))
        })
        .map(|m| m["id"].as_str().unwrap().to_string())
        .collect()
}

/// Every non-null essence match of the raw file, by (name, side, variant).
fn raw_matches(raw: &Value) -> BTreeMap<(String, String, String), (String, u64)> {
    let mut out = BTreeMap::new();
    for e in raw["essences"].as_array().unwrap() {
        for (variant, m) in e["matches"].as_object().unwrap() {
            if m.is_null() {
                continue;
            }
            out.insert(
                (
                    e["name"].as_str().unwrap().to_string(),
                    e["kind"].as_str().unwrap().to_string(),
                    variant.clone(),
                ),
                (m["mod"].as_str().unwrap().to_string(), m["tier"].as_u64().unwrap()),
            );
        }
    }
    out
}

/// The loaded class's matches that the raw file also holds non-null.
fn loaded_matches(data: &ClassData) -> BTreeMap<(String, String, String), (String, u64)> {
    let mut out = BTreeMap::new();
    for e in &data.essences {
        let side = match e.kind {
            Kind::Prefix => "prefix",
            Kind::Suffix => "suffix",
        };
        for (variant, m) in &e.matches {
            if let Some(m) = m {
                out.insert(
                    (e.name.clone(), side.to_string(), variant.clone()),
                    (m.mod_id.clone(), u64::from(m.tier)),
                );
            }
        }
    }
    out
}

const LEVELS: [u32; 3] = [1, 75, 100];

#[test]
fn pools_and_essence_matches_are_unchanged_baseline() {
    let mut checked = 0;
    for (name, variants) in classes() {
        let raw = raw_class(&name);
        let data = loaded(&name);
        for variant in &variants {
            for level in LEVELS {
                for (kind, side) in [(Kind::Prefix, "prefix"), (Kind::Suffix, "suffix")] {
                    let pool: BTreeSet<String> = data
                        .add_pool(variant, level, &[kind], &[], None)
                        .entries
                        .iter()
                        .map(|e| e.id.to_string())
                        .collect();
                    assert_eq!(
                        pool,
                        raw_ids(&raw, variant, level, "normal", Some(side)),
                        "{name} {variant} {level} {side}: the add pool"
                    );
                }
                let valid = data.valid_mods(variant, level);
                let ids = |v: &[ch_data::ValidMod]| -> BTreeSet<String> {
                    v.iter().map(|m| m.id.to_string()).collect()
                };
                assert_eq!(
                    ids(&valid.normal),
                    raw_ids(&raw, variant, level, "normal", None),
                    "{name} {variant} {level}: the normal valid mods"
                );
                assert_eq!(
                    ids(&valid.desecrated),
                    raw_ids(&raw, variant, level, "desecrated", None),
                    "{name} {variant} {level}: the desecrated valid mods"
                );
                checked += 1;
            }
        }
        // Every match the file gives stays; the loaded copy may add only
        // matches the file leaves null.
        let file = raw_matches(&raw);
        let mine = loaded_matches(data);
        for (key, want) in &file {
            assert_eq!(mine.get(key), Some(want), "{name} {key:?}");
        }
    }
    assert_eq!(EMBEDDED_CLASSES.len(), 28);
    assert!(checked > 28 * LEVELS.len(), "{checked}");
}

const ICE: &str = "essence-prefix-perfect-essence-of-ice";

/// The raw entries the rule makes essence- or alloy-only, by class: worked
/// from the class files' JSON, not through the derivation.
fn raw_essence_only() -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for (name, _) in classes() {
        let raw = raw_class(&name);
        let essences = raw["essences"].as_array().unwrap();
        let mods = raw["mods"].as_array().unwrap();
        for e in essences {
            let same = essences
                .iter()
                .filter(|o| o["name"] == e["name"] && o["kind"] == e["kind"])
                .count();
            let only = e["removes"] == true
                && e["name"] != "Essence of the Abyss"
                && e["name"] != "Essence of the Breach"
                && e["matches"].as_object().unwrap().values().all(Value::is_null)
                && !e["values"].as_array().unwrap().is_empty()
                && same == 1
                && !mods.iter().any(|m| m["kind"] == e["kind"] && m["lines"] == e["lines"]);
            if only {
                out.push((name.clone(), e.clone()));
            }
        }
    }
    out
}

#[test]
fn an_essence_only_modifier_is_a_class_modifier() {
    let data = loaded("Talismans");
    let m = data.find_mod(ICE).expect("Perfect Essence of Ice's modifier");
    assert_eq!(m.section, Section::Essence);
    assert_eq!(m.kind, Kind::Prefix);
    assert_eq!(m.family, ["MartialWeaponGainedDamage"]);
    assert_eq!(m.lines, ["Gain #% of Damage as Extra Cold Damage"]);
    let tiers = m.tiers_on("all");
    assert_eq!(tiers.len(), 1, "one tier");
    let t = &tiers[0];
    assert_eq!((t.tier, t.ilvl, t.weight), (1, 72, None));
    assert_eq!(t.values, [[25.0, 33.0]]);
    assert_eq!(t.name, "Perfect Essence of Ice");
    let found = data.essences_for(ICE, "all", 1);
    let names: Vec<&str> = found.iter().map(|f| f.essence.name.as_str()).collect();
    assert_eq!(names, ["Perfect Essence of Ice"]);
    assert_eq!(found[0].tier, 1);
    // It is valid on the item from its essence's level, in its own list.
    let valid = data.valid_mods("all", 80);
    assert!(valid.essence.iter().any(|v| v.id == ICE && v.best_tier == 1));
    assert!(!valid.normal.iter().chain(&valid.desecrated).any(|v| v.id == ICE));
    assert!(!data.valid_mods("all", 71).essence.iter().any(|v| v.id == ICE));
    // The control: a pool modifier keeps its section and its essences.
    let cold = data.find_mod("prefix-adds-to-cold-damage").unwrap();
    assert_eq!(cold.section, Section::Normal);
}

#[test]
fn essence_only_mods_are_in_no_pool() {
    let mut seen = 0;
    for (name, variants) in classes() {
        let data = loaded(&name);
        let only: BTreeSet<&str> = data
            .mods
            .iter()
            .filter(|m| m.section == Section::Essence)
            .map(|m| m.id.as_str())
            .collect();
        seen += only.len();
        for variant in &variants {
            for kind in [Kind::Prefix, Kind::Suffix] {
                let pool = data.add_pool(variant, 100, &[kind], &[], None);
                assert!(
                    pool.entries.iter().all(|e| !only.contains(e.id)),
                    "{name} {variant}: an essence-only modifier in the add pool"
                );
            }
            for m in data.mods.iter().filter(|m| m.section == Section::Essence) {
                assert!(m.tiers_on(variant).iter().all(|t| t.weight.is_none()), "{}", m.id);
                assert!(m.id.starts_with("essence-"), "{}", m.id);
            }
        }
    }
    assert_eq!(seen, 93 + 122);
}

/// Swift Alloy on Rings: until 2026-12-24 no class modifier, so no craft
/// could aim at it.
const SWIFT: &str = "essence-suffix-swift-alloy";

/// A rare ring with Swift Alloy's modifier (constructed: names and numbers
/// only), its header as an essence's crafted modifier's.
const RING_WITH_SWIFT: &str = "Item Class: Rings
Rarity: Rare
Doom Loop
Amethyst Ring
--------
Item Level: 76
--------
{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }
+95(90-104) to maximum Mana
{ Crafted Suffix Modifier — Attack, Speed }
8(7-9)% increased Attack Speed
";

#[test]
fn an_alloy_only_modifier_is_a_class_modifier() {
    let data = loaded("Rings");
    let m = data.find_mod(SWIFT).expect("Swift Alloy's modifier");
    assert_eq!((m.section, m.kind), (Section::Essence, Kind::Suffix));
    assert_eq!(m.lines, ["#% increased Attack Speed"]);
    let [tier] = m.tiers_on("all") else {
        panic!("one tier: {:?}", m.tiers_on("all"))
    };
    assert_eq!((tier.tier, tier.ilvl, tier.weight), (1, 45, None));
    assert_eq!((tier.name.as_str(), &tier.values[..]), ("Swift Alloy", &[[7.0, 9.0]][..]));
    let found = data.essences_for(SWIFT, "all", 1);
    let names: Vec<&str> = found.iter().map(|f| f.essence.name.as_str()).collect();
    assert_eq!(names, ["Swift Alloy"]);
    assert!(data.valid_mods("all", 76).essence.iter().any(|v| v.id == SWIFT));
    assert!(!data.valid_mods("all", 44).essence.iter().any(|v| v.id == SWIFT));

    // An item that carries it joins it.
    let joined = join(&ch_item::parse(RING_WITH_SWIFT).unwrap());
    assert!(
        joined.mods.iter().any(|m| matches!(&m.result, JoinResult::Matched(x) if x.mod_id == SWIFT)),
        "{:?}",
        joined.mods
    );

    // Control: an alloy whose lines a pool modifier has stays out, and so
    // does the one with no value.
    for (class, alloy) in [
        ("Staves", "Mystic Alloy"),
        ("Staves", "Prismatic Alloy"),
        ("Wands", "Mystic Alloy"),
        ("Wands", "Prismatic Alloy"),
        ("Talismans", "The Runefather's Alloy"),
    ] {
        let data = loaded(class);
        let entry = data.essences.iter().find(|e| e.name == alloy);
        let entry = entry.unwrap_or_else(|| panic!("{class} has {alloy}"));
        assert!(entry.matches.values().all(Option::is_none), "{class} {alloy}");
        assert!(data.find_mod(&ch_data::essence_only_id(alloy, entry.kind)).is_none(), "{class} {alloy}");
    }
}

/// An item line tells two of them apart: no two of a class share a side and
/// lines.
#[test]
fn no_two_essence_only_mods_share_a_side_and_lines() {
    for (name, _) in classes() {
        let mut seen = BTreeSet::new();
        for m in loaded(&name).mods.iter().filter(|m| m.section == Section::Essence) {
            let side = if m.kind == Kind::Prefix { "prefix" } else { "suffix" };
            assert!(seen.insert((side, &m.lines)), "{name} {}", m.id);
        }
    }
}

#[test]
fn excluded_essences_stay_unmatched() {
    let null_everywhere = |class: &str, essence: &str| {
        let data = loaded(class);
        let entries: Vec<_> = data.essences.iter().filter(|e| e.name == essence).collect();
        assert!(!entries.is_empty(), "{class} has {essence}");
        for e in entries {
            assert!(
                e.matches.values().all(Option::is_none),
                "{class} {essence}: {:?}",
                e.matches
            );
        }
    };
    null_everywhere("Talismans", "Essence of the Abyss");
    null_everywhere("Rings", "Essence of the Breach");
    null_everywhere("Amulets", "Perfect Essence of the Infinite");
    // The four whose lines equal a pool modifier's: an item line of theirs
    // cannot be told from that modifier's.
    for (class, essence) in [
        ("Staves", "Perfect Essence of Sorcery"),
        ("Wands", "Perfect Essence of Sorcery"),
        ("Amulets", "Perfect Essence of Enhancement"),
        ("Foci", "Perfect Essence of Alacrity"),
    ] {
        null_everywhere(class, essence);
        let data = loaded(class);
        assert!(!data
            .mods
            .iter()
            .any(|m| m.section == Section::Essence && m.tiers_on("all").iter().any(|t| t.name == essence)));
    }
    // No derived modifier for any of them anywhere.
    for (name, _) in classes() {
        for m in loaded(&name).mods.iter().filter(|m| m.section == Section::Essence) {
            for t in m.tiers.values().flatten() {
                assert!(
                    !["Essence of the Abyss", "Essence of the Breach", "Perfect Essence of the Infinite"]
                        .contains(&t.name.as_str()),
                    "{name} {}",
                    m.id
                );
            }
        }
    }
}

#[test]
fn the_shipped_data_has_93_essence_only_and_122_alloy_only_mods() {
    let raw = raw_essence_only();
    let (alloys, essences): (Vec<_>, Vec<_>) = raw.iter().partition(|(_, e)| e["alloy"] == true);
    assert_eq!((essences.len(), alloys.len()), (93, 122), "worked from the raw files");
    // Loaded, by class: the essences' and the alloys', told apart by the
    // name their one tier carries.
    let mut by_class: BTreeMap<String, usize> = BTreeMap::new();
    let mut alloys_by_class: BTreeMap<String, usize> = BTreeMap::new();
    for (name, _) in classes() {
        for m in loaded(&name).mods.iter().filter(|m| m.section == Section::Essence) {
            let tier = m.tiers.values().flatten().next().unwrap();
            let of = if tier.name.ends_with("Alloy") { &mut alloys_by_class } else { &mut by_class };
            *of.entry(name.clone()).or_default() += 1;
        }
    }
    assert_eq!(by_class.values().sum::<usize>(), 93, "{by_class:?}");
    assert_eq!(by_class.get("Talismans"), Some(&7));
    // 20 classes hold at least one (counted from the data, 2026-12-24).
    assert_eq!(by_class.len(), 20, "{by_class:?}");
    // Every class but Jewels holds an alloy's (counted 2026-12-24).
    assert_eq!(alloys_by_class.values().sum::<usize>(), 122, "{alloys_by_class:?}");
    assert_eq!(alloys_by_class.len(), 27, "{alloys_by_class:?}");
    assert!(!alloys_by_class.contains_key("Jewels"));
    // Each raw entry became its modifier, and its essence names it.
    for (name, e) in &raw {
        let data = loaded(name);
        let kind = if e["kind"] == "prefix" { Kind::Prefix } else { Kind::Suffix };
        let id = ch_data::essence_only_id(e["name"].as_str().unwrap(), kind);
        let m = data.find_mod(&id).unwrap_or_else(|| panic!("{name} {id}"));
        assert_eq!(m.section, Section::Essence);
        for v in e["variants"].as_array().unwrap() {
            let v = v.as_str().unwrap();
            let found = data.essences_for(&id, v, 1);
            assert_eq!(found.len(), 1, "{name} {id} {v}");
            assert_eq!(found[0].essence.name, e["name"].as_str().unwrap());
        }
    }
    let perfect = raw
        .iter()
        .filter(|(_, e)| e["name"].as_str().unwrap().starts_with("Perfect "))
        .count();
    assert_eq!(perfect, 77);
    // The two of the game's patch 1.0.1, one modifier on each class they
    // work on, all of one family that no pool modifier has.
    let of = |essence: &str| -> Vec<&str> {
        let own = raw.iter().filter(|(_, e)| e["name"] == essence);
        own.map(|(class, e)| {
            assert_eq!((&e["kind"], &e["ilvl"]), (&"suffix".into(), &63.into()), "{class}");
            assert_eq!(e["family"], serde_json::json!(["CorruptedBloodFromAmbush"]), "{class}");
            assert_eq!(e["lines"].as_array().unwrap().len(), 2, "{class}");
            class.as_str()
        })
        .collect()
    };
    assert_eq!(of("Essence of the Sanguar"), ["Wands", "Staves"]);
    assert_eq!(of("Bloodbound Essence").len(), 11);
    for (name, _) in classes() {
        let shared = loaded(&name).mods.iter().find(|m| {
            m.section != Section::Essence && m.family.iter().any(|f| f == "CorruptedBloodFromAmbush")
        });
        assert_eq!(shared, None, "{name}");
    }
}

/// The owner's Talisman shape with Perfect Essence of Ice's modifier on it
/// (constructed: names and numbers only). The header's affix name for an
/// essence's modifier is not established, so this header has none and the
/// join decides by the value.
const TALISMAN_WITH_ICE: &str = "Item Class: Talismans
Rarity: Rare
Ghoul Ruin
Alpha Talisman
--------
Requires: Level 75
--------
Item Level: 80
--------
{ Implicit Modifier }
+16(14-18)% to Block chance
--------
{ Fractured Prefix Modifier \"Freezing\" (Tier: 6) — Damage, Elemental, Cold, Attack }
Adds 25(23-28) to 39(35-43) Cold Damage (fractured)
{ Crafted Prefix Modifier — Damage, Elemental, Cold }
Gain 30(25-33)% of Damage as Extra Cold Damage
{ Prefix Modifier \"Gleaming\" (Tier: 5) — Damage, Physical, Attack }
Adds 16(13-20) to 28(23-34) Physical Damage
";

#[test]
fn an_item_with_an_essence_only_modifier_joins_it() {
    let item = ch_item::parse(TALISMAN_WITH_ICE).unwrap();
    let joined = join(&item);
    let found: Vec<(String, Section, u32, TierRule)> = joined
        .mods
        .iter()
        .filter_map(|m| match &m.result {
            JoinResult::Matched(x) => Some((x.mod_id.clone(), x.section, x.tier, x.decided_by)),
            JoinResult::Bloodforged(_) | JoinResult::Unmatched { .. } => None,
        })
        .collect();
    assert_eq!(found.len(), 3, "{:?}", joined.mods);
    assert!(
        found.contains(&(ICE.to_string(), Section::Essence, 1, TierRule::Values)),
        "{found:?}"
    );
    // The control: a value outside the essence's range joins nothing.
    let outside = TALISMAN_WITH_ICE.replace("Gain 30(25-33)%", "Gain 40(25-33)%");
    let joined = join(&ch_item::parse(&outside).unwrap());
    assert!(!joined
        .mods
        .iter()
        .any(|m| matches!(&m.result, JoinResult::Matched(x) if x.mod_id == ICE)));
}
