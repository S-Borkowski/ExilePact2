//! Forgemarks and Bloodmarks while guiding (1.0.4, `crafting-helper-marks`;
//! docs/models/crafting-slots-spec.md § "Marks as recovery",
//! docs/crafting-helper/ui-design.md § "Mode guiding"): the offer to mark a
//! missed modifier and what taking and dismissing it do, the step lines
//! beside a Forgemark or Bloodmark, and the screen watch, which cannot read
//! one. Over constructed rings (ranges the data has, the Bloodmark's measured
//! form). These marks are not the Mark of the
//! Abyssal Lord.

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
/// that may take the Bloodmark.
const NO_RISK: &str = "If every step hits, no later step can take the Bloodmark. A step after a miss might, and says so when it comes.";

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
        "Bloodvial of Rithva turns 10(8-12)% increased Cooldown Recovery Rate into a Bloodmark."
    );
    assert_eq!(
        words(offer, "frees"),
        "The item's one desecrated place, so a bone fits again. The Bloodmark keeps the suffix slot."
    );
    // The retry is the engine's step, in the step's own words.
    assert!(words(offer, "retry").contains("Collarbone"), "{offer}");
    // Its two prefixes and two suffixes hold a free suffix slot, so while
    // every step hits nothing after it removes a modifier.
    assert_eq!(offer["risks"], json!([{ "text": NO_RISK, "warning": false }]));
    let last = words(offer, "last");
    assert!(last.contains("Forgemaster's Bench") && last.contains("Forging is final"), "{last}");
    assert!(words(offer, "note").contains("this craft"), "{offer}");
    // The cost is off: a line saying so, and no cost.
    assert!(offer.get("marked").is_none() && offer.get("kept").is_none(), "{offer}");
    assert!(words(offer, "cost_off").contains("Show average cost"), "{offer}");
    // The guide is as it was, and the status line points at the window: the
    // overlay shows nothing of it.
    assert_eq!(g["step"]["step"]["id"], "light-last");
    assert!(status(&view).ends_with("A Bloodmark is offered in the helper's window."), "{}", status(&view));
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
    assert!(!status(&view).contains("Bloodmark"), "{}", status(&view));
    app.shutdown();
}

/// The offer looks at the steps that follow while every one hits: with the
/// side omen blocked, a slam that misses is removed by an Orb of Annulment
/// that may take the Bloodmark, and that step says so.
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
        &[P_MANA, S_MARK][..],
        &[P_MANA, S_MARK, S_UNREVEALED],
        &[P_MANA, S_MARK, S_SKILL],
        &[P_MANA, S_MARK, S_SKILL, P_ACCURACY],
        &[P_MANA, S_MARK, S_SKILL, P_ACCURACY, P_RARITY],
    ] {
        assert!(sent(&view)["step"]["step"].get("mark_loss").is_none(), "{}", sent(&view));
        view = app.grab_text(Some(&amethyst(mods)));
    }
    let g = sent(&view);
    let line = words(&g["step"]["step"], "mark_loss");
    assert!(line.starts_with("May take the Bloodmark 1 in 5 (~20%): "), "{line}");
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
        "Bloodmarks are on for this craft. This craft's history is cleared."
    );
    assert_eq!(g["blueprint"], CLEAN);
    assert_eq!(g["step"]["step"]["id"], "mark-missed");
    assert_eq!((&g["step"]["step"]["number"], &g["step"]["try_number"]), (&json!(1), &json!(1)));
    assert_eq!(g["history"], json!([]));
    assert!(g.get("mark_offer").is_none(), "{g}");
    let said = words(&g["step"]["step"], "instruction");
    assert_eq!(
        said,
        "Bloodvial of Rithva on 10(8-12)% increased Cooldown Recovery Rate (suffix), which becomes a Bloodmark; then grab the item"
    );
    // The hit line names the retry, planned with the switch on.
    assert!(words(&g["step"], "on_hit").contains("Collarbone"), "{g}");

    // The switch stays on: the vial used, the bone is next, and a second
    // missed reveal, with one Bloodmark on the item, gets no second offer.
    let view = app.grab_text(Some(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_MARK])));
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
        json!(["Bloodmark on a suffix (Bloodvial of Rithva): odds unknown: the data has no weights for the Bloodforged modifiers a Bloodmark may become."])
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
    for (part, label) in [("marked", "With the Bloodmark"), ("kept", "This route without it")] {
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

    // The vial with no price: named, and the total a floor.
    let offer = offered("unpriced", &["bloodvial-of-rithva"]);
    let marked = &offer["marked"];
    assert!(words(marked, "text").starts_with("at least "), "{marked}");
    assert!(
        marked["detail"].to_string().contains("1 Bloodvial of Rithva (no price)"),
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

    // The item with its Bloodmark, on an ordinary step.
    app.grab_text(Some(&amethyst(&[P_MANA, P_LIFE, S_FIRE, S_MARK])));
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
