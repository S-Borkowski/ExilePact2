//! Crafting Helper 1.0.2 plans Blazing, Chilling, Crackling and Void Flux in
//! state order (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md;
//! docs/models/crafting-slots-spec.md, "A flux in state order"): one
//! `convert` step, listed before `remove`, turns a resistance that is no
//! target into a missing resistance target on every state-ordered route
//! whose classes hold resistances. A flux fits only where the item holds
//! none of its own type and a match it may alter; its odds are
//! `flux-one-random`'s, the tier left out except a Void Flux's on a cold
//! resistance (`void-flux-cold-tiers`, since 1.0.3); a certain one is not
//! passed over for a certain removal. Items and the test blueprint:
//! `tests/items/limits/` (see its README); the test copy carries the step on
//! the engine as it was, so its targets are red before the rule.

mod common;

use ch_engine::{Engine, Odds, Plan, Route, StepMiss, StepRisk, StepView};
use common::{engine, item, item_text, parse, shipped, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const LIGHTNING: &str = "suffix-to-lightning-resistance";
const CHAOS: &str = "suffix-to-chaos-resistance";
const ES_FLAT: &str = "prefix-to-maximum-energy-shield";
const SPIRIT: &str = "prefix-to-spirit";

/// Rare ring: Mana T4; Lightning Resistance T5, no target.
const RING_ONE: &str = "limits/ring-flux-certain.txt";
/// Rare ring: Mana T4; Cold and Lightning Resistance T5 and Dexterity T7,
/// the suffixes full.
const RING_FULL: &str = "limits/ring-flux-before-removal.txt";
/// Rare ring: Mana T4; Fire, Cold and Lightning Resistance, the suffixes
/// full (item swap's).
const RING_SAFE: &str = "limits/ring-swap-safe.txt";
/// The listed route's amulet after its chaos resistance landed: the Void
/// Flux step comes next on its hit path.
const AMULET: &str = "gear/amulets-resist-spirit/03-chaos-cold.txt";

const LIGHTNING_MOD: &str = "{ Suffix Modifier \"of the Thunderhead\" (Tier: 5) — Elemental, Lightning, Resistance }\n+23(21-25)% to Lightning Resistance";
const COLD_MOD: &str = "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance";
const FIRE_MOD: &str = "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance";
const COLD_LOW_MOD: &str = "{ Suffix Modifier \"of the Penguin\" (Tier: 7) — Elemental, Cold, Resistance }\n+13(11-15)% to Cold Resistance";
const FIRE_LOW_MOD: &str = "{ Suffix Modifier \"of the Drake\" (Tier: 6) — Elemental, Fire, Resistance }\n+18(16-20)% to Fire Resistance";

const TEST_FLUX: &str = "limits/test-rare-clean-flux.toml";

/// The routes that start on a rare, name Rings and carry the step since
/// 1.0.2 (`chaos-reroll-fracture-first` carries it too, but its Fracturing
/// Orb needs four modifiers it can fracture, and these rings hold two).
const RARE_ROUTES: [&str; 4] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
    "chaos-reroll",
];

const FLUXES: [&str; 4] = [
    "blazing-flux",
    "chilling-flux",
    "crackling-flux",
    "void-flux",
];

/// `RING_ONE` with these suffixes in place of its lightning resistance.
fn ring(suffixes: &[&str]) -> ch_engine::ch_item::Item {
    let text = item_text(RING_ONE);
    assert!(text.contains(LIGHTNING_MOD), "{text}");
    parse(text.replace(LIGHTNING_MOD, &suffixes.join("\n")).trim_end())
}

fn plan_on(
    engine: &Engine,
    it: &ch_engine::ch_item::Item,
    list: &[(&str, Option<u32>)],
    blocked: &[&str],
) -> Plan {
    let blocked: Vec<String> = blocked.iter().map(|b| b.to_string()).collect();
    engine
        .plan(it, &targets(list), &blocked)
        .unwrap_or_else(|e| panic!("the engine refuses the item: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| {
            let why: Vec<String> = plan
                .rejected
                .iter()
                .filter(|r| r.blueprint == blueprint)
                .map(|r| r.reason.to_string())
                .collect();
            panic!("no {blueprint} route: {why:?}")
        })
}

/// Every step of the route as (id, currency), the steps of each outcome of
/// a split removal included.
fn every_step(steps: &[StepView], out: &mut Vec<(String, String)>) {
    for s in steps {
        let currency = s
            .action
            .as_ref()
            .map_or(String::new(), |a| a.currency.clone());
        out.push((s.id.clone(), currency));
        for o in &s.outcomes {
            every_step(&o.steps, out);
        }
    }
}

fn steps_of(route: &Route) -> Vec<(String, String)> {
    let mut out = Vec::new();
    every_step(&route.steps, &mut out);
    out
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(i, c)| (i.to_string(), c.to_string()))
        .collect()
}

fn percent(step: &StepView) -> Option<f64> {
    step.odds.as_ref().and_then(Odds::percent)
}

fn unknown(step: &StepView) -> String {
    match &step.odds {
        Some(Odds::Unknown { reason }) => reason.clone(),
        other => panic!("expected unknown odds, got {other:?}"),
    }
}

/// One lightning resistance on a rare ring, the fire target missing:
/// Blazing Flux is certain, aims at fire alone, and finishes the item (slot
/// case `flux-state-certain`). Red before: no rule for a `convert` step.
#[test]
fn a_state_flux_converts_the_one_matching_resistance() {
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(&engine(&[TEST_FLUX]), &item(RING_ONE), &list, &[]);
    let r = route(&plan, "test-rare-clean-flux");
    assert_eq!(steps_of(r), pairs(&[("flux", "blazing-flux")]));
    let flux = &r.steps[0];
    assert_eq!(percent(flux), Some(100.0));
    assert_eq!(flux.targets, [FIRE]);
    assert_eq!(flux.side, None);
    assert_eq!(flux.miss, Some(StepMiss::None));
    assert!(flux.risk.is_none());
    assert!(r.complete);
    assert_eq!(r.chance.chance, Some(1.0), "a certain convert cannot miss");
    // Control: with every flux blocked the route desecrates the last
    // target instead, as before 1.0.2.
    let blocked = plan_on(&engine(&[TEST_FLUX]), &item(RING_ONE), &list, &FLUXES);
    let steps = steps_of(route(&blocked, "test-rare-clean-flux"));
    assert_eq!(
        steps,
        pairs(&[("desecrate-last", "desecrate"), ("reveal-last", "reveal")])
    );
}

/// A cold resistance target beside a lightning one that is no target: the
/// flux takes one of the two, so it makes fire one time in two.
#[test]
fn a_state_flux_on_two_matching_resistances_is_one_in_two() {
    let list = [(MANA, Some(4)), (FIRE, Some(4)), (COLD, Some(5))];
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[COLD_MOD, LIGHTNING_MOD]),
        &list,
        &[],
    );
    let flux = &route(&plan, "test-rare-clean-flux").steps[0];
    assert_eq!(flux.id, "flux");
    match &flux.odds {
        Some(Odds::Known {
            hits, total, basis, ..
        }) => {
            assert_eq!((*hits, *total), (1, 2));
            // Blazing Flux's tier mapping was not recorded: the tier is left
            // out, and the basis says what is missing.
            assert!(
                basis.contains(
                    "whether it lands at T4 or better is not counted: how Blazing Flux maps the \
                     tier of a lightning resistance is not recorded"
                ),
                "{basis}"
            );
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    // Control: neither of the two a target, either gives fire.
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[COLD_MOD, LIGHTNING_MOD]),
        &[(MANA, Some(4)), (FIRE, Some(4))],
        &[],
    );
    assert_eq!(
        percent(&route(&plan, "test-rare-clean-flux").steps[0]),
        Some(100.0)
    );
}

/// A fire resistance below the floor is on the ring: Blazing Flux cannot
/// make a second, so no flux fits and the route says why.
#[test]
fn a_state_flux_is_not_used_beside_its_own_type() {
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[FIRE_LOW_MOD, COLD_MOD]),
        &list,
        &[],
    );
    let r = route(&plan, "test-rare-clean-flux");
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "flux"),
        "{:?}",
        steps_of(r)
    );
    let skipped = r
        .skipped
        .iter()
        .find(|s| s.step == "flux")
        .expect("the flux is skipped");
    assert!(
        skipped
            .why
            .contains("cannot make a second fire resistance modifier"),
        "{}",
        skipped.why
    );
    // A flux that could only turn a target does not fit either.
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[COLD_MOD]),
        &[(MANA, Some(4)), (FIRE, Some(4)), (COLD, Some(5))],
        &[],
    );
    let r = route(&plan, "test-rare-clean-flux");
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "flux"),
        "{:?}",
        steps_of(r)
    );
    // Control: without the fire resistance the flux is used.
    let plan = plan_on(&engine(&[TEST_FLUX]), &ring(&[COLD_MOD]), &list, &[]);
    assert_eq!(route(&plan, "test-rare-clean-flux").steps[0].id, "flux");
}

/// A fractured cold resistance beside the lightning one the flux may turn:
/// the flux is planned, and its odds are unknown, with why.
#[test]
fn a_state_flux_beside_a_fractured_resistance_has_unknown_odds() {
    let fractured = COLD_MOD
        .replace("{ Suffix", "{ Fractured Suffix")
        .replace("to Cold Resistance", "to Cold Resistance (fractured)");
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[&fractured, LIGHTNING_MOD]),
        &list,
        &[],
    );
    let r = route(&plan, "test-rare-clean-flux");
    let flux = &r.steps[0];
    assert_eq!(flux.id, "flux");
    let reason = unknown(flux);
    assert!(reason.contains("is fractured"), "{reason}");
    assert!(reason.contains("not established"), "{reason}");
    assert_eq!(r.chance.chance, None, "unknown odds never become a number");
    // Control: the fractured one alone is nothing the flux may alter.
    let plan = plan_on(&engine(&[TEST_FLUX]), &ring(&[&fractured]), &list, &[]);
    let r = route(&plan, "test-rare-clean-flux");
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "flux"),
        "{:?}",
        steps_of(r)
    );
}

/// A flux leaves a fractured resistance unchanged (simulator, 20 of 20):
/// beside an unfractured match the reason says so in the simulator's
/// wording, and leaves open only whether the flux's pick can fall on the
/// fractured one. Red before: the reason called whether a flux can be spent
/// on it not established.
#[test]
fn a_flux_leaves_a_fractured_resistance_unchanged() {
    let fractured = COLD_MOD
        .replace("{ Suffix", "{ Fractured Suffix")
        .replace("to Cold Resistance", "to Cold Resistance (fractured)");
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[&fractured, LIGHTNING_MOD]),
        &list,
        &[],
    );
    let reason = unknown(&route(&plan, "test-rare-clean-flux").steps[0]);
    for words in [
        "is fractured: a flux leaves it unchanged",
        "simulator (Craft of Exile 2), not measured in game",
        "whether the flux's pick can fall on it is not established",
    ] {
        assert!(reason.contains(words), "`{words}` missing from: {reason}");
    }
    assert!(!reason.contains("can be spent on it"), "{reason}");
}

/// The suffixes full of non-targets, the fire target missing: `remove` is a
/// certain removal, and the certain flux before it is taken first and
/// finishes the item (slot case `flux-state-before-removal`).
#[test]
fn a_certain_state_flux_goes_before_a_certain_removal() {
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(&engine(&[TEST_FLUX]), &item(RING_FULL), &list, &[]);
    let r = route(&plan, "test-rare-clean-flux");
    assert_eq!(steps_of(r), pairs(&[("flux", "blazing-flux")]));
    assert_eq!(percent(&r.steps[0]), Some(100.0));
    // Control: with the fluxes blocked the certain removal is first.
    let blocked = plan_on(&engine(&[TEST_FLUX]), &item(RING_FULL), &list, &FLUXES);
    let first = &route(&blocked, "test-rare-clean-flux").steps[0];
    assert_eq!(first.id, "remove");
    assert_eq!(percent(first), Some(100.0));
}

/// The one-in-two flux may turn the cold resistance target: it names it in
/// a removal's risk form, a miss loses a target, and the route chance does
/// not follow that miss.
#[test]
fn a_state_flux_that_may_turn_a_target_names_the_risk() {
    let list = [(MANA, Some(4)), (FIRE, Some(4)), (COLD, Some(5))];
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[COLD_MOD, LIGHTNING_MOD]),
        &list,
        &[],
    );
    let r = route(&plan, "test-rare-clean-flux");
    let flux = &r.steps[0];
    assert_eq!(flux.id, "flux");
    assert_eq!(
        flux.risk,
        Some(StepRisk {
            targets: vec![COLD.to_string()],
            of: 2
        })
    );
    assert_eq!(flux.miss, Some(StepMiss::TargetLost));
    assert_eq!(r.chance.chance, None);
    let unknown = r.chance.unknown.as_ref().expect("the unknown step");
    assert_eq!(unknown.step.as_deref(), Some("flux"));
    assert!(
        unknown.reason.contains("not followed"),
        "{}",
        unknown.reason
    );
    // Control: neither match a target, no risk and nothing to lose.
    let plan = plan_on(
        &engine(&[TEST_FLUX]),
        &ring(&[COLD_MOD, LIGHTNING_MOD]),
        &[(MANA, Some(4)), (FIRE, Some(4))],
        &[],
    );
    let flux = &route(&plan, "test-rare-clean-flux").steps[0];
    assert!(flux.risk.is_none());
    assert_eq!(flux.miss, Some(StepMiss::None));
}

/// The step's other alternatives: a cold target out of a fire resistance
/// takes Chilling Flux, a lightning one Crackling Flux, a chaos one Void
/// Flux, on the shipped rare routes. Red before: no route used either.
#[test]
fn chilling_and_crackling_fluxes_are_planned_in_state_order() {
    for (have, wanted, flux) in [
        (FIRE_MOD, COLD, "chilling-flux"),
        (FIRE_MOD, LIGHTNING, "crackling-flux"),
        (COLD_MOD, CHAOS, "void-flux"),
    ] {
        let list = [(MANA, Some(4)), (wanted, Some(5))];
        let plan = plan_on(&shipped(), &ring(&[have]), &list, &[]);
        for bp in [
            "close-a-side",
            "rare-clean-then-slam",
            "essence-desecrate-double-slam",
        ] {
            let r = route(&plan, bp);
            assert_eq!(steps_of(r), pairs(&[("flux", flux)]), "{bp} for {wanted}");
            assert_eq!(r.steps[0].targets, [wanted], "{bp}");
            assert_eq!(percent(&r.steps[0]), Some(100.0), "{bp}");
        }
    }
}

/// The shipped wiring: each rare route that names Rings fluxes the one
/// lightning resistance into the missing fire target, and is done.
#[test]
fn the_rare_clean_route_fluxes_a_resistance() {
    let list = [(MANA, Some(4)), (FIRE, Some(4))];
    let plan = plan_on(&shipped(), &item(RING_ONE), &list, &[]);
    for bp in RARE_ROUTES {
        let r = route(&plan, bp);
        assert_eq!(steps_of(r), pairs(&[("flux", "blazing-flux")]), "{bp}");
        assert!(r.complete, "{bp}");
    }
    // Weapons hold no resistance: `weapons-physical-generic` has no step.
    let text = std::fs::read_to_string(
        common::crate_dir().join("../../blueprints/weapons-physical-generic.toml"),
    )
    .expect("the shipped weapons blueprint");
    assert!(!text.contains("goal = \"convert\""));
}

/// The Void Flux's mapping (`void-flux-cold-tiers`, simulator, 20 tries per
/// tier): a cold resistance of T5 becomes chaos T3 and one of T7 chaos T5.
/// With both on the ring and the chaos target's floor at T3, one match in
/// two reaches it; at T5 both do, and one cold T5 alone at floor T3 is
/// certain. Red before: the tier was never counted.
#[test]
fn a_void_flux_counts_the_cold_tier_it_maps() {
    const TIERS: &str = "void-flux-cold-tiers: simulator (Craft of Exile 2), not measured in game";
    let both = ring(&[COLD_LOW_MOD, COLD_MOD]);
    let plan = plan_on(&engine(&[TEST_FLUX]), &both, &[(MANA, Some(4)), (CHAOS, Some(3))], &[]);
    let flux = &route(&plan, "test-rare-clean-flux").steps[0];
    assert_eq!(
        (flux.id.as_str(), flux.action.as_ref().map(|a| a.currency.as_str())),
        ("flux", Some("void-flux"))
    );
    match &flux.odds {
        Some(Odds::Known {
            hits, total, basis, ..
        }) => {
            assert_eq!((*hits, *total), (1, 2), "{basis}");
            assert!(basis.contains(TIERS), "{basis}");
            assert!(basis.contains("chaos T3") && basis.contains("chaos T5"), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    for (have, floor) in [(&both, 5), (&ring(&[COLD_MOD]), 3)] {
        let plan = plan_on(&engine(&[TEST_FLUX]), have, &[(MANA, Some(4)), (CHAOS, Some(floor))], &[]);
        let flux = &route(&plan, "test-rare-clean-flux").steps[0];
        assert_eq!(percent(flux), Some(100.0), "floor T{floor}");
        match &flux.odds {
            Some(Odds::Known { basis, .. }) => assert!(basis.contains(TIERS), "{basis}"),
            other => panic!("expected known odds, got {other:?}"),
        }
    }
}

/// A cold resistance of T7 becomes chaos T5, below a chaos floor of T3:
/// the Void Flux does not fit, and the route says why, naming both tiers.
/// Control: at floor T5 it fits and is certain. Red before: the flux was
/// planned whatever the tier.
#[test]
fn a_void_flux_below_the_floor_does_not_fit() {
    let low = ring(&[COLD_LOW_MOD]);
    let plan = plan_on(&engine(&[TEST_FLUX]), &low, &[(MANA, Some(4)), (CHAOS, Some(3))], &[]);
    let r = route(&plan, "test-rare-clean-flux");
    assert!(steps_of(r).iter().all(|(id, _)| id != "flux"), "{:?}", steps_of(r));
    let skipped = r
        .skipped
        .iter()
        .find(|s| s.step == "flux")
        .expect("the flux is skipped");
    for words in ["chaos T5", "floor T3", "void-flux-cold-tiers"] {
        assert!(skipped.why.contains(words), "`{words}` missing from: {}", skipped.why);
    }
    let plan = plan_on(&engine(&[TEST_FLUX]), &low, &[(MANA, Some(4)), (CHAOS, Some(5))], &[]);
    let flux = &route(&plan, "test-rare-clean-flux").steps[0];
    assert_eq!(flux.id, "flux");
    assert_eq!(percent(flux), Some(100.0));
}

/// A flux whose tier mapping was not recorded (Blazing Flux on a lightning
/// resistance, Void Flux on a fire one) keeps its odds with the tier left
/// out, however high the floor (T2, the best this ring reaches): certain
/// on the one match, and the basis says the tier is not counted. Green
/// before and after.
#[test]
fn a_flux_tier_without_a_recorded_mapping_is_not_counted_baseline() {
    for (have, wanted) in [(LIGHTNING_MOD, FIRE), (FIRE_MOD, CHAOS)] {
        let plan = plan_on(
            &engine(&[TEST_FLUX]),
            &ring(&[have]),
            &[(MANA, Some(4)), (wanted, Some(2))],
            &[],
        );
        let flux = &route(&plan, "test-rare-clean-flux").steps[0];
        assert_eq!(flux.id, "flux", "{wanted}");
        assert_eq!(percent(flux), Some(100.0), "{wanted}");
        match &flux.odds {
            Some(Odds::Known { basis, .. }) => {
                assert!(basis.contains("whether it lands at T2 or better is not counted"), "{basis}");
                assert!(!basis.contains("void-flux-cold-tiers"), "{basis}");
            }
            other => panic!("expected known odds, got {other:?}"),
        }
    }
}

/// `amulets-resist-spirit` (listed) keeps its own Void Flux step: its
/// preview on the amulet whose chaos resistance just landed is as before
/// 1.0.2.
#[test]
fn the_listed_flux_route_is_unchanged_baseline() {
    let list = [
        (CHAOS, Some(2)),
        (FIRE, Some(2)),
        (LIFE, Some(2)),
        (ES_FLAT, Some(3)),
        (SPIRIT, Some(2)),
    ];
    let plan = plan_on(&shipped(), &item(AMULET), &list, &[]);
    let r = route(&plan, "amulets-resist-spirit");
    let got: Vec<(String, String)> = r
        .steps
        .iter()
        .map(|s| {
            (
                s.id.clone(),
                s.action
                    .as_ref()
                    .map_or(String::new(), |a| a.currency.clone()),
            )
        })
        .collect();
    assert_eq!(got, pairs(&LISTED_PREVIEW));
    let void = r
        .steps
        .iter()
        .find(|s| s.id == "void-flux")
        .expect("its Void Flux step");
    assert_eq!(format!("{:?}", void.odds), LISTED_VOID_ODDS);
}

/// `amulets-resist-spirit`'s preview on `AMULET`, as the engine planned it
/// before item flux.
const LISTED_PREVIEW: [(&str, &str); 12] = [
    ("annul-down", "orb-of-annulment"),
    ("chaos-resistance", "chaos-orb"),
    ("void-flux", "void-flux"),
    ("slam-resistance", "perfect-exalted-orb"),
    ("blazing-flux", "blazing-flux"),
    ("annul-resistance", "orb-of-annulment"),
    ("desecrate-block", "desecrate"),
    ("reveal-block", "reveal"),
    ("whittle-prefix", "chaos-orb"),
    ("slam-prefix", "perfect-exalted-orb"),
    ("desecrate-spirit", "desecrate"),
    ("reveal-spirit", "reveal"),
];

/// Its Void Flux step's odds there, as before item flux; since 1.0.3 the
/// basis counts the tier (cold T2 becomes chaos T2, `void-flux-cold-tiers`).
const LISTED_VOID_ODDS: &str = "Some(Known { percent: 100.0, hits: 1, total: 1, basis: \"`+38(36-40)% to Cold Resistance` is the one resistance Void Flux converts; cold T2 becomes chaos T2 (void-flux-cold-tiers: simulator (Craft of Exile 2), not measured in game); the target's floor is T2\", weights: WeightSources { poe2db: None, overrides: [], estimate: false } })";

/// A flux refused on a state the route projected names the modifier the
/// projection placed by its id, never by an empty name: the whittled ring
/// (Mana, Strength) with Chaos Orbs and annulments blocked, where the
/// slams place Fire and Cold Resistance, the suffixes fill and Lightning
/// Resistance is left with no step.
#[test]
fn a_state_flux_refusal_names_a_projected_modifier() {
    let list = [(FIRE, Some(3)), (COLD, Some(3)), (LIGHTNING, Some(3))];
    let plan = plan_on(
        &shipped(),
        &item("gear/rings-resist-whittle/01-start.txt"),
        &list,
        &["chaos-orb", "orb-of-annulment"],
    );
    let why: Vec<String> = plan
        .rejected
        .iter()
        .filter(|r| r.blueprint == "rare-clean-then-slam")
        .map(|r| r.reason.to_string())
        .collect();
    assert_eq!(
        why.len(),
        1,
        "{:?}",
        plan.routes.iter().map(|r| &r.blueprint).collect::<Vec<_>>()
    );
    assert!(
        why[0].contains(
            "`suffix-to-fire-resistance` is on the item, and a flux cannot make a second fire \
             resistance modifier"
        ),
        "{}",
        why[0]
    );
    for r in &plan.rejected {
        let reason = r.reason.to_string();
        assert!(!reason.contains("``"), "{}: {reason}", r.blueprint);
    }
}

/// A missing target that is no resistance (Life and Accuracy Rating on a
/// ring full of resistances): the rare route is what it was before 1.0.2.
#[test]
fn a_state_route_without_a_resistance_target_is_unchanged_baseline() {
    let list = [(MANA, Some(4)), (LIFE, Some(4)), (ACCURACY, Some(4))];
    let plan = plan_on(&shipped(), &item(RING_SAFE), &list, &[]);
    for bp in ["rare-clean-then-slam", "close-a-side"] {
        let r = route(&plan, bp);
        assert!(steps_of(r).iter().all(|(id, _)| id != "flux"), "{bp}");
    }
    assert_eq!(
        steps_of(route(&plan, "rare-clean-then-slam")),
        pairs(&[("side-slam", "perfect-exalted-orb")])
    );
}
