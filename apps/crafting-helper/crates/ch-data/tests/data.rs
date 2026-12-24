//! ch-data against the embedded data (2026-12-24 extraction) and the real
//! item texts in `ch-item`'s `fixtures/real/`, read in place.

mod common;

use std::fs;
use std::path::PathBuf;

use ch_data::{
    add_odds, class_data, index, join, variant_of, AddOptions, ClassData, JoinResult, Kind, Odds,
    Section, TierRule, Unmatched, VariantUnknown, EMBEDDED_CLASSES,
};
use ch_item::{Item, ItemClass};
use common::{
    at_least_level, counted_basis, counted_rows, hits, placeholders, raw_fetched, raw_level,
    raw_rows, raw_tier, total,
};

fn real_fixture(name: &str) -> Item {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("ch-item")
        .join("fixtures")
        .join("real")
        .join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    ch_item::parse(&text).unwrap_or_else(|e| panic!("parse {name}: {e}"))
}

/// The five distinct real fixtures (the two gloves copies are identical).
const REAL: [&str; 5] = [
    "boots-magic-hybrid-unmet-advanced.txt",
    "crossbows-rare-desecrated-damage-advanced.txt",
    "gloves-rare-rune-desecrated-ctrl-alt-c.txt",
    "jewels-rare-corrupted-enhancement-advanced.txt",
    "rings-normal-implicit-advanced.txt",
];

/// The real texts were copied before patch 1.0, which reworded or removed
/// these two modifiers (a weapon's critical hit chance is an increase now;
/// the jewels' critical spell damage is gone). How the game shows them on an
/// item made before 1.0 is not established; as copied, they do not join.
const REWORDED_IN_1_0: [(&str, &str); 2] = [
    (
        "crossbows-rare-desecrated-damage-advanced.txt",
        "of Calamity",
    ),
    (
        "jewels-rare-corrupted-enhancement-advanced.txt",
        "of Unmaking",
    ),
];

fn reworded(file: &str, affix: Option<&str>) -> bool {
    REWORDED_IN_1_0
        .iter()
        .any(|(f, a)| *f == file && Some(*a) == affix)
}

/// A constructed item: class, rarity, base type and item level, nothing
/// else.
fn bare_item(class: &str, rarity: &str, base: &str, item_level: u32) -> Item {
    let name = if rarity == "Rare" { "Test Name\n" } else { "" };
    let text = format!(
        "Item Class: {class}\nRarity: {rarity}\n{name}{base}\n--------\nItem Level: {item_level}\n"
    );
    let item = ch_item::parse(&text).unwrap();
    assert_eq!(item.base_type.as_deref(), Some(base), "{text}");
    item
}

fn class(name: &str) -> &'static ClassData {
    class_data(&ItemClass::from_text(name)).unwrap_or_else(|| panic!("no data for {name}"))
}

fn assert_percent(odds: &Odds, expected: f64, basis: &str) {
    match odds {
        Odds::Known {
            percent,
            basis: got,
            ..
        } => {
            assert!(
                (percent - expected).abs() < 1e-9,
                "expected {expected}%, got {percent}% ({got})"
            );
            assert_eq!(got, basis);
        }
        Odds::Unknown { reason } => panic!("expected {expected}%, got unknown: {reason}"),
    }
}

#[test]
fn embedded_classes_match_index() {
    let idx = index();
    assert_eq!(idx.classes.len(), ItemClass::ALL.len());
    let embedded: Vec<&str> = EMBEDDED_CLASSES.iter().map(|(file, _)| *file).collect();
    let listed: Vec<&str> = idx.classes.iter().map(|c| c.file.as_str()).collect();
    assert_eq!(embedded, listed);
    for entry in &idx.classes {
        let data = ch_data::class_data_by_name(&entry.class)
            .unwrap_or_else(|| panic!("{} not embedded", entry.class));
        assert_eq!(data.class, entry.class, "{}", entry.file);
        let variants: Vec<&str> = data.pages.iter().map(|p| p.variant.as_str()).collect();
        assert_eq!(variants, entry.variants, "{}", entry.file);
    }
    // Every in-scope ItemClass resolves; one outside does not.
    for c in ItemClass::ALL.iter() {
        assert_eq!(class_data(c).map(|d| d.class.as_str()), Some(c.as_str()));
    }
    assert!(class_data(&ItemClass::Other("Waystones".into())).is_none());
    // Patch 1.0 split this class; a text that still names it is refused.
    assert!(class_data(&ItemClass::from_text("Shields")).is_none());
}

#[test]
fn variant_comes_from_the_base_type() {
    for (class_name, base, variant) in [
        ("Gloves", "Sirenscale Gloves", "int"),
        ("Boots", "Drakeskin Boots", "dex"),
        ("Crossbows", "Siege Crossbow", "all"),
        ("Jewels", "Sapphire", "sapphire"),
        ("Rings", "Amethyst Ring", "all"),
        ("Tower Shields", "Vaal Tower Shield", "all"),
        ("Traps", "Conduit Trap", "all"),
    ] {
        let item = bare_item(class_name, "Normal", base, 80);
        let (data, found) = variant_of(&item).unwrap();
        assert_eq!(data.class, class_name);
        assert_eq!(found, variant, "{base}");
    }
    // Negative controls: a base name must match exactly, and a missing base
    // or an out-of-scope class is unknown, not guessed.
    let ring = bare_item("Rings", "Normal", "Amethyst", 80);
    assert_eq!(
        variant_of(&ring),
        Err(VariantUnknown::BaseNotInData {
            base_type: "Amethyst".into()
        })
    );
    let mut no_base = bare_item("Rings", "Normal", "Amethyst Ring", 80);
    no_base.base_type = None;
    assert_eq!(variant_of(&no_base), Err(VariantUnknown::NoBaseType));
    let other = bare_item("Waystones", "Normal", "Waystone (Tier 1)", 80);
    assert!(matches!(
        variant_of(&other),
        Err(VariantUnknown::ClassOutOfScope { .. })
    ));
    let old_shield = bare_item("Shields", "Normal", "Vaal Tower Shield", 80);
    assert_eq!(
        variant_of(&old_shield),
        Err(VariantUnknown::ClassOutOfScope {
            class: "Shields".into()
        })
    );
    // An item whose variant is unknown joins nothing.
    let mut real = real_fixture("gloves-rare-rune-desecrated-ctrl-alt-c.txt");
    real.base_type = Some("Gloves".into());
    let joined = join(&real);
    assert!(joined.variant.is_err());
    assert!(joined.mods.iter().all(|m| m.matched().is_none()));
}

#[test]
fn real_fixture_mods_join_to_data() {
    let (mut total, mut unjoined) = (0, 0);
    for name in REAL {
        let item = real_fixture(name);
        let joined = join(&item);
        assert!(joined.variant.is_ok(), "{name}: {:?}", joined.variant);
        for m in &joined.mods {
            match &m.result {
                JoinResult::Matched(found) => {
                    assert_eq!(
                        found.decided_by,
                        TierRule::AffixName,
                        "{name} {:?}",
                        m.affix_name
                    );
                    let data = variant_of(&item).unwrap().0;
                    let dm = data.find_mod(&found.mod_id).unwrap();
                    assert_eq!(dm.kind, m.kind);
                }
                JoinResult::Bloodforged(found) => panic!("{name}: {found:?}"),
                JoinResult::Unmatched { reason } => {
                    assert!(
                        reworded(name, m.affix_name.as_deref()),
                        "{name} {:?} did not join: {reason:?}",
                        m.affix_name
                    );
                    assert_eq!(reason, &Unmatched::NoCandidate, "{name}");
                    unjoined += 1;
                }
            }
        }
        total += joined.mods.len();
    }
    assert_eq!((total, unjoined), (18, REWORDED_IN_1_0.len()));
    // The implicit, the rune and the corruption enhancement are not joined.
    let gloves = real_fixture("gloves-rare-rune-desecrated-ctrl-alt-c.txt");
    assert_eq!(gloves.modifiers.len(), 7);
    assert_eq!(join(&gloves).mods.len(), 6);
}

#[test]
fn real_fixture_tiers_equal_game_tiers() {
    let mut mismatches = Vec::new();
    let mut counts = Vec::new();
    for name in REAL {
        let item = real_fixture(name);
        let joined = join(&item);
        for m in &joined.mods {
            let derived = m.matched().map(|f| f.tier);
            if reworded(name, m.affix_name.as_deref()) {
                continue;
            }
            if derived.is_none() || derived != m.game_tier {
                mismatches.push(format!(
                    "{name} {:?}: game {:?}, derived {derived:?}",
                    m.affix_name, m.game_tier
                ));
            }
        }
        counts.push(joined.mods.len());
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
    assert_eq!(counts, [2, 6, 6, 4, 0]);
}

#[test]
fn a_bloodmark_does_not_join_and_says_so() {
    let joined = join(&real_fixture("amulets-magic-bloodmark-advanced.txt"));
    assert!(joined.variant.is_ok(), "{:?}", joined.variant);
    let [mark] = joined.mods.as_slice() else {
        panic!("one explicit modifier: {:?}", joined.mods);
    };
    assert_eq!((mark.kind, mark.fractured), (Kind::Suffix, false));
    assert_eq!(
        mark.result,
        JoinResult::Unmatched {
            reason: Unmatched::BenchMark
        }
    );
}

#[test]
fn a_forgemark_does_not_join_and_says_so() {
    let bench_mark = JoinResult::Unmatched {
        reason: Unmatched::BenchMark,
    };
    // The ordinary modifier beside the mark is the control: it joins.
    let one = join(&real_fixture(
        "two-hand-swords-magic-upgrading-forgemark-advanced.txt",
    ));
    let [heavy, mark] = one.mods.as_slice() else {
        panic!("two explicit modifiers: {:?}", one.mods);
    };
    assert_eq!(heavy.matched().map(|m| m.tier), Some(8));
    assert_eq!((mark.kind, &mark.result), (Kind::Suffix, &bench_mark));

    let two = join(&real_fixture(
        "two-hand-swords-magic-forgemarks-advanced.txt",
    ));
    let marks: Vec<_> = two.mods.iter().map(|m| (m.kind, &m.result)).collect();
    assert_eq!(
        marks,
        [(Kind::Prefix, &bench_mark), (Kind::Suffix, &bench_mark)]
    );

    // An unknown mark does not join either, even over a line the class has.
    let line = "Grants 4 Life per Enemy Hit";
    let sword = |header: &str| {
        let text = format!(
            "Item Class: Two Hand Swords\nRarity: Magic\nArced Blade\n--------\nItem Level: 24\n--------\n{header}\n{line}\n"
        );
        join(&ch_item::parse(&text).unwrap()).mods.remove(0)
    };
    assert_eq!(
        sword("{ Suffix Modifier \"\" (Tier: 1) }").result,
        bench_mark
    );
    // Control: the same line under a header that quotes no empty name.
    assert!(sword("{ Suffix Modifier (Tier: 2) }").matched().is_some());
}

#[test]
fn the_forged_forgemarks_join_as_fractured_modifiers() {
    let joined = join(&real_fixture(
        "two-hand-swords-magic-forgemarks-forged-advanced.txt",
    ));
    let forged: Vec<_> = joined
        .mods
        .iter()
        .map(|m| {
            let found = m.matched().unwrap_or_else(|| panic!("joins: {m:?}"));
            assert_eq!(found.section, Section::Normal);
            assert_eq!(Some(found.tier), m.game_tier);
            (
                m.affix_name.as_deref(),
                found.tier,
                found.tier_ilvl,
                m.fractured,
            )
        })
        .collect();
    assert_eq!(
        forged,
        [
            (Some("Smoking"), 8, 16, true),
            (Some("of Regrowth"), 2, 30, true),
        ]
    );
}

#[test]
fn the_forged_bloodmark_joins_its_bloodforged_modifier() {
    let amulet = real_fixture("amulets-magic-bloodforged-advanced.txt");
    let joined = join(&amulet);
    let [forged] = joined.mods.as_slice() else {
        panic!("one explicit modifier: {:?}", joined.mods);
    };
    assert_eq!((forged.kind, forged.fractured), (Kind::Suffix, true));
    let found = forged.bloodforged().expect("joins its row");
    let row = class("Amulets").find_bloodforged(&found.mod_id).unwrap();
    assert_eq!(row.lines, ["Grants Skill: Unleash"]);
    assert_eq!((found.ilvl, &found.family), (65, &row.family));
    // It is no modifier of the class's pools and has no tier.
    assert_eq!(forged.matched(), None);

    // Controls: only a fractured suffix of that name joins it. Each copy
    // differs from the real one in one thing.
    let result = |change: &dyn Fn(&mut ch_item::Modifier)| {
        let mut item = amulet.clone();
        change(item.modifiers.last_mut().unwrap());
        join(&item).mods.remove(0).result
    };
    assert_eq!(result(&|_| {}), forged.result);
    let no_candidate = JoinResult::Unmatched {
        reason: Unmatched::NoCandidate,
    };
    assert_eq!(result(&|m| m.fractured = false), no_candidate);
    assert_eq!(result(&|m| m.kind = ch_item::ModKind::Prefix), no_candidate);
    assert_eq!(
        result(&|m| m.affix_name = Some("of Exile".into())),
        no_candidate
    );
    assert_eq!(
        result(&|m| m.lines[0].template = "Grants Skill: Nothing".into()),
        no_candidate
    );
}

#[test]
fn desecrated_mods_join_to_normal_section() {
    for (name, affix, mod_id, tier) in [
        (
            "crossbows-rare-desecrated-damage-advanced.txt",
            "Incinerating",
            "prefix-adds-to-fire-damage",
            4,
        ),
        (
            "gloves-rare-rune-desecrated-ctrl-alt-c.txt",
            "of Exile",
            "suffix-to-chaos-resistance",
            2,
        ),
    ] {
        let item = real_fixture(name);
        let joined = join(&item);
        let desecrated: Vec<_> = joined.mods.iter().filter(|m| m.desecrated).collect();
        assert_eq!(desecrated.len(), 1, "{name}");
        let m = desecrated[0];
        assert_eq!(m.affix_name.as_deref(), Some(affix));
        assert!(!m.unrevealed);
        let found = m.matched().unwrap();
        assert_eq!(found.mod_id, mod_id);
        assert_eq!(found.section, Section::Normal);
        assert_eq!(found.tier, tier);
        // The others on the item are not desecrated.
        assert!(joined
            .mods
            .iter()
            .filter(|o| o.index != m.index)
            .all(|o| !o.desecrated));
    }
}

#[test]
fn valid_mods_respect_ilvl_and_variant() {
    let gloves = class("Gloves");
    // Int gloves at item level 58: the top energy shield tiers are out of
    // reach.
    const ES: &str = "prefix-increased-energy-shield";
    let reachable = |level: u32| -> Vec<u32> {
        raw_rows("Gloves", "int", level, "prefix")
            .iter()
            .filter(|r| r.id == ES)
            .map(|r| r.tier)
            .collect()
    };
    let valid = gloves.valid_mods("int", 58);
    let es = valid
        .normal
        .iter()
        .find(|m| m.id == "prefix-increased-energy-shield")
        .expect("energy shield on int gloves");
    let tiers: Vec<u32> = es.tiers.iter().map(|t| t.tier).collect();
    assert_eq!(tiers, reachable(58));
    assert!(es.best_tier > 1 && Some(&es.best_tier) == reachable(58).iter().min());
    assert!(es.tiers.iter().all(|t| t.ilvl <= 58));
    // At the first tier's own level it is in.
    let high = gloves.valid_mods("int", raw_level("Gloves", "int", ES, 1));
    let es65 = high
        .normal
        .iter()
        .find(|m| m.id == "prefix-increased-energy-shield")
        .unwrap();
    assert_eq!(es65.best_tier, 1);
    // Armour is a str variant's modifier: absent on int, present on str.
    assert!(valid
        .normal
        .iter()
        .all(|m| m.id != "prefix-increased-armour"));
    assert!(gloves
        .valid_mods("str", 58)
        .normal
        .iter()
        .any(|m| m.id == "prefix-increased-armour"));
    // Desecrated-section modifiers are listed apart, and only there.
    assert!(valid.normal.iter().all(|m| m.section == Section::Normal));
    assert!(valid
        .desecrated
        .iter()
        .all(|m| m.section == Section::Desecrated));
    assert!(!high.desecrated.is_empty());
    // A modifier's tiers on a variant.
    assert_eq!(
        gloves
            .mod_tiers("prefix-increased-energy-shield", "int")
            .map(|t| t.len()),
        Some(reachable(100).len())
    );
    assert_eq!(
        gloves
            .mod_tiers("prefix-increased-energy-shield", "str")
            .map(|t| t.len()),
        Some(0)
    );
    assert!(gloves.mod_tiers("no-such-mod", "int").is_none());
}

#[test]
fn ring_life_exalt_odds_match_the_weights() {
    let ring = bare_item("Rings", "Rare", "Amethyst Ring", 76);
    let prefix = AddOptions {
        side: Some(Kind::Prefix),
        ..Default::default()
    };
    let life = "prefix-to-maximum-life";
    let rows = counted_rows("Rings", "all", 76, "prefix");
    let fetched = raw_fetched("Rings", "all");
    assert_eq!(placeholders(&rows), 0);
    let expect = |rows: &[common::Row], floor: u32| {
        let (h, t) = (hits(rows, life, floor), total(rows));
        (h as f64 * 100.0 / t as f64, counted_basis(h, rows, &fetched))
    };
    // The game's patch 1.0.1 made the rings' damage prefixes half as likely
    // again, so the side weighs more than poe2db's page says and life is
    // rarer on it.
    let poe2db = raw_rows("Rings", "all", 76, "prefix");
    assert!(total(&rows) > total(&poe2db));
    assert_eq!(hits(&rows, life, 1), hits(&poe2db, life, 1));
    for floor in [8, 1] {
        let (percent, basis) = expect(&rows, floor);
        assert_percent(&add_odds(&ring, life, floor, &prefix), percent, &basis);
    }
    let perfect = AddOptions {
        min_modifier_level: Some(50),
        ..prefix.clone()
    };
    let high = at_least_level(&rows, 50);
    assert!(high.len() < rows.len());
    let (percent, basis) = expect(&high, 1);
    assert_percent(&add_odds(&ring, life, 1, &perfect), percent, &basis);
    // A family already on the item takes the target out of the pool.
    let with_life = ch_item::parse(
        "Item Class: Rings\nRarity: Rare\nTest Name\nAmethyst Ring\n--------\nItem Level: 76\n--------\n{ Prefix Modifier \"Hale\" (Tier: 8) — Life }\n+12(10-14) to maximum Life\n",
    )
    .unwrap();
    let joined = join(&with_life);
    assert_eq!(
        joined.mods[0].matched().map(|m| m.mod_id.as_str()),
        Some(life),
        "{:?}",
        joined.mods
    );
    assert_eq!(add_odds(&with_life, life, 8, &prefix).percent(), Some(0.0));
}

/// An estimate keeps its own basis and a hits/total ratio within 0.01
/// percentage points of its percent, at the ends and for a chance whose
/// exact ratio would not fit (`1 - (1 - 1/7)^2` with weights in the
/// thousands).
#[test]
fn an_estimate_is_known_with_a_small_ratio_and_its_basis() {
    for fraction in [0.0, 1.0, 13.0 / 49.0, 0.271, 1e-9, 0.999_999_9] {
        match Odds::estimate(fraction, "an estimate, rests on a model") {
            Odds::Known {
                percent,
                hits,
                total,
                basis,
                weights,
            } => {
                assert!(weights.is_empty(), "{weights:?}");
                assert!((percent - fraction * 100.0).abs() < 1e-9, "{fraction}");
                assert!(total > 0 && hits <= total, "{hits} of {total}");
                let ratio = hits as f64 * 100.0 / total as f64;
                assert!((ratio - percent).abs() <= 0.01, "{ratio} vs {percent}");
                assert_eq!(basis, "an estimate, rests on a model");
            }
            other => panic!("expected known odds, got {other:?}"),
        }
    }
    // Out of range is clamped, never a percent past 0..100.
    assert_eq!(Odds::estimate(1.5, "b").percent(), Some(100.0));
    assert_eq!(Odds::estimate(-0.5, "b").percent(), Some(0.0));
}

#[test]
fn odds_unknown_without_spawn_weights() {
    let jewel = bare_item("Jewels", "Rare", "Sapphire", 82);
    let (data, variant) = variant_of(&jewel).unwrap();
    let target = &data.valid_mods(variant, 82).normal[0];
    match add_odds(&jewel, target.id, target.best_tier, &AddOptions::default()) {
        Odds::Unknown { reason } => assert!(reason.contains("spawn weights"), "{reason}"),
        known => panic!("jewel odds should be unknown, got {known:?}"),
    }
    // Positive control through the same call: a ring's prefixes, which all
    // have a spawn weight. An add that can roll a suffix too meets cast
    // speed's tiers, poe2db's placeholders, which Craft of Exile 2's
    // weights fill: known, naming both. (A placeholder left in a pool keeps
    // it unknown: `weights.rs`, on the class file without those rows.)
    let ring = bare_item("Rings", "Rare", "Amethyst Ring", 76);
    let life = "prefix-to-maximum-life";
    let prefix = AddOptions {
        side: Some(Kind::Prefix),
        ..Default::default()
    };
    assert!(add_odds(&ring, life, 8, &prefix).percent().is_some());
    match add_odds(&ring, life, 8, &AddOptions::default()) {
        Odds::Known { basis, weights, .. } => {
            assert!(basis.contains("pre-1.0 weights from poe2db"), "{basis}");
            assert!(basis.contains("from Craft of Exile 2 read"), "{basis}");
            assert!(weights.poe2db.is_some() && weights.overrides.len() == 1);
        }
        unknown => panic!("both sources weigh the pool, got {unknown:?}"),
    }
}

/// The seven classes patch 1.0 added: their constructed texts join to the
/// data, tier by tier. poe2db has no weight for any of their rows but the
/// daggers', so an add on the others counts Craft of Exile 2's weights alone
/// and says so; without those rows it is unknown, for want of spawn weights.
/// The daggers' weights are poe2db's since the fetch of 2026-12-24, and none
/// of them is from before 1.0.
#[test]
fn new_1_0_classes_join_and_say_whose_weights_they_count() {
    for (file, class_name) in [
        ("tower-shields-rare-corrupted.txt", "Tower Shields"),
        ("crest-shields-rare.txt", "Crest Shields"),
        ("targes-rare.txt", "Targes"),
        ("one-hand-swords-rare.txt", "One Hand Swords"),
        ("two-hand-swords-rare.txt", "Two Hand Swords"),
        ("daggers-rare.txt", "Daggers"),
        ("traps-rare.txt", "Traps"),
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../ch-item/fixtures/constructed")
            .join(file);
        let item = ch_item::parse(&fs::read_to_string(&path).unwrap()).unwrap();
        let (data, variant) = variant_of(&item).unwrap();
        assert_eq!((data.class.as_str(), variant), (class_name, "all"));
        let joined = join(&item);
        assert!(joined.mods.len() >= 2, "{file}");
        let mut carried = Vec::new();
        for m in &joined.mods {
            let found = m
                .matched()
                .unwrap_or_else(|| panic!("{file} {:?}: {:?}", m.affix_name, m.result));
            assert_eq!(Some(found.tier), m.game_tier, "{file} {:?}", m.affix_name);
            carried.extend(found.family.clone());
        }
        let valid = data.valid_mods(variant, 82);
        let target = valid
            .normal
            .iter()
            .find(|v| v.family.iter().all(|f| !carried.contains(f)))
            .unwrap();
        match add_odds(&item, target.id, 1, &AddOptions::default()) {
            Odds::Known { basis, weights, .. } if class_name == "Daggers" => {
                let fetched = raw_fetched("Daggers", "all");
                assert!(
                    basis.ends_with(&format!(" weight, weights from poe2db fetched {fetched}")),
                    "{file}: {basis}"
                );
                assert!(weights.overrides.is_empty(), "{file}: {weights:?}");
                assert!(!weights.poe2db.unwrap().pre_1_0, "{file}");
            }
            Odds::Known { basis, weights, .. } => {
                assert!(
                    basis.ends_with(", poe2db has no weight for this pool"),
                    "{file}: {basis}"
                );
                assert!(weights.poe2db_has_none(), "{file}: {weights:?}");
                assert_eq!(weights.overrides[0].name, "Craft of Exile 2");
            }
            unknown => panic!("{file}: expected known odds, got {unknown:?}"),
        }
    }
}

#[test]
fn essence_guarantee_found_for_its_tier() {
    let gloves = class("Gloves");
    let names = |floor: u32| -> Vec<String> {
        let mut names: Vec<String> = gloves
            .essences_for("prefix-increased-energy-shield", "int", floor)
            .iter()
            .map(|e| e.essence.name.clone())
            .collect();
        names.sort();
        names
    };
    assert_eq!(
        names(4),
        ["Essence of Enhancement", "Greater Essence of Enhancement"]
    );
    assert_eq!(names(3), ["Greater Essence of Enhancement"]);
    assert!(names(2).is_empty());
    // Every tier reaches the Lesser one at floor 6.
    assert_eq!(names(6).len(), 3);
    // The same essence matches armour on str, not energy shield.
    assert!(gloves
        .essences_for("prefix-increased-energy-shield", "str", 6)
        .is_empty());
    // Liquid emotions are a jewel lookup; gloves have none.
    assert!(gloves
        .liquids_for("prefix-increased-energy-shield", "int", 6)
        .is_empty());
    let jewels = class("Jewels");
    let liquid = &jewels.liquid[0];
    let (variant, matched) = liquid
        .matches
        .iter()
        .find_map(|(v, m)| m.as_ref().map(|m| (v.clone(), m.clone())))
        .unwrap();
    assert!(jewels
        .liquids_for(&matched.mod_id, &variant, matched.tier)
        .iter()
        .any(|e| e.essence.name == liquid.name));
}

/// Letter case is no difference between an item's line and the data's: the
/// two sources spell one trap modifier `Cooldown Uses` and `Cooldown uses`,
/// and which the game copies is not established. Any other difference is one.
#[test]
fn a_line_joins_in_either_letter_case() {
    const ID: &str = "desecrated-prefix-skills-which-throw-traps-have-cooldown-uses";
    let trap = |line: &str| {
        let text = format!(
            "Item Class: Traps\nRarity: Rare\nGale Snare\nConduit Trap\n--------\n\
             Item Level: 82\n--------\n\
             {{ Desecrated Prefix Modifier \"Kurgal's\" (Tier: 1) }}\n{line}\n"
        );
        join(&ch_item::parse(&text).unwrap()).mods.remove(0).result
    };
    for line in [
        "Skills which Throw Traps have +1 Cooldown Uses",
        "Skills which Throw Traps have +1 Cooldown uses",
    ] {
        match trap(line) {
            JoinResult::Matched(m) => assert_eq!((m.mod_id.as_str(), m.tier), (ID, 1), "{line}"),
            other => panic!("{line}: {other:?}"),
        }
    }
    let no_candidate = JoinResult::Unmatched {
        reason: Unmatched::NoCandidate,
    };
    for line in [
        "Skills which Throw Traps have +1 Cooldown Use",
        "Skills which Throw Traps have +1 Cooldown Uses\nSkills which Throw Traps have +1 Cooldown Uses",
    ] {
        assert_eq!(trap(line), no_candidate, "{line}");
    }
}

/// What ignoring letter case rests on: in no class do two modifiers of one
/// side and section on one variant differ by it alone, nor do two of the
/// Bloodforged ones.
#[test]
fn no_two_modifiers_differ_by_letter_case_alone() {
    let mut compared = 0;
    for c in &index().classes {
        let data = class(&c.class);
        let mut seen = std::collections::HashMap::new();
        for m in &data.mods {
            for variant in m.tiers.keys() {
                let folded: Vec<String> = m.lines.iter().map(|l| l.to_ascii_lowercase()).collect();
                let first = seen
                    .entry((m.section, m.kind, variant, folded))
                    .or_insert(&m.lines);
                assert_eq!(*first, &m.lines, "{} {variant}: {}", data.class, m.id);
                compared += 1;
            }
        }
        for (i, a) in data.bloodforged.iter().enumerate() {
            for b in &data.bloodforged[i + 1..] {
                assert!(
                    !ch_data::same_lines(&a.lines, &b.lines),
                    "{} {}",
                    a.id,
                    b.id
                );
            }
        }
    }
    assert!(compared > 1000, "{compared}");
}

/// A ring rolled before the game's patch 1.0.1 raised the range of its tier
/// keeps the old value. Its advanced copy names the affix, and that alone
/// gives the tier; without the name the value fits none. An amulet's old
/// Spell Damage reads one tier lower then: its value is inside the range the
/// tier below has now.
#[test]
fn a_ring_rolled_before_1_0_1_keeps_its_named_tier() {
    const FIRE: &str = "prefix-increased-fire-damage";
    const SPELL: &str = "prefix-increased-spell-damage";
    let pasted = |class: &str, base: &str, header: &str, line: &str| {
        let text = format!(
            "Item Class: {class}\nRarity: Rare\nDoom Loop\n{base}\n--------\nItem Level: 80\n\
             --------\n{header}{line}\n"
        );
        ch_item::parse(&text).unwrap()
    };
    let tier_of = |item: &Item| match join(item).mods.remove(0).result {
        JoinResult::Matched(m) => (m.mod_id, m.tier, m.decided_by),
        other => panic!("{other:?}"),
    };
    let nameless = |item: &Item| {
        let mut item = item.clone();
        item.modifiers[0].affix_name = None;
        item
    };

    // 8 to 11 was the lowest tier's range; it is 12 to 14 now.
    let ring = pasted(
        "Rings",
        "Amethyst Ring",
        "{ Prefix Modifier \"Searing\" (Tier: 6) — Damage, Elemental, Fire }\n",
        "9(8-11)% increased Fire Damage",
    );
    assert_eq!(raw_tier("Rings", "all", FIRE, 6)["values"][0][0], 12);
    assert_eq!(tier_of(&ring), (FIRE.to_string(), 6, TierRule::AffixName));
    let found = join(&nameless(&ring)).mods.remove(0).result;
    assert!(
        matches!(
            found,
            JoinResult::Unmatched {
                reason: Unmatched::NoTier { .. }
            }
        ),
        "{found:?}"
    );

    // 15 to 20 was tier 5's range; tier 6 rolls 14 to 18 now.
    let amulet = pasted(
        "Amulets",
        "Jade Amulet",
        "{ Prefix Modifier \"Adept's\" (Tier: 5) — Damage, Caster }\n",
        "16(15-20)% increased Spell Damage",
    );
    assert_eq!(tier_of(&amulet), (SPELL.to_string(), 5, TierRule::AffixName));
    assert_eq!(tier_of(&nameless(&amulet)), (SPELL.to_string(), 6, TierRule::Values));
}
