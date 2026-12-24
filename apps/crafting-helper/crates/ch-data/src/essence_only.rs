//! The modifiers only an essence or an alloy adds: a Perfect essence's own
//! modifier, the few special-essence modifiers no class pool holds (1.0.2),
//! and the alloys' own (since 2026-12-24). The class files list them only as
//! essence entries with no match (an alloy is one, with `alloy` set), so a
//! craft could not aim at one. Loading a class derives one class modifier per
//! such entry, in the [`Section::Essence`] section, and points the entry's
//! match at it, in the loaded copy only; the files are unchanged.
//!
//! The rule is ours, read from the shipped data. An entry is essence-only
//! ("alloy-only" for an alloy: the same section and the same rule) when all
//! of these hold:
//!
//! - it removes a modifier before adding its own (`removes`);
//! - it is not Essence of the Abyss (its mark is no modifier a craft aims
//!   at) or Essence of the Breach (its modifier arrives fractured);
//! - it matches no class modifier on any variant it lists;
//! - it has at least one value;
//! - it is the class's only entry of its name and side (Perfect Essence of
//!   the Infinite has three outcomes on Amulets);
//! - no class modifier on its side has exactly its lines, so an item line of
//!   it can be told from a pool modifier's.
//!
//! The derived modifier has the entry's side, family and lines, and one
//! tier, tier 1, on each variant the entry lists, with the entry's level and
//! values and no weight, so it is in no pool. The tier's name is the
//! essence's or alloy's: the affix name an item's header shows for it is not
//! established, so the join decides by values.
//!
//! Counted on the shipped data, 2026-12-24: 93 essence modifiers in 20
//! classes and 122 alloy modifiers in the 27 classes other than Jewels, no
//! two of a class sharing a side and lines. Five alloy entries stay out: four
//! have a pool modifier's lines (Mystic and Prismatic Alloy on Staves and
//! Wands), and The Runefather's Alloy on Talismans has no value.

use crate::model::{ClassData, DataMod, Essence, EssenceMatch, Kind, Section, Tier};

/// Essences whose modifier is never an essence-only target.
const EXCLUDED: [&str; 2] = ["Essence of the Abyss", "Essence of the Breach"];

/// The id of the essence- or alloy-only modifier `name` adds on `kind`'s
/// side: `essence-<side>-<the essence's or alloy's catalogue id>`
/// (`essence-prefix-perfect-essence-of-ice`,
/// `essence-suffix-swift-alloy`). The catalogue id is
/// `ch_blueprint::catalogue::id_from_name`'s rule, written again here
/// because `ch-blueprint` depends on this crate; `ch-engine`'s
/// `essence_target` tests hold the two equal.
pub fn essence_only_id(name: &str, kind: Kind) -> String {
    let side = match kind {
        Kind::Prefix => "prefix",
        Kind::Suffix => "suffix",
    };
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
    format!("essence-{side}-{id}")
}

impl ClassData {
    /// The entry of the essence or alloy (its `alloy` set) that alone adds
    /// the `essence`-section modifier `mod_id`; `None` for any other modifier.
    pub fn only_source(&self, mod_id: &str) -> Option<&Essence> {
        self.find_mod(mod_id).filter(|m| m.section == Section::Essence)?;
        self.essences.iter().find(|e| {
            e.matches.values().flatten().any(|x| x.mod_id == mod_id)
        })
    }

    /// Derives the class's essence- and alloy-only modifiers (the module's
    /// rule) and points each entry's match at its modifier. Run once, on
    /// load, after the weight overrides.
    pub fn add_essence_only(&mut self) {
        let mut added = Vec::new();
        for (i, e) in self.essences.iter().enumerate() {
            let only = e.removes == Some(true)
                && !EXCLUDED.contains(&e.name.as_str())
                && e.matches.values().all(Option::is_none)
                && !e.values.is_empty()
                && self
                    .essences
                    .iter()
                    .filter(|o| o.name == e.name && o.kind == e.kind)
                    .count()
                    == 1
                && !self
                    .mods
                    .iter()
                    .any(|m| m.kind == e.kind && m.lines == e.lines);
            if !only {
                continue;
            }
            let tier = Tier {
                tier: 1,
                name: e.name.clone(),
                ilvl: e.ilvl,
                weight: None,
                values: e.values.clone(),
                weight_source: None,
                since_1_0: false,
            };
            let m = DataMod {
                id: essence_only_id(&e.name, e.kind),
                section: Section::Essence,
                kind: e.kind,
                family: e.family.clone(),
                lines: e.lines.clone(),
                tags: Vec::new(),
                tiers: e
                    .variants
                    .iter()
                    .map(|v| (v.clone(), vec![tier.clone()]))
                    .collect(),
            };
            added.push((i, m));
        }
        for (i, m) in added {
            let entry = &mut self.essences[i];
            for variant in entry.variants.clone() {
                entry.matches.insert(
                    variant,
                    Some(EssenceMatch {
                        mod_id: m.id.clone(),
                        tier: 1,
                    }),
                );
            }
            self.mods.push(m);
        }
    }
}
