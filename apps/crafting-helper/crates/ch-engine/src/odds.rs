//! The rough single-step odds of a step's first try on the item: never a
//! simulation, and "unknown" with the reason where the weights are not
//! established (every jewel page, a pool with a placeholder weight in it,
//! desecration). A Fracturing Orb's are in `fracture.rs` and a flux's in
//! `flux.rs`. A reveal's are an
//! estimate from the spec's model ("Reveal odds"), its basis naming the
//! not-established facts it rests on and, with an ordinary target, where
//! the weights behind it come from; its ordinary draws are at an Ancient
//! bone's level 40 when the route's desecration takes one
//! (`ancient-bone-reveal-level`).

use ch_blueprint::catalogue::{self, Effect, MarkKind, OmenChange};
use ch_blueprint::{Goal, Rarity as BpRarity};
use ch_data::{Kind, Odds, Pool, Removal, Section, WeightBasis, WeightSources};

use crate::bloodforged;
use crate::catalogue::data_entries;
use crate::catalysing::{self, CatalystUse, CATALYST_FAVOUR};
use crate::conflict;
use crate::context::{item_rarity, kind_of, side_of, side_word, Ctx, ModInfo, Role, State};
use crate::flux::flux_odds;
use crate::fracture::fracture_odds;
use crate::route::{desecration_bone, BenchMark, ChosenAction, MarkLoss};
use crate::slots::{at_risk, Takes, SIDES};

/// The odds basis note of a slam with Omen of Catalysing Exaltation whose
/// favour is not counted; why comes after it.
pub const CATALYST_NOTE: &str =
    "the catalyst's favour is not counted (Omen of Catalysing Exaltation)";

/// The reveal estimate's switch: exclusive modifiers taken as equally
/// likely (not established: `exclusive-weights-unknown`). Off, an aimed
/// exclusive modifier makes a reveal's chance unknown. The slot model's
/// `EXCLUSIVE_EQUAL_WEIGHT` (tools/crafting_helper/slot_model.py).
pub const EXCLUSIVE_EQUAL_WEIGHT: bool = true;

/// The chance one reveal offers a target, or `None` when it is unknown:
/// the slot model's `reveal_chance` (docs/models/crafting-slots-spec.md,
/// "Reveal odds"), with [`EXCLUSIVE_EQUAL_WEIGHT`].
pub fn reveal_chance(
    exclusive_pool: u32,
    exclusive_hits: f64,
    ordinary: Option<f64>,
    echoes: bool,
) -> Option<f64> {
    reveal_chance_with(
        exclusive_pool,
        exclusive_hits,
        ordinary,
        echoes,
        EXCLUSIVE_EQUAL_WEIGHT,
    )
}

/// [`reveal_chance`] with the equal-weight switch given. `exclusive_pool`
/// is n, the exclusive modifiers that can be offered on the side;
/// `exclusive_hits` h, the aimed ones among them (a tier share may make it
/// fractional); `ordinary` q, one Exalted Orb draw's chance on the side of
/// an aimed ordinary modifier, drawn at the [`reveal_draw_level`] of the
/// bone the reveal assumes (0 with none aimed, `None` unknown); `echoes`
/// whether Omen of Abyssal Echoes' reroll counts. One set of options
/// misses with `(1 - h/n)(1 - q)^2` (n > 0) or `(1 - q)^3`; the reroll
/// squares the miss. Panics on inputs no item can give.
pub fn reveal_chance_with(
    exclusive_pool: u32,
    exclusive_hits: f64,
    ordinary: Option<f64>,
    echoes: bool,
    equal_weight: bool,
) -> Option<f64> {
    let n = f64::from(exclusive_pool);
    assert!(
        (0.0..=n).contains(&exclusive_hits),
        "exclusive hits {exclusive_hits} of a pool of {exclusive_pool}"
    );
    let q = ordinary?;
    assert!(
        (0.0..=1.0).contains(&q),
        "ordinary chance {q} is not a fraction"
    );
    if exclusive_hits > 0.0 && !equal_weight {
        return None;
    }
    let mut miss = if exclusive_pool > 0 {
        (1.0 - exclusive_hits / n) * (1.0 - q).powi(2)
    } else {
        (1.0 - q).powi(3)
    };
    if echoes {
        miss *= miss;
    }
    Some(1.0 - miss)
}

/// The level a reveal's ordinary draws take after `bone`, a catalogue id or
/// `None`: the bone's own Minimum Modifier Level, read from its catalogue
/// entry, so 40 after an Ancient bone (not established:
/// `ancient-bone-reveal-level`), and `None` after any other bone, with no
/// bone, and for an id that is not a bone. The slot model's
/// `reveal_draw_level`, held to it by `reveal-odds.json`'s `draw_levels`
/// (docs/models/crafting-slots-spec.md, "Reveal odds").
pub fn reveal_draw_level(bone: Option<&str>) -> Option<u32> {
    catalogue::entry(bone?)
        .filter(|e| e.kind == catalogue::Kind::Bone)?
        .min_modifier_level
}

/// The "rests on" list of a reveal's estimate: its not-established facts.
const REVEAL_ROW: &str = "reveal-exclusive-row";
const REVEAL_DRAWS: &str = "reveal-ordinary-exalt-weights";
const EXCLUSIVE_WEIGHTS: &str = "exclusive-weights-unknown";
const NO_POOL: &str = "necromancy-without-pool";
const ANCIENT_LEVEL: &str = "ancient-bone-reveal-level";

/// A reveal's estimated odds (docs/models/crafting-slots-spec.md, "Reveal
/// odds"), the same in both orders. The side is the unrevealed modifier's
/// on the item as the step finds it; with none (a listed route evaluates
/// every step on the starting item), the one side every aim is on. The
/// bone is the one the route's desecration takes ([`desecration_bone`]),
/// and its ordinary draws are at that bone's [`reveal_draw_level`].
fn reveal_odds(ctx: &Ctx, st: &State, aims: &[usize], action: &ChosenAction) -> Odds {
    if aims.is_empty() {
        return Odds::certain(false, "no remaining target");
    }
    let side = match st.mods.iter().find(|m| m.unrevealed) {
        Some(m) => m.side,
        None => {
            let first = ctx.targets[aims[0]].side;
            if aims.iter().any(|&t| ctx.targets[t].side != first) {
                return Odds::unknown(
                    "the side the reveal offers is not known before the desecration: \
                     the targets are on both sides",
                );
            }
            first
        }
    };
    let word = side_word(side);
    let on_side: Vec<usize> = aims
        .iter()
        .copied()
        .filter(|&t| ctx.targets[t].side == side)
        .collect();
    if on_side.is_empty() {
        return Odds::certain(
            false,
            format!("no target is a {word}, the side the reveal offers"),
        );
    }
    let ordinary: Vec<usize> = on_side
        .iter()
        .copied()
        .filter(|&t| ctx.targets[t].is_normal())
        .collect();

    // n: the class's exclusive modifiers on the side at the item's level,
    // less those sharing a family with a modifier on the item.
    let on_item: Vec<&String> = st
        .mods
        .iter()
        .filter(|m| !m.unrevealed)
        .flat_map(|m| m.family.iter())
        .collect();
    let valid = ctx.data.valid_mods(ctx.variant, ctx.item_level);
    let pool: Vec<_> = valid
        .desecrated
        .iter()
        .filter(|m| m.kind == side && !m.family.iter().any(|f| on_item.contains(&f)))
        .collect();
    let n = pool.len() as u32;
    // h: the aimed ones, each the share of its reachable tiers at or better
    // than its floor.
    let hits: f64 = on_side
        .iter()
        .filter_map(|&t| {
            let target = &ctx.targets[t];
            let m = pool.iter().find(|m| m.id == target.mod_id)?;
            let counting = m.tiers.iter().filter(|x| x.tier <= target.floor).count();
            Some(counting as f64 / m.tiers.len() as f64)
        })
        .sum();
    // q: one Exalted Orb draw on the side, as an exalt's add odds at the
    // draw level of the bone the desecration takes (an Ancient bone's 40),
    // with that draw's basis and weights: they say where the weights come
    // from. The level counts only when an ordinary target does.
    let bone = desecration_bone(ctx).ok();
    let level = reveal_draw_level(bone.map(|b| b.id));
    let leveled = match (bone, level) {
        (Some(bone), Some(level)) if !ordinary.is_empty() => Some((bone.name, level)),
        _ => None,
    };
    let (q, draw_basis, draw_weights) = if ordinary.is_empty() {
        (0.0, None, WeightSources::default())
    } else {
        match add_chance(ctx, st, &ordinary, &[side], level) {
            Odds::Known {
                percent,
                basis,
                weights,
                ..
            } => (percent / 100.0, Some(basis), weights),
            Odds::Unknown { reason } => {
                return Odds::unknown(match leveled {
                    Some((name, level)) => format!(
                        "{reason}, and a reveal's ordinary options are drawn like an Exalted \
                         Orb's, at level {level} or above after the {name} the desecration \
                         takes (not established: {REVEAL_DRAWS}, {ANCIENT_LEVEL})"
                    ),
                    None => format!(
                        "{reason}, and a reveal's ordinary options are drawn like an Exalted \
                         Orb's (not established: {REVEAL_DRAWS})"
                    ),
                })
            }
        }
    };
    let echoes = has_omen_change(action, OmenChange::RerollOptions);
    let Some(chance) = reveal_chance(n, hits, Some(q), echoes) else {
        return Odds::unknown(format!(
            "the weights among the exclusive {word} modifiers are not established \
             ({EXCLUSIVE_WEIGHTS})"
        ));
    };

    let mut rests_on = vec![REVEAL_ROW];
    let mut said: Vec<String> = Vec::new();
    let at_level = match leveled {
        Some((name, level)) => format!(
            " of level {level} or above (the {name} the desecration takes, its minimum \
             modifier level taken to carry to the options)"
        ),
        None => String::new(),
    };
    let exalt = |count: &str| match &draw_basis {
        Some(basis) => format!(
            "{count} drawn like an Exalted Orb over the ordinary {word}es{at_level}, each a \
             target {:.2}% of the time ({basis})",
            q * 100.0
        ),
        None => {
            format!("{count} drawn like an Exalted Orb over the ordinary {word}es, none a target")
        }
    };
    if n > 0 {
        let aimed = if hits > 0.0 {
            rests_on.push(EXCLUSIVE_WEIGHTS);
            format!(
                ", {} of them aimed, each taken as equally likely",
                trim(hits)
            )
        } else {
            String::new()
        };
        said.push(format!(
            "the first option one of {n} exclusive {word} modifiers{aimed}"
        ));
        said.push(exalt("the other two"));
    } else {
        let any_level = ctx.data.valid_mods(ctx.variant, u32::MAX);
        let why = if !any_level.desecrated.iter().any(|m| m.kind == side) {
            rests_on.push(NO_POOL);
            format!(
                "no exclusive {word} modifier on {}",
                ctx.data.class.as_str()
            )
        } else if !valid.desecrated.iter().any(|m| m.kind == side) {
            format!(
                "item level {} is below every exclusive {word} modifier's level",
                ctx.item_level
            )
        } else {
            format!("every exclusive {word} modifier shares a family with one on the item")
        };
        said.push(format!("{why}: {}", exalt("all three options")));
    }
    if !ordinary.is_empty() {
        rests_on.insert(1, REVEAL_DRAWS);
    }
    if leveled.is_some() {
        rests_on.insert(2, ANCIENT_LEVEL);
    }
    if echoes {
        said.push(
            "rerolled once with Omen of Abyssal Echoes when no target is offered".to_string(),
        );
    }
    Odds::estimate(
        chance,
        format!(
            "an estimate: {}; rests on the not-established {}",
            said.join("; "),
            rests_on.join(", ")
        ),
    )
    .with_weights(draw_weights)
}

/// `0.5`, `1`: a tier share without trailing zeros.
fn trim(x: f64) -> String {
    let s = format!("{x:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Why a desecration's own odds are unknown: it adds an unrevealed
/// modifier, and the chance that becomes a target is the reveal step's
/// estimate, not the desecration's.
const DESECRATION_UNKNOWN: &str =
    "a desecration only adds an unrevealed modifier: whether it becomes a target is the reveal's chance";

/// Why an Orb of Alchemy's odds are unknown, as an `add-wanted` or a `fill`
/// step.
const ALCHEMY_UNKNOWN: &str = "an Orb of Alchemy adds four modifiers at once";

/// The odds of the step's goal on its first try, or `None` for a manual
/// step (no check, no odds).
pub(crate) fn step_odds(
    ctx: &Ctx,
    st: &State,
    goal: Goal,
    aims: &[usize],
    action: &ChosenAction,
) -> Option<Odds> {
    if goal == Goal::Manual || action.effect == Effect::Manual {
        return None;
    }
    match action.effect {
        Effect::Desecrate if goal == Goal::Desecrate => {
            if let Some(odds) = full_side_desecration_odds(st, action) {
                return Some(odds);
            }
            return Some(Odds::unknown(DESECRATION_UNKNOWN));
        }
        Effect::Desecrate => return Some(Odds::unknown(DESECRATION_UNKNOWN)),
        Effect::Reveal => return Some(reveal_odds(ctx, st, aims, action)),
        Effect::Convert if goal == Goal::Convert => return Some(flux_odds(ctx, st, aims, action)),
        // Its four modifiers come at once, on whatever sides the game
        // picks: a `fill` step's free-slot answer would read the item
        // before it turns rare (docs/models/crafting-slots-spec.md,
        // "Regal, Alchemy and Chaos in state order").
        Effect::Alchemy => return Some(Odds::unknown(ALCHEMY_UNKNOWN)),
        _ => {}
    }
    Some(match goal {
        Goal::RemoveUnwanted => removal_chance(st, action),
        Goal::RemoveDesecrated => removal_odds(st, action.side.map(kind_of), Removal::Desecrated),
        Goal::Fill => {
            if add_sides(ctx, st, action).is_empty() {
                Odds::certain(false, "no free slot on the allowed side")
            } else {
                Odds::certain(true, "any modifier fills a free slot")
            }
        }
        Goal::AddWanted => add_wanted_odds(ctx, st, aims, action),
        Goal::Desecrate | Goal::Reveal | Goal::Convert => Odds::unknown(format!(
            "{} does not desecrate, reveal or convert: no odds for this goal",
            action.name
        )),
        Goal::Fracture => fracture_odds(st),
        Goal::Manual => return None,
        Goal::RemoveDown => removal_chance(st, action),
        Goal::Reroll => crate::reroll::reroll_odds(ctx, st, aims, action),
        Goal::LastResort if leaves_bloodmark(action) => {
            Odds::certain(true, bloodforged::mark_basis(ctx, &action.uses))
        }
        Goal::LastResort => Odds::certain(
            true,
            "the player picks the modifier, and it becomes the Forgemark in its own slot \
             (bench-mark-fills-slot: simulator (Craft of Exile 2), not measured in game)",
        ),
        Goal::Mark => Odds::certain(
            true,
            "the player picks the modifier, and it becomes the Forgemark or Bloodmark in its own \
             slot, its desecrated or crafted place free again (bench-mark-frees-place and \
             bench-mark-fills-slot: simulator (Craft of Exile 2), not measured in game)",
        ),
        Goal::Forge => crate::marks::forge_odds(ctx, st),
    })
}

/// A desecration with a Necromancy omen on an item whose omen side is full
/// first removes a modifier, from that side (`full-desecration-same-side`:
/// simulator (Craft of Exile 2), not measured in game). Its odds are the removal's: the share of
/// non-targets among that side's modifiers a removal may take. The reveal's
/// own chance is not in them. `None` when the side has a free slot.
pub(crate) fn full_side_desecration_odds(st: &State, action: &ChosenAction) -> Option<Odds> {
    let side = action.side.map(kind_of)?;
    if st.free(side) > 0 || st.count(side) == 0 {
        return None;
    }
    let removal = removal_odds(st, Some(side), Removal::Random);
    Some(with_basis_note(
        removal,
        "the desecration's removal on the full side only, the reveal's chance not included \
         (full-desecration-same-side: simulator (Craft of Exile 2), not measured in game)",
    ))
}

/// How the action's omens choose the removed modifier.
fn removal_rule(action: &ChosenAction) -> Removal {
    let changes: Vec<OmenChange> = action
        .omens
        .iter()
        .filter_map(|id| catalogue::entry(id).and_then(|e| e.omen).map(|o| o.change))
        .collect();
    if changes.contains(&OmenChange::RemoveLowestLevel) {
        Removal::Whittle
    } else if changes.contains(&OmenChange::DesecratedOnly) {
        Removal::Desecrated
    } else {
        Removal::Random
    }
}

pub(crate) fn has_omen_change(action: &ChosenAction, change: OmenChange) -> bool {
    action
        .omens
        .iter()
        .filter_map(|id| catalogue::entry(id).and_then(|e| e.omen))
        .any(|o| o.change == change)
}

/// The facts an essence-only target's add rests on, with their labels.
pub(crate) const ESSENCE_ONLY: &str = "a Perfect or special essence works on a rare by replacing a \
     modifier: essence-magic-to-rare, documented; its modifier is crafted, and an item holds one: \
     one-crafted-one-desecrated, documented";

/// The same for a target only an alloy adds.
const ALLOY_ONLY: &str = "an alloy replaces a modifier with its own, which is crafted, and an item \
     holds one: alloy-counts-as-crafted and one-crafted-one-desecrated, documented";

/// What the basis adds where `action` adds a target nothing else does, one
/// only an essence or an alloy adds; empty for any other target.
pub(crate) fn only_way_added(ctx: &Ctx, action: &ChosenAction, t: usize) -> String {
    if ctx.targets[t].section != Some(ch_data::Section::Essence) {
        return String::new();
    }
    let facts = match catalogue::SwapKind::of(&action.uses) {
        Some(catalogue::SwapKind::Alloy) => ALLOY_ONLY,
        _ => ESSENCE_ONLY,
    };
    format!(", the only way it is added ({facts})")
}

/// The basis note of an essence swap whose removal may take a target, from
/// either side: the route chance follows the miss (docs/models/crafting-slots-spec.md,
/// "The side-only recovery loop").
pub(crate) const SWAP_MISS: &str = "a target it takes is followed by the route chance (each \
     modifier equally likely: removal-equally-likely, not established)";

/// The basis note of an essence swap whose removal may also take a revealed
/// desecrated non-target (`crate::state_order::essence_desecrated_take`):
/// the route chance follows that take too.
pub(crate) const SWAP_TAKES_DESECRATED: &str = "the revealed desecrated modifier it may take is \
     followed by the route chance as one of the takes, each equally likely (essence-takes-desecrated, \
     not established: the owner's account)";

/// [`SWAP_MISS`] for a removal from the essence's full side.
pub(crate) const SWAP_MISS_FULL_SIDE: &str = "a target it takes is followed by the route chance \
     (from the full side: essence-full-side-removal, simulator; each modifier equally likely: \
     removal-equally-likely, not established)";

/// Whether the mark currency leaves a Bloodmark: a Bloodvial.
fn leaves_bloodmark(action: &ChosenAction) -> bool {
    catalogue::entry(&action.uses)
        .and_then(|e| e.mark)
        .is_some_and(|m| m.leaves == MarkKind::Bloodmark)
}

/// An essence swap: a Perfect or special essence (`Effect::Swap`), which
/// removes a modifier, like a Chaos Orb, before adding its own. Alloys and
/// liquid emotions swap too but are not essences.
pub(crate) fn is_essence_swap(action: &ChosenAction) -> bool {
    action.data_backed
        && action.effect == Effect::Swap
        && catalogue::data_backed(&action.currency)
            .is_some_and(|d| d.kind == catalogue::Kind::Essence)
}

/// The basis note of a single-tier essence (Hysteria and the other special
/// ones) used with a Crystallisation omen, whose own text names Perfect
/// essences and alloys only.
const CRYSTALLISED_SPECIAL: &str = "its removal kept to the omen's side \
     (crystallisation-special-essences: simulator (Craft of Exile 2), not measured in game)";

/// The same for an essence no try used ([`catalogue::UNTRIED_ESSENCES`]).
const CRYSTALLISED_UNTRIED: &str = "its removal kept to the omen's side \
     (crystallisation-special-essences: not established for this essence; the simulator (Craft of \
     Exile 2) tried the older ones, and poe2db words this one the same)";

/// `odds`, a swap's removal, with [`CRYSTALLISED_SPECIAL`] or
/// [`CRYSTALLISED_UNTRIED`] where it rests on that fact.
pub(crate) fn with_crystallisation_note(odds: Odds, action: &ChosenAction) -> Odds {
    let special = catalogue::data_backed(&action.uses)
        .is_some_and(|d| d.tier == Some(catalogue::EssenceTier::Special));
    if !special || action.side.is_none() {
        odds
    } else if catalogue::UNTRIED_ESSENCES.contains(&action.uses.as_str()) {
        with_basis_note(odds, CRYSTALLISED_UNTRIED)
    } else {
        with_basis_note(odds, CRYSTALLISED_SPECIAL)
    }
}

/// The side an essence swap that adds target `t` removes from: its
/// Crystallisation omen's; with none, `t`'s side when that side is full
/// (simulator: `essence-full-side-removal`); otherwise either side
/// (`None`).
pub(crate) fn swap_removal_side(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    t: usize,
) -> Option<Kind> {
    if let Some(side) = action.side {
        return Some(kind_of(side));
    }
    let side = ctx.targets[t].side;
    (st.free(side) == 0).then_some(side)
}

/// The chance the modifier the action removes is not a wanted one. A whittle
/// whose answer rests on an Erasure omen, or on Whittling passing over a
/// fractured modifier at or below the level it takes, says so.
pub(crate) fn removal_chance(st: &State, action: &ChosenAction) -> Odds {
    let side = action.side.map(kind_of);
    let rule = removal_rule(action);
    let mut odds = removal_odds(st, side, rule);
    if rule != Removal::Whittle || odds.percent().is_none() {
        return odds;
    }
    if side.is_some() {
        odds = with_basis_note(odds, WHITTLE_KEPT_TO_SIDE);
    }
    let on_side = |fractured: bool| {
        st.mods
            .iter()
            .filter(move |m| m.fractured == fractured && side.is_none_or(|s| m.side == s))
    };
    let lowest = on_side(false).filter_map(|m| m.level).min();
    if on_side(true).any(|m| m.level.is_none() || m.level <= lowest) {
        odds = with_basis_note(odds, WHITTLE_SKIPS_FRACTURED);
    }
    odds
}

/// The basis notes of a whittle ([`removal_chance`]). The simulator tried
/// Whittling beside each Erasure omen, on items whose lowest modifier of the
/// omen's side was not their lowest: beside the Sinistral one the lowest
/// prefix went in 200 of 200 tries, beside the Dextral one the lowest suffix
/// in 200 of 200, and with Whittling alone the lowest of both sides in 200 of
/// 200 (Craft of Exile 2, its 1.0.1.1 data, reviewed 2026-12-24).
const WHITTLE_KEPT_TO_SIDE: &str = "the lowest on the Erasure omen's side \
     (whittling-with-erasure: simulator (Craft of Exile 2), not measured in game)";
const WHITTLE_SKIPS_FRACTURED: &str = "a fractured modifier is passed over \
     (whittling-skips-fractured: simulator (Craft of Exile 2), not measured in game)";

/// The chance a random removal from `side` (either side, with none) takes a
/// modifier that is not wanted.
pub(crate) fn removal_random(st: &State, side: Option<Kind>) -> Odds {
    removal_odds(st, side, Removal::Random)
}

/// `ch-data`'s removal odds on the joined item; on an item the projection
/// changed, the same rules read off its modifiers (a placed target or a
/// filler has no known level). A whittle that may take a Forgemark or
/// Bloodmark is unknown on either.
fn removal_odds(st: &State, side: Option<Kind>, rule: Removal) -> Odds {
    let beside_mark = |m: &ModInfo| m.mark.is_some() && side.is_none_or(|s| s == m.side);
    if rule == Removal::Whittle && st.mods.iter().any(beside_mark) {
        return Odds::unknown(WHITTLE_BESIDE_MARK);
    }
    if !st.projected {
        return ch_data::removal_odds(&st.join, &st.wanted_positions(), side, rule);
    }
    let removable: Vec<&ModInfo> = st
        .mods
        .iter()
        .filter(|m| !m.fractured && side.is_none_or(|s| s == m.side))
        .collect();
    let wanted = |m: &ModInfo| matches!(m.role, Role::Wanted(_));
    match rule {
        Removal::Random => {
            if removable.is_empty() {
                return Odds::unknown("no removable modifier");
            }
            let hits = removable.iter().filter(|m| !wanted(m)).count() as u64;
            Odds::known(
                hits,
                removable.len() as u64,
                "removable modifiers are not wanted",
            )
        }
        Removal::Whittle => {
            let Some(levels) = removable
                .iter()
                .map(|m| m.level)
                .collect::<Option<Vec<u32>>>()
            else {
                return Odds::unknown("a modifier's level is not known before the earlier steps");
            };
            let Some(lowest) = levels.iter().min().copied() else {
                return Odds::unknown("no removable modifier");
            };
            let at_lowest: Vec<&&ModInfo> = removable
                .iter()
                .zip(&levels)
                .filter(|(_, l)| **l == lowest)
                .map(|(m, _)| m)
                .collect();
            match at_lowest.as_slice() {
                [only] => Odds::certain(
                    !wanted(only),
                    format!("the lowest modifier level ({lowest}) is unique"),
                ),
                _ => Odds::unknown(format!(
                    "{} modifiers share the lowest modifier level {lowest}",
                    at_lowest.len()
                )),
            }
        }
        Removal::Desecrated => {
            let desecrated: Vec<&&ModInfo> = removable.iter().filter(|m| m.desecrated).collect();
            match desecrated.as_slice() {
                [] => Odds::unknown("no desecrated modifier"),
                [only] => Odds::certain(!wanted(only), "the one desecrated modifier"),
                several => {
                    let hits = several.iter().filter(|m| !wanted(m)).count() as u64;
                    Odds::known(
                        hits,
                        several.len() as u64,
                        "desecrated modifiers are not wanted",
                    )
                }
            }
        }
    }
}

/// Why the removal of Omen of Whittling's Chaos Orb is not known beside a
/// Forgemark or Bloodmark.
const WHITTLE_BESIDE_MARK: &str = "which modifier Omen of Whittling takes beside a Forgemark or \
     Bloodmark, whose modifier level is not known (whittling-beside-mark: not established)";

/// The basis note of an add beside a Forgemark or Bloodmark.
const MARK_NO_FAMILY: &str = "the Forgemark or Bloodmark on the item taken to exclude no family \
     (bench-mark-fills-slot: simulator (Craft of Exile 2), not measured in game)";

/// The Forgemarks and Bloodmarks the action's removal may take, with the
/// chance it takes one (docs/models/crafting-slots-spec.md, "Marks as
/// recovery", "Losing a mark before the forge"): an Orb of Annulment's, a
/// Chaos Orb's, a swap currency's (adding `target`, when the step is bound
/// to one), and a bone's on a full side, or on a full item with no
/// Necromancy omen. `None` when it removes nothing or no mark is at risk:
/// never with Omen of Light, whose take is desecrated, nor under a `forced`
/// conflict value, whose take has a family.
pub(crate) fn mark_loss(
    ctx: &Ctx,
    st: &State,
    action: &ChosenAction,
    target: Option<usize>,
) -> Option<MarkLoss> {
    if !st.mods.iter().any(|m| m.mark.is_some()) {
        return None;
    }
    let omen_side = action.side.map(kind_of);
    let rule = match action.effect {
        Effect::Remove | Effect::Swap if !action.data_backed => match removal_rule(action) {
            Removal::Desecrated => Takes::Desecrated,
            Removal::Random | Removal::Whittle => Takes::Any(omen_side),
        },
        _ if action.data_backed && action.removes => {
            if conflict::forced_removal(ctx, st, &action.uses, target).is_some() {
                return None;
            }
            Takes::Any(match target {
                Some(t) => swap_removal_side(ctx, st, action, t),
                None => omen_side,
            })
        }
        Effect::Desecrate => {
            let full = match omen_side {
                Some(side) => st.free(side) == 0,
                None => SIDES.into_iter().all(|side| st.free(side) == 0),
            };
            if !full {
                return None;
            }
            Takes::Any(omen_side)
        }
        _ => return None,
    };
    let risk = at_risk(st, rule);
    let marks: Vec<BenchMark> = risk
        .iter()
        .filter_map(|&i| {
            let m = &st.mods[i];
            m.mark.map(|mark| BenchMark {
                kind: mark.kind,
                side: side_of(m.side),
                currency: mark.currency.map(str::to_string),
            })
        })
        .collect();
    if marks.is_empty() {
        return None;
    }
    let odds = if removal_rule(action) == Removal::Whittle {
        Odds::unknown(WHITTLE_BESIDE_MARK)
    } else {
        let removals = if has_omen_change(action, OmenChange::RemoveTwo) {
            2
        } else {
            1
        };
        let forgemark = marks.iter().any(|m| m.kind == MarkKind::Forgemark);
        mark_loss_odds(marks.len(), risk.len(), removals, action.data_backed, forgemark)
    };
    Some(MarkLoss {
        marks,
        of: risk.len(),
        odds,
    })
}

/// The chance that `removals` (one, or two with Omen of Greater Annulment)
/// random takes among `of` modifiers include one of the `marks`, each
/// modifier as likely. The basis names its weakest link first, and with a
/// `forgemark` among them that the simulator's counts are taken to hold for
/// one: which kind of mark its tries used is not recorded.
fn mark_loss_odds(marks: usize, of: usize, removals: usize, swap: bool, forgemark: bool) -> Odds {
    let fact = if swap {
        "swap-removal-takes-mark: not established"
    } else if forgemark {
        "bench-mark-removable: simulator (Craft of Exile 2), not measured in game, on marks of a \
         kind not recorded; taken to hold for a Forgemark"
    } else {
        "bench-mark-removable: simulator (Craft of Exile 2), not measured in game"
    };
    let facts = format!("each as likely (removal-equally-likely: not established; {fact})");
    let (marks, of) = (marks as u64, of as u64);
    if removals == 2 && of >= 2 {
        let pairs = |n: u64| n * n.saturating_sub(1) / 2;
        return Odds::known(
            pairs(of) - pairs(of - marks),
            pairs(of),
            &format!(
                "pairs of modifiers the two removals may take hold a Forgemark or Bloodmark, {facts}"
            ),
        );
    }
    Odds::known(
        marks,
        of,
        &format!("modifiers the removal may take are a Forgemark or Bloodmark, {facts}"),
    )
}

/// The sides one random add of this action can land on: the side omen's,
/// or every side with a free slot under the rarity the item has after the
/// action (a regal makes it Rare). A chaos-style swap also lands where its
/// removal opens a slot.
pub(crate) fn add_sides(ctx: &Ctx, st: &State, action: &ChosenAction) -> Vec<Kind> {
    let after = match action.effect {
        Effect::Upgrade => Some(BpRarity::Rare),
        Effect::Transmute => Some(BpRarity::Magic),
        _ => st.rarity,
    };
    let Some(limits) = after.and_then(|r| ch_data::item_affix_limits(ctx.item, &item_rarity(r)))
    else {
        return Vec::new();
    };
    let swap = action.effect == Effect::Swap;
    let omen_side = action.side.map(kind_of);
    [Kind::Prefix, Kind::Suffix]
        .into_iter()
        .filter(|side| swap || omen_side.is_none_or(|s| s == *side))
        .filter(|side| {
            let free = limits.on(*side) > st.count(*side);
            let opens = swap
                && omen_side.is_none_or(|s| s == *side)
                && st.mods.iter().any(|m| m.side == *side && !m.fractured);
            free || opens
        })
        .collect()
}

fn add_wanted_odds(ctx: &Ctx, st: &State, aims: &[usize], action: &ChosenAction) -> Odds {
    if aims.is_empty() {
        return Odds::certain(false, "no remaining target");
    }
    if action.data_backed {
        let entries = data_entries(ctx.data, &action.uses);
        for &t in aims {
            let target = &ctx.targets[t];
            let tier = entries.iter().find_map(|e| {
                let m = e.essence.matches.get(ctx.variant)?.as_ref()?;
                (m.mod_id == target.mod_id && m.tier <= target.floor).then_some(m.tier)
            });
            if let Some(tier) = tier {
                let add = Odds::certain(
                    true,
                    format!(
                        "{} adds {} at T{tier}{}",
                        action.name,
                        target.mod_id,
                        only_way_added(ctx, action, t)
                    ),
                );
                if let Some(i) = conflict::forced_removal(ctx, st, &action.uses, Some(t)) {
                    let wanted = matches!(st.mods[i].role, Role::Wanted(_));
                    let basis = conflict::forced_basis(ctx, st, &action.uses, i);
                    return add.times(&Odds::certain(!wanted, basis));
                }
                return if is_essence_swap(action) {
                    let side = swap_removal_side(ctx, st, action, t);
                    let removal =
                        with_crystallisation_note(removal_odds(st, side, Removal::Random), action);
                    // A removal that may take a target: the route chance
                    // follows that miss (the side-only recovery loop).
                    let removal = match removal.percent() {
                        Some(p) if p < 100.0 => with_basis_note(
                            removal,
                            if side.is_some() {
                                SWAP_MISS_FULL_SIDE
                            } else {
                                SWAP_MISS
                            },
                        ),
                        _ => removal,
                    };
                    let removal =
                        if crate::state_order::essence_desecrated_take(ctx, st, action, t).is_some() {
                            with_basis_note(removal, SWAP_TAKES_DESECRATED)
                        } else {
                            removal
                        };
                    add.times(&removal)
                } else if action.removes {
                    add.times(&removal_chance(st, action))
                } else {
                    add
                };
            }
        }
        return Odds::certain(
            false,
            format!("{} adds no remaining target at its floor", action.name),
        );
    }
    match action.effect {
        Effect::Add | Effect::Augment | Effect::Transmute | Effect::Upgrade | Effect::Swap => {
            let sides = add_sides(ctx, st, action);
            // The catalyst's favour (docs/models/crafting-slots-spec.md,
            // "Catalysing Exaltation in state order"), where it is known.
            let favour = catalysing::favour(ctx, st, action, aims);
            let tag = match &favour {
                Some(Ok(c)) => Some(c.tag),
                _ => None,
            };
            let level = action.min_modifier_level;
            let add = add_chance_favoured(ctx, st, aims, &sides, level, tag);
            let add = if has_omen_change(action, OmenChange::AddTwo) {
                with_basis_note(add, "for each of the two modifiers added")
            } else {
                add
            };
            let add = match &favour {
                Some(Ok(c)) => with_basis_note(add, &favour_note(c)),
                Some(Err(why)) => with_note(add, &format!("{CATALYST_NOTE}: {}", why.words())),
                None => add,
            };
            if action.effect != Effect::Swap {
                add
            } else if crate::reroll::only_fractured(st) {
                // A lone fractured modifier: the Chaos Orb adds and removes
                // nothing, so its odds are the add's alone.
                with_basis_note(add, crate::reroll::ONLY_FRACTURED_ADDS)
            } else {
                add.times(&removal_chance(st, action))
            }
        }
        Effect::Alchemy => Odds::unknown(ALCHEMY_UNKNOWN),
        other => Odds::unknown(format!("{other:?} adds no random modifier")),
    }
}

/// The odds basis note of a slam whose catalyst's favour is counted.
fn favour_note(c: &CatalystUse) -> String {
    let elsewhere = c
        .counted_elsewhere()
        .map_or(String::new(), |note| format!(" ({note})"));
    format!(
        "{} to {}% quality, {}{elsewhere}, every modifier of its `{}` tag weighing \
         {CATALYST_FAVOUR} times (Omen of Catalysing Exaltation; catalysing-favour and \
         catalyst-quality-per-use, simulator (Craft of Exile 2), not measured in game)",
        c.name,
        c.quality,
        c.average(),
        c.tag
    )
}

/// [`with_basis_note`], and after the reason of unknown odds too.
fn with_note(odds: Odds, note: &str) -> Odds {
    match odds {
        Odds::Unknown { reason } => Odds::unknown(format!("{reason}; {note}")),
        known => with_basis_note(known, note),
    }
}

pub(crate) fn with_basis_note(odds: Odds, note: &str) -> Odds {
    match odds {
        Odds::Known {
            percent,
            hits,
            total,
            basis,
            weights,
        } => Odds::Known {
            percent,
            hits,
            total,
            basis: format!("{basis}, {note}"),
            weights,
        },
        unknown => unknown,
    }
}

/// The chance one random add on `sides` rolls any of `aims` at its floor:
/// the aims' counting weight over the pool's. The pool and the weight
/// rules are `ch-data`'s (`ClassData::add_pool`, `Pool::odds`), widened to
/// several targets: certain, weights aside, when the pool's exclusions
/// leave only aims whose every tier counts, and certain not to hit when
/// they leave every aim out and the weights cannot say so; unknown when a
/// tier in the pool has no real weight (`Pool::unweighed`). A Forgemark or
/// Bloodmark on the item takes its slot and excludes no family, and the
/// basis says so.
pub(crate) fn add_chance(
    ctx: &Ctx,
    st: &State,
    aims: &[usize],
    sides: &[Kind],
    min_modifier_level: Option<u32>,
) -> Odds {
    add_chance_favoured(ctx, st, aims, sides, min_modifier_level, None)
}

/// [`add_chance`] with a catalyst's favour: every modifier in the pool with
/// `favoured`, its tag, weighs [`CATALYST_FAVOUR`] times. What the pool's
/// shape alone settles stays certain.
pub(crate) fn add_chance_favoured(
    ctx: &Ctx,
    st: &State,
    aims: &[usize],
    sides: &[Kind],
    min_modifier_level: Option<u32>,
    favoured: Option<&str>,
) -> Odds {
    let odds = pool_chance(ctx, st, aims, sides, min_modifier_level, favoured);
    if st.mods.iter().any(|m| m.mark.is_some()) {
        with_basis_note(odds, MARK_NO_FAMILY)
    } else {
        odds
    }
}

/// `pool` with the modifiers of the tag `favoured` weighing
/// [`CATALYST_FAVOUR`] times.
fn favour_tag<'p>(ctx: &Ctx, pool: Pool<'p>, favoured: Option<&str>) -> Pool<'p> {
    let Some(tag) = favoured else {
        return pool;
    };
    let has = |id: &str| {
        let m = ctx.data.find_mod(id);
        m.is_some_and(|m| m.tags.iter().any(|t| t == tag))
    };
    pool.favouring(CATALYST_FAVOUR, has)
}

fn pool_chance(
    ctx: &Ctx,
    st: &State,
    aims: &[usize],
    sides: &[Kind],
    min_modifier_level: Option<u32>,
    favoured: Option<&str>,
) -> Odds {
    let spawn = matches!(
        ctx.data.page(ctx.variant).map(|p| p.weights.normal),
        Some(WeightBasis::Spawn)
    );
    let no_spawn = || {
        Odds::unknown(format!(
            "{} `{}` has no established spawn weights",
            ctx.data.class, ctx.variant
        ))
    };
    if aims
        .iter()
        .any(|&t| ctx.targets[t].section == Some(Section::Desecrated))
    {
        return Odds::unknown("a desecrated modifier has no established weight");
    }
    if let Some(level) = min_modifier_level {
        if ctx.item_level < level {
            return Odds::unknown(format!(
                "item level {} is below the minimum modifier level {level}",
                ctx.item_level
            ));
        }
    }
    let mut families: Vec<String> = Vec::new();
    // A projected filler takes its slot and excludes no family; neither does
    // a Forgemark or Bloodmark, which joins no modifier.
    let counted = |m: &&ModInfo| !m.unrevealed && !m.filler && m.mark.is_none();
    for m in st.mods.iter().filter(counted) {
        if m.mod_id.is_none() {
            return Odds::unknown(format!(
                "the modifier `{}` did not join the data",
                m.shown()
            ));
        }
        if let Some(why) = bloodforged::pool_unknown(ctx, m) {
            return Odds::unknown(why);
        }
        families.extend(m.family.iter().cloned());
    }
    if sides.is_empty() {
        return Odds::unknown("no free slot on the allowed side");
    }
    let pool = ctx.data.add_pool(
        ctx.variant,
        ctx.item_level,
        sides,
        &families,
        min_modifier_level,
    );
    let pool = favour_tag(ctx, pool, favoured);
    let floor_of = |id: &str| {
        aims.iter()
            .map(|&t| &ctx.targets[t])
            .find(|t| t.mod_id == id)
            .map(|t| t.floor)
    };
    let only_aims = !pool.entries.is_empty()
        && pool
            .entries
            .iter()
            .all(|e| floor_of(e.id).is_some_and(|floor| e.tiers.iter().all(|x| x.tier <= floor)));
    if only_aims {
        return Odds::certain(true, "the pool holds only targets, each tier counting");
    }
    let no_aim = !pool.entries.iter().any(|e| floor_of(e.id).is_some());
    let left_out = || Odds::certain(false, "no target is in the pool");
    // Without spawn weights a pool still has them when an override gives
    // every tier in it one.
    if !spawn && pool.unweighed().is_some() {
        return if no_aim { left_out() } else { no_spawn() };
    }
    if no_aim && pool.unweighed().is_some() {
        return left_out();
    }
    if let Some(reason) = pool.unweighed() {
        return Odds::unknown(reason);
    }
    let hits = pool
        .entries
        .iter()
        .filter_map(|entry| floor_of(entry.id).map(|floor| entry.weight(Some(floor))))
        .sum();
    pool.share(hits)
}

/// What one random add on `sides` lands, as chances that sum to 1: each of
/// `aims` at its floor or better, and, per side, anything else there (the
/// route chain's filler; docs/models/crafting-slots-spec.md, "Route chance
/// and expected uses"). The pool, the weights and the certainties are
/// [`add_chance_favoured`]'s, split by target and by side: the targets'
/// chances sum to its chance. `Err` with why when the split is not known: its chance is
/// unknown, or the pool has no weights where they decide which target or
/// which side.
pub(crate) struct Draw {
    pub hits: Vec<(usize, f64)>,
    pub misses: Vec<(Kind, f64)>,
}

pub(crate) fn add_draw(
    ctx: &Ctx,
    st: &State,
    aims: &[usize],
    sides: &[Kind],
    min_modifier_level: Option<u32>,
    favoured: Option<&str>,
) -> Result<Draw, String> {
    let chance = match add_chance_favoured(ctx, st, aims, sides, min_modifier_level, favoured) {
        Odds::Unknown { reason } => return Err(reason),
        known => known.percent().unwrap_or(0.0) / 100.0,
    };
    let aims: Vec<usize> = aims
        .iter()
        .copied()
        .filter(|&t| sides.contains(&ctx.targets[t].side))
        .collect();
    // Certain either way, with nothing for the weights to decide.
    if chance >= 1.0 - 1e-12 {
        if let [only] = aims.as_slice() {
            return Ok(Draw {
                hits: vec![(*only, 1.0)],
                misses: Vec::new(),
            });
        }
    }
    if chance <= 1e-12 {
        if let [only] = sides {
            return Ok(Draw {
                hits: Vec::new(),
                misses: vec![(*only, 1.0)],
            });
        }
    }
    let families: Vec<String> = st
        .mods
        .iter()
        .filter(|m| !m.unrevealed && !m.filler)
        .flat_map(|m| m.family.iter().cloned())
        .collect();
    let pool = ctx.data.add_pool(
        ctx.variant,
        ctx.item_level,
        sides,
        &families,
        min_modifier_level,
    );
    let pool = favour_tag(ctx, pool, favoured);
    if let Some(reason) = pool.unweighed() {
        return Err(format!(
            "{reason}, and the weights decide which target or which side an add lands on"
        ));
    }
    let total: u64 = pool.entries.iter().map(|e| e.weight(None)).sum();
    if total == 0 {
        return Err("the add's pool has no weight".to_string());
    }
    let mut hits = Vec::new();
    let mut side_hits: Vec<(Kind, u64)> = Vec::new();
    for &t in &aims {
        let target = &ctx.targets[t];
        let w: u64 = pool
            .entries
            .iter()
            .filter(|e| e.id == target.mod_id)
            .map(|e| e.weight(Some(target.floor)))
            .sum();
        if w > 0 {
            hits.push((t, w as f64 / total as f64));
            side_hits.push((target.side, w));
        }
    }
    let mut misses = Vec::new();
    for &side in sides {
        let on_side: u64 = pool
            .entries
            .iter()
            .filter(|e| e.kind == side)
            .map(|e| e.weight(None))
            .sum();
        let aimed: u64 = side_hits
            .iter()
            .filter(|(s, _)| *s == side)
            .map(|(_, w)| w)
            .sum();
        let other = on_side.saturating_sub(aimed);
        if other > 0 {
            misses.push((side, other as f64 / total as f64));
        }
    }
    Ok(Draw { hits, misses })
}

/// A target's add odds on its own side, slots aside: what "hardest"
/// compares.
pub(crate) fn target_difficulty(ctx: &Ctx, st: &State, t: usize) -> Option<f64> {
    add_chance(ctx, st, &[t], &[ctx.targets[t].side], None).percent()
}

#[cfg(test)]
mod tests {
    use crate::{Engine, Odds, Target};
    use std::path::{Path, PathBuf};

    fn items_path(rel: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/items")
            .join(rel)
    }

    /// The basis of the first step `blueprint` (`tests/items/<file>`) plans
    /// on the item (`tests/items/<item>`); panics on unknown odds.
    fn first_basis(file: &str, blueprint: &str, item: &str, targets: &[(&str, u32)]) -> String {
        let engine = Engine::load(&[items_path(file)]).unwrap();
        let text = std::fs::read_to_string(items_path(item)).unwrap();
        let item = ch_item::parse(&text.replace("\r\n", "\n")).unwrap();
        let targets: Vec<Target> = targets
            .iter()
            .map(|(id, floor)| Target::new(*id, Some(*floor)))
            .collect();
        let plan = engine.plan(&item, &targets, &[]).unwrap();
        let route = plan
            .routes
            .iter()
            .find(|r| r.blueprint == blueprint)
            .unwrap_or_else(|| panic!("{blueprint} has no route"));
        match &route.steps[0].odds {
            Some(Odds::Known { basis, .. }) => basis.clone(),
            other => panic!("expected known odds, got {other:?}"),
        }
    }

    const RING: [(&str, u32); 4] = [
        ("prefix-to-maximum-mana", 5),
        ("prefix-to-maximum-life", 4),
        ("prefix-to-accuracy-rating", 3),
        ("suffix-to-fire-resistance", 5),
    ];

    /// A reveal whose ordinary target counts rests on the weights the prefix
    /// exalt of the same ring counts, so its basis carries the exalt's words
    /// for them, with and without an exclusive pool.
    #[test]
    fn a_reveal_of_an_ordinary_target_says_where_its_weights_come_from() {
        let exalt = first_basis(
            "reveal-odds/test-prefix-exalt.toml",
            "test-prefix-exalt",
            "lord-omen/ring-2p1s.txt",
            &RING,
        );
        assert!(
            exalt.contains("pre-1.0 weights from poe2db fetched 20"),
            "{exalt}"
        );
        let reveal = |item| first_basis("reveal-odds/test-reveal.toml", "test-reveal", item, &RING);
        let with_pool = reveal("reveal-odds/ring-unrevealed-prefix.txt");
        assert!(with_pool.contains(&exalt), "{with_pool}\nlacks\n{exalt}");
        // At item level 64 the pool, and so the count, is another.
        let without = reveal("reveal-odds/ring-unrevealed-prefix-level-64.txt");
        assert!(
            without.contains("pre-1.0 weights from poe2db fetched 20"),
            "{without}"
        );
    }

    /// The simulator tried Whittling beside each Erasure omen: a whittle kept
    /// to the prefixes and one kept to the suffixes rest on the same result
    /// and say so in the same words.
    #[test]
    fn a_whittle_kept_to_either_side_names_the_simulator_result() {
        let first = |text: &str, targets: [(&str, u32); 3]| {
            let item = ch_item::parse(text).unwrap();
            let targets = targets.map(|(id, tier)| Target::new(id, Some(tier)));
            let plan = Engine::shipped().unwrap().plan(&item, &targets, &[]).unwrap();
            let route = plan
                .routes
                .iter()
                .find(|r| r.blueprint == "rare-clean-then-slam")
                .unwrap_or_else(|| panic!("no route: {:?}", plan.rejected));
            let step = &route.steps[0];
            match &step.odds {
                Some(Odds::Known { basis, .. }) => {
                    (step.action.as_ref().unwrap().omens.clone(), basis.clone())
                }
                other => panic!("expected known odds, got {other:?}"),
            }
        };
        let read = |rel| std::fs::read_to_string(items_path(rel)).unwrap().replace("\r\n", "\n");
        let (omens, says) = first(
            &read("whittle-erasure/ring-suffix-lowest.txt"),
            [
                ("prefix-to-maximum-mana", 5),
                ("prefix-to-maximum-life", 4),
                ("suffix-to-fire-resistance", 8),
            ],
        );
        assert_eq!(omens, ["omen-of-whittling", "omen-of-sinistral-erasure"]);
        assert!(says.contains(super::WHITTLE_KEPT_TO_SIDE), "{says}");
        // The other side: throwaways on the full suffixes, one of them that
        // side's lowest, and a lower prefix.
        let mut ring = read("limits/ring-swap-safe.txt");
        for (was, now) in [
            ("\"Chalybeous\" (Tier: 4) — Mana", "\"Hale\" (Tier: 8) — Life"),
            ("+110(105-124) to maximum Mana", "+14(10-19) to maximum Life"),
            ("\"of the Thunderhead\" (Tier: 5)", "\"of the Maelstrom\" (Tier: 3)"),
            ("+23(21-25)% to Lightning", "+33(31-35)% to Lightning"),
        ] {
            assert!(ring.contains(was), "{was}: {ring}");
            ring = ring.replace(was, now);
        }
        let (omens, says) = first(
            &ring,
            [
                ("prefix-to-maximum-life", 8),
                ("suffix-to-fire-resistance", 4),
                ("suffix-to-chaos-resistance", 5),
            ],
        );
        assert_eq!(omens, ["omen-of-whittling", "omen-of-dextral-erasure"]);
        assert!(says.contains(super::WHITTLE_KEPT_TO_SIDE), "{says}");
    }

    /// With only an exclusive target no spawn weight is counted, so none is
    /// named.
    #[test]
    fn a_reveal_of_an_exclusive_target_names_no_weights() {
        let basis = first_basis(
            "reveal-odds/test-reveal.toml",
            "test-reveal",
            "last-desecration/belt-unrevealed.txt",
            &[(
                "desecrated-prefix-chance-for-charms-you-use-to-not-consume-charges",
                1,
            )],
        );
        assert!(basis.contains("exclusive-weights-unknown"), "{basis}");
        assert!(!basis.contains("poe2db"), "{basis}");
    }
}
