//! The side-only recovery loop (docs/models/crafting-slots-spec.md, "The
//! side-only recovery loop"): on a state-ordered route over a full item, an
//! essence swap whose removal takes a target is followed by the route
//! chance. The route annuls that side only (Omen of Sinistral or Dextral
//! Annulment where the other side holds a target, a plain annulment
//! otherwise; Omen of Light for a desecrated modifier) and adds the lost
//! target again, and the chance and the expected uses count that loop.
//! State order never desecrates a full side: it frees the slot first with
//! the side's annulment, whose miss the chain already follows.
//!
//! Baselines first (today's behaviour that must not move), then the
//! targets. Items: `tests/items/side-recovery/` and
//! `tests/items/essence-swap/` (see their READMEs).

mod common;

use ch_engine::{Engine, Odds, Plan, Route, StepMiss, StepView, Target};
use common::{crate_dir, engine, item, targets};

const SWAP: &str = "fractured-essence-swap";
const DOUBLE_SLAM: &str = "essence-desecrate-double-slam";

const MANA: &str = "prefix-to-maximum-mana";
const FIRE: &str = "suffix-to-fire-resistance";
/// Essence of Hysteria's modifier on rings, at T2.
const MANA_REGEN: &str = "suffix-increased-mana-regeneration-rate";
/// A ring desecrated suffix (level 65).
const COLD_CHAOS: &str = "desecrated-suffix-to-cold-and-chaos-resistances";
/// Essence of Hysteria's modifier on quivers, at T2.
const BOW: &str = "prefix-increased-damage-with-bow-skills";
const FAR_PROJECTILES: &str =
    "desecrated-prefix-projectiles-deal-increased-damage-with-hits-against-enemies-further-than-m";
const ATTACK_SPEED: &str = "suffix-increased-attack-speed";

const T_COLD: &str = "prefix-adds-to-cold-damage";
const T_PHYS: &str = "prefix-adds-to-physical-damage";
const T_PEN: &str = "desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance";

const RING_SWAP: &str = "essence-swap/ring-swap.txt";
const RING_GOES: &str = "essence-swap/ring-swap-goes.txt";
const QUIVER: &str = "essence-swap/quiver-swap.txt";
const SIDE_RECOVERY: &str = "side-recovery/ring-side-recovery.txt";
const FREE_SUFFIX: &str = "side-recovery/ring-free-suffix.txt";
const TALISMAN: &str = "side-recovery/talisman-owner.txt";

/// One shipped blueprint alone, read from the shipped folder.
fn shipped_one(id: &str) -> Engine {
    let path = crate_dir()
        .join("..")
        .join("..")
        .join("blueprints")
        .join(format!("{id}.toml"));
    Engine::load(&[path]).unwrap_or_else(|errors| {
        let lines: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        panic!("{id} does not load:\n{}", lines.join("\n"))
    })
}

fn planned(engine: &Engine, file: &str, list: &[Target]) -> Plan {
    engine
        .plan(&item(file), list, &[])
        .unwrap_or_else(|e| panic!("{file} is refused: {e}"))
}

fn route_of<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

fn ids(route: &Route) -> Vec<&str> {
    route.steps.iter().map(|s| s.id.as_str()).collect()
}

fn omens(step: &StepView) -> Vec<&str> {
    step.action
        .as_ref()
        .map_or_else(Vec::new, |a| a.omens.iter().map(String::as_str).collect())
}

fn uses(route: &Route, id: &str) -> f64 {
    route
        .chance
        .uses
        .as_ref()
        .unwrap_or_else(|| panic!("no uses: {:?}", route.chance))
        .get(id)
        .copied()
        .unwrap_or(0.0)
}

fn chance(route: &Route) -> f64 {
    route
        .chance
        .chance
        .unwrap_or_else(|| panic!("the chance is unknown: {:?}", route.chance))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The ring of `ring-swap.txt`'s targets: Mana T5 (a prefix), Hysteria's
/// Mana Regeneration Rate T2 and a desecrated suffix.
fn ring_targets() -> Vec<Target> {
    targets(&[(MANA, Some(5)), (MANA_REGEN, Some(2)), (COLD_CHAOS, None)])
}

/// The side-recovery ring's targets: the fractured Fire Resistance T5,
/// Hysteria's Mana Regeneration Rate T2, the revealed desecrated Cold and
/// Chaos Resistances, and with `mana` the prefix Mana T5 (so the recovery
/// annulment protects it with Omen of Dextral Annulment).
fn side_targets(mana: bool) -> Vec<Target> {
    let mut list = vec![(FIRE, Some(5)), (MANA_REGEN, Some(2)), (COLD_CHAOS, None)];
    if mana {
        list.insert(0, (MANA, Some(5)));
    }
    targets(&list)
}

/// No step's removal of `route` (its risk, or its swap's removes) may take
/// the fractured target `fractured`.
fn no_fractured_at_risk(route: &Route, fractured: &str) {
    for s in &route.steps {
        if let Some(swap) = &s.swap {
            assert!(
                swap.removes.iter().all(|m| m.target.as_deref() != Some(fractured)),
                "{}: {swap:?}",
                s.id
            );
            assert!(!swap.fractured.is_empty(), "{}: {swap:?}", s.id);
        }
        if let Some(risk) = &s.risk {
            assert!(!risk.targets.iter().any(|t| t == fractured), "{}: {risk:?}", s.id);
        }
    }
}

// --- Baselines -----------------------------------------------------------------

#[test]
fn a_certain_essence_swap_keeps_its_route_chance_baseline() {
    // The ring of `ring-swap.txt`: the swap may take only the unrevealed
    // suffix or Dexterity, neither a target, so its add is certain. Its
    // chance and uses are pinned at today's values.
    let plan = planned(&shipped_one(SWAP), RING_SWAP, &ring_targets());
    let route = route_of(&plan, SWAP);
    assert_eq!(route.steps[0].id, "essence");
    assert_eq!(route.steps[0].miss, Some(StepMiss::None));
    assert!(route.steps[0].risk.is_none());
    let c = chance(route);
    assert!(close(c, BASELINE_SWAP_CHANCE), "chance {c}");
    for (id, n) in BASELINE_SWAP_USES {
        let got = uses(route, id);
        assert!(close(got, *n), "{id}: {got} (pinned {n})");
    }
}

#[test]
fn a_wrong_reveal_is_lit_off_and_rolled_again_baseline() {
    // The quiver of `quiver-swap.txt`: the certain swap, then the reveal of
    // the unrevealed prefix, and a wrong reveal is lit off with Omen of
    // Light and the bone used again. Its chance and uses are pinned at
    // today's values.
    let list = targets(&[(BOW, Some(2)), (FAR_PROJECTILES, None), (ATTACK_SPEED, Some(2))]);
    let plan = planned(&shipped_one(SWAP), QUIVER, &list);
    let route = route_of(&plan, SWAP);
    assert_eq!(ids(route), ["essence", "reveal-last"]);
    let c = chance(route);
    assert!(close(c, BASELINE_LIGHT_CHANCE), "chance {c}");
    for (id, n) in BASELINE_LIGHT_USES {
        let got = uses(route, id);
        assert!(close(got, *n), "{id}: {got} (pinned {n})");
    }
    assert!(uses(route, "omen-of-light") > 0.0);
}

// --- The order rule and the owner's Talisman (written before the code) ---------

#[test]
fn the_swap_goes_before_the_repeatable_desecration() {
    // A ring whose suffixes have a free slot, so the desecration of the
    // hardest (desecrated) target is a candidate, and the essence swap of
    // the same side is uncertain: with no full side its removal may take
    // either side, the prefix Mana target among them.
    let list = targets(&[
        (MANA, Some(5)),
        (FIRE, Some(5)),
        (MANA_REGEN, Some(2)),
        (COLD_CHAOS, None),
    ]);
    let plan = planned(
        &engine(&["rules/test-swap-then-desecrate.toml"]),
        FREE_SUFFIX,
        &list,
    );
    let route = route_of(&plan, "test-swap-then-desecrate");
    // The certain removal of Dexterity comes first (the spec's "Certain
    // removals first"); then both the swap and the desecration of the
    // suffix side are candidates, and the swap is taken.
    let essence = ids(route)
        .iter()
        .position(|s| *s == "essence")
        .unwrap_or_else(|| panic!("no essence step: {:?}", ids(route)));
    let swap = &route.steps[essence];
    assert_eq!(swap.target.as_deref(), Some(MANA_REGEN));
    assert_eq!(swap.miss, Some(StepMiss::TargetLost), "{swap:?}");
    let desecrate = ids(route)
        .iter()
        .position(|s| *s == "desecrate")
        .unwrap_or_else(|| panic!("no desecration: {:?}", ids(route)));
    assert!(essence < desecrate, "{:?}", ids(route));
}

/// The owner's Alpha Talisman: "Freezing" (cold adds T6) fractured,
/// "Mercenary's" a desecrated non-target, "Gleaming" (physical adds T5) and
/// three suffixes.
fn talisman_desecration_targets() -> Vec<Target> {
    targets(&[(T_COLD, Some(6)), (T_PHYS, Some(5)), (T_PEN, None)])
}

#[test]
fn the_owners_talisman_rolls_the_desecration_last() {
    let plan = planned(
        &shipped_one(DOUBLE_SLAM),
        TALISMAN,
        &talisman_desecration_targets(),
    );
    let route = route_of(&plan, DOUBLE_SLAM);
    // Omen of Light takes Mercenary's, the bone lands on the freed prefix
    // slot with Omen of Sinistral Necromancy, then the reveal.
    assert_eq!(ids(route), ["light", "desecrate", "reveal"], "{route:?}");
    assert_eq!(omens(&route.steps[0]), ["omen-of-light"]);
    assert!(
        omens(&route.steps[1]).contains(&"omen-of-sinistral-necromancy"),
        "{:?}",
        omens(&route.steps[1])
    );
    chance(route);
    let bone = route.steps[1]
        .action
        .as_ref()
        .map(|a| a.uses.clone())
        .unwrap();
    assert!(uses(route, &bone) > 1.0, "{bone}: {:?}", route.chance.uses);
    no_fractured_at_risk(route, T_COLD);
}

// --- The swap's miss (targets) -------------------------------------------------

#[test]
fn an_essence_swap_miss_is_recovered_on_its_side() {
    // The side-recovery ring: the swap's removal may take the revealed
    // desecrated target or Dexterity, 1 in 2. The miss is followed: the
    // essence's modifier is placed, the side is annulled (Dextral, the Mana
    // prefix a target) and the desecrated target added again.
    let plan = planned(&shipped_one(SWAP), SIDE_RECOVERY, &side_targets(true));
    let route = route_of(&plan, SWAP);
    let essence = &route.steps[0];
    assert_eq!(essence.id, "essence");
    assert_eq!(essence.miss, Some(StepMiss::TargetLost));
    match &essence.odds {
        Some(Odds::Known { hits, total, .. }) => assert_eq!((*hits, *total), (1, 2)),
        other => panic!("{other:?}"),
    }
    let c = chance(route);
    assert!(c > 0.0 && c <= 1.0, "{c}");
    assert!(uses(route, "essence-of-hysteria") > 1.0, "{:?}", route.chance.uses);
    assert!(uses(route, "omen-of-dextral-annulment") > 0.0, "{:?}", route.chance.uses);
    assert!(uses(route, "orb-of-annulment") > 0.0);
    no_fractured_at_risk(route, FIRE);
}

#[test]
fn an_essence_swap_miss_names_its_risk() {
    let plan = planned(&shipped_one(SWAP), SIDE_RECOVERY, &side_targets(false));
    let route = route_of(&plan, SWAP);
    let risk = route.steps[0]
        .risk
        .as_ref()
        .unwrap_or_else(|| panic!("no risk: {:?}", route.steps[0]));
    assert_eq!(risk.targets, [COLD_CHAOS]);
    assert_eq!(risk.of, 2);
    // Without a prefix target the chance is still known.
    chance(route);
}

#[test]
fn a_full_side_desecration_miss_is_recovered() {
    // The side-recovery ring after the swap's miss: the suffix side holds
    // the fractured Fire Resistance, the essence's Mana Regeneration Rate
    // and Dexterity, and the desecrated target is missing. State order
    // never desecrates the full side: it annuls it first, Dextral with the
    // Mana prefix a target, a plain annulment without.
    for (mana, omen) in [(true, Some("omen-of-dextral-annulment")), (false, None)] {
        let plan = planned(&shipped_one(SWAP), RING_GOES, &side_targets(mana));
        let route = route_of(&plan, SWAP);
        let first = &route.steps[0];
        assert_eq!(first.id, "remove", "{:?}", ids(route));
        assert_ne!(first.id, "desecrate-last");
        match omen {
            Some(o) => assert_eq!(omens(first), [o]),
            None => assert!(omens(first).is_empty(), "{:?}", omens(first)),
        }
        chance(route);
        assert!(uses(route, "orb-of-annulment") > 0.0, "{:?}", route.chance.uses);
    }
}

#[test]
fn the_recovery_annulment_names_the_side_omen() {
    // A suffix side recovered: Dextral (the ring, a prefix target kept).
    let plan = planned(&shipped_one(SWAP), RING_GOES, &ring_targets());
    let route = route_of(&plan, SWAP);
    assert_eq!(route.steps[0].id, "remove");
    assert_eq!(omens(&route.steps[0]), ["omen-of-dextral-annulment"]);
    // A prefix side recovered: Sinistral (the quiver, Attack Speed a
    // suffix target kept). The swap's survival names the step if the
    // unrevealed prefix goes.
    let list = targets(&[(BOW, Some(2)), (FAR_PROJECTILES, None), (ATTACK_SPEED, Some(2))]);
    let plan = planned(&shipped_one(SWAP), QUIVER, &list);
    let route = route_of(&plan, SWAP);
    let goes = route.steps[0]
        .swap
        .as_ref()
        .and_then(|s| s.survival.as_ref())
        .and_then(|s| s.goes.as_deref())
        .expect("a step if it goes");
    assert_eq!(goes.id, "remove");
    assert_eq!(omens(goes), ["omen-of-sinistral-annulment"]);
}

#[test]
fn a_lost_target_with_no_step_to_add_it_again_fails() {
    // The negative control: the listed swap blueprint has no step that adds
    // the desecrated target again, so a swap whose removal may take it
    // fails on that outcome (failed, not a loop), and its chance is the
    // hit's alone.
    let plan = planned(
        &engine(&["rules/test-swap-state.toml"]),
        SIDE_RECOVERY,
        &side_targets(false),
    );
    let route = route_of(&plan, "test-swap-state");
    assert_eq!(route.steps[0].id, "essence");
    assert_eq!(route.steps[0].miss, Some(StepMiss::TargetLost));
    let c = chance(route);
    assert!(close(c, 0.5), "{c}: {:?}", route.chance);
    assert!(close(uses(route, "essence-of-hysteria"), 1.0));
}

#[test]
fn the_recovery_loop_counts_in_the_expected_uses() {
    // The swap's miss loops through the annulment and the essence again:
    // over one attempt the essence's expected uses exceed one, and the
    // route's chance is above the hit's alone. The step's own tries are
    // its uses at its stage (until the item gains or loses a target), so
    // one; the loop shows in the route's uses.
    let plan = planned(&shipped_one(SWAP), SIDE_RECOVERY, &side_targets(true));
    let route = route_of(&plan, SWAP);
    let essence = &route.steps[0];
    assert!(essence.tries.is_some(), "{essence:?}");
    assert!(uses(route, "essence-of-hysteria") > 1.0);
    assert!(chance(route) > 0.5);
}

/// Today's chance and uses of the certain swap and the Light loop, pinned
/// (measured on the engine before the side-only recovery, 2026-12-18).
const BASELINE_SWAP_CHANCE: f64 = 1.0;
const BASELINE_SWAP_USES: &[(&str, f64)] = &[
    ("essence-of-hysteria", 1.0),
    ("omen-of-abyssal-echoes", 7.758620689655176),
    ("omen-of-dextral-necromancy", 6.758620689655176),
    ("omen-of-light", 6.758620689655176),
    ("omen-of-the-blackblooded", 6.758620689655176),
    ("orb-of-annulment", 6.758620689655176),
    ("preserved-collarbone", 6.758620689655176),
    ("reveal", 7.758620689655176),
];
const BASELINE_LIGHT_CHANCE: f64 = 1.0;
const BASELINE_LIGHT_USES: &[(&str, f64)] = &[
    ("essence-of-hysteria", 1.0),
    ("omen-of-abyssal-echoes", 1.8),
    ("omen-of-light", 0.8),
    ("omen-of-sinistral-necromancy", 0.8),
    ("orb-of-annulment", 0.8),
    ("preserved-jawbone", 0.8),
    ("reveal", 1.8),
];
