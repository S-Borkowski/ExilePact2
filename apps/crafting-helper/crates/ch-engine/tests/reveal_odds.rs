//! A Well of Souls reveal's estimated odds (issue #49;
//! docs/models/crafting-slots-spec.md, "Reveal odds"): the engine's twin of
//! the slot model's `reveal_chance` against the parity file
//! `tests/items/slots/reveal-odds.json`, and the reveal step's odds on
//! constructed items (`tests/items/reveal-odds/` and
//! `tests/items/last-desecration/`, see their READMEs) in both orders. A
//! desecration's own odds and the `hardest` binding stay as they were.

mod common;

use ch_engine::ch_blueprint::catalogue::{Kind as EntryKind, CATALOGUE};
use ch_engine::ch_blueprint::Goal;
use ch_engine::ch_data::{self, Kind};
use ch_engine::{
    reveal_chance, reveal_chance_with, reveal_draw_level, Engine, Odds, Route, StepView, Target,
    EXCLUSIVE_EQUAL_WEIGHT,
};
use ch_item::Item;
use common::{blocked, crate_dir, engine, item, shipped, start, targets};
use serde_json::Value;

const LIFE: &str = "prefix-to-maximum-life";
const MANA: &str = "prefix-to-maximum-mana";
const ARMOUR: &str = "prefix-to-armour";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const DEXTERITY: &str = "suffix-to-dexterity";
const EVASION: &str = "prefix-to-evasion-rating";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const CHAOS: &str = "suffix-to-chaos-resistance";
const SPIRIT: &str = "prefix-to-spirit";
const ARMOUR_PERCENT: &str = "prefix-increased-armour";
const SPELL_DAMAGE: &str = "prefix-increased-spell-damage";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";
/// A belt exclusive prefix with one tier.
const CHARMS: &str = "desecrated-prefix-chance-for-charms-you-use-to-not-consume-charges";
/// The belt exclusive prefix with two tiers.
const FLASKS: &str = "desecrated-prefix-chance-for-flasks-you-use-to-not-consume-charges";

const REVEAL: &str = "reveal-odds/test-reveal.toml";
const REVEAL_ECHOES: &str = "reveal-odds/test-reveal-echoes.toml";
const PREFIX_EXALT: &str = "reveal-odds/test-prefix-exalt.toml";
const DESECRATE: &str = "engine/test-desecrate.toml";
const RING: &str = "engine/ring-rare-mana-fire.txt";
/// Rare boots, whose every ordinary modifier has a real weight.
const BOOTS: &str = "fracture/boots-four.txt";

/// The basis words every estimate carries.
const ALWAYS: [&str; 3] = ["estimate", "rests on", "reveal-exclusive-row"];

// --- helpers ----------------------------------------------------------------

fn test_engine() -> Engine {
    engine(&[REVEAL, REVEAL_ECHOES, PREFIX_EXALT, DESECRATE])
}

/// The first step of `blueprint`'s route on the item; panics when it is
/// rejected.
fn first_step(engine: &Engine, blueprint: &str, it: &Item, list: &[Target]) -> StepView {
    route(engine, blueprint, it, list).steps[0].clone()
}

fn route(engine: &Engine, blueprint: &str, it: &Item, list: &[Target]) -> Route {
    route_blocked(engine, blueprint, it, list, &[])
}

/// [`route`] with the player's blocked list.
fn route_blocked(
    engine: &Engine,
    blueprint: &str,
    it: &Item,
    list: &[Target],
    blocked_ids: &[&str],
) -> Route {
    let plan = engine.plan(it, list, &blocked(blocked_ids)).unwrap();
    if let Some(r) = plan.rejected.iter().find(|r| r.blueprint == blueprint) {
        panic!("{blueprint} is rejected: {}", r.reason);
    }
    plan.routes
        .into_iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("{blueprint} has no route"))
}

/// `(percent, basis)` of known odds, after checking that `hits` and `total`
/// agree with the percent within 0.01 percentage points and the basis is
/// not a weight count, and that the weights it carries as data are the ones
/// its words name (the exalt draw's); panics on unknown odds.
fn estimate(odds: &Option<Odds>) -> (f64, String) {
    match odds {
        Some(Odds::Known {
            percent,
            hits,
            total,
            basis,
            weights,
        }) => {
            assert_eq!(
                basis.contains("pre-1.0 weights from poe2db fetched"),
                weights.poe2db.is_some(),
                "{basis} / {weights:?}"
            );
            for source in &weights.overrides {
                assert!(
                    basis.contains(&format!(
                        "tier weights from {} read {}",
                        source.name, source.read
                    )),
                    "{basis}"
                );
            }
            assert!(*total > 0 && hits <= total, "{hits} of {total}");
            let ratio = *hits as f64 * 100.0 / *total as f64;
            assert!((ratio - percent).abs() <= 0.01, "{ratio} vs {percent}");
            assert!(
                !basis.starts_with(&format!("{hits} of {total}")),
                "the basis reads as a count: {basis}"
            );
            (*percent, basis.clone())
        }
        other => panic!("expected known odds, got {other:?}"),
    }
}

fn unknown(odds: &Option<Odds>) -> String {
    match odds {
        Some(Odds::Unknown { reason }) => reason.clone(),
        other => panic!("expected unknown odds, got {other:?}"),
    }
}

fn assert_words(basis: &str, present: &[&str], absent: &[&str]) {
    for w in ALWAYS.iter().chain(present) {
        assert!(basis.contains(w), "`{w}` missing from: {basis}");
    }
    for w in absent {
        assert!(!basis.contains(w), "`{w}` in: {basis}");
    }
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "got {got}, want {want}");
}

/// The item's data, variant and level.
fn data_of(it: &Item) -> (&'static ch_data::ClassData, &'static str, u32) {
    let (data, variant) = ch_data::variant_of(it).unwrap();
    (data, variant, it.item_level.as_ref().unwrap().value)
}

/// The families of the item's joined modifiers.
fn families(it: &Item) -> Vec<String> {
    ch_data::join(it)
        .mods
        .iter()
        .filter_map(|m| m.matched())
        .flat_map(|m| m.family.clone())
        .collect()
}

/// One Exalted Orb draw's chance on `side` of rolling `target` at `floor`
/// or better, read from the data: the spawn weights, the item's families
/// left out.
fn exalt_chance(it: &Item, target: &str, floor: u32, side: Kind) -> f64 {
    exalt_chance_at(it, target, floor, side, None)
}

/// [`exalt_chance`] with the draw at `min_level` or above (an Ancient
/// bone's level 40, `ancient-bone-reveal-level`).
fn exalt_chance_at(it: &Item, target: &str, floor: u32, side: Kind, min_level: Option<u32>) -> f64 {
    let (data, variant, level) = data_of(it);
    let pool = data.add_pool(variant, level, &[side], &families(it), min_level);
    pool.odds(target, floor)
        .percent()
        .expect("known exalt odds")
        / 100.0
}

/// The exclusive modifiers a reveal on `side` can offer, read from the
/// data: the class's desecrated ones at the item's level, the item's
/// families left out.
fn exclusive_pool(it: &Item, side: Kind) -> u32 {
    let (data, variant, level) = data_of(it);
    let on_item = families(it);
    data.valid_mods(variant, level)
        .desecrated
        .iter()
        .filter(|m| m.kind == side && !m.family.iter().any(|f| on_item.contains(f)))
        .count() as u32
}

/// A ring lacking Accuracy (`tests/items/lord-omen/ring-2p1s.txt`): Mana T5
/// and Life T4, Accuracy T3, Fire Resistance T5. Every ring prefix has a
/// real weight.
fn ring_targets() -> Vec<Target> {
    targets(&[
        (MANA, Some(5)),
        (LIFE, Some(4)),
        (ACCURACY, Some(3)),
        (FIRE, Some(5)),
    ])
}

/// The owner's belt targets (`tests/items/last-desecration/README.md`).
fn belt_targets() -> Vec<Target> {
    targets(&[
        (LIFE, Some(2)),
        (MANA, Some(2)),
        (ARMOUR, Some(2)),
        (FIRE, Some(3)),
    ])
}

// --- The parity file --------------------------------------------------------

/// Each case of the parity file whose recorded chance departs from
/// `chance(case)`, in words.
fn reveal_problems(cases: &[Value], chance: impl Fn(&Value) -> Option<f64>) -> Vec<String> {
    let mut problems = Vec::new();
    for c in cases {
        let want = c["chance"].as_f64();
        let got = chance(c);
        let same = match (got, want) {
            (None, None) => true,
            (Some(g), Some(w)) => (g - w).abs() < 1e-9,
            _ => false,
        };
        if !same {
            problems.push(format!(
                "{} / reveal_chance: recorded {want:?}, engine {got:?}",
                c["id"]
            ));
        }
    }
    problems
}

fn case_chance(c: &Value, equal_weight: bool) -> Option<f64> {
    reveal_chance_with(
        c["exclusive_pool"].as_u64().expect("an integer pool") as u32,
        c["exclusive_hits"].as_f64().expect("a number of hits"),
        c["ordinary"].as_f64(),
        c["echoes"].as_bool().expect("echoes true or false"),
        equal_weight,
    )
}

/// The engine's `reveal_chance` gives every recorded chance of
/// `reveal-odds.json` within 1e-9, with the equal-weight switch on as the
/// file was worked; a changed expectation is reported; with the switch off
/// an exclusive target's chance is unknown.
#[test]
fn reveal_chance_matches_the_model_cases() {
    let path = crate_dir().join("tests/items/slots/reveal-odds.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["spec"], "docs/models/crafting-slots-spec.md");
    let cases = file["cases"].as_array().unwrap();
    assert!(cases.len() >= 8, "{} cases", cases.len());

    assert!(
        EXCLUSIVE_EQUAL_WEIGHT,
        "the parity file is worked with equal weights"
    );
    let problems = reveal_problems(cases, |c| {
        reveal_chance(
            c["exclusive_pool"].as_u64().unwrap() as u32,
            c["exclusive_hits"].as_f64().unwrap(),
            c["ordinary"].as_f64(),
            c["echoes"].as_bool().unwrap(),
        )
    });
    assert!(problems.is_empty(), "{problems:#?}");
    let problems = reveal_problems(cases, |c| case_chance(c, true));
    assert!(problems.is_empty(), "{problems:#?}");

    // Control: a recorded chance moved off the model is reported, and so is
    // a known chance recorded as unknown.
    let mut changed: Vec<Value> = cases.clone();
    changed[0]["chance"] = Value::from(changed[0]["chance"].as_f64().unwrap() + 0.001);
    let last = changed.len() - 1;
    changed[last]["chance"] = Value::Null;
    let problems = reveal_problems(&changed, |c| case_chance(c, true));
    assert_eq!(problems.len(), 2, "{problems:#?}");
    assert!(problems[0].contains(changed[0]["id"].as_str().unwrap()));

    // The switch off: every case with an aimed exclusive modifier is
    // unknown, every other case unchanged.
    for c in cases {
        let hits = c["exclusive_hits"].as_f64().unwrap();
        let off = case_chance(c, false);
        if hits > 0.0 {
            assert_eq!(off, None, "{}", c["id"]);
        } else {
            assert_eq!(off, case_chance(c, true), "{}", c["id"]);
        }
    }
}

// --- Baseline: what must survive --------------------------------------------

/// A desecration step's own odds stay unknown; `hardest` binds as before: a desecrated-pool
/// target first, else the hardest exalt; and the owner's belt still
/// desecrates for Armour on the prefixes before revealing.
#[test]
fn baseline_desecration_odds_stay_unknown() {
    let engine = test_engine();
    let ring = item(RING);

    let r = route(
        &engine,
        "test-desecrate",
        &ring,
        &targets(&[(LIFE, Some(8)), (CHAOS, Some(3))]),
    );
    assert_eq!(r.steps[0].goal, Goal::Desecrate);
    let reason = unknown(&r.steps[0].odds);
    assert!(reason.contains("desecrat"), "{reason}");
    assert_eq!(r.steps[0].target.as_deref(), Some(CHAOS));
    assert_eq!(r.steps[1].target.as_deref(), Some(CHAOS));

    let r = route(
        &engine,
        "test-desecrate",
        &ring,
        &targets(&[(LIFE, Some(8)), (SKILL_SPEED, None)]),
    );
    assert!(r.steps[0].odds.as_ref().unwrap().percent().is_none());
    assert_eq!(r.steps[0].target.as_deref(), Some(SKILL_SPEED));
    assert_eq!(r.steps[1].target.as_deref(), Some(SKILL_SPEED));

    let shipped = shipped();
    let belt = item("last-desecration/belt-2p1s.txt");
    let r = route(&shipped, "close-a-side", &belt, &belt_targets());
    let ids: Vec<&str> = r.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["desecrate-last", "reveal-last"]);
    assert_eq!(r.steps[0].target.as_deref(), Some(ARMOUR));
    assert!(r.steps[0].odds.as_ref().unwrap().percent().is_none());
}

// --- Targets ------------------------------------------------------------------

/// A ring with an unrevealed prefix, Accuracy the ordinary target: the first
/// option is one of the ring's exclusive prefixes (none aimed), the other two
/// each hit with the prefix exalt's chance q, and Omen of Abyssal Echoes
/// rerolls once: 1 - ((1 - q)^2)^2. q is the chance the engine gives a
/// prefix exalt on the ring before its desecration.
#[test]
fn reveal_of_an_ordinary_target_is_two_exalt_draws_and_a_reroll() {
    let engine = test_engine();
    let unrevealed = item("reveal-odds/ring-unrevealed-prefix.txt");
    let before = item("lord-omen/ring-2p1s.txt");

    let exalt = first_step(&engine, "test-prefix-exalt", &before, &ring_targets());
    let q = exalt.odds.as_ref().unwrap().percent().unwrap() / 100.0;
    close(q, exalt_chance(&before, ACCURACY, 3, Kind::Prefix));
    assert!(q > 0.0 && q < 1.0, "{q}");
    assert!(exclusive_pool(&unrevealed, Kind::Prefix) > 0);

    let step = first_step(&engine, "test-reveal-echoes", &unrevealed, &ring_targets());
    assert_eq!(step.targets, [ACCURACY]);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(4));
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights", "Abyssal Echoes"],
        &["exclusive-weights-unknown", "necromancy-without-pool"],
    );
}

/// The owner's belt with its unrevealed prefix, Armour the ordinary target:
/// one belt prefix has only poe2db's placeholder weight since 1.0, and
/// Craft of Exile 2's weight stands in for it, so the exalt draw on that
/// side is known and the reveal's estimate counts it: it carries both
/// sources as data and names them. (A pool with a placeholder left is
/// unknown, and the reveal with it: `ch-data`'s
/// `pool_with_a_placeholder_left_stays_unknown`, and
/// `reveal_with_no_spawn_weights_stays_unknown` below on a jewel.)
#[test]
fn reveal_of_an_ordinary_target_counts_the_looked_up_weights() {
    let engine = test_engine();
    let it = item("last-desecration/belt-unrevealed.txt");
    let step = first_step(&engine, "test-reveal-echoes", &it, &belt_targets());
    assert_eq!(step.targets, [ARMOUR]);
    let (_, basis) = estimate(&step.odds);
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights", "Abyssal Echoes"],
        &[],
    );
    assert!(
        basis.contains("tier weights from Craft of Exile 2 read"),
        "{basis}"
    );
    let weights = step.odds.as_ref().unwrap().weights().unwrap();
    assert!(weights.poe2db.is_some(), "{weights:?}");
    assert_eq!(weights.overrides[0].name, "Craft of Exile 2");
}

/// The belt with its unrevealed prefix, an exclusive prefix the target:
/// with equal weights it is the first option one time in n, n the belt's
/// exclusive prefixes at item level 82 (none shares a family with the
/// item's). The exclusive prefix with two tiers, aimed at T1, counts a half.
#[test]
fn reveal_of_an_exclusive_target_is_one_in_the_side_pool() {
    let engine = test_engine();
    let it = item("last-desecration/belt-unrevealed.txt");
    let n = exclusive_pool(&it, Kind::Prefix);
    assert_eq!(n, 8);

    let list = targets(&[
        (LIFE, Some(2)),
        (MANA, Some(2)),
        (CHARMS, None),
        (FIRE, Some(3)),
    ]);
    let step = first_step(&engine, "test-reveal", &it, &list);
    assert_eq!(step.targets, [CHARMS]);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 / n as f64);
    assert_words(
        &basis,
        &["exclusive-weights-unknown", "equal"],
        &[
            "reveal-ordinary-exalt-weights",
            "Abyssal Echoes",
            "necromancy-without-pool",
        ],
    );

    let list = targets(&[
        (LIFE, Some(2)),
        (MANA, Some(2)),
        (FLASKS, Some(1)),
        (FIRE, Some(3)),
    ]);
    let step = first_step(&engine, "test-reveal", &it, &list);
    let (percent, _) = estimate(&step.odds);
    close(percent / 100.0, 0.5 / n as f64);
}

/// A body armour has no exclusive prefix at any level: its unrevealed
/// prefix (Sinistral Necromancy's, by the wiki) reveals three exalt-like
/// draws over the ordinary prefixes, and the basis names
/// `necromancy-without-pool`.
#[test]
fn reveal_without_an_exclusive_pool_is_three_exalt_draws() {
    let engine = test_engine();
    let it = item("reveal-odds/body-armour-unrevealed-prefix.txt");
    assert_eq!(exclusive_pool(&it, Kind::Prefix), 0);
    let list = targets(&[
        (LIFE, Some(5)),
        (ARMOUR_PERCENT, Some(2)),
        (SPIRIT, Some(3)),
        (FIRE, Some(3)),
    ]);
    let q = exalt_chance(&it, SPIRIT, 3, Kind::Prefix);
    assert!(q > 0.0 && q < 1.0, "{q}");

    let step = first_step(&engine, "test-reveal", &it, &list);
    assert_eq!(step.targets, [SPIRIT]);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(3));
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights", "necromancy-without-pool"],
        &["exclusive-weights-unknown", "Abyssal Echoes"],
    );
}

/// The ring at item level 64 with an unrevealed prefix: below every ring
/// exclusive modifier's level 65, so three exalt-like draws; the class
/// has a pool at a higher level, so the basis does not name
/// `necromancy-without-pool`.
#[test]
fn reveal_below_the_pool_level_is_three_exalt_draws() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix-level-64.txt");
    assert_eq!(exclusive_pool(&it, Kind::Prefix), 0);
    let list = ring_targets();
    let q = exalt_chance(&it, ACCURACY, 3, Kind::Prefix);
    assert!(q > 0.0 && q < 1.0, "{q}");

    let step = first_step(&engine, "test-reveal", &it, &list);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(3));
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights", "64"],
        &[
            "necromancy-without-pool",
            "exclusive-weights-unknown",
            "Abyssal Echoes",
        ],
    );
}

/// A plain reveal has no reroll: its chance p is one set's, and the same
/// reveal with Omen of Abyssal Echoes is 1 - (1 - p)^2.
#[test]
fn reveal_without_echoes_has_no_reroll() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix.txt");
    let q = exalt_chance(&item("lord-omen/ring-2p1s.txt"), ACCURACY, 3, Kind::Prefix);

    let plain = first_step(&engine, "test-reveal", &it, &ring_targets());
    let (p, basis) = estimate(&plain.odds);
    close(p / 100.0, 1.0 - (1.0 - q).powi(2));
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights"],
        &["Abyssal Echoes"],
    );

    let echoes = first_step(&engine, "test-reveal-echoes", &it, &ring_targets());
    let (e, _) = estimate(&echoes.odds);
    close(e / 100.0, 1.0 - (1.0 - p / 100.0).powi(2));
}

/// A jewel's ordinary target: an Exalted Orb's odds are unknown on every
/// jewel page (no spawn weights), so the reveal's are, with that reason.
/// Control: a jewel's exclusive target needs no ordinary weight.
#[test]
fn reveal_with_no_spawn_weights_stays_unknown() {
    let engine = test_engine();
    let it = item("reveal-odds/jewel-unrevealed-prefix.txt");
    let step = first_step(
        &engine,
        "test-reveal",
        &it,
        &targets(&[(SPELL_DAMAGE, None)]),
    );
    let reason = unknown(&step.odds);
    assert!(reason.contains("spawn weights"), "{reason}");

    let (data, variant, level) = data_of(&it);
    let exclusive = data
        .valid_mods(variant, level)
        .desecrated
        .iter()
        .find(|m| m.kind == Kind::Prefix && m.tiers.len() == 1)
        .map(|m| m.id.to_string())
        .expect("a jewel exclusive prefix");
    let step = first_step(&engine, "test-reveal", &it, &targets(&[(&exclusive, None)]));
    let (percent, basis) = estimate(&step.odds);
    close(
        percent / 100.0,
        1.0 / exclusive_pool(&it, Kind::Prefix) as f64,
    );
    assert_words(
        &basis,
        &["exclusive-weights-unknown"],
        &["reveal-ordinary-exalt-weights"],
    );
}

/// A listed route evaluates its reveal on the starting item, before the
/// desecration: no unrevealed modifier, so the reveal takes the side its
/// aims are on (the boots' suffixes: one of its exclusive suffixes first,
/// then two suffix exalt draws, rerolled with Echoes). Control: aims on
/// both sides leave the side unknown.
#[test]
fn listed_reveal_before_its_desecration_takes_the_aims_side() {
    let engine = test_engine();
    let boots = item(BOOTS);
    let list = targets(&[
        (LIFE, Some(3)),
        (DEXTERITY, Some(3)),
        (COLD, Some(5)),
        (CHAOS, Some(3)),
    ]);
    let r = route(&engine, "test-desecrate", &boots, &list);
    let reveal = &r.steps[1];
    assert_eq!(reveal.goal, Goal::Reveal);
    let target = reveal.target.clone().expect("a bound reveal");
    assert_eq!(target, CHAOS, "the hardest");
    let floor = 3;
    assert!(exclusive_pool(&boots, Kind::Suffix) > 0);
    let q = exalt_chance(&boots, &target, floor, Kind::Suffix);
    let (percent, basis) = estimate(&reveal.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(4));
    assert_words(
        &basis,
        &["suffix", "reveal-ordinary-exalt-weights", "Abyssal Echoes"],
        &["exclusive-weights-unknown", "necromancy-without-pool"],
    );

    let both = targets(&[(LIFE, Some(3)), (EVASION, Some(5)), (COLD, Some(5))]);
    let step = first_step(&engine, "test-reveal", &boots, &both);
    let reason = unknown(&step.odds);
    assert!(
        reason.contains("not known before the desecration"),
        "{reason}"
    );

    // The guide on the starting item gives the same estimate.
    let (_, first) = start(
        &engine,
        "test-reveal-echoes",
        &boots,
        &targets(&[(LIFE, Some(3)), (COLD, Some(5))]),
        &[],
    );
    let q = exalt_chance(&boots, COLD, 5, Kind::Suffix);
    let (percent, _) = estimate(&first.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(4));
}

// --- An Ancient bone's draw level (ancient-bone-reveal-level) ----------------
//
// The reveal assumes the bone the route names for the desecration: the
// first of Preserved, Ancient and Gnawed that fits the item and is not
// blocked (docs/models/crafting-slots-spec.md, "Reveal odds", **Which
// bone.**). Only an Ancient bone gives its ordinary draws a level, 40.

/// The not-established fact an Ancient bone's estimate names.
const ANCIENT_LEVEL: &str = "ancient-bone-reveal-level";

/// With nothing blocked a ring's desecration takes the Preserved
/// Collarbone, which carries no minimum modifier level: the reveal's
/// estimate is the one of before 1.0.2, two unfloored exalt draws after the
/// exclusive option, and names no Ancient bone.
#[test]
fn reveal_after_a_preserved_bone_takes_no_level_baseline() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix.txt");
    let q = exalt_chance(&it, ACCURACY, 3, Kind::Prefix);
    close(
        q,
        exalt_chance(&item("lord-omen/ring-2p1s.txt"), ACCURACY, 3, Kind::Prefix),
    );
    let step = first_step(&engine, "test-reveal", &it, &ring_targets());
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(2));
    assert_words(
        &basis,
        &["reveal-ordinary-exalt-weights"],
        &[ANCIENT_LEVEL, "Ancient", "level 40"],
    );
}

/// The ring at item level 64 with its Preserved and Ancient Collarbones
/// blocked: its desecration takes the Gnawed Collarbone (item level 64 at
/// most), which carries no minimum modifier level, so the reveal's estimate
/// and basis are the ones with nothing blocked.
#[test]
fn reveal_after_a_gnawed_bone_takes_no_level_baseline() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix-level-64.txt");
    let list = ring_targets();
    let free = route(&engine, "test-reveal", &it, &list).steps[0].clone();
    let gnawed = route_blocked(
        &engine,
        "test-reveal",
        &it,
        &list,
        &["preserved-collarbone", "ancient-collarbone"],
    )
    .steps[0]
        .clone();
    let (percent, basis) = estimate(&free.odds);
    let q = exalt_chance(&it, ACCURACY, 3, Kind::Prefix);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(3));
    assert_eq!(estimate(&gnawed.odds), (percent, basis.clone()));
    assert_words(&basis, &[], &[ANCIENT_LEVEL, "Ancient"]);
}

/// The owner's belt with its unrevealed prefix and an exclusive target
/// only, the Preserved Collarbone blocked so the route names the Ancient
/// one: no ordinary target counts, so the level moves nothing; the percent
/// and basis are the unblocked ones, and the new fact is not named.
#[test]
fn reveal_of_an_exclusive_target_after_an_ancient_bone_is_unchanged_baseline() {
    let engine = test_engine();
    let it = item("last-desecration/belt-unrevealed.txt");
    let list = targets(&[
        (LIFE, Some(2)),
        (MANA, Some(2)),
        (CHARMS, None),
        (FIRE, Some(3)),
    ]);
    let free = route(&engine, "test-reveal", &it, &list).steps[0].clone();
    let ancient = route_blocked(
        &engine,
        "test-reveal",
        &it,
        &list,
        &["preserved-collarbone"],
    )
    .steps[0]
        .clone();
    assert_eq!(ancient.targets, [CHARMS]);
    let (percent, basis) = estimate(&free.odds);
    close(
        percent / 100.0,
        1.0 / exclusive_pool(&it, Kind::Prefix) as f64,
    );
    assert_eq!(estimate(&ancient.odds), (percent, basis.clone()));
    assert_words(
        &basis,
        &["exclusive-weights-unknown"],
        &[ANCIENT_LEVEL, "reveal-ordinary-exalt-weights", "Ancient"],
    );
}

/// Each `draw_levels` entry whose recorded level departs from the
/// engine's `reveal_draw_level`, in words.
fn draw_level_problems(levels: &[Value]) -> Vec<String> {
    levels
        .iter()
        .filter_map(|c| {
            let want = c["level"].as_u64().map(|l| l as u32);
            let got = reveal_draw_level(c["bone"].as_str());
            (want != got).then(|| {
                format!(
                    "{} / reveal_draw_level: recorded {want:?}, engine {got:?}",
                    c["id"]
                )
            })
        })
        .collect()
}

/// The engine's `reveal_draw_level` gives every level `reveal-odds.json`'s
/// `draw_levels` records; every catalogued bone has an entry, so a new
/// bone cannot be missed; a changed level is reported.
#[test]
fn reveal_draw_level_matches_the_model_cases() {
    let path = crate_dir().join("tests/items/slots/reveal-odds.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let levels = file["draw_levels"].as_array().expect("a draw_levels list");
    let problems = draw_level_problems(levels);
    assert!(problems.is_empty(), "{problems:#?}");

    let mut ids: Vec<&str> = levels.iter().map(|c| c["id"].as_str().unwrap()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), levels.len(), "an id twice");
    let recorded: Vec<Option<&str>> = levels.iter().map(|c| c["bone"].as_str()).collect();
    let bones: Vec<&str> = CATALOGUE
        .iter()
        .filter(|e| e.kind == EntryKind::Bone)
        .map(|e| e.id)
        .collect();
    assert_eq!(bones.len(), 11, "{bones:?}");
    for bone in &bones {
        assert!(
            recorded.contains(&Some(bone)),
            "{bone} has no draw_levels entry"
        );
    }
    assert!(recorded.contains(&None), "no entry without a bone");
    assert!(
        recorded.contains(&Some("perfect-exalted-orb")),
        "no entry for a currency that is not a bone"
    );

    // Control: the Ancient level is there to be found, and two changed
    // levels are reported.
    assert_eq!(reveal_draw_level(Some("ancient-rib")), Some(40));
    let mut changed = levels.clone();
    for c in changed.iter_mut() {
        match c["bone"].as_str() {
            Some("ancient-collarbone") => c["level"] = Value::Null,
            Some("preserved-collarbone") => c["level"] = Value::from(40),
            _ => {}
        }
    }
    let problems = draw_level_problems(&changed);
    assert_eq!(problems.len(), 2, "{problems:#?}");
}

/// Prove the instrument: the level-40 draw differs from the unfloored one
/// for this item and target, or the test below it would prove nothing.
fn level_40_moves_q(it: &Item, target: &str, floor: u32, side: Kind) -> (f64, f64) {
    let q = exalt_chance(it, target, floor, side);
    let q40 = exalt_chance_at(it, target, floor, side, Some(40));
    assert!(
        (q40 - q).abs() > 1e-6,
        "level 40 leaves q at {q}: choose another target"
    );
    (q, q40)
}

/// The ring with its unrevealed prefix and the Preserved Collarbone
/// blocked: the route's desecration takes the Ancient Collarbone, so the
/// two ordinary options after the exclusive one are drawn at level 40 or
/// above, q read from the data's add pool at that level, and the basis
/// names the fact, the bone and the level.
#[test]
fn reveal_after_an_ancient_bone_draws_at_level_40() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix.txt");
    let (_, q40) = level_40_moves_q(&it, ACCURACY, 3, Kind::Prefix);
    assert!(exclusive_pool(&it, Kind::Prefix) > 0);

    let step = route_blocked(
        &engine,
        "test-reveal",
        &it,
        &ring_targets(),
        &["preserved-collarbone"],
    )
    .steps[0]
        .clone();
    assert_eq!(step.targets, [ACCURACY]);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q40).powi(2));
    assert_words(
        &basis,
        &[
            "reveal-ordinary-exalt-weights, ancient-bone-reveal-level",
            "Ancient Collarbone",
            "level 40",
        ],
        &["necromancy-without-pool", "exclusive-weights-unknown"],
    );
}

/// The body armour (no exclusive prefix) with the Preserved Rib blocked:
/// the Ancient Rib's three ordinary options are each drawn at level 40.
#[test]
fn reveal_after_an_ancient_bone_without_a_pool_draws_three_at_level_40() {
    let engine = test_engine();
    let it = item("reveal-odds/body-armour-unrevealed-prefix.txt");
    let list = targets(&[
        (LIFE, Some(5)),
        (ARMOUR_PERCENT, Some(2)),
        (SPIRIT, Some(3)),
        (FIRE, Some(3)),
    ]);
    let (_, q40) = level_40_moves_q(&it, SPIRIT, 3, Kind::Prefix);

    let step =
        route_blocked(&engine, "test-reveal", &it, &list, &["preserved-rib"]).steps[0].clone();
    assert_eq!(step.targets, [SPIRIT]);
    let (percent, basis) = estimate(&step.odds);
    close(percent / 100.0, 1.0 - (1.0 - q40).powi(3));
    assert_words(
        &basis,
        &[
            "necromancy-without-pool",
            ANCIENT_LEVEL,
            "Ancient Rib",
            "level 40",
        ],
        &["exclusive-weights-unknown"],
    );
}

/// A ring of item level 30 (`tests/items/reveal-odds/ring-unrevealed-prefix-level-30.txt`)
/// with the Preserved Collarbone blocked: the route still names the
/// Ancient Collarbone, whose level-40 draws the item cannot roll, so the
/// reveal's odds are unknown and say why. Control: with nothing blocked the
/// Preserved Collarbone's estimate is known.
#[test]
fn reveal_after_an_ancient_bone_below_level_40_is_unknown() {
    let engine = test_engine();
    let it = item("reveal-odds/ring-unrevealed-prefix-level-30.txt");
    let list = targets(&[
        (MANA, Some(9)),
        (LIFE, Some(5)),
        (ACCURACY, Some(5)),
        (FIRE, Some(6)),
    ]);
    let free = route(&engine, "test-reveal", &it, &list).steps[0].clone();
    let q = exalt_chance(&it, ACCURACY, 5, Kind::Prefix);
    let (percent, _) = estimate(&free.odds);
    close(percent / 100.0, 1.0 - (1.0 - q).powi(3));

    let step = route_blocked(
        &engine,
        "test-reveal",
        &it,
        &list,
        &["preserved-collarbone"],
    )
    .steps[0]
        .clone();
    let reason = unknown(&step.odds);
    assert!(reason.contains("minimum modifier level 40"), "{reason}");
    assert!(reason.contains(ANCIENT_LEVEL), "{reason}");
}

/// A listed route evaluates its reveal before the desecration, on the
/// starting boots: with the Preserved Rib blocked the desecration step
/// takes the Ancient Rib, and the reveal's estimate names that same bone
/// and draws its suffixes at level 40.
#[test]
fn listed_reveal_before_an_ancient_desecration_draws_at_level_40() {
    let engine = test_engine();
    let boots = item(BOOTS);
    let list = targets(&[
        (LIFE, Some(3)),
        (DEXTERITY, Some(3)),
        (COLD, Some(5)),
        (CHAOS, Some(3)),
    ]);
    let (_, q40) = level_40_moves_q(&boots, CHAOS, 3, Kind::Suffix);

    let r = route_blocked(&engine, "test-desecrate", &boots, &list, &["preserved-rib"]);
    let desecration = r.steps[0].action.as_ref().expect("a desecration action");
    assert_eq!(desecration.uses, "ancient-rib");
    let reveal = &r.steps[1];
    assert_eq!(reveal.goal, Goal::Reveal);
    assert_eq!(reveal.target.as_deref(), Some(CHAOS));
    let (percent, basis) = estimate(&reveal.odds);
    close(percent / 100.0, 1.0 - (1.0 - q40).powi(4));
    assert_words(
        &basis,
        &[
            ANCIENT_LEVEL,
            &desecration.name,
            "level 40",
            "Abyssal Echoes",
        ],
        &["exclusive-weights-unknown"],
    );
}

/// A state-ordered route on a ring with no unrevealed modifier: it
/// desecrates, then reveals on the projected item. With the Preserved
/// Collarbone blocked both steps take the Ancient Collarbone: the
/// desecration names it and the reveal's estimate draws at level 40.
#[test]
fn state_ordered_reveal_after_an_ancient_bone_draws_at_level_40() {
    let engine = engine(&["engine/test-state-desecrate.toml"]);
    let ring = item("lord-omen/ring-2p1s.txt");
    let list = ring_targets();
    let r = route_blocked(
        &engine,
        "test-state-desecrate",
        &ring,
        &list,
        &["preserved-collarbone"],
    );
    let desecrate = r
        .steps
        .iter()
        .position(|s| s.goal == Goal::Desecrate)
        .expect("a desecration step");
    let desecration = r.steps[desecrate].action.as_ref().unwrap();
    assert_eq!(desecration.uses, "ancient-collarbone");
    let reveal = r
        .steps
        .iter()
        .skip(desecrate + 1)
        .find(|s| s.goal == Goal::Reveal)
        .expect("a reveal after the desecration");
    let target = reveal.target.clone().expect("a bound reveal");
    let floor = list
        .iter()
        .find(|t| t.mod_id == target)
        .and_then(|t| t.floor)
        .expect("a ring target with a floor");
    let side = if target.starts_with("prefix-") {
        Kind::Prefix
    } else {
        Kind::Suffix
    };
    let (_, q40) = level_40_moves_q(&ring, &target, floor, side);
    let n = exclusive_pool(&ring, side);
    let (percent, basis) = estimate(&reveal.odds);
    let miss = if n > 0 {
        (1.0 - q40).powi(2)
    } else {
        (1.0 - q40).powi(3)
    };
    close(percent / 100.0, 1.0 - miss * miss);
    assert_words(
        &basis,
        &[ANCIENT_LEVEL, "Ancient Collarbone", "level 40"],
        &[],
    );
}
