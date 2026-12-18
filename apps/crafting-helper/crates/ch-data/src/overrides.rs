//! `data/weight-overrides.json`: spawn weights from a source other than
//! poe2db, for tiers poe2db shows only its placeholder for, written by
//! `tools/crafting_helper/weight_overrides.py` from the looked-up rows. A
//! row is applied to its class file when that is first parsed
//! ([`crate::embedded_class`]), so every pool sees it, and a pool's chance
//! names its source, as data and in words ([`crate::Pool::share`]).

use serde::{Deserialize, Serialize};

use crate::model::{ClassData, PLACEHOLDER_WEIGHT};

/// The whole file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightOverrides {
    pub schema: u32,
    pub source_note: String,
    pub rows: Vec<WeightOverride>,
}

/// One tier's weight from another source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightOverride {
    /// As the class file writes it (`Rings`).
    pub class: String,
    pub variant: String,
    /// The data modifier id.
    #[serde(rename = "mod")]
    pub mod_id: String,
    pub tier: u32,
    pub weight: u32,
    /// The source's name, as a basis prints it.
    pub source: String,
    pub url: String,
    /// ISO date the value was read.
    pub read: String,
    /// What poe2db prints for the same tier; 1 is its placeholder. A row
    /// that no longer agrees with the class file is refused: the refresh
    /// changed poe2db's value, so the row has to be looked at again.
    pub poe2db: u32,
    /// The source gives every looked-up tier of this modifier in this pool
    /// the same 500, and poe2db weighs the modifier 500 in no other pool:
    /// possibly the source's flat default rather than a value it gathered.
    /// Counted all the same, and a chance that counts it says so.
    #[serde(default, skip_serializing_if = "is_false")]
    pub estimate: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Where an overridden weight came from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OverrideSource {
    pub name: String,
    pub url: String,
    pub read: String,
    /// The row is flagged an estimate ([`WeightOverride::estimate`]).
    #[serde(default, skip_serializing_if = "is_false")]
    pub estimate: bool,
}

impl ClassData {
    /// Put the rows of this class in place of its tiers' weights. Refused,
    /// naming the row, when a row names no tier of the class, gives a weight
    /// that is none (0, or poe2db's placeholder), names no source, repeats a
    /// tier, aims at a tier poe2db has a real weight for, or disagrees with
    /// the class file about poe2db's own value. Another source's weight
    /// only ever stands where poe2db has none.
    pub fn apply_overrides(&mut self, rows: &[WeightOverride]) -> Result<(), String> {
        let class = self.class.clone();
        for row in rows.iter().filter(|r| r.class == class) {
            let refuse = |why: &str| {
                Err(format!(
                    "weight override {class} {} {} T{}: {why}",
                    row.variant, row.mod_id, row.tier
                ))
            };
            let Some(tier) = self
                .mods
                .iter_mut()
                .find(|m| m.id == row.mod_id)
                .and_then(|m| m.tiers.get_mut(&row.variant))
                .and_then(|tiers| tiers.iter_mut().find(|t| t.tier == row.tier))
            else {
                return refuse("the class file has no such tier");
            };
            if row.weight <= PLACEHOLDER_WEIGHT {
                return refuse("its weight is not a weight");
            }
            if row.source.is_empty() || row.url.is_empty() || row.read.is_empty() {
                return refuse("it does not say where and when it was read");
            }
            if tier.weight_source.is_some() {
                return refuse("the tier is overridden twice");
            }
            if let Some(real) = tier.weight {
                return refuse(&format!(
                    "the tier has a real poe2db weight ({real}), which no override replaces"
                ));
            }
            if row.poe2db != PLACEHOLDER_WEIGHT {
                return refuse("poe2db's weight for the tier is another one in the class file");
            }
            tier.weight = Some(row.weight);
            tier.weight_source = Some(OverrideSource {
                name: row.source.clone(),
                url: row.url.clone(),
                read: row.read.clone(),
                estimate: row.estimate,
            });
        }
        Ok(())
    }
}
