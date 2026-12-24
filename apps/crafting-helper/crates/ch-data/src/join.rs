//! The join: each explicit modifier of a parsed item matched to the data
//! modifier and tier it is.
//!
//! 1. Candidates are the class's modifiers of the same side whose `lines`
//!    equal the modifier's line templates ([`same_lines`]: letter case
//!    aside), in order, in either section (a revealed desecrated modifier on
//!    a real item joins a `normal` one).
//! 2. Only candidates with tiers on the item's variant stay.
//! 3. The tier is the one whose name equals the header's affix name; when
//!    no name or several match, the one whose every range holds the
//!    modifier's values. Which rule decided is kept.
//! 4. A fractured modifier may be a Bloodforged one instead
//!    ([`ClassData::bloodforged_of`]), its own kind of result: it has no tier
//!    and is in no pool. It is, when no candidate has its lines or the header
//!    shows the Bloodforged affix name. With no name shown and the lines
//!    shared on the variant, a desecrated candidate is out (a fractured
//!    modifier is never desecrated, `desecrated-unfracturable`), and between
//!    an ordinary one and the Bloodforged one the value ranges decide; when
//!    both or neither hold the values it is ambiguous. A modifier that is
//!    not fractured is never Bloodforged.
//!
//! An item rolled before a patch changed a tier's range keeps its old value.
//! With the affix name shown (an advanced copy) it still joins its tier, by
//! 3's name rule. Without it only the values are left, so such a roll fits
//! no tier, or reads as the tier whose range holds it now.
//!
//! An unrevealed modifier and a mark not yet forged (a Bloodmark, a
//! Forgemark, or a mark in a wording the item reader does not know) are never
//! joined, each with its own reason when the item's variant is known (with an
//! unknown one every modifier's reason is that); implicit, rune, enchant and
//! corruption modifiers are not explicit and are left out.

use ch_item::{Item, Modifier};
use serde::Serialize;

use crate::lookup::{same_lines, variant_of, VariantUnknown};
use crate::model::{low_high, BloodforgedMod, ClassData, DataMod, Kind, Section, Tier};

/// Slack for comparing a decimal value against a range bound.
const VALUE_EPSILON: f64 = 1e-6;

/// The joined explicit modifiers of one item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Join {
    /// The item's variant, or why it is unknown (then nothing joins).
    pub variant: Result<String, VariantUnknown>,
    /// One entry per prefix or suffix modifier, in text order.
    pub mods: Vec<JoinedMod>,
}

/// One explicit modifier and what it joined to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JoinedMod {
    /// Its position in `Item::modifiers`.
    pub index: usize,
    pub kind: Kind,
    pub affix_name: Option<String>,
    /// The `Tier:` the header shows.
    pub game_tier: Option<u32>,
    pub fractured: bool,
    pub desecrated: bool,
    pub unrevealed: bool,
    pub result: JoinResult,
}

impl JoinedMod {
    /// The match among the class's modifiers, when there is one; `None` for a
    /// Bloodforged modifier, which has no tier.
    pub fn matched(&self) -> Option<&Matched> {
        match &self.result {
            JoinResult::Matched(m) => Some(m),
            JoinResult::Bloodforged(_) | JoinResult::Unmatched { .. } => None,
        }
    }

    /// The Bloodforged modifier it is, when it is one.
    pub fn bloodforged(&self) -> Option<&BloodforgedMatch> {
        match &self.result {
            JoinResult::Bloodforged(m) => Some(m),
            JoinResult::Matched(_) | JoinResult::Unmatched { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum JoinResult {
    Matched(Matched),
    /// A forged Bloodmark: a modifier of the class's Bloodforged list.
    Bloodforged(BloodforgedMatch),
    Unmatched {
        reason: Unmatched,
    },
}

/// The Bloodforged modifier a modifier joined to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BloodforgedMatch {
    /// Its id ([`ClassData::find_bloodforged`]).
    pub mod_id: String,
    pub family: Vec<String>,
    /// The modifier level.
    pub ilvl: u32,
}

/// The data modifier and tier a modifier joined to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Matched {
    pub mod_id: String,
    pub section: Section,
    pub family: Vec<String>,
    /// The derived tier (1 best).
    pub tier: u32,
    /// The tier's modifier level: what whittling compares.
    pub tier_ilvl: u32,
    pub decided_by: TierRule,
}

/// Which rule picked the tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TierRule {
    AffixName,
    Values,
}

/// Why a modifier did not join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "why", rename_all = "kebab-case")]
pub enum Unmatched {
    /// Not yet revealed: its lines are not the modifier's.
    Unrevealed,
    /// A Bloodmark, a Forgemark or an unknown mark, not yet forged: it stands
    /// for no modifier of the data.
    BenchMark,
    /// The item's variant is unknown.
    VariantUnknown,
    /// No modifier of the class has these lines on this side.
    NoCandidate,
    /// Modifiers with these lines exist, none on the variant.
    NotOnVariant { candidates: Vec<String> },
    /// No tier's name or ranges fit.
    NoTier { candidates: Vec<String> },
    /// More than one modifier or tier fits.
    Ambiguous { candidates: Vec<String> },
}

/// Join every prefix and suffix modifier of `item`.
pub fn join(item: &Item) -> Join {
    let found = variant_of(item);
    let mods = item
        .modifiers
        .iter()
        .enumerate()
        .filter_map(|(index, m)| {
            let kind = Kind::from_item(m.kind)?;
            let result = match &found {
                Err(_) => JoinResult::Unmatched {
                    reason: Unmatched::VariantUnknown,
                },
                Ok((data, variant)) => join_one(data, variant, kind, m),
            };
            Some(JoinedMod {
                index,
                kind,
                affix_name: m.affix_name.clone(),
                game_tier: m.tier,
                fractured: m.fractured,
                desecrated: m.desecrated,
                unrevealed: m.unrevealed,
                result,
            })
        })
        .collect();
    Join {
        variant: found.map(|(_, v)| v.to_string()),
        mods,
    }
}

/// Join one modifier against the class data on `variant`.
pub fn join_one(data: &ClassData, variant: &str, kind: Kind, m: &Modifier) -> JoinResult {
    let unmatched = |reason| JoinResult::Unmatched { reason };
    if m.unrevealed {
        return unmatched(Unmatched::Unrevealed);
    }
    if m.is_bench_mark() {
        return unmatched(Unmatched::BenchMark);
    }
    let candidates: Vec<&DataMod> = data
        .mods
        .iter()
        .filter(|d| d.kind == kind && same_lines(&d.lines, m.lines.iter().map(|l| &l.template)))
        .collect();
    let mut on_variant: Vec<&DataMod> = candidates
        .iter()
        .copied()
        .filter(|d| !d.tiers_on(variant).is_empty())
        .collect();
    let values: Vec<f64> = m
        .lines
        .iter()
        .flat_map(|l| l.values.iter().map(|v| v.value))
        .collect();

    if let Some(b) = data.bloodforged_of(m) {
        let listed = b.variants.iter().any(|v| v == variant);
        // With a name shown it is the Bloodforged one's: `bloodforged_of`
        // compared it.
        if m.affix_name.is_some() || candidates.is_empty() {
            return if listed {
                forged(b)
            } else {
                unmatched(Unmatched::NotOnVariant {
                    candidates: vec![b.id.clone()],
                })
            };
        }
        if listed {
            on_variant.retain(|d| d.section != Section::Desecrated);
            let fitting = fitting_tiers(&on_variant, variant, &values);
            match (fitting.is_empty(), holds(&b.values, &values)) {
                _ if on_variant.is_empty() => return forged(b),
                (true, true) => return forged(b),
                // The ordinary one's: its tier is found below.
                (false, false) => {}
                (none_fits, _) => {
                    let mut names = if none_fits {
                        ids(&on_variant)
                    } else {
                        tier_names(&fitting)
                    };
                    names.push(b.id.clone());
                    return unmatched(Unmatched::Ambiguous { candidates: names });
                }
            }
        }
    }
    if candidates.is_empty() {
        return unmatched(Unmatched::NoCandidate);
    }
    if on_variant.is_empty() {
        return unmatched(Unmatched::NotOnVariant {
            candidates: ids(&candidates),
        });
    }

    // By affix name: one tier named so, across every candidate; when several
    // are, the one of them whose ranges hold the values.
    if let Some(name) = &m.affix_name {
        let named: Vec<(&DataMod, &Tier)> = on_variant
            .iter()
            .flat_map(|d| {
                d.tiers_on(variant)
                    .iter()
                    .filter(|t| &t.name == name)
                    .map(move |t| (*d, t))
            })
            .collect();
        if let [(d, t)] = named.as_slice() {
            return matched(d, t, TierRule::AffixName);
        }
        let named_fitting: Vec<&(&DataMod, &Tier)> = named
            .iter()
            .filter(|(_, t)| holds(&t.values, &values))
            .collect();
        if let [(d, t)] = named_fitting.as_slice() {
            return matched(d, t, TierRule::Values);
        }
    }

    // By values: the tier whose every range holds the modifier's values.
    let fitting = fitting_tiers(&on_variant, variant, &values);
    match fitting.as_slice() {
        [(d, t)] => matched(d, t, TierRule::Values),
        [] => unmatched(Unmatched::NoTier {
            candidates: ids(&on_variant),
        }),
        several => unmatched(Unmatched::Ambiguous {
            candidates: tier_names(several),
        }),
    }
}

fn ids(mods: &[&DataMod]) -> Vec<String> {
    mods.iter().map(|d| d.id.clone()).collect()
}

fn tier_names(tiers: &[(&DataMod, &Tier)]) -> Vec<String> {
    let mut names: Vec<String> = tiers
        .iter()
        .map(|(d, t)| format!("{} T{}", d.id, t.tier))
        .collect();
    names.dedup();
    names
}

/// The tiers of `mods` on `variant` whose every range holds the values.
fn fitting_tiers<'a>(
    mods: &[&'a DataMod],
    variant: &str,
    values: &[f64],
) -> Vec<(&'a DataMod, &'a Tier)> {
    mods.iter()
        .flat_map(|d| d.tiers_on(variant).iter().map(move |t| (*d, t)))
        .filter(|(_, t)| holds(&t.values, values))
        .collect()
}

fn forged(b: &BloodforgedMod) -> JoinResult {
    JoinResult::Bloodforged(BloodforgedMatch {
        mod_id: b.id.clone(),
        family: b.family.clone(),
        ilvl: b.ilvl,
    })
}

fn matched(d: &DataMod, t: &Tier, rule: TierRule) -> JoinResult {
    JoinResult::Matched(Matched {
        mod_id: d.id.clone(),
        section: d.section,
        family: d.family.clone(),
        tier: t.tier,
        tier_ilvl: t.ilvl,
        decided_by: rule,
    })
}

/// Every value lies within its range (in either bound order).
fn holds(ranges: &[[f64; 2]], values: &[f64]) -> bool {
    ranges.len() == values.len()
        && ranges.iter().zip(values).all(|(pair, v)| {
            let (lo, hi) = low_high(*pair);
            *v >= lo - VALUE_EPSILON && *v <= hi + VALUE_EPSILON
        })
}
