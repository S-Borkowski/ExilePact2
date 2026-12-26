//! The locale is presentation data. It cannot change a signal, a quest ID
//! or the player's store. All input here is the shipped catalogue or a fixture.
use qt_engine::QuestData;
use qt_viewmodel::{Language, Settings};
use serde_json::{json, Value};

#[test]
fn old_settings_stay_english_and_a_language_patch_round_trips() {
    let old = json!({"opacity": 0.7, "screen_reading": true, "theme": "claude"});
    let en: Settings = serde_json::from_value(old).unwrap();
    assert_eq!(en.language, Language::English);
    assert!(serde_json::to_value(&en).unwrap().get("language").is_none());
    let ru = en.patched(&json!({"language": "ru"})).unwrap();
    assert_eq!(ru.language, Language::Russian);
    assert_eq!(
        ru,
        serde_json::from_value(serde_json::to_value(&ru).unwrap()).unwrap()
    );
    assert_eq!(ru.patched(&json!({"language": "en"})).unwrap(), en);
    for bad in [json!("xx"), json!(""), json!(true), Value::Null, json!({})] {
        assert!(ru.patched(&json!({"language": bad})).is_err());
        let saved: Settings =
            serde_json::from_value(json!({"language": bad, "opacity": 0.7})).unwrap();
        assert_eq!(saved.language, Language::English);
        assert_eq!(saved.opacity, 0.7);
    }
}

#[test]
fn russian_catalogue_covers_the_shipped_data() {
    let data: QuestData = serde_json::from_str(include_str!("../../../data/quests.json")).unwrap();
    let pack: Value =
        serde_json::from_str(include_str!("../../../locales/ru/quests.json")).unwrap();
    let russian = |v: &Value| {
        v.as_str()
            .is_some_and(|text| text.chars().any(|c| matches!(c, 'А'..='я' | 'ё' | 'Ё')))
    };
    assert_eq!(pack["quests"].as_object().unwrap().len(), data.quests.len());
    for quest in &data.quests {
        let item = &pack["quests"][&quest.id];
        assert_eq!(item["source"], quest.name, "{}", quest.id);
        assert!(russian(&item["name"]), "{}", quest.id);
        assert!(russian(&pack["why"][&quest.worth_reason]), "{}", quest.id);
        if let Some(name) = &quest.giver {
            assert!(russian(&pack["givers"][name]), "{name}");
        }
        for code in &quest.zones {
            let name = data.areas.get(code).map_or(code, |a| &a.name);
            assert!(russian(&pack["areas"][name]), "{name}");
        }
        for reward in &quest.rewards {
            assert!(russian(&pack["rewards"][&reward.text]), "{}", reward.text);
        }
        assert_eq!(item["steps"].as_object().unwrap().len(), quest.steps.len());
        for step in &quest.steps {
            let translated = &item["steps"][&step.id];
            assert_eq!(translated["source"], step.title, "{}/{}", quest.id, step.id);
            assert!(russian(&translated["title"]), "{}/{}", quest.id, step.id);
            assert!(
                step.text.is_empty() || russian(&translated["text"]),
                "{}/{}",
                quest.id,
                step.id
            );
            if let Some(tip) = &step.tip {
                assert!(russian(&pack["hints"][tip]), "{tip}");
            }
        }
    }
    for class in &data.classes {
        for name in std::iter::once(&class.name).chain(&class.ascendancies) {
            assert!(russian(&pack["classes"][name]), "{name}");
        }
    }
}

#[test]
fn bundled_russian_text_has_dated_sources() {
    let pack: Value =
        serde_json::from_str(include_str!("../../../locales/ru/quests.json")).unwrap();
    let sources: Value =
        serde_json::from_str(include_str!("../../../locales/ru/sources.json")).unwrap();
    let voice: Value =
        serde_json::from_str(include_str!("../../../locales/ru/voice.json")).unwrap();
    let log: Value = serde_json::from_str(include_str!("../../../locales/ru/log.json")).unwrap();
    let check = |entry: &Value, prefix: &str| {
        let url = entry["source_url"].as_str().expect("missing source URL");
        let date = entry["fetched"].as_str().expect("missing fetch date");
        assert!(url.starts_with(prefix) && url.len() > prefix.len(), "{url}");
        assert_eq!(date.len(), 10, "{url}");
        assert!(
            date.bytes().enumerate().all(|(i, c)| match i {
                4 | 7 => c == b'-',
                _ => c.is_ascii_digit(),
            }),
            "{url}: {date}"
        );
    };
    let ru = "https://poe2db.tw/ru/";
    let en = "https://poe2db.tw/us/";
    let pinned = "https://github.com/S-Borkowski/ExilePact2/blob/";
    check(&sources["catalogue"], pinned);
    check(&sources["quest_index"], ru);
    check(&sources["classes"], ru);
    for entry in pack["quests"].as_object().unwrap().values() {
        check(entry, ru);
        if let Some(pair) = entry.get("english_match") {
            check(pair, en);
        }
        if let Some(steps) = entry.get("translated_steps") {
            for step in steps.as_array().unwrap() {
                assert!(entry["steps"].get(step.as_str().unwrap()).is_some());
            }
        }
    }
    for class in voice.as_object().unwrap().keys() {
        check(&sources["voice"][class], ru);
    }
    for speaker in log["speakers"].as_object().unwrap().values() {
        let name = speaker.as_str().unwrap();
        let entry = &sources["speakers"][name];
        check(
            entry,
            if entry["kind"] == "translation" {
                pinned
            } else {
                ru
            },
        );
    }
    for name in log["lines"].as_object().unwrap().keys() {
        check(&sources["speakers"][name], ru);
        check(&sources["speakers"][name]["english_match"], en);
    }
    for group in ["areas", "rewards"] {
        for k in pack[group].as_object().unwrap().keys() {
            let entry = &sources[group][k];
            check(
                entry,
                if entry["kind"] == "translation" {
                    pinned
                } else {
                    ru
                },
            );
        }
    }
}
