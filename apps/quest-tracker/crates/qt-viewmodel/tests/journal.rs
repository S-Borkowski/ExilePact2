use qt_engine::journal::{Goal, Reading};
use qt_engine::{Engine, QuestAction, QuestData};
use qt_viewmodel::{build_view, Language, Settings, StepPhase, UiState, ViewKind};
use std::sync::Arc;

const TRAIL: &str = "the-trail-of-corruption-act-2";
const VARRIC: &str = "a-call-to-arms-act-2";
const SNAKES: &str = "taming-the-serpents";
const CITY: &str = "the-city-of-seven-waters";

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
