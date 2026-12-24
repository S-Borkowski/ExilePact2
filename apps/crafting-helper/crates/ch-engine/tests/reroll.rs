//! The chaos reroll (docs/models/crafting-slots-spec.md, "Chaos reroll" and
//! "Safe swaps"): the shipped `chaos-reroll` blueprints against the slot
//! model, through the case file they share,
//! `tests/items/slots/reroll-cases.json` (written by
//! `tools/crafting_helper/slot_model.py`; never edited here), on the
//! constructed item texts `tests/items/slots/README.md` lists; then the
//! Chaos Orb's chance for the one modifier it replaces, where a safe swap
//! goes, and the guide on the item a split removal leaves.

mod common;

use std::collections::BTreeMap;

use ch_engine::ch_blueprint::catalogue::{Conflict, ConflictScope, ConflictValue, SwapKind};
use ch_engine::ch_blueprint::Side;
use ch_engine::{Engine, Next, Odds, Placed, Plan, Rejection, Route, StepView, Target};
use common::{crate_dir, engine, item, items_path, observe, shipped, start, targets};
use serde_json::{json, Map, Value};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const PHYS: &str = "prefix-adds-to-physical-damage";
const CRIT: &str = "suffix-increased-critical-hit-chance";
const CURSE: &str = "prefix-increased-curse-magnitudes";
const CHILL: &str = "suffix-increased-chill-duration-on-enemies";
const SPELL: &str = "prefix-more-spell-damage";

const REROLL: [&str; 2] = ["chaos-reroll", "chaos-reroll-fracture-first"];

/// The ring of `reroll-safe-swap` once its split annulment took the lower
/// tier (the swap's way is clear) or the junk (the lower tier stays).
const LOWER_TIER_GONE: &str = "slots/walks/reroll-safe-swap-lower-tier-gone.txt";
const JUNK_GONE: &str = "slots/walks/reroll-safe-swap-junk-gone.txt";

/// The corrupted essences' conflict value as `forced`, for the case that
/// names it (the shipped value is `refused`).
static FORCED: [ConflictValue; 1] = [ConflictValue {
    scope: ConflictScope::Kind(SwapKind::CorruptedEssence),
    value: Conflict::Forced,
    fact: "swap-family-refused",
    label: "forced by this test",
    source: "tests/reroll.rs",
    date: "2026-12-18",
    tries: "none",
}];

/// A case's targets: alias, data modifier id, floor.
type Table = &'static [(&'static str, &'static str, Option<u32>)];

/// One case's half of the table: its item text, and each target alias's
/// data modifier id and floor. Every floor is one the case's currency
/// reaches: a Perfect Chaos or Exalted Orb (modifier level 50 and up) has a
/// tier at or above each, and Essence of Hysteria adds Mana Regeneration
/// Rate at T2 on rings.
fn fixture(case: &str) -> Option<(&'static str, Table)> {
    const RING: Table = &[
        ("p1", MANA, Some(4)),
        ("p2", LIFE, Some(4)),
        ("s1", FIRE, Some(4)),
    ];
    const SWAP: Table = &[("p1", MANA, Some(4)), ("s1", REGEN, Some(2))];
    Some(match case {
        "reroll-fractured-start" => ("slots/reroll-fractured-start.txt", RING),
        "reroll-unfractured-start" => ("slots/reroll-unfractured-start.txt", RING),
        "reroll-fractured-non-target" => ("slots/reroll-fractured-non-target.txt", RING),
        "reroll-bought-fractured-base" => (
            "slots/reroll-bought-fractured-base.txt",
            &[("p1", PHYS, Some(4)), ("s1", CRIT, Some(2))],
        ),
        "reroll-jewel-two-two" => (
            "slots/reroll-jewel-two-two.txt",
            &[("p1", CURSE, Some(1)), ("s1", CHILL, Some(1))],
        ),
        "reroll-safe-swap" => ("slots/reroll-safe-swap.txt", SWAP),
        "reroll-safe-swap-order" => ("slots/reroll-safe-swap-order.txt", SWAP),
        "reroll-safe-swap-nested" => ("slots/reroll-safe-swap-nested.txt", SWAP),
        "reroll-safe-swap-forced" => ("slots/reroll-safe-swap-forced.txt", SWAP),
        "reroll-swap-lowest-loss" => ("slots/reroll-swap-lowest-loss.txt", SWAP),
        // The same item, both Crystallisation omens blocked by the case.
        "reroll-swap-both-omens-blocked" => ("slots/reroll-swap-lowest-loss.txt", SWAP),
        "reroll-swap-omen-other-side" => (
            "slots/reroll-swap-omen-other-side.txt",
            &[("s1", REGEN, Some(2)), ("s2", FIRE, Some(4))],
        ),
        "reroll-swap-targets-both-sides" => (
            "slots/reroll-swap-targets-both-sides.txt",
            &[("p1", MANA, Some(4)), ("s1", REGEN, Some(2)), ("s2", FIRE, Some(4))],
        ),
        _ => return None,
    })
}

fn cases() -> Vec<Value> {
    let path = items_path("slots/reroll-cases.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    file["cases"].as_array().expect("`cases` is a list").clone()
}

fn text(v: &Value) -> &str {
    v.as_str()
        .unwrap_or_else(|| panic!("expected a string, got {v}"))
}

fn kind(rejection: &Rejection) -> String {
    serde_json::to_value(rejection).unwrap()["kind"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Data modifier id to the case's alias.
type Aliases = BTreeMap<String, String>;

/// A route's steps in the case file's record: goal, side, currency as
/// taken, omens, whether it is certain (100%), what a hit and a miss lead
/// to, a safe swap's `placed` and `reach`, a split removal's outcomes.
fn record_steps(steps: &[StepView], aliases: &Aliases) -> Value {
    let named = |ids: &[String]| -> Value {
        ids.iter()
            .map(|id| json!(aliases.get(id).unwrap_or(id)))
            .collect()
    };
    let steps = steps.iter().map(|s| {
        let action = s.action.as_ref();
        let mut rec = Map::new();
        rec.insert("goal".into(), json!(s.goal.name()));
        rec.insert("side".into(), json!(s.side.map(Side::name)));
        rec.insert(
            "currency".into(),
            json!(action.map(|a| a.currency.as_str())),
        );
        let omens = action.map(|a| a.omens.clone()).unwrap_or_default();
        rec.insert("omens".into(), json!(omens));
        let certain = s.odds.as_ref().and_then(Odds::percent) == Some(100.0);
        rec.insert("certain".into(), json!(certain));
        rec.insert("hit".into(), serde_json::to_value(s.hit).unwrap());
        rec.insert("miss".into(), serde_json::to_value(s.miss).unwrap());
        if let Some(placed) = s.placed {
            rec.insert("placed".into(), serde_json::to_value(placed).unwrap());
        }
        if let Some(reach) = s.reach {
            rec.insert("reach".into(), json!(reach));
        }
        if !s.outcomes.is_empty() {
            let outcomes = s.outcomes.iter().map(|o| {
                let mut out = Map::new();
                out.insert("share".into(), json!(o.share));
                let leaves = json!({
                    "swap_conflict": named(&o.leaves.swap_conflict),
                    "family_excludes": named(&o.leaves.family_excludes),
                });
                out.insert("leaves".into(), leaves);
                match &o.rejected {
                    Some(r) => {
                        out.insert("rejected".into(), json!({ "kind": kind(r) }));
                    }
                    None => {
                        out.insert("complete".into(), json!(o.complete));
                        out.insert("steps".into(), record_steps(&o.steps, aliases));
                    }
                }
                Value::Object(out)
            });
            rec.insert("outcomes".into(), Value::Array(outcomes.collect()));
        }
        Value::Object(rec)
    });
    Value::Array(steps.collect())
}

/// A blueprint's route on the item in the case file's record, or its
/// rejection.
fn record(plan: &Plan, blueprint: &str, aliases: &Aliases) -> Value {
    if let Some(r) = plan.rejected.iter().find(|r| r.blueprint == blueprint) {
        return json!({ "rejected": { "kind": kind(&r.reason) } });
    }
    match plan.routes.iter().find(|r| r.blueprint == blueprint) {
        Some(route) => json!({
            "complete": route.complete,
            "fractured_slot": route.fractured_slot.map(Side::name),
            "steps": record_steps(&route.steps, aliases),
        }),
        None => json!({ "neither": "routed nor rejected" }),
    }
}

/// The keys a case leaves out of a step they do not apply to: one the
/// engine's record has and the case's does not is a difference.
const RECORDED_WHEN_PRESENT: [&str; 3] = ["placed", "reach", "outcomes"];

/// Every difference between the engine's record and the case's, at `at`.
/// Numbers compare within 1e-9. A key the case has must match; of the keys
/// the case leaves out, only `certain` (recorded for removals, swaps and
/// fractures alone) may be in the engine's.
fn differences(at: &str, got: &Value, want: &Value, out: &mut Vec<String>) {
    match (got, want) {
        (Value::Object(g), Value::Object(w)) => {
            for (key, w) in w {
                match g.get(key) {
                    Some(g) => differences(&format!("{at}.{key}"), g, w, out),
                    None => out.push(format!("{at}.{key}: missing, the case says {w}")),
                }
            }
            for key in RECORDED_WHEN_PRESENT {
                if g.contains_key(key) && !w.contains_key(key) {
                    out.push(format!("{at}.{key}: {}, the case has none", g[key]));
                }
            }
        }
        (Value::Array(g), Value::Array(w)) => {
            if g.len() != w.len() {
                out.push(format!(
                    "{at}: {} entries, the case says {}\n    engine: {got}\n    case:   {want}",
                    g.len(),
                    w.len()
                ));
                return;
            }
            for (i, (g, w)) in g.iter().zip(w).enumerate() {
                differences(&format!("{at}[{i}]"), g, w, out);
            }
        }
        (Value::Number(g), Value::Number(w)) => {
            let (g, w) = (g.as_f64().unwrap(), w.as_f64().unwrap());
            if (g - w).abs() > 1e-9 {
                out.push(format!("{at}: {g}, the case says {w}"));
            }
        }
        _ if got != want => out.push(format!("{at}: {got}, the case says {want}")),
        _ => {}
    }
}

/// The item text matches the case's abstract item: per side the number of
/// modifiers and which are fractured, in order.
fn item_shape(case: &Value, it: &ch_engine::ch_item::Item, out: &mut Vec<String>) {
    use ch_engine::ch_item::ModKind;
    let id = text(&case["id"]);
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

/// The engine for a case: shipped, under the conflict value it names.
fn engine_for(case: &Value) -> Engine {
    match case.get("conflict").and_then(Value::as_str) {
        Some("forced") => shipped().with_conflicts(&FORCED),
        _ => shipped(),
    }
}

/// Every difference between the engine and one case, against `expect`.
fn compare_case(case: &Value, expect: &Value, out: &mut Vec<String>) {
    let id = text(&case["id"]);
    let Some((rel, table)) = fixture(id) else {
        out.push(format!(
            "{id}: no item text or targets in this file's table"
        ));
        return;
    };
    let it = item(rel);
    item_shape(case, &it, out);
    let mut list: Vec<Target> = Vec::new();
    let mut aliases = Aliases::new();
    for t in case["targets"].as_array().unwrap() {
        let alias = text(&t["alias"]);
        match table.iter().find(|(a, _, _)| *a == alias) {
            Some((_, mod_id, floor)) => {
                list.push(Target::new(*mod_id, *floor));
                aliases.insert(mod_id.to_string(), alias.to_string());
            }
            None => out.push(format!(
                "{id}: target `{alias}` is not in this file's table"
            )),
        }
    }
    let blocked: Vec<String> = case["blocked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| text(b).to_string())
        .collect();
    let plan = match engine_for(case).plan(&it, &list, &blocked) {
        Ok(p) => p,
        Err(e) => {
            out.push(format!("{id}: the engine refuses the item: {e}"));
            return;
        }
    };
    for bp in REROLL {
        match expect.get(bp) {
            Some(want) => {
                let got = record(&plan, bp, &aliases);
                differences(&format!("{id} / {bp}"), &got, want, out);
            }
            None => out.push(format!("{id}: the case has no expectation for {bp}")),
        }
    }
}

/// The route `blueprint` previews on the plan; panics when it has none.
fn route_of<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// Baseline, re-pinned in 1.0.2 (docs/adr/0005): a bought fractured base
/// (a rare dagger with a fractured target and one other modifier) gets,
/// besides the chaos reroll's, the routes that name Daggers and start from
/// any rare. The essence swap lists Daggers since 1.0.2 (they have
/// essence-only modifiers), and its last-target desecration
/// (`desecrate-last`, with its reveal) reaches the missing target without
/// any essence. Since 1.0.2 the state-ordered bone routes name Daggers too
/// (`jawbone-new-weapons`) and come first, the swap after them: no essence
/// step of its runs here. The listed ones want more of the item, and the
/// magic route a normal or magic one.
#[test]
fn a_bought_fractured_base_has_no_other_route_baseline() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-bought-fractured-base.txt"),
            &targets(&[(PHYS, Some(4)), (CRIT, Some(2))]),
            &[],
        )
        .unwrap();
    let others: Vec<&str> = plan
        .routes
        .iter()
        .map(|r| r.blueprint.as_str())
        .filter(|b| !b.starts_with("chaos-reroll"))
        .collect();
    assert_eq!(
        others,
        vec![
            "close-a-side",
            "essence-desecrate-double-slam",
            "rare-clean-then-slam",
            "fractured-essence-swap"
        ],
        "{:?}",
        plan.rejected
    );
}

/// Baseline, kept: a listed Chaos Orb's add chance leaves out the family of
/// every modifier on the item, the one it removes included. On a ring whose
/// one unfractured modifier is the target's own lower tier, the target is
/// left out of the pool, so the chance is nil.
#[test]
fn a_listed_chaos_orb_leaves_out_the_removed_family_baseline() {
    let plan = engine(&["reroll/test-chaos-add.toml"])
        .plan(
            &item(JUNK_GONE),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let step = &plan.routes[0].steps[0];
    assert_eq!(
        step.odds.as_ref().and_then(Odds::percent),
        Some(0.0),
        "{:?}",
        step.odds
    );
}

#[test]
fn reroll_route_parity_with_the_model() {
    let all = cases();
    assert_eq!(all.len(), 13, "the case file's cases");
    let mut out: Vec<String> = Vec::new();
    for case in &all {
        compare_case(case, &case["expect"], &mut out);
    }
    assert!(
        out.is_empty(),
        "{} difference(s) between the engine and {}:\n{}",
        out.len(),
        crate_dir()
            .join("tests/items/slots/reroll-cases.json")
            .display(),
        out.join("\n")
    );
}

/// The negative control: the same comparison reports an expectation the
/// engine does not meet, at every depth (an outcome's share, a nested
/// step's currency, a swap's reach, a fractured slot), so the parity test's
/// silence means agreement.
#[test]
fn the_reroll_parity_comparison_reports_a_changed_expectation() {
    let all = cases();
    let nested = all
        .iter()
        .find(|c| c["id"] == "reroll-safe-swap-nested")
        .unwrap();
    let mut out = Vec::new();
    compare_case(nested, &nested["expect"], &mut out);
    assert!(out.is_empty(), "{out:?}");

    let changes: [(&str, fn(&mut Value)); 4] = [
        ("share", |e| {
            e["chaos-reroll"]["steps"][0]["outcomes"][0]["share"] = json!(0.5)
        }),
        ("nested currency", |e| {
            e["chaos-reroll"]["steps"][0]["outcomes"][1]["steps"][0]["outcomes"][1]["steps"][0]
                ["currency"] = json!("chaos-orb")
        }),
        ("reach", |e| {
            e["chaos-reroll"]["steps"][0]["outcomes"][0]["steps"][0]
                .as_object_mut()
                .unwrap()
                .remove("reach");
        }),
        ("fractured slot", |e| {
            e["chaos-reroll"]["fractured_slot"] = json!("prefix")
        }),
    ];
    for (what, change) in changes {
        let mut expect = nested["expect"].clone();
        change(&mut expect);
        let mut out = Vec::new();
        compare_case(nested, &expect, &mut out);
        assert!(!out.is_empty(), "a changed {what} went unreported");
    }
}

/// Routes sort first by whether the blueprint has a `reroll` step, so both
/// chaos reroll routes come after every other route that previews on the
/// ring, though since 1.0.2 the bone routes name all 28 classes as they do
/// (then an essence-only route with no essence step on the item, then the
/// number of classes, then load order: between the two, by file name,
/// `chaos-reroll-fracture-first` first).
#[test]
fn reroll_routes_rank_after_the_existing_ones() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-unfractured-start.txt"),
            &targets(&[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4))]),
            &[],
        )
        .unwrap();
    let order: Vec<&str> = plan.routes.iter().map(|r| r.blueprint.as_str()).collect();
    let first = order
        .iter()
        .position(|b| b.starts_with("chaos-reroll"))
        .unwrap_or_else(|| panic!("no chaos reroll route: {order:?}"));
    assert!(
        order[..first].contains(&"rare-clean-then-slam"),
        "{order:?}"
    );
    assert_eq!(
        &order[first..],
        ["chaos-reroll-fracture-first", "chaos-reroll"],
        "{order:?}"
    );
}

/// The reroll's Chaos Orb replaces the one unfractured modifier: its family
/// may come back (`chaos-replacement-family`), so on the ring whose one
/// unfractured modifier is the target's lower tier the target is in the
/// pool, where the listed Chaos Orb (the baseline above) leaves it out. A
/// family that stays (the fractured prefix's) is still left out.
#[test]
fn chaos_reroll_counts_the_removed_modifiers_family() {
    let plan = shipped()
        .plan(
            &item(JUNK_GONE),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let step = &route_of(&plan, "chaos-reroll").steps[0];
    assert_eq!(step.id, "reroll");
    assert_eq!(step.targets, [REGEN]);
    match step.odds.as_ref() {
        Some(Odds::Known {
            hits, total, basis, ..
        }) => {
            assert!(*hits > 0 && hits < total, "{hits} in {total}");
            assert!(basis.contains("chaos-replacement-family"), "{basis}");
        }
        other => panic!("the reroll's odds are not known: {other:?}"),
    }

    // The negative control: a missing target of the fractured prefix's
    // family (maximum Mana at a better tier) is no reroll target.
    let plan = shipped()
        .plan(
            &item(JUNK_GONE),
            &targets(&[(MANA, Some(3)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    assert!(
        plan.rejected.iter().any(|r| r.blueprint == "chaos-reroll"),
        "{:?}",
        plan.routes
    );
}

/// At the reroll state (a fractured target and one non-target) a certain
/// swap replaces the Chaos Orb loop; with the swap currency blocked (the
/// control) the loop is the route.
#[test]
fn safe_swap_replaces_the_chaos_loop() {
    let list = targets(&[(MANA, Some(4)), (REGEN, Some(2))]);
    let steps = |blocked: &[String]| -> Vec<(String, String)> {
        let plan = shipped()
            .plan(&item(LOWER_TIER_GONE), &list, blocked)
            .unwrap();
        route_of(&plan, "chaos-reroll")
            .steps
            .iter()
            .map(|s| (s.id.clone(), s.action.as_ref().unwrap().currency.clone()))
            .collect()
    };
    let swap = steps(&[]);
    assert_eq!(
        swap,
        [("swap".to_string(), "essence-of-hysteria".to_string())]
    );
    let plan = shipped().plan(&item(LOWER_TIER_GONE), &list, &[]).unwrap();
    let step = &route_of(&plan, "chaos-reroll").steps[0];
    assert_eq!(step.placed, Some(Placed::Certain));
    assert_eq!(step.reach, None);
    assert_eq!(step.odds.as_ref().and_then(Odds::percent), Some(100.0));

    let control = steps(&["essence-of-hysteria".to_string()]);
    assert_eq!(
        control,
        [("reroll".to_string(), "perfect-chaos-orb".to_string())]
    );
}

/// A removal whose takes leave different things behind is previewed as its
/// outcomes, at every depth: on `reroll-safe-swap-nested` the first
/// annulment splits one in three (the lower tier went: the swap) against
/// two in three (it stayed: another annulment, which splits again), and
/// both swaps are reached one time in three.
#[test]
fn split_removal_previews_every_outcome() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-safe-swap-nested.txt"),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let route = route_of(&plan, "chaos-reroll");
    assert!(route.complete);
    assert_eq!(route.steps.len(), 1);
    let first = &route.steps[0];
    let shares: Vec<f64> = first.outcomes.iter().map(|o| o.share).collect();
    assert_eq!(shares.len(), 2);
    assert!(
        (shares[0] - 1.0 / 3.0).abs() < 1e-9 && (shares[1] - 2.0 / 3.0).abs() < 1e-9,
        "{shares:?}"
    );
    assert_eq!(first.outcomes[0].steps[0].id, "swap");
    assert_eq!(first.outcomes[1].leaves.swap_conflict, [REGEN]);
    let again = &first.outcomes[1].steps[0];
    assert_eq!(again.id, "remove-down");
    assert_eq!(again.outcomes.len(), 2);
    let swap = &again.outcomes[0].steps[0];
    assert_eq!(swap.id, "swap");
    for reach in [first.outcomes[0].steps[0].reach, swap.reach] {
        assert!(
            reach.is_some_and(|r| (r - 1.0 / 3.0).abs() < 1e-9),
            "{reach:?}"
        );
    }
    assert_eq!(again.outcomes[1].steps[0].id, "reroll");
}

/// The order the item lists its modifiers in changes no result: the same
/// ring with its suffixes listed the other way round previews the same
/// route.
#[test]
fn safe_swap_is_independent_of_modifier_order() {
    let list = targets(&[(MANA, Some(4)), (REGEN, Some(2))]);
    let shape = |rel: &str| -> Value {
        let plan = shipped().plan(&item(rel), &list, &[]).unwrap();
        let route = route_of(&plan, "chaos-reroll");
        assert_eq!(route.steps[0].outcomes.len(), 2, "{rel}");
        json!({
            "complete": route.complete,
            "steps": record_steps(&route.steps, &Aliases::new()),
        })
    };
    assert_eq!(
        shape("slots/reroll-safe-swap.txt"),
        shape("slots/reroll-safe-swap-order.txt")
    );
}

/// Celestial Alloy adds a hybrid modifier, maximum Mana with a level of all
/// Spell Skills, whose values no maximum Mana tier has: on Staves and Wands
/// the data matches it to its own modifier alone (since 2026-12-24; before,
/// to nothing), so it aims at no Mana target and the route rerolls. The
/// control is Essence of Hysteria on a ring of the same shape,
/// matched to its tier: there the swap is the route.
#[test]
fn celestial_alloy_matches_no_mana_tier_and_aims_at_no_mana_target() {
    for (class, rel) in [
        ("Staves", "reroll/staff-alloy.txt"),
        ("Wands", "reroll/wand-alloy.txt"),
    ] {
        let data = ch_engine::ch_data::class_data_by_name(class).unwrap();
        let alloy = data
            .essences
            .iter()
            .chain(data.liquid.iter())
            .find(|e| e.name == "Celestial Alloy")
            .unwrap_or_else(|| panic!("{class}: no Celestial Alloy"));
        let own = alloy.matches.get("all").and_then(Option::as_ref).unwrap();
        assert_eq!(own.mod_id, "essence-prefix-celestial-alloy", "{class}");

        let plan = shipped()
            .plan(
                &item(rel),
                &targets(&[(SPELL, Some(3)), (MANA, Some(2))]),
                &[],
            )
            .unwrap();
        let route = route_of(&plan, "chaos-reroll");
        let currencies: Vec<&str> = route
            .steps
            .iter()
            .map(|s| s.action.as_ref().unwrap().currency.as_str())
            .collect();
        assert_eq!(currencies, ["perfect-chaos-orb"], "{class}");
        let skipped = route.skipped.iter().find(|s| s.step == "swap").unwrap();
        assert!(
            skipped.why.contains("a swap currency that aims at it"),
            "{class}: {}",
            skipped.why
        );
    }
    let plan = shipped()
        .plan(
            &item(LOWER_TIER_GONE),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let step = &route_of(&plan, "chaos-reroll").steps[0];
    assert_eq!(
        step.action.as_ref().unwrap().currency,
        "essence-of-hysteria"
    );
}

/// After the split annulment the guide reads the item again and takes the
/// step it calls for: the swap where the conflicting lower tier went, the
/// Chaos Orb where it stayed.
#[test]
fn guide_takes_the_step_the_item_calls_for_after_a_split_removal() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(4)), (REGEN, Some(2))]);
    let before = item("slots/reroll-safe-swap.txt");
    for (after, id, currency) in [
        (LOWER_TIER_GONE, "swap", "essence-of-hysteria"),
        (JUNK_GONE, "reroll", "perfect-chaos-orb"),
    ] {
        let (mut guide, step) = start(&engine, "chaos-reroll", &before, &list, &[]);
        assert_eq!(step.id, "remove-down");
        let outcome = observe(&engine, &mut guide, &before, &item(after));
        assert_eq!(
            format!("{:?}", outcome.result),
            "Hit",
            "{after}: {outcome:?}"
        );
        let Next::Step { step } = &outcome.next else {
            panic!("{after}: no next step: {:?}", outcome.next);
        };
        assert_eq!(step.id, id, "{after}");
        assert_eq!(step.action.as_ref().unwrap().currency, currency, "{after}");
    }
}
