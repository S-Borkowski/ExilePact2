//! What game version 1.0 changed in the crafting rules
//! (docs/models/crafting-slots-spec.md; docs/crafting-helper/patch-1-0.md):
//! a flux converts one matching resistance at random, the Breach and
//! Contempt modifiers arrive fractured as well as crafted, and the
//! Crystallisation omens work with an alloy. The Fracturing Orb's rules are
//! in `tests/fracture.rs`. Test blueprints: `tests/items/rules/`.

mod common;

use ch_engine::ch_blueprint;
use ch_engine::{Engine, Odds, OutcomeKind, StepView, Target};
use ch_item::Item;
use common::{engine, item, item_text, items_path, observe, parse, start, targets};

const MANA: &str = "prefix-to-maximum-mana";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";

const FLUX: &str = "rules/test-flux.toml";
const ANNUL: &str = "rules/test-annul.toml";
const BREACH: &str = "rules/test-breach.toml";
const ALLOY: &str = "rules/test-alloy-omen.toml";

const SIMULATOR: &str = "simulator (Craft of Exile 2), not measured in game";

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

fn unknown(odds: &Option<Odds>) -> String {
    match odds {
        Some(Odds::Unknown { reason }) => reason.clone(),
        other => panic!("expected unknown odds, got {other:?}"),
    }
}

// --- A flux ----------------------------------------------------------------

const FIRE_MOD: &str = "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance";
const COLD_MOD: &str = "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance";
const LIGHTNING_MOD: &str = "{ Suffix Modifier \"of the Thunderhead\" (Tier: 5) — Elemental, Lightning, Resistance }\n+23(21-25)% to Lightning Resistance";
const COLD_CHAOS_MOD: &str = "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) — Elemental, Cold, Chaos, Resistance }\n+15(13-17)% to Cold and Chaos Resistances";

/// The rare ring with Mana T5 and these suffixes.
fn ring(suffixes: &[&str]) -> Item {
    let text = item_text("engine/ring-rare-mana-fire.txt");
    assert!(text.contains(FIRE_MOD), "{text}");
    parse(text.replace(FIRE_MOD, &suffixes.join("\n")).trim_end())
}

/// The Blazing Flux step on the ring; fire resistance is a target, and cold
/// when `cold_wanted`.
fn flux(suffixes: &[&str], cold_wanted: bool) -> StepView {
    let mut list = vec![Target::new(MANA, Some(5)), Target::new(FIRE, Some(5))];
    if cold_wanted {
        list.push(Target::new(COLD, Some(5)));
    }
    let (_, step) = start(&engine(&[FLUX]), "test-flux", &ring(suffixes), &list, &[]);
    assert_eq!(step.id, "flux");
    assert_eq!(step.targets, [FIRE]);
    step
}

#[test]
fn flux_on_two_resistances_is_one_in_two() {
    // Cold resistance is wanted and lightning is not: the flux takes one of
    // the two at random, so the wanted one goes half the time.
    let (hits, total, percent, basis) = known(&flux(&[COLD_MOD, LIGHTNING_MOD], true).odds);
    assert_eq!((hits, total, percent), (1, 2, 50.0));
    assert!(basis.contains(SIMULATOR), "{basis}");
    // Blazing Flux's tier mapping was not recorded (only a Void Flux's on a
    // cold resistance is, `void-flux-cold-tiers`): the tier is left out.
    assert!(
        basis.contains("is not counted: how Blazing Flux maps the tier of a lightning resistance is not recorded"),
        "{basis}"
    );

    // One that matches: it is the one converted.
    let (_, _, percent, basis) = known(&flux(&[LIGHTNING_MOD], false).odds);
    assert_eq!(percent, 100.0);
    assert!(basis.contains("is the one resistance"), "{basis}");
    assert!(basis.contains("is not recorded"), "{basis}");

    // Two, neither wanted: either gives the target.
    let (_, _, percent, _) = known(&flux(&[COLD_MOD, LIGHTNING_MOD], false).odds);
    assert_eq!(percent, 100.0);
}

#[test]
fn flux_odds_are_unknown_where_the_pick_is_not_established() {
    // A desecrated modifier of two resistances: whether it counts is open.
    let reason = unknown(&flux(&[LIGHTNING_MOD, COLD_CHAOS_MOD], false).odds);
    assert!(reason.contains("is not established"), "{reason}");
    // A fractured one: a flux does not alter it.
    let fractured = COLD_MOD
        .replace("{ Suffix", "{ Fractured Suffix")
        .replace("to Cold Resistance", "to Cold Resistance (fractured)");
    let reason = unknown(&flux(&[&fractured, LIGHTNING_MOD], false).odds);
    assert!(reason.contains("is fractured"), "{reason}");
}

#[test]
fn a_flux_cannot_make_a_second_resistance_of_its_type() {
    // Fire resistance is on the ring below the floor, so it is still
    // missing, and the flux cannot make another.
    let list = targets(&[(MANA, Some(5)), (FIRE, Some(3))]);
    let plan = engine(&[FLUX])
        .plan(&ring(&[FIRE_MOD, COLD_MOD]), &list, &[])
        .unwrap();
    let skipped = &plan.routes[0].skipped[0];
    assert_eq!(skipped.step, "flux");
    assert!(
        skipped
            .why
            .contains("cannot make a second fire resistance modifier"),
        "{}",
        skipped.why
    );
    // Control: without it the flux is used.
    let plan = engine(&[FLUX])
        .plan(&ring(&[COLD_MOD]), &list, &[])
        .unwrap();
    assert_eq!(plan.routes[0].steps[0].id, "flux");
}

// --- The modifiers that arrive fractured -------------------------------------

/// The rare ring of `rings-flat-attack`'s walk, before and after Essence of
/// the Breach.
fn breach_ring(name: &str) -> Item {
    item(&format!("gear/rings-flat-attack/{name}.txt"))
}

const PHYS_ATTACK: &str = "prefix-adds-to-physical-damage-to-attacks";
const LIGHTNING_ATTACK: &str = "prefix-adds-to-lightning-damage-to-attacks";

#[test]
fn breach_modifier_is_fractured_and_crafted() {
    let list = targets(&[(PHYS_ATTACK, Some(5)), (LIGHTNING_ATTACK, Some(5))]);
    let (before, after) = (breach_ring("01-start"), breach_ring("02-breach"));

    // The essence's outcome: its modifier comes fractured and crafted, and
    // that is what the guide expects.
    let breach = engine(&[BREACH]);
    let (mut guide, step) = start(&breach, "test-breach", &before, &list, &[]);
    assert_eq!(step.id, "breach");
    let out = observe(&breach, &mut guide, &before, &after);
    assert!(out.reasons.is_empty(), "{:?}", out.reasons);
    assert_eq!(out.result, OutcomeKind::Hit);
    assert_eq!(guide.step, "slam");

    // Control: another modifier that came fractured is no outcome of it.
    let odd = parse(
        &item_text("gear/rings-flat-attack/02-breach.txt")
            .replace("+20% to Maximum Quality", "+95(90-104) to maximum Mana"),
    );
    let (mut guide, _) = start(&breach, "test-breach", &before, &list, &[]);
    let out = observe(&breach, &mut guide, &before, &odd);
    assert_eq!(out.result, OutcomeKind::Unexpected, "{out:?}");

    // On the ring already, the step is done.
    let plan = breach.plan(&after, &list, &[]).unwrap();
    assert_eq!(plan.routes[0].steps[0].id, "slam");
    assert!(
        plan.routes[0].skipped[0]
            .why
            .contains("is already on the item"),
        "{:?}",
        plan.routes[0].skipped
    );

    // Crafted, so the ring takes no second crafted modifier: Essence of
    // Hysteria's swap fits before it and not after. The start ring holds
    // Hysteria's own family (Mana Regeneration Rate T4), which refuses the
    // swap by itself (tests/conflicts.rs); without it the swap fits.
    let hysteria = engine(&["rules/test-swap-plain.toml"]);
    let list = targets(&[
        (PHYS_ATTACK, Some(5)),
        ("suffix-increased-mana-regeneration-rate", Some(2)),
    ]);
    let refused = hysteria.plan(&before, &list, &[]).unwrap();
    assert!(refused.routes.is_empty(), "{:?}", refused.routes);
    assert!(refused.rejected[0].reason.to_string().contains("swap-family-refused"));
    let no_regen = parse(&item_text("gear/rings-flat-attack/01-start.txt").replace(
        "{ Suffix Modifier \"of Elation\" (Tier: 4) — Mana }\n34(30-39)% increased Mana Regeneration Rate\n",
        "",
    ));
    assert_eq!(hysteria.plan(&no_regen, &list, &[]).unwrap().routes.len(), 1);
    let plan = hysteria.plan(&after, &list, &[]).unwrap();
    assert!(plan.routes.is_empty(), "{:?}", plan.routes);
    let why = plan.rejected[0].reason.to_string();
    assert!(
        why.contains("the item's crafted modifier") && why.contains("is fractured"),
        "{why}"
    );
}

/// The rare Sapphire of `jewels-three-one-side`'s walk.
fn contempt_jewel(name: &str) -> Item {
    item(&format!("jewels-weapons/jewels-three-one-side/{name}.txt"))
}

#[test]
fn contempt_modifier_cannot_be_removed() {
    let list = targets(&[
        ("prefix-increased-spell-damage", None),
        ("prefix-increased-maximum-energy-shield", None),
    ]);
    let annul = engine(&[ANNUL]);
    let steps = |name: &str| {
        annul
            .plan(&contempt_jewel(name), &list, &[])
            .unwrap()
            .routes[0]
            .steps
            .clone()
    };

    // Before the liquid: two of the four modifiers are unwanted, and both
    // suffixes are.
    let before = steps("0-start");
    assert_eq!((known(&before[0].odds).0, known(&before[0].odds).1), (2, 4));
    // After it the Contempt modifier is a suffix no annulment can take:
    // three can go, one of them unwanted, the only suffix.
    let after = steps("1-contempt");
    assert_eq!((known(&after[0].odds).0, known(&after[0].odds).1), (1, 3));
    assert_eq!(known(&after[1].odds).2, 100.0);

    // An annulment that did take it is not one the guide accepts.
    let jewel = contempt_jewel("1-contempt");
    let gone = parse(
        &item_text("jewels-weapons/jewels-three-one-side/1-contempt.txt").replace(
            "{ Fractured Crafted Suffix Modifier }\n+1 Prefix Modifier allowed\n",
            "",
        ),
    );
    let (mut guide, _) = start(&annul, "test-annul", &jewel, &list, &[]);
    let out = observe(&annul, &mut guide, &jewel, &gone);
    assert_eq!(out.result, OutcomeKind::Unexpected, "{out:?}");
    assert!(
        out.reasons.iter().any(|r| r.contains("fractured")),
        "{:?}",
        out.reasons
    );

    // And a blueprint that means to take it off is refused: see
    // `retired_blueprints_are_refused_with_their_reason` (tests/shipped.rs).
}

// --- Crystallisation with an alloy -------------------------------------------

#[test]
fn crystallisation_omen_fits_an_alloy_in_the_blueprint_check() {
    // An alloy removes a modifier before adding its own, so a
    // Crystallisation omen may hold that removal to one side. The 1-in-2
    // odds of a crystallised swap are held on Essence of Hysteria, which the
    // data matches (`an_essence_swap_shows_its_removal_odds`, tests/rules.rs).
    let text = item_text(ALLOY);
    assert!(text.contains("currency = \"celestial-alloy\""), "{text}");
    if let Err(errors) = ch_blueprint::check("test-alloy-omen.toml", &text) {
        panic!("the omen beside the alloy is refused: {errors:?}");
    }

    // Control: a Lesser essence makes a Magic item Rare and removes nothing,
    // so the omen does not fit it.
    let text = text.replace(
        "currency = \"celestial-alloy\"",
        "currency = \"lesser-essence-of-the-mind\"",
    );
    let errors = ch_blueprint::check("test-alloy-omen.toml", &text).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.to_string().contains("omen-of-sinistral-crystallisation")),
        "{errors:?}"
    );
}

#[test]
fn alloy_that_matches_no_modifier_is_refused_at_load() {
    // The Mystic Alloy's lines on Wands are a pool modifier's with other
    // values: the data matches it to nothing, so a step that binds it to a
    // target never binds, and the engine says so.
    let text = item_text(ALLOY).replace("celestial-alloy", "mystic-alloy");
    let checked = ch_blueprint::check("test-alloy-omen.toml", &text).unwrap();
    let errors = ch_engine::resolve(checked).unwrap_err();
    let lines: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert!(
        lines.iter().any(|l| l.contains("step `alloy`")
            && l.contains("Mystic Alloy")
            && l.contains("never binds")
            && l.contains("Wands")),
        "{lines:?}"
    );

    // The Celestial Alloy adds a modifier nothing else does, which a target
    // can name since 2026-12-24: that step loads.
    if let Err(errors) = Engine::load(&[items_path(ALLOY)]) {
        panic!("the blueprint with the Celestial Alloy is refused: {errors:?}");
    }
}
