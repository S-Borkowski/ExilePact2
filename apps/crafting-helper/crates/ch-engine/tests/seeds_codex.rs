//! The blueprint from the domistae PoE2 Crafting Codex (issue #40),
//! `jewellery-catalyst-exalt` in `apps/crafting-helper/blueprints/`, walked
//! through the guide (`start`, then `observe` per change): a hit path, a
//! miss path, and the starts it refuses; and its slam's odds, which do not
//! count the catalyst's favour and say so. Every item is constructed, under
//! `tests/items/codex/` (see its README).

mod common;

use ch_engine::ch_blueprint::Goal;
use ch_engine::CATALYST_NOTE;
use ch_engine::{Engine, Next, Odds, Outcome, OutcomeKind, Rejection, Status, StepView, Target};
use ch_item::Item;
use common::{blocked, crate_dir, item, next_step, observe, shipped, start, targets};

use OutcomeKind::{Hit, Miss};

const ID: &str = "jewellery-catalyst-exalt";

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";

const CATALYSING: &str = "omen-of-catalysing-exaltation";
const DEXTRAL_EXALTATION: &str = "omen-of-dextral-exaltation";
const SINISTRAL_EXALTATION: &str = "omen-of-sinistral-exaltation";
const DEXTRAL_ANNULMENT: &str = "omen-of-dextral-annulment";

/// An engine over the codex blueprint alone, read from the shipped folder.
fn codex() -> Engine {
    let path = crate_dir()
        .join("..")
        .join("..")
        .join("blueprints")
        .join(format!("{ID}.toml"));
    Engine::load(&[path]).unwrap_or_else(|errors| {
        let lines: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        panic!("the codex blueprint does not load:\n{}", lines.join("\n"))
    })
}

/// `tests/items/codex/<name>.txt`.
fn state(name: &str) -> Item {
    item(&format!("codex/{name}.txt"))
}

/// Mana T5 and Life T4 (prefixes), Fire Resistance T5 and Cold Resistance
/// T5 (suffixes); the ring lacks Cold Resistance.
fn ring_targets() -> Vec<Target> {
    targets(&[
        (MANA, Some(5)),
        (LIFE, Some(4)),
        (FIRE, Some(5)),
        (COLD, Some(5)),
    ])
}

/// The currency and omens a step says to use.
fn uses(step: &StepView) -> (String, Vec<String>) {
    let action = step.action.as_ref().expect("a step with an action");
    (action.uses.clone(), action.omens.clone())
}

fn owned(currency: &str, omens: &[&str]) -> (String, Vec<String>) {
    (
        currency.to_string(),
        omens.iter().map(|o| o.to_string()).collect(),
    )
}

/// Checks an outcome's verdict and transition; returns the step it names
/// next.
fn then<'a>(out: &'a Outcome, result: OutcomeKind, transition: &str) -> &'a StepView {
    assert!(out.reasons.is_empty(), "{:?}", out.reasons);
    assert_eq!(out.result, result, "{out:?}");
    assert_eq!(out.transition.as_deref(), Some(transition), "{out:?}");
    next_step(&out.next)
}

/// `(hits, total, basis)` of known odds; panics on unknown ones.
fn known(odds: &Option<Odds>) -> (u64, u64, String) {
    match odds {
        Some(Odds::Known {
            hits, total, basis, ..
        }) => (*hits, *total, basis.clone()),
        other => panic!("expected known odds, got {other:?}"),
    }
}

#[test]
fn jewellery_catalyst_exalt_hit_path() {
    let engine = codex();
    let list = ring_targets();
    let ring = state("01-start");
    let (mut guide, first) = start(&engine, ID, &ring, &list, &[]);
    // The catalysts come first: a manual step, no action, no odds.
    assert_eq!((first.id.as_str(), first.goal), ("catalyst", Goal::Manual));
    assert!(first.action.is_none() && first.odds.is_none());

    let out = observe(&engine, &mut guide, &ring, &ring);
    let slam = then(&out, Hit, "next");
    assert_eq!(slam.id, "slam");
    assert_eq!(slam.target.as_deref(), Some(COLD));
    assert_eq!(
        uses(slam),
        owned("greater-exalted-orb", &[CATALYSING, DEXTRAL_EXALTATION])
    );

    let hit = state("02-slam-cold");
    let out = observe(&engine, &mut guide, &ring, &hit);
    assert!(out.reasons.is_empty(), "{:?}", out.reasons);
    assert_eq!(out.result, Hit);
    assert_eq!(out.transition.as_deref(), Some("done"));
    assert_eq!(out.next, Next::Done);
    assert_eq!(guide.status, Status::Done);
    let gained: Vec<&str> = out.gained.iter().map(|w| w.mod_id.as_str()).collect();
    assert_eq!(gained, [COLD]);
}

#[test]
fn jewellery_catalyst_exalt_miss_path() {
    let engine = codex();
    let list = ring_targets();
    let ring = state("01-start");
    let missed = state("03-slam-strength");
    let (mut guide, _) = start(&engine, ID, &ring, &list, &[]);
    let out = observe(&engine, &mut guide, &ring, &ring);
    assert_eq!(then(&out, Hit, "next").id, "slam");

    // Strength instead: the miss is a suffix, so the prefix annulment is
    // passed over and the suffix one takes it with Dextral Annulment.
    let out = observe(&engine, &mut guide, &ring, &missed);
    let annul = then(&out, Miss, "next");
    assert_eq!(annul.id, "annul-suffix");
    let skipped: Vec<&str> = out.skipped.iter().map(|s| s.step.as_str()).collect();
    assert_eq!(skipped, ["annul-prefix"]);
    assert_eq!(uses(annul), owned("orb-of-annulment", &[DEXTRAL_ANNULMENT]));

    // The annulment takes it: catalysts again, then the slam lands.
    let out = observe(&engine, &mut guide, &missed, &ring);
    assert_eq!(then(&out, Hit, "goto:catalyst").id, "catalyst");
    let out = observe(&engine, &mut guide, &ring, &ring);
    assert_eq!(then(&out, Hit, "next").id, "slam");
    let out = observe(&engine, &mut guide, &ring, &state("02-slam-cold"));
    assert_eq!(out.result, Hit);
    assert_eq!(out.next, Next::Done);
    assert_eq!(guide.status, Status::Done);
}

#[test]
fn jewellery_catalyst_exalt_start_refuses() {
    let engine = codex();
    let list = ring_targets();
    let failed = |it: &Item| {
        let plan = engine.plan(it, &list, &[]).unwrap();
        match plan
            .rejected
            .iter()
            .find(|r| r.blueprint == ID)
            .unwrap_or_else(|| panic!("{ID} is not rejected: {:?}", plan.routes))
            .reason
            .clone()
        {
            Rejection::NoStartFits { failed } => failed,
            other => panic!("expected no start to fit, got {other}"),
        }
    };
    // A modifier that is not a target: a miss could not be told apart.
    assert_eq!(
        failed(&state("03-slam-strength")),
        vec![vec!["1 unwanted modifiers, at most 0 allowed".to_string()]]
    );
    // Not rare.
    assert_eq!(
        failed(&state("04-magic-amulet")),
        vec![vec!["the item is magic, not rare".to_string()]]
    );
    // Control: the clean ring is offered, and among the shipped
    // blueprints too.
    let plan = engine.plan(&state("01-start"), &list, &[]).unwrap();
    assert!(plan.routes.iter().any(|r| r.blueprint == ID));
    let plan = shipped().plan(&state("01-start"), &list, &[]).unwrap();
    assert!(plan.routes.iter().any(|r| r.blueprint == ID));
}

/// The slam on a clean ring that lacks a prefix, with `ids` blocked. The
/// odds tests take this side: every ring prefix has a real weight, and one
/// ring suffix has none, which leaves a suffix slam's odds unknown.
fn slam(ids: &[&str]) -> StepView {
    let list = targets(&[(MANA, Some(5)), (LIFE, Some(4)), (FIRE, Some(5))]);
    let plan = codex()
        .plan(
            &item("engine/ring-rare-mana-fire.txt"),
            &list,
            &blocked(ids),
        )
        .unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == ID)
        .unwrap_or_else(|| panic!("{ID} does not plan: {:?}", plan.rejected));
    route
        .steps
        .iter()
        .find(|s| s.id == "slam")
        .expect("a slam step")
        .clone()
}

/// Baseline: a slam with no Catalysing omen (here the blueprint's third
/// alternative, Catalysing blocked) has the plain odds basis.
#[test]
fn a_plain_slam_carries_no_catalyst_note_baseline() {
    let plain = slam(&[CATALYSING]);
    assert_eq!(plain.action.as_ref().unwrap().alternative, 2);
    assert_eq!(
        uses(&plain),
        owned("greater-exalted-orb", &[SINISTRAL_EXALTATION])
    );
    let (_, _, basis) = known(&plain.odds);
    assert!(!basis.contains(CATALYST_NOTE), "{basis}");
    assert!(!basis.contains("Catalyst"), "{basis}");
}

/// A slam with Omen of Catalysing Exaltation counts the favour of the bound
/// target's catalyst (Life's, 1.0.7): five times its weight, in a pool that
/// grew by four times the weight of every life modifier, and a basis that
/// names the catalyst.
#[test]
fn a_catalysing_slam_counts_its_targets_catalyst() {
    let catalysing = slam(&[]);
    assert_eq!(catalysing.action.as_ref().unwrap().alternative, 0);
    let (hits, total, basis) = known(&catalysing.odds);
    assert!(basis.contains("Flesh Catalyst to 20% quality"), "{basis}");
    assert!(!basis.contains(CATALYST_NOTE), "{basis}");
    let (plain_hits, plain_total, _) = known(&slam(&[CATALYSING]).odds);
    assert_eq!(hits, 5 * plain_hits);
    assert!(total >= plain_total + 4 * plain_hits, "{total} from {plain_total}");
    // No catalyst that favours the target left: the plain slam's numbers, and
    // the note that says why.
    let noted = slam(&["flesh-catalyst"]);
    let (h, t, basis) = known(&noted.odds);
    assert_eq!((h, t), (plain_hits, plain_total));
    assert!(basis.contains(CATALYST_NOTE), "{basis}");
    // The plain Exalted Orb with Catalysing (Greater blocked) says it too.
    let cheaper = slam(&["greater-exalted-orb"]);
    assert_eq!(
        uses(&cheaper),
        owned("exalted-orb", &[CATALYSING, SINISTRAL_EXALTATION])
    );
    let (_, _, basis) = known(&cheaper.odds);
    assert!(basis.contains("Flesh Catalyst to 20% quality"), "{basis}");
}

/// The suffix slam of the walk: known, counting poe2db's weights and Craft
/// of Exile 2's for cast speed, which poe2db has none for, and naming both;
/// with Omen of Catalysing Exaltation, its basis names the catalyst whose
/// favour it counts, and so does the manual step before it.
#[test]
fn a_suffix_slam_on_a_ring_counts_both_weight_sources() {
    let engine = codex();
    let plan = engine
        .plan(&state("01-start"), &ring_targets(), &[])
        .unwrap();
    let step = plan.routes[0]
        .steps
        .iter()
        .find(|s| s.id == "slam")
        .unwrap();
    let (_, _, basis) = known(&step.odds);
    assert!(basis.contains("pre-1.0 weights from poe2db"), "{basis}");
    assert!(
        basis.contains("tier weights from Craft of Exile 2 read"),
        "{basis}"
    );
    assert_eq!(step.target.as_deref(), Some("suffix-to-cold-resistance"));
    let catalyst = "Tul's Catalyst";
    assert!(basis.contains(&format!("{catalyst} to 20% quality")), "{basis}");
    let manual = plan.routes[0].steps.iter().find(|s| s.id == "catalyst").unwrap();
    assert!(manual.say.contains(&format!("{catalyst}s")), "{}", manual.say);
}
