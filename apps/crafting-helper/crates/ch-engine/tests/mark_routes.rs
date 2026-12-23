//! Forgemarks and Bloodmarks as recovery in the state-ordered routes
//! (docs/models/crafting-slots-spec.md, "Marks as recovery"): the mark step
//! behind the craft's marks switch, the forge step that ends the craft, the
//! guide through both, and the offer. The abstract cases are `tests/slots.rs`'s
//! (`marks_cases_match_the_model_file`); these pin what the case file does not
//! say.
//!
//! Over constructed rings (real affix names, tiers and ranges from the data,
//! the Bloodmark's and the plain Forgemark's measured forms, the Greater and
//! the Perfect one's assumed wording) and the owner's amulet and sword
//! (`ch-item/fixtures/real/`). These marks are not the Mark of the Abyssal
//! Lord.

mod common;

use ch_engine::ch_blueprint::catalogue::MarkKind;
use ch_engine::ch_blueprint::{Goal, Side};
use ch_engine::ch_data::{variant_of, Kind};
use ch_engine::{
    Engine, FreedPlace, Guide, Next, Odds, OutcomeKind, Plan, Route, Status, StepView, Target,
    LIKELY,
};
use ch_item::Item;
use common::{blocked, next_step, observe, parse, real, real_text, shipped, targets};
use serde_json::Value;

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";

const P_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const P_LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n";
const S_FIRE: &str =
    "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance\n";
/// A missed reveal: a revealed desecrated suffix nobody asked for.
const S_WRONG: &str =
    "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";
/// A missed essence: a crafted suffix nobody asked for.
const S_CRAFTED: &str =
    "{ Crafted Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";

/// A missed reveal on the prefix side.
const P_WRONG: &str =
    "{ Desecrated Prefix Modifier \"Amanamu's\" (Tier: 1) — Remnant }\nRemnants you create have 12(8-15)% increased effect\n";
/// A missed essence on the prefix side.
const P_CRAFTED: &str =
    "{ Crafted Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const P_ACCURACY: &str = "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const P_RARITY: &str = "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found\n";
const S_COLD: &str =
    "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
const S_MARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";
const S_PLAIN: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nForgemark — Unscalable Value\n";
/// What Auric Gold leaves, by the assumed wording.
const S_GREATER: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nGreater Forgemark — Unscalable Value\n";
const P_GREATER: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nGreater Forgemark — Unscalable Value\n";
/// What a Bloodmark becomes: a fractured suffix the data does not have.
const S_FORGED: &str =
    "{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\nGrants Skill: Unleash — Unscalable Value\n";

const COLD: &str = "suffix-to-cold-resistance";
const LOW_LIFE_ATTACK: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";

/// A ring's Forgemark currencies, by grade; blocked, a mark step is left with
/// the Bloodvial.
const GOLDS: [&str; 3] = ["vermilion-gold", "auric-gold", "eternal-gold"];

/// The blueprints with a mark and a forge step that start on a rare ring.
const ON_A_RARE: [&str; 4] = [
    "chaos-reroll",
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];

fn ring_at(level: u32, mods: &[&str]) -> Item {
    parse(&format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: {level}\n--------\n{}",
        mods.concat()
    ))
}

/// A rare Amethyst Ring at item level 76 with these explicit modifiers.
fn ring(mods: &[&str]) -> Item {
    ring_at(76, mods)
}

/// The missed reveal: Skill Speed is the one target missing, and the wrong
/// desecrated suffix sits beside a free suffix slot.
fn missed_reveal() -> (Item, Vec<Target>) {
    (
        ring(&[P_MANA, P_LIFE, S_FIRE, S_WRONG]),
        targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5)), (SKILL_SPEED, None)]),
    )
}

/// The missed essence: Essence of Hysteria's suffix is the target, and the
/// item's one crafted place is taken. No target is on the item yet, so the
/// swap is certain wherever its removal lands.
fn missed_essence() -> (Item, Vec<Target>) {
    (ring(&[P_ACCURACY, S_CRAFTED]), targets(&[(REGEN, Some(2))]))
}

/// Every step of a route, the outcomes of a split removal included.
fn every_step<'a>(steps: &'a [StepView], out: &mut Vec<&'a StepView>) {
    for s in steps {
        out.push(s);
        for o in &s.outcomes {
            every_step(&o.steps, out);
        }
    }
}

fn plan(engine: &Engine, it: &Item, list: &[Target]) -> Plan {
    engine.plan(it, list, &[]).unwrap_or_else(|why| panic!("{why}"))
}

/// The missed reveal on the prefix side, its target from the same pool.
fn missed_prefix() -> (Item, Vec<Target>) {
    (
        ring(&[P_MANA, P_WRONG, S_FIRE]),
        targets(&[(MANA, Some(5)), (LOW_LIFE_ATTACK, Some(1)), (FIRE, Some(5))]),
    )
}

/// The routes of [`ON_A_RARE`] with the craft's marks switch on.
fn marked(engine: &Engine, it: &Item, list: &[Target], blocked: &[String]) -> Vec<Route> {
    let plan = engine
        .plan_with_marks(it, list, blocked, true)
        .unwrap_or_else(|why| panic!("{why}"));
    let routes: Vec<Route> = plan
        .routes
        .into_iter()
        .filter(|r| ON_A_RARE.contains(&r.blueprint.as_str()))
        .collect();
    assert_eq!(routes.len(), ON_A_RARE.len(), "{:?}", plan.rejected);
    routes
}

fn goals(route: &Route) -> Vec<Goal> {
    assert!(route.complete, "{}", route.blueprint);
    route.steps.iter().map(|s| s.goal).collect()
}

/// Why the route passed over its mark step: it plans none.
fn why_not_marked(route: &Route) -> &str {
    assert!(!goals(route).contains(&Goal::Mark), "{}: {:?}", route.blueprint, goals(route));
    let skipped = route.skipped.iter().find(|s| s.step == "mark-missed");
    &skipped.unwrap_or_else(|| panic!("{}: {:?}", route.blueprint, route.skipped)).why
}

/// The mark steps' currencies of `route`.
fn mark_currencies(route: &Route) -> Vec<&str> {
    let marks = route.steps.iter().filter(|s| s.goal == Goal::Mark);
    marks.map(|s| s.action.as_ref().unwrap().uses.as_str()).collect()
}

/// A guide with the switch on, and its first step.
fn start_marked(engine: &Engine, it: &Item, list: &[Target]) -> (Guide, StepView) {
    let started = engine
        .start_with_marks("rare-clean-then-slam", it, list, &[], true)
        .unwrap_or_else(|e| panic!("{e}"));
    let step = next_step(&started.next).clone();
    (started.guide, step)
}

/// Baseline, green before the steps exist and after: with the marks switch
/// off (`plan`, `start`, `remainder` and `observe` as they are), nothing on
/// an item without a Forgemark or Bloodmark names a mark step, a forge step
/// or a mark currency, taken or passed over.
#[test]
fn marks_off_never_plans_a_mark_step_baseline() {
    let engine = shipped();
    let mut routes = 0;
    for (it, list) in [missed_reveal(), missed_essence()] {
        let plan = plan(&engine, &it, &list);
        assert!(!plan.routes.is_empty(), "{:?}", plan.rejected);
        for route in &plan.routes {
            routes += 1;
            let mut steps = Vec::new();
            every_step(&route.steps, &mut steps);
            assert!(!steps.is_empty());
            let started = engine.start(&route.blueprint, &it, &list, &[]).unwrap();
            let remainder = engine.remainder(&started.guide, &it).unwrap();
            assert_eq!(remainder.steps, route.steps);

            // The notes are the blueprint's prose; everything else says
            // nothing of marks.
            for mut value in [
                serde_json::to_value(route).unwrap(),
                serde_json::to_value(&remainder).unwrap(),
                serde_json::to_value(&started.guide).unwrap(),
                serde_json::to_value(&started.next).unwrap(),
            ] {
                if let Some(fields) = value.as_object_mut() {
                    fields.insert("notes".to_string(), Value::Null);
                }
                let text = value.to_string().to_lowercase();
                for word in ["mark-missed", "\"mark\"", "forge", "bloodvial", "bloodmark", "marks"] {
                    assert!(!text.contains(word), "{}: `{word}` in {text}", route.blueprint);
                }
            }
        }
        // The rejected ones say nothing of marks either.
        let rejected = serde_json::to_string(&plan.rejected).unwrap().to_lowercase();
        assert!(!rejected.contains("mark") && !rejected.contains("forge"), "{rejected}");
    }
    assert!(routes >= 6, "{routes} routes");
}

#[test]
fn a_wrong_revealed_suffix_is_marked_then_desecrated_again() {
    let engine = shipped();
    let (it, list) = missed_reveal();
    for route in marked(&engine, &it, &list, &[]) {
        assert_eq!(
            goals(&route),
            [Goal::Mark, Goal::Desecrate, Goal::Reveal, Goal::Forge],
            "{}",
            route.blueprint
        );
        let step = &route.steps[0];
        assert_eq!((step.id.as_str(), step.side), ("mark-missed", Some(Side::Suffix)));
        let action = step.action.as_ref().unwrap();
        assert_eq!((action.currency.as_str(), action.uses.as_str()), ("auric-gold", "auric-gold"));
        assert_eq!(action.name, "Auric Gold");
        assert!(action.omens.is_empty() && !action.removes);
        assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0));
        let marking = step.marking.as_ref().expect("what it marks");
        assert_eq!((marking.leaves, marking.side), (MarkKind::Forgemark, Side::Suffix));
        assert_eq!(marking.frees, FreedPlace::Desecrated);
        assert_eq!(marking.lines, ["10(8-12)% increased Cooldown Recovery Rate"]);
        assert!(route.steps[1..].iter().all(|s| s.marking.is_none()));
        // Off, Omen of Light takes the wrong modifier.
        let off = plan(&engine, &it, &list);
        let off = off.routes.iter().find(|r| r.blueprint == route.blueprint).unwrap();
        assert_eq!(goals(off), [Goal::RemoveDesecrated, Goal::Desecrate, Goal::Reveal]);
    }

    // The guide takes the mark in the wrong modifier's place, and the bone
    // is next.
    let (guide, step) = start_marked(&engine, &it, &list);
    assert!(guide.marks);
    assert_eq!(step.goal, Goal::Mark);
    let after = ring(&[P_MANA, P_LIFE, S_FIRE, S_GREATER]);
    let mut observed = guide.clone();
    let outcome = observe(&engine, &mut observed, &it, &after);
    assert_eq!((outcome.result, outcome.reasons.as_slice()), (OutcomeKind::Hit, &[] as &[String]));
    assert_eq!(next_step(&outcome.next).goal, Goal::Desecrate);
    // Anything else is unexpected: a mark in another modifier's place, a
    // mark beside the wrong modifier, another modifier in its place, and a
    // mark of another kind or grade than the step's currency leaves.
    for (what, other) in [
        ("another modifier marked", ring(&[P_MANA, P_LIFE, S_WRONG, S_GREATER])),
        ("nothing marked", ring(&[P_MANA, P_LIFE, S_FIRE, S_WRONG, S_GREATER])),
        ("a Bloodmark", ring(&[P_MANA, P_LIFE, S_FIRE, S_MARK])),
        ("another grade", ring(&[P_MANA, P_LIFE, S_FIRE, S_PLAIN])),
        ("no mark", ring(&[P_MANA, P_LIFE, S_FIRE, S_COLD])),
        ("only removed", ring(&[P_MANA, P_LIFE, S_FIRE])),
    ] {
        let outcome = observe(&engine, &mut guide.clone(), &it, &other);
        assert_eq!(outcome.result, OutcomeKind::Unexpected, "{what}");
        assert!(!outcome.reasons.is_empty(), "{what}");
    }
}

#[test]
fn a_missed_essence_suffix_is_marked_then_the_essence_is_used_again() {
    let engine = shipped();
    let (it, list) = missed_essence();
    for route in marked(&engine, &it, &list, &[]) {
        assert_eq!(goals(&route), [Goal::Mark, Goal::AddWanted, Goal::Forge], "{}", route.blueprint);
        let marking = route.steps[0].marking.as_ref().unwrap();
        assert_eq!((marking.frees, marking.side), (FreedPlace::Crafted, Side::Suffix));
        let swap = &route.steps[1];
        assert_eq!(swap.action.as_ref().unwrap().uses, "essence-of-hysteria");
        // Its removal takes the prefix or the mark.
        assert_eq!(swap.odds.as_ref().and_then(Odds::percent), Some(100.0));
        let loss = swap.mark_loss.as_ref().expect("the swap may take the mark");
        assert_eq!((loss.marks.len(), loss.of), (1, 2));
        let Odds::Known { basis, .. } = &loss.odds else {
            panic!("{:?}", loss.odds)
        };
        assert!(basis.contains("swap-removal-takes-mark"), "{basis}");
    }
    // Beside a target the plain swap could take it as well as the mark. With
    // Omen of Dextral Crystallisation (since 2026-12-23) the mark is all its
    // removal can take: the swap is certain, and no mark is left to forge.
    let it = ring(&[P_MANA, S_CRAFTED]);
    let list = targets(&[(MANA, Some(5)), (REGEN, Some(2))]);
    for route in marked(&engine, &it, &list, &[]) {
        assert_eq!(goals(&route), [Goal::Mark, Goal::AddWanted], "{}", route.blueprint);
        let swap = &route.steps[1];
        let omens = &swap.action.as_ref().unwrap().omens;
        assert_eq!(omens, &["omen-of-dextral-crystallisation"], "{}", route.blueprint);
        assert_eq!(swap.odds.as_ref().and_then(Odds::percent), Some(100.0));
        let loss = swap.mark_loss.as_ref().expect("the swap takes the mark");
        assert_eq!((loss.marks.len(), loss.of), (1, 1));
    }
    // With the omens blocked only the chaos reroll uses the swap at all
    // ("Safe swaps"), so on the others the freed place would serve no step.
    let omens = ["omen-of-sinistral-crystallisation", "omen-of-dextral-crystallisation"]
        .map(String::from);
    for route in marked(&engine, &it, &list, &omens) {
        if route.blueprint == "chaos-reroll" {
            assert_eq!(route.steps[0].goal, Goal::Mark);
            continue;
        }
        let why = why_not_marked(&route);
        assert!(why.contains("no step could use the freed place"), "{why}");
    }
}

#[test]
fn a_mark_step_needs_room_on_its_side() {
    let engine = shipped();
    let list = targets(&[
        (MANA, Some(5)),
        (LIFE, Some(4)),
        (FIRE, Some(5)),
        (COLD, Some(5)),
        (SKILL_SPEED, None),
    ]);
    // Three suffixes: the mark would keep the slot Skill Speed needs.
    let full = ring(&[P_MANA, P_LIFE, S_FIRE, S_COLD, S_WRONG]);
    for route in marked(&engine, &full, &list, &[]) {
        let why = why_not_marked(&route);
        assert!(why.contains("the suffix side keeps no room"), "{why}");
        assert_eq!(route.steps[0].goal, Goal::RemoveDesecrated);
    }
    // Control: without the Cold target its slot is free.
    let (it, list) = missed_reveal();
    for route in marked(&engine, &it, &list, &[]) {
        assert_eq!(route.steps[0].goal, Goal::Mark);
    }
}

#[test]
fn no_mark_step_beside_a_fractured_modifier() {
    let engine = shipped();
    let (_, list) = missed_reveal();
    let fractured = P_MANA.replace("{ Prefix", "{ Fractured Prefix");
    let it = ring(&[&fractured, P_LIFE, S_FIRE, S_WRONG]);
    for route in marked(&engine, &it, &list, &[]) {
        let why = why_not_marked(&route);
        assert!(why.contains("a fractured modifier is on the item"), "{why}");
        assert_eq!(route.steps[0].goal, Goal::RemoveDesecrated);
    }
}

#[test]
fn a_second_bloodmark_is_never_planned() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (SKILL_SPEED, None)]);
    let it = ring(&[P_MANA, P_LIFE, S_MARK, S_WRONG]);
    for route in marked(&engine, &it, &list, &blocked(&GOLDS)) {
        let why = why_not_marked(&route);
        assert!(why.contains("an item holds one Bloodmark"), "{why}");
        assert_eq!(
            goals(&route),
            [Goal::RemoveDesecrated, Goal::Desecrate, Goal::Reveal, Goal::Forge]
        );
    }
}

#[test]
fn a_bloodmark_needs_item_level_65_and_a_suffix() {
    let engine = shipped();
    let (_, list) = missed_essence();
    let mods = [P_ACCURACY, S_CRAFTED];
    let golds = blocked(&GOLDS);
    for route in marked(&engine, &ring_at(64, &mods), &list, &golds) {
        let why = why_not_marked(&route);
        assert!(why.contains("Bloodvial of Rithva needs item level 65 or higher"), "{why}");
    }
    for route in marked(&engine, &ring_at(65, &mods), &list, &golds) {
        assert_eq!(mark_currencies(&route), ["bloodvial-of-rithva"]);
    }
    // The vial on the player's blocked list as well.
    let cannot = [golds.clone(), blocked(&["bloodvial-of-rithva"])].concat();
    for route in marked(&engine, &ring_at(65, &mods), &list, &cannot) {
        let why = why_not_marked(&route);
        assert!(why.contains("Bloodvial of Rithva blocked"), "{why}");
    }
    // A missed prefix.
    for route in marked(&engine, &ring(&[P_CRAFTED]), &list, &golds) {
        let why = why_not_marked(&route);
        assert!(why.contains("Bloodvial of Rithva does not replace a prefix"), "{why}");
    }
}

#[test]
fn a_prefix_miss_is_marked_with_a_forgemark() {
    let engine = shipped();
    let (it, list) = missed_prefix();
    for route in marked(&engine, &it, &list, &[]) {
        assert_eq!(goals(&route), [Goal::Mark, Goal::Desecrate, Goal::Reveal, Goal::Forge]);
        let step = &route.steps[0];
        assert_eq!(step.side, Some(Side::Prefix));
        let marking = step.marking.as_ref().unwrap();
        assert_eq!((marking.leaves, marking.side), (MarkKind::Forgemark, Side::Prefix));
        assert_eq!(marking.frees, FreedPlace::Desecrated);
    }
    // The guide reads the mark back and uses the freed place.
    let (mut guide, _) = start_marked(&engine, &it, &list);
    let after = ring(&[P_MANA, P_GREATER, S_FIRE]);
    let outcome = observe(&engine, &mut guide, &it, &after);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    assert_eq!(next_step(&outcome.next).goal, Goal::Desecrate);
    // Control: a Bloodvial goes on no prefix, so with the Forgemarks blocked
    // Omen of Light takes the miss, as with the switch off.
    let routes = marked(&engine, &it, &list, &blocked(&GOLDS));
    for route in routes.iter().chain(&plan(&engine, &it, &list).routes) {
        assert!(route.steps.iter().all(|s| s.goal != Goal::Mark), "{}", route.blueprint);
    }
    for route in &routes {
        assert_eq!(goals(route), [Goal::RemoveDesecrated, Goal::Desecrate, Goal::Reveal]);
        assert_eq!(route.steps[0].action.as_ref().unwrap().omens, ["omen-of-light"]);
    }
}

#[test]
fn forge_is_the_last_step_and_says_it_is_final() {
    let engine = shipped();
    for (it, list) in [missed_reveal(), missed_essence()] {
        for route in marked(&engine, &it, &list, &[]) {
            let (last, before) = route.steps.split_last().unwrap();
            assert_eq!((last.id.as_str(), last.goal, last.side), ("forge", Goal::Forge, None));
            assert_eq!(last.action.as_ref().unwrap().name, "Forgemaster's Bench");
            assert_eq!(last.odds.as_ref().and_then(Odds::percent), Some(100.0));
            let forge = last.forge.as_ref().expect("what the bench does");
            assert!(forge.warning.contains("final"), "{}", forge.warning);
            assert!(forge.warning.contains("nothing on the item can be marked afterwards"));
            assert!(before.iter().all(|s| s.goal != Goal::Forge && s.forge.is_none()));
        }
    }
}

#[test]
fn an_item_that_holds_a_mark_gets_the_forge_step_with_marks_off() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5)), (LIFE, Some(4))]);
    // Every target placed: the bench is the one step left.
    let done = ring(&[P_MANA, P_LIFE, S_MARK]);
    let started = engine.start("rare-clean-then-slam", &done, &list, &[]).unwrap();
    assert!(!started.guide.marks);
    assert_eq!(next_step(&started.next).goal, Goal::Forge);
    // A target missing: the bench waits for it.
    let missing = ring(&[P_MANA, S_MARK]);
    let plan = plan(&engine, &missing, &list);
    for blueprint in ON_A_RARE {
        let route = plan.routes.iter().find(|r| r.blueprint == blueprint).expect("a route");
        let goals = goals(route);
        assert_eq!(goals.last(), Some(&Goal::Forge));
        assert_eq!(goals.iter().filter(|g| **g == Goal::Forge).count(), 1);
    }
    // Control: without the mark the craft is done.
    let started = engine
        .start("rare-clean-then-slam", &ring(&[P_MANA, P_LIFE]), &list, &[])
        .unwrap();
    assert_eq!(started.next, Next::Done);
}

#[test]
fn a_removal_before_the_forge_warns_with_the_chance() {
    let engine = shipped();
    // Three prefixes nobody asked for and the Bloodmark, one of four.
    let it = ring(&[P_LIFE, P_ACCURACY, P_RARITY, S_MARK]);
    let plan = plan(&engine, &it, &targets(&[(MANA, Some(5))]));
    let route = plan.routes.iter().find(|r| r.blueprint == "rare-clean-then-slam").unwrap();
    let annul = &route.steps[0];
    assert_eq!(annul.action.as_ref().unwrap().uses, "orb-of-annulment");
    let loss = annul.mark_loss.as_ref().expect("the annulment may take the mark");
    assert_eq!((loss.marks.len(), loss.of, loss.odds.percent()), (1, 4, Some(25.0)));
    let Odds::Known { basis, .. } = &loss.odds else {
        panic!("{:?}", loss.odds)
    };
    for named in ["removal-equally-likely", "bench-mark-removable"] {
        assert!(basis.contains(named), "{basis}");
    }
    assert!(route.steps[1..].iter().all(|s| s.mark_loss.is_none()));
    // The preview keeps the mark, and the bench is last.
    assert_eq!(route.steps.last().unwrap().goal, Goal::Forge);
    // The route chance follows a taken mark on: the prefixes are full
    // still, so one craft in four annuls again (Omen of Light's annulments
    // aside). It is no failed attempt.
    let uses = route.chance.uses.as_ref().expect("a known chance");
    let annuls = uses["orb-of-annulment"] - uses["omen-of-light"];
    assert!((annuls - 1.25).abs() < 1e-9, "{uses:?}");
    assert!(!uses.contains_key("forge"), "{uses:?}");
    assert_eq!(route.chance.chance, Some(1.0));
    // The guide's step carries it too.
    let current = engine.start("rare-clean-then-slam", &it, &targets(&[(MANA, Some(5))]), &[]).unwrap();
    assert_eq!(next_step(&current.next).mark_loss, annul.mark_loss);
}

/// The owner's amulet with a mana prefix, before the bench and after.
fn amulets() -> (Item, Item, Item) {
    let marked = real_text("amulets-magic-bloodmark-advanced.txt");
    let forged = real_text("amulets-magic-bloodforged-advanced.txt");
    let mana = "{ Prefix Modifier \"Zaffre\" (Tier: 2) — Mana }\n+170(165-179) to maximum Mana\n";
    let with = |text: &str, header: &str| {
        assert!(text.contains(header));
        parse(&text.replace(header, &format!("{mana}{header}")))
    };
    (
        parse(&marked),
        with(&marked, "{ Suffix Modifier"),
        with(&forged, "{ Fractured Suffix Modifier"),
    )
}

#[test]
fn the_guide_follows_the_owners_amulet_through_the_forge() {
    let engine = shipped();
    let (bare, marked, forged) = amulets();
    let list = targets(&[(MANA, Some(2))]);
    let started = engine.start("magic-augment-essence", &bare, &list, &[]).unwrap();
    let mut guide = started.guide;
    assert_eq!(next_step(&started.next).goal, Goal::AddWanted);

    let outcome = observe(&engine, &mut guide, &bare, &marked);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    let forge = next_step(&outcome.next);
    assert_eq!((forge.id.as_str(), forge.goal), ("forge", Goal::Forge));
    assert_eq!(forge.forge.as_ref().unwrap().marks.len(), 1);

    let outcome = observe(&engine, &mut guide, &marked, &forged);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    assert_eq!((outcome.next, guide.status), (Next::Done, Status::Done));
}

#[test]
fn a_forge_that_changes_anything_else_is_unexpected() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5))]);
    let it = ring(&[P_MANA, P_ACCURACY, S_FIRE, S_MARK]);
    let started = engine.start("rare-clean-then-slam", &it, &list, &[]).unwrap();
    assert_eq!(next_step(&started.next).goal, Goal::Forge);
    let result = |after: &Item| observe(&engine, &mut started.guide.clone(), &it, after);
    // Control: the mark alone becomes a fractured suffix.
    let outcome = result(&ring(&[P_MANA, P_ACCURACY, S_FIRE, S_FORGED]));
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);

    let on_the_prefixes = S_FORGED.replace("Suffix", "Prefix");
    let loose = S_FORGED.replace("Fractured ", "");
    let fire = S_FIRE.replace("{ Suffix", "{ Fractured Suffix");
    for (what, after) in [
        ("the mark gone", ring(&[P_MANA, P_ACCURACY, S_FIRE])),
        ("another modifier gone", ring(&[P_MANA, S_FIRE, S_FORGED])),
        ("a modifier more", ring(&[P_MANA, P_ACCURACY, S_FIRE, S_FORGED, S_COLD])),
        ("the mark still there", ring(&[P_MANA, P_ACCURACY, S_FIRE, S_MARK, S_FORGED])),
        ("on the other side", ring(&[P_MANA, P_ACCURACY, S_FIRE, &on_the_prefixes])),
        ("not fractured", ring(&[P_MANA, P_ACCURACY, S_FIRE, &loose])),
        ("another modifier fractured", ring(&[P_MANA, P_ACCURACY, &fire, S_FORGED])),
    ] {
        let outcome = result(&after);
        assert_eq!(outcome.result, OutcomeKind::Unexpected, "{what}");
        assert!(!outcome.reasons.is_empty(), "{what}");
    }
}

#[test]
fn the_mark_offer_gives_the_step_the_retry_and_the_remainder() {
    let engine = shipped();
    for ((it, list), retry) in [
        (missed_reveal(), Goal::Desecrate),
        (missed_prefix(), Goal::Desecrate),
        (missed_essence(), Goal::AddWanted),
    ] {
        for blueprint in ON_A_RARE {
            let guide = engine.start(blueprint, &it, &list, &[]).unwrap().guide;
            let offer = engine.mark_offer(&guide, &it).unwrap().expect("an offer");
            assert_eq!((offer.step.id.as_str(), offer.step.goal), ("mark-missed", Goal::Mark));
            assert_eq!(offer.step.marking.as_ref().unwrap().leaves, MarkKind::Forgemark);
            assert_eq!(offer.retry.goal, retry);
            // The remainder is the route the guide has once the switch is on.
            let mut on = guide.clone();
            on.marks = true;
            assert_eq!(offer.remainder, engine.remainder(&on, &it).unwrap());
            assert_eq!(offer.remainder.steps[0], offer.step);
            assert_eq!(offer.remainder.steps.last().unwrap().goal, Goal::Forge);
            assert!(offer.remainder.steps[1..].contains(&offer.retry));
            // Without the offer taken nothing changes; taken, there is none.
            assert_ne!(engine.remainder(&guide, &it).unwrap(), offer.remainder);
            assert_eq!(engine.mark_offer(&on, &it).unwrap(), None);
        }
    }
    // No mark step would be next: a craft with no miss, a miss an exalt on
    // its side still goes ahead of, and one whose every mark currency is
    // blocked.
    let (it, list) = missed_prefix();
    let guide = engine
        .start("rare-clean-then-slam", &it, &list, &blocked(&GOLDS))
        .unwrap()
        .guide;
    assert_eq!(engine.mark_offer(&guide, &it).unwrap(), None);
    let waits = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))]);
    for (it, list) in [
        (ring(&[P_MANA]), targets(&[(MANA, Some(5)), (LIFE, Some(4))])),
        (ring(&[P_MANA, P_LIFE, S_WRONG]), waits),
    ] {
        let guide = engine.start("rare-clean-then-slam", &it, &list, &[]).unwrap().guide;
        assert_eq!(engine.mark_offer(&guide, &it).unwrap(), None);
    }

    // The switch is saved with the guide; a guide saved without it is off.
    let (it, list) = missed_reveal();
    let off = engine.start("rare-clean-then-slam", &it, &list, &[]).unwrap().guide;
    let saved = serde_json::to_value(&off).unwrap();
    assert!(saved.get("marks").is_none(), "{saved}");
    assert_eq!(serde_json::from_value::<Guide>(saved).unwrap(), off);
    let (on, _) = start_marked(&engine, &it, &list);
    let saved = serde_json::to_value(&on).unwrap();
    assert_eq!(saved["marks"], Value::Bool(true));
    assert_eq!(serde_json::from_value::<Guide>(saved).unwrap(), on);
}

/// The owner's sword of 2026-12-22, marked by hand: `(one, both, forged)`,
/// an Upgrading Forgemark on its suffix beside the physical prefix, a plain
/// one in that prefix's place too, and both forged at once.
fn swords() -> (Item, Item, Item) {
    (
        real("two-hand-swords-magic-upgrading-forgemark-advanced.txt"),
        real("two-hand-swords-magic-forgemarks-advanced.txt"),
        real("two-hand-swords-magic-forgemarks-forged-advanced.txt"),
    )
}

const PHYSICAL: &str = "prefix-increased-physical-damage";
const REGROWTH: &str = "suffix-grants-life-per-enemy-hit";

/// The marks a forge step finishes.
fn forged_marks(step: &StepView) -> &[ch_engine::ForgedMark] {
    assert_eq!(step.goal, Goal::Forge);
    &step.forge.as_ref().expect("what the bench does").marks
}

#[test]
fn a_grabbed_upgrading_forgemark_has_unknown_forge_odds() {
    let engine = shipped();
    let (one, _, _) = swords();
    // Its prefix is the target, so the bench is the one step left, whatever
    // the switch says.
    let list = targets(&[(PHYSICAL, Some(8))]);
    let started = engine.start("magic-augment-essence", &one, &list, &[]).unwrap();
    let [mark] = forged_marks(next_step(&started.next)) else {
        panic!("{:?}", started.next)
    };
    assert_eq!((mark.mark.kind, mark.mark.side), (MarkKind::Forgemark, Side::Suffix));
    assert_eq!(mark.mark.currency, None);
    assert_eq!((mark.pool, mark.likely.len(), &mark.basis), (None, 0, &None));
    let why = mark.unknown.as_deref().unwrap();
    assert!(why.contains("Upgrading Forgemark") && why.contains("does not say which modifier"), "{why}");
    // It is no target: a craft that wants what the owner had marked still
    // misses it, and says nothing of getting it from the bench.
    let regrowth = targets(&[(PHYSICAL, Some(8)), (REGROWTH, None)]);
    for route in &plan(&engine, &one, &regrowth).routes {
        assert_ne!(route.steps[0].goal, Goal::Forge, "{}", route.blueprint);
    }
    // Control: a plain one in its place has a pool.
    let text = real_text("two-hand-swords-magic-upgrading-forgemark-advanced.txt");
    let plain = parse(&text.replace("Upgrading Forgemark", "Forgemark"));
    let started = engine.start("magic-augment-essence", &plain, &list, &[]).unwrap();
    let [mark] = forged_marks(next_step(&started.next)) else {
        panic!("{:?}", started.next)
    };
    assert_eq!(mark.mark.currency.as_deref(), Some("crimson-iron"));
    assert!(mark.pool.is_some_and(|n| n > 0) && mark.unknown.is_none(), "{mark:?}");
}

#[test]
fn the_sword_with_two_forgemarks_ends_at_the_forge() {
    let engine = shipped();
    let list = targets(&[(PHYSICAL, Some(8))]);
    let pair = [(Side::Prefix, Some("crimson-iron")), (Side::Suffix, None)];
    // As the owner had it, both slots of a Magic item marked: the target has
    // room only where a mark goes, the step says so, and the mark that is
    // left waits for the bench at the end.
    let (_, both, _) = swords();
    let plan = plan(&engine, &both, &list);
    let route = plan.routes.iter().find(|r| r.blueprint == "magic-augment-essence").expect("a route");
    assert_eq!(goals(route), [Goal::RemoveUnwanted, Goal::AddWanted, Goal::Forge]);
    let loss = route.steps[0].mark_loss.as_ref().expect("the annulment takes a mark");
    let seen: Vec<_> = loss.marks.iter().map(|m| (m.side, m.currency.as_deref())).collect();
    assert_eq!((seen.as_slice(), loss.of), (&pair[..], 2));
    assert_eq!(forged_marks(&route.steps[2]).len(), 1);

    // The same two marks and what they became, beside the target on a rare
    // sword: the bench is next, and the guide takes the forged pair.
    let heavy = "{ Prefix Modifier \"Heavy\" (Tier: 8) — Damage, Physical, Attack }\n47(40-49)% increased Physical Damage\n";
    let rare = |name: &str, titled: &str, header: &str| {
        let text = real_text(name).replace("\r\n", "\n");
        assert!(text.contains(titled) && text.contains(header), "{text}");
        parse(
            &text
                .replace(&format!("Rarity: Magic\n{titled}\n"), "Rarity: Rare\nDoom Edge\nArced Blade\n")
                .replace(header, &format!("{heavy}{header}")),
        )
    };
    let marked = rare("two-hand-swords-magic-forgemarks-advanced.txt", " Arced Blade ", "{ Prefix Modifier");
    let forged = rare(
        "two-hand-swords-magic-forgemarks-forged-advanced.txt",
        "Smoking Arced Blade of Regrowth",
        "{ Fractured Prefix Modifier",
    );
    let started = engine.start("rare-clean-then-slam", &marked, &list, &[]).unwrap();
    let mut guide = started.guide;
    let marks = forged_marks(next_step(&started.next));
    let seen: Vec<_> = marks.iter().map(|m| (m.mark.side, m.mark.currency.as_deref())).collect();
    assert_eq!(seen, pair);
    assert!(marks[0].pool.is_some_and(|n| n > 0) && marks[1].pool.is_none());
    let outcome = observe(&engine, &mut guide, &marked, &forged);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    assert_eq!((outcome.next, guide.status), (Next::Done, Status::Done));
}

/// A mark step's result copied in a wording the reader does not know: the
/// guide says which line, and stays where it was.
#[test]
fn a_mark_that_copies_in_another_wording_is_refused_with_its_line() {
    let engine = shipped();
    let (it, list) = missed_reveal();
    let (mut guide, _) = start_marked(&engine, &it, &list);
    let before = guide.clone();
    let strange = S_GREATER.replace("Greater Forgemark", "Superior Forgemark");
    let after = ring(&[P_MANA, P_LIFE, S_FIRE, &strange]);
    let refused = engine.observe(&mut guide, &it, &after).unwrap_err().to_string();
    assert!(refused.contains("Superior Forgemark — Unscalable Value"), "{refused}");
    assert_eq!(guide, before);
}

/// A Forgemark needs nothing but the craft's own marks switch.
#[test]
fn forgemarks_resolve_in_a_shipped_route() {
    let engine = shipped();
    for (it, list) in [missed_reveal(), missed_prefix(), missed_essence()] {
        for route in marked(&engine, &it, &list, &[]) {
            assert_eq!(mark_currencies(&route), ["auric-gold"], "{}", route.blueprint);
            let leaves = route.steps[0].marking.as_ref().unwrap().leaves;
            assert_eq!(leaves, MarkKind::Forgemark);
            assert_eq!(route.steps.last().unwrap().goal, Goal::Forge);
        }
        // Control: the craft's switch off, none.
        for route in &plan(&engine, &it, &list).routes {
            assert!(route.steps.iter().all(|s| s.goal != Goal::Mark));
        }
    }
    // A Forgemark beside the Bloodmark, and one bench for both.
    let (_, list) = missed_prefix();
    let both = ring(&[P_MANA, P_WRONG, S_FIRE, S_MARK]);
    for route in marked(&engine, &both, &list, &[]) {
        assert_eq!(mark_currencies(&route), ["auric-gold"]);
        let forge = route.steps.last().unwrap().forge.as_ref().unwrap();
        let kinds: Vec<_> = forge.marks.iter().map(|m| (m.mark.kind, m.mark.side)).collect();
        assert_eq!(
            kinds,
            [(MarkKind::Forgemark, Side::Prefix), (MarkKind::Bloodmark, Side::Suffix)]
        );
    }
}

#[test]
fn a_recovery_mark_takes_the_lowest_grade_that_fits() {
    let engine = shipped();
    let (it, list) = missed_essence();
    let low = ring_at(64, &[P_ACCURACY, S_CRAFTED]);
    // What is blocked, and what a suffix miss is then marked with: by grade,
    // the lowest first, and the Bloodvial after every Forgemark.
    for (item, cannot, marks_with) in [
        (&low, &[][..], "vermilion-gold"),
        (&low, &["vermilion-gold"][..], "auric-gold"),
        (&low, &["vermilion-gold", "auric-gold"][..], "eternal-gold"),
        (&it, &[][..], "auric-gold"),
        (&it, &["auric-gold"][..], "eternal-gold"),
        (&it, &["auric-gold", "eternal-gold"][..], "bloodvial-of-rithva"),
    ] {
        for route in marked(&engine, item, &list, &blocked(cannot)) {
            assert_eq!(mark_currencies(&route), [marks_with], "{cannot:?} {}", route.blueprint);
        }
    }
}

#[test]
fn the_plain_grade_stops_at_item_level_64() {
    let engine = shipped();
    let (_, list) = missed_essence();
    // Nothing but the plain grade and the vial left.
    let cannot = blocked(&["auric-gold", "eternal-gold"]);
    let mods = [P_ACCURACY, S_CRAFTED];
    for route in marked(&engine, &ring_at(64, &mods), &list, &cannot) {
        assert_eq!(mark_currencies(&route), ["vermilion-gold"]);
    }
    for route in marked(&engine, &ring_at(65, &mods), &list, &cannot) {
        assert_eq!(mark_currencies(&route), ["bloodvial-of-rithva"]);
    }
    // On a prefix, where no vial goes, nothing is left and the reason says so.
    let (it, list) = missed_prefix();
    for route in marked(&engine, &it, &list, &cannot) {
        let why = why_not_marked(&route);
        assert!(why.contains("Vermilion Gold is for item level 64 or lower"), "{why}");
    }
}

/// A missed essence on a rare helmet: Essence of Hysteria's suffix there is
/// modifier level 5, so the item may be of any level the mark currencies'
/// limits ask about.
fn missed_essence_helmet(level: u32) -> (Item, Vec<Target>) {
    let it = parse(&format!(
        "Item Class: Helmets\nRarity: Rare\nDoom Loop\nBrimmed Helm\n--------\nItem Level: {level}\n--------\n{}{}",
        "{ Prefix Modifier \"Focused\" (Tier: 7) — Attack }\n+70(61-84) to Accuracy Rating\n",
        "{ Crafted Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n",
    ));
    (it, targets(&[("suffix-to-level-of-all-minion-skills", Some(2))]))
}

#[test]
fn a_recovery_mark_is_never_a_grade_above_the_item_level() {
    let engine = shipped();
    // By item level, what is blocked and what a miss is then marked with:
    // the Greater currency needs 35, the Perfect one 50.
    for (level, cannot, marks_with) in [
        (34, &[][..], Some("scarlet-hide")),
        (34, &["scarlet-hide"][..], None),
        (35, &["scarlet-hide"][..], Some("incurable-hide")),
        (49, &["scarlet-hide", "incurable-hide"][..], None),
        (50, &["scarlet-hide", "incurable-hide"][..], Some("undying-hide")),
    ] {
        let (it, list) = missed_essence_helmet(level);
        let cannot = blocked(cannot);
        let plan = engine.plan_with_marks(&it, &list, &cannot, true).unwrap();
        let route = plan.routes.iter().find(|r| r.blueprint == "rare-clean-then-slam").expect("a route");
        let got = mark_currencies(route);
        assert_eq!(got, marks_with.into_iter().collect::<Vec<_>>(), "item level {level}, {cannot:?}");
        // The offer to mark is the same choice.
        let guide = engine.start("rare-clean-then-slam", &it, &list, &cannot).unwrap().guide;
        let offer = engine.mark_offer(&guide, &it).unwrap();
        let uses = offer.as_ref().map(|o| o.step.action.as_ref().unwrap().uses.as_str());
        assert_eq!(uses, marks_with, "item level {level}, {cannot:?}");
        if marks_with.is_none() {
            let why = why_not_marked(route);
            assert!(why.contains("Undying Hide needs item level 50 or higher"), "{why}");
            assert_eq!(why.contains("Incurable Hide needs item level 35 or higher"), level < 35, "{why}");
        }
    }
}

#[test]
fn a_bare_forgemark_above_item_level_64_has_an_unknown_grade() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5))]);
    let forge = |it: &Item, list: &[Target]| {
        let started = engine.start("rare-clean-then-slam", it, list, &[]).unwrap_or_else(|e| panic!("{e}"));
        let [mark] = forged_marks(next_step(&started.next)) else {
            panic!("{:?}", started.next)
        };
        mark.clone()
    };
    for level in [65, 82] {
        let mark = forge(&ring_at(level, &[P_MANA, S_PLAIN]), &list);
        // The item is taken, and the mark is a Forgemark on its side.
        assert_eq!((mark.mark.kind, mark.mark.side), (MarkKind::Forgemark, Side::Suffix));
        assert_eq!(mark.mark.currency, None);
        assert_eq!((mark.pool, mark.likely.len(), &mark.basis), (None, 0, &None));
        let why = mark.unknown.as_deref().unwrap();
        for said in ["`Forgemark — Unscalable Value`", &format!("item level {level}"), "item level 64", "not known"] {
            assert!(why.contains(said), "{said}: {why}");
        }
        assert!(!why.contains("Upgrading"), "{why}");
        // Controls: the lines that name a grade do so at any level.
        let mark = forge(&ring_at(level, &[P_MANA, S_GREATER]), &list);
        assert_eq!((mark.mark.currency.as_deref(), &mark.unknown), (Some("auric-gold"), &None));
        let upgrading = S_PLAIN.replace("Forgemark", "Upgrading Forgemark");
        let why = forge(&ring_at(level, &[P_MANA, &upgrading]), &list).unknown.unwrap();
        assert!(why.contains("does not say which modifier"), "{why}");
    }
    // Where the plain grade's currency works it is the plain grade.
    let mark = forge(&ring_at(64, &[P_MANA, S_PLAIN]), &list);
    assert_eq!((mark.mark.currency.as_deref(), &mark.unknown), (Some("vermilion-gold"), &None));
    assert!(mark.pool.is_some_and(|n| n > 0));
}

#[test]
fn a_plain_forgemark_the_route_placed_keeps_its_grade() {
    let engine = shipped();
    let (_, list) = missed_essence();
    let it = ring_at(64, &[P_ACCURACY, S_CRAFTED]);
    let plain = |step: &StepView| {
        let [mark] = forged_marks(step) else {
            panic!("{step:?}")
        };
        assert_eq!((mark.mark.currency.as_deref(), &mark.unknown), (Some("vermilion-gold"), &None));
        assert!(mark.pool.is_some_and(|n| n > 0), "{mark:?}");
    };
    let started = engine.start_with_marks("rare-clean-then-slam", &it, &list, &[], true).unwrap();
    // In the preview, and once it is grabbed.
    plain(started.route.steps.last().unwrap());
    let mut guide = started.guide;
    let after = ring_at(64, &[P_ACCURACY, S_PLAIN]);
    let outcome = observe(&engine, &mut guide, &it, &after);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    plain(engine.remainder(&guide, &after).unwrap().steps.last().unwrap());

    // A Greater one that copied bare is still not what the step leaves.
    let (it, _) = missed_essence();
    let (mut guide, step) = start_marked(&engine, &it, &list);
    assert_eq!(step.action.unwrap().uses, "auric-gold");
    let outcome = observe(&engine, &mut guide, &it, &ring(&[P_ACCURACY, S_PLAIN]));
    assert_eq!(outcome.result, OutcomeKind::Unexpected, "{:?}", outcome.reasons);
}

#[test]
fn a_forgemarks_forge_odds_are_the_sides_pool_at_its_grade() {
    let engine = shipped();
    let (it, list) = missed_prefix();
    let (data, variant) = variant_of(&it).unwrap();
    // The families still on the item: the wrong modifier is gone, so its
    // own may come back.
    let families: Vec<String> = [MANA, LOW_LIFE_ATTACK, FIRE]
        .iter()
        .flat_map(|id| data.find_mod(id).unwrap().family.clone())
        .collect();
    let mut sizes = Vec::new();
    for (cannot, grade) in [(vec![], 35), (blocked(&["auric-gold"]), 50)] {
        let pool = data.add_pool(variant, 76, &[Kind::Prefix], &families, Some(grade));
        assert_eq!(pool.unweighed(), None);
        let weight = |id: &str| -> u64 {
            let entry = pool.entries.iter().find(|e| e.id == id).expect("in the pool");
            entry.tiers.iter().map(|t| u64::from(t.weight.unwrap())).sum()
        };
        for route in marked(&engine, &it, &list, &cannot) {
            let forge = route.steps.last().unwrap().forge.clone().unwrap();
            let [mark] = forge.marks.as_slice() else {
                panic!("{forge:?}")
            };
            assert_eq!((mark.mark.kind, mark.mark.side), (MarkKind::Forgemark, Side::Prefix));
            assert_eq!(mark.pool, Some(pool.entries.len()));
            assert_eq!((mark.likely.len(), &mark.unknown), (LIKELY, &None));
            let mut least = u64::MAX;
            for likely in &mark.likely {
                let own = weight(&likely.mod_id);
                assert!(own <= least, "the likeliest first");
                least = own;
                assert_eq!(likely.odds, pool.share(own));
                assert!(!likely.lines.is_empty());
            }
            let named: Vec<&str> = mark.likely.iter().map(|m| m.mod_id.as_str()).collect();
            assert!(pool
                .entries
                .iter()
                .all(|e| named.contains(&e.id) || weight(e.id) <= least));
            let basis = mark.basis.as_deref().unwrap();
            for said in [
                "forgemark-ordinary-pool",
                "whose every tier is below the minimum level",
                "as if forged alone",
                "how marks forged together exclude each other is not established",
                "forgemark-grade-wording: not established",
            ] {
                assert!(basis.contains(said), "{said}: {basis}");
            }
            sizes.push(pool.entries.iter().map(|e| e.tiers.len()).sum::<usize>());
        }
    }
    // The grade tells: the lower minimum leaves more tiers.
    assert!(sizes.first() > sizes.last(), "{sizes:?}");
}

#[test]
fn a_bloodmarks_forge_odds_are_unknown() {
    let engine = shipped();
    let (it, list) = missed_reveal();
    for route in marked(&engine, &it, &list, &blocked(&GOLDS)) {
        let forge = route.steps.last().unwrap().forge.as_ref().unwrap();
        let [mark] = forge.marks.as_slice() else {
            panic!("{forge:?}")
        };
        assert_eq!((mark.mark.kind, mark.mark.side), (MarkKind::Bloodmark, Side::Suffix));
        assert_eq!(mark.mark.currency.as_deref(), Some("bloodvial-of-rithva"));
        // The five the data lists for a ring, and no chance for any.
        assert_eq!((mark.pool, mark.likely.len(), &mark.basis), (Some(5), 0, &None));
        let why = mark.unknown.as_deref().unwrap();
        assert!(why.contains("no weights for the Bloodforged modifiers"), "{why}");
    }
}
