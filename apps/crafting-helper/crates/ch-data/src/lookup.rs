//! Lookups on one class's data: the variant from the base type, the
//! modifiers valid for a variant and item level, a modifier's tiers, the
//! essences and liquid emotions that add a modifier at a tier or better, and
//! the Bloodforged modifiers of a variant, by id or by an item's lines.

use ch_item::{Item, Modifier};
use serde::Serialize;

use crate::embedded::class_data;
use crate::model::{BloodforgedMod, ClassData, DataMod, Essence, Kind, Page, Section, Tier};

/// Why an item's variant is unknown. Lookups that need a variant answer
/// "unknown" then, never a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum VariantUnknown {
    /// The item's class is not one of the 28 (`ItemClass::Other`).
    ClassOutOfScope { class: String },
    /// The text gave no base type (a magic item in the short form).
    NoBaseType,
    /// The base type is not among the class's bases.
    BaseNotInData { base_type: String },
}

/// The class data and variant of a parsed item.
pub fn variant_of(item: &Item) -> Result<(&'static ClassData, &'static str), VariantUnknown> {
    let data = class_data(&item.class).ok_or_else(|| VariantUnknown::ClassOutOfScope {
        class: item.class.as_str().to_string(),
    })?;
    let base = item
        .base_type
        .as_deref()
        .ok_or(VariantUnknown::NoBaseType)?;
    let variant = data
        .variant_for_base(base)
        .ok_or_else(|| VariantUnknown::BaseNotInData {
            base_type: base.to_string(),
        })?;
    Ok((data, variant))
}

/// A modifier an item can roll, with the tiers its item level reaches.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidMod<'a> {
    pub id: &'a str,
    pub section: Section,
    pub kind: Kind,
    pub family: &'a [String],
    pub lines: &'a [String],
    /// The tiers on the variant at or below the item level, best first.
    pub tiers: Vec<&'a Tier>,
    /// The lowest tier number among `tiers`.
    pub best_tier: u32,
}

/// Every modifier valid for a variant and item level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidMods<'a> {
    /// The `normal` section: what random currencies roll.
    pub normal: Vec<ValidMod<'a>>,
    /// The `desecrated` section: by desecration only.
    pub desecrated: Vec<ValidMod<'a>>,
    /// The `essence` section: added only by an essence (1.0.2).
    pub essence: Vec<ValidMod<'a>>,
}

/// An essence or liquid emotion that adds a given modifier, with the tier it
/// adds on the variant.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EssenceFor<'a> {
    pub essence: &'a Essence,
    pub tier: u32,
}

impl ClassData {
    /// The variant of the base whose name equals `base_type` exactly (for
    /// rings `Amethyst Ring`, not `Ring`).
    pub fn variant_for_base(&self, base_type: &str) -> Option<&str> {
        self.bases
            .iter()
            .find(|b| b.name == base_type)
            .map(|b| b.variant.as_str())
    }

    /// The page `variant`'s modifiers came from.
    pub fn page(&self, variant: &str) -> Option<&Page> {
        self.pages.iter().find(|p| p.variant == variant)
    }

    /// The modifier with this id.
    pub fn find_mod(&self, id: &str) -> Option<&DataMod> {
        self.mods.iter().find(|m| m.id == id)
    }

    /// The modifier's tiers on `variant`, best first; `None` when the class
    /// has no such modifier, empty when it has no tier on the variant.
    pub fn mod_tiers(&self, id: &str, variant: &str) -> Option<&[Tier]> {
        self.find_mod(id).map(|m| m.tiers_on(variant))
    }

    /// Every modifier with a tier on `variant` whose level is at or below
    /// `item_level`, with those tiers and the best of them.
    pub fn valid_mods(&self, variant: &str, item_level: u32) -> ValidMods<'_> {
        let mut out = ValidMods {
            normal: Vec::new(),
            desecrated: Vec::new(),
            essence: Vec::new(),
        };
        for m in &self.mods {
            let tiers: Vec<&Tier> = m
                .tiers_on(variant)
                .iter()
                .filter(|t| t.ilvl <= item_level)
                .collect();
            let Some(best_tier) = tiers.iter().map(|t| t.tier).min() else {
                continue;
            };
            let valid = ValidMod {
                id: &m.id,
                section: m.section,
                kind: m.kind,
                family: &m.family,
                lines: &m.lines,
                tiers,
                best_tier,
            };
            match m.section {
                Section::Normal => out.normal.push(valid),
                Section::Desecrated => out.desecrated.push(valid),
                Section::Essence => out.essence.push(valid),
            }
        }
        out
    }

    /// The essences (alloys and perfect essences included) whose match on
    /// `variant` is `mod_id` at tier `floor` or better.
    pub fn essences_for(&self, mod_id: &str, variant: &str, floor: u32) -> Vec<EssenceFor<'_>> {
        matching(&self.essences, mod_id, variant, floor)
    }

    /// The liquid emotions whose match on `variant` is `mod_id` at tier
    /// `floor` or better.
    pub fn liquids_for(&self, mod_id: &str, variant: &str, floor: u32) -> Vec<EssenceFor<'_>> {
        matching(&self.liquid, mod_id, variant, floor)
    }

    /// The Bloodforged modifier with this id.
    pub fn find_bloodforged(&self, id: &str) -> Option<&BloodforgedMod> {
        self.bloodforged.iter().find(|m| m.id == id)
    }

    /// The Bloodforged modifiers `variant` lists: what a Bloodmark may become
    /// there, whichever vial left it.
    pub fn bloodforged_on<'a>(
        &'a self,
        variant: &'a str,
    ) -> impl Iterator<Item = &'a BloodforgedMod> {
        self.bloodforged
            .iter()
            .filter(move |m| m.variants.iter().any(|v| v == variant))
    }

    /// The Bloodforged modifier, on any variant, an item's modifier is: a
    /// fractured one (forging fractures what it leaves) of the same side with
    /// its lines and, where the text shows an affix name, its name. The
    /// values are not compared: no two of a class share their lines. An
    /// ordinary or a desecrated modifier may; [`crate::join_one`] settles
    /// which it is.
    pub fn bloodforged_of(&self, m: &Modifier) -> Option<&BloodforgedMod> {
        self.bloodforged.iter().find(|b| {
            m.fractured
                && Kind::from_item(m.kind) == Some(b.kind)
                && m.affix_name.as_ref().is_none_or(|name| *name == b.name)
                && same_lines(&b.lines, m.lines.iter().map(|l| &l.template))
        })
    }
}

/// Whether an item's line templates are the data's `lines`, in order. ASCII
/// letter case is ignored: poe2db has spelled one trap line both ways
/// (`Cooldown Uses`, then `Cooldown uses`), which the game writes is not
/// established, and no two modifiers of one side and section of a class
/// differ by case alone. The join, the Bloodforged lookup and the engine
/// compare a pasted modifier's lines with the data's through here. The lines
/// that change an affix limit are not data lines; `odds` matches their fixed
/// wording exactly.
pub fn same_lines<'a>(lines: &[String], templates: impl IntoIterator<Item = &'a String>) -> bool {
    let mut templates = templates.into_iter();
    lines.iter().all(|line| {
        templates
            .next()
            .is_some_and(|t| line.eq_ignore_ascii_case(t))
    }) && templates.next().is_none()
}

fn matching<'a>(
    entries: &'a [Essence],
    mod_id: &str,
    variant: &str,
    floor: u32,
) -> Vec<EssenceFor<'a>> {
    entries
        .iter()
        .filter_map(|e| {
            let m = e.matches.get(variant)?.as_ref()?;
            (m.mod_id == mod_id && m.tier <= floor).then_some(EssenceFor {
                essence: e,
                tier: m.tier,
            })
        })
        .collect()
}
