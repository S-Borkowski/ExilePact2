//! A swap currency meets its own family (docs/models/crafting-slots-spec.md,
//! "Swap currency and modifier conflicts"): Essence of Hysteria, which adds
//! Mana Regeneration Rate T2, on a rare ring that already holds that
//! modifier at T4. As shipped the swap is refused, in listed and in state
//! order, and the route says why, what would make it usable and the label.
//! Under `forced`, a value only a test hands the engine, its removal takes
//! that modifier for certain. The limits beside it: a fractured conflicting
//! modifier, the side a Crystallisation omen excludes, a crafted modifier
//! already on the item and a full side of fractured modifiers. Items and
//! test blueprints: `tests/items/conflicts/` (see its README).
//!
//! The baseline the change ended, seen passing on the engine before it: the
//! same swap on the ring with its family was offered, with a random removal
//! (two of four modifiers not targets). What stays is the baseline with no
//! such family on the item.

mod common;

use std::path::Path;

use ch_engine::ch_blueprint::catalogue::{
    Conflict, ConflictScope, ConflictValue, SwapKind, SIMULATOR_LABEL,
};
use ch_engine::{Engine, Odds, Plan, Route, Target};
use common::{crate_dir, engine, item_text, parse};

const MANA: &str = "prefix-to-maximum-mana";
const COLD: &str = "suffix-to-cold-resistance";
/// Essence of Hysteria's modifier on rings, at T2.
const MANA_REGEN: &str = "suffix-increased-mana-regeneration-rate";

const SWAP_PLAIN: &str = "rules/test-swap-plain.toml";
/// State-ordered: an annulment, the crystallised (Dextral) swap, a slam.
const SWAP_ORDER: &str = "rules/test-swap-order.toml";
const SWAP_SINISTRAL: &str = "conflicts/test-swap-sinistral.toml";

const RING: &str = "conflicts/ring-regen-t4.txt";
/// The same ring with Dexterity T7 where the regeneration is: no conflict.
const RING_CLEAN: &str = "slots/rare-one-target.txt";

const REGEN_HEADER: &str = "{ Suffix Modifier \"of Elation\" (Tier: 4) — Mana }";
const REGEN_LINE: &str = "35(30-39)% increased Mana Regeneration Rate";

/// The conflict value a positive in-game result would ship, for the
/// corrupted essences: only tests reach it.
static FORCED: [ConflictValue; 1] = [ConflictValue {
    scope: ConflictScope::Kind(SwapKind::CorruptedEssence),
    value: Conflict::Forced,
    fact: "swap-family-refused",
    label: "forced by this test",
    source: "tests/conflicts.rs",
    date: "2026-12-18",
    tries: "none",
}];

fn list() -> Vec<Target> {
    common::targets(&[(MANA, Some(5)), (COLD, Some(5)), (MANA_REGEN, Some(2))])
}

fn plan_on(engine: &Engine, text: &str) -> Plan {
    engine
        .plan(&parse(text), &list(), &[])
        .unwrap_or_else(|e| panic!("refused: {e}"))
}

fn planned(engine: &Engine, file: &str) -> Plan {
    plan_on(engine, &item_text(file))
}

/// The one route; panics with the rejection when there is none.
fn route(plan: &Plan) -> &Route {
    match (plan.routes.first(), plan.rejected.first()) {
        (Some(r), _) => r,
        (None, Some(r)) => panic!("rejected: {}", r.reason),
        (None, None) => panic!("neither routed nor rejected"),
    }
}

/// Why the one blueprint was rejected; panics when it routed.
fn rejected(plan: &Plan) -> String {
    assert!(plan.routes.is_empty(), "{:?}", plan.routes);
    plan.rejected[0].reason.to_string()
}

fn known(odds: Option<&Odds>) -> (u64, u64, String) {
    match odds {
        Some(Odds::Known {
            hits, total, basis, ..
        }) => (*hits, *total, basis.clone()),
        other => panic!("expected known odds, got {other:?}"),
    }
}

fn ids(route: &Route) -> Vec<&str> {
    route.steps.iter().map(|s| s.id.as_str()).collect()
}

/// The ring with its regeneration modifier marked fractured.
fn fractured_regen() -> String {
    item_text(RING)
        .replace(REGEN_HEADER, "{ Fractured Suffix Modifier \"of Elation\" (Tier: 4) — Mana }")
        .replace(REGEN_LINE, &format!("{REGEN_LINE} (fractured)"))
}

#[test]
fn swap_without_a_family_conflict_is_offered_baseline() {
    // No Mana Regeneration Rate on the ring: the swap is offered with a
    // random removal, two of its four modifiers not targets, under either
    // value (`forced` has nothing to force).
    for engine in [engine(&[SWAP_PLAIN]), engine(&[SWAP_PLAIN]).with_conflicts(&FORCED)] {
        let plan = planned(&engine, RING_CLEAN);
        let essence = &route(&plan).steps[0];
        assert_eq!(essence.target.as_deref(), Some(MANA_REGEN));
        assert_eq!(essence.action.as_ref().unwrap().uses, "essence-of-hysteria");
        let (hits, total, _) = known(essence.odds.as_ref());
        assert_eq!((hits, total), (2, 4));
    }
    // State order: the crystallised swap is the route.
    let plan = planned(&engine(&[SWAP_ORDER]), RING_CLEAN);
    assert_eq!(ids(route(&plan)), ["essence"]);
}

#[test]
fn swap_with_its_family_on_the_item_is_refused_with_its_label() {
    let says_why = |why: &str| {
        assert!(
            why.contains(&format!("`essence-of-hysteria` is refused while `{REGEN_LINE}`")),
            "{why}"
        );
        assert!(why.contains(&format!("remove `{REGEN_LINE}` first")), "{why}");
        assert!(why.contains(&format!("swap-family-refused: {SIMULATOR_LABEL}")), "{why}");
    };
    // Listed: the step has no alternative that fits.
    let why = rejected(&planned(&engine(&[SWAP_PLAIN]), RING));
    assert!(why.starts_with("step `essence`: no alternative fits"), "{why}");
    says_why(&why);
    // State order: not a candidate, so nothing can be taken.
    let why = rejected(&planned(&engine(&[SWAP_ORDER]), RING));
    assert!(why.contains("`essence`: no alternative fits"), "{why}");
    says_why(&why);
    // The shipped state-ordered blueprint takes another way and says why
    // the swap is not on it.
    let shipped = Engine::load(&[crate_dir().join("../../blueprints/fractured-essence-swap.toml")])
        .unwrap_or_else(|e| panic!("{e:?}"));
    let plan = planned(&shipped, RING);
    let route = route(&plan);
    assert!(!ids(route).contains(&"essence"), "{:?}", ids(route));
    let skipped = route
        .skipped
        .iter()
        .find(|s| s.step == "essence")
        .expect("the essence step is skipped");
    says_why(&skipped.why);
}

#[test]
fn forced_conflict_value_makes_the_swap_certain() {
    // Listed: the removal takes the T4 regeneration, a non-target, so the
    // swap is certain.
    let plan = planned(&engine(&[SWAP_PLAIN]).with_conflicts(&FORCED), RING);
    let essence = &route(&plan).steps[0];
    let (hits, total, basis) = known(essence.odds.as_ref());
    assert_eq!((hits, total), (1, 1));
    assert!(basis.contains(&format!("its removal takes `{REGEN_LINE}`")), "{basis}");
    assert!(basis.contains("conflict value forced"), "{basis}");

    // State order: a certain removal, the swap the whole route; its removal
    // is that modifier alone, and nothing else may go.
    let plan = planned(&engine(&[SWAP_ORDER]).with_conflicts(&FORCED), RING);
    let route = route(&plan);
    assert_eq!(ids(route), ["essence"]);
    let essence = &route.steps[0];
    assert_eq!(known(essence.odds.as_ref()).0, 1);
    let swap = essence.swap.as_ref().expect("an essence swap");
    assert_eq!(swap.removes.len(), 1, "{:?}", swap.removes);
    assert_eq!(swap.removes[0].lines, [REGEN_LINE]);
    assert!(swap.survival.is_none());

    // Negative control: the same engine without the test's value refuses.
    assert!(rejected(&planned(&engine(&[SWAP_ORDER]), RING)).contains("swap-family-refused"));
}

#[test]
fn shipped_engine_reads_the_shipped_conflict_values() {
    // The engine every caller builds carries no override: the swap on the
    // ring with its family is refused there.
    let shipped = Engine::shipped().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(shipped, shipped.clone().with_conflicts(&[]));
    // Only tests hand the engine a value: no source outside them calls
    // `with_conflicts` (its definition aside).
    let crates = crate_dir().join("..");
    let mut offenders = Vec::new();
    for dir in ["ch-engine/src", "ch-app/src", "ch-watch/src", "ch-blueprint/src"] {
        scan(&crates.join(dir), &mut offenders);
    }
    assert!(offenders.is_empty(), "with_conflicts called outside the tests: {offenders:?}");
}

fn scan(dir: &Path, offenders: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan(&path, offenders);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let calls = text.matches("with_conflicts(").count();
            let defines = text.matches("pub fn with_conflicts(").count();
            if calls > defines {
                offenders.push(path.display().to_string());
            }
        }
    }
}

#[test]
fn conflict_on_a_fractured_modifier_is_never_usable() {
    for engine in [engine(&[SWAP_PLAIN]), engine(&[SWAP_PLAIN]).with_conflicts(&FORCED)] {
        let why = rejected(&plan_on(&engine, &fractured_regen()));
        assert!(
            why.contains(&format!("of the family of `{REGEN_LINE} (fractured)`, which is fractured")),
            "{why}"
        );
        assert!(why.contains("never usable on this item"), "{why}");
        assert!(why.contains("swap-family-refused: "), "{why}");
    }
}

#[test]
fn forced_conflict_on_the_side_the_omen_excludes_is_refused() {
    // Sinistral Crystallisation takes the removal from the prefixes, and
    // the conflict is a suffix: refused under either value.
    for engine in [engine(&[SWAP_SINISTRAL]), engine(&[SWAP_SINISTRAL]).with_conflicts(&FORCED)] {
        let why = rejected(&planned(&engine, RING));
        assert!(why.contains("swap-family-refused"), "{why}");
    }
    let why = rejected(&planned(&engine(&[SWAP_SINISTRAL]).with_conflicts(&FORCED), RING));
    assert!(why.contains("on the side its Crystallisation omen excludes"), "{why}");
    // Control: without the conflict the crystallised swap is offered.
    let plan = planned(&engine(&[SWAP_SINISTRAL]), RING_CLEAN);
    assert_eq!(route(&plan).steps[0].id, "essence");
}

#[test]
fn second_crafted_currency_is_never_planned() {
    // A crafted prefix already on the clean ring: the swap's crafted
    // modifier would be a second one, refused under either value.
    let crafted = item_text(RING_CLEAN).replace(
        "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating",
        "{ Crafted Prefix Modifier }\n+20% to Maximum Quality",
    );
    assert!(crafted.contains("Crafted Prefix"), "the fixture changed");
    for engine in [engine(&[SWAP_PLAIN]), engine(&[SWAP_PLAIN]).with_conflicts(&FORCED)] {
        let why = rejected(&plan_on(&engine, &crafted));
        assert!(why.contains("a second crafted currency is refused"), "{why}");
        assert!(why.contains(&format!("crafted-second-refused: {SIMULATOR_LABEL}")), "{why}");
    }
    // Control: the ring without it takes the swap.
    assert_eq!(planned(&engine(&[SWAP_PLAIN]), RING_CLEAN).routes.len(), 1);
}

#[test]
fn full_side_of_fractured_modifiers_refuses_the_swap() {
    // Every suffix of the clean ring fractured, the suffixes full: the
    // removal would come from that side and has nothing to take.
    let mut text = item_text(RING_CLEAN);
    for (header, line) in [
        ("\"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }", "+23(21-25)% to Cold Resistance"),
        ("\"of the Lynx\" (Tier: 7) — Attribute }", "+10(9-12) to Dexterity"),
    ] {
        text = text
            .replace(&format!("{{ Suffix Modifier {header}"), &format!("{{ Fractured Suffix Modifier {header}"))
            .replace(&format!("{line}\n"), &format!("{line} (fractured)\n"));
    }
    text.push_str(
        "{ Fractured Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n\
         +23(21-25)% to Fire Resistance (fractured)\n",
    );
    assert_eq!(text.matches("(fractured)").count(), 3, "{text}");
    let why = rejected(&plan_on(&engine(&[SWAP_PLAIN]), &text));
    assert!(why.contains("suffix side is full and every modifier there is fractured"), "{why}");
    assert!(why.contains(&format!("essence-full-side-removal: {SIMULATOR_LABEL}")), "{why}");
}
