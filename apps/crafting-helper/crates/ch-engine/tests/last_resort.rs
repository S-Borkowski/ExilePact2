//! The last-resort mark (docs/models/crafting-slots-spec.md, "The last-resort
//! mark"): the craft's second switch, the mark on a modifier nothing else can
//! remove safely, the target it awaits, the forge's two outcomes and the
//! offer. The abstract cases are `tests/slots.rs`'s
//! (`last_resort_cases_match_the_engine`); these pin what the case file does
//! not say.

mod common;

use std::collections::BTreeMap;

use ch_engine::ch_blueprint::catalogue::MarkKind;
use ch_engine::ch_blueprint::{Goal, Order, Side};
use ch_engine::ch_data::{join, variant_of, Kind};
use ch_engine::cost::{forges, route_cost, PriceBook};
use ch_engine::{
    Engine, Guide, GuideError, LastResortOffer, Next, NoRemainder, Odds, OutcomeKind, Placed, Plan, Route, Status, StepMiss,
    StepView, Switches, Target,
};
use ch_item::Item;
use common::{blocked, items_path, next_step, observe, parse, real_text, shipped, targets};

/// The real fixtures and, for the shapes they lack (a rare item with a full
/// side, a wrong reveal, a whittle), constructed ones of `tests/items/slots/`.
const BASELINE_REAL: [&str; 11] = [
    "amulets-magic-bloodforged-advanced.txt",
    "amulets-magic-bloodmark-advanced.txt",
    "boots-magic-hybrid-unmet-advanced.txt",
    "crossbows-rare-desecrated-damage-advanced.txt",
    "gloves-rare-rune-desecrated-ctrl-alt-c.txt",
    "gloves-rare-rune-desecrated-ctrl-c.txt",
    "jewels-rare-corrupted-enhancement-advanced.txt",
    "rings-normal-implicit-advanced.txt",
    "two-hand-swords-magic-forgemarks-advanced.txt",
    "two-hand-swords-magic-forgemarks-forged-advanced.txt",
    "two-hand-swords-magic-upgrading-forgemark-advanced.txt",
];
const BASELINE_MADE: [&str; 5] = [
    "slots/rare-prefixes-full.txt",
    "slots/rare-suffixes-full.txt",
    "slots/rare-uncertain-removal-keeps-order.txt",
    "slots/rare-whittle-certain.txt",
    "slots/rare-wrong-reveal.txt",
];

/// Targets for any item: per side the modifiers on it the data knows, at
/// their tier and one short of the side's three, then the first modifier of
/// the class's pool that shares no family with anything named so far.
fn baseline_targets(it: &Item) -> Vec<Target> {
    let (Ok((data, variant)), Some(level)) = (variant_of(it), it.item_level.as_ref()) else {
        return vec![Target::new("prefix-to-maximum-life", None)];
    };
    let joined = join(it);
    let mut families: Vec<String> = joined
        .mods
        .iter()
        .filter_map(|m| m.matched())
        .flat_map(|m| m.family.clone())
        .collect();
    let mut list = Vec::new();
    for side in [Kind::Prefix, Kind::Suffix] {
        let on = joined.mods.iter().filter(|m| m.kind == side).filter_map(|m| m.matched());
        list.extend(on.take(2).map(|m| Target::new(&m.mod_id, Some(m.tier))));
        let valid = data.valid_mods(variant, level.value);
        let new = valid
            .normal
            .iter()
            .find(|m| m.kind == side && !m.family.iter().any(|f| families.contains(f)));
        if let Some(m) = new {
            families.extend(m.family.iter().cloned());
            list.push(Target::new(m.id, None));
        }
    }
    list
}

/// One step in words: its id, side, currency and omens, first try and miss,
/// and the steps of each outcome of a split. No number from the weights: a
/// data refresh is not what this record is about.
fn baseline_step(s: &StepView) -> String {
    let action = s.action.as_ref().map_or("-".to_string(), |a| [vec![a.uses.clone()], a.omens.clone()].concat().join("+"));
    let odds = match s.odds.as_ref().and_then(Odds::percent) {
        Some(p) if p >= 100.0 => "certain",
        Some(_) => "may miss",
        None => "odds unknown",
    };
    let side = s.side.map_or("-", |side| side.name());
    let miss = serde_json::to_value(s.miss).unwrap();
    let below: Vec<String> = s
        .outcomes
        .iter()
        .map(|o| format!("({:.4}: {})", o.share, o.steps.iter().map(baseline_step).collect::<Vec<_>>().join(" > ")))
        .collect();
    format!("{} {side} {action}, {odds}, miss {}{}", s.id, miss.as_str().unwrap_or("-"), below.concat())
}

/// Every state-ordered blueprint's verdict on the item, one line each.
fn baseline_lines(engine: &Engine, name: &str, marks: bool, plan: &Plan, out: &mut String) {
    let at = format!("{name}{}", if marks { " (marks on)" } else { "" });
    for route in plan.routes.iter().filter(|r| r.order == Order::State) {
        let steps: Vec<String> = route.steps.iter().map(baseline_step).collect();
        let skipped: Vec<&str> = route.skipped.iter().map(|s| s.step.as_str()).collect();
        let chance = route.chance.chance.map_or("chance unknown", |_| "chance known");
        out.push_str(&format!(
            "{at} / {}: {} | passed over: {} | {chance}\n",
            route.blueprint,
            steps.join(" > "),
            skipped.join(", ")
        ));
    }
    for r in &plan.rejected {
        let state = |id: &str| engine.blueprint(id).is_some_and(|b| b.blueprint().order() == Order::State);
        if state(&r.blueprint) {
            out.push_str(&format!("{at} / {}: rejected, {}\n", r.blueprint, r.reason));
        }
    }
}

/// Baseline, green before the last-resort step existed and after: with that
/// switch off (`plan`, and `plan_with_marks` whatever the marks switch says),
/// every shipped state-ordered blueprint plans the same steps on the same
/// items, passes the same steps over and knows the chance or not. The record,
/// `tests/items/last-resort/off-baseline.txt`, was written by the engine
/// before the change, and before the whittle with an Erasure omen, whose
/// omens are blocked here. Ten lines were recorded anew on 2026-12-24, moved
/// by the weights of the game's patch 1.0.1 alone (its README).
#[test]
fn last_resort_off_plans_as_before_baseline() {
    let engine = shipped();
    let real = BASELINE_REAL.iter().map(|n| (*n, real_text(n)));
    let made = BASELINE_MADE.iter().map(|n| (*n, common::item_text(n)));
    let mut got = String::new();
    for (name, text) in real.chain(made) {
        let it = parse(&text);
        let list = baseline_targets(&it);
        for marks in [false, true] {
            match engine.plan_with_marks(&it, &list, &blocked(&ERASURES), marks) {
                Ok(plan) => baseline_lines(&engine, name, marks, &plan, &mut got),
                Err(why) => got.push_str(&format!("{name}: refused, {why}\n")),
            }
        }
    }
    let path = items_path("last-resort/off-baseline.txt");
    let want = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    let differ = got.lines().zip(want.lines()).find(|(g, w)| g != w);
    assert_eq!(differ, None, "the first line that differs (now, before)");
    assert_eq!(got.lines().count(), want.lines().count());
    // The record is no list of refusals.
    assert!(want.matches(" > ").count() > 60, "{want}");
}

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const RARITY: &str = "prefix-increased-rarity-of-items-found";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const LIGHTNING: &str = "suffix-to-lightning-resistance";
/// Essence of Hysteria's modifier on a ring: a swap currency adds it.
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";
const LOW_LIFE_ATTACK: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";
/// A suffix whose best tier (modifier level 30) no Greater and no Perfect
/// Forgemark reaches.
const REGEN_RADIUS: &str = "suffix-increased-mana-regeneration-rate-2";

const P_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const P_LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n";
const P_LOW_LIFE: &str = "{ Prefix Modifier \"Stalwart\" (Tier: 5) — Life }\n+75(70-84) to maximum Life\n";
/// Tier 3, modifier level 54, no lower than the targets beside it: neither
/// Omen of Whittling alone nor with an Erasure omen is certain to take it
/// (docs/models/crafting-slots-spec.md, "Removals").
const P_EVASION: &str = "{ Prefix Modifier \"Vaporous\" (Tier: 3) — Evasion }\n+150(142-174) to Evasion Rating\n";
const P_ACCURACY: &str = "{ Prefix Modifier \"Hunter's\" (Tier: 2) — Attack }\n+300(237-346) to Accuracy Rating\n";
const P_LOW_ACCURACY: &str = "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const P_RARITY: &str = "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found\n";
const P_PERFECT: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nPerfect Forgemark — Unscalable Value\n";
const S_PERFECT: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nPerfect Forgemark — Unscalable Value\n";
/// Tier 7, modifier level 12: below every prefix of these items but
/// [`P_RARITY`], so Omen of Whittling would take it.
const S_FIRE: &str =
    "{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }\n+13(11-15)% to Fire Resistance\n";
const S_COLD: &str =
    "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
const S_DEXTERITY: &str = "{ Suffix Modifier \"of the Fox\" (Tier: 6) — Attribute }\n+14(13-16) to Dexterity\n";
const S_WRONG: &str =
    "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";

/// A ring's Forgemark currencies, by grade.
const GOLDS: [&str; 3] = ["vermilion-gold", "auric-gold", "eternal-gold"];
/// The Erasure omens, which make a whittle certain on more items
/// (`tests/whittle_erasure.rs`).
const ERASURES: [&str; 2] = ["omen-of-sinistral-erasure", "omen-of-dextral-erasure"];
/// Every way a removal may take one modifier of a chosen side.
const REMOVALS: [&str; 2] = ["orb-of-annulment", "omen-of-whittling"];
/// The blueprints with a last-resort step that start on [`full_prefixes`]
/// and are not a gamble of their own.
const REMOVERS: [&str; 3] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "rare-clean-then-slam",
];
const ON: Switches = Switches {
    marks: false,
    last_resort: true,
    catalysing: None,
};

fn ring_at(level: u32, mods: &[&str]) -> Item {
    parse(&format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: {level}\n--------\n{}",
        mods.concat()
    ))
}

fn ring(mods: &[&str]) -> Item {
    ring_at(82, mods)
}

fn fractured(line: &str) -> String {
    line.replace("{ ", "{ Fractured ")
}

/// Two hit prefixes and a wrong one, one prefix missing: the annulment
/// confined to the prefixes takes a target two times in three.
fn full_prefixes() -> (Item, Vec<Target>) {
    (
        ring(&[P_MANA, P_EVASION, P_LIFE, S_FIRE]),
        targets(&[(MANA, Some(5)), (LIFE, Some(4)), (ACCURACY, Some(3)), (FIRE, Some(7))]),
    )
}

/// A guide on the item with last resort off.
fn guide(engine: &Engine, blueprint: &str, it: &Item, list: &[Target]) -> Guide {
    engine
        .start(blueprint, it, list, &[])
        .unwrap_or_else(|e| panic!("{blueprint}: {e}"))
        .guide
}

fn offer(engine: &Engine, guide: &Guide, it: &Item) -> Option<LastResortOffer> {
    engine
        .last_resort_offer(guide, it)
        .unwrap_or_else(|e| panic!("{}: {e}", guide.blueprint))
}

/// The offer on the item for each of [`REMOVERS`], every one there.
fn offers(engine: &Engine, it: &Item, list: &[Target], blocked_ids: &[&str]) -> Vec<LastResortOffer> {
    let (full, full_list) = full_prefixes();
    REMOVERS
        .iter()
        .map(|blueprint| {
            // A craft in progress: its start conditions, and whether its
            // route still finishes with last resort off, are not asked.
            let mut g = guide(engine, blueprint, &full, &full_list);
            g.targets = list.to_vec();
            g.blocked = blocked(blocked_ids);
            offer(engine, &g, it).unwrap_or_else(|| panic!("{blueprint}: no offer"))
        })
        .collect()
}

/// No blueprint of [`REMOVERS`] offers anything on the item, and with the
/// switch on none plans a last-resort mark first.
fn no_offers(engine: &Engine, it: &Item, list: &[Target], blocked_ids: &[&str]) {
    let (full, full_list) = full_prefixes();
    for blueprint in REMOVERS {
        let mut g = guide(engine, blueprint, &full, &full_list);
        assert!(offer(engine, &g, &full).is_some(), "{blueprint}: the control has none");
        g.targets = list.to_vec();
        g.blocked = blocked(blocked_ids);
        g.bindings.clear();
        assert_eq!(offer(engine, &g, it), None, "{blueprint}");
    }
    let plan = engine.plan_with(it, list, &blocked(blocked_ids), ON).unwrap();
    for route in &plan.routes {
        if REMOVERS.contains(&route.blueprint.as_str()) {
            let first = route.steps.first().map(|s| s.goal);
            assert_ne!(first, Some(Goal::LastResort), "{}", route.blueprint);
        }
    }
}

/// The route of `blueprint` with last resort on.
fn on_route(engine: &Engine, blueprint: &str, it: &Item, list: &[Target]) -> Route {
    let plan = engine.plan_with(it, list, &[], ON).unwrap();
    let why = plan.rejected.iter().find(|r| r.blueprint == blueprint).map(|r| r.reason.to_string());
    let route = plan.routes.into_iter().find(|r| r.blueprint == blueprint);
    route.unwrap_or_else(|| panic!("{blueprint}: {why:?}"))
}

fn uses(step: &StepView) -> &str {
    &step.action.as_ref().expect("an action").uses
}

fn certain(step: &StepView) -> bool {
    step.odds.as_ref().and_then(Odds::percent) == Some(100.0)
}

/// Accuracy Rating at tier 3 or better over the prefixes the forge draws a
/// Forgemark of minimum modifier level `level` from, worked out from the
/// data: the families of `left` still on the item keep theirs out.
fn accuracy_share(it: &Item, left: &[&str], level: u32) -> Odds {
    let (data, variant) = variant_of(it).unwrap();
    let families: Vec<String> =
        left.iter().flat_map(|id| data.find_mod(id).unwrap().family.clone()).collect();
    data.add_pool(variant, 82, &[Kind::Prefix], &families, Some(level)).odds(ACCURACY, 3)
}

#[test]
fn an_uncertain_removal_that_could_take_a_target_gets_the_offer() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    for blueprint in REMOVERS {
        let started = engine.start(blueprint, &it, &list, &[]).unwrap();
        let next = next_step(&started.next);
        assert_eq!(next.goal, Goal::RemoveUnwanted, "{blueprint}");
        assert!(!certain(next), "{blueprint}");
        let offer = offer(&engine, &started.guide, &it).expect("an offer");
        assert_eq!((offer.step.id.as_str(), offer.step.goal), ("mark-last-resort", Goal::LastResort));
        assert_eq!((offer.step.side, uses(&offer.step)), (Some(Side::Prefix), "eternal-gold"));
        assert_eq!(offer.step.awaits, [ACCURACY]);
        // Turned on, the same step is next and the forge ends the craft.
        let route = on_route(&engine, blueprint, &it, &list);
        let goals: Vec<Goal> = route.steps.iter().map(|s| s.goal).collect();
        assert_eq!(goals, [Goal::LastResort, Goal::Forge], "{blueprint}");
        assert!(route.complete);
    }
    // The Chaos reroll's own gamble is no reason to mark.
    let g = guide(&engine, "chaos-reroll", &it, &list);
    assert_eq!(offer(&engine, &g, &it), None);
}

#[test]
fn blocked_removals_get_the_offer() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    // Close a side fills the free suffix first: a way out is left.
    for blueprint in ["essence-desecrate-double-slam", "rare-clean-then-slam", "chaos-reroll"] {
        let mut g = guide(&engine, blueprint, &it, &list);
        g.blocked = blocked(&REMOVALS);
        // Nothing else is left: the route off cannot go on.
        let plan = engine.plan(&it, &list, &g.blocked).unwrap();
        assert!(plan.rejected.iter().any(|r| r.blueprint == blueprint), "{blueprint}");
        let offer = offer(&engine, &g, &it).unwrap_or_else(|| panic!("{blueprint}: no offer"));
        assert_eq!((offer.step.goal, uses(&offer.step)), (Goal::LastResort, "eternal-gold"));
        assert_eq!(offer.step.awaits, [ACCURACY]);
    }
    let mut g = guide(&engine, "close-a-side", &it, &list);
    g.blocked = blocked(&REMOVALS);
    assert_eq!(offer(&engine, &g, &it), None);
}

#[test]
fn no_offer_while_a_certain_removal_fits() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    // The wrong prefix is the lowest level: Omen of Whittling takes it.
    let it = ring(&[P_MANA, P_RARITY, P_LIFE, S_FIRE]);
    let g = guide(&engine, "rare-clean-then-slam", &it, &list);
    let next = engine.current(&g, &it).unwrap();
    assert!(next.goal == Goal::RemoveUnwanted && certain(&next), "{next:?}");
    no_offers(&engine, &it, &list, &[]);
}

#[test]
fn no_offer_with_a_free_slot_for_the_target() {
    let engine = shipped();
    // One prefix missing and one prefix slot free: it is tried there first.
    let one = targets(&[(MANA, Some(5)), (ACCURACY, Some(3)), (FIRE, Some(7))]);
    no_offers(&engine, &ring(&[P_MANA, P_EVASION, S_FIRE]), &one, &[]);
    // Two missing and one slot free: the side is blocked, the removal may
    // take a target, and still an add fits the free slot.
    let (_, two) = full_prefixes();
    let it = ring(&[P_MANA, P_EVASION, S_FIRE]);
    let g = guide(&engine, "rare-clean-then-slam", &it, &two);
    let next = engine.current(&g, &it).unwrap();
    assert!(next.goal == Goal::RemoveUnwanted && !certain(&next), "{next:?}");
    no_offers(&engine, &it, &two, &[]);
}

#[test]
fn no_offer_when_no_target_is_missing() {
    let engine = shipped();
    let (it, _) = full_prefixes();
    let hit = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(7))]);
    no_offers(&engine, &it, &hit, &[]);
}

#[test]
fn no_offer_beside_a_fractured_modifier() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    let mana = fractured(P_MANA);
    let it = ring(&[&mana, P_EVASION, P_LIFE, S_FIRE]);
    no_offers(&engine, &it, &list, &[]);
    // With the removals blocked the craft is stuck, and still none.
    no_offers(&engine, &it, &list, &REMOVALS);
}

#[test]
fn no_offer_when_the_forge_cannot_give_the_target() {
    let engine = shipped();
    // A desecrated target: no Forgemark's pool holds it.
    let (it, _) = full_prefixes();
    let desecrated =
        targets(&[(MANA, Some(5)), (LIFE, Some(4)), (LOW_LIFE_ATTACK, Some(1)), (FIRE, Some(7))]);
    no_offers(&engine, &it, &desecrated, &[]);
    // A target every grade that fits the item leaves out.
    let suffixes = ring(&[P_MANA, S_FIRE, S_COLD, S_DEXTERITY]);
    let list = |missing: &str, floor| {
        targets(&[(MANA, Some(5)), (FIRE, Some(7)), (COLD, Some(5)), (missing, Some(floor))])
    };
    let control = offers(&engine, &suffixes, &list(LIGHTNING, 3), &[]);
    assert!(control.iter().all(|o| o.step.side == Some(Side::Suffix)));
    no_offers(&engine, &suffixes, &list(REGEN_RADIUS, 1), &[]);
    // Every Forgemark currency blocked, the Bloodvials not: a Bloodmark
    // never becomes an ordinary modifier.
    no_offers(&engine, &suffixes, &list(LIGHTNING, 3), &GOLDS);
}

#[test]
fn a_target_already_hit_is_never_marked() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    // Wherever the wrong modifier stands among the targets.
    for mods in [
        [P_EVASION, P_MANA, P_LIFE],
        [P_MANA, P_EVASION, P_LIFE],
        [P_MANA, P_LIFE, P_EVASION],
    ] {
        let it = ring(&[mods[0], mods[1], mods[2], S_FIRE]);
        for offer in offers(&engine, &it, &list, &[]) {
            assert_eq!(offer.step.last_resort.unwrap().lines, ["+150(142-174) to Evasion Rating"]);
        }
    }
    // The target's own modifier below its floor is not hit: it may be. The
    // Erasure omens are blocked here and below, where a whittle with one
    // would be certain to take the wrong modifier.
    let it = ring(&[P_MANA, P_LIFE, P_LOW_ACCURACY, S_FIRE]);
    for offer in offers(&engine, &it, &list, &ERASURES) {
        assert_eq!(offer.step.last_resort.unwrap().lines, ["+150(124-167) to Accuracy Rating"]);
    }
    // Two wrong ones: the one that keeps the target out of every pool goes
    // first, whatever the item's order.
    let two = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(7))]);
    let it = ring(&[P_MANA, P_EVASION, P_LOW_LIFE, S_FIRE]);
    for offer in offers(&engine, &it, &two, &ERASURES) {
        assert_eq!(offer.step.last_resort.unwrap().lines, ["+75(70-84) to maximum Life"]);
    }
}

#[test]
fn the_offer_names_the_modifier_and_the_forge_chance() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    let want = accuracy_share(&it, &[MANA, LIFE, FIRE], 50);
    assert!(want.percent().unwrap() > 0.0);
    for blueprint in REMOVERS {
        let g = guide(&engine, blueprint, &it, &list);
        let kept = g.clone();
        let offer = offer(&engine, &g, &it).expect("an offer");
        let mark = offer.step.last_resort.as_ref().expect("what it marks");
        assert_eq!((mark.leaves, mark.side), (MarkKind::Forgemark, Side::Prefix));
        assert_eq!(mark.lines, ["+150(142-174) to Evasion Rating"]);
        assert_eq!((mark.target.as_str(), mark.target_lines.clone()), (ACCURACY, vec!["+# to Accuracy Rating".to_string()]));
        assert_eq!(mark.chance.percent(), want.percent());
        assert!(mark.miss.contains("fractured") && mark.miss.contains("for good"), "{}", mark.miss);
        // It is no recovery mark: it frees no place.
        assert_eq!(offer.step.marking, None);
        // The remainder is the route the guide has once the switch is on.
        let on = Guide { last_resort: true, ..g.clone() };
        let remainder = offer.remainder.as_ref().expect("a route that finishes");
        assert_eq!(remainder, &engine.remainder(&on, &it).unwrap());
        assert_eq!(remainder.steps[0], offer.step);
        assert_ne!(remainder, &engine.remainder(&g, &it).unwrap());
        // Asking changes nothing, and on already there is nothing to offer.
        assert_eq!(g, kept);
        assert_eq!(engine.last_resort_offer(&on, &it).unwrap(), None);
    }
    // The switch is saved with the guide; one saved without it loads off.
    let off = guide(&engine, "rare-clean-then-slam", &it, &list);
    let saved = serde_json::to_value(&off).unwrap();
    assert!(saved.get("last_resort").is_none(), "{saved}");
    assert_eq!(serde_json::from_value::<Guide>(saved).unwrap(), off);
    let on = engine.start_with("rare-clean-then-slam", &it, &list, &[], ON).unwrap().guide;
    let saved = serde_json::to_value(&on).unwrap();
    assert_eq!(saved["last_resort"], serde_json::Value::Bool(true));
    assert!(saved.get("marks").is_none(), "{saved}");
    assert_eq!(serde_json::from_value::<Guide>(saved).unwrap(), on);
}

/// An offer without a route says which of the two reasons it is: the route
/// cannot finish, or it does and its first step is another.
#[test]
fn an_offer_without_a_route_says_why() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    let full = guide(&engine, "rare-clean-then-slam", &it, &list);
    assert_eq!(offer(&engine, &full, &it).unwrap().no_remainder, None);

    // Beside the prefix to mark, a suffix only a desecration places.
    let mut list = list;
    list.extend(targets(&[(SKILL_SPEED, None)]));

    // Every bone blocked, nothing ever places it.
    let mut g = Guide { targets: list.clone(), ..full };
    g.blocked = blocked(&["preserved-collarbone", "ancient-collarbone", "gnawed-collarbone"]);
    g.bindings.clear();
    let made = offer(&engine, &g, &it).expect("an offer");
    assert_eq!((made.step.goal, &made.remainder), (Goal::LastResort, &None));
    let on = Guide { last_resort: true, ..g };
    let Err(GuideError::Rejected { rejection }) = engine.remainder(&on, &it) else {
        panic!("the route finishes")
    };
    let why = made.no_remainder.expect("why there is no route");
    assert!(why.to_string().contains(&rejection.to_string()), "{why}");
    assert_eq!(why, NoRemainder::CannotFinish { rejection });

    // Every removal blocked, and the guide's desecration bound to the prefix,
    // whose side is full: nothing else is left. Bound afresh, the desecration
    // goes to the suffix first, and the route finishes.
    let mut g = guide(&engine, "essence-desecrate-double-slam", &it, &full_prefixes().1);
    g.targets = list;
    g.blocked = blocked(&REMOVALS);
    g.bindings = ["desecrate", "reveal", "light"].map(|s| (s.to_string(), ACCURACY.to_string())).into();
    let made = offer(&engine, &g, &it).expect("an offer");
    assert_eq!((made.step.goal, &made.remainder), (Goal::LastResort, &None));
    let on = Guide { last_resort: true, ..g };
    let first = engine.remainder(&on, &it).expect("a route that finishes").steps[0].id.clone();
    let why = made.no_remainder.expect("why there is no route");
    assert!(why.to_string().contains(&format!("`{first}`")), "{why}");
    assert_eq!(why, NoRemainder::BeginsElsewhere { step: first });
}

#[test]
fn a_last_resort_mark_takes_the_highest_grade_that_holds_the_target() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    let taken = |it: &Item, list: &[Target], blocked_ids: &[&str]| -> Vec<String> {
        let offers = offers(&engine, it, list, blocked_ids);
        offers.iter().map(|o| uses(&o.step).to_string()).collect()
    };
    assert_eq!(taken(&it, &list, &[]), ["eternal-gold"; 3]);
    assert_eq!(taken(&it, &list, &["eternal-gold"]), ["auric-gold"; 3]);
    // Increased Rarity's best tier is modifier level 47: Perfect (50) leaves
    // every tier out.
    let rarity = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (RARITY, Some(1)), (FIRE, Some(7))]);
    assert_eq!(taken(&it, &rarity, &[]), ["auric-gold"; 3]);
    // The plain grade, on an item its currency fits, only when it is all
    // that is left.
    let low = ring_at(64, &[P_MANA, P_EVASION, P_LIFE, S_FIRE]);
    assert_eq!(taken(&low, &list, &[]), ["eternal-gold"; 3]);
    assert_eq!(taken(&low, &list, &["eternal-gold", "auric-gold"]), ["vermilion-gold"; 3]);
}

/// Green before the currencies had a lowest item level too: the forge pool a
/// grade needs has no tier above the item's level.
#[test]
fn a_last_resort_mark_is_never_a_grade_above_the_item_level() {
    let engine = shipped();
    // Modifiers and floors an item of level 34 can have, Accuracy Rating at
    // any tier missing: its tiers are levels 1 to 26, 36, 48, 58 and 67.
    let mods = [
        "{ Prefix Modifier \"Cerulean\" (Tier: 8) — Mana }\n+60(55-64) to maximum Mana\n",
        "{ Prefix Modifier \"Fleet\" (Tier: 6) — Evasion }\n+60(52-79) to Evasion Rating\n",
        "{ Prefix Modifier \"Stalwart\" (Tier: 5) — Life }\n+50(40-59) to maximum Life\n",
        S_FIRE,
    ];
    let list = targets(&[(MANA, Some(8)), (LIFE, Some(5)), (ACCURACY, Some(8)), (FIRE, Some(7))]);
    for (level, taken) in [
        (34, "vermilion-gold"),
        (35, "vermilion-gold"),
        (36, "auric-gold"),
        (49, "auric-gold"),
        (50, "auric-gold"),
        (58, "eternal-gold"),
    ] {
        for o in offers(&engine, &ring_at(level, &mods), &list, &[]) {
            assert_eq!(uses(&o.step), taken, "item level {level}");
        }
    }
    // The grade below blocked, nothing above the item's level takes its place.
    no_offers(&engine, &ring_at(34, &mods), &list, &["vermilion-gold"]);
    no_offers(&engine, &ring_at(49, &mods), &list, &["vermilion-gold", "auric-gold"]);
}

#[test]
fn a_bare_forgemark_above_item_level_64_is_never_awaited() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    let bare = P_PERFECT.replace("Perfect Forgemark", "Forgemark");
    for blueprint in REMOVERS {
        let next = |level| {
            let it = ring_at(level, &[P_MANA, &bare, P_LIFE, S_FIRE]);
            let started = engine.start_with(blueprint, &it, &list, &[], ON).unwrap();
            next_step(&started.next).clone()
        };
        // At 64 it is a plain one, whose pool holds the target.
        let step = next(64);
        assert_eq!((step.goal, step.awaits), (Goal::Forge, vec![ACCURACY.to_string()]), "{blueprint}");
        assert!(step.odds.unwrap().percent().is_some_and(|p| p > 0.0 && p < 100.0));
        // Above it the target is missing with its side full, and the mark is
        // what a removal may take.
        for level in [65, 82] {
            let step = next(level);
            assert_eq!((step.goal, step.awaits.len()), (Goal::RemoveUnwanted, 0), "{blueprint} at {level}");
            let loss = step.mark_loss.expect("the mark is at risk");
            assert_eq!((loss.marks[0].kind, &loss.marks[0].currency), (MarkKind::Forgemark, &None));
        }
    }
}

#[test]
fn an_awaited_target_asks_for_no_removal() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    // Full prefixes, the third of them a mark that may become the target.
    let it = ring(&[P_MANA, P_PERFECT, P_LIFE, S_FIRE]);
    for blueprint in REMOVERS {
        let next = |switches| {
            let started = engine.start_with(blueprint, &it, &list, &[], switches).unwrap();
            next_step(&started.next).clone()
        };
        let off = next(Switches::default());
        assert!(off.goal == Goal::RemoveUnwanted || off.goal == Goal::Fill, "{blueprint}: {}", off.goal);
        assert!(off.awaits.is_empty());
        let on = next(ON);
        assert_eq!((on.goal, on.awaits), (Goal::Forge, vec![ACCURACY.to_string()]), "{blueprint}");
    }
    // A mark on the other side is no slot of the target's: nothing awaits.
    let other = ring(&[P_MANA, P_EVASION, P_LIFE, S_FIRE, S_PERFECT]);
    let route = on_route(&engine, "rare-clean-then-slam", &other, &list);
    assert_eq!(route.steps[0].goal, Goal::LastResort);
    // A free slot is still tried before the forge.
    let free = ring(&[P_MANA, P_PERFECT, S_FIRE]);
    let one = targets(&[(MANA, Some(5)), (ACCURACY, Some(3)), (FIRE, Some(7))]);
    // Close a side starts only where one side is closable.
    for blueprint in &REMOVERS[1..] {
        let route = on_route(&engine, blueprint, &free, &one);
        assert_eq!(route.steps[0].goal, Goal::Desecrate, "{blueprint}");
    }
}

#[test]
fn a_missed_forge_ends_the_craft_failed() {
    let engine = shipped();
    let (_, list) = full_prefixes();
    let it = ring(&[P_MANA, P_PERFECT, P_LIFE, S_FIRE]);
    let want = accuracy_share(&it, &[MANA, LIFE, FIRE], 50);
    for blueprint in REMOVERS {
        let started = engine.start_with(blueprint, &it, &list, &[], ON).unwrap();
        let forge = next_step(&started.next);
        assert_eq!((forge.goal, forge.miss), (Goal::Forge, Some(StepMiss::Failed)));
        assert_eq!(forge.odds.as_ref().unwrap().percent(), want.percent());
        let basis = format!("{:?}", forge.odds);
        assert!(basis.contains("forgemark-ordinary-pool"), "{basis}");
        let chance = started.route.chance.chance.unwrap();
        assert!((chance * 100.0 - want.percent().unwrap()).abs() < 1e-9, "{chance}");

        let after = |came: &str| {
            let mut g = started.guide.clone();
            let it_after = ring(&[P_MANA, &fractured(came), P_LIFE, S_FIRE]);
            let outcome = observe(&engine, &mut g, &it, &it_after);
            (outcome, g)
        };
        let (hit, g) = after(P_ACCURACY);
        assert_eq!((hit.result, &hit.next, &g.status), (OutcomeKind::Hit, &Next::Done, &Status::Done));
        assert_eq!(hit.gained.len(), 1);
        // Another modifier, and the target's below its floor.
        for came in [P_EVASION, P_LOW_ACCURACY] {
            let (miss, g) = after(came);
            assert_eq!(miss.result, OutcomeKind::Miss, "{blueprint}: {:?}", miss.reasons);
            let Next::Stuck { failed, .. } = &miss.next else {
                panic!("{blueprint}: {:?}", miss.next)
            };
            assert!(failed.iter().any(|f| f.contains("the craft failed")), "{failed:?}");
            assert!(matches!(g.status, Status::Stuck { .. }));
        }
    }
    // Without an awaited target the forge stays certain.
    let done = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(7))]);
    let started = engine.start_with("rare-clean-then-slam", &it, &done, &[], ON).unwrap();
    let forge = next_step(&started.next);
    assert_eq!((forge.goal, forge.miss, certain(forge)), (Goal::Forge, Some(StepMiss::None), true));
    assert!(forge.awaits.is_empty());
}

/// Two targets missing, a prefix and a suffix, each side full.
fn two_sides() -> (Item, Vec<Target>) {
    (
        ring(&[P_MANA, P_LIFE, P_EVASION, S_FIRE, S_COLD, S_DEXTERITY]),
        targets(&[
            (MANA, Some(5)),
            (LIFE, Some(4)),
            (ACCURACY, Some(3)),
            (FIRE, Some(7)),
            (COLD, Some(5)),
            (LIGHTNING, Some(3)),
        ]),
    )
}

#[test]
fn two_awaited_targets_have_an_unknown_chance() {
    let engine = shipped();
    let (it, list) = two_sides();
    for blueprint in ["essence-desecrate-double-slam", "rare-clean-then-slam"] {
        let route = on_route(&engine, blueprint, &it, &list);
        let goals: Vec<Goal> = route.steps.iter().map(|s| s.goal).collect();
        assert_eq!(goals, [Goal::LastResort, Goal::LastResort, Goal::Forge]);
        let forge = &route.steps[2];
        assert_eq!(forge.awaits, [ACCURACY, LIGHTNING]);
        assert_eq!(forge.odds.as_ref().unwrap().percent(), None);
        let why = format!("{:?}", forge.odds);
        assert!(why.contains("how marks forged together exclude each other is not established"), "{why}");
        // The first mark's own chance is known, and told as forged alone.
        assert!(route.steps[0].last_resort.as_ref().unwrap().chance.percent().is_some());
        assert_eq!(route.chance.chance, None);
        assert_eq!(route.chance.unknown.as_ref().unwrap().step.as_deref(), Some("forge"));
    }
    // One awaited beside another mark: that mark's chance, as if alone.
    let (_, list) = full_prefixes();
    let beside = ring(&[P_MANA, P_PERFECT, P_LIFE, S_FIRE, S_PERFECT]);
    let route = on_route(&engine, "rare-clean-then-slam", &beside, &list);
    let forge = route.steps.last().unwrap();
    assert_eq!((forge.goal, forge.awaits.as_slice()), (Goal::Forge, &[ACCURACY.to_string()][..]));
    let want = accuracy_share(&beside, &[MANA, LIFE, FIRE], 50);
    assert_eq!(forge.odds.as_ref().unwrap().percent(), want.percent());
    let basis = format!("{:?}", forge.odds);
    assert!(basis.contains("as if forged alone"), "{basis}");
}

/// The reroll route's safe swap is no `ruin` where its removal is certain,
/// and is one where it may take a target from the full side it lands on.
#[test]
fn a_swap_that_could_take_a_target_gets_the_offer() {
    let engine = shipped();
    let cannot = blocked(&REMOVALS);
    let list = targets(&[(MANA, Some(5)), (FIRE, Some(7)), (COLD, Some(5)), (REGEN, Some(2))]);
    let first = |it: &Item, switches| {
        let started = engine.start_with("chaos-reroll", it, &list, &cannot, switches).unwrap();
        (next_step(&started.next).clone(), started.guide)
    };
    // Full suffixes, two of them hit: the swap may take either.
    let it = ring(&[P_MANA, S_FIRE, S_COLD, S_DEXTERITY]);
    let (swap, g) = first(&it, Switches::default());
    assert_eq!((swap.id.as_str(), swap.placed), ("swap", Some(Placed::LowestLoss)));
    let offer = offer(&engine, &g, &it).expect("an offer");
    let mark = offer.step.last_resort.as_ref().unwrap();
    assert_eq!((mark.side, mark.lines.as_slice()), (Side::Suffix, &["+14(13-16) to Dexterity".to_string()][..]));
    assert_eq!(offer.step.awaits, [REGEN]);
    assert_eq!(first(&it, ON).0.goal, Goal::LastResort);
    // Nothing on the item is a target it could lose: the swap goes ahead.
    let safe = ring(&[S_DEXTERITY]);
    let (swap, g) = first(&safe, Switches::default());
    assert_eq!((swap.id.as_str(), swap.placed), ("swap", Some(Placed::Certain)));
    assert_eq!(engine.last_resort_offer(&g, &safe).unwrap(), None);
    // The target already left to a mark: no swap may cost a target for it.
    let waits = ring(&[P_MANA, S_FIRE, S_COLD, S_PERFECT]);
    assert_eq!(first(&waits, Switches::default()).0.id, "swap");
    assert_eq!(first(&waits, ON).0.goal, Goal::Forge);
}

#[test]
fn the_guide_follows_a_last_resort_mark_to_the_forge() {
    let engine = shipped();
    let (it, list) = full_prefixes();
    let started = engine.start_with("rare-clean-then-slam", &it, &list, &[], ON).unwrap();
    let step = next_step(&started.next);
    assert_eq!(&engine.current(&started.guide, &it).unwrap().last_resort, &step.last_resort);
    let after = |mods: &[&str]| {
        let mut g = started.guide.clone();
        (observe(&engine, &mut g, &it, &ring(mods)), g)
    };
    let (outcome, g) = after(&[P_MANA, P_PERFECT, P_LIFE, S_FIRE]);
    assert_eq!(outcome.result, OutcomeKind::Hit, "{:?}", outcome.reasons);
    assert_eq!(next_step(&outcome.next).goal, Goal::Forge);
    assert!(g.last_resort);
    // Another grade, another modifier marked, or none.
    let greater = P_PERFECT.replace("Perfect", "Greater");
    for mods in [
        [P_MANA, &greater, P_LIFE, S_FIRE],
        [P_MANA, P_EVASION, P_PERFECT, S_FIRE],
        [P_MANA, P_RARITY, P_LIFE, S_FIRE],
    ] {
        assert_eq!(after(&mods).0.result, OutcomeKind::Unexpected, "{mods:?}");
    }
}

/// The limit the crate's README and the module state: two marks on the
/// missing target's side, and the chance is the first one's in the item's
/// order, whichever grade it is.
#[test]
fn two_forgemarks_on_a_side_show_the_first_ones_chance() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5)), (ACCURACY, Some(3)), (FIRE, Some(7))]);
    let greater = P_PERFECT.replace("Perfect", "Greater");
    let shown = |mods: &[&str]| {
        let route = on_route(&engine, "rare-clean-then-slam", &ring(mods), &list);
        let forge = route.steps.last().unwrap();
        assert_eq!((forge.goal, forge.awaits.as_slice()), (Goal::Forge, &[ACCURACY.to_string()][..]));
        forge.odds.as_ref().unwrap().percent().unwrap()
    };
    let greater_first = shown(&[P_MANA, &greater, P_PERFECT, S_FIRE]);
    let perfect_first = shown(&[P_MANA, P_PERFECT, &greater, S_FIRE]);
    let it = ring(&[P_MANA, S_FIRE]);
    let share = |level| accuracy_share(&it, &[MANA, FIRE], level).percent().unwrap();
    assert_eq!((greater_first, perfect_first), (share(35), share(50)));
    assert_ne!(greater_first, perfect_first);
}

/// Every mark step and the forge say in words what cannot be undone.
#[test]
fn the_mark_step_and_the_forge_step_say_they_are_final() {
    let engine = shipped();
    let every = |warning: &str| {
        for said in ["gone the moment it is marked", "fractured", "nothing on the item can be marked"] {
            assert!(warning.contains(said), "{said}: {warning}");
        }
    };
    // A recovery mark, by the kind it leaves.
    let missed = ring(&[P_MANA, P_LIFE, S_FIRE, S_WRONG]);
    let list = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(7)), (SKILL_SPEED, None)]);
    for (cannot, says) in [
        (vec![], "becomes a random suffix"),
        (blocked(&GOLDS), "one of the item class's Bloodforged modifiers"),
    ] {
        let started = engine
            .start_with_marks("rare-clean-then-slam", &missed, &list, &cannot, true)
            .unwrap();
        let marking = next_step(&started.next).marking.clone().expect("a mark step");
        every(&marking.warning);
        assert!(marking.warning.contains(&marking.lines[0]), "{}", marking.warning);
        assert!(marking.warning.contains(says), "{says}: {}", marking.warning);
    }
    // The last resort names its target and the chance.
    let (it, list) = full_prefixes();
    let route = on_route(&engine, "rare-clean-then-slam", &it, &list);
    let mark = route.steps[0].last_resort.as_ref().unwrap();
    every(&mark.warning);
    for said in ["+150(142-174) to Evasion Rating", "+# to Accuracy Rating` at tier 3 or better", "% of the time"] {
        assert!(mark.warning.contains(said), "{said}: {}", mark.warning);
    }
    // The forge: final either way, and where it may miss, that this ends
    // the craft.
    let warning = &route.steps[1].forge.as_ref().unwrap().warning;
    assert!(warning.contains("final") && warning.contains("nothing on the item can be marked"));
    assert!(warning.contains("the craft has failed"), "{warning}");
    let done = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(7))]);
    let marked = ring(&[P_MANA, P_PERFECT, P_LIFE, S_FIRE]);
    let route = on_route(&engine, "rare-clean-then-slam", &marked, &done);
    let warning = &route.steps[0].forge.as_ref().unwrap().warning;
    assert!(warning.contains("final") && !warning.contains("the craft has failed"), "{warning}");
}

/// Its mark currency is counted like any other use and the bench is no
/// currency, whether the forge's chance is known or not.
#[test]
fn a_route_ending_in_an_awaited_forge_counts_its_mark_currency() {
    let engine = shipped();
    let prices = PriceBook::new(BTreeMap::from([("eternal-gold".to_string(), 3.0)])).unwrap();
    let (it, list) = full_prefixes();
    let route = on_route(&engine, "rare-clean-then-slam", &it, &list);
    let chance = route.chance.chance.unwrap();
    assert_eq!(route.chance.uses, Some(BTreeMap::from([("eternal-gold".to_string(), 1.0)])));
    let cost = route_cost(&route.chance, &prices, None);
    assert!(cost.complete && !cost.certain);
    assert_eq!(cost.attempt, Some(3.0));
    assert!((cost.per_item.unwrap() - 3.0 / chance).abs() < 1e-9);
    assert!(forges(&route.steps));

    // Unknown odds: the partial total holds both marks.
    let (it, list) = two_sides();
    let route = on_route(&engine, "rare-clean-then-slam", &it, &list);
    assert_eq!(route.chance.uses, None);
    assert_eq!(route.chance.partial, Some(BTreeMap::from([("eternal-gold".to_string(), 2.0)])));
    let cost = route_cost(&route.chance, &prices, None);
    assert_eq!((cost.attempt, cost.per_item), (Some(6.0), None));
}
