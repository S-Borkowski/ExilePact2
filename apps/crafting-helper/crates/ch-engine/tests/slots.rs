//! The parity test: the engine against the slot model, through the case file
//! they share, `tests/items/slots/cases.json` (written by the model's item,
//! `tools/crafting_helper/slot_model.py`; never edited here). Each case is
//! an abstract item, its ordered targets and what each shipped v2 blueprint
//! must preview on it (docs/models/crafting-slots-spec.md, "Representative
//! crafts"). This file keeps the other half: per case, a constructed item
//! text in `tests/items/slots/` (see its README; the two cases on 1.0.2's
//! new classes, its safe-swap case, its two flux cases and its regal,
//! alchemy and chaos cases keep theirs in `tests/items/limits/`)
//! and the real target ids and
//! floors behind each alias. A difference is settled by the spec: the
//! engine wrong, fix the engine; the case wrong, the case file's owner
//! fixes it.

mod common;

use ch_engine::ch_blueprint::Side;
use ch_engine::ch_data::Section;
use ch_engine::ch_item::Forgemark;
use ch_engine::{
    catalyst_count, cheapest, Engine, ExaltGrade, Odds, Plan, Rejection, Route, StepMiss, StepView,
    Switches, Target,
};
use common::{crate_dir, engine, item, items_path, parse, shipped};
use serde_json::Value;

/// The four state-ordered blueprints the cases expect, all shipped.
const V2: [&str; 4] = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
];

/// The listed `fill-desecrate-exalt`, kept as a test blueprint for the
/// baseline.
const LISTED: &str = "gear/fill-desecrate-exalt/fill-desecrate-exalt.toml";

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const ACC: &str = "prefix-to-accuracy-rating";
const EVASION: &str = "prefix-to-evasion-rating";
const DEFENCES: &str = "desecrated-prefix-increased-global-armour-evasion-and-energy-shield";
const LOW_LIFE_ATTACK: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";
const ARMOUR_PCT: &str = "prefix-increased-armour";
const SPIRIT: &str = "prefix-to-spirit";
const RARITY: &str = "prefix-increased-rarity-of-items-found";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const LIGHTNING: &str = "suffix-to-lightning-resistance";
const CHAOS: &str = "suffix-to-chaos-resistance";
const SKILL_SPEED: &str = "desecrated-suffix-increased-skill-speed";
const SWIFT: &str = "essence-suffix-swift-alloy";

/// One case's half of the table: its item text under `tests/items/slots/`,
/// and each target alias's data modifier id and floor.
struct Fixture {
    item: &'static str,
    targets: Table,
}

/// Target aliases, each with its data modifier id and floor.
type Table = &'static [(&'static str, &'static str, Option<u32>)];

/// `rare-prefixes-full`'s targets, shared with its blocked twin.
const PREFIXES_FULL: &[(&str, &str, Option<u32>)] = &[
    ("p1", MANA, Some(4)),
    ("p2", LIFE, Some(4)),
    ("p3", ACC, Some(4)),
    ("s1", FIRE, Some(4)),
    ("s2", COLD, Some(2)),
    ("s3", LIGHTNING, Some(3)),
];

/// Case id to its item text and its targets. Every floor is the tier the
/// case's currency reaches: a Perfect Exalted Orb (modifier level 50 and
/// up) and a Perfect Orb of Augmentation (70 and up) have a tier at or
/// above each floor they are expected to place, and Lesser Essence of the
/// Body adds maximum Life T8 on an amulet, the floor of the essence target.
fn fixture(case: &str) -> Option<Fixture> {
    Some(match case {
        // Mana T5 and Life T4 (prefixes), Fire Resistance T5 (suffix);
        // Accuracy Rating T3 missing.
        "rare-2p1s-prefix-missing" => Fixture {
            item: "slots/rare-2p1s-prefix-missing.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // The same ring; the case blocks Omen of Sinistral Necromancy.
        "rare-2p1s-necromancy-blocked" => Fixture {
            item: "slots/rare-2p1s-necromancy-blocked.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // A str body armour, item level 82: Life T5 and increased Armour T2
        // (prefixes), Fire Resistance T3 (suffix); Spirit T3 missing. The
        // class has desecrated suffixes only.
        "body-armour-prefix-no-pool" => Fixture {
            item: "slots/body-armour-prefix-no-pool.txt",
            targets: &[
                ("p1", LIFE, Some(5)),
                ("p2", ARMOUR_PCT, Some(2)),
                ("p3", SPIRIT, Some(3)),
                ("s1", FIRE, Some(3)),
            ],
        },
        // The 2P/1S ring with a revealed desecrated Attack Damage prefix
        // (its one tier) in Mana's place, a target; Accuracy Rating T3
        // missing.
        "rare-desecrated-target" => Fixture {
            item: "slots/rare-desecrated-target.txt",
            targets: &[
                ("p1", LOW_LIFE_ATTACK, Some(1)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // The 2P/1S ring with a revealed desecrated Remnant Effect prefix,
        // not a target (a reveal that offered none); Accuracy Rating T3
        // missing.
        "rare-wrong-reveal" => Fixture {
            item: "slots/rare-wrong-reveal.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // The same ring without its Life prefix: Mana T5 and the revealed
        // desecrated Remnant Effect prefix, one prefix slot free; Life T4
        // missing (spec, "A wrong reveal waits for the same-side exalt").
        "rare-wrong-reveal-same-side-exalt" => Fixture {
            item: "slots/rare-wrong-reveal-same-side-exalt.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // Magic amulet: Mana T2 (a top-two tier, so `weak-magic-start`
        // leaves the route alone) and Cold Resistance T5. Life T8 is the
        // Lesser Essence of the Body's; the desecrated Global Defences
        // prefix has its one tier.
        "magic-two-good" => Fixture {
            item: "slots/magic-two-good.txt",
            targets: &[
                ("p1", MANA, Some(6)),
                ("p2", LIFE, Some(8)),
                ("p3", DEFENCES, Some(1)),
                ("s1", COLD, Some(5)),
                ("s2", FIRE, Some(3)),
                ("s3", LIGHTNING, Some(3)),
            ],
        },
        // A fractured Mana T4, Accuracy Rating T3 and Cold Damage T3
        // (prefixes); Fire Resistance T6 (suffix), the lowest modifier
        // level; Life T4 missing.
        "rare-fractured" => Fixture {
            item: "slots/rare-fractured.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(6)),
            ],
        },
        // Issue #28: Mana T5 and Accuracy Rating T4 (prefixes), Cold
        // Resistance T5 and Dexterity T7 (suffixes, Dexterity the lowest
        // level). Chaos Resistance (spawn weight 250) is the hardest.
        "rare-one-target" => Fixture {
            item: "slots/rare-one-target.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", EVASION, Some(3)),
                ("s1", CHAOS, Some(3)),
            ],
        },
        // Issue #28's belt: Charm Effect Duration T3 and Flask Mana
        // Recovery T5 (prefixes, the latter the lowest level), Stun
        // Threshold T5 and Life Regeneration T5 (suffixes). Life T1, one
        // tier, is the hardest.
        "rare-no-target" => Fixture {
            item: "slots/rare-no-target.txt",
            targets: &[
                ("p1", LIFE, Some(1)),
                ("p2", MANA, Some(2)),
                ("s1", COLD, Some(3)),
                ("s2", FIRE, Some(3)),
            ],
        },
        // Magic amulet: Mana T2 (a top-two tier) and an open suffix.
        "magic-one-good" => Fixture {
            item: "slots/magic-one-good.txt",
            targets: &[
                ("p1", MANA, Some(6)),
                ("p2", LIFE, Some(8)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // Magic amulet: Mana T2 (a top-two tier) and Intelligence T5, not a
        // target.
        "magic-good-and-bad" => Fixture {
            item: "slots/magic-good-and-bad.txt",
            targets: &[
                ("p1", MANA, Some(6)),
                ("p2", LIFE, Some(8)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // Mana T5, Rarity of Items T3 (the lone lowest level) and Accuracy
        // Rating T3 (prefixes), Fire Resistance T5 (suffix); Life missing.
        "rare-whittle-certain" => Fixture {
            item: "slots/rare-whittle-certain.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // The same item, with Omen of Whittling blocked by the case.
        "rare-whittle-blocked" => Fixture {
            item: "slots/rare-whittle-blocked.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
            ],
        },
        // A fractured Mana T4, Accuracy Rating T3 and Cold Damage T3
        // (prefixes, full while Life is missing); Fire Resistance T5 and an
        // unrevealed desecrated suffix. Skill Speed, a desecrated suffix, is
        // the hardest.
        "rare-certain-removal-first" => Fixture {
            item: "slots/rare-certain-removal-first.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
                ("s2", SKILL_SPEED, Some(1)),
            ],
        },
        // The same ring with its Mana not fractured.
        "rare-uncertain-removal-keeps-order" => Fixture {
            item: "slots/rare-uncertain-removal-keeps-order.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
                ("s2", SKILL_SPEED, Some(1)),
            ],
        },
        // The same ring again, with no omen blocked: Accuracy Rating T3 is
        // the prefixes' lowest level.
        "whittle-erasure-certain" => Fixture {
            item: "slots/rare-uncertain-removal-keeps-order.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
                ("s2", SKILL_SPEED, Some(1)),
            ],
        },
        // Mana T5, Rarity of Items T2 and Accuracy Rating T3 (prefixes); a
        // fractured Fire Resistance T6, the lowest level; Life missing.
        "whittle-over-fractured-lowest" => Fixture {
            item: "slots/rare-whittle-fractured-lowest.txt",
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(6)),
            ],
        },
        // Mana T4 and Accuracy Rating T3 (prefixes), Cold Resistance T5
        // (suffix); Swift Alloy's own modifier missing.
        "alloy-only-target" => Fixture {
            item: "slots/reroll-swap-lowest-loss.txt",
            targets: &[("p1", MANA, Some(4)), ("e1", SWIFT, None)],
        },
        // The same ring, and Mana Regeneration Rate T2, Essence of
        // Hysteria's modifier, missing too.
        "alloy-only-target-keeps-the-crafted-place" => Fixture {
            item: "slots/reroll-swap-lowest-loss.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("s1", "suffix-increased-mana-regeneration-rate", Some(2)),
                ("e1", SWIFT, None),
            ],
        },
        // Mana T4, Life T1 and Accuracy Rating T4 (prefixes, full, Accuracy
        // the lowest level), Fire Resistance T4 (suffix). Cold Resistance T2
        // (one tier a Perfect Exalted Orb reaches) is harder than Lightning
        // Resistance T3 (two).
        "rare-prefixes-full" => Fixture {
            item: "slots/rare-prefixes-full.txt",
            targets: PREFIXES_FULL,
        },
        // The same ring; the case blocks Omen of Dextral Exaltation.
        "rare-prefixes-full-dextral-blocked" => Fixture {
            item: "slots/rare-prefixes-full-dextral-blocked.txt",
            targets: PREFIXES_FULL,
        },
        // Mana T4 (prefix); Fire Resistance T4, Cold Resistance T5 (the
        // lowest level) and a revealed desecrated Skill Speed (suffixes,
        // full). Life, the one missing target, is the hardest.
        "rare-suffixes-full" => Fixture {
            item: "slots/rare-suffixes-full.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(4)),
                ("s2", COLD, Some(5)),
                ("s3", SKILL_SPEED, Some(1)),
            ],
        },
        // 1.0.2's new classes (`tests/limits_classes.rs`; the items in
        // `tests/items/limits/`). A Sabre: increased Physical Damage T3 and
        // Adds Physical Damage T4 (prefixes), Attack Speed T3 (suffix);
        // Accuracy Rating T3 missing.
        "sword-rare-clean-last-desecration" => Fixture {
            item: "limits/sword-rare-clean-last-desecration.txt",
            targets: &[
                ("p1", "prefix-increased-physical-damage", Some(3)),
                ("p2", "prefix-adds-to-physical-damage", Some(4)),
                ("p3", "prefix-to-accuracy-rating", Some(3)),
                ("s1", "suffix-increased-attack-speed", Some(3)),
            ],
        },
        // A Cinquedea: increased Physical Damage T3 and Adds Physical
        // Damage T4 (prefixes), Critical Hit Chance T3 (suffix); increased
        // Damage with Ambushing Skills, Ulaman's desecrated prefix, missing.
        "dagger-rare-clean-lord-target" => Fixture {
            item: "limits/dagger-desecrated-target-missing.txt",
            targets: &[
                ("p1", "prefix-increased-physical-damage", Some(3)),
                ("p2", "prefix-adds-to-physical-damage", Some(4)),
                (
                    "p3",
                    "desecrated-prefix-increased-damage-with-ambushing-skills",
                    None,
                ),
                ("s1", "suffix-increased-critical-hit-chance", Some(3)),
            ],
        },
        // Its control, a class that is no lord class: a Heavy Belt, Life T2
        // and Mana T2 (prefixes), Fire Resistance T3 (suffix); Strength and
        // Dexterity, Ulaman's desecrated suffix, missing.
        "belt-rare-clean-lord-target" => Fixture {
            item: "lord-omen/belt-2p1s.txt",
            targets: &[
                ("p1", LIFE, Some(2)),
                ("p2", MANA, Some(2)),
                ("s1", FIRE, Some(3)),
                ("s2", "desecrated-suffix-to-strength-and-dexterity", Some(1)),
            ],
        },
        // A rare Sapphire at two and two: maximum Energy Shield (prefix),
        // Curse Duration and Mana Regeneration Rate (suffixes, full); Spell
        // Damage missing. Every jewel modifier has one tier.
        "jewel-rare-clean-last-desecration" => Fixture {
            item: "limits/jewel-rare-clean-last-desecration.txt",
            targets: &[
                ("p1", "prefix-increased-maximum-energy-shield", Some(1)),
                ("p2", "prefix-increased-spell-damage", Some(1)),
                ("s1", "suffix-increased-curse-duration", Some(1)),
                ("s2", "suffix-increased-mana-regeneration-rate", Some(1)),
            ],
        },
        // 1.0.2's safe swap on every state route (`tests/limits_swap.rs`):
        // a rare ring, Mana T4 (prefix); Fire Resistance T4, Cold and
        // Lightning Resistance T5 (suffixes, full); Mana Regeneration Rate
        // T2 missing, Essence of Hysteria's modifier.
        "swap-rare-clean-safe" => Fixture {
            item: "limits/ring-swap-safe.txt",
            targets: &[
                ("p1", MANA, Some(4)),
                ("s1", "suffix-increased-mana-regeneration-rate", Some(2)),
            ],
        },
        // 1.0.2's flux in state order (`tests/limits_flux.rs`): a rare
        // ring, Mana T4 (prefix); Lightning Resistance T5, no target;
        // Fire Resistance T4 missing.
        "flux-state-certain" => Fixture {
            item: "limits/ring-flux-certain.txt",
            targets: &[("p1", MANA, Some(4)), ("s1", FIRE, Some(4))],
        },
        // The same ring with its suffixes full: Cold and Lightning
        // Resistance T5 and Dexterity T7, the lowest level; Fire
        // Resistance T4 missing.
        "flux-state-before-removal" => Fixture {
            item: "limits/ring-flux-before-removal.txt",
            targets: &[("p1", MANA, Some(4)), ("s1", FIRE, Some(4))],
        },
        // 1.0.2's Regal, Alchemy and plain Chaos Orb in state order
        // (`tests/limits_currencies.rs`): a magic ring, Mana T2 (prefix)
        // and Fire Resistance T2 (suffix); Accuracy Rating T4, which no
        // ring essence adds, missing.
        "regal-magic-no-essence" => Fixture {
            item: "limits/ring-magic-hysteria.txt",
            targets: &[("p1", MANA, Some(2)), ("s1", FIRE, Some(2)), ("p2", ACC, Some(4))],
        },
        // A normal ring, no modifier; Mana T5 and Chaos Resistance T3
        // (spawn weight 250, the hardest) missing.
        "alchemy-normal-start" => Fixture {
            item: "limits/ring-normal.txt",
            targets: &[("p1", MANA, Some(5)), ("s1", CHAOS, Some(3))],
        },
        // A rare ring, Rarity of Items T3 (prefix) and Dexterity T4
        // (suffix), no target; Mana T5 and Chaos Resistance T3 missing.
        "chaos-state-add" => Fixture {
            item: "limits/ring-chaos-state.txt",
            targets: &[("p1", MANA, Some(5)), ("s1", CHAOS, Some(3))],
        },
        _ => return None,
    })
}

/// One case of `marks-cases.json`: the modifier behind each alias of its
/// abstract item (the item text is built from them, on the side and in the
/// order the case has them), and its targets. Real affix names, tiers and
/// ranges from the data; the Bloodmark's and the Upgrading Forgemark's
/// measured forms, and the Greater Forgemark's assumed wording.
struct MarksFixture {
    mods: &'static [(&'static str, &'static str)],
    targets: Table,
}

const T_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const T_MANA_FRACTURED: &str =
    "{ Fractured Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const T_LIFE: &str = "{ Prefix Modifier \"Rapturous\" (Tier: 4) — Life }\n+90(85-99) to maximum Life\n";
const T_ACCURACY: &str = "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const T_RARITY: &str = "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found\n";
const T_FIRE: &str =
    "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+23(21-25)% to Fire Resistance\n";
const T_COLD: &str =
    "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
const T_DEXTERITY: &str = "{ Suffix Modifier \"of the Lynx\" (Tier: 7) — Attribute }\n+10(9-12) to Dexterity\n";
/// A crafted suffix no target asked for.
const T_CRAFTED: &str =
    "{ Crafted Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
/// Revealed desecrated modifiers no target asked for, one per side.
const T_WRONG_SUFFIX: &str =
    "{ Desecrated Suffix Modifier \"of Kurgal\" (Tier: 1) }\n10(8-12)% increased Cooldown Recovery Rate\n";
const T_WRONG_PREFIX: &str =
    "{ Desecrated Prefix Modifier \"Amanamu's\" (Tier: 1) — Remnant }\nRemnants you create have 12(8-15)% increased effect\n";
const T_BLOODMARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";
const T_FORGEMARK: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nGreater Forgemark — Unscalable Value\n";
const T_UPGRADING: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nUpgrading Forgemark — Unscalable Value\n";
/// The helmet's of the cases at item levels 34 to 50: what Essence of Hysteria
/// adds to a ring is level 55, and to a helmet level 5.
const T_LOW_ACCURACY: &str = "{ Prefix Modifier \"Focused\" (Tier: 7) — Attack }\n+70(61-84) to Accuracy Rating\n";
const T_LOW_CRAFTED: &str =
    "{ Crafted Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n";

/// Mana T5, Life T4 and Fire Resistance T5, and Skill Speed missing.
const REVEAL_TARGETS: Table = &[
    ("p1", MANA, Some(5)),
    ("p2", LIFE, Some(4)),
    ("s1", FIRE, Some(5)),
    ("s2", SKILL_SPEED, None),
];
/// Mana T5 and Life T4, Accuracy Rating T3 the hardest.
const PREFIX_TARGETS: Table = &[("p1", MANA, Some(5)), ("p2", LIFE, Some(4)), ("p3", ACC, Some(3))];
/// Essence of Hysteria's modifier on a helmet.
const HELMET_ESSENCE_TARGETS: Table = &[("s1", "suffix-to-level-of-all-minion-skills", Some(2))];
/// Essence of Hysteria's modifier on a ring.
const ESSENCE_TARGETS: Table = &[("s1", "suffix-increased-mana-regeneration-rate", Some(2))];

fn marks_fixture(case: &str) -> Option<MarksFixture> {
    Some(match case {
        "mark-wrong-reveal-suffix" | "mark-wrong-reveal-suffix-vial" => MarksFixture {
            mods: &[("p1", T_MANA), ("p2", T_LIFE), ("s1", T_FIRE), ("junk-d1", T_WRONG_SUFFIX)],
            targets: REVEAL_TARGETS,
        },
        "mark-beside-fractured" => MarksFixture {
            mods: &[
                ("p1", T_MANA_FRACTURED),
                ("p2", T_LIFE),
                ("s1", T_FIRE),
                ("junk-d1", T_WRONG_SUFFIX),
            ],
            targets: REVEAL_TARGETS,
        },
        "mark-missed-essence-suffix"
        | "mark-plain-grade-at-item-level-64"
        | "mark-below-item-level-65" => MarksFixture {
            mods: &[("junk-p1", T_ACCURACY), ("junk-c1", T_CRAFTED)],
            targets: ESSENCE_TARGETS,
        },
        "mark-greater-grade-below-item-level-35"
        | "mark-greater-grade-at-item-level-35"
        | "mark-perfect-grade-below-item-level-50"
        | "mark-perfect-grade-at-item-level-50" => MarksFixture {
            mods: &[("junk-p1", T_LOW_ACCURACY), ("junk-c1", T_LOW_CRAFTED)],
            targets: HELMET_ESSENCE_TARGETS,
        },
        "mark-side-without-room" => MarksFixture {
            mods: &[
                ("p1", T_MANA),
                ("p2", T_LIFE),
                ("s1", T_FIRE),
                ("s2", T_COLD),
                ("junk-d1", T_WRONG_SUFFIX),
            ],
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
                ("s2", COLD, Some(5)),
                ("s3", SKILL_SPEED, None),
            ],
        },
        "mark-second-bloodmark" | "mark-forgemark-beside-bloodmark" => MarksFixture {
            mods: &[
                ("p1", T_MANA),
                ("p2", T_LIFE),
                ("mark-s1", T_BLOODMARK),
                ("junk-d1", T_WRONG_SUFFIX),
            ],
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", SKILL_SPEED, None),
            ],
        },
        "mark-prefix-miss-forgemark" => MarksFixture {
            mods: &[("p1", T_MANA), ("junk-d1", T_WRONG_PREFIX), ("s1", T_FIRE)],
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LOW_LIFE_ATTACK, Some(1)),
                ("s1", FIRE, Some(5)),
            ],
        },
        "mark-forge-last" => MarksFixture {
            mods: &[("p1", T_MANA), ("mark-s1", T_BLOODMARK)],
            targets: PREFIX_TARGETS,
        },
        "mark-held-switch-off" => MarksFixture {
            mods: &[("p1", T_MANA), ("p2", T_LIFE), ("mark-s1", T_BLOODMARK)],
            targets: PREFIX_TARGETS,
        },
        "mark-held-forgemarks" => MarksFixture {
            mods: &[("p1", T_MANA), ("mark-p1", T_FORGEMARK), ("mark-s1", T_UPGRADING)],
            targets: &[("p1", MANA, Some(5)), ("s1", FIRE, Some(5))],
        },
        "mark-loss-one-in-four" | "mark-loss-one-in-six" => MarksFixture {
            mods: &[
                ("junk-p1", T_LIFE),
                ("junk-p2", T_ACCURACY),
                ("junk-p3", T_RARITY),
                ("mark-s1", T_BLOODMARK),
                ("junk-s1", T_COLD),
                ("junk-s2", T_DEXTERITY),
            ],
            targets: &[("p1", MANA, Some(5))],
        },
        "mark-waits-for-the-same-side-exalt" => MarksFixture {
            mods: &[("p1", T_MANA), ("p2", T_LIFE), ("junk-d1", T_WRONG_SUFFIX)],
            targets: &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("s1", FIRE, Some(5)),
            ],
        },
        _ => return None,
    })
}

/// Modifiers of `last-resort-cases.json`. Its levels matter by order alone
/// (which one a whittle takes), so each tier here keeps the case's lowest
/// the lowest: the Fire Resistance target's 12, but where the junk prefix's
/// is (Increased Rarity's 10).
const T_EVASION: &str = "{ Prefix Modifier \"Blurred\" (Tier: 5) — Evasion }\n+90(80-107) to Evasion Rating\n";
const T_EVASION_FRACTURED: &str =
    "{ Fractured Prefix Modifier \"Blurred\" (Tier: 5) — Evasion }\n+90(80-107) to Evasion Rating\n";
const T_LOW_LIFE: &str = "{ Prefix Modifier \"Stalwart\" (Tier: 5) — Life }\n+75(70-84) to maximum Life\n";
const T_LOW_FIRE: &str =
    "{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }\n+13(11-15)% to Fire Resistance\n";
const T_HIGH_DEXTERITY: &str = "{ Suffix Modifier \"of the Fox\" (Tier: 6) — Attribute }\n+14(13-16) to Dexterity\n";
const T_PERFECT: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nPerfect Forgemark — Unscalable Value\n";
const T_BARE: &str = "{ Prefix Modifier \"\" (Tier: 1) }\nForgemark — Unscalable Value\n";

/// Mana T5, Life T4 and Fire Resistance T7 on the item, and Accuracy Rating
/// T3 missing, which every grade's pool holds.
const LAST_RESORT_TARGETS: Table = &[
    ("p1", MANA, Some(5)),
    ("p2", LIFE, Some(4)),
    ("p3", ACC, Some(3)),
    ("s1", FIRE, Some(7)),
];
/// The same with Increased Rarity T1 missing, modifier level 47: a Greater
/// Forgemark's pool holds it and a Perfect one's does not.
const RARITY_TARGETS: Table = &[
    ("p1", MANA, Some(5)),
    ("p2", LIFE, Some(4)),
    ("p3", RARITY, Some(1)),
    ("s1", FIRE, Some(7)),
];

/// The Bloodforged cases' items: a ring's one Bloodforged target, and the
/// amulets', by the vials that give each.
const RESERVATION: &str = "bloodforged-suffix-increased-reservation-efficiency-of-skills";
const BLOOD_GROUND: &str =
    "bloodforged-suffix-skills-which-can-be-boosted-by-elemental-ground-surfaces-can";
const DARKNESS: &str = "bloodforged-suffix-gain-darkness-on-hit-with-chaos-skills";
const WARCRY_LEVEL: &str = "bloodforged-suffix-to-level-of-all-warcry-skill-gems";
const IMPALE: &str = "bloodforged-suffix-surpassing-chance-to-extract-an-additional-impale";
const T_AMULET_MANA: &str =
    "{ Prefix Modifier \"Gentian\" (Tier: 6) — Mana }\n+95(90-104) to maximum Mana\n";
const T_AMULET_FIRE: &str =
    "{ Suffix Modifier \"of the Furnace\" (Tier: 4) — Elemental, Fire, Resistance }\n+27(26-30)% to Fire Resistance\n";
const T_AMULET_COLD: &str =
    "{ Suffix Modifier \"of the Narwhal\" (Tier: 6) — Elemental, Cold, Resistance }\n+17(16-20)% to Cold Resistance\n";
const T_MELEE_LEVEL: &str =
    "{ Suffix Modifier \"of Dueling\" (Tier: 2) — Attack, Gem }\n+2 to Level of all Melee Skills\n";
const T_SPELL_LEVEL: &str =
    "{ Suffix Modifier \"of the Enchanter\" (Tier: 2) — Caster, Gem }\n+2 to Level of all Spell Skills\n";
const T_TRAP_ACCURACY: &str =
    "{ Prefix Modifier \"Consistent\" (Tier: 6) — Attack }\n+150(124-167) to Accuracy Rating\n";
const T_TRAP_DEXTERITY: &str =
    "{ Suffix Modifier \"of the Falcon\" (Tier: 5) — Attribute }\n+18(17-20) to Dexterity\n";
const T_TRAP_INTELLIGENCE: &str =
    "{ Suffix Modifier \"of the Augur\" (Tier: 5) — Attribute }\n+18(17-20) to Intelligence\n";
/// The one prefix of any class that shares a family with a Bloodforged
/// modifier. It is a desecrated one; its header leaves the word out, as the
/// case's junk is not.
const T_IMPALE: &str =
    "{ Prefix Modifier \"Amanamu's\" (Tier: 1) — Physical, Attack }\n40(30-50)% Surpassing chance to extract an additional Impale\n";

/// Mana T5 and Fire Resistance T5 on the ring, and the Bloodforged target.
const RING_BLOODFORGED: Table = &[
    ("p1", MANA, Some(5)),
    ("s1", FIRE, Some(5)),
    ("b1", RESERVATION, None),
];

/// The amulets' target only a Rithva Bloodmark gives, its family that of the
/// level of all Melee and of all Spell Skills.
const AMULET_WARCRY: Table = &[
    ("p1", MANA, Some(6)),
    ("s1", FIRE, Some(4)),
    ("b1", WARCRY_LEVEL, None),
];

/// The base and class of a case's item. A ring but for the helmet of the
/// cases that need a crafted modifier of a low level, for the amulets' vials,
/// and for the family cases: no modifier of a ring shares a family with one
/// of its Bloodforged ones, so the abstract ring stands on a class that has
/// the pair, the amulets' `+# to Level of all Warcry Skill Gems` (Rithva's
/// alone, as a ring's vial is), and for a prefix of the family the traps.
fn head(case: &str) -> &'static str {
    match case {
        "mark-greater-grade-below-item-level-35"
        | "mark-greater-grade-at-item-level-35"
        | "mark-perfect-grade-below-item-level-50"
        | "mark-perfect-grade-at-item-level-50" => {
            "Item Class: Helmets\nRarity: Rare\nDoom Loop\nBrimmed Helm\n--------\n"
        }
        "bloodforged-target-family-not-markable" => {
            "Item Class: Traps\nRarity: Rare\nDoom Loop\nAmphora Trap\n--------\n"
        }
        "bloodforged-target-preferred-vial"
        | "bloodforged-target-other-vial"
        | "bloodforged-target-one-vial-blocked"
        | "bloodforged-target-family-suffix-first"
        | "bloodforged-target-two-suffixes-of-its-family"
        | "bloodforged-target-family-of-another-target"
        | "bloodforged-target-bloodmark-beside-its-family" => {
            "Item Class: Amulets\nRarity: Rare\nDoom Loop\nJade Amulet\n--------\n"
        }
        _ => "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\n",
    }
}

/// The cases whose Bloodforged target cannot be chosen at all (the spec's
/// "When it can be chosen"), with what the refusal names: the model, which
/// has no picker, finds no route instead.
const NOT_CHOSEN: [(&str, &str); 2] = [
    ("bloodforged-target-below-item-level-65", "item level 65"),
    ("bloodforged-target-family-of-another-target", "family"),
];

/// The case whose desecrated target's lord the table has to leave out.
const LORDLESS: &str = "last-resort-target-not-in-pool";

/// One case of `last-resort-cases.json`, and the currencies blocked beside
/// the case's own.
fn last_resort_fixture(case: &str) -> Option<(MarksFixture, &'static [&'static str])> {
    const FULL: &[(&str, &str)] = &[
        ("p1", T_MANA),
        ("junk-p1", T_EVASION),
        ("p2", T_LIFE),
        ("s1", T_LOW_FIRE),
    ];
    const WHITTLED: &[(&str, &str)] = &[
        ("p1", T_MANA),
        ("junk-p1", T_RARITY),
        ("p2", T_LIFE),
        ("s1", T_LOW_FIRE),
    ];
    let of = |mods, targets| (MarksFixture { mods, targets }, &[][..]);
    Some(match case {
        "last-resort-removal-could-take-target"
        | "last-resort-erasure-whittle-first"
        | "last-resort-removals-blocked"
        | "last-resort-switch-off" => of(FULL, LAST_RESORT_TARGETS),
        "last-resort-certain-removal-first" | "last-resort-switch-off-no-offer" => {
            of(WHITTLED, LAST_RESORT_TARGETS)
        }
        "last-resort-free-slot-add-first" => of(FULL, LAST_RESORT_TARGETS),
        "last-resort-blocked-side-with-a-free-slot" => of(FULL, LAST_RESORT_TARGETS),
        "last-resort-no-target-missing" => of(FULL, LAST_RESORT_TARGETS),
        "last-resort-beside-fractured" => of(
            &[
                ("p1", T_MANA_FRACTURED),
                ("junk-p1", T_EVASION),
                ("p2", T_LIFE),
                ("s1", T_LOW_FIRE),
            ],
            LAST_RESORT_TARGETS,
        ),
        // The case's desecrated target names no lord, and every desecrated
        // ring prefix does: with its lord's omen blocked it reads the same.
        LORDLESS => (
            MarksFixture {
                mods: FULL,
                targets: &[
                    ("p1", MANA, Some(5)),
                    ("p2", LIFE, Some(4)),
                    ("p3", LOW_LIFE_ATTACK, Some(1)),
                    ("s1", FIRE, Some(7)),
                ],
            },
            &["omen-of-the-sovereign"],
        ),
        // No ring prefix's best tier is below modifier level 35, so none is
        // held by the plain grade alone, which item level 82 leaves out. A
        // target the Greater grade alone would hold, with that grade
        // blocked, is the same thing to the rule: no grade that fits holds
        // it.
        "last-resort-no-fitting-grade-holds-the-target" => (
            MarksFixture {
                mods: FULL,
                targets: RARITY_TARGETS,
            },
            &["auric-gold"],
        ),
        "last-resort-highest-grade-that-holds-the-target" => of(FULL, RARITY_TARGETS),
        "last-resort-family-first" => of(
            &[
                ("p1", T_MANA),
                ("junk-p1", T_EVASION),
                ("junk-p2", T_LOW_LIFE),
                ("s1", T_LOW_FIRE),
            ],
            LAST_RESORT_TARGETS,
        ),
        "last-resort-forge-miss-fails" => of(
            &[
                ("p1", T_MANA),
                ("mark-p1", T_PERFECT),
                ("p2", T_LIFE),
                ("s1", T_LOW_FIRE),
            ],
            LAST_RESORT_TARGETS,
        ),
        "last-resort-bare-forgemark-at-item-level-64"
        | "last-resort-bare-forgemark-above-item-level-64" => of(
            &[
                ("p1", T_MANA),
                ("mark-p1", T_BARE),
                ("p2", T_LIFE),
                ("s1", T_LOW_FIRE),
            ],
            LAST_RESORT_TARGETS,
        ),
        "last-resort-after-a-missed-forge" => of(
            &[
                ("p1", T_MANA),
                ("forged-p1", T_EVASION_FRACTURED),
                ("p2", T_LIFE),
                ("s1", T_LOW_FIRE),
            ],
            LAST_RESORT_TARGETS,
        ),
        "last-resort-two-marks-one-forge" => of(
            &[
                ("p1", T_MANA),
                ("p2", T_LIFE),
                ("junk-p1", T_EVASION),
                ("s1", T_LOW_FIRE),
                ("s2", T_COLD),
                ("junk-s1", T_HIGH_DEXTERITY),
            ],
            &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(7)),
                ("s2", COLD, Some(5)),
                ("s3", LIGHTNING, Some(3)),
            ],
        ),
        "bloodforged-target-mark-and-forge"
        | "bloodforged-target-below-item-level-65"
        | "bloodforged-target-last-resort-off" => of(
            &[("p1", T_MANA), ("s1", T_FIRE), ("junk-s1", T_COLD)],
            RING_BLOODFORGED,
        ),
        "bloodforged-target-fills-a-suffix-to-mark" => {
            of(&[("p1", T_MANA), ("s1", T_FIRE)], RING_BLOODFORGED)
        }
        "bloodforged-target-marked-last" => of(
            &[("p1", T_MANA), ("p2", T_LIFE), ("junk-s1", T_COLD)],
            &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("b1", RESERVATION, None),
            ],
        ),
        "bloodforged-target-no-suffix-to-mark" => of(
            &[("p1", T_MANA), ("s1", T_FIRE), ("s2", T_COLD), ("mark-s1", T_UPGRADING)],
            &[
                ("p1", MANA, Some(5)),
                ("s1", FIRE, Some(5)),
                ("s2", COLD, Some(5)),
                ("b1", RESERVATION, None),
            ],
        ),
        "bloodforged-target-beside-an-awaited-one" => of(
            &[
                ("p1", T_MANA),
                ("junk-p1", T_EVASION),
                ("p2", T_LIFE),
                ("s1", T_LOW_FIRE),
                ("junk-s1", T_COLD),
            ],
            &[
                ("p1", MANA, Some(5)),
                ("p2", LIFE, Some(4)),
                ("p3", ACC, Some(3)),
                ("s1", FIRE, Some(7)),
                ("b1", RESERVATION, None),
            ],
        ),
        "bloodforged-target-preferred-vial" | "bloodforged-target-other-vial" => of(
            &[("p1", T_AMULET_MANA), ("s1", T_AMULET_FIRE), ("junk-s1", T_AMULET_COLD)],
            &[("p1", MANA, Some(6)), ("s1", FIRE, Some(4)), ("b1", BLOOD_GROUND, None)],
        ),
        "bloodforged-target-one-vial-blocked" => of(
            &[("p1", T_AMULET_MANA), ("s1", T_AMULET_FIRE), ("junk-s1", T_AMULET_COLD)],
            &[("p1", MANA, Some(6)), ("s1", FIRE, Some(4)), ("b1", DARKNESS, None)],
        ),
        "bloodforged-target-family-suffix-first" => of(
            &[
                ("p1", T_AMULET_MANA),
                ("s1", T_AMULET_FIRE),
                ("junk-s1", T_AMULET_COLD),
                ("junk-s2", T_MELEE_LEVEL),
            ],
            AMULET_WARCRY,
        ),
        "bloodforged-target-two-suffixes-of-its-family" => of(
            &[
                ("p1", T_AMULET_MANA),
                ("s1", T_AMULET_FIRE),
                ("junk-s1", T_SPELL_LEVEL),
                ("junk-s2", T_MELEE_LEVEL),
            ],
            AMULET_WARCRY,
        ),
        "bloodforged-target-bloodmark-beside-its-family" => of(
            &[
                ("p1", T_AMULET_MANA),
                ("s1", T_AMULET_FIRE),
                ("mark-s", T_BLOODMARK),
                ("junk-s2", T_MELEE_LEVEL),
            ],
            AMULET_WARCRY,
        ),
        "bloodforged-target-family-of-another-target" => of(
            &[("p1", T_AMULET_MANA), ("s1", T_MELEE_LEVEL), ("junk-s1", T_AMULET_COLD)],
            &[
                ("p1", MANA, Some(6)),
                ("s1", "suffix-to-level-of-all-melee-skills", Some(2)),
                ("b1", WARCRY_LEVEL, None),
            ],
        ),
        "bloodforged-target-family-not-markable" => of(
            &[
                ("p1", T_TRAP_ACCURACY),
                ("junk-p1", T_IMPALE),
                ("s1", T_TRAP_DEXTERITY),
                ("junk-s1", T_TRAP_INTELLIGENCE),
            ],
            &[
                ("p1", ACC, Some(6)),
                ("s1", "suffix-to-dexterity", Some(5)),
                ("b1", IMPALE, None),
            ],
        ),
        _ => return None,
    })
}

/// The case's item: a rare of its [`head`] at its item level, with the
/// fixture's modifier for each alias.
fn marks_item(case: &Value, fx: &MarksFixture, out: &mut Vec<String>) -> ch_engine::ch_item::Item {
    let id = text(&case["id"]);
    let mut lines = String::new();
    for key in ["prefixes", "suffixes"] {
        for m in case[key].as_array().unwrap() {
            let alias = text(&m["alias"]);
            match fx.mods.iter().find(|(a, _)| *a == alias) {
                Some((_, line)) => lines.push_str(line),
                None => out.push(format!("{id}: the table has no modifier `{alias}`")),
            }
        }
    }
    let it = parse(&format!(
        "{}Item Level: {}\n--------\n{lines}",
        head(id),
        case["item_level"]
    ));
    // The flags the case gives each modifier are the text's.
    let written = case["prefixes"].as_array().unwrap().iter().chain(case["suffixes"].as_array().unwrap());
    let flag = |m: &Value, key: &str| m[key].as_bool().unwrap_or(false);
    let wanted: Vec<_> = written
        .map(|m| (flag(m, "desecrated"), flag(m, "crafted"), m["mark"].as_str(), m["grade"].as_str()))
        .collect();
    let mark = |m: &ch_engine::ch_item::Modifier| match (&m.bloodmark, m.forgemark) {
        (Some(_), _) => Some("bloodmark"),
        (None, Some(_)) => Some("forgemark"),
        (None, None) => None,
    };
    let grade = |f: Forgemark| match f {
        Forgemark::Plain => "plain",
        Forgemark::Greater => "greater",
        Forgemark::Perfect => "perfect",
        Forgemark::Upgrading => "upgrading",
    };
    let got: Vec<_> = it
        .modifiers
        .iter()
        .map(|m| (m.desecrated, m.crafted, mark(m), m.forgemark.map(grade)))
        .collect();
    if got != wanted {
        out.push(format!(
            "{id}: (desecrated, crafted, mark, grade) is {got:?} on the item, {wanted:?} in the case"
        ));
    }
    it
}

fn cases() -> Vec<Value> {
    read_cases("slots/cases.json")
}

fn read_cases(rel: &str) -> Vec<Value> {
    let path = items_path(rel);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    file["cases"].as_array().expect("`cases` is a list").clone()
}

fn text(v: &Value) -> &str {
    v.as_str()
        .unwrap_or_else(|| panic!("expected a string, got {v}"))
}

/// A step as the case file writes it: goal, side or `null`, currency as
/// written, omens resolved, and for a removal whether it is certain.
fn written(step: &StepView) -> String {
    let action = step.action.as_ref();
    let side = step.side.map_or("null", Side::name);
    let currency = action.map_or("", |a| a.currency.as_str());
    let omens = action.map(|a| a.omens.join(", ")).unwrap_or_default();
    format!("{} {side} {currency} [{omens}]", step.goal)
}

fn expected(step: &Value) -> String {
    let side = step["side"].as_str().unwrap_or("null");
    let omens: Vec<&str> = step["omens"]
        .as_array()
        .expect("`omens` is a list")
        .iter()
        .map(text)
        .collect();
    format!(
        "{} {side} {} [{}]",
        text(&step["goal"]),
        text(&step["currency"]),
        omens.join(", ")
    )
}

/// Whether the step's odds say it is certain (100%).
fn certain(step: &StepView) -> bool {
    step.odds.as_ref().and_then(Odds::percent) == Some(100.0)
}

fn kind(rejection: &Rejection) -> String {
    serde_json::to_value(rejection).unwrap()["kind"]
        .as_str()
        .unwrap()
        .to_string()
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> Result<&'a Route, String> {
    if let Some(r) = plan.rejected.iter().find(|r| r.blueprint == blueprint) {
        return Err(format!("rejected `{}`: {}", kind(&r.reason), r.reason));
    }
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .ok_or_else(|| "neither routed nor rejected".to_string())
}

/// Every difference between one blueprint's route on the item and what
/// the case expects of it.
fn compare(case: &str, blueprint: &str, plan: &Plan, expect: &Value, out: &mut Vec<String>) {
    let at = format!("{case} / {blueprint}");
    if let Some(rejected) = expect.get("rejected") {
        let want = text(&rejected["kind"]);
        match plan.rejected.iter().find(|r| r.blueprint == blueprint) {
            Some(r) if kind(&r.reason) == want => {}
            Some(r) => out.push(format!(
                "{at}: rejected `{}` ({}), the case says `{want}`",
                kind(&r.reason),
                r.reason
            )),
            None => out.push(format!("{at}: not rejected, the case says `{want}`")),
        }
        return;
    }
    let route = match route(plan, blueprint) {
        Ok(r) => r,
        Err(why) => {
            out.push(format!("{at}: {why}, the case expects a route"));
            return;
        }
    };
    let want: Vec<&Value> = expect["steps"]
        .as_array()
        .expect("`steps` is a list")
        .iter()
        .collect();
    let complete = expect["complete"].as_bool().unwrap_or(false);
    let got: Vec<String> = route.steps.iter().map(written).collect();
    let wanted: Vec<String> = want.iter().map(|s| expected(s)).collect();
    let compared = if complete {
        got.len()
    } else {
        wanted.len().min(got.len())
    };
    if got[..compared] != wanted[..] {
        out.push(format!(
            "{at}: the route is\n    {}\n  the case says ({})\n    {}",
            got.join("\n    "),
            if complete { "complete" } else { "first steps" },
            wanted.join("\n    ")
        ));
        return;
    }
    for (i, (step, w)) in route.steps.iter().zip(&want).enumerate() {
        let loss = |(marks, of): (u64, u64)| format!("{marks} of {of}");
        let got = step.mark_loss.as_ref().map(|l| loss((l.marks.len() as u64, l.of as u64)));
        let said = w.get("mark_loss").map(|l| loss((l["marks"].as_u64().unwrap(), l["of"].as_u64().unwrap())));
        if got != said {
            out.push(format!(
                "{at}: step {} ({}) may take marks {got:?}, the case says {said:?}",
                i + 1,
                step.id
            ));
        }
        if let Some(c) = w.get("certain").and_then(Value::as_bool) {
            if certain(step) != c {
                out.push(format!(
                    "{at}: step {} ({}) has odds {:?}, the case says certain = {c}",
                    i + 1,
                    step.id,
                    step.odds
                ));
            }
        }
    }
}

/// The listed baseline: what the listed `fill-desecrate-exalt` offers
/// first, or its rejection.
fn compare_listed(case: &str, plan: &Plan, expect: &Value, out: &mut Vec<String>) {
    let at = format!("{case} / fill-desecrate-exalt (listed)");
    if let Some(rejected) = expect.get("rejected") {
        let want = text(&rejected["kind"]);
        match plan
            .rejected
            .iter()
            .find(|r| r.blueprint == "fill-desecrate-exalt")
        {
            Some(r) if kind(&r.reason) == want => {}
            Some(r) => out.push(format!(
                "{at}: rejected `{}`, the case says `{want}`",
                kind(&r.reason)
            )),
            None => out.push(format!("{at}: not rejected, the case says `{want}`")),
        }
        return;
    }
    match route(plan, "fill-desecrate-exalt") {
        Ok(r) => {
            let first = &r.steps[0];
            let action = first.action.as_ref().expect("an action");
            let omens: Vec<&str> = expect["omens"]
                .as_array()
                .unwrap()
                .iter()
                .map(text)
                .collect();
            if first.id != text(&expect["step"])
                || action.currency != text(&expect["currency"])
                || action.omens != omens
            {
                out.push(format!(
                    "{at}: first step `{}` with {} {:?}, the case says {expect}",
                    first.id, action.currency, action.omens
                ));
            }
        }
        Err(why) => out.push(format!("{at}: {why}")),
    }
}

/// The case's targets in its order, through the table; a table that does
/// not name an alias, or names it on the wrong side or pool, is reported.
fn targets_of(
    case: &Value,
    table: Table,
    plan_targets: Option<&Plan>,
    out: &mut Vec<String>,
) -> Vec<Target> {
    let id = text(&case["id"]);
    let mut list = Vec::new();
    for (i, t) in case["targets"].as_array().unwrap().iter().enumerate() {
        let alias = text(&t["alias"]);
        let Some(&(_, mod_id, floor)) = table.iter().find(|(a, _, _)| *a == alias) else {
            out.push(format!("{id}: the table has no target `{alias}`"));
            continue;
        };
        list.push(Target::new(mod_id, floor));
        if let Some(plan) = plan_targets {
            let info = &plan.targets[i];
            let side = if text(&t["side"]) == "prefix" {
                "Prefix"
            } else {
                "Suffix"
            };
            let pool = match text(&t["pool"]) {
                "desecrated" => Some(Section::Desecrated),
                "bloodforged" => None,
                "essence" => Some(Section::Essence),
                _ => Some(Section::Normal),
            };
            if format!("{:?}", info.side) != side || info.section != pool {
                out.push(format!(
                    "{id}: `{alias}` ({mod_id}) is a {:?} {:?} modifier, the case says {} {}",
                    info.section,
                    info.side,
                    text(&t["side"]),
                    text(&t["pool"])
                ));
            }
        }
    }
    list
}

/// Each desecrated-pool target's `lord` is the one every tier of its real
/// modifier names on the item's variant (`Ulaman's`, `of Ulaman`), and a
/// target with no lord names none (or several); read here from the data,
/// apart from the engine, for the `lord-omen` rule.
fn lords(case: &Value, table: Table, it: &ch_engine::ch_item::Item, out: &mut Vec<String>) {
    let id = text(&case["id"]);
    let (data, variant) = ch_engine::ch_data::variant_of(it).expect("a known class and variant");
    for t in case["targets"].as_array().unwrap() {
        let alias = text(&t["alias"]);
        let Some(&(_, mod_id, _)) = table.iter().find(|(a, _, _)| *a == alias) else {
            continue;
        };
        let names: Vec<String> = data
            .mod_tiers(mod_id, variant)
            .unwrap_or_default()
            .iter()
            .filter_map(|tier| {
                let last = tier.name.split_whitespace().last()?;
                Some(last.trim_end_matches("'s").to_lowercase())
            })
            .collect();
        let one = match names.as_slice() {
            [first, rest @ ..] if rest.iter().all(|n| n == first) => Some(first.as_str()),
            _ => None,
        }
        .filter(|n| ["ulaman", "amanamu", "kurgal"].contains(n));
        let said = t.get("lord").and_then(Value::as_str);
        let want = if text(&t["pool"]) == "desecrated" {
            one
        } else {
            None
        };
        if said != want {
            out.push(format!(
                "{id}: `{alias}` ({mod_id}) has lord {said:?} in the case, its tiers name {want:?}"
            ));
        }
    }
}

/// The item text matches the case's abstract item: rarity, and per side
/// the number of modifiers and which are fractured, in order.
fn item_shape(case: &Value, it: &ch_engine::ch_item::Item, out: &mut Vec<String>) {
    use ch_engine::ch_item::ModKind;
    let id = text(&case["id"]);
    let rarity = format!("{:?}", it.rarity).to_lowercase();
    if rarity != text(&case["rarity"]) {
        out.push(format!(
            "{id}: the item is {rarity}, the case says {}",
            text(&case["rarity"])
        ));
    }
    if format!("{:?}", it.class)
        .to_lowercase()
        .replace(['_', ' '], "")
        != text(&case["class"]).to_lowercase().replace(['_', ' '], "")
    {
        out.push(format!(
            "{id}: the item is {:?}, the case says {}",
            it.class,
            text(&case["class"])
        ));
    }
    for (key, kind) in [("prefixes", ModKind::Prefix), ("suffixes", ModKind::Suffix)] {
        let on_item: Vec<bool> = it
            .modifiers
            .iter()
            .filter(|m| m.kind == kind)
            .map(|m| m.fractured)
            .collect();
        let in_case: Vec<bool> = case[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["fractured"].as_bool().unwrap())
            .collect();
        if on_item != in_case {
            out.push(format!(
                "{id}: {key} fractured {on_item:?} on the item, {in_case:?} in the case"
            ));
        }
    }
}

#[test]
fn every_case_projects_as_the_model_records() {
    let v2 = shipped();
    let listed: Engine = engine(&[LISTED]);
    let mut out: Vec<String> = Vec::new();
    let all = cases();
    assert!(!all.is_empty(), "the case file has no case");

    for case in &all {
        let id = text(&case["id"]);
        let Some(fx) = fixture(id) else {
            out.push(format!(
                "{id}: no item text or targets in this file's table"
            ));
            continue;
        };
        let it = item(fx.item);
        item_shape(case, &it, &mut out);
        lords(case, fx.targets, &it, &mut out);
        let list = targets_of(case, fx.targets, None, &mut out);
        let blocked: Vec<String> = case["blocked"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| text(b).to_string())
            .collect();

        let plan = match v2.plan(&it, &list, &blocked) {
            Ok(p) => p,
            Err(e) => {
                out.push(format!("{id}: the engine refuses the item: {e}"));
                continue;
            }
        };
        // The table's ids are on the side and in the pool the case says.
        let mut sides = Vec::new();
        targets_of(case, fx.targets, Some(&plan), &mut sides);
        out.extend(sides);

        let expect = case["expect"].as_object().expect("`expect` is a table");
        for bp in V2 {
            match expect.get(bp) {
                Some(e) => compare(id, bp, &plan, e, &mut out),
                None => out.push(format!("{id}: the case has no expectation for {bp}")),
            }
        }
        if let Some(e) = case.get("listed") {
            let plan = listed.plan(&it, &list, &blocked).unwrap();
            compare_listed(id, &plan, e, &mut out);
        }
    }
    assert!(
        out.is_empty(),
        "{} difference(s) between the engine and {}:\n{}",
        out.len(),
        crate_dir().join("tests/items/slots/cases.json").display(),
        out.join("\n")
    );
}

/// `catalysing-cases.json` (the spec's "Catalysing Exaltation in state
/// order"): each case on the item and floors of the case of `cases.json` it
/// names, with the craft's switch as it has it, for the six blueprints with a
/// side slam; and the catalyst counts and the choice between the four plans.
/// Every slam with the omen carries its catalyst, and no other step does.
#[test]
fn catalysing_cases_match_the_model() {
    let engine = shipped();
    let mut out: Vec<String> = Vec::new();
    let path = items_path("slots/catalysing-cases.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let grade = |v: &Value| -> Option<ExaltGrade> {
        (!v.is_null()).then(|| serde_json::from_value(v.clone()).unwrap())
    };
    let mut slams = 0;
    for case in file["cases"].as_array().expect("`cases` is a list") {
        let id = text(&case["id"]);
        let fx = fixture(text(&case["item"])).expect("the item of a case of cases.json");
        let it = item(fx.item);
        item_shape(case, &it, &mut out);
        let level = it.item_level.as_ref().map(|l| u64::from(l.value));
        assert_eq!(level, case["item_level"].as_u64(), "{id}: item level");
        let list = targets_of(case, fx.targets, None, &mut out);
        let blocked: Vec<String> = case["blocked"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| text(b).to_string())
            .collect();
        let switches = Switches {
            catalysing: grade(&case["catalysing"]),
            ..Switches::default()
        };
        let plan = engine
            .plan_with(&it, &list, &blocked, switches)
            .unwrap_or_else(|e| panic!("{id}: the engine refuses the item: {e}"));
        targets_of(case, fx.targets, Some(&plan), &mut out);
        for (bp, e) in case["expect"].as_object().expect("`expect` is a table") {
            compare(id, bp, &plan, e, &mut out);
            let (Some(want), Ok(route)) = (e["steps"].as_array(), route(&plan, bp)) else {
                continue;
            };
            for (step, w) in route.steps.iter().zip(want) {
                let used = step.action.as_ref().and_then(|a| a.catalyst.as_ref());
                let got = used.map(|c| (c.id, c.count));
                let said = w.get("catalyst").map(|c| (text(c), w["catalysts"].as_f64().unwrap()));
                if got != said {
                    out.push(format!(
                        "{id} / {bp}: {} uses {got:?}, the case says {said:?}",
                        step.id
                    ));
                }
                slams += usize::from(got.is_some());
            }
        }
    }
    for c in file["counts"].as_array().expect("`counts` is a list") {
        let level = c["item_level"].as_u64().unwrap() as u32;
        let (count, counted) = catalyst_count(level);
        let said = (c["count"].as_f64().unwrap(), c["counted_level"].as_u64().unwrap() as u32);
        if (count, counted) != said {
            out.push(format!("level {level}: {count} of {counted}, the case says {said:?}"));
        }
    }
    for c in file["choices"].as_array().expect("`choices` is a list") {
        let grades: Vec<(ExaltGrade, Option<f64>)> = c["grades"]
            .as_object()
            .expect("`grades` is a table")
            .iter()
            .map(|(g, cost)| (grade(&Value::from(g.as_str())).unwrap(), cost.as_f64()))
            .collect();
        let got = cheapest(c["off"].as_f64(), &grades);
        if got != grade(&c["expect"]) {
            out.push(format!("{}: {got:?}, the case says {}", c["id"], c["expect"]));
        }
    }
    assert!(slams > 0, "no case has a Catalysing slam");
    assert!(out.is_empty(), "{} difference(s):\n{}", out.len(), out.join("\n"));
}

/// `marks-cases.json` ("Marks as recovery"): each case on its item, with the
/// craft's marks switch as the case has it, for the four and `chaos-reroll`.
/// Every step that may take a mark, and no other, carries the chance.
#[test]
fn marks_cases_match_the_model_file() {
    let engine = shipped();
    let mut out: Vec<String> = Vec::new();
    let all = read_cases("slots/marks-cases.json");
    assert!(all.len() >= 12, "{} cases", all.len());
    let mut steps = 0;
    for case in &all {
        let id = text(&case["id"]);
        let Some(fx) = marks_fixture(id) else {
            out.push(format!("{id}: no modifiers or targets in this file's table"));
            continue;
        };
        let it = marks_item(case, &fx, &mut out);
        lords(case, fx.targets, &it, &mut out);
        let list = targets_of(case, fx.targets, None, &mut out);
        let blocked: Vec<String> = case["blocked"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| text(b).to_string())
            .collect();
        let marks = case.get("marks").and_then(Value::as_bool).unwrap_or(false);
        let plan = match engine.plan_with_marks(&it, &list, &blocked, marks) {
            Ok(p) => p,
            Err(e) => {
                out.push(format!("{id}: the engine refuses the item: {e}"));
                continue;
            }
        };
        targets_of(case, fx.targets, Some(&plan), &mut out);
        let expect = case["expect"].as_object().expect("`expect` is a table");
        for bp in V2.into_iter().chain(["chaos-reroll"]) {
            match expect.get(bp) {
                Some(e) => {
                    compare(id, bp, &plan, e, &mut out);
                    steps += e["steps"].as_array().map_or(0, Vec::len);
                }
                None => out.push(format!("{id}: the case has no expectation for {bp}")),
            }
        }
    }
    assert!(steps > 0, "no case expects a step");
    assert!(
        out.is_empty(),
        "{} difference(s) between the engine and marks-cases.json:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// What a last-resort step is recorded by, or a step the engine offers: the
/// lines it marks and the targets it awaits, from the aliases of `w`.
fn compare_awaits(
    at: &str,
    step: &StepView,
    w: &Value,
    fx: &MarksFixture,
    it: &ch_engine::ch_item::Item,
    out: &mut Vec<String>,
) {
    let named = |alias: &Value| {
        let found = fx.targets.iter().find(|(a, _, _)| *a == text(alias));
        found.unwrap_or_else(|| panic!("{at}: no target {alias}")).1.to_string()
    };
    let awaits: Vec<String> = w
        .get("awaits")
        .and_then(Value::as_array)
        .map(|list| list.iter().map(named).collect())
        .unwrap_or_default();
    if step.awaits != awaits {
        out.push(format!("{at}: awaits {:?}, the case says {awaits:?}", step.awaits));
    }
    let marked = w.get("marked").map(|alias| {
        // A modifier an earlier step added has no lines to show yet.
        if text(alias) == "filler" {
            return Vec::new();
        }
        let line = fx.mods.iter().find(|(a, _)| *a == text(alias));
        let line = line.unwrap_or_else(|| panic!("{at}: no modifier {alias}")).1;
        let alone = parse(&format!("{}{line}", head("")));
        let lines = |m: &ch_engine::ch_item::Modifier| -> Vec<String> {
            m.lines.iter().map(|l| l.text.clone()).collect()
        };
        let wanted = lines(&alone.modifiers[0]);
        assert!(it.modifiers.iter().any(|m| lines(m) == wanted), "{at}: not on the item");
        wanted
    });
    let got = step.last_resort.as_ref().map(|m| m.lines.clone());
    if got != marked {
        out.push(format!("{at}: marks {got:?}, the case says {marked:?}"));
    }
}

/// The parity contract of the spec's "The last-resort mark" with the slot
/// model: every blueprint's route on every case, what each last-resort and
/// forge step awaits, and the offer. The `bloodforged-` cases are the spec's
/// "A Bloodforged target".
#[test]
fn last_resort_cases_match_the_engine() {
    let engine = shipped();
    let mut out: Vec<String> = Vec::new();
    let all = read_cases("slots/last-resort-cases.json");
    let bloodforged = all.iter().filter(|c| text(&c["id"]).starts_with("bloodforged-")).count();
    assert_eq!((all.len(), bloodforged), (34, 15));
    let (mut steps, mut offers, mut none) = (0, 0, 0);
    for case in &all {
        let id = text(&case["id"]);
        let Some((fx, beside)) = last_resort_fixture(id) else {
            out.push(format!("{id}: no modifiers or targets in this file's table"));
            continue;
        };
        let it = marks_item(case, &fx, &mut out);
        if id != LORDLESS {
            lords(case, fx.targets, &it, &mut out);
        }
        let list = targets_of(case, fx.targets, None, &mut out);
        let blocked: Vec<String> = case["blocked"]
            .as_array()
            .unwrap()
            .iter()
            .map(text)
            .chain(beside.iter().copied())
            .map(str::to_string)
            .collect();
        let on = |key: &str| case.get(key).and_then(Value::as_bool).unwrap_or(false);
        let switches = Switches {
            marks: on("marks"),
            last_resort: on("last_resort"),
            ..Switches::default()
        };
        let not_chosen = NOT_CHOSEN.iter().find(|(case, _)| *case == id);
        let plan = match engine.plan_with(&it, &list, &blocked, switches) {
            Ok(p) => p,
            Err(ch_engine::Refusal::TargetNotValid { why, .. })
                if not_chosen.is_some_and(|(_, names)| why.contains(names)) =>
            {
                // Nothing to plan, so the case may expect no route.
                for (bp, e) in case["expect"].as_object().unwrap() {
                    if e.get("rejected").is_none() {
                        out.push(format!("{id} / {bp}: refused ({why}), the case has a route"));
                    }
                }
                continue;
            }
            Err(e) => {
                out.push(format!("{id}: the engine refuses the item: {e}"));
                continue;
            }
        };
        if not_chosen.is_some() {
            out.push(format!("{id}: the engine takes a target the spec says cannot be chosen"));
        }
        targets_of(case, fx.targets, Some(&plan), &mut out);
        let expect = case["expect"].as_object().expect("`expect` is a table");
        for bp in V2.into_iter().chain(["chaos-reroll"]) {
            let Some(e) = expect.get(bp) else {
                out.push(format!("{id}: the case has no expectation for {bp}"));
                continue;
            };
            compare(id, bp, &plan, e, &mut out);
            let Some(want) = e["steps"].as_array() else {
                continue;
            };
            steps += want.len();
            let Ok(route) = route(&plan, bp) else {
                continue;
            };
            for (i, (step, w)) in route.steps.iter().zip(want).enumerate() {
                let at = format!("{id} / {bp}, step {} ({})", i + 1, step.id);
                compare_awaits(&at, step, w, &fx, &it, &mut out);
                let failed = w.get("miss").is_some_and(|m| text(m) == "failed");
                if (step.miss == Some(StepMiss::Failed)) != failed {
                    out.push(format!("{at}: miss {:?}, the case says failed = {failed}", step.miss));
                }
            }
        }
        let Some(said) = case.get("offer").and_then(Value::as_object) else {
            continue;
        };
        for (bp, want) in said {
            let at = format!("{id} / {bp}, the offer");
            // A craft in progress: the blueprint's start conditions are not
            // asked, so its guide is another blueprint's under its name.
            let mut guide = engine.start("rare-clean-then-slam", &it, &list, &blocked).unwrap().guide;
            guide.blueprint = bp.clone();
            guide.bindings.clear();
            match (engine.last_resort_offer(&guide, &it).unwrap(), want.is_null()) {
                (None, true) => none += 1,
                (Some(offer), false) => {
                    offers += 1;
                    let side = offer.step.side.map(Side::name);
                    let uses = &offer.step.action.as_ref().unwrap().uses;
                    if side != want["side"].as_str() || uses != text(&want["currency"]) {
                        out.push(format!("{at}: {uses} on the {side:?}, the case says {want}"));
                    }
                    compare_awaits(&at, &offer.step, want, &fx, &it, &mut out);
                }
                (got, _) => out.push(format!("{at}: {:?}, the case says {want}", got.map(|o| o.step))),
            }
        }
    }
    assert!(steps > 0 && offers > 0 && none > 0, "{steps} steps, {offers} offers, {none} without");
    assert!(
        out.is_empty(),
        "{} difference(s) between the engine and last-resort-cases.json:\n{}",
        out.len(),
        out.join("\n")
    );
}

/// The negative control: the same comparison reports an expectation the
/// engine does not meet (an omen dropped, a certainty flipped, a rejection
/// that is not the engine's), so the parity test's silence means agreement.
#[test]
fn the_parity_comparison_reports_a_changed_expectation() {
    let v2 = shipped();
    let all = cases();
    let case = all
        .iter()
        .find(|c| c["id"] == "rare-fractured")
        .expect("the rare-fractured case");
    let fx = fixture("rare-fractured").unwrap();
    let list = targets_of(case, fx.targets, None, &mut Vec::new());
    let plan = v2.plan(&item(fx.item), &list, &[]).unwrap();

    let mut expect = case["expect"]["rare-clean-then-slam"].clone();
    let mut out = Vec::new();
    compare(
        "rare-fractured",
        "rare-clean-then-slam",
        &plan,
        &expect,
        &mut out,
    );
    assert!(out.is_empty(), "{out:?}");

    expect["steps"][1]["omens"] = serde_json::json!([]);
    compare(
        "rare-fractured",
        "rare-clean-then-slam",
        &plan,
        &expect,
        &mut out,
    );
    assert_eq!(out.len(), 1, "a dropped omen is not reported");

    let mut expect = case["expect"]["rare-clean-then-slam"].clone();
    expect["steps"][0]["certain"] = Value::Bool(false);
    out.clear();
    compare(
        "rare-fractured",
        "rare-clean-then-slam",
        &plan,
        &expect,
        &mut out,
    );
    assert_eq!(out.len(), 1, "a flipped certainty is not reported");

    let expect = serde_json::json!({"rejected": {"kind": "no-start-fits"}});
    out.clear();
    compare(
        "rare-fractured",
        "rare-clean-then-slam",
        &plan,
        &expect,
        &mut out,
    );
    assert_eq!(
        out.len(),
        1,
        "a rejection the engine does not make is not reported"
    );

    // An item text that is not the case's item (a fractured flag lost).
    let mut shape = Vec::new();
    item_shape(case, &item("slots/rare-one-target.txt"), &mut shape);
    assert!(!shape.is_empty(), "a different item is not reported");
}
