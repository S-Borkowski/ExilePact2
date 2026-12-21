//! "As high as possible": a floor-less target with [`Target::flexible`]
//! set takes as its floor the best tier a usable guaranteed currency adds,
//! never better than the item reaches. Over the shipped blueprints and the
//! constructed belts in `tests/items/relax/` (see its README): on the Heavy
//! Belt at item level 82 Fire Resistance reaches T1, and its essences add
//! T7 (Lesser), T5 and T3 (Greater); maximum Armour has no essence.

mod common;

use ch_engine::Target;
use common::{item, shipped};

const MAGIC: &str = "relax/belt-magic-life.txt";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const LIGHTNING: &str = "suffix-to-lightning-resistance";
const ARMOUR: &str = "prefix-to-armour";
const DESECRATED: &str = "desecrated-suffix-to-fire-and-chaos-resistances";

/// Fire as `fire`, Cold and Lightning Resistance at T2.
fn with_fire(fire: Target) -> Vec<Target> {
    vec![fire, Target::new(COLD, Some(2)), Target::new(LIGHTNING, Some(2))]
}

/// The floor in force and whether it is flexible, for each target.
fn floors(targets: &[Target], blocked: &[String]) -> Vec<(u32, u32, bool)> {
    shipped()
        .plan(&item(MAGIC), targets, blocked)
        .unwrap()
        .targets
        .iter()
        .map(|t| (t.floor, t.best_tier, t.flexible))
        .collect()
}

fn blocked(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

/// The three Regal Orbs. Since 1.0.2 a magic belt whose missing target no
/// essence adds is finished by a Regal Orb, so the no-route tests below
/// block them to keep their premise.
const REGALS: [&str; 3] = ["perfect-regal-orb", "greater-regal-orb", "regal-orb"];

#[test]
fn as_high_as_possible_without_an_essence_keeps_the_best_tier_baseline() {
    // Today's meaning: a floor-less target without the flag is the best
    // tier, essences or not.
    assert_eq!(
        floors(&with_fire(Target::new(FIRE, None)), &[])[0],
        (1, 1, false)
    );
    // With the flag, a modifier no currency adds keeps the best tier.
    assert_eq!(
        floors(&[Target::flexible(ARMOUR)], &[]),
        vec![(1, 1, true)]
    );
    // A desecrated target is never flexible.
    let desecrated = floors(&[Target::flexible(DESECRATED)], &[]);
    assert_eq!(desecrated.len(), 1);
    assert!(!desecrated[0].2);
    assert_eq!(desecrated[0].0, desecrated[0].1);
}

#[test]
fn an_explicit_floor_is_not_lowered_baseline() {
    // The flag never moves a floor the player chose.
    let mut fire = Target::new(FIRE, Some(2));
    fire.flexible = true;
    assert_eq!(floors(&with_fire(fire), &[])[0], (2, 1, false));
    let plan = shipped()
        .plan(
            &item(MAGIC),
            &with_fire(Target::new(FIRE, Some(2))),
            &blocked(&REGALS),
        )
        .unwrap();
    assert!(plan.routes.is_empty());
}

#[test]
fn as_high_as_possible_takes_the_essence_tier() {
    let engine = shipped();
    let belt = item(MAGIC);
    // At the best tier, T1, no route: today's behaviour.
    let regals = blocked(&REGALS);
    let exact = engine
        .plan(&belt, &with_fire(Target::new(FIRE, None)), &regals)
        .unwrap();
    assert!(exact.routes.is_empty());

    let flexible = with_fire(Target::flexible(FIRE));
    let plan = engine.plan(&belt, &flexible, &regals).unwrap();
    assert_eq!(plan.targets[0].floor, 3);
    assert_eq!(plan.targets[0].best_tier, 1);
    assert!(plan.targets[0].flexible);
    // The essence route opens, through Greater Essence of Insulation.
    assert!(
        plan.routes.iter().any(|r| r
            .steps
            .iter()
            .any(|s| s.action.as_ref().is_some_and(|a| a.uses == "greater-essence-of-insulation"))),
        "routes: {:?}",
        plan.routes.iter().map(|r| &r.blueprint).collect::<Vec<_>>()
    );
    // The same routes as an explicit At least T3.
    let explicit = engine
        .plan(&belt, &with_fire(Target::new(FIRE, Some(3))), &regals)
        .unwrap();
    let names = |p: &ch_engine::Plan| -> Vec<String> {
        p.routes.iter().map(|r| r.blueprint.clone()).collect()
    };
    assert_eq!(names(&plan), names(&explicit));
}

#[test]
fn the_best_essence_tier_wins() {
    // Lesser T7, Essence T5 and Greater T3: the best of them, T3.
    assert_eq!(
        floors(&with_fire(Target::flexible(FIRE)), &[])[0],
        (3, 1, true)
    );
    // The pure rule: never better than the item reaches.
    let data = ch_engine::ch_data::class_data_by_name("Belts").unwrap();
    let variant = "all";
    assert_eq!(ch_engine::flexible_floor(data, variant, 82, FIRE, 1, &[]), 3);
    assert_eq!(ch_engine::flexible_floor(data, variant, 82, FIRE, 4, &[]), 4);
    // An essence above the item level does not count: at 59 the Greater
    // one (60) is out, the plain one (36) is in.
    assert_eq!(ch_engine::flexible_floor(data, variant, 59, FIRE, 2, &[]), 5);
}

#[test]
fn a_blocked_essence_does_not_lower_the_floor() {
    // Greater Essence of Insulation blocked: the next best, T5.
    assert_eq!(
        floors(
            &with_fire(Target::flexible(FIRE)),
            &blocked(&["greater-essence-of-insulation"])
        )[0],
        (5, 1, true)
    );
    // Every fire essence blocked: the best tier, as with none.
    assert_eq!(
        floors(
            &with_fire(Target::flexible(FIRE)),
            &blocked(&[
                "greater-essence-of-insulation",
                "essence-of-insulation",
                "lesser-essence-of-insulation"
            ])
        )[0],
        (1, 1, true)
    );
}
