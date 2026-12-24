//! The chance of the whole route (docs/models/crafting-slots-spec.md,
//! "Route chance and expected uses"): the engine's chain solver against the
//! slot model's, through the chain file they share,
//! `tests/items/slots/route-chance.json` (written by
//! `tools/crafting_helper/slot_model.py`; never edited here); then the
//! engine's own chain over shipped data on the constructed item texts
//! `tests/items/slots/README.md` lists.

mod common;

use std::collections::BTreeMap;

use ch_engine::chain::{
    self, recommend, solve, Chain, ChainError, ChainState, ChanceLabel, Solved, To,
};
use ch_engine::{Odds, Plan, Route, StepView};
use common::{item, items_path, shipped, targets};
use serde_json::{json, Map, Value};

const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";
const FIRE: &str = "suffix-to-fire-resistance";
const ACC: &str = "prefix-to-accuracy-rating";
const REGEN: &str = "suffix-increased-mana-regeneration-rate";
const PHYS: &str = "prefix-adds-to-physical-damage";
const CRIT: &str = "suffix-increased-critical-hit-chance";
const CURSE: &str = "prefix-increased-curse-magnitudes";
const CHILL: &str = "suffix-increased-chill-duration-on-enemies";

/// The ring of `reroll-safe-swap` once its split annulment took the lower
/// tier (the swap's way is clear) or the junk (the lower tier stays).
const LOWER_TIER_GONE: &str = "slots/walks/reroll-safe-swap-lower-tier-gone.txt";
const JUNK_GONE: &str = "slots/walks/reroll-safe-swap-junk-gone.txt";

fn route_of<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// The four resistance fluxes. Since 1.0.2 the chaos reroll fluxes the
/// ring's Cold Resistance into the missing Fire one before it annuls
/// (`tests/limits_flux.rs`); these tests are about the annul-down and the
/// Chaos Orb loop, so they plan as a player with no flux does.
const FLUXES: [&str; 4] = ["blazing-flux", "chilling-flux", "crackling-flux", "void-flux"];

/// The ring of `reroll-fractured-start` (a fractured Mana target, Life and
/// Fire Resistance missing) under the shipped chaos reroll, the fluxes
/// blocked.
fn fractured_start() -> Plan {
    let blocked: Vec<String> = FLUXES.iter().map(|f| f.to_string()).collect();
    shipped()
        .plan(
            &item("slots/reroll-fractured-start.txt"),
            &targets(&[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4))]),
            &blocked,
        )
        .unwrap()
}

/// Every step of the preview, outcomes included, depth first.
fn all_steps(steps: &[StepView]) -> Vec<&StepView> {
    let mut out = Vec::new();
    for s in steps {
        out.push(s);
        for o in &s.outcomes {
            out.extend(all_steps(&o.steps));
        }
    }
    out
}

/// The product of the preview's per-step chances, each step's odds as the
/// player sees them; `None` when a step's odds are unknown. A desecration's
/// own odds are unknown (the reveal carries its chance), so it counts as
/// certain here, as the chain counts it.
fn product_of_steps(route: &Route) -> Option<f64> {
    let mut product = 1.0;
    for s in &route.steps {
        let Some(odds) = &s.odds else { continue };
        let p = match odds.percent() {
            Some(p) => p / 100.0,
            None if s.goal.name() == "desecrate" => 1.0,
            None => return None,
        };
        product *= p;
    }
    Some(product)
}

/// The ring of `reroll-safe-swap` once the junk went: a fractured Mana
/// target and the lower tier of the missing one, which the chaos reroll
/// rerolls until it is the target.
fn junk_gone() -> Plan {
    shipped()
        .plan(
            &item(JUNK_GONE),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap()
}

/// Baseline, kept: on a route with a loop (the Chaos Orb rerolls the one
/// free modifier until it is a target) the product of the per-step chances
/// is below 1, the Chaos Orb's own chance per try below 1. That product is
/// what the preview could show before the chain: the target below differs
/// from it.
#[test]
fn product_of_step_chances_on_a_loop_baseline() {
    for plan in [fractured_start(), junk_gone()] {
        let route = route_of(&plan, "chaos-reroll");
        let reroll = all_steps(&route.steps)
            .into_iter()
            .find(|s| s.id == "reroll")
            .expect("the route rerolls");
        let p = reroll.odds.as_ref().and_then(Odds::percent).unwrap();
        assert!(p > 0.0 && p < 100.0, "{p}");
        let product = product_of_steps(route).expect("every step's odds are known");
        assert!(product < p / 100.0 + 1e-12, "{product}");
    }
}

// --- the chain file, against the model ------------------------------------

/// The chain file's chains, each as the engine's [`Chain`], with its id,
/// its states' ids and its recorded expectation.
struct Recorded {
    id: String,
    chain: Chain,
    ids: Vec<String>,
    expect: Value,
}

fn chain_file() -> Value {
    let path = items_path("slots/route-chance.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn recorded(file: &Value) -> Vec<Recorded> {
    file["chains"]
        .as_array()
        .expect("`chains` is a list")
        .iter()
        .map(|c| {
            let states = c["states"].as_array().expect("`states` is a list");
            let ids: Vec<String> = states
                .iter()
                .map(|s| s["id"].as_str().unwrap().to_string())
                .collect();
            let to = |name: &str| match name {
                "done" => To::Done,
                "failed" => To::Failed,
                other => To::State(
                    ids.iter()
                        .position(|i| i == other)
                        .unwrap_or_else(|| panic!("no state {other}")),
                ),
            };
            let states = states
                .iter()
                .map(|s| ChainState {
                    id: s["id"].as_str().unwrap().to_string(),
                    step: s["step"].as_str().unwrap().to_string(),
                    uses: s["uses"]
                        .as_object()
                        .map(|u| {
                            u.iter()
                                .map(|(k, v)| (k.clone(), v.as_f64().unwrap()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    label: s["label"]
                        .as_str()
                        .map(|l| ChanceLabel::from_name(l).unwrap_or_else(|| panic!("label {l}"))),
                    outcomes: match s["unknown"].as_str() {
                        Some(reason) => Err(reason.to_string()),
                        None => Ok(s["outcomes"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|o| (to(o["to"].as_str().unwrap()), o["chance"].as_f64().unwrap()))
                            .collect()),
                    },
                })
                .collect();
            Recorded {
                id: c["id"].as_str().unwrap().to_string(),
                chain: Chain {
                    start: to(c["start"].as_str().unwrap()).index(),
                    states,
                },
                ids,
                expect: c["expect"].clone(),
            }
        })
        .collect()
}

trait Index {
    fn index(self) -> usize;
}

impl Index for To {
    fn index(self) -> usize {
        match self {
            To::State(i) => i,
            other => panic!("a chain starts at a state, not {other:?}"),
        }
    }
}

fn map(m: &BTreeMap<String, f64>) -> Value {
    Value::Object(
        m.iter()
            .map(|(k, v)| (k.clone(), json!(v)))
            .collect::<Map<_, _>>(),
    )
}

/// What the engine's solver gives, in the chain file's record.
fn record(r: &Recorded, solved: &Solved) -> Value {
    json!({
        "chance": solved.chance,
        "label": solved.label.map(ChanceLabel::name),
        "uses": solved.uses.as_ref().map(map),
        "tries": Value::Object(
            solved.tries.iter().map(|(&s, &t)| (r.ids[s].clone(), json!(t))).collect::<Map<_, _>>()
        ),
        "unknown": solved.unknown.as_ref().map(|u| {
            let s = u.state.expect("a recorded chain is under the cap");
            json!({"state": r.ids[s], "step": r.chain.states[s].step, "reason": u.reason})
        }),
        "partial": solved.partial.as_ref().map(map),
    })
}

/// Where `got` departs from `want`: numbers within 1e-9, objects key by key.
fn differences(at: &str, got: &Value, want: &Value, out: &mut Vec<String>) {
    match (got, want) {
        (Value::Number(g), Value::Number(w)) => {
            let (g, w) = (g.as_f64().unwrap(), w.as_f64().unwrap());
            if (g - w).abs() > 1e-9 {
                out.push(format!("{at}: engine {g}, recorded {w}"));
            }
        }
        (Value::Object(g), Value::Object(w)) => {
            for key in g
                .keys()
                .chain(w.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                differences(
                    &format!("{at}.{key}"),
                    g.get(key).unwrap_or(&Value::Null),
                    w.get(key).unwrap_or(&Value::Null),
                    out,
                );
            }
        }
        (g, w) if g != w => out.push(format!("{at}: engine {g}, recorded {w}")),
        _ => {}
    }
}

/// The engine's solver reproduces every recorded chain of the chain file
/// (the chance, the label, the expected uses, the tries per step, the
/// unknown step and the partial total, within 1e-9) and every recorded
/// recommendation.
#[test]
fn route_chance_parity_with_the_model() {
    let file = chain_file();
    let chains = recorded(&file);
    assert!(chains.len() >= 7, "{} chains", chains.len());
    let mut out = Vec::new();
    let mut solved_by_id = BTreeMap::new();
    for r in &chains {
        let solved = solve(&r.chain).unwrap_or_else(|e| panic!("{}: {e}", r.id));
        differences(&r.id, &record(r, &solved), &r.expect, &mut out);
        solved_by_id.insert(r.id.clone(), solved);
    }
    for rec in file["recommendations"]
        .as_array()
        .expect("`recommendations`")
    {
        let ids: Vec<&str> = rec["routes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let pair: Vec<chain::Compared> = ids
            .iter()
            .map(|id| {
                let s = &solved_by_id[*id];
                (*id, s.chance, s.uses.as_ref())
            })
            .collect();
        let got = recommend(&pair);
        let got = json!({
            "recommended": got.recommended,
            "per_craft": Value::Object(
                got.per_craft.iter().map(|(k, v)| (k.clone(), json!(v))).collect::<Map<_, _>>()
            ),
            "missing": got.missing,
        });
        differences(rec["id"].as_str().unwrap(), &got, &rec["expect"], &mut out);
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// The parity comparison catches a changed expectation (its negative
/// control): one recorded chance moved by 1e-6 is reported.
#[test]
fn the_chance_parity_comparison_reports_a_changed_expectation() {
    let file = chain_file();
    let chains = recorded(&file);
    let r = chains
        .iter()
        .find(|r| r.id == "uncertain-removal")
        .expect("the chain file has uncertain-removal");
    let solved = solve(&r.chain).unwrap();
    let mut want = r.expect.clone();
    want["chance"] = json!(0.75 + 1e-6);
    let mut out = Vec::new();
    differences(&r.id, &record(r, &solved), &want, &mut out);
    assert_eq!(out.len(), 1, "{out:?}");
}

/// A chain that can loop for ever, or whose chances do not sum to 1, is an
/// error, not a number; over the state cap the chance is unknown.
#[test]
fn a_chain_that_never_ends_is_an_error() {
    let state = |outcomes: Vec<(To, f64)>| ChainState {
        id: "loop".to_string(),
        step: "reroll".to_string(),
        uses: BTreeMap::new(),
        label: None,
        outcomes: Ok(outcomes),
    };
    let forever = Chain {
        start: 0,
        states: vec![state(vec![(To::State(0), 1.0)])],
    };
    assert!(matches!(
        solve(&forever),
        Err(ChainError::LoopsForEver { .. })
    ));
    let bad = Chain {
        start: 0,
        states: vec![state(vec![(To::Done, 0.5)])],
    };
    assert!(matches!(solve(&bad), Err(ChainError::BadChances { .. })));
    let long = Chain {
        start: 0,
        states: (0..=chain::STATE_CAP)
            .map(|i| {
                state(vec![(
                    if i == chain::STATE_CAP {
                        To::Done
                    } else {
                        To::State(i + 1)
                    },
                    1.0,
                )])
            })
            .collect(),
    };
    let solved = solve(&long).unwrap();
    assert_eq!(solved.chance, None);
    assert!(solved.unknown.unwrap().reason.contains("1000 states"));
}

// --- the engine's own chain, on shipped data ------------------------------

/// The chance of the whole route is worked over its loop: the chaos reroll
/// that only rerolls finishes every time, where the product of its steps'
/// chances (the baseline above) is the Chaos Orb's chance per try, and the
/// orb is spent 1 / p times. On `reroll-fractured-start` the route's chance
/// is no product either: a missed reveal makes it unknown (the test
/// below).
#[test]
fn route_chance_is_not_the_product_of_its_steps_on_a_loop() {
    let plan = junk_gone();
    let route = route_of(&plan, "chaos-reroll");
    let product = product_of_steps(route).unwrap();
    let chance = &route.chance;
    let p = chance
        .chance
        .unwrap_or_else(|| panic!("unknown: {:?}", chance.unknown));
    assert!((p - 1.0).abs() < 1e-9, "{p}");
    assert!(p > product + 0.5, "chance {p}, product {product}");
    let uses = chance.uses.as_ref().unwrap();
    let chaos = uses["perfect-chaos-orb"];
    assert!(
        (chaos - 1.0 / product).abs() < 1e-6 * chaos,
        "{uses:?} {product}"
    );

    let plan = fractured_start();
    let route = route_of(&plan, "chaos-reroll");
    assert!(product_of_steps(route).is_some());
    assert_eq!(route.chance.chance, None);
}

/// A step that repeats shows its average tries: the reroll's Chaos Orb is
/// tried 1 / p times, p its chance per try, and spent as often; a certain
/// step is tried once.
#[test]
fn repeat_step_shows_its_average_tries() {
    let plan = junk_gone();
    let route = route_of(&plan, "chaos-reroll");
    let step = &route.steps[0];
    assert_eq!(step.id, "reroll");
    let p = step.odds.as_ref().and_then(Odds::percent).unwrap() / 100.0;
    let tries = step.tries.expect("the reroll has its average tries");
    assert!(
        (tries - 1.0 / p).abs() < 1e-6 * tries,
        "tries {tries}, 1/p {}",
        1.0 / p
    );
    let spent = step.expected_uses[&step.action.as_ref().unwrap().uses];
    assert!((spent - tries).abs() < 1e-9, "{spent} {tries}");
    assert_eq!(
        route.chance.chance.map(|c| (c * 1e9).round() / 1e9),
        Some(1.0)
    );

    // A certain step (the control) is tried once.
    let plan = shipped()
        .plan(
            &item(LOWER_TIER_GONE),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let swap = &route_of(&plan, "chaos-reroll").steps[0];
    assert_eq!(swap.id, "swap");
    assert!((swap.tries.unwrap() - 1.0).abs() < 1e-9, "{:?}", swap.tries);
}

/// A step whose odds are unknown makes the whole route's chance unknown,
/// never a number: it names the step and its reason, and the partial total
/// is what is spent before it. A jewel's pools have no weights, so the
/// jewel's Chaos Orb is that step. On `reroll-fractured-start` a missed
/// reveal leaves a desecrated modifier nobody knows beforehand, and the
/// route slams its last target beside it (a wrong reveal waits for the
/// same-side exalt): that slam's odds depend on the modifier's family, so
/// it is the step, the Chaos Orb loop and the annulments before it in the
/// partial total. A route with no such step (the control) has a number.
#[test]
fn unknown_step_makes_the_route_chance_unknown_and_names_it() {
    let plan = fractured_start();
    let route = route_of(&plan, "chaos-reroll");
    let chance = &route.chance;
    assert_eq!((chance.chance, chance.uses.as_ref()), (None, None));
    assert_eq!(chance.label, Some(ChanceLabel::Unknown));
    let unknown = chance.unknown.as_ref().expect("names the unknown step");
    assert_eq!(unknown.step.as_deref(), Some("side-slam"), "{unknown:?}");
    assert!(unknown.reason.contains("missed reveal"), "{unknown:?}");
    let partial = chance.partial.as_ref().expect("a partial total");
    let reroll = all_steps(&route.steps)
        .into_iter()
        .find(|s| s.id == "reroll")
        .unwrap();
    let tries = reroll.tries.expect("the loop before the unknown step");
    assert!(
        (partial["orb-of-annulment"] - 2.0).abs() < 1e-9,
        "{partial:?}"
    );
    assert!(
        (partial["perfect-chaos-orb"] - tries).abs() < 1e-9,
        "{partial:?}"
    );
    // The desecration's stage reaches the unknown slam: no tries.
    let desecrate = all_steps(&route.steps)
        .into_iter()
        .find(|s| s.goal.name() == "desecrate")
        .unwrap();
    assert_eq!(desecrate.tries, None);

    let plan = shipped()
        .plan(
            &item("slots/reroll-jewel-two-two.txt"),
            &targets(&[(CURSE, Some(1)), (CHILL, Some(1))]),
            &[],
        )
        .unwrap();
    let route = route_of(&plan, "chaos-reroll");
    let chance = &route.chance;
    assert_eq!(chance.chance, None);
    assert_eq!(chance.uses, None);
    assert_eq!(chance.label, Some(ChanceLabel::Unknown));
    let unknown = chance.unknown.as_ref().expect("names the unknown step");
    assert_eq!(unknown.step.as_deref(), Some("reroll"), "{unknown:?}");
    assert!(!unknown.reason.is_empty());
    let partial = chance.partial.as_ref().expect("a partial total");
    // The annulments down to one modifier come before the Chaos Orb.
    assert!(
        partial.get("orb-of-annulment").copied().unwrap_or(0.0) >= 1.0 - 1e-9,
        "{partial:?}"
    );
    assert!(!partial.contains_key("perfect-chaos-orb"), "{partial:?}");
    assert!(unknown.reason.contains("spawn weights"), "{unknown:?}");

    let control = junk_gone();
    let control = &route_of(&control, "chaos-reroll").chance;
    assert!(
        control.chance.is_some() && control.unknown.is_none(),
        "{control:?}"
    );
}

/// A route's chance carries its weakest link, taken from the data on each
/// chance: with a reveal on it (the last target's desecration, its side
/// full once it misses, so Omen of Light and the bone again) it is an
/// estimate; a route whose only weighed step counts weights is labelled by
/// their source (the control).
#[test]
fn estimate_step_labels_the_route_an_estimate() {
    let plan = shipped()
        .plan(
            &item("slots/rare-2p1s-prefix-missing.txt"),
            &targets(&[
                (MANA, Some(5)),
                (LIFE, Some(4)),
                (ACC, Some(3)),
                (FIRE, Some(5)),
            ]),
            &[],
        )
        .unwrap();
    let route = route_of(&plan, "rare-clean-then-slam");
    let reveal = all_steps(&route.steps)
        .into_iter()
        .find(|s| s.goal.name() == "reveal")
        .expect("the route reveals its last target");
    let p = reveal.odds.as_ref().and_then(Odds::percent).unwrap() / 100.0;
    assert!(p > 0.0 && p < 1.0, "{p}");
    let chance = route.chance.chance.expect("the route has a number");
    assert!((chance - 1.0).abs() < 1e-9, "{chance}");
    assert_eq!(route.chance.label, Some(ChanceLabel::Estimate));
    // The reveal is tried 1 / p times, the bone with it.
    let tries = reveal.tries.unwrap();
    assert!((tries - 1.0 / p).abs() < 1e-6 * tries, "{tries} {p}");

    let plan = junk_gone();
    let route = route_of(&plan, "chaos-reroll");
    let weights = route.steps[0]
        .odds
        .as_ref()
        .and_then(Odds::weights)
        .expect("the reroll counts weights");
    let want = if weights.estimate {
        ChanceLabel::Estimate
    } else if !weights.overrides.is_empty() {
        ChanceLabel::SimulatorWeights
    } else if weights.poe2db.as_ref().is_some_and(|p| p.pre_1_0) {
        ChanceLabel::PreReleaseWeights
    } else {
        ChanceLabel::Poe2dbWeights
    };
    assert_eq!(route.chance.label, Some(want));
    assert!(all_steps(&route.steps)
        .iter()
        .all(|s| s.goal.name() != "reveal"));
}

/// A dagger's weights are poe2db's own and none is from before 1.0, so its
/// route's chance is labelled so. The control: a ring's reroll, whose pool
/// counts Craft of Exile 2's weights too.
#[test]
fn a_dagger_chance_is_labelled_poe2db_weights() {
    let engine = shipped();
    let dagger = item("slots/reroll-bought-fractured-base.txt");
    let list = targets(&[(PHYS, Some(4)), (CRIT, Some(2))]);
    let plan = engine.plan(&dagger, &list, &[]).unwrap();
    let route = route_of(&plan, "chaos-reroll");
    assert_eq!(route.chance.label, Some(ChanceLabel::Poe2dbWeights));
    let weights = route.steps[0].odds.as_ref().and_then(Odds::weights).unwrap();
    assert!(weights.overrides.is_empty() && !weights.poe2db.as_ref().unwrap().pre_1_0);

    let plan = junk_gone();
    let label = route_of(&plan, "chaos-reroll").chance.label;
    assert_eq!(label, Some(ChanceLabel::SimulatorWeights));
}

/// A split removal leads to one state per outcome, with its share, and the
/// route's chance and expected uses count both: on `reroll-safe-swap` the
/// annulment is used once, Essence of Hysteria on the outcome that took the
/// lower tier (half the time), and the Chaos Orb on the other, half its
/// average tries there.
#[test]
fn route_chance_counts_every_outcome_of_a_split_removal() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-safe-swap.txt"),
            &targets(&[(MANA, Some(4)), (REGEN, Some(2))]),
            &[],
        )
        .unwrap();
    let route = route_of(&plan, "chaos-reroll");
    let first = &route.steps[0];
    assert_eq!(first.outcomes.len(), 2);
    let swap = &first.outcomes[0].steps[0];
    assert_eq!(swap.id, "swap");
    let reroll = &first.outcomes[1].steps[0];
    assert_eq!(reroll.id, "reroll");
    let tries = reroll.tries.expect("the loop has its average tries");
    let p = reroll.odds.as_ref().and_then(Odds::percent).unwrap() / 100.0;
    assert!((tries - 1.0 / p).abs() < 1e-6 * tries, "{tries}");

    let chance = &route.chance;
    assert!((chance.chance.unwrap() - 1.0).abs() < 1e-9, "{chance:?}");
    let uses = chance.uses.as_ref().unwrap();
    let close = |id: &str, want: f64| {
        let got = uses.get(id).copied().unwrap_or(0.0);
        assert!(
            (got - want).abs() < 1e-9,
            "{id}: {got}, want {want} ({uses:?})"
        );
    };
    close("orb-of-annulment", 1.0);
    close("essence-of-hysteria", 0.5);
    close(&reroll.action.as_ref().unwrap().uses, 0.5 * tries);
    assert!((first.tries.unwrap() - 1.0).abs() < 1e-9);
    assert!((swap.tries.unwrap() - 1.0).abs() < 1e-9);
}

/// The two chaos reroll routes of an unfractured start carry the
/// recommendation between them with the numbers that decided it; a
/// fractured start has one reroll route and none (the control).
#[test]
fn unfractured_start_recommends_between_its_two_reroll_routes() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-unfractured-start.txt"),
            &targets(&[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4))]),
            &[],
        )
        .unwrap();
    let annul = route_of(&plan, "chaos-reroll");
    let fracture = route_of(&plan, "chaos-reroll-fracture-first");
    let rec = annul.recommendation.as_ref().expect("a recommendation");
    assert_eq!(Some(rec), fracture.recommendation.as_ref());
    assert_eq!(rec.routes.len(), 2);
    for r in [annul, fracture] {
        let per = rec.per_craft[&r.blueprint];
        match (r.chance.chance, r.chance.uses.as_ref()) {
            (Some(p), Some(u)) if p > 1e-9 => {
                let want = u.values().sum::<f64>() / p;
                assert!(
                    (per.unwrap() - want).abs() < 1e-9 * want.max(1.0),
                    "{per:?} {want}"
                );
            }
            (Some(_), Some(_)) => assert_eq!(per, None),
            _ => assert!(rec.missing.contains(&r.blueprint)),
        }
    }
    if rec.missing.is_empty() {
        let best = rec
            .per_craft
            .iter()
            .filter_map(|(id, v)| v.map(|v| (v, id.clone())))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id);
        assert_eq!(rec.recommended, best);
    } else {
        assert_eq!(rec.recommended, None);
    }
    assert!(rec.assumption.contains("starting again"));

    let plan = fractured_start();
    assert!(plan.routes.iter().all(|r| r.recommendation.is_none()));
}

/// A listed route is not projected from the item, so its chance is unknown
/// with that reason, never a number.
#[test]
fn listed_route_chance_is_unknown() {
    let plan = shipped()
        .plan(
            &item("slots/reroll-bought-fractured-base.txt"),
            &targets(&[(PHYS, Some(4)), (CRIT, Some(2))]),
            &[],
        )
        .unwrap();
    for route in &plan.routes {
        if route.order == ch_engine::ch_blueprint::Order::Listed {
            assert_eq!(route.chance.chance, None, "{}", route.blueprint);
            assert!(route.chance.unknown.as_ref().unwrap().step.is_none());
        }
    }
}

/// A Fracturing Orb's miss is followed, never retried: the fractured
/// non-target stays for good. On `fracture/boots-five.txt` (Movement Speed,
/// Life; Fire, Cold Resistance, Dexterity) with Movement Speed, Fire, Cold
/// and Lightning Resistance the targets, `chaos-reroll-fracture-first`'s
/// orb picks one of five: a target three times in five; Life, whose
/// fractured prefix leaves room for the prefix target, once; Dexterity,
/// whose fractured suffix leaves two suffix slots for three suffix targets,
/// once, and that ends the attempt (`fractured-slot-used`). So the chance is
/// four in five, not the orb's three in five and not certain. Omen of
/// Dextral Erasure is blocked: with it a Chaos Orb and Omen of Whittling take
/// the Dexterity, the suffixes' lowest level, before the orb.
#[test]
fn a_fracture_miss_that_leaves_no_room_ends_the_attempt() {
    let plan = shipped()
        .plan(
            &item("fracture/boots-five.txt"),
            &targets(&[
                ("prefix-increased-movement-speed", Some(2)),
                (FIRE, Some(3)),
                ("suffix-to-cold-resistance", Some(3)),
                ("suffix-to-lightning-resistance", None),
            ]),
            &common::blocked(&["omen-of-dextral-erasure"]),
        )
        .unwrap();
    let route = route_of(&plan, "chaos-reroll-fracture-first");
    let fracture = route
        .steps
        .iter()
        .find(|s| s.goal == ch_engine::ch_blueprint::Goal::Fracture)
        .expect("a fracture step");
    let odds = fracture.odds.as_ref().and_then(Odds::percent).unwrap();
    assert!((odds - 60.0).abs() < 1e-9, "{odds}");
    let chance = route.chance.chance.expect("a known chance");
    assert!((chance - 0.8).abs() < 1e-9, "{chance}");
}
