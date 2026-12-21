//! The fracture goal, the modifier count conditions and a desecration on a
//! full side (issue #35): a Fracturing Orb needs four modifiers it can
//! fracture and none fractured (docs/models/crafting-slots-spec.md,
//! `fracture-four-mods`), its odds leave out what it does not pick, its
//! outcome is a hit only when a target became fractured, a count
//! condition counts every explicit modifier, and a desecration whose side
//! is full shows its removal's odds. The orb read as a gamble
//! ([`ch_engine::Engine::fracture_gamble`]): only where it fits, each
//! target one in the pool, what the pool leaves out. The Mark of the
//! Abyssal Lord counts towards the four and is in the pool like any other
//! modifier (`abyss-mark-fracturable`, a simulator reading). Over the test
//! blueprints and the constructed boots in `tests/items/fracture/` (see its
//! README).

mod common;

use ch_engine::ch_blueprint::Goal;
use ch_engine::{FractureGamble, Next, Odds, OutcomeKind, Rejection, Target};
use ch_item::{Item, ModKind};
use common::{engine, item, observe, start, targets};

const SPEED: &str = "prefix-increased-movement-speed";
const FIRE: &str = "suffix-to-fire-resistance";
const EVASION: &str = "prefix-to-evasion-rating";

const FRACTURE: &str = "test-fracture";
const FRACTURE_FILE: &str = "fracture/test-fracture.toml";
const FRACTURE_ANY: &str = "test-fracture-any";
const FRACTURE_ANY_FILE: &str = "fracture/test-fracture-any.toml";
const DESECRATE: &str = "test-full-desecration";

/// `tests/items/fracture/<name>.txt`.
fn boots(name: &str) -> Item {
    item(&format!("fracture/{name}.txt"))
}

/// Movement Speed T2 (prefix) and Fire Resistance T3 (suffix).
fn boot_targets() -> Vec<Target> {
    targets(&[(SPEED, Some(2)), (FIRE, Some(3))])
}

/// `(hits, total, percent, basis)` of known odds; panics on unknown ones.
fn known(odds: &Option<Odds>) -> (u64, u64, f64, String) {
    match odds {
        Some(Odds::Known {
            hits,
            total,
            percent,
            basis,
            ..
        }) => (*hits, *total, *percent, basis.clone()),
        other => panic!("expected known odds, got {other:?}"),
    }
}

/// The fracture step's odds on the item, as the started guide shows them.
fn fracture_odds(name: &str) -> (u64, u64, f64, String) {
    orb_odds(FRACTURE, FRACTURE_FILE, name)
}

/// The same from the blueprint whose start takes four modifiers or more.
fn fracture_odds_any(name: &str) -> (u64, u64, f64, String) {
    orb_odds(FRACTURE_ANY, FRACTURE_ANY_FILE, name)
}

fn orb_odds(blueprint: &str, file: &str, name: &str) -> (u64, u64, f64, String) {
    let engine = engine(&[file]);
    let (_, step) = start(&engine, blueprint, &boots(name), &boot_targets(), &[]);
    assert_eq!(step.id, "fracture");
    known(&step.odds)
}

/// Why the orb's step fits nowhere on the item; panics when it does.
fn orb_refused(blueprint: &str, name: &str) -> String {
    let engine = engine(&[FRACTURE_FILE, FRACTURE_ANY_FILE]);
    let plan = engine.plan(&boots(name), &boot_targets(), &[]).unwrap();
    let rejected = plan
        .rejected
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("{name}: {blueprint} is not refused"));
    match &rejected.reason {
        Rejection::NoAlternativeFits { step, reasons } => {
            assert_eq!(step, "fracture");
            reasons.join("; ")
        }
        other => panic!("{name}: {other}"),
    }
}

/// The modifiers of an item, as the guides before 1.0 read the rule: how
/// many there are, of any kind, and how many they said the orb could pick,
/// the Mark of the Abyssal Lord and what is desecrated left out. That the
/// pick left the mark out is the guides' claim, which the simulator refutes
/// (`abyss-mark-unfracturable`, refuted); this helper only counts by it.
fn before_1_0(it: &Item) -> (usize, usize) {
    let explicit: Vec<_> = it
        .modifiers
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix))
        .collect();
    let picked = explicit
        .iter()
        .filter(|m| {
            let mark = m.lines.iter().any(|l| l.text == "Mark of the Abyssal Lord");
            !mark && !m.desecrated && !m.unrevealed
        })
        .count();
    (explicit.len(), picked)
}

/// Baseline, the rule before 1.0: a rare with four modifiers of any kind
/// took a Fracturing Orb, and the guides of the time said its pick left the
/// Mark of the Abyssal Lord out (a claim since refuted by the simulator,
/// not the game's rule). The retired `fracture-first` is written on it: exactly four
/// modifiers, Essence of the Abyss, then the orb. What 1.0 makes of the same
/// items is in the tests after this one.
#[test]
fn fracture_four_modifiers_of_any_kind_baseline() {
    let text = common::item_text("retired-1-0/fracture-first.toml");
    let start = text.find("[[start]]").unwrap();
    let abyss = text.find("currency = \"essence-of-the-abyss\"").unwrap();
    let orb = text.find("currency = \"fracturing-orb\"").unwrap();
    assert!(
        start < abyss && abyss < orb,
        "the essence goes before the orb"
    );
    let condition = &text[start..abyss];
    assert!(condition.contains("modifiers_at_least = 4"));
    assert!(condition.contains("modifiers_at_most = 4"));

    // Four of any kind each time, so the old rule let the orb be used; the
    // targets among what the guides said it could pick were its odds.
    assert_eq!(before_1_0(&boots("boots-four")), (4, 4));
    assert_eq!(before_1_0(&boots("boots-four-mark")), (4, 3));
    assert_eq!(before_1_0(&boots("boots-four-mark-desecrated")), (4, 2));
}

#[test]
fn fracture_needs_four_fracturable_modifiers() {
    // Four ordinary modifiers, two of them targets.
    let (hits, total, percent, basis) = fracture_odds("boots-four");
    assert_eq!((hits, total, percent), (2, 4, 50.0));
    assert_eq!(basis, "2 of 4 modifiers the orb can fracture are targets");
}

/// The Mark of the Abyssal Lord is one of the orb's four and in its pool
/// (`abyss-mark-fracturable`): the step fits where the mark makes the
/// fourth, its odds count the mark, and a refusal never names it.
#[test]
fn fracture_counts_the_abyss_mark() {
    // The mark in Life's place: four the orb can fracture, two targets.
    let (hits, total, percent, basis) = fracture_odds("boots-four-mark");
    assert_eq!((hits, total, percent), (2, 4, 50.0));
    assert_eq!(basis, "2 of 4 modifiers the orb can fracture are targets");
    assert!(!basis.contains("Abyssal Lord"), "{basis}");

    // Movement Speed the only target: one among the mark and three others.
    let engine = engine(&[FRACTURE_FILE]);
    let only_speed = targets(&[(SPEED, Some(2))]);
    let (_, step) = start(&engine, FRACTURE, &boots("boots-four-mark"), &only_speed, &[]);
    assert_eq!(step.id, "fracture");
    let (hits, total, percent, _) = known(&step.odds);
    assert_eq!((hits, total, percent), (1, 4, 25.0));

    // The mark and an unrevealed suffix: three count, the unrevealed one is
    // named with its label, and the mark is not.
    let why = orb_refused(FRACTURE, "boots-four-mark-desecrated");
    assert!(
        why.contains("at least 4 modifiers it can fracture, and the item has 3"),
        "{why}"
    );
    for words in [
        "unrevealed-unfracturable",
        "simulator (Craft of Exile 2), not measured in game",
    ] {
        assert!(why.contains(words), "`{words}` missing from: {why}");
    }
    assert!(!why.contains("Abyssal Lord"), "{why}");
    assert!(!why.contains("abyss-mark"), "{why}");

    // The mark and four others: five in the pool.
    let (hits, total, _, basis) = fracture_odds_any("boots-five-mark");
    assert_eq!((hits, total), (2, 5));
    assert_eq!(basis, "2 of 5 modifiers the orb can fracture are targets");
    // Control: the same boots with Life in the mark's place.
    let (hits, total, _, _) = fracture_odds_any("boots-five");
    assert_eq!((hits, total), (2, 5));
}

#[test]
fn fracture_is_refused_on_a_fractured_item() {
    // A modifier that is no target is fractured: the orb has nothing to do.
    let why = orb_refused(FRACTURE_ANY, "boots-fractured-other");
    assert!(why.contains("no fractured modifier"), "{why}");
    assert!(why.contains("is fractured"), "{why}");
    // Control: the same boots with nothing fractured.
    assert_eq!(fracture_odds_any("boots-four").0, 2);
}

#[test]
fn fracture_does_not_count_a_desecrated_modifier() {
    // Four modifiers, one of them revealed and desecrated: three count.
    let why = orb_refused(FRACTURE_ANY, "boots-four-desecrated");
    assert!(why.contains("the item has 3"), "{why}");
    assert!(why.contains("it cannot be fractured"), "{why}");
    // Four others beside it: the orb fits, and picks among the four.
    let (hits, total, _, basis) = fracture_odds_any("boots-five-desecrated");
    assert_eq!((hits, total), (2, 4));
    assert!(
        basis.contains("the desecrated modifier left out"),
        "{basis}"
    );
    assert!(
        basis.contains("fracture-count-excludes-unfracturable"),
        "{basis}"
    );
}

#[test]
fn a_fractured_target_is_a_fracture_hit() {
    let engine = engine(&["fracture/test-fracture.toml"]);
    let before = boots("boots-four");
    let (mut guide, _) = start(&engine, FRACTURE, &before, &boot_targets(), &[]);
    let out = observe(
        &engine,
        &mut guide,
        &before,
        &boots("boots-fractured-target"),
    );
    assert_eq!(out.result, OutcomeKind::Hit, "{:?}", out.reasons);
    assert!(out.lost.is_empty());
    assert_eq!(out.transition.as_deref(), Some("next"));
    assert_eq!(out.next, Next::Done);
}

#[test]
fn a_fractured_non_target_is_a_fracture_miss() {
    let engine = engine(&["fracture/test-fracture.toml"]);
    let before = boots("boots-four");
    let (mut guide, _) = start(&engine, FRACTURE, &before, &boot_targets(), &[]);
    let out = observe(
        &engine,
        &mut guide,
        &before,
        &boots("boots-fractured-other"),
    );
    // The Life prefix fractured: a fracture as expected, of the wrong one.
    assert_eq!(out.result, OutcomeKind::Miss, "{:?}", out.reasons);
    assert!(out.reasons.is_empty(), "{:?}", out.reasons);
    assert_eq!(out.transition.as_deref(), Some("abandon"));
    assert_eq!(out.next, Next::Abandon);

    // A fractured item has nothing left to fracture: the step is skipped.
    let plan = engine
        .plan(&boots("boots-fractured-target"), &boot_targets(), &[])
        .unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == FRACTURE)
        .unwrap();
    assert!(route.steps.is_empty());
    assert_eq!(
        route.skipped[0].why,
        "a fractured modifier is already on the item"
    );
}

#[test]
fn modifier_count_conditions_count_every_explicit_modifier() {
    let engine = engine(&["fracture/test-fracture.toml"]);
    let verdict = |name: &str| -> Result<(), Vec<Vec<String>>> {
        let plan = engine.plan(&boots(name), &boot_targets(), &[]).unwrap();
        match plan.rejected.iter().find(|r| r.blueprint == FRACTURE) {
            None => Ok(()),
            Some(r) => match &r.reason {
                Rejection::NoStartFits { failed } => Err(failed.clone()),
                // The start fits, and the orb's own count is another matter.
                Rejection::NoAlternativeFits { .. } => Ok(()),
                other => panic!("{name}: {other}"),
            },
        }
    };
    assert_eq!(verdict("boots-four"), Ok(()));
    // The mark, an unrevealed desecrated modifier and a fractured one each
    // count as one of the four.
    assert_eq!(verdict("boots-four-mark-desecrated"), Ok(()));
    assert_eq!(verdict("boots-fractured-target"), Ok(()));
    assert_eq!(
        verdict("boots-three"),
        Err(vec![vec!["3 modifiers, at least 4 needed".to_string()]])
    );
    assert_eq!(
        verdict("boots-five"),
        Err(vec![vec!["5 modifiers, at most 4 allowed".to_string()]])
    );
}

/// Whether the plan on the item holds a route whose first step fractures.
fn plans_a_fracture_first(name: &str) -> bool {
    let engine = engine(&[FRACTURE_FILE, FRACTURE_ANY_FILE]);
    let plan = engine.plan(&boots(name), &boot_targets(), &[]).unwrap();
    plan.routes
        .iter()
        .any(|r| r.steps.first().is_some_and(|s| s.goal == Goal::Fracture))
}

/// The orb on the item read as a gamble.
fn gamble(name: &str) -> Option<FractureGamble> {
    engine(&[FRACTURE_FILE])
        .fracture_gamble(&boots(name), &boot_targets(), &[])
        .unwrap()
}

/// Baseline, then the target: the plan offers a fracture first only on an
/// item with four modifiers the orb can fracture and none fractured, and
/// the gamble reads the same items the same way.
#[test]
fn fracture_gamble_is_none_below_four_fracturable_baseline() {
    // Control: four, two of them targets.
    assert!(plans_a_fracture_first("boots-four"));
    assert!(gamble("boots-four").is_some());
    for name in ["boots-three", "boots-fractured-target"] {
        assert!(!plans_a_fracture_first(name), "{name}");
        assert_eq!(gamble(name), None, "{name}");
    }
    // Four the orb can fracture, and no target among them.
    let others = engine(&[FRACTURE_FILE])
        .fracture_gamble(&boots("boots-four"), &targets(&[(EVASION, Some(3))]), &[])
        .unwrap();
    assert_eq!(others, None);
}

#[test]
fn fracture_gamble_counts_each_target_one_in_the_pool() {
    let g = gamble("boots-four").unwrap();
    assert_eq!(g.pool, 4);
    let ids: Vec<&str> = g.targets.iter().map(|t| t.mod_id.as_str()).collect();
    assert_eq!(ids, [SPEED, FIRE]);
    assert!(g.targets[0].text.contains("Movement Speed"), "{}", g.targets[0].text);
    for t in &g.targets {
        let (hits, total, percent, basis) = known(&Some(t.odds.clone()));
        assert_eq!((hits, total, percent), (1, 4, 25.0), "{}", t.mod_id);
        assert_eq!(basis, "1 of 4 modifiers the orb can fracture");
    }
    // What a miss fractures: the two that are no target.
    assert_eq!(g.others.len(), 2);
    assert!(g.others.iter().any(|o| o.contains("maximum Life")), "{:?}", g.others);
    assert!(g.left_out.is_empty(), "{:?}", g.left_out);
    // The same odds the route's own fracture step shows.
    assert_eq!(known(&Some(g.odds)), fracture_odds("boots-four"));
}

#[test]
fn fracture_gamble_leaves_out_desecrated_and_unrevealed() {
    // A revealed desecrated suffix beside four the orb can fracture.
    let g = gamble("boots-five-desecrated").unwrap();
    assert_eq!(g.pool, 4);
    assert_eq!(g.left_out.len(), 1, "{:?}", g.left_out);
    assert!(g.left_out[0].contains("the desecrated modifier left out"));
    assert!(g.left_out[0].contains("fracture-count-excludes-unfracturable"));
    assert!(!g.others.iter().any(|o| o.contains("Chaos Resistance")), "{:?}", g.others);
    let (hits, total, _, basis) = known(&Some(g.odds));
    assert_eq!((hits, total), (2, 4));
    assert!(basis.contains("the desecrated modifier left out"), "{basis}");

    // An unrevealed desecrated prefix beside four the orb can fracture.
    let g = gamble("boots-five-unrevealed").unwrap();
    assert_eq!(g.pool, 4);
    assert_eq!(g.targets.len(), 2);
    assert_eq!(g.left_out.len(), 1, "{:?}", g.left_out);
    for words in [
        "the unrevealed modifier left out",
        "simulator (Craft of Exile 2), not measured in game",
        "unrevealed-unfracturable",
    ] {
        assert!(g.left_out[0].contains(words), "`{words}` missing: {}", g.left_out[0]);
    }
}

#[test]
fn fracture_gamble_counts_the_abyss_mark() {
    // The mark in Life's place: the plan offers the fracture first, and the
    // gamble's pool of four holds the mark among the two that are no target.
    assert!(plans_a_fracture_first("boots-four-mark"));
    let g = gamble("boots-four-mark").unwrap();
    assert_eq!(g.pool, 4);
    assert_eq!(g.targets.len(), 2);
    for t in &g.targets {
        let (hits, total, percent, _) = known(&Some(t.odds.clone()));
        assert_eq!((hits, total, percent), (1, 4, 25.0), "{}", t.mod_id);
    }
    assert_eq!(g.others.len(), 2, "{:?}", g.others);
    assert!(g.others.iter().any(|o| o.contains("Mark of the Abyssal Lord")), "{:?}", g.others);
    assert!(g.left_out.is_empty(), "{:?}", g.left_out);
    assert_eq!(known(&Some(g.odds)), fracture_odds("boots-four-mark"));

    // The mark and four others: a pool of five, each target one in five,
    // three others one of which is the mark, nothing left out.
    let g = gamble("boots-five-mark").unwrap();
    assert_eq!(g.pool, 5);
    assert_eq!(g.targets.len(), 2);
    for t in &g.targets {
        let (hits, total, _, basis) = known(&Some(t.odds.clone()));
        assert_eq!((hits, total), (1, 5), "{}", t.mod_id);
        assert_eq!(basis, "1 of 5 modifiers the orb can fracture");
    }
    assert_eq!(g.others.len(), 3, "{:?}", g.others);
    assert!(g.others.iter().any(|o| o.contains("Mark of the Abyssal Lord")), "{:?}", g.others);
    assert!(g.left_out.is_empty(), "{:?}", g.left_out);
    let (hits, total, _, _) = known(&Some(g.odds));
    assert_eq!((hits, total), (2, 5));
    // Control: Life in the mark's place, the same odds.
    let g = gamble("boots-five").unwrap();
    assert_eq!(known(&Some(g.odds)).0, 2);
}

#[test]
fn a_desecration_on_a_full_side_shows_the_removal_odds() {
    let engine = engine(&["fracture/test-full-desecration.toml"]);
    // Evasion is the missing prefix target: the desecration goes on the
    // prefixes, with Sinistral Necromancy.
    let mut list = boot_targets();
    list.push(Target::new(EVASION, Some(3)));

    // Control: with a prefix slot free nothing is removed, and the
    // desecration's own odds stay unknown.
    let (_, step) = start(&engine, DESECRATE, &boots("boots-five"), &list, &[]);
    let action = step.action.as_ref().unwrap();
    assert_eq!(action.omens, ["omen-of-sinistral-necromancy"]);
    match &step.odds {
        Some(Odds::Unknown { reason }) => {
            assert_eq!(
                reason,
                "a desecration only adds an unrevealed modifier: \
                 whether it becomes a target is the reveal's chance"
            )
        }
        other => panic!("expected unknown odds, got {other:?}"),
    }

    // Three prefixes: the game removes one of them first. Life and Mana are
    // not targets, Movement Speed is.
    let (_, step) = start(&engine, DESECRATE, &boots("boots-six"), &list, &[]);
    let (hits, total, _, basis) = known(&step.odds);
    assert_eq!((hits, total), (2, 3));
    assert!(
        basis.contains("the reveal's chance not included"),
        "{basis}"
    );
    assert!(basis.contains("full-desecration-same-side"), "{basis}");
    assert!(
        basis.contains("full-desecration-same-side: simulator (Craft of Exile 2), not measured in game"),
        "{basis}"
    );
}
