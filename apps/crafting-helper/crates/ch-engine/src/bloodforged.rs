//! A Bloodforged modifier as a craft's target
//! (docs/models/crafting-slots-spec.md, "A Bloodforged target"): when one can
//! be chosen ([`bloodforged_choices`], and the check `Ctx::new` refuses a
//! target by), which Bloodvial gives it, when nothing but a suffix to mark is
//! left for it ([`ready`]), and what is known of the forge that makes it: how
//! many Bloodforged modifiers it may give, and no chance.
//!
//! The steps are other modules': `last_resort` marks for it and says which
//! mark on the item it is left to, `state_order` adds a suffix to mark where
//! the item has none, and `marks` forges.
//!
//! On an amulet two Bloodvials name the class. Which modifier each gives is
//! [`AMULET_VIALS`], our own table, and every reason that rests on it names
//! [`VIAL_SPLIT`].

use std::cmp::Reverse;

use ch_blueprint::catalogue::{self, Entry, MarkKind, MARK_CURRENCIES};
use ch_data::{BloodforgedMod, ClassData, Kind};
use ch_item::Item;
use serde::Serialize;

use crate::context::{side_word, Ctx, ModInfo, Role, State, Target};
use crate::last_resort;
use crate::marks;

/// The lowest item level a Bloodvial works at, and the modifier level of
/// every Bloodforged modifier (`bloodforged-pool`, documented).
const LOWEST_LEVEL: u32 = 65;

/// The fact the amulets' split rests on, with its label.
pub(crate) const VIAL_SPLIT: &str =
    "bloodforged-vial-split: simulator (Craft of Exile 2), not measured in game";

/// The rule that keeps two modifiers of one family off one item, with its
/// label.
const FAMILY: &str = "family-excludes: simulator (Craft of Exile 2), not measured in game";

const RITHVA: &str = "bloodvial-of-rithva";
const SEVIRA: &str = "bloodvial-of-sevira";

/// Which Bloodvials give each of the amulets' Bloodforged modifiers, in
/// catalogue order ([`VIAL_SPLIT`]). Never in `data/classes/`, which the
/// extractor rewrites from poe2db: its faction tags say another thing on
/// three of these rows. A row the table lacks is given by no vial, so a data
/// refresh that brings one closes the target instead of guessing
/// (`the_split_names_every_bloodforged_modifier_of_the_amulets`).
const AMULET_VIALS: [(&str, &[&str]); 9] = [
    ("bloodforged-suffix-warcries-inflict-blind", &[RITHVA]),
    ("bloodforged-suffix-to-level-of-all-warcry-skill-gems", &[RITHVA]),
    (
        "bloodforged-suffix-opening-blows-leech-of-physical-attack-damage-as-life",
        &[SEVIRA],
    ),
    ("bloodforged-suffix-gain-darkness-on-hit-with-chaos-skills", &[SEVIRA]),
    ("bloodforged-suffix-grants-skill-unleash", &[RITHVA, SEVIRA]),
    ("bloodforged-suffix-grants-skill-impurity", &[RITHVA, SEVIRA]),
    ("bloodforged-suffix-grants-skill-spellslinger", &[RITHVA, SEVIRA]),
    ("bloodforged-suffix-grants-skill-sigil-of-power", &[RITHVA, SEVIRA]),
    (
        "bloodforged-suffix-skills-which-can-be-boosted-by-elemental-ground-surfaces-can",
        &[RITHVA, SEVIRA],
    ),
];

/// poe2db's faction tag for each of the two vials: only which of two vials
/// that both give a target is taken first.
const FACTION: [(&str, &str); 2] = [
    (RITHVA, "conquerors_maraketh_mod"),
    (SEVIRA, "conquerors_vampire_mod"),
];

/// One Bloodforged modifier of the item's class and variant, for the target
/// picker ([`bloodforged_choices`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BloodforgedChoice {
    pub mod_id: String,
    pub lines: Vec<String>,
    /// Why it cannot be a target of this craft, in words; `None` when it can,
    /// and when the item holds it already.
    pub why_not: Option<String>,
}

/// Every Bloodforged modifier the item's class and variant list, in the
/// data's order, each with why it cannot be chosen beside `targets`: the
/// item level, another Bloodforged target, a target of its family, or
/// another fractured modifier on the item, beside which nothing can be
/// marked. Empty where the class or the base is not known, or takes no
/// Bloodvial.
pub fn bloodforged_choices(item: &Item, targets: &[Target]) -> Vec<BloodforgedChoice> {
    let Ok((data, variant)) = ch_data::variant_of(item) else {
        return Vec::new();
    };
    let level = item.item_level.as_ref().map(|l| l.value);
    let others: Vec<Other> = targets.iter().filter_map(|t| other_of(data, &t.mod_id)).collect();
    let joined = ch_data::join(item);
    let fractured: Vec<_> = joined.mods.iter().filter(|m| m.fractured).collect();
    data.bloodforged_on(variant)
        .map(|m| {
            let held = fractured.iter().any(|f| f.bloodforged().is_some_and(|b| b.mod_id == m.id));
            let beside: Vec<Other> =
                others.iter().filter(|o| o.mod_id != m.id).copied().collect();
            let why_not = if held {
                None
            } else {
                problem(m, level, &beside).or_else(|| {
                    fractured.first().map(|f| {
                        let shown = item.modifiers[f.index]
                            .lines
                            .iter()
                            .map(|l| l.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" / ");
                        format!(
                            "`{shown}` on the item is fractured, and nothing beside a fractured \
                             modifier can be marked (bench-mark-limits)"
                        )
                    })
                })
            };
            BloodforgedChoice {
                mod_id: m.id.clone(),
                lines: m.lines.clone(),
                why_not,
            }
        })
        .collect()
}

/// Whether one of `targets` is a Bloodforged modifier of the item's class:
/// only with the craft's last resort on ([`crate::Switches::last_resort`])
/// is there a route to one, so choosing it is what turns that on.
pub fn needs_last_resort(item: &Item, targets: &[Target]) -> bool {
    ch_data::variant_of(item)
        .is_ok_and(|(data, _)| targets.iter().any(|t| data.find_bloodforged(&t.mod_id).is_some()))
}

/// Another target of the craft, as [`problem`] reads it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Other<'a> {
    pub mod_id: &'a str,
    pub lines: &'a [String],
    pub family: &'a [String],
    pub bloodforged: bool,
}

fn other_of<'a>(data: &'a ClassData, id: &str) -> Option<Other<'a>> {
    let of = |mod_id, lines, family, bloodforged| Other {
        mod_id,
        lines,
        family,
        bloodforged,
    };
    match data.find_mod(id) {
        Some(m) => Some(of(&m.id, &m.lines, &m.family, false)),
        None => data.find_bloodforged(id).map(|m| of(&m.id, &m.lines, &m.family, true)),
    }
}

/// Why `m` cannot be a target on an item of `level` beside the craft's
/// `others`, or `None` (the spec's "When it can be chosen"). That the class
/// and the variant list it is the caller's to know.
pub(crate) fn problem(m: &BloodforgedMod, level: Option<u32>, others: &[Other]) -> Option<String> {
    let lowest = m.ilvl.max(LOWEST_LEVEL);
    let named = |o: &Other| format!("`{}` (`{}`)", o.lines.join(" / "), o.mod_id);
    match level {
        None => return Some(format!("a Bloodvial needs item level {lowest} or higher, and the item level is not known")),
        Some(level) if level < lowest => {
            return Some(format!("a Bloodvial needs item level {lowest} or higher, and the item is level {level}"))
        }
        Some(_) => {}
    }
    if let Some(other) = others.iter().find(|o| o.bloodforged) {
        return Some(format!(
            "an item holds one Bloodmark, and the target {} is made of it (bench-mark-limits)",
            named(other)
        ));
    }
    let other = others.iter().find(|o| m.family.iter().any(|f| o.family.contains(f)))?;
    Some(format!(
        "it shares a modifier family with the target {}, and one item never holds both ({FAMILY})",
        named(other)
    ))
}

/// The missing Bloodforged target; a craft has one at most.
pub(crate) fn missing(ctx: &Ctx, st: &State) -> Option<usize> {
    st.missing(ctx.targets.len())
        .into_iter()
        .find(|&t| ctx.targets[t].is_bloodforged())
}

/// The missing targets something other than a Bloodmark can place, in target
/// order.
pub(crate) fn missing_ordinary(ctx: &Ctx, st: &State) -> Vec<usize> {
    let mut missing = st.missing(ctx.targets.len());
    missing.retain(|&t| !ctx.targets[t].is_bloodforged());
    missing
}

/// The Bloodvials that name the class, in catalogue order.
fn class_vials(ctx: &Ctx) -> Vec<&'static Entry> {
    MARK_CURRENCIES
        .iter()
        .filter_map(|id| catalogue::entry(id))
        .filter(|e| e.mark.is_some_and(|m| m.leaves == MarkKind::Bloodmark))
        .filter(|e| e.fits_class(ctx.data.class.as_str()))
        .collect()
}

/// Whether the class takes more than one Bloodvial, so that a vial is picked
/// by [`VIAL_SPLIT`].
fn split(ctx: &Ctx) -> bool {
    class_vials(ctx).len() > 1
}

/// The vials of the class that give the Bloodforged modifier `id`, the one to
/// take first: the class's one vial; on an amulet those of the split, the
/// one the modifier's faction tag points to first, in catalogue order when
/// both tags are on it.
fn vials_of(ctx: &Ctx, id: &str) -> Vec<&'static Entry> {
    let mut vials = class_vials(ctx);
    if vials.len() < 2 {
        return vials;
    }
    let row = AMULET_VIALS.iter().find(|(m, _)| *m == id).map_or(&[][..], |(_, vials)| vials);
    vials.retain(|v| row.contains(&v.id));
    let tags = ctx.data.find_bloodforged(id).map_or(&[][..], |m| &m.tags);
    let tagged = |v: &Entry| {
        FACTION.iter().any(|(vial, tag)| *vial == v.id && tags.iter().any(|t| t == tag))
    };
    vials.sort_by_key(|v| Reverse(tagged(v)));
    vials
}

/// Whether a Bloodmark the currency `vial` left may become the Bloodforged
/// modifier `id`.
pub(crate) fn gives(ctx: &Ctx, vial: Option<&str>, id: &str) -> bool {
    vial.is_some_and(|vial| vials_of(ctx, id).iter().any(|v| v.id == vial))
}

/// Why the forge cannot give the Bloodforged target `t` on this item for its
/// family (the spec's "A modifier of its family"), or `None`. With `marking`,
/// one suffix of the family that can be marked is not in the way: the mark
/// takes it off the item. Another target of the family is refused before any
/// craft ([`problem`]).
fn family_problem(ctx: &Ctx, st: &State, t: usize, marking: bool) -> Option<String> {
    let held = of_its_family(ctx, st, t);
    let clears = |at: usize| last_resort::markable(ctx, st, Kind::Suffix).contains(&at);
    match held.as_slice() {
        [] => return None,
        [one] if marking && clears(*one) => return None,
        _ => {}
    }
    let names: Vec<String> = held.iter().map(|&i| named(ctx, &st.mods[i])).collect();
    Some(format!(
        "the forge cannot give {} while {} {} on the item, of its family ({FAMILY})",
        target_name(ctx, t),
        names.join(" and "),
        if held.len() == 1 { "is" } else { "are" }
    ))
}

/// The modifiers on the item that share the target's family, by position in
/// `st.mods`, in the item's order.
pub(crate) fn of_its_family(ctx: &Ctx, st: &State, t: usize) -> Vec<usize> {
    let family = &ctx.targets[t].family;
    (0..st.mods.len())
        .filter(|&i| st.mods[i].family.iter().any(|f| family.contains(f)))
        .collect()
}

fn target_name(ctx: &Ctx, t: usize) -> String {
    format!("`{}`", ctx.targets[t].lines.join(" / "))
}

/// The modifier as a reason names it; one an earlier step of the preview
/// placed has no lines of its own.
fn named(ctx: &Ctx, m: &ModInfo) -> String {
    match m.role {
        _ if !m.texts.is_empty() => format!("`{}`", m.shown()),
        Role::Wanted(t) => target_name(ctx, t),
        _ => format!("the {} an earlier step leaves", side_word(m.side)),
    }
}

/// The Bloodforged target when it waits for nothing but a suffix to mark (the
/// spec's "Marked last", conditions 1 to 4, but that no other step is a
/// candidate), with the vials that give it, the one to take first; or why
/// not.
pub(crate) fn ready(ctx: &Ctx, st: &State) -> Result<(usize, Vec<&'static Entry>), String> {
    let Some(t) = missing(ctx, st).filter(|_| ctx.last_resort) else {
        return Err("no Bloodforged target needs a suffix to mark".to_string());
    };
    if last_resort::awaited(ctx, st).iter().any(|&(w, _)| w == t) {
        return Err("the Bloodforged target is left to the forge already".to_string());
    }
    if !last_resort::to_place(ctx, st).is_empty() {
        return Err("the Bloodforged target is marked for last, once every other one is in place"
            .to_string());
    }
    if st.mods.iter().any(|m| m.fractured) {
        return Err(marks::BESIDE_FRACTURED.to_string());
    }
    let blood = |m: &&ModInfo| m.mark.is_some_and(|k| k.kind == MarkKind::Bloodmark);
    if let Some(mark) = st.mods.iter().find(blood).and_then(|m| m.mark) {
        // Its vial gives the target, so something of its family is there.
        let family = gives(ctx, mark.currency, &ctx.targets[t].mod_id)
            .then(|| family_problem(ctx, st, t, false))
            .flatten();
        return Err(family.unwrap_or_else(|| {
            format!(
                "the item holds a Bloodmark that cannot become {}, and an item holds one \
                 Bloodmark{}",
                target_name(ctx, t),
                split_note(ctx)
            )
        }));
    }
    let vials = open_vials(ctx, t)?;
    match family_problem(ctx, st, t, true) {
        Some(why) => Err(why),
        None => Ok((t, vials)),
    }
}

/// The vials that give the target `t` here, the one to take first, or why
/// none does.
fn open_vials(ctx: &Ctx, t: usize) -> Result<Vec<&'static Entry>, String> {
    let gives = vials_of(ctx, &ctx.targets[t].mod_id);
    if gives.is_empty() {
        return Err(format!(
            "no Bloodvial for {} is known to give {}{}",
            ctx.data.class,
            target_name(ctx, t),
            split_note(ctx)
        ));
    }
    let low = |v: &&Entry| v.min_item_level.is_some_and(|low| ctx.item_level < low);
    if let Some(low) = gives.iter().copied().find(low).and_then(|v| v.min_item_level) {
        return Err(format!("a Bloodvial needs item level {low} or higher"));
    }
    let open: Vec<&'static Entry> =
        gives.iter().copied().filter(|v| !ctx.is_blocked(v.id)).collect();
    if open.is_empty() {
        let names: Vec<String> = gives.iter().map(|v| format!("the {}", v.name)).collect();
        return Err(format!(
            "only {} gives {}, and {} blocked{}",
            names.join(" or "),
            target_name(ctx, t),
            if names.len() == 1 { "it is" } else { "both are" },
            split_note(ctx)
        ));
    }
    Ok(open)
}

/// ` (<the split's fact>)` on a class that takes two vials, else nothing.
fn split_note(ctx: &Ctx) -> String {
    if split(ctx) {
        format!(" ({VIAL_SPLIT})")
    } else {
        String::new()
    }
}

/// Why the item needs no suffix added for the Bloodforged target's Bloodvial,
/// or `Ok` when it does (the spec's "No suffix to mark", the side rule
/// `to-mark`). Why nothing can be marked for the target, the last-resort
/// step's own reason says.
pub(crate) fn suffix_to_mark(ctx: &Ctx, st: &State) -> Result<(), String> {
    if ready(ctx, st).is_err() {
        return Err("no Bloodforged target waits for a suffix to mark".to_string());
    }
    if !last_resort::markable(ctx, st, Kind::Suffix).is_empty() {
        return Err("the item has a suffix to mark".to_string());
    }
    if st.free(Kind::Suffix) == 0 {
        return Err("the item has no free suffix slot to add one in".to_string());
    }
    Ok(())
}

/// Why nothing is marked for a Bloodforged target on an item without a
/// markable suffix.
pub(crate) const NO_SUFFIX: &str =
    "a Bloodvial replaces a suffix, and the item has none to give";

/// What the last-resort step's odds rest on where it leaves a Bloodmark by
/// `vial`: the player picks the suffix, and on an amulet which vial that is.
pub(crate) fn mark_basis(ctx: &Ctx, vial: &str) -> String {
    let which = if split(ctx) {
        let name = catalogue::entry(vial).map_or(vial, |e| e.name);
        format!("; that the {name} may give the target is {VIAL_SPLIT}")
    } else {
        String::new()
    };
    format!(
        "the player picks the suffix, and it becomes the Bloodmark in its own slot \
         (bench-mark-fills-slot: simulator (Craft of Exile 2), not measured in game){which}"
    )
}

/// How many Bloodforged modifiers a Bloodmark the currency `vial` left may
/// become on the item's class and variant, and why no chance is known.
/// `None` where the vial is not known to be one of the class's.
pub(crate) fn pool(ctx: &Ctx, vial: Option<&str>) -> (Option<usize>, String) {
    let all: Vec<&BloodforgedMod> = ctx.data.bloodforged_on(ctx.variant).collect();
    let entry = class_vials(ctx).into_iter().find(|v| Some(v.id) == vial);
    let given = entry.map(|e| all.iter().filter(|m| gives(ctx, Some(e.id), &m.id)).count());
    let of_vial = match (entry, given) {
        (Some(e), Some(n)) if split(ctx) => {
            format!(", of which the {} may give {n} ({VIAL_SPLIT})", e.name)
        }
        _ => String::new(),
    };
    let why = format!(
        "the data has no weights for the Bloodforged modifiers a Bloodmark may become, {} of \
         them on {}{of_vial}, and their number is no chance",
        all.len(),
        ctx.data.class
    );
    (given, why)
}

/// Why the pool of an add, or of a Forgemark, is not known beside `m` where
/// it is a Bloodforged modifier, as `ch_data::add_odds` has it. `None` for
/// every other one.
pub(crate) fn pool_unknown(ctx: &Ctx, m: &ModInfo) -> Option<String> {
    ctx.data.find_bloodforged(m.mod_id.as_deref()?)?;
    Some(format!(
        "what the Bloodforged modifier {} excludes is not established",
        named(ctx, m)
    ))
}

/// The words a mark step says its Bloodmark becomes, marked for the target
/// `t`.
pub(crate) fn becomes(ctx: &Ctx, vial: Option<&str>, t: usize) -> String {
    let count = pool(ctx, vial).0;
    let count = count.map_or("one".to_string(), |n| format!("one of {n}"));
    let note = split_note(ctx);
    format!(
        "The Bloodmark becomes a random Bloodforged suffix at the forge, {count} it may \
         give{note}, {} at a chance that is not known.",
        target_name(ctx, t)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The amulets' file and the table hold the same rows, so a data refresh
    /// that adds or renames one is seen here before a craft is refused it.
    /// The simulator's counts: two from Rithva alone, two from Sevira alone,
    /// five from either.
    #[test]
    fn the_split_names_every_bloodforged_modifier_of_the_amulets() {
        let data = ch_data::class_data_by_name("Amulets").unwrap();
        let mut rows: Vec<&str> = data.bloodforged.iter().map(|m| m.id.as_str()).collect();
        let mut table: Vec<&str> = AMULET_VIALS.iter().map(|(id, _)| *id).collect();
        rows.sort_unstable();
        table.sort_unstable();
        assert_eq!(rows.len(), 9);
        assert_eq!(rows, table);
        let count = |vials: &[&str]| AMULET_VIALS.iter().filter(|(_, v)| *v == vials).count();
        assert_eq!((count(&[RITHVA]), count(&[SEVIRA]), count(&[RITHVA, SEVIRA])), (2, 2, 5));
    }

    /// The table is asked for the amulets alone: they are the one class two
    /// Bloodvials name, and those two are the table's.
    #[test]
    fn only_the_amulets_take_two_bloodvials() {
        for class in ch_item::ItemClass::ALL {
            let named: Vec<&str> = MARK_CURRENCIES
                .iter()
                .filter_map(|id| catalogue::entry(id))
                .filter(|e| e.mark.is_some_and(|m| m.leaves == MarkKind::Bloodmark))
                .filter(|e| e.fits_class(class.as_str()))
                .map(|e| e.id)
                .collect();
            if class.as_str() == "Amulets" {
                assert_eq!(named, [RITHVA, SEVIRA]);
            } else {
                assert!(named.len() < 2, "{}: {named:?}", class.as_str());
            }
        }
    }
}
