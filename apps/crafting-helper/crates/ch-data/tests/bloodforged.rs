//! The Bloodforged modifiers of the embedded class files: which classes list
//! them, how one is found, and that none carries a weight or is in a pool.
//! The join of the owner's forged amulet is in `data.rs`.

use std::collections::BTreeSet;

use ch_data::{
    class_data_by_name, index, ClassData, JoinResult, Kind, Unmatched, EMBEDDED_CLASSES,
};

/// The classes the four Bloodvials work on (their currency texts on poe2db).
const VIAL_CLASSES: [&str; 20] = [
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
    // lines, and no other suffix of the class has them.
    for data in classes() {
        let mut lines = BTreeSet::new();
        for m in &data.bloodforged {
            assert!(lines.insert(&m.lines), "{} {:?}", data.class, m.lines);
            let shared = data
                .mods
                .iter()
                .find(|d| d.kind == m.kind && d.lines == m.lines);
            assert_eq!(shared.map(|d| &d.id), None, "{} {}", data.class, m.id);
        }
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
