//! The whittle with an Erasure omen, and the whittle past a fractured lowest
//! level (docs/models/crafting-slots-spec.md, "Removals"): on the `remove`
//! step of the six blueprints that whittle, a Chaos Orb with Omen of
//! Whittling and Omen of Sinistral or Dextral Erasure takes the lowest level
//! of its side (`whittling-with-erasure`), taken only where the plain
//! whittle is not certain; and either passes over a fractured modifier
//! (`whittling-skips-fractured`).
//!
//! The baselines (named so) passed on the engine before the change. They
//! compare the shipped blueprints with copies whose whittle has the one
//! plain alternative, made here from the shipped files. Items:
//! `tests/items/whittle-erasure/` (see its README).

mod common;

use ch_engine::ch_blueprint::Side;
use ch_engine::{Engine, Odds, Plan, Route, StepMiss, StepView};
use common::{crate_dir, item, observe, shipped, start, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACC: &str = "prefix-to-accuracy-rating";
const FIRE: &str = "suffix-to-fire-resistance";
const WHITTLING: &str = "omen-of-whittling";
const SINISTRAL: &str = "omen-of-sinistral-erasure";
const ANNUL: &str = "orb-of-annulment";

/// Mana T5, Accuracy Rating T3, Rarity of Items T3; Fire Resistance T8, the
/// lowest level on the item.
const RING: &str = "whittle-erasure/ring-suffix-lowest.txt";
/// Mana T5, Rarity of Items T3, the lowest level, Accuracy Rating T3; Fire
/// Resistance T5.
const PLAIN: &str = "slots/rare-whittle-certain.txt";

type List = [(&'static str, Option<u32>)];

/// Mana and Fire Resistance on the item, Life missing: the prefixes are
/// blocked by two throwaways, and an annulment there may take the Mana.
const LIST: [(&str, Option<u32>); 3] = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(8))];

/// The blueprints whose `remove` step whittles.
const WHITTLES: [&str; 6] = [
    "chaos-reroll",
    "chaos-reroll-fracture-first",
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
];

/// Those that whittle a rare ring at once.
const ON_A_RARE: [&str; 4] = [
    "chaos-reroll",
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];

/// The whittle's second alternative in a shipped `remove` step, and what the
/// step says of it.
const WITH_ERASURE: &str =
    "\n[[step.action]]\ncurrency = \"chaos-orb\"\nomens = [\"omen-of-whittling\", \"side-omen\"]\n";
const SAY_OF_ERASURE: &str =
    ", with the Erasure omen of its side where only that makes it so,";

/// The shipped blueprints that whittle, with the plain whittle alone.
fn plain_whittle_only() -> Engine {
    let copies = WHITTLES.map(|name| {
        let path = crate_dir().join(format!("../../blueprints/{name}.toml"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n")
            .replace(WITH_ERASURE, "")
            .replace(SAY_OF_ERASURE, ",");
        assert_eq!(text.matches(WHITTLING).count(), 1, "{name}");
        ch_engine::ch_blueprint::check(&format!("blueprints/{name}.toml"), &text)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    });
    Engine::new(copies.into()).unwrap_or_else(|e| panic!("the copies do not load: {e:?}"))
}

fn plan_on(engine: &Engine, rel: &str, list: &List, blocked: &[&str]) -> Plan {
    engine
        .plan(&item(rel), &targets(list), &common::blocked(blocked))
        .unwrap_or_else(|e| panic!("{rel}: the engine refuses it: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// Leaves out an action's place among its step's alternatives, which the
/// second whittle moves by one.
fn drop_places(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("alternative");
            map.values_mut().for_each(drop_places);
        }
        serde_json::Value::Array(list) => list.iter_mut().for_each(drop_places),
        _ => {}
    }
}

/// The plan's routes of the six blueprints as the app reads them, but for
/// what their `remove` step says of the Erasure omen and [`drop_places`].
fn routes_of(plan: &Plan) -> Vec<(String, serde_json::Value)> {
    let mut routes: Vec<(String, serde_json::Value)> = plan
        .routes
        .iter()
        .filter(|r| WHITTLES.contains(&r.blueprint.as_str()))
        .map(|r| {
            let text = serde_json::to_string(r).unwrap().replace(SAY_OF_ERASURE, ",");
            let mut route = serde_json::from_str(&text).unwrap();
            drop_places(&mut route);
            (r.blueprint.clone(), route)
        })
        .collect();
    routes.sort_by(|a, b| a.0.cmp(&b.0));
    routes
}

/// Every route the same step for step, odds and chance included.
fn assert_same(now: &Plan, was: &Plan, about: &str) {
    let (now, was) = (routes_of(now), routes_of(was));
    assert!(was.len() >= 3, "{about}: {} routes", was.len());
    assert_eq!(now.len(), was.len(), "{about}");
    for (now, was) in now.iter().zip(&was) {
        assert_eq!(now.0, was.0, "{about}");
        for key in ["steps", "complete", "chance"] {
            assert_eq!(now.1.get(key), was.1.get(key), "{about}: {} {key}", now.0);
        }
    }
}

/// The route's first step's currency and omens.
fn first<'a>(plan: &'a Plan, blueprint: &str) -> (&'a str, Vec<&'a str>) {
    let action = route(plan, blueprint).steps[0].action.as_ref().unwrap();
    (&action.uses, action.omens.iter().map(String::as_str).collect())
}

fn basis(step: &StepView) -> &str {
    match step.odds.as_ref() {
        Some(Odds::Known { basis, .. }) => basis,
        other => panic!("known odds, not {other:?}"),
    }
}

/// Where the plain whittle is certain it is taken, with its one omen, and
/// the route is the one a copy without the second alternative gives.
#[test]
fn the_plain_whittle_is_unchanged_baseline() {
    let list = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))];
    let now = plan_on(&shipped(), PLAIN, &list, &[]);
    for bp in ON_A_RARE {
        assert_eq!(first(&now, bp), ("chaos-orb", vec![WHITTLING]), "{bp}");
        let says = basis(&route(&now, bp).steps[0]);
        assert!(!says.contains("whittling-"), "{bp}: {says}");
    }
    assert_same(&now, &plan_on(&plain_whittle_only(), PLAIN, &list, &[]), PLAIN);
}

/// With the side's Erasure omen blocked the step goes on to the annulments,
/// as it did.
#[test]
fn the_blocked_erasure_omen_plans_as_before_baseline() {
    let now = plan_on(&shipped(), RING, &LIST, &[SINISTRAL]);
    assert_eq!(first(&now, "rare-clean-then-slam"), (ANNUL, vec!["omen-of-sinistral-annulment"]));
    assert_same(&now, &plan_on(&plain_whittle_only(), RING, &LIST, &[]), RING);
}

/// The other side holds a lower level, so only the Erasure omen makes the
/// whittle certain: taken first on every route, labelled, and what it leaves
/// is a hit whichever side the added modifier lands on, as after a plain
/// whittle.
#[test]
fn the_erasure_whittle_is_taken_where_only_it_is_certain() {
    let engine = shipped();
    let plan = plan_on(&engine, RING, &LIST, &[]);
    for bp in ON_A_RARE {
        let step = &route(&plan, bp).steps[0];
        let action = step.action.as_ref().unwrap();
        assert_eq!((step.id.as_str(), action.uses.as_str()), ("remove", "chaos-orb"), "{bp}");
        assert_eq!(action.omens, [WHITTLING, SINISTRAL], "{bp}");
        assert_eq!((step.side, action.side), (Some(Side::Prefix), Some(Side::Prefix)), "{bp}");
        assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0), "{bp}");
        assert_eq!((step.miss, &step.risk), (Some(StepMiss::None), &None), "{bp}");
        let says = basis(step);
        assert!(says.contains("whittling-with-erasure: simulator"), "{bp}: {says}");
    }
    let before = item(RING);
    for after in ["whittle-erasure/ring-after-erasure.txt", "whittle-erasure/ring-after-erasure-prefix.txt"] {
        let (mut guide, _) = start(&engine, "rare-clean-then-slam", &before, &targets(&LIST), &[]);
        let outcome = observe(&engine, &mut guide, &before, &item(after));
        assert!(outcome.reasons.is_empty(), "{after}: {:?}", outcome.reasons);
        assert_eq!(format!("{:?}", outcome.result), "Hit", "{after}");
    }
    // Its own condition: with no target among the prefixes the annulment
    // that keeps to them costs none, and is taken.
    let plan = plan_on(&engine, RING, &[(LIFE, Some(4)), (FIRE, Some(8))], &[]);
    assert_eq!(first(&plan, "rare-clean-then-slam"), (ANNUL, vec!["omen-of-sinistral-annulment"]));
}

/// Two throwaways tie for the lowest of the prefixes: neither whittle is
/// certain, and the annulment is taken.
#[test]
fn a_tie_on_the_side_is_not_certain() {
    let list = [(ACC, Some(2)), (LIFE, Some(4)), (FIRE, Some(8))];
    let plan = plan_on(&shipped(), "whittle-erasure/ring-tied-prefixes.txt", &list, &[]);
    for bp in ["close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
        assert_eq!(first(&plan, bp), (ANNUL, vec!["omen-of-sinistral-annulment"]), "{bp}");
    }
}

/// A fractured modifier at the lowest level is passed over, by the plain
/// whittle and, where the other side is lower still, by the one with the
/// Erasure omen.
#[test]
fn the_whittle_passes_over_a_fractured_lowest() {
    let engine = shipped();
    let list = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(6))];
    let plan = plan_on(&engine, "slots/rare-whittle-fractured-lowest.txt", &list, &[]);
    for bp in ON_A_RARE {
        assert_eq!(first(&plan, bp), ("chaos-orb", vec![WHITTLING]), "{bp}");
        let step = &route(&plan, bp).steps[0];
        assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0), "{bp}");
        assert!(basis(step).contains("whittling-skips-fractured: simulator"), "{bp}: {}", basis(step));
    }
    let list = [(ACC, Some(3)), (MANA, Some(5)), (FIRE, Some(8))];
    let plan = plan_on(&engine, "whittle-erasure/ring-fractured-prefix-lowest.txt", &list, &[]);
    for bp in ["close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
        assert_eq!(first(&plan, bp), ("chaos-orb", vec![WHITTLING, SINISTRAL]), "{bp}");
        let says = basis(&route(&plan, bp).steps[0]);
        for fact in ["whittling-with-erasure", "whittling-skips-fractured"] {
            assert!(says.contains(fact), "{bp}: {says}");
        }
    }
}

/// Beside a Forgemark no whittle is certain, on whichever side the mark is:
/// here on the side the Erasure omen leaves out.
#[test]
fn no_erasure_whittle_beside_a_mark() {
    let plan = plan_on(&shipped(), "whittle-erasure/ring-forgemark-suffix.txt", &LIST, &[]);
    for bp in ["close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"] {
        assert_eq!(first(&plan, bp), (ANNUL, vec!["omen-of-sinistral-annulment"]), "{bp}");
    }
}
