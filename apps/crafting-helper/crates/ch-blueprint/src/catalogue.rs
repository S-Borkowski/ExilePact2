//! The static catalogue: every currency, omen, bone, flux and catalyst a
//! blueprint or the blocked list may name, with its id and what it does.
//!
//! Ids are the English name in lower kebab case with apostrophes dropped
//! ([`id_from_name`]): `Orb of Annulment` is `orb-of-annulment`,
//! `Hinekora's Lock` is `hinekoras-lock`.
//!
//! Essences (alloys included) and liquid emotions are data-backed: their
//! ids come from the data's `name`, and `ch-engine` resolves them against
//! the modifier data. This crate only recognises their shape
//! ([`data_backed`]) so it can tell one from a typo and check the omens
//! used with it.
//!
//! Everything here is from docs/crafting-helper/crafting-mechanics.md, which
//! read poe2db for game versions 1.0.0c (2026-12-17) and 1.0.1 (2026-12-24);
//! what that doc marks not established is said beside the entry.

use serde::Serialize;

use crate::model::{Goal, Side};

/// What kind of crafting item an id names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Currency,
    Omen,
    Bone,
    Flux,
    Catalyst,
    /// Data-backed.
    Essence,
    /// Data-backed.
    Alloy,
    /// Data-backed.
    Liquid,
}

/// What using a crafting item does to an item, in the terms the engine
/// checks an outcome against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    /// Normal to Magic with one modifier.
    Transmute,
    /// One modifier added to a Magic item.
    Augment,
    /// Magic to Rare plus one modifier (Regal Orb; Lesser, plain and
    /// Greater essences, whose modifier is chosen).
    Upgrade,
    /// Normal or Magic to Rare with four modifiers.
    Alchemy,
    /// One modifier added to a Rare item (two with Omen of Greater
    /// Exaltation).
    Add,
    /// One modifier removed and one added (Chaos Orb; Perfect and special
    /// essences, alloys and liquid emotions, whose added modifier is
    /// chosen).
    Swap,
    /// One modifier removed (two with Omen of Greater Annulment).
    Remove,
    /// Matching modifiers turned into others (the resistance fluxes).
    Convert,
    /// An unrevealed desecrated modifier added; one removed first when the
    /// item is full.
    Desecrate,
    /// The unrevealed modifier revealed, from offered options.
    Reveal,
    /// The values rerolled, the modifiers kept (Divine Orb).
    RerollValues,
    /// One modifier fractured (Fracturing Orb).
    Fracture,
    /// Nothing the engine checks: the player does it and confirms (quality,
    /// catalysts, sockets, identifying, previews and the rest).
    Manual,
    /// An omen: it changes the next use of another currency.
    Omen,
    /// A modifier the player chooses becomes a Forgemark or a Bloodmark, or
    /// is marked to be raised a tier; the Forgemaster's Bench finishes it.
    /// What each leaves, and on what, is the entry's [`MarkSpec`]
    /// (crafting-mechanics.md § "Forgemarks and Bloodmarks"); one without a
    /// `MarkSpec` is in no blueprint (`validate`).
    Mark,
    /// The Forgemaster's Bench: every Forgemark and Bloodmark on the item
    /// becomes a finished, fractured modifier at once. No catalogue item has
    /// it: the placeholder [`FORGE`] does.
    Forge,
}

impl Effect {
    /// Whether a step with `goal` can be taken with something of this
    /// effect: a removal-only currency cannot add a wanted modifier, only a
    /// Fracturing Orb fractures, and a manual one cannot be checked by any
    /// goal but `manual`. A mark currency serves the `mark` and
    /// `last-resort` goals alone and the Forgemaster's Bench the `forge` goal
    /// alone, `manual` left out.
    pub fn serves(self, goal: Goal) -> bool {
        use Effect::*;
        match goal {
            Goal::AddWanted | Goal::Fill => {
                matches!(self, Transmute | Augment | Upgrade | Alchemy | Add | Swap)
            }
            Goal::RemoveUnwanted => matches!(self, Remove | Swap),
            Goal::Desecrate => self == Desecrate,
            Goal::Reveal => self == Reveal,
            Goal::RemoveDesecrated => self == Remove,
            Goal::Convert => self == Convert,
            Goal::Fracture => self == Fracture,
            Goal::Manual => !matches!(self, Omen | Mark | Forge),
            Goal::Mark | Goal::LastResort => self == Mark,
            Goal::Forge => self == Forge,
            // An Orb of Annulment brings the item down; a Chaos Orb rerolls
            // the one modifier left (`validate` holds each to its orb).
            Goal::RemoveDown => self == Remove,
            Goal::Reroll => self == Swap,
        }
    }
}

/// The item groups a bone desecrates, a catalyst fits and a mark currency
/// marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ItemGroup {
    /// Jawbones.
    WeaponsAndQuivers,
    /// Ribs.
    Armour,
    /// Collarbones: amulets, rings and belts.
    Jewellery,
    /// The Cranium.
    Jewels,
}

impl ItemGroup {
    /// The data classes in the group. Which group Sceptres, Foci and
    /// Bucklers fall in is a reading of the class names, not measured.
    ///
    /// Of the classes 1.0 added, Traps count as martial weapons
    /// (documented: GGG's 1.0.0c notes), and Tower Shields, Crest Shields
    /// and Targes still count as shields (documented: GGG's 1.0.0 notes).
    /// That a jawbone covers the swords, the daggers and the Traps is
    /// documented (`jawbone-new-weapons`: poe2db's text says Weapon, and
    /// GGG's notes for the game's patch 1.0.1 have the lord omens, which act
    /// only on a desecration, work on them). That a rib covers the three
    /// shield classes is not established, since its text says only Armour:
    /// they follow the group poe2db puts their essences under.
    pub const fn classes(self) -> &'static [&'static str] {
        match self {
            Self::WeaponsAndQuivers => &[
                "Wands",
                "One Hand Maces",
                "One Hand Swords",
                "Daggers",
                "Sceptres",
                "Spears",
                "Bows",
                "Staves",
                "Two Hand Maces",
                "Two Hand Swords",
                "Quarterstaves",
                "Crossbows",
                "Talismans",
                "Traps",
                "Quivers",
            ],
            Self::Armour => &[
                "Gloves",
                "Boots",
                "Helmets",
                "Body Armours",
                "Tower Shields",
                "Crest Shields",
                "Targes",
                "Bucklers",
                "Foci",
            ],
            Self::Jewellery => &["Amulets", "Rings", "Belts"],
            Self::Jewels => &["Jewels"],
        }
    }

    /// The group a data class belongs to.
    pub fn of_class(class: &str) -> Option<Self> {
        [Self::WeaponsAndQuivers, Self::Armour, Self::Jewellery, Self::Jewels]
            .into_iter()
            .find(|g| g.classes().contains(&class))
    }
}

/// Every data `class` string, in the order of
/// apps/crafting-helper/data/index.json.
pub const CLASSES: &[&str] = &[
    "Gloves",
    "Boots",
    "Helmets",
    "Body Armours",
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "Quivers",
    "Bucklers",
    "Foci",
    "Wands",
    "One Hand Maces",
    "One Hand Swords",
    "Daggers",
    "Sceptres",
    "Spears",
    "Bows",
    "Staves",
    "Two Hand Maces",
    "Two Hand Swords",
    "Quarterstaves",
    "Crossbows",
    "Talismans",
    "Traps",
    "Belts",
    "Amulets",
    "Rings",
    "Jewels",
];

/// What an omen's next use is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OmenFits {
    /// One of these currency ids.
    Currencies(&'static [&'static str]),
    /// A Perfect or special ("corrupted") essence, or an alloy (documented
    /// since 1.0: GGG's 1.0.0 notes and the omens' own text).
    SwapEssences,
    /// A bone, or the `desecrate` placeholder.
    Desecration,
    /// The reveal at the Well of Souls (`reveal`).
    Reveal,
    /// Nothing known: the omen page gives no effect text.
    Nothing,
}

/// How an omen changes the use it modifies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OmenChange {
    /// Restricts the added or removed modifier to the omen's side.
    Side,
    /// Alchemy: as many modifiers of the omen's side as the item holds.
    FillSide,
    /// Exaltation: two modifiers added instead of one.
    AddTwo,
    /// Annulment: two modifiers removed instead of one.
    RemoveTwo,
    /// Whittling: the lowest-level modifier is the one removed.
    RemoveLowestLevel,
    /// Light: only the desecrated modifier is removed.
    DesecratedOnly,
    /// Homogenising: the added modifier shares a type with one present.
    SameType,
    /// Catalysing: the catalyst quality is spent to favour its kind.
    Catalysing,
    /// Abyssal Echoes: the offered options may be rerolled once.
    RerollOptions,
    /// Sovereign, Liege, Blackblooded: a named lord's modifier.
    Lord,
    /// Blessed: only implicit values rerolled.
    ImplicitsOnly,
    /// Sanctification: what it does is not established.
    Sanctify,
    /// Chance: the item is not destroyed.
    NoDestroy,
    /// No effect text.
    Unknown,
}

/// The omen part of a catalogue entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct OmenSpec {
    pub fits: OmenFits,
    /// `Some` for a Sinistral (prefix) or Dextral (suffix) omen.
    pub side: Option<Side>,
    pub change: OmenChange,
}

/// The two marks the Forgemaster's Bench finishes. Not the Mark of the
/// Abyssal Lord, which is a modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkKind {
    Forgemark,
    Bloodmark,
}

/// The mark part of a catalogue entry: which mark it leaves, and on what
/// (docs/models/crafting-slots-spec.md, "Marks as recovery"). Its grade is
/// the entry's `min_modifier_level`, its item-level limits the entry's
/// `max_item_level` and `min_item_level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct MarkSpec {
    pub leaves: MarkKind,
    /// The one side a modifier it replaces may be on; `None` for either.
    pub side: Option<Side>,
    /// The exact data classes it works on, narrower than the entry's
    /// `groups`. Which class counts as a weapon or as armour is the reading
    /// the bones use (not measured), and a vial's classes are its group's
    /// less those poe2db lists no Bloodforged modifier for.
    pub classes: &'static [&'static str],
}

/// One static catalogue entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Entry {
    pub id: &'static str,
    /// The English name the id is made from.
    pub name: &'static str,
    pub kind: Kind,
    pub effect: Effect,
    /// Every modifier it adds is at least this level (Greater and Perfect
    /// currency, Ancient bones).
    pub min_modifier_level: Option<u32>,
    /// The item groups it applies to; empty for any. For a mark currency the
    /// nearest groups: [`MarkSpec::classes`] is exact
    /// ([`Entry::fits_class`] reads whichever holds).
    pub groups: &'static [ItemGroup],
    /// The highest item level it may be used on (Gnawed bones and the plain
    /// Forgemark currencies: 64).
    pub max_item_level: Option<u32>,
    /// The lowest item level it may be used on: a Bloodvial's 65 (simulator),
    /// and for a Greater or a Perfect Forgemark currency the
    /// `min_modifier_level` of the mark it leaves, 35 or 50. That a currency
    /// with a Minimum Modifier Level cannot be used on an item below it is
    /// documented (poe2db); that this holds for these currencies is our
    /// reading.
    pub min_item_level: Option<u32>,
    /// `Some` for an omen.
    pub omen: Option<OmenSpec>,
    /// `Some` for a currency that leaves a Forgemark or a Bloodmark. `None`
    /// for the Sanguar currencies, which no blueprint may use: what one
    /// leaves is raised by one tier at the forge, but its text does not say
    /// which modifier that is.
    pub mark: Option<MarkSpec>,
}

impl Entry {
    /// Whether it is used on items of this data class.
    pub fn fits_class(&self, class: &str) -> bool {
        match &self.mark {
            Some(mark) => mark.classes.contains(&class),
            None => {
                self.groups.is_empty()
                    || ItemGroup::of_class(class).is_some_and(|g| self.groups.contains(&g))
            }
        }
    }
}

const fn currency(id: &'static str, name: &'static str, effect: Effect, mml: Option<u32>) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Currency,
        effect,
        min_modifier_level: mml,
        groups: &[],
        max_item_level: None,
        min_item_level: None,
        omen: None,
        mark: None,
    }
}

const fn omen(
    id: &'static str,
    name: &'static str,
    fits: OmenFits,
    side: Option<Side>,
    change: OmenChange,
) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Omen,
        effect: Effect::Omen,
        min_modifier_level: None,
        groups: &[],
        max_item_level: None,
        min_item_level: None,
        omen: Some(OmenSpec { fits, side, change }),
        mark: None,
    }
}

const fn bone(
    id: &'static str,
    name: &'static str,
    group: &'static [ItemGroup],
    mml: Option<u32>,
    max_ilvl: Option<u32>,
) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Bone,
        effect: Effect::Desecrate,
        min_modifier_level: mml,
        groups: group,
        max_item_level: max_ilvl,
        min_item_level: None,
        omen: None,
        mark: None,
    }
}

const fn flux(id: &'static str, name: &'static str, effect: Effect) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Flux,
        effect,
        min_modifier_level: None,
        groups: &[],
        max_item_level: None,
        min_item_level: None,
        omen: None,
        mark: None,
    }
}

/// A mark currency no blueprint may use: a Sanguar currency, whose mark's
/// text does not say which modifier it stands for.
const fn unread_mark(
    id: &'static str,
    name: &'static str,
    groups: &'static [ItemGroup],
    max_ilvl: Option<u32>,
) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Currency,
        effect: Effect::Mark,
        min_modifier_level: None,
        groups,
        max_item_level: max_ilvl,
        min_item_level: None,
        omen: None,
        mark: None,
    }
}

/// A currency that leaves a Forgemark, on either side. Its grade's minimum
/// modifier level is also the lowest item level it may be used on
/// ([`Entry::min_item_level`]).
const fn forgemark(
    id: &'static str,
    name: &'static str,
    groups: &'static [ItemGroup],
    classes: &'static [&'static str],
    mml: Option<u32>,
    max_ilvl: Option<u32>,
) -> Entry {
    Entry {
        min_modifier_level: mml,
        min_item_level: mml,
        mark: Some(MarkSpec {
            leaves: MarkKind::Forgemark,
            side: None,
            classes,
        }),
        ..unread_mark(id, name, groups, max_ilvl)
    }
}

/// A Bloodvial: a Bloodmark in a suffix's place, from item level 65.
const fn bloodvial(
    id: &'static str,
    name: &'static str,
    groups: &'static [ItemGroup],
    classes: &'static [&'static str],
) -> Entry {
    Entry {
        min_item_level: Some(65),
        mark: Some(MarkSpec {
            leaves: MarkKind::Bloodmark,
            side: S,
            classes,
        }),
        ..unread_mark(id, name, groups, None)
    }
}

const fn catalyst(id: &'static str, name: &'static str, group: &'static [ItemGroup]) -> Entry {
    Entry {
        id,
        name,
        kind: Kind::Catalyst,
        effect: Effect::Manual,
        min_modifier_level: None,
        groups: group,
        max_item_level: None,
        min_item_level: None,
        omen: None,
        mark: None,
    }
}

const CHAOS: &[&str] = &["chaos-orb", "greater-chaos-orb", "perfect-chaos-orb"];
const REGAL: &[&str] = &["regal-orb", "greater-regal-orb", "perfect-regal-orb"];
const EXALT: &[&str] = &["exalted-orb", "greater-exalted-orb", "perfect-exalted-orb"];
const ANNUL: &[&str] = &["orb-of-annulment"];
const ALCHEMY: &[&str] = &["orb-of-alchemy"];
const DIVINE: &[&str] = &["divine-orb"];
const CHANCE: &[&str] = &["orb-of-chance"];

const WEAPONS: &[ItemGroup] = &[ItemGroup::WeaponsAndQuivers];
const ARMOUR: &[ItemGroup] = &[ItemGroup::Armour];
const JEWELLERY: &[ItemGroup] = &[ItemGroup::Jewellery];
const JEWELS: &[ItemGroup] = &[ItemGroup::Jewels];
/// The mark currencies' "armour and belts", as the nearest groups.
const ARMOUR_AND_BELTS: &[ItemGroup] = &[ItemGroup::Armour, ItemGroup::Jewellery];

// The mark currencies' exact classes ([`MarkSpec::classes`]).
const HIDE_CLASSES: &[&str] = &[
    "Gloves",
    "Boots",
    "Helmets",
    "Body Armours",
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "Bucklers",
    "Foci",
    "Belts",
];
const GOLD_CLASSES: &[&str] = &["Amulets", "Rings"];
const KOMAKI_CLASSES: &[&str] = &[
    "Bows",
    "Crossbows",
    "Daggers",
    "One Hand Maces",
    "One Hand Swords",
    "Quarterstaves",
    "Spears",
    "Staves",
    "Talismans",
    "Traps",
    "Two Hand Maces",
    "Two Hand Swords",
    "Wands",
    "Sceptres",
];
const ELDRA_CLASSES: &[&str] = &[
    "Body Armours",
    "Boots",
    "Gloves",
    "Helmets",
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "Bucklers",
    "Foci",
];
const SEVIRA_CLASSES: &[&str] = &["Amulets", "Belts"];

const P: Option<Side> = Some(Side::Prefix);
const S: Option<Side> = Some(Side::Suffix);

use Effect as E;
use OmenChange as C;
use OmenFits as F;

/// The static catalogue. Shards are left out: they are not used on an
/// item. Catalyst names (`Refined …` for the jewel ones) follow the doc's
/// "a plain and a Refined version"; the exact in-game spelling is not
/// established.
pub const CATALOGUE: &[Entry] = &[
    // Currency (crafting-mechanics.md § "Currency").
    currency("orb-of-transmutation", "Orb of Transmutation", E::Transmute, None),
    currency("orb-of-augmentation", "Orb of Augmentation", E::Augment, None),
    currency("regal-orb", "Regal Orb", E::Upgrade, None),
    currency("orb-of-alchemy", "Orb of Alchemy", E::Alchemy, None),
    currency("exalted-orb", "Exalted Orb", E::Add, None),
    currency("chaos-orb", "Chaos Orb", E::Swap, None),
    currency("orb-of-annulment", "Orb of Annulment", E::Remove, None),
    currency("divine-orb", "Divine Orb", E::RerollValues, None),
    currency("fracturing-orb", "Fracturing Orb", E::Fracture, None),
    currency("orb-of-chance", "Orb of Chance", E::Manual, None),
    currency("hinekoras-lock", "Hinekora's Lock", E::Manual, None),
    currency("mirror-of-kalandra", "Mirror of Kalandra", E::Manual, None),
    currency("artificers-orb", "Artificer's Orb", E::Manual, None),
    currency("scroll-of-wisdom", "Scroll of Wisdom", E::Manual, None),
    currency("blacksmiths-whetstone", "Blacksmith's Whetstone", E::Manual, None),
    currency("arcanists-etcher", "Arcanist's Etcher", E::Manual, None),
    currency("armourers-scrap", "Armourer's Scrap", E::Manual, None),
    // Greater and Perfect currency, with their Minimum Modifier Level.
    currency("greater-orb-of-transmutation", "Greater Orb of Transmutation", E::Transmute, Some(44)),
    currency("perfect-orb-of-transmutation", "Perfect Orb of Transmutation", E::Transmute, Some(70)),
    currency("greater-orb-of-augmentation", "Greater Orb of Augmentation", E::Augment, Some(44)),
    currency("perfect-orb-of-augmentation", "Perfect Orb of Augmentation", E::Augment, Some(70)),
    currency("greater-regal-orb", "Greater Regal Orb", E::Upgrade, Some(35)),
    currency("perfect-regal-orb", "Perfect Regal Orb", E::Upgrade, Some(50)),
    currency("greater-exalted-orb", "Greater Exalted Orb", E::Add, Some(35)),
    currency("perfect-exalted-orb", "Perfect Exalted Orb", E::Add, Some(50)),
    currency("greater-chaos-orb", "Greater Chaos Orb", E::Swap, Some(35)),
    currency("perfect-chaos-orb", "Perfect Chaos Orb", E::Swap, Some(50)),
    // The mark currencies 1.0 added (§ "Forgemarks and Bloodmarks"): a
    // `mark` step takes those that leave a Forgemark or a Bloodmark
    // ([`MARK_CURRENCIES`]). The groups are the nearest this crate has; the
    // classes beside them are exact. The item
    // levels are the simulator's (`bench-mark-limits`), 64 read as the
    // plain grade's alone; the grades' modifier levels are documented.
    forgemark("crimson-iron", "Crimson Iron", WEAPONS, ItemGroup::WeaponsAndQuivers.classes(), None, Some(64)),
    forgemark("sanguine-iron", "Sanguine Iron", WEAPONS, ItemGroup::WeaponsAndQuivers.classes(), Some(35), None),
    forgemark("sovereign-iron", "Sovereign Iron", WEAPONS, ItemGroup::WeaponsAndQuivers.classes(), Some(50), None),
    forgemark("scarlet-hide", "Scarlet Hide", ARMOUR_AND_BELTS, HIDE_CLASSES, None, Some(64)),
    forgemark("incurable-hide", "Incurable Hide", ARMOUR_AND_BELTS, HIDE_CLASSES, Some(35), None),
    forgemark("undying-hide", "Undying Hide", ARMOUR_AND_BELTS, HIDE_CLASSES, Some(50), None),
    forgemark("vermilion-gold", "Vermilion Gold", JEWELLERY, GOLD_CLASSES, None, Some(64)),
    forgemark("auric-gold", "Auric Gold", JEWELLERY, GOLD_CLASSES, Some(35), None),
    forgemark("eternal-gold", "Eternal Gold", JEWELLERY, GOLD_CLASSES, Some(50), None),
    forgemark("raw-bloodstone", "Raw Bloodstone", JEWELS, ItemGroup::Jewels.classes(), None, None),
    // Raise a marked modifier one tier (documented); the mark's text does not
    // say which modifier that is, so no route uses them. By their text the Thread also marks belts
    // but no amulet or ring, and the Oil no belt.
    unread_mark("sanguar-resin", "Sanguar Resin", WEAPONS, Some(35)),
    unread_mark("sanguar-thread", "Sanguar Thread", ARMOUR_AND_BELTS, Some(35)),
    unread_mark("sanguar-oil", "Sanguar Oil", JEWELLERY, Some(35)),
    bloodvial("bloodvial-of-komaki", "Bloodvial of Komaki", WEAPONS, KOMAKI_CLASSES),
    bloodvial("bloodvial-of-eldra", "Bloodvial of Eldra", ARMOUR, ELDRA_CLASSES),
    bloodvial("bloodvial-of-rithva", "Bloodvial of Rithva", JEWELLERY, GOLD_CLASSES),
    bloodvial("bloodvial-of-sevira", "Bloodvial of Sevira", JEWELLERY, SEVIRA_CLASSES),
    // Omens (§ "Omens").
    omen("omen-of-whittling", "Omen of Whittling", F::Currencies(CHAOS), None, C::RemoveLowestLevel),
    omen("omen-of-sinistral-erasure", "Omen of Sinistral Erasure", F::Currencies(CHAOS), P, C::Side),
    omen("omen-of-dextral-erasure", "Omen of Dextral Erasure", F::Currencies(CHAOS), S, C::Side),
    omen("omen-of-sinistral-alchemy", "Omen of Sinistral Alchemy", F::Currencies(ALCHEMY), P, C::FillSide),
    omen("omen-of-dextral-alchemy", "Omen of Dextral Alchemy", F::Currencies(ALCHEMY), S, C::FillSide),
    omen("omen-of-sinistral-coronation", "Omen of Sinistral Coronation", F::Currencies(REGAL), P, C::Side),
    omen("omen-of-dextral-coronation", "Omen of Dextral Coronation", F::Currencies(REGAL), S, C::Side),
    omen("omen-of-homogenising-coronation", "Omen of Homogenising Coronation", F::Currencies(REGAL), None, C::SameType),
    omen("omen-of-greater-exaltation", "Omen of Greater Exaltation", F::Currencies(EXALT), None, C::AddTwo),
    omen("omen-of-sinistral-exaltation", "Omen of Sinistral Exaltation", F::Currencies(EXALT), P, C::Side),
    omen("omen-of-dextral-exaltation", "Omen of Dextral Exaltation", F::Currencies(EXALT), S, C::Side),
    omen("omen-of-homogenising-exaltation", "Omen of Homogenising Exaltation", F::Currencies(EXALT), None, C::SameType),
    omen("omen-of-catalysing-exaltation", "Omen of Catalysing Exaltation", F::Currencies(EXALT), None, C::Catalysing),
    omen("omen-of-greater-annulment", "Omen of Greater Annulment", F::Currencies(ANNUL), None, C::RemoveTwo),
    omen("omen-of-sinistral-annulment", "Omen of Sinistral Annulment", F::Currencies(ANNUL), P, C::Side),
    omen("omen-of-dextral-annulment", "Omen of Dextral Annulment", F::Currencies(ANNUL), S, C::Side),
    omen("omen-of-light", "Omen of Light", F::Currencies(ANNUL), None, C::DesecratedOnly),
    omen("omen-of-sinistral-crystallisation", "Omen of Sinistral Crystallisation", F::SwapEssences, P, C::Side),
    omen("omen-of-dextral-crystallisation", "Omen of Dextral Crystallisation", F::SwapEssences, S, C::Side),
    omen("omen-of-sinistral-necromancy", "Omen of Sinistral Necromancy", F::Desecration, P, C::Side),
    omen("omen-of-dextral-necromancy", "Omen of Dextral Necromancy", F::Desecration, S, C::Side),
    omen("omen-of-abyssal-echoes", "Omen of Abyssal Echoes", F::Reveal, None, C::RerollOptions),
    omen("omen-of-the-sovereign", "Omen of the Sovereign", F::Desecration, None, C::Lord),
    omen("omen-of-the-liege", "Omen of the Liege", F::Desecration, None, C::Lord),
    omen("omen-of-the-blackblooded", "Omen of the Blackblooded", F::Desecration, None, C::Lord),
    omen("omen-of-the-blessed", "Omen of the Blessed", F::Currencies(DIVINE), None, C::ImplicitsOnly),
    omen("omen-of-sanctification", "Omen of Sanctification", F::Currencies(DIVINE), None, C::Sanctify),
    omen("omen-of-chance", "Omen of Chance", F::Currencies(CHANCE), None, C::NoDestroy),
    omen("omen-of-recombination", "Omen of Recombination", F::Nothing, None, C::Unknown),
    // Bones (§ "Desecration"): Gnawed up to item level 64, Ancient with a
    // Minimum Modifier Level of 40.
    bone("gnawed-jawbone", "Gnawed Jawbone", WEAPONS, None, Some(64)),
    bone("preserved-jawbone", "Preserved Jawbone", WEAPONS, None, None),
    bone("ancient-jawbone", "Ancient Jawbone", WEAPONS, Some(40), None),
    bone("gnawed-rib", "Gnawed Rib", ARMOUR, None, Some(64)),
    bone("preserved-rib", "Preserved Rib", ARMOUR, None, None),
    bone("ancient-rib", "Ancient Rib", ARMOUR, Some(40), None),
    bone("gnawed-collarbone", "Gnawed Collarbone", JEWELLERY, None, Some(64)),
    bone("preserved-collarbone", "Preserved Collarbone", JEWELLERY, None, None),
    bone("ancient-collarbone", "Ancient Collarbone", JEWELLERY, Some(40), None),
    bone("altered-collarbone", "Altered Collarbone", JEWELLERY, None, None),
    bone("preserved-cranium", "Preserved Cranium", JEWELS, None, None),
    // Fluxes (§ "Fluxes"): what each converts is in [`FLUXES`]. How a Void
    // Flux maps a cold resistance's tier is the simulator's
    // (`void-flux-cold-tiers`); no other flux's mapping is recorded.
    flux("blazing-flux", "Blazing Flux", E::Convert),
    flux("chilling-flux", "Chilling Flux", E::Convert),
    flux("crackling-flux", "Crackling Flux", E::Convert),
    flux("void-flux", "Void Flux", E::Convert),
    flux("perfect-flux", "Perfect Flux", E::Manual),
    // Catalysts (§ "Catalysts"): manual, the plain ones for rings and
    // amulets, the Refined ones for jewels.
    catalyst("flesh-catalyst", "Flesh Catalyst", JEWELLERY),
    catalyst("refined-flesh-catalyst", "Refined Flesh Catalyst", JEWELS),
    catalyst("neural-catalyst", "Neural Catalyst", JEWELLERY),
    catalyst("refined-neural-catalyst", "Refined Neural Catalyst", JEWELS),
    catalyst("carapace-catalyst", "Carapace Catalyst", JEWELLERY),
    catalyst("refined-carapace-catalyst", "Refined Carapace Catalyst", JEWELS),
    catalyst("uul-netols-catalyst", "Uul-Netol's Catalyst", JEWELLERY),
    catalyst("refined-uul-netols-catalyst", "Refined Uul-Netol's Catalyst", JEWELS),
    catalyst("xophs-catalyst", "Xoph's Catalyst", JEWELLERY),
    catalyst("refined-xophs-catalyst", "Refined Xoph's Catalyst", JEWELS),
    catalyst("tuls-catalyst", "Tul's Catalyst", JEWELLERY),
    catalyst("refined-tuls-catalyst", "Refined Tul's Catalyst", JEWELS),
    catalyst("eshs-catalyst", "Esh's Catalyst", JEWELLERY),
    catalyst("refined-eshs-catalyst", "Refined Esh's Catalyst", JEWELS),
    catalyst("chayulas-catalyst", "Chayula's Catalyst", JEWELLERY),
    catalyst("refined-chayulas-catalyst", "Refined Chayula's Catalyst", JEWELS),
    catalyst("reaver-catalyst", "Reaver Catalyst", JEWELLERY),
    catalyst("refined-reaver-catalyst", "Refined Reaver Catalyst", JEWELS),
    catalyst("sibilant-catalyst", "Sibilant Catalyst", JEWELLERY),
    catalyst("refined-sibilant-catalyst", "Refined Sibilant Catalyst", JEWELS),
    catalyst("skittering-catalyst", "Skittering Catalyst", JEWELLERY),
    catalyst("refined-skittering-catalyst", "Refined Skittering Catalyst", JEWELS),
    catalyst("adaptive-catalyst", "Adaptive Catalyst", JEWELLERY),
    catalyst("refined-adaptive-catalyst", "Refined Adaptive Catalyst", JEWELS),
    catalyst("necrotic-catalyst", "Necrotic Catalyst", JEWELLERY),
    catalyst("refined-necrotic-catalyst", "Refined Necrotic Catalyst", JEWELS),
];

/// The placeholder currency for "the bones that fit the item's class and
/// level", tried in the order Preserved, Ancient, Gnawed (Gnawed dropped
/// above item level 64).
pub const DESECRATE: &str = "desecrate";
/// The placeholder currency for the reveal at the Well of Souls. It names
/// no crafting item, so nothing blocks it.
pub const REVEAL: &str = "reveal";
/// The placeholder currency for a safe swap (state order, an `add-wanted`
/// step): the swap currency (a Perfect or corrupted essence, an alloy or a
/// liquid emotion) of the first missing target, in target order, that one
/// aims at and the player did not block, placed where its removal is safe
/// (docs/models/crafting-slots-spec.md, "Safe swaps"). It names no crafting
/// item of its own.
pub const SWAP: &str = "swap";
/// The placeholder currency of a `mark` step (state order): the first mark
/// currency, a Forgemark's by grade, the lowest first, then the Bloodvials,
/// that fits the missed modifier the step marks and that the player did not
/// block (docs/models/crafting-slots-spec.md, "Marks as recovery"). On a
/// `last-resort` step it is the highest Forgemark grade that can become the
/// target, never a Bloodvial, for a target of the class's ordinary pool (the
/// spec's "The last-resort mark"). It names no crafting item of its own.
pub const MARK: &str = "mark";
/// What `mark` resolves to, in the order it is tried: the Forgemarks'
/// currencies, the grade with the lowest Minimum Modifier Level first (what
/// a recovery mark becomes does not matter, so the cheapest that fits),
/// then the Bloodvials. The mark currencies whose result is not
/// established (no [`MarkSpec`]) are not among them.
pub const MARK_CURRENCIES: &[&str] = &[
    "crimson-iron",
    "sanguine-iron",
    "sovereign-iron",
    "scarlet-hide",
    "incurable-hide",
    "undying-hide",
    "vermilion-gold",
    "auric-gold",
    "eternal-gold",
    "raw-bloodstone",
    "bloodvial-of-komaki",
    "bloodvial-of-eldra",
    "bloodvial-of-rithva",
    "bloodvial-of-sevira",
];
/// The placeholder currency of a `forge` step (state order): the
/// Forgemaster's Bench. It names no crafting item, so nothing blocks it and
/// no price is counted; whether the bench charges anything is not
/// established.
pub const FORGE: &str = "forge";
/// The placeholder omen for the Sinistral or Dextral omen of the action's
/// currency for the bound target's side.
pub const SIDE_OMEN: &str = "side-omen";
/// The placeholder omen for Omen of Greater Exaltation where the step can
/// use two modifiers and its side has two free slots, and for nothing
/// otherwise (docs/models/crafting-slots-spec.md, "`greater-omen`"). Only
/// an Exalted Orb, of any grade, takes it ([`EXALTED_ORBS`]).
pub const GREATER_OMEN: &str = "greater-omen";
/// The omen `greater-omen` resolves to.
pub const GREATER_EXALTATION: &str = "omen-of-greater-exaltation";
/// The placeholder omen for the lord omen of a desecration's bound target:
/// that lord's omen when the target is a desecrated modifier every tier of
/// which names one lord, on a lord class ([`LORD_CLASSES`]), the omen not
/// blocked; nothing otherwise (docs/models/crafting-slots-spec.md,
/// "`lord-omen`"). Only the `desecrate` placeholder takes it.
pub const LORD_OMEN: &str = "lord-omen";
/// Each lord, as its desecrated modifiers' tier names spell it (`Ulaman's`,
/// `of Ulaman`), with the omen that guarantees one of its modifiers.
pub const LORD_OMENS: &[(&str, &str)] = &[
    ("Ulaman", "omen-of-the-sovereign"),
    ("Amanamu", "omen-of-the-liege"),
    ("Kurgal", "omen-of-the-blackblooded"),
];
/// The classes a lord omen works on (not established,
/// `lord-omen-classes`): poe2db names weapons and jewellery, read as the
/// jawbone classes but Quivers, and Amulets and Rings; Belts and Quivers
/// are left out (the owner's default, 2026-10-30). One Hand Swords, Two Hand
/// Swords, Daggers and Traps are in since the game's patch 1.0.1, whose
/// notes name swords, traps and daggers: that part is documented.
pub const LORD_CLASSES: &[&str] = &[
    "Wands",
    "One Hand Maces",
    "Sceptres",
    "Spears",
    "Bows",
    "Staves",
    "Two Hand Maces",
    "Quarterstaves",
    "Crossbows",
    "Talismans",
    "Amulets",
    "Rings",
    "One Hand Swords",
    "Two Hand Swords",
    "Daggers",
    "Traps",
];
/// Every grade of Exalted Orb: the currencies `greater-omen` may go on.
pub const EXALTED_ORBS: &[&str] = EXALT;
/// Every grade of Chaos Orb.
pub const CHAOS_ORBS: &[&str] = CHAOS;
/// The Orb of Annulment.
pub const ANNULMENT: &str = "orb-of-annulment";

/// The resistances a flux tells apart, as poe2db's plain resistance
/// modifiers name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Resistance {
    Fire,
    Cold,
    Lightning,
    Chaos,
}

/// One flux: the resistance it makes, and the ones it makes it from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct FluxSpec {
    pub id: &'static str,
    pub makes: Resistance,
    pub from: &'static [Resistance],
}

/// What each flux converts (documented, `flux-one-random`: one of the
/// matching modifiers, picked at random). With a modifier of the flux's own
/// type on the item it has nothing it can convert.
pub const FLUXES: &[FluxSpec] = &[
    FluxSpec {
        id: "blazing-flux",
        makes: Resistance::Fire,
        from: &[Resistance::Cold, Resistance::Lightning],
    },
    FluxSpec {
        id: "chilling-flux",
        makes: Resistance::Cold,
        from: &[Resistance::Fire, Resistance::Lightning],
    },
    FluxSpec {
        id: "crackling-flux",
        makes: Resistance::Lightning,
        from: &[Resistance::Fire, Resistance::Cold],
    },
    FluxSpec {
        id: "void-flux",
        makes: Resistance::Chaos,
        from: &[Resistance::Fire, Resistance::Cold, Resistance::Lightning],
    },
];

/// What a flux converts; `None` for any other id.
pub fn flux_spec(id: &str) -> Option<&'static FluxSpec> {
    FLUXES.iter().find(|f| f.id == id)
}

/// The essence whose modifier arrives fractured as well as crafted
/// (documented since 1.0, `breach-contempt-fractured-crafted`).
pub const ESSENCE_OF_THE_BREACH: &str = "essence-of-the-breach";
/// The crafting items whose modifier arrives fractured as well as crafted:
/// nothing removes it, and it is the item's one crafted modifier, so no
/// later crafted currency fits the item.
pub const PERMANENT_CRAFTED: &[&str] = &[
    ESSENCE_OF_THE_BREACH,
    "potent-liquid-contempt",
    "ancient-potent-liquid-contempt",
];

/// The kinds of swap currency: each removes a random modifier and then adds
/// a known one (docs/models/crafting-slots-spec.md, "Swap currency and
/// modifier conflicts").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SwapKind {
    /// A Perfect essence.
    PerfectEssence,
    /// Hysteria, Delirium, Horror, Insanity, the Abyss, the Breach, and
    /// since the game's patch 1.0.1 Essence of the Sanguar and Bloodbound
    /// Essence, whose text is worded as Hysteria's (a reading).
    CorruptedEssence,
    Alloy,
    LiquidEmotion,
}

impl SwapKind {
    pub const ALL: [SwapKind; 4] = [
        SwapKind::PerfectEssence,
        SwapKind::CorruptedEssence,
        SwapKind::Alloy,
        SwapKind::LiquidEmotion,
    ];

    /// The kind of a data-backed currency id, by its shape; `None` for any
    /// currency that is not a swap.
    pub fn of(id: &str) -> Option<SwapKind> {
        let shape = data_backed(id)?;
        match (shape.kind, shape.tier) {
            (Kind::Essence, Some(EssenceTier::Perfect)) => Some(SwapKind::PerfectEssence),
            (Kind::Essence, Some(EssenceTier::Special)) => Some(SwapKind::CorruptedEssence),
            (Kind::Alloy, _) => Some(SwapKind::Alloy),
            (Kind::Liquid, _) => Some(SwapKind::LiquidEmotion),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SwapKind::PerfectEssence => "perfect-essence",
            SwapKind::CorruptedEssence => "corrupted-essence",
            SwapKind::Alloy => "alloy",
            SwapKind::LiquidEmotion => "liquid-emotion",
        }
    }
}

/// What a swap currency does when the item already holds a modifier that
/// shares a family with the one it adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Conflict {
    /// It is not used: nothing is removed and the item stays as it was.
    Refused,
    /// Its removal takes the conflicting modifier, for certain.
    Forced,
}

/// What a conflict value is for: a whole kind, or one currency overriding
/// its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConflictScope {
    Kind(SwapKind),
    Currency(&'static str),
}

/// One conflict value, with how it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct ConflictValue {
    pub scope: ConflictScope,
    pub value: Conflict,
    /// The fact id in the spec's facts table.
    pub fact: &'static str,
    /// The fact's label, in the words a route shows.
    pub label: &'static str,
    pub source: &'static str,
    /// The day the source was read.
    pub date: &'static str,
    /// The tries behind it, in our own words.
    pub tries: &'static str,
}

/// The simulator's label, in the words a route shows.
pub const SIMULATOR_LABEL: &str = "simulator (Craft of Exile 2), not measured in game";

// Named without its scheme: the app opens two pinned addresses and no other
// (`tests/test_crafting_helper_guard.py`), and this one is a source, not a link.
const COE2: &str = "Craft of Exile 2, beta.craftofexile.com/?game=poe2 (its 1.0.0.5.2 data)";

/// The shipped conflict values, one per swap kind. Every one is `refused`:
/// the simulator refused every conflict it was given (its own code drops
/// the candidate before any removal), and by the owner's rule of 2026-12-21
/// a simulator result counts as confirmed game behaviour. GGG's 1.0 notes
/// and poe2db's item texts say only that the currency removes a random
/// modifier and adds one, which does not contradict it. In-game checks 4
/// and 5 of docs/crafting-helper/patch-1-0.md would make the fact
/// measured, and a contrary result would flip one value here; nothing else
/// changes. No
/// setting, blueprint key or command reaches these: `forced` is reached
/// only through values a test hands the engine. Recorded, not routed:
/// Perfect Essence of the Infinite, which has three outcomes, was not
/// refused by the simulator; no route aims at it.
pub const SWAP_CONFLICTS: &[ConflictValue] = &[
    ConflictValue {
        scope: ConflictScope::Kind(SwapKind::PerfectEssence),
        value: Conflict::Refused,
        fact: "swap-family-refused",
        label: SIMULATOR_LABEL,
        source: COE2,
        date: "2026-12-17",
        tries: "five Perfect essences (Battle, Sorcery, Enhancement, the Body, Flames), 100 tries each, refused in all 500",
    },
    ConflictValue {
        scope: ConflictScope::Kind(SwapKind::CorruptedEssence),
        value: Conflict::Refused,
        fact: "swap-family-refused",
        label: SIMULATOR_LABEL,
        source: COE2,
        date: "2026-12-17",
        tries: "Essence of Hysteria on ten items of eight classes (1,200 tries), Delirium 100, Horror 200, \
                Insanity 100, the Abyss 400 (its mark on either side), the Breach 100: refused in all 2,100; \
                Essence of the Sanguar and Bloodbound Essence were not tried, and are taken to do the same \
                because poe2db words them as it does Hysteria",
    },
    ConflictValue {
        scope: ConflictScope::Kind(SwapKind::Alloy),
        value: Conflict::Refused,
        fact: "swap-family-refused",
        label: SIMULATOR_LABEL,
        source: COE2,
        date: "2026-12-17",
        tries: "seven alloys (Adaptive, Swift, Celestial, Transcendent, Mystic, Prismatic, Cyclonic), \
                100 to 300 tries per case: refused in all 1,400",
    },
    ConflictValue {
        scope: ConflictScope::Kind(SwapKind::LiquidEmotion),
        value: Conflict::Refused,
        fact: "swap-family-refused",
        label: SIMULATOR_LABEL,
        source: COE2,
        date: "2026-12-17",
        tries: "Diluted Guilt on a Ruby jewel, 100 tries: refused in all 100",
    },
];

/// The conflict value for swap currency `id`: from `overrides` first (a
/// currency's own entry, then its kind's), else the shipped one
/// ([`SWAP_CONFLICTS`]). `None` when `id` is not a swap currency.
pub fn conflict_value(overrides: &'static [ConflictValue], id: &str) -> Option<&'static ConflictValue> {
    let kind = SwapKind::of(id)?;
    let find = |table: &'static [ConflictValue]| {
        table
            .iter()
            .find(|c| matches!(c.scope, ConflictScope::Currency(own) if own == id))
            .or_else(|| table.iter().find(|c| c.scope == ConflictScope::Kind(kind)))
    };
    find(overrides).or_else(|| find(SWAP_CONFLICTS))
}

/// The facts a blueprint may name in `relies_on`: exactly the ids of the
/// rows labelled not established or simulator in
/// docs/models/crafting-slots-spec.md's facts table, in its order: what
/// neither a source documents nor the game was measured to do. A documented
/// fact needs no naming. A test reads the table and fails when the two lists
/// differ; a live session that measures one of these relabels its row, and
/// its id leaves this list.
pub const NOT_ESTABLISHED: &[&str] = &[
    "void-flux-cold-tiers",
    "greater-with-side-omen",
    "greater-needs-two-free",
    "open-side-landing",
    "whittling-mod-level",
    "whittling-skips-fractured",
    "whittling-tied-level",
    "whittling-with-erasure",
    "omens-active-before-use",
    "necromancy-without-pool",
    "removal-equally-likely",
    "abyss-mark-fracturable",
    "unrevealed-unfracturable",
    "fracture-count-excludes-unfracturable",
    "full-desecration-same-side",
    "essence-full-side-removal",
    "essence-takes-desecrated",
    "crystallisation-special-essences",
    "lord-with-side-omen",
    "lord-omen-classes",
    "catalysing-with-side-omen",
    "catalysing-favour",
    "catalyst-quality-per-use",
    "family-excludes",
    "chaos-replacement-family",
    "chaos-replacement-side",
    "chaos-only-fractured-adds",
    "swap-family-refused",
    "crafted-second-refused",
    "fracture-equally-likely",
    "fracture-any-class",
    "bench-mark-frees-place",
    "bench-mark-fills-slot",
    "bench-mark-removable",
    "bench-mark-unfracturable",
    "forge-marks-fractured",
    "forgemark-ordinary-pool",
    "bench-mark-limits",
    "forgemark-grade-wording",
    "bloodforged-vial-split",
    "swap-removal-takes-mark",
    "whittling-beside-mark",
    "rare-jewel-two-two",
    "alchemy-two-two",
    "reveal-exclusive-row",
    "reveal-ordinary-exalt-weights",
    "exclusive-weights-unknown",
    "ancient-bone-reveal-level",
];

/// The catalogue entry for an id.
pub fn entry(id: &str) -> Option<&'static Entry> {
    CATALOGUE.iter().find(|e| e.id == id)
}

/// The currencies that leave a Forgemark on `class`, the lowest grade first:
/// plain, Greater, Perfect; on Jewels the plain one alone.
pub fn forgemark_currencies(class: &str) -> impl Iterator<Item = &'static Entry> + '_ {
    MARK_CURRENCIES
        .iter()
        .filter_map(|id| entry(id))
        .filter(|e| e.mark.is_some_and(|m| m.leaves == MarkKind::Forgemark))
        .filter(move |e| e.fits_class(class))
}

/// The bones of a group, in the order the `desecrate` placeholder tries
/// them (Preserved, Ancient, Gnawed), Gnawed dropped above its item level.
pub fn bones_for(group: ItemGroup, item_level: u32) -> Vec<&'static Entry> {
    let mut bones: Vec<&'static Entry> = CATALOGUE
        .iter()
        .filter(|e| e.kind == Kind::Bone && e.groups.contains(&group))
        .filter(|e| e.id != "altered-collarbone")
        .filter(|e| e.max_item_level.is_none_or(|max| item_level <= max))
        .collect();
    let rank = |e: &Entry| match e.id.split('-').next() {
        Some("preserved") => 0,
        Some("ancient") => 1,
        _ => 2,
    };
    bones.sort_by_key(|e| rank(e));
    bones
}

/// The grade of a data-backed essence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EssenceTier {
    Lesser,
    Plain,
    Greater,
    Perfect,
    /// The single-tier essences (Hysteria, Delirium, Horror, Insanity, the
    /// Abyss, the Breach, the Sanguar and the Bloodbound Essence), which
    /// swap like a Perfect one.
    Special,
}

/// What the shape of a data-backed id says, before the data is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct DataBacked {
    pub kind: Kind,
    /// `Some` for an essence.
    pub tier: Option<EssenceTier>,
    pub effect: Effect,
}

impl DataBacked {
    /// Whether the Crystallisation omens fit it.
    pub fn takes_crystallisation(self) -> bool {
        self.kind == Kind::Alloy
            || matches!(self.tier, Some(EssenceTier::Perfect | EssenceTier::Special))
    }
}

/// The special essences, by their whole ids: the game's patch 1.0.1 added
/// the last two, one of which is not an `Essence of ...`.
const SPECIAL_ESSENCES: &[&str] = &[
    "essence-of-hysteria",
    "essence-of-delirium",
    "essence-of-horror",
    "essence-of-insanity",
    "essence-of-the-abyss",
    ESSENCE_OF_THE_BREACH,
    "essence-of-the-sanguar",
    "bloodbound-essence",
];
/// The special essences no simulator try used: that they act as the older
/// ones do is read from poe2db, which words them as Essence of Hysteria.
pub const UNTRIED_ESSENCES: &[&str] = &["essence-of-the-sanguar", "bloodbound-essence"];

/// Recognises an essence, alloy or liquid emotion id by its shape. Whether
/// one with that name exists for a class is `ch-engine`'s check.
pub fn data_backed(id: &str) -> Option<DataBacked> {
    if !is_kebab(id) {
        return None;
    }
    let essence = |tier, effect| {
        Some(DataBacked {
            kind: Kind::Essence,
            tier: Some(tier),
            effect,
        })
    };
    if SPECIAL_ESSENCES.contains(&id) {
        return essence(EssenceTier::Special, Effect::Swap);
    }
    if id.starts_with("essence-of-") {
        return essence(EssenceTier::Plain, Effect::Upgrade);
    }
    if id.starts_with("lesser-essence-of-") {
        return essence(EssenceTier::Lesser, Effect::Upgrade);
    }
    if id.starts_with("greater-essence-of-") {
        return essence(EssenceTier::Greater, Effect::Upgrade);
    }
    if id.starts_with("perfect-essence-of-") {
        return essence(EssenceTier::Perfect, Effect::Swap);
    }
    if id.ends_with("-alloy") {
        return Some(DataBacked {
            kind: Kind::Alloy,
            tier: None,
            effect: Effect::Swap,
        });
    }
    if id.starts_with("liquid-") || id.contains("-liquid-") {
        return Some(DataBacked {
            kind: Kind::Liquid,
            tier: None,
            effect: Effect::Swap,
        });
    }
    None
}

/// What a currency id an action names is, as far as this crate can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    /// A static catalogue entry that is not an omen.
    Static(&'static Entry),
    /// An essence, alloy or liquid id by its shape.
    DataBacked(DataBacked),
    /// `desecrate`.
    Desecrate,
    /// `reveal`.
    Reveal,
    /// `swap`.
    Swap,
    /// `mark`.
    Mark,
    /// `forge`.
    Forge,
}

impl Currency {
    /// Reads an action's currency id; `None` for an unknown id or an omen.
    pub fn of(id: &str) -> Option<Self> {
        match id {
            DESECRATE => Some(Self::Desecrate),
            REVEAL => Some(Self::Reveal),
            SWAP => Some(Self::Swap),
            MARK => Some(Self::Mark),
            FORGE => Some(Self::Forge),
            _ => match entry(id) {
                Some(e) if e.kind == Kind::Omen => None,
                Some(e) => Some(Self::Static(e)),
                None => data_backed(id).map(Self::DataBacked),
            },
        }
    }

    /// What using it does.
    pub fn effect(self) -> Effect {
        match self {
            Self::Static(e) => e.effect,
            Self::DataBacked(d) => d.effect,
            Self::Desecrate => Effect::Desecrate,
            Self::Reveal => Effect::Reveal,
            Self::Swap => Effect::Swap,
            Self::Mark => Effect::Mark,
            Self::Forge => Effect::Forge,
        }
    }

    /// Whether `omen`'s next use can be this currency.
    pub fn takes(self, omen: &OmenSpec) -> bool {
        match (omen.fits, self) {
            (OmenFits::Currencies(ids), Self::Static(e)) => ids.contains(&e.id),
            (OmenFits::SwapEssences, Self::DataBacked(d)) => d.takes_crystallisation(),
            // The currency the placeholder resolves to is asked again on the
            // item: a liquid emotion takes none.
            (OmenFits::SwapEssences, Self::Swap) => true,
            (OmenFits::Desecration, Self::Desecrate) => true,
            (OmenFits::Desecration, Self::Static(e)) => e.kind == Kind::Bone,
            (OmenFits::Reveal, Self::Reveal) => true,
            _ => false,
        }
    }

    /// The Sinistral (prefix) or Dextral (suffix) omen of this currency, if
    /// it has one: what `side-omen` resolves to.
    pub fn side_omen(self, side: Side) -> Option<&'static Entry> {
        CATALOGUE.iter().find(|e| {
            e.omen
                .as_ref()
                .is_some_and(|o| o.side == Some(side) && self.takes(o))
        })
    }
}

/// The id of an English name: lower kebab case, apostrophes dropped.
pub fn id_from_name(name: &str) -> String {
    let mut id = String::new();
    for c in name.chars() {
        if c == '\'' || c == '\u{2019}' {
            continue;
        }
        if c.is_alphanumeric() {
            id.extend(c.to_lowercase());
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    while id.ends_with('-') {
        id.pop();
    }
    id
}

/// Whether `id` is lower kebab case: `a-z`, `0-9` and single inner dashes.
pub fn is_kebab(id: &str) -> bool {
    !id.is_empty()
        && id
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}
