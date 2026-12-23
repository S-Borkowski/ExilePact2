//! An item built from a base, and which kinds of start have a route.
//!
//! [`planned_item`] writes item text in the copy form `ch-item` reads (the
//! class, the rarity, the name lines, the item level, the base's implicits
//! and the modifiers the item is to carry) and parses it, so the engine
//! plans it exactly as it plans a grabbed item. It is refused with a reason
//! unless the parse gives back exactly what was asked for. The fractured
//! base ([`crate::fractured_base_item`]) is written by the same
//! `base_text` and `modifier_text`.
//!
//! A value that rolls is written at the low end of its range, since the roll
//! is not known. The implicit values the engine plans with, a "Prefix/Suffix
//! Modifier allowed" line's, do not roll. A base name with several entries
//! in the data takes the first, as `ClassData::variant_for_base` does.
//!
//! [`Engine::start_kinds`] answers what a trade search for a base to finish
//! a craft should ask for: for Magic and for Rare, the base is built with
//! one pick at a time and the craft's targets planned on it. A kind is asked
//! for only when every such start has a route. A magic start without one may
//! be the engine's judgement that its prefix is too weak to upgrade
//! ([`Rejection::WeakMagicStart`]), not that no route exists, so those are
//! told apart ([`StartRoutes::weak_magic`]).

use std::sync::OnceLock;

use ch_data::{item_affix_limits, low_high, ClassData, DataMod, Kind, Section, Tier};
use ch_item::{Item, ModKind, Rarity};

use crate::context::{rarity_name, side_word, Switches, Target};
use crate::engine::Engine;
use crate::route::Rejection;

/// The name line of a built Rare item.
pub(crate) const BASE_NAME: &str = "Planned Base";

/// The item levels a planned item may have.
const LEVELS: std::ops::RangeInclusive<u32> = 1..=100;

/// An explicit modifier a planned item carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarriedMod {
    /// A data modifier id of the class's ordinary pool.
    pub mod_id: String,
    /// Its tier, 1 the best; `None` for any, built as the worst tier the
    /// base has, the least such an item may hold.
    pub tier: Option<u32>,
}

impl CarriedMod {
    pub fn new(mod_id: impl Into<String>, tier: Option<u32>) -> CarriedMod {
        CarriedMod {
            mod_id: mod_id.into(),
            tier,
        }
    }
}

/// The kinds of start every one of whose bases has a route
/// ([`Engine::start_kinds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartKinds {
    Both,
    Magic,
    Rare,
    /// Neither: at least one start of each kind has no route.
    NoneFound,
}

/// What [`Engine::start_kinds`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartRoutes {
    pub kinds: StartKinds,
    /// The picks whose magic start has no route because of
    /// [`Rejection::WeakMagicStart`], in the picks' order: a magic base with
    /// that pick at one of `top` is not held back by it.
    pub weak_magic: Vec<WeakMagicPick>,
    /// Whether a magic start has no route for any other reason, or a magic
    /// base has no room for a pick.
    pub magic_otherwise: bool,
}

/// A pick whose magic start is a weak one ([`Rejection::WeakMagicStart`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeakMagicPick {
    /// The pick's data modifier id.
    pub mod_id: String,
    /// The tier the start was built with.
    pub tier: u32,
    /// The best tiers the modifier can roll at the base's item level, best
    /// first, that would do.
    pub top: Vec<u32>,
}

/// The item level a planned item has until the player changes it: the
/// highest modifier level of any tier in the shipped data, so that every
/// tier can be chosen. The first call reads every class file.
pub fn default_item_level() -> u32 {
    static LEVEL: OnceLock<u32> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        (0..ch_data::EMBEDDED_CLASSES.len())
            .map(ch_data::embedded_class)
            .flat_map(|data| &data.mods)
            .flat_map(|m| m.tiers.values().flatten())
            .map(|tier| tier.ilvl)
            .max()
            .unwrap_or(*LEVELS.end())
    })
}

/// An item of `class` on the base type `base`, with that base's implicits
/// and the explicit modifiers `carried`; `Err` with the reason when the data
/// has no such class, base or modifier, when no such item can exist (an item
/// level outside 1 to 100, a rarity other than Normal, Magic and Rare, more
/// modifiers than a side holds, two of one family, a tier above the item
/// level), or when the parse does not give back exactly that item.
pub fn planned_item(
    class: &str,
    base: &str,
    item_level: u32,
    rarity: Rarity,
    carried: &[CarriedMod],
) -> Result<Item, String> {
    let data = ch_data::class_data_by_name(class)
        .ok_or_else(|| format!("{class} is not a class the helper crafts"))?;
    let entry = data
        .bases
        .iter()
        .find(|b| b.name == base)
        .ok_or_else(|| format!("{class} has no base type {base}"))?;
    let implicits = entry
        .implicits
        .iter()
        .map(|i| filled_lines(&i.lines, &i.values).ok_or("an implicit has fewer values than `#`"))
        .collect::<Result<Vec<_>, _>>()?;
    let shape = Shape {
        data,
        base,
        variant: &entry.variant,
        item_level,
        implicits,
    };
    shape.build(rarity, carried)
}

/// What every start on one base shares.
struct Shape<'a> {
    data: &'static ClassData,
    base: &'a str,
    variant: &'a str,
    item_level: u32,
    /// Each implicit modifier's lines, as the item shows them.
    implicits: Vec<Vec<String>>,
}

impl Shape<'_> {
    /// The modifier and tier `carried` names on this base.
    fn find(&self, carried: &CarriedMod) -> Result<(&'static DataMod, &'static Tier), String> {
        let id = &carried.mod_id;
        let m = self
            .data
            .find_mod(id)
            .ok_or_else(|| format!("{} has no modifier {id}", self.data.class))?;
        if m.section != Section::Normal {
            return Err(format!("{id} is not an ordinary modifier"));
        }
        let level = self.item_level;
        let reached = m.tiers_on(self.variant).iter().filter(|t| t.ilvl <= level);
        let (tier, wanted) = match carried.tier {
            Some(n) => (reached.clone().find(|t| t.tier == n), format!("tier {n}")),
            None => (reached.max_by_key(|t| t.tier), "tier".to_string()),
        };
        let tier = tier.ok_or_else(|| {
            format!(
                "{id} has no {wanted} on `{}` at item level {level}",
                self.variant
            )
        })?;
        Ok((m, tier))
    }

    fn build(&self, rarity: Rarity, carried: &[CarriedMod]) -> Result<Item, String> {
        let level = self.item_level;
        if !LEVELS.contains(&level) {
            return Err(format!(
                "item level {level} is outside {} to {}",
                LEVELS.start(),
                LEVELS.end()
            ));
        }
        let mods = carried
            .iter()
            .map(|c| self.find(c))
            .collect::<Result<Vec<_>, _>>()?;
        for (i, (m, _)) in mods.iter().enumerate() {
            if let Some((other, _)) = mods[..i].iter().find(|(o, _)| m.shares_family(&o.family)) {
                return Err(format!("{} and {} share a modifier family", m.id, other.id));
            }
        }

        // A magic item's one name line is its base type between its affixes.
        let affix = |side| {
            mods.iter()
                .find(|(m, _)| m.kind == side)
                .map(|(_, t)| &t.name)
        };
        let names = match &rarity {
            Rarity::Normal => self.base.to_string(),
            Rarity::Magic => {
                let prefix = affix(Kind::Prefix).map_or(String::new(), |n| format!("{n} "));
                let suffix = affix(Kind::Suffix).map_or(String::new(), |n| format!(" {n}"));
                format!("{prefix}{}{suffix}", self.base)
            }
            Rarity::Rare => format!("{BASE_NAME}\n{}", self.base),
            other => return Err(format!("a {} item cannot be planned", rarity_name(other))),
        };
        let mut text = base_text(&self.data.class, &rarity, &names, level, &self.implicits);
        if !mods.is_empty() {
            text.push_str("--------\n");
        }
        for (m, tier) in &mods {
            text.push_str(&modifier_text(m, tier, false)?);
        }

        let item =
            ch_item::parse(&text).map_err(|e| format!("the item's text does not parse: {e}"))?;
        self.check(&item, &rarity, &mods)?;
        Ok(item)
    }

    /// Whether `item` is what was asked for, and an item that can exist.
    fn check(
        &self,
        item: &Item,
        rarity: &Rarity,
        mods: &[(&DataMod, &Tier)],
    ) -> Result<(), String> {
        let differs = |what: &str| Err(format!("the item's text did not give back {what}"));
        if !item.report.unparsed.is_empty() || !item.report.partial.is_empty() {
            return differs("every line");
        }
        if item.class.as_str() != self.data.class
            || item.rarity != *rarity
            || item.base_type.as_deref() != Some(self.base)
            || item.item_level.as_ref().map(|l| l.value) != Some(self.item_level)
        {
            return differs("its class, rarity, base type and item level");
        }
        if ch_data::variant_of(item).map(|(_, v)| v) != Ok(self.variant) {
            return differs("its variant");
        }
        if implicit_texts(item) != self.implicits {
            return differs("its implicit modifiers");
        }
        let join = ch_data::join(item);
        let same = join.mods.len() == mods.len()
            && join.mods.iter().zip(mods).all(|(j, (m, tier))| {
                j.matched()
                    .is_some_and(|f| f.mod_id == m.id && f.tier == tier.tier)
            });
        if !same || item.modifiers.len() != self.implicits.len() + mods.len() {
            return differs("exactly the modifiers it carries");
        }
        let limits = item_affix_limits(item, rarity)
            .ok_or_else(|| format!("no modifier limits for a {} item", rarity_name(rarity)))?;
        for side in [Kind::Prefix, Kind::Suffix] {
            let on_side = mods.iter().filter(|(m, _)| m.kind == side).count();
            if on_side > limits.on(side) {
                return Err(format!(
                    "a {} {} holds {} {}es, not {on_side}",
                    rarity_name(rarity),
                    self.base,
                    limits.on(side),
                    side_word(side)
                ));
            }
        }
        Ok(())
    }
}

/// Item text up to its explicit modifiers: the class, the rarity, `names`
/// (the name lines), the item level and the implicit modifiers, each with
/// its lines.
pub(crate) fn base_text(
    class: &str,
    rarity: &Rarity,
    names: &str,
    item_level: u32,
    implicits: &[Vec<String>],
) -> String {
    let mut text = format!(
        "Item Class: {class}\nRarity: {}\n{names}\n--------\nItem Level: {item_level}\n",
        rarity_name(rarity)
    );
    if !implicits.is_empty() {
        text.push_str("--------\n");
    }
    for lines in implicits {
        text.push_str("{ Implicit Modifier }\n");
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

/// An explicit modifier's header and lines, each value at the low end of
/// the tier's range.
pub(crate) fn modifier_text(m: &DataMod, tier: &Tier, fractured: bool) -> Result<String, String> {
    let side = match m.kind {
        Kind::Prefix => "Prefix",
        Kind::Suffix => "Suffix",
    };
    let (word, marker) = if fractured {
        ("Fractured ", " (fractured)")
    } else {
        ("", "")
    };
    let mut text = format!(
        "{{ {word}{side} Modifier \"{}\" (Tier: {}) }}\n",
        tier.name, tier.tier
    );
    let lines = filled_lines(&m.lines, &tier.values)
        .ok_or_else(|| format!("{} tier {}: fewer values than `#`", m.id, tier.tier))?;
    for line in lines {
        text.push_str(&line);
        text.push_str(marker);
        text.push('\n');
    }
    Ok(text)
}

/// The lines of each implicit modifier of `item`, as shown.
pub(crate) fn implicit_texts(item: &Item) -> Vec<Vec<String>> {
    item.modifiers
        .iter()
        .filter(|m| m.kind == ModKind::Implicit && !m.lines.is_empty())
        .map(|m| m.lines.iter().map(|l| l.text.clone()).collect())
        .collect()
}

/// `lines` with each `#` replaced by the low end of its range, in order
/// across the lines; `None` with fewer values than `#`.
fn filled_lines(lines: &[String], values: &[[f64; 2]]) -> Option<Vec<String>> {
    let mut values = values.iter().map(|v| low_high(*v).0);
    lines
        .iter()
        .map(|line| {
            let mut out = String::new();
            for (i, part) in line.split('#').enumerate() {
                if i > 0 {
                    out.push_str(&values.next()?.to_string());
                }
                out.push_str(part);
            }
            Some(out)
        })
        .collect()
}

impl Engine {
    /// Which kinds of start, Magic and Rare, a search for a base to finish
    /// this craft should ask for. For each kind and each of `picks`, the base
    /// (`base`'s class, base type, item level and implicits, nothing else of
    /// it) is built with that one pick and `targets` planned on it with the
    /// craft's blocked list and switches; the kind counts only when every one
    /// has a route. A kind whose side has no room for a pick (a magic Gloam
    /// Ring holds no prefix) has no such start and does not count. For Magic
    /// every start is looked at, so that the answer names each pick that is
    /// only a weak magic start ([`StartRoutes`]).
    ///
    /// `Err` with the reason when the question cannot be asked: no picks, a
    /// pick the base cannot have, or a base or targets [`Engine::plan`]
    /// refuses. It plans up to two plans per pick, so ask when the
    /// craft or the picks change, not on every view.
    pub fn start_kinds(
        &self,
        base: &Item,
        targets: &[Target],
        blocked: &[String],
        switches: Switches,
        picks: &[CarriedMod],
    ) -> Result<StartRoutes, String> {
        if picks.is_empty() {
            return Err("no modifier was picked".to_string());
        }
        let (data, variant) = ch_data::variant_of(base)
            .map_err(|why| format!("the item's base is unknown: {why:?}"))?;
        let shape = Shape {
            data,
            base: base
                .base_type
                .as_deref()
                .ok_or("the item text gives no base type")?,
            variant,
            item_level: base
                .item_level
                .as_ref()
                .map(|l| l.value)
                .ok_or("the item text gives no item level")?,
            implicits: implicit_texts(base),
        };
        let white = shape.build(Rarity::Normal, &[])?;
        self.context(&white, targets, blocked, switches)
            .map_err(|why| why.to_string())?;
        let sides = picks
            .iter()
            .map(|p| shape.find(p).map(|(m, _)| m.kind))
            .collect::<Result<Vec<_>, _>>()?;

        // The plan of the base with one pick; `None` when it has no room.
        let start = |rarity: Rarity, pick: &CarriedMod, side: Kind| {
            let limits = item_affix_limits(&white, &rarity);
            if limits.is_none_or(|l| l.on(side) == 0) {
                return Ok(None);
            }
            let start = shape.build(rarity, std::slice::from_ref(pick))?;
            self.plan_with(&start, targets, blocked, switches)
                .map(Some)
                .map_err(|why| why.to_string())
        };
        let mut weak_magic = Vec::new();
        let mut magic_otherwise = false;
        for (pick, side) in picks.iter().zip(&sides) {
            let plan = start(Rarity::Magic, pick, *side)?;
            if plan.as_ref().is_some_and(|p| !p.routes.is_empty()) {
                continue;
            }
            // Checked last on a planned route, so that rejection alone kept
            // its blueprint from being one.
            let weak = plan.iter().flat_map(|p| &p.rejected).find_map(|r| {
                let Rejection::WeakMagicStart { tier, top, .. } = &r.reason else {
                    return None;
                };
                Some(WeakMagicPick {
                    mod_id: pick.mod_id.clone(),
                    tier: *tier,
                    top: top.clone(),
                })
            });
            match weak {
                Some(weak) => weak_magic.push(weak),
                None => magic_otherwise = true,
            }
        }
        let magic = weak_magic.is_empty() && !magic_otherwise;
        let mut rare = true;
        for (pick, side) in picks.iter().zip(&sides) {
            if start(Rarity::Rare, pick, *side)?.is_none_or(|p| p.routes.is_empty()) {
                rare = false;
                break;
            }
        }
        Ok(StartRoutes {
            kinds: match (magic, rare) {
                (true, true) => StartKinds::Both,
                (true, false) => StartKinds::Magic,
                (false, true) => StartKinds::Rare,
                (false, false) => StartKinds::NoneFound,
            },
            weak_magic,
            magic_otherwise,
        })
    }
}
