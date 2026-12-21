//! The fractured-base comparison ([`ch_engine::Engine::fractured_bases`]):
//! the hypothetical base with one target fractured, and what the engine
//! plans on it. Over the shipped blueprints and the Obsidian Dagger of
//! `tests/items/slots/reroll-bought-fractured-base.txt`, cleared to a
//! Normal base here (its two explicit modifiers dropped), with that case's
//! targets: Physical Damage at T4 and Critical Hit Chance at T2.

mod common;

use ch_engine::ch_data::{self, Section};
use ch_engine::{fractured_base_item, hardest, headline, Target};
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
        assert!(b.refusal.is_none(), "{}: {:?}", b.mod_id, b.refusal);
        let route = b.route.as_ref().unwrap_or_else(|| {
            let base = b.item.as_ref().expect("the base");
            let plan = engine.plan(base, &dagger_targets(), &[]).unwrap();
            panic!("{}: no route; rejected {:?}", b.mod_id, plan.rejected)
        });
        // Re-pinned in 1.0.2 (docs/adr/0005, "Reach of the class lifts"):
        // a fractured base has no reroll recommendation, so its route is its
        // plan's first. The bone routes name Daggers since 1.0.2 and
        // `fractured-essence-swap`, whose essence step does not run here,
        // ranks after them, so the first is `close-a-side` (it was the swap,
        // chance 1.0 on either base). Its chance is unknown: a missed reveal
        // leaves a desecrated modifier whose family the slam after it
        // depends on.
        assert_eq!(route.blueprint, "close-a-side", "{}", b.mod_id);
        assert!(route.chance.chance.is_none(), "{}: {:?}", b.mod_id, route.chance);
        let unknown = route.chance.unknown.as_ref().expect("the unknown step");
        assert_eq!(unknown.step.as_deref(), Some("slam-open-side"), "{}", b.mod_id);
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

/// A Normal item of `class` on `base` at item level 82, with no modifier.
fn normal_item(class: &str, base: &str) -> Item {
    parse(&format!(
        "Item Class: {class}\nRarity: Normal\n{base}\n--------\nItem Level: 82\n"
    ))
}

#[test]
fn fractured_base_item_parses_back_for_every_shipped_class() {
    // The positive control beside the dagger: on every shipped class file
    // and each variant its bases list, a Normal item of that variant, and
    // every normal-section modifier at every tier it has there. The built
    // text parses back to exactly that one fractured modifier at that tier
    // (`fractured_base_item` refuses otherwise).
    let mut checked = 0;
    let mut failed = Vec::new();
    for position in 0..ch_data::EMBEDDED_CLASSES.len() {
        let data = ch_data::embedded_class(position);
        let mut variants: Vec<&str> = data.bases.iter().map(|b| b.variant.as_str()).collect();
        variants.sort();
        variants.dedup();
        assert!(!variants.is_empty(), "{}", data.class);
        for variant in variants {
            let base = data.bases.iter().find(|b| b.variant == variant).unwrap();
            let item = normal_item(&data.class, &base.name);
            let mut here = 0;
            for m in data.mods.iter().filter(|m| m.section == Section::Normal) {
                for tier in m.tiers_on(variant) {
                    match fractured_base_item(&item, &m.id, tier.tier) {
                        Ok(built) => {
                            let found = ch_data::join(&built).mods[0].matched().cloned();
                            assert_eq!(
                                found.map(|f| (f.mod_id, f.tier)),
                                Some((m.id.clone(), tier.tier))
                            );
                            here += 1;
                        }
                        Err(e) => failed.push(format!("{} {variant}: {e}", data.class)),
                    }
                }
            }
            assert!(here > 0, "{} `{variant}`: no modifier built", data.class);
            checked += here;
        }
    }
    assert!(failed.is_empty(), "{} of {checked}:\n{}", failed.len(), failed.join("\n"));
    assert!(checked > 1000, "{checked}");
}

/// A builder whose base for Physical Damage cannot be built, and whose
/// base for Critical Hit Chance the engine refuses (it is corrupted).
fn refusing_builder(item: &Item, mod_id: &str, floor: u32) -> Result<Item, String> {
    if mod_id == PHYS {
        return Err(format!("no base for {mod_id} at tier {floor}"));
    }
    let base = fractured_base_item(item, mod_id, floor)?;
    Ok(parse(&format!(
        "Item Class: {}\nRarity: Rare\nPlanned Base\n{}\n--------\nItem Level: {}\n--------\nCorrupted\n",
        base.class.as_str(),
        base.base_type.as_deref().unwrap_or_default(),
        base.item_level.as_ref().map(|l| l.value).unwrap_or_default(),
    )))
}

#[test]
fn fractured_base_keeps_the_refusal_reason() {
    let engine = shipped();
    let bases = engine
        .fractured_bases_with(&cleared_dagger(), &dagger_targets(), &[], refusing_builder)
        .unwrap();
    // Neither target is dropped.
    assert_eq!(
        bases.iter().map(|b| b.mod_id.as_str()).collect::<Vec<_>>(),
        [PHYS, CRIT]
    );
    // The base that could not be built keeps the builder's reason.
    assert!(bases[0].item.is_none() && bases[0].route.is_none());
    assert_eq!(bases[0].refusal.as_deref(), Some("no base for prefix-adds-to-physical-damage at tier 4"));
    // The base the engine refused keeps the engine's reason, not "no route".
    assert!(bases[1].item.is_some() && bases[1].route.is_none());
    assert_eq!(bases[1].refusal.as_deref(), Some("the item is corrupted"));
    // Neither leads the note.
    assert_eq!(headline(&bases, |_| None), None);
    // The shipped builder refuses nothing on the dagger.
    let shipped_bases = engine
        .fractured_bases(&cleared_dagger(), &dagger_targets(), &[])
        .unwrap();
    assert!(shipped_bases.iter().all(|b| b.refusal.is_none()));
}

#[test]
fn fractured_base_headline_prefers_the_better_route() {
    let mut bases = shipped()
        .fractured_bases(&cleared_dagger(), &dagger_targets(), &[])
        .unwrap();
    let set = |b: &mut ch_engine::FracturedBase, chance: Option<f64>, weight: Option<f64>| {
        b.route.as_mut().unwrap().chance.chance = chance;
        b.weight = weight;
    };
    // The harder target's route has the lower chance: the better route
    // leads, not the harder one.
    set(&mut bases[0], Some(0.40), Some(900.0));
    set(&mut bases[1], Some(0.75), Some(10.0));
    assert_eq!(hardest(&bases), Some(0));
    assert_eq!(headline(&bases, |_| None), Some(1));
    // A known chance beats an unknown one.
    set(&mut bases[1], None, Some(10.0));
    assert_eq!(headline(&bases, |_| None), Some(0));
    // With a full cost on every entry, the lowest cost leads, whatever the
    // chances say.
    set(&mut bases[1], Some(0.75), Some(10.0));
    let cost = |b: &ch_engine::FracturedBase| Some(if b.mod_id == PHYS { 50.0 } else { 80.0 });
    assert_eq!(headline(&bases, cost), Some(0));
    // A cost missing on one entry: the chance decides.
    let partial = |b: &ch_engine::FracturedBase| (b.mod_id == PHYS).then_some(50.0);
    assert_eq!(headline(&bases, partial), Some(1));
    // A tie (within 1e-9) goes to the hardest, then list order.
    set(&mut bases[0], Some(0.5), Some(10.0));
    set(&mut bases[1], Some(0.5 + 1e-12), Some(900.0));
    assert_eq!(headline(&bases, |_| None), Some(1));
    set(&mut bases[1], Some(0.5), Some(10.0));
    assert_eq!(headline(&bases, |_| None), Some(0));
    // An entry with no route never leads.
    bases[0].route = None;
    assert_eq!(headline(&bases, |_| None), Some(1));
}
