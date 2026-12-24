//! A swap currency on the item as it stands (docs/models/crafting-slots-spec.md,
//! "Swap currency and modifier conflicts"): a Perfect or corrupted essence,
//! an alloy or a liquid emotion removes a random modifier and adds a known
//! one. Whether it can be used, and what its removal takes when the item
//! already holds a modifier sharing a family with the one it adds (a
//! conflict), which `ch-blueprint`'s conflict value decides: `refused` as
//! shipped, `forced` only through values a test hands the engine.
//!
//! Both orders read this: a listed step's alternative and a state-ordered
//! one go through the same alternative check, and the state-ordered essence
//! swap's removal, odds and hit ask [`forced_removal`].

use ch_blueprint::catalogue::{conflict_value, Conflict, ConflictValue};
use ch_data::{same_lines, Kind, Section};
use ch_item::Item;
use serde::Serialize;

use crate::catalogue::data_entries;
use crate::context::{side_word, Ctx, ModInfo, State, Target};
use crate::engine::Engine;

/// The label of the one-crafted refusal, in the words a route shows.
const CRAFTED_SECOND: &str =
    "crafted-second-refused: simulator (Craft of Exile 2), not measured in game";
/// The label of the full-side removal, in the words a route shows.
const FULL_SIDE: &str =
    "essence-full-side-removal: simulator (Craft of Exile 2), not measured in game";

/// What `currency` adds on the item's variant: the families of its
/// modifier and its side (`None` when its entries name both sides). With
/// `t`, the modifier is target `t`'s.
fn added(ctx: &Ctx, currency: &str, t: Option<usize>) -> (Vec<String>, Option<Kind>) {
    if let Some(t) = t {
        let target = &ctx.targets[t];
        return (target.family.clone(), Some(target.side));
    }
    let entries: Vec<_> = data_entries(ctx.data, currency)
        .into_iter()
        .filter(|e| e.essence.variants.iter().any(|v| v == ctx.variant))
        .collect();
    let mut families: Vec<String> = Vec::new();
    for e in &entries {
        for f in &e.essence.family {
            if !families.contains(f) {
                families.push(f.clone());
            }
        }
    }
    let side = entries.first().map(|e| e.essence.kind);
    let side = side.filter(|s| entries.iter().all(|e| e.essence.kind == *s));
    (families, side)
}

/// The positions in `st.mods` of the modifiers sharing a family with what
/// `currency` adds (`family-excludes`): any tier, a target's own lower tier
/// included. A modifier whose family is not read (it did not join, or is
/// unrevealed) shares none.
fn conflicts(ctx: &Ctx, st: &State, currency: &str, t: Option<usize>) -> Vec<usize> {
    let (families, _) = added(ctx, currency, t);
    st.mods
        .iter()
        .enumerate()
        .filter(|(_, m)| m.family.iter().any(|f| families.contains(f)))
        .map(|(i, _)| i)
        .collect()
}

/// The modifier as a route names it.
fn named(m: &ModInfo) -> String {
    if !m.texts.is_empty() {
        return m.shown();
    }
    match &m.mod_id {
        Some(id) => id.clone(),
        None => format!("the {} an earlier step placed", side_word(m.side)),
    }
}

/// Whether `m` is a crafted modifier (`one-crafted-one-desecrated`): marked
/// crafted by the item text, or with lines that an essence, alloy or liquid
/// emotion of the class adds and no natural or desecrated modifier of the
/// class has. The header word `Crafted` is measured on one suffix
/// (2026-12-22); the lines are still read for a copy without it, as
/// `fracture::permanent_crafted` does. A crafted modifier whose lines a
/// natural modifier also has (Essence of Hysteria's on a ring) can be told
/// apart by the mark alone.
fn is_crafted(ctx: &Ctx, m: &ModInfo) -> bool {
    if m.crafted {
        return true;
    }
    if m.templates.is_empty() || m.unrevealed {
        return false;
    }
    let data = ctx.data;
    // An essence-only modifier (1.0.2) is a class modifier only an essence
    // adds: its lines still mark it crafted.
    !data
        .mods
        .iter()
        .any(|d| d.section != Section::Essence && same_lines(&d.lines, &m.templates))
        && data
            .essences
            .iter()
            .chain(data.liquid.iter())
            .any(|e| same_lines(&e.lines, &m.templates))
}

/// The conflict value `ctx` reads for `currency`; `None` for a currency
/// that is not a swap.
fn value(ctx: &Ctx, currency: &str) -> Option<&'static ConflictValue> {
    conflict_value(ctx.conflicts, currency)
}

/// Why swap currency `currency` (adding target `t`, when the step is bound
/// to one) cannot be used on the item, with its Crystallisation omen's side
/// when one is active; `None` when it can, and for a currency that is not a
/// swap.
pub(crate) fn swap_unfit(
    ctx: &Ctx,
    st: &State,
    currency: &str,
    t: Option<usize>,
    omen_side: Option<Kind>,
) -> Option<String> {
    let value = value(ctx, currency)?;
    let label = format!("{}: {}", value.fact, value.label);
    // One crafted modifier per item: a second crafted currency is refused,
    // not a replacement of the first.
    if let Some(m) = st.mods.iter().find(|m| is_crafted(ctx, m)) {
        return Some(format!(
            "`{currency}` adds a crafted modifier, and the item already holds one, `{}`: a second \
             crafted currency is refused ({CRAFTED_SECOND})",
            named(m)
        ));
    }
    let (_, side) = added(ctx, currency, t);
    let found = conflicts(ctx, st, currency, t);
    if let Some(&i) = found.iter().find(|&&i| st.mods[i].fractured) {
        return Some(format!(
            "`{currency}` adds a modifier of the family of `{}`, which is fractured: never usable \
             on this item ({label})",
            named(&st.mods[i])
        ));
    }
    if let Some(&first) = found.first() {
        let m = &st.mods[first];
        return match value.value {
            Conflict::Refused => Some(format!(
                "`{currency}` is refused while `{}` shares its modifier's family: remove `{}` \
                 first ({label})",
                named(m),
                named(m)
            )),
            Conflict::Forced if found.len() > 1 => Some(format!(
                "`{currency}`: {} modifiers share its modifier's family, and a forced removal \
                 takes one ({label})",
                found.len()
            )),
            Conflict::Forced if omen_side.is_some_and(|s| s != m.side) => Some(format!(
                "`{currency}` is refused: `{}` shares its modifier's family on the side its \
                 Crystallisation omen excludes ({label})",
                named(m)
            )),
            Conflict::Forced => {
                let no_room = side.is_some_and(|s| st.free(s) == 0 && m.side != s);
                no_room.then(|| {
                    format!(
                        "`{currency}`: no room for its modifier once its forced removal takes \
                         `{}` from the other side ({label})",
                        named(m)
                    )
                })
            }
        };
    }
    // No conflict and no Crystallisation omen: with the added modifier's
    // side full the removal comes from that side, and with every modifier
    // there fractured the currency is refused. Nothing a listed step does
    // first can change that: a full side takes no add, and nothing removes
    // a fractured modifier.
    let full = side.filter(|&s| omen_side.is_none() && st.free(s) == 0 && st.count(s) > 0);
    if let Some(s) = full {
        if st.mods.iter().filter(|m| m.side == s).all(|m| m.fractured) {
            return Some(format!(
                "`{currency}`: its modifier's {} side is full and every modifier there is \
                 fractured, so its removal has nothing to take ({FULL_SIDE})",
                side_word(s)
            ));
        }
    }
    None
}

/// The position in `st.mods` of the modifier the removal of swap currency
/// `currency` (adding target `t`) takes for certain: the one conflicting
/// modifier, when the conflict value is `forced`. `None` otherwise.
pub(crate) fn forced_removal(ctx: &Ctx, st: &State, currency: &str, t: Option<usize>) -> Option<usize> {
    if value(ctx, currency)?.value != Conflict::Forced {
        return None;
    }
    match conflicts(ctx, st, currency, t).as_slice() {
        [only] if !st.mods[*only].fractured => Some(*only),
        _ => None,
    }
}

/// The basis words of a forced removal's certain odds.
pub(crate) fn forced_basis(ctx: &Ctx, st: &State, currency: &str, i: usize) -> String {
    let label = value(ctx, currency).map_or_else(String::new, |v| format!("{}: {}", v.fact, v.label));
    format!(
        "its removal takes `{}`, which shares its modifier's family (conflict value forced; {label})",
        named(&st.mods[i])
    )
}

/// Why a swap currency is refused on the item as it stands because of a
/// modifier sharing a family with the one it adds
/// ([`Engine::swap_refusal`]): the words a route shows are the app's, from
/// these.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SwapRefusal {
    /// The swap currency's catalogue id.
    pub currency: String,
    /// The modifier on the item that shares the family, as a route names
    /// it (its lines as the item shows them).
    pub modifier: String,
    /// That modifier is fractured: nothing removes it, so the currency is
    /// never usable on this item.
    pub fractured: bool,
    /// The fact the refusal rests on (`swap-family-refused`).
    pub fact: String,
    /// Its label (`simulator (Craft of Exile 2), not measured in game`).
    pub label: String,
}

impl Engine {
    /// Whether swap currency `currency` is refused on `item` with
    /// `targets` because the item holds a modifier of the family it adds
    /// (docs/models/crafting-slots-spec.md, "Swap currency and modifier
    /// conflicts"): with the conflict value `refused`, or with that modifier
    /// fractured whatever the value. `None` when it is not, when `currency`
    /// is not a swap currency, and for an item [`Engine::plan`] refuses. The
    /// same reading as the alternative check that keeps the swap off a
    /// route.
    pub fn swap_refusal(
        &self,
        item: &Item,
        targets: &[Target],
        currency: &str,
    ) -> Option<SwapRefusal> {
        let ctx = Ctx::new(item, targets, &[], self.conflicts()).ok()?;
        let st = State::new(item, &ctx.targets);
        let value = value(&ctx, currency)?;
        let found = conflicts(&ctx, &st, currency, None);
        let refusal = |i: usize, fractured: bool| SwapRefusal {
            currency: currency.to_string(),
            modifier: st.mods[i].texts.join(" / "),
            fractured,
            fact: value.fact.to_string(),
            label: value.label.to_string(),
        };
        if let Some(&i) = found.iter().find(|&&i| st.mods[i].fractured) {
            return Some(refusal(i, true));
        }
        match (value.value, found.first()) {
            (Conflict::Refused, Some(&i)) => Some(refusal(i, false)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use ch_blueprint::catalogue::SWAP_CONFLICTS;

    use super::*;

    /// A swap currency that adds a suffix on a ring.
    const HYSTERIA: &str = "essence-of-hysteria";
    /// A rare ring with a free suffix and no crafted modifier.
    const RING: &str = include_str!("../tests/items/slots/rare-one-target.txt");
    /// The same ring with a natural Mana Regeneration Rate suffix, whose
    /// lines are also Essence of Hysteria's on rings.
    const RING_REGEN: &str = include_str!("../tests/items/conflicts/ring-regen-t4.txt");
    const ACCURACY: &str =
        "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating";

    /// Why Essence of Hysteria is unfit for the ring in `text`, and the
    /// crafted mark the item text gave each modifier.
    fn unfit(text: &str) -> (Option<String>, Vec<bool>) {
        let item = ch_item::parse(&text.replace("\r\n", "\n")).expect("item text");
        let targets = [Target::new("prefix-to-maximum-mana", Some(5))];
        let ctx = Ctx::new(&item, &targets, &[], SWAP_CONFLICTS).expect("a ring the engine reads");
        let st = State::new(&item, &ctx.targets);
        let marks = st.mods.iter().map(|m| m.crafted).collect();
        (swap_unfit(&ctx, &st, HYSTERIA, None, None), marks)
    }

    #[test]
    fn crafted_modifier_without_its_mark_is_read_from_its_lines() {
        // Perfect Essence of the Mind's modifier where the accuracy was,
        // under a header that does not say crafted: its lines are no
        // natural modifier's on rings, so it is the item's crafted one.
        let text = RING.replace("\r\n", "\n");
        assert!(text.contains(ACCURACY), "the fixture changed");
        let text = text.replace(ACCURACY, "{ Prefix Modifier }\n12% increased maximum Mana");
        let (why, marks) = unfit(&text);
        assert!(marks.iter().all(|&m| !m), "the item text marks it crafted: {marks:?}");
        let why = why.expect("a second crafted currency is refused");
        assert!(why.contains("a second crafted currency is refused"), "{why}");
        assert!(why.contains("12% increased maximum Mana"), "{why}");
        assert!(why.contains(CRAFTED_SECOND), "{why}");
    }

    #[test]
    fn natural_modifier_with_a_crafted_currencys_lines_is_not_crafted() {
        // Controls: the ring with nothing crafted takes the swap; with a
        // natural regeneration suffix, the lines Essence of Hysteria adds on
        // rings, the refusal is the family's, not the crafted modifier's.
        assert_eq!(unfit(RING).0, None);
        let why = unfit(RING_REGEN).0.expect("the family conflict refuses it");
        assert!(!why.contains("crafted"), "{why}");
        assert!(why.contains("shares its modifier's family"), "{why}");
    }
}
