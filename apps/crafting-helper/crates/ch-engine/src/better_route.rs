//! A better route while guiding (docs/models/crafting-slots-spec.md, "A
//! better route while guiding"): the engine's two readings the app's
//! proposal is built from.
//!
//! - The remainder ([`Engine::remainder`]): the guide's own blueprint
//!   planned from the item as it now is, with the `[[start]]` conditions
//!   skipped, by the same code [`Engine::plan`] runs after its start check.
//!   A state-ordered route gets its projection, chance and expected uses; a
//!   listed route's chance stays unknown, for the reason every listed
//!   route's is.
//! - The windfall ([`Engine::windfalls`], its rule [`windfalls_of`]): after
//!   a hit or a miss, each gained target the step was not aiming at, or that
//!   it aimed at beside another target still missing whose known start
//!   weight is lower. "Harder" is the fractured-base comparison's rule: the
//!   start weight at the floor in force, a higher known 1-in-N harder, a
//!   default or unknown weight never harder. An unexpected change has no
//!   windfall: the guide is at re-plan already.
//!
//! Neither moves the guide: what to propose, and whether to change route,
//! is the app's and the player's.

use ch_data::WeightSources;
use ch_item::Item;
use serde::Serialize;

use crate::context::{Ctx, State};
use crate::engine::Engine;
use crate::fractured_base::known_start;
use crate::guide::{Guide, GuideError, Outcome, OutcomeKind};
use crate::route::{remainder_for, Route};

/// A target with its start weight at the floor in force: a 1-in-N add,
/// `None` for a default or unknown weight, and the sources of the weights
/// it counts (empty with no weight).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Weighed {
    pub mod_id: String,
    pub weight: Option<f64>,
    pub sources: WeightSources,
}

/// Why a gained target is a windfall.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum WindfallWhy {
    /// The step was not aiming at it.
    Unaimed,
    /// The step aimed at it and at `than`, which is still missing and has a
    /// lower known start weight: the outcome landed the harder one.
    /// `than_sources`: the sources of the weights `than_weight` counts.
    Harder {
        than: String,
        than_weight: f64,
        than_sources: WeightSources,
    },
}

/// A gained target the step did not plan on ([`Engine::windfalls`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Windfall {
    pub mod_id: String,
    /// Its start weight at the floor in force; `None` for a default or
    /// unknown one.
    pub weight: Option<f64>,
    /// The sources of the weights `weight` counts (empty with no weight).
    pub sources: WeightSources,
    pub why: WindfallWhy,
}

/// The windfall rule, pure. `gained`: the targets the outcome gained, with
/// their weights. `aims`: the step's targets, by data modifier id.
/// `missing`: the aims still missing after the change, with their weights.
/// A gained target outside `aims` is [`WindfallWhy::Unaimed`]. One inside
/// them, when the step aimed at more than one, is [`WindfallWhy::Harder`]
/// than the first of `missing` (another target) whose known weight is lower
/// than its own known weight. A step that aimed at one target and gained it
/// has none, and a default or unknown weight is never harder nor easier.
pub fn windfalls_of(gained: &[Weighed], aims: &[String], missing: &[Weighed]) -> Vec<Windfall> {
    let why = |g: &Weighed| -> Option<WindfallWhy> {
        if !aims.contains(&g.mod_id) {
            return Some(WindfallWhy::Unaimed);
        }
        if aims.len() < 2 {
            return None;
        }
        let w = g.weight?;
        missing
            .iter()
            .filter(|t| t.mod_id != g.mod_id)
            .find_map(|t| t.weight.filter(|&tw| tw < w).map(|tw| (t, tw)))
            .map(|(t, tw)| WindfallWhy::Harder {
                than: t.mod_id.clone(),
                than_weight: tw,
                than_sources: t.sources.clone(),
            })
    };
    gained
        .iter()
        .filter_map(|g| {
            why(g).map(|why| Windfall {
                mod_id: g.mod_id.clone(),
                weight: g.weight,
                sources: g.sources.clone(),
                why,
            })
        })
        .collect()
}

impl Engine {
    /// The guide's blueprint planned from `item` with its `[[start]]`
    /// conditions skipped: what finishing the current route from here
    /// takes. The guide's targets, blocked list and switches, whatever
    /// its status.
    /// Refused as [`Engine::plan`] refuses the item, or rejected as a route
    /// is for anything but its start.
    pub fn remainder(&self, guide: &Guide, item: &Item) -> Result<Route, GuideError> {
        let resolved =
            self.blueprint(&guide.blueprint)
                .ok_or_else(|| GuideError::UnknownBlueprint {
                    blueprint: guide.blueprint.clone(),
                })?;
        let ctx = self
            .context(item, &guide.targets, &guide.blocked, guide.switches())
            .map_err(|refusal| GuideError::Refused { refusal })?;
        remainder_for(&ctx, resolved).map_err(|rejection| GuideError::Rejected { rejection })
    }

    /// The windfalls of `outcome` ([`windfalls_of`]): `aims` are the
    /// targets of the step the change was for (its [`crate::StepView`]'s
    /// `targets`), `after` the item the change left. Empty for an
    /// unexpected change. The weights are read on `after` with the guide's
    /// targets.
    pub fn windfalls(
        &self,
        guide: &Guide,
        aims: &[String],
        outcome: &Outcome,
        after: &Item,
    ) -> Result<Vec<Windfall>, GuideError> {
        if outcome.result == OutcomeKind::Unexpected || outcome.gained.is_empty() {
            return Ok(Vec::new());
        }
        let ctx = Ctx::new(after, &guide.targets, &guide.blocked, self.conflicts())
            .map_err(|refusal| GuideError::Refused { refusal })?;
        let st = State::new(after, &ctx.targets);
        let weighed = |mod_id: &str| {
            let known = ctx
                .target_index(mod_id)
                .and_then(|t| known_start(&ctx, &ctx.targets[t]));
            Weighed {
                mod_id: mod_id.to_string(),
                weight: known.as_ref().map(|(w, _)| *w),
                sources: known.map(|(_, s)| s).unwrap_or_default(),
            }
        };
        let gained: Vec<Weighed> = outcome.gained.iter().map(|g| weighed(&g.mod_id)).collect();
        let missing: Vec<Weighed> = aims
            .iter()
            .filter(|m| ctx.target_index(m).is_some_and(|t| !st.present(t)))
            .map(|m| weighed(m))
            .collect();
        Ok(windfalls_of(&gained, aims, &missing))
    }
}
