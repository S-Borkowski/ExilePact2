use qt_engine::journal::{Goal, Reading};
use qt_engine::{Engine, QuestAction, QuestData};
use qt_viewmodel::{build_view, Language, Settings, StepPhase, UiState, ViewKind};
use std::sync::Arc;

const TRAIL: &str = "the-trail-of-corruption-act-2";
const VARRIC: &str = "a-call-to-arms-act-2";
const SNAKES: &str = "taming-the-serpents";
const CITY: &str = "the-city-of-seven-waters";

fn client(e: &mut Engine, message: &str) {
    e.feed_line(
        &format!("2026/03/10 19:01:00 12000 abcd1234 [INFO Client 17] {message}"),
        true,
    );
}

#[test]
fn login_in_another_act_pauses_the_old_pin_without_replaying_its_events() {
    const LOGIN: &str = "Async connecting to ams.login.pathofexile2.com:21263";
    const FIRST: &str = r#"Generating level 15 area "G1_town" with seed 4"#;
    const SECOND: &str = r#"Generating level 19 area "G2_town" with seed 5"#;
    let (mut e, settings) = sample();
    // Record the town's own log signals before comparing a return visit.
    client(&mut e, SECOND);
    let saved = e.character_json("Maelis").unwrap();
    let previous = e.journal_target().unwrap();
    for message in [
        format!("#Party: {LOGIN}"),
        format!(": {LOGIN}"),
        format!("{LOGIN} suffix"),
    ] {
        client(&mut e, &message);
        assert_eq!(e.journal_target(), Some(previous));
    }
    client(&mut e, LOGIN);
    assert!(e.current_area().is_none() && e.journal_target().is_none());
    client(&mut e, FIRST);
    client(&mut e, r#"Generating level 3 area "G1_2" with seed 9"#);
    client(&mut e, ": Other (Witch) is now level 3");
    assert!(e.screen_demand().is_empty() && e.journal_target().is_none());
    let stale = e.apply_screen(&qt_engine::ScreenEvent::bar_gone(
        "Beira of the Rotten Pack",
    ));
    assert_eq!(stale.outcome, qt_engine::ScreenOutcome::NoOpenStep);
    assert!(stale.transitions.is_empty());
    assert!(!e.observe_journal(
        previous,
        &Reading {
            act: 2,
            ..Default::default()
        }
    ));
    assert_eq!(e.character_json("Maelis").unwrap(), saved);
    let paused = build_view(&e, &settings, &UiState::default());
    assert!(paused.status.unwrap().text.contains("приостановлена"));
    assert!(paused.next_up.is_empty() && !paused.game_goals);
    client(&mut e, LOGIN);
    client(&mut e, SECOND);
    assert_eq!(e.journal_target().unwrap().1, 2);
    assert_eq!(e.character_json("Maelis").unwrap(), saved);
    // Normal travel across acts does not count as a character switch.
    client(&mut e, FIRST);
    assert_eq!(e.journal_target().unwrap().1, 1);
    client(&mut e, LOGIN);
    client(&mut e, FIRST);
    assert_eq!(e.journal_target().unwrap().1, 1);
    assert_eq!(
        e.character("Maelis").unwrap().journal.act,
        2,
        "HUD unchanged"
    );
    // A real mismatch still needs confirmation. Either the picker or a
    // matching level-up establishes the act for the following login.
    client(&mut e, LOGIN);
    client(&mut e, SECOND);
    assert!(e.journal_target().is_none());
    e.pin(Some("Maelis")).unwrap();
    assert_eq!(e.journal_target().unwrap().1, 2);
    client(&mut e, LOGIN);
    client(&mut e, SECOND);
    assert_eq!(e.journal_target().unwrap().1, 2);
    client(&mut e, LOGIN);
    client(&mut e, FIRST);
    assert!(e.journal_target().is_none());
    client(&mut e, ": Maelis (Witch) is now level 26");
    client(&mut e, LOGIN);
    client(&mut e, FIRST);
    assert_eq!(e.journal_target().unwrap().1, 1);
    assert_eq!(e.character("Maelis").unwrap().level, 26);
}

#[test]
fn login_suggestion_cannot_receive_old_screen_events_or_survive_a_new_log() {
    const LOGIN: &str = "Async connecting to ams.login.pathofexile2.com:21263";
    let (mut e, settings) = sample();
    e.pin(None).unwrap();
    client(&mut e, ": Maelis (Witch) is now level 25");
    let old = e.journal_target().unwrap();
    let saved = e.character_json("Maelis").unwrap();
    client(&mut e, LOGIN);
    client(&mut e, r#"Generating level 3 area "G1_2" with seed 9"#);
    let view = build_view(&e, &settings, &UiState::default());
    assert_eq!(view.character.unwrap().name, "Maelis");
    assert!(view.status.unwrap().text.contains("режиме правки"));
    assert!(view.next_up.is_empty() && !view.game_goals);
    assert!(e.current().is_none() && e.quest_target().is_none());
    assert!(e.screen_demand().is_empty() && e.journal_target().is_none());
    assert!(!e.observe_journal(
        old,
        &Reading {
            act: 2,
            ..Default::default()
        }
    ));
    let stale = e.apply_screen(&qt_engine::ScreenEvent::bar_gone(
        "Beira of the Rotten Pack",
    ));
    assert_eq!(stale.outcome, qt_engine::ScreenOutcome::NoOpenStep);
    assert_eq!(e.held_count(), 1, "only the new area waits");
    assert_eq!(e.character_json("Maelis").unwrap(), saved);

    // Only a matching, already owned name can settle this login by build line.
    let build = "2026/03/10 19:01:02 12002 abcd1234 [WARN Client 17] Character Maelis has unknown build of path: None";
    e.feed_line(&build.replace("Maelis", "Other"), true);
    assert!(e.current().is_none());
    e.feed_line(build, true);
    assert_eq!(e.active(), Some("Maelis"));
    assert_eq!(e.held_count(), 0);
    client(&mut e, LOGIN);
    assert_eq!(e.login_candidate(), Some("Maelis"));
    e.feed_line("2026/03/10 19:02:00 ***** LOG FILE OPENING *****", true);
    assert!(e.current().is_none() && e.login_candidate().is_none());
}

#[test]
fn risu_needs_a_live_rudja_objective_and_an_explicit_request_in_the_mine() {
    let (mut e, settings) = sample();
    let speaker = "Рису, фаридунка-отступница: <<set:F>><<set:S>><<set:FS>>";
    let lock = format!("{speaker}Скорее, сбей замок!");
    let hint = "Сбейте замок и освободите Рису";
    let row = |e: &Engine| {
        build_view(e, &settings, &UiState::default())
            .next_up
            .into_iter()
            .find(|r| r.id == TRAIL)
            .unwrap()
    };
    let hud = |e: &mut Engine, step: Option<&str>| {
        e.observe_journal(
            e.journal_target().unwrap(),
            &Reading {
                act: 2,
                active: vec![Goal {
                    id: TRAIL.into(),
                    step: step.map(str::to_owned),
                    ..Default::default()
                }],
                ..Default::default()
            },
        );
    };
    hud(&mut e, Some("step-10"));
    client(&mut e, &lock);
    assert_ne!(row(&e).current_step.as_deref(), Some(hint));
    e.seed_area(Some("G2_10_2"));
    client(&mut e, &lock);
    hud(&mut e, Some("step-10"));
    for line in [
        format!("{speaker}Помоги мне! Она обезумела!"),
        format!("{speaker}Она нападает!"),
        format!("{speaker}Скорее, сбей"),
        format!("#{lock}"),
        "Руджа, инженер ужаса: Скорее, сбей замок!".into(),
    ] {
        client(&mut e, &line);
    }
    e.feed_line(
        &format!("2026/03/10 19:01:00 12000 abcd1234 [INFO Client 17] {lock}"),
        false,
    );
    assert_eq!(row(&e).current_step.as_deref(), Some("Победите Руджу"));
    let saved = e.to_json();
    client(&mut e, &lock);
    assert_eq!(e.to_json(), saved);
    assert_eq!(row(&e).current_step.as_deref(), Some(hint));
    hud(&mut e, None);
    assert_eq!(row(&e).current_step.as_deref(), Some(hint));
    assert_eq!(row(&e).status, qt_engine::Status::InProgress);
    client(&mut e, &format!("{speaker}Да благословят тебя ветры!"));
    assert_ne!(row(&e).current_step.as_deref(), Some(hint));
    client(&mut e, &format!("{speaker}Пожалуйста! Вытащи меня отсюда!"));
    assert_eq!(row(&e).current_step.as_deref(), Some(hint));
    e.tick_step("Maelis", TRAIL, "step-10", true).unwrap();
    assert_ne!(row(&e).current_step.as_deref(), Some(hint));
    e.tick_step("Maelis", TRAIL, "step-10", false).unwrap();
    hud(&mut e, Some("step-10"));
    client(&mut e, &lock);
    hud(&mut e, Some("step-11"));
    assert_eq!(
        row(&e).current_step.as_deref(),
        Some("Поговорите с отступницей")
    );
    hud(&mut e, Some("step-10"));
    assert_ne!(row(&e).current_step.as_deref(), Some(hint));
    client(&mut e, &lock);
    e.seed_area(Some("G2_10_2"));
    // A partial map in the next instance cannot establish the Rudja step.
    let map = Reading {
        act: 2,
        map: true,
        top: true,
        active: vec![Goal {
            id: VARRIC.into(),
            supplies: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(e.observe_journal(e.journal_target().unwrap(), &map));
    client(&mut e, &lock);
    assert!(!e.risu_requests_release());
    hud(&mut e, Some("step-10"));
    assert_ne!(row(&e).current_step.as_deref(), Some(hint));
    assert!(!e
        .character("Maelis")
        .unwrap()
        .journal
        .completed
        .contains(TRAIL));
}

fn sample() -> (Engine, Settings) {
    let data = QuestData::parse(include_str!("../../../data/quests.json")).unwrap();
    let mut engine = Engine::new(Arc::new(data));
    engine
        .load_character(&serde_json::json!({"name":"Maelis","ownership":"own"}))
        .unwrap();
    engine.pin(Some("Maelis")).unwrap();
    engine.seed_area(Some("G2_town"));
    let target = engine.journal_target().unwrap();
    let row = |id: &str, step: &str, supplies: bool| Goal {
        id: id.into(),
        step: Some(step.into()),
        supplies,
        count: supplies.then_some([125, 125]),
        ..Default::default()
    };
    let hud = Reading {
        act: 2,
        top: true,
        active: vec![
            row(TRAIL, "step-30", false),
            row(VARRIC, "step-13", true),
            row(SNAKES, "step-3", true),
        ],
        ..Default::default()
    };
    assert!(engine.observe_journal(target, &hud));
    let map = Reading {
        act: 2,
        map: true,
        completed: [CITY.into()].into(),
        ..Default::default()
    };
    assert!(engine.observe_journal(target, &map));
    (
        engine,
        Settings {
            language: Language::Russian,
            screen_reading: true,
            only_worth_it: false,
            ..Default::default()
        },
    )
}

#[test]
fn russian_next_up_uses_hud_order_and_detail_uses_the_unfinished_step() {
    let (engine, settings) = sample();
    let view = build_view(&engine, &settings, &UiState::default());
    assert!(view.game_goals);
    assert_eq!(
        view.next_up
            .iter()
            .map(|r| r.id.as_str())
            .collect::<Vec<_>>(),
        [TRAIL, VARRIC, SNAKES]
    );
    assert_eq!(
        view.next_up[0].current_step.as_deref(),
        Some("Откройте карту пустыни и отправляйтесь в Дешар")
    );
    for (row, dest) in view.next_up[1..]
        .iter()
        .zip(["к Укреплённым воротам", "в Твердыню Клана змеи"])
    {
        assert_eq!(row.current_step.as_deref(), Some("Припасы · 125/125"));
        let tip = row.current_tip.as_deref().unwrap();
        assert!(tip.contains(dest) && tip.contains("Варриком"));
    }
    let detail = build_view(
        &engine,
        &settings,
        &UiState {
            detail: Some(TRAIL.into()),
            ..Default::default()
        },
    )
    .detail
    .unwrap();
    assert_eq!(
        detail
            .steps
            .iter()
            .find(|s| s.state == StepPhase::Current)
            .unwrap()
            .id,
        "step-30"
    );
    let all = build_view(
        &engine,
        &settings,
        &UiState {
            view_kind: ViewKind::Campaign,
            ..Default::default()
        },
    );
    assert!(!all.game_goals);
    let city = all
        .acts
        .iter()
        .flat_map(|a| &a.quests)
        .find(|q| q.id == CITY)
        .unwrap();
    assert_eq!(city.status, qt_engine::Status::Done);
    assert!(!city.inferred && !city.needs_tick);
}

#[test]
fn no_live_panel_when_disabled_and_no_stale_counter_after_a_manual_tick() {
    let (mut engine, mut settings) = sample();
    engine
        .quest_action("Maelis", TRAIL, QuestAction::MarkDone)
        .unwrap();
    engine
        .quest_action("Maelis", SNAKES, QuestAction::Skip)
        .unwrap();
    engine.tick_step("Maelis", VARRIC, "step-13", true).unwrap();
    let v = build_view(&engine, &settings, &UiState::default());
    assert!(v.game_goals);
    assert_eq!(v.next_up.len(), 1);
    assert_eq!(v.next_up[0].id, VARRIC);
    assert!(!v.next_up[0]
        .current_step
        .as_deref()
        .unwrap_or("")
        .contains("125/125"));
    settings.screen_reading = false;
    assert!(!build_view(&engine, &settings, &UiState::default()).game_goals);
    settings.screen_reading = true;
    settings.language = Language::English;
    let en = build_view(&engine, &settings, &UiState::default());
    assert!(!en.game_goals);
    assert!(serde_json::to_value(&en)
        .unwrap()
        .get("game_goals")
        .is_none());
    assert!(en.next_up.iter().all(|r| r.name.is_ascii()));
}
