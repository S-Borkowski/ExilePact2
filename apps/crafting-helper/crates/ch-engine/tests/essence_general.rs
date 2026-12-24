//! A target only an essence or an alloy adds, on the general routes
//! (docs/models/crafting-slots-spec.md, "A target only an essence or alloy
//! adds"): the state-ordered blueprints' `swap` step places it, with the
//! plain currency or its Crystallisation omen, and while it is missing the
//! item's one crafted place is kept for it.
//!
//! The baseline (named so) passed on the engine before the change. Items:
//! `tests/items/essence-general/` (see its README).

mod common;

use ch_engine::ch_blueprint::Order;
use ch_engine::{Next, Odds, Placed, Plan, Rejection, Route, StepView, Target};
use common::{item, observe, shipped, start, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
/// Essence of Hysteria's modifier on rings, at T2.
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const HYSTERIA: &str = "essence-of-hysteria";
/// The modifier only Swift Alloy adds on rings, and only Perfect Essence of
/// Ice on Talismans.
const SWIFT: &str = "essence-suffix-swift-alloy";
const SWIFT_ALLOY: &str = "swift-alloy";
const ICE: &str = "essence-prefix-perfect-essence-of-ice";
const ICE_ESSENCE: &str = "perfect-essence-of-ice";
const SINISTRAL: &str = "omen-of-sinistral-crystallisation";
const DEXTRAL: &str = "omen-of-dextral-crystallisation";

/// Rare ring: Mana T4 and Accuracy Rating T3; Cold Resistance T5.
const RING: &str = "slots/reroll-swap-lowest-loss.txt";
/// Rare ring: Mana T4 and Accuracy Rating T3; Fire Resistance T4 and Cold
/// Resistance T5.
const RING_BOTH_SIDES: &str = "slots/reroll-swap-targets-both-sides.txt";
/// Rare ring: Mana T4; Fire, Cold and Lightning Resistance.
const RING_FULL_SUFFIXES: &str = "limits/ring-swap-safe.txt";
/// Rare Talisman: Cold Damage T6 and Physical Damage T5, one prefix free;
/// two throwaway suffixes.
const TALISMAN: &str = "crystallised/talisman-own-side-targets.txt";

/// The blueprints that add rather than reroll and start on a rare.
const ADDING: [&str; 3] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];

fn on_a_rare() -> impl Iterator<Item = &'static str> {
    ADDING.into_iter().chain(["chaos-reroll"])
}

fn plan_on(rel: &str, list: &[(&str, Option<u32>)], blocked: &[&str]) -> Plan {
    shipped()
        .plan(&item(rel), &targets(list), &common::blocked(blocked))
        .unwrap_or_else(|e| panic!("{rel}: the engine refuses it: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// Every step of the route, each outcome of a split removal included.
fn every_step(route: &Route) -> Vec<&StepView> {
    fn walk<'a>(steps: &'a [StepView], out: &mut Vec<&'a StepView>) {
        for s in steps {
            out.push(s);
            for o in &s.outcomes {
                walk(&o.steps, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&route.steps, &mut out);
    out
}

/// What the route's steps that aim at `target` use, in order.
fn placed_by(route: &Route, target: &str) -> Vec<(String, String, Vec<String>)> {
    every_step(route)
        .into_iter()
        .filter(|s| s.target.as_deref() == Some(target) || s.targets.iter().any(|t| t == target))
        .map(|s| {
            let a = s.action.as_ref().unwrap();
            (s.id.clone(), a.uses.clone(), a.omens.clone())
        })
        .collect()
}

fn basis(step: &StepView) -> &str {
    match step.odds.as_ref() {
        Some(Odds::Known { basis, .. }) => basis,
        other => panic!("known odds, not {other:?}"),
    }
}

/// With ordinary targets alone nothing moves: the swap aims at the first in
/// target order a currency adds, and a magic item's essence is bound to the
/// ordinary target it adds.
#[test]
fn ordinary_targets_plan_as_before_baseline() {
    let plan = plan_on(RING, &[(MANA, Some(4)), (REGEN, Some(2))], &[]);
    for bp in on_a_rare() {
        let swap = ("swap".to_string(), HYSTERIA.to_string(), vec![DEXTRAL.to_string()]);
        assert_eq!(placed_by(route(&plan, bp), REGEN), [swap], "{bp}");
        assert!(!basis(&route(&plan, bp).steps[0]).contains("the only way"), "{bp}");
    }
    let list = [(MANA, Some(6)), (LIFE, Some(8)), (FIRE, Some(5))];
    let plan = plan_on("slots/magic-one-good.txt", &list, &[]);
    let by = placed_by(route(&plan, "magic-augment-essence"), LIFE);
    assert_eq!(by, [("essence".into(), "lesser-essence-of-the-body".into(), vec![])]);
}

/// A Perfect essence's own modifier on a Talisman: every general route that
/// starts there places it, with its essence's swap and no other step.
#[test]
fn an_essence_only_target_is_placed_by_a_general_route() {
    let list = [
        ("prefix-adds-to-cold-damage", Some(6)),
        ("prefix-adds-to-physical-damage", Some(5)),
        (ICE, None),
    ];
    let plan = plan_on(TALISMAN, &list, &[]);
    for bp in on_a_rare() {
        let route = route(&plan, bp);
        assert!(route.complete, "{bp}");
        let by = placed_by(route, ICE);
        assert_eq!(by, [("swap".into(), ICE_ESSENCE.into(), vec![DEXTRAL.into()])], "{bp}");
        let step = &route.steps[0];
        assert_eq!((step.id.as_str(), step.placed), ("swap", Some(Placed::Certain)), "{bp}");
        let says = basis(step);
        for part in ["the only way it is added", "essence-magic-to-rare", "one-crafted-one-desecrated"] {
            assert!(says.contains(part), "{bp}: {part}: {says}");
        }
    }
    // The chaos reroll takes it at its lowest loss where no side is safe and
    // both omens are blocked; a route that adds never risks a target.
    let plan = plan_on(TALISMAN, &list, &[SINISTRAL, DEXTRAL]);
    let taken = every_step(route(&plan, "chaos-reroll"));
    assert!(taken.iter().any(|s| s.id == "swap" && s.placed == Some(Placed::LowestLoss)));
}

/// An alloy's own modifier on a ring, planned and guided to done.
#[test]
fn an_alloy_only_target_is_placed_by_a_general_route() {
    let list = [(MANA, Some(4)), (SWIFT, None)];
    let plan = plan_on(RING, &list, &[]);
    for bp in on_a_rare() {
        let route = route(&plan, bp);
        assert!(route.complete, "{bp}");
        let by = placed_by(route, SWIFT);
        assert_eq!(by, [("swap".into(), SWIFT_ALLOY.into(), vec![DEXTRAL.into()])], "{bp}");
        let says = basis(&route.steps[0]);
        for part in ["Swift Alloy", "the only way it is added", "alloy-counts-as-crafted"] {
            assert!(says.contains(part), "{bp}: {part}: {says}");
        }
    }
    let engine = shipped();
    let before = item(RING);
    let (mut guide, _) = start(&engine, "rare-clean-then-slam", &before, &targets(&list), &[]);
    let after = item("essence-general/ring-after-swift-alloy.txt");
    let outcome = observe(&engine, &mut guide, &before, &after);
    assert_eq!(format!("{:?}", outcome.result), "Hit", "{outcome:?}");
    assert!(matches!(outcome.next, Next::Done { .. }), "{:?}", outcome.next);
    // `fractured-essence-swap` lists essences only, so it cannot place it.
    let own = plan.rejected.iter().find(|r| r.blueprint == "fractured-essence-swap");
    assert!(own.is_some(), "{:?}", plan.routes.iter().map(|r| &r.blueprint).collect::<Vec<_>>());
    // With the alloy blocked no state-ordered route finishes. A listed one
    // follows its file and promises no target.
    let plan = plan_on(RING, &list, &[SWIFT_ALLOY]);
    assert!(plan.routes.iter().all(|r| r.order == Order::Listed && placed_by(r, SWIFT).is_empty()));
}

/// An item holds one crafted modifier: with an ordinary target Essence of
/// Hysteria adds listed first, the swap still brings the alloy's modifier,
/// and the ordinary target comes from the pool.
#[test]
fn the_crafted_place_is_kept_for_the_essence_only_target() {
    let list = [(MANA, Some(4)), (REGEN, Some(2)), (SWIFT, None)];
    let plan = plan_on(RING, &list, &[]);
    for bp in on_a_rare() {
        let route = route(&plan, bp);
        assert!(route.complete, "{bp}");
        assert_eq!(placed_by(route, SWIFT)[0].1, SWIFT_ALLOY, "{bp}");
        let regen = placed_by(route, REGEN);
        assert!(!regen.is_empty() && regen.iter().all(|(id, ..)| id != "swap"), "{bp}: {regen:?}");
        let used: Vec<&str> = every_step(route)
            .iter()
            .filter_map(|s| s.action.as_ref().map(|a| a.uses.as_str()))
            .collect();
        assert!(!used.contains(&HYSTERIA), "{bp}: {used:?}");
    }
    // One such target a craft, an essence's or an alloy's.
    let two = [Target::new(SWIFT, None), Target::new(&other_alloy(), None)];
    assert!(shipped().plan(&item(RING), &two[..1], &[]).is_ok());
    let why = shipped()
        .plan(&item(RING), &two, &[])
        .unwrap_err()
        .to_string();
    assert!(why.contains("one-crafted-one-desecrated") && why.contains(SWIFT), "{why}");
}

/// Another alloy's own modifier on rings.
fn other_alloy() -> String {
    let (data, variant) = ch_engine::ch_data::variant_of(&item(RING)).unwrap();
    data.valid_mods(&variant, 76)
        .essence
        .iter()
        .map(|m| m.id.to_string())
        .find(|id| id.ends_with("-alloy") && id != SWIFT)
        .expect("rings have several alloys")
}

/// The Crystallisation omen is spent only where it alone keeps the removal
/// off the targets, on either side; with a target that can go on both sides
/// a route that adds has no state for it and does not finish.
#[test]
fn an_essence_only_target_takes_the_omen_where_only_it_is_safe() {
    let plan = plan_on(RING_FULL_SUFFIXES, &[(MANA, Some(4)), (SWIFT, None)], &[]);
    for bp in on_a_rare() {
        let step = &route(&plan, bp).steps[0];
        let action = step.action.as_ref().unwrap();
        assert_eq!((action.uses.as_str(), step.placed), (SWIFT_ALLOY, Some(Placed::Certain)), "{bp}");
        assert!(action.omens.is_empty(), "{bp}: {:?}", action.omens);
    }
    let list = [(MANA, Some(4)), (FIRE, Some(4)), (SWIFT, None)];
    let plan = plan_on(RING_BOTH_SIDES, &list, &[]);
    for bp in ADDING {
        let why = plan.rejected.iter().find(|r| r.blueprint == bp);
        let why = why.unwrap_or_else(|| panic!("{bp} has a route: {:?}", route(&plan, bp).steps));
        assert!(matches!(why.reason, Rejection::RouteCannotFinish { .. }), "{bp}: {:?}", why.reason);
    }
}

/// A rare of `class` at item level 82 with `mods`, in the measured advanced
/// layout.
fn rare(class: &str, base: &str, mods: &[&str]) -> ch_item::Item {
    common::parse(&format!(
        "Item Class: {class}\nRarity: Rare\nDoom Loop\n{base}\n--------\nItem Level: 82\n--------\n{}",
        mods.concat()
    ))
}

/// The essences of the game's patch 1.0.1 have a modifier each that nothing
/// else adds: Bloodbound Essence on the martial weapons, Essence of the
/// Sanguar on Wands and Staves. The general routes place both with the
/// swap, with a Crystallisation omen only where it alone keeps the removal
/// off the target, and the basis says that no try used this essence.
#[test]
fn the_general_routes_place_bloodbound_essences_modifier() {
    const BLOODBOUND: &str = "essence-suffix-bloodbound-essence";
    const SANGUAR: &str = "essence-suffix-essence-of-the-sanguar";
    const PHYS: &str = "{ Prefix Modifier \"Heavy\" (Tier: 8) — Damage, Physical, Attack }\n\
        45(40-49)% increased Physical Damage\n";
    const WAND_MANA: &str = "{ Prefix Modifier \"Beryl\" (Tier: 11) — Mana }\n+12(10-14) to maximum Mana\n";
    const DEX: &str = "{ Suffix Modifier \"of the Mongoose\" (Tier: 8) — Attribute }\n+6(5-8) to Dexterity\n";
    const STR: &str = "{ Suffix Modifier \"of the Brute\" (Tier: 8) — Attribute }\n+6(5-8) to Strength\n";
    const INT: &str = "{ Suffix Modifier \"of the Pupil\" (Tier: 8) — Attribute }\n+6(5-8) to Intelligence\n";
    const LIFE_KILL: &str =
        "{ Suffix Modifier \"of Success\" (Tier: 8) — Life }\nGain 5(4-6) Life per enemy killed\n";
    const MANA_KILL: &str =
        "{ Suffix Modifier \"of Absorption\" (Tier: 8) — Mana }\nGain 3(2-3) Mana per enemy killed\n";
    let phys = ("prefix-increased-physical-damage", Some(8));
    let cases = [
        ("Spears", "Akoyan Spear", PHYS, [DEX, STR, LIFE_KILL], phys, BLOODBOUND, "bloodbound-essence"),
        ("Bows", "Adherent Bow", PHYS, [DEX, LIFE_KILL, MANA_KILL], phys, BLOODBOUND, "bloodbound-essence"),
        (
            "Wands",
            "Acrid Wand",
            WAND_MANA,
            [INT, LIFE_KILL, MANA_KILL],
            (MANA, Some(11)),
            SANGUAR,
            "essence-of-the-sanguar",
        ),
    ];
    for (class, base, prefix, suffixes, kept, target, essence) in cases {
        let list = targets(&[kept, (target, None)]);
        let on = |suffixes: &[&str], block: &[&str]| {
            let mods: Vec<&str> = [prefix].iter().chain(suffixes).copied().collect();
            shipped()
                .plan(&rare(class, base, &mods), &list, &common::blocked(block))
                .unwrap_or_else(|e| panic!("{class}: the engine refuses it: {e}"))
        };
        // One unwanted suffix: a plain swap could take the target prefix, so
        // the omen keeps it on the suffix side.
        let plan = on(&suffixes[..1], &[]);
        for bp in on_a_rare() {
            let route = route(&plan, bp);
            assert!(route.complete, "{class} {bp}");
            let swap = ("swap".to_string(), essence.to_string(), vec![DEXTRAL.to_string()]);
            assert_eq!(placed_by(route, target), [swap], "{class} {bp}");
            let step = &route.steps[0];
            assert_eq!(step.placed, Some(Placed::Certain), "{class} {bp}");
            let says = basis(step);
            for part in [
                "the only way it is added",
                "crystallisation-special-essences: not established for this essence",
            ] {
                assert!(says.contains(part), "{class} {bp}: {part}: {says}");
            }
        }
        // Three: the essence's own side is full, so a suffix goes in any
        // case and no omen is spent.
        let plan = on(&suffixes, &[]);
        for bp in on_a_rare() {
            let by = placed_by(route(&plan, bp), target);
            assert_eq!(by, [("swap".into(), essence.into(), vec![])], "{class} {bp}");
        }
        // Nothing else places it: with the essence blocked no route does.
        let plan = on(&suffixes[..1], &[essence]);
        assert!(plan.routes.iter().all(|r| r.order == Order::Listed && placed_by(r, target).is_empty()));
    }
}
