//! The Crystallisation omens on the safe swap
//! (docs/models/crafting-slots-spec.md, "Safe swaps", "With a
//! Crystallisation omen"): a target's swap currency goes with Omen of
//! Sinistral or Dextral Crystallisation where the plain swap may take a
//! target and the omen's side holds something to take and no target that
//! can go. The plain swap stays where its own removal is certain, and where
//! no side is safe. The omen's side is where the removal comes from; the
//! modifier lands on its target's side either way.
//!
//! The baselines (named so) passed on the engine before the change. They
//! compare the shipped blueprints with copies whose `swap` step has the one
//! plain alternative, made here from the shipped files.

mod common;

use ch_engine::ch_blueprint::catalogue::{Conflict, ConflictScope, ConflictValue, SwapKind};
use ch_engine::ch_blueprint::Side;
use ch_engine::cost::{route_cost, PriceBook};
use ch_engine::{Engine, Next, Odds, Placed, Plan, Route, StepMiss, StepView};
use common::{crate_dir, engine, item, observe, shipped, start, targets};

const MANA: &str = "prefix-to-maximum-mana";
const FIRE: &str = "suffix-to-fire-resistance";
/// Essence of Hysteria's modifier on rings, at T2.
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const HYSTERIA: &str = "essence-of-hysteria";
const SINISTRAL: &str = "omen-of-sinistral-crystallisation";
const DEXTRAL: &str = "omen-of-dextral-crystallisation";

/// Rare ring: Mana T4 and Accuracy Rating T3; Cold Resistance T5.
const RING: &str = "slots/reroll-swap-lowest-loss.txt";
/// Rare ring: Mana T4 and Accuracy Rating T3; Fire Resistance T4.
const RING_OTHER_SIDE: &str = "slots/reroll-swap-omen-other-side.txt";
/// The same with Cold Resistance T5 beside the Fire Resistance.
const RING_BOTH_SIDES: &str = "slots/reroll-swap-targets-both-sides.txt";
/// Rare ring: Mana T4; Fire, Cold and Lightning Resistance.
const RING_FULL_SUFFIXES: &str = "limits/ring-swap-safe.txt";

/// Rare Talisman: Cold Damage T6 and Physical Damage T5, one prefix free;
/// two throwaway suffixes.
const TALISMAN: &str = "crystallised/talisman-own-side-targets.txt";

/// The blueprints with a `swap` step that start on a rare ring with no
/// fractured modifier.
const ON_A_RARE_RING: [&str; 4] = [
    "chaos-reroll",
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];

/// The corrupted essences' conflict value as `forced` (shipped: `refused`).
static FORCED: [ConflictValue; 1] = [ConflictValue {
    scope: ConflictScope::Kind(SwapKind::CorruptedEssence),
    value: Conflict::Forced,
    fact: "swap-family-refused",
    label: "forced by this test",
    source: "tests/crystallised_swap.rs",
    date: "2026-12-23",
    tries: "none",
}];

/// The eight blueprints with a `swap` step.
const SWAP_BLUEPRINTS: [&str; 8] = [
    "body-armours-single-prefix",
    "chaos-reroll",
    "chaos-reroll-fracture-first",
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
    "weapons-physical-generic",
];

type List = [(&'static str, Option<u32>)];

const MANA_AND_REGEN: [(&str, Option<u32>); 2] = [(MANA, Some(4)), (REGEN, Some(2))];
const FIRE_AND_REGEN: [(&str, Option<u32>); 2] = [(FIRE, Some(4)), (REGEN, Some(2))];
const ALL_THREE: [(&str, Option<u32>); 3] =
    [(MANA, Some(4)), (FIRE, Some(4)), (REGEN, Some(2))];

const TALISMAN_TARGETS: [(&str, Option<u32>); 3] = [
    ("prefix-adds-to-cold-damage", Some(6)),
    ("prefix-adds-to-physical-damage", Some(5)),
    ("essence-prefix-perfect-essence-of-ice", None),
];

/// The second alternative of a shipped `swap` step.
const WITH_OMEN: &str = "\n[[step.action]]\ncurrency = \"swap\"\nomens = [\"side-omen\"]\n";

/// What the shipped `swap` steps say of it, which a step without the omen
/// may not.
const SAY_OF_OMEN: &str =
    ", with a Crystallisation omen where only that keeps the removal off your targets";

/// The shipped blueprints with a `swap` step, that step reduced to its
/// plain alternative and no `side`: the step from before the omens.
fn plain_swap_only() -> Engine {
    let copies = SWAP_BLUEPRINTS.map(|name| {
        let path = crate_dir().join(format!("../../blueprints/{name}.toml"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n")
            .replace(WITH_OMEN, "")
            .replace(SAY_OF_OMEN, "")
            .replace("side = \"safe\"\n", "");
        assert_eq!(text.matches("currency = \"swap\"").count(), 1, "{name}");
        ch_engine::ch_blueprint::check(&format!("blueprints/{name}.toml"), &text)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    });
    Engine::new(copies.into()).unwrap_or_else(|e| panic!("the copies do not load: {e:?}"))
}

fn plan_on(engine: &Engine, it: &ch_engine::ch_item::Item, list: &List, blocked: &[&str]) -> Plan {
    engine
        .plan(it, &targets(list), &common::blocked(blocked))
        .unwrap_or_else(|e| panic!("the engine refuses the item: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// Every step of the route, each outcome of a split removal included.
fn every_step<'a>(steps: &'a [StepView], out: &mut Vec<&'a StepView>) {
    for s in steps {
        out.push(s);
        for o in &s.outcomes {
            every_step(&o.steps, out);
        }
    }
}

/// The route's swap steps, as (omens, placed, percent).
fn swaps(route: &Route) -> Vec<(Vec<String>, Option<Placed>, Option<f64>)> {
    let mut steps = Vec::new();
    every_step(&route.steps, &mut steps);
    steps
        .into_iter()
        .filter(|s| s.id == "swap")
        .map(|s| {
            let omens = s.action.as_ref().unwrap().omens.clone();
            (omens, s.placed, s.odds.as_ref().and_then(Odds::percent))
        })
        .collect()
}

/// The plan's routes of the swap blueprints as the app reads them, but for
/// [`SAY_OF_OMEN`].
fn routes_of(plan: &Plan) -> Vec<(String, serde_json::Value)> {
    let mut routes: Vec<(String, serde_json::Value)> = plan
        .routes
        .iter()
        .filter(|r| SWAP_BLUEPRINTS.contains(&r.blueprint.as_str()))
        .map(|r| {
            let text = serde_json::to_string(r).unwrap().replace(SAY_OF_OMEN, "");
            (r.blueprint.clone(), serde_json::from_str(&text).unwrap())
        })
        .collect();
    routes.sort_by(|a, b| a.0.cmp(&b.0));
    routes
}

/// With both Crystallisation omens blocked every route is the one planned
/// before the omens, step for step, odds and chances included.
#[test]
fn blocked_omens_plan_as_before_baseline() {
    let before = plain_swap_only();
    let shipped = shipped();
    for (rel, list) in [
        (RING, &MANA_AND_REGEN[..]),
        (RING_OTHER_SIDE, &FIRE_AND_REGEN[..]),
        (RING_BOTH_SIDES, &ALL_THREE[..]),
        (RING_FULL_SUFFIXES, &MANA_AND_REGEN[..]),
    ] {
        let was = routes_of(&plan_on(&before, &item(rel), list, &[]));
        let now = routes_of(&plan_on(&shipped, &item(rel), list, &[SINISTRAL, DEXTRAL]));
        assert!(was.len() >= 3, "{rel}: {} routes", was.len());
        assert_eq!(
            now.iter().map(|r| &r.0).collect::<Vec<_>>(),
            was.iter().map(|r| &r.0).collect::<Vec<_>>(),
            "{rel}"
        );
        for (now, was) in now.iter().zip(&was) {
            for key in ["steps", "complete", "chance"] {
                assert_eq!(now.1.get(key), was.1.get(key), "{rel}: {} {key}", now.0);
            }
        }
    }
    // Pinned: the chaos reroll's swap at the lowest loss, one in three.
    let plan = plan_on(&shipped, &item(RING), &MANA_AND_REGEN, &[SINISTRAL, DEXTRAL]);
    let [(omens, placed, percent)] = &swaps(route(&plan, "chaos-reroll"))[..] else {
        panic!("one swap");
    };
    assert!(omens.is_empty() && *placed == Some(Placed::LowestLoss));
    assert!((percent.unwrap() - 200.0 / 3.0).abs() < 1e-6, "{percent:?}");
}

/// A `swap` step with the plain alternative alone works as it did: the
/// chaos reroll takes it at its lowest loss, a route that adds takes none
/// where no state is certain.
#[test]
fn one_alternative_swap_plans_as_before_baseline() {
    let plan = plan_on(&plain_swap_only(), &item(RING), &MANA_AND_REGEN, &[]);
    let first = &route(&plan, "chaos-reroll").steps[0];
    let action = first.action.as_ref().unwrap();
    assert_eq!((first.id.as_str(), action.currency.as_str()), ("swap", HYSTERIA));
    assert!(action.omens.is_empty() && action.side.is_none());
    assert_eq!(first.placed, Some(Placed::LowestLoss));
    for bp in ["rare-clean-then-slam", "close-a-side", "essence-desecrate-double-slam"] {
        assert!(swaps(route(&plan, bp)).is_empty(), "{bp}");
    }
    // Control: the suffixes full of throwaways, where it is certain.
    let plan = plan_on(&plain_swap_only(), &item(RING_FULL_SUFFIXES), &MANA_AND_REGEN, &[]);
    let taken = swaps(route(&plan, "rare-clean-then-slam"));
    assert_eq!(taken, [(vec![], Some(Placed::Certain), Some(100.0))]);
}

/// An unfractured target on each side: no side is safe, so no omen is
/// named. The chaos reroll takes the plain swap at its lowest loss, two in
/// four; a route that adds takes none.
#[test]
fn targets_on_both_sides_take_no_omen_baseline() {
    let plan = plan_on(&shipped(), &item(RING_BOTH_SIDES), &ALL_THREE, &[]);
    let taken = swaps(route(&plan, "chaos-reroll"));
    assert_eq!(taken, [(vec![], Some(Placed::LowestLoss), Some(50.0))]);
    for bp in ["rare-clean-then-slam", "close-a-side", "essence-desecrate-double-slam"] {
        assert!(swaps(route(&plan, bp)).is_empty(), "{bp}");
    }
}

/// Where the plain swap can take no target it is taken, with no omen: the
/// suffixes full of throwaways, and an item with no target at risk.
#[test]
fn the_plain_swap_is_preferred_where_it_is_safe() {
    let shipped = shipped();
    let plan = plan_on(&shipped, &item(RING_FULL_SUFFIXES), &MANA_AND_REGEN, &[]);
    for bp in ON_A_RARE_RING {
        let taken = swaps(route(&plan, bp));
        assert_eq!(taken, [(vec![], Some(Placed::Certain), Some(100.0))], "{bp}");
    }
    let plan = plan_on(&shipped, &item(RING), &[(REGEN, Some(2))], &[]);
    for bp in ON_A_RARE_RING {
        let taken = swaps(route(&plan, bp));
        assert_eq!(taken, [(vec![], Some(Placed::Certain), Some(100.0))], "{bp}");
    }
}

/// The omen of the target's own side, and of the other side: either way the
/// removal is certain, the step's side stays the modifier's, and the guide
/// takes the item the swap leaves as done.
#[test]
fn the_omen_is_taken_where_only_it_is_safe() {
    let engine = shipped();
    for (rel, list, omen, from, throwaways, after) in [
        (RING, &MANA_AND_REGEN, DEXTRAL, Side::Suffix, 1, "crystallised/ring-after-dextral.txt"),
        (
            RING_OTHER_SIDE,
            &FIRE_AND_REGEN,
            SINISTRAL,
            Side::Prefix,
            2,
            "crystallised/ring-after-sinistral.txt",
        ),
    ] {
        let plan = plan_on(&engine, &item(rel), list, &[]);
        for bp in ON_A_RARE_RING {
            let route = route(&plan, bp);
            let step = &route.steps[0];
            let action = step.action.as_ref().unwrap();
            assert_eq!(route.steps.len(), 1, "{rel}: {bp}");
            assert_eq!((step.id.as_str(), action.uses.as_str()), ("swap", HYSTERIA), "{rel}: {bp}");
            assert_eq!(action.omens, [omen], "{rel}: {bp}");
            assert_eq!(action.side, Some(from), "{rel}: {bp}: the omen's side");
            assert_eq!(step.side, Some(Side::Suffix), "{rel}: {bp}: where the modifier lands");
            assert_eq!(step.placed, Some(Placed::Certain), "{rel}: {bp}");
            assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0), "{rel}: {bp}");
            assert_eq!(step.miss, Some(StepMiss::None), "{rel}: {bp}");
            assert_eq!(step.risk, None, "{rel}: {bp}");
            let swap = step.swap.as_ref().unwrap();
            assert_eq!((swap.side, swap.removes.len()), (Some(from), throwaways), "{rel}: {bp}");
            assert!(swap.removes.iter().all(|m| m.target.is_none()), "{rel}: {bp}");
        }
        let before = item(rel);
        let (mut guide, _) = start(&engine, "rare-clean-then-slam", &before, &targets(list), &[]);
        let outcome = observe(&engine, &mut guide, &before, &item(after));
        assert_eq!(format!("{:?}", outcome.result), "Hit", "{rel}: {outcome:?}");
        assert!(matches!(outcome.next, Next::Done { .. }), "{rel}: {:?}", outcome.next);
    }
    // One omen blocked: the target's own side has none, and the other side
    // holds a target, so no swap is certain.
    let plan = plan_on(&engine, &item(RING), &MANA_AND_REGEN, &[DEXTRAL]);
    assert!(swaps(route(&plan, "rare-clean-then-slam")).is_empty());
}

/// An omen for the other side makes no room on the target's: while that
/// side is full of a target and throwaways the swap with it does not fit,
/// so it comes only once a removal freed a slot.
#[test]
fn the_other_side_needs_room_on_the_targets_side() {
    let plan = plan_on(
        &shipped(),
        &item("crystallised/ring-suffixes-full-one-target.txt"),
        &FIRE_AND_REGEN,
        &[],
    );
    let steps = &route(&plan, "rare-clean-then-slam").steps;
    assert_eq!(steps[0].id, "remove", "{:?}", steps[0].action);
    let mut all = Vec::new();
    every_step(steps, &mut all);
    let swap = all.iter().find(|s| s.id == "swap").expect("a swap once there is room");
    assert_eq!(swap.action.as_ref().unwrap().omens, [SINISTRAL]);
    assert_eq!(swap.placed, Some(Placed::Certain));
    // Control: the same ring with that room takes it at once.
    let plan = plan_on(&shipped(), &item(RING_OTHER_SIDE), &FIRE_AND_REGEN, &[]);
    assert_eq!(route(&plan, "rare-clean-then-slam").steps[0].id, "swap");
}

/// A lone fractured modifier leaves a swap nothing to remove: it does not
/// fit, and no chance is counted for it.
#[test]
fn a_swap_with_nothing_to_take_does_not_fit() {
    let plan = plan_on(&shipped(), &item("crystallised/ring-lone-fractured.txt"), &MANA_AND_REGEN, &[]);
    for bp in ["rare-clean-then-slam", "close-a-side", "essence-desecrate-double-slam"] {
        let route = route(&plan, bp);
        assert_ne!(route.steps[0].id, "swap", "{bp}");
        let skipped = route.skipped.iter().find(|s| s.step == "swap");
        let why = &skipped.unwrap_or_else(|| panic!("{bp}: {:?}", route.skipped)).why;
        assert!(why.contains("no modifier its removal could take"), "{bp}: {why}");
    }
}

/// A Forgemark on the omen's side is one of what the removal may take; one
/// on the other side is out of its reach.
#[test]
fn a_mark_on_the_omens_side_shows_its_loss() {
    let first = |rel: &str| {
        let plan = plan_on(&shipped(), &item(rel), &MANA_AND_REGEN, &[]);
        route(&plan, "rare-clean-then-slam").steps[0].clone()
    };
    let step = first("crystallised/ring-forgemark-suffix.txt");
    assert_eq!(step.action.as_ref().unwrap().omens, [DEXTRAL]);
    let loss = step.mark_loss.as_ref().expect("the removal may take the mark");
    assert_eq!((loss.marks.len(), loss.of), (1, 2));
    assert_eq!(step.placed, Some(Placed::Certain), "a mark is no target");

    let step = first("crystallised/ring-forgemark-prefix.txt");
    assert_eq!(step.action.as_ref().unwrap().omens, [DEXTRAL]);
    assert_eq!(step.mark_loss, None);
}

/// Under a `forced` conflict the removal takes the conflicting modifier, so
/// an omen that excludes its side is refused, and the safe side is that
/// modifier's: the plain swap is certain and no omen is named. As shipped
/// (`refused`) neither alternative fits while the conflict is there.
#[test]
fn a_forced_conflict_on_the_excluded_side_is_refused() {
    let ring = "conflicts/ring-regen-t4.txt";
    let list = [(MANA, Some(5)), (REGEN, Some(2))];
    let forced = shipped().with_conflicts(&FORCED);
    let plan = plan_on(&forced, &item(ring), &list, &[]);
    let step = &route(&plan, "rare-clean-then-slam").steps[0];
    assert_eq!(step.id, "swap");
    assert!(step.action.as_ref().unwrap().omens.is_empty());
    assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0));

    let sinistral = engine(&["conflicts/test-swap-sinistral.toml"]).with_conflicts(&FORCED);
    let plan = plan_on(&sinistral, &item(ring), &list, &[]);
    assert!(plan.routes.is_empty(), "{:?}", plan.routes);
    let why = plan.rejected[0].reason.to_string();
    assert!(why.contains("Crystallisation omen excludes"), "{why}");

    let plan = plan_on(&shipped(), &item(ring), &list, &[]);
    for r in plan.routes.iter().filter(|r| SWAP_BLUEPRINTS.contains(&r.blueprint.as_str())) {
        assert_ne!(r.steps[0].id, "swap", "{}", r.blueprint);
    }
}

/// The omens name no liquid emotion: the jewel's plan is the one from
/// before, a plain swap at its lowest loss on the chaos reroll.
#[test]
fn a_liquid_emotion_takes_no_crystallisation_omen() {
    let list = [("suffix-increased-curse-duration", Some(1)), ("prefix-increased-area-of-effect", Some(1))];
    let jewel = item("crystallised/jewel-liquid.txt");
    let plan = plan_on(&shipped(), &jewel, &list, &[]);
    assert_eq!(routes_of(&plan), routes_of(&plan_on(&plain_swap_only(), &jewel, &list, &[])));
    let reroll = route(&plan, "chaos-reroll");
    assert_eq!(swaps(reroll), [(vec![], Some(Placed::LowestLoss), Some(50.0))]);
    let action = reroll.steps[0].action.as_ref().unwrap();
    assert_eq!(action.uses, "concentrated-liquid-suffering");
}

/// The omen is used once with the essence, and the route's cost counts it.
#[test]
fn uses_and_cost_count_the_omen() {
    let plan = plan_on(&shipped(), &item(RING), &MANA_AND_REGEN, &[]);
    let chance = &route(&plan, "rare-clean-then-slam").chance;
    assert_eq!(chance.chance, Some(1.0));
    let uses = chance.uses.as_ref().unwrap();
    let want = [(HYSTERIA.to_string(), 1.0), (DEXTRAL.to_string(), 1.0)];
    assert_eq!(uses, &want.into_iter().collect());

    let cost = |prices: &[(&str, f64)]| {
        let prices = prices.iter().map(|&(id, p)| (id.to_string(), p)).collect();
        route_cost(chance, &PriceBook::new(prices).unwrap(), None)
    };
    let with = cost(&[(HYSTERIA, 3.0), (DEXTRAL, 5.0)]);
    assert_eq!((with.attempt, with.complete), (Some(8.0), true));
    let without = cost(&[(HYSTERIA, 3.0)]);
    assert_eq!((without.attempt, without.complete), (Some(3.0), false));
    let missing: Vec<&str> = without.missing.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(missing, [DEXTRAL]);
}

/// The omens' text names Perfect essences and alloys: with Essence of
/// Hysteria the odds name the simulator fact they rest on.
#[test]
fn a_special_essence_names_its_unproven_fact() {
    let basis = |list: &List, rel: &str, bp: &str, engine: &Engine| {
        let plan = plan_on(engine, &item(rel), list, &[]);
        let r = route(&plan, bp);
        let step = r.steps.iter().find(|s| s.id == "swap" || s.id == "essence-crystallised").unwrap();
        match step.odds.as_ref() {
            Some(Odds::Known { basis, .. }) => basis.clone(),
            other => panic!("{other:?}"),
        }
    };
    let fact = "crystallisation-special-essences";
    let with_omen = basis(&MANA_AND_REGEN, RING, "rare-clean-then-slam", &shipped());
    assert!(with_omen.contains(fact), "{with_omen}");
    assert!(
        with_omen.contains("simulator (Craft of Exile 2), not measured in game"),
        "{with_omen}"
    );
    // Controls: the plain swap, and a Perfect essence, which the omens name.
    let plain = basis(&MANA_AND_REGEN, RING_FULL_SUFFIXES, "rare-clean-then-slam", &shipped());
    assert!(!plain.contains(fact), "{plain}");
    let perfect = basis(&TALISMAN_TARGETS, TALISMAN, "fractured-essence-swap", &shipped());
    assert!(!perfect.contains(fact), "{perfect}");
}

/// `fractured-essence-swap`'s crystallised step on a Talisman whose prefix
/// side holds only targets and one free slot: Perfect Essence of Ice goes
/// with the other side's omen, which can take only the throwaway suffixes.
#[test]
fn a_perfect_essence_uses_the_other_sides_omen() {
    let plan = plan_on(&shipped(), &item(TALISMAN), &TALISMAN_TARGETS, &[]);
    let r = route(&plan, "fractured-essence-swap");
    let step = &r.steps[0];
    let action = step.action.as_ref().unwrap();
    assert_eq!(step.id, "essence-crystallised");
    assert_eq!(action.uses, "perfect-essence-of-ice");
    assert_eq!((action.omens.as_slice(), action.side), (&[DEXTRAL.to_string()][..], Some(Side::Suffix)));
    assert_eq!(step.side, Some(Side::Prefix), "where the modifier lands");
    assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0));
    let swap = step.swap.as_ref().unwrap();
    assert_eq!((swap.side, swap.removes.len()), (Some(Side::Suffix), 2));

    // Control: with the omen blocked the plain essence is what is left, and
    // it may take a target.
    let plan = plan_on(&shipped(), &item(TALISMAN), &TALISMAN_TARGETS, &[DEXTRAL]);
    let step = &route(&plan, "fractured-essence-swap").steps[0];
    assert_ne!(step.odds.as_ref().and_then(Odds::percent), Some(100.0));
}
