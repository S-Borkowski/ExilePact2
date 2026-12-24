//! `data/weight-overrides.json`: spawn weights from a source other than
//! poe2db, for tiers poe2db shows only its placeholder for and for tiers
//! whose real poe2db weight a game patch changed and poe2db did not follow,
//! written by `tools/crafting_helper/weight_overrides.py` from the looked-up
//! rows. A row is applied to its class file when that is first parsed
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
    /// The patch notes the rows with a `patch` rest on; absent when no row
    /// has one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<WeightPatch>,
    pub rows: Vec<WeightOverride>,
}

/// One game patch whose notes changed how often modifiers roll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightPatch {
    /// The patch (`1.0.1`), as a row names it.
    pub patch: String,
    /// The notes and the copy of them that was read.
    pub source: String,
    pub url: Option<String>,
    /// ISO date the notes were read.
    pub read: String,
    pub changes: Vec<PatchChange>,
}

/// One change of a patch: how often some modifiers of a class roll now, in
/// percent of before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchChange {
    pub class: String,
    /// Data modifier ids.
    pub mods: Vec<String>,
    pub percent: u32,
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
    /// What poe2db prints for the same tier; 1 is its placeholder, and a row
    /// with a `patch` holds the real weight from before the patch. A row
    /// that no longer agrees with the class file is refused: the refresh
    /// changed poe2db's value, so the row has to be looked at again.
    pub poe2db: u32,
    /// The source gives every looked-up tier of this modifier in this pool
    /// the same 500, and poe2db weighs the modifier 500 in no other pool:
    /// possibly the source's flat default rather than a value it gathered.
    /// Counted all the same, and a chance that counts it says so.
    #[serde(default, skip_serializing_if = "is_false")]
    pub estimate: bool,
    /// The patch ([`WeightPatch::patch`]) whose notes back replacing a real
    /// poe2db weight. `None` for a row over a placeholder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
}

pub(crate) fn is_false(b: &bool) -> bool {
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
    /// The patch the row rests on ([`WeightOverride::patch`]): poe2db has a
    /// real weight for the tier, from before that patch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
}

impl ClassData {
    /// Put the rows of this class in place of its tiers' weights. Refused,
    /// naming the row, when a row names no tier of the class, gives a weight
    /// that is none (0, or poe2db's placeholder), names no source, repeats a
    /// tier, aims at a tier poe2db has a real weight for, or disagrees with
    /// the class file about poe2db's own value. Another source's weight
    /// stands where poe2db has none, and over a real weight only where
    /// `patches` proves the change ([`patch_misfit`]).
    pub fn apply_overrides(
        &mut self,
        patches: &[WeightPatch],
        rows: &[WeightOverride],
    ) -> Result<(), String> {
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
            if let Some(patch) = &row.patch {
                if let Some(why) = patch_misfit(patches, patch, row, tier.weight) {
                    return refuse(&why);
                }
            } else if let Some(real) = tier.weight {
                return refuse(&format!(
                    "the tier has a real poe2db weight ({real}), which no override replaces"
                ));
            } else if row.poe2db != PLACEHOLDER_WEIGHT {
                return refuse("poe2db's weight for the tier is another one in the class file");
            }
            tier.weight = Some(row.weight);
            tier.weight_source = Some(OverrideSource {
                name: row.source.clone(),
                url: row.url.clone(),
                read: row.read.clone(),
                estimate: row.estimate,
                patch: row.patch.clone(),
            });
        }
        Ok(())
    }
}

/// Why `row`, which names `patch`, may not replace poe2db's weight `real`;
/// `None` when it may. The table must hold the patch, one change of it must
/// list the row's class and modifier, poe2db's weight must be real and the
/// one the row says it replaces, and the row's weight must be exactly that
/// weight changed by the notes' percent.
fn patch_misfit(
    patches: &[WeightPatch],
    patch: &str,
    row: &WeightOverride,
    real: Option<u32>,
) -> Option<String> {
    if row.estimate {
        return Some(format!("a row that rests on patch {patch} is no estimate"));
    }
    let named: Vec<&WeightPatch> = patches.iter().filter(|p| p.patch == patch).collect();
    if named.is_empty() {
        return Some(format!("patch {patch} is not in the table of patches"));
    }
    let changes: Vec<&PatchChange> = named
        .iter()
        .flat_map(|p| &p.changes)
        .filter(|c| c.class == row.class && c.mods.contains(&row.mod_id))
        .collect();
    let [change] = changes.as_slice() else {
        return Some(format!(
            "{} changes of patch {patch} list the modifier, not one",
            changes.len()
        ));
    };
    let Some(real) = real else {
        return Some(format!(
            "poe2db has no real weight for the tier that patch {patch} could have changed"
        ));
    };
    if row.poe2db != real {
        return Some(format!(
            "poe2db's weight for the tier is another one in the class file ({real}, not {})",
            row.poe2db
        ));
    }
    if change.percent == 100 {
        return Some(format!("patch {patch} does not change the modifier (100%)"));
    }
    if u64::from(row.weight) * 100 != u64::from(real) * u64::from(change.percent) {
        return Some(format!(
            "its weight {} is not {}% of poe2db's {real}, as patch {patch} says",
            row.weight, change.percent
        ));
    }
    None
}
