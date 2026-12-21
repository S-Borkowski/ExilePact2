//! Crafting Helper 1.0.2 plans a Regal Orb, an Orb of Alchemy and a plain
//! Chaos Orb in state order (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md;
//! docs/models/crafting-slots-spec.md, "Regal, Alchemy and Chaos in state
//! order"). A Regal Orb makes a magic item rare with one random modifier
//! (`regal-adds-one`); an Orb of Alchemy makes a normal item rare with four,
//! projected as two on each side (`alchemy-two-two`, not established); a
//! Chaos Orb on an `add-wanted` step fits only where every modifier its
//! removal may take is a non-target, for a target it can add whichever it
//! takes. A whittling Chaos Orb stays a removal, the reroll's Chaos Orb the
//! reroll, and a Divine Orb has no state-ordered rule. Items and the test
//! blueprints: `tests/items/limits/` (see its README); the test copies carry
//! the steps on the engine as it was, so their targets are red before the
//! rules.

mod common;

use ch_engine::ch_blueprint::Goal;
use ch_engine::{Engine, Odds, Plan, Route, StepMiss, StepView};
use common::{engine, item, item_text, parse, shipped, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const RARITY: &str = "prefix-increased-rarity-of-items-found";
const FIRE: &str = "suffix-to-fire-resistance";
const CHAOS: &str = "suffix-to-chaos-resistance";

/// Magic ring: Mana T2 (prefix), Fire Resistance T2 (suffix).
const RING_MAGIC: &str = "limits/ring-magic-hysteria.txt";
/// Normal ring, no modifier.
const RING_NORMAL: &str = "limits/ring-normal.txt";
/// Rare ring: Rarity of Items T3 (prefix), Dexterity T4 (suffix).
const RING_RARE: &str = "limits/ring-chaos-state.txt";

const RARITY_MOD: &str =
    "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found";
const EVASION_MOD: &str = "{ Prefix Modifier \"Phased\" (Tier: 4) — Defences, Evasion }\n+60(52-66) to Evasion Rating";
const COLD_DAMAGE_MOD: &str = "{ Prefix Modifier \"Alpine\" (Tier: 4) — Damage, Elemental, Cold }\n20(18-22)% increased Cold Damage";

const TEST_MAGIC: &str = "limits/test-magic-augment-currencies.toml";
const TEST_RARE: &str = "limits/test-rare-clean-chaos.toml";
const TEST_UNGUARDED: &str = "limits/test-state-unguarded.toml";
const TEST_DIVINE: &str = "limits/test-state-divine.toml";

const REGALS: [&str; 3] = ["perfect-regal-orb", "greater-regal-orb", "regal-orb"];
const TRANSMUTES: [&str; 3] = [
    "perfect-orb-of-transmutation",
    "greater-orb-of-transmutation",
    "orb-of-transmutation",
];
const EXALTS: [&str; 3] = ["perfect-exalted-orb", "greater-exalted-orb", "exalted-orb"];

/// The magic ring's two targets and Accuracy Rating, which no ring essence
/// adds.
const MAGIC_LIST: [(&str, Option<u32>); 3] = [(MANA, Some(2)), (FIRE, Some(2)), (ACCURACY, Some(4))];
/// Mana and Chaos Resistance, both missing on the normal and the rare ring.
const TWO_MISSING: [(&str, Option<u32>); 2] = [(MANA, Some(5)), (CHAOS, Some(3))];

/// `RING_RARE` with these prefixes in place of its rarity one.
fn rare_ring(prefixes: &[&str]) -> ch_engine::ch_item::Item {
    let text = item_text(RING_RARE);
    assert!(text.contains(RARITY_MOD), "{text}");
    parse(text.replace(RARITY_MOD, &prefixes.join("\n")).trim_end())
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
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", rejections(plan, blueprint)))
}

fn rejections(plan: &Plan, blueprint: &str) -> Vec<String> {
    plan.rejected
        .iter()
        .filter(|r| r.blueprint == blueprint)
        .map(|r| r.reason.to_string())
        .collect()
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

fn skipped<'a>(route: &'a Route, step: &str) -> &'a str {
    &route
        .skipped
        .iter()
        .find(|s| s.step == step)
        .unwrap_or_else(|| panic!("`{step}` is not skipped: {:?}", route.skipped))
        .why
}

/// A magic ring full at the magic caps, its missing prefix target added by
/// no ring essence: the Perfect Regal Orb makes it rare with that target
/// (slot case `regal-magic-no-essence`). Red before: no rule for an
/// upgrade.
#[test]
fn a_state_regal_makes_a_magic_item_rare_with_a_target() {
    let plan = plan_on(&engine(&[TEST_MAGIC]), &item(RING_MAGIC), &MAGIC_LIST, &[]);
    let r = route(&plan, "test-magic-augment-currencies");
    assert_eq!(steps_of(r), pairs(&[("regal", "perfect-regal-orb")]));
    let regal = &r.steps[0];
    assert_eq!(regal.goal, Goal::AddWanted);
    assert_eq!(regal.targets, [ACCURACY]);
    assert_eq!(regal.side, None);
    assert_eq!(regal.miss, Some(StepMiss::Filler));
    let p = percent(regal).expect("the regal's odds are the listed add odds");
    assert!(p > 0.0 && p < 100.0, "{p}");
    assert!(r.complete);
    assert_eq!(
        r.chance.chance, None,
        "the route chance does not follow a regal's miss"
    );
    assert!(skipped(r, "essence").contains("binding"), "{:?}", r.skipped);
    // Every regal blocked: nothing else fits the full magic ring.
    let blocked = plan_on(&engine(&[TEST_MAGIC]), &item(RING_MAGIC), &MAGIC_LIST, &REGALS);
    assert!(
        blocked
            .routes
            .iter()
            .all(|r| r.blueprint != "test-magic-augment-currencies"),
        "{:?}",
        blocked.routes.iter().map(|r| steps_of(r)).collect::<Vec<_>>()
    );
}

/// The step needs a magic item: on a rare or a normal one it says so.
#[test]
fn a_state_regal_needs_a_magic_item() {
    let plan = plan_on(&engine(&[TEST_UNGUARDED]), &item(RING_RARE), &TWO_MISSING, &[]);
    let r = route(&plan, "test-state-unguarded");
    assert!(
        skipped(r, "regal").contains("needs a magic item"),
        "{}",
        skipped(r, "regal")
    );
    let plan = plan_on(&engine(&[TEST_UNGUARDED]), &item(RING_NORMAL), &TWO_MISSING, &[]);
    let r = route(&plan, "test-state-unguarded");
    assert!(
        skipped(r, "regal").contains("needs a magic item"),
        "{}",
        skipped(r, "regal")
    );
}

/// The shipped magic route, where no essence adds the missing target,
/// regals the ring.
#[test]
fn the_magic_route_regals_when_no_essence_binds() {
    let plan = plan_on(&shipped(), &item(RING_MAGIC), &MAGIC_LIST, &[]);
    let r = route(&plan, "magic-augment-essence");
    assert_eq!(steps_of(r), pairs(&[("regal", "perfect-regal-orb")]));
    assert!(r.complete);
}

/// Where an essence adds the missing target (Life, Essence of the Body),
/// the magic route takes it, as before 1.0.2, and no regal.
#[test]
fn the_magic_route_takes_the_essence_before_the_regal_baseline() {
    let list = [(MANA, Some(2)), (FIRE, Some(2)), (LIFE, Some(8))];
    let plan = plan_on(&shipped(), &item(RING_MAGIC), &list, &[]);
    let r = route(&plan, "magic-augment-essence");
    assert_eq!(r.steps[0].id, "essence");
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "regal"),
        "{:?}",
        steps_of(r)
    );
}

/// A normal ring with every transmutation blocked: the Orb of Alchemy
/// makes it rare with two fillers on each side, then the side slam and the
/// last-target desecration finish it (slot case `alchemy-normal-start`).
/// Red before: no rule for an alchemy.
#[test]
fn a_state_alchemy_makes_a_normal_item_rare_with_four_modifiers() {
    let plan = plan_on(&engine(&[TEST_MAGIC]), &item(RING_NORMAL), &TWO_MISSING, &TRANSMUTES);
    let r = route(&plan, "test-magic-augment-currencies");
    assert_eq!(
        steps_of(r),
        pairs(&[
            ("alchemy", "orb-of-alchemy"),
            ("side-slam", "perfect-exalted-orb"),
            ("desecrate-last", "desecrate"),
            ("reveal-last", "reveal"),
        ])
    );
    let alchemy = &r.steps[0];
    assert_eq!(alchemy.goal, Goal::Fill);
    assert_eq!(alchemy.miss, Some(StepMiss::None));
    match &alchemy.odds {
        Some(Odds::Unknown { reason }) => {
            assert!(reason.contains("four modifiers at once"), "{reason}")
        }
        other => panic!("expected unknown odds, got {other:?}"),
    }
    // Two fillers a side on a ring of three a side: the slam has one prefix
    // slot, so it names Sinistral Exaltation and no Greater Exaltation.
    let slam = r.steps[1].action.as_ref().unwrap();
    assert_eq!(slam.omens, ["omen-of-sinistral-exaltation"]);
    assert_eq!(r.steps[2].side.map(|s| format!("{s:?}")), Some("Suffix".to_string()));
    assert!(r.complete);
    assert_eq!(r.chance.chance, None, "unknown odds never become a number");
    assert!(skipped(r, "transmute").contains("blocked"), "{:?}", r.skipped);
}

/// On a magic item what an Orb of Alchemy keeps is not stated: the step
/// does not fit and says so.
#[test]
fn a_state_alchemy_refuses_a_magic_item() {
    let plan = plan_on(&engine(&[TEST_UNGUARDED]), &item(RING_MAGIC), &MAGIC_LIST, &[]);
    let r = route(&plan, "test-state-unguarded");
    assert_eq!(r.steps[0].id, "regal");
    let why = skipped(r, "alchemy");
    assert!(why.contains("what it keeps on a magic item is not stated"), "{why}");
    // And on a rare one it needs a normal item.
    let plan = plan_on(&engine(&[TEST_UNGUARDED]), &item(RING_RARE), &TWO_MISSING, &[]);
    let why = skipped(route(&plan, "test-state-unguarded"), "alchemy").to_string();
    assert!(why.contains("needs a normal item"), "{why}");
}

/// The shipped magic route on a normal ring whose transmutations are all
/// blocked starts with the Orb of Alchemy.
#[test]
fn the_magic_route_alchemises_when_no_transmutation_fits() {
    let plan = plan_on(&shipped(), &item(RING_NORMAL), &TWO_MISSING, &TRANSMUTES);
    let r = route(&plan, "magic-augment-essence");
    assert_eq!(r.steps[0].id, "alchemy");
    assert_eq!(
        r.steps[0].action.as_ref().unwrap().currency,
        "orb-of-alchemy"
    );
}

/// With the transmutations open the magic route transmutes first, as
/// before 1.0.2, and no alchemy.
#[test]
fn the_magic_route_transmutes_first_baseline() {
    let plan = plan_on(&shipped(), &item(RING_NORMAL), &TWO_MISSING, &[]);
    let r = route(&plan, "magic-augment-essence");
    assert_eq!(
        (r.steps[0].id.as_str(), r.steps[0].action.as_ref().unwrap().currency.as_str()),
        ("transmute", "perfect-orb-of-transmutation")
    );
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "alchemy"),
        "{:?}",
        steps_of(r)
    );
}

/// The rarity prefix a target: the Chaos Orb's removal may take it, so the
/// step does not fit, and with the exalts blocked the route has nothing
/// else. Control: fractured, it is out of the removal's reach and the
/// Chaos Orb fits.
#[test]
fn a_state_chaos_needs_every_removable_modifier_to_be_a_non_target() {
    let list = [(RARITY, Some(3)), (MANA, Some(5)), (CHAOS, Some(3))];
    let plan = plan_on(&engine(&[TEST_UNGUARDED]), &item(RING_RARE), &list, &[]);
    let why = skipped(route(&plan, "test-state-unguarded"), "chaos").to_string();
    assert!(why.contains("its removal may take a target"), "{why}");
    let plan = plan_on(&engine(&[TEST_RARE]), &item(RING_RARE), &list, &EXALTS);
    let why = rejections(&plan, "test-rare-clean-chaos");
    assert_eq!(why.len(), 1, "{:?}", plan.routes.iter().map(steps_of).collect::<Vec<_>>());
    assert!(why[0].contains("its removal may take a target"), "{}", why[0]);
    // Control: the rarity prefix fractured.
    let fractured = item_text(RING_RARE).replace(
        RARITY_MOD,
        "{ Fractured Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found (fractured)",
    );
    let plan = plan_on(&engine(&[TEST_RARE]), &parse(fractured.trim_end()), &list, &EXALTS);
    let r = route(&plan, "test-rare-clean-chaos");
    assert_eq!(r.steps[0].id, "chaos");
    assert_eq!(r.steps[0].targets, [MANA, CHAOS]);
}

/// Two non-targets, Mana and Chaos Resistance missing, the exalts blocked:
/// the Chaos Orb fits for both, takes the prefix and places Mana; the last
/// target is then desecrated (slot case `chaos-state-add`). Red before: no
/// rule for a Chaos Orb on an `add-wanted` step.
#[test]
fn a_state_chaos_adds_a_target_on_a_side_with_room() {
    let plan = plan_on(&engine(&[TEST_RARE]), &item(RING_RARE), &TWO_MISSING, &EXALTS);
    let r = route(&plan, "test-rare-clean-chaos");
    assert_eq!(
        steps_of(r),
        pairs(&[
            ("chaos", "perfect-chaos-orb"),
            ("desecrate-last", "desecrate"),
            ("reveal-last", "reveal"),
        ])
    );
    let chaos = &r.steps[0];
    assert_eq!(chaos.goal, Goal::AddWanted);
    assert_eq!(chaos.targets, [MANA, CHAOS]);
    assert_eq!(chaos.miss, Some(StepMiss::Filler));
    assert!(chaos.risk.is_none());
    let p = percent(chaos).expect("the Chaos Orb's odds are the listed add odds");
    assert!(p > 0.0 && p < 100.0, "{p}");
    assert_eq!(r.steps[1].side.map(|s| format!("{s:?}")), Some("Suffix".to_string()));
    assert!(r.complete);
    assert_eq!(r.chance.chance, None, "the route chance does not follow a chaos miss");
    // The prefixes full of non-targets: Mana has a free slot only if the
    // removal takes a prefix, so the Chaos Orb aims at Chaos Resistance
    // alone (annulments blocked, so the full side is not cleaned first).
    let full = rare_ring(&[RARITY_MOD, EVASION_MOD, COLD_DAMAGE_MOD]);
    let mut blocked = EXALTS.to_vec();
    blocked.push("orb-of-annulment");
    let plan = plan_on(&engine(&[TEST_RARE]), &full, &TWO_MISSING, &blocked);
    let r = route(&plan, "test-rare-clean-chaos");
    let chaos = &r.steps[0];
    assert_eq!(chaos.id, "chaos");
    assert_eq!(chaos.targets, [CHAOS]);
    // Control: with the exalts open the side slam comes first.
    let plan = plan_on(&engine(&[TEST_RARE]), &item(RING_RARE), &TWO_MISSING, &[]);
    assert_eq!(route(&plan, "test-rare-clean-chaos").steps[0].id, "side-slam");
}

const FRACTURED_RARITY: &str = "{ Fractured Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found (fractured)";
const DEXTERITY_MOD: &str = "{ Suffix Modifier \"of the Panther\" (Tier: 4) — Attribute }\n+22(21-24) to Dexterity";
const FRACTURED_DEXTERITY: &str =
    "{ Fractured Suffix Modifier \"of the Panther\" (Tier: 4) — Attribute }\n+22(21-24) to Dexterity (fractured)";
const ONLY_FRACTURED_WORDS: &str =
    "chaos-only-fractured-adds: simulator (Craft of Exile 2), not measured in game";

/// `RING_RARE` with its rarity prefix fractured and its Dexterity suffix
/// replaced by `dexterity` (empty: gone).
fn fractured_ring(dexterity: &str) -> ch_engine::ch_item::Item {
    let text = item_text(RING_RARE);
    assert!(text.contains(DEXTERITY_MOD), "{text}");
    let text = text.replace(RARITY_MOD, FRACTURED_RARITY).replace(DEXTERITY_MOD, dexterity);
    parse(text.trim_end())
}

/// Baseline: a rare whose two modifiers are a fractured non-target and
/// another non-target. The plain Chaos Orb fits, its removal can take only
/// the other one (no risk named, the fractured one kept), and the chaos
/// reroll's Chaos Orb works on that other one. What the owner describes and
/// what the engine did before 1.0.3.
#[test]
fn a_state_chaos_beside_a_fractured_modifier_takes_only_the_other_baseline() {
    let it = fractured_ring(DEXTERITY_MOD);
    let plan = plan_on(&engine(&[TEST_RARE]), &it, &TWO_MISSING, &EXALTS);
    let r = route(&plan, "test-rare-clean-chaos");
    let chaos = &r.steps[0];
    assert_eq!(chaos.id, "chaos");
    assert_eq!(chaos.targets, [MANA, CHAOS]);
    assert!(chaos.risk.is_none(), "{:?}", chaos.risk);
    let basis = match &chaos.odds {
        Some(Odds::Known { basis, percent, .. }) => {
            assert!(*percent > 0.0 && *percent < 100.0, "{percent}");
            basis.clone()
        }
        other => panic!("expected known odds, got {other:?}"),
    };
    // The removal is certain to take a non-target: only Dexterity is in reach.
    assert!(basis.contains("1 of 1"), "{basis}");
    assert!(!basis.contains("chaos-only-fractured-adds"), "{basis}");
    // The projection keeps the fractured prefix and places Mana beside it:
    // the last target is desecrated on the suffixes.
    assert_eq!(r.steps[1].id, "desecrate-last");
    assert_eq!(r.steps[1].side.map(|s| format!("{s:?}")), Some("Suffix".to_string()));
    // The reroll's Chaos Orb works on the one unfractured modifier.
    let plan = plan_on(&shipped(), &it, &[(ACCURACY, Some(4))], &[]);
    let r = route(&plan, "chaos-reroll");
    let reroll = r
        .steps
        .iter()
        .find(|s| s.goal == Goal::Reroll)
        .unwrap_or_else(|| panic!("no reroll step: {:?}", steps_of(r)));
    let p = percent(reroll).expect("the reroll's odds are known");
    assert!(p > 0.0 && p < 100.0, "{p}");
}

/// Target: a rare whose only modifier is fractured. The plain Chaos Orb adds
/// one and removes none (`chaos-only-fractured-adds`, simulator): it fits
/// for each missing target of another family on a side with a free slot,
/// its odds are the add's alone on the item as it stands, and a miss leaves
/// a filler. Control: two fractured modifiers and nothing else keep the
/// refusal. Red before: the step said there was nothing its removal could
/// take.
#[test]
fn a_state_chaos_on_an_only_fractured_modifier_adds_without_removing() {
    let it = fractured_ring("");
    let plan = plan_on(&engine(&[TEST_RARE]), &it, &TWO_MISSING, &EXALTS);
    let r = route(&plan, "test-rare-clean-chaos");
    assert_eq!(
        steps_of(r),
        pairs(&[
            ("chaos", "perfect-chaos-orb"),
            ("desecrate-last", "desecrate"),
            ("reveal-last", "reveal"),
        ])
    );
    let chaos = &r.steps[0];
    assert_eq!(chaos.goal, Goal::AddWanted);
    assert_eq!(chaos.targets, [MANA, CHAOS]);
    assert_eq!(chaos.miss, Some(StepMiss::Filler));
    assert!(chaos.risk.is_none(), "{:?}", chaos.risk);
    match &chaos.odds {
        Some(Odds::Known { basis, percent, .. }) => {
            assert!(*percent > 0.0 && *percent < 100.0, "{percent}");
            assert!(basis.contains(ONLY_FRACTURED_WORDS), "{basis}");
            assert!(!basis.contains("removable"), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    // Nothing removed: Mana joins the fractured prefix, and the last target
    // is desecrated on the suffixes.
    assert_eq!(r.steps[1].side.map(|s| format!("{s:?}")), Some("Suffix".to_string()));
    assert!(r.complete);
    // Control: two fractured modifiers and nothing else.
    let both = fractured_ring(FRACTURED_DEXTERITY);
    let plan = plan_on(&engine(&[TEST_RARE]), &both, &TWO_MISSING, &EXALTS);
    let why = rejections(&plan, "test-rare-clean-chaos");
    assert_eq!(why.len(), 1, "{:?}", plan.routes.iter().map(steps_of).collect::<Vec<_>>());
    assert!(why[0].contains("nothing its removal could take"), "{}", why[0]);
}

/// A listed Chaos Orb step on a rare whose only modifier is fractured: its
/// odds are the add's, with the fact named, never unknown for want of a
/// removable modifier.
#[test]
fn a_listed_chaos_orb_on_an_only_fractured_modifier_counts_the_add_alone() {
    let it = fractured_ring("");
    let plan = plan_on(&engine(&["reroll/test-chaos-add.toml"]), &it, &TWO_MISSING, &[]);
    let r = route(&plan, "test-chaos-add");
    let chaos = &r.steps[0];
    assert_eq!(chaos.id, "chaos");
    match &chaos.odds {
        Some(Odds::Known { basis, percent, .. }) => {
            assert!(*percent > 0.0 && *percent < 100.0, "{percent}");
            assert!(basis.contains(ONLY_FRACTURED_WORDS), "{basis}");
        }
        other => panic!("expected known odds, got {other:?}"),
    }
    // Control: beside an unfractured Dexterity the removal's odds stay in.
    let plan = plan_on(&engine(&["reroll/test-chaos-add.toml"]), &fractured_ring(DEXTERITY_MOD), &TWO_MISSING, &[]);
    match &route(&plan, "test-chaos-add").steps[0].odds {
        Some(Odds::Known { basis, .. }) => assert!(!basis.contains("chaos-only-fractured-adds"), "{basis}"),
        other => panic!("expected known odds, got {other:?}"),
    }
}

/// The shipped rare-clean route with every exalt blocked ends in the
/// Chaos Orb.
#[test]
fn the_rare_clean_route_chaoses_when_no_exalt_fits() {
    let plan = plan_on(&shipped(), &item(RING_RARE), &TWO_MISSING, &EXALTS);
    let r = route(&plan, "rare-clean-then-slam");
    assert_eq!(
        (r.steps[0].id.as_str(), r.steps[0].action.as_ref().unwrap().currency.as_str()),
        ("chaos", "perfect-chaos-orb")
    );
}

/// A Chaos Orb with Omen of Whittling stays a certain removal on the
/// rare-clean route (slot item `rare-whittle-certain`), as before 1.0.2.
#[test]
fn a_whittling_chaos_is_still_a_removal_baseline() {
    let list = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))];
    let plan = plan_on(&shipped(), &item("slots/rare-whittle-certain.txt"), &list, &[]);
    let r = route(&plan, "rare-clean-then-slam");
    let first = &r.steps[0];
    assert_eq!(first.id, "remove");
    assert_eq!(first.goal, Goal::RemoveUnwanted);
    let action = first.action.as_ref().unwrap();
    assert_eq!(action.currency, "chaos-orb");
    assert_eq!(action.omens, ["omen-of-whittling"]);
}

/// A Divine Orb on a `manual` step has no state-ordered rule: the step is
/// skipped and says so, and the side slam after it is taken.
#[test]
fn a_divine_orb_in_state_order_is_refused_baseline() {
    let plan = plan_on(&engine(&[TEST_DIVINE]), &item(RING_RARE), &TWO_MISSING, &[]);
    let r = route(&plan, "test-state-divine");
    let why = skipped(r, "divine");
    assert!(
        why.contains("a state-ordered route has no rule for a `manual` step"),
        "{why}"
    );
    assert!(
        steps_of(r).iter().all(|(id, _)| id != "divine"),
        "{:?}",
        steps_of(r)
    );
    assert_eq!(r.steps[0].id, "side-slam");
}
