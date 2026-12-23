//! Crafting Helper 1.0.2 puts the safe swap on every state-ordered route but
//! `fractured-essence-swap` (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md;
//! docs/models/crafting-slots-spec.md, "Safe swaps"): a target's swap
//! currency, Essence of Hysteria on rings, is used where its removal can
//! take no target. Off the two chaos reroll routes it is taken only there:
//! a route that adds has a way on that costs no target, so a swap that may
//! remove one is never planned, and a state where an unrevealed modifier
//! waits for the swap's target is no swap state. The chaos reroll keeps its
//! lowest-loss swap. Items and test blueprints: `tests/items/limits/` (see
//! its README); the test copies carry the `swap` step on the engine as it
//! was, so the two add-route targets are red before the certain-only rule.

mod common;

use ch_engine::{Engine, Odds, Placed, Plan, Route, StepView};
use common::{crate_dir, engine, item, item_text, parse, shipped, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const FIRE: &str = "suffix-to-fire-resistance";
/// Essence of Hysteria's modifier on rings, at T2.
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const HYSTERIA: &str = "essence-of-hysteria";

/// Rare ring: Mana T4; Fire, Cold and Lightning Resistance, the suffixes
/// full of non-targets.
const RING_SAFE: &str = "limits/ring-swap-safe.txt";
/// Rare ring: Mana T5; Fire Resistance T5 and Lightning Resistance T5.
const RING_ADD: &str = "limits/ring-add-route-swap.txt";
/// Magic ring: Mana T2 and Fire Resistance T2, each in its top two tiers
/// at item level 76.
const RING_MAGIC: &str = "limits/ring-magic-hysteria.txt";
/// Rare ring: Mana T4 and Accuracy Rating T3; Cold Resistance T5.
const RING_LOWEST_LOSS: &str = "slots/reroll-swap-lowest-loss.txt";
/// Rare ring: Mana T4 and Accuracy Rating T3; Fire Resistance T4 and Cold
/// Resistance T5.
const RING_BOTH_SIDES: &str = "slots/reroll-swap-targets-both-sides.txt";

const RARE_CLEAN_SWAP: &str = "limits/test-rare-clean-swap.toml";
const MAGIC_SWAP: &str = "limits/test-magic-augment-swap.toml";

/// The three routes that start on a rare and name Rings, and carry the
/// swap since 1.0.2.
const RARE_ROUTES: [&str; 3] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];

fn plan_on(engine: &Engine, it: &ch_engine::ch_item::Item, list: &[(&str, Option<u32>)], blocked: &[&str]) -> Plan {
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

/// Every step of the route, the steps of each outcome of a split removal
/// included.
fn every_step(steps: &[StepView], out: &mut Vec<(String, String)>) {
    for s in steps {
        let currency = s.action.as_ref().map_or(String::new(), |a| a.currency.clone());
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

fn currencies(route: &Route) -> Vec<String> {
    steps_of(route).into_iter().map(|(_, c)| c).collect()
}

/// The swap's target missing on a ring whose suffix side is full of
/// non-targets: its removal is certain at the item as it stands, so each
/// rare route takes it first, placed `certain` (slot case
/// `swap-rare-clean-safe`). Red before: those routes had no `swap` step.
#[test]
fn a_rare_clean_route_takes_a_safe_swap() {
    let list = [(MANA, Some(4)), (REGEN, Some(2))];
    let plan = plan_on(&shipped(), &item(RING_SAFE), &list, &[]);
    for bp in RARE_ROUTES {
        let first = &route(&plan, bp).steps[0];
        assert_eq!(first.id, "swap", "{bp}: {:?}", steps_of(route(&plan, bp)));
        assert_eq!(first.action.as_ref().unwrap().currency, HYSTERIA, "{bp}");
        assert_eq!(first.placed, Some(Placed::Certain), "{bp}");
        assert_eq!(first.odds.as_ref().and_then(Odds::percent), Some(100.0), "{bp}");
        assert_eq!(route(&plan, bp).steps.len(), 1, "{bp}: the swap finishes the item");
    }
    // Control: with the essence blocked no route takes it, and the rare
    // routes clean the suffixes and slam instead.
    let blocked = plan_on(&shipped(), &item(RING_SAFE), &list, &[HYSTERIA]);
    for bp in RARE_ROUTES {
        let steps = steps_of(route(&blocked, bp));
        assert!(steps.iter().all(|(id, _)| id != "swap"), "{bp}: {steps:?}");
        assert!(!currencies(route(&blocked, bp)).contains(&HYSTERIA.to_string()), "{bp}");
    }
}

/// Attempt 1's magic ring on `magic-augment-essence` with the `swap` step:
/// Mana and Fire Resistance on it, Life by Essence of the Body and Mana
/// Regeneration by Essence of Hysteria missing. Once the essence makes it
/// rare, the route desecrates a suffix for the regeneration; a swap there
/// could take three targets in four and the unrevealed modifier waits for
/// its target, so no Essence of Hysteria is planned. Before the rule the
/// route took it there, at the lowest loss.
#[test]
fn a_magic_route_takes_no_uncertain_swap_once_rare() {
    let list = [(MANA, Some(2)), (FIRE, Some(2)), (LIFE, Some(3)), (REGEN, Some(2))];
    let plan = plan_on(&engine(&[MAGIC_SWAP]), &item(RING_MAGIC), &list, &[]);
    let r = route(&plan, "test-magic-augment-swap");
    let steps = steps_of(r);
    assert!(!currencies(r).contains(&HYSTERIA.to_string()), "{steps:?}");
    assert!(steps.iter().all(|(id, _)| id != "swap"), "{steps:?}");
    // The regeneration is desecrated for and revealed instead.
    assert_eq!(
        steps,
        [
            ("essence".to_string(), "essence-of-the-body".to_string()),
            ("desecrate-last".to_string(), "desecrate".to_string()),
            ("reveal-last".to_string(), "reveal".to_string()),
        ]
    );
    let desecrate = &r.steps[1];
    assert_eq!(desecrate.target.as_deref(), Some(REGEN));
}

/// A crafted modifier on the item: a swap would add a second, so no route
/// takes the swap while it is there (`crafted-second-refused`); green
/// before and after. A route may take the crafted modifier off first.
#[test]
fn a_safe_swap_is_not_offered_beside_a_crafted_modifier_baseline() {
    let list = [(MANA, Some(4)), (REGEN, Some(2))];
    let text = item_text(RING_SAFE).replace(
        "+110(105-124) to maximum Mana\n",
        "+110(105-124) to maximum Mana\n{ Crafted Prefix Modifier }\n+20% to Maximum Quality\n",
    );
    assert!(text.contains("Crafted Prefix"), "the fixture changed");
    let plan = plan_on(&shipped(), &parse(&text), &list, &[]);
    assert!(!plan.routes.is_empty());
    for r in &plan.routes {
        assert_ne!(r.steps[0].id, "swap", "{}: {:?}", r.blueprint, steps_of(r));
    }
    // Control: the ring without it, where the chaos reroll takes the swap
    // first (its removal is certain there).
    let plan = plan_on(&shipped(), &item(RING_SAFE), &list, &[]);
    assert_eq!(route(&plan, "chaos-reroll").steps[0].id, "swap");
}

/// A missing target no swap currency aims at (Life on a ring): the rare
/// route is what it was before 1.0.2.
#[test]
fn a_rare_clean_route_without_a_swap_target_is_unchanged_baseline() {
    let list = [(MANA, Some(4)), (LIFE, Some(4)), (ACCURACY, Some(4))];
    let plan = plan_on(&shipped(), &item(RING_SAFE), &list, &[]);
    let steps = steps_of(route(&plan, "rare-clean-then-slam"));
    assert_eq!(steps, RARE_CLEAN_WITHOUT_SWAP_TARGET.map(|(i, c)| (i.to_string(), c.to_string())));
}

/// `rare-clean-then-slam` on `RING_SAFE` with Life and Accuracy Rating
/// missing, as the engine planned it before item swap: one side slam with
/// a Perfect Exalted Orb.
const RARE_CLEAN_WITHOUT_SWAP_TARGET: [(&str, &str); 1] = [("side-slam", "perfect-exalted-orb")];

/// `fractured-essence-swap` keeps its own essence swap and gets no safe
/// swap (the owner's question is open); the chaos reroll has one.
#[test]
fn the_essence_swap_route_has_no_safe_swap_step_baseline() {
    let dir = crate_dir().join("../../blueprints");
    let read = |name: &str| {
        let path = dir.join(format!("{name}.toml"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let swap_line = |text: &str| text.lines().any(|l| l.trim() == "currency = \"swap\"");
    assert!(!swap_line(&read("fractured-essence-swap")));
    assert!(swap_line(&read("chaos-reroll")), "control: the chaos reroll's swap");
}

/// The context's Amethyst Ring on `rare-clean-then-slam` with the `swap`
/// step: Mana T5; Fire and Lightning Resistance T5; Mana Regeneration T2
/// missing. No state of the route has the swap's removal certain, so no
/// Essence of Hysteria is planned. Before the rule the route desecrated a
/// suffix and took it at the lowest loss (one in three to lose Fire
/// Resistance).
#[test]
fn an_add_route_takes_no_uncertain_swap() {
    let list = [(MANA, Some(5)), (FIRE, Some(5)), (REGEN, Some(2))];
    let plan = plan_on(&engine(&[RARE_CLEAN_SWAP]), &item(RING_ADD), &list, &[]);
    let r = route(&plan, "test-rare-clean-swap");
    let steps = steps_of(r);
    assert!(!currencies(r).contains(&HYSTERIA.to_string()), "{steps:?}");
    assert!(steps.iter().all(|(id, _)| id != "swap"), "{steps:?}");
    // Control: the same copy on the ring whose suffixes are full of
    // non-targets takes the swap first, certain.
    let safe = plan_on(&engine(&[RARE_CLEAN_SWAP]), &item(RING_SAFE), &[(MANA, Some(4)), (REGEN, Some(2))], &[]);
    let first = &route(&safe, "test-rare-clean-swap").steps[0];
    assert_eq!((first.id.as_str(), first.placed), ("swap", Some(Placed::Certain)));
}

/// The chaos reroll's swap where no state is certain: taken at the state
/// with the lowest chance of losing a target, as before 1.0.2. Since the
/// Crystallisation omens joined the swap (2026-12-23) that takes a target on
/// both sides that can go, or, on the ring this test had before, both omens
/// blocked: with them that ring's swap is certain.
#[test]
fn the_reroll_swap_still_takes_the_lowest_loss_baseline() {
    let one_side = [(MANA, Some(4)), (REGEN, Some(2))];
    let both_sides = [(MANA, Some(4)), (FIRE, Some(4)), (REGEN, Some(2))];
    let omens = ["omen-of-sinistral-crystallisation", "omen-of-dextral-crystallisation"];
    for (rel, list, blocked) in [
        (RING_LOWEST_LOSS, &one_side[..], &omens[..]),
        (RING_BOTH_SIDES, &both_sides[..], &[][..]),
    ] {
        let plan = plan_on(&shipped(), &item(rel), list, blocked);
        let first = &route(&plan, "chaos-reroll").steps[0];
        assert_eq!(first.id, "swap", "{rel}");
        let action = first.action.as_ref().unwrap();
        assert_eq!(action.currency, HYSTERIA, "{rel}");
        assert!(action.omens.is_empty(), "{rel}: {:?}", action.omens);
        assert_eq!(first.placed, Some(Placed::LowestLoss), "{rel}");
        assert_ne!(first.odds.as_ref().and_then(Odds::percent), Some(100.0), "{rel}");
    }
}
