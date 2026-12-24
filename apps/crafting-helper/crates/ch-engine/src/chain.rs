//! The route chain (docs/models/crafting-slots-spec.md, "Route chance and
//! expected uses"): a route's item states, each with the step taken there
//! and that step's outcomes, solved exactly as an absorbing chain. The
//! chance of reaching done, the expected uses of every catalogue item over
//! one attempt, each step's average tries, and, when a step's odds are
//! unknown, that step with the partial total. Never simulated: the slot
//! model (`tools/crafting_helper/slot_model.py`, `solve_chain`) is the twin
//! of [`solve`], and `tests/items/slots/route-chance.json` pins both.
//!
//! [`solve`] takes an abstract [`Chain`]; `chance` builds one from a
//! state-ordered route on an item.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

use serde::Serialize;

/// Over this many states the route's chance is unknown, with that reason.
pub const STATE_CAP: usize = 1000;

/// Two values within this are the same (the spec's 1e-9).
pub const TOLERANCE: f64 = 1e-9;

/// A route chance's weakest link, weakest first: unknown, an estimate (a
/// reveal, or a counted tier flagged `estimate`), weights from a simulator
/// (Craft of Exile 2's, the override rows), poe2db's weights from before
/// 1.0, poe2db's weights of a class that came with 1.0. A chance with none
/// of these has no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ChanceLabel {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "estimate")]
    Estimate,
    #[serde(rename = "simulator-weights")]
    SimulatorWeights,
    #[serde(rename = "pre-1.0-weights")]
    PreReleaseWeights,
    #[serde(rename = "poe2db-weights")]
    Poe2dbWeights,
}

impl ChanceLabel {
    /// The name the chain file and the view use.
    pub fn name(self) -> &'static str {
        match self {
            ChanceLabel::Unknown => "unknown",
            ChanceLabel::Estimate => "estimate",
            ChanceLabel::SimulatorWeights => "simulator-weights",
            ChanceLabel::PreReleaseWeights => "pre-1.0-weights",
            ChanceLabel::Poe2dbWeights => "poe2db-weights",
        }
    }

    /// The label a name stands for.
    pub fn from_name(name: &str) -> Option<ChanceLabel> {
        [
            ChanceLabel::Unknown,
            ChanceLabel::Estimate,
            ChanceLabel::SimulatorWeights,
            ChanceLabel::PreReleaseWeights,
            ChanceLabel::Poe2dbWeights,
        ]
        .into_iter()
        .find(|l| l.name() == name)
    }
}

/// Where an outcome leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    /// The state at this position in [`Chain::states`].
    State(usize),
    /// Every target on the item.
    Done,
    /// No step can be taken, or a target can no longer fit.
    Failed,
}

/// One state of the chain: the step taken there, what one use of it
/// spends, the weakest link of its odds, and its outcomes (each with its
/// chance; they sum to 1), or why its odds are unknown.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainState {
    /// A name for the state (the chain file's id, or the engine's own).
    pub id: String,
    /// The step taken there: the chain file's goal, the engine's step id.
    pub step: String,
    /// Catalogue item id to how many one use spends (an omen once per use
    /// of its currency).
    pub uses: BTreeMap<String, f64>,
    pub label: Option<ChanceLabel>,
    /// The outcomes, or the reason the step's odds are unknown.
    pub outcomes: Result<Vec<(To, f64)>, String>,
}

/// An abstract route chain: its states and the one it starts at.
#[derive(Debug, Clone, PartialEq)]
pub struct Chain {
    pub start: usize,
    pub states: Vec<ChainState>,
}

/// The unknown step a breadth-first walk from the start meets first.
#[derive(Debug, Clone, PartialEq)]
pub struct UnknownAt {
    /// Its position in [`Chain::states`]; `None` when the chain is over the
    /// state cap.
    pub state: Option<usize>,
    pub reason: String,
}

/// What [`solve`] works out.
#[derive(Debug, Clone, PartialEq)]
pub struct Solved {
    /// The chance of reaching done; `None` when a reachable step is
    /// unknown.
    pub chance: Option<f64>,
    /// `Unknown`, or the weakest label of the reachable steps.
    pub label: Option<ChanceLabel>,
    /// The expected uses of every catalogue item over one attempt (it ends
    /// at done or failed); `None` when unknown.
    pub uses: Option<BTreeMap<String, f64>>,
    /// Per reachable state whose odds are known, its average tries: its
    /// expected uses on an attempt that reaches it.
    pub tries: BTreeMap<usize, f64>,
    pub unknown: Option<UnknownAt>,
    /// The expected uses up to the first time the attempt reaches an
    /// unknown step; `None` when no step is unknown.
    pub partial: Option<BTreeMap<String, f64>>,
}

/// A chain that is not one: an error, never a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    /// An outcome names a state that does not exist.
    NoSuchState { state: String },
    /// A state's chances are not fractions that sum to 1.
    BadChances { state: String },
    /// A state never reaches an end: the route can loop for ever there.
    LoopsForEver { state: String },
}

impl fmt::Display for ChainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChainError::NoSuchState { state } => {
                write!(f, "an outcome of state `{state}` leads to no state")
            }
            ChainError::BadChances { state } => {
                write!(f, "the chances of state `{state}` do not sum to 1")
            }
            ChainError::LoopsForEver { state } => {
                write!(
                    f,
                    "the route can loop for ever at `{state}`: it never reaches an end"
                )
            }
        }
    }
}

/// Solves the chain (the spec's "Solved exactly"): breadth-first from the
/// start over outcomes with a chance above 0, in their listed order, then
/// the absorbing chain over the reachable states whose odds are known, an
/// unknown state ending an attempt as done and failed do.
pub fn solve(chain: &Chain) -> Result<Solved, ChainError> {
    let n_all = chain.states.len();
    for st in &chain.states {
        let Ok(outcomes) = &st.outcomes else { continue };
        let mut sum = 0.0;
        for &(to, chance) in outcomes {
            if let To::State(i) = to {
                if i >= n_all {
                    return Err(ChainError::NoSuchState {
                        state: st.id.clone(),
                    });
                }
            }
            if !(0.0..=1.0 + TOLERANCE).contains(&chance) {
                return Err(ChainError::BadChances {
                    state: st.id.clone(),
                });
            }
            sum += chance;
        }
        if (sum - 1.0).abs() > TOLERANCE {
            return Err(ChainError::BadChances {
                state: st.id.clone(),
            });
        }
    }
    if chain.start >= n_all {
        return Err(ChainError::NoSuchState {
            state: format!("#{}", chain.start),
        });
    }

    // Breadth-first: the reachable states, and the first unknown one.
    let mut order = Vec::new();
    let mut seen = vec![false; n_all];
    let mut queue = VecDeque::from([chain.start]);
    seen[chain.start] = true;
    let mut first_unknown: Option<usize> = None;
    while let Some(s) = queue.pop_front() {
        order.push(s);
        match &chain.states[s].outcomes {
            Err(_) => {
                first_unknown.get_or_insert(s);
            }
            Ok(outcomes) => {
                for &(to, chance) in outcomes {
                    if let To::State(i) = to {
                        if chance > 0.0 && !seen[i] {
                            seen[i] = true;
                            queue.push_back(i);
                        }
                    }
                }
            }
        }
    }
    if order.len() > STATE_CAP {
        return Ok(over_cap());
    }

    let transient: Vec<usize> = order
        .iter()
        .copied()
        .filter(|&s| chain.states[s].outcomes.is_ok())
        .collect();
    let mut index = vec![usize::MAX; n_all];
    for (i, &s) in transient.iter().enumerate() {
        index[s] = i;
    }
    let n = transient.len();
    // I - Q over the transient states.
    let mut a = vec![vec![0.0; n]; n];
    for (i, &s) in transient.iter().enumerate() {
        a[i][i] += 1.0;
        if let Ok(outcomes) = &chain.states[s].outcomes {
            for &(to, chance) in outcomes {
                if let To::State(t) = to {
                    if index[t] != usize::MAX {
                        a[i][index[t]] -= chance;
                    }
                }
            }
        }
    }
    let inverse = match invert(a) {
        Some(inv) => inv,
        None => {
            let stuck = never_ends(chain, &transient, &index);
            return Err(ChainError::LoopsForEver {
                state: chain.states[stuck].id.clone(),
            });
        }
    };

    let start = index[chain.start];
    let visits = |s: usize| -> f64 {
        if start == usize::MAX {
            0.0
        } else {
            inverse[start][index[s]]
        }
    };
    let mut uses: BTreeMap<String, f64> = BTreeMap::new();
    for &s in &transient {
        let v = visits(s);
        for (item, count) in &chain.states[s].uses {
            *uses.entry(item.clone()).or_insert(0.0) += v * count;
        }
    }
    let tries: BTreeMap<usize, f64> = transient
        .iter()
        .map(|&s| (s, inverse[index[s]][index[s]]))
        .collect();
    if let Some(u) = first_unknown {
        let reason = match &chain.states[u].outcomes {
            Err(reason) => reason.clone(),
            Ok(_) => unreachable!("an unknown state has a reason"),
        };
        return Ok(Solved {
            chance: None,
            label: Some(ChanceLabel::Unknown),
            uses: None,
            tries,
            unknown: Some(UnknownAt {
                state: Some(u),
                reason,
            }),
            partial: Some(uses),
        });
    }
    let mut chance = 0.0;
    for &s in &transient {
        if let Ok(outcomes) = &chain.states[s].outcomes {
            for &(to, p) in outcomes {
                if to == To::Done {
                    chance += visits(s) * p;
                }
            }
        }
    }
    let label = transient
        .iter()
        .filter_map(|&s| chain.states[s].label)
        .min();
    Ok(Solved {
        chance: Some(chance),
        label,
        uses: Some(uses),
        tries,
        unknown: None,
        partial: None,
    })
}

/// The result over the state cap: unknown, with that reason.
pub(crate) fn over_cap() -> Solved {
    Solved {
        chance: None,
        label: Some(ChanceLabel::Unknown),
        uses: None,
        tries: BTreeMap::new(),
        unknown: Some(UnknownAt {
            state: None,
            reason: format!("the route has more than {STATE_CAP} states"),
        }),
        partial: None,
    }
}

/// The expected visits to every state an attempt from `from` reaches
/// before it stops at an end or at a state `stops` names (`from` itself
/// never stops it). `None` when an attempt can reach an unknown state
/// first, or a state reached never ends.
pub(crate) fn visits_from(
    chain: &Chain,
    from: usize,
    stops: &dyn Fn(usize) -> bool,
) -> Option<BTreeMap<usize, f64>> {
    let n_all = chain.states.len();
    let mut order = Vec::new();
    let mut seen = vec![false; n_all];
    let mut queue = VecDeque::from([from]);
    seen[from] = true;
    while let Some(s) = queue.pop_front() {
        order.push(s);
        let Ok(outcomes) = &chain.states[s].outcomes else {
            return None;
        };
        for &(to, p) in outcomes {
            if let To::State(t) = to {
                if p > 0.0 && !seen[t] && (t == from || !stops(t)) {
                    seen[t] = true;
                    queue.push_back(t);
                }
            }
        }
    }
    let mut index = vec![usize::MAX; n_all];
    for (i, &s) in order.iter().enumerate() {
        index[s] = i;
    }
    let n = order.len();
    let mut a = vec![vec![0.0; n]; n];
    for (i, &s) in order.iter().enumerate() {
        a[i][i] += 1.0;
        if let Ok(outcomes) = &chain.states[s].outcomes {
            for &(to, p) in outcomes {
                if let To::State(t) = to {
                    if index[t] != usize::MAX {
                        a[i][index[t]] -= p;
                    }
                }
            }
        }
    }
    let inverse = invert(a)?;
    Some(order.iter().map(|&s| (s, inverse[0][index[s]])).collect())
}

/// The first transient state from which no end can be reached.
fn never_ends(chain: &Chain, transient: &[usize], index: &[usize]) -> usize {
    // A state ends when an outcome leaves the transient set, or leads to a
    // state that ends.
    let mut ends = vec![false; chain.states.len()];
    loop {
        let mut changed = false;
        for &s in transient {
            if ends[s] {
                continue;
            }
            let Ok(outcomes) = &chain.states[s].outcomes else {
                continue;
            };
            let reaches = outcomes.iter().any(|&(to, p)| {
                p > 0.0
                    && match to {
                        To::State(t) => index[t] == usize::MAX || ends[t],
                        To::Done | To::Failed => true,
                    }
            });
            if reaches {
                ends[s] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    transient
        .iter()
        .copied()
        .find(|&s| !ends[s])
        .unwrap_or(transient[0])
}

/// The inverse of a square matrix, by Gauss-Jordan elimination with
/// partial pivoting; `None` when it is singular.
fn invert(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut inv: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    for col in 0..n {
        let pivot = (col..n).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
        if a[pivot][col].abs() < 1e-15 {
            return None;
        }
        a.swap(col, pivot);
        inv.swap(col, pivot);
        let p = a[col][col];
        for j in 0..n {
            a[col][j] /= p;
            inv[col][j] /= p;
        }
        for r in 0..n {
            if r == col {
                continue;
            }
            let f = a[r][col];
            if f == 0.0 {
                continue;
            }
            for j in 0..n {
                a[r][j] -= f * a[col][j];
                inv[r][j] -= f * inv[col][j];
            }
        }
    }
    Some(inv)
}

/// What the recommendation between the two routes of an unfractured start
/// assumes, said beside its numbers.
pub const RECOMMENDATION_ASSUMPTION: &str = "fewer expected currency uses per finished craft: \
     one attempt's uses of every currency and omen over the route's chance, a failed attempt \
     counted as starting again on a like item (our rule, not a fact about the game)";

/// The recommendation between the two routes of an unfractured start
/// (docs/models/crafting-slots-spec.md, "Route chance and expected uses"):
/// per finished craft, one attempt's expected uses of every catalogue item
/// over the route's chance, the lower recommended. Nothing is recommended
/// while either route's chance or uses are unknown, nor on a tie; a route
/// that never finishes (chance 0) is never recommended.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recommendation {
    /// The blueprint ids compared, in the plan's order.
    pub routes: Vec<String>,
    /// Per blueprint, the expected uses per finished craft; `None` when
    /// unknown or when the route never finishes.
    pub per_craft: BTreeMap<String, Option<f64>>,
    pub recommended: Option<String>,
    /// The routes whose chance or uses are unknown.
    pub missing: Vec<String>,
    /// The rule and its assumption, in words.
    pub assumption: String,
}

/// One route a [`Recommendation`] compares: its id, its chance and its
/// expected uses over one attempt.
pub type Compared<'a> = (&'a str, Option<f64>, Option<&'a BTreeMap<String, f64>>);

/// [`Recommendation`] over `(id, chance, uses)` per route.
pub fn recommend(routes: &[Compared]) -> Recommendation {
    let mut per_craft = BTreeMap::new();
    let mut missing = Vec::new();
    let mut known: Vec<(f64, &str)> = Vec::new();
    for &(id, chance, uses) in routes {
        let value = match (chance, uses) {
            (Some(p), Some(u)) if p > TOLERANCE => {
                let v = u.values().sum::<f64>() / p;
                known.push((v, id));
                Some(v)
            }
            (Some(_), Some(_)) => None,
            _ => {
                missing.push(id.to_string());
                None
            }
        };
        per_craft.insert(id.to_string(), value);
    }
    known.sort_by(|a, b| a.0.total_cmp(&b.0));
    let recommended = if !missing.is_empty() {
        None
    } else {
        match known.as_slice() {
            [(_, only)] => Some(only.to_string()),
            [(low, id), (next, _), ..] if next - low > TOLERANCE * next.max(1.0) => {
                Some(id.to_string())
            }
            _ => None,
        }
    };
    Recommendation {
        routes: routes.iter().map(|r| r.0.to_string()).collect(),
        per_craft,
        recommended,
        missing,
        assumption: RECOMMENDATION_ASSUMPTION.to_string(),
    }
}
