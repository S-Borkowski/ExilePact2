//! The last-target desecration through the craft window (issue #32;
//! docs/models/crafting-slots-spec.md, "The last-target desecration"): on a
//! state-ordered route, a rare with no desecrated modifier and exactly one
//! target missing gets that target from a desecration on its side and a
//! reveal; where the desecration cannot be taken, the step taken instead
//! says why on its Fallback line, `<used, with its omens> instead of a
//! desecration: <reason>`.
//!
//! Items: the owner's 2P/1S belt (`tests/items/`, constructed), and
//! `ch-engine`'s last-desecration and slot case items
//! (`crates/ch-engine/tests/items/last-desecration/` and `.../slots/`,
//! constructed): the belt with a revealed desecrated target, the belt at
//! item level 64, and a body armour missing a prefix.

mod common;

use std::sync::Arc;

use ch_app::ch_engine::Target;
use ch_app::{App, CraftMode, RouteView, View};
use common::*;

const SINISTRAL_NECRO: &str = "Omen of Sinistral Necromancy";
const ECHOES: &str = "Omen of Abyssal Echoes";
const INSTEAD: &str = "instead of a desecration";

fn guiding(view: &View) -> &ch_app::GuidingView {
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
    view.craft.guiding.as_ref().expect("the guiding part")
}

fn step(view: &View) -> &ch_app::CurrentStepView {
    guiding(view).step.as_ref().expect("a current step")
}

fn route(view: &View) -> &RouteView {
    view.craft
        .planning
        .as_ref()
        .expect("planning")
        .preview
        .as_ref()
        .expect("a preview")
        .route
        .as_ref()
        .expect("a route")
}

/// `ch-engine`'s `tests/items/<dir>/<name>.txt`.
fn engine_item(dir: &str, name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items")
        .join(dir)
        .join(format!("{name}.txt"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// A started app planning `text` with `targets`, `blocked` for the craft,
/// on `close-a-side`.
fn planned(
    dir: &std::path::Path,
    shell: &FakeShell,
    text: &str,
    targets: &[Target],
    blocked: &[&str],
) -> Arc<App> {
    let app = start(dir, shell);
    app.grab_text(Some(text));
    app.set_targets(targets);
    if !blocked.is_empty() {
        app.set_craft_blocked(&lines(blocked));
    }
    app.choose_route(CLOSE);
    app
}

/// Every fallback line of the route and of the current step once started.
fn fallbacks(app: &App) -> Vec<Option<String>> {
    let view = app.get_view();
    let mut out: Vec<Option<String>> = route(&view)
        .steps
        .iter()
        .map(|s| s.fallback.clone())
        .collect();
    let view = app.accept_craft();
    out.push(step(&view).step.fallback.clone());
    out
}

// --- Issue #32, test 2: an item that already has its desecration ----------

/// The baseline: the belt's suffixes are Fire Resistance and a revealed
/// desecrated Strength and Dexterity, both targets, and Armour is missing.
/// The item already carries its one desecrated modifier: the route closes
/// and slams as before, and no line mentions a desecration.
#[test]
fn an_already_desecrated_item_keeps_its_route() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let mut targets = belt_targets();
    targets.push(Target::new(
        "desecrated-suffix-to-strength-and-dexterity",
        Some(1),
    ));
    let app = planned(
        tmp.path(),
        &shell,
        &engine_item("last-desecration", "belt-desecrated-target"),
        &targets,
        &[],
    );
    let view = app.get_view();
    let r = route(&view);
    let ids: Vec<&str> = r.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["close", "slam-open-side"]);
    for s in &r.steps {
        assert!(
            !s.uses.iter().any(|u| u.contains("Necromancy")),
            "{:?}",
            s.uses
        );
    }
    let lines = fallbacks(&app);
    assert!(
        lines.iter().flatten().all(|l| !l.contains(INSTEAD)),
        "{lines:?}"
    );
    app.shutdown();
}

// --- Issue #32, test 1: the last target is desecrated ---------------------

/// The owner's belt, Armour the one target missing: the route's last two
/// lines are the bone on the prefix side with Omen of Sinistral Necromancy
/// for Armour, then the reveal with Omen of Abyssal Echoes. Neither has a
/// Fallback line, and the guide's first step is the desecration. (Their
/// odds lines are the two tests below.)
#[test]
fn the_last_step_is_a_desecration_and_reveal() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = planned(tmp.path(), &shell, &belt("belt-2p1s"), &belt_targets(), &[]);
    let view = app.get_view();
    let steps = &route(&view).steps;
    assert!(steps.len() >= 2, "{steps:?}");
    let [desecrate, reveal] = &steps[steps.len() - 2..] else {
        unreachable!()
    };
    assert_eq!(desecrate.id, "desecrate-last");
    assert!(
        desecrate.uses[0].ends_with("Collarbone"),
        "{:?}",
        desecrate.uses
    );
    assert_eq!(desecrate.uses[1..], [SINISTRAL_NECRO]);
    assert!(
        desecrate
            .instruction
            .starts_with("Use Omen of Sinistral Necromancy, then apply the ")
            && desecrate
                .instruction
                .contains("; the desecrated modifier will be a prefix"),
        "{}",
        desecrate.instruction
    );
    assert!(
        desecrate.targets.iter().any(|t| t.contains("Armour")),
        "{:?}",
        desecrate.targets
    );
    assert_eq!(reveal.id, "reveal-last");
    assert_eq!(reveal.uses.last().map(String::as_str), Some(ECHOES));
    for s in [desecrate, reveal] {
        assert_eq!(s.fallback, None, "{}", s.id);
    }

    let view = app.accept_craft();
    let current = step(&view);
    assert_eq!(current.step.id, "desecrate-last");
    assert_eq!(current.step.uses, desecrate.uses);
    assert_eq!(current.step.fallback, None);
    app.shutdown();
}

// --- Issue #49, Part B: a reveal's estimate --------------------------------

/// The facts every estimate of the belt's reveal rests on: the guaranteed
/// exclusive row (the belt has desecrated modifiers of both sides at its
/// level) and the ordinary rows drawn like an Exalted Orb (the target is an
/// ordinary modifier).
const BELT_REVEAL_FACTS: [&str; 4] = [
    "estimate",
    "rests on",
    "reveal-exclusive-row",
    "reveal-ordinary-exalt-weights",
];

/// `line` is an estimate's: the odds the percent alone, and the detail a
/// basis that says it is an estimate, names the facts it rests on and the
/// Echoes reroll, and says the ordinary draws' weights are from before 1.0.
fn assert_belt_estimate(line: &ch_app::StepLineView) {
    let short = line.odds.as_deref().unwrap_or_default();
    assert!(
        short.starts_with('~') || short == "under 1%",
        "{short}"
    );
    assert!(!short.contains('('), "{short}");
    let odds = line.odds_detail.as_deref().unwrap_or_default();
    for fact in BELT_REVEAL_FACTS.iter().chain(&["Abyssal Echoes"]) {
        assert!(odds.contains(fact), "{fact}: {odds}");
    }
    // Cold Resistance is an ordinary target, so no exclusive weight is
    // assumed, and the belt has desecrated suffixes, so Necromancy has a
    // pool.
    for absent in ["exclusive-weights-unknown", "necromancy-without-pool"] {
        assert!(!odds.contains(absent), "{absent}: {odds}");
    }
    assert!(
        odds.contains("pre-1.0 weights from poe2db fetched 20"),
        "{odds}"
    );
}

/// The belt's targets on it, with Cold Resistance T2 the one missing in
/// Armour's place: every ordinary belt suffix has a real weight, so the
/// reveal has an estimate. (A belt prefix has only poe2db's placeholder
/// since 1.0, and Craft of Exile 2's weight stands in for it: Armour's
/// reveal is an estimate too, naming both sources.)
fn cold_missing() -> Vec<Target> {
    let mut targets = belt_targets();
    targets.retain(|t| t.mod_id != "prefix-to-armour");
    targets.push(Target::new("suffix-to-cold-resistance", Some(2)));
    targets
}

/// A belt suffix's reveal shows an estimated chance instead of `odds unknown`,
/// in the route preview and on the guide's current step once the
/// desecration has left its unrevealed suffix; the basis names the
/// not-established facts it rests on.
#[test]
fn reveal_step_shows_an_estimate_that_names_its_facts() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = planned(tmp.path(), &shell, &belt("belt-2p1s"), &cold_missing(), &[]);
    let view = app.get_view();
    let reveal = route(&view)
        .steps
        .iter()
        .find(|s| s.id == "reveal-last")
        .expect("the reveal step")
        .clone();
    assert_belt_estimate(&reveal);

    // The guide: the desecration done, the belt holds an unrevealed suffix
    // and the reveal is the current step, with the same kind of estimate.
    app.accept_craft();
    let unrevealed = format!(
        "{}\n{{ Unrevealed Desecrated Suffix Modifier }}\n",
        belt("belt-2p1s").trim_end()
    );
    let view = app.grab_text(Some(&unrevealed));
    let current = step(&view);
    assert_eq!(current.step.id, "reveal-last");
    assert_belt_estimate(&current.step);
    app.shutdown();
}

/// Armour's reveal draws from the belt's prefixes, one of which has only
/// poe2db's placeholder weight, and Craft of Exile 2's weight stands in for
/// it: an estimate, naming both sources and the fact it rests on. (A pool
/// with a placeholder left stays unknown: `ch-data`'s
/// `pool_with_a_placeholder_left_stays_unknown`.)
#[test]
fn reveal_beside_an_overridden_modifier_names_both_sources() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = planned(tmp.path(), &shell, &belt("belt-2p1s"), &belt_targets(), &[]);
    let view = app.get_view();
    let reveal = route(&view).steps.last().unwrap();
    assert_eq!(reveal.id, "reveal-last");
    assert!(reveal.odds.as_deref().unwrap_or_default().starts_with('~'));
    let odds = reveal.odds_detail.as_deref().unwrap_or_default();
    assert!(odds.contains("an estimate"), "{odds}");
    assert!(
        odds.contains("pre-1.0 weights from poe2db fetched 20"),
        "{odds}"
    );
    assert!(
        odds.contains("tier weights from Craft of Exile 2 read 2026-12-17"),
        "{odds}"
    );
    assert!(odds.contains("reveal-ordinary-exalt-weights"), "{odds}");
    app.shutdown();
}

/// Beside the reveal's estimate, the desecration's own odds stay unknown,
/// and the reason no longer says reveals have no established weights.
#[test]
fn desecration_step_odds_stay_unknown_beside_the_reveal_estimate() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = planned(tmp.path(), &shell, &belt("belt-2p1s"), &cold_missing(), &[]);
    let check = |line: &ch_app::StepLineView| {
        assert_eq!(line.odds.as_deref(), Some("odds unknown"));
        let odds = line.odds_detail.as_deref().unwrap_or_default();
        assert!(odds.contains("reveal"), "{odds}");
        assert!(!odds.contains("no established weights"), "{odds}");
    };
    let view = app.get_view();
    let steps = &route(&view).steps;
    let desecrate = steps
        .iter()
        .find(|s| s.id == "desecrate-last")
        .expect("the desecration step");
    check(desecrate);
    // Its neighbour, the control: the reveal's odds are known.
    let reveal = steps.iter().find(|s| s.id == "reveal-last").unwrap();
    assert!(reveal.odds.as_deref().is_some_and(|o| o.starts_with('~')));

    let view = app.accept_craft();
    let current = step(&view);
    assert_eq!(current.step.id, "desecrate-last");
    check(&current.step);
    app.shutdown();
}

// --- Where the desecration cannot be taken ---------------------------------

/// The step taken instead of the desecration says why on its Fallback line,
/// in the route and on the current step: the Necromancy omen blocked, no
/// desecrated modifier on the side for the class or at the item level; with
/// a blocked alternative of the step's own passed over too, the
/// desecration's reason comes first.
#[test]
fn the_desecration_fallback_says_why() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    const CLOSE_USES: &str =
        "Exalted Orb with Omen of Greater Exaltation and Omen of Dextral Exaltation";

    // Omen of Sinistral Necromancy blocked: the close and the slam, each
    // naming the blocked omen.
    let app = planned(
        &tmp.path().join("omen"),
        &shell,
        &belt("belt-2p1s"),
        &belt_targets(),
        &["omen-of-sinistral-necromancy"],
    );
    let why = "Omen of Sinistral Necromancy blocked";
    assert_eq!(
        fallbacks(&app),
        [
            Some(format!("{CLOSE_USES} {INSTEAD}: {why}")),
            Some(format!("Perfect Exalted Orb {INSTEAD}: {why}")),
            Some(format!("{CLOSE_USES} {INSTEAD}: {why}")),
        ]
    );
    app.shutdown();

    // Negative control: the other side's Necromancy omen blocked changes
    // nothing; the belt desecrates, with no Fallback line.
    let app = planned(
        &tmp.path().join("dextral"),
        &shell,
        &belt("belt-2p1s"),
        &belt_targets(),
        &["omen-of-dextral-necromancy"],
    );
    let view = app.get_view();
    assert_eq!(route(&view).steps[0].id, "desecrate-last");
    assert!(fallbacks(&app).iter().all(Option::is_none));
    app.shutdown();

    // The belt at item level 64: no belt desecrated modifier below 65.
    let low_targets = [
        ("prefix-to-maximum-life", 2),
        ("prefix-to-maximum-mana", 2),
        ("prefix-to-armour", 4),
        ("suffix-to-fire-resistance", 3),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect::<Vec<_>>();
    let app = planned(
        &tmp.path().join("level"),
        &shell,
        &engine_item("last-desecration", "belt-2p1s-level-64"),
        &low_targets,
        &[],
    );
    let why = "no desecrated prefix modifier on Belts at item level 64";
    let lines = fallbacks(&app);
    assert_eq!(
        lines[0].as_deref(),
        Some(format!("{CLOSE_USES} {INSTEAD}: {why}").as_str())
    );
    assert_eq!(lines.last().unwrap(), &lines[0]);
    app.shutdown();

    // A body armour missing a prefix: the class has no desecrated prefix.
    let armour_targets = [
        ("prefix-to-maximum-life", 5),
        ("prefix-increased-armour", 2),
        ("prefix-to-spirit", 3),
        ("suffix-to-fire-resistance", 3),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect::<Vec<_>>();
    let app = planned(
        &tmp.path().join("class"),
        &shell,
        &slots_item("body-armour-prefix-no-pool"),
        &armour_targets,
        &[],
    );
    let why = "no desecrated prefix modifier on Body Armours at item level 82";
    let lines = fallbacks(&app);
    assert!(!lines.is_empty());
    for line in &lines {
        let line = line.as_deref().unwrap_or_default();
        assert!(line.ends_with(&format!("{INSTEAD}: {why}")), "{line}");
    }
    app.shutdown();

    // Both reasons: the Necromancy omen and the Exalted Orb blocked, so the
    // close takes a Greater Exalted Orb; the desecration's line first.
    let app = planned(
        &tmp.path().join("both"),
        &shell,
        &belt("belt-2p1s"),
        &belt_targets(),
        &["omen-of-sinistral-necromancy", "exalted-orb"],
    );
    let used = "Greater Exalted Orb with Omen of Greater Exaltation and Omen of Dextral Exaltation";
    let view = app.get_view();
    assert_eq!(
        route(&view).steps[0].fallback.as_deref(),
        Some(
            format!(
                "{used} {INSTEAD}: Omen of Sinistral Necromancy blocked; \
                 {used} instead of Exalted Orb with Omen of Dextral Exaltation: Exalted Orb blocked"
            )
            .as_str()
        )
    );
    app.shutdown();
}
