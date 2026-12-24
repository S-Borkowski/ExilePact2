//! A Bloodforged modifier as a craft's target
//! (docs/models/crafting-slots-spec.md, "A Bloodforged target"): when it can
//! be chosen, the Bloodmark put last and with which Bloodvial, the forge
//! whose odds are unknown, and the picker's rows. The abstract cases are
//! `tests/slots.rs`'s (`last_resort_cases_match_the_engine`); these pin what
//! the case file does not say. The owner's forged amulet, whose `of Blood`
//! modifier is on it, is the positive control. Every other item text is
//! constructed.

mod common;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use ch_engine::ch_blueprint::catalogue::MarkKind;
use ch_engine::ch_blueprint::{Goal, Order, Side};
use ch_engine::ch_data::{class_data_by_name, variant_of, Kind};
use ch_engine::cost::{route_cost, PriceBook};
use ch_engine::{
    bloodforged_choices, needs_last_resort, Engine, Next, Odds, OutcomeKind, Plan, Refusal, Rejection,
    Route, Status, StepMiss, Switches, Target,
};
use ch_item::Item;
use common::{blocked, engine, next_step, observe, parse, real_text, shipped, targets};

const ON: Switches = Switches {
    marks: false,
    last_resort: true,
    catalysing: None,
};
const OFF: Switches = Switches {
    marks: false,
    last_resort: false,
    catalysing: None,
};

const RITHVA: &str = "bloodvial-of-rithva";
const SEVIRA: &str = "bloodvial-of-sevira";

/// The amulets' nine Bloodforged modifiers by the vials that give them, as
/// the simulator's 1,000 reforges per vial split them.
const ONLY_RITHVA: [&str; 2] = [
    "bloodforged-suffix-warcries-inflict-blind",
    "bloodforged-suffix-to-level-of-all-warcry-skill-gems",
];
const ONLY_SEVIRA: [&str; 2] = [
    "bloodforged-suffix-opening-blows-leech-of-physical-attack-damage-as-life",
    "bloodforged-suffix-gain-darkness-on-hit-with-chaos-skills",
];
const UNLEASH: &str = "bloodforged-suffix-grants-skill-unleash";
const IMPURITY: &str = "bloodforged-suffix-grants-skill-impurity";
const SPELLSLINGER: &str = "bloodforged-suffix-grants-skill-spellslinger";
const SIGIL: &str = "bloodforged-suffix-grants-skill-sigil-of-power";
const BLOOD_GROUND: &str =
    "bloodforged-suffix-skills-which-can-be-boosted-by-elemental-ground-surfaces-can";
const EITHER: [&str; 5] = [UNLEASH, IMPURITY, SPELLSLINGER, SIGIL, BLOOD_GROUND];
const WARCRY_LEVEL: &str = ONLY_RITHVA[1];

const RESERVATION: &str = "bloodforged-suffix-increased-reservation-efficiency-of-skills";

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";
const MELEE: &str = "suffix-to-level-of-all-melee-skills";

/// The fact and its label, wherever the split picks a vial.
const SPLIT: &str = "bloodforged-vial-split: simulator (Craft of Exile 2), not measured in game";

const P_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 6) — Mana }\n+95(90-104) to maximum Mana\n";
const R_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const S_FIRE: &str =
    "{ Suffix Modifier \"of the Furnace\" (Tier: 4) — Elemental, Fire, Resistance }\n+27(26-30)% to Fire Resistance\n";
const S_COLD: &str =
    "{ Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n";
const S_WRONG: &str =
    "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";
const S_MELEE: &str =
    "{ Suffix Modifier \"of Dueling\" (Tier: 2) — Attack, Gem }\n+2 to Level of all Melee Skills\n";
const S_RITHVA: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";
const S_SEVIRA: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Sevira — Unscalable Value\n";
const S_UPGRADING: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nUpgrading Forgemark — Unscalable Value\n";
/// The owner's forged amulet's own lines.
const S_UNLEASH: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Unleash — Unscalable Value\n";
const S_IMPURITY: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Impurity — Unscalable Value\n";

fn text(class: &str, base: &str, level: &str, mods: &[&str]) -> Item {
    parse(&format!(
        "Item Class: {class}\nRarity: Rare\nDoom Loop\n{base}\n--------\n{level}{}",
        mods.concat()
    ))
}

fn at(level: u32) -> String {
    format!("Item Level: {level}\n--------\n")
}

fn amulet(mods: &[&str]) -> Item {
    text("Amulets", "Jade Amulet", &at(82), mods)
}

fn ring(level: u32, mods: &[&str]) -> Item {
    text("Rings", "Amethyst Ring", &at(level), mods)
}

/// A mana prefix that is a target, and one unwanted suffix.
fn ready_amulet() -> Item {
    amulet(&[P_MANA, S_COLD])
}

fn with_mana(id: &str) -> Vec<Target> {
    targets(&[(MANA, Some(6)), (id, None)])
}

/// The shipped engine, loaded once: these tests plan some fifty items.
fn loaded() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(shipped)
}

fn plan(it: &Item, list: &[Target], blocked: &[String]) -> Plan {
    loaded()
        .plan_with(it, list, blocked, ON)
        .unwrap_or_else(|e| panic!("the engine refuses the item: {e}"))
}

const CLEAN: &str = "rare-clean-then-slam";

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {}", why(plan, blueprint)))
}

/// Why the plan has no route of `blueprint`.
fn why(plan: &Plan, blueprint: &str) -> String {
    let rejected = plan.rejected.iter().find(|r| r.blueprint == blueprint);
    rejected.map_or("a route".to_string(), |r| r.reason.to_string())
}

fn goals(route: &Route) -> Vec<Goal> {
    route.steps.iter().map(|s| s.goal).collect()
}

/// The vial the route's one last-resort mark step names, and its basis.
fn vial(route: &Route) -> (String, String) {
    let step = route.steps.iter().find(|s| s.goal == Goal::LastResort).expect("a mark step");
    let Some(Odds::Known { basis, .. }) = &step.odds else {
        panic!("{:?}", step.odds)
    };
    (step.action.as_ref().unwrap().uses.clone(), basis.clone())
}

fn refused(it: &Item, list: &[Target]) -> String {
    match loaded().plan_with(it, list, &[], ON) {
        Err(Refusal::TargetNotValid { mod_id, why }) => format!("{mod_id}: {why}"),
        other => panic!("not refused as a target: {:?}", other.map(|p| p.targets)),
    }
}

/// The picker's reason for `id`; `None` when it can be chosen.
fn picker(it: &Item, list: &[Target], id: &str) -> Option<String> {
    bloodforged_choices(it, list)
        .into_iter()
        .find(|c| c.mod_id == id)
        .unwrap_or_else(|| panic!("no row for {id}"))
        .why_not
}

#[test]
fn a_bloodforged_modifier_can_be_a_target() {
    let it = ready_amulet();
    let list = with_mana(UNLEASH);
    let planned = plan(&it, &list, &[]);
    let info = &planned.targets[1];
    assert_eq!((info.mod_id.as_str(), info.side), (UNLEASH, Kind::Suffix));
    assert!(info.is_bloodforged() && !planned.targets[0].is_bloodforged());
    // No tier, so no floor: one asked for changes nothing.
    assert_eq!((info.floor, info.best_tier, info.flexible), (0, 0, false));
    assert_eq!(info.lines, ["Grants Skill: Unleash"]);
    let floored = [Target::new(MANA, Some(6)), Target::new(UNLEASH, Some(1))];
    assert_eq!(plan(&it, &floored, &[]).targets, planned.targets);

    // Only a Bloodmark and the forge place it, though a suffix slot is free
    // for an add, a desecration or an essence.
    let clean = route(&planned, CLEAN);
    assert_eq!(goals(clean), [Goal::LastResort, Goal::Forge]);
    for r in planned.routes.iter().filter(|r| r.order == Order::State) {
        for step in r.steps.iter().filter(|s| s.goal != Goal::Forge) {
            assert!(!step.targets.iter().any(|t| t == UNLEASH), "{}: {}", r.blueprint, step.id);
        }
    }
    // A listed blueprint has no such step, and says so.
    let listed = engine(&["gear/fill-desecrate-exalt/fill-desecrate-exalt.toml"]);
    let more = targets(&[(MANA, Some(6)), (FIRE, Some(4)), (UNLEASH, None)]);
    let planned = listed.plan_with(&amulet(&[P_MANA, S_FIRE, S_COLD]), &more, &[], ON).unwrap();
    assert!(planned.routes.is_empty());
    assert_eq!(
        planned.rejected[0].reason,
        Rejection::BloodforgedTargetUnplaced { target: UNLEASH.to_string() }
    );

    // Choosing it is what turns last resort on; off, the step says why there
    // is no route.
    assert!(needs_last_resort(&it, &list) && !needs_last_resort(&it, &list[..1]));
    let off = loaded().plan_with(&it, &list, &[], OFF).unwrap();
    assert!(!off.routes.iter().any(|r| r.blueprint == CLEAN));
    assert!(why(&off, CLEAN).contains("the craft's last-resort switch is off"), "{}", why(&off, CLEAN));

    // Every row of the picker, with its text, and nothing against any.
    let rows = bloodforged_choices(&it, &list[..1]);
    assert_eq!(rows.len(), 9);
    assert!(rows.iter().all(|r| r.why_not.is_none() && !r.lines.is_empty()), "{rows:?}");
}

#[test]
fn a_bloodforged_target_needs_item_level_65_and_a_vial_class() {
    let list = targets(&[(MANA, Some(5)), (RESERVATION, None)]);
    let low = ring(64, &[R_MANA, S_COLD]);
    let said = refused(&low, &list);
    assert!(said.contains(RESERVATION) && said.contains("item level 65"), "{said}");
    assert_eq!(picker(&low, &list[..1], RESERVATION).map(|w| w.contains("65")), Some(true));
    // The control: one level more.
    let fits = ring(65, &[R_MANA, S_COLD]);
    assert_eq!(goals(route(&plan(&fits, &list, &[]), CLEAN)), [Goal::LastResort, Goal::Forge]);
    assert_eq!(picker(&fits, &list[..1], RESERVATION), None);
    // A level the text does not give is not a level that fits.
    let unknown = text("Rings", "Amethyst Ring", "", &[R_MANA, S_COLD]);
    assert!(picker(&unknown, &list[..1], RESERVATION).is_some_and(|w| w.contains("item level")));

    // A class with no Bloodvial lists none, and another class's is none of
    // its own.
    let jewel = text("Jewels", "Ruby", &at(82), &[]);
    assert_eq!(bloodforged_choices(&jewel, &[]), []);
    assert!(refused(&jewel, &targets(&[(RESERVATION, None)])).contains("Jewels"));
    assert!(refused(&ready_amulet(), &with_mana(RESERVATION)).contains("Amulets"));

    // One the item's own base does not list.
    let data = class_data_by_name("Body Armours").unwrap();
    let base = data.bases.iter().find(|b| b.variant == "int").unwrap();
    let robe = text("Body Armours", &base.name, &at(82), &[]);
    assert_eq!(variant_of(&robe).unwrap().1, "int");
    let not_here = data.bloodforged.iter().find(|m| !m.variants.iter().any(|v| v == "int")).unwrap();
    assert!(refused(&robe, &targets(&[(&not_here.id, None)])).contains("`int`"));
    let rows = bloodforged_choices(&robe, &[]);
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.mod_id != not_here.id));
}

#[test]
fn one_bloodforged_target_per_craft() {
    let it = ready_amulet();
    let two = targets(&[(MANA, Some(6)), (UNLEASH, None), (IMPURITY, None)]);
    let said = refused(&it, &two);
    assert!(said.contains("one Bloodmark") && said.contains(UNLEASH), "{said}");
    let one = &two[..2];
    for row in bloodforged_choices(&it, one) {
        if row.mod_id == UNLEASH {
            assert_eq!(row.why_not, None);
        } else {
            let said = row.why_not.expect("another is chosen");
            assert!(said.contains("one Bloodmark") && said.contains("Unleash"), "{said}");
        }
    }

    // Nor beside a target of its family: one item never holds both.
    for list in [[(WARCRY_LEVEL, None), (MELEE, Some(2))], [(MELEE, Some(2)), (WARCRY_LEVEL, None)]] {
        let said = refused(&it, &targets(&list));
        assert!(said.contains(list[0].0) && said.contains("family"), "{said}");
    }
    let said = picker(&it, &targets(&[(MELEE, Some(2))]), WARCRY_LEVEL).unwrap();
    assert!(said.contains("Level of all Melee Skills") && said.contains("family-excludes"), "{said}");
    assert_eq!(picker(&it, &targets(&[(MELEE, Some(2))]), UNLEASH), None);

    // Nor on an item with another fractured modifier.
    let mana = P_MANA.replace("{ Prefix", "{ Fractured Prefix");
    let fractured = amulet(&[&mana, S_COLD]);
    let said = picker(&fractured, &[], UNLEASH).unwrap();
    assert!(said.contains("fractured") && said.contains("maximum Mana"), "{said}");
    let planned = plan(&fractured, &with_mana(UNLEASH), &[]);
    assert!(planned.routes.is_empty());
    assert!(why(&planned, CLEAN).contains("fractured"), "{}", why(&planned, CLEAN));
}

#[test]
fn the_bloodforged_target_is_marked_last_then_forged() {
    let engine = loaded();
    // With an ordinary target missing, that one is placed first, on every
    // route there is.
    let list = targets(&[(MANA, Some(6)), (UNLEASH, None), (LIFE, Some(6))]);
    let planned = plan(&ready_amulet(), &list, &[]);
    let state: Vec<&Route> = planned.routes.iter().filter(|r| r.order == Order::State).collect();
    assert!(state.len() > 1, "{:?}", planned.rejected);
    for r in state {
        let all = goals(r);
        let mark = all.iter().position(|g| *g == Goal::LastResort).expect("a mark step");
        assert_eq!(all[mark..], [Goal::LastResort, Goal::Forge], "{}", r.blueprint);
        assert!(mark > 0, "{}: {all:?}", r.blueprint);
    }

    // Guided, from the unwanted suffix to the forge and either way out.
    let list = with_mana(UNLEASH);
    let (before, marked, forged) = (
        ready_amulet(),
        amulet(&[P_MANA, S_RITHVA]),
        amulet(&[P_MANA, S_UNLEASH]),
    );
    let started = engine.start_with(CLEAN, &before, &list, &[], ON).unwrap();
    let mut guide = started.guide;
    let step = next_step(&started.next);
    assert_eq!((step.goal, step.side, &step.awaits), (Goal::LastResort, Some(Side::Suffix), &vec![UNLEASH.to_string()]));
    let mark = step.last_resort.as_ref().unwrap();
    assert_eq!((mark.leaves, mark.side, mark.target.as_str()), (MarkKind::Bloodmark, Side::Suffix, UNLEASH));
    assert_eq!(mark.lines, ["+17(16-20)% to Cold Resistance"]);
    assert_eq!(mark.target_lines, ["Grants Skill: Unleash"]);
    assert_eq!(mark.chance.percent(), None);
    for said in ["gone the moment it is marked", "Bloodmark", "Grants Skill: Unleash", "not known", SPLIT] {
        assert!(mark.warning.contains(said), "{said}: {}", mark.warning);
    }
    assert!(mark.miss.contains("the craft has failed"));

    let outcome = observe(engine, &mut guide, &before, &marked);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    let step = next_step(&outcome.next);
    assert_eq!((step.goal, step.miss, step.awaits.len()), (Goal::Forge, Some(StepMiss::Failed), 1));
    assert!(step.forge.as_ref().unwrap().warning.contains("the craft has failed"));

    let mut missed = guide.clone();
    let outcome = observe(engine, &mut guide, &marked, &forged);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    assert_eq!((outcome.gained.len(), outcome.next, guide.status), (1, Next::Done, Status::Done));

    let outcome = observe(engine, &mut missed, &marked, &amulet(&[P_MANA, S_IMPURITY]));
    assert_eq!(outcome.result, OutcomeKind::Miss, "{:?}", outcome.reasons);
    let Next::Stuck { failed, .. } = &outcome.next else {
        panic!("{:?}", outcome.next)
    };
    assert!(failed.concat().contains("the craft failed"), "{failed:?}");

    // The suffix of the target's family goes first, not the first listed:
    // beside it the forge never gives the target.
    let planned = plan(&amulet(&[P_MANA, S_COLD, S_MELEE]), &with_mana(WARCRY_LEVEL), &[]);
    let mark = route(&planned, CLEAN).steps[0].last_resort.as_ref().unwrap();
    assert_eq!(mark.lines, ["+2 to Level of all Melee Skills"]);
    // A Bloodmark beside it awaits nothing, and the reason names what is in
    // the way.
    let planned = plan(&amulet(&[P_MANA, S_RITHVA, S_MELEE]), &with_mana(WARCRY_LEVEL), &[]);
    let said = why(&planned, CLEAN);
    for part in ["+2 to Level of all Melee Skills", "the forge cannot give", "family-excludes"] {
        assert!(said.contains(part), "{part}: {said}");
    }

    // The other vial used than the step names: the item is marked, and no
    // route is left, which the guide says rather than going on to the forge.
    let list = with_mana(WARCRY_LEVEL);
    let mut guide = engine.start_with(CLEAN, &before, &list, &[], ON).unwrap().guide;
    let outcome = observe(engine, &mut guide, &before, &amulet(&[P_MANA, S_SEVIRA]));
    let Next::Stuck { failed, .. } = &outcome.next else {
        panic!("{:?}", outcome.next)
    };
    assert!(failed.concat().contains("a Bloodmark that cannot become"), "{failed:?}");

    // Two suffixes of its family: marking one leaves the other, so neither is
    // marked, and the reason names both.
    let spell = S_MELEE.replace("Dueling", "the Enchanter").replace("Melee", "Spell");
    let planned = plan(&amulet(&[P_MANA, S_MELEE, &spell]), &with_mana(WARCRY_LEVEL), &[]);
    let said = why(&planned, CLEAN);
    let both = "`+2 to Level of all Melee Skills` and `+2 to Level of all Spell Skills` are on the item";
    assert!(said.contains(both), "{said}");

    // While it is missing a recovery mark takes no Bloodvial: the item holds
    // one Bloodmark, and that one is for the target.
    let list = targets(&[(MANA, Some(5)), (RESERVATION, None), (FIRE, Some(4)), (SKILL_SPEED, None)]);
    let miss = ring(82, &[R_MANA, S_FIRE, S_WRONG]);
    let golds = blocked(&["vermilion-gold", "auric-gold", "eternal-gold"]);
    let both = Switches { marks: true, ..ON };
    let first = |list: &[Target]| {
        let planned = engine.plan_with(&miss, list, &golds, both).unwrap();
        let step = route(&planned, CLEAN).steps[0].clone();
        (step.goal, step.action.unwrap().uses)
    };
    assert_ne!(first(&list).1, RITHVA);
    let without = [list[0].clone(), list[2].clone(), list[3].clone()];
    assert_eq!(first(&without), (Goal::Mark, RITHVA.to_string()));
}

#[test]
fn a_bloodforged_forge_has_unknown_odds_and_says_why() {
    let prices = PriceBook::new(BTreeMap::from([(RITHVA.to_string(), 3.0)])).unwrap();
    let on_ring = targets(&[(MANA, Some(5)), (RESERVATION, None)]);
    for (it, list, count, split) in [
        (ready_amulet(), with_mana(UNLEASH), "9", true),
        (ring(82, &[R_MANA, S_COLD]), on_ring, "5", false),
    ] {
        let planned = plan(&it, &list, &[]);
        let route = route(&planned, CLEAN);
        let forge = route.steps.last().unwrap();
        let Some(Odds::Unknown { reason }) = &forge.odds else {
            panic!("{:?}", forge.odds)
        };
        assert!(reason.contains("no weights for the Bloodforged modifiers"), "{reason}");
        assert!(reason.contains(count), "{reason}");
        assert_eq!(reason.contains(SPLIT), split, "{reason}");
        // The forge step's own line of the Bloodmark says the same.
        let [mark] = forge.forge.as_ref().unwrap().marks.as_slice() else {
            panic!("one mark")
        };
        assert!(mark.unknown.as_ref().unwrap().contains(count));
        assert!(mark.likely.is_empty() && mark.pool.is_some());

        // So the route's chance is unknown from that step, and its cost is
        // the partial total up to it.
        let unknown = route.chance.unknown.as_ref().unwrap();
        assert_eq!(unknown.step.as_deref(), Some("forge"));
        assert_eq!((route.chance.chance, &route.chance.uses), (None, &None));
        assert_eq!(route.chance.partial, Some(BTreeMap::from([(RITHVA.to_string(), 1.0)])));
        let cost = route_cost(&route.chance, &prices, None);
        assert_eq!((cost.attempt, cost.per_item), (Some(3.0), None));
    }

    // Beside a target left to a Forgemark the forge has two unknowns, and
    // names both.
    let full = [
        R_MANA,
        "{ Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }\n+150(142-174) to Evasion Rating\n",
        "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n",
        S_COLD,
    ];
    let list = targets(&[
        (MANA, Some(5)),
        (LIFE, Some(4)),
        ("prefix-to-accuracy-rating", Some(3)),
        (RESERVATION, None),
    ]);
    let planned = plan(&ring(82, &full), &list, &[]);
    let route = route(&planned, CLEAN);
    assert_eq!(goals(route), [Goal::LastResort, Goal::LastResort, Goal::Forge]);
    let leaves = |i: usize| route.steps[i].last_resort.as_ref().unwrap().leaves;
    assert_eq!((leaves(0), leaves(1)), (MarkKind::Forgemark, MarkKind::Bloodmark));
    let Some(Odds::Unknown { reason }) = &route.steps[2].odds else {
        panic!("{:?}", route.steps[2].odds)
    };
    for part in ["2 targets wait for one forge", "no weights for the Bloodforged modifiers"] {
        assert!(reason.contains(part), "{part}: {reason}");
    }
}

#[test]
fn the_forged_amulet_holds_its_bloodforged_target() {
    let engine = loaded();
    let forged = parse(&real_text("amulets-magic-bloodforged-advanced.txt"));
    let list = targets(&[(UNLEASH, None)]);
    let planned = plan(&forged, &list, &[]);
    for r in planned.routes.iter().filter(|r| r.order == Order::State) {
        assert!(r.steps.is_empty(), "{}: {:?}", r.blueprint, goals(r));
    }
    let started = engine.start_with("magic-augment-essence", &forged, &list, &[], ON).unwrap();
    assert_eq!(started.next, Next::Done);
    // It is fractured itself, and that is no reason against it.
    assert_eq!(picker(&forged, &[], UNLEASH), None);
    // Another one is out of reach: nothing beside it can be marked.
    let said = picker(&forged, &[], IMPURITY).unwrap();
    assert!(said.contains("Grants Skill: Unleash"), "{said}");
    let planned = plan(&forged, &targets(&[(IMPURITY, None)]), &[]);
    assert!(planned.routes.is_empty());

    // The owner's amulet before the forge, and after.
    let marked = parse(&real_text("amulets-magic-bloodmark-advanced.txt"));
    let started = engine.start_with("magic-augment-essence", &marked, &list, &[], ON).unwrap();
    let mut guide = started.guide;
    assert_eq!(next_step(&started.next).goal, Goal::Forge);
    let outcome = observe(engine, &mut guide, &marked, &forged);
    assert_eq!((outcome.result, outcome.next), (OutcomeKind::Hit, Next::Done));

    // What a Bloodforged modifier on the item keeps out of an add's pool is
    // not established, so the add's odds stay unknown and say so.
    let list = targets(&[(UNLEASH, None), (MANA, Some(2))]);
    let started = engine.start_with("magic-augment-essence", &forged, &list, &[], ON).unwrap();
    let step = next_step(&started.next);
    let Some(Odds::Unknown { reason }) = &step.odds else {
        panic!("{:?}", step.odds)
    };
    assert!(reason.contains("Bloodforged") && reason.contains("not established"), "{reason}");
}

#[test]
fn an_amulet_target_only_one_vial_gives_refuses_the_other_vial() {
    for (ids, gives, other, other_mark) in [
        (ONLY_RITHVA, RITHVA, SEVIRA, S_SEVIRA),
        (ONLY_SEVIRA, SEVIRA, RITHVA, S_RITHVA),
    ] {
        for id in ids {
            let list = with_mana(id);
            let planned = plan(&ready_amulet(), &list, &[]);
            let (uses, basis) = vial(route(&planned, CLEAN));
            assert_eq!(uses, gives, "{id}");
            assert!(basis.contains(SPLIT), "{basis}");
            // The other vial blocked changes nothing.
            let planned = plan(&ready_amulet(), &list, &blocked(&[other]));
            assert_eq!(vial(route(&planned, CLEAN)).0, gives, "{id}");
            // Its own blocked: no route, and the reason names it.
            let planned = plan(&ready_amulet(), &list, &blocked(&[gives]));
            assert!(planned.routes.is_empty(), "{id}");
            let said = why(&planned, CLEAN);
            let name = if gives == RITHVA { "Bloodvial of Rithva" } else { "Bloodvial of Sevira" };
            for part in ["only", name, "blocked", SPLIT] {
                assert!(said.contains(part), "{id}: {part}: {said}");
            }
            // A Bloodmark the other vial left can never become it.
            let planned = plan(&amulet(&[P_MANA, other_mark, S_COLD]), &list, &[]);
            assert!(planned.routes.is_empty(), "{id}");
            assert!(why(&planned, CLEAN).contains("one Bloodmark"), "{}", why(&planned, CLEAN));
        }
    }
}

#[test]
fn an_amulet_target_either_vial_gives_uses_the_other_when_one_is_blocked() {
    for id in EITHER {
        for (closed, uses) in [(RITHVA, SEVIRA), (SEVIRA, RITHVA)] {
            let planned = plan(&ready_amulet(), &with_mana(id), &blocked(&[closed]));
            assert_eq!(vial(route(&planned, CLEAN)).0, uses, "{id}, {closed} blocked");
        }
        let planned = plan(&ready_amulet(), &with_mana(id), &blocked(&[RITHVA, SEVIRA]));
        assert!(planned.routes.is_empty(), "{id}");
        // A mark either vial left awaits it.
        for mark in [S_RITHVA, S_SEVIRA] {
            let planned = plan(&amulet(&[P_MANA, mark]), &with_mana(id), &[]);
            assert_eq!(goals(route(&planned, CLEAN)), [Goal::Forge], "{id}");
        }
    }
}

#[test]
fn an_amulet_target_either_vial_gives_prefers_the_vial_its_tags_point_to() {
    let on_ring = targets(&[(MANA, Some(5)), (RESERVATION, None)]);
    for (id, uses) in [
        (BLOOD_GROUND, SEVIRA),
        (SPELLSLINGER, RITHVA),
        (SIGIL, RITHVA),
        // Both tags: the catalogue's order.
        (UNLEASH, RITHVA),
        (IMPURITY, RITHVA),
    ] {
        let planned = plan(&ready_amulet(), &with_mana(id), &[]);
        let (got, basis) = vial(route(&planned, CLEAN));
        assert_eq!(got, uses, "{id}");
        assert!(basis.contains("Bloodmark") && basis.contains(SPLIT), "{basis}");
    }
    // A class one vial names has no split to name.
    let planned = plan(&ring(82, &[R_MANA, S_COLD]), &on_ring, &[]);
    let (got, basis) = vial(route(&planned, CLEAN));
    assert_eq!(got, RITHVA);
    assert!(!basis.contains("bloodforged-vial-split"), "{basis}");
}

#[test]
fn an_amulet_vial_may_give_seven_bloodforged_modifiers() {
    for (mark, vial) in [(S_RITHVA, RITHVA), (S_SEVIRA, SEVIRA)] {
        let planned = plan(&amulet(&[P_MANA, mark]), &with_mana(UNLEASH), &[]);
        let forge = route(&planned, CLEAN).steps[0].forge.as_ref().unwrap();
        let mark = &forge.marks[0];
        assert_eq!((mark.mark.currency.as_deref(), mark.pool), (Some(vial), Some(7)));
        let why = mark.unknown.as_ref().unwrap();
        for part in ["9 of them on Amulets", "may give 7", SPLIT] {
            assert!(why.contains(part), "{part}: {why}");
        }
    }
    // The control: a ring's one vial gives every one the class has.
    let list = targets(&[(MANA, Some(5)), (RESERVATION, None)]);
    let planned = plan(&ring(82, &[R_MANA, S_RITHVA]), &list, &[]);
    let forge = route(&planned, CLEAN).steps[0].forge.as_ref().unwrap();
    assert_eq!(forge.marks[0].pool, Some(5));
}

#[test]
fn a_bloodforged_target_with_no_suffix_to_mark_says_why() {
    let list = targets(&[(MANA, Some(6)), (FIRE, Some(4)), (COLD, Some(6)), (UNLEASH, None)]);
    let full = plan(&amulet(&[P_MANA, S_FIRE, S_COLD, S_UPGRADING]), &list, &[]);
    assert!(!full.routes.iter().any(|r| r.order == Order::State));
    let said = why(&full, CLEAN);
    assert!(said.contains("a Bloodvial replaces a suffix, and the item has none to give"), "{said}");

    // With a free slot any suffix is added there first, and then marked.
    let open = amulet(&[P_MANA, S_FIRE]);
    let list = targets(&[(MANA, Some(6)), (FIRE, Some(4)), (UNLEASH, None)]);
    let planned = plan(&open, &list, &[]);
    let clean = route(&planned, CLEAN);
    assert_eq!(goals(clean), [Goal::Fill, Goal::LastResort, Goal::Forge]);
    let fill = &clean.steps[0];
    assert_eq!((fill.id.as_str(), fill.side), ("fill-to-mark", Some(Side::Suffix)));
    assert_eq!(fill.action.as_ref().unwrap().omens, ["omen-of-dextral-exaltation"]);
    assert!(clean.steps[1].last_resort.as_ref().unwrap().lines.is_empty());

    // Without the omen an exalt could land on the prefix side.
    let planned = plan(&open, &list, &blocked(&["omen-of-dextral-exaltation"]));
    assert!(planned.routes.is_empty());
    assert!(why(&planned, CLEAN).contains("fill-to-mark"), "{}", why(&planned, CLEAN));
}

/// The Bloodforged modifiers that grant a skill share the family
/// `GrantedSkill`, which no other modifier has: beside one an item may hold
/// anything else, and only a second Bloodforged target is refused.
#[test]
fn a_granted_skill_excludes_no_other_modifier() {
    let mut granted = 0;
    for class in &ch_engine::ch_data::index().classes {
        let data = class_data_by_name(&class.class).unwrap();
        let has = |family: &[String]| family.iter().any(|f| f == "GrantedSkill");
        granted += data.bloodforged.iter().filter(|m| has(&m.family)).count();
        let others: Vec<&str> = data.mods.iter().filter(|m| has(&m.family)).map(|m| m.id.as_str()).collect();
        assert!(others.is_empty(), "{}: {others:?}", class.class);
    }
    assert!(granted >= 10, "{granted}");

    // Every ordinary, desecrated or essence suffix of an amulet can be a
    // target beside it.
    let it = ready_amulet();
    let data = class_data_by_name("Amulets").unwrap();
    let mut beside = 0;
    for m in data.mods.iter().filter(|m| m.kind == Kind::Suffix && !m.tiers_on("all").is_empty()) {
        assert_eq!(picker(&it, &targets(&[(&m.id, None)]), UNLEASH), None, "{}", m.id);
        beside += 1;
    }
    assert!(beside > 20, "{beside}");
    let said = picker(&it, &targets(&[(UNLEASH, None)]), IMPURITY).unwrap();
    assert!(said.contains("one Bloodmark") && !said.contains("family"), "{said}");
}

/// Shields, bucklers, foci and sceptres have Bloodforged modifiers since the
/// game's patch 1.0.1: one is a target there, marked with the class's one
/// vial and forged.
#[test]
fn a_shield_a_focus_and_a_sceptre_take_a_bloodforged_target() {
    const LIFE_T11: &str = "{ Prefix Modifier \"Hale\" (Tier: 11) — Life }\n+15(10-19) to maximum Life\n";
    const MANA_T11: &str = "{ Prefix Modifier \"Beryl\" (Tier: 11) — Mana }\n+12(10-14) to maximum Mana\n";
    const STR: &str = "{ Suffix Modifier \"of the Brute\" (Tier: 8) — Attribute }\n+6(5-8) to Strength\n";
    const INT: &str = "{ Suffix Modifier \"of the Pupil\" (Tier: 8) — Attribute }\n+6(5-8) to Intelligence\n";
    const TOTEMS: &str = "bloodforged-suffix-to-maximum-number-of-summoned-totems";
    const PUPPET: &str = "bloodforged-suffix-increased-effect-of-puppet-master";
    for (class, base, mods, kept, target, rows, uses) in [
        ("Targes", "Aureate Targe", [LIFE_T11, STR], LIFE, TOTEMS, 4, "bloodvial-of-eldra"),
        ("Foci", "Antler Focus", [MANA_T11, INT], MANA, TOTEMS, 3, "bloodvial-of-eldra"),
        ("Sceptres", "Aromatic Sceptre", [MANA_T11, INT], MANA, PUPPET, 2, "bloodvial-of-komaki"),
    ] {
        let it = text(class, base, &at(82), &mods);
        let list = targets(&[(kept, Some(11)), (target, None)]);
        assert_eq!(bloodforged_choices(&it, &list[..1]).len(), rows, "{class}");
        assert_eq!(picker(&it, &list[..1], target), None, "{class}");
        let planned = plan(&it, &list, &[]);
        let clean = route(&planned, CLEAN);
        assert_eq!(goals(clean), [Goal::LastResort, Goal::Forge], "{class}");
        assert_eq!(vial(clean).0, uses, "{class}");
        // The class's one vial blocked, nothing gives it.
        let planned = plan(&it, &list, &blocked(&[uses]));
        assert!(!planned.routes.iter().any(|r| r.order == Order::State), "{class}");
    }
}

/// The Bloodforged maximum Block chance and Ulaman's desecrated one share a
/// family, so one shield never has both: chosen together they are refused,
/// and an Ulaman suffix on the item is the one to mark.
#[test]
fn a_forged_block_chance_is_refused_beside_ulamans() {
    const FORGED: &str = "bloodforged-suffix-to-maximum-block-chance";
    const ULAMANS: &str = "desecrated-suffix-to-maximum-block-chance";
    const LIFE_T11: &str = "{ Prefix Modifier \"Hale\" (Tier: 11) — Life }\n+15(10-19) to maximum Life\n";
    const STR: &str = "{ Suffix Modifier \"of the Brute\" (Tier: 8) — Attribute }\n+6(5-8) to Strength\n";
    const S_ULAMAN: &str =
        "{ Desecrated Suffix Modifier \"of Ulaman\" (Tier: 1) — Block }\n+2(1-2)% to maximum Block chance\n";
    for (class, base) in [
        ("Tower Shields", "Aged Tower Shield"),
        ("Crest Shields", "Blacksteel Crest Shield"),
        ("Targes", "Aureate Targe"),
        ("Bucklers", "Aegis Buckler"),
    ] {
        let it = text(class, base, &at(82), &[LIFE_T11, STR]);
        let said = picker(&it, &targets(&[(ULAMANS, None)]), FORGED).unwrap();
        assert!(said.contains("family-excludes") && said.contains(ULAMANS), "{class}: {said}");
        let said = refused(&it, &targets(&[(FORGED, None), (ULAMANS, None)]));
        assert!(said.contains(FORGED) && said.contains("family"), "{class}: {said}");
        // Controls: without Ulaman's, and beside another Bloodforged family.
        assert_eq!(picker(&it, &[], FORGED), None, "{class}");
        let totems = "bloodforged-suffix-to-maximum-number-of-summoned-totems";
        assert_eq!(picker(&it, &targets(&[(ULAMANS, None)]), totems), None, "{class}");

        let it = text(class, base, &at(82), &[LIFE_T11, STR, S_ULAMAN]);
        let planned = plan(&it, &targets(&[(LIFE, Some(11)), (FORGED, None)]), &[]);
        let mark = route(&planned, CLEAN).steps[0].last_resort.as_ref().unwrap();
        assert_eq!(mark.lines, ["+2(1-2)% to maximum Block chance"], "{class}");
    }
}
