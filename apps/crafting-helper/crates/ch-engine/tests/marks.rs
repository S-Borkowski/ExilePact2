//! What a Forgemark or Bloodmark on the item is to the engine
//! (docs/models/crafting-slots-spec.md, "Slot accounting" and "Marks as
//! recovery"): one explicit modifier on its side with no family, not
//! desecrated and not crafted, that a random removal may take, a Fracturing
//! Orb neither counts nor picks and Omen of Whittling is not certain beside.
//! A mark in a wording the reader does not know refuses the item. These marks
//! are not the Mark of the Abyssal Lord.
//!
//! Over the owner's amulet (`ch-item/fixtures/real/`) and constructed rares:
//! real affix names, tiers and ranges from the data, the Bloodmark's and the
//! plain and Upgrading Forgemark's measured forms, and the Greater and
//! Perfect one's assumed wording.

mod common;

use std::collections::BTreeSet;

use ch_engine::ch_blueprint::catalogue::{entry, MarkKind, CATALOGUE, SIMULATOR_LABEL};
use ch_engine::ch_blueprint::Side;
use ch_engine::{ch_data, Engine, MarkLoss, Odds, Plan, StepView, Target};
use ch_item::Item;
use common::{item, parse, real, shipped, targets};

const MANA: &str = "prefix-to-maximum-mana";
const FIRE: &str = "suffix-to-fire-resistance";
const REGEN: &str = "suffix-increased-mana-regeneration-rate";

const P_MANA: &str = "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const P_ACCURACY: &str = "{ Prefix Modifier \"Consistent\" (Tier: 4) — Attack }\n+150(124-167) to Accuracy Rating\n";
const P_RARITY: &str = "{ Prefix Modifier \"Magpie's\" (Tier: 3) — Drop }\n9(8-11)% increased Rarity of Items found\n";
const S_COLD: &str =
    "{ Suffix Modifier \"of the Yeti\" (Tier: 5) — Elemental, Cold, Resistance }\n+23(21-25)% to Cold Resistance\n";
const S_DEXTERITY: &str = "{ Suffix Modifier \"of the Lynx\" (Tier: 7) — Attribute }\n+10(9-12) to Dexterity\n";
const S_MARK: &str = "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n";

/// A rare Amethyst Ring at this item level with these explicit modifiers.
fn ring_at(level: u32, mods: &[&str]) -> Item {
    parse(&format!(
        "Item Class: Rings\nRarity: Rare\nDoom Loop\nAmethyst Ring\n--------\nItem Level: {level}\n--------\n{}",
        mods.concat()
    ))
}

/// [`ring_at`] item level 76.
fn ring(mods: &[&str]) -> Item {
    ring_at(76, mods)
}

/// Two prefixes and a suffix, and the Bloodmark: one mark among four.
const FOUR: [&str; 4] = [P_MANA, P_ACCURACY, S_COLD, S_MARK];
/// Both sides full, the Bloodmark one of six.
const SIX: [&str; 6] = [P_MANA, P_ACCURACY, P_RARITY, S_COLD, S_DEXTERITY, S_MARK];

/// The same ring without the Bloodmark.
fn unmarked(mods: &[&str]) -> Item {
    ring(&mods.iter().copied().filter(|m| *m != S_MARK).collect::<Vec<_>>())
}

/// An engine over one blueprint, `case`, for rings and amulets.
fn case(order: &str, start: &str, steps: &str) -> Engine {
    let text = format!(
        "id = \"case\"\nname = \"Case\"\nclasses = [\"Rings\", \"Amulets\"]\nsource = \"ch-engine tests\"\n{order}\n\n[[start]]\n{start}\n\n{steps}"
    );
    let checked = ch_engine::ch_blueprint::check("case.toml", &text)
        .unwrap_or_else(|list| panic!("{}", list.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n")));
    Engine::new(vec![checked]).unwrap()
}

/// One listed step on a rare: its goal and binding lines, its currency and
/// its omens.
fn listed(goal: &str, currency: &str, omens: &str) -> Engine {
    case(
        "",
        "rarity = [\"rare\"]",
        &format!(
            "[[step]]\nid = \"s\"\nsay = \"Do it\"\n{goal}\n[[step.action]]\ncurrency = \"{currency}\"\nomens = [{omens}]\n"
        ),
    )
}

const REMOVE: &str = "goal = \"remove-unwanted\"";

fn plan(engine: &Engine, it: &Item, list: &[Target]) -> Plan {
    engine.plan(it, list, &[]).unwrap_or_else(|why| panic!("{why}"))
}

/// The first step of the one route.
fn first(engine: &Engine, it: &Item, list: &[Target]) -> StepView {
    let plan = plan(engine, it, list);
    let route = plan.routes.first().unwrap_or_else(|| panic!("no route: {:?}", plan.rejected));
    route.steps[0].clone()
}

fn loss(engine: &Engine, it: &Item) -> Option<MarkLoss> {
    first(engine, it, &targets(&[(MANA, Some(5))])).mark_loss
}

/// `(marks, of, hits, total, basis)` of a loss whose chance is known.
fn known(loss: Option<MarkLoss>) -> (usize, usize, u64, u64, String) {
    let loss = loss.expect("the removal may take the mark");
    match &loss.odds {
        Odds::Known { hits, total, basis, .. } => (loss.marks.len(), loss.of, *hits, *total, basis.clone()),
        Odds::Unknown { reason } => panic!("unknown: {reason}"),
    }
}

#[test]
fn the_bloodmarked_amulet_holds_a_mark_in_a_suffix_slot() {
    let amulet = real("amulets-magic-bloodmark-advanced.txt");
    let list = targets(&[(MANA, None)]);
    let annul = case(
        "",
        "rarity = [\"magic\"]",
        "[[step]]\nid = \"s\"\nsay = \"Annul\"\ngoal = \"remove-unwanted\"\n[[step.action]]\ncurrency = \"orb-of-annulment\"\n",
    );

    // The suffix slot is taken, the prefix slot is free.
    let needs = |side: &str| {
        case(
            "order = \"state\"\nrelies_on = []",
            "rarity = [\"magic\"]",
            &format!(
                "[[step]]\nid = \"s\"\nsay = \"Augment\"\ngoal = \"add-wanted\"\nbind = \"any-remaining\"\nguard = {{ free_{side}_at_least = 1 }}\n[[step.action]]\ncurrency = \"orb-of-augmentation\"\n"
            ),
        )
    };
    let why = plan(&needs("suffixes"), &amulet, &list).rejected[0].reason.to_string();
    assert!(why.contains("0 free suffix slots, at least 1 needed"), "{why}");
    assert_eq!(first(&needs("prefixes"), &amulet, &list).id, "s");

    // An annulment can only take the mark, which knows its side and vial.
    let loss = first(&annul, &amulet, &list).mark_loss.expect("the mark is at risk");
    let [mark] = loss.marks.as_slice() else {
        panic!("{loss:?}")
    };
    assert_eq!((mark.kind, mark.side), (MarkKind::Bloodmark, Side::Suffix));
    assert_eq!(mark.currency.as_deref(), Some("bloodvial-of-rithva"));
    assert_eq!((loss.of, loss.odds.percent()), (1, Some(100.0)));

    // A vial the catalogue does not have is still a Bloodmark.
    let text = common::real_text("amulets-magic-bloodmark-advanced.txt").replace("Rithva", "Nobody");
    let loss = first(&annul, &parse(&text), &list).mark_loss.unwrap();
    assert_eq!((loss.marks[0].kind, &loss.marks[0].currency), (MarkKind::Bloodmark, &None));

    // Forged it is a fractured modifier and no mark: with a prefix beside
    // it, the annulment takes the prefix.
    let forged = common::real_text("amulets-magic-bloodforged-advanced.txt").replace("\r\n", "\n");
    let forged = forged.replace("{ Fractured Suffix", &format!("{P_ACCURACY}{{ Fractured Suffix"));
    let step = first(&annul, &parse(&forged), &list);
    assert_eq!(step.mark_loss, None);
    assert_eq!(step.odds.unwrap().percent(), Some(100.0));
}

/// A Forgemark of these words on a side, as the item text has it.
fn forgemark(side: &str, words: &str) -> String {
    format!("{{ {side} Modifier \"\" (Tier: 1) }}\n{words} — Unscalable Value\n")
}

#[test]
fn a_grabbed_forgemark_holds_its_slot_and_its_grade() {
    let list = targets(&[(MANA, Some(5))]);
    let annul = listed(REMOVE, "orb-of-annulment", "");
    // On either side it fills a slot there: the third prefix or suffix.
    for (side, others) in [("Prefix", [P_ACCURACY, P_RARITY]), ("Suffix", [S_COLD, S_DEXTERITY])] {
        let needs = case(
            "order = \"state\"\nrelies_on = []",
            "rarity = [\"rare\"]",
            &format!(
                "[[step]]\nid = \"s\"\nsay = \"Exalt\"\ngoal = \"add-wanted\"\nbind = \"any-remaining\"\nguard = {{ free_{}es_at_least = 1 }}\n[[step.action]]\ncurrency = \"exalted-orb\"\n",
                side.to_lowercase()
            ),
        );
        let mark = forgemark(side, "Forgemark");
        let refused = |mods: &[&str]| {
            let plan = plan(&needs, &ring(mods), &targets(&[(MANA, Some(5)), (FIRE, Some(5))]));
            plan.rejected.first().map(|r| r.reason.to_string())
        };
        let why = refused(&[others[0], others[1], &mark]).expect("no free slot");
        assert!(why.contains(&format!("0 free {} slots", side.to_lowercase())), "{why}");
        // Control: without it the side has a slot.
        let why = refused(&others).unwrap_or_default();
        assert!(!why.contains("0 free"), "{why}");
    }

    // Its line gives the grade, and the class's currency of that grade is
    // the one that left it.
    for (level, words, currency) in [
        (64, "Forgemark", Some("vermilion-gold")),
        // The plain currency stops at item level 64: whose the bare line is
        // there is not known.
        (76, "Forgemark", None),
        (76, "Greater Forgemark", Some("auric-gold")),
        (76, "Perfect Forgemark", Some("eternal-gold")),
        // Its text does not say which modifier it raises, and no step leaves
        // one.
        (76, "Upgrading Forgemark", None),
    ] {
        for (side, on) in [("Prefix", Side::Prefix), ("Suffix", Side::Suffix)] {
            let step = first(&annul, &ring_at(level, &[P_ACCURACY, S_COLD, &forgemark(side, words)]), &list);
            let loss = step.mark_loss.expect("the removal may take it");
            let [mark] = loss.marks.as_slice() else {
                panic!("{loss:?}")
            };
            assert_eq!((mark.kind, mark.side), (MarkKind::Forgemark, on), "{words}");
            assert_eq!(mark.currency.as_deref(), currency, "{words} at {level}");
        }
    }
    // Another class, its own currency; a Jewel has the plain grade alone.
    let on = |class: &str, base: &str, words: &str| {
        let it = parse(&format!(
            "Item Class: {class}\nRarity: Rare\nDoom Edge\n{base}\n--------\nItem Level: 60\n--------\n{}",
            forgemark("Prefix", words)
        ));
        let (data, variant) = ch_data::variant_of(&it).unwrap();
        let any = data
            .mods
            .iter()
            .find(|m| m.section == ch_data::Section::Normal && m.tiers_on(variant).iter().any(|t| t.ilvl <= 60))
            .unwrap();
        let text = format!(
            "id = \"case\"\nname = \"Case\"\nclasses = [\"{class}\"]\nsource = \"ch-engine tests\"\n\n[[start]]\nrarity = [\"rare\"]\n\n[[step]]\nid = \"s\"\nsay = \"Do it\"\n{REMOVE}\n[[step.action]]\ncurrency = \"orb-of-annulment\"\n"
        );
        let engine = Engine::new(vec![ch_engine::ch_blueprint::check("case.toml", &text).unwrap()]).unwrap();
        let list = [Target::new(&any.id, Some(99))];
        first(&engine, &it, &list).mark_loss.expect("the mark is at risk").marks[0].currency.clone()
    };
    assert_eq!(on("Two Hand Swords", "Arced Blade", "Greater Forgemark").as_deref(), Some("sanguine-iron"));
    assert_eq!(on("Jewels", "Ruby", "Forgemark").as_deref(), Some("raw-bloodstone"));
    assert_eq!(on("Jewels", "Ruby", "Greater Forgemark"), None);

    // The chance to lose one is the Bloodmark's, and says that it is taken
    // to hold for a Forgemark; a Bloodmark's own says nothing of it.
    let taken = "taken to hold for a Forgemark";
    let mark = forgemark("Suffix", "Forgemark");
    let (marks, of, hits, total, basis) = known(loss(&annul, &ring(&[P_MANA, P_ACCURACY, S_COLD, &mark])));
    assert_eq!((marks, of, hits, total), (1, 4, 1, 4));
    assert!(basis.contains("bench-mark-removable") && basis.contains(taken), "{basis}");
    let (.., basis) = known(loss(&annul, &ring(&FOUR)));
    assert!(!basis.contains(taken), "{basis}");
}

#[test]
fn an_item_with_an_unknown_mark_is_refused_with_its_line() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5))]);
    let strange = forgemark("Suffix", "Superior Forgemark");
    let line = "Superior Forgemark — Unscalable Value";
    let it = ring(&[P_ACCURACY, &strange]);
    // With targets and without: the app reads an item before it has any.
    for list in [list.as_slice(), &[]] {
        let refusal = engine.plan(&it, list, &[]).unwrap_err();
        assert!(refusal.to_string().contains(line), "{refusal}");
        let value = serde_json::to_value(&refusal).unwrap();
        assert_eq!((value["refusal"].as_str(), value["line"].as_str()), (Some("unknown-mark"), Some(line)));
    }
    let refused = engine.start("rare-clean-then-slam", &it, &list, &[]).unwrap_err().to_string();
    assert!(refused.contains(line), "{refused}");
    // A Bloodmark's words on a prefix are no Bloodmark.
    let prefix = S_MARK.replace("Suffix", "Prefix");
    let refusal = engine.plan(&ring(&[&prefix]), &list, &[]).unwrap_err();
    assert!(refusal.to_string().contains("Bloodmarked by Rithva"), "{refusal}");
    // Controls: every known mark is planned with.
    for words in ["Forgemark", "Greater Forgemark", "Perfect Forgemark", "Upgrading Forgemark"] {
        let it = ring(&[P_ACCURACY, &forgemark("Suffix", words)]);
        assert!(engine.plan(&it, &list, &[]).is_ok(), "{words}");
    }
    assert!(engine.plan(&ring(&[P_ACCURACY, S_MARK]), &list, &[]).is_ok());
}

#[test]
fn a_mark_has_no_family_and_blocks_none() {
    // Both items keep a free prefix and a free suffix, so an exalt's pool
    // differs only by what the mark would exclude: nothing.
    let slam = listed("goal = \"add-wanted\"\nbind = \"any-remaining\"", "exalted-orb", "");
    let list = targets(&[(MANA, Some(5)), (FIRE, Some(5))]);
    let odds = |it: &Item| match first(&slam, it, &list).odds {
        Some(Odds::Known { hits, total, basis, .. }) => (hits, total, basis),
        other => panic!("{other:?}"),
    };
    let (hits, total, basis) = odds(&ring(&FOUR));
    let (plain_hits, plain_total, plain_basis) = odds(&unmarked(&FOUR));
    assert!(hits > 0);
    assert_eq!((hits, total), (plain_hits, plain_total));
    // What the pool rests on is said beside a mark, and only there.
    assert!(basis.contains("bench-mark-fills-slot") && basis.contains(SIMULATOR_LABEL), "{basis}");
    assert!(!plain_basis.contains("bench-mark"), "{plain_basis}");

    // Control: another modifier that does not join leaves the pool unknown.
    let stranger = S_MARK.replace("\"\"", "\"of Nowhere\"");
    let it = ring(&[P_MANA, P_ACCURACY, S_COLD, &stranger]);
    match first(&slam, &it, &list).odds {
        Some(Odds::Unknown { reason }) => assert!(reason.contains("did not join"), "{reason}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_marked_place_is_free_for_a_bone_and_a_crafted_currency() {
    // State order desecrates only an item with no desecrated modifier.
    let desecrate = case(
        "order = \"state\"\nrelies_on = []",
        "rarity = [\"rare\"]",
        "[[step]]\nid = \"desecrate\"\nsay = \"Desecrate\"\ngoal = \"desecrate\"\nside = \"target\"\nbind = \"hardest\"\n[[step.action]]\ncurrency = \"desecrate\"\nomens = [\"side-omen\"]\n\n[[step]]\nid = \"reveal\"\nsay = \"Reveal\"\ngoal = \"reveal\"\nbind = \"hardest\"\n[[step.action]]\ncurrency = \"reveal\"\n",
    );
    let list = targets(&[(MANA, Some(5)), (FIRE, Some(5))]);
    let step = first(&desecrate, &ring(&FOUR), &list);
    assert_eq!(step.id, "desecrate");
    // Its side keeps a slot, so the bone removes nothing.
    assert_eq!(step.mark_loss, None);
    // Control: the same suffix still desecrated.
    let held = S_COLD.replace("{ Suffix", "{ Desecrated Suffix");
    let rejected = &plan(&desecrate, &ring(&[P_MANA, P_ACCURACY, &held]), &list).rejected[0];
    assert!(rejected.reason.to_string().contains("a desecrated modifier is already on the item"), "{}", rejected.reason);

    // An item holds one crafted modifier; Essence of Hysteria's is one.
    let swap = listed("goal = \"add-wanted\"\nbind = \"essence\"\non_miss = \"next\"", "essence-of-hysteria", "");
    let list = targets(&[(MANA, Some(5)), (REGEN, Some(2))]);
    assert_eq!(first(&swap, &ring(&FOUR), &list).action.unwrap().uses, "essence-of-hysteria");
    let crafted = S_COLD.replace("{ Suffix", "{ Crafted Suffix");
    let rejected = &plan(&swap, &ring(&[P_MANA, P_ACCURACY, &crafted]), &list).rejected[0];
    assert!(rejected.reason.to_string().contains("crafted-second-refused"), "{}", rejected.reason);
}

#[test]
fn an_annulment_beside_a_mark_names_the_chance_it_takes_it() {
    let annul = listed(REMOVE, "orb-of-annulment", "");
    // The simulator's two shapes: 48 and 53 of 200, and 28 of 200.
    let (marks, of, hits, total, basis) = known(loss(&annul, &ring(&FOUR)));
    assert_eq!((marks, of, hits, total), (1, 4, 1, 4));
    for words in ["removal-equally-likely: not established", "bench-mark-removable", SIMULATOR_LABEL] {
        assert!(basis.contains(words), "`{words}` missing from: {basis}");
    }
    assert!(!basis.contains("swap-removal-takes-mark"), "{basis}");
    let (marks, of, hits, total, _) = known(loss(&annul, &ring(&SIX)));
    assert_eq!((marks, of, hits, total), (1, 6, 1, 6));
    // The mark is no target: the step's own odds count it as a non-target.
    let step = first(&annul, &ring(&FOUR), &targets(&[(MANA, Some(5))]));
    assert_eq!(step.odds.unwrap().percent(), Some(75.0));

    // Two removals: 3 of the 6 pairs hold the mark.
    let two = listed(REMOVE, "orb-of-annulment", "\"omen-of-greater-annulment\"");
    let (_, of, hits, total, _) = known(loss(&two, &ring(&FOUR)));
    assert_eq!((of, hits, total), (4, 3, 6));

    // A side omen keeps the removal on its side; Omen of Light takes only a
    // desecrated modifier.
    let suffix = listed(REMOVE, "orb-of-annulment", "\"omen-of-dextral-annulment\"");
    let (_, of, hits, total, _) = known(loss(&suffix, &ring(&FOUR)));
    assert_eq!((of, hits, total), (2, 1, 2));
    let prefix = listed(REMOVE, "orb-of-annulment", "\"omen-of-sinistral-annulment\"");
    assert_eq!(loss(&prefix, &ring(&FOUR)), None);
    let light = listed("goal = \"remove-desecrated\"", "orb-of-annulment", "\"omen-of-light\"");
    let held = S_DEXTERITY.replace("{ Suffix", "{ Desecrated Suffix");
    assert_eq!(loss(&light, &ring(&[P_MANA, P_ACCURACY, &held, S_MARK])), None);

    // A plain Chaos Orb may take it as an annulment may.
    let chaos = listed(REMOVE, "chaos-orb", "");
    let (_, of, hits, total, basis) = known(loss(&chaos, &ring(&FOUR)));
    assert_eq!((of, hits, total), (4, 1, 4));
    assert!(basis.contains("bench-mark-removable"), "{basis}");

    // A swap's removal: not tried, so counted and said to be so.
    let swap = listed("goal = \"add-wanted\"\nbind = \"essence\"\non_miss = \"next\"", "essence-of-hysteria", "");
    let list = targets(&[(MANA, Some(5)), (REGEN, Some(2))]);
    let (_, of, hits, total, basis) = known(first(&swap, &ring(&FOUR), &list).mark_loss);
    assert_eq!((of, hits, total), (4, 1, 4));
    assert!(basis.contains("swap-removal-takes-mark: not established"), "{basis}");
    // With the added suffix's side full it comes from that side.
    let (_, of, hits, total, _) = known(first(&swap, &ring(&SIX), &list).mark_loss);
    assert_eq!((of, hits, total), (3, 1, 3));

    // A bone on a full side removes a modifier there first.
    let bone = listed(
        "goal = \"desecrate\"\nbind = \"hardest\"",
        "desecrate",
        "\"side-omen\"",
    );
    let list = targets(&[(MANA, Some(5)), (FIRE, Some(5))]);
    let (_, of, hits, total, basis) = known(first(&bone, &ring(&SIX), &list).mark_loss);
    assert_eq!((of, hits, total), (3, 1, 3));
    assert!(basis.contains("bench-mark-removable"), "{basis}");
    // With no omen, on a full item, it may be any of the six.
    let plain = listed("goal = \"desecrate\"", "desecrate", "");
    let (_, of, hits, total, _) = known(first(&plain, &ring(&SIX), &list).mark_loss);
    assert_eq!((of, hits, total), (6, 1, 6));

    // Controls: no mark, no chance, nothing serialised; an add takes none.
    let step = first(&annul, &unmarked(&FOUR), &targets(&[(MANA, Some(5))]));
    assert_eq!(step.mark_loss, None);
    assert!(!serde_json::to_string(&step).unwrap().contains("mark_loss"));
    let slam = listed("goal = \"add-wanted\"\nbind = \"any-remaining\"", "exalted-orb", "");
    assert_eq!(first(&slam, &ring(&FOUR), &list).mark_loss, None);
}

#[test]
fn a_fracturing_orb_neither_counts_nor_picks_a_mark() {
    let engine = shipped();
    let list = targets(&[(MANA, Some(5))]);
    let gamble = |it: &Item| engine.fracture_gamble(it, &list, &[]).unwrap();
    // Three others beside the mark: not the orb's four. Control: a fourth
    // ordinary modifier in the mark's place is.
    assert_eq!(gamble(&ring(&FOUR)), None);
    assert_eq!(gamble(&ring(&[P_MANA, P_ACCURACY, S_COLD, S_DEXTERITY])).unwrap().pool, 4);

    // The refusal says what is missing and what was left out.
    let orb = listed("goal = \"fracture\"\non_miss = \"abandon\"", "fracturing-orb", "");
    let why = plan(&orb, &ring(&FOUR), &list).rejected[0].reason.to_string();
    for words in ["the item has 3", "the Forgemark or Bloodmark left out", "bench-mark-unfracturable", SIMULATOR_LABEL] {
        assert!(why.contains(words), "`{words}` missing from: {why}");
    }

    // Four others: the orb fits, picks among the four and says why.
    let five = ring(&[P_MANA, P_ACCURACY, S_COLD, S_DEXTERITY, S_MARK]);
    let g = gamble(&five).expect("four it can fracture");
    assert_eq!((g.pool, g.others.len(), g.odds.percent()), (4, 3, Some(25.0)));
    assert!(g.others.iter().all(|o| !o.contains("Bloodmarked")), "{:?}", g.others);
    assert!(matches!(g.left_out.as_slice(), [one] if one.contains("bench-mark-unfracturable")), "{:?}", g.left_out);
    match first(&orb, &five, &list).odds {
        Some(Odds::Known { hits, total, basis, .. }) => {
            assert_eq!((hits, total), (1, 4));
            assert!(basis.contains("bench-mark-unfracturable"), "{basis}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_whittle_is_not_certain_beside_a_mark() {
    // The slot item whose lowest level is held by one prefix: the shipped
    // route whittles it. The same ring with a Bloodmark annuls instead.
    let engine = shipped();
    let list = targets(&[(MANA, Some(5)), ("prefix-to-maximum-life", Some(4)), (FIRE, Some(5))]);
    let remove = |it: &Item| {
        let plan = plan(&engine, it, &list);
        let route = plan.routes.iter().find(|r| r.blueprint == "rare-clean-then-slam").expect("the route");
        assert_eq!(route.steps[0].id, "remove");
        route.steps[0].clone()
    };
    let plain = item("slots/rare-whittle-certain.txt");
    assert_eq!(remove(&plain).action.unwrap().omens, ["omen-of-whittling"]);
    let text = common::item_text("slots/rare-whittle-certain.txt");
    let marked = parse(&format!("{}\n{S_MARK}", text.trim_end()));
    let step = remove(&marked);
    let action = step.action.unwrap();
    assert_eq!(action.uses, "orb-of-annulment");
    assert!(!action.omens.contains(&"omen-of-whittling".to_string()));

    // A listed whittle has no known odds there, for its removal or for the
    // mark; without the mark it is certain.
    let whittle = listed(REMOVE, "chaos-orb", "\"omen-of-whittling\"");
    let step = first(&whittle, &marked, &list);
    for odds in [step.odds.unwrap(), step.mark_loss.expect("the mark is at risk").odds] {
        match odds {
            Odds::Unknown { reason } => {
                assert!(reason.contains("whittling-beside-mark: not established"), "{reason}")
            }
            other => panic!("{other:?}"),
        }
    }
    let step = first(&whittle, &plain, &list);
    assert_eq!((step.odds.unwrap().percent(), step.mark_loss), (Some(100.0), None));
}

#[test]
fn every_bloodvial_class_has_bloodforged_modifiers_in_the_data() {
    // The classes whose data lists Bloodforged modifiers, on every variant,
    // are exactly those a vial works on.
    let mut listed = BTreeSet::new();
    for class in &ch_data::index().classes {
        let data = ch_data::class_data_by_name(&class.class).expect("an indexed class");
        let counts: Vec<usize> =
            data.pages.iter().map(|p| data.bloodforged_on(&p.variant).count()).collect();
        let some = counts.iter().filter(|n| **n > 0).count();
        assert!(some == 0 || some == counts.len(), "{}: {counts:?}", class.class);
        if some > 0 {
            listed.insert(class.class.as_str());
        }
    }
    let vials: Vec<_> = CATALOGUE
        .iter()
        .filter_map(|e| e.mark.filter(|m| m.leaves == MarkKind::Bloodmark))
        .collect();
    assert_eq!(vials.len(), 4);
    let reached: BTreeSet<&str> = vials.iter().flat_map(|m| m.classes).copied().collect();
    assert_eq!(reached, listed);
    assert_eq!(listed.len(), 26);
    // Control: a class with none is no vial's.
    assert!(!listed.contains("Quivers") && !entry("bloodvial-of-komaki").unwrap().fits_class("Quivers"));
}
