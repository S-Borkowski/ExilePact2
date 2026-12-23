//! An item built from a base ([`ch_engine::planned_item`]) and which kinds
//! of start a trade search should ask for ([`ch_engine::Engine::start_kinds`]),
//! over the shipped blueprints and data.

mod common;

use ch_engine::ch_data::{
    self, item_affix_limits, suggested_item_level_over, Kind, Section, TradePick, TradeScope,
};
use ch_engine::{
    catalogue, default_item_level, fractured_base_item, planned_item, CarriedMod, StartKinds,
    StartRoutes, Switches, Target, WeakMagicPick,
};
use ch_item::{Item, ModKind, Rarity};
use common::{parse, shipped, targets};

const LIFE: &str = "prefix-to-maximum-life";
const PHYS: &str = "prefix-adds-to-physical-damage-to-attacks";
const CHAOS: &str = "suffix-to-chaos-resistance";
const FIRE: &str = "suffix-to-fire-resistance";

/// A Normal Sapphire Ring as the game copies one (the measured form of
/// `ch-item/fixtures/real/rings-normal-implicit-advanced.txt`).
const WHITE_SAPPHIRE: &str = "Item Class: Rings\nRarity: Normal\nSapphire Ring\n--------\n\
    Requires: Level 12\n--------\nItem Level: 82\n--------\n\
    { Implicit Modifier — Elemental, Cold, Resistance }\n+25(20-30)% to Cold Resistance\n";

#[test]
fn fractured_base_text_is_unchanged_baseline() {
    // The parsed item keeps every line with its index, so equality with the
    // parse of a literal pins the text `fractured_base_item` writes.
    let ring = fractured_base_item(&parse(WHITE_SAPPHIRE), LIFE, 3).unwrap();
    let expected = "Item Class: Rings\nRarity: Rare\nPlanned Base\nSapphire Ring\n--------\n\
        Item Level: 82\n--------\n{ Implicit Modifier }\n+25(20-30)% to Cold Resistance\n\
        --------\n{ Fractured Prefix Modifier \"Robust\" (Tier: 3) }\n+80 to maximum Life (fractured)\n";
    assert_eq!(ring, parse(expected));

    // A base with no implicit has no section for one.
    let boots = "Item Class: Boots\nRarity: Normal\nCavalry Boots\n--------\nItem Level: 76\n";
    let boots = fractured_base_item(&parse(boots), LIFE, 8).unwrap();
    let expected = "Item Class: Boots\nRarity: Rare\nPlanned Base\nCavalry Boots\n--------\n\
        Item Level: 76\n--------\n{ Fractured Prefix Modifier \"Healthy\" (Tier: 8) }\n\
        +20 to maximum Life (fractured)\n";
    assert_eq!(boots, parse(expected));
}

/// Every class file the data ships.
fn classes() -> impl Iterator<Item = &'static ch_data::ClassData> {
    (0..ch_data::EMBEDDED_CLASSES.len()).map(ch_data::embedded_class)
}

fn white(class: &str, base: &str) -> Item {
    planned_item(class, base, 82, Rarity::Normal, &[]).unwrap_or_else(|e| panic!("{base}: {e}"))
}

fn implicit_lines(item: &Item) -> Vec<&str> {
    item.modifiers
        .iter()
        .filter(|m| m.kind == ModKind::Implicit)
        .flat_map(|m| m.lines.iter().map(|l| l.text.as_str()))
        .collect()
}

/// The modifiers `list` names, each at its tier.
fn carried(list: &[(&str, u32)]) -> Vec<CarriedMod> {
    list.iter()
        .map(|(id, tier)| CarriedMod::new(*id, Some(*tier)))
        .collect()
}

/// `(modifier id, tier)` of every explicit modifier on `item`.
fn joined(item: &Item) -> Vec<(String, u32)> {
    ch_data::join(item)
        .mods
        .iter()
        .map(|m| {
            let found = m.matched().expect("joined");
            (found.mod_id.clone(), found.tier)
        })
        .collect()
}

/// The kinds of start for `list` as both the craft's targets and the picks.
fn kinds(base: &Item, list: &[(&str, u32)], blocked: &[String]) -> StartKinds {
    starts(base, list, blocked).kinds
}

/// The whole answer for `list` as both the craft's targets and the picks.
fn starts(base: &Item, list: &[(&str, u32)], blocked: &[String]) -> StartRoutes {
    let wanted: Vec<Target> = list
        .iter()
        .map(|(id, tier)| Target::new(*id, Some(*tier)))
        .collect();
    shipped()
        .start_kinds(base, &wanted, blocked, Switches::default(), &carried(list))
        .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn every_base_in_the_data_builds_a_planned_item() {
    let mut built = 0;
    let mut with_mods = 0;
    let mut failed = Vec::new();
    for data in classes() {
        for base in &data.bases {
            let item = match planned_item(&data.class, &base.name, 82, Rarity::Normal, &[]) {
                Ok(item) => item,
                Err(e) => {
                    failed.push(format!("{} {}: {e}", data.class, base.name));
                    continue;
                }
            };
            assert_eq!(item.rarity, Rarity::Normal);
            assert_eq!(item.base_type.as_deref(), Some(base.name.as_str()));
            assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
            let (_, variant) = ch_data::variant_of(&item).expect("a known variant");
            assert_eq!(Some(variant), data.variant_for_base(&base.name));
            built += 1;

            // A magic and a rare start of it, with a modifier on every side
            // the base leaves room for: what a trade search's picks need.
            for rarity in [Rarity::Magic, Rarity::Rare] {
                let limits = item_affix_limits(&item, &rarity).expect("limits");
                let valid = data.valid_mods(variant, 82);
                let mut picks: Vec<CarriedMod> = Vec::new();
                let mut families: Vec<String> = Vec::new();
                for side in [Kind::Prefix, Kind::Suffix] {
                    let free = valid
                        .normal
                        .iter()
                        .find(|m| m.kind == side && !m.family.iter().any(|f| families.contains(f)));
                    if let (Some(m), true) = (free, limits.on(side) > 0) {
                        families.extend(m.family.iter().cloned());
                        picks.push(CarriedMod::new(m.id, None));
                    }
                }
                match planned_item(&data.class, &base.name, 82, rarity.clone(), &picks) {
                    Ok(item) => {
                        assert_eq!(item.rarity, rarity);
                        assert_eq!(item.base_type.as_deref(), Some(base.name.as_str()));
                        assert_eq!(joined(&item).len(), picks.len());
                        with_mods += picks.len();
                    }
                    Err(e) => failed.push(format!("{rarity:?} {}: {e}", base.name)),
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{}:\n{}",
        failed.len(),
        failed.join("\n")
    );
    let entries: usize = classes().map(|d| d.bases.len()).sum();
    assert_eq!(built, entries);
    assert!(built > 1000 && with_mods > 1000, "{built} {with_mods}");
}

#[test]
fn a_planned_item_keeps_its_implicits() {
    // Each value at the low end of its range.
    let sapphire = white("Rings", "Sapphire Ring");
    assert_eq!(implicit_lines(&sapphire), ["+20% to Cold Resistance"]);

    // The Dusk and Gloam rings' implicits move a slot from one side to the
    // other, read from their lines.
    let rare = |item: &Item| {
        let limits = item_affix_limits(item, &Rarity::Rare).expect("limits");
        (limits.prefixes, limits.suffixes)
    };
    assert_eq!(rare(&sapphire), (3, 3));
    let dusk = white("Rings", "Dusk Ring");
    assert_eq!(
        implicit_lines(&dusk),
        ["+1 Prefix Modifier allowed", "-1 Suffix Modifier allowed"]
    );
    assert_eq!(rare(&dusk), (4, 2));
    assert_eq!(rare(&white("Rings", "Gloam Ring")), (2, 4));

    // A base with none, and a name with several entries: the first one's.
    assert!(implicit_lines(&white("Boots", "Cavalry Boots")).is_empty());
    assert_eq!(
        implicit_lines(&white("Rings", "Two-Stone Ring")),
        ["+12% to Cold and Lightning Resistances"]
    );
}

#[test]
fn a_planned_item_carries_the_modifiers_it_was_given() {
    let ring = |rarity, list: &[(&str, u32)]| {
        planned_item("Rings", "Sapphire Ring", 82, rarity, &carried(list))
    };
    let expected = |list: &[(&str, u32)]| -> Vec<(String, u32)> {
        list.iter().map(|(id, t)| (id.to_string(), *t)).collect()
    };
    let two = [(LIFE, 3), (CHAOS, 3)];
    for rarity in [Rarity::Magic, Rarity::Rare] {
        let item = ring(rarity.clone(), &two).unwrap();
        assert_eq!(item.rarity, rarity);
        assert_eq!(item.base_type.as_deref(), Some("Sapphire Ring"));
        assert_eq!(joined(&item), expected(&two));
        assert!(!item.has_fractured() && !item.has_desecrated());
    }
    // No tier given: the worst one, tier 8 or lower on the life ladder.
    let any = [CarriedMod::new(LIFE, None)];
    let item = planned_item("Rings", "Sapphire Ring", 82, Rarity::Magic, &any).unwrap();
    let worst = ch_data::class_data_by_name("Rings")
        .and_then(|d| d.mod_tiers(LIFE, "all"))
        .and_then(|tiers| tiers.iter().map(|t| t.tier).max())
        .unwrap();
    assert_eq!(joined(&item), expected(&[(LIFE, worst)]));
}

#[test]
fn what_cannot_be_an_item_is_refused_with_a_reason() {
    let build = |class: &str, base: &str, level, rarity, list: &[(&str, u32)]| {
        planned_item(class, base, level, rarity, &carried(list)).unwrap_err()
    };
    let ring =
        |level, rarity, list: &[(&str, u32)]| build("Rings", "Sapphire Ring", level, rarity, list);
    let refusals = [
        (
            build("Waystones", "Waystone", 82, Rarity::Normal, &[]),
            "Waystones",
        ),
        (
            build("Rings", "Cavalry Boots", 82, Rarity::Normal, &[]),
            "Cavalry Boots",
        ),
        (ring(0, Rarity::Normal, &[]), "item level 0"),
        (ring(101, Rarity::Normal, &[]), "item level 101"),
        (ring(82, Rarity::Unique, &[]), "Unique"),
        (ring(82, Rarity::Normal, &[(LIFE, 3)]), "prefixes"),
        (ring(82, Rarity::Magic, &[(LIFE, 3), (PHYS, 3)]), "prefixes"),
        (
            ring(82, Rarity::Rare, &[("prefix-no-such", 1)]),
            "prefix-no-such",
        ),
        (ring(82, Rarity::Rare, &[(LIFE, 99)]), "tier 99"),
        (ring(82, Rarity::Rare, &[(LIFE, 3), (LIFE, 4)]), "family"),
        // Tier 1 life needs item level 54.
        (ring(53, Rarity::Rare, &[(LIFE, 1)]), "item level 53"),
    ];
    for (why, part) in refusals {
        assert!(why.contains(part), "`{why}` does not say `{part}`");
    }
    // The controls: the ends of the level range, and tier 1 at its level.
    for level in [1, 100] {
        assert!(planned_item("Rings", "Sapphire Ring", level, Rarity::Normal, &[]).is_ok());
    }
    assert!(planned_item(
        "Rings",
        "Sapphire Ring",
        54,
        Rarity::Rare,
        &carried(&[(LIFE, 1)])
    )
    .is_ok());
    // A modifier only a desecration places is not one a planned item carries.
    let rings = ch_data::class_data_by_name("Rings").unwrap();
    let desecrated = rings
        .mods
        .iter()
        .find(|m| m.section == Section::Desecrated)
        .unwrap();
    let pick = [CarriedMod::new(desecrated.id.as_str(), None)];
    let why = planned_item("Rings", "Sapphire Ring", 82, Rarity::Rare, &pick).unwrap_err();
    assert!(why.contains("ordinary"), "{why}");
}

#[test]
fn the_default_level_is_the_highest_tier_level() {
    let level = default_item_level();
    assert_eq!(level, 82);
    let levels: Vec<u32> = classes()
        .flat_map(|d| &d.mods)
        .flat_map(|m| m.tiers.values().flatten())
        .map(|t| t.ilvl)
        .collect();
    assert_eq!(levels.iter().max(), Some(&level));
}

#[test]
fn a_planned_item_plans_like_a_grabbed_white_one() {
    let engine = shipped();
    let wanted = targets(&[(LIFE, Some(2)), (CHAOS, Some(3)), (FIRE, Some(3))]);
    let grabbed = engine.plan(&parse(WHITE_SAPPHIRE), &wanted, &[]).unwrap();
    let planned = engine
        .plan(&white("Rings", "Sapphire Ring"), &wanted, &[])
        .unwrap();
    assert!(!planned.routes.is_empty());
    assert_eq!(planned, grabbed);
}

#[test]
fn a_kind_with_a_start_without_a_route_is_not_asked_for() {
    // Life and physical damage at T3, worse than their two best tiers: a
    // magic ring starting with either is a weak magic start, with no route.
    // The rule is the cause, not the count of targets
    // (`the_prefix_tier_alone_leaves_magic_out`).
    let four = [(LIFE, 3), (PHYS, 3), (CHAOS, 3), (FIRE, 3)];
    let sapphire = white("Rings", "Sapphire Ring");
    assert_eq!(kinds(&sapphire, &four, &[]), StartKinds::Rare);

    // A magic Gloam Ring has no prefix slot, so no such base is on sale.
    let gloam = white("Rings", "Gloam Ring");
    let three = [(LIFE, 2), (CHAOS, 3), (FIRE, 3)];
    assert_eq!(kinds(&gloam, &three, &[]), StartKinds::Rare);
}

#[test]
fn the_prefix_tier_alone_leaves_magic_out() {
    // Three targets in both, the suffixes the same: only life's tier varies.
    let sapphire = white("Rings", "Sapphire Ring");
    let weak = |id: &str, tier, top: &[u32]| WeakMagicPick {
        mod_id: id.to_string(),
        tier,
        top: top.to_vec(),
    };
    let third = starts(&sapphire, &[(LIFE, 3), (CHAOS, 3), (FIRE, 3)], &[]);
    assert_eq!(third.kinds, StartKinds::Rare);
    assert_eq!(third.weak_magic, [weak(LIFE, 3, &[1, 2])]);
    assert!(!third.magic_otherwise);
    let second = starts(&sapphire, &[(LIFE, 2), (CHAOS, 3), (FIRE, 3)], &[]);
    assert_eq!(second.kinds, StartKinds::Both);
    assert!(second.weak_magic.is_empty() && !second.magic_otherwise);

    // Every weak pick is named, not only the first.
    let four = starts(
        &sapphire,
        &[(LIFE, 3), (PHYS, 3), (CHAOS, 3), (FIRE, 3)],
        &[],
    );
    assert_eq!(
        four.weak_magic,
        [weak(LIFE, 3, &[1, 2]), weak(PHYS, 3, &[1, 2])]
    );
    assert!(!four.magic_otherwise);
}

#[test]
fn a_better_magic_start_has_a_route() {
    // The four targets that leave magic rings out: one with life at T1 or T2
    // has a route all the same, one at T3 has none.
    let wanted = targets(&[
        (LIFE, Some(3)),
        (PHYS, Some(3)),
        (CHAOS, Some(3)),
        (FIRE, Some(3)),
    ]);
    let routes = |tier| {
        let life = carried(&[(LIFE, tier)]);
        let ring = planned_item("Rings", "Sapphire Ring", 82, Rarity::Magic, &life).unwrap();
        shipped().plan(&ring, &wanted, &[]).unwrap().routes.len()
    };
    assert!(routes(1) > 0 && routes(2) > 0);
    assert_eq!(routes(3), 0);
}

#[test]
fn other_reasons_are_told_apart_from_a_weak_magic_start() {
    // No room: a magic Gloam Ring holds no prefix.
    let three = [(LIFE, 3), (CHAOS, 3), (FIRE, 3)];
    let gloam = starts(&white("Rings", "Gloam Ring"), &three, &[]);
    assert_eq!(gloam.kinds, StartKinds::Rare);
    assert!(gloam.weak_magic.is_empty() && gloam.magic_otherwise);
    // Both: a magic Dusk Ring holds two prefixes and no suffix.
    let dusk = starts(&white("Rings", "Dusk Ring"), &three, &[]);
    assert_eq!(dusk.weak_magic.len(), 1);
    assert!(dusk.magic_otherwise);
    // No route for another reason: every currency blocked.
    let blocked: Vec<String> = catalogue().iter().map(|c| c.id.clone()).collect();
    let none = starts(&white("Rings", "Sapphire Ring"), &three, &blocked);
    assert_eq!(none.kinds, StartKinds::NoneFound);
    assert!(none.weak_magic.is_empty() && none.magic_otherwise);
}

#[test]
fn both_kinds_with_routes_are_asked_for() {
    let three = [(LIFE, 2), (CHAOS, 3), (FIRE, 3)];
    let sapphire = white("Rings", "Sapphire Ring");
    assert_eq!(kinds(&sapphire, &three, &[]), StartKinds::Both);
}

/// The trade panel decides the kinds at the highest item level a search
/// lists and takes them to work at every lower one it lists. Bones and other
/// currencies have item level limits, and the desecrated modifiers need a
/// level, so this pins it on three crafts, one with a desecrated target, at
/// the least level each needs and on both sides of limits above it.
#[test]
fn kinds_with_routes_at_the_top_level_have_them_at_lower_ones() {
    const DESECRATED: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";
    let ordinary = [(LIFE, 2), (CHAOS, 3), (FIRE, 3)];
    let desecrated = [(LIFE, 2), (FIRE, 3), (DESECRATED, 1)];
    let low = [(LIFE, 2), (FIRE, 6)];
    // The desecrated modifier is a target no search can carry.
    for (list, picks, kinds) in [
        (&ordinary[..], &ordinary[..], StartKinds::Both),
        (&desecrated, &desecrated[..2], StartKinds::Rare),
        (&low, &low, StartKinds::Both),
    ] {
        let needs: Vec<TradePick> = list
            .iter()
            .map(|(id, tier)| TradePick {
                id: id.to_string(),
                floor: Some(*tier),
            })
            .collect();
        let scope = TradeScope::Bases(vec!["Sapphire Ring".to_string()]);
        let least = suggested_item_level_over("Rings", &scope, &needs).expect("a level");
        let top = default_item_level();
        assert!(least < top, "{list:?}");
        let wanted: Vec<Target> = list
            .iter()
            .map(|(id, tier)| Target::new(*id, Some(*tier)))
            .collect();
        let levels = [least, 64, 65, 74, 75, top];
        for level in levels.into_iter().filter(|l| *l >= least) {
            let ring = planned_item("Rings", "Sapphire Ring", level, Rarity::Normal, &[]).unwrap();
            let routes = shipped()
                .start_kinds(&ring, &wanted, &[], Switches::default(), &carried(picks))
                .unwrap();
            assert_eq!(routes.kinds, kinds, "{list:?} at {level}");
        }
    }
}

#[test]
fn no_kind_with_a_route_is_reported() {
    // Every currency blocked: no route from any start.
    let blocked: Vec<String> = catalogue().iter().map(|c| c.id.clone()).collect();
    let three = [(LIFE, 2), (CHAOS, 3), (FIRE, 3)];
    let sapphire = white("Rings", "Sapphire Ring");
    assert_eq!(kinds(&sapphire, &three, &blocked), StartKinds::NoneFound);
}

#[test]
fn a_question_that_cannot_be_asked_is_refused_not_answered() {
    let engine = shipped();
    let sapphire = white("Rings", "Sapphire Ring");
    let ask = |wanted: &[Target], picks: &[CarriedMod]| {
        engine.start_kinds(&sapphire, wanted, &[], Switches::default(), picks)
    };
    let wanted = targets(&[(LIFE, Some(3))]);
    let picks = carried(&[(LIFE, 3)]);
    assert!(ask(&wanted, &picks).is_ok());
    assert!(ask(&[], &picks).is_err());
    assert!(ask(&wanted, &[]).is_err());
    assert!(ask(&wanted, &carried(&[(LIFE, 99)])).is_err());
}
