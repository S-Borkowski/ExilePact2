//! The Bloodforged modifiers of the embedded class files: which classes list
//! them, how one is found, and that none carries a weight or is in a pool.
//! The join of the owner's forged amulet is in `data.rs`.

use std::collections::BTreeSet;

use ch_data::{
    class_data_by_name, index, join_one, low_high, BloodforgedMod, ClassData, JoinResult, Kind,
    Section, TierRule, Unmatched, EMBEDDED_CLASSES,
};

/// The classes the four Bloodvials work on (their currency texts on poe2db,
/// and since the game's patch 1.0.1 its notes for shields, bucklers and
/// foci): every class but Jewels and Quivers.
const VIAL_CLASSES: [&str; 26] = [
    "Amulets",
    "Belts",
    "Body Armours",
    "Boots",
    "Bows",
    "Crossbows",
    "Daggers",
    "Gloves",
    "Helmets",
    "One Hand Maces",
    "One Hand Swords",
    "Quarterstaves",
    "Rings",
    "Spears",
    "Staves",
    "Talismans",
    "Traps",
    "Two Hand Maces",
    "Two Hand Swords",
    "Wands",
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "Bucklers",
    "Foci",
    "Sceptres",
];

fn classes() -> impl Iterator<Item = &'static ClassData> {
    index()
        .classes
        .iter()
        .map(|c| class_data_by_name(&c.class).unwrap())
}

#[test]
fn bloodforged_modifiers_load_for_the_vial_classes() {
    let mut listed = BTreeSet::new();
    for data in classes() {
        if data.bloodforged.is_empty() {
            continue;
        }
        listed.insert(data.class.as_str());
        for page in &data.pages {
            assert!(
                data.bloodforged_on(&page.variant).next().is_some(),
                "{} {}",
                data.class,
                page.variant
            );
        }
        for m in &data.bloodforged {
            assert_eq!((m.kind, m.ilvl), (Kind::Suffix, 65), "{}", m.id);
            assert_eq!(m.name, "of Blood", "{}", m.id);
            assert_eq!(data.find_bloodforged(&m.id), Some(m));
        }
    }
    assert_eq!(listed, BTreeSet::from(VIAL_CLASSES));

    // A variant lists its own: this one is on the evasion body armours only.
    let armour = class_data_by_name("Body Armours").unwrap();
    let id = "bloodforged-suffix-of-evasion-rating-also-grants-elemental-damage-reduction";
    let on = |variant: &str| armour.bloodforged_on(variant).any(|m| m.id == id);
    assert!(armour.find_bloodforged(id).is_some());
    assert!(on("dex") && on("str_dex_int") && !on("str") && !on("int"));

    // Controls: an unknown id, and an ordinary modifier's.
    assert_eq!(armour.find_bloodforged("bloodforged-suffix-nothing"), None);
    assert_eq!(armour.find_bloodforged("prefix-to-maximum-life"), None);
}

#[test]
fn a_bloodforged_modifier_has_no_weight() {
    // In the files as they are written, before any type reads them.
    let mut rows = 0;
    for (file, text) in EMBEDDED_CLASSES {
        let raw: serde_json::Value = serde_json::from_str(text).unwrap();
        for m in raw["bloodforged"].as_array().unwrap() {
            assert!(m.get("weight").is_none(), "{file}: {m}");
            assert!(!m["tags"].as_array().unwrap().is_empty(), "{file}: {m}");
            rows += 1;
        }
    }
    assert!(rows > 0);
    // Nor is one among the modifiers any pool, tier or trade path reads.
    for data in classes() {
        for m in &data.bloodforged {
            assert!(data.find_mod(&m.id).is_none(), "{}", m.id);
            for page in &data.pages {
                let valid = data.valid_mods(&page.variant, 100);
                let pools = [&valid.normal, &valid.desecrated, &valid.essence];
                assert!(pools.iter().all(|p| p.iter().all(|v| v.id != m.id)));
            }
        }
    }
}

/// A Magic item of `base` holding `lines` as a forged Bloodmark copies.
fn forged(class: &str, base: &str, lines: &str) -> ch_item::Item {
    let text = format!(
        "Item Class: {class}\nRarity: Magic\n{base} of Blood\n--------\nItem Level: 80\n--------\n\
         {{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }}\n{lines}\n--------\nFractured Item\n"
    );
    ch_item::parse(&text).unwrap()
}

#[test]
fn a_bloodforged_modifier_is_found_by_its_lines() {
    let result = |class: &str, base: &str, lines: &str| {
        let joined = ch_data::join(&forged(class, base, lines));
        assert!(joined.variant.is_ok(), "{:?}", joined.variant);
        joined.mods.into_iter().next().unwrap().result
    };
    // One with a value, read whatever the roll; and one of two lines.
    for (lines, id) in [
        (
            "+2(2-3) to Level of all Warcry Skill Gems",
            "bloodforged-suffix-to-level-of-all-warcry-skill-gems",
        ),
        (
            "Skills which can be boosted by Elemental Ground Surfaces can\nalso be Boosted by Blood Ground",
            "bloodforged-suffix-skills-which-can-be-boosted-by-elemental-ground-surfaces-can",
        ),
    ] {
        match result("Amulets", "Jade Amulet", lines) {
            JoinResult::Bloodforged(found) => assert_eq!(found.mod_id, id),
            other => panic!("{lines}: {other:?}"),
        }
    }
    // A class without the line, and a class with none at all.
    for (class, base) in [("Rings", "Amethyst Ring"), ("Quivers", "Broadhead Quiver")] {
        assert_eq!(
            result(class, base, "Warcries inflict Blind"),
            JoinResult::Unmatched {
                reason: Unmatched::NoCandidate
            }
        );
    }
    // A line the class has on another variant only.
    match result(
        "Body Armours",
        "Rusted Cuirass",
        "12(10-15)% of Evasion Rating also grants Elemental Damage reduction",
    ) {
        JoinResult::Unmatched {
            reason: Unmatched::NotOnVariant { candidates },
        } => assert_eq!(
            candidates,
            ["bloodforged-suffix-of-evasion-rating-also-grants-elemental-damage-reduction"]
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_bloodforged_line_names_one_modifier() {
    // What finding one by its lines rests on: no two of a class share their
    // lines, and an ordinary suffix that has them rolls other values, so a
    // copy with no names still tells the two apart. (A desecrated one that
    // has them is never fractured, as a Bloodforged one always is.)
    let mut sharing = Vec::new();
    for data in classes() {
        let mut lines = BTreeSet::new();
        for m in &data.bloodforged {
            assert!(lines.insert(&m.lines), "{} {:?}", data.class, m.lines);
            for d in data.mods.iter().filter(|d| d.kind == m.kind && d.lines == m.lines) {
                sharing.push((data.class.as_str(), d.section, m.lines[0].as_str()));
            }
            let shared = data.mods.iter().filter(|d| {
                d.kind == m.kind && d.section != Section::Desecrated && d.lines == m.lines
            });
            for tier in shared.flat_map(|d| d.tiers.values().flatten()) {
                let apart = tier.values.iter().zip(&m.values).any(|(a, b)| {
                    let ((a, b), (c, d)) = (low_high(*a), low_high(*b));
                    b < c || d < a
                });
                assert!(apart, "{} {}: {:?}", data.class, m.id, tier.values);
            }
        }
    }
    // Every line shared, all of them since the game's patch 1.0.1.
    assert_eq!(
        sharing,
        [
            ("Tower Shields", Section::Desecrated, BLOCK),
            ("Crest Shields", Section::Desecrated, BLOCK),
            ("Targes", Section::Desecrated, BLOCK),
            ("Targes", Section::Normal, CRITS),
            ("Bucklers", Section::Desecrated, BLOCK),
        ]
    );
}

const BLOCK: &str = "+#% to maximum Block chance";
const CRITS: &str = "Hits against you have #% reduced Critical Damage Bonus";
const FORGED_BLOCK: &str = "bloodforged-suffix-to-maximum-block-chance";
const FORGED_CRITS: &str =
    "bloodforged-suffix-hits-against-you-have-reduced-critical-damage-bonus";

/// The shipped targes, two of whose Bloodforged modifiers have the lines of
/// another suffix of the class: maximum Block chance (2 to 4), beside the
/// desecrated one of Ulaman (1 to 2), and the reduced Critical Damage Bonus
/// (75 to 100), beside the ordinary one (21 to 54).
fn targes_sharing_lines() -> ClassData {
    let data = class_data_by_name("Targes").unwrap().clone();
    let values = |id: &str| data.find_bloodforged(id).unwrap().values.clone();
    assert_eq!(values(FORGED_BLOCK), [[2.0, 4.0]]);
    assert_eq!(values(FORGED_CRITS), [[75.0, 100.0]]);
    for (line, section) in [(BLOCK, Section::Desecrated), (CRITS, Section::Normal)] {
        let sharing: Vec<_> = data.mods.iter().filter(|m| m.lines == [line]).collect();
        assert_eq!(sharing.len(), 1, "{line}");
        assert_eq!(
            (sharing[0].section, sharing[0].kind),
            (section, Kind::Suffix)
        );
    }
    data
}

fn forged_crits(data: &mut ClassData) -> &mut BloodforgedMod {
    let mut all = data.bloodforged.iter_mut();
    all.find(|m| m.id == FORGED_CRITS).unwrap()
}

/// What a targe's suffix `header` / `line` joins, with its name shown and
/// with none.
fn with_and_without_name(data: &ClassData, header: &str, line: &str) -> [JoinResult; 2] {
    let text = format!(
        "Item Class: Targes\nRarity: Rare\nStorm Guard\nCarved Targe\n--------\n\
         Item Level: 82\n--------\n{{ {header} (Tier: 1) }}\n{line}\n"
    );
    let item = ch_item::parse(&text).unwrap();
    let [named] = item.modifiers.as_slice() else {
        panic!("{:?}", item.modifiers);
    };
    assert!(named.affix_name.is_some(), "{header}");
    let mut nameless = named.clone();
    nameless.affix_name = None;
    [named, &nameless].map(|m| join_one(data, "all", Kind::Suffix, m))
}

/// A modifier whose line both a Bloodforged and another modifier have is
/// the one it is, by its name or, with none shown, by what a fractured
/// modifier can be and by its value.
#[test]
fn a_forged_block_chance_is_not_the_desecrated_one() {
    let data = targes_sharing_lines();
    let joined = |header: &str, line: &str| {
        with_and_without_name(&data, header, line).map(|result| match result {
            JoinResult::Bloodforged(b) => b.mod_id,
            JoinResult::Matched(m) => {
                assert!(m.section != Section::Essence);
                format!("{:?} T{}", m.section, m.tier)
            }
            JoinResult::Unmatched { reason } => panic!("{header} {line}: {reason:?}"),
        })
    };
    let blood = "Fractured Suffix Modifier \"of Blood\"";
    // Forged. 2 is Ulaman's roll as well, 3 is not.
    for value in [2, 3, 4] {
        let line = format!("+{value}(2-4)% to maximum Block chance");
        assert_eq!(joined(blood, &line), [FORGED_BLOCK, FORGED_BLOCK]);
    }
    let crits = |v: u32| format!("Hits against you have {v}% reduced Critical Damage Bonus");
    assert_eq!(joined(blood, &crits(80)), [FORGED_CRITS, FORGED_CRITS]);
    // Desecrated: not fractured, so never Bloodforged.
    let ulaman = "Desecrated Suffix Modifier \"of Ulaman\"";
    assert_eq!(
        joined(ulaman, "+2(1-2)% to maximum Block chance"),
        ["Desecrated T1", "Desecrated T1"]
    );
    // Ordinary, and the same one fractured.
    for header in ["Suffix Modifier", "Fractured Suffix Modifier"] {
        let header = format!("{header} \"of the Bastion\"");
        assert_eq!(joined(&header, &crits(50)), ["Normal T1", "Normal T1"]);
    }
}

/// What the lines, the name and the values do not settle stays unsettled,
/// and says between which.
#[test]
fn a_shared_line_nothing_settles_is_ambiguous() {
    let mut data = targes_sharing_lines();
    let blood = "Fractured Suffix Modifier \"of Blood\"";
    let line = |v: u32| format!("Hits against you have {v}% reduced Critical Damage Bonus");
    let nameless = |data: &ClassData, v| {
        let [named, nameless] = with_and_without_name(data, blood, &line(v));
        assert!(matches!(named, JoinResult::Bloodforged(_)), "{named:?}");
        nameless
    };
    let ambiguous = |candidates: [&str; 2]| JoinResult::Unmatched {
        reason: Unmatched::Ambiguous {
            candidates: candidates.map(String::from).to_vec(),
        },
    };
    const ORDINARY: &str = "suffix-hits-against-you-have-reduced-critical-damage-bonus";
    // Neither rolls 60.
    assert_eq!(nameless(&data, 60), ambiguous([ORDINARY, FORGED_CRITS]));
    // Both would, were the ranges to overlap.
    forged_crits(&mut data).values = vec![[50.0, 100.0]];
    let tier_1 = format!("{ORDINARY} T1");
    assert_eq!(nameless(&data, 52), ambiguous([&tier_1, FORGED_CRITS]));

    // An unfractured 3% is neither: Ulaman's rolls 1 to 2, and a modifier
    // that is not fractured is never Bloodforged.
    let ulaman = "Desecrated Suffix Modifier \"of Ulaman\"";
    let [_, free] = with_and_without_name(&data, ulaman, "+3% to maximum Block chance");
    assert!(
        matches!(
            &free,
            JoinResult::Unmatched {
                reason: Unmatched::NoTier { .. }
            }
        ),
        "{free:?}"
    );

    // Listed on another variant only: the name still says what it is, and
    // without one it is the ordinary modifier the variant has.
    let mut elsewhere = targes_sharing_lines();
    forged_crits(&mut elsewhere).variants = vec!["other".into()];
    let [named, free] = with_and_without_name(&elsewhere, blood, &line(50));
    assert_eq!(
        named,
        JoinResult::Unmatched {
            reason: Unmatched::NotOnVariant {
                candidates: vec![FORGED_CRITS.into()]
            }
        }
    );
    match free {
        JoinResult::Matched(m) => {
            assert_eq!((m.mod_id.as_str(), m.tier), (ORDINARY, 1));
            assert_eq!(m.decided_by, TierRule::Values);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_add_beside_a_bloodforged_modifier_has_unknown_odds() {
    // Unknown, as before the join: the reason says why.
    let item = forged("Amulets", "Jade Amulet", "Grants Skill: Unleash");
    match ch_data::add_odds(&item, "prefix-to-maximum-life", 1, &Default::default()) {
        ch_data::Odds::Unknown { reason } => {
            assert!(reason.contains("Bloodforged"), "{reason}");
            assert!(!reason.contains("did not join"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
}
