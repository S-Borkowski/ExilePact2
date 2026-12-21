//! The resistance fluxes under the 1.0 rules
//! (docs/models/crafting-slots-spec.md, `flux-one-random`): a flux converts
//! one matching resistance modifier, picked at random, to its own type, and
//! cannot make a second modifier of that type.
//!
//! The odds here are of which modifier is converted. A Void Flux on cold
//! resistances of a known tier also counts the chaos tier each becomes
//! (`void-flux-cold-tiers`, simulator (Craft of Exile 2), not measured in
//! game): a match that lands below the target's floor is no hit. For every
//! other flux and source no mapping is recorded, and the basis says the tier
//! is not counted.

use ch_blueprint::catalogue::{flux_spec, FluxSpec, Resistance};
use ch_data::Odds;

use crate::context::{Ctx, ModInfo, Role, State};
use crate::route::ChosenAction;

/// The data family of the plain modifier of a resistance.
fn family(resistance: Resistance) -> &'static str {
    match resistance {
        Resistance::Fire => "FireResistance",
        Resistance::Cold => "ColdResistance",
        Resistance::Lightning => "LightningResistance",
        Resistance::Chaos => "ChaosResistance",
    }
}

fn word(resistance: Resistance) -> &'static str {
    match resistance {
        Resistance::Fire => "fire",
        Resistance::Cold => "cold",
        Resistance::Lightning => "lightning",
        Resistance::Chaos => "chaos",
    }
}

/// The plain resistance a modifier is; `None` for any other.
fn plain(families: &[String]) -> Option<Resistance> {
    let [only] = families else {
        return None;
    };
    [
        Resistance::Fire,
        Resistance::Cold,
        Resistance::Lightning,
        Resistance::Chaos,
    ]
    .into_iter()
    .find(|r| family(*r) == only)
}

/// The resistances a modifier of several gives: the desecrated hybrids with
/// chaos, and the one to all elemental resistances. Whether a flux counts
/// such a modifier is not established.
fn several(families: &[String]) -> &'static [Resistance] {
    use Resistance::*;
    for f in families {
        match f.as_str() {
            "AllResistances" => return &[Fire, Cold, Lightning],
            "FireAndChaosDamageResistance" => return &[Fire, Chaos],
            "ColdAndChaosDamageResistance" => return &[Cold, Chaos],
            "LightningAndChaosDamageResistance" => return &[Lightning, Chaos],
            _ => {}
        }
    }
    &[]
}

/// Why a flux has nothing it can convert on the item: a modifier of its own
/// type is there. `None` for another currency, or when there is none.
pub(crate) fn own_type_on(st: &State, currency: &str) -> Option<String> {
    let spec = flux_spec(currency)?;
    let own = st
        .mods
        .iter()
        .find(|m| plain(&m.family) == Some(spec.makes))?;
    Some(format!(
        "`{}` is on the item, and a flux cannot make a second {} resistance modifier",
        named(own),
        word(spec.makes)
    ))
}

/// The words every basis of the Void Flux's tier mapping names it by.
const VOID_COLD_TIERS: &str =
    "void-flux-cold-tiers: simulator (Craft of Exile 2), not measured in game";

/// The chaos resistance tier a Void Flux makes of a cold resistance of
/// `cold` (`void-flux-cold-tiers`: the simulator's 20 tries for each of the
/// eight cold tiers); `None` for a tier outside them.
fn void_cold_tier(cold: u32) -> Option<u32> {
    match cold {
        8 => Some(6),
        7 => Some(5),
        6 => Some(4),
        5 | 4 => Some(3),
        3 | 2 => Some(2),
        1 => Some(1),
        _ => None,
    }
}

/// The matches a flux may turn into a target: not a target, not fractured,
/// not unrevealed, by position in `st.mods`, in the item's order.
fn spare(st: &State, spec: &FluxSpec) -> Vec<usize> {
    matches(st, spec)
        .into_iter()
        .filter(|&i| {
            let m = &st.mods[i];
            !m.fractured && !m.unrevealed && !matches!(m.role, Role::Wanted(_))
        })
        .collect()
}

/// For a Void Flux whose spare matches are all cold resistances of a known
/// tier, each as (position, cold tier, the chaos tier it becomes), in the
/// item's order (`void-flux-cold-tiers`); `None` for any other flux, or
/// where a spare match is another resistance or of no known tier.
fn mapped(st: &State, spec: &FluxSpec) -> Option<Vec<(usize, u32, u32)>> {
    if spec.makes != Resistance::Chaos {
        return None;
    }
    let spare = spare(st, spec);
    if spare.is_empty() {
        return None;
    }
    spare
        .into_iter()
        .map(|i| {
            let m = &st.mods[i];
            if plain(&m.family) != Some(Resistance::Cold) {
                return None;
            }
            let cold = m.tier?;
            Some((i, cold, void_cold_tier(cold)?))
        })
        .collect()
}

/// The mapping as a basis gives it: "cold T5 becomes chaos T3, cold T7
/// chaos T5 (void-flux-cold-tiers: ...)".
fn mapping_words(tiers: &[(usize, u32, u32)]) -> String {
    let each: Vec<String> = tiers
        .iter()
        .enumerate()
        .map(|(k, (_, cold, chaos))| {
            if k == 0 {
                format!("cold T{cold} becomes chaos T{chaos}")
            } else {
                format!("cold T{cold} chaos T{chaos}")
            }
        })
        .collect();
    format!("{} ({VOID_COLD_TIERS})", each.join(", "))
}

/// Why a Void Flux aimed at `aim` does not fit: every spare match it may
/// turn lands below the target's floor (`void-flux-cold-tiers`). `None`
/// where one reaches it, or where the tier is not counted.
pub(crate) fn below_floor(ctx: &Ctx, st: &State, currency: &str, aim: usize) -> Option<String> {
    let spec = flux_spec(currency)?;
    let floor = ctx.targets[aim].floor;
    let tiers = mapped(st, spec)?;
    if tiers.iter().any(|&(_, _, chaos)| chaos <= floor) {
        return None;
    }
    let best = tiers.iter().map(|&(_, _, chaos)| chaos).min()?;
    Some(format!(
        "it makes chaos T{best} at best, below the target's floor T{floor}: {}",
        mapping_words(&tiers)
    ))
}

/// The tier clause of a flux's basis where its mapping is not recorded:
/// what is missing, worded for the flux and the resistances it would turn.
fn not_counted(st: &State, spec: &FluxSpec, name: &str, floor: u32) -> String {
    let spare = spare(st, spec);
    let lead = format!("whether it lands at T{floor} or better is not counted");
    if spec.makes == Resistance::Chaos {
        if let Some(m) = spare.iter().map(|&i| &st.mods[i]).find(|m| {
            plain(&m.family) == Some(Resistance::Cold)
                && !m.tier.is_some_and(|c| void_cold_tier(c).is_some())
        }) {
            return format!("{lead}: the tier of `{}` is not known", named(m));
        }
    }
    let mut from: Vec<&str> = Vec::new();
    for &i in &spare {
        let r = plain(&st.mods[i].family);
        if spec.makes == Resistance::Chaos && r == Some(Resistance::Cold) {
            continue;
        }
        if let Some(r) = r {
            if !from.contains(&word(r)) {
                from.push(word(r));
            }
        }
    }
    format!(
        "{lead}: how {name} maps the tier of a {} resistance is not recorded",
        from.join(" or ")
    )
}

/// The modifier as a reason names it: its lines, or, for one a state
/// route's projection placed (no lines), its data id.
fn named(m: &ModInfo) -> String {
    match &m.mod_id {
        Some(id) if m.texts.is_empty() => id.clone(),
        _ => m.shown(),
    }
}

/// A modifier that leaves the flux's pick unknown, with why.
fn unclear(spec: &FluxSpec, st: &State) -> Option<String> {
    let touches = |m: &ModInfo| {
        several(&m.family)
            .iter()
            .any(|r| *r == spec.makes || spec.from.contains(r))
    };
    for m in &st.mods {
        if touches(m) {
            return Some(format!(
                "whether a flux counts `{}` is not established",
                m.shown()
            ));
        }
        if m.mod_id.is_none()
            && !m.unrevealed
            && m.templates.iter().any(|t| t.contains("Resistance"))
        {
            return Some(format!(
                "the modifier `{}` did not join the data",
                m.shown()
            ));
        }
        if m.fractured && plain(&m.family).is_some_and(|r| spec.from.contains(&r)) {
            return Some(format!(
                "`{}` is fractured: a flux leaves it unchanged (simulator (Craft of Exile 2), \
                 not measured in game), and whether the flux's pick can fall on it is not \
                 established",
                m.shown()
            ));
        }
    }
    None
}

/// The plain resistance modifiers on the item the flux converts, by
/// position in `st.mods`, fractured and target ones included: its matches
/// (docs/models/crafting-slots-spec.md, "A flux in state order").
fn matches(st: &State, spec: &FluxSpec) -> Vec<usize> {
    st.mods
        .iter()
        .enumerate()
        .filter(|(_, m)| plain(&m.family).is_some_and(|r| spec.from.contains(&r)))
        .map(|(i, _)| i)
        .collect()
}

/// The first of `can` (missing targets, in target order) that is a plain
/// resistance of the flux's own type; `None` for another currency.
pub(crate) fn aim(ctx: &Ctx, currency: &str, can: &[usize]) -> Option<usize> {
    let spec = flux_spec(currency)?;
    can.iter()
        .copied()
        .find(|&t| plain(&ctx.targets[t].family) == Some(spec.makes))
}

/// The match a hit turns into the flux's target `aim`: the first, in the
/// item's order, that is not a target, not fractured and not unrevealed,
/// and, where the Void Flux's tier is counted (`void-flux-cold-tiers`),
/// that reaches the target's floor; `None` when there is none (the flux
/// could only turn a target, a fractured resistance it does not alter, or
/// one it makes below the floor).
pub(crate) fn turned(ctx: &Ctx, st: &State, currency: &str, aim: usize) -> Option<usize> {
    let spec = flux_spec(currency)?;
    let floor = ctx.targets[aim].floor;
    match mapped(st, spec) {
        Some(tiers) => tiers
            .into_iter()
            .find(|&(_, _, chaos)| chaos <= floor)
            .map(|(i, _, _)| i),
        None => spare(st, spec).into_iter().next(),
    }
}

/// What a flux that may turn a target may turn: the positions of the
/// targets among its matches that are not fractured, out of how many such
/// matches. `None` when no target is among them.
pub(crate) fn turn_risk(st: &State, currency: &str) -> Option<(Vec<usize>, usize)> {
    let spec = flux_spec(currency)?;
    let alterable: Vec<usize> = matches(st, spec)
        .into_iter()
        .filter(|&i| !st.mods[i].fractured)
        .collect();
    let targets: Vec<usize> = alterable
        .iter()
        .copied()
        .filter(|&i| matches!(st.mods[i].role, Role::Wanted(_)))
        .collect();
    (!targets.is_empty()).then_some((targets, alterable.len()))
}

/// A flux step's odds: the chance it makes a missing target out of a
/// modifier that is not one.
pub(crate) fn flux_odds(ctx: &Ctx, st: &State, aims: &[usize], action: &ChosenAction) -> Odds {
    let Some(spec) = flux_spec(&action.uses) else {
        return Odds::unknown(format!("what {} converts is not established", action.name));
    };
    let makes = word(spec.makes);
    let Some(&aim) = aims
        .iter()
        .find(|&&t| plain(&ctx.targets[t].family) == Some(spec.makes))
    else {
        return Odds::certain(
            false,
            format!(
                "{} makes {makes} resistance, which no remaining target is",
                action.name
            ),
        );
    };
    if let Some(why) = own_type_on(st, spec.id).or_else(|| unclear(spec, st)) {
        return Odds::unknown(why);
    }
    let matching: Vec<&ModInfo> = st
        .mods
        .iter()
        .filter(|m| plain(&m.family).is_some_and(|r| spec.from.contains(&r)))
        .collect();
    let spare = matching
        .iter()
        .filter(|m| !matches!(m.role, Role::Wanted(_)))
        .count();
    let floor = ctx.targets[aim].floor;
    // The Void Flux on cold resistances of a known tier: the spare matches
    // that reach the floor are the hits (`void-flux-cold-tiers`).
    let tiers = mapped(st, spec);
    let (spare, tier) = match &tiers {
        Some(tiers) => (
            tiers.iter().filter(|&&(_, _, chaos)| chaos <= floor).count(),
            format!("{}; the target's floor is T{floor}", mapping_words(tiers)),
        ),
        None => (spare, not_counted(st, spec, &action.name, floor)),
    };
    let many = matching.len();
    if many == 0 {
        return Odds::unknown(format!(
            "no resistance {} converts is on the item yet",
            action.name
        ));
    }
    if spare == 0 {
        if tiers.is_some() {
            return Odds::certain(
                false,
                format!("{} makes no chaos resistance at the floor: {tier}", action.name),
            );
        }
        return Odds::certain(
            false,
            format!("every resistance {} converts is a target", action.name),
        );
    }
    if many == 1 {
        return Odds::certain(
            true,
            format!(
                "`{}` is the one resistance {} converts; {tier}",
                matching[0].shown(),
                action.name
            ),
        );
    }
    if spare == many {
        return Odds::certain(
            true,
            format!(
                "{} converts one of {many} resistances, none of them a target; {tier}",
                action.name
            ),
        );
    }
    let which = if tiers.is_some() {
        "are no target and reach the floor"
    } else {
        "are no target"
    };
    Odds::known(
        spare as u64,
        many as u64,
        &format!(
            "resistances {} converts {which}, each as likely: simulator (Craft of Exile 2), \
             not measured in game; {tier}",
            action.name
        ),
    )
}
