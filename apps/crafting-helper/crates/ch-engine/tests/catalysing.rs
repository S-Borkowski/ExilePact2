//! Catalysts and Omen of Catalysing Exaltation on the general routes
//! (docs/models/crafting-slots-spec.md, "Catalysing Exaltation in state
//! order"): the favour in the odds, what one use spends, and the choice by
//! price between a route's plan with such slams and without.
//!
//! `the_favour_matches_the_simulators_counts` is the positive control: the
//! simulator's own counts (`catalysing-favour`,
//! docs/crafting-helper/crafting-helper-research.md) show the favour of
//! five, and today's pool, whose weights moved since, is held to it. The
//! baseline compares the shipped blueprints, the switch off, with copies
//! without the new alternatives. The model's side of the rule is held to the
//! engine in `tests/slots.rs`.

mod common;

use ch_engine::ch_data::{self, Kind, Section};
use ch_engine::ch_item::Item;
use ch_engine::cost::{route_cost, BasePrice, PriceBook};
use ch_engine::{
    catalyst_count, catalyst_tag, cheapest, CatalystUse, ChosenAction, Engine, ExaltGrade, Next,
    Odds, Plan, Route, StepView, Switches, CATALYSING_OMEN, CATALYST_NOTE,
};
use common::{blocked, crate_dir, item, parse, shipped, targets};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";
const FLESH: &str = "flesh-catalyst";
const LISTED: &str = "jewellery-catalyst-exalt";

/// Mana T4; Fire Resistance T4, Cold Resistance T5 and a desecrated Skill
/// Speed, the suffixes full. Life is missing, so every route slams for it.
const RING: &str = "slots/rare-suffixes-full.txt";
const LIST: [(&str, Option<u32>); 5] = [
    (MANA, Some(4)),
    (LIFE, Some(4)),
    (FIRE, Some(4)),
    (COLD, Some(5)),
    (SKILL_SPEED, Some(1)),
];

/// The blueprints with a side slam.
const SLAMS: [&str; 6] = [
    "chaos-reroll",
    "chaos-reroll-fracture-first",
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
];
const ROUTE: &str = "rare-clean-then-slam";

fn on(grade: ExaltGrade) -> Switches {
    Switches {
        catalysing: Some(grade),
        ..Switches::default()
    }
}

fn plan_on(rel: &str, list: &[(&str, Option<u32>)], ids: &[&str], switches: Switches) -> Plan {
    shipped()
        .plan_with(&item(rel), &targets(list), &blocked(ids), switches)
        .unwrap_or_else(|e| panic!("{rel}: the engine refuses it: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

fn action(step: &StepView) -> &ChosenAction {
    step.action.as_ref().expect("an action")
}

/// A chosen action's orb, omens and catalyst.
fn used(step: &StepView) -> (&str, Vec<&str>, Option<&str>) {
    let a = action(step);
    let omens = a.omens.iter().map(String::as_str).collect();
    (a.uses.as_str(), omens, a.catalyst.as_ref().map(|c| c.id))
}

/// A known chance: percent and basis.
fn known(step: &StepView) -> (f64, &str) {
    match step.odds.as_ref().expect("odds") {
        Odds::Known { percent, basis, .. } => (*percent, basis),
        Odds::Unknown { reason } => panic!("unknown odds: {reason}"),
    }
}

/// A rare ring of item level `level` with no modifier.
fn empty_ring(level: u32) -> Item {
    parse(&format!(
        "Item Class: Rings\nRarity: Rare\nTest Band\nRuby Ring\n--------\nItem Level: {level}\n"
    ))
}

/// One slam and nothing else, on `side` or on either: the three Catalysing
/// alternatives, then the three plain ones.
fn slam_only(side: bool) -> Engine {
    let mut text = String::from(
        "id = \"test-slam-only\"\nname = \"Test\"\nclasses = [\"Rings\", \"Amulets\", \"Belts\"]\n\
         source = \"ch-engine tests\"\norder = \"state\"\n\
         relies_on = []\n\n[[start]]\nrarity = [\"rare\"]\n\n\
         [[step]]\nid = \"slam\"\nsay = \"Exalt\"\ngoal = \"add-wanted\"\n",
    );
    if side {
        text.push_str("side = \"target\"\n");
    }
    let side = if side { "\"side-omen\"" } else { "" };
    for omen in [format!("\"{CATALYSING_OMEN}\", "), String::new()] {
        for orb in ["perfect-exalted-orb", "greater-exalted-orb", "exalted-orb"] {
            text.push_str(&format!(
                "\n[[step.action]]\ncurrency = \"{orb}\"\nomens = [{omen}{side}]\n"
            ));
        }
    }
    let checked = ch_engine::ch_blueprint::check("test-slam-only.toml", &text)
        .unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Engine::new(vec![checked]).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The chance, in percent, that one slam of `grade` on an empty ring of item
/// level 82 lands a modifier with `tag`: the sum over its modifiers, each
/// the only target, at any tier. `favoured` brings the tag's catalyst, the
/// only one not blocked; else the omen is blocked.
fn chance_of_tag(tag: &str, grade: ExaltGrade, prefix_only: bool, favoured: bool) -> f64 {
    let engine = slam_only(prefix_only);
    let ring = empty_ring(82);
    let (data, variant) = ch_data::variant_of(&ring).unwrap();
    let mut off: Vec<&str> = ExaltGrade::ALL
        .iter()
        .filter(|g| **g != grade)
        .map(|g| g.orb())
        .collect();
    if favoured {
        let ids = ch_engine::ch_blueprint::catalogue::CATALOGUE.iter().map(|e| e.id);
        off.extend(ids.filter(|id| catalyst_tag(id).is_some_and(|t| t != tag)));
    } else {
        off.push(CATALYSING_OMEN);
    }
    let mut sum = 0.0;
    let mut counted = 0;
    for m in data.mods.iter().filter(|m| m.section == Section::Normal) {
        let tiers = m.tiers_on(variant).iter().filter(|t| t.ilvl <= 82);
        let Some(worst) = tiers.map(|t| t.tier).max() else {
            continue;
        };
        if !m.tags.iter().any(|t| t == tag) || (prefix_only && m.kind != Kind::Prefix) {
            continue;
        }
        let list = targets(&[(m.id.as_str(), Some(worst))]);
        let plan = engine
            .plan_with(&ring, &list, &blocked(&off), on(grade))
            .unwrap();
        let step = &route(&plan, "test-slam-only").steps[0];
        assert_eq!(action(step).uses, grade.orb(), "{}", m.id);
        assert_eq!(action(step).catalyst.is_some(), favoured, "{}", m.id);
        sum += known(step).0;
        counted += 1;
    }
    assert!(counted > 0, "no {tag} modifier on a ring");
    sum
}

/// A chance in percent once every modifier it counts weighs five times.
fn five_fold(plain: f64) -> f64 {
    let p = plain / 100.0;
    500.0 * p / (1.0 + 4.0 * p)
}

/// Positive control. Craft of Exile 2's counts on an empty ring of item level
/// 82 (`catalysing-favour`), without and with the catalyst: every modifier of
/// its tag weighs five times, with any orb grade and on one side too. The
/// counts are of its 1.0.0.5.2 weights, which the game's patch 1.0.1 moved,
/// so they are evidence for the favour and not for today's chance.
#[test]
fn the_favour_matches_the_simulators_counts() {
    use ExaltGrade::{Greater, Perfect, Plain};
    for (tag, grade, prefix_only, plain, favoured) in [
        ("life", Plain, false, 13.3, 43.4),
        ("mana", Plain, false, 17.0, 50.6),
        ("life", Greater, false, 9.5, 34.4),
        ("life", Perfect, false, 6.9, 27.0),
        ("life", Plain, true, 11.5, 39.4),
    ] {
        let case = format!("{tag}, {grade:?}, prefixes only {prefix_only}");
        let worked = five_fold(plain);
        assert!(
            (worked - favoured).abs() < 0.1,
            "{case}: five times gives {worked:.2}%, the simulator counted {favoured}%"
        );
        // Today's pool, under the same favour.
        let without = chance_of_tag(tag, grade, prefix_only, false);
        let with = chance_of_tag(tag, grade, prefix_only, true);
        assert!(with > without, "{case}");
        assert!(
            (with - five_fold(without)).abs() < 1e-6,
            "{case}: {without:.3}% becomes {with:.3}%"
        );
    }
}

/// Today's chances beside the simulator's own weights of 2026-12-24 (its
/// 1.0.1.1 data): life on either side, and on the prefix side without and
/// with the favour (`catalysing-with-side-omen`).
#[test]
fn todays_life_chance_is_the_simulators() {
    for (prefix_only, favoured, simulator) in
        [(false, false, 12.1), (true, false, 10.6), (true, true, 37.2)]
    {
        let ours = chance_of_tag("life", ExaltGrade::Plain, prefix_only, favoured);
        assert!(
            (ours - simulator).abs() < 0.1,
            "prefixes only {prefix_only}, favoured {favoured}: {ours:.2}%, \
             the simulator says {simulator}%"
        );
    }
}

/// The new alternatives of a shipped slam, with and without a side omen.
fn without_catalysing() -> Engine {
    let copies = SLAMS.map(|name| {
        let path = crate_dir().join(format!("../../blueprints/{name}.toml"));
        let mut text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n");
        let mut left_out = 0;
        for orb in ExaltGrade::ALL.map(ExaltGrade::orb) {
            for side in [", \"side-omen\"", ""] {
                let block = format!(
                    "\n[[step.action]]\ncurrency = \"{orb}\"\nomens = [\"{CATALYSING_OMEN}\"{side}]\n"
                );
                left_out += text.matches(&block).count();
                text = text.replace(&block, "\n");
            }
        }
        assert_eq!(left_out, if name == "close-a-side" { 6 } else { 3 }, "{name}");
        assert!(!text.contains(CATALYSING_OMEN), "{name}");
        ch_engine::ch_blueprint::check(&format!("blueprints/{name}.toml"), &text)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    });
    Engine::new(copies.into()).unwrap_or_else(|e| panic!("the copies do not load: {e:?}"))
}

/// Leaves out an action's place among its step's alternatives, which the
/// three new ones move.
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

/// Baseline: the switch off, every route of the six blueprints is the one
/// planned without the three alternatives, step for step, chance and
/// rejections included; also with every catalyst's omen usable, and with
/// every plain exalt blocked.
#[test]
fn the_switch_off_plans_as_before_baseline() {
    let (now, before) = (shipped(), without_catalysing());
    let mut slams = 0;
    let prefix_missing = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))];
    let exalts = ["exalted-orb", "greater-exalted-orb", "perfect-exalted-orb"];
    let cases: [(&str, &[(&str, Option<u32>)], &[&str]); 4] = [
        (RING, &LIST, &[]),
        (RING, &LIST, &["perfect-exalted-orb"]),
        (RING, &LIST, &exalts),
        ("engine/ring-rare-mana-fire.txt", &prefix_missing, &[]),
    ];
    for (rel, list, ids) in cases {
        let read = |engine: &Engine| {
            let plan = engine
                .plan(&item(rel), &targets(list), &blocked(ids))
                .unwrap();
            let mut routes: Vec<(String, serde_json::Value)> = Vec::new();
            for r in plan.routes.iter().filter(|r| SLAMS.contains(&r.blueprint.as_str())) {
                assert_eq!(r.catalysing, None);
                let mut v = serde_json::json!({
                    "steps": r.steps, "complete": r.complete, "chance": r.chance,
                });
                drop_places(&mut v);
                routes.push((r.blueprint.clone(), v));
            }
            for r in plan.rejected.iter().filter(|r| SLAMS.contains(&r.blueprint.as_str())) {
                routes.push((r.blueprint.clone(), serde_json::json!(r.reason)));
            }
            routes.sort_by(|a, b| a.0.cmp(&b.0));
            routes
        };
        let (new, old) = (read(&now), read(&before));
        assert_eq!(new.len(), SLAMS.len(), "{rel}");
        assert_eq!(new, old, "{rel}, blocked {ids:?}");
        slams += old
            .iter()
            .filter(|(_, v)| v.to_string().contains("side-slam"))
            .count();
    }
    assert!(slams > 0, "no route slams: the baseline shows nothing");
}

/// Target: the slam names its orb, the omen and its catalyst, and one attempt
/// spends one omen, one orb and the average count of catalysts for each use.
#[test]
fn a_catalysing_slam_counts_its_catalysts_and_omen() {
    let plan = plan_on(RING, &LIST, &[], on(ExaltGrade::Greater));
    let r = route(&plan, ROUTE);
    assert_eq!(r.catalysing, Some(ExaltGrade::Greater));
    let step = &r.steps[0];
    assert_eq!(
        used(step),
        ("greater-exalted-orb", vec![CATALYSING_OMEN], Some(FLESH))
    );
    assert_eq!(
        action(step).catalyst,
        Some(CatalystUse {
            id: "flesh-catalyst",
            name: "Flesh Catalyst",
            tag: "life",
            quality: 20,
            count: 16.8,
            counted_level: 82,
            item_level: 76,
        })
    );
    let (percent, basis) = known(step);
    let off = plan_on(RING, &LIST, &["perfect-exalted-orb"], Switches::default());
    let (plain, plain_basis) = known(&route(&off, ROUTE).steps[0]);
    assert!(percent > plain * 3.0, "{percent} against {plain}");
    for said in ["Flesh Catalyst", "20%", "catalysing-favour", "not measured in game"] {
        assert!(basis.contains(said), "{basis}");
        assert!(!plain_basis.contains(said), "{plain_basis}");
    }
    let uses = &step.expected_uses;
    let slams = uses[CATALYSING_OMEN];
    assert!(slams >= 1.0, "{uses:?}");
    assert!((uses["greater-exalted-orb"] - slams).abs() < 1e-9);
    assert!((uses[FLESH] - 16.8 * slams).abs() < 1e-9);
    // The route's chance rests on the same favoured draw.
    let (with, without) = (&r.chance, &route(&off, ROUTE).chance);
    let slams_in = |c: &ch_engine::RouteChance, orb: &str| c.uses.as_ref().unwrap()[orb];
    assert!(
        slams_in(with, "greater-exalted-orb") < slams_in(without, "greater-exalted-orb"),
        "{with:?} {without:?}"
    );
}

/// Target: the quality is spent on a miss as on a hit, so the next slam takes
/// the catalysts again; the guide keeps the switch it started with, and does
/// so through its saved form.
#[test]
fn a_miss_takes_the_catalysts_again() {
    let engine = shipped();
    let list = targets(&LIST);
    let before = item(RING);
    let started = engine
        .start_with(ROUTE, &before, &list, &[], on(ExaltGrade::Plain))
        .unwrap();
    let mut guide = started.guide;
    let saved = serde_json::to_value(&guide).unwrap();
    assert_eq!(saved["catalysing"], "exalted-orb");
    let Next::Step { step, .. } = &started.next else {
        panic!("{:?}", started.next)
    };
    let slam = ("exalted-orb", vec![CATALYSING_OMEN], Some(FLESH));
    assert_eq!(used(step), slam);
    let text = common::item_text(RING);
    let missed = "{ Prefix Modifier \"Hoarder's\" (Tier: 3) — }\n\
                  12(11-14)% increased Rarity of Items found\n";
    let at = text.find("{ Suffix Modifier").unwrap();
    let after = parse(&format!("{}{missed}{}", &text[..at], &text[at..]));
    common::observe(&engine, &mut guide, &before, &after);
    assert_eq!(guide.catalysing, Some(ExaltGrade::Plain));
    let next = engine.current(&guide, &after).unwrap();
    assert_eq!(used(&next), slam);
    // Every use counts all of it: 16.8 for each slam the chain expects, of
    // Life's catalyst or, after an annulment took the Mana, of Mana's.
    let uses = started.route.chance.uses.as_ref().unwrap();
    assert!(uses[CATALYSING_OMEN] > 1.5, "{uses:?}");
    let catalysts: f64 = uses
        .iter()
        .filter(|(id, _)| catalyst_tag(id).is_some())
        .map(|(_, n)| n)
        .sum();
    assert!((catalysts / uses[CATALYSING_OMEN] - 16.8).abs() < 1e-9, "{uses:?}");
    // A guide saved before the switch existed has it off, and writes none.
    let mut old = saved;
    old.as_object_mut().unwrap().remove("catalysing");
    let old: ch_engine::Guide = serde_json::from_value(old).unwrap();
    assert_eq!(old.catalysing, None);
    assert!(serde_json::to_value(&old).unwrap().get("catalysing").is_none());
}

/// A price for everything the routes may spend, `catalyst` for each catalyst.
fn prices(catalyst: f64, omen: f64) -> PriceBook {
    let ids = ch_engine::ch_blueprint::catalogue::CATALOGUE.iter().map(|e| e.id);
    let price = |id: &str| match id {
        CATALYSING_OMEN => omen,
        "exalted-orb" => 1.0,
        "greater-exalted-orb" => 5.0,
        "perfect-exalted-orb" => 60.0,
        id if catalyst_tag(id).is_some() => catalyst,
        _ => 10.0,
    };
    PriceBook::new(ids.map(|id| (id.to_string(), price(id))).collect()).unwrap()
}

fn priced(book: Option<&PriceBook>, base: Option<BasePrice>) -> Plan {
    shipped()
        .plan_priced(&item(RING), &targets(&LIST), &[], Switches::default(), book, base)
        .unwrap()
}

/// Target: each route takes the cheapest of its four plans, the base price
/// counted, and stays without catalysts where they cost more than they save.
#[test]
fn the_cheaper_plan_is_chosen() {
    let base = BasePrice::new(300.0).unwrap();
    let mut chosen = Vec::new();
    for (catalyst, omen) in [(0.1, 1.0), (0.1, 40.0), (200.0, 400.0)] {
        let book = prices(catalyst, omen);
        let plan = priced(Some(&book), Some(base));
        let kept = route(&plan, ROUTE);
        let cost = |switches: Switches| {
            let plan = plan_on(RING, &LIST, &[], switches);
            route_cost(&route(&plan, ROUTE).chance, &book, Some(base)).per_item.unwrap()
        };
        let off = cost(Switches::default());
        let grades = ExaltGrade::ALL.map(|g| (g, cost(on(g))));
        let low = grades.iter().fold(off, |low, (_, c)| low.min(*c));
        let ours = route_cost(&kept.chance, &book, Some(base)).per_item.unwrap();
        assert!((ours - low).abs() < 1e-6, "{ours} against {off} and {grades:?}");
        assert_eq!(kept.catalysing, cheapest(Some(off), &grades.map(|(g, c)| (g, Some(c)))));
        chosen.push(kept.catalysing);
    }
    assert!(chosen[0].is_some() && chosen[1].is_some(), "{chosen:?}");
    assert_eq!(chosen[2], None, "dear catalysts are not worth it");
    // The pure rule: a tie goes to off, then to the lower grade.
    use ExaltGrade::{Greater, Perfect, Plain};
    assert_eq!(cheapest(Some(10.0), &[(Plain, Some(10.0))]), None);
    let tied = [(Perfect, Some(9.0)), (Greater, Some(9.0)), (Plain, None)];
    assert_eq!(cheapest(Some(10.0), &tied), Some(Greater));
    assert_eq!(cheapest(None, &tied), None);
}

/// Baseline: with no prices, and with the omen or the one catalyst that helps
/// unpriced, the plan is the plan with the switch off.
#[test]
fn no_price_no_catalysing() {
    let off = plan_on(RING, &LIST, &[], Switches::default());
    assert_eq!(priced(None, None), off);
    let without = |id: &str| {
        let full = prices(0.1, 1.0);
        let ids = ch_engine::ch_blueprint::catalogue::CATALOGUE.iter().map(|e| e.id);
        let some = ids.filter(|x| *x != id).filter_map(|x| Some((x.to_string(), full.get(x)?)));
        PriceBook::new(some.collect()).unwrap()
    };
    // The control: with them priced the route does take the catalysts.
    assert!(route(&priced(Some(&prices(0.1, 1.0)), None), ROUTE).catalysing.is_some());
    for id in [CATALYSING_OMEN, FLESH] {
        assert_eq!(priced(Some(&without(id)), None), off, "{id} unpriced");
    }
}

/// Baseline: no state-ordered route uses catalysts on a jewel, whatever the
/// switch and the prices say.
#[test]
fn a_jewel_takes_no_catalysing() {
    let jewel = "engine/jewels-rare-sapphire.txt";
    let list = [
        ("prefix-increased-maximum-energy-shield", Some(1)),
        ("prefix-increased-spell-damage", Some(1)),
    ];
    let off = plan_on(jewel, &list, &[], Switches::default());
    assert!(!off.routes.is_empty(), "{:?}", off.rejected);
    for grade in ExaltGrade::ALL {
        let plan = plan_on(jewel, &list, &[], on(grade));
        assert_eq!(plan.routes.len(), off.routes.len());
        for (now, was) in plan.routes.iter().zip(&off.routes) {
            assert_eq!((&now.steps, &now.chance), (&was.steps, &was.chance), "{}", now.blueprint);
        }
    }
    let book = prices(0.1, 1.0);
    let plan = shipped()
        .plan_priced(&item(jewel), &targets(&list), &[], Switches::default(), Some(&book), None)
        .unwrap();
    assert_eq!(plan, off);
}

/// Target: the omen, the switch's orb or the target's catalyst blocked, the
/// step takes the plain slam it takes without the three.
#[test]
fn a_blocked_catalyst_or_omen_takes_the_plain_slam() {
    // Mana's too: an annulment may take it, and its slam is then favoured.
    for ids in [&[CATALYSING_OMEN][..], &[FLESH, "neural-catalyst"]] {
        let plan = plan_on(RING, &LIST, ids, on(ExaltGrade::Perfect));
        let off = plan_on(RING, &LIST, ids, Switches::default());
        let (now, was) = (route(&plan, ROUTE), route(&off, ROUTE));
        assert_eq!(used(&now.steps[0]), ("perfect-exalted-orb", vec![], None), "{ids:?}");
        assert_eq!((&now.steps, &now.chance), (&was.steps, &was.chance), "{ids:?}");
        let book = prices(0.1, 1.0);
        let priced = shipped()
            .plan_priced(
                &item(RING),
                &targets(&LIST),
                &blocked(ids),
                Switches::default(),
                Some(&book),
                None,
            )
            .unwrap();
        assert_eq!(route(&priced, ROUTE), was, "{ids:?}");
    }
    let plan = plan_on(RING, &LIST, &["perfect-exalted-orb"], on(ExaltGrade::Perfect));
    let step = &route(&plan, ROUTE).steps[0];
    assert_eq!(used(step), ("greater-exalted-orb", vec![], None));
}

/// Target: each grade narrows the pool by its own modifier level, and the
/// favour counts on what is left: the odds are the plain slam's with the
/// tag's weights five times, for all three.
#[test]
fn every_orb_grade_counts_the_favour() {
    let mut seen = Vec::new();
    for grade in ExaltGrade::ALL {
        let others: Vec<&str> = ExaltGrade::ALL
            .iter()
            .filter(|g| **g != grade)
            .map(|g| g.orb())
            .collect();
        let with = plan_on(RING, &LIST, &others, on(grade));
        let without = plan_on(RING, &LIST, &others, Switches::default());
        let (step, plain) = (&route(&with, ROUTE).steps[0], &route(&without, ROUTE).steps[0]);
        assert_eq!(used(step), (grade.orb(), vec![CATALYSING_OMEN], Some(FLESH)));
        assert_eq!(used(plain), (grade.orb(), vec![], None));
        assert_eq!(action(step).min_modifier_level, action(plain).min_modifier_level);
        let (Some(Odds::Known { hits, total, .. }), Some(Odds::Known { hits: h, total: t, .. })) =
            (&step.odds, &plain.odds)
        else {
            panic!("{:?} {:?}", step.odds, plain.odds)
        };
        assert_eq!(*hits, 5 * h, "{grade:?}");
        // The pool grows by four times the weight of all its life modifiers,
        // the target's at least.
        assert!(*total >= t + 4 * h, "{grade:?}: {total} from {t}");
        seen.push(known(step).0);
    }
    // The narrower pool of a Greater orb leaves Life T4 more of the weight.
    assert!(seen[0] < seen[1] && seen[2] != seen[1], "{seen:?}");
}

/// Target: a counted level gives its own count, one between two the higher
/// one's, one above the last the last's; nothing is interpolated.
#[test]
fn the_catalyst_count_follows_the_item_level() {
    for (level, count, counted) in [
        (1, 1.0, 1),
        (20, 2.0, 20),
        (40, 3.0, 40),
        (60, 7.0, 60),
        (70, 10.0, 75),
        (75, 10.0, 75),
        (80, 16.8, 82),
        (82, 16.8, 82),
        (83, 16.9, 100),
        (100, 16.9, 100),
        (101, 16.9, 100),
    ] {
        assert_eq!(catalyst_count(level), (count, counted), "level {level}");
    }
    // The step carries both levels.
    let ring = parse(&common::item_text(RING).replace("Item Level: 76", "Item Level: 75"));
    let plan = shipped()
        .plan_with(&ring, &targets(&LIST), &[], on(ExaltGrade::Plain))
        .unwrap();
    let c = action(&route(&plan, ROUTE).steps[0]).catalyst.clone().unwrap();
    assert_eq!((c.count, c.counted_level, c.item_level), (10.0, 75, 75));
}

/// Baseline: the listed catalyst route on a jewel says that its odds count no
/// favour, and why. Its slam on a ring, below, counts it.
#[test]
fn a_jewel_slam_keeps_the_note() {
    let says = |rel: &str, list: &[(&str, Option<u32>)], ids: &[&str]| -> String {
        let plan = plan_on(rel, list, ids, Switches::default());
        let steps = &route(&plan, LISTED).steps;
        let slam = steps.iter().find(|s| s.id == "slam").expect("a slam");
        assert!(action(slam).omens.iter().any(|o| o == CATALYSING_OMEN));
        assert_eq!(action(slam).catalyst, None);
        match slam.odds.as_ref().expect("odds") {
            Odds::Known { basis, .. } => basis.clone(),
            Odds::Unknown { reason } => reason.clone(),
        }
    };
    let jewel = [
        ("prefix-increased-maximum-energy-shield", Some(1)),
        ("prefix-increased-spell-damage", Some(1)),
        ("suffix-increased-curse-duration", Some(1)),
    ];
    let said = says("engine/jewels-rare-sapphire.txt", &jewel, &[]);
    assert!(said.contains(CATALYST_NOTE) && said.contains("jewel"), "{said}");
    let ring = "engine/ring-rare-mana-fire.txt";
    let list = [(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))];
    let said = says(ring, &list, &[]);
    assert!(!said.contains(CATALYST_NOTE) && said.contains("Flesh Catalyst"), "{said}");
    // A ring whose target's catalyst is blocked: the note, for that reason.
    let said = says(ring, &list, &[FLESH]);
    assert!(said.contains(CATALYST_NOTE) && said.contains("no catalyst"), "{said}");
}
