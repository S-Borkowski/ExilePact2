//! The resistance fluxes under the 1.0 rules
//! (docs/models/crafting-slots-spec.md, `flux-one-random`): a flux converts
//! one matching resistance modifier, picked at random, to its own type, and
//! cannot make a second modifier of that type.
//!
//! The odds here are of which modifier is converted. How a flux maps the old
//! modifier's tier to the new one's is not established, so every basis says
//! that the tier is not counted.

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

/// The match a hit turns into the flux's target: the first, in the item's
/// order, that is not a target, not fractured and not unrevealed; `None`
/// when there is none (the flux could only turn a target, or a fractured
/// resistance it does not alter).
pub(crate) fn turned(st: &State, currency: &str) -> Option<usize> {
    let spec = flux_spec(currency)?;
    matches(st, spec).into_iter().find(|&i| {
        let m = &st.mods[i];
        !m.fractured && !m.unrevealed && !matches!(m.role, Role::Wanted(_))
    })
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
    let tier = format!(
        "whether it lands at T{} or better is not counted: how a flux maps tiers is not established",
        ctx.targets[aim].floor
    );
    let many = matching.len();
    if many == 0 {
        return Odds::unknown(format!(
            "no resistance {} converts is on the item yet",
            action.name
        ));
    }
    if spare == 0 {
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
    Odds::known(
        spare as u64,
        many as u64,
        &format!(
            "resistances {} converts are no target, each as likely: simulator (Craft of Exile 2), \
             not measured in game; {tier}",
            action.name
        ),
    )
}
