//! The modifiers only an essence adds (1.0.2): a Perfect essence's own
//! modifier, and the few special-essence modifiers no class pool holds. The
//! class files list them only as essence entries with no match, so a craft
//! could not aim at one. Loading a class derives one class modifier per such
//! entry, in the [`Section::Essence`] section, and points the entry's match
//! at it, in the loaded copy only; the files are unchanged.
//!
//! The rule is ours, read from the shipped data. An entry is essence-only
//! when all of these hold:
//!
//! - it removes a modifier before adding its own (`removes`) and is not an
//!   alloy;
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
//! essence's: the affix name an item's header shows for it is not
//! established, so the join decides by values.

use crate::model::{ClassData, DataMod, EssenceMatch, Kind, Section, Tier};

/// Essences whose modifier is never an essence-only target.
const EXCLUDED: [&str; 2] = ["Essence of the Abyss", "Essence of the Breach"];

/// The id of the essence-only modifier `name` adds on `kind`'s side:
/// `essence-<side>-<the essence's catalogue id>`
/// (`essence-prefix-perfect-essence-of-ice`). The catalogue id is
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
    /// Derives the class's essence-only modifiers (the module's rule) and
    /// points each entry's match at its modifier. Run once, on load, after
    /// the weight overrides.
    pub fn add_essence_only(&mut self) {
        let mut added = Vec::new();
        for (i, e) in self.essences.iter().enumerate() {
            let only = e.removes == Some(true)
                && e.alloy != Some(true)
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
            };
            let m = DataMod {
                id: essence_only_id(&e.name, e.kind),
                section: Section::Essence,
                kind: e.kind,
                family: e.family.clone(),
                lines: e.lines.clone(),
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
