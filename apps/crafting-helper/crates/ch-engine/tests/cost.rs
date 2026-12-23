//! A step's and a route's average cost (docs/models/crafting-cost-spec.md,
//! "What a step and a route cost" and "Comparing routes"): the engine's
//! `cost` module against the cost model, through the case file they share,
//! `tests/items/cost/cost-cases.json` (written by
//! `tools/crafting_helper/cost_model.py`; never edited here), over the
//! chains of `tests/items/slots/route-chance.json`. How an amount is shown
//! ("The cost as one carried amount") is held to the model by
//! `tests/items/cost/carry-cases.json`.

mod common;

use std::collections::BTreeMap;

use ch_engine::chain::{self, recommend, solve, Chain, ChainState, ChanceLabel, Solved, To};
use ch_engine::cost::{
    carried, compare, forges, least_spend, route_cost, spend, step_cost, three_units, BasePrice,
    Basis, Carried, CostError, LeftOut, NoPart, Per, PriceBook, RouteCost, Units,
    BENCH_NOT_COUNTED, CHAOS_ORB, DIVINE_ORB, EXALTED_ORB, MAX_BASE_PRICE, NOT_ITEMS,
};
use ch_engine::{RouteChance, UnknownStep};
use common::items_path;
use serde_json::{json, Map, Value};

fn read_json(rel: &str) -> Value {
    let path = items_path(rel);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// One chain of the chain file, as the engine's [`Chain`], with its states'
/// ids.
struct Recorded {
    chain: Chain,
    ids: Vec<String>,
}

/// The chain file's chains by id.
fn chains() -> BTreeMap<String, Recorded> {
    let file = read_json("slots/route-chance.json");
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
            let start = match to(c["start"].as_str().unwrap()) {
                To::State(i) => i,
                other => panic!("a chain starts at a state, not {other:?}"),
            };
            (
                c["id"].as_str().unwrap().to_string(),
                Recorded {
                    chain: Chain { start, states },
                    ids,
                },
            )
        })
        .collect()
}

fn solved(chains: &BTreeMap<String, Recorded>, id: &str) -> Solved {
    solve(&chains[id].chain).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// Baseline, kept: with no prices (the switch off), the recommendation
/// between the two routes of an unfractured start is the one `recommend`
/// gives by expected uses per finished craft: annulling down, 23 uses
/// against 25 (the chain file's `unfractured-start`). `compare` with no
/// prices gives that same result, unchanged.
#[test]
fn recommendation_without_prices_is_by_uses_baseline() {
    let chains = chains();
    let a = solved(&chains, "fracture-then-reroll");
    let b = solved(&chains, "annul-down-then-reroll");
    let pair: Vec<chain::Compared> = vec![
        ("fracture-then-reroll", a.chance, a.uses.as_ref()),
        ("annul-down-then-reroll", b.chance, b.uses.as_ref()),
    ];
    let by_uses = recommend(&pair);
    assert_eq!(
        by_uses.recommended.as_deref(),
        Some("annul-down-then-reroll")
    );
    assert!((by_uses.per_craft["fracture-then-reroll"].unwrap() - 25.0).abs() < 1e-9);
    assert!((by_uses.per_craft["annul-down-then-reroll"].unwrap() - 23.0).abs() < 1e-9);
    assert!(by_uses.missing.is_empty());

    let (ca, cb) = (
        chance_of(&chains, "fracture-then-reroll"),
        chance_of(&chains, "annul-down-then-reroll"),
    );
    let routes = [
        ("fracture-then-reroll", &ca),
        ("annul-down-then-reroll", &cb),
    ];
    for base in [None, Some(BasePrice::new(5.0).unwrap())] {
        let got = compare(&routes, None, base);
        assert_eq!(got.basis, Basis::Uses);
        assert_eq!(got.by_uses.as_ref(), Some(&by_uses));
        assert_eq!(got.recommended, by_uses.recommended);
        assert!(got.per_item.is_empty() && got.unpriced.is_empty() && !got.base_counted);
    }
}

/// The engine's [`RouteChance`] of a solved chain: the unknown state named
/// by its step, as the route's own chance names it.
fn route_chance(r: &Recorded, s: &Solved) -> RouteChance {
    RouteChance {
        chance: s.chance,
        label: s.label,
        uses: s.uses.clone(),
        unknown: s.unknown.as_ref().map(|u| UnknownStep {
            step: u.state.map(|i| r.chain.states[i].step.clone()),
            reason: u.reason.clone(),
        }),
        partial: s.partial.clone(),
    }
}

fn chance_of(chains: &BTreeMap<String, Recorded>, id: &str) -> RouteChance {
    route_chance(&chains[id], &solved(chains, id))
}

fn book(prices: &[(&str, f64)]) -> PriceBook {
    PriceBook::new(prices.iter().map(|(k, v)| (k.to_string(), *v)).collect()).unwrap()
}

fn uses(list: &[(&str, f64)]) -> BTreeMap<String, f64> {
    list.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
}

/// Expected uses times price, summed: on a step, on an attempt, and per
/// finished item over the chance. The reveal at the Well of Souls spends
/// nothing; its omen is counted.
#[test]
fn cost_is_expected_uses_times_price() {
    let prices = book(&[
        ("perfect-chaos-orb", 2.0),
        ("orb-of-annulment", 4.0),
        ("omen-of-abyssal-echoes", 6.0),
    ]);
    let step = step_cost(&uses(&[("perfect-chaos-orb", 12.5)]), &prices);
    assert!(close(step.cost.unwrap(), 25.0) && step.missing.is_empty());
    let reveal = step_cost(
        &uses(&[("reveal", 2.0), ("omen-of-abyssal-echoes", 2.0)]),
        &prices,
    );
    assert!(close(reveal.cost.unwrap(), 12.0), "{reveal:?}");

    let chance = RouteChance {
        chance: Some(0.5),
        label: Some(ChanceLabel::PreReleaseWeights),
        uses: Some(uses(&[
            ("perfect-chaos-orb", 5.0),
            ("orb-of-annulment", 0.25),
        ])),
        unknown: None,
        partial: None,
    };
    let cost = route_cost(&chance, &prices, None);
    assert!(close(cost.attempt.unwrap(), 5.0 * 2.0 + 0.25 * 4.0));
    assert!(close(cost.per_item.unwrap(), 11.0 / 0.5));
    assert!(cost.complete && !cost.certain && !cost.base_counted);
    assert_eq!(cost.label, Some(ChanceLabel::PreReleaseWeights));

    // A certain route: no per-item line of its own, the number is still
    // the attempt's (plus the base).
    let certain = RouteChance {
        chance: Some(1.0),
        ..chance.clone()
    };
    let cost = route_cost(&certain, &prices, None);
    assert!(cost.certain && close(cost.per_item.unwrap(), 11.0));
    // A route that never finishes has no cost per finished item.
    let never = RouteChance {
        chance: Some(0.0),
        ..chance
    };
    assert_eq!(route_cost(&never, &prices, None).per_item, None);
}

/// A currency with no price is left out of the total and named with its
/// expected uses, never counted as zero; a step that spends one has no
/// number; with nothing priced there is no number at all. A price that is
/// not a positive number is refused, not read as free.
#[test]
fn missing_price_gives_a_partial_total_and_names_it() {
    let prices = book(&[("perfect-chaos-orb", 2.0)]);
    let spent = spend(
        &uses(&[("perfect-chaos-orb", 5.0), ("omen-of-light", 1.5)]),
        &prices,
    );
    assert!(close(spent.cost.unwrap(), 10.0));
    assert_eq!(spent.missing.len(), 1);
    assert_eq!(spent.missing[0].id, "omen-of-light");
    assert!(close(spent.missing[0].uses, 1.5));

    let step = step_cost(
        &uses(&[("perfect-chaos-orb", 5.0), ("omen-of-light", 1.5)]),
        &prices,
    );
    assert_eq!(step.cost, None);
    assert_eq!(step.missing[0].id, "omen-of-light");

    let nothing = spend(&uses(&[("omen-of-light", 1.5)]), &prices);
    assert_eq!(nothing.cost, None);

    let chance = RouteChance {
        chance: Some(0.5),
        label: None,
        uses: Some(uses(&[("perfect-chaos-orb", 5.0), ("omen-of-light", 1.5)])),
        unknown: None,
        partial: None,
    };
    let cost = route_cost(&chance, &prices, None);
    assert!(!cost.complete);
    assert!(close(cost.attempt.unwrap(), 10.0));
    assert_eq!(cost.missing[0].id, "omen-of-light");

    // The negative control: zero, a negative and a non-number are no
    // prices, and the book refuses them whole.
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut map = BTreeMap::new();
        map.insert("perfect-chaos-orb".to_string(), 2.0);
        map.insert("omen-of-light".to_string(), bad);
        assert!(
            matches!(PriceBook::new(map), Err(CostError::BadPrice { .. })),
            "{bad}"
        );
    }
}

/// A route that reaches a step with unknown odds: the total up to the
/// first time it reaches that step, the step named, and no chance or cost
/// per finished item; an unpriced currency on the way is named too.
#[test]
fn unknown_odds_give_a_partial_total_and_name_the_step() {
    let chains = chains();
    let chance = chance_of(&chains, "unknown-reveal");
    let all = book(&[
        ("perfect-chaos-orb", 2.0),
        ("desecrate", 2.0),
        ("omen-of-sinistral-necromancy", 8.0),
        ("omen-of-abyssal-echoes", 6.0),
    ]);
    let cost = route_cost(&chance, &all, Some(BasePrice::new(5.0).unwrap()));
    // 10 Chaos Orbs, one bone and one omen before the reveal; the reveal's
    // own omen is past the partial total.
    assert!(
        close(cost.attempt.unwrap(), 10.0 * 2.0 + 2.0 + 8.0),
        "{cost:?}"
    );
    assert_eq!(
        cost.unknown.as_ref().and_then(|u| u.step.as_deref()),
        Some("reveal")
    );
    assert_eq!(cost.chance, None);
    assert_eq!(cost.per_item, None);
    assert!(!cost.complete && !cost.base_counted);
    assert_eq!(cost.label, Some(ChanceLabel::Unknown));

    let without_omen = book(&[("perfect-chaos-orb", 2.0), ("desecrate", 2.0)]);
    let cost = route_cost(&chance, &without_omen, None);
    assert!(close(cost.attempt.unwrap(), 22.0));
    assert_eq!(cost.missing.len(), 1);
    assert_eq!(cost.missing[0].id, "omen-of-sinistral-necromancy");
}

/// The base price is the only typed price, kept apart from the currency
/// prices: counted once per attempt in the cost per finished item and
/// never in the attempt's own cost; 0 is a price; an empty one leaves the
/// base out and says so. A base that is not a number from 0 up to the
/// bound is refused.
#[test]
fn base_price_is_kept_apart() {
    let chains = chains();
    let chance = chance_of(&chains, "fracture-then-reroll");
    let prices = book(&[
        ("fracturing-orb", 60.0),
        ("orb-of-annulment", 4.0),
        ("perfect-chaos-orb", 2.0),
    ]);
    let none = route_cost(&chance, &prices, None);
    let ten = route_cost(&chance, &prices, Some(BasePrice::new(10.0).unwrap()));
    let zero = route_cost(&chance, &prices, Some(BasePrice::new(0.0).unwrap()));
    assert_eq!(none.attempt, ten.attempt);
    assert!(close(
        ten.per_item.unwrap() - none.per_item.unwrap(),
        10.0 / 0.25
    ));
    assert!(close(zero.per_item.unwrap(), none.per_item.unwrap()));
    assert!(!none.base_counted && ten.base_counted && zero.base_counted);
    // No base price is a price of none of the currencies.
    assert!(prices.get("base").is_none());

    for bad in [-0.5, f64::NAN, f64::INFINITY, MAX_BASE_PRICE * 2.0] {
        assert!(
            matches!(BasePrice::new(bad), Err(CostError::BadBase { .. })),
            "{bad}"
        );
    }
    assert!(BasePrice::new(MAX_BASE_PRICE).is_ok());
}

/// By cost per finished item only when every currency of both routes has a
/// price: a cheap Fracturing Orb makes cost recommend the route uses do
/// not. One price missing, and the comparison is by uses as before, naming
/// the currency that kept it there.
#[test]
fn routes_are_compared_by_cost_only_when_every_price_is_known() {
    let chains = chains();
    let (a, b) = (
        chance_of(&chains, "fracture-then-reroll"),
        chance_of(&chains, "annul-down-then-reroll"),
    );
    let routes = [("fracture-then-reroll", &a), ("annul-down-then-reroll", &b)];
    let cheap = book(&[
        ("fracturing-orb", 1.0),
        ("orb-of-annulment", 4.0),
        ("perfect-chaos-orb", 2.0),
    ]);
    let by_cost = compare(&routes, Some(&cheap), None);
    assert_eq!(by_cost.basis, Basis::Cost);
    // (1 + 1 + 10) / 0.25 = 48 against 12 + 40 = 52.
    assert_eq!(by_cost.recommended.as_deref(), Some("fracture-then-reroll"));
    assert!(close(
        by_cost.per_item["fracture-then-reroll"].unwrap(),
        48.0
    ));
    assert!(close(
        by_cost.per_item["annul-down-then-reroll"].unwrap(),
        52.0
    ));
    assert!(!by_cost.base_counted && by_cost.by_uses.is_none());

    let unpriced = book(&[("orb-of-annulment", 4.0), ("perfect-chaos-orb", 2.0)]);
    let by_uses = compare(&routes, Some(&unpriced), None);
    assert_eq!(by_uses.basis, Basis::Uses);
    assert_eq!(
        by_uses.recommended.as_deref(),
        Some("annul-down-then-reroll")
    );
    assert_eq!(by_uses.unpriced, ["fracturing-orb"]);
    assert!(by_uses.per_item.is_empty());
}

/// The headline in three units: per finished item below certain, the
/// Exalted total over the Chaos and Divine Orb's prices, and a breakdown
/// whose shares (and the base's) sum to it.
#[test]
fn three_units_convert_the_exalted_total() {
    let chains = chains();
    let removal = [
        ("orb-of-annulment", 4.0),
        ("perfect-exalted-orb", 20.0),
        ("omen-of-sinistral-exaltation", 30.0),
        ("omen-of-sinistral-annulment", 15.0),
        (CHAOS_ORB, 10.0),
        (DIVINE_ORB, 250.0),
    ];
    let u = three_units(&chance_of(&chains, "uncertain-removal"), &book(&removal), None).unwrap();
    let per_item = (3.25 * 4.0 + 3.0 * 20.0 + 3.0 * 30.0 + 2.25 * 15.0) / 0.75;
    assert_eq!(u.per, Per::Item);
    assert!(close(u.exalted, per_item), "{u:?}");
    assert!(close(u.chaos.unwrap(), per_item / 10.0));
    assert!(close(u.divine.unwrap(), per_item / 250.0));
    assert!(!u.at_least && u.base.is_none());
    let ids: Vec<&str> = u.breakdown.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "omen-of-sinistral-annulment",
            "omen-of-sinistral-exaltation",
            "orb-of-annulment",
            "perfect-exalted-orb"
        ]
    );
    assert!(close(u.breakdown[2].uses, 3.25 / 0.75));
    assert!(close(u.breakdown.iter().map(|s| s.share).sum::<f64>(), per_item));

    // A certain route: per attempt, the base counted once, the reveal not
    // listed (its omen is).
    let reroll = [
        ("orb-of-annulment", 4.0),
        ("perfect-chaos-orb", 2.0),
        ("desecrate", 2.0),
        ("omen-of-dextral-necromancy", 8.0),
        ("omen-of-abyssal-echoes", 6.0),
        ("omen-of-light", 25.0),
    ];
    let chance = chance_of(&chains, "reroll-fractured-start");
    let attempt = route_cost(&chance, &book(&reroll), None).attempt.unwrap();
    let u = three_units(&chance, &book(&reroll), Some(BasePrice::new(5.0).unwrap())).unwrap();
    assert_eq!(u.per, Per::Attempt);
    assert!(close(u.exalted, attempt + 5.0));
    assert_eq!(u.base, Some(5.0));
    assert!(u.breakdown.iter().all(|s| s.id != "reveal"));
    assert!(close(
        u.breakdown.iter().map(|s| s.share).sum::<f64>() + 5.0,
        u.exalted
    ));
}

/// An orb with no price that hour has no amount; the others still show. A
/// partial total is "at least", and nothing priced is no headline.
#[test]
fn a_unit_without_a_rate_is_left_out() {
    let chains = chains();
    let chance = chance_of(&chains, "uncertain-removal");
    let mut prices = vec![
        ("orb-of-annulment", 4.0),
        ("perfect-exalted-orb", 20.0),
        ("omen-of-sinistral-exaltation", 30.0),
        ("omen-of-sinistral-annulment", 15.0),
        (CHAOS_ORB, 10.0),
    ];
    let u: Units = three_units(&chance, &book(&prices), None).unwrap();
    assert_eq!(u.divine, None);
    assert!(close(u.chaos.unwrap(), u.exalted / 10.0));
    // The control: priced, it shows.
    prices.push((DIVINE_ORB, 250.0));
    assert!(three_units(&chance, &book(&prices), None)
        .unwrap()
        .divine
        .is_some());

    let partial = three_units(
        &chance_of(&chains, "unknown-reveal"),
        &book(&[("perfect-chaos-orb", 2.0), ("desecrate", 2.0)]),
        None,
    )
    .unwrap();
    assert_eq!(partial.per, Per::Attempt);
    assert!(partial.at_least);
    assert_eq!((partial.chaos, partial.divine), (None, None));
    assert_eq!(three_units(&chance, &PriceBook::default(), None), None);
}

fn units_json(u: Option<Units>) -> Value {
    let Some(u) = u else {
        return Value::Null;
    };
    json!({
        "basis": match u.per { Per::Item => "per-item", Per::Attempt => "attempt" },
        "exalted": u.exalted,
        "chaos": u.chaos,
        "divine": u.divine,
        "at_least": u.at_least,
        "breakdown": u.breakdown.iter().map(|s| json!({
            "id": s.id, "uses": s.uses, "price": s.price, "share": s.share,
        })).collect::<Vec<_>>(),
        "base": u.base,
    })
}

// --- the case file, against the model -------------------------------------

fn missing_json(list: &[ch_engine::cost::Unpriced]) -> Value {
    Value::Array(
        list.iter()
            .map(|m| json!({"id": m.id, "uses": m.uses}))
            .collect(),
    )
}

/// What the engine gives for one route of a case, in the case file's record.
fn route_record(r: &Recorded, s: &Solved, cost: &RouteCost, prices: &PriceBook) -> Value {
    let steps: Map<String, Value> = s
        .tries
        .iter()
        .map(|(&i, &t)| {
            let st = &r.chain.states[i];
            let spent: BTreeMap<String, f64> =
                st.uses.iter().map(|(k, n)| (k.clone(), t * n)).collect();
            let c = step_cost(&spent, prices);
            (
                r.ids[i].clone(),
                json!({"cost": c.cost, "missing": missing_json(&c.missing)}),
            )
        })
        .collect();
    json!({
        "attempt": cost.attempt,
        "complete": cost.complete,
        "missing": missing_json(&cost.missing),
        "unknown": s.unknown.as_ref().map(|u| {
            let i = u.state.expect("a recorded chain is under the cap");
            json!({"state": r.ids[i], "step": r.chain.states[i].step, "reason": u.reason})
        }),
        "label": cost.label.map(ChanceLabel::name),
        "chance": cost.chance,
        "certain": cost.certain,
        "per_item": cost.per_item,
        "base_counted": cost.base_counted,
        "steps": Value::Object(steps),
    })
}

/// Where `got` departs from `want`: numbers within 1e-9, objects key by
/// key, lists item by item.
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
        (Value::Array(g), Value::Array(w)) if g.len() == w.len() => {
            for (i, (g, w)) in g.iter().zip(w).enumerate() {
                differences(&format!("{at}[{i}]"), g, w, out);
            }
        }
        (g, w) if g != w => out.push(format!("{at}: engine {g}, recorded {w}")),
        _ => {}
    }
}

/// What the engine gives for one case of the cost file.
fn case_record(chains: &BTreeMap<String, Recorded>, case: &Value) -> Value {
    let prices: Option<PriceBook> = case["prices"].as_object().map(|p| {
        PriceBook::new(
            p.iter()
                .map(|(k, v)| (k.clone(), v.as_f64().unwrap()))
                .collect(),
        )
        .unwrap()
    });
    let base = case["base_price"]
        .as_f64()
        .map(|b| BasePrice::new(b).unwrap());
    let empty = PriceBook::default();
    let book = prices.as_ref().unwrap_or(&empty);
    let ids: Vec<&str> = case["routes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let mut routes = Map::new();
    let mut chances = Vec::new();
    for id in &ids {
        let r = &chains[*id];
        let s = solved(chains, id);
        let chance = route_chance(r, &s);
        let cost = route_cost(&chance, book, base);
        let mut record = route_record(r, &s, &cost, book);
        if case["units"].as_bool() == Some(true) {
            record["units"] = units_json(three_units(&chance, book, base));
        }
        routes.insert(id.to_string(), record);
        chances.push((*id, chance));
    }
    let mut out = json!({ "routes": Value::Object(routes) });
    if case["compare"].as_bool() == Some(true) {
        let pairs: Vec<(&str, &RouteChance)> = chances.iter().map(|(id, c)| (*id, c)).collect();
        let c = compare(&pairs, prices.as_ref(), base);
        let opt_map = |m: &BTreeMap<String, Option<f64>>| {
            Value::Object(m.iter().map(|(k, v)| (k.clone(), json!(v))).collect())
        };
        out["comparison"] = json!({
            "basis": match c.basis { Basis::Cost => "cost", Basis::Uses => "uses" },
            "recommended": c.recommended,
            "per_item": (c.basis == Basis::Cost).then(|| opt_map(&c.per_item)),
            "base_counted": c.base_counted,
            "per_craft": c.by_uses.as_ref().map(|r| opt_map(&r.per_craft)),
            "missing": c.by_uses.as_ref().map_or_else(Vec::new, |r| r.missing.clone()),
            "unpriced": c.unpriced,
        });
    }
    out
}

/// The engine reproduces every case of the cost file, every kind the
/// README names among them, within 1e-9.
#[test]
fn cost_matches_the_model_cases() {
    let file = read_json("cost/cost-cases.json");
    let chains = chains();
    let cases = file["cases"].as_array().expect("`cases` is a list");
    let kinds: std::collections::BTreeSet<&str> =
        cases.iter().map(|c| c["kind"].as_str().unwrap()).collect();
    for kind in [
        "all-priced",
        "missing-price",
        "unknown-step",
        "certain-route",
        "with-base-price",
        "no-base-price",
        "compare-by-cost",
        "compare-falls-back-to-uses",
        "three-units",
        "unit-without-price",
    ] {
        assert!(kinds.contains(kind), "no {kind} case");
    }
    let mut out = Vec::new();
    for case in cases {
        let id = case["id"].as_str().unwrap();
        differences(id, &case_record(&chains, case), &case["expect"], &mut out);
    }
    assert!(out.is_empty(), "{}", out.join("\n"));

    // The comparison catches a changed expectation (its negative control).
    let case = &cases[0];
    let mut want = case["expect"].clone();
    let route = case["routes"][0].as_str().unwrap();
    let was = want["routes"][route]["attempt"].as_f64().unwrap();
    want["routes"][route]["attempt"] = json!(was + 1e-6);
    let mut out = Vec::new();
    differences("changed", &case_record(&chains, case), &want, &mut out);
    assert_eq!(out.len(), 1, "{out:?}");
}

// --- the carried amount ---------------------------------------------------

fn carried_json(c: &Carried) -> Value {
    json!({
        "parts": {"divine": c.divine, "chaos": c.chaos, "exalted": c.exalted},
        "text": c.to_string(),
        "left_out": c.left_out.iter().map(|l| json!({
            "id": l.id,
            "why": match l.why { NoPart::NoPrice => "no-price", NoPart::NotAbove => "not-above" },
        })).collect::<Vec<_>>(),
    })
}

fn carried_text(exalted: f64, chaos: Option<f64>, divine: Option<f64>) -> String {
    carried(exalted, chaos, divine).unwrap().to_string()
}

/// The engine writes every case of the carry file as the model does.
#[test]
fn carry_cases_match_the_engine() {
    let file = read_json("cost/carry-cases.json");
    let cases = file["cases"].as_array().expect("`cases` is a list");
    let kinds: std::collections::BTreeSet<&str> =
        cases.iter().map(|c| c["kind"].as_str().unwrap()).collect();
    for kind in ["filled", "zero-part", "rounded", "carried", "below-one", "left-out"] {
        assert!(kinds.contains(kind), "no {kind} case");
    }
    let record = |case: &Value| {
        let c = carried(
            case["exalted"].as_f64().unwrap(),
            case["chaos"].as_f64(),
            case["divine"].as_f64(),
        );
        carried_json(&c.expect("a case is above 0"))
    };
    let mut out = Vec::new();
    for case in cases {
        differences(case["id"].as_str().unwrap(), &record(case), &case["expect"], &mut out);
    }
    assert!(out.is_empty(), "{}", out.join("\n"));

    // The comparison catches a changed expectation (its negative control).
    let mut want = cases[0]["expect"].clone();
    want["text"] = json!("375 Exalted");
    let mut out = Vec::new();
    differences("changed", &record(&cases[0]), &want, &mut out);
    assert_eq!(out.len(), 1, "{out:?}");
}

/// Over many amounts and rates: the Exalted part is worth less than a Chaos
/// Orb, the Chaos and Exalted parts together less than a Divine Orb, and
/// what is shown is within half an Exalted Orb of the amount. The control
/// fills and rounds without carrying and breaks the first two, each often.
#[test]
fn a_part_never_holds_a_whole_next_orb() {
    let rates = [
        (Some(8.0), Some(400.0)),
        (Some(20.0), Some(300.0)),
        (Some(7.6), Some(100.6)),
        (Some(11.8), Some(243.2)),
        (Some(1.3), Some(1.9)),
        (Some(2.5), Some(7.0)),
        (Some(8.0), Some(8.4)),
        (Some(1.000001), Some(250.5)),
        (Some(0.8), Some(100.6)),
        (Some(8.3), Some(6.0)),
        (Some(8.3), None),
        (None, Some(100.6)),
        (None, None),
    ];
    let (mut chaos_uncarried, mut divine_uncarried) = (0, 0);
    for (chaos, divine) in rates {
        // Small steps, and the amounts just around whole orbs.
        let mut amounts: Vec<f64> = (1..6000).map(|i| f64::from(i) * 0.137).collect();
        for orb in [chaos, divine].into_iter().flatten() {
            for n in 1..60 {
                for off in [-0.6, -0.5, -0.4, -1e-12, 0.0, 1e-12, 0.4, 0.5, 0.6] {
                    amounts.push(f64::from(n) * orb + off);
                }
            }
        }
        for e in amounts.into_iter().filter(|e| *e > 0.0) {
            let got = carried(e, chaos, divine).unwrap();
            let at = format!("{e} at {chaos:?}/{divine:?}: {got:?}");
            // A part is there exactly for an orb that is not left out.
            let out = |id: &str| got.left_out.iter().any(|l| l.id == id);
            assert_eq!(got.chaos.is_none(), out(CHAOS_ORB), "{at}");
            assert_eq!(got.divine.is_none(), out(DIVINE_ORB), "{at}");
            let x = got.exalted as f64;
            let c = got.chaos.map(|_| chaos.unwrap());
            let d = got.divine.map(|_| divine.unwrap());
            let low = got.chaos.unwrap_or(0) as f64 * c.unwrap_or(0.0) + x;
            assert!(c.is_none_or(|c| x < c), "{at}");
            assert!(d.is_none_or(|d| low < d), "{at}");
            let shown = got.divine.unwrap_or(0) as f64 * d.unwrap_or(0.0) + low;
            assert!((shown - e).abs() <= 0.5 + 1e-6, "{at}");

            let after_divine = d.map_or(e, |d| e % d);
            let whole = c.map_or(0.0, |c| (after_divine / c).floor() * c);
            let rest = (after_divine - whole + 0.5).floor();
            chaos_uncarried += usize::from(c.is_some_and(|c| rest >= c));
            divine_uncarried += usize::from(d.is_some_and(|d| whole + rest >= d));
        }
    }
    assert!(chaos_uncarried > 100, "{chaos_uncarried}");
    assert!(divine_uncarried > 100, "{divine_uncarried}");
}

/// A zero part is left out wherever it stands, in the words and in the
/// parts shown; an orb with a part of zero is not one that is left out.
#[test]
fn zero_parts_are_left_out() {
    let (c, d) = (Some(20.0), Some(300.0));
    assert_eq!(carried_text(375.0, c, d), "1 Divine, 3 Chaos, 15 Exalted");
    assert_eq!(carried_text(300.0, c, d), "1 Divine");
    assert_eq!(carried_text(315.0, c, d), "1 Divine, 15 Exalted");
    assert_eq!(carried_text(360.0, c, d), "1 Divine, 3 Chaos");
    assert_eq!(carried_text(60.0, c, d), "3 Chaos");
    assert_eq!(carried_text(15.0, c, d), "15 Exalted");
    let middle = carried(315.0, c, d).unwrap();
    assert_eq!(middle.shown(), [(DIVINE_ORB, 1), (EXALTED_ORB, 15)]);
    assert_eq!(middle.chaos, Some(0));
    assert!(middle.left_out.is_empty());
    assert_eq!(carried_text(1_234_567.0, None, None), "1,234,567 Exalted");
}

/// An orb with no price, or worth no more than the orb below it, has no
/// part and is named with which of the two it is.
#[test]
fn an_orb_without_a_price_or_not_above_the_one_below_is_left_out_and_named() {
    let of = |e, c, d| {
        let got = carried(e, c, d).unwrap();
        (got.to_string(), got.left_out)
    };
    let out = |id, why| LeftOut { id, why };
    assert_eq!(
        of(837.0, None, Some(400.0)),
        ("2 Divine, 37 Exalted".into(), vec![out(CHAOS_ORB, NoPart::NoPrice)])
    );
    assert_eq!(
        of(3299.0, Some(8.0), None),
        ("412 Chaos, 3 Exalted".into(), vec![out(DIVINE_ORB, NoPart::NoPrice)])
    );
    // Worth the same as the orb below is not above it.
    for chaos in [0.8, 1.0] {
        assert_eq!(
            of(527.0, Some(chaos), Some(400.0)),
            ("1 Divine, 127 Exalted".into(), vec![out(CHAOS_ORB, NoPart::NotAbove)])
        );
    }
    for divine in [6.0, 8.0] {
        assert_eq!(
            of(50.0, Some(8.0), Some(divine)),
            ("6 Chaos, 2 Exalted".into(), vec![out(DIVINE_ORB, NoPart::NotAbove)])
        );
    }
    // With no Chaos part the orb below the Divine Orb is the Exalted Orb.
    assert_eq!(of(50.0, Some(0.8), Some(6.0)).0, "8 Divine, 2 Exalted");
    assert_eq!(
        of(50.0, Some(0.8), None).1,
        [out(CHAOS_ORB, NoPart::NotAbove), out(DIVINE_ORB, NoPart::NoPrice)]
    );
    // The control: both above the one below, nothing is left out.
    assert!(of(50.0, Some(8.0), Some(400.0)).1.is_empty());
}

/// An amount that rounds to nothing says it is less than one; exactly 0 is
/// no cost line, and neither is anything that is not an amount.
#[test]
fn an_amount_below_one_exalted_says_so() {
    let (c, d) = (Some(8.0), Some(400.0));
    for e in [0.49, 0.3, 1e-9] {
        assert_eq!(carried_text(e, c, d), "less than 1 Exalted");
        assert_eq!(carried_text(e, None, None), "less than 1 Exalted");
        assert!(carried(e, c, d).unwrap().shown().is_empty());
    }
    assert_eq!(carried_text(0.5, c, d), "1 Exalted");
    for e in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(carried(e, c, d), None, "{e}");
    }
}

/// What one use of each step spends, priced, summed along `steps` (a list
/// with no split): its currency and each omen once, a manual step nothing,
/// as the chain counts one use.
fn one_pass(steps: &[ch_engine::StepView], prices: &PriceBook) -> f64 {
    use ch_engine::ch_blueprint::catalogue::Effect;
    steps
        .iter()
        .map(|s| {
            assert!(s.outcomes.is_empty(), "{} splits", s.id);
            let Some(a) = s.action.as_ref() else { return 0.0 };
            if s.goal == ch_engine::ch_blueprint::Goal::Manual || a.effect == Effect::Manual {
                return 0.0;
            }
            std::iter::once(&a.uses)
                .chain(&a.omens)
                .filter(|id| !NOT_ITEMS.contains(&id.as_str()))
                .map(|id| prices.get(id).unwrap_or_else(|| panic!("no price for {id}")))
                .sum::<f64>()
        })
        .sum()
}

/// Every catalogue item `route` spends (its chance's uses and every step's
/// action, outcomes included), priced 1, 2, 3, … Exalted Orbs in id order.
fn priced_one_two_three(route: &ch_engine::Route) -> PriceBook {
    fn walk(steps: &[ch_engine::StepView], out: &mut std::collections::BTreeSet<String>) {
        for s in steps {
            if let Some(a) = &s.action {
                out.insert(a.uses.clone());
                out.extend(a.omens.iter().cloned());
            }
            for o in &s.outcomes {
                walk(&o.steps, out);
            }
        }
    }
    let mut ids: std::collections::BTreeSet<String> =
        route.chance.uses.iter().flat_map(|u| u.keys().cloned()).collect();
    walk(&route.steps, &mut ids);
    PriceBook::new(ids.into_iter().enumerate().map(|(i, id)| (id, (i + 1) as f64)).collect()).unwrap()
}

/// The least a finished item can cost (the better-route proposal's first
/// cost line, docs/models/crafting-slots-spec.md § "A better route while
/// guiding"): one pass down the route's hit path, every step landing on its
/// first use, so each step's currency and omens once. On
/// `fracture/boots-five.txt` with Movement Speed, Fire, Cold and Lightning
/// Resistance the targets, `chaos-reroll-fracture-first` (four in five,
/// its steps able to miss): the plain sum of its steps, below the average
/// per finished item; a price left out gives the partial and names it.
#[test]
fn least_cost_is_one_use_of_each_step_on_the_hit_path() {
    let plan = common::shipped()
        .plan(
            &common::item("fracture/boots-five.txt"),
            &common::targets(&[
                ("prefix-increased-movement-speed", Some(2)),
                ("suffix-to-fire-resistance", Some(3)),
                ("suffix-to-cold-resistance", Some(3)),
                ("suffix-to-lightning-resistance", None),
            ]),
            &[],
        )
        .unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "chaos-reroll-fracture-first")
        .expect("the fracture route");
    let prices = priced_one_two_three(route);
    let want = one_pass(&route.steps, &prices);
    assert!(want > 0.0);
    let least = least_spend(&route.steps, &prices).expect("a hit path that finishes");
    assert!(least.missing.is_empty(), "{:?}", least.missing);
    assert!(close(least.cost.unwrap(), want), "{:?} against {want}", least.cost);
    // The average to finish counts the misses and the restarts: more.
    let average = route_cost(&route.chance, &prices, None).per_item.expect("a known chance");
    assert!(least.cost.unwrap() < average, "{:?} against {average}", least.cost);
    // A price left out: the partial, the currency named once a use.
    let first = route.steps[0].action.as_ref().unwrap().uses.clone();
    let mut fewer: BTreeMap<String, f64> = BTreeMap::new();
    for s in priced_ids(route) {
        if s != first {
            fewer.insert(s.clone(), prices.get(&s).unwrap());
        }
    }
    let fewer = PriceBook::new(fewer).unwrap();
    let partial = least_spend(&route.steps, &fewer).unwrap();
    let gone = prices.get(&first).unwrap();
    let count = route
        .steps
        .iter()
        .filter(|s| s.action.as_ref().is_some_and(|a| a.uses == first || a.omens.contains(&first)))
        .count() as f64;
    assert!(close(partial.cost.unwrap(), want - gone * count), "{partial:?}");
    assert_eq!(partial.missing.len(), 1);
    assert_eq!((partial.missing[0].id.as_str(), partial.missing[0].uses), (first.as_str(), count));
}

/// A route that leaves a Bloodmark (docs/models/crafting-slots-spec.md,
/// "Marks as recovery"): its vial is a catalogue item like any other, counted
/// at its price or named without one, and the Forgemaster's Bench is counted
/// nowhere and said not to be. The missed essence: Essence of Hysteria again
/// after the mark, both certain.
#[test]
fn a_route_with_a_mark_counts_the_vial() {
    let it = common::parse(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: 76\n--------\n\
         { Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n\
         { Crafted Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n\
         +23(21-25)% to Cold Resistance\n",
    );
    let list = common::targets(&[("suffix-increased-mana-regeneration-rate", Some(2))]);
    // The Forgemark currencies are tried first; blocked, the vial is left.
    let golds = common::blocked(&["vermilion-gold", "auric-gold", "eternal-gold"]);
    let plan = common::shipped().plan_with_marks(&it, &list, &golds, true).unwrap();
    let route = plan
        .routes
        .iter()
        .find(|r| r.blueprint == "rare-clean-then-slam")
        .expect("the route");
    let (vial, essence) = ("bloodvial-of-rithva", "essence-of-hysteria");
    let want = uses(&[(essence, 1.0), (vial, 1.0)]);
    assert_eq!(route.chance.uses.as_ref(), Some(&want));

    let cost = route_cost(&route.chance, &book(&[(vial, 40.0), (essence, 3.0)]), None);
    assert!(cost.complete && cost.missing.is_empty(), "{cost:?}");
    assert!(close(cost.per_item.unwrap(), 43.0), "{cost:?}");
    let least = least_spend(&route.steps, &book(&[(vial, 40.0), (essence, 3.0)])).unwrap();
    assert!(least.missing.is_empty(), "{least:?}");
    assert!(close(least.cost.unwrap(), 43.0), "{least:?}");

    // No price for the vial: left out and named with its use.
    let cost = route_cost(&route.chance, &book(&[(essence, 3.0)]), None);
    assert!(close(cost.attempt.unwrap(), 3.0) && !cost.complete, "{cost:?}");
    let missing: Vec<_> = cost.missing.iter().map(|m| (m.id.as_str(), m.uses)).collect();
    assert_eq!(missing, [(vial, 1.0)]);

    // The bench: no use, and a line of its own.
    assert!(forges(&route.steps));
    assert!(BENCH_NOT_COUNTED.contains("Forgemaster's Bench is not counted"));
    let off = common::shipped().plan(&it, &list, &[]).unwrap();
    assert!(off.routes.iter().all(|r| !forges(&r.steps)));
}

fn priced_ids(route: &ch_engine::Route) -> Vec<String> {
    let book = priced_one_two_three(route);
    let mut ids = Vec::new();
    let mut i = 1.0;
    // The ids in price order are the ids in id order.
    let mut all: Vec<String> = Vec::new();
    fn walk(steps: &[ch_engine::StepView], out: &mut Vec<String>) {
        for s in steps {
            if let Some(a) = &s.action {
                out.push(a.uses.clone());
                out.extend(a.omens.iter().cloned());
            }
            for o in &s.outcomes {
                walk(&o.steps, out);
            }
        }
    }
    walk(&route.steps, &mut all);
    all.extend(route.chance.uses.iter().flat_map(|u| u.keys().cloned()));
    all.sort();
    all.dedup();
    for id in all {
        assert_eq!(book.get(&id), Some(i));
        ids.push(id);
        i += 1.0;
    }
    ids
}

/// At a split removal the hit path goes on along the outcome whose own hit
/// path costs least: on `reroll-safe-swap` the annulment, then either
/// Essence of Hysteria (the lower tier taken) or the Chaos Orb loop (the
/// junk taken). With the essence dear the Chaos Orb's outcome is the least,
/// and with it cheap the essence's.
#[test]
fn least_cost_takes_the_cheaper_outcome_of_a_split() {
    let plan = common::shipped()
        .plan(
            &common::item("slots/reroll-safe-swap.txt"),
            &common::targets(&[
                ("prefix-to-maximum-mana", Some(4)),
                ("suffix-increased-mana-regeneration-rate", Some(2)),
            ]),
            &[],
        )
        .unwrap();
    let route = plan.routes.iter().find(|r| r.blueprint == "chaos-reroll").unwrap();
    let first = &route.steps[0];
    assert_eq!(first.outcomes.len(), 2);
    let ids = priced_ids(route);
    for essence_price in [1000.0, 0.001] {
        let mut prices: BTreeMap<String, f64> = ids.iter().map(|id| (id.clone(), 1.0)).collect();
        prices.insert("essence-of-hysteria".to_string(), essence_price);
        let prices = PriceBook::new(prices).unwrap();
        let head = one_pass(&route.steps[..1].iter().cloned().map(|mut s| {
            s.outcomes.clear();
            s
        }).collect::<Vec<_>>(), &prices);
        let each: Vec<f64> = first.outcomes.iter().map(|o| one_pass(&o.steps, &prices)).collect();
        let want = head + each.iter().cloned().fold(f64::INFINITY, f64::min);
        let least = least_spend(&route.steps, &prices).unwrap();
        assert!(close(least.cost.unwrap(), want), "{essence_price}: {:?} against {want} ({each:?})", least.cost);
        assert!(each[0] != each[1], "{each:?}");
    }
}
