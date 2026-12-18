//! Essence-only targets (1.0.2): a modifier only an essence adds (a Perfect
//! essence's own, `ch-data`'s `essence` section) chosen as a target. The
//! route places it with its essence's swap alone, certain once bound, its
//! risk the swap's removal, which the side-only recovery loop follows
//! (docs/models/crafting-slots-spec.md, "The side-only recovery loop"). A
//! craft holds at most one: an item has one crafted modifier
//! (`one-crafted-one-desecrated`).
//!
//! Baselines first (pinned on the engine before essence-only targets), then
//! the targets. Items: `tests/items/essence-target/`,
//! `tests/items/side-recovery/` and `tests/items/essence-swap/` (see their
//! READMEs).

mod common;

use ch_engine::ch_data::{self, AddOptions, Kind, Odds};
use ch_engine::{Engine, Plan, Refusal, Route, Target};
use common::{crate_dir, item, targets};

const SWAP: &str = "fractured-essence-swap";

const ICE: &str = "essence-prefix-perfect-essence-of-ice";
const FLAMES: &str = "essence-prefix-perfect-essence-of-flames";
const BATTLE: &str = "essence-suffix-perfect-essence-of-battle";

const T_COLD: &str = "prefix-adds-to-cold-damage";
const T_PHYS: &str = "prefix-adds-to-physical-damage";
const T_PEN: &str = "desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance";
const T_WARCRY: &str = "suffix-warcries-empower-additional-attacks";
const T_INT: &str = "suffix-to-intelligence";
const T_MELEE: &str = "suffix-to-level-of-all-melee-skills";

const MANA: &str = "prefix-to-maximum-mana";
const MANA_REGEN: &str = "suffix-increased-mana-regeneration-rate";
const COLD_CHAOS: &str = "desecrated-suffix-to-cold-and-chaos-resistances";

const TALISMAN: &str = "side-recovery/talisman-owner.txt";
const FREE_PREFIX: &str = "essence-target/talisman-free-prefix.txt";
const RING_SWAP: &str = "essence-swap/ring-swap.txt";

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

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

// --- Baselines -----------------------------------------------------------------

/// An exalt's add odds for Gleaming's physical damage at T5 on the owner's
/// Talisman with its prefix slot free, held to the prefixes, as the engine
/// counted them before essence-only targets (2026-12-18): the new section
/// adds nothing to a pool.
const BASELINE_EXALT_PERCENT: f64 = 7.1729299859660065;
const BASELINE_EXALT_WEIGHT: (u64, u64) = (2300, 32065);

#[test]
fn an_exalt_add_odds_are_unchanged_baseline() {
    let odds = ch_data::add_odds(
        &item(FREE_PREFIX),
        T_PHYS,
        5,
        &AddOptions {
            side: Some(Kind::Prefix),
            ..Default::default()
        },
    );
    let percent = odds.percent().unwrap_or_else(|| panic!("unknown: {odds:?}"));
    assert!(close(percent, BASELINE_EXALT_PERCENT), "{percent} {odds:?}");
    let Odds::Known { hits, total, .. } = odds else {
        panic!("{odds:?}")
    };
    assert_eq!((hits, total), BASELINE_EXALT_WEIGHT);
}

/// The `craft-essence-swap` ring shape (Mana T5, Hysteria's Mana
/// Regeneration Rate T2, a desecrated suffix) on `fractured-essence-swap`:
/// its chance and uses as the engine gave them before essence-only targets
/// (2026-12-18; the same numbers `side_recovery.rs` pins for the certain
/// swap).
const BASELINE_HYSTERIA_CHANCE: f64 = 1.0;
const BASELINE_HYSTERIA_USES: &[(&str, f64)] = &[
    ("essence-of-hysteria", 1.0),
    ("omen-of-abyssal-echoes", 7.758620689655176),
    ("omen-of-dextral-necromancy", 6.758620689655176),
    ("omen-of-light", 6.758620689655176),
    ("omen-of-the-blackblooded", 6.758620689655176),
    ("orb-of-annulment", 6.758620689655176),
    ("preserved-collarbone", 6.758620689655176),
    ("reveal", 7.758620689655176),
];

#[test]
fn a_hysteria_swap_route_is_unchanged_baseline() {
    let list = targets(&[(MANA, Some(5)), (MANA_REGEN, Some(2)), (COLD_CHAOS, None)]);
    let plan = planned(&shipped_one(SWAP), RING_SWAP, &list);
    let route = route_of(&plan, SWAP);
    assert_eq!(route.steps[0].id, "essence");
    let chance = route.chance.chance.expect("a known chance");
    assert!(close(chance, BASELINE_HYSTERIA_CHANCE), "{chance}");
    let got = route.chance.uses.as_ref().unwrap();
    let want: std::collections::BTreeMap<String, f64> = BASELINE_HYSTERIA_USES
        .iter()
        .map(|(k, v)| (k.to_string(), *v))
        .collect();
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (id, n) in &want {
        assert!(close(got[id], *n), "{id}: {} against {n}", got[id]);
    }
}

/// The owner's Talisman's targets: the fractured Cold Damage, Perfect
/// Essence of Ice's modifier, a desecrated prefix and the three suffixes.
fn owner_targets() -> Vec<Target> {
    targets(&[
        (T_COLD, Some(6)),
        (ICE, None),
        (T_PEN, None),
        (T_WARCRY, Some(1)),
        (T_INT, Some(1)),
        (T_MELEE, Some(2)),
    ])
}

/// The owner's Talisman after the essence's ordinary take (Gleaming went):
/// Freezing fractured, Mercenary's revealed desecrated, Ice's modifier
/// crafted. Its route as the engine gives it before the desecrated take is
/// followed (2026-12-18; the replan's scratch probe measured the same).
const ORDINARY_TAKE: &str = "essence-target/talisman-ordinary-take.txt";
const BASELINE_ORDINARY_CHANCE: f64 = 1.0;
const BASELINE_ORDINARY_USES: &[(&str, f64)] = &[
    ("omen-of-abyssal-echoes", 64.0 / 15.0),
    ("omen-of-light", 64.0 / 15.0),
    ("omen-of-sinistral-necromancy", 64.0 / 15.0),
    ("omen-of-the-blackblooded", 64.0 / 15.0),
    ("orb-of-annulment", 64.0 / 15.0),
    ("preserved-jawbone", 64.0 / 15.0),
    ("reveal", 64.0 / 15.0),
];

/// The owner's Talisman after the essence's take of Mercenary's: Freezing
/// fractured, Ice's modifier crafted, Gleaming; the prefix side full again.
/// The route annuls a prefix with Omen of Sinistral Annulment; when that
/// takes Ice's modifier no step adds it back, and the attempt ends.
const DESECRATED_TAKE: &str = "essence-target/talisman-desecrated-take.txt";
const BASELINE_DESECRATED_CHANCE: f64 = 0.5;
const BASELINE_DESECRATED_USES: &[(&str, f64)] = &[
    ("omen-of-abyssal-echoes", 32.0 / 15.0),
    ("omen-of-light", 49.0 / 30.0),
    ("omen-of-sinistral-annulment", 1.5),
    ("omen-of-sinistral-necromancy", 32.0 / 15.0),
    ("omen-of-the-blackblooded", 32.0 / 15.0),
    ("orb-of-annulment", 47.0 / 15.0),
    ("preserved-jawbone", 32.0 / 15.0),
    ("reveal", 32.0 / 15.0),
];

/// The route `fractured-essence-swap` gives `file` with the owner's targets.
fn owner_route(file: &str) -> Route {
    let plan = planned(&shipped_one(SWAP), file, &owner_targets());
    route_of(&plan, SWAP).clone()
}

fn assert_uses(route: &Route, want: &[(&str, f64)]) {
    let got = route.chance.uses.as_ref().unwrap_or_else(|| panic!("{:?}", route.chance));
    let ids: Vec<&str> = got.keys().map(String::as_str).collect();
    let want_ids: Vec<&str> = want.iter().map(|(k, _)| *k).collect();
    assert_eq!(ids, want_ids, "{got:?}");
    for (id, n) in want {
        assert!(close(got[*id], *n), "{id}: {} against {n}", got[*id]);
    }
}

#[test]
fn the_talisman_after_the_ordinary_take_baseline() {
    let route = owner_route(ORDINARY_TAKE);
    let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["light-last", "desecrate-last", "reveal-last"], "{ids:?}");
    let chance = route.chance.chance.unwrap_or_else(|| panic!("{:?}", route.chance));
    assert!(close(chance, BASELINE_ORDINARY_CHANCE), "{chance}");
    assert_uses(&route, BASELINE_ORDINARY_USES);
}

#[test]
fn the_talisman_after_the_desecrated_take_baseline() {
    let route = owner_route(DESECRATED_TAKE);
    let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids[0], "remove", "{ids:?}");
    let action = route.steps[0].action.as_ref().unwrap();
    assert!(action.omens.iter().any(|o| o == "omen-of-sinistral-annulment"), "{action:?}");
    let chance = route.chance.chance.unwrap_or_else(|| panic!("{:?}", route.chance));
    assert!(close(chance, BASELINE_DESECRATED_CHANCE), "{chance}");
    assert_uses(&route, BASELINE_DESECRATED_USES);
}

// --- Targets ---------------------------------------------------------------------

/// The owner's Talisman's targets with Perfect Essence of Ice's modifier in
/// place of the desecrated one: the fractured Cold Damage, Ice's modifier
/// and the three suffixes.
fn ice_targets() -> Vec<Target> {
    targets(&[
        (T_COLD, Some(6)),
        (ICE, None),
        (T_WARCRY, None),
        (T_INT, None),
        (T_MELEE, None),
    ])
}

/// The owner's Talisman with nothing fractured (Freezing made ordinary).
fn unfractured_talisman() -> ch_engine::ch_item::Item {
    let text = common::item_text(TALISMAN)
        .replace("{ Fractured Prefix Modifier \"Freezing\"", "{ Prefix Modifier \"Freezing\"")
        .replace(" Cold Damage (fractured)", " Cold Damage");
    common::parse(&text)
}

#[test]
fn an_essence_only_target_is_added_by_its_essence() {
    let plan = planned(&shipped_one(SWAP), TALISMAN, &ice_targets());
    let route = route_of(&plan, SWAP);
    let essence = &route.steps[0];
    assert_eq!(essence.id, "essence");
    let action = essence.action.as_ref().expect("a chosen action");
    assert_eq!(action.uses, "perfect-essence-of-ice");
    // Certain: its removal may take only Mercenary's or Gleaming, neither a
    // target, and the fractured Freezing never.
    assert_eq!(
        essence.odds.as_ref().and_then(Odds::percent),
        Some(100.0),
        "{:?}",
        essence.odds
    );
    let Some(Odds::Known { basis, .. }) = &essence.odds else {
        panic!("{:?}", essence.odds)
    };
    assert!(basis.contains("the only way it is added"), "{basis}");
    assert!(basis.contains("one-crafted-one-desecrated"), "{basis}");
    let swap = essence.swap.as_ref().expect("the swap's removal");
    assert!(swap.removes.iter().all(|m| m.target.is_none()), "{swap:?}");
    assert!(close(route.chance.chance.expect("a known chance"), 1.0));
    assert!(close(uses(route, "perfect-essence-of-ice"), 1.0));
    // The control: the same item and targets with Ice's modifier left out
    // need no essence, and no route names Perfect Essence of Ice.
    let without: Vec<Target> = ice_targets().into_iter().filter(|t| t.mod_id != ICE).collect();
    let plan = planned(&shipped_one(SWAP), TALISMAN, &without);
    assert!(plan
        .routes
        .iter()
        .all(|r| r.steps.iter().all(|s| s.action.as_ref().is_none_or(|a| a.uses != "perfect-essence-of-ice"))));
}

#[test]
fn an_essence_only_target_floor_is_its_one_tier() {
    let engine = shipped_one(SWAP);
    for (floor, flexible) in [(None, false), (Some(1), false), (Some(3), false), (None, true)] {
        let mut t = Target::new(ICE, floor);
        t.flexible = flexible;
        let list = vec![Target::new(T_COLD, Some(6)), t];
        let plan = planned(&engine, TALISMAN, &list);
        let info = plan.targets.iter().find(|i| i.mod_id == ICE).unwrap();
        assert_eq!((info.floor, info.best_tier, info.flexible), (1, 1, false), "{floor:?} {flexible}");
        assert_eq!(info.section, ch_data::Section::Essence);
    }
    // Below its essence's level it is not valid at all.
    let low = common::item_text(TALISMAN).replace("Item Level: 80", "Item Level: 70");
    let refused = engine
        .plan(&common::parse(&low), &[Target::new(ICE, None)], &[])
        .unwrap_err();
    assert!(matches!(refused, Refusal::TargetNotValid { ref mod_id, .. } if mod_id == ICE), "{refused:?}");
}

#[test]
fn two_essence_only_targets_are_refused() {
    let engine = shipped_one(SWAP);
    let refused = engine
        .plan(&item(TALISMAN), &targets(&[(ICE, None), (BATTLE, None)]), &[])
        .unwrap_err();
    let Refusal::TargetNotValid { mod_id, why } = &refused else {
        panic!("{refused:?}")
    };
    assert_eq!(mod_id, BATTLE);
    assert!(why.contains("one-crafted-one-desecrated"), "{why}");
    assert!(why.contains(ICE), "{why}");
    // The controls: one essence-only target is planned, and two that also
    // share a family are refused by the same rule, which is checked first.
    assert!(engine.plan(&item(TALISMAN), &targets(&[(BATTLE, None)]), &[]).is_ok());
    let family = engine
        .plan(&item(TALISMAN), &targets(&[(T_COLD, Some(6)), (ICE, None), (FLAMES, None)]), &[])
        .unwrap_err();
    let Refusal::TargetNotValid { why, .. } = &family else {
        panic!("{family:?}")
    };
    assert!(why.contains("one-crafted-one-desecrated"), "{why}");
}

#[test]
fn an_essence_only_target_is_placed_by_no_other_step() {
    // Every shipped blueprint on the Talisman with a free prefix and Ice's
    // modifier missing: only the essence step may name it, and a route with
    // no essence for it is rejected, never given a chance.
    let engine = Engine::shipped().unwrap();
    let list = targets(&[(T_COLD, Some(6)), (ICE, None)]);
    let plan = planned(&engine, FREE_PREFIX, &list);
    for r in &plan.routes {
        for s in &r.steps {
            let names_ice = s.action.as_ref().is_some_and(|a| a.uses == "perfect-essence-of-ice");
            let aims_ice = s.target.as_deref() == Some(ICE) || s.targets.iter().any(|t| t == ICE);
            assert!(
                !aims_ice || names_ice,
                "{} {}: a step other than Ice's essence aims at it: {s:?}",
                r.blueprint,
                s.id
            );
        }
    }
    let rejected: Vec<&str> = plan.rejected.iter().map(|r| r.blueprint.as_str()).collect();
    assert!(!rejected.is_empty(), "{:?}", plan.routes.iter().map(|r| &r.blueprint).collect::<Vec<_>>());
    // The hardest binding of a desecration never claims it: with Ice's
    // modifier and a desecrated target missing, the double slam's bone goes
    // to the desecrated one.
    let list = targets(&[(T_COLD, Some(6)), (ICE, None), (T_PEN, None)]);
    let plan = planned(&engine, FREE_PREFIX, &list);
    for r in &plan.routes {
        for s in r.steps.iter().filter(|s| s.id.starts_with("desecrate")) {
            assert_ne!(s.target.as_deref(), Some(ICE), "{} {}", r.blueprint, s.id);
        }
    }
}

#[test]
fn an_essence_only_target_has_no_fractured_base_entry() {
    let engine = shipped_one(SWAP);
    let list = targets(&[(T_PHYS, Some(5)), (ICE, None), (T_INT, None)]);
    let bases = engine
        .fractured_bases(&unfractured_talisman(), &list, &[])
        .unwrap();
    let ids: Vec<&str> = bases.iter().map(|b| b.mod_id.as_str()).collect();
    assert!(!ids.contains(&ICE), "{ids:?}");
    // The control: the ordinary targets have their entries.
    assert!(ids.contains(&T_PHYS) && ids.contains(&T_INT), "{ids:?}");
}

/// The owner's Talisman (constructed; `side-recovery/talisman-owner.txt`):
/// Freezing fractured, Mercenary's (desecrated, revealed) and Gleaming the
/// prefix side's non-targets, the three suffixes targets, and Perfect Essence
/// of Ice's modifier and a desecrated prefix missing. The route aims Ice at
/// its modifier first, certain, then desecrates. The swap's removal takes
/// Gleaming or the revealed Mercenary's, 1 in 2 each
/// (`essence-takes-desecrated`, not established): after Gleaming the route
/// lights Mercenary's off and rolls the bone, certain to end; after
/// Mercenary's the prefix side is full again, so Omen of Sinistral Annulment
/// frees a slot, and when it takes Ice's modifier no step adds it back on
/// this blueprint and the attempt ends. So the chance is 3 in 4 and Ice is
/// used once (docs/models/crafting-slots-spec.md, "The side-only recovery
/// loop"; the chain `essence-swap-desecrated-take`).
#[test]
fn the_owners_talisman_runs_the_perfect_essence_swap() {
    let list = targets(&[
        (T_COLD, Some(6)),
        (ICE, None),
        (T_PEN, None),
        (T_WARCRY, Some(1)),
        (T_INT, Some(1)),
        (T_MELEE, Some(2)),
    ]);
    let plan = planned(&shipped_one(SWAP), TALISMAN, &list);
    let route = route_of(&plan, SWAP);
    let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
    let essence = &route.steps[0];
    assert_eq!(essence.id, "essence", "{ids:?}");
    let action = essence.action.as_ref().unwrap();
    assert_eq!(action.uses, "perfect-essence-of-ice");
    assert_eq!(action.name, "Perfect Essence of Ice");
    assert_eq!(
        essence.odds.as_ref().and_then(Odds::percent),
        Some(100.0),
        "{:?}",
        essence.odds
    );
    let chance = route.chance.chance.unwrap_or_else(|| panic!("{:?}", route.chance));
    assert!(close(chance, 0.75), "{chance} {:?}", route.chance);
    let desecrate = ids
        .iter()
        .position(|id| id.starts_with("desecrate"))
        .unwrap_or_else(|| panic!("no desecration: {ids:?}"));
    assert!(desecrate > 0, "{ids:?}");
    assert!(close(uses(route, "perfect-essence-of-ice"), 1.0), "{:?}", route.chance.uses);
    assert!(uses(route, "omen-of-sinistral-annulment") > 0.0, "{:?}", route.chance.uses);
    for s in &route.steps {
        if let Some(swap) = &s.swap {
            assert!(
                swap.removes.iter().all(|m| m.target.as_deref() != Some(T_COLD)),
                "{}: {swap:?}",
                s.id
            );
        }
        if let Some(risk) = &s.risk {
            assert!(!risk.targets.iter().any(|t| t == T_COLD), "{}: {risk:?}", s.id);
        }
    }
}

// --- gloves-crit-melee, shipped again ------------------------------------------

/// Essence of Hysteria's essence-only modifier on Gloves (critical damage,
/// which no Gloves pool rolls since 1.0).
const HYSTERIA_GLOVES: &str = "essence-suffix-essence-of-hysteria";

/// The positive control of the revival: 1.0 retired `gloves-crit-melee`
/// because its essence step never bound (what Essence of Hysteria adds on
/// Gloves was no target). With that modifier an essence-only target, the
/// shipped engine holds the blueprint again, and a rare pair of gloves gets
/// its route, whose `hysteria` step uses Essence of Hysteria. A listed route:
/// its chance stays not worked.
#[test]
fn gloves_crit_melee_is_shipped_again() {
    let engine = Engine::shipped().unwrap();
    assert!(engine.blueprint("gloves-crit-melee").is_some());
    // The real `gloves-rare-rune-desecrated-ctrl-alt-c.txt` parses, but its
    // sides are full, so the listed route starts past the essence step.
    let gloves = item("essence-target/gloves-crit-start.txt");
    let list = targets(&[("prefix-to-maximum-energy-shield", None), (HYSTERIA_GLOVES, None)]);
    let plan = engine
        .plan(&gloves, &list, &[])
        .unwrap_or_else(|e| panic!("the gloves are refused: {e}"));
    let info = plan.targets.iter().find(|i| i.mod_id == HYSTERIA_GLOVES).unwrap();
    assert_eq!(info.section, ch_data::Section::Essence);
    let route = route_of(&plan, "gloves-crit-melee");
    let hysteria = route
        .steps
        .iter()
        .find(|s| s.id == "hysteria")
        .unwrap_or_else(|| panic!("no hysteria step: {:?}", route.steps));
    let action = hysteria.action.as_ref().expect("a chosen action");
    assert_eq!(action.uses, "essence-of-hysteria");
    assert!(route.chance.chance.is_none(), "{:?}", route.chance);
    // The control: without the essence-only target the step has nothing to
    // bind, and the route names no essence.
    let plan = engine
        .plan(&gloves, &targets(&[("prefix-to-maximum-energy-shield", None)]), &[])
        .unwrap();
    if let Some(route) = plan.routes.iter().find(|r| r.blueprint == "gloves-crit-melee") {
        assert!(
            route.steps.iter().all(|s| s.action.as_ref().is_none_or(|a| a.uses != "essence-of-hysteria")),
            "{:?}",
            route.steps
        );
    }
}

// --- The essence swap's desecrated take ------------------------------------------

/// Both takes of the essence swap (`essence-takes-desecrated`, not
/// established: the owner's account). On the owner's Talisman the swap's
/// removal may take Gleaming or the revealed Mercenary's, 1 in 2 each, so
/// the route's chance and each expected use are Perfect Essence of Ice's one
/// use plus half of each item's route after the take (the two baselines
/// above). The preview keeps its one take, and the swap's basis names the
/// fact. The control: the Hysteria ring, whose swap side holds no revealed
/// desecrated modifier, keeps its numbers and its basis.
#[test]
fn an_essence_swap_may_take_the_revealed_desecrated_modifier() {
    let route = owner_route(TALISMAN);
    let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["essence", "light-last", "desecrate-last", "reveal-last"]);
    let chance = route.chance.chance.unwrap_or_else(|| panic!("{:?}", route.chance));
    let want_chance = 0.5 * BASELINE_ORDINARY_CHANCE + 0.5 * BASELINE_DESECRATED_CHANCE;
    assert!(close(chance, want_chance), "{chance} against {want_chance}");
    let mut want: std::collections::BTreeMap<String, f64> =
        [("perfect-essence-of-ice".to_string(), 1.0)].into_iter().collect();
    for (id, n) in BASELINE_ORDINARY_USES.iter().chain(BASELINE_DESECRATED_USES) {
        *want.entry(id.to_string()).or_default() += 0.5 * n;
    }
    let got = route.chance.uses.as_ref().unwrap();
    assert_eq!(got.keys().collect::<Vec<_>>(), want.keys().collect::<Vec<_>>(), "{got:?}");
    for (id, n) in &want {
        assert!(close(got[id], *n), "{id}: {} against {n}", got[id]);
    }
    let Some(Odds::Known { basis, .. }) = &route.steps[0].odds else {
        panic!("{:?}", route.steps[0].odds)
    };
    assert!(basis.contains("essence-takes-desecrated, not established"), "{basis}");

    // The control: no revealed desecrated modifier on the swap's side.
    let list = targets(&[(MANA, Some(5)), (MANA_REGEN, Some(2)), (COLD_CHAOS, None)]);
    let plan = planned(&shipped_one(SWAP), RING_SWAP, &list);
    let ring = route_of(&plan, SWAP);
    assert!(close(ring.chance.chance.unwrap(), BASELINE_HYSTERIA_CHANCE));
    let Some(Odds::Known { basis, .. }) = &ring.steps[0].odds else {
        panic!("{:?}", ring.steps[0].odds)
    };
    assert!(!basis.contains("essence-takes-desecrated"), "{basis}");
}
