//! The conflict values (docs/models/crafting-slots-spec.md, "Swap currency
//! and modifier conflicts"): one per swap kind, each with how it is known,
//! and every shipped one `refused`.

use std::collections::HashSet;

use ch_blueprint::catalogue::{
    conflict_value, Conflict, ConflictScope, ConflictValue, SwapKind, NOT_ESTABLISHED,
    SIMULATOR_LABEL, SWAP_CONFLICTS,
};

#[test]
fn shipped_conflict_values_are_all_refused() {
    // Refused until an in-game check says otherwise: flipping one is a
    // change this test must be edited for, with the fact relabelled.
    for c in SWAP_CONFLICTS {
        assert_eq!(c.value, Conflict::Refused, "{c:?}");
        assert_eq!(c.fact, "swap-family-refused", "{c:?}");
        assert_eq!(c.label, SIMULATOR_LABEL, "{c:?}");
        assert!(NOT_ESTABLISHED.contains(&c.fact), "{c:?}");
        assert!(c.source.contains("craftofexile.com") && !c.source.contains("://"), "{c:?}");
        assert!(c.date.starts_with("2026-") && c.date.len() == 10, "{c:?}");
        assert!(!c.tries.is_empty(), "{c:?}");
    }
    // One value per kind, and no single currency overrides its kind.
    let mut kinds = HashSet::new();
    for c in SWAP_CONFLICTS {
        match c.scope {
            ConflictScope::Kind(k) => assert!(kinds.insert(k), "{k:?} twice"),
            ConflictScope::Currency(id) => panic!("a shipped override for `{id}`"),
        }
    }
    assert_eq!(kinds.len(), SwapKind::ALL.len());
    // Every swap kind reads its value, and no other currency has one.
    for id in [
        "perfect-essence-of-battle",
        "essence-of-hysteria",
        "essence-of-the-breach",
        "essence-of-the-sanguar",
        "bloodbound-essence",
        "transcendent-alloy",
        "diluted-liquid-guilt",
        "potent-liquid-contempt",
    ] {
        let found = conflict_value(&[], id).unwrap_or_else(|| panic!("{id} has no value"));
        assert_eq!(found.value, Conflict::Refused, "{id}");
    }
    for id in ["greater-essence-of-abrasion", "essence-of-the-body", "chaos-orb", "exalted-orb"] {
        assert!(conflict_value(&[], id).is_none(), "{id}");
    }
}

/// The two essences of the game's patch 1.0.1 are corrupted ones by our
/// reading of their text: no try behind the kind's value used either, so it
/// says so.
#[test]
fn the_corrupted_essences_value_says_which_were_not_tried() {
    for id in ["essence-of-the-sanguar", "bloodbound-essence"] {
        assert_eq!(SwapKind::of(id), Some(SwapKind::CorruptedEssence), "{id}");
    }
    let tries = conflict_value(&[], "bloodbound-essence").unwrap().tries;
    assert!(tries.contains("Essence of the Sanguar and Bloodbound Essence were not tried"), "{tries}");
    // Ids of nearly the same shape are what they were.
    for id in ["essence-of-sanguar", "greater-essence-of-the-sanguar", "bloodbound-essences"] {
        assert_eq!(SwapKind::of(id), None, "{id}");
    }
}

static FORCED_ESSENCES: [ConflictValue; 1] = [ConflictValue {
    scope: ConflictScope::Kind(SwapKind::CorruptedEssence),
    value: Conflict::Forced,
    fact: "swap-family-refused",
    label: "a test's value",
    source: "this test",
    date: "2026-12-18",
    tries: "none",
}];

static ONE_ALLOY_FORCED: [ConflictValue; 1] = [ConflictValue {
    scope: ConflictScope::Currency("swift-alloy"),
    value: Conflict::Forced,
    fact: "swap-family-refused",
    label: "a test's value",
    source: "this test",
    date: "2026-12-18",
    tries: "none",
}];

#[test]
fn a_supplied_value_overrides_its_kind_or_one_currency() {
    let value = |table: &'static [ConflictValue], id: &str| conflict_value(table, id).map(|c| c.value);
    assert_eq!(value(&FORCED_ESSENCES, "essence-of-hysteria"), Some(Conflict::Forced));
    // Another kind keeps its shipped value.
    assert_eq!(value(&FORCED_ESSENCES, "perfect-essence-of-battle"), Some(Conflict::Refused));
    // A currency's own value beats its kind's; the kind's others keep theirs.
    assert_eq!(value(&ONE_ALLOY_FORCED, "swift-alloy"), Some(Conflict::Forced));
    assert_eq!(value(&ONE_ALLOY_FORCED, "adaptive-alloy"), Some(Conflict::Refused));
}
