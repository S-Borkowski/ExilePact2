//! Planning a craft on an item nobody holds (`plan_base`), through `App`
//! with a recording fake shell and a temporary store, over the shipped
//! data and blueprints.
//!
//! Baseline: with nothing planned the start view is what it was, and a grab
//! ticks the item's own modifiers. Target: a class, a base type and an item
//! level put a white item in planning, marked as one nobody holds, with
//! routes, chances and costs but no guide; the first item grabbed after it
//! keeps the targets and ticks none of its own, and only that one.
//!
//! The item texts are `ch-engine`'s whittled ring and ones constructed here.

mod common;

use ch_app::ch_data;
use ch_app::ch_engine::Target;
use ch_app::{CraftMode, PlanBaseView, PlanningView, PricesState, StatusKind, View};
use common::*;
use serde_json::{json, Value};

const MANA: &str = "prefix-to-maximum-mana";
const STRENGTH: &str = "suffix-to-strength";
const FIRE: &str = RING_TARGETS[0];
const COLD: &str = RING_TARGETS[1];
const LIGHTNING: &str = RING_TARGETS[2];

/// A white Sapphire Ring, as the game's copy would write it, its implicit at
/// the low end of its range.
const WHITE_RING: &str = "Item Class: Rings\nRarity: Normal\nSapphire Ring\n--------\nItem Level: 82\n--------\n{ Implicit Modifier }\n+20(20-30)% to Cold Resistance\n";

fn planning(view: &View) -> &PlanningView {
    assert_eq!(view.craft.mode, CraftMode::Planning, "{:?}", view.status);
    view.craft.planning.as_ref().expect("the planning part")
}

fn picker(view: &View) -> &PlanBaseView {
    view.craft.plan_base.as_ref().expect("the picker")
}

fn status(view: &View) -> (StatusKind, String) {
    let s = view.status.clone().expect("a status line");
    (s.kind, s.text)
}

fn targets(list: &[(&str, u32)]) -> Vec<Target> {
    list.iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect()
}

fn blocked(view: &View) -> Vec<&str> {
    let blocked = &planning(view).blocked.blocked;
    blocked.iter().map(|b| b.id.as_str()).collect()
}

/// The ring's start, corrupted: an item the engine refuses.
fn corrupted_ring() -> String {
    format!("{}\n--------\nCorrupted", ring("01-start").trim_end())
}

/// The targets of the view, each with its floor, in the order chosen.
fn chosen(view: &View) -> Vec<(String, Option<u32>)> {
    planning(view)
        .targets
        .iter()
        .map(|t| (t.mod_id.clone(), t.floor))
        .collect()
}

fn picks(list: &[(&str, u32)]) -> Vec<(String, Option<u32>)> {
    list.iter()
        .map(|(id, floor)| (id.to_string(), Some(*floor)))
        .collect()
}

/// The craft part of the view without the picker's field, which is all a
/// view gained.
fn craft_as_before(view: &View) -> Value {
    let mut craft = serde_json::to_value(&view.craft).unwrap();
    craft.as_object_mut().unwrap().remove("plan_base");
    craft
}

#[test]
fn nothing_planned_leaves_the_start_view_unchanged_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let view = app.get_view();
    assert_eq!(
        craft_as_before(&view),
        json!({ "mode": "none", "refusal": null, "planning": null, "guiding": null })
    );
    assert_eq!((view.grab, view.status), (None, None));

    // A grab with no base planned before it ticks the ring's own two.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(chosen(&view), picks(&[(MANA, 5), (STRENGTH, 5)]));
    let planning = craft_as_before(&view)["planning"].clone();
    let mut fields: Vec<&str> = planning
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        ["blocked", "can_accept", "choices", "item", "preview", "targets"]
    );
    assert_eq!(planning["can_accept"], json!(true));
}

#[test]
fn choosing_a_base_plans_a_white_item() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());

    // Nothing chosen: every class is offered, at the level every tier needs.
    let view = app.get_view();
    let p = picker(&view);
    let classes: Vec<String> = (ch_data::index().classes.iter())
        .map(|c| c.class.clone())
        .collect();
    assert_eq!(p.classes, classes);
    assert_eq!(p.classes.len(), 28);
    assert_eq!((&p.class, &p.base, p.bases.len()), (&None, &None, 0));
    assert_eq!((p.item_level, p.default_item_level), (82, 82));

    // The class alone offers its bases and plans nothing yet.
    let view = app.plan_base("Rings", None, None);
    assert_eq!(view.craft.mode, CraftMode::None);
    let p = picker(&view);
    assert_eq!((p.class.as_deref(), &p.base), (Some("Rings"), &None));
    assert!(p.bases.iter().any(|b| b == "Sapphire Ring"));
    // A name with several entries shows once.
    let two_stone = p.bases.iter().filter(|b| *b == "Two-Stone Ring").count();
    assert_eq!(two_stone, 1);

    let view = app.plan_base("Rings", Some("Sapphire Ring"), None);
    let item = &planning(&view).item;
    assert_eq!(
        (item.class.as_str(), item.rarity.as_str(), item.item_level),
        ("Rings", "Normal", Some(82))
    );
    assert_eq!(item.base_type.as_deref(), Some("Sapphire Ring"));
    assert!(item.modifiers.is_empty() && item.name.is_none());
    assert!(chosen(&view).is_empty());
    assert!(planning(&view).imaginary.is_some());
    assert_eq!(picker(&view).base.as_deref(), Some("Sapphire Ring"));
    assert_eq!(view.grab, None);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Planning without an item: Sapphire Ring, item level 82.".to_string()
        )
    );

    // From a refused grab and from a grabbed item too.
    assert_eq!(
        app.grab_text(Some(NOT_ITEM_TEXT)).craft.mode,
        CraftMode::Refused
    );
    let view = app.plan_base("Rings", Some("Gold Ring"), Some(70));
    assert_eq!(planning(&view).item.item_level, Some(70));
    let view = app.grab_text(Some(&ring("01-start")));
    assert!(planning(&view).imaginary.is_none());
    assert_eq!(picker(&view).base, None, "the grabbed item is not a pick");
    let view = app.plan_base("Rings", Some("Gold Ring"), None);
    assert!(planning(&view).imaginary.is_some());

    // Every class the picker offers can be planned, on its first base.
    for class in &classes {
        let view = app.plan_base(class, None, None);
        let base = picker(&view).bases.first().expect(class).clone();
        let view = app.plan_base(class, Some(&base), None);
        assert_eq!(status(&view).0, StatusKind::Info, "{class}: {:?}", view.status);
        assert_eq!(planning(&view).item.base_type.as_ref(), Some(&base));
        assert!(!planning(&view).choices.prefixes.is_empty(), "{class}");
    }
}

#[test]
fn the_level_can_be_changed_and_keeps_fitting_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    app.set_craft_blocked(&["chaos-orb".to_string()]);
    let view = app.set_targets(&targets(&[(FIRE, 1), (MANA, 5), (COLD, 3)]));
    assert_eq!(chosen(&view), picks(&[(FIRE, 1), (MANA, 5), (COLD, 3)]));

    // T1 fire resistance needs item level 82; the other two do not.
    let view = app.plan_base("Rings", Some("Sapphire Ring"), Some(70));
    assert_eq!(planning(&view).item.item_level, Some(70));
    assert_eq!(picker(&view).item_level, 70);
    assert_eq!(chosen(&view), picks(&[(MANA, 5), (COLD, 3)]));
    assert_eq!(
        status(&view).1,
        "Planning without an item: Sapphire Ring, item level 70. Dropped 1 target this item cannot roll."
    );
    assert!(diag_lines(tmp.path()).contains(&"craft: a base planned, 1 target dropped".to_string()));

    // Another base of the class keeps them all, and the blocked list.
    let view = app.plan_base("Rings", Some("Gold Ring"), Some(70));
    assert_eq!(chosen(&view), picks(&[(MANA, 5), (COLD, 3)]));
    assert_eq!(blocked(&view), ["chaos-orb"]);
    assert!(!status(&view).1.contains("Dropped"));

    // Only looking at another class leaves the planned item as it is.
    let before = view.craft.planning.clone();
    let view = app.plan_base("Amulets", None, Some(70));
    assert_eq!(view.craft.planning, before);
    assert_eq!(picker(&view).class.as_deref(), Some("Amulets"));
}

#[test]
fn an_imaginary_item_shows_routes_chance_and_cost() {
    let tmp = tempfile::tempdir().unwrap();
    save_settings(tmp.path(), &json!({ "schema": 1, "show_cost": true }));
    let shell = FakeShell::default();
    shell.answer_feed(Ok(rates_hour(8.0, 100.0, &[], &[])));
    let app = start(tmp.path(), &shell);
    wait_until("the prices", || {
        let prices = app.get_view().prices;
        prices.is_some_and(|p| p.state == PricesState::Ready)
    });

    let wanted = targets(&[(MANA, 5), (FIRE, 5)]);
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    let view = app.set_targets(&wanted);
    let imagined = planning(&view).clone();
    let route = imagined.preview.as_ref().unwrap().route.as_ref().unwrap();
    assert!(!route.steps.is_empty());
    assert!(!route.chance.is_empty() && !route.chance.contains("unknown"));
    let cost = route.cost.as_ref().expect("a cost");
    assert!(!cost.text.is_empty(), "{cost:?}");
    assert_eq!(
        imagined.imaginary.unwrap().routes_note,
        "You do not hold this item. These routes start from a white one: a base you buy gets its own routes when you grab it."
    );

    // The same as a white ring of that base, grabbed.
    app.grab_text(Some(WHITE_RING));
    let grabbed = app.set_targets(&wanted);
    assert_eq!(planning(&grabbed).item, imagined.item);
    assert_eq!(planning(&grabbed).preview, imagined.preview);
}

#[test]
fn an_imaginary_item_cannot_start_a_craft_and_says_why() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let wanted = targets(&[(MANA, 5), (FIRE, 5)]);
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    let before = app.set_targets(&wanted);
    let p = planning(&before);
    assert!(p.preview.as_ref().unwrap().route.is_some(), "a route to start");
    assert!(!p.can_accept);
    assert_eq!(
        p.imaginary.as_ref().unwrap().start_off,
        "There is no item to guide yet: buy the base, then grab it."
    );
    let view = app.accept_craft();
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Craft not started: there is no item to guide yet: buy the base, then grab it."
                .to_string()
        )
    );
    assert_eq!(view.craft, before.craft);

    // The control: the same ring, grabbed, starts.
    app.grab_text(Some(WHITE_RING));
    assert!(planning(&app.set_targets(&wanted)).can_accept);
    assert_eq!(app.accept_craft().craft.mode, CraftMode::Guiding);
}

#[test]
fn an_unknown_base_is_refused_and_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    let refused = |from: &View| {
        for (class, base, level, why) in [
            ("Hats", Some("Sapphire Ring"), None, "the helper crafts no such item class"),
            ("Hats", None, None, "the helper crafts no such item class"),
            ("Rings", Some("Iron Hat"), None, "this item class has no such base type"),
            ("Rings", Some(""), None, "this item class has no such base type"),
            // Of another class.
            ("Rings", Some("Riveted Mitts"), None, "this item class has no such base type"),
            ("Rings", Some("Gold Ring"), Some(0), "an item level is from 1 to 100"),
            ("Rings", Some("Gold Ring"), Some(101), "an item level is from 1 to 100"),
            ("Amulets", None, Some(101), "an item level is from 1 to 100"),
        ] {
            let view = app.plan_base(class, base, level);
            assert_eq!(
                status(&view),
                (StatusKind::Error, format!("Base not planned: {why}."))
            );
            assert_eq!(view.craft, from.craft, "{class} {base:?} {level:?}");
        }
    };
    // Nothing planned, an item planned, a grabbed one, and a refused grab.
    refused(&app.get_view());
    app.plan_base("Rings", Some("Sapphire Ring"), Some(75));
    refused(&app.set_targets(&targets(&[(FIRE, 3)])));
    refused(&app.grab_text(Some(&ring("01-start"))));
    refused(&app.grab_text(Some(NOT_ITEM_TEXT)));
    // The ends of the range are taken.
    for level in [1, 100] {
        let view = app.plan_base("Rings", Some("Gold Ring"), Some(level));
        assert_eq!(planning(&view).item.item_level, Some(level));
    }
    // What was asked for is not repeated in the log.
    let log = diag_lines(tmp.path()).join("\n");
    assert!(log.contains("craft: refused: this item class has no such base type"));
    assert!(!log.contains("Hat"), "{log}");
}

#[test]
fn a_base_cannot_be_planned_while_guiding() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let guiding = app.accept_craft();
    assert_eq!(guiding.craft.mode, CraftMode::Guiding);
    assert_eq!(guiding.craft.plan_base, None);
    for base in [None, Some("Gold Ring")] {
        let view = app.plan_base("Rings", base, None);
        assert_eq!(
            status(&view),
            (
                StatusKind::Error,
                "Base not planned: a craft is in progress; end it first.".to_string()
            )
        );
        assert_eq!(view.craft, guiding.craft);
    }
    // Ended, it can.
    let view = app.end_craft();
    assert_eq!(picker(&view).class, None);
    let view = app.plan_base("Rings", Some("Gold Ring"), None);
    assert!(planning(&view).imaginary.is_some());
}

/// An app with a Sapphire Ring planned, fire and cold resistance at T3 its
/// targets and the Chaos Orb blocked for the craft.
fn planned(dir: &std::path::Path, shell: &FakeShell) -> std::sync::Arc<ch_app::App> {
    let app = start(dir, shell);
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    app.set_craft_blocked(&["chaos-orb".to_string()]);
    app.set_targets(&targets(&[(FIRE, 3), (COLD, 3)]));
    app
}

#[test]
fn a_bought_base_keeps_the_targets_and_ticks_none_of_its_own() {
    let tmp = tempfile::tempdir().unwrap();
    let app = planned(tmp.path(), &FakeShell::default());
    // The bought ring carries mana and strength, which nobody asked for.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(planning(&view).item.modifiers.len(), 2);
    assert_eq!(chosen(&view), picks(&[(FIRE, 3), (COLD, 3)]));
    assert_eq!(blocked(&view), ["chaos-orb"]);
    assert!(planning(&view).imaginary.is_none());
    assert!(planning(&view).can_accept);
    assert_eq!(status(&view).1, "Grabbed an item: 16 lines.");
}

#[test]
fn a_refused_grab_between_keeps_the_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::with_clipboard("");
    let app = planned(tmp.path(), &shell);
    // An empty clipboard leaves the planned item where it is.
    app.hotkey_pressed();
    assert!(planning(&app.get_view()).imaginary.is_some());
    // Not an item, then one the engine refuses: the picker keeps the base,
    // so one press plans it again.
    for text in [NOT_ITEM_TEXT.to_string(), corrupted_ring()] {
        let view = app.grab_text(Some(&text));
        assert_eq!(view.craft.mode, CraftMode::Refused);
        assert_eq!(picker(&view).base.as_deref(), Some("Sapphire Ring"));
    }
    let view = app.plan_base("Rings", Some("Sapphire Ring"), None);
    assert_eq!(chosen(&view), picks(&[(FIRE, 3), (COLD, 3)]));
    assert_eq!(blocked(&view), ["chaos-orb"]);

    app.grab_text(Some(&corrupted_ring()));
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(chosen(&view), picks(&[(FIRE, 3), (COLD, 3)]));
    assert_eq!(blocked(&view), ["chaos-orb"]);
}

#[test]
fn the_grab_after_that_ticks_its_own_mods_as_before() {
    let tmp = tempfile::tempdir().unwrap();
    let app = planned(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(
        chosen(&view),
        picks(&[(FIRE, 3), (COLD, 3), (MANA, 5), (STRENGTH, 5)])
    );
    // After a refused grab the blocked list clears, as it always did.
    app.grab_text(Some(&corrupted_ring()));
    let view = app.grab_text(Some(&ring("01-start")));
    assert!(blocked(&view).is_empty());
}

#[test]
fn a_bought_base_drops_what_it_cannot_roll_and_counts_it() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.plan_base("Rings", Some("Sapphire Ring"), None);
    // T1 needs item level 82; the bought ring has 76.
    let wanted = [(FIRE, 1), (COLD, 3), (LIGHTNING, 1)];
    assert_eq!(chosen(&app.set_targets(&targets(&wanted))), picks(&wanted));
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(chosen(&view), picks(&[(COLD, 3)]));
    assert_eq!(
        status(&view).1,
        "Grabbed an item: 16 lines. Dropped 2 targets this item cannot roll."
    );
}

#[test]
fn an_imaginary_item_is_never_saved_or_logged() {
    let tmp = tempfile::tempdir().unwrap();
    let app = planned(tmp.path(), &FakeShell::default());
    app.plan_base("Rings", Some("Sapphire Ring"), Some(77));
    app.accept_craft();
    app.flush();
    assert!(!tmp.path().join("settings.json").exists());
    // A setting saved meanwhile carries nothing of it.
    app.update_settings(&json!({ "screen_watch": false })).unwrap();
    app.shutdown();
    let saved = saved_settings(tmp.path());
    assert_eq!(saved["screen_watch"], json!(false));
    let log = diag_lines(tmp.path());
    // The control: the commands were logged, by their counts.
    for line in ["craft: a base planned", "craft: 2 targets"] {
        assert!(log.iter().any(|l| l == line), "{line}: {log:?}");
    }
    let mut kept = vec![saved.to_string(), log.join("\n")];
    for file in std::fs::read_dir(tmp.path()).unwrap() {
        kept.push(std::fs::read_to_string(file.unwrap().path()).unwrap_or_default());
    }
    for text in kept {
        for word in ["Sapphire", "Rings", "Item Class", "Implicit", "Cold Resistance"] {
            assert!(!text.contains(word), "{word}: {text}");
        }
    }
    // The next run starts with nothing planned.
    let app = start(tmp.path(), &FakeShell::default());
    let view = app.get_view();
    assert_eq!(view.craft.mode, CraftMode::None);
    assert_eq!(picker(&view).class, None);
}
