//! The Fracturing Orb under the 1.0 rules, and the modifiers that arrive
//! fractured (docs/models/crafting-slots-spec.md: `fracture-four-mods`,
//! `breach-contempt-fractured-crafted`).
//!
//! The orb works on an item with no fractured modifier and at least four it
//! can fracture. A desecrated modifier is not one of them (documented);
//! neither, as the routes count, is an unrevealed one, and whether those
//! count is not established. The Mark of the Abyssal Lord is an ordinary
//! modifier to the orb: it counts and may be picked
//! (`abyss-mark-fracturable`, a simulator reading). A Forgemark or
//! Bloodmark is another thing: the orb never picks one (a simulator
//! reading) and, as the routes count, it is none of the four, by GGG's text
//! and the owner's decision of 2026-12-22 (`bench-mark-unfracturable`).
//!
//! [`Engine::fracture_gamble`] reads the orb on an item as a gamble (the
//! pool, the targets in it with their shares, the chance and what is left
//! out) from these same functions; its odds rest on
//! `fracture-equally-likely`, a simulator reading.

use ch_blueprint::catalogue::PERMANENT_CRAFTED;
use ch_data::{same_lines, Kind, Odds};
use ch_item::{Item, Rarity};
use serde::Serialize;

use crate::catalogue::data_entries;
use crate::context::{side_word, Ctx, ModInfo, Refusal, Role, State, Target};
use crate::engine::Engine;

/// The fracturable modifiers a Fracturing Orb needs on the item.
const NEEDED: usize = 4;

/// Whether one of the items `ids` names adds this modifier: its lines are
/// the data's for it, values aside.
pub(crate) fn added_by(ctx: &Ctx, ids: &[&str], m: &ModInfo) -> bool {
    !m.templates.is_empty()
        && ids
            .iter()
            .flat_map(|id| data_entries(ctx.data, id))
            .any(|e| same_lines(&e.essence.lines, &m.templates))
}

/// Whether the orb counts this modifier towards its four and may pick it:
/// not fractured, desecrated or unrevealed. The Mark of the Abyssal Lord is
/// one it may pick (`abyss-mark-fracturable`); a Forgemark or Bloodmark is
/// not, and is not counted either (`bench-mark-unfracturable`).
fn can_fracture(m: &ModInfo) -> bool {
    !m.fractured && !m.desecrated && !m.unrevealed && m.mark.is_none()
}

/// The modifiers that count towards the orb's four and that it may pick.
pub(crate) fn fracturable(st: &State) -> Vec<&ModInfo> {
    st.mods.iter().filter(|m| can_fracture(m)).collect()
}

/// What on the item the orb leaves out, in words, each with how that is
/// known; empty when every modifier counts.
fn left_out(st: &State) -> Vec<&'static str> {
    let has = |f: &dyn Fn(&ModInfo) -> bool| st.mods.iter().any(f);
    let mut words = Vec::new();
    if has(&|m| m.desecrated && !m.unrevealed) {
        words.push(
            "the desecrated modifier left out: it cannot be fractured, and that it does not count \
             is not established (fracture-count-excludes-unfracturable)",
        );
    }
    if has(&|m| m.unrevealed) {
        words.push(
            "the unrevealed modifier left out: simulator (Craft of Exile 2), not measured in game \
             (unrevealed-unfracturable), and that it does not count is not established \
             (fracture-count-excludes-unfracturable)",
        );
    }
    if has(&|m| m.mark.is_some()) {
        words.push(
            "the Forgemark or Bloodmark left out: the orb never picks one, simulator (Craft of \
             Exile 2), not measured in game (bench-mark-unfracturable), and it is not counted \
             because GGG's text asks for modifiers the orb can fracture, though the simulator \
             counts it",
        );
    }
    words
}

/// Why a Fracturing Orb cannot be used on the item, if it cannot.
pub(crate) fn orb_unfit(st: &State) -> Option<String> {
    if let Some(m) = st.mods.iter().find(|m| m.fractured) {
        return Some(format!(
            "a Fracturing Orb needs an item with no fractured modifier, and `{}` is fractured",
            m.shown()
        ));
    }
    let count = fracturable(st).len();
    if count >= NEEDED {
        return None;
    }
    let mut why = format!(
        "a Fracturing Orb needs at least {NEEDED} modifiers it can fracture, and the item has {count}"
    );
    for words in left_out(st) {
        why.push_str("; ");
        why.push_str(words);
    }
    Some(why)
}

/// The chaos reroll's `fracture_fits` (docs/models/crafting-slots-spec.md,
/// "Chaos reroll"): the orb fits a rare item ([`orb_unfit`]) and a target is
/// among the modifiers it may pick. `Err` with why otherwise.
pub(crate) fn fracture_fits(st: &State) -> Result<(), String> {
    if st.rarity != Some(ch_blueprint::Rarity::Rare) {
        return Err("a Fracturing Orb needs a rare item".to_string());
    }
    if let Some(why) = orb_unfit(st) {
        return Err(why);
    }
    if first_target(st).is_none() {
        return Err("no target among the modifiers a Fracturing Orb can fracture".to_string());
    }
    Ok(())
}

/// The position in `st.mods` of the first target, in the item's order,
/// among the modifiers the orb may pick: what its hit fractures in a
/// route's projection.
pub(crate) fn first_target(st: &State) -> Option<usize> {
    st.mods
        .iter()
        .position(|m| can_fracture(m) && matches!(m.role, Role::Wanted(_)))
}

/// The orb's odds: the targets among the modifiers it may pick, each as
/// likely ("random" in the documented text), the Mark of the Abyssal Lord
/// among them where the item holds it.
pub(crate) fn fracture_odds(st: &State) -> Odds {
    let pool = fracturable(st);
    if pool.is_empty() {
        return Odds::unknown("no modifier the orb can fracture");
    }
    let hits = pool
        .iter()
        .filter(|m| matches!(m.role, Role::Wanted(_)))
        .count();
    let notes: String = left_out(st)
        .iter()
        .map(|words| format!(", {words}"))
        .collect();
    if hits == pool.len() {
        return Odds::certain(
            true,
            format!("every modifier the orb can fracture is a target{notes}"),
        );
    }
    Odds::known(
        hits as u64,
        pool.len() as u64,
        &format!("modifiers the orb can fracture are targets{notes}"),
    )
}

/// One target among the modifiers a Fracturing Orb may pick
/// ([`FractureGamble::targets`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GambleTarget {
    /// The data modifier id of the target.
    pub mod_id: String,
    /// The modifier as the item shows it.
    pub text: String,
    /// Its own share of the pick: one over the pool, each modifier as
    /// likely (`fracture-equally-likely`); unknown when [`FractureGamble::odds`]
    /// is.
    pub odds: Odds,
}

/// A Fracturing Orb on the item as it stands, read as a gamble: what it may
/// pick, which of those are targets, and the chance it fractures one
/// ([`Engine::fracture_gamble`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FractureGamble {
    /// How many modifiers the orb may pick: the pool its odds are over.
    pub pool: usize,
    /// The targets in the pool, in the item's order, each with its share.
    pub targets: Vec<GambleTarget>,
    /// The modifiers in the pool that are no target, as the item shows
    /// them: what a miss fractures for good.
    pub others: Vec<String>,
    /// The chance the orb fractures a target: the targets over the pool,
    /// certain when every one is a target; unknown only when the pool is
    /// empty, which an item the orb fits never has.
    pub odds: Odds,
    /// What on the item the pool leaves out, in words, each with how that
    /// is known; empty when every modifier counts.
    pub left_out: Vec<String>,
}

impl Engine {
    /// The Fracturing Orb on the item as a gamble, when it fits: a rare
    /// item with no fractured modifier, at least four it can fracture and a
    /// target among them (the chaos reroll's `fracture_fits`). `None`
    /// otherwise. Refuses what [`Engine::plan`] refuses. Whether a route
    /// begins with the orb is the plan's to say (a blocked orb, a target
    /// that does not fit its side); this reads the orb alone.
    pub fn fracture_gamble(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
    ) -> Result<Option<FractureGamble>, Refusal> {
        let ctx = Ctx::new(item, targets, blocked, self.conflicts())?;
        let st = State::new(item, &ctx.targets);
        if fracture_fits(&st).is_err() {
            return Ok(None);
        }
        let pool = fracturable(&st);
        let odds = fracture_odds(&st);
        // Each modifier in the pool as likely: one over the pool, or unknown
        // for the same reason as the whole.
        let share = match &odds {
            Odds::Unknown { reason } => Odds::unknown(reason.clone()),
            _ => Odds::known(1, pool.len() as u64, "modifiers the orb can fracture"),
        };
        let targets = pool
            .iter()
            .filter_map(|m| match m.role {
                Role::Wanted(t) => Some(GambleTarget {
                    mod_id: ctx.targets[t].mod_id.clone(),
                    text: m.shown(),
                    odds: share.clone(),
                }),
                _ => None,
            })
            .collect();
        let others = pool
            .iter()
            .filter(|m| !matches!(m.role, Role::Wanted(_)))
            .map(|m| m.shown())
            .collect();
        Ok(Some(FractureGamble {
            pool: pool.len(),
            targets,
            others,
            odds,
            left_out: left_out(&st)
                .into_iter()
                .map(str::to_string)
                .collect(),
        }))
    }
}

/// The item's crafted modifier that nothing removes: fractured, and marked
/// crafted or with the lines of one that arrives so (how the game writes it
/// is not established, so either is read). An item holds one crafted
/// modifier, so with this one on it no crafted currency fits.
pub(crate) fn permanent_crafted<'a>(ctx: &Ctx, st: &'a State) -> Option<&'a ModInfo> {
    st.mods
        .iter()
        .find(|m| m.fractured && (m.crafted || added_by(ctx, PERMANENT_CRAFTED, m)))
}

/// Why the targets leave `currency` no slot: its modifier arrives fractured
/// on one side only (Essence of the Breach's, a prefix) and keeps a slot of
/// it for good, and the targets on that side need every slot a rare item
/// has. `None` for any other currency, and for Liquid Contempt, whose side is
/// not known and which allows one modifier more on the other.
pub(crate) fn no_room_beside(ctx: &Ctx, currency: &str) -> Option<String> {
    if !PERMANENT_CRAFTED.contains(&currency) {
        return None;
    }
    let entries = data_entries(ctx.data, currency);
    let first = entries.first()?;
    let side: Kind = first.essence.kind;
    if entries.iter().any(|e| e.essence.kind != side) {
        return None;
    }
    let slots = ch_data::item_affix_limits(ctx.item, &Rarity::Rare)?.on(side);
    let targets = ctx.targets.iter().filter(|t| t.side == side).count();
    (targets + 1 > slots).then(|| {
        format!(
            "{} keeps a {} slot for good, which leaves {} for {targets} targets",
            first.essence.name,
            side_word(side),
            slots.saturating_sub(1)
        )
    })
}

/// Whether `m` is the modifier `currency` adds and adds fractured.
pub(crate) fn arrives_fractured(ctx: &Ctx, currency: &str, m: &ModInfo) -> bool {
    PERMANENT_CRAFTED.contains(&currency) && added_by(ctx, &[currency], m)
}

/// Every one of `currencies` adds a modifier that arrives fractured, and one
/// of those modifiers is on the item already: the step that uses them is
/// done.
pub(crate) fn already_placed<'a>(
    ctx: &Ctx,
    st: &'a State,
    currencies: &[&str],
) -> Option<&'a ModInfo> {
    if currencies.is_empty() || !currencies.iter().all(|c| PERMANENT_CRAFTED.contains(c)) {
        return None;
    }
    st.mods.iter().find(|m| added_by(ctx, currencies, m))
}
