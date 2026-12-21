//! The blueprints embedded from `apps/crafting-helper/blueprints/`: exactly
//! the seven seeds still shipped, the four state-ordered v2 blueprints, the
//! four from the maxroll and Mobalytics guides and, since 0.2.0, the
//! owner's `fractured-essence-swap` (issue #35;
//! `fill-desecrate-exalt` is retired: its file is a test blueprint under
//! `tests/items/gear/fill-desecrate-exalt/`; `weapons-alloy-budget` is
//! retired outright, its two alloys being two crafted modifiers where 0.5
//! allows one; `time-lost-jewel-radius` is retired with 1.0, and
//! `fracture-first` was reworked for it: the two old files are under
//! `tests/items/retired-1-0/`; `gloves-crit-melee`, retired with 1.0, ships
//! again in 1.0.2, its critical damage target now the modifier only Essence
//! of Hysteria adds on Gloves), each passing the
//! structural check (`ch-blueprint`) and the data-backed one (`ch-engine`),
//! and together loading as the shipped engine. The walks of each seed are
//! in `seeds_gear.rs` and `seeds_jewels_weapons.rs`, the v2 ones' in
//! `seeds_v2.rs`, the guide ones' in `seeds_guides.rs`, the essence swap's
//! in `essence_swap.rs`, and the v2 ones' parity with the slot model in
//! `slots.rs`.

mod common;

use ch_engine::ch_blueprint::catalogue::CLASSES;
use ch_engine::{check_path, resolve, Engine};
use common::{item_text, items_path};

/// The shipped blueprint ids, sorted (the embedded list is in file-name
/// order).
const SEEDS: [&str; 19] = [
    "amulets-resist-spirit",
    "body-armours-single-prefix",
    "boots-runic-ward",
    "caster-cast-speed",
    "chaos-reroll-fracture-first",
    "chaos-reroll",
    "close-a-side",
    "essence-desecrate-double-slam",
    "fracture-first",
    "fractured-essence-swap",
    "full-rare-desecration-rescue",
    "gloves-crit-melee",
    "jewellery-catalyst-exalt",
    "jewels-three-one-side",
    "magic-augment-essence",
    "rare-clean-then-slam",
    "rings-flat-attack",
    "rings-resist-whittle",
    "weapons-physical-generic",
];

#[test]
fn every_shipped_blueprint_validates_and_resolves() {
    let files: Vec<&str> = ch_blueprint::shipped().iter().map(|s| s.file).collect();
    let expected: Vec<String> = SEEDS.iter().map(|id| format!("{id}.toml")).collect();
    assert_eq!(
        files, expected,
        "the embedded list is not the shipped blueprints"
    );

    // Every error of every file, so one failing run names them all.
    let mut errors: Vec<String> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for result in ch_blueprint::check_shipped() {
        match result.and_then(resolve) {
            Ok(resolved) => ids.push(resolved.id().to_string()),
            Err(e) => errors.extend(e.iter().map(|d| d.to_string())),
        }
    }
    assert!(
        errors.is_empty(),
        "shipped blueprints with errors:\n{}",
        errors.join("\n")
    );
    assert_eq!(ids, SEEDS, "a shipped blueprint's id is not its file stem");

    let engine = Engine::shipped().unwrap_or_else(|errors| {
        let lines: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        panic!("the shipped engine does not load:\n{}", lines.join("\n"))
    });
    let loaded: Vec<&str> = engine.blueprints().iter().map(|r| r.id()).collect();
    assert_eq!(
        loaded, SEEDS,
        "the shipped engine does not hold the shipped blueprints"
    );
}

#[test]
fn shipped_blueprints_name_only_1_0_classes() {
    let data: Vec<&str> = ch_engine::ch_data::index()
        .classes
        .iter()
        .map(|c| c.class.as_str())
        .collect();
    let mut shields = 0;
    for result in ch_blueprint::check_shipped() {
        let checked = result.unwrap_or_else(|e| panic!("{e:?}"));
        let classes: Vec<&str> = checked
            .blueprint
            .classes
            .get_ref()
            .iter()
            .map(|c| c.get_ref().as_str())
            .collect();
        let id = checked.blueprint.id.get_ref();
        for class in &classes {
            assert!(
                CLASSES.contains(class) && data.contains(class),
                "{id}: {class}"
            );
        }
        // A blueprint for one of the three shield classes is for all three,
        // which were one class before.
        let of_three = ["Tower Shields", "Crest Shields", "Targes"]
            .iter()
            .filter(|c| classes.contains(c))
            .count();
        assert!(of_three == 0 || of_three == 3, "{id}: {classes:?}");
        shields += of_three / 3;
    }
    // The seven that named the old shield class, and the two chaos reroll
    // blueprints, which name every class of the data.
    assert_eq!(
        shields, 9,
        "the blueprints that name the three shield classes"
    );
}

/// Each blueprint 1.0 retired, or replaced, with the words of its refusal.
/// `fracture-first` names the shield class 1.0 split, and relies on the
/// claim that the orb never picks the Abyss mark, refuted since 1.0.3; its
/// Essence of the Abyss before the orb is no longer refused.
const RETIRED: [(&str, &[&str]); 2] = [
    (
        "fracture-first",
        &[
            "unknown class `Shields`",
            "`relies_on`: `abyss-mark-unfracturable` is not a not-established fact",
        ],
    ),
    (
        "time-lost-jewel-radius",
        &["step `radius`: `ancient-potent-liquid-melancholy` places a crafted modifier after step `contempt`, whose `ancient-potent-liquid-contempt` modifier is fractured as well as crafted since 1.0: nothing removes it"],
    ),
];

#[test]
fn retired_blueprints_are_refused_with_their_reason() {
    for (id, reasons) in RETIRED {
        let path = items_path(&format!("retired-1-0/{id}.toml"));
        let errors: Vec<String> = match check_path(&path) {
            Ok(_) => panic!("{id} still loads"),
            Err(errors) => errors.iter().map(|e| e.to_string()).collect(),
        };
        println!("{}", errors.join("\n"));
        assert_eq!(errors.len(), reasons.len(), "{id}: {errors:#?}");
        for (error, reason) in errors.iter().zip(reasons) {
            assert!(error.contains(reason), "{id}: {error}");
        }
        // Each error names its place in the file, and the file is whole: only
        // these lines are what 1.0 refuses.
        assert!(item_text(&format!("retired-1-0/{id}.toml")).contains(&format!("id = \"{id}\"")));
    }
    // Control: the folder holds nothing else, and what is shipped loads.
    let files = ch_engine::toml_files(&items_path("retired-1-0")).unwrap();
    assert_eq!(files.len(), RETIRED.len());
    assert!(Engine::shipped().is_ok());
}
