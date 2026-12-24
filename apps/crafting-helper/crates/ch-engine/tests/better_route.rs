//! A better route while guiding (docs/models/crafting-slots-spec.md, "A
//! better route while guiding"): the remainder, the guide's own blueprint
//! planned from the item as it now is with its start conditions skipped
//! ([`ch_engine::Engine::remainder`]), and the windfall, a target an
//! outcome gained that the step was not aiming at, or a harder one than an
//! aim still missing ([`ch_engine::Engine::windfalls`]). Over the test
//! blueprints and the constructed rings in `tests/items/better-route/` and
//! `tests/items/engine/` (see their READMEs).

mod common;

use ch_engine::ch_blueprint::Goal;
use ch_engine::{
    windfalls_of, Guide, GuideError, OutcomeKind, Rejection, Status, Target, Weighed, Windfall,
    WindfallWhy,
};
use common::{engine, item, observe, start, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";

/// Mana T5 (prefix) and Fire Resistance T5 (suffix): the start.
const RING: &str = "engine/ring-rare-mana-fire.txt";
/// The start plus Life T4.
const RING_LIFE: &str = "engine/ring-rare-life-hit.txt";
/// The start plus Cold Resistance T5.
const RING_COLD: &str = "better-route/ring-mana-fire-cold.txt";
/// The start with Fire Resistance replaced by Cold Resistance: no exalt
/// does that.
const RING_SWAPPED: &str = "engine/ring-rare-fire-swapped.txt";

const SLAM: &str = "test-better-slam";
const SLAM_FILE: &str = "better-route/test-better-slam.toml";
const HARDEST: &str = "test-better-hardest";
const HARDEST_FILE: &str = "better-route/test-better-hardest.toml";
const LISTED: &str = "test-slam";
const LISTED_FILE: &str = "engine/test-slam.toml";
const FRACTURE_FIRST: &str = "chaos-reroll-fracture-first";
const FLUXES: [&str; 4] = [
    "blazing-flux",
    "chilling-flux",
    "crackling-flux",
    "void-flux",
];

/// Fire Resistance (on the item) and Life, both at T5.
fn ring_targets() -> Vec<Target> {
    targets(&[(LIFE, Some(5)), (FIRE, Some(5))])
}

/// Fire Resistance (on the item), Life and Cold Resistance, all at T5. On
/// the Amethyst Ring at item level 76 Cold Resistance has the higher start
/// weight: the harder of the two missing.
fn three_targets() -> Vec<Target> {
    targets(&[(LIFE, Some(5)), (FIRE, Some(5)), (COLD, Some(5))])
}

fn ids(list: &[Windfall]) -> Vec<&str> {
    list.iter().map(|w| w.mod_id.as_str()).collect()
}

fn weighed(mod_id: &str, weight: Option<f64>) -> Weighed {
    Weighed {
        mod_id: mod_id.to_string(),
        weight,
        sources: Default::default(),
    }
}

/// Baseline, then the positive control: at a guide's start, on the item it
/// started on, the remainder is the route the plan gives.
#[test]
fn remainder_at_the_start_equals_the_planned_route_baseline() {
    let engine = engine(&[SLAM_FILE]);
    let ring = item(RING);
    let plan = engine.plan(&ring, &three_targets(), &[]).unwrap();
    let planned = plan.routes.iter().find(|r| r.blueprint == SLAM).unwrap();
    let started = engine.start(SLAM, &ring, &three_targets(), &[]).unwrap();
    assert!(planned.chance.chance.is_some(), "{:?}", planned.chance);
    assert_eq!(started.route.chance, planned.chance);

    let rest = engine.remainder(&started.guide, &ring).unwrap();
    assert_eq!(rest.chance, planned.chance);
    assert_eq!(rest.chance.uses, planned.chance.uses);
    assert_eq!(rest.steps, planned.steps);
    assert_eq!(rest.start, planned.start);
}

#[test]
fn remainder_ignores_the_start_conditions() {
    let engine = engine(&[SLAM_FILE]);
    let ring = item(RING);
    let (mut guide, _) = start(&engine, SLAM, &ring, &three_targets(), &[]);
    let after = item(RING_LIFE);
    let out = observe(&engine, &mut guide, &ring, &after);
    assert_eq!(out.result, OutcomeKind::Hit);

    // Three modifiers now: the blueprint's own start no longer holds.
    let plan = engine.plan(&after, &three_targets(), &[]).unwrap();
    let rejected = plan.rejected.iter().find(|r| r.blueprint == SLAM).unwrap();
    assert!(
        matches!(&rejected.reason, Rejection::NoStartFits { .. }),
        "{:?}",
        rejected.reason
    );

    // The rest of the route from here is still worked out.
    let rest = engine.remainder(&guide, &after).unwrap();
    assert!(
        rest.chance.chance.is_some_and(|c| c > 0.0),
        "{:?}",
        rest.chance
    );
    assert!(rest.chance.uses.is_some());
    assert_eq!(rest.steps[0].id, "slam");
    assert_eq!(rest.steps[0].targets, [COLD]);

    // A check about the item stays: another class's item is not planned.
    let boots = item("fracture/boots-four.txt");
    let boot_targets = targets(&[("prefix-increased-movement-speed", Some(2))]);
    let mut other = guide.clone();
    other.targets = boot_targets;
    match engine.remainder(&other, &boots) {
        Err(GuideError::Rejected {
            rejection: Rejection::ClassNotCovered { .. },
        }) => {}
        other => panic!("expected the class refused, got {other:?}"),
    }

    // The shipped case: after its fracture, chaos-reroll-fracture-first no
    // longer meets its own start, and its remainder is the annul-down and
    // the Chaos Orb loop from the fractured ring (a fractured Mana target,
    // Life and Fire Resistance missing; the fluxes blocked, as
    // `tests/route_chance.rs` plans it).
    let shipped = common::shipped();
    let ring = item("slots/reroll-fractured-start.txt");
    let list = targets(&[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4))]);
    let blocked: Vec<String> = FLUXES.iter().map(|f| f.to_string()).collect();
    let plan = shipped.plan(&ring, &list, &blocked).unwrap();
    let rejected = plan
        .rejected
        .iter()
        .find(|r| r.blueprint == FRACTURE_FIRST)
        .unwrap();
    assert!(
        matches!(&rejected.reason, Rejection::NoStartFits { .. }),
        "{:?}",
        rejected.reason
    );
    let guide = Guide {
        blueprint: FRACTURE_FIRST.to_string(),
        targets: list,
        blocked,
        step: "fracture".to_string(),
        tries: 1,
        bindings: Default::default(),
        status: Status::Active,
        marks: false,
        last_resort: false,
        catalysing: None,
    };
    let rest = shipped.remainder(&guide, &ring).unwrap();
    assert!(!rest.steps.is_empty());
    assert!(rest.steps.iter().all(|s| s.goal != Goal::Fracture));
    // Past its fracture the route is the chaos reroll: the same steps and
    // the same chance (unknown here for the reroll's own reason, its last
    // reveal) as the plan gives `chaos-reroll` on this ring.
    let reroll = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "chaos-reroll")
        .unwrap();
    let step_ids = |steps: &[ch_engine::StepView]| -> Vec<String> {
        steps.iter().map(|s| s.id.clone()).collect()
    };
    assert_eq!(step_ids(&rest.steps), step_ids(&reroll.steps));
    assert_eq!(rest.chance, reroll.chance);
}

#[test]
fn a_listed_routes_remainder_has_no_chance() {
    let engine = engine(&[LISTED_FILE]);
    let ring = item(RING);
    let (guide, _) = start(&engine, LISTED, &ring, &ring_targets(), &[]);
    let rest = engine.remainder(&guide, &ring).unwrap();
    assert_eq!(rest.chance.chance, None);
    assert_eq!(rest.chance.uses, None);
    let reason = &rest.chance.unknown.as_ref().unwrap().reason;
    assert!(
        reason.contains("a listed route follows its blueprint's transitions"),
        "{reason}"
    );
}

/// Baseline, then the target: a step that aimed at one target and gained
/// it is an ordinary hit.
#[test]
fn the_aimed_gain_is_no_windfall_baseline() {
    let engine = engine(&[LISTED_FILE]);
    let before = item(RING);
    let (mut guide, step) = start(&engine, LISTED, &before, &ring_targets(), &[]);
    assert_eq!(step.targets, [LIFE]);
    let after = item(RING_LIFE);
    let out = observe(&engine, &mut guide, &before, &after);
    assert_eq!(out.result, OutcomeKind::Hit);
    let gained: Vec<&str> = out.gained.iter().map(|w| w.mod_id.as_str()).collect();
    assert_eq!(gained, [LIFE]);

    let found = engine
        .windfalls(&guide, &step.targets, &out, &after)
        .unwrap();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_unaimed_gain_is_a_windfall() {
    let engine = engine(&[HARDEST_FILE]);
    let before = item(RING);
    let (guide, step) = start(&engine, HARDEST, &before, &three_targets(), &[]);
    // Bound to the hardest missing target: Cold Resistance alone.
    assert_eq!(step.targets, [COLD]);

    // The exalt landed Life instead: a miss that gained a target.
    let after = item(RING_LIFE);
    let mut g = guide.clone();
    let out = observe(&engine, &mut g, &before, &after);
    assert_eq!(out.result, OutcomeKind::Miss);
    let found = engine.windfalls(&g, &step.targets, &out, &after).unwrap();
    assert_eq!(ids(&found), [LIFE]);
    assert_eq!(found[0].why, WindfallWhy::Unaimed);
    assert!(found[0].weight.is_some());

    // Control: the aimed target landing is no windfall.
    let after = item(RING_COLD);
    let mut g = guide.clone();
    let out = observe(&engine, &mut g, &before, &after);
    assert_eq!(out.result, OutcomeKind::Hit);
    assert!(engine
        .windfalls(&g, &step.targets, &out, &after)
        .unwrap()
        .is_empty());

    // An unexpected change raises none, whatever it gained.
    let after = item(RING_SWAPPED);
    let mut g = guide.clone();
    let out = observe(&engine, &mut g, &before, &after);
    assert_eq!(out.result, OutcomeKind::Unexpected);
    assert!(!out.gained.is_empty());
    assert!(engine
        .windfalls(&g, &step.targets, &out, &after)
        .unwrap()
        .is_empty());
}

#[test]
fn a_harder_gain_than_an_aim_still_missing_is_a_windfall() {
    let engine = engine(&[SLAM_FILE]);
    let before = item(RING);
    let (guide, step) = start(&engine, SLAM, &before, &three_targets(), &[]);
    // Any missing target: Life and Cold Resistance.
    assert_eq!(step.targets, [LIFE, COLD]);

    // Cold Resistance landed and Life, the easier, is still missing.
    let after = item(RING_COLD);
    let mut g = guide.clone();
    let out = observe(&engine, &mut g, &before, &after);
    assert_eq!(out.result, OutcomeKind::Hit);
    let found = engine.windfalls(&g, &step.targets, &out, &after).unwrap();
    assert_eq!(ids(&found), [COLD]);
    let cold = found[0].weight.unwrap();
    match &found[0].why {
        WindfallWhy::Harder { than, than_weight, .. } => {
            assert_eq!(than, LIFE);
            assert!(*than_weight < cold, "{than_weight} vs {cold}");
        }
        other => panic!("expected harder, got {other:?}"),
    }

    // Control: Life landed and Cold Resistance, the harder, is missing.
    let after = item(RING_LIFE);
    let mut g = guide.clone();
    let out = observe(&engine, &mut g, &before, &after);
    assert_eq!(out.result, OutcomeKind::Hit);
    assert!(engine
        .windfalls(&g, &step.targets, &out, &after)
        .unwrap()
        .is_empty());
}

#[test]
fn a_default_weight_is_never_harder() {
    let aims = vec![LIFE.to_string(), COLD.to_string()];
    // Control: both weights known, the gained one higher.
    let found = windfalls_of(
        &[weighed(COLD, Some(22.0))],
        &aims,
        &[weighed(LIFE, Some(14.0))],
    );
    assert_eq!(ids(&found), [COLD]);

    // The gained target's weight is a default: not harder.
    let found = windfalls_of(&[weighed(COLD, None)], &aims, &[weighed(LIFE, Some(14.0))]);
    assert!(found.is_empty(), "{found:?}");

    // The missing aim's weight is a default: nothing to be harder than.
    let found = windfalls_of(&[weighed(COLD, Some(22.0))], &aims, &[weighed(LIFE, None)]);
    assert!(found.is_empty(), "{found:?}");

    // Outside the aims, the weight does not matter.
    let found = windfalls_of(&[weighed(FIRE, None)], &aims, &[weighed(LIFE, None)]);
    assert_eq!(ids(&found), [FIRE]);
    assert_eq!(found[0].why, WindfallWhy::Unaimed);

    // One aim, gained: no windfall even with a weight.
    let found = windfalls_of(&[weighed(COLD, Some(22.0))], &[COLD.to_string()], &[]);
    assert!(found.is_empty(), "{found:?}");
}
