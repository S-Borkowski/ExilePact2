//! The fractured-base comparison ([`ch_engine::Engine::fractured_bases`]):
//! the hypothetical base with one target fractured, and what the engine
//! plans on it. Over the shipped blueprints and the Obsidian Dagger of
//! `tests/items/slots/reroll-bought-fractured-base.txt`, cleared to a
//! Normal base here (its two explicit modifiers dropped), with that case's
//! targets: Physical Damage at T4 and Critical Hit Chance at T2.

mod common;

use ch_engine::{fractured_base_item, hardest, Target};
use ch_item::{Item, ModKind, Rarity};
use common::{item, item_text, parse, shipped, targets};

const PHYS: &str = "prefix-adds-to-physical-damage";
const CRIT: &str = "suffix-increased-critical-hit-chance";
const BOUGHT: &str = "slots/reroll-bought-fractured-base.txt";

/// The bought dagger with its explicit modifiers dropped, made Normal.
fn cleared_dagger() -> Item {
    let text = item_text(BOUGHT);
    let cut = text
        .find("--------\n{ Fractured Prefix")
        .expect("the explicit block");
    let normal = text[..cut].replace("Rarity: Rare\nDoom Loop\n", "Rarity: Normal\n");
    assert!(normal.contains("Rarity: Normal\nObsidian Dagger\n"), "{normal}");
    parse(&normal)
}

fn dagger_targets() -> Vec<Target> {
    targets(&[(PHYS, Some(4)), (CRIT, Some(2))])
}

fn explicit(item: &Item) -> Vec<&ch_item::Modifier> {
    item.modifiers
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix))
        .collect()
}

#[test]
fn fractured_base_item_has_only_the_target_fractured() {
    let dagger = cleared_dagger();
    assert!(explicit(&dagger).is_empty());
    for (id, floor, kind) in [(PHYS, 4, ModKind::Prefix), (CRIT, 2, ModKind::Suffix)] {
        let base = fractured_base_item(&dagger, id, floor).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(base.rarity, Rarity::Rare);
        assert_eq!(base.class, dagger.class);
        assert_eq!(base.base_type, dagger.base_type);
        assert_eq!(
            base.item_level.as_ref().map(|l| l.value),
            dagger.item_level.as_ref().map(|l| l.value)
        );
        // The implicit is kept, as shown.
        let implicits = |i: &Item| -> Vec<Vec<String>> {
            i.modifiers
                .iter()
                .filter(|m| m.kind == ModKind::Implicit)
                .map(|m| m.lines.iter().map(|l| l.text.clone()).collect())
                .collect()
        };
        assert_eq!(implicits(&base), implicits(&dagger));
        assert!(!implicits(&base).is_empty());
        // One explicit modifier: the target, fractured, joined at its floor.
        let mods = explicit(&base);
        assert_eq!(mods.len(), 1, "{id}");
        assert!(mods[0].fractured && mods[0].kind == kind);
        let join = ch_engine::ch_data::join(&base);
        let found = join.mods[0].matched().expect("joined");
        assert_eq!((found.mod_id.as_str(), found.tier), (id, floor));
        // The engine plans on it.
        assert!(shipped().plan(&base, &dagger_targets(), &[]).is_ok());
    }
    // A tier the modifier does not have on the variant is refused, not
    // written.
    assert!(fractured_base_item(&dagger, PHYS, 99).is_err());
}

#[test]
fn fractured_bases_plan_a_route_for_each_target() {
    // The plan's own check: an ordinary two-target case on a cleared base
    // routes from either target fractured.
    let engine = shipped();
    let bases = engine
        .fractured_bases(&cleared_dagger(), &dagger_targets(), &[])
        .unwrap();
    assert_eq!(
        bases.iter().map(|b| (b.target, b.mod_id.as_str(), b.floor)).collect::<Vec<_>>(),
        [(0, PHYS, 4), (1, CRIT, 2)]
    );
    for b in &bases {
        let route = b.route.as_ref().unwrap_or_else(|| {
            let plan = engine.plan(&b.item, &dagger_targets(), &[]).unwrap();
            panic!("{}: no route; rejected {:?}", b.mod_id, plan.rejected)
        });
        assert!(route.chance.chance.is_some(), "{}: {:?}", b.mod_id, route.chance);
        assert!(b.weight.is_some(), "{}", b.mod_id);
    }
    // The hardest is the rarest at its floor: the highest 1-in-N.
    let h = hardest(&bases).unwrap();
    let max = bases
        .iter()
        .filter_map(|b| b.weight)
        .fold(f64::MIN, f64::max);
    assert_eq!(bases[h].weight, Some(max));
}

#[test]
fn fractured_bases_skip_an_item_with_a_fractured_modifier() {
    // The bought base already has a fractured modifier: no comparison.
    let bases = shipped()
        .fractured_bases(&item(BOUGHT), &dagger_targets(), &[])
        .unwrap();
    assert!(bases.is_empty());
}

#[test]
fn hardest_skips_unknown_weights_and_takes_the_first_tie() {
    let dagger = cleared_dagger();
    let mut bases = shipped()
        .fractured_bases(&dagger, &dagger_targets(), &[])
        .unwrap();
    bases[0].weight = Some(50.0);
    bases[1].weight = Some(50.0);
    assert_eq!(hardest(&bases), Some(0));
    bases[0].weight = None;
    assert_eq!(hardest(&bases), Some(1));
    bases[1].weight = None;
    assert_eq!(hardest(&bases), None);
}
