//! The chaos reroll and the safe swap on the item as it stands
//! (docs/models/crafting-slots-spec.md, "Chaos reroll" and "Safe swaps"):
//! which modifier the reroll's Chaos Orb works on and which targets it can
//! bring back, which target a swap currency aims at, what a removal leaves
//! behind for a later step, and the fractured modifier that is not a target.
//!
//! `state_order` places the steps; this module answers the questions they
//! ask of one item.

use ch_blueprint::catalogue::{id_from_name, SwapKind, SWAP};
use ch_blueprint::{Side, Step};
use ch_data::{low_high, Kind, Odds, Section};
use ch_item::Rarity;

use crate::conflict;
use crate::context::{kind_of, side_of, side_word, Ctx, Role, State};
use crate::last_resort;
use crate::odds::{
    add_chance, only_way_added, removal_random, swap_removal_side, with_basis_note,
    with_crystallisation_note,
};
use crate::route::{ChosenAction, Leaves};
use crate::slots::{at_risk, take_rank, Takes, SIDES, TAKE_RANKS};

/// Whether the step is the safe swap: an alternative names the `swap`
/// placeholder (`ch-blueprint` lets no other currency beside it).
pub(crate) fn is_swap_step(step: &Step) -> bool {
    step.actions
        .iter()
        .any(|a| a.get_ref().currency.get_ref() == SWAP)
}

/// The positions in `st.mods` of the modifiers that are not fractured.
pub(crate) fn unfractured(st: &State) -> Vec<usize> {
    (0..st.mods.len())
        .filter(|&i| !st.mods[i].fractured)
        .collect()
}

/// Whether the item's one modifier is fractured and it holds no other: a
/// Chaos Orb then adds a modifier and removes none
/// (`chaos-only-fractured-adds`, a simulator reading). Not with two or
/// more modifiers all fractured: nothing was recorded for those.
pub(crate) fn only_fractured(st: &State) -> bool {
    matches!(st.mods.as_slice(), [one] if one.fractured)
}

/// The basis note of a Chaos Orb's add on an item whose only modifier is
/// fractured.
pub(crate) const ONLY_FRACTURED_ADDS: &str =
    "it removes nothing beside a lone fractured modifier \
     (chaos-only-fractured-adds: simulator (Craft of Exile 2), not measured in game)";

/// The one unfractured modifier the reroll's Chaos Orb works on, when the
/// item holds exactly one.
pub(crate) fn reroll_one(st: &State) -> Option<usize> {
    match unfractured(st).as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The swap currency that aims at target `t` and is not blocked, the first
/// in the data's order: a Perfect or corrupted essence, an alloy or a
/// liquid emotion the data matches to `t`'s modifier at its floor or
/// better, whose value ranges equal that tier's (our rule: a currency whose
/// ranges differ adds another modifier, a hybrid one say, so aims at
/// nothing). Line text is never compared. The data tool pairs a currency
/// with a tier only when their ranges are equal, so no shipped pair fails
/// this guard; it stays for the next data refresh
/// (`swap_currency_with_other_values_than_its_tier_aims_at_nothing`). A
/// target only an essence or alloy adds is matched to its one currency when
/// the class is loaded (`ch_data`'s `essence_only`), so the same lookup finds
/// it; no swap currency adds a desecrated or Bloodforged target.
pub(crate) fn swap_currency(ctx: &Ctx, t: usize) -> Option<String> {
    let target = &ctx.targets[t];
    if !matches!(target.section, Some(Section::Normal | Section::Essence)) {
        return None;
    }
    let tiers = ctx.data.mod_tiers(&target.mod_id, ctx.variant)?;
    let ranges = |values: &[[f64; 2]]| values.iter().map(|v| low_high(*v)).collect::<Vec<_>>();
    ctx.data
        .essences
        .iter()
        .chain(ctx.data.liquid.iter())
        .find_map(|e| {
            let id = id_from_name(&e.name);
            if SwapKind::of(&id).is_none() || ctx.is_blocked(&id) {
                return None;
            }
            let m = e.matches.get(ctx.variant)?.as_ref()?;
            if m.mod_id != target.mod_id || m.tier > target.floor {
                return None;
            }
            let tier = tiers.iter().find(|tier| tier.tier == m.tier)?;
            (ranges(&e.values) == ranges(&tier.values)).then_some(id)
        })
}

/// The target the safe swap aims at, with its swap currency: the one the
/// crafted place is kept for ([`crafted_place_kept_for`]), else the first
/// missing target, in target order, that one aims at and the player did
/// not block.
pub(crate) fn swap_aim(ctx: &Ctx, st: &State) -> Option<(usize, String)> {
    let missing = match crafted_place_kept_for(ctx, st) {
        Some(t) => vec![t],
        None => st.missing(ctx.targets.len()),
    };
    missing
        .into_iter()
        .find_map(|t| swap_currency(ctx, t).map(|id| (t, id)))
}

/// The missing target only an essence or alloy adds, while its currency is
/// not blocked: the item's one crafted place is its (docs/models/
/// crafting-slots-spec.md, "A target only an essence or alloy adds"), so no
/// other target takes a crafted currency meanwhile.
pub(crate) fn crafted_place_kept_for(ctx: &Ctx, st: &State) -> Option<usize> {
    st.missing(ctx.targets.len())
        .into_iter()
        .find(|&t| ctx.targets[t].section == Some(Section::Essence) && swap_currency(ctx, t).is_some())
}

/// The positions in `st.mods`, prefixes first, then fillers, then
/// Forgemarks and Bloodmarks ([`take_rank`]), of every
/// modifier the safe swap's removal may take: under a `forced` conflict the
/// conflicting one alone (`true` with it), otherwise every modifier that is
/// not fractured on the side it comes from.
pub(crate) fn swap_at_risk(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    t: usize,
) -> (Vec<usize>, bool) {
    if let Some(i) = conflict::forced_removal(ctx, st, &action.uses, Some(t)) {
        return (vec![i], true);
    }
    let risk = at_risk(st, Takes::Any(swap_removal_side(ctx, st, action, t)));
    let mut ordered = Vec::with_capacity(risk.len());
    for rank in TAKE_RANKS {
        for side in SIDES {
            ordered.extend(
                risk.iter()
                    .copied()
                    .filter(|&i| st.mods[i].side == side && take_rank(&st.mods[i]) == rank),
            );
        }
    }
    (ordered, false)
}

/// The side the rule `safe` gives a swap currency's Crystallisation omen
/// (docs/models/crafting-slots-spec.md, "Side rules"), `currency` adding
/// target `t`: `t`'s own side when a removal kept to it takes something and
/// no target, else the other side when that one does and `t`'s side has a
/// free slot for the modifier, else `t`'s side. Under a `forced` conflict
/// the removal takes the conflicting modifier, wherever it is.
pub(crate) fn safe_side(ctx: &Ctx, st: &State, currency: &str, t: usize) -> Kind {
    let own = ctx.targets[t].side;
    let forced = conflict::forced_removal(ctx, st, currency, Some(t));
    let safe = |side: Kind| {
        let risk = match forced {
            Some(i) if st.mods[i].side == side => vec![i],
            Some(_) => Vec::new(),
            None => at_risk(st, Takes::Any(Some(side))),
        };
        !risk.is_empty()
            && !risk
                .iter()
                .any(|&i| matches!(st.mods[i].role, Role::Wanted(_)))
            && (side == own || st.free(own) > 0)
    };
    if !safe(own) {
        if let Some(other) = SIDES.into_iter().find(|&s| s != own && safe(s)) {
            return other;
        }
    }
    own
}

/// Why the safe swap `action`, adding target `t`, does nothing on the item
/// or has no room, beyond what `conflict::swap_unfit` refuses: a removal
/// with nothing to take, or an omen that keeps it off the full side its
/// modifier lands on (`crystallisation-special-essences`).
pub(crate) fn swap_misfit(ctx: &Ctx, st: &State, action: &ChosenAction, t: usize) -> Option<&'static str> {
    let own = ctx.targets[t].side;
    if action.side.is_some_and(|s| kind_of(s) != own) && st.free(own) == 0 {
        return Some("no free slot where its modifier lands: its omen keeps the removal to the other side");
    }
    swap_at_risk(ctx, st, action, t)
        .0
        .is_empty()
        .then_some("no modifier its removal could take on its side")
}

/// The targets among what the safe swap's removal may take, and how many
/// it may take (`removal-equally-likely`).
pub(crate) fn swap_loss(ctx: &Ctx, st: &State, action: &ChosenAction, t: usize) -> (u64, u64) {
    let (risk, _) = swap_at_risk(ctx, st, action, t);
    let lost = risk
        .iter()
        .filter(|&&i| matches!(st.mods[i].role, Role::Wanted(_)))
        .count();
    (lost as u64, risk.len() as u64)
}

/// The safe swap's odds: its currency adds the target, and its removal
/// takes a non-target (the conflicting one under `forced`; otherwise any
/// that is not fractured on the side it comes from, each as likely). With
/// a Crystallisation omen on a single-tier essence the basis names that
/// fact, and for a target nothing else adds it says so.
pub(crate) fn swap_odds(ctx: &Ctx, st: &State, action: &ChosenAction, t: usize) -> Odds {
    let add = Odds::certain(
        true,
        format!(
            "{} adds {}{}",
            action.name,
            ctx.targets[t].mod_id,
            only_way_added(ctx, action, t)
        ),
    );
    if let Some(i) = conflict::forced_removal(ctx, st, &action.uses, Some(t)) {
        let wanted = matches!(st.mods[i].role, Role::Wanted(_));
        let removal = Odds::certain(!wanted, conflict::forced_basis(ctx, st, &action.uses, i));
        return add.times(&with_crystallisation_note(removal, action));
    }
    let removal = removal_random(st, swap_removal_side(ctx, st, action, t));
    add.times(&with_crystallisation_note(removal, action))
}

/// The sides the reroll's replacement can land on once its removal is made:
/// those with a free slot under the item's limits, the removed modifier's
/// own counted as free (`chaos-replacement-side`).
pub(crate) fn chaos_sides(st: &State, removed: usize) -> Vec<Kind> {
    SIDES
        .into_iter()
        .filter(|&side| {
            let freed = usize::from(st.mods[removed].side == side);
            st.limits.on(side) + freed > st.count(side)
        })
        .collect()
}

/// Of `can` (the missing base-pool targets the step may place, in target
/// order), those the reroll's Chaos Orb can add: sharing no family with a
/// modifier that stays (`family-excludes`; the removed one's may come back,
/// `chaos-replacement-family`), on a side with a free slot once the removal
/// is made.
pub(crate) fn chaos_placeable(ctx: &Ctx, st: &State, can: &[usize]) -> Vec<usize> {
    let Some(removed) = reroll_one(st) else {
        return Vec::new();
    };
    can.iter()
        .copied()
        .filter(|&t| chaos_can_add(ctx, st, removed, t))
        .collect()
}

/// Whether a Chaos Orb whose removal takes the modifier at `removed` can
/// add target `t`: no family shared with a modifier that stays (the
/// removed one's may come back), on a side with a free slot once the
/// removal is made.
fn chaos_can_add(ctx: &Ctx, st: &State, removed: usize, t: usize) -> bool {
    let target = &ctx.targets[t];
    let staying = st
        .mods
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != removed)
        .flat_map(|(_, m)| m.family.iter());
    chaos_sides(st, removed).contains(&target.side)
        && !staying.into_iter().any(|f| target.family.contains(f))
}

/// Of `can`, those a plain Chaos Orb on an `add-wanted` step can add
/// whichever modifier its removal takes (docs/models/crafting-slots-spec.md,
/// "Regal, Alchemy and Chaos in state order"): the reroll's rules hold with
/// each unfractured modifier removed in turn. On an item whose only
/// modifier is fractured it adds without removing
/// (`chaos-only-fractured-adds`): a target sharing no family with that
/// modifier, on a side with a free slot as the item stands. None when the
/// item holds no unfractured modifier otherwise, and never one left to a
/// Forgemark on the item with last resort on.
pub(crate) fn chaos_add_placeable(ctx: &Ctx, st: &State, can: &[usize]) -> Vec<usize> {
    if only_fractured(st) {
        return can
            .iter()
            .copied()
            .filter(|&t| {
                let target = &ctx.targets[t];
                st.limits.on(target.side) > st.count(target.side)
                    && !st.mods.iter().any(|m| m.family.iter().any(|f| target.family.contains(f)))
            })
            .collect();
    }
    let risk = unfractured(st);
    if risk.is_empty() {
        return Vec::new();
    }
    let waits = last_resort::awaited(ctx, st);
    can.iter()
        .copied()
        .filter(|&t| !waits.iter().any(|&(w, _)| w == t))
        .filter(|&t| risk.iter().all(|&removed| chaos_can_add(ctx, st, removed, t)))
        .collect()
}

/// The position in `st.mods` of the modifier a plain Chaos Orb's removal
/// takes in the projection: the first unfractured one in the order the
/// safe swap's removal lists them (fillers late, Forgemarks and Bloodmarks
/// last, prefixes first). None
/// where it takes nothing ([`only_fractured`]).
pub(crate) fn chaos_add_take(st: &State) -> Option<usize> {
    let risk = unfractured(st);
    TAKE_RANKS.into_iter().find_map(|rank| {
        SIDES.into_iter().find_map(|side| {
            risk.iter()
                .copied()
                .find(|&i| st.mods[i].side == side && take_rank(&st.mods[i]) == rank)
        })
    })
}

/// Whether a currency of minimum modifier level `mml` can add target `t`
/// at its floor or better on this item: one of those tiers is at or above
/// that level and at or below the item level (the engine's floor check of
/// the reroll's grades; the model has none).
pub(crate) fn grade_reaches(ctx: &Ctx, t: usize, mml: Option<u32>) -> bool {
    let Some(level) = mml else {
        return true;
    };
    let target = &ctx.targets[t];
    ctx.data
        .mod_tiers(&target.mod_id, ctx.variant)
        .is_some_and(|tiers| {
            tiers.iter().any(|tier| {
                tier.tier <= target.floor && tier.ilvl >= level && tier.ilvl <= ctx.item_level
            })
        })
}

/// The reroll's odds: one random add, as the item is once its one
/// unfractured modifier is removed, onto the sides with a free slot then,
/// for the targets it can add. The removed modifier's family counts as
/// rollable (`chaos-replacement-family`); the families that stay do not.
pub(crate) fn reroll_odds(ctx: &Ctx, st: &State, aims: &[usize], action: &ChosenAction) -> Odds {
    let Some(removed) = reroll_one(st) else {
        return Odds::unknown(if unfractured(st).is_empty() {
            "the item holds no unfractured modifier"
        } else {
            "the item holds more than one unfractured modifier"
        });
    };
    let sides = chaos_sides(st, removed);
    let mut after = st.clone();
    after.mods.remove(removed);
    let odds = add_chance(ctx, &after, aims, &sides, action.min_modifier_level);
    with_basis_note(
        odds,
        "the replaced modifier's family counted as rollable (chaos-replacement-family: \
         simulator (Craft of Exile 2), not measured in game), on any side with a free slot \
         (chaos-replacement-side: not established)",
    )
}

/// What the item leaves behind for a later step (docs/models/
/// crafting-slots-spec.md, "Safe swaps"): the missing targets, in target
/// order, whose swap currency a modifier on the item conflicts with, and
/// those whose family a modifier on the item holds (`family-excludes`).
/// Before a reroll the second is empty: what a removal down leaves is taken
/// by a later removal down or replaced by the Chaos Orb, which does not
/// exclude its own family (`chaos-replacement-family`).
pub(crate) fn leaves_behind(ctx: &Ctx, st: &State, before_reroll: bool) -> Leaves {
    let held: Vec<&String> = st.mods.iter().flat_map(|m| m.family.iter()).collect();
    let excluded: Vec<usize> = st
        .missing(ctx.targets.len())
        .into_iter()
        // No add and no swap brings a Bloodforged target.
        .filter(|&t| !ctx.targets[t].is_bloodforged())
        .filter(|&t| ctx.targets[t].family.iter().any(|f| held.contains(&f)))
        .collect();
    let id = |t: &usize| ctx.targets[*t].mod_id.clone();
    Leaves {
        swap_conflict: excluded
            .iter()
            .filter(|&&t| swap_currency(ctx, t).is_some())
            .map(id)
            .collect(),
        family_excludes: if before_reroll {
            Vec::new()
        } else {
            excluded.iter().map(id).collect()
        },
    }
}

/// The fractured modifiers that are not targets, in the item's order,
/// prefixes first.
fn fractured_non_targets(st: &State) -> Vec<usize> {
    SIDES
        .into_iter()
        .flat_map(|side| {
            (0..st.mods.len()).filter(move |&i| {
                let m = &st.mods[i];
                m.side == side && m.fractured && !matches!(m.role, Role::Wanted(_))
            })
        })
        .collect()
}

/// Why a fractured modifier that is not a target leaves the targets no room
/// (docs/models/crafting-slots-spec.md, "Chaos reroll"): on a side, the
/// targets and the fractured non-targets together exceed the rare limit, or
/// a target shares a family with one.
pub(crate) fn fractured_slot_problem(ctx: &Ctx, st: &State) -> Option<String> {
    let fixed = fractured_non_targets(st);
    if let Some(rare) = ch_data::item_affix_limits(ctx.item, &Rarity::Rare) {
        for side in SIDES {
            let held = fixed.iter().filter(|&&i| st.mods[i].side == side).count();
            let targets = ctx.targets.iter().filter(|t| t.side == side).count();
            if held > 0 && targets + held > rare.on(side) {
                let word = side_word(side);
                return Some(format!(
                    "the fractured {word} leaves {} {word} slots for {targets} targets",
                    rare.on(side) - held
                ));
            }
        }
    }
    let families: Vec<&String> = fixed
        .iter()
        .flat_map(|&i| st.mods[i].family.iter())
        .collect();
    ctx.targets
        .iter()
        .find(|t| t.family.iter().any(|f| families.contains(&f)))
        .map(|t| {
            format!(
                "`{}` shares its family with the fractured modifier",
                t.mod_id
            )
        })
}

/// The side whose slot a fractured non-target holds for good, the first in
/// the item's order.
pub(crate) fn fractured_slot(st: &State) -> Option<Side> {
    fractured_non_targets(st)
        .first()
        .map(|&i| side_of(st.mods[i].side))
}

#[cfg(test)]
mod tests {
    use ch_blueprint::catalogue::SWAP_CONFLICTS;
    use ch_data::ClassData;

    use super::*;
    use crate::context::Target;

    /// A rare ring with a free suffix; Essence of Hysteria is matched to
    /// Mana Regeneration Rate T2 on rings, the one swap currency that is.
    const RING: &str = include_str!("../tests/items/slots/rare-one-target.txt");
    const REGEN: &str = "suffix-increased-mana-regeneration-rate";
    const HYSTERIA: &str = "Essence of Hysteria";

    /// The swap currency that aims at Mana Regeneration Rate T2 on the ring,
    /// with the ring's class data passed through `change` first.
    fn aims_with(change: impl Fn(&mut ClassData)) -> Option<String> {
        let item = ch_item::parse(&RING.replace("\r\n", "\n")).expect("item text");
        let targets = [Target::new(REGEN, Some(2))];
        let mut ctx =
            Ctx::new(&item, &targets, &[], SWAP_CONFLICTS).expect("a ring the engine reads");
        let mut data = ctx.data.clone();
        change(&mut data);
        ctx.data = Box::leak(Box::new(data));
        swap_currency(&ctx, 0)
    }

    #[test]
    fn swap_currency_with_other_values_than_its_tier_aims_at_nothing() {
        // Control: the unchanged copy, whose Hysteria values are its tier's.
        assert_eq!(aims_with(|_| {}).as_deref(), Some("essence-of-hysteria"));
        // The same match, with values its tier does not have: it adds
        // something else, so nothing aims at the target.
        let aims = aims_with(|data| {
            let hysteria = data
                .essences
                .iter_mut()
                .find(|e| e.name == HYSTERIA)
                .unwrap();
            let matched = hysteria.matches.get("all").cloned().flatten().unwrap();
            assert_eq!((matched.mod_id.as_str(), matched.tier), (REGEN, 2));
            hysteria.values = vec![[51.0, 59.0]];
        });
        assert_eq!(aims, None);
    }
}
