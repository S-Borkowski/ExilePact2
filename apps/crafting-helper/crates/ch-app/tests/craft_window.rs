//! The craft window through `App`, with a recording fake shell and the
//! shipped engine: a grab becomes the planning item (or is refused with the
//! reason), the targets valid for its base, their floors, the blocked list
//! of a craft, the route preview with its odds and fallbacks in words, and
//! the guide over `ch-engine`'s whittled ring, whose states are a known hit
//! and miss walk (`tests/seeds_gear.rs`). Then the one address the app
//! opens.

mod common;

use ch_app::ch_data::Odds;
use ch_app::ch_engine::{catalogue, Engine, Target};
use ch_app::craft::odds_words;
use ch_app::{
    BlockedFrom, CraftMode, GuideStatusView, ModSide, OutcomeWord, StatusKind, View,
    CRAFT_OF_EXILE_URL,
};
use common::*;
use serde_json::json;

const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const FIRE_TEXT: &str = "+#% to Fire Resistance";
const COLD_TEXT: &str = "+#% to Cold Resistance";
const LIGHTNING_TEXT: &str = "+#% to Lightning Resistance";

/// The whittling route's first step on the ring's start, composed from its
/// data (the blueprint says "Chaos Orb until one of the targets lands").
const CHAOS_STEP: &str = "Chaos Orb for +#% to Fire Resistance (suffix), +#% to Cold Resistance (suffix) or +#% to Lightning Resistance (suffix)";

fn planning(view: &View) -> &ch_app::PlanningView {
    assert_eq!(view.craft.mode, CraftMode::Planning, "{:?}", view.status);
    view.craft.planning.as_ref().expect("the planning part")
}

fn guiding(view: &View) -> &ch_app::GuidingView {
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
    view.craft.guiding.as_ref().expect("the guiding part")
}

fn status(view: &View) -> (StatusKind, String) {
    let s = view.status.clone().expect("a status line");
    (s.kind, s.text)
}

fn craft_lines(dir: &std::path::Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("craft:") || l.contains("Craft of Exile"))
        .collect()
}

/// A started app planning the ring's start with its three targets on the
/// whittling route.
fn whittle_planned(dir: &std::path::Path, shell: &FakeShell) -> std::sync::Arc<ch_app::App> {
    let app = start(dir, shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let view = app.choose_route(WHITTLE);
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .as_ref()
        .unwrap();
    assert_eq!(route.blueprint, WHITTLE);
    app
}

#[test]
fn grabbed_item_offers_valid_targets_by_side() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Baseline: nothing grabbed is mode none, with no part.
    let view = app.get_view();
    assert_eq!(view.craft.mode, CraftMode::None);
    assert!(view.craft.planning.is_none() && view.craft.guiding.is_none());
    assert!(view.craft.refusal.is_none());

    // Target: the ring is the planning item.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(status(&view).1, "Grabbed an item: 16 lines.");
    let p = planning(&view);
    assert_eq!(p.item.name.as_deref(), Some("Doom Loop"));
    assert_eq!(p.item.base_type.as_deref(), Some("Amethyst Ring"));
    assert_eq!(
        (
            p.item.class.as_str(),
            p.item.rarity.as_str(),
            p.item.item_level
        ),
        ("Rings", "Rare", Some(76))
    );
    let sides: Vec<(ModSide, Option<u32>)> =
        p.item.modifiers.iter().map(|m| (m.side, m.tier)).collect();
    assert_eq!(
        sides,
        [(ModSide::Prefix, Some(5)), (ModSide::Suffix, Some(5))]
    );
    assert_eq!(p.item.modifiers[0].lines, ["+95(90-104) to maximum Mana"]);
    // Its own modifiers start ticked as targets, each met at its tier.
    assert!(p.item.modifiers.iter().all(|m| m.meets_target));

    // The choices are what the base rolls at item level 76, by side and
    // group, each with the default floor first and one per reachable tier.
    let item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let (data, variant) = ch_app::ch_data::variant_of(&item).unwrap();
    let valid = data.valid_mods(variant, 76);
    assert_eq!(
        p.choices.prefixes.len() + p.choices.suffixes.len(),
        valid.normal.len()
    );
    assert_eq!(p.choices.desecrated.len(), valid.desecrated.len());
    assert!(!p.choices.prefixes.is_empty() && !p.choices.suffixes.is_empty());
    assert!(p.choices.prefixes.iter().all(|c| c.side == ModSide::Prefix));
    assert!(p.choices.suffixes.iter().all(|c| c.side == ModSide::Suffix));
    for c in p
        .choices
        .prefixes
        .iter()
        .chain(&p.choices.suffixes)
        .chain(&p.choices.desecrated)
    {
        let m = valid
            .normal
            .iter()
            .chain(&valid.desecrated)
            .find(|m| m.id == c.mod_id)
            .unwrap_or_else(|| panic!("{} is not valid for the ring", c.mod_id));
        assert_eq!(c.best_tier, m.best_tier);
        assert_eq!(c.floors.len(), m.tiers.len() + 1, "{}", c.mod_id);
        assert_eq!(c.floors[0].floor, None);
        // "As high as possible" names the tier a guaranteed currency lowers
        // it to, when one does.
        let accepted = if m.section == ch_app::ch_data::Section::Normal {
            ch_app::ch_engine::flexible_floor(data, variant, 76, m.id, m.best_tier, &[])
        } else {
            m.best_tier
        };
        let label = if accepted > m.best_tier {
            format!("As high as possible (T{}, T{accepted} accepted)", m.best_tier)
        } else {
            format!("As high as possible (T{})", m.best_tier)
        };
        assert_eq!(c.floors[0].label, label, "{}", c.mod_id);
        assert_eq!(c.floors[1].floor, Some(m.best_tier));
        assert_eq!(c.floors[1].label, format!("At least T{}", m.best_tier));
    }
    let fire = p
        .choices
        .suffixes
        .iter()
        .find(|c| c.mod_id == FIRE)
        .unwrap();
    assert_eq!(fire.text, "+#% to Fire Resistance");
    // Negative control: a modifier rings never roll is not offered.
    assert!(p
        .choices
        .prefixes
        .iter()
        .chain(&p.choices.suffixes)
        .all(|c| !c.mod_id.contains("runic-ward")));
    // The targets are the item's own two modifiers; cleared, there is no
    // preview and nothing to accept.
    assert_eq!(p.targets.len(), 2);
    let view = app.set_targets(&[]);
    let p = planning(&view);
    assert!(p.targets.is_empty() && p.preview.is_none() && !p.can_accept);
    app.shutdown();
}

/// The item's own explicit modifiers as targets, each at the tier it has.
fn own_targets(text: &str) -> Vec<(String, Option<u32>)> {
    let item = ch_app::ch_item::parse(text).unwrap();
    ch_app::ch_data::join(&item)
        .mods
        .iter()
        .filter_map(|jm| jm.matched())
        .map(|m| (m.mod_id.clone(), Some(m.tier)))
        .collect()
}

fn chosen(p: &ch_app::PlanningView) -> Vec<(String, Option<u32>)> {
    p.targets
        .iter()
        .map(|t| (t.mod_id.clone(), t.floor))
        .collect()
}

#[test]
fn a_grab_ticks_the_items_own_mods_as_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Mana at T5 and fire resistance at T3: both ticked, each at its tier,
    // so each starts met.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let p = planning(&view);
    let own = own_targets(&ring("02-chaos-fire"));
    assert_eq!(own.len(), 2);
    assert_eq!(chosen(p), own);
    assert!(own.contains(&(FIRE.to_string(), Some(3))));
    for t in &p.targets {
        assert_eq!(Some(t.floor_in_force), t.floor, "{}", t.mod_id);
    }
    assert!(p.item.modifiers.iter().all(|m| m.meets_target));
    let fire = p.targets.iter().find(|t| t.mod_id == FIRE).unwrap();
    assert_eq!(fire.text, "+#% to Fire Resistance");
    // Nothing was dropped: the status line is the grab's alone.
    assert_eq!(
        status(&view),
        (StatusKind::Info, "Grabbed an item: 16 lines.".to_string())
    );

    // Negative control: an unrevealed desecrated modifier has no data
    // modifier yet, so it is not ticked; the three it has are.
    let view = app.grab_text(Some(&ring("04-desecrated")));
    let p = planning(&view);
    let ids: Vec<&str> = p.targets.iter().map(|t| t.mod_id.as_str()).collect();
    assert!(ids.contains(&FIRE) && ids.contains(&COLD), "{ids:?}");
    assert!(p
        .item
        .modifiers
        .iter()
        .filter(|m| m.unrevealed)
        .all(|m| !m.meets_target));

    // A modifier whose tier the item level does not reach is left out,
    // silently: the same ring at item level 1 starts with none ticked.
    let low = ring("01-start").replace("Item Level: 76", "Item Level: 1");
    app.set_targets(&[]);
    let view = app.grab_text(Some(&low));
    let p = planning(&view);
    assert!(p.targets.is_empty(), "{:?}", chosen(p));
    assert!(!status(&view).1.contains("Dropped"), "{:?}", view.status);
    app.shutdown();
}

#[test]
fn a_grab_of_an_item_with_no_explicit_mods_ticks_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    // The ring's start as a Normal item: its implicit only.
    let normal = "Item Class: Rings\nRarity: Normal\nAmethyst Ring\n--------\nRequires: Level 20\n--------\nItem Level: 76\n--------\n{ Implicit Modifier — Chaos, Resistance }\n+7(7-13)% to Chaos Resistance\n";
    let view = app.grab_text(Some(normal));
    let p = planning(&view);
    assert!(p.item.modifiers.is_empty());
    assert!(p.targets.is_empty() && p.preview.is_none() && !p.can_accept);
    // Positive control: the same base with explicit modifiers ticks them.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(planning(&view).targets.len(), 2);
    app.shutdown();
}

#[test]
fn a_regrab_while_planning_adds_the_new_items_own_mods() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    // The player's own list: fire resistance at T2 or better.
    app.set_targets(&[Target::new(FIRE, Some(2))]);
    // The next item has fire and cold resistance at T3: the chosen fire
    // target stays first, with its own floor, and the item's other
    // modifier follows.
    let view = app.grab_text(Some(&ring("03-whittle-cold")));
    let p = planning(&view);
    let mut want = vec![(FIRE.to_string(), Some(2))];
    want.extend(
        own_targets(&ring("03-whittle-cold"))
            .into_iter()
            .filter(|(id, _)| id != FIRE),
    );
    assert_eq!(chosen(p), want);
    assert!(want.contains(&(COLD.to_string(), Some(3))));
    // Fire at T3 does not meet its T2 floor; the others do.
    let fire = p
        .item
        .modifiers
        .iter()
        .find(|m| m.lines[0].contains("Fire Resistance"))
        .unwrap();
    assert!(!fire.meets_target);
    assert!(p
        .item
        .modifiers
        .iter()
        .filter(|m| !m.lines[0].contains("Fire Resistance"))
        .all(|m| m.meets_target));
    // Unticking still replaces the whole list.
    let view = app.set_targets(&[Target::new(COLD, None)]);
    assert_eq!(chosen(planning(&view)), [(COLD.to_string(), None)]);
    app.shutdown();
}

/// The ring's fire resistance on `02-chaos-fire` (T3) meets the target.
fn fire_meets(p: &ch_app::PlanningView) -> bool {
    p.item
        .modifiers
        .iter()
        .find(|m| m.lines[0].contains("Fire Resistance"))
        .unwrap()
        .meets_target
}

/// The fire essences of rings: Lesser (T7), plain (T5), Greater (T3).
const FIRE_ESSENCES: [&str; 3] = [
    "lesser-essence-of-insulation",
    "essence-of-insulation",
    "greater-essence-of-insulation",
];

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// Baseline, kept: with no usable guaranteed currency, no floor is the best
/// tier the item level reaches, held exactly, as before 1.0.2.
#[test]
fn no_floor_means_the_best_tier_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    // Fire resistance at T3 on the ring; every fire essence blocked.
    app.grab_text(Some(&ring("02-chaos-fire")));
    app.set_craft_blocked(&ids(&FIRE_ESSENCES));
    let view = app.set_targets(&[Target::new(FIRE, None)]);
    let p = planning(&view);
    let best = p
        .choices
        .suffixes
        .iter()
        .find(|c| c.mod_id == FIRE)
        .unwrap()
        .best_tier;
    assert!(best < 3, "the ring's level reaches better than T3");
    assert_eq!(p.targets.len(), 1);
    assert_eq!(p.targets[0].floor, None);
    assert_eq!(p.targets[0].floor_in_force, best);
    assert_eq!(p.targets[0].best_tier, best);
    // T3 is below the best tier, so it does not meet the target...
    assert!(!fire_meets(p));
    // ...and at least T3 it does.
    let view = app.set_targets(&[Target::new(FIRE, Some(3))]);
    let p = planning(&view);
    assert_eq!(
        (p.targets[0].floor, p.targets[0].floor_in_force),
        (Some(3), 3)
    );
    assert!(fire_meets(p));
    // The engine's own meaning of a floor-less target without the flag is
    // unchanged: the best tier.
    let item = ch_app::ch_item::parse(&ring("02-chaos-fire")).unwrap();
    let plan = Engine::shipped()
        .unwrap()
        .plan(&item, &[Target::new(FIRE, None)], &[])
        .unwrap();
    assert_eq!(plan.targets[0].floor, best);
    assert!(!plan.targets[0].flexible);
    app.shutdown();
}

/// A target sent with no floor is "As high as possible": the flexible
/// floor, the tier Greater Essence of Insulation adds (T3), so the ring's
/// T3 fire resistance meets it and the essence routes open.
#[test]
fn set_targets_without_a_floor_is_flexible() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("02-chaos-fire")));
    let view = app.set_targets(&[Target::new(FIRE, None)]);
    let p = planning(&view);
    let best = p.targets[0].best_tier;
    assert!(best < 3);
    assert_eq!(p.targets[0].floor, None, "as chosen: no floor");
    assert_eq!(p.targets[0].floor_in_force, 3);
    assert!(fire_meets(p));
    // The plan is the engine's for the flagged target, with the same
    // floor in force.
    let item = ch_app::ch_item::parse(&ring("02-chaos-fire")).unwrap();
    let plan = Engine::shipped()
        .unwrap()
        .plan(&item, &[Target::flexible(FIRE)], &[])
        .unwrap();
    assert_eq!(plan.targets[0].floor, 3);
    assert!(plan.targets[0].flexible);
    // An explicit floor at the best tier is never lowered.
    let view = app.set_targets(&[Target::new(FIRE, Some(best))]);
    let p = planning(&view);
    assert_eq!(p.targets[0].floor_in_force, best);
    assert!(!fire_meets(p));
    // Greater Essence of Insulation blocked: the plain one's T5.
    app.set_targets(&[Target::new(FIRE, None)]);
    let view = app.set_craft_blocked(&ids(&["greater-essence-of-insulation"]));
    assert_eq!(planning(&view).targets[0].floor_in_force, 5);
    app.shutdown();
}

/// The floor option names the tier "As high as possible" accepts: `(T<best>,
/// T<floor> accepted)` when an essence lowers it, `(T<best>)` when nothing
/// does (no essence, or every one blocked).
#[test]
fn flexible_label_names_the_accepted_tier() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&ring("01-start")));
    let label = |view: &View, id: &str| {
        let p = planning(view);
        p.choices
            .prefixes
            .iter()
            .chain(&p.choices.suffixes)
            .find(|c| c.mod_id == id)
            .unwrap_or_else(|| panic!("no choice {id}"))
            .floors[0]
            .label
            .clone()
    };
    let view = app.get_view();
    let best = planning(&view)
        .choices
        .suffixes
        .iter()
        .find(|c| c.mod_id == FIRE)
        .unwrap()
        .best_tier;
    assert_eq!(
        label(&view, FIRE),
        format!("As high as possible (T{best}, T3 accepted)")
    );
    // A modifier no currency adds: the best tier alone.
    let armour = planning(&view)
        .choices
        .prefixes
        .iter()
        .find(|c| c.mod_id == "prefix-to-armour")
        .map(|c| (c.mod_id.clone(), c.best_tier));
    if let Some((id, b)) = armour {
        assert_eq!(label(&view, &id), format!("As high as possible (T{b})"));
    }
    // Every fire essence blocked: nothing lowers it.
    let view = app.set_craft_blocked(&ids(&FIRE_ESSENCES));
    assert_eq!(label(&view, FIRE), format!("As high as possible (T{best})"));
    app.shutdown();
}

#[test]
fn invalid_targets_are_refused_whole() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // Before any item, targets are refused.
    let view = app.set_targets(&[Target::new(FIRE, None)]);
    assert_eq!(view.craft.mode, CraftMode::None);
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Targets not changed: no item is being planned; grab one first.".to_string()
        )
    );

    app.grab_text(Some(&ring("01-start")));
    let view = app.set_targets(&[Target::new(FIRE, Some(3))]);
    assert_eq!(planning(&view).targets.len(), 1);
    assert_eq!(
        status(&view),
        (StatusKind::Info, "1 target chosen.".to_string())
    );

    // An id the ring cannot roll refuses the whole list: fire stays alone.
    let view = app.set_targets(&[Target::new(COLD, None), Target::new("not-a-modifier", None)]);
    let p = planning(&view);
    assert_eq!(p.targets.len(), 1);
    assert_eq!(p.targets[0].mod_id, FIRE);
    let (kind, text) = status(&view);
    assert_eq!(kind, StatusKind::Error);
    assert_eq!(
        text,
        "Targets not changed: `not-a-modifier` is not a modifier this item can roll."
    );
    // A floor outside the tiers the item level reaches.
    let view = app.set_targets(&[Target::new(COLD, Some(99))]);
    assert_eq!(planning(&view).targets[0].mod_id, FIRE);
    assert!(
        status(&view).1.contains("T99 is not a tier"),
        "{:?}",
        view.status
    );
    // Repeats are dropped, the first kept.
    let view = app.set_targets(&[Target::new(FIRE, None), Target::new(FIRE, Some(3))]);
    let p = planning(&view);
    assert_eq!(p.targets.len(), 1);
    assert_eq!(p.targets[0].floor, None);
    // An empty list clears them.
    let view = app.set_targets(&[]);
    assert!(planning(&view).targets.is_empty());
    assert!(planning(&view).preview.is_none());

    app.shutdown();
    let log = craft_lines(tmp.path());
    assert!(log.contains(&"craft: 1 target".to_string()), "{log:?}");
    assert!(log.contains(&"craft: 0 targets".to_string()), "{log:?}");
    assert!(
        log.contains(
            &"craft: refused: `not-a-modifier` is not a modifier this item can roll".to_string()
        ),
        "{log:?}"
    );
    // No item text reaches the log.
    let all = diag_lines(tmp.path()).join("\n");
    assert!(
        !all.contains("Doom Loop") && !all.contains("Amethyst"),
        "{all}"
    );
}

#[test]
fn targets_plan_a_route_with_odds_in_words() {
    // The odds' forms.
    let known = |h, t| Odds::known(h, t, "weight");
    assert_eq!(
        odds_words(&known(8000, 69500)),
        "~12% (8000 of 69500 weight)"
    );
    assert_eq!(
        odds_words(&known(450, 10000)),
        "~4.5% (450 of 10000 weight)"
    );
    assert_eq!(odds_words(&known(5, 1000)), "under 1% (5 of 1000 weight)");
    assert_eq!(
        odds_words(&Odds::certain(
            true,
            "1 of 1 removable modifiers are not wanted"
        )),
        "certain (1 of 1 removable modifiers are not wanted)"
    );
    assert_eq!(
        odds_words(&Odds::unknown("no weights")),
        "odds unknown: no weights"
    );

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    let view = app.set_targets(&ring_targets());
    let p = planning(&view);
    assert_eq!(status(&view).1, "3 targets chosen.");
    let preview = p.preview.as_ref().expect("a preview with targets");
    let route = preview.route.as_ref().expect("a route for the ring");
    // The engine's first route, and the other one to choose.
    let engine = Engine::shipped().unwrap();
    let ring_item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let plan = engine.plan(&ring_item, &ring_targets(), &[]).unwrap();
    assert_eq!(route.blueprint, plan.routes[0].blueprint);
    assert!(preview.other_routes.iter().any(|r| r.blueprint == WHITTLE));
    assert!(preview.rejected.is_empty());
    assert!(p.can_accept);

    // The whittling route: chaos, whittle, desecrate, reveal. Since 1.0 a
    // ring suffix has only poe2db's placeholder weight, and Craft of Exile
    // 2's stands in for it: the orbs' odds are known and name both sources.
    let view = app.choose_route(WHITTLE);
    // The status line names no blueprint (the diag line names its id).
    assert_eq!(status(&view).1, "Route chosen.");
    let preview = planning(&view).preview.as_ref().unwrap();
    let route = preview.route.as_ref().unwrap();
    assert_eq!(route.name, "Rings: resistances by whittling");
    assert!(route.source.contains("Discord post 10"));
    // The blueprint's notes are not the route's (the route panel shows the
    // targets and the steps instead).
    assert!(serde_json::to_value(route).unwrap().get("notes").is_none());
    let ids: Vec<&str> = route.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["chaos", "whittle", "desecrate", "reveal"]);
    let numbers: Vec<usize> = route.steps.iter().map(|s| s.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    assert_eq!(route.steps[0].instruction, CHAOS_STEP);
    assert_eq!(route.steps[0].uses, ["Chaos Orb"]);
    assert_eq!(route.steps[1].uses, ["Chaos Orb", "Omen of Whittling"]);
    // The odds in short, their basis and sources in the detail.
    assert!(route.steps[0].odds.as_deref().unwrap().starts_with('~'));
    let first = route.steps[0].odds_detail.as_deref().unwrap();
    assert!(
        first.contains("pre-1.0 weights from poe2db fetched 20")
            && first.contains("tier weights from Craft of Exile 2 read 20"),
        "{first}"
    );
    assert_eq!(route.steps[2].odds.as_deref(), Some("odds unknown"));
    let desecrate = route.steps[2].odds_detail.as_deref().unwrap();
    assert!(!desecrate.is_empty(), "the reason stays in the detail");
    assert!(route.steps.iter().all(|s| s.fallback.is_none()));
    assert!(preview.other_routes.iter().all(|r| r.blueprint != WHITTLE));
    // A route the item has not is refused.
    let view = app.choose_route("jewels-three-one-side");
    assert_eq!(
        planning(&view)
            .preview
            .as_ref()
            .unwrap()
            .route
            .as_ref()
            .unwrap()
            .blueprint,
        WHITTLE
    );
    assert_eq!(status(&view).0, StatusKind::Error);
    app.shutdown();
    let log = craft_lines(tmp.path());
    assert!(log.contains(&format!("craft: route {WHITTLE}")), "{log:?}");
}

#[test]
fn choosing_a_route_previews_it_baseline() {
    // Today's behaviour, kept: choosing the whittling route on the ring
    // previews it.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    let view = app.choose_route(WHITTLE);
    let preview = planning(&view).preview.as_ref().unwrap();
    assert_eq!(preview.route.as_ref().unwrap().blueprint, WHITTLE);
}

/// Each route the preview lists, as (number, blueprint).
fn route_numbers(view: &View) -> Vec<(usize, String)> {
    planning(view)
        .preview
        .as_ref()
        .unwrap()
        .routes
        .iter()
        .map(|r| (r.number, r.blueprint.clone()))
        .collect()
}

/// The previewed route's number and blueprint.
fn previewed(view: &View) -> (Option<usize>, String) {
    let preview = planning(view).preview.as_ref().unwrap();
    (
        preview.route_number,
        preview.route.as_ref().unwrap().blueprint.clone(),
    )
}

#[test]
fn route_numbers_stay_with_their_routes() {
    // Every applicable route is listed with a number from 1, in the
    // engine's order, and choosing one moves only which is previewed: the
    // list, its order and its numbers stay as they were.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    let view = app.set_targets(&ring_targets());
    let engine = Engine::shipped().unwrap();
    let ring_item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let plan = engine.plan(&ring_item, &ring_targets(), &[]).unwrap();
    let expected: Vec<(usize, String)> = plan
        .routes
        .iter()
        .enumerate()
        .map(|(i, r)| (i + 1, r.blueprint.clone()))
        .collect();
    assert!(expected.len() >= 2, "{expected:?}");
    assert_eq!(route_numbers(&view), expected);
    assert_eq!(previewed(&view), (Some(1), expected[0].1.clone()));

    // Route 2 is previewed as route 2; the others keep their numbers.
    let view = app.choose_route(&expected[1].1);
    assert_eq!(route_numbers(&view), expected);
    assert_eq!(previewed(&view), (Some(2), expected[1].1.clone()));
    let others: Vec<(usize, String)> = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .other_routes
        .iter()
        .map(|r| (r.number, r.blueprint.clone()))
        .collect();
    let mut without_two = expected.clone();
    without_two.remove(1);
    assert_eq!(others, without_two);

    // Route 2 again changes nothing.
    let again = app.choose_route(&expected[1].1);
    assert_eq!(
        planning(&again).preview,
        planning(&view).preview,
        "choosing route 2 twice"
    );

    // Route 1 is previewed as route 1.
    let view = app.choose_route(&expected[0].1);
    assert_eq!(route_numbers(&view), expected);
    assert_eq!(previewed(&view), (Some(1), expected[0].1.clone()));
}

/// A ring target's text, as the planning list writes it.
fn ring_text(id: &str) -> &'static str {
    match id {
        FIRE => FIRE_TEXT,
        COLD => COLD_TEXT,
        "suffix-to-lightning-resistance" => LIGHTNING_TEXT,
        other => panic!("`{other}` is not a ring target"),
    }
}

/// The engine's whittling route on the ring's start, and the item.
fn whittle_route() -> (ch_app::ch_engine::Route, ch_app::ch_item::Item) {
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&ring("01-start")).unwrap();
    let plan = engine.plan(&item, &ring_targets(), &[]).unwrap();
    let route = plan
        .routes
        .into_iter()
        .find(|r| r.blueprint == WHITTLE)
        .unwrap();
    (route, item)
}

#[test]
fn each_step_names_the_mods_it_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    let view = app.get_view();
    let p = planning(&view);
    let route = p.preview.as_ref().unwrap().route.as_ref().unwrap();
    // Each step line carries the texts of the modifiers the engine says a
    // hit of it may produce, as the planning list writes them, and its
    // instruction names each of them.
    let (engine_route, _) = whittle_route();
    assert_eq!(route.steps.len(), engine_route.steps.len());
    for (line, step) in route.steps.iter().zip(&engine_route.steps) {
        assert_eq!(line.id, step.id);
        let want: Vec<&str> = step.targets.iter().map(|id| ring_text(id)).collect();
        assert!(!want.is_empty(), "{}", line.id);
        assert_eq!(line.targets, want, "{}", line.id);
        for t in &line.targets {
            assert!(
                line.instruction.contains(t.as_str()),
                "{}",
                line.instruction
            );
            assert!(p.targets.iter().any(|c| c.text == *t), "{t}");
        }
    }
    assert_eq!(
        route.steps[0].targets,
        [FIRE_TEXT, COLD_TEXT, LIGHTNING_TEXT]
    );

    // Guiding: the current step names what is still missing. Fire landed,
    // so the whittle step is for cold and lightning.
    app.accept_craft();
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let g = guiding(&view);
    let step = &g.step.as_ref().unwrap().step;
    assert_eq!(step.id, "whittle");
    assert_eq!(step.targets, [COLD_TEXT, LIGHTNING_TEXT]);
    assert_eq!(
        step.instruction,
        "Chaos Orb with Omen of Whittling for +#% to Cold Resistance (suffix) or +#% to Lightning Resistance (suffix)"
    );
    // The history entry says the chaos step as it was shown.
    assert_eq!(g.history[0].instruction, CHAOS_STEP);
    app.shutdown();
}

#[test]
fn a_targeted_step_says_its_currency_side_and_mods() {
    use ch_app::ch_engine::ch_blueprint::Side;
    use ch_app::craft::step_instruction;
    let (route, item) = whittle_route();

    // Not tied to a side: the currency, its omen, then each target with its
    // side. Never the blueprint's text.
    let whittle = route.steps[1].clone();
    assert_eq!(whittle.id, "whittle");
    assert_eq!(whittle.side, None);
    let said = step_instruction(&whittle, &item, &ring_targets());
    assert_eq!(
        said,
        "Chaos Orb with Omen of Whittling for +#% to Fire Resistance (suffix), +#% to Cold Resistance (suffix) or +#% to Lightning Resistance (suffix)"
    );
    assert!(!said.contains(&whittle.say));

    // Tied to a side: the side once, by name.
    let mut tied = whittle.clone();
    tied.side = Some(Side::Suffix);
    assert_eq!(
        step_instruction(&tied, &item, &ring_targets()),
        "Chaos Orb with Omen of Whittling on the suffix side for +#% to Fire Resistance, +#% to Cold Resistance or +#% to Lightning Resistance"
    );

    // One target left (the desecration's last, once two have landed): the
    // Necromancy omen of its side, the bone it resolved to, the side, then
    // that target.
    let last = vec!["suffix-to-lightning-resistance".to_string()];
    let mut desecrate = route.steps[2].clone();
    assert_eq!(desecrate.id, "desecrate");
    desecrate.targets = last.clone();
    let bone = desecrate.action.as_ref().unwrap().name.clone();
    assert_eq!(
        step_instruction(&desecrate, &item, &ring_targets()),
        format!("Use Omen of Dextral Necromancy, then apply the {bone}; the desecrated modifier will be a suffix, for +#% to Lightning Resistance")
    );
    // Tied to the suffix side with none bound: the prefix before them is
    // left out, and each suffix keeps its own text and no side.
    desecrate.side = Some(Side::Suffix);
    desecrate.target = None;
    desecrate.targets = [
        "prefix-to-maximum-mana",
        "suffix-to-cold-resistance",
        "suffix-to-lightning-resistance",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(
        step_instruction(&desecrate, &item, &ring_targets()),
        format!("Use Omen of Dextral Necromancy, then apply the {bone}; the desecrated modifier will be a suffix, for +#% to Cold Resistance or +#% to Lightning Resistance")
    );
    // The reveal names what it reveals into.
    let mut reveal = route.steps[3].clone();
    reveal.targets = last;
    assert_eq!(
        step_instruction(&reveal, &item, &ring_targets()),
        "Reveal at the Well of Souls for +#% to Lightning Resistance (suffix)"
    );
}

#[test]
fn a_step_without_targets_keeps_the_blueprint_text() {
    use ch_app::ch_engine::ch_blueprint::Goal;
    use ch_app::craft::{step_instruction, step_targets};
    let (route, item) = whittle_route();
    let chaos = &route.steps[0];
    assert_eq!(chaos.say, "Chaos Orb until one of the targets lands");
    // Positive control: with its targets, the step is composed.
    let targets = ring_targets();
    assert_eq!(step_instruction(chaos, &item, &targets), CHAOS_STEP);

    // No target left for it: the blueprint's text, and no target line.
    let mut none = chaos.clone();
    none.targets.clear();
    assert_eq!(step_instruction(&none, &item, &targets), chaos.say);
    assert!(step_targets(&none, &item).is_empty());
    // A removal step's targets are only what its binding names: a hit takes
    // a modifier off and places none, so it has no target line. Its text is
    // composed too: the currency and the unwanted modifiers it may take
    // (both of the start's, neither a target), never the blueprint's.
    let mut removal = chaos.clone();
    removal.goal = Goal::RemoveUnwanted;
    let said = step_instruction(&removal, &item, &targets);
    assert!(said.starts_with("Chaos Orb to remove "), "{said}");
    assert!(said.contains("+95(90-104) to maximum Mana"), "{said}");
    assert!(
        said.ends_with("; it takes one modifier at random"),
        "{said}"
    );
    assert!(!said.contains(&chaos.say), "{said}");
    assert!(step_targets(&removal, &item).is_empty());
    // A manual step has no currency to name.
    let mut manual = chaos.clone();
    manual.goal = Goal::Manual;
    manual.action = None;
    assert_eq!(step_instruction(&manual, &item, &targets), chaos.say);
}

/// The Necromancy omens, by the side each makes the desecrated modifier.
const NECROMANCY: [(&str, &str, &str); 2] = [
    (
        "omen-of-sinistral-necromancy",
        "Omen of Sinistral Necromancy",
        "prefix",
    ),
    (
        "omen-of-dextral-necromancy",
        "Omen of Dextral Necromancy",
        "suffix",
    ),
];

/// The magic Heavy Belt `ch-engine`'s relaxation tests read
/// (`crates/ch-engine/tests/items/relax/belt-magic-life.txt`, constructed):
/// maximum Life T2, no suffix.
const MAGIC_BELT: &str = "Item Class: Belts\nRarity: Magic\nAthlete's Heavy Belt\n--------\nRequires: Level 40\n--------\nItem Level: 82\n--------\n{ Implicit Modifier }\nHas 2 Charm Slots \u{2014} Unscalable Value\n--------\n{ Prefix Modifier \"Athlete's\" (Tier: 2) \u{2014} Life }\n+150(140-159) to maximum Life\n";

/// Fire Resistance at floor T3, Cold and Lightning Resistance at T2: the
/// magic belt's list that routes on its Greater Essence of Insulation.
fn magic_belt_targets() -> Vec<Target> {
    [
        ("suffix-to-fire-resistance", 3),
        ("suffix-to-cold-resistance", 2),
        ("suffix-to-lightning-resistance", 2),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, Some(*floor)))
    .collect()
}

/// Where every modifier an orb can roll has a real weight (a belt's
/// suffixes), the odds are a chance, and the line says the weights are from
/// before 1.0.
#[test]
fn known_odds_say_their_weights_are_pre_1_0() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(MAGIC_BELT));
    app.set_targets(&magic_belt_targets());
    let view = app.choose_route("essence-desecrate-double-slam");
    let route = planning(&view).preview.as_ref().unwrap().route.clone();
    let steps = route.expect("the essence route").steps;
    let slam = steps
        .iter()
        .find(|s| s.uses[0] == "Perfect Exalted Orb")
        .unwrap_or_else(|| panic!("no exalt: {steps:?}"));
    assert!(slam.odds.as_deref().unwrap().starts_with('~'));
    let odds = slam.odds_detail.as_deref().unwrap();
    assert!(
        odds.contains(" weight, pre-1.0 weights from poe2db fetched 20"),
        "{odds}"
    );
    app.shutdown();
}

#[test]
fn an_unsided_desecration_names_no_omen_baseline() {
    use ch_app::ch_engine::ch_blueprint::Goal;
    use ch_app::craft::step_instruction;
    // `caster-cast-speed`'s `block` step has no side and no binding: its
    // bone carries no omen, and its instruction names none.
    let engine = Engine::shipped().unwrap();
    let path = app_root()
        .join("crates/ch-engine/tests/items/jewels-weapons/caster-cast-speed/0-start.txt");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let item = ch_app::ch_item::parse(&text).unwrap();
    let targets: Vec<Target> = [
        ("prefix-more-spell-damage", Some(4)),
        ("suffix-increased-critical-hit-chance-for-spells", Some(4)),
        ("desecrated-prefix-increased-elemental-damage", None),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect();
    let plan = engine.plan(&item, &targets, &[]).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "caster-cast-speed")
        .expect("the caster route plans on its start");
    let block = route.steps.iter().find(|s| s.id == "block").unwrap();
    assert_eq!(block.goal, Goal::Desecrate);
    assert_eq!(block.side, None);
    let action = block.action.as_ref().unwrap();
    assert!(action.omens.is_empty(), "{:?}", action.omens);
    let said = step_instruction(block, &item, &targets);
    assert!(!said.contains("Omen"), "{said}");
    assert!(!said.contains("Necromancy"), "{said}");
    assert!(!said.contains("desecrated modifier will be"), "{said}");
}

#[test]
fn every_side_desecration_names_its_necromancy_omen() {
    use ch_app::ch_engine::ch_blueprint::Goal;
    use ch_app::craft::step_instruction;
    let engine = Engine::shipped().unwrap();
    let cases = [
        ("ring", ring("01-start"), ring_targets()),
        ("2P/1S belt", belt("belt-2p1s"), belt_targets()),
        ("magic belt", MAGIC_BELT.to_string(), magic_belt_targets()),
    ];
    let mut checked = 0;
    let mut whittle_checked = false;
    for (what, text, targets) in &cases {
        let item = ch_app::ch_item::parse(text).unwrap();
        let plan = engine.plan(&item, targets, &[]).unwrap();
        assert!(!plan.routes.is_empty(), "{what}: no route");
        for route in &plan.routes {
            for step in route.steps.iter().filter(|s| s.goal == Goal::Desecrate) {
                let Some(action) = &step.action else { continue };
                let Some((_, omen, side)) = NECROMANCY
                    .iter()
                    .find(|(id, _, _)| action.omens.iter().any(|o| o == id))
                else {
                    continue;
                };
                let said = step_instruction(step, &item, targets);
                let at = format!("{what}, {} `{}`", route.blueprint, step.id);
                let start = format!("Use {omen}, then apply the {}", action.name);
                assert!(said.starts_with(&start), "{at}: {said}");
                assert!(
                    said.contains(&format!("the desecrated modifier will be a {side}")),
                    "{at}: {said}"
                );
                // Each target it may place is still named.
                let shown = ch_app::craft::step_targets(step, &item);
                assert!(
                    shown.iter().all(|t| said.contains(t.as_str())),
                    "{at}: {said}"
                );
                if route.blueprint == WHITTLE {
                    assert!(
                        said.starts_with(
                            "Use Omen of Dextral Necromancy, then apply the Preserved Collarbone"
                        ),
                        "{at}: {said}"
                    );
                    whittle_checked = true;
                }
                checked += 1;
            }
        }
    }
    // Positive control: the sets plan side desecrations to check, the
    // whittle's among them.
    assert!(
        whittle_checked,
        "the ring's whittle desecration was not checked"
    );
    assert!(checked >= 3, "only {checked} side desecrations planned");

    // The whittle's desecration, its last target left: the omen, the bone,
    // the side, then the target.
    let (route, item) = whittle_route();
    let mut desecrate = route.steps[2].clone();
    assert_eq!(desecrate.id, "desecrate");
    desecrate.targets = vec!["suffix-to-lightning-resistance".to_string()];
    let bone = desecrate.action.as_ref().unwrap().name.clone();
    assert_eq!(
        step_instruction(&desecrate, &item, &ring_targets()),
        format!("Use Omen of Dextral Necromancy, then apply the {bone}; the desecrated modifier will be a suffix, for +#% to Lightning Resistance")
    );
    // No target left: it ends after the side.
    desecrate.targets.clear();
    assert_eq!(
        step_instruction(&desecrate, &item, &ring_targets()),
        format!("Use Omen of Dextral Necromancy, then apply the {bone}; the desecrated modifier will be a suffix")
    );
}

/// The whittle's desecrate step as the preview shows it, the ring planned
/// with `targets` and `blocked` blocked for this craft.
fn whittle_desecration_line(targets: &[Target], blocked: &[&str]) -> ch_app::StepLineView {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(targets);
    let list: Vec<String> = blocked.iter().map(|id| id.to_string()).collect();
    app.set_craft_blocked(&list);
    let view = app.choose_route(WHITTLE);
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .as_ref()
        .expect("a route for the ring");
    assert_eq!(route.blueprint, WHITTLE);
    let line = route
        .steps
        .iter()
        .find(|s| s.id == "desecrate")
        .expect("the whittle desecrates")
        .clone();
    app.shutdown();
    line
}

#[test]
fn a_mixed_side_whittle_names_both_necromancy_omens() {
    // A suffix and a prefix: the omen is the last target's, which only the
    // guide will know. The preview names both, and each target's side.
    let phys = "prefix-adds-to-physical-damage-to-attacks";
    let targets = vec![Target::new(FIRE, Some(3)), Target::new(phys, None)];
    let line = whittle_desecration_line(&targets, &[]);
    assert!(
        line.instruction.starts_with("Use Omen of Sinistral Necromancy if the last target is a prefix, or Omen of Dextral Necromancy if it is a suffix, then apply the Preserved Collarbone"),
        "{}",
        line.instruction
    );
    assert_eq!(line.targets.len(), 2, "{:?}", line.targets);
    for text in &line.targets {
        let side = if text == FIRE_TEXT {
            "suffix"
        } else {
            "prefix"
        };
        assert!(
            line.instruction.contains(&format!("{text} ({side})")),
            "{}",
            line.instruction
        );
    }
    assert!(
        !line.instruction.contains("will be a"),
        "{}",
        line.instruction
    );
    assert_eq!(line.uses, ["Preserved Collarbone"]);
    assert_eq!(line.fallback, None);
}

/// `Ulaman's` increased Attack Damage while on Low Life, a desecrated ring
/// prefix with one tier.
const ULAMAN_PREFIX: &str = "desecrated-prefix-increased-attack-damage-while-on-low-life";

#[test]
fn desecration_step_names_the_lord_omen() {
    use ch_app::ch_engine::ch_blueprint::Goal;
    use ch_app::craft::{step_instruction, step_targets};
    // The 2P/1S ring (Mana T5, Life T4; Fire Resistance T5) with Ulaman's
    // prefix the one target missing: the last-target desecration names
    // Omen of the Sovereign beside Omen of Sinistral Necromancy, both
    // before the bone.
    let engine = Engine::shipped().unwrap();
    let path = app_root().join("crates/ch-engine/tests/items/lord-omen/ring-2p1s.txt");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let item = ch_app::ch_item::parse(&text).unwrap();
    let ulaman: Vec<Target> = [
        ("prefix-to-maximum-mana", Some(5)),
        ("prefix-to-maximum-life", Some(4)),
        (ULAMAN_PREFIX, Some(1)),
        (FIRE, Some(5)),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect();
    let plan = engine.plan(&item, &ulaman, &[]).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "rare-clean-then-slam")
        .expect("the ring plans rare-clean-then-slam");
    let step = route
        .steps
        .iter()
        .find(|s| s.goal == Goal::Desecrate)
        .expect("the last target is desecrated");
    let action = step.action.as_ref().unwrap();
    let text = step_targets(step, &item);
    assert_eq!(text.len(), 1, "{text:?}");
    assert_eq!(
        step_instruction(step, &item, &ulaman),
        format!(
            "Use Omen of Sinistral Necromancy and Omen of the Sovereign, then apply the {}; the desecrated modifier will be a prefix, for {}",
            action.name, text[0]
        )
    );

    // Baseline: an ordinary prefix in its place takes no lord omen, and the
    // instruction names the Necromancy omen alone.
    let ordinary: Vec<Target> = [
        ("prefix-to-maximum-mana", Some(5)),
        ("prefix-to-maximum-life", Some(4)),
        ("prefix-to-accuracy-rating", Some(3)),
        (FIRE, Some(5)),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect();
    let plan = engine.plan(&item, &ordinary, &[]).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "rare-clean-then-slam")
        .unwrap();
    let step = route
        .steps
        .iter()
        .find(|s| s.goal == Goal::Desecrate)
        .unwrap();
    let said = step_instruction(step, &item, &ordinary);
    assert!(
        said.starts_with("Use Omen of Sinistral Necromancy, then apply the "),
        "{said}"
    );
    assert!(!said.contains("Sovereign"), "{said}");

    // Both Necromancy omens blocked: essence-desecrate-double-slam's plain
    // bone still names the Sovereign, alone, in the ordinary form.
    let necromancy = [
        "omen-of-sinistral-necromancy".to_string(),
        "omen-of-dextral-necromancy".to_string(),
    ];
    let plan = engine.plan(&item, &ulaman, &necromancy).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "essence-desecrate-double-slam")
        .expect("the ring plans essence-desecrate-double-slam");
    let step = route
        .steps
        .iter()
        .find(|s| s.goal == Goal::Desecrate)
        .unwrap();
    let action = step.action.as_ref().unwrap();
    assert_eq!(action.omens, ["omen-of-the-sovereign"]);
    let text = step_targets(step, &item);
    assert_eq!(
        step_instruction(step, &item, &ulaman),
        format!("{} with Omen of the Sovereign for {}", action.name, text[0])
    );

    // The whittle's desecration with a suffix and Ulaman's prefix missing:
    // both Necromancy omens wait for the last target, and the Sovereign
    // waits with Ulaman's prefix.
    let targets = vec![Target::new(FIRE, Some(3)), Target::new(ULAMAN_PREFIX, None)];
    let line = whittle_desecration_line(&targets, &[]);
    assert!(
        line.instruction.starts_with("Use Omen of Sinistral Necromancy if the last target is a prefix, or Omen of Dextral Necromancy if it is a suffix, with Omen of the Sovereign if it is "),
        "{}",
        line.instruction
    );
    assert!(
        line.instruction
            .contains(", then apply the Preserved Collarbone"),
        "{}",
        line.instruction
    );
}

#[test]
fn plain_bone_step_names_no_side() {
    use ch_app::ch_engine::ch_blueprint::Goal;
    use ch_app::craft::{step_instruction, step_targets};
    // Issue #49: a desecration names its bone, its omen and its target, and
    // no side, even when it is tied to one. The 2P/1S ring with Ulaman's
    // prefix missing and both Necromancy omens blocked:
    // essence-desecrate-double-slam's plain bone with Omen of the Sovereign.
    let engine = Engine::shipped().unwrap();
    let path = app_root().join("crates/ch-engine/tests/items/lord-omen/ring-2p1s.txt");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let item = ch_app::ch_item::parse(&text).unwrap();
    let ulaman: Vec<Target> = [
        ("prefix-to-maximum-mana", Some(5)),
        ("prefix-to-maximum-life", Some(4)),
        (ULAMAN_PREFIX, Some(1)),
        (FIRE, Some(5)),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect();
    let necromancy = [
        "omen-of-sinistral-necromancy".to_string(),
        "omen-of-dextral-necromancy".to_string(),
    ];
    let plan = engine.plan(&item, &ulaman, &necromancy).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "essence-desecrate-double-slam")
        .expect("the ring plans essence-desecrate-double-slam");
    let step = route
        .steps
        .iter()
        .find(|s| s.goal == Goal::Desecrate)
        .unwrap();
    let action = step.action.as_ref().unwrap();
    assert_eq!(action.omens, ["omen-of-the-sovereign"]);
    let text = step_targets(step, &item);
    let said = step_instruction(step, &item, &ulaman);
    assert_eq!(
        said,
        format!("{} with Omen of the Sovereign for {}", action.name, text[0])
    );
    assert!(!said.contains(" side"), "{said}");
}

#[test]
fn baseline_chaos_step_keeps_its_side() {
    use ch_app::ch_engine::ch_blueprint::Side;
    use ch_app::craft::step_instruction;
    // Issue #49 drops the side phrase off exalt and desecration steps
    // only: a Chaos Orb step tied to a side still names it.
    let (route, item) = whittle_route();
    let mut tied = route.steps[1].clone();
    assert_eq!(tied.id, "whittle");
    tied.side = Some(Side::Suffix);
    let said = step_instruction(&tied, &item, &ring_targets());
    assert!(
        said.starts_with("Chaos Orb with Omen of Whittling on the suffix side for "),
        "{said}"
    );
}

#[test]
fn a_blocked_necromancy_omen_names_itself_in_the_fallback() {
    // The ring's targets are suffixes: Dextral Necromancy blocked, the
    // plain bone is used, and the fallback says which omen was.
    let line = whittle_desecration_line(&ring_targets(), &["omen-of-dextral-necromancy"]);
    assert_eq!(line.uses, ["Preserved Collarbone"]);
    assert_eq!(
        line.fallback.as_deref(),
        Some("Preserved Collarbone instead of a bone: Omen of Dextral Necromancy blocked")
    );
    assert!(
        line.instruction.starts_with("Preserved Collarbone for "),
        "{}",
        line.instruction
    );
    // Negative control: the other side's omen blocked changes nothing.
    let line = whittle_desecration_line(&ring_targets(), &["omen-of-sinistral-necromancy"]);
    assert_eq!(
        line.uses,
        ["Preserved Collarbone", "Omen of Dextral Necromancy"]
    );
    assert_eq!(line.fallback, None);
}

#[test]
fn the_route_view_drops_the_blueprint_notes() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    let view = app.get_view();
    let p = planning(&view);
    let route = p.preview.as_ref().unwrap().route.as_ref().unwrap();
    // Positive control: the blueprint has notes to drop.
    let (engine_route, _) = whittle_route();
    let notes = engine_route.notes.expect("the whittling blueprint's notes");
    // The route view has no notes field, and the notes' text is nowhere in
    // the view.
    assert!(serde_json::to_value(route).unwrap().get("notes").is_none());
    let sent = serde_json::to_string(&view).unwrap();
    let start: String = notes.chars().take(40).collect();
    assert!(!sent.contains(&start), "{start}");
    // In their place the panel has the chosen targets and the steps with
    // theirs; the name and the source (attribution) stay.
    assert_eq!(p.targets.len(), 3);
    assert!(route.steps.iter().all(|s| !s.targets.is_empty()));
    assert_eq!(route.name, "Rings: resistances by whittling");
    assert!(route.source.contains("Discord post 10"));
    app.shutdown();
}

#[test]
fn blocked_currency_shows_its_fallback() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    // Blocked in Settings: the whittle step falls back to its second way.
    let _ = app.update_settings(&json!({ "blocked_currencies": ["omen-of-whittling"] }));
    let view = app.get_view();
    let p = planning(&view);
    let route = p.preview.as_ref().unwrap().route.as_ref().unwrap();
    let whittle = &route.steps[1];
    assert_eq!(whittle.uses, ["Perfect Exalted Orb"]);
    assert_eq!(
        whittle.fallback.as_deref(),
        Some("Perfect Exalted Orb instead of Chaos Orb: Omen of Whittling blocked")
    );
    // The other steps took their first way.
    assert!(route
        .steps
        .iter()
        .filter(|s| s.id != "whittle")
        .all(|s| s.fallback.is_none()));
    assert_eq!(p.blocked.blocked.len(), 1);
    assert_eq!(p.blocked.blocked[0].name, "Omen of Whittling");
    assert_eq!(p.blocked.blocked[0].from, BlockedFrom::Settings);

    // Negative control: allowed for this craft, the first way is back.
    let view = app.set_craft_blocked(&[]);
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .as_ref()
        .unwrap();
    assert_eq!(route.steps[1].uses, ["Chaos Orb", "Omen of Whittling"]);
    assert!(route.steps[1].fallback.is_none());
    app.shutdown();
}

#[test]
fn craft_override_leaves_the_settings_list() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.update_settings(&json!({ "blocked_currencies": ["divine-orb", "chaos-orb"] }))
        .unwrap();
    app.flush();
    let saved = saved_settings(tmp.path());

    // Not while nothing is planned.
    let view = app.set_craft_blocked(&lines(&["divine-orb"]));
    assert_eq!(status(&view).0, StatusKind::Error);

    app.grab_text(Some(&ring("01-start")));
    let view = app.set_craft_blocked(&lines(&["divine-orb", "omen-of-whittling"]));
    assert_eq!(
        status(&view),
        (StatusKind::Info, "Blocked for this craft: 2.".to_string())
    );
    let b = &planning(&view).blocked;
    let entries: Vec<(&str, BlockedFrom)> =
        b.blocked.iter().map(|e| (e.id.as_str(), e.from)).collect();
    assert_eq!(
        entries,
        [
            ("divine-orb", BlockedFrom::Settings),
            ("omen-of-whittling", BlockedFrom::Craft)
        ]
    );
    assert_eq!(b.blocked[0].name, "Divine Orb");
    let allowed: Vec<&str> = b.allowed.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(allowed, ["chaos-orb"]);
    assert_eq!(b.allowed[0].name, "Chaos Orb");

    // Settings are not changed, in memory or on disk.
    assert_eq!(
        app.get_app_settings().blocked_currencies,
        lines(&["divine-orb", "chaos-orb"])
    );
    app.flush();
    assert_eq!(saved_settings(tmp.path()), saved);

    // A Settings change made meanwhile still reaches the craft, and the
    // craft's own changes hold.
    app.update_settings(
        &json!({ "blocked_currencies": ["divine-orb", "chaos-orb", "exalted-orb"] }),
    )
    .unwrap();
    let view = app.get_view();
    let b = &planning(&view).blocked;
    let ids: Vec<&str> = b.blocked.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["divine-orb", "exalted-orb", "omen-of-whittling"]);
    assert_eq!(b.allowed.len(), 1);

    // An id outside the catalogue is refused, nothing changed.
    let view = app.set_craft_blocked(&lines(&["not-a-crafting-item"]));
    assert_eq!(status(&view).0, StatusKind::Error);
    assert_eq!(planning(&view).blocked.blocked.len(), 3);

    // Another planning grab keeps them; one from refused clears them.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    assert_eq!(planning(&view).blocked.blocked.len(), 3);
    app.grab_text(Some(NOT_ITEM_TEXT));
    let view = app.grab_text(Some(&ring("01-start")));
    let b = &planning(&view).blocked;
    let ids: Vec<&str> = b.blocked.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["divine-orb", "chaos-orb", "exalted-orb"]);
    assert!(b.allowed.is_empty());
    app.shutdown();
    assert!(craft_lines(tmp.path()).contains(&"craft: 2 blocked for this craft".to_string()));
}

#[test]
fn no_route_says_why_each_blueprint_was_rejected() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    // With Chaos Orbs and Orbs of Annulment blocked no ring route has a
    // first step (the state-ordered ones, which clean the suffix side with
    // an annulment, included).
    let view = app.set_craft_blocked(&lines(&["chaos-orb", "orb-of-annulment"]));
    let p = planning(&view);
    let preview = p.preview.as_ref().unwrap();
    assert!(preview.route.is_none());
    assert!(preview.other_routes.is_empty());
    assert!(!p.can_accept);
    // Blocked currencies, not a floor an essence misses: nothing to lower.
    assert!(preview.relaxation.is_none(), "{:?}", preview.relaxation);
    let engine = Engine::shipped().unwrap();
    assert_eq!(preview.rejected.len(), engine.blueprints().len());
    for r in &preview.rejected {
        assert!(!r.name.is_empty() && !r.reason.is_empty(), "{r:?}");
        assert_eq!(
            r.name,
            *engine
                .blueprint(&r.blueprint)
                .unwrap()
                .blueprint()
                .name
                .get_ref()
        );
    }
    let whittle = preview
        .rejected
        .iter()
        .find(|r| r.blueprint == WHITTLE)
        .unwrap();
    assert_eq!(whittle.reason, "step `chaos`: every alternative is blocked");
    let jewels = preview
        .rejected
        .iter()
        .find(|r| r.blueprint == "jewels-three-one-side")
        .unwrap();
    assert_eq!(jewels.reason, "not a blueprint for Rings");

    // Nothing to start.
    let view = app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Planning);
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Craft not started: no route reaches these targets.".to_string()
        )
    );
    app.shutdown();
}

/// Fire, Cold and Lightning Resistance on the magic belt, fire at `fire`,
/// the others at T2.
fn belt_resistances(fire: u32) -> Vec<Target> {
    let mut list = magic_belt_targets();
    list[0].floor = Some(fire);
    list[1].floor = Some(2);
    list[2].floor = Some(2);
    list
}

#[test]
fn no_route_shows_the_tier_relaxation() {
    // The magic belt with its three resistances at T2: no route, since the
    // belt's best fire essence (Greater Essence of Insulation) adds T3. The
    // planning view proposes lowering fire to T3, and nothing starts yet.
    // The Regal Orbs are blocked: since 1.0.2 one finishes this belt.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(MAGIC_BELT));
    app.set_craft_blocked(&ids(&["perfect-regal-orb", "greater-regal-orb", "regal-orb"]));
    let view = app.set_targets(&belt_resistances(2));
    let p = planning(&view);
    let preview = p.preview.as_ref().unwrap();
    assert!(preview.route.is_none());
    assert!(!preview.rejected.is_empty());
    assert!(!p.can_accept);
    let relax = preview.relaxation.as_ref().expect("a relaxation");
    assert!(
        relax
            .text
            .starts_with(&format!("Lower {FIRE_TEXT} from T2 to T3")),
        "{}",
        relax.text
    );
    assert!(
        relax.text.contains("Greater Essence of Insulation"),
        "{}",
        relax.text
    );
    assert!(relax.text.contains("unlocks a route"), "{}", relax.text);
    assert_eq!(relax.mod_id, FIRE);
    assert_eq!((relax.from, relax.to), (2, 3));
    assert_eq!(relax.currency, "Greater Essence of Insulation");
    // The targets are untouched until the player accepts.
    assert_eq!(chosen(p)[0], (FIRE.to_string(), Some(2)));
    app.shutdown();
}

#[test]
fn accepting_the_relaxation_previews_a_route() {
    // Accepting is an ordinary `set_targets` with fire at T3: a route
    // through the essence, and no proposal any more.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(MAGIC_BELT));
    app.set_targets(&belt_resistances(2));
    let view = app.set_targets(&belt_resistances(3));
    let p = planning(&view);
    let preview = p.preview.as_ref().unwrap();
    assert!(preview.relaxation.is_none(), "{:?}", preview.relaxation);
    assert!(p.can_accept);
    let route = preview.route.as_ref().expect("a route");
    assert!(
        route
            .steps
            .iter()
            .any(|s| s.uses.iter().any(|u| u == "Greater Essence of Insulation")),
        "{:?}",
        route.steps
    );
    app.shutdown();
}

/// The state-ordered route whose reveal comes before a same-side exalt on
/// the relaxed magic belt: the essence (fire), a suffix desecration (cold),
/// its reveal, then a Perfect Exalted Orb on the suffix side.
const DOUBLE_SLAM: &str = "essence-desecrate-double-slam";

/// The relaxed magic belt's preview of `blueprint`: its step lines.
fn magic_belt_steps(blueprint: &str) -> Vec<ch_app::StepLineView> {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(MAGIC_BELT));
    app.set_targets(&belt_resistances(3));
    let view = app.choose_route(blueprint);
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .clone()
        .expect("a route for the relaxed belt");
    assert_eq!(route.blueprint, blueprint);
    app.shutdown();
    route.steps
}

#[test]
fn no_blocker_line_on_a_last_desecration_baseline() {
    // `magic-augment-essence` desecrates last: its reveal is followed by
    // nothing on that side, so no step names a blocker.
    let steps = magic_belt_steps("magic-augment-essence");
    assert!(
        steps.iter().any(|s| s.id.contains("reveal")),
        "a reveal: {steps:?}"
    );
    for s in &steps {
        assert_eq!(s.blocker, None, "{}", s.id);
    }
}

#[test]
fn reveal_step_names_the_blocker_with_before_and_after() {
    use ch_app::craft::{blocker_line, odds_percent};
    let steps = magic_belt_steps(DOUBLE_SLAM);
    let ids: Vec<&str> = steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["essence", "desecrate", "reveal", "side-slam"]);

    // The engine's advice, in the step odds' percent forms.
    let engine = Engine::shipped().unwrap();
    let magic = ch_app::ch_item::parse(MAGIC_BELT).unwrap();
    let advice = engine
        .blocker_advice(&magic, &belt_resistances(3), &[], DOUBLE_SLAM)
        .unwrap()
        .expect("advice at the reveal");
    let before = odds_percent(&advice.before);
    let after = odds_percent(&advice.picks[0].after);
    assert!(
        before.starts_with('~') && after.starts_with('~'),
        "{before} {after}"
    );
    assert_ne!(before, after);
    // Where the weights both chances count come from: the chance's data,
    // which its basis says in words.
    let Odds::Known { basis, weights, .. } = &advice.before else {
        panic!("a known chance: {:?}", advice.before);
    };
    let poe2db = weights.poe2db.as_ref().expect("poe2db's weights");
    let fetched = &poe2db.fetched;
    assert!(fetched.starts_with("20"), "{fetched}");
    let mut source = format!("pre-1.0 weights from poe2db fetched {fetched}");
    assert!(basis.contains(&source), "{basis}");
    for other in &weights.overrides {
        source += &format!("; weights from {} read {}", other.name, other.read);
    }
    if weights.estimate {
        source += ", some of them an estimate";
    }

    let line = steps[2]
        .blocker
        .as_deref()
        .expect("the reveal's blocker line");
    assert_eq!(line, blocker_line(&advice));
    assert_eq!(
        line,
        format!(
            "If {COLD_TEXT} is not offered, take +# to Strength and Dexterity or +# to Strength and Intelligence (keeps out +# to Strength): the suffix exalt's chance of a target goes from {before} to {after} ({source})"
        )
    );
    // Every other step has none.
    for s in steps.iter().filter(|s| s.id != "reveal") {
        assert_eq!(s.blocker, None, "{}", s.id);
    }

    // Guiding: the essence lands fire, the desecration leaves an unrevealed
    // suffix; the reveal, now the current step, carries the same line, and
    // the steps before it none.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(MAGIC_BELT));
    app.set_targets(&belt_resistances(3));
    app.choose_route(DOUBLE_SLAM);
    let view = app.accept_craft();
    let current = |view: &View| guiding(view).step.clone().expect("a current step").step;
    let step = current(&view);
    assert_eq!(step.id, "essence");
    assert_eq!(step.blocker, None);
    let view = app.grab_text(Some(&belt("belt-magic-essence")));
    let step = current(&view);
    assert_eq!(step.id, "desecrate", "{:?}", guiding(&view).history);
    assert_eq!(step.blocker, None);
    let view = app.grab_text(Some(&belt("belt-magic-desecrated")));
    let step = current(&view);
    assert_eq!(step.id, "reveal", "{:?}", guiding(&view).history);
    assert_eq!(step.blocker.as_deref(), Some(line));
    app.shutdown();
}

#[test]
fn blocker_line_says_once_where_its_weights_come_from() {
    use ch_app::ch_data::{CountedSource, Poe2dbWeights, WeightSources};
    use ch_app::ch_engine::ch_blueprint::Side;
    use ch_app::ch_engine::{BlockerAdvice, BlockerMod, BlockerPick};
    use ch_app::craft::blocker_line;
    const POE2DB: &str = "pre-1.0 weights from poe2db fetched 2026-12-17";
    const OVERRIDE: &str = "weights from Test Source read 2026-12-18";
    let of_poe2db = |pre_1_0| WeightSources {
        poe2db: Some(Poe2dbWeights {
            fetched: "2026-12-17".into(),
            pre_1_0,
        }),
        ..Default::default()
    };
    let poe2db = of_poe2db(true);
    let other = WeightSources {
        overrides: vec![CountedSource {
            name: "Test Source".into(),
            read: "2026-12-18".into(),
            patched: false,
        }],
        ..Default::default()
    };
    let named = |text: &str| BlockerMod {
        mod_id: text.to_string(),
        lines: vec![text.to_string()],
    };
    let line = |before: &Odds, afters: &[&Odds]| {
        blocker_line(&BlockerAdvice {
            step: "reveal".to_string(),
            position: 2,
            target: Some(named("Target")),
            side: Side::Suffix,
            exalt_step: "slam".to_string(),
            exalt_position: 3,
            before: before.clone(),
            picks: ["A", "B", "C"]
                .iter()
                .zip(afters)
                .map(|(m, after)| BlockerPick {
                    mods: vec![named(m)],
                    keeps_out: Vec::new(),
                    after: (*after).clone(),
                })
                .collect(),
        })
    };
    // The basis text is made different on purpose: the line reads the data.
    let weighed = |hits, source: &WeightSources| {
        Odds::known(hits, 100, &format!("weight, counted {hits}")).with_weights(source.clone())
    };
    let start = "If Target is not offered, take A: the suffix exalt's chance of a target goes from";
    let (low, mid, high) = (
        weighed(10, &poe2db),
        weighed(20, &poe2db),
        weighed(30, &poe2db),
    );
    let certain = Odds::certain(true, "the pool holds only targets, each tier counting");
    let none = Odds::certain(false, "no target is in the pool");

    // Two picks that count the same weights: said once, after the last one.
    assert_eq!(
        line(&low, &[&high, &mid]),
        format!("{start} ~10% to ~30%; else B: from ~10% to ~20% ({POE2DB})")
    );
    // On a class that came with 1.0 they are not from before it.
    let since = weighed(30, &of_poe2db(false));
    assert_eq!(
        line(&none, &[&since]),
        format!("{start} no chance to ~30% (weights from poe2db fetched 2026-12-17)")
    );
    // One chance from weights is enough, whichever it is.
    assert_eq!(
        line(&low, &[&certain]),
        format!("{start} ~10% to certain ({POE2DB})")
    );
    assert_eq!(
        line(&none, &[&high]),
        format!("{start} no chance to ~30% ({POE2DB})")
    );
    // Two sources, each once, in the order the line counts them.
    assert_eq!(
        line(&low, &[&weighed(30, &other), &mid]),
        format!("{start} ~10% to ~30%; else B: from ~10% to ~20% ({POE2DB}; {OVERRIDE})")
    );
    // Both in one chance, one of its weights flagged: said once, with the
    // flag at the end.
    let both = WeightSources {
        estimate: true,
        ..poe2db.and(&other)
    };
    assert_eq!(
        line(&low, &[&weighed(30, &both), &weighed(20, &other)]),
        format!(
            "{start} ~10% to ~30%; else B: from ~10% to ~20% \
             ({POE2DB}; {OVERRIDE}, some of them an estimate)"
        )
    );
    // No chance counts a weight: nothing to say.
    assert_eq!(
        line(&none, &[&certain]),
        format!("{start} no chance to certain")
    );
    // A count of something else is not a count of weights.
    let modifiers = Odds::known(1, 4, "modifiers, each equally likely");
    assert_eq!(
        line(&none, &[&modifiers]),
        format!("{start} no chance to ~25%")
    );
    // An unknown chance stays in words and adds no source.
    assert_eq!(
        line(&low, &[&Odds::unknown("no real weight")]),
        format!("{start} ~10% to odds unknown ({POE2DB})")
    );
}

/// The rings as their class file holds them, no override applied, with an
/// override (an invented weight, from an invented source) for every tier
/// of cast speed, poe2db's placeholders.
fn rings_with_test_rows() -> ch_app::ch_data::ClassData {
    use ch_app::ch_data::{ClassData, WeightOverride, EMBEDDED_CLASSES};
    let (_, text) = EMBEDDED_CLASSES
        .iter()
        .find(|(file, _)| *file == "classes/rings.json")
        .expect("the rings' class file");
    let mut rings: ClassData = serde_json::from_str(text).unwrap();
    let rows: Vec<WeightOverride> = rings
        .find_mod("suffix-increased-cast-speed")
        .unwrap()
        .tiers_on("all")
        .iter()
        .map(|t| WeightOverride {
            class: "Rings".into(),
            variant: "all".into(),
            mod_id: "suffix-increased-cast-speed".into(),
            tier: t.tier,
            weight: 600,
            source: "Test Source".into(),
            url: "https://example.invalid/rings".into(),
            read: "2026-12-18".into(),
            poe2db: 1,
            estimate: false,
            patch: None,
        })
        .collect();
    rings.apply_overrides(&[], &rows).unwrap();
    rings
}

/// Two chances on the same override source that count a different number
/// of its tiers (the rings' suffixes at two item levels).
fn two_counts_of_one_source() -> (Odds, Odds) {
    let rings = rings_with_test_rows();
    let at = |level| {
        rings
            .add_pool("all", level, &[ch_app::ch_data::Kind::Suffix], &[], None)
            .odds(COLD, 1)
    };
    (at(82), at(30))
}

/// What made the line say one source twice, when it compared the text
/// after the weight count, and what stays: each chance's basis counts the
/// source's tiers in its own pool, so the two texts differ.
#[test]
fn basis_counts_one_source_per_pool_baseline() {
    let (before, after) = two_counts_of_one_source();
    let text = |odds: &Odds| match odds {
        Odds::Known { basis, .. } => basis.clone(),
        other => panic!("a known chance: {other:?}"),
    };
    let (before, after) = (text(&before), text(&after));
    assert!(before.contains("5 of "), "{before}");
    assert!(after.contains("2 of "), "{after}");
    for basis in [&before, &after] {
        assert!(
            basis.contains("tier weights from Test Source read 2026-12-18"),
            "{basis}"
        );
    }
    let source = |basis: &str| basis.split_once(" weight, ").unwrap().1.to_string();
    assert_ne!(source(&before), source(&after));
}

/// The line reads the chances' sources as data: one source counted in
/// two pools, with a different number of its tiers in each, is said once.
#[test]
fn blocker_line_names_each_weight_source_once() {
    use ch_app::ch_engine::ch_blueprint::Side;
    use ch_app::ch_engine::{BlockerAdvice, BlockerMod, BlockerPick};
    use ch_app::craft::blocker_line;
    let (before, after) = two_counts_of_one_source();
    let poe2db = before.weights().unwrap().poe2db.clone().expect("poe2db's");
    assert_eq!(Some(&poe2db), after.weights().unwrap().poe2db.as_ref());
    let fetched = poe2db.fetched;
    let named = |text: &str| BlockerMod {
        mod_id: text.to_string(),
        lines: vec![text.to_string()],
    };
    let line = blocker_line(&BlockerAdvice {
        step: "reveal".to_string(),
        position: 2,
        target: Some(named("Target")),
        side: Side::Suffix,
        exalt_step: "slam".to_string(),
        exalt_position: 3,
        before,
        picks: vec![BlockerPick {
            mods: vec![named("A")],
            keeps_out: Vec::new(),
            after,
        }],
    });
    assert_eq!(
        line.matches("from Test Source read 2026-12-18").count(),
        1,
        "{line}"
    );
    assert!(
        line.ends_with(&format!(
            "(pre-1.0 weights from poe2db fetched {fetched}; \
             weights from Test Source read 2026-12-18)"
        )),
        "{line}"
    );
}

/// The shipped route that swaps a full side's throwaway for Essence of
/// Hysteria's modifier (`ch-engine`'s `tests/essence_swap.rs`).
const ESSENCE_SWAP: &str = "fractured-essence-swap";
const MANA_REGEN: &str = "suffix-increased-mana-regeneration-rate";

/// `ch-engine`'s essence swap ring (`tests/items/`, copied): its suffixes
/// a fractured Fire Resistance, an unrevealed desecrated suffix and
/// Dexterity; or the Dusk Ring, with the fractured one and Dexterity.
fn swap_ring(name: &str) -> String {
    belt(name)
}

/// The essence swap route's step lines on `item` with `list`.
fn essence_swap_steps(item: &str, list: &[Target]) -> Vec<ch_app::StepLineView> {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&swap_ring(item)));
    app.set_targets(list);
    let view = app.choose_route(ESSENCE_SWAP);
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .clone()
        .unwrap_or_else(|| panic!("no route: {:?}", planning(&view).preview));
    assert_eq!(route.blueprint, ESSENCE_SWAP);
    app.shutdown();
    route.steps
}

#[test]
fn essence_swap_step_names_its_removal_and_survival() {
    // Mana T5 on the ring's prefixes, Hysteria's Mana Regeneration Rate T2
    // and a desecrated suffix: the essence first, its add certain.
    let list = vec![
        Target::new("prefix-to-maximum-mana", Some(5)),
        Target::new(MANA_REGEN, Some(2)),
        Target::new("desecrated-suffix-to-cold-and-chaos-resistances", None),
    ];
    let steps = essence_swap_steps("ring-essence-swap", &list);
    let essence = &steps[0];
    assert_eq!(essence.id, "essence");
    assert_eq!(essence.uses, ["Essence of Hysteria"]);
    let said = &essence.instruction;
    assert!(said.starts_with("Essence of Hysteria for "), "{said}");
    assert!(said.contains("Mana Regeneration Rate"), "{said}");
    // What it can remove, by its text on the item, and the fractured one.
    assert!(
        said.contains(
            "it removes the unrevealed desecrated suffix or +10(9-12) to Dexterity, one at random"
        ),
        "{said}"
    );
    assert!(
        said.contains("+23(21-25)% to Fire Resistance is fractured and stays"),
        "{said}"
    );

    // The survival line, each outcome followed by the instruction of the
    // step the engine names for it.
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&swap_ring("ring-essence-swap")).unwrap();
    let started = engine.start(ESSENCE_SWAP, &item, &list, &[]).unwrap();
    let survival = started.route.steps[0]
        .swap
        .as_ref()
        .and_then(|s| s.survival.as_ref())
        .expect("the engine's survival");
    let stays = survival.stays.as_deref().unwrap();
    let goes = survival.goes.as_deref().unwrap();
    assert_eq!(
        (stays.id.as_str(), goes.id.as_str()),
        ("reveal-last", "remove")
    );
    let line = essence.survival.as_deref().expect("a survival line");
    assert!(line.contains("1 in 2"), "{line}");
    assert!(line.contains("unrevealed desecrated suffix"), "{line}");
    let stays_at = line.find("If it stays, ").expect("If it stays,");
    let goes_at = line.find("If it goes, ").expect("If it goes,");
    assert!(stays_at < goes_at, "{line}");
    let stays_said = &line[stays_at + "If it stays, ".len()..goes_at];
    let goes_said = &line[goes_at + "If it goes, ".len()..];
    let stays_instruction = ch_app::craft::step_instruction(stays, &item, &list);
    assert!(
        stays_said.starts_with(&stays_instruction),
        "{stays_said} / {stays_instruction}"
    );
    assert!(stays_said.contains("Cold and Chaos"), "{stays_said}");
    // On "goes" the annulment confined to the suffixes: Dextral, what it
    // removes on the item the swap left, its chance of sparing the
    // essence's modifier, and the re-plan if it takes it.
    assert!(
        goes_said.starts_with(
            "Orb of Annulment with Omen of Dextral Annulment to remove +10(9-12) to Dexterity"
        ),
        "{goes_said}"
    );
    assert!(
        goes_said.contains("spares #% increased Mana Regeneration Rate 1 in 2"),
        "{goes_said}"
    );
    assert!(
        goes_said.contains("the route re-plans when the item is read again"),
        "{goes_said}"
    );
    // No other step carries one.
    for s in &steps[1..] {
        assert_eq!(s.survival, None, "{}", s.id);
    }

    // The Dusk Ring: one ordinary suffix beside the fractured one, so the
    // removal is certain and nothing survives or not.
    let dusk = vec![
        Target::new("prefix-to-maximum-mana", Some(5)),
        Target::new(MANA_REGEN, Some(2)),
    ];
    let steps = essence_swap_steps("dusk-ring-essence-swap", &dusk);
    let essence = &steps[0];
    assert_eq!(essence.id, "essence");
    assert!(
        essence
            .instruction
            .contains("it removes +10(9-12) to Dexterity; +23(21-25)% to Fire Resistance is fractured and stays"),
        "{}",
        essence.instruction
    );
    assert_eq!(essence.survival, None);

    // Control: a route without an essence swap carries no survival line.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    let view = app.get_view();
    let route = planning(&view)
        .preview
        .as_ref()
        .unwrap()
        .route
        .clone()
        .unwrap();
    assert!(route.steps.iter().all(|s| s.survival.is_none()));
    app.shutdown();
}

/// The side-only recovery loop (1.0.2): on the recovery ring Essence of
/// Hysteria's removal may take the revealed desecrated target, 1 in 2. The
/// route follows that miss (the side's annulment, then the bone), so its
/// chance is the engine's, not `chance unknown`, and the essence step says
/// its risk. The control: the same targets on the swap ring, whose removal
/// takes no target, keep a certain essence step with no risk line.
#[test]
fn side_recovery_route_shows_its_chance() {
    let list = vec![
        Target::new("suffix-to-fire-resistance", Some(5)),
        Target::new(MANA_REGEN, Some(2)),
        Target::new("desecrated-suffix-to-cold-and-chaos-resistances", None),
    ];
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&swap_ring("ring-side-recovery")));
    app.set_targets(&list);
    let view = app.choose_route(ESSENCE_SWAP);
    app.shutdown();
    let route = planning(&view)
        .preview
        .as_ref()
        .and_then(|p| p.route.clone())
        .unwrap_or_else(|| panic!("no route: {:?}", planning(&view).preview));
    assert_eq!(route.blueprint, ESSENCE_SWAP);
    assert_ne!(route.chance, "chance unknown", "{:?}", route.chance_detail);
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&swap_ring("ring-side-recovery")).unwrap();
    let started = engine.start(ESSENCE_SWAP, &item, &list, &[]).unwrap();
    assert!(started.route.chance.chance.is_some());
    assert_eq!(route.chance, ch_app::craft::chance_short(&started.route));
    let essence = &route.steps[0];
    assert_eq!(essence.id, "essence");
    let risk = essence.risk.as_deref().expect("the swap's risk line");
    assert!(risk.contains("1 in 2"), "{risk}");
    assert!(risk.contains("Cold and Chaos"), "{risk}");

    // The control: the swap ring's removal may take the unrevealed suffix
    // or Dexterity, neither a target, so the essence step has no risk.
    let steps = essence_swap_steps(
        "ring-essence-swap",
        &[
            Target::new("prefix-to-maximum-mana", Some(5)),
            Target::new(MANA_REGEN, Some(2)),
            Target::new("desecrated-suffix-to-cold-and-chaos-resistances", None),
        ],
    );
    assert_eq!(steps[0].id, "essence");
    assert_eq!(steps[0].risk, None);
}

#[test]
fn refused_item_says_why() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = start(tmp.path(), &shell);

    // A corrupted ring: the engine's refusal.
    let corrupted = format!("{}\n--------\nCorrupted", ring("01-start").trim_end());
    let view = app.grab_text(Some(&corrupted));
    assert_eq!(view.craft.mode, CraftMode::Refused);
    assert_eq!(view.craft.refusal.as_deref(), Some("the item is corrupted"));
    assert!(view.craft.planning.is_none() && view.craft.guiding.is_none());
    // The grab itself is kept, as M3 keeps it.
    assert!(view.grab.as_ref().unwrap().looks_like_item);

    // Text that is not an item copied with Ctrl+Alt+C.
    let view = app.grab_text(Some(NOT_ITEM_TEXT));
    assert_eq!(
        view.craft.refusal.as_deref(),
        Some("the text is not an item copied with Ctrl+Alt+C in the game")
    );
    // The invented gloves have no modifier headers.
    let view = app.grab_text(Some(ITEM_TEXT));
    assert_eq!(
        view.craft.refusal.as_deref(),
        Some("the item text has no modifier headers, so no tiers")
    );

    // Commands are refused with the reason, and change nothing.
    let view = app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Refused);
    assert_eq!(
        status(&view).1,
        "Craft not started: no item is being planned; grab one first."
    );
    // A plannable grab plans.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(view.craft.mode, CraftMode::Planning);
    assert!(view.craft.refusal.is_none());
    app.shutdown();
    assert!(craft_lines(tmp.path())
        .contains(&"craft: refused: no item is being planned; grab one first".to_string()));
}

#[test]
fn accept_starts_the_guide_on_the_previewed_route() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    let planning_odds = planning(&app.get_view())
        .preview
        .as_ref()
        .and_then(|p| p.route.as_ref())
        .map(|r| r.steps[0].odds.clone())
        .unwrap();
    let planning_odds_detail = planning(&app.get_view())
        .preview
        .as_ref()
        .and_then(|p| p.route.as_ref())
        .map(|r| r.steps[0].odds_detail.clone())
        .unwrap();
    let view = app.accept_craft();
    assert_eq!(
        status(&view),
        (StatusKind::Info, "Craft started.".to_string())
    );
    let g = guiding(&view);
    assert_eq!(g.blueprint, WHITTLE);
    assert_eq!(g.route_name, "Rings: resistances by whittling");
    assert_eq!(g.status, GuideStatusView::Active);
    assert!(g.history.is_empty() && g.reasons.is_empty());
    assert_eq!(g.item.name.as_deref(), Some("Doom Loop"));
    let step = g.step.as_ref().unwrap();
    assert_eq!((step.step.id.as_str(), step.step.number), ("chaos", 1));
    assert_eq!(step.try_number, 1);
    assert_eq!(step.step.uses, ["Chaos Orb"]);
    assert_eq!(
        step.step.odds.as_deref(),
        planning_odds.as_deref(),
        "the guide says the previewed step's odds"
    );
    assert_eq!(step.step.odds_detail, planning_odds_detail);
    assert!(step
        .step
        .odds_detail
        .as_deref()
        .unwrap()
        .contains("tier weights from Craft of Exile 2 read"));
    // The next step by its composed instruction, never the blueprint's text.
    assert_eq!(
        step.on_hit,
        "On a hit: Chaos Orb with Omen of Whittling for +#% to Fire Resistance (suffix), +#% to Cold Resistance (suffix) or +#% to Lightning Resistance (suffix)"
    );
    assert_eq!(step.on_miss, "On a miss: this step again");

    // Planning commands wait for the craft to end.
    let view = app.set_targets(&[]);
    assert_eq!(view.craft.mode, CraftMode::Guiding);
    assert_eq!(
        status(&view).1,
        "Targets not changed: a craft is in progress; end it first."
    );
    let view = app.accept_craft();
    assert_eq!(status(&view).0, StatusKind::Error);
    app.shutdown();
    let log = craft_lines(tmp.path());
    assert!(
        log.contains(&format!("craft: accepted {WHITTLE}")),
        "{log:?}"
    );
}

#[test]
fn regrab_hit_advances_the_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::with_clipboard(&ring("02-chaos-fire"));
    let app = whittle_planned(tmp.path(), &shell);
    app.accept_craft();
    // From the hotkey, as in the game.
    app.hotkey_pressed();
    let view = app.get_view();
    let g = guiding(&view);
    assert_eq!(g.history.len(), 1);
    let h = &g.history[0];
    assert_eq!(
        (h.number, h.step.as_str(), h.result),
        (1, "chaos", OutcomeWord::Hit)
    );
    assert_eq!(h.instruction, CHAOS_STEP);
    // The summary carries no word; the status line says it once.
    assert_eq!(h.summary, "gained +#% to Fire Resistance (T3)");
    assert_eq!(
        status(&view),
        (StatusKind::Info, format!("Hit: {}.", h.summary))
    );
    let step = g.step.as_ref().unwrap();
    assert_eq!((step.step.id.as_str(), step.step.number), ("whittle", 2));
    assert_eq!(step.try_number, 1);
    assert_eq!(
        step.on_hit,
        "On a hit: this step again until its condition holds, then use Omen of Dextral Necromancy, then apply the Preserved Collarbone; the desecrated modifier will be a suffix, for +#% to Cold Resistance or +#% to Lightning Resistance"
    );
    // The item now is the one grabbed, its fire resistance a target met.
    let fire = g
        .item
        .modifiers
        .iter()
        .find(|m| m.lines[0].contains("Fire Resistance"))
        .unwrap();
    assert!(fire.meets_target);
    assert_eq!(shell.rec().beeps, 0);
    app.shutdown();
    assert!(craft_lines(tmp.path()).contains(&"craft: hit at chaos".to_string()));
}

#[test]
fn regrab_miss_repeats_and_counts_the_try() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    app.accept_craft();
    // Fire resistance at T5, below the T3 floor.
    let view = app.grab_text(Some(&ring("06-chaos-below-floor")));
    let g = guiding(&view);
    assert_eq!(g.status, GuideStatusView::Active);
    let h = &g.history[0];
    assert_eq!(h.result, OutcomeWord::Miss);
    assert_eq!(h.summary, "+#% to Fire Resistance (T5) below its floor T3");
    let step = g.step.as_ref().unwrap();
    assert_eq!(step.step.id, "chaos");
    assert_eq!(step.try_number, 2);
    // The next try lands it: on to whittling, the history oldest first.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let g = guiding(&view);
    let results: Vec<OutcomeWord> = g.history.iter().map(|h| h.result).collect();
    assert_eq!(results, [OutcomeWord::Miss, OutcomeWord::Hit]);
    assert_eq!(g.step.as_ref().unwrap().step.id, "whittle");
    assert_eq!(g.step.as_ref().unwrap().try_number, 1);
    app.shutdown();
    let log = craft_lines(tmp.path());
    assert!(log.contains(&"craft: miss at chaos".to_string()), "{log:?}");
}

#[test]
fn unexpected_change_offers_plan_again() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    app.accept_craft();
    // Two targets at once from one Chaos Orb: not what the step does.
    let view = app.grab_text(Some(&ring("03-whittle-cold")));
    let g = guiding(&view);
    assert_eq!(g.status, GuideStatusView::Replan);
    assert!(g.step.is_none());
    assert!(!g.reasons.is_empty());
    let h = &g.history[0];
    assert_eq!(h.result, OutcomeWord::Unexpected);
    assert!(!h.summary.starts_with("Unexpected"), "{}", h.summary);
    assert_eq!(status(&view).1, format!("Unexpected: {}.", h.summary));
    assert!(
        h.summary.contains(&g.reasons[0]),
        "{} / {:?}",
        h.summary,
        g.reasons
    );
    assert_eq!(status(&view).0, StatusKind::Error);
    // Another grab is not a step's result now.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    assert_eq!(guiding(&view).history.len(), 1);
    assert!(
        status(&view).1.starts_with("Not a step result: "),
        "{:?}",
        view.status
    );

    // Ending the craft plans again from the latest item, targets kept.
    let view = app.end_craft();
    let p = planning(&view);
    assert_eq!(p.targets.len(), 3);
    let cold = p
        .item
        .modifiers
        .iter()
        .find(|m| m.lines[0].contains("Cold Resistance"));
    assert!(cold.is_some(), "the latest item is 03");
    assert!(p.can_accept);
    // Not twice.
    let view = app.end_craft();
    assert_eq!(status(&view).1, "Craft not ended: no craft is in progress.");
    app.shutdown();
    let log = craft_lines(tmp.path());
    assert!(
        log.contains(&"craft: unexpected at chaos".to_string()),
        "{log:?}"
    );
    assert!(log.contains(&"craft: ended".to_string()), "{log:?}");
}

#[test]
fn unchanged_regrab_is_not_an_outcome() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    let before = guiding(&app.accept_craft()).clone();

    // The same item, with the clipboard's CRLF line breaks: not an outcome.
    let crlf = ring("01-start").replace('\n', "\r\n");
    shell.set_clipboard(Some(&crlf));
    app.hotkey_pressed();
    let view = app.get_view();
    assert_eq!(guiding(&view), &before);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "This is the item the step was shown on: take the step in the game, copy the item with Ctrl+Alt+C, then grab it again.".to_string()
        )
    );
    // Not an item: the guide is as it was, with the reason.
    let view = app.grab_text(Some(NOT_ITEM_TEXT));
    assert_eq!(guiding(&view), &before);
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Not a step result: the text is not an item copied with Ctrl+Alt+C in the game. The craft is unchanged.".to_string()
        )
    );
    app.shutdown();
    assert!(!craft_lines(tmp.path())
        .iter()
        .any(|l| l.contains(" at chaos")));
}

#[test]
fn craft_reaches_done() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    app.accept_craft();
    let walk = [
        ("02-chaos-fire", "whittle"),
        ("03-whittle-cold", "desecrate"),
        ("04-desecrated", "reveal"),
    ];
    for (file, next) in walk {
        let view = app.grab_text(Some(&ring(file)));
        let g = guiding(&view);
        assert_eq!(g.history.last().unwrap().result, OutcomeWord::Hit, "{file}");
        assert_eq!(g.step.as_ref().unwrap().step.id, next, "{file}");
    }
    let view = app.get_view();
    let reveal = guiding(&view).step.as_ref().unwrap();
    assert_eq!(reveal.on_hit, "On a hit: the craft is done");
    assert_eq!(
        reveal.on_miss,
        "On a miss: Chaos Orb with Omen of Whittling for +#% to Lightning Resistance (suffix)"
    );
    let view = app.grab_text(Some(&ring("05-revealed-lightning")));
    let g = guiding(&view);
    assert_eq!(g.status, GuideStatusView::Done);
    assert!(g.step.is_none() && g.reasons.is_empty());
    assert_eq!(g.history.len(), 4);
    assert!(g.history.iter().all(|h| h.result == OutcomeWord::Hit));
    let numbers: Vec<usize> = g.history.iter().map(|h| h.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    assert_eq!(
        g.history[3].summary,
        "gained +#% to Lightning Resistance (T3)"
    );
    assert_eq!(
        g.item.modifiers.iter().filter(|m| m.meets_target).count(),
        3
    );
    // Done: a grab is not a step's result.
    let view = app.grab_text(Some(&ring("01-start")));
    assert_eq!(guiding(&view).status, GuideStatusView::Done);
    assert_eq!(
        status(&view).1,
        "Not a step result: the craft is done; end it to plan from this item. The craft is unchanged."
    );
    let view = app.end_craft();
    assert_eq!(view.craft.mode, CraftMode::Planning);
    assert!(planning(&view).targets.len() == 3);
    app.shutdown();
}

#[test]
fn open_craft_of_exile_opens_only_the_fixed_address() {
    assert_eq!(
        CRAFT_OF_EXILE_URL,
        "https://beta.craftofexile.com/?game=poe2"
    );
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let app = whittle_planned(tmp.path(), &shell);
    app.accept_craft();
    app.grab_text(Some(&ring("02-chaos-fire")));
    app.end_craft();
    // Baseline: no other command opened anything.
    assert!(shell.rec().opened.is_empty());

    let view = app.open_craft_of_exile();
    assert_eq!(shell.rec().opened, [CRAFT_OF_EXILE_URL]);
    assert_eq!(
        status(&view),
        (
            StatusKind::Info,
            "Opened Craft of Exile in your web browser.".to_string()
        )
    );
    // The craft is untouched.
    assert_eq!(view.craft.mode, CraftMode::Planning);

    // A failure says why, in the status line and the log.
    shell.rec().open_fails = Some("no default browser".to_string());
    let view = app.open_craft_of_exile();
    assert_eq!(
        status(&view),
        (
            StatusKind::Error,
            "Craft of Exile could not be opened: no default browser.".to_string()
        )
    );
    assert_eq!(shell.rec().opened, [CRAFT_OF_EXILE_URL, CRAFT_OF_EXILE_URL]);
    app.shutdown();
    let log = diag_lines(tmp.path());
    assert!(
        log.contains(&"opened Craft of Exile".to_string()),
        "{log:?}"
    );
    assert!(
        log.contains(&"error: opening Craft of Exile: no default browser".to_string()),
        "{log:?}"
    );

    // A shell that cannot open a browser refuses by default.
    struct Bare;
    impl ch_app::Shell for Bare {
        fn register_hotkey(&self, _: &str) -> Result<(), ch_app::HotkeyError> {
            Ok(())
        }
        fn read_clipboard(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn beep(&self) -> Vec<ch_app::BeepAttempt> {
            Vec::new()
        }
        fn emit_view(&self, _: &View) {}
        fn set_overlay_visible(&self, _: bool) {}
    }
    let bare_dir = tempfile::tempdir().unwrap();
    let bare = ch_app::App::new(ch_app::AppConfig {
        store: ch_app::Store::open(bare_dir.path()),
        shell: Box::new(Bare),
        screen: None,
    });
    let view = bare.open_craft_of_exile();
    assert_eq!(status(&view).0, StatusKind::Error);
    bare.shutdown();
    // Every catalogue item is a currency name, never an address.
    assert!(catalogue().iter().all(|c| !c.name.contains("://")));
}

// --- Essence-only targets (1.0.2) ---------------------------------------------

const ICE: &str = "essence-prefix-perfect-essence-of-ice";
const BATTLE: &str = "essence-suffix-perfect-essence-of-battle";
const T_COLD: &str = "prefix-adds-to-cold-damage";

/// The owner's Talisman (`tests/items/talisman-owner.txt`, `ch-engine`'s
/// `side-recovery/talisman-owner.txt`).
fn talisman() -> String {
    belt("talisman-owner")
}

/// The owner's Talisman's targets, as `ch-engine`'s
/// `the_owners_talisman_runs_the_perfect_essence_swap` sets them: the
/// fractured Cold Damage, Perfect Essence of Ice's modifier, a desecrated
/// prefix and the three suffixes.
fn talisman_targets() -> Vec<Target> {
    vec![
        Target::new(T_COLD, Some(6)),
        Target::new(ICE, None),
        Target::new("desecrated-prefix-hits-with-this-weapon-penetrate-cold-resistance", None),
        Target::new("suffix-warcries-empower-additional-attacks", Some(1)),
        Target::new("suffix-to-intelligence", Some(1)),
        Target::new("suffix-to-level-of-all-melee-skills", Some(2)),
    ]
}

/// The essence group lists the modifiers only an essence or an alloy adds,
/// each naming it; no other group's choice names one, and a chosen essence-only
/// target names it too.
#[test]
fn essence_only_choices_name_their_essence() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&talisman()));
    let view = app.set_targets(&[Target::new(T_COLD, Some(6)), Target::new(ICE, None)]);
    app.shutdown();
    let p = planning(&view);
    let ice = p
        .choices
        .essence
        .iter()
        .find(|c| c.mod_id == ICE)
        .unwrap_or_else(|| panic!("no Ice choice: {:?}", p.choices.essence));
    assert_eq!(ice.essence.as_deref(), Some("Perfect Essence of Ice"));
    assert_eq!(ice.text, "Gain #% of Damage as Extra Cold Damage");
    assert_eq!(ice.best_tier, 1);
    assert!(p.choices.essence.len() >= 2, "{:?}", p.choices.essence);
    let named = |by: fn(&str) -> bool| {
        p.choices.essence.iter().filter(|c| c.essence.as_deref().is_some_and(by)).count()
    };
    // Bloodbound Essence is the one named otherwise.
    let essences = named(|e| e.starts_with("Perfect Essence of") || e == "Bloodbound Essence");
    assert_eq!(named(|e| e == "Bloodbound Essence"), 1, "{:?}", p.choices.essence);
    let alloys = named(|e| e.ends_with(" Alloy"));
    assert!(essences >= 2 && alloys >= 1, "{:?}", p.choices.essence);
    assert_eq!(essences + alloys, p.choices.essence.len(), "{:?}", p.choices.essence);
    // The control: no prefix, suffix or desecrated choice names an essence,
    // and none of them is Ice's.
    for c in p.choices.prefixes.iter().chain(&p.choices.suffixes).chain(&p.choices.desecrated) {
        assert_eq!(c.essence, None, "{}", c.mod_id);
        assert_ne!(c.mod_id, ICE);
    }
    let chosen: Vec<(&str, Option<&str>)> = p
        .targets
        .iter()
        .map(|t| (t.mod_id.as_str(), t.essence.as_deref()))
        .collect();
    assert_eq!(chosen, [(T_COLD, None), (ICE, Some("Perfect Essence of Ice"))]);
}

/// A craft holds one essence-only target: with Ice's chosen, every other
/// essence-only choice is disabled and says why; Ice's own and the ordinary
/// choices are not. The control: with none chosen, none is disabled.
#[test]
fn a_second_essence_only_choice_is_disabled() {
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&talisman()));
    let without = app.set_targets(&[Target::new(T_COLD, Some(6))]);
    let with = app.set_targets(&[Target::new(T_COLD, Some(6)), Target::new(ICE, None)]);
    app.shutdown();
    let battle = |view: &View| {
        planning(view)
            .choices
            .essence
            .iter()
            .find(|c| c.mod_id == BATTLE)
            .cloned()
            .unwrap()
    };
    assert_eq!(battle(&without).disabled, None);
    assert!(planning(&without).choices.essence.iter().all(|c| c.disabled.is_none()));
    let why = battle(&with).disabled.expect("Battle's choice disabled");
    assert!(why.contains("one crafted modifier"), "{why}");
    assert!(why.contains("Perfect Essence of Ice"), "{why}");
    let p = planning(&with);
    for c in &p.choices.essence {
        assert_eq!(c.disabled.is_some(), c.mod_id != ICE, "{}: {:?}", c.mod_id, c.disabled);
    }
    let ordinary = p.choices.prefixes.iter().find(|c| c.mod_id == "prefix-adds-to-physical-damage").unwrap();
    assert_eq!(ordinary.disabled, None);
}

/// A ring's alloy modifier is a choice of the same group (1.0.7): it names
/// its alloy, a chosen one disables the others by that name, and the route
/// that places it says so.
#[test]
fn an_alloy_only_choice_names_its_alloy() {
    let swift = "essence-suffix-swift-alloy";
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&slots_item("reroll-swap-lowest-loss")));
    app.set_targets(&[Target::new("prefix-to-maximum-mana", Some(4)), Target::new(swift, None)]);
    let view = app.choose_route("rare-clean-then-slam");
    app.shutdown();
    let p = planning(&view);
    let choice = p.choices.essence.iter().find(|c| c.mod_id == swift).expect("Swift Alloy's choice");
    assert_eq!((choice.essence.as_deref(), &choice.disabled), (Some("Swift Alloy"), &None));
    let others: Vec<_> = p.choices.essence.iter().filter(|c| c.mod_id != swift).collect();
    assert!(!others.is_empty());
    for c in others {
        let why = c.disabled.as_deref().unwrap_or_else(|| panic!("{} can be chosen", c.mod_id));
        assert!(why.contains("an essence or alloy alone adds"), "{why}");
        assert!(why.contains("Swift Alloy's modifier is chosen"), "{why}");
    }
    let named: Vec<_> = p.targets.iter().map(|t| t.essence.as_deref()).collect();
    assert_eq!(named, [None, Some("Swift Alloy")]);
    let route = p.preview.as_ref().and_then(|v| v.route.as_ref()).expect("a route");
    assert_eq!(route.steps[0].uses, ["Swift Alloy", "Omen of Dextral Crystallisation"]);
}

/// An alloy that may take an unrevealed modifier says so as an essence does
/// (1.0.7): what it removes, what stays, and the unrevealed one's Survival
/// line. The control is the ring without it.
#[test]
fn an_alloy_step_names_its_removal_and_survival() {
    let swift = "essence-suffix-swift-alloy";
    let hidden = "{ Unrevealed Desecrated Prefix Modifier }\n";
    let ring = |with: &str| {
        let text = slots_item("reroll-swap-omen-other-side").replace("\r\n", "\n");
        let mana = "{ Prefix Modifier \"Chalybeous\" (Tier: 4) }\n+114(105-124) to maximum Mana\n";
        let fire = "{ Suffix Modifier \"of the Furnace\" (Tier: 4) }\n+27(26-30)% to Fire Resistance";
        assert!(text.contains(mana) && text.contains(fire), "{text}");
        let fractured = format!("{} (fractured)", fire.replace("{ Suffix", "{ Fractured Suffix"));
        text.replace(mana, "").replace(fire, &format!("{with}{fractured}"))
    };
    let first = |text: &str| {
        let tmp = tempfile::tempdir().unwrap();
        let app = start(tmp.path(), &FakeShell::default());
        app.grab_text(Some(text));
        app.set_targets(&[
            Target::new("prefix-to-maximum-mana", Some(4)),
            Target::new("suffix-to-fire-resistance", Some(4)),
            Target::new(swift, None),
        ]);
        let view = app.choose_route("rare-clean-then-slam");
        app.shutdown();
        let route = planning(&view).preview.as_ref().and_then(|v| v.route.as_ref()).expect("a route");
        route.steps[0].clone()
    };
    let step = first(&ring(hidden));
    println!("{}\n{:?}", step.instruction, step.survival);
    assert_eq!(step.uses, ["Swift Alloy"]);
    assert!(
        step.instruction.ends_with(
            "; it removes +202(168-236) to Accuracy Rating or the unrevealed desecrated prefix, one at \
             random; +27(26-30)% to Fire Resistance is fractured and stays"
        ),
        "{}",
        step.instruction
    );
    let line = step.survival.as_deref().expect("a survival line");
    assert!(line.starts_with("The unrevealed desecrated prefix survives the swap 1 in 2 ("), "{line}");
    assert!(line.contains("simulator (Craft of Exile 2), not measured in game"), "{line}");
    assert!(line.contains("If it stays, ") && line.contains("If it goes, "), "{line}");

    let step = first(&ring(""));
    assert_eq!(step.uses, ["Swift Alloy"]);
    assert!(step.instruction.contains("; it removes +202(168-236) to Accuracy Rating; "), "{}", step.instruction);
    assert_eq!(step.survival, None);
}

/// The owner's Talisman planned with `fractured-essence-swap`: the essence
/// step aims Perfect Essence of Ice at its modifier, and the route's chance
/// is the engine's, never `chance unknown`.
#[test]
fn essence_target_route_shows_its_chance() {
    let list = talisman_targets();
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &FakeShell::default());
    app.grab_text(Some(&talisman()));
    app.set_targets(&list);
    let view = app.choose_route(ESSENCE_SWAP);
    app.shutdown();
    let route = planning(&view)
        .preview
        .as_ref()
        .and_then(|p| p.route.clone())
        .unwrap_or_else(|| panic!("no route: {:?}", planning(&view).preview));
    assert_eq!(route.blueprint, ESSENCE_SWAP);
    assert_ne!(route.chance, "chance unknown", "{:?}", route.chance_detail);
    let mut flexible = list.clone();
    for t in &mut flexible {
        t.flexible = t.floor.is_none();
    }
    let engine = Engine::shipped().unwrap();
    let item = ch_app::ch_item::parse(&talisman()).unwrap();
    let started = engine.start(ESSENCE_SWAP, &item, &flexible, &[]).unwrap();
    assert!(started.route.chance.chance.is_some());
    assert_eq!(route.chance, ch_app::craft::chance_short(&started.route));
    let essence = &route.steps[0];
    assert_eq!(essence.id, "essence");
    assert!(essence.instruction.contains("Perfect Essence of Ice"), "{}", essence.instruction);
    let uses = route.uses.as_deref().unwrap_or_default();
    assert!(uses.contains("Perfect Essence of Ice"), "{uses}");
}

/// The owner's gloves (2026-12-26) after the essence and a missed reveal:
/// one prefix and one suffix slot free.
const VAAL_MITTS: &str = "Item Class: Gloves
Rarity: Rare
Storm Vise
Vaal Mitts
--------
Quality: +20% (augmented)
Armour: 440 (augmented)
--------
Requires: Level 75, 94 Str
--------
Item Level: 81
--------
{ Prefix Modifier \"Encased\" (Tier: 1) — Armour }
+188(160-190) to Armour
{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }
+107(100-119) to maximum Life
{ Suffix Modifier \"of Dueling\" (Tier: 1) — Attack }
+2 to Level of all Melee Skills
{ Desecrated Suffix Modifier \"of the Jaguar\" (Tier: 3) — Attribute }
+30(28-30) to Dexterity
";

/// A slam with Omen of Dextral Exaltation named the missing prefix among
/// what it is for (the owner, 2026-12-26).
#[test]
fn a_slam_tied_to_a_side_names_only_that_sides_targets() {
    use ch_app::ch_engine::ch_blueprint::{Goal, Side};
    use ch_app::craft::{step_instruction, step_targets};
    const ARMOUR: &str = "#% increased Armour";
    let item = ch_app::ch_item::parse(VAAL_MITTS).unwrap();
    let list: Vec<Target> = [
        ("prefix-to-armour", None),
        ("prefix-to-maximum-life", Some(3)),
        ("suffix-to-level-of-all-melee-skills", None),
        ("prefix-increased-armour", None),
        ("suffix-leech-of-physical-attack-damage-as-life", None),
        ("suffix-to-fire-resistance", None),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect();
    let plan = Engine::shipped().unwrap().plan(&item, &list, &[]).unwrap();
    let mut suffix_slams = 0;
    for step in plan.routes.iter().flat_map(|r| &r.steps) {
        if step.goal != Goal::AddWanted || step.target.is_some() {
            continue;
        }
        let shown = step_targets(step, &item);
        let said = step_instruction(step, &item, &list);
        match step.side {
            Some(Side::Suffix) => {
                suffix_slams += 1;
                assert_eq!(
                    shown,
                    ["Leech #% of Physical Attack Damage as Life", "+#% to Fire Resistance"]
                );
                assert!(!said.contains(ARMOUR), "{said}");
            }
            Some(Side::Prefix) => {
                assert_eq!(shown, [ARMOUR]);
                assert!(!said.contains("Leech"), "{said}");
            }
            None => {}
        }
    }
    assert!(suffix_slams > 0);
}
