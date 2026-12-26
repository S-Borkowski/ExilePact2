//! Regression coverage for names reused by separate chapter tables on one page.
use qt_engine::{Engine, QuestData, Status};
use std::sync::Arc;
fn catalogue() -> Arc<QuestData> {
    Arc::new(QuestData::parse(include_str!("../../../data/quests.json")).unwrap())
}
#[test]
fn different_chapters_keep_separate_signal_and_progress_ids() {
    let data = catalogue();
    let id = "the-trail-of-corruption-act-2";
    assert_eq!(data.quest(id).map(|q| q.act), Some(2));
    for act in 2..=5 {
        let id = format!("a-call-to-arms-act-{act}");
        assert_eq!(data.quest(&id).map(|q| q.act), Some(act));
        assert_eq!(
            data.quest(&id).unwrap().name,
            data.quest("a-call-to-arms").unwrap().name
        );
    }
    let mut e = Engine::new(data);
    let who = "Maelis_Thornby";
    e.load_character(&serde_json::json!({"name":who, "ownership":"own"}))
        .unwrap();
    e.pin(Some(who)).unwrap();
    let mut enter = |code: &str| {
        e.feed_line(&format!(r#"2026/03/10 19:01:00 12000 abcd1234 [DEBUG Client 17] Generating level 28 area "{code}" with seed 7"#), true);
    };
    enter("Abyss_Intro");
    enter("Abyss_Hub");
    enter("G2_8");
    assert_eq!(e.current_area(), Some("G2_8"));
    let trail = e.quest_state(who, id).unwrap();
    assert_eq!(trail.status, Status::InProgress);
    assert_eq!(trail.current_step.as_deref(), Some("step-30"));
    assert_eq!(
        e.quest_state(who, "the-trail-of-corruption")
            .unwrap()
            .current_step,
        None
    );
    let well = e.quest_state(who, "the-well-of-souls").unwrap();
    assert_eq!(well.current_step.as_deref(), Some("step-4"));
}
use qt_engine::journal::{Goal, Reading};
use qt_engine::QuestAction;

fn active() -> Reading {
    Reading {
        act: 2,
        top: true,
        active: vec![
            Goal {
                id: "the-trail-of-corruption-act-2".into(),
                step: Some("step-30".into()),
                ..Default::default()
            },
            Goal {
                id: "a-call-to-arms-act-2".into(),
                step: Some("step-13".into()),
                count: Some([49, 125]),
                supplies: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn signed_in() -> Engine {
    let mut engine = Engine::new(catalogue());
    for who in ["Maelis", "Rain"] {
        engine
            .load_character(&serde_json::json!({"name":who, "ownership":"own"}))
            .unwrap();
    }
    engine.pin(Some("Maelis")).unwrap();
    engine.seed_area(Some("G2_town"));
    engine
}

#[test]
fn scroll_and_gaps_do_not_complete_an_active_quest() {
    let mut e = signed_in();
    let target = e.journal_target().unwrap();
    let mut frame = active();
    assert!(e.observe_journal(target, &frame));
    assert!(!e.observe_journal(target, &frame));
    let trail = &frame.active[0].id;
    assert_eq!(
        e.quest_state("Maelis", trail)
            .unwrap()
            .current_step
            .as_deref(),
        Some("step-29")
    );
    let city = "the-city-of-seven-waters";
    let mut scroll = Reading {
        act: 2,
        map: true,
        completed: [city.into()].into(),
        ..Default::default()
    };
    assert!(e.observe_journal(target, &scroll));
    assert_eq!(e.quest_state("Maelis", city).unwrap().status, Status::Done);
    assert_eq!(e.character("Maelis").unwrap().journal.active.len(), 2);
    scroll.top = true;
    scroll.active.push(Goal {
        id: frame.active[1].id.clone(),
        supplies: true,
        ..Default::default()
    });
    e.observe_journal(target, &scroll);
    let old = &e.character("Maelis").unwrap().journal;
    assert!(old.active.contains(&frame.active[1]));
    let saved = e.character_json("Maelis").unwrap();
    let mut fresh = signed_in();
    fresh.load_character(&saved).unwrap();
    assert_eq!(
        fresh.quest_state("Maelis", city).unwrap().status,
        Status::Done
    );
    assert!(!fresh
        .character("Maelis")
        .unwrap()
        .journal
        .in_area(Some("G2_town")));
    frame.active[1].count = Some([125, 125]);
    assert!(fresh.observe_journal(fresh.journal_target().unwrap(), &frame));
    assert_eq!(
        fresh.character("Maelis").unwrap().journal.active,
        frame.active
    );
    assert!(fresh.observe_journal(
        fresh.journal_target().unwrap(),
        &Reading {
            act: 2,
            ..Default::default()
        }
    ));
    assert!(fresh.character("Maelis").unwrap().journal.active.is_empty());
    assert_eq!(
        fresh
            .quest_state("Maelis", &frame.active[0].id)
            .unwrap()
            .status,
        Status::InProgress
    );
}

#[test]
fn old_frames_cannot_follow_the_character_into_another_instance_or_pin() {
    let mut e = signed_in();
    let target = e.journal_target().unwrap();
    let frame = active();
    assert!(e.observe_journal(target, &frame));
    e.feed_line(r#"2026/03/10 19:01:01 13000 abcd1234 [DEBUG Client 17] Generating level 28 area "G2_8" with seed 17"#,true);
    assert_eq!(
        e.quest_state("Maelis", &frame.active[0].id)
            .unwrap()
            .current_step
            .as_deref(),
        Some("step-30")
    );
    e.seed_area(Some("G2_town"));
    assert!(!e.observe_journal(target, &frame));
    let new = e.journal_target().unwrap();
    assert_ne!(new, target);
    e.pin(Some("Rain")).unwrap();
    assert!(!e.observe_journal(new, &frame));
    assert!(e.character("Rain").unwrap().journal.empty());
    let other = e.journal_target().unwrap();
    let mut invalid = frame.clone();
    invalid.active[0].step = Some("missing".into());
    invalid.active[1].id = "a-call-to-arms-act-3".into();
    assert!(!e.observe_journal(other, &invalid));
    assert!(e.character("Rain").unwrap().journal.empty());
}

#[test]
fn a_display_title_must_belong_to_the_quest_and_cannot_override_a_step() {
    let mut e = signed_in();
    let mut frame = active();
    frame.active[0].step = None;
    frame.active[0].title_step = Some("missing".into());
    frame.active[1].title_step = Some("step-1".into());
    assert!(e.observe_journal(e.journal_target().unwrap(), &frame));
    let journal = &e.character("Maelis").unwrap().journal;
    assert!(journal.active.iter().all(|g| g.title_step.is_none()));
    assert!(!journal.steps.contains_key(&frame.active[0].id));
    assert_eq!(journal.steps[&frame.active[1].id], "step-13");
}

#[test]
fn explicit_overrides_win_and_bad_counts_are_ignored() {
    let mut e = signed_in();
    let target = e.journal_target().unwrap();
    let mut frame = active();
    let id = "a-call-to-arms-act-2";
    e.quest_action("Maelis", id, QuestAction::MarkDone).unwrap();
    frame.active[1].count = Some([129, 125]);
    assert!(e.observe_journal(target, &frame));
    assert!(e.character("Maelis").unwrap().journal.active[1]
        .count
        .is_none());
    assert_eq!(e.quest_state("Maelis", id).unwrap().status, Status::Done);
    assert!(e.character("Maelis").unwrap().evidence.is_empty());
}
