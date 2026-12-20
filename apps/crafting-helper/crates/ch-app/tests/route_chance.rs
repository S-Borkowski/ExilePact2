//! The route's chance on the craft window's pages (docs/crafting-helper/ui-design.md,
//! "Chance, tries and the reroll routes"): every step's chance per try and,
//! on a step the route repeats, its average tries; the route's chance with
//! misses and loops counted, or unknown with the step that makes it so;
//! the recommendation between the two Chaos reroll routes of an
//! unfractured item, with the numbers that decided it; the risk before a
//! removal that may take a target; a split removal's outcomes, each with its
//! share; the refused swap; the fractured non-target notice. The words are
//! made in `ch-app`, from the engine's numbers (`ch-engine`'s
//! `tests/route_chance.rs` pins those); chance has no setting.
//!
//! The baseline, kept: where nothing new applies (a listed route's steps,
//! the guide's step on it) the lines read as they did before, and no
//! Settings field has anything to do with chance.

mod common;

use ch_app::ch_engine::{Engine, Target};
use ch_app::craft::{odds_detail, odds_percent, odds_words};
use ch_app::{CraftMode, View};
use common::*;

fn planning(view: &View) -> &ch_app::PlanningView {
    assert_eq!(view.craft.mode, CraftMode::Planning, "{:?}", view.status);
    view.craft.planning.as_ref().expect("the planning part")
}

fn guiding(view: &View) -> &ch_app::GuidingView {
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
    view.craft.guiding.as_ref().expect("the guiding part")
}

fn route(view: &View) -> &ch_app::RouteView {
    planning(view)
        .preview
        .as_ref()
        .and_then(|p| p.route.as_ref())
        .expect("a previewed route")
}

/// The whittled ring's start on the listed whittling route (the fixture
/// `craft-planning`): its steps read as they did before 1.0.1, with the
/// engine's own odds (since 1.0.2 in short, their basis in the detail), no
/// fallback, blocker or survival line; the guide's first step on it the
/// same. No Settings field names chance.
#[test]
fn listed_route_and_guide_step_read_as_before_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let view = app.choose_route(WHITTLE);
    let shown = route(&view);
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let plan = engine.plan(&item, &ring_targets(), &[]).unwrap();
    let planned = plan.routes.iter().find(|r| r.blueprint == WHITTLE).unwrap();
    let ids: Vec<&str> = shown.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["chaos", "whittle", "desecrate", "reveal"]);
    for (line, step) in shown.steps.iter().zip(&planned.steps) {
        assert_eq!(line.odds, step.odds.as_ref().map(odds_percent), "{}", line.id);
        assert_eq!(line.odds_detail, step.odds.as_ref().map(odds_detail), "{}", line.id);
        assert!(line.fallback.is_none() && line.blocker.is_none() && line.survival.is_none());
        // Nothing of 1.0.1's applies to a listed route's step.
        assert!(line.tries.is_none() && line.risk.is_none() && line.note.is_none());
        assert!(
            line.reach.is_none() && line.outcomes.is_empty(),
            "{}",
            line.id
        );
    }
    assert_eq!(
        shown.steps[0].instruction,
        "Chaos Orb for +#% to Fire Resistance (suffix), +#% to Cold Resistance (suffix) or \
         +#% to Lightning Resistance (suffix)"
    );
    assert_eq!(shown.steps[1].uses, ["Chaos Orb", "Omen of Whittling"]);

    // The guide on its first step: the same instruction and odds.
    let view = app.accept_craft();
    let step = guiding(&view).step.as_ref().expect("the current step");
    assert_eq!(step.step.instruction, shown.steps[0].instruction);
    assert_eq!(step.step.odds, shown.steps[0].odds);
    assert_eq!(step.try_number, 1);

    // Chance needs no network and has no setting.
    let settings = serde_json::to_string(&app.get_app_settings()).unwrap();
    assert!(!settings.to_lowercase().contains("chance"), "{settings}");
    app.shutdown();
}

fn targets(list: &[(&str, u32)]) -> Vec<Target> {
    list.iter()
        .map(|(id, floor)| Target::new(*id, Some(*floor)))
        .collect()
}

/// An app with `text` grabbed and `list` set as the targets, `route`
/// previewed.
fn previewed(
    dir: &std::path::Path,
    text: &str,
    list: &[Target],
    route: &str,
) -> (std::sync::Arc<ch_app::App>, View) {
    let shell = FakeShell::default();
    let app = start(dir, &shell);
    app.grab_text(Some(text));
    app.set_targets(list);
    let view = app.choose_route(route);
    (app, view)
}

/// The engine's plan for `text` and `list`, nothing blocked.
fn plan(text: &str, list: &[Target]) -> ch_app::ch_engine::Plan {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(text).unwrap();
    engine.plan(&item, list, &[]).unwrap()
}

/// `previewed`, the four fluxes blocked for the craft: since 1.0.2 the
/// Chaos reroll fluxes `reroll-fractured-start`'s Cold Resistance into the
/// missing Fire one before it annuls (`ch-engine/tests/limits_flux.rs`).
/// The tests that use it are about the annul-down and the Chaos Orb loop.
fn previewed_without_fluxes(
    dir: &std::path::Path,
    text: &str,
    list: &[Target],
    route: &str,
) -> (std::sync::Arc<ch_app::App>, View) {
    let shell = FakeShell::default();
    let app = start(dir, &shell);
    app.grab_text(Some(text));
    app.set_targets(list);
    app.set_craft_blocked(&lines(&FLUXES));
    let view = app.choose_route(route);
    (app, view)
}

/// `plan`, the four fluxes blocked, as `previewed_without_fluxes`.
fn plan_without_fluxes(text: &str, list: &[Target]) -> ch_app::ch_engine::Plan {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(text).unwrap();
    engine.plan(&item, list, &lines(&FLUXES)).unwrap()
}

/// A count in the copy's form, for a number of 10 or more: whole.
fn whole(x: f64) -> String {
    assert!((10.0..1000.0).contains(&x), "{x}");
    format!("{x:.0}")
}

const REROLL: &str = "chaos-reroll";
const FRACTURE_FIRST: &str = "chaos-reroll-fracture-first";

/// `rare-no-target`'s belt (no fractured modifier) with three prefix
/// targets: both Chaos reroll routes apply.
fn choice() -> (String, Vec<Target>) {
    (
        slots_item("rare-no-target"),
        targets(&[
            ("prefix-increased-flask-mana-recovery-rate", 5),
            ("prefix-to-armour", 4),
            ("prefix-to-maximum-life", 4),
        ]),
    )
}

/// The fractured target's ring on the Chaos reroll (the fixture
/// `craft-reroll-fractured`), with nothing in Settings: the route's chance,
/// its average uses and the Chaos Orb's average tries are on the page, from
/// the engine's numbers; a listed route says its chance is unknown, in
/// words. No Settings field has anything to do with chance.
#[test]
fn chance_is_shown_without_any_setting() {
    let tmp = tempfile::tempdir().unwrap();
    let text = slots_item("reroll-fractured-start");
    let list = targets(&[
        ("prefix-to-maximum-mana", 4),
        ("suffix-to-fire-resistance", 4),
    ]);
    let (app, view) = previewed_without_fluxes(tmp.path(), &text, &list, REROLL);
    let settings = serde_json::to_string(&app.get_app_settings()).unwrap();
    assert!(!settings.to_lowercase().contains("chance"), "{settings}");

    let plan = plan_without_fluxes(&text, &list);
    let planned = plan.routes.iter().find(|r| r.blueprint == REROLL).unwrap();
    assert!(planned.chance.chance.unwrap() > 1.0 - 1e-9);
    let shown = route(&view);
    assert_eq!(shown.chance, "certain");
    // The Chance line says how a route is certain: its Chaos Orb can miss
    // and the miss is retried. The short form stays the select's.
    assert_eq!(shown.chance_words, "always finishes (misses are retried)");
    assert!(
        shown
            .steps
            .iter()
            .any(|s| s.odds.as_deref().is_some_and(|o| o != "certain")),
        "{:?}",
        shown.steps
    );
    assert!(
        shown
            .chance_detail
            .starts_with("That the craft finishes, misses and loops counted ("),
        "{}",
        shown.chance_detail
    );
    assert!(
        shown.chance_detail.contains("weights from Craft of Exile 2 read"),
        "{}",
        shown.chance_detail
    );
    let uses = planned.chance.uses.as_ref().unwrap();
    assert_eq!(
        shown.uses.as_deref(),
        Some(
            format!(
                "On average per attempt: 2 Orb of Annulment, {} Perfect Chaos Orb.",
                whole(uses["perfect-chaos-orb"])
            )
            .as_str()
        )
    );
    // The annulments are certain and taken once: no tries. The Chaos Orb
    // repeats until it lands.
    let ids: Vec<&str> = shown.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["remove-down", "remove-down", "reroll"]);
    assert!(shown.steps[..2].iter().all(|s| s.tries.is_none()));
    let tries = planned.steps[2].tries.unwrap();
    assert_eq!(
        shown.steps[2].tries.as_deref(),
        Some(format!("On average {} tries.", whole(tries)).as_str())
    );
    // The annulments never take the fractured target, and say so.
    for s in &shown.steps[..2] {
        assert!(
            s.instruction
                .ends_with("; +114(105-124) to maximum Mana is fractured and stays"),
            "{}",
            s.instruction
        );
    }
    // The fractured modifier is a target: no notice.
    assert!(planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .fractured
        .is_none());
    // Each option of the select carries its route's short chance.
    let preview = planning(&view).preview.as_ref().unwrap();
    for (choice, r) in preview.routes.iter().zip(&plan.routes) {
        let expected = match r.chance.chance {
            Some(c) if c > 1.0 - 1e-9 => "certain".to_string(),
            Some(c) => format!("~{:.0}%", c * 100.0),
            None => "chance unknown".to_string(),
        };
        assert_eq!(choice.chance, expected, "{}", r.blueprint);
        assert!(!choice.recommended);
    }
    // A listed route's chance is unknown, said in words, and its option
    // says so: the whittled ring's route.
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let listed = app.choose_route(WHITTLE);
    let r = route(&listed);
    assert_eq!(r.chance, "chance unknown");
    assert_eq!(r.chance_words, "chance unknown");
    assert_eq!(
        r.chance_detail,
        "A listed route follows its blueprint's transitions, and the route chance is \
         worked only for a route that picks its next step from the item."
    );
    assert!(r.uses.is_none());
    let option = planning(&listed)
        .preview
        .as_ref()
        .unwrap()
        .routes
        .iter()
        .find(|c| c.blueprint == WHITTLE)
        .unwrap();
    assert_eq!(option.chance, "chance unknown");
    app.shutdown();
}

/// No fractured modifier, both reroll routes offered (the fixture
/// `craft-reroll-choice`): the recommendation names the route with fewer
/// expected currency uses per finished item, by its number, with both
/// routes' numbers and the assumption; the select marks it. The Fracturing
/// Orb's step says its simulator reading.
#[test]
fn two_reroll_routes_show_the_recommendation_and_its_numbers() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = choice();
    let (app, view) = previewed(tmp.path(), &text, &list, REROLL);
    let plan = plan(&text, &list);
    let rec = plan
        .routes
        .iter()
        .find(|r| r.blueprint == REROLL)
        .and_then(|r| r.recommendation.clone())
        .expect("the engine's recommendation");
    assert_eq!(rec.recommended.as_deref(), Some(FRACTURE_FIRST));
    let number = |id: &str| plan.routes.iter().position(|r| r.blueprint == id).unwrap() + 1;
    let per = |id: &str| rec.per_craft[id].unwrap();
    let preview = planning(&view).preview.as_ref().unwrap();
    let shown = preview.recommendation.as_ref().expect("the recommendation");
    assert_eq!(shown.route, Some(number(FRACTURE_FIRST)));
    assert_eq!(
        shown.text,
        format!(
            "Route {}, fracture a target first: on average {} currency uses per finished item, \
             against {} for Route {}, annul down to one modifier. A failed attempt counts as \
             starting again on a like item.",
            number(FRACTURE_FIRST),
            whole(per(FRACTURE_FIRST)),
            whole(per(REROLL)),
            number(REROLL)
        )
    );
    let marked: Vec<&str> = preview
        .routes
        .iter()
        .filter(|c| c.recommended)
        .map(|c| c.blueprint.as_str())
        .collect();
    assert_eq!(marked, [FRACTURE_FIRST]);
    // The same recommendation on the other route, whose Fracturing Orb
    // step carries the note; no other step does.
    let other = app.choose_route(FRACTURE_FIRST);
    let other_preview = planning(&other).preview.as_ref().unwrap();
    assert_eq!(other_preview.recommendation.as_ref(), Some(shown));
    let fracture = route(&other);
    let noted: Vec<&str> = fracture
        .steps
        .iter()
        .filter(|s| s.note.is_some())
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(noted, ["fracture"]);
    assert_eq!(
        fracture.steps[0].note.as_deref(),
        Some(
            "That every class can be fractured is a simulator reading (Craft of Exile 2), not \
             measured in game."
        )
    );
    // The annul-down route's own steps carry no note.
    assert!(route(&view).steps.iter().all(|s| s.note.is_none()));
    app.shutdown();
}

/// The annul-down route of the same belt: the removal that may take a
/// target says, before it is taken, which targets it may take and how
/// likely, and names the route that keeps them; every other step says
/// nothing. The overlay's odds lead with the risk's short form.
#[test]
fn trade_off_is_shown_before_annulling_a_target() {
    let tmp = tempfile::tempdir().unwrap();
    let (text, list) = choice();
    let (app, view) = previewed(tmp.path(), &text, &list, REROLL);
    let plan = plan(&text, &list);
    let planned = plan.routes.iter().find(|r| r.blueprint == REROLL).unwrap();
    let keeper = plan
        .routes
        .iter()
        .position(|r| r.blueprint == FRACTURE_FIRST)
        .unwrap()
        + 1;
    let shown = route(&view);
    let mut risky = 0;
    for (line, step) in shown.steps.iter().zip(&planned.steps) {
        match &step.risk {
            Some(risk) => {
                risky += 1;
                assert_eq!(risk.targets, ["prefix-increased-flask-mana-recovery-rate"]);
                assert_eq!(
                    line.risk.as_deref(),
                    Some(
                        format!(
                            "Takes a target 1 in {}: #% increased Flask Mana Recovery rate. \
                             Route {keeper} keeps them.",
                            risk.of
                        )
                        .as_str()
                    ),
                    "{}",
                    line.id
                );
            }
            None => assert!(line.risk.is_none(), "{}", line.id),
        }
    }
    assert_eq!(risky, 1);
    // The route that keeps them has no such step.
    let kept = app.choose_route(FRACTURE_FIRST);
    assert!(route(&kept).steps.iter().all(|s| s.risk.is_none()));

    // The overlay: the risk's short form before the odds, the tries after
    // the percent; without either, the odds as they are.
    let line = shown
        .steps
        .iter()
        .find(|s| s.risk.is_some())
        .unwrap()
        .clone();
    let odds = ch_app::craft::overlay_odds(&line).unwrap();
    assert!(odds.starts_with("takes a target 1 in 2; ~50%"), "{odds}");
    let mut plain = line.clone();
    plain.risk = None;
    plain.tries = None;
    assert_eq!(ch_app::craft::overlay_odds(&plain), plain.odds);
    let mut repeated = plain.clone();
    repeated.odds = Some("~12% (8000 of 69500 weight)".to_string());
    repeated.tries = Some("On average 8.3 tries.".to_string());
    assert_eq!(
        ch_app::craft::overlay_odds(&repeated).as_deref(),
        Some("~12%, on average 8.3 tries (8000 of 69500 weight)")
    );
    app.shutdown();
}

/// The ring whose annulment may take or leave the lower Mana Regeneration
/// Rate (the fixture `craft-reroll-split`): the removal is the last step of
/// the list, and under it each outcome with its share, in words and
/// numbers, and its own steps numbered on from the split; the swap inside
/// one says how often it is reached.
#[test]
fn split_removal_shows_each_outcome_with_its_share() {
    let tmp = tempfile::tempdir().unwrap();
    let text = slots_item("reroll-safe-swap");
    let list = targets(&[
        ("prefix-to-maximum-mana", 4),
        ("suffix-increased-mana-regeneration-rate", 2),
    ]);
    let (app, view) = previewed(tmp.path(), &text, &list, REROLL);
    let plan = plan(&text, &list);
    let planned = plan.routes.iter().find(|r| r.blueprint == REROLL).unwrap();
    let split = &planned.steps[0];
    let shares: Vec<f64> = split.outcomes.iter().map(|o| o.share).collect();
    assert_eq!(shares, [0.5, 0.5]);

    let shown = route(&view);
    assert_eq!(shown.steps.len(), 1, "the split ends the list");
    let outcomes = &shown.steps[0].outcomes;
    let texts: Vec<&str> = outcomes.iter().map(|o| o.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "If 24(20-29)% increased Mana Regeneration Rate goes (1 in 2, ~50%):",
            "If 24(20-29)% increased Mana Regeneration Rate stays (1 in 2, ~50%):",
        ]
    );
    // Each outcome's steps are numbered on from the split.
    for o in outcomes {
        assert!(o.rejected.is_none());
        assert_eq!(o.steps[0].number, 2, "{}", o.text);
    }
    let swap = &outcomes[0].steps[0];
    assert_eq!(swap.uses, ["Essence of Hysteria"]);
    assert_eq!(swap.reach.as_deref(), Some("Reached on ~50% of attempts."));
    assert!(swap.tries.is_none());
    let reroll = &outcomes[1].steps[0];
    assert_eq!(reroll.id, "reroll");
    assert!(reroll.reach.is_none());
    let tries = split.outcomes[1].steps[0].tries.unwrap();
    assert_eq!(
        reroll.tries.as_deref(),
        Some(format!("On average {} tries.", whole(tries)).as_str())
    );
    // A step that does not split carries no outcome.
    assert!(outcomes
        .iter()
        .flat_map(|o| &o.steps)
        .all(|s| s.outcomes.is_empty()));
    app.shutdown();
}

/// Essence of Hysteria refused while a Mana Regeneration Rate of its family
/// is on the ring (the fixture `craft-swap-refused`): the route's first
/// step says it was taken instead, what blocks the essence, what would make
/// it usable and the simulator label; no other step says so.
#[test]
fn refused_swap_says_why_on_the_step_taken_instead() {
    let tmp = tempfile::tempdir().unwrap();
    let text = conflicts_item("ring-regen-t4");
    let list = targets(&[
        ("prefix-to-maximum-mana", 5),
        ("suffix-to-cold-resistance", 5),
        ("suffix-increased-mana-regeneration-rate", 2),
    ]);
    let (app, view) = previewed(tmp.path(), &text, &list, "fractured-essence-swap");
    let shown = route(&view);
    assert_eq!(
        shown.steps[0].fallback.as_deref(),
        Some(
            "Preserved Collarbone with Omen of Dextral Necromancy instead of Essence of \
             Hysteria: Essence of Hysteria is refused while 35(30-39)% increased Mana \
             Regeneration Rate is on the item: they share a family. Remove that modifier first \
             to use it. The refusal is a simulator reading (Craft of Exile 2), not measured in \
             game."
        )
    );
    assert!(shown.steps[1..].iter().all(|s| s.fallback.is_none()));
    app.shutdown();
}

/// A fractured modifier that is not a target (`reroll-fractured-non-target`'s
/// Accuracy Rating): the notice says which side's slot it holds for good and
/// that the targets still fit; with its own modifier at a better tier as a
/// target, that the target can no longer be added, as a warning. A fractured
/// target makes no notice (above).
#[test]
fn fractured_non_target_notice_says_whether_targets_fit() {
    let tmp = tempfile::tempdir().unwrap();
    let text = slots_item("reroll-fractured-non-target");
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&text));
    let view = app.set_targets(&targets(&[
        ("prefix-to-maximum-mana", 5),
        ("prefix-to-maximum-life", 4),
    ]));
    let notice = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .fractured
        .clone()
        .unwrap();
    assert!(!notice.warning);
    assert_eq!(
        notice.text,
        "+202(168-236) to Accuracy Rating is fractured and not a target: it holds a prefix slot \
         for good. Your targets still fit: 3 of the 3 prefixes."
    );
    let view = app.set_targets(&targets(&[("prefix-to-accuracy-rating", 1)]));
    let notice = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .fractured
        .clone()
        .unwrap();
    assert!(notice.warning);
    assert_eq!(
        notice.text,
        "! +202(168-236) to Accuracy Rating is fractured and not a target: it holds a prefix \
         slot for good, and it shares a family with +# to Accuracy Rating, which can no longer \
         be added."
    );
    app.shutdown();
}

// --- 1.0.2: the short odds and chance, their detail on demand -------------

/// Every step's odds and every route's chance in short, as the pages show
/// them: the reroll ring of a fractured target (the fixture
/// `craft-reroll-fractured`) and the whittled ring's listed route.
fn short_views(dir: &std::path::Path) -> Vec<ch_app::RouteView> {
    let text = slots_item("reroll-fractured-start");
    let list = targets(&[
        ("prefix-to-maximum-mana", 4),
        ("suffix-to-fire-resistance", 4),
    ]);
    let (app, view) = previewed(dir, &text, &list, REROLL);
    let mut out = vec![route(&view).clone()];
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    out.push(route(&app.choose_route(WHITTLE)).clone());
    app.shutdown();
    out
}

/// The odds percent form alone: `~<n>%`, `~<n.n>%`, `under 1%`, `certain`,
/// `no chance`, `odds unknown`.
fn is_percent_or_word(s: &str) -> bool {
    let percent = s
        .strip_prefix('~')
        .and_then(|p| p.strip_suffix('%'))
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'));
    percent || ["under 1%", "certain", "no chance", "odds unknown"].contains(&s)
}

#[test]
fn step_odds_are_the_percent_or_word() {
    let tmp = tempfile::tempdir().unwrap();
    let routes = short_views(tmp.path());
    let mut seen = 0;
    for r in &routes {
        for line in &r.steps {
            let Some(odds) = line.odds.as_deref() else {
                continue;
            };
            seen += 1;
            assert!(is_percent_or_word(odds), "{}: {odds}", line.id);
            assert!(!odds.contains('('), "{}: {odds}", line.id);
        }
    }
    assert!(seen >= 5, "{seen}");
    // The forms themselves, from the engine's odds.
    let known = |h, t| ch_app::ch_data::Odds::known(h, t, "weight");
    assert_eq!(odds_percent(&known(8000, 69500)), "~12%");
    assert_eq!(odds_percent(&known(450, 10000)), "~4.5%");
    assert_eq!(odds_percent(&known(5, 1000)), "under 1%");
    assert_eq!(
        odds_percent(&ch_app::ch_data::Odds::unknown("no weights")),
        "odds unknown"
    );
    // The negative control: the words form is not short.
    assert!(!is_percent_or_word(&odds_words(&known(8000, 69500))));
}

#[test]
fn odds_detail_keeps_the_basis_and_sources() {
    let tmp = tempfile::tempdir().unwrap();
    let routes = short_views(tmp.path());
    for r in &routes {
        for line in &r.steps {
            assert_eq!(line.odds.is_some(), line.odds_detail.is_some(), "{}", line.id);
        }
    }
    // The whittling route's Chaos Orb: the weights and both sources, with
    // their dates, are in the detail; the odds in words are the two joined.
    let whittle = &routes[1];
    let chaos = &whittle.steps[0];
    let detail = chaos.odds_detail.as_deref().unwrap();
    assert!(detail.contains(" weight"), "{detail}");
    assert!(
        detail.contains("pre-1.0 weights from poe2db fetched 20")
            && detail.contains("tier weights from Craft of Exile 2 read 2026-12-17"),
        "{detail}"
    );
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let plan = engine.plan(&item, &ring_targets(), &[]).unwrap();
    let planned = plan.routes.iter().find(|r| r.blueprint == WHITTLE).unwrap();
    assert_eq!(
        odds_words(planned.steps[0].odds.as_ref().unwrap()),
        format!("{} ({detail})", chaos.odds.as_deref().unwrap())
    );
    // An unknown step keeps its reason in the detail.
    let desecrate = &whittle.steps[2];
    assert_eq!(desecrate.odds.as_deref(), Some("odds unknown"));
    assert_eq!(
        format!("odds unknown: {}", desecrate.odds_detail.as_deref().unwrap()),
        odds_words(planned.steps[2].odds.as_ref().unwrap())
    );
}

#[test]
fn route_chance_is_the_short_form() {
    let tmp = tempfile::tempdir().unwrap();
    let text = slots_item("reroll-fractured-start");
    let list = targets(&[
        ("prefix-to-maximum-mana", 4),
        ("suffix-to-fire-resistance", 4),
    ]);
    let (app, view) = previewed(tmp.path(), &text, &list, REROLL);
    let preview = planning(&view).preview.as_ref().unwrap();
    let shown = preview.route.as_ref().unwrap();
    // The route's chance is the route select's.
    let option = preview
        .routes
        .iter()
        .find(|c| c.blueprint == shown.blueprint)
        .unwrap();
    assert_eq!(shown.chance, option.chance);
    for r in short_views(&tmp.path().join("more")) {
        assert!(
            ["certain", "no chance", "chance unknown"].contains(&r.chance.as_str())
                || (r.chance.starts_with('~') && r.chance.ends_with('%')),
            "{}",
            r.chance
        );
        // The detail holds what followed.
        assert!(!r.chance_detail.is_empty());
        assert!(!r.chance_detail.starts_with(&r.chance), "{}", r.chance_detail);
    }
    assert!(shown.chance_detail.contains("misses and loops counted"));
    app.shutdown();
}

#[test]
fn overlay_odds_are_short() {
    let tmp = tempfile::tempdir().unwrap();
    let text = slots_item("reroll-fractured-start");
    let list = targets(&[
        ("prefix-to-maximum-mana", 4),
        ("suffix-to-fire-resistance", 4),
    ]);
    let (app, view) = previewed_without_fluxes(tmp.path(), &text, &list, REROLL);
    // The Chaos Orb repeats: its tries follow the percent, no basis.
    let reroll = route(&view).steps[2].clone();
    let tries = reroll
        .tries
        .as_deref()
        .and_then(|t| t.strip_prefix("On average "))
        .and_then(|t| t.strip_suffix(" tries."))
        .unwrap()
        .to_string();
    let odds = ch_app::craft::overlay_odds(&reroll).unwrap();
    assert_eq!(
        odds,
        format!("{}, on average {tries} tries", reroll.odds.as_deref().unwrap())
    );
    assert!(!odds.contains('('), "{odds}");
    // The guide's overlay row on the first step: the short form.
    let view = app.accept_craft();
    let guide = view.overlay.guide.as_ref().expect("the overlay's guide");
    let row = guide.odds.as_deref().unwrap();
    assert!(is_percent_or_word(row.split(", on average").next().unwrap()), "{row}");
    assert!(!row.contains('('), "{row}");
    app.shutdown();
}
