//! Forgemarks and Bloodmarks while guiding (1.0.4, `crafting-helper-marks`;
//! docs/models/crafting-slots-spec.md § "Marks as recovery",
//! docs/crafting-helper/ui-design.md § "Mode guiding"): the offer to mark a
//! missed modifier and what taking and dismissing it do, the step lines
//! beside a Forgemark or Bloodmark, and the screen watch, which cannot read
//! one. Since 1.0.5: the last-resort offer, the warning that a mark is final,
//! a Forgemark read by its grade, a mark in an unknown wording, and a
//! Bloodforged modifier as a target. Over constructed rings and amulets
//! (ranges the data has, the plain Forgemark's and the Bloodmark's measured
//! forms; the Greater and the Perfect Forgemark's are assumed) and `ch-item`'s
//! real copies. These marks are not the Mark of the Abyssal Lord.

mod common;

use std::sync::atomic::{AtomicU64, Ordering};

use ch_app::ch_engine::{Engine, Guide, Next, Target};
use ch_app::{App, GuidingView, OutcomeSource, TooltipRead, View};
use common::*;
use serde_json::{json, Value};

/// The route the tests guide.
const CLEAN: &str = "rare-clean-then-slam";

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";

const P_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const P_LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 3) — Life }\n+90(85-99) to maximum Life\n";
const S_FIRE: &str =
    "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance\n";
/// A missed reveal: a revealed desecrated suffix nobody asked for.
const S_WRONG: &str =
    "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";
const P_ACCURACY: &str = "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const P_RARITY: &str = "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found\n";
const S_COLD: &str =
    "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
const S_UNREVEALED: &str = "{ Unrevealed Desecrated Suffix Modifier }\n";
const S_MARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";
/// What a missed suffix becomes since 1.0.5 at this ring's item level (76),
/// where the plain grade's currency no longer fits: a Greater one, its assumed
/// form.
const S_FORGEMARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nGreater Forgemark — Unscalable Value\n";
/// The assumed form of the Perfect one.
const P_PERFECT: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nPerfect Forgemark — Unscalable Value\n";
const S_SKILL: &str = "{ Desecrated Suffix Modifier \"of Ulaman\" (Tier: 1) — Speed }\n5(3-6)% increased Skill Speed\n";
/// What a Bloodmark becomes: a fractured suffix the data does not have.
const S_FORGED: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Unleash — Unscalable Value\n";

/// The ring whose last target a bone has just desecrated.
fn before_the_reveal() -> String {
    amethyst(&[P_MANA, P_LIFE, S_FIRE, S_UNREVEALED])
}

/// The same ring after the Well of Souls gave another modifier.
fn missed_reveal() -> String {
    amethyst(&[P_MANA, P_LIFE, S_FIRE, S_WRONG])
}

/// A rare Amethyst Ring at item level 76 with these explicit modifiers.
fn amethyst(mods: &[&str]) -> String {
    format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: 76\n--------\n{}",
        mods.concat()
    )
}

fn targets(list: &[(&str, Option<u32>)]) -> Vec<Target> {
    list.iter().map(|(id, floor)| Target::new(*id, *floor)).collect()
}

/// The three targets the ring holds and Skill Speed, which a reveal missed.
fn missed_targets() -> Vec<Target> {
    targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5)), (SKILL_SPEED, None)])
}

fn guiding(view: &View) -> &GuidingView {
    view.craft
        .guiding
        .as_ref()
        .unwrap_or_else(|| panic!("not guiding: {:?}", view.status))
}

/// Plans `text` with `list` and starts `blueprint` on it.
fn started(app: &App, text: &str, list: &[Target], blueprint: &str) -> View {
    app.grab_text(Some(text));
    app.set_targets(list);
    app.choose_route(blueprint);
    let view = app.accept_craft();
    assert_eq!(guiding(&view).blueprint, blueprint, "{:?}", view.status);
    view
}

/// The baseline, green before the switch reaches the app and after: a guide
/// saved without the field (1.0.3) loads with it off, and a craft started in
/// the app beside a missed reveal plans the omen of old, saying nothing of a
/// Forgemark or Bloodmark.
#[test]
fn a_saved_guide_without_the_marks_switch_loads_with_it_off() {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_WRONG])).unwrap();
    let saved = json!({
        "blueprint": "rare-clean-then-slam",
        "targets": missed_targets(),
        "blocked": [],
        "step": "light-last",
        "tries": 0,
        "bindings": {
            "desecrate-last": SKILL_SPEED,
            "light-last": SKILL_SPEED,
            "reveal-last": SKILL_SPEED,
        },
        "status": { "status": "active" },
    });
    let started_now = engine
        .start("rare-clean-then-slam", &item, &missed_targets(), &[])
        .unwrap();
    // The literal above is the guide's own shape, field for field.
    assert_eq!(serde_json::to_value(&started_now.guide).unwrap(), saved);
    let guide: Guide = serde_json::from_value(saved).unwrap();
    assert!(!guide.marks);
    let Next::Step { step } = &started_now.next else {
        panic!("{:?}", started_now.next)
    };
    assert_eq!(engine.current(&guide, &item).unwrap(), **step);

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = started(
        &app,
        &amethyst(&[P_MANA, P_LIFE, S_FIRE, S_WRONG]),
        &missed_targets(),
        "rare-clean-then-slam",
    );
    let g = guiding(&view);
    assert_eq!(g.step.as_ref().unwrap().step.id, "light-last");
    let text = serde_json::to_string(g).unwrap().to_lowercase();
    for word in ["bloodmark", "forgemark", "bloodvial", "forgemaster", "mark_loss", "\"forge\""] {
        assert!(!text.contains(word), "`{word}` in {text}");
    }
    app.shutdown();
}

// --- The offer ------------------------------------------------------------

/// The guiding view as the page gets it.
fn sent(view: &View) -> Value {
    serde_json::to_value(guiding(view)).unwrap()
}

/// The offer's Risk line when the steps that follow, each a hit, hold none
/// that may take the Forgemark.
const NO_RISK: &str = "If every step hits, no later step can take the Forgemark. A step after a miss might, and says so when it comes.";

fn words<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field]
        .as_str()
        .unwrap_or_else(|| panic!("`{field}` in {v}"))
}

fn status(view: &View) -> String {
    view.status.as_ref().map(|s| s.text.clone()).unwrap_or_default()
}

/// An app guiding a reveal on the ring, then the reveal missed: the offer
/// is up.
fn after_a_missed_reveal(app: &App) -> View {
    let view = started(app, &before_the_reveal(), &missed_targets(), CLEAN);
    let g = sent(&view);
    assert_eq!(g["step"]["step"]["id"], "reveal-last");
    assert!(g.get("mark_offer").is_none(), "{g}");
    let view = app.grab_text(Some(&missed_reveal()));
    assert_eq!(sent(&view)["history"][0]["result"], "miss");
    view
}

/// Nothing the overlay is sent, nor the whole guide where `v` is it, names
/// one.
fn assert_says_nothing_of_marks(what: &str, v: &impl serde::Serialize) {
    let text = serde_json::to_string(v).unwrap().to_lowercase();
    for word in ["bloodmark", "forgemark", "bloodvial", "mark_offer", "mark_loss"] {
        assert!(!text.contains(word), "{what}: `{word}` in {text}");
    }
}

#[test]
fn the_mark_offer_is_shown_after_a_missed_reveal() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = after_a_missed_reveal(&app);
    let g = sent(&view);
    let offer = &g["mark_offer"];
    assert_eq!(words(offer, "blueprint"), CLEAN);
    assert_eq!(
        words(offer, "lead"),
        "Auric Gold turns 10(8-12)% increased Cooldown Recovery Rate into a Greater Forgemark."
    );
    assert_eq!(
        words(offer, "frees"),
        "The item's one desecrated place, so a bone fits again. The Forgemark keeps the suffix slot."
    );
    // The retry is the engine's step, in the step's own words.
    assert!(words(offer, "retry").contains("Collarbone"), "{offer}");
    // Its two prefixes and two suffixes hold a free suffix slot, so while
    // every step hits nothing after it removes a modifier.
    assert_eq!(offer["risks"], json!([{ "text": NO_RISK, "warning": false }]));
    let last = words(offer, "last");
    assert!(last.contains("Forgemaster's Bench"), "{last}");
    assert!(words(offer, "note").contains("this craft"), "{offer}");
    // The cost is off: a line saying so, and no cost.
    assert!(offer.get("marked").is_none() && offer.get("kept").is_none(), "{offer}");
    assert!(words(offer, "cost_off").contains("Show average cost"), "{offer}");
    // The guide is as it was, and the status line points at the window: the
    // overlay shows nothing of it.
    assert_eq!(g["step"]["step"]["id"], "light-last");
    assert!(status(&view).ends_with("A Forgemark is offered in the helper's window."), "{}", status(&view));
    assert_says_nothing_of_marks("overlay", &view.overlay);

    // Dismissing keeps the route.
    let kept = app.keep_route();
    assert_eq!(status(&kept), "Kept the current route.");
    let g = sent(&kept);
    assert!(g.get("mark_offer").is_none(), "{g}");
    assert_eq!(g["step"]["step"]["id"], "light-last");
    assert_eq!(g["history"].as_array().unwrap().len(), 1);
    let again = app.keep_route();
    assert!(status(&again).starts_with("Can't keep route"), "{}", status(&again));

    // The next kept outcome clears an offer: Omen of Light took the miss.
    app.end_craft();
    after_a_missed_reveal(&app);
    let view = app.grab_text(Some(&amethyst(&[P_MANA, P_LIFE, S_FIRE])));
    let g = sent(&view);
    assert_eq!(g["history"].as_array().unwrap().len(), 2);
    assert!(g.get("mark_offer").is_none(), "{g}");
    assert!(!status(&view).contains("offered"), "{}", status(&view));
    app.shutdown();
}

/// The offer looks at the steps that follow while every one hits: with the
/// side omen blocked, a slam that misses is removed by an Orb of Annulment
/// that may take the Forgemark, and that step says so.
#[test]
fn a_removal_after_a_miss_may_take_the_mark_the_offer_saw_no_risk_to() {
    const DOUBLE: &str = "essence-desecrate-double-slam";
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&amethyst(&[P_MANA, S_UNREVEALED])));
    app.set_targets(&targets(&[(MANA, Some(5)), (LIFE, Some(4)), (SKILL_SPEED, None)]));
    app.set_craft_blocked(&["omen-of-sinistral-annulment".to_string()]);
    app.choose_route(DOUBLE);
    app.accept_craft();
    let g = sent(&app.grab_text(Some(&amethyst(&[P_MANA, S_WRONG]))));
    assert_eq!(g["mark_offer"]["risks"], json!([{ "text": NO_RISK, "warning": false }]), "{g}");

    app.switch_route(DOUBLE);
    let mut view = app.get_view();
    for mods in [
        &[P_MANA, S_FORGEMARK][..],
        &[P_MANA, S_FORGEMARK, S_UNREVEALED],
        &[P_MANA, S_FORGEMARK, S_SKILL],
        &[P_MANA, S_FORGEMARK, S_SKILL, P_ACCURACY],
        &[P_MANA, S_FORGEMARK, S_SKILL, P_ACCURACY, P_RARITY],
    ] {
        assert!(sent(&view)["step"]["step"].get("mark_loss").is_none(), "{}", sent(&view));
        view = app.grab_text(Some(&amethyst(mods)));
    }
    let g = sent(&view);
    let line = words(&g["step"]["step"], "mark_loss");
    assert!(line.starts_with("May take the Forgemark 1 in 5 (~20%): "), "{line}");
    app.shutdown();
}

#[test]
fn accepting_the_offer_turns_marks_on_for_this_craft() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    after_a_missed_reveal(&app);
    let view = app.switch_route(CLEAN);
    let g = sent(&view);
    assert_eq!(
        status(&view),
        "Marking missed modifiers is on for this craft. This craft's history is cleared."
    );
    assert_eq!(g["blueprint"], CLEAN);
    assert_eq!(g["step"]["step"]["id"], "mark-missed");
    assert_eq!((&g["step"]["step"]["number"], &g["step"]["try_number"]), (&json!(1), &json!(1)));
    assert_eq!(g["history"], json!([]));
    assert!(g.get("mark_offer").is_none(), "{g}");
    let said = words(&g["step"]["step"], "instruction");
    assert_eq!(
        said,
        "Auric Gold on 10(8-12)% increased Cooldown Recovery Rate (suffix), which becomes a Greater Forgemark; then grab the item"
    );
    // The hit line names the retry, planned with the switch on.
    assert!(words(&g["step"], "on_hit").contains("Collarbone"), "{g}");

    // The switch stays on: the gold used, the bone is next.
    let view = app.grab_text(Some(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_FORGEMARK])));
    let g = sent(&view);
    assert_eq!(g["history"][0]["result"], "hit", "{g}");
    assert_eq!(g["step"]["step"]["id"], "desecrate-last");
    assert!(words(&g["step"], "on_miss").len() > 10);

    // The next craft starts with it off.
    app.end_craft();
    after_a_missed_reveal(&app);

    // Without the offer the guide's own route is no switch, as ever.
    app.keep_route();
    let view = app.switch_route(CLEAN);
    assert_eq!(status(&view), "Can't switch route: no better route is proposed.");
    assert_eq!(sent(&view)["step"]["step"]["id"], "light-last");
    app.shutdown();
    let log = diag_lines(tmp.path());
    assert!(log.iter().any(|l| l == "craft: marks on"), "{log:?}");
}

// --- The step lines -------------------------------------------------------

#[test]
fn the_forge_step_carries_the_final_warning() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let marked = amethyst(&[P_MANA, P_ACCURACY, S_FIRE, S_MARK]);
    let list = targets(&[(MANA, Some(5))]);
    let view = started(&app, &marked, &list, CLEAN);
    let g = sent(&view);
    let step = &g["step"]["step"];
    assert_eq!(step["id"], "forge");
    assert_eq!(
        words(step, "instruction"),
        "Finish every Forgemark and Bloodmark at the Forgemaster's Bench; then grab the item"
    );
    let warning = words(&step["forge"], "warning");
    assert!(warning.starts_with("Forging is final:"), "{warning}");
    assert_eq!(
        step["forge"]["outcomes"],
        json!(["Bloodmark on a suffix (Bloodvial of Rithva): odds unknown: the data has no weights for the Bloodforged modifiers a Bloodmark may become, 5 of them on Rings, and their number is no chance."])
    );
    // The step reads as itself on the overlay, with none of those lines.
    let overlay = serde_json::to_string(&view.overlay).unwrap();
    assert!(overlay.contains("Forgemaster's Bench"), "{overlay}");
    assert!(!overlay.contains("Forging is final") && !overlay.contains("odds unknown"), "{overlay}");

    let forged = amethyst(&[P_MANA, P_ACCURACY, S_FIRE, S_FORGED]);
    let view = app.grab_text(Some(&forged));
    assert_eq!(sent(&view)["status"], "done", "{}", status(&view));
    app.shutdown();
}

#[test]
fn a_step_that_can_take_a_mark_shows_the_chance() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let marked = amethyst(&[P_LIFE, P_ACCURACY, P_RARITY, S_MARK]);
    let list = targets(&[(MANA, Some(5))]);
    // In the preview's step list, and on the guide's step.
    app.grab_text(Some(&marked));
    app.set_targets(&list);
    let preview = app.choose_route(CLEAN);
    let planning = serde_json::to_value(&preview.craft).unwrap();
    let first = &planning["planning"]["preview"]["route"]["steps"][0];
    let view = app.accept_craft();
    let g = sent(&view);
    let step = &g["step"]["step"];
    assert_eq!(step["mark_loss"], first["mark_loss"]);
    let line = words(step, "mark_loss");
    assert!(line.starts_with("May take the Bloodmark 1 in 4 (~25%): "), "{line}");
    // Its labels, the weakest link among them, and what follows.
    for part in [
        "removal-equally-likely: not established",
        "bench-mark-removable: simulator (Craft of Exile 2), not measured in game",
        "If it goes, its slot is free again and the craft goes on.",
    ] {
        assert!(line.contains(part), "`{part}` in {line}");
    }
    // The Bloodmark is not among what the step is taken to remove.
    let said = words(step, "instruction");
    assert!(said.contains("maximum Life") && !said.contains("Bloodmark"), "{said}");
    let overlay = serde_json::to_string(&view.overlay).unwrap();
    assert!(!overlay.contains("May take"), "{overlay}");
    // Only that step carries it.
    let steps = planning["planning"]["preview"]["route"]["steps"].as_array().unwrap();
    assert!(steps[1..].iter().all(|s| s.get("mark_loss").is_none()));
    app.shutdown();
}

// --- The cost -------------------------------------------------------------

#[test]
fn the_offer_shows_both_costs_or_names_the_unpriced_currency() {
    let tmp = tempfile::tempdir().unwrap();
    let offered = |name: &str, left_out: &[&str]| {
        let dir = tmp.path().join(name);
        let shell = FakeShell::default();
        shell.answer_feed(Ok(rates_hour(8.0, 40.0, left_out, &[])));
        save_settings(&dir, &json!({ "schema": 1, "show_cost": true }));
        let app = start(&dir, &shell);
        wait_until("the prices", || {
            app.get_view()
                .prices
                .is_some_and(|p| p.state == ch_app::PricesState::Ready)
        });
        let view = after_a_missed_reveal(&app);
        app.shutdown();
        sent(&view)["mark_offer"].clone()
    };

    let offer = offered("priced", &[]);
    assert!(offer.get("cost_off").is_none(), "{offer}");
    for (part, label) in [("marked", "With the Forgemark"), ("kept", "This route without it")] {
        let cost = &offer[part];
        assert_eq!(words(cost, "label"), label);
        let text = words(cost, "text");
        // One carried amount, then its basis.
        let amount = text
            .strip_suffix(" per finished item")
            .or(text.strip_suffix(" per attempt"))
            .unwrap_or_else(|| panic!("{text}"));
        assert!(worth(amount, 8.0, 40.0) > 0.0, "{text}");
    }
    let details = |part: &str| offer[part]["detail"].to_string();
    assert!(details("marked").contains("The base is not counted."));
    assert!(details("marked").contains("The Forgemaster's Bench is not counted"));
    assert!(!details("kept").contains("Forgemaster's Bench"), "{}", details("kept"));

    // The gold with no price: named, and the total a floor.
    let offer = offered("unpriced", &["auric-gold"]);
    let marked = &offer["marked"];
    assert!(words(marked, "text").starts_with("at least "), "{marked}");
    assert!(
        marked["detail"].to_string().contains("1 Auric Gold (no price)"),
        "{marked}"
    );
    assert!(!words(&offer["kept"], "text").starts_with("at least "), "{offer}");
}

// --- The watch ------------------------------------------------------------

fn watch_line(app: &App) -> (String, bool) {
    let view = app.get_view();
    let line = guiding(&view).watch.clone().expect("a watch line");
    assert_eq!(view.overlay.guide.as_ref().unwrap().watch.as_ref(), Some(&line));
    (line.text, line.warning)
}

/// Reads the tooltip twice, far enough apart to confirm a change.
fn read_twice(app: &App, ms: &AtomicU64) {
    app.tick_watch();
    ms.fetch_add(400, Ordering::SeqCst);
    app.tick_watch();
    ms.fetch_add(400, Ordering::SeqCst);
}

const GRAB_IT: &str = "Can't read the item (a Forgemark or Bloodmark): grab the item after each step.";

#[test]
fn the_watch_asks_for_a_grab_on_a_mark_or_forge_step() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    after_a_missed_reveal(&app);
    screen.show(TooltipRead::NoTooltip);
    app.tick_watch();
    // Control: Omen of Light's step is read from the screen.
    assert_eq!(watch_line(&app), ("Watching: after the step, hover the item in the game.".to_string(), false));

    // The mark step: a grab is asked for before any hover, and a tooltip
    // that reads as the modifier simply gone is no change.
    app.switch_route(CLEAN);
    app.tick_watch();
    assert_eq!(watch_line(&app), (GRAB_IT.to_string(), true));
    screen.show(tooltip_of(&amethyst(&[P_MANA, P_LIFE, S_FIRE])));
    read_twice(&app, &ms);
    assert_eq!(watch_line(&app), (GRAB_IT.to_string(), true));
    let view = app.get_view();
    assert!(guiding(&view).history.is_empty());
    assert_eq!(guiding(&view).step.as_ref().unwrap().step.id, "mark-missed");
    // The item as it was still says so.
    screen.show(tooltip_of(&missed_reveal()));
    read_twice(&app, &ms);
    assert_eq!(watch_line(&app), ("Watching: the item has not changed yet.".to_string(), false));

    // The item with its Forgemark, on an ordinary step.
    app.grab_text(Some(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_FORGEMARK])));
    assert_eq!(watch_line(&app), (GRAB_IT.to_string(), true));
    screen.show(tooltip_of(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_COLD])));
    read_twice(&app, &ms);
    assert_eq!(watch_line(&app), (GRAB_IT.to_string(), true));
    assert_eq!(guiding(&app.get_view()).history.len(), 1);

    // The forge step, on an item the bench has yet to finish.
    app.end_craft();
    let marked = amethyst(&[P_MANA, P_ACCURACY, S_FIRE, S_MARK]);
    started(&app, &marked, &targets(&[(MANA, Some(5))]), CLEAN);
    screen.show(tooltip_of(&amethyst(&[P_MANA, P_ACCURACY, S_FIRE, S_FORGED])));
    read_twice(&app, &ms);
    assert_eq!(watch_line(&app), (GRAB_IT.to_string(), true));
    let view = app.get_view();
    assert_eq!(guiding(&view).step.as_ref().unwrap().step.id, "forge");
    assert!(guiding(&view).history.is_empty());
    app.shutdown();
}

// --- The last resort -------------------------------------------------------

const ACCURACY: &str = "prefix-to-accuracy-rating";
const P_TOP_LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n";
const P_EVASION: &str = "{ Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }\n+150(142-174) to Evasion Rating\n";
const S_LOW_FIRE: &str =
    "{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }\n+13(11-15)% to Fire Resistance\n";
/// The part every warning that a mark is final ends with.
const NOTHING_AFTER: &str = "nothing on the item can be marked again";

/// `ch-engine`'s ring of its last-resort tests: item level 82.
fn deep_ring(mods: &[&str]) -> String {
    amethyst(mods).replace("Item Level: 76", "Item Level: 82")
}

fn last_resort_targets() -> Vec<Target> {
    targets(&[(MANA, Some(5)), (LIFE, Some(4)), (ACCURACY, Some(3)), (FIRE, Some(7))])
}

/// The ring whose prefixes are full, a target missing among them.
fn full_ring() -> String {
    deep_ring(&[P_MANA, P_EVASION, P_TOP_LIFE, S_LOW_FIRE])
}

/// An app guiding two slams on the ring, one of which brought a modifier
/// nobody asked for: the prefixes are full, and the annulment that is next
/// may take a target.
fn after_a_blocked_side(app: &App) -> View {
    let view = started(app, &deep_ring(&[P_MANA, S_LOW_FIRE]), &last_resort_targets(), CLEAN);
    let g = sent(&view);
    assert_eq!(g["step"]["step"]["id"], "side-slam");
    assert!(g.get("last_resort_offer").is_none(), "{g}");
    app.grab_text(Some(&full_ring()))
}

/// What the engine offers there, asked itself.
fn engines_offer() -> ch_app::ch_engine::LastResortOffer {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&full_ring()).unwrap();
    let guide = engine.start(CLEAN, &item, &last_resort_targets(), &[]).unwrap().guide;
    engine.last_resort_offer(&guide, &item).unwrap().expect("an offer")
}

#[test]
fn the_last_resort_offer_names_the_modifier_and_warns() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = after_a_blocked_side(&app);
    let g = sent(&view);
    let offer = &g["last_resort_offer"];
    assert_eq!(words(offer, "blueprint"), CLEAN);
    assert_eq!(
        words(offer, "lead"),
        "Eternal Gold turns +150(142-174) to Evasion Rating into a Perfect Forgemark."
    );
    // The forge's chance of the target, the engine's own.
    let engines = engines_offer();
    let mark = engines.step.last_resort.as_ref().unwrap();
    assert!(mark.chance.percent().unwrap() > 0.0);
    assert_eq!(
        words(offer, "chance"),
        format!(
            "{} that the forge turns it into +# to Accuracy Rating at tier 3 or better.",
            ch_app::craft::odds_percent(&mark.chance)
        )
    );
    assert!(words(offer, "chance_detail").contains("forgemark-ordinary-pool"), "{offer}");
    // What a miss leaves, and what cannot be undone.
    assert_eq!(words(offer, "miss"), mark.miss);
    assert!(mark.miss.contains("for good") && mark.miss.contains("the craft has failed"));
    let warning = words(offer, "warning");
    assert_eq!(warning, mark.warning);
    assert!(warning.contains("+150(142-174) to Evasion Rating` is gone the moment it is marked"), "{warning}");
    assert!(warning.contains("each result is fractured") && warning.contains(NOTHING_AFTER), "{warning}");
    assert!(words(offer, "note").contains("this craft"), "{offer}");
    // The cost is off, as in the offer to mark a missed modifier, which is
    // not up beside it.
    assert!(offer.get("marked").is_none() && offer.get("kept").is_none(), "{offer}");
    assert!(words(offer, "cost_off").contains("Show average cost"), "{offer}");
    assert!(g.get("mark_offer").is_none(), "{g}");
    // Nothing is marked: the guide's step is the annulment, with its risk.
    let step = &g["step"]["step"];
    assert_eq!(step["id"], "remove");
    assert!(words(step, "risk").starts_with("Takes a target 2 in 3: "), "{step}");
    // The status line points at the window; the overlay shows nothing of it.
    assert!(
        status(&view).ends_with("A last-resort Forgemark is offered in the helper's window."),
        "{}",
        status(&view)
    );
    let overlay = serde_json::to_string(&view.overlay).unwrap().to_lowercase();
    for word in ["forgemark", "last resort", "last_resort", "eternal gold"] {
        assert!(!overlay.contains(word), "`{word}` in {overlay}");
    }
    app.shutdown();
    let log = diag_lines(tmp.path());
    assert!(log.iter().any(|l| l == "craft: last resort offered: eternal-gold"), "{log:?}");

    // With the cost on, both ways to finish, each one carried amount.
    // Omen of Catalysing Exaltation has no price, so the route is the one
    // above, whose slam adds two modifiers; one with catalysts adds one.
    let dir = tmp.path().join("priced");
    let shell = FakeShell::default();
    shell.answer_feed(Ok(rates_hour(8.0, 40.0, &["omen-of-catalysing-exaltation"], &[])));
    save_settings(&dir, &json!({ "schema": 1, "show_cost": true }));
    let app = start(&dir, &shell);
    wait_until("the prices", || {
        app.get_view()
            .prices
            .is_some_and(|p| p.state == ch_app::PricesState::Ready)
    });
    let offer = sent(&after_a_blocked_side(&app))["last_resort_offer"].clone();
    assert!(offer.get("cost_off").is_none(), "{offer}");
    for (part, label) in [("marked", "With the Forgemark"), ("kept", "This route without it")] {
        assert_eq!(words(&offer[part], "label"), label);
        let text = words(&offer[part], "text");
        // The route without it always finishes, so its attempt is the item.
        let basis = if part == "kept" { " per attempt" } else { " per finished item" };
        let amount = text.strip_suffix(basis).unwrap_or_else(|| panic!("{part}: {text}"));
        assert!(worth(amount, 8.0, 40.0) > 0.0, "{text}");
    }
    app.shutdown();
}

#[test]
fn accepting_the_last_resort_offer_turns_it_on_for_this_craft() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    after_a_blocked_side(&app);
    let view = app.switch_route(CLEAN);
    let g = sent(&view);
    assert_eq!(
        status(&view),
        "Last resort is on for this craft. This craft's history is cleared."
    );
    assert_eq!(g["blueprint"], CLEAN);
    assert_eq!(g["history"], json!([]));
    assert!(g.get("last_resort_offer").is_none(), "{g}");
    let step = &g["step"]["step"];
    assert_eq!((&step["id"], &step["number"]), (&json!("mark-last-resort"), &json!(1)));
    assert_eq!(
        words(step, "instruction"),
        "Eternal Gold on +150(142-174) to Evasion Rating (prefix), which becomes a Perfect Forgemark for +# to Accuracy Rating; then grab the item"
    );
    assert_eq!(step["targets"], json!(["+# to Accuracy Rating"]));
    // The same warning as the offer's, and the forge's chance beside it.
    assert!(words(step, "mark_warning").contains(NOTHING_AFTER), "{step}");
    assert!(words(&step["last_resort"], "chance").contains("that the forge turns it into"), "{step}");
    assert!(words(&step["last_resort"], "miss").contains("the craft has failed"), "{step}");
    assert!(words(&g["step"], "on_hit").contains("Forgemaster's Bench"), "{g}");

    // The mark on the item, the forge is next with its chance; a miss ends
    // the craft, and the step says so.
    let marked = deep_ring(&[P_MANA, P_PERFECT, P_TOP_LIFE, S_LOW_FIRE]);
    let g = sent(&app.grab_text(Some(&marked)));
    assert_eq!(g["history"][0]["result"], "hit", "{g}");
    let step = &g["step"]["step"];
    assert_eq!(step["id"], "forge");
    assert_eq!(step["targets"], json!(["+# to Accuracy Rating"]));
    assert!(words(step, "odds").ends_with('%'), "{step}");
    assert!(words(&step["forge"], "warning").contains("the craft has failed"), "{step}");
    assert_eq!(
        words(&g["step"], "on_miss"),
        "On a miss: the craft has failed, and what came instead is fractured for good"
    );
    let missed = deep_ring(&[
        P_MANA,
        "{ Fractured Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }\n+150(142-174) to Evasion Rating\n",
        P_TOP_LIFE,
        S_LOW_FIRE,
    ]);
    let g = sent(&app.grab_text(Some(&missed)));
    assert_eq!((&g["history"][1]["result"], &g["status"]), (&json!("miss"), &json!("stuck")), "{g}");
    assert!(g["reasons"].to_string().contains("the craft failed"), "{g}");

    // The next craft starts with it off: the offer comes again.
    app.end_craft();
    app.set_targets(&[]);
    assert!(sent(&after_a_blocked_side(&app)).get("last_resort_offer").is_some());
    app.shutdown();
    let log = diag_lines(tmp.path());
    assert!(log.iter().any(|l| l == "craft: last resort on"), "{log:?}");
}

#[test]
fn dismissing_the_last_resort_offer_keeps_the_route() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    after_a_blocked_side(&app);
    let kept = app.keep_route();
    assert_eq!(status(&kept), "Kept the current route.");
    let g = sent(&kept);
    assert!(g.get("last_resort_offer").is_none(), "{g}");
    assert_eq!(g["step"]["step"]["id"], "remove");
    assert_eq!(g["history"].as_array().unwrap().len(), 1);
    // Dismissed, the guide's own route is no switch.
    let view = app.switch_route(CLEAN);
    assert_eq!(status(&view), "Can't switch route: no better route is proposed.");
    app.shutdown();
}

/// The baseline, green before the switch reaches the app and after.
#[test]
fn a_saved_guide_without_last_resort_loads_with_it_off() {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&full_ring()).unwrap();
    let guide = engine.start(CLEAN, &item, &last_resort_targets(), &[]).unwrap().guide;
    let saved = serde_json::to_value(&guide).unwrap();
    assert!(saved.get("last_resort").is_none(), "{saved}");
    let loaded: Guide = serde_json::from_value(saved).unwrap();
    assert!(!loaded.last_resort && !loaded.marks);
    assert_eq!(loaded, guide);
    // A craft the app starts on that very item plans the annulment, with no
    // word of a last resort: it is offered after an outcome, never here.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let view = started(&app, &full_ring(), &last_resort_targets(), CLEAN);
    let g = sent(&view);
    assert_eq!(g["step"]["step"]["id"], "remove");
    let text = g.to_string().to_lowercase();
    for word in ["forgemark", "last_resort", "last resort", "mark_warning"] {
        assert!(!text.contains(word), "`{word}` in {text}");
    }
    app.shutdown();
}

// --- What cannot be undone -------------------------------------------------

#[test]
fn the_mark_step_carries_the_final_warning() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let g = sent(&after_a_missed_reveal(&app));
    // An ordinary step has none.
    assert!(g["step"]["step"].get("mark_warning").is_none(), "{g}");
    let g = sent(&app.switch_route(CLEAN));
    let step = &g["step"]["step"];
    assert_eq!(step["id"], "mark-missed");
    let warning = words(step, "mark_warning");
    for part in [
        "`10(8-12)% increased Cooldown Recovery Rate` is gone the moment it is marked",
        "becomes a random suffix at the forge",
        "Forging finishes every mark on the item at once, each result is fractured",
        NOTHING_AFTER,
    ] {
        assert!(warning.contains(part), "`{part}` in {warning}");
    }
    // It aims at no target.
    assert!(step.get("last_resort").is_none() && step["targets"] == json!([]), "{step}");
    app.shutdown();
}

#[test]
fn the_recovery_offer_carries_the_final_warning() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let g = sent(&after_a_missed_reveal(&app));
    let warning = words(&g["mark_offer"], "warning");
    assert!(warning.contains("Cooldown Recovery Rate` is gone the moment it is marked"), "{warning}");
    assert!(warning.contains("becomes a random suffix at the forge"), "{warning}");
    assert!(warning.contains(NOTHING_AFTER), "{warning}");
    // The step it leads to says the same.
    let step = sent(&app.switch_route(CLEAN))["step"]["step"].clone();
    assert_eq!(words(&step, "mark_warning"), warning);
    app.shutdown();
}

// --- A mark on a grabbed item ----------------------------------------------

/// One of `ch-item`'s real copies.
fn real(name: &str) -> String {
    let path = app_root().join(format!("crates/ch-item/fixtures/real/{name}-advanced.txt"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

fn planning(view: &View) -> Value {
    let craft = serde_json::to_value(&view.craft).unwrap();
    assert_eq!(craft["mode"], "planning", "{craft}");
    craft["planning"].clone()
}

#[test]
fn an_unknown_mark_wording_refuses_the_item_and_names_the_line() {
    const LINE: &str = "Grand Forgemark — Unscalable Value";
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let unknown = amethyst(&[P_MANA, S_FIRE, &S_FORGEMARK.replace("Greater Forgemark — Unscalable Value", LINE)]);
    let view = app.grab_text(Some(&unknown));
    let craft = serde_json::to_value(&view.craft).unwrap();
    assert_eq!(craft["mode"], "refused");
    let said = words(&craft, "refusal");
    for part in [
        &format!("`{LINE}`")[..],
        "looks like a Forgemark or Bloodmark in a wording the helper does not know",
        "Nothing is planned on this item",
        "report that line",
        "github.com/S-Borkowski/ExilePact2/issues",
    ] {
        assert!(said.contains(part), "`{part}` in {said}");
    }
    // While guiding it is no step result, for the same reason.
    after_a_missed_reveal(&app);
    let view = app.grab_text(Some(&unknown));
    assert!(
        status(&view).starts_with("Not a step result: ") && status(&view).contains(LINE),
        "{}",
        status(&view)
    );
    assert_eq!(guiding(&view).history.len(), 1);
    app.shutdown();
    // The log never quotes the item.
    let log = diag_lines(tmp.path());
    assert!(!log.iter().any(|l| l.contains("Grand Forgemark")), "{log:?}");

    // Control: a known wording is planned.
    let app = start(&tmp.path().join("known"), &shell);
    planning(&app.grab_text(Some(&amethyst(&[P_MANA, S_FIRE, S_FORGEMARK]))));
    app.shutdown();
}

#[test]
fn a_grabbed_forgemark_is_shown_by_its_grade() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let marks = |text: &str| -> Vec<Value> {
        planning(&app.grab_text(Some(text)))["item"]["modifiers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m.get("mark").cloned().unwrap_or(Value::Null))
            .collect()
    };
    let of = |name: &str, side: &str| json!({ "name": name, "text": format!("The forge turns it into a random {side}, fractured.") });
    // An Upgrading one is said to be what it is.
    let upgrading = json!({
        "name": "Upgrading Forgemark",
        "text": "The forge raises the modifier it stands for by one tier; the copied text does not say which modifier that is."
    });
    // The owner's sword, before the forge and after it.
    assert_eq!(
        marks(&real("two-hand-swords-magic-forgemarks")),
        [of("Forgemark", "prefix"), upgrading.clone()]
    );
    assert_eq!(marks(&real("two-hand-swords-magic-forgemarks-forged")), [Value::Null, Value::Null]);
    // The grades whose wording is assumed.
    let greater = P_PERFECT.replace("Perfect", "Greater");
    assert_eq!(
        marks(&deep_ring(&[P_MANA, P_PERFECT, &greater, S_LOW_FIRE])),
        [Value::Null, of("Perfect Forgemark", "prefix"), of("Greater Forgemark", "prefix"), Value::Null]
    );
    assert_eq!(marks(&real("two-hand-swords-magic-upgrading-forgemark"))[1], upgrading);
    assert_eq!(
        marks(&real("amulets-magic-bloodmark"))[0],
        json!({
            "name": "Bloodmark",
            "text": "The forge turns it into one of the item class's Bloodforged modifiers, fractured."
        })
    );
    app.shutdown();
}

#[test]
fn a_bare_forgemark_above_item_level_64_asks_for_a_report() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let bare = S_FORGEMARK.replace("Greater Forgemark", "Forgemark");
    let at = |level: u32| amethyst(&[P_MANA, &bare]).replace("Item Level: 76", &format!("Item Level: {level}"));
    let mark = |text: &str| -> Value {
        let plan = planning(&app.grab_text(Some(text)));
        plan["item"]["modifiers"].as_array().unwrap().last().unwrap()["mark"].clone()
    };
    for level in [65, 76] {
        let shown = mark(&at(level));
        assert_eq!(shown["name"], "Forgemark");
        let said = words(&shown, "text");
        for part in [
            "grade is not known",
            "`Forgemark — Unscalable Value`",
            &format!("item level {level}")[..],
            "item level 64",
            "Please report that line, so the helper can learn it: github.com/S-Borkowski/ExilePact2/issues",
        ] {
            assert!(said.contains(part), "`{part}` in {said}");
        }
        // The item is planned: only what the mark becomes is not known.
        assert!(!said.contains("Nothing is planned"), "{said}");
    }
    // The forge step has no chance to show, and says why.
    let list = targets(&[(MANA, Some(5))]);
    let view = started(&app, &at(76), &list, CLEAN);
    let step = serde_json::to_value(&guiding(&view).step.as_ref().unwrap().step).unwrap();
    let line = step["forge"]["outcomes"][0].as_str().unwrap();
    assert!(line.starts_with("Forgemark on a suffix: odds unknown: "), "{line}");
    assert!(line.contains("item level 76") && line.contains("item level 64"), "{line}");
    app.shutdown();

    // Controls: at item level 64, and on a jewel at any, it is a plain one.
    let app = start(&tmp.path().join("plain"), &shell);
    let plain = json!({ "name": "Forgemark", "text": "The forge turns it into a random suffix, fractured." });
    let last = |text: &str| -> Value {
        let plan = planning(&app.grab_text(Some(text)));
        plan["item"]["modifiers"].as_array().unwrap().last().unwrap()["mark"].clone()
    };
    assert_eq!(last(&at(64)), plain);
    let jewel = format!("Item Class: Jewels\nRarity: Rare\nDoom Edge\nRuby\n--------\nItem Level: 82\n--------\n{bare}");
    assert_eq!(last(&jewel), plain);
    app.shutdown();
}

// --- A Bloodforged target ---------------------------------------------------

const UNLEASH: &str = "bloodforged-suffix-grants-skill-unleash";
const IMPURITY: &str = "bloodforged-suffix-grants-skill-impurity";
const A_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 6) — Mana }\n+95(90-104) to maximum Mana\n";
const A_COLD: &str =
    "{ Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n";
/// The owner's forged amulet's own suffix.
const A_UNLEASH: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Unleash — Unscalable Value\n";
const A_IMPURITY: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Impurity — Unscalable Value\n";

/// A rare Jade Amulet: a mana prefix that is a target, and one suffix.
fn amulet(level: u32, mods: &[&str]) -> String {
    format!(
        "Item Class: Amulets\nRarity: Rare\nDoom Loop\nJade Amulet\n--------\nItem Level: {level}\n--------\n{}",
        mods.concat()
    )
}

fn blood_targets() -> Vec<Target> {
    targets(&[(MANA, Some(6)), (UNLEASH, None)])
}

fn row<'a>(planning: &'a Value, id: &str) -> &'a Value {
    planning["choices"]["bloodforged"]["choices"]
        .as_array()
        .unwrap_or_else(|| panic!("no Bloodforged group in {}", planning["choices"]))
        .iter()
        .find(|c| c["mod_id"] == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

#[test]
fn a_bloodforged_modifier_is_offered_as_a_target() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let plan = planning(&app.grab_text(Some(&amulet(82, &[A_MANA, A_COLD]))));
    let group = &plan["choices"]["bloodforged"];
    assert_eq!(group["choices"].as_array().unwrap().len(), 9);
    assert_eq!(
        row(&plan, UNLEASH),
        &json!({
            "mod_id": UNLEASH,
            "side": "suffix",
            "text": "Grants Skill: Unleash",
            "odds": "odds unknown",
            "disabled": null,
        })
    );
    // Chosen, it is a target with no floor, and a second one says why not.
    let view = app.set_targets(&blood_targets());
    let plan = planning(&view);
    let chosen = &plan["targets"][1];
    assert_eq!((&chosen["mod_id"], &chosen["floor"]), (&json!(UNLEASH), &Value::Null));
    assert_eq!(chosen["odds"], "odds unknown");
    assert!(words(row(&plan, IMPURITY), "disabled").contains("an item holds one Bloodmark"));
    assert_eq!(row(&plan, UNLEASH)["disabled"], Value::Null);
    // The route marks last, then forges.
    let steps = plan["preview"]["route"]["steps"].as_array().unwrap();
    let ids: Vec<&str> = steps.iter().map(|s| words(s, "id")).collect();
    assert_eq!(ids[ids.len() - 2..], ["mark-last-resort", "forge"], "{ids:?}");

    // The engine refuses the second in words, the list unchanged.
    let both = targets(&[(MANA, Some(6)), (UNLEASH, None), (IMPURITY, None)]);
    let view = app.set_targets(&both);
    assert!(status(&view).starts_with("Targets not changed: "), "{}", status(&view));
    assert_eq!(planning(&view)["targets"].as_array().unwrap().len(), 2);
    // Nor has it a floor to ask for.
    let view = app.set_targets(&targets(&[(UNLEASH, Some(1))]));
    assert!(status(&view).starts_with("Targets not changed: "), "{}", status(&view));

    // Below item level 65 no row can be chosen, and each says why.
    let plan = planning(&app.grab_text(Some(&amulet(60, &[A_MANA, A_COLD]))));
    assert!(words(row(&plan, UNLEASH), "disabled").contains("item level 65"));
    assert_eq!(plan["targets"].as_array().unwrap().len(), 2, "the item's own two alone");
    // Three suffixes chosen leave no room for a fourth.
    app.grab_text(Some(&amulet(82, &[A_MANA, A_COLD])));
    let plan = planning(&app.set_targets(&targets(&[
        (FIRE, None),
        ("suffix-to-cold-resistance", None),
        ("suffix-to-lightning-resistance", None),
    ])));
    assert!(words(row(&plan, UNLEASH), "disabled").starts_with("Suffixes full: "), "{plan}");
    // A class with no Bloodforged modifier shows no group, and says nothing.
    let quiver = "Item Class: Quivers\nRarity: Rare\nDoom Flight\nBroadhead Quiver\n--------\nItem Level: 80\n";
    let plan = planning(&app.grab_text(Some(quiver)));
    assert!(plan["choices"].get("bloodforged").is_none(), "{}", plan["choices"]);
    app.shutdown();
}

#[test]
fn a_bloodforged_target_shows_odds_unknown() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&amulet(82, &[A_MANA, A_COLD])));
    app.set_targets(&blood_targets());
    let plan = planning(&app.choose_route(CLEAN));
    let route = &plan["preview"]["route"];
    assert_eq!(route["chance"], "chance unknown");
    let steps = route["steps"].as_array().unwrap();
    let [mark, forge] = steps.as_slice() else {
        panic!("{steps:?}")
    };
    // At the mark, at the forge, and beside what the Bloodmark may become.
    let chance = words(&mark["last_resort"], "chance");
    assert!(chance.starts_with("odds unknown whether the forge turns it into Grants Skill: Unleash"), "{chance}");
    assert!(
        words(&mark["last_resort"], "chance_detail").contains("no weights for the Bloodforged modifiers"),
        "{mark}"
    );
    assert_eq!(forge["odds"], "odds unknown");
    assert!(forge["forge"]["outcomes"][0].as_str().unwrap().contains("odds unknown: "), "{forge}");
    // No percent stands anywhere for it.
    for v in [&mark["last_resort"], &mark["mark_warning"], &forge["forge"]] {
        assert!(!v.to_string().contains('~'), "{v}");
    }

    // Guided to the forge: the target gained is a hit, with no tier.
    let g = sent(&app.accept_craft());
    assert_eq!(g["step"]["step"]["id"], "mark-last-resort");
    let marked = amulet(82, &[A_MANA, S_MARK]);
    let g = sent(&app.grab_text(Some(&marked)));
    assert_eq!(g["step"]["step"]["id"], "forge", "{g}");
    let view = app.grab_text(Some(&amulet(82, &[A_MANA, A_UNLEASH])));
    let g = sent(&view);
    assert_eq!((&g["status"], &g["history"][1]["summary"]), (&json!("done"), &json!("gained Grants Skill: Unleash")));
    assert_eq!(g["item"]["modifiers"][1]["meets_target"], true, "{g}");

    // Another one instead, and the craft has failed.
    app.end_craft();
    app.grab_text(Some(&marked));
    app.choose_route(CLEAN);
    app.accept_craft();
    let g = sent(&app.grab_text(Some(&amulet(82, &[A_MANA, A_IMPURITY]))));
    assert_eq!((&g["status"], &g["history"][0]["result"]), (&json!("stuck"), &json!("miss")), "{g}");
    assert_eq!(g["item"]["modifiers"][1]["meets_target"], false, "{g}");
    app.shutdown();
}

#[test]
fn choosing_a_bloodforged_target_says_it_needs_a_bloodmark() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    let plan = planning(&app.grab_text(Some(&amulet(82, &[A_MANA, A_COLD]))));
    // Beside the rows, before one is chosen.
    let note = words(&plan["choices"]["bloodforged"], "note");
    for part in ["needs a Bloodmark", "Forgemaster's Bench", "Forging is final", "last resort"] {
        assert!(note.contains(part), "`{part}` in {note}");
    }
    // Choosing it says so again, once.
    let view = app.set_targets(&blood_targets());
    assert_eq!(
        status(&view),
        "2 targets chosen. Grants Skill: Unleash needs a Bloodmark, and forging is final."
    );
    let view = app.set_targets(&targets(&[(MANA, Some(5)), (UNLEASH, None)]));
    assert_eq!(status(&view), "2 targets chosen.");
    // The control: an ordinary target says nothing of it.
    let view = app.set_targets(&targets(&[(MANA, Some(6))]));
    assert_eq!(status(&view), "1 target chosen.");
    app.shutdown();
}

// --- What the step can do ---------------------------------------------------

/// The owner's armour (constructed): its one prefix is a hybrid of Evasion
/// Rating and maximum Life, whose two lines also read as two plain
/// modifiers. The slam adds one modifier, so the hover settles it; before,
/// it was `the lines read more than one way`.
#[test]
fn the_watch_is_told_what_the_step_can_add_and_remove() {
    let path = app_root()
        .join("crates/ch-item/fixtures/constructed/body-armours-rare-hybrid-evasion-life.txt");
    let after = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n");
    let at = after.find("{ Prefix Modifier").unwrap();
    let end = after.find("{ Suffix Modifier").unwrap();
    let before = format!("{}{}", &after[..at], &after[end..]);

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let list = targets(&[
        ("suffix-to-lightning-resistance", Some(2)),
        ("suffix-to-cold-resistance", Some(3)),
        (LIFE, None),
    ]);
    let view = started(&app, &before, &list, CLEAN);
    let uses = &guiding(&view).step.as_ref().unwrap().step.uses;
    assert_eq!(uses, &["Perfect Exalted Orb", "Omen of Sinistral Exaltation"]);
    screen.show(tooltip_of(&after));
    read_twice(&app, &ms);
    let view = app.get_view();
    let history = &guiding(&view).history;
    assert_eq!(history.len(), 1, "{:?}", watch_line(&app));
    assert_eq!(history[0].source, OutcomeSource::Screen);
    // One modifier came, not two.
    assert_eq!(guiding(&view).item.modifiers.len(), 3);
    assert!(guiding(&view).item.modifiers.iter().any(|m| m.lines.len() == 2));
    app.shutdown();
}
