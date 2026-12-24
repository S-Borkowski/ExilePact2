//! The shape of `data/index.json` and of each `data/classes/*.json` file, as
//! the extractor (`tools/crafting_helper/poe2db.py`) writes them. Every type
//! here both reads the file and serialises for M5's views.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::overrides::OverrideSource;

/// poe2db prints a weight of 1 where it has no real one. Reading a class
/// file turns it into no weight ([`Tier::weight`]), so nothing can count it.
pub const PLACEHOLDER_WEIGHT: u32 = 1;

/// The classes that came with 1.0. poe2db had no weight for any of them on
/// 2026-12-17 and first weighed Daggers by 2026-12-24; the other six still
/// show only its placeholder. So any weight it gives them is from after 1.0,
/// not from before it as everywhere else ([`Tier::since_1_0`]).
pub const CLASSES_SINCE_1_0: [&str; 7] = [
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "One Hand Swords",
    "Two Hand Swords",
    "Daggers",
    "Traps",
];

/// `data/index.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub schema: u32,
    pub source_note: String,
    pub classes: Vec<IndexClass>,
}

/// One class entry of the index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexClass {
    /// As the `Item Class:` line writes it (`ch_item::ItemClass::as_str`).
    pub class: String,
    /// Relative to `data/` (`classes/gloves.json`).
    pub file: String,
    pub variants: Vec<String>,
}

/// One `data/classes/*.json` file: every modifier, base, essence and liquid
/// emotion of one item class.
///
/// serde's derive writes the two functions the trait impls below call
/// (`remote = "Self"`): reading a file also marks its tiers
/// ([`Tier::since_1_0`]), which needs the class and its modifiers together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct ClassData {
    pub schema: u32,
    pub class: String,
    /// poe2db's code for the class (`Ring`).
    pub code: String,
    pub source_note: String,
    /// One page per variant, with whether its weights are usable.
    pub pages: Vec<Page>,
    pub bases: Vec<Base>,
    pub mods: Vec<DataMod>,
    /// Essences, perfect essences and alloys (empty for jewels).
    pub essences: Vec<Essence>,
    /// Liquid emotions (jewels only).
    pub liquid: Vec<Essence>,
    /// What forging a Bloodmark on the class may leave; empty on a class no
    /// Bloodvial works on.
    pub bloodforged: Vec<BloodforgedMod>,
}

impl Serialize for ClassData {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        ClassData::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for ClassData {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut data = ClassData::deserialize(d)?;
        if CLASSES_SINCE_1_0.contains(&data.class.as_str()) {
            let tiers = data.mods.iter_mut().flat_map(|m| m.tiers.values_mut());
            for tier in tiers.flatten() {
                tier.since_1_0 = true;
            }
        }
        Ok(data)
    }
}

/// The poe2db page a variant's modifiers came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub variant: String,
    pub url: String,
    pub fetched: String,
    pub weights: PageWeights,
    /// Modifier groups the extractor left out, with their counts.
    pub ignored: BTreeMap<String, u32>,
    /// Bases poe2db marks as not in the game, left out.
    pub unused_bases: u32,
    /// Tier rows per section whose weight is poe2db's placeholder.
    pub placeholders: BTreeMap<String, u32>,
}

/// What the weights of each section on a page mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageWeights {
    pub normal: WeightBasis,
    pub desecrated: WeightBasis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeightBasis {
    /// The tiers' `weight` is the game's spawn weight.
    Spawn,
    /// The page shows no usable weight (every jewel page, desecrated
    /// modifiers, `Body_Armours_str_dex_int`).
    NotEstablished,
    /// The page has no modifier of this section.
    None,
}

/// One base type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Base {
    /// As the item text writes the base type (`Amethyst Ring`).
    pub name: String,
    pub variant: String,
    pub req_level: Option<u32>,
    pub implicits: Vec<Implicit>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Implicit {
    pub lines: Vec<String>,
    pub values: Vec<[f64; 2]>,
}

/// Which part of a page a modifier is listed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    /// The ordinary pool: what exalts, chaos, regals and the rest roll.
    Normal,
    /// The desecrated pool: rolled by desecration only.
    Desecrated,
    /// Added only by an essence or an alloy: a Perfect essence's own
    /// modifier, an alloy's, and the other modifiers no class pool holds. Not
    /// in any class file:
    /// derived when the class is loaded ([`crate::embedded_class`], the
    /// rule in `essence_only.rs`), with one tier per variant and no weight,
    /// so no pool or weight counts it and no trade search asks for it. Its
    /// level does count toward the item level a search suggests
    /// ([`crate::suggested_item_level_over`]).
    Essence,
}

/// Prefix or suffix: an explicit modifier's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Prefix,
    Suffix,
}

impl Kind {
    pub fn other(self) -> Kind {
        match self {
            Kind::Prefix => Kind::Suffix,
            Kind::Suffix => Kind::Prefix,
        }
    }

    /// The side `ch_item` parsed, when it is one.
    pub fn from_item(kind: ch_item::ModKind) -> Option<Kind> {
        match kind {
            ch_item::ModKind::Prefix => Some(Kind::Prefix),
            ch_item::ModKind::Suffix => Some(Kind::Suffix),
            _ => None,
        }
    }
}

/// One modifier of the class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataMod {
    /// Unique within the class file (`prefix-to-maximum-life`).
    pub id: String,
    pub section: Section,
    pub kind: Kind,
    /// The game's modifier families: one modifier per family on an item.
    pub family: Vec<String>,
    /// Each line with its values replaced by `#`; a leading `+` kept.
    pub lines: Vec<String>,
    /// Which of the thirteen catalyst tags (`life`, `caster`) poe2db gives
    /// it, sorted. Read for the `normal` modifiers of Amulets, Rings and
    /// Jewels only; empty everywhere else, and for a modifier with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Tiers per variant, best (tier 1) first.
    pub tiers: BTreeMap<String, Vec<Tier>>,
}

impl DataMod {
    /// This modifier's tiers on `variant`; empty when it has none there.
    pub fn tiers_on(&self, variant: &str) -> &[Tier] {
        self.tiers.get(variant).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn shares_family(&self, families: &[String]) -> bool {
        self.family.iter().any(|f| families.contains(f))
    }
}

/// One tier of a modifier on one variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tier {
    /// 1 is the best.
    pub tier: u32,
    /// The affix name the item text shows in the header.
    pub name: String,
    /// The modifier level: the lowest item level that can roll it.
    pub ilvl: u32,
    /// The spawn weight, where one is known: poe2db's on a page whose basis
    /// is `spawn`, or an override's. `None` where poe2db prints its
    /// placeholder ([`PLACEHOLDER_WEIGHT`]) or nothing.
    #[serde(deserialize_with = "known_weight")]
    pub weight: Option<u32>,
    /// One pair per `#` across the modifier's lines, in order, as poe2db
    /// prints it: the high end comes first on some lines ("reduced",
    /// "faster"). Read an end through [`low_high`].
    pub values: Vec<[f64; 2]>,
    /// Where `weight` came from when it is not poe2db's
    /// (`data/weight-overrides.json`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_source: Option<OverrideSource>,
    /// The class came with 1.0 ([`CLASSES_SINCE_1_0`]), so a weight of
    /// poe2db's here is not from before it. Set when the file is read.
    #[serde(skip)]
    pub since_1_0: bool,
}

fn known_weight<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    Ok(Option::<u32>::deserialize(d)?.filter(|w| *w != PLACEHOLDER_WEIGHT))
}

/// A value pair's lower and higher end, whichever way round it is written.
pub fn low_high([a, b]: [f64; 2]) -> (f64, f64) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// An essence, perfect essence, alloy or liquid emotion: an item that adds
/// one known modifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Essence {
    pub name: String,
    pub slug: String,
    /// `essence` or `perfect_essence`; absent for liquid emotions.
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub perfect: Option<bool>,
    #[serde(default)]
    pub alloy: Option<bool>,
    /// Removes a random modifier before adding its own.
    #[serde(default)]
    pub removes: Option<bool>,
    pub kind: Kind,
    pub ilvl: u32,
    pub family: Vec<String>,
    pub lines: Vec<String>,
    pub values: Vec<[f64; 2]>,
    pub variants: Vec<String>,
    /// Per variant, the data modifier and tier the added modifier equals, or
    /// null when it equals none of the class's modifiers.
    pub matches: BTreeMap<String, Option<EssenceMatch>>,
}

/// A Bloodforged modifier: what a forged Bloodmark becomes. It has no tiers,
/// is in no pool, and has no weight: poe2db shows only its placeholder for
/// every one, so how likely each is is not established.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BloodforgedMod {
    /// Unique within the class file (`bloodforged-suffix-grants-skill-unleash`).
    pub id: String,
    pub kind: Kind,
    /// The affix name the item text shows in the header.
    pub name: String,
    /// The modifier level.
    pub ilvl: u32,
    /// As poe2db lists it; empty where it lists none.
    pub family: Vec<String>,
    pub lines: Vec<String>,
    pub values: Vec<[f64; 2]>,
    /// poe2db's faction tags (`conquerors_maraketh_mod`), as read. On an
    /// amulet they do not settle which vial gives the modifier.
    pub tags: Vec<String>,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EssenceMatch {
    #[serde(rename = "mod")]
    pub mod_id: String,
    pub tier: u32,
}
