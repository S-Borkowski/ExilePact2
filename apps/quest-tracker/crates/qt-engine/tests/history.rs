//! Who the log before a tailer's start says is playing, and seeding that
//! character into the engine without its history's quest progress, over the
//! synthetic quest data in `fixtures/quests_min.json`.
//!
//! Baseline: outside a fresh Riverbank session, the identity the history
//! names is the one to seed, and with no evidence there is none. Target: the
//! reading follows the engine's character rules (party members excluded per
//! session, the newest evidence wins, an earlier session's evidence when the
//! newest has none), a seed makes a character active with no evidence, no
//! signal and no held event, and in a fresh Riverbank session a character
//! that has progressed past The Riverbank is never the one chosen. All
//! character names are invented.

use std::path::PathBuf;
use std::sync::Arc;

use qt_engine::{
    history_from_log, Engine, HistoryIdentity, NoIdentity, Ownership, QuestData, SeedRule, Status,
};
use serde_json::{json, Value};

const CORISANDE: &str = "Corisande_Fell";
const ODILE: &str = "Odile_Marsh";
const ROWAN: &str = "Rowan_Pike";
const TAMSIN: &str = "Tamsin_Reed";

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn data_value() -> Value {
    let path = fixtures().join("quests_min.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

fn data() -> Arc<QuestData> {
    Arc::new(QuestData::parse(&data_value().to_string()).expect("the fixture data validates"))
}

/// The fixture data with a `level_up` signal to level 2 in The Riverbank on
/// its first quest's first step, as `data/quests.json` has on
/// `reaching-clearfell`.
fn data_with_riverbank_level_up() -> Arc<QuestData> {
    let mut v = data_value();
    v["quests"][0]["steps"][0]["signals"]
        .as_array_mut()
        .expect("signals")
        .push(json!({ "kind": "level_up", "level": 2, "area": "G1_1" }));
    Arc::new(QuestData::parse(&v.to_string()).expect("the changed data validates"))
}

/// A client line at `time` (`HH:MM:SS`) around a message.
fn at(time: &str, message: &str) -> String {
    format!("2026/03/14 {time} 9000000 abcdef01 [INFO Client 2120] {message}")
}

fn marker(time: &str) -> String {
    format!("2026/03/14 {time} ***** LOG FILE OPENING *****")
}

fn area(time: &str, code: &str, level: u32) -> String {
    at(time, &format!(r#"Generating level {level} area "{code}" with seed 77"#))
}

fn level_up(time: &str, name: &str, class: &str, level: u32) -> String {
    at(time, &format!(": {name} ({class}) is now level {level}"))
}

fn received(time: &str, name: &str) -> String {
    at(time, &format!(": {name} has received +20 to maximum Life."))
}

fn joined(time: &str, name: &str) -> String {
    at(time, &format!(": {name} has joined the area."))
}

fn identity(name: &str, class: &str, level: u32, ownership: Ownership, earlier: bool) -> HistoryIdentity {
    HistoryIdentity {
        name: name.to_string(),
        class: class.to_string(),
        level,
        ownership,
        earlier_session: earlier,
        session_left_riverbank: false,
    }
}

/// `who`, read from a session whose newest area line is not The Riverbank.
fn left(who: HistoryIdentity) -> HistoryIdentity {
    HistoryIdentity {
        session_left_riverbank: true,
        ..who
    }
}

/// A stored own character with `evidence` (quest id -> signal ids).
fn stored(engine: &mut Engine, name: &str, level: u32, evidence: Value) {
    engine
        .load_character(&json!({
            "name": name, "class": "Witch", "level": level, "ownership": "own", "evidence": evidence
        }))
        .expect("character loads");
}

/// An earlier session that levelled `name` to `level`, then a fresh
/// character's session that has only entered The Riverbank.
fn fresh_riverbank_after(name: &str, level: u32) -> Vec<String> {
    vec![
        marker("10:00:00"),
        area("10:00:05", "G1_2", 2),
        level_up("10:01:00", name, "Witch", level),
        marker("11:00:00"),
        area("11:00:05", "G1_1", 1),
    ]
}

// -- the reading ------------------------------------------------------------

#[test]
fn history_identity_is_the_newest_own_level_up() {
    let lines = [
        marker("09:00:00"),
        level_up("09:10:00", ODILE, "Monk", 40),
        marker("10:00:00"),
        area("10:00:05", "G1_2", 2),
        level_up("10:01:00", CORISANDE, "Witch", 8),
        received("10:01:10", CORISANDE),
        level_up("10:02:00", CORISANDE, "Witch", 9),
    ];
    let h = history_from_log(lines);
    assert_eq!(
        h.identity,
        Ok(left(identity(CORISANDE, "Witch", 9, Ownership::Own, false)))
    );
    assert!(!h.fresh_riverbank);
}

#[test]
fn history_identity_skips_a_party_member() {
    // Odile levels up after Corisande, and joins the area only later in the
    // same session: hers is not the player's level-up in that session.
    let lines = [
        marker("10:00:00"),
        level_up("10:01:00", CORISANDE, "Witch", 9),
        level_up("10:02:00", ODILE, "Ranger", 20),
        joined("10:03:00", ODILE),
    ];
    let h = history_from_log(lines);
    assert_eq!(
        h.identity,
        Ok(identity(CORISANDE, "Witch", 9, Ownership::Unconfirmed, false))
    );
    // Negative control: without the join line Odile's level-up is the
    // newest evidence.
    let lines = [
        marker("10:00:00"),
        level_up("10:01:00", CORISANDE, "Witch", 9),
        level_up("10:02:00", ODILE, "Ranger", 20),
    ];
    assert_eq!(
        history_from_log(lines).identity.map(|i| i.name),
        Ok(ODILE.to_string())
    );
}

#[test]
fn history_identity_falls_back_to_an_earlier_session() {
    let lines = [
        marker("10:00:00"),
        area("10:00:05", "G1_2", 2),
        level_up("10:01:00", CORISANDE, "Witch", 12),
        marker("11:00:00"),
        area("11:00:05", "G1_3", 3),
    ];
    let h = history_from_log(lines);
    assert_eq!(
        h.identity,
        Ok(left(identity(CORISANDE, "Witch", 12, Ownership::Unconfirmed, true)))
    );
    // Not The Riverbank: no fresh-character session.
    assert!(!h.fresh_riverbank);
}

#[test]
fn history_identity_is_none_without_evidence() {
    assert_eq!(history_from_log(Vec::<String>::new()).identity, Err(NoIdentity::NoEvidence));
    let areas = [marker("10:00:00"), area("10:00:05", "G1_2", 2)];
    assert_eq!(history_from_log(areas).identity, Err(NoIdentity::NoEvidence));
    // Only a party member's level-up: no evidence of the player's own.
    let party = [
        marker("10:00:00"),
        level_up("10:01:00", ODILE, "Ranger", 20),
        joined("10:02:00", ODILE),
    ];
    assert_eq!(history_from_log(party).identity, Err(NoIdentity::OnlyPartyMembers));
}

#[test]
fn history_identity_reports_a_fresh_riverbank_session() {
    let h = history_from_log(fresh_riverbank_after(CORISANDE, 30));
    assert!(h.fresh_riverbank);
    assert_eq!(
        h.identity,
        Ok(left(identity(CORISANDE, "Witch", 30, Ownership::Unconfirmed, true)))
    );
    // Negative control: a level-up in the newest session names the
    // character standing there, so the session is not unnamed.
    let mut named = fresh_riverbank_after(CORISANDE, 30);
    named.push(level_up("11:02:00", TAMSIN, "Mercenary", 2));
    let h = history_from_log(named);
    assert!(!h.fresh_riverbank);
    assert_eq!(h.identity.map(|i| i.name), Ok(TAMSIN.to_string()));
    // Nor is a session whose newest area is not The Riverbank.
    let mut moved = fresh_riverbank_after(CORISANDE, 30);
    moved.push(area("11:03:00", "G1_2", 2));
    assert!(!history_from_log(moved).fresh_riverbank);
}

#[test]
fn history_identity_reports_its_session_left_riverbank() {
    // The session holding the newest evidence ends in Clearfell.
    let h = history_from_log(left_riverbank_then_fresh());
    assert!(h.fresh_riverbank);
    let who = h.identity.expect("an identity");
    assert_eq!(who, left(identity(CORISANDE, "Witch", 2, Ownership::Unconfirmed, true)));

    // Negative control: that session's newest area is The Riverbank.
    let mut stayed = left_riverbank_then_fresh();
    stayed[3] = area("10:02:00", "G1_1", 1);
    let who = history_from_log(stayed).identity.expect("an identity");
    assert!(!who.session_left_riverbank, "{who:?}");

    // Not established: the window began inside that session, which has no
    // area line in it.
    let lines = [
        level_up("10:01:00", CORISANDE, "Witch", 2),
        marker("11:00:00"),
        area("11:00:05", "G1_1", 1),
    ];
    let who = history_from_log(lines).identity.expect("an identity");
    assert!(!who.session_left_riverbank, "{who:?}");
}

// -- seeding ----------------------------------------------------------------

#[test]
fn seed_character_activates_without_evidence() {
    let mut engine = Engine::new(data());
    let ts = engine.seed_character(&identity(CORISANDE, "Witch", 9, Ownership::Unconfirmed, false));
    assert_eq!(engine.active(), Some(CORISANDE));
    assert_eq!(engine.current(), Some(CORISANDE));
    let ch = engine.character(CORISANDE).expect("created");
    assert_eq!((ch.class.as_str(), ch.level, ch.ownership), ("Witch", 9, Ownership::Unconfirmed));
    assert!(ch.evidence.is_empty(), "{:?}", ch.evidence);
    // What its level makes available is computed, and reported as catch-up.
    assert!(!ts.is_empty() && ts.iter().all(|t| !t.live), "{ts:?}");
    assert!(engine.take_character_notes().is_empty());
    // Positive control: a line read after the seed goes to it.
    engine.feed_line(&area("12:00:00", "G1_2", 2), true);
    assert_eq!(engine.status(CORISANDE, "fixture-beira"), Some(Status::Available));
}

#[test]
fn seed_character_keeps_stored_progress_and_pin() {
    let mut engine = Engine::new(data());
    stored(&mut engine, CORISANDE, 9, json!({ "fixture-beira": ["unlock/0"] }));
    stored(&mut engine, ODILE, 20, json!({}));
    engine.pin(Some(ODILE)).unwrap();
    let odile = engine.character(ODILE).cloned();

    // An unconfirmed identity never lowers an own character.
    engine.seed_character(&identity(CORISANDE, "Witch", 12, Ownership::Unconfirmed, true));
    let ch = engine.character(CORISANDE).unwrap();
    assert_eq!((ch.level, ch.ownership), (12, Ownership::Own));
    assert_eq!(ch.evidence, serde_json::from_value(json!({ "fixture-beira": ["unlock/0"] })).unwrap());
    assert_eq!(engine.active(), Some(CORISANDE));
    // The pin stays current, and untouched.
    assert_eq!((engine.pinned(), engine.current()), (Some(ODILE), Some(ODILE)));
    assert_eq!(engine.character(ODILE).cloned(), odile);
}

#[test]
fn seed_character_takes_no_held_events() {
    let mut engine = Engine::new(data());
    // Entering Clearfell with no character known: the entry is held.
    engine.feed_line(&marker("10:00:00"), true);
    engine.feed_line(&area("10:00:05", "G1_2", 2), true);
    assert_eq!(engine.held_count(), 1);

    engine.seed_character(&identity(CORISANDE, "Witch", 9, Ownership::Own, false));
    assert_eq!(engine.held_count(), 1);
    assert!(engine.character(CORISANDE).unwrap().evidence.is_empty());
    assert_eq!(engine.status(CORISANDE, "fixture-beira"), Some(Status::Locked));
}

// -- whom to seed -----------------------------------------------------------

#[test]
fn seed_choice_outside_riverbank_takes_the_history_identity_baseline() {
    let lines = [marker("10:00:00"), level_up("10:01:00", CORISANDE, "Witch", 30)];
    let history = history_from_log(lines);
    let mut engine = Engine::new(data());
    let choice = engine.seed_choice(&history);
    assert_eq!(choice.rule, SeedRule::History);
    assert_eq!(choice.seed, history.identity.clone().ok());
    // A pin changes nothing here: the seeded character becomes active and
    // the pin stays current.
    stored(&mut engine, ODILE, 20, json!({}));
    engine.pin(Some(ODILE)).unwrap();
    assert_eq!(engine.seed_choice(&history).rule, SeedRule::History);
    // No evidence: nothing to seed.
    let none = engine.seed_choice(&history_from_log([marker("10:00:00")]));
    assert_eq!((none.rule, none.seed), (SeedRule::NoEvidence(NoIdentity::NoEvidence), None));
}

#[test]
fn seed_choice_riverbank_skips_a_character_progressed_elsewhere() {
    let engine = Engine::new(data());
    // Levelled past The Riverbank in the history.
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 30)));
    assert_eq!(choice.seed, None);
    assert_eq!(choice.rule, SeedRule::RiverbankNone { stage_characters: 0 });

    // Low in the history, but stored with progress outside The Riverbank.
    let mut engine = Engine::new(data());
    stored(&mut engine, CORISANDE, 1, json!({ "fixture-beira": ["unlock/0"] }));
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 1)));
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankNone { stage_characters: 0 }));

    // Positive control: a character with no progression outside The
    // Riverbank is seeded as usual. (Its session stays in The Riverbank: an
    // area line elsewhere would count as progress since Amendment 3.)
    let engine = Engine::new(data());
    let mut stayed = fresh_riverbank_after(CORISANDE, 1);
    stayed[1] = area("10:00:05", "G1_1", 1);
    let history = history_from_log(stayed);
    let choice = engine.seed_choice(&history);
    assert_eq!(choice.rule, SeedRule::RiverbankHistory);
    assert_eq!(choice.seed, history.identity.ok());
}

#[test]
fn seed_choice_riverbank_keeps_the_pinned_character() {
    let mut engine = Engine::new(data());
    stored(&mut engine, ODILE, 20, json!({ "fixture-beira": ["unlock/0"] }));
    engine.pin(Some(ODILE)).unwrap();
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 30)));
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankPinned));
}

#[test]
fn seed_choice_riverbank_takes_the_one_riverbank_stage_character() {
    // The data's own Riverbank level-up is to level 2: a stored character
    // at level 2 with only The Riverbank's evidence is still there.
    let mut engine = Engine::new(data_with_riverbank_level_up());
    stored(&mut engine, CORISANDE, 30, json!({ "fixture-beira": ["unlock/0"] }));
    stored(&mut engine, ROWAN, 2, json!({ "fixture-riverbank": ["step/reach-riverbank/0"] }));
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 30)));
    assert_eq!(choice.rule, SeedRule::RiverbankStage);
    assert_eq!(choice.seed, Some(identity(ROWAN, "Witch", 2, Ownership::Own, false)));

    // Negative control: the fixture data has no such level-up, so a new
    // character is level 1 there and level 2 is past it.
    let mut engine = Engine::new(data());
    stored(&mut engine, CORISANDE, 30, json!({ "fixture-beira": ["unlock/0"] }));
    stored(&mut engine, ROWAN, 2, json!({ "fixture-riverbank": ["step/reach-riverbank/0"] }));
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 30)));
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankNone { stage_characters: 0 }));
}

/// An earlier session in which `CORISANDE` reaches level 2 and then enters
/// `G1_2`, then a fresh character's session that has only entered The
/// Riverbank.
fn left_riverbank_then_fresh() -> Vec<String> {
    vec![
        marker("10:00:00"),
        area("10:00:05", "G1_1", 1),
        level_up("10:01:00", CORISANDE, "Witch", 2),
        area("10:02:00", "G1_2", 2),
        marker("11:00:00"),
        area("11:00:05", "G1_1", 1),
    ]
}

#[test]
fn seed_choice_riverbank_skips_an_identity_whose_history_left_riverbank() {
    // Level 2 is still The Riverbank's stage in this data, and nothing is
    // stored: only the history's own area line says it moved on.
    let engine = Engine::new(data_with_riverbank_level_up());
    let choice = engine.seed_choice(&history_from_log(left_riverbank_then_fresh()));
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankNone { stage_characters: 0 }));

    // Positive control: the same history without the area line after the
    // level-up seeds it.
    let mut stayed = left_riverbank_then_fresh();
    stayed.remove(3);
    let history = history_from_log(stayed);
    let choice = engine.seed_choice(&history);
    assert_eq!(choice.rule, SeedRule::RiverbankHistory);
    assert_eq!(choice.seed, history.identity.ok());
}

#[test]
fn seed_choice_riverbank_stage_skips_the_identity_whose_history_left_riverbank() {
    // Stored at level 2 with no evidence: of the Riverbank stage by the
    // store alone, but its history left The Riverbank.
    let mut engine = Engine::new(data_with_riverbank_level_up());
    stored(&mut engine, CORISANDE, 2, json!({}));
    let choice = engine.seed_choice(&history_from_log(left_riverbank_then_fresh()));
    assert_eq!(choice.seed, None);
    assert!(matches!(choice.rule, SeedRule::RiverbankNone { .. }), "{:?}", choice.rule);

    // Negative control: another stored character of the stage is still
    // chosen.
    stored(&mut engine, ROWAN, 1, json!({ "fixture-riverbank": ["step/reach-riverbank/0"] }));
    let choice = engine.seed_choice(&history_from_log(left_riverbank_then_fresh()));
    assert_eq!(choice.rule, SeedRule::RiverbankStage);
    assert_eq!(choice.seed.map(|s| s.name), Some(ROWAN.to_string()));
}

/// An earlier session whose only line is `CORISANDE` reaching level 5 (no
/// area line, so its session is not known to have left The Riverbank),
/// then a fresh character's session that has only entered The Riverbank.
fn levelled_past_riverbank_then_fresh() -> Vec<String> {
    vec![
        level_up("10:01:00", CORISANDE, "Witch", 5),
        marker("11:00:00"),
        area("11:00:05", "G1_1", 1),
    ]
}

#[test]
fn seed_choice_riverbank_stage_skips_the_identity_whose_history_level_is_past_riverbank() {
    // Stored at level 2 with no evidence: of the Riverbank stage by the
    // store alone, which lags the level 5 the history shows.
    let mut engine = Engine::new(data_with_riverbank_level_up());
    stored(&mut engine, CORISANDE, 2, json!({}));
    let history = history_from_log(levelled_past_riverbank_then_fresh());
    let who = history.identity.clone().expect("the level-up is evidence");
    assert_eq!((who.level, who.session_left_riverbank), (5, false), "{who:?}");
    let choice = engine.seed_choice(&history);
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankNone { stage_characters: 0 }));

    // Negative control: another stored character of the stage is still
    // chosen.
    stored(&mut engine, ROWAN, 1, json!({ "fixture-riverbank": ["step/reach-riverbank/0"] }));
    let choice = engine.seed_choice(&history);
    assert_eq!(choice.rule, SeedRule::RiverbankStage);
    assert_eq!(choice.seed.map(|s| s.name), Some(ROWAN.to_string()));

    // Positive control: with the history at level 2 too, the identity is
    // of the stage and the first branch seeds it.
    let mut stayed = levelled_past_riverbank_then_fresh();
    stayed[0] = level_up("10:01:00", CORISANDE, "Witch", 2);
    let mut engine = Engine::new(data_with_riverbank_level_up());
    stored(&mut engine, CORISANDE, 2, json!({}));
    let history = history_from_log(stayed);
    let choice = engine.seed_choice(&history);
    assert_eq!(choice.rule, SeedRule::RiverbankHistory);
    assert_eq!(choice.seed, history.identity.ok());
}

#[test]
fn seed_choice_riverbank_two_riverbank_stage_characters_is_none() {
    let mut engine = Engine::new(data());
    let riverbank_only = json!({ "fixture-riverbank": ["step/reach-riverbank/0"] });
    stored(&mut engine, ROWAN, 1, riverbank_only.clone());
    stored(&mut engine, TAMSIN, 1, riverbank_only);
    let choice = engine.seed_choice(&history_from_log(fresh_riverbank_after(CORISANDE, 30)));
    assert_eq!((choice.seed, choice.rule), (None, SeedRule::RiverbankNone { stage_characters: 2 }));
}
