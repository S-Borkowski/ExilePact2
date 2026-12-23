//! The chaos reroll's keys (docs/models/crafting-slots-spec.md, "Chaos
//! reroll" and "Safe swaps"): the `remove-down` and `reroll` goals, the
//! `unwanted` side rule, the `swap` placeholder and the `fractured` and
//! `fracture_fits` conditions. A state-ordered blueprint takes each where
//! it belongs; everywhere else the validator refuses it, naming why.

use ch_blueprint::{check, Goal, Order, SideRule};

/// A blueprint text with `order` (or none: listed), one start and `steps`.
fn blueprint(order: Option<&str>, start: &str, steps: &str) -> String {
    let order = order
        .map(|o| format!("order = \"{o}\"\nrelies_on = []\n"))
        .unwrap_or_default();
    format!(
        "id = \"case\"\nname = \"Case\"\nclasses = [\"Rings\"]\nsource = \"roadmap\"\n{order}\n[[start]]\n{start}\n\n{steps}"
    )
}

fn errors(text: &str) -> Vec<String> {
    match check("case.toml", text) {
        Ok(_) => Vec::new(),
        Err(list) => list.iter().map(|d| d.to_string()).collect(),
    }
}

/// Every error names `words`, and there is at least one.
fn refused(text: &str, words: &str) {
    let errors = errors(text);
    assert!(
        !errors.is_empty(),
        "taken, should be refused for {words:?}:\n{text}"
    );
    assert!(
        errors.iter().any(|e| e.contains(words)),
        "no error names {words:?}: {errors:?}"
    );
}

const REMOVE_DOWN: &str = r#"[[step]]
id = "remove-down"
say = "Annul down"
goal = "remove-down"
side = "unwanted"

[[step.action]]
currency = "orb-of-annulment"
omens = ["side-omen"]

[[step.action]]
currency = "orb-of-annulment"
"#;

const SWAP: &str = r#"[[step]]
id = "swap"
say = "The target's swap currency"
goal = "add-wanted"

[[step.action]]
currency = "swap"
"#;

const REROLL: &str = r#"[[step]]
id = "reroll"
say = "Chaos Orb until it is a target"
goal = "reroll"

[[step.action]]
currency = "perfect-chaos-orb"

[[step.action]]
currency = "chaos-orb"
"#;

const FRACTURE: &str = r#"[[step]]
id = "fracture"
say = "Fracturing Orb"
goal = "fracture"

[[step.action]]
currency = "fracturing-orb"
"#;

const RARE: &str = "rarity = [\"rare\"]";

#[test]
fn a_state_ordered_blueprint_takes_the_reroll_keys() {
    let start = "rarity = [\"rare\"]\nfractured = false\nfracture_fits = true";
    let steps = [FRACTURE, REMOVE_DOWN, SWAP, REROLL].join("\n");
    let checked = check("case.toml", &blueprint(Some("state"), start, &steps))
        .unwrap_or_else(|e| panic!("refused: {e:?}"));
    let b = &checked.blueprint;
    assert_eq!(b.order(), Order::State);
    let goals: Vec<Goal> = b
        .steps
        .iter()
        .map(|s| *s.get_ref().goal.get_ref())
        .collect();
    assert_eq!(
        goals,
        [
            Goal::Fracture,
            Goal::RemoveDown,
            Goal::AddWanted,
            Goal::Reroll
        ]
    );
    let rule = b.steps[1]
        .get_ref()
        .side_rule
        .as_ref()
        .map(|r| *r.get_ref());
    assert_eq!(rule, Some(SideRule::Unwanted));
    let start = b.starts[0].get_ref();
    assert_eq!(start.fractured.as_ref().map(|f| *f.get_ref()), Some(false));
    assert_eq!(
        start.fracture_fits.as_ref().map(|f| *f.get_ref()),
        Some(true)
    );
}

#[test]
fn a_listed_blueprint_refuses_the_reroll_keys() {
    refused(
        &blueprint(None, RARE, REMOVE_DOWN),
        "a `remove-down` step needs `order = \"state\"`",
    );
    refused(
        &blueprint(None, RARE, REROLL),
        "a `reroll` step needs `order = \"state\"`",
    );
    refused(
        &blueprint(None, RARE, SWAP),
        "`swap` needs `order = \"state\"`",
    );
    refused(
        &blueprint(None, "rarity = [\"rare\"]\nfractured = true", FRACTURE),
        "`fractured` needs `order = \"state\"`",
    );
    let guarded = FRACTURE.replace(
        "goal = \"fracture\"",
        "goal = \"fracture\"\nrequires = { fracture_fits = true }",
    );
    refused(
        &blueprint(None, RARE, &guarded),
        "`fracture_fits` needs `order = \"state\"`",
    );
}

#[test]
fn the_unwanted_side_rule_is_for_a_remove_down_step() {
    let slam = r#"[[step]]
id = "slam"
say = "Exalt"
goal = "add-wanted"
side = "unwanted"

[[step.action]]
currency = "exalted-orb"
"#;
    refused(
        &blueprint(Some("state"), RARE, slam),
        "`side = \"unwanted\"` is for a `remove-down` step",
    );
}

#[test]
fn a_reroll_step_takes_a_plain_chaos_orb_and_a_remove_down_step_an_annulment() {
    let exalt = REROLL.replace("perfect-chaos-orb", "exalted-orb");
    refused(
        &blueprint(Some("state"), RARE, &exalt),
        "a `reroll` step takes a Chaos Orb",
    );
    let whittle = REROLL.replace(
        "currency = \"chaos-orb\"",
        "currency = \"chaos-orb\"\nomens = [\"omen-of-whittling\"]",
    );
    refused(&blueprint(Some("state"), RARE, &whittle), "takes no omen");
    let chaos = REMOVE_DOWN.replace("\"orb-of-annulment\"", "\"chaos-orb\"");
    refused(
        &blueprint(Some("state"), RARE, &chaos),
        "a `remove-down` step takes `orb-of-annulment`",
    );
}

/// `SWAP` with the second alternative, the same currency with its side
/// omen, and the side rule that picks the omen's side.
fn with_side_omen() -> String {
    let safe = SWAP.replace("goal = \"add-wanted\"", "goal = \"add-wanted\"\nside = \"safe\"");
    format!("{safe}\n[[step.action]]\ncurrency = \"swap\"\nomens = [\"side-omen\"]\n")
}

/// The plain swap, then the same with `side-omen` on the safe side; a step
/// with the plain alternative alone stays allowed. Every other shape is
/// refused, each with why.
#[test]
fn the_swap_placeholder_takes_a_side_omen_alternative() {
    let state = |steps: &str| blueprint(Some("state"), RARE, steps);
    let both = with_side_omen();
    assert_eq!(errors(&state(&both)), Vec::<String>::new());
    assert_eq!(errors(&state(SWAP)), Vec::<String>::new());
    let read = check("case.toml", &state(&both)).unwrap();
    let step = read.blueprint.steps[0].get_ref();
    assert_eq!(step.side_rule.as_ref().map(|r| *r.get_ref()), Some(SideRule::Safe));
    let omens: Vec<usize> = step.actions.iter().map(|a| a.get_ref().omens.len()).collect();
    assert_eq!(omens, [0, 1]);

    // The say may name the omens the second alternative carries.
    let say = both.replace(
        "The target's swap currency",
        "The target's swap currency, with Omen of Sinistral or Dextral Crystallisation",
    );
    assert_eq!(errors(&state(&say)), Vec::<String>::new());

    let literal = both.replace("side-omen", "omen-of-dextral-crystallisation");
    refused(&state(&literal), "takes no omen by name");
    refused(&state(&both.replace("side = \"safe\"\n", "")), "needs `side = \"safe\"`");
    let target = both.replace("side = \"safe\"", "side = \"target\"");
    refused(&state(&target), "needs `side = \"safe\"`");
    let bound = both.replace("side = \"safe\"", "side = \"safe\"\nbind = \"hardest\"");
    refused(&state(&bound), "takes no `bind`");
    let plain_twice = both.replace("omens = [\"side-omen\"]\n", "");
    refused(&state(&plain_twice), "the step's one alternative");
    let third = format!("{both}\n[[step.action]]\ncurrency = \"swap\"\n");
    refused(&state(&third), "the step's one alternative");
    let essence = both.replace(
        "currency = \"swap\"\nomens",
        "currency = \"perfect-essence-of-the-body\"\nomens",
    );
    refused(&state(&essence), "the step's one alternative");
    let omen_alone = SWAP
        .replace("goal = \"add-wanted\"", "goal = \"add-wanted\"\nside = \"safe\"")
        .replace("currency = \"swap\"", "currency = \"swap\"\nomens = [\"side-omen\"]");
    refused(&state(&omen_alone), "the first alternative is `swap` without an omen");
    refused(&blueprint(None, RARE, &both), "needs `order = \"state\"`");
}

/// `side = "safe"` is for an `add-wanted` step of swap currencies that names
/// a side omen, in state order.
#[test]
fn the_safe_side_rule_is_for_a_swap_currency_step() {
    let state = |steps: &str| blueprint(Some("state"), RARE, steps);
    let step = |goal: &str, currency: &str, omens: &str| {
        format!(
            "[[step]]\nid = \"step\"\nsay = \"Step\"\ngoal = \"{goal}\"\nside = \"safe\"\n\n[[step.action]]\ncurrency = \"{currency}\"\n{omens}"
        )
    };
    let side_omen = "omens = [\"side-omen\"]\n";
    for currency in ["essence-of-hysteria", "perfect-essence-of-the-body", "celestial-alloy"] {
        let text = step("add-wanted", currency, side_omen);
        assert_eq!(errors(&state(&text)), Vec::<String>::new(), "{currency}");
        refused(&blueprint(None, RARE, &text), "`side = \"safe\"` needs `order = \"state\"`");
        refused(&state(&step("add-wanted", currency, "")), "no alternative names `side-omen`");
    }
    // No swap currency: an exalt, a Chaos Orb and an upgrading essence.
    refused(&state(&step("add-wanted", "exalted-orb", side_omen)), "`exalted-orb` is none");
    refused(&state(&step("add-wanted", "chaos-orb", side_omen)), "`chaos-orb` is none");
    let mixed = format!(
        "{}\n[[step.action]]\ncurrency = \"greater-essence-of-the-body\"\n",
        step("add-wanted", "essence-of-hysteria", side_omen)
    );
    refused(&state(&mixed), "`greater-essence-of-the-body` is none");
    // Another goal.
    refused(
        &state(&step("remove-unwanted", "orb-of-annulment", side_omen)),
        "is for an `add-wanted` step, not a `remove-unwanted` one",
    );
    // A placeholder without its omen alternative has nothing to pick.
    let alone = SWAP.replace("goal = \"add-wanted\"", "goal = \"add-wanted\"\nside = \"safe\"");
    refused(&state(&alone), "no alternative names `side-omen`");
    // The omens name no liquid emotion.
    refused(&state(&step("add-wanted", "liquid-guilt", side_omen)), "liquid-guilt");
}

/// The refusals the placeholder keeps with its one alternative.
#[test]
fn the_swap_placeholder_stands_alone_on_an_add_wanted_step() {
    let state = |steps: &str| blueprint(Some("state"), RARE, steps);
    let bound = SWAP.replace(
        "goal = \"add-wanted\"",
        "goal = \"add-wanted\"\nbind = \"hardest\"",
    );
    refused(&state(&bound), "takes no `bind`");
    let omen = SWAP.replace(
        "currency = \"swap\"",
        "currency = \"swap\"\nomens = [\"omen-of-sinistral-crystallisation\"]",
    );
    refused(&state(&omen), "takes no omen");
    let second = format!("{SWAP}\n[[step.action]]\ncurrency = \"exalted-orb\"\n");
    refused(&state(&second), "the step's one alternative");
    let fill = SWAP.replace("goal = \"add-wanted\"", "goal = \"fill\"");
    refused(&state(&fill), "is for an `add-wanted` step");
}
