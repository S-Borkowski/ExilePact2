//! Crafting Helper 1.0.2 lifts the class limits that no game fact backed
//! (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md): the six
//! bone routes name all 28 classes, One Hand Swords, Two Hand Swords,
//! Daggers, Traps and Jewels included (`jawbone-new-weapons`,
//! `rare-jewel-two-two`), `fracture-first` slams a jewel with a plain
//! Exalted Orb, and the catalyst route covers Jewels. Routes then sort by
//! whether they reroll, then whether an essence-only route has no essence
//! step on the item, then by class count, then by load order, so the reroll
//! routes stay last and `fractured-essence-swap` comes first only where its
//! essence adds a target. Items: `tests/items/limits/` (constructed; see
//! its README); the two slot cases on the new classes are read by
//! `tests/slots.rs`'s parity test.

mod common;

use ch_engine::{Plan, Rejection, Route, StepView};
use common::{item, shipped, targets};

const SWORD: &str = "limits/sword-rare-clean-last-desecration.txt";
const JEWEL: &str = "limits/jewel-rare-clean-last-desecration.txt";
const DAGGER: &str = "limits/dagger-desecrated-target-missing.txt";
const TRAP: &str = "limits/trap-rare-prefix-missing.txt";
const TWO_HAND_SWORD: &str = "limits/two-hand-sword-four-modifiers.txt";
const JEWEL_FOUR: &str = "limits/jewel-four-modifiers.txt";
const BELT: &str = "last-desecration/belt-2p1s.txt";
const AMULET: &str = "gear/amulets-resist-spirit/09-slam-life.txt";
const RING: &str = "slots/reroll-unfractured-start.txt";
const TALISMAN: &str = "side-recovery/talisman-owner.txt";

const PHYS_PCT: &str = "prefix-increased-physical-damage";
const PHYS_ADDS: &str = "prefix-adds-to-physical-damage";
const ACCURACY: &str = "prefix-to-accuracy-rating";
const ATTACK_SPEED: &str = "suffix-increased-attack-speed";
const CRIT: &str = "suffix-increased-critical-hit-chance";
const AMBUSH: &str = "desecrated-prefix-increased-damage-with-ambushing-skills";
const ES: &str = "prefix-increased-maximum-energy-shield";
const SPELL: &str = "prefix-increased-spell-damage";
const COLD: &str = "prefix-increased-cold-damage";
const CURSE: &str = "suffix-increased-curse-duration";
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const CAST_SPEED: &str = "suffix-increased-cast-speed";

const SIN_NEC: &str = "omen-of-sinistral-necromancy";
const SIN_EX: &str = "omen-of-sinistral-exaltation";
const CATALYSING: &str = "omen-of-catalysing-exaltation";
const SOVEREIGN: &str = "omen-of-the-sovereign";
const LIEGE: &str = "omen-of-the-liege";
const BLACKBLOODED: &str = "omen-of-the-blackblooded";

const SWAP: &str = "fractured-essence-swap";
const CATALYST: &str = "jewellery-catalyst-exalt";
/// The six routes that desecrate with a bone, in load order (file name).
const BONE_ROUTES: [&str; 6] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "fracture-first",
    "full-rare-desecration-rescue",
    "magic-augment-essence",
    "rare-clean-then-slam",
];

fn plan(rel: &str, list: &[(&str, Option<u32>)]) -> Plan {
    shipped()
        .plan(&item(rel), &targets(list), &[])
        .unwrap_or_else(|e| panic!("{rel}: the engine refuses the item: {e}"))
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| {
            let why: Vec<String> = plan
                .rejected
                .iter()
                .filter(|r| r.blueprint == blueprint)
                .map(|r| r.reason.to_string())
                .collect();
            panic!("no {blueprint} route: {why:?}")
        })
}

fn step<'a>(route: &'a Route, id: &str) -> &'a StepView {
    route.steps.iter().find(|s| s.id == id).unwrap_or_else(|| {
        let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
        panic!("{}: no step `{id}` among {ids:?}", route.blueprint)
    })
}

/// What a step uses, as the guide names it: (step id, what is used, omens).
fn uses(step: &StepView) -> (String, String, Vec<String>) {
    let action = step.action.as_ref().expect("an action");
    (step.id.clone(), action.uses.clone(), action.omens.clone())
}

fn order(plan: &Plan) -> Vec<&str> {
    plan.routes.iter().map(|r| r.blueprint.as_str()).collect()
}

fn class_not_covered(plan: &Plan, blueprint: &str) -> bool {
    plan.rejected
        .iter()
        .any(|r| r.blueprint == blueprint && matches!(r.reason, Rejection::ClassNotCovered { .. }))
}

fn sword_targets() -> Vec<(&'static str, Option<u32>)> {
    vec![
        (PHYS_PCT, Some(3)),
        (PHYS_ADDS, Some(4)),
        (ACCURACY, Some(3)),
        (ATTACK_SPEED, Some(3)),
    ]
}

fn jewel_targets() -> Vec<(&'static str, Option<u32>)> {
    vec![
        (ES, Some(1)),
        (SPELL, Some(1)),
        (CURSE, Some(1)),
        (REGEN, Some(1)),
    ]
}

/// `ch-app/tests/common/mod.rs` `belt_targets()`: Life T2, Mana T2, Armour
/// T2, Fire Resistance T3.
fn belt_targets() -> Vec<(&'static str, Option<u32>)> {
    vec![
        ("prefix-to-maximum-life", Some(2)),
        ("prefix-to-maximum-mana", Some(2)),
        ("prefix-to-armour", Some(2)),
        ("suffix-to-fire-resistance", Some(3)),
    ]
}

// ---------------------------------------------------------------------------
// Bones on the new classes (`jawbone-new-weapons`, `rare-jewel-two-two`).

/// Target: the owner's 2P/1S craft on a One Hand Sword (the slot case
/// `sword-rare-clean-last-desecration`): the last-target desecration on the
/// prefix side, its bone resolved to the Preserved Jawbone.
#[test]
fn a_sword_rare_clean_route_desecrates_with_a_jawbone() {
    let plan = plan(SWORD, &sword_targets());
    let first = &route(&plan, "rare-clean-then-slam").steps[0];
    assert_eq!(
        uses(first),
        (
            "desecrate-last".to_string(),
            "preserved-jawbone".to_string(),
            vec![SIN_NEC.to_string()]
        )
    );
    assert_eq!(first.target.as_deref(), Some(ACCURACY));
}

/// Target: a dagger whose missing target is Ulaman's desecrated prefix. The
/// desecration takes the jawbone with Sinistral Necromancy and Omen of the
/// Sovereign: the game's patch 1.0.1 made the lord omens work on swords,
/// traps and daggers, so Daggers are a lord class (`LORD_CLASSES`). The
/// slot case is `dagger-rare-clean-lord-target`; the control, a belt that
/// still names none, is `belt-rare-clean-lord-target` and
/// `tests/lord_omen.rs`'s `a_belt_desecration_takes_no_lord_omen`.
#[test]
fn a_dagger_desecration_names_its_lord_omen() {
    let plan = plan(
        DAGGER,
        &[
            (PHYS_PCT, Some(3)),
            (PHYS_ADDS, Some(4)),
            (AMBUSH, None),
            (CRIT, Some(3)),
        ],
    );
    let first = &route(&plan, "rare-clean-then-slam").steps[0];
    let (id, bone, omens) = uses(first);
    assert_eq!(
        (id.as_str(), bone.as_str()),
        ("desecrate-last", "preserved-jawbone")
    );
    assert_eq!(omens, [SIN_NEC, SOVEREIGN]);
    assert_eq!(first.target.as_deref(), Some(AMBUSH));
}

/// Target: the same on the other classes the patch added, over their own
/// data: on a One Hand Sword and a Trap, whichever lord's desecrated prefix
/// is missing, the desecration names that lord's omen.
#[test]
fn a_sword_and_a_trap_desecration_name_each_lords_omen() {
    let sword = [
        (PHYS_PCT, Some(3)),
        (PHYS_ADDS, Some(4)),
        (ATTACK_SPEED, Some(3)),
    ];
    let trap = [
        (PHYS_PCT, Some(3)),
        (PHYS_ADDS, Some(3)),
        (CRIT, Some(3)),
    ];
    for (rel, kept) in [(SWORD, sword), (TRAP, trap)] {
        for (missing, omen) in [
            (
                "desecrated-prefix-hits-with-this-weapon-penetrate-lightning-resistance",
                SOVEREIGN,
            ),
            (
                "desecrated-prefix-hits-with-this-weapon-penetrate-fire-resistance",
                LIEGE,
            ),
            (
                "desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance",
                BLACKBLOODED,
            ),
        ] {
            let list = [kept.as_slice(), &[(missing, None)]].concat();
            let plan = plan(rel, &list);
            let first = &route(&plan, "rare-clean-then-slam").steps[0];
            let (id, bone, omens) = uses(first);
            assert_eq!(
                (id.as_str(), bone.as_str()),
                ("desecrate-last", "preserved-jawbone"),
                "{rel}, {missing}"
            );
            assert_eq!(omens, [SIN_NEC, omen], "{rel}, {missing}");
            assert_eq!(first.target.as_deref(), Some(missing));
        }
    }
}

/// Target: on a rare Trap with a prefix target missing, no bone route is
/// refused for its class, and each state-ordered one that starts there
/// desecrates with the Preserved Jawbone.
#[test]
fn the_bone_routes_plan_a_trap() {
    let plan = plan(
        TRAP,
        &[
            (PHYS_PCT, Some(3)),
            (PHYS_ADDS, Some(3)),
            (ACCURACY, Some(4)),
            (CRIT, Some(3)),
        ],
    );
    let refused: Vec<&str> = BONE_ROUTES
        .iter()
        .copied()
        .filter(|b| class_not_covered(&plan, b))
        .collect();
    assert!(refused.is_empty(), "refused for the class: {refused:?}");
    for b in [
        "close-a-side",
        "essence-desecrate-double-slam",
        "rare-clean-then-slam",
    ] {
        let desecration = route(&plan, b)
            .steps
            .iter()
            .find(|s| s.goal == ch_engine::ch_blueprint::Goal::Desecrate)
            .unwrap_or_else(|| panic!("{b}: no desecration"));
        assert_eq!(uses(desecration).1, "preserved-jawbone", "{b}");
    }
}

/// Target: the rare jewel at two and two (the slot case
/// `jewel-rare-clean-last-desecration`): the last-target desecration on the
/// prefix side takes the Preserved Cranium, with no lord omen.
#[test]
fn a_jewel_rare_clean_route_desecrates_with_a_cranium() {
    let plan = plan(JEWEL, &jewel_targets());
    let first = &route(&plan, "rare-clean-then-slam").steps[0];
    assert_eq!(
        uses(first),
        (
            "desecrate-last".to_string(),
            "preserved-cranium".to_string(),
            vec![SIN_NEC.to_string()]
        )
    );
}

/// Baseline: an amulet's rare-clean route is the one the before run showed;
/// widening the classes changes nothing on a class the route named.
#[test]
fn an_amulet_rare_clean_route_is_unchanged_baseline() {
    let plan = plan(
        AMULET,
        &[
            ("prefix-to-maximum-life", Some(2)),
            ("prefix-to-maximum-mana", Some(4)),
            ("suffix-to-chaos-resistance", Some(2)),
            ("suffix-to-fire-resistance", Some(2)),
        ],
    );
    let got: Vec<(String, String, Vec<String>)> = route(&plan, "rare-clean-then-slam")
        .steps
        .iter()
        .map(uses)
        .collect();
    let want: Vec<(String, String, Vec<String>)> = AMULET_ROUTE
        .iter()
        .map(|(id, bone, omens)| {
            (
                id.to_string(),
                bone.to_string(),
                omens.iter().map(|o| o.to_string()).collect(),
            )
        })
        .collect();
    assert_eq!(got, want);
}

/// `an_amulet_rare_clean_route_is_unchanged_baseline`'s route, as the run
/// before 1.0.2's class lifts showed it: Omen of Light takes the revealed
/// Intelligence suffix, then the collarbone desecrates for the missing Mana.
const AMULET_ROUTE: &[(&str, &str, &[&str])] = &[
    ("light-last", "orb-of-annulment", &["omen-of-light"]),
    ("desecrate-last", "preserved-collarbone", &[SIN_NEC]),
    ("reveal-last", "reveal", &["omen-of-abyssal-echoes"]),
];

// ---------------------------------------------------------------------------
// The Fracturing Orb on every class (`fracture-any-class`,
// `fracture-equally-likely`).

/// Target: `fracture-first` plans on a Two Hand Sword with four modifiers it
/// can fracture, one a target; its first step is the Fracturing Orb.
#[test]
fn fracture_first_runs_on_a_two_hand_sword() {
    let plan = plan(
        TWO_HAND_SWORD,
        &[
            (PHYS_PCT, Some(3)),
            (PHYS_ADDS, Some(3)),
            (ATTACK_SPEED, Some(3)),
            (CRIT, Some(3)),
        ],
    );
    let first = &route(&plan, "fracture-first").steps[0];
    assert_eq!(first.id, "fracture");
    assert_eq!(uses(first).1, "fracturing-orb");
}

/// Target: `fracture-first` on a rare jewel: a Perfect Exalted Orb is never
/// offered on a jewel, so each slam takes its plain Exalted Orb alternative
/// with the target side's Exaltation omen.
#[test]
fn fracture_first_slams_a_jewel_with_a_plain_exalted_orb() {
    let plan = plan(
        JEWEL_FOUR,
        &[
            (ES, Some(1)),
            (COLD, Some(1)),
            (REGEN, Some(1)),
            (CAST_SPEED, Some(1)),
        ],
    );
    let r = route(&plan, "fracture-first");
    assert_eq!(r.steps[0].id, "fracture");
    let slams: Vec<&StepView> = r
        .steps
        .iter()
        .filter(|s| s.id.starts_with("slam-"))
        .collect();
    assert!(
        !slams.is_empty(),
        "{:?}",
        r.steps.iter().map(|s| &s.id).collect::<Vec<_>>()
    );
    for s in slams {
        let action = s.action.as_ref().expect("an action");
        assert_eq!(action.currency, "exalted-orb", "{}", s.id);
        assert_eq!(action.alternative, 1, "{}", s.id);
    }
}

// ---------------------------------------------------------------------------
// The catalyst route on Jewels (the Refined catalysts); Belts stay out.

/// Target: the catalyst route plans on a rare jewel with no modifier that
/// is not a target: its catalyst step names the Refined catalysts, and its
/// slam takes the plain Exalted Orb with Catalysing Exaltation (no Greater
/// orb on a jewel). The suffixes are full at two, so the prefix side's
/// Exaltation omen is left out: the exalt can only land there
/// (`open-side-landing`).
#[test]
fn the_catalyst_route_runs_on_a_jewel() {
    let plan = plan(JEWEL, &jewel_targets());
    let r = route(&plan, CATALYST);
    assert!(
        step(r, "catalyst").say.contains("Refined"),
        "{}",
        step(r, "catalyst").say
    );
    let slam = step(r, "slam").action.as_ref().expect("an action");
    assert_eq!(slam.currency, "exalted-orb");
    assert_eq!(slam.omens, [CATALYSING]);
    assert_eq!(slam.omens_left_out, [SIN_EX]);
}

/// Baseline: Belts stay out of the catalyst route (the owner's answer,
/// 2026-12-19: "Leave Belts out").
#[test]
fn the_catalyst_route_refuses_a_belt_baseline() {
    let plan = plan(BELT, &belt_targets());
    assert!(class_not_covered(&plan, CATALYST), "{:?}", order(&plan));
}

// ---------------------------------------------------------------------------
// Route order once the bone routes name every class.

/// Baseline: the ring of `reroll_routes_rank_after_the_existing_ones`, with
/// its targets, keeps its whole route order, as the before run showed it.
#[test]
fn the_ring_route_order_is_unchanged_baseline() {
    let plan = plan(
        RING,
        &[
            ("prefix-to-maximum-mana", Some(4)),
            ("prefix-to-maximum-life", Some(4)),
            ("suffix-to-fire-resistance", Some(4)),
        ],
    );
    assert_eq!(order(&plan), RING_ORDER);
}

/// `the_ring_route_order_is_unchanged_baseline`'s order, as the run before
/// 1.0.2's class lifts showed it.
const RING_ORDER: &[&str] = &[
    "rings-flat-attack",
    "rings-resist-whittle",
    "essence-desecrate-double-slam",
    "fracture-first",
    "rare-clean-then-slam",
    "chaos-reroll-fracture-first",
    "chaos-reroll",
];

/// Baseline: on a plain rare belt (no essence adds one of its targets), the
/// essence swap comes after every bone route that plans there, and the
/// reroll routes that plan there are last (on this belt only `chaos-reroll`
/// does: `chaos-reroll-fracture-first`'s start wants four modifiers the
/// Fracturing Orb can take).
#[test]
fn a_belt_without_an_essence_ranks_the_swap_after_the_bone_routes_baseline() {
    let plan = plan(BELT, &belt_targets());
    let order = order(&plan);
    let first_reroll = order
        .iter()
        .position(|b| b.starts_with("chaos-reroll"))
        .unwrap_or_else(|| panic!("no chaos reroll route: {order:?}"));
    assert!(
        order[first_reroll..]
            .iter()
            .all(|b| b.starts_with("chaos-reroll")),
        "{order:?}"
    );
    assert!(
        plan.rejected
            .iter()
            .any(|r| r.blueprint == "chaos-reroll-fracture-first"
                && matches!(r.reason, Rejection::NoStartFits { .. })),
        "{:?}",
        plan.rejected
    );
    let swap = order
        .iter()
        .position(|b| *b == SWAP)
        .unwrap_or_else(|| panic!("no {SWAP} route: {order:?}"));
    let bones: Vec<usize> = order
        .iter()
        .enumerate()
        .filter(|(_, b)| BONE_ROUTES.contains(b))
        .map(|(i, _)| i)
        .collect();
    assert!(!bones.is_empty(), "{order:?}");
    assert!(bones.iter().all(|&i| i < swap), "{order:?}");
}

/// Target: on the owner's Talisman, whose targets include Perfect Essence of
/// Ice's own modifier, the essence swap's essence adds a target, so it ranks
/// first, ahead of the bone routes that name every class.
#[test]
fn the_owners_talisman_ranks_the_essence_swap_first() {
    let plan = plan(
        TALISMAN,
        &[
            ("prefix-adds-to-cold-damage", Some(6)),
            ("essence-prefix-perfect-essence-of-ice", None),
            (
                "desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance",
                None,
            ),
            ("suffix-warcries-empower-additional-attacks", Some(1)),
            ("suffix-to-intelligence", Some(1)),
            ("suffix-to-level-of-all-melee-skills", Some(2)),
        ],
    );
    assert_eq!(
        order(&plan).first().copied(),
        Some(SWAP),
        "{:?}",
        order(&plan)
    );
}
