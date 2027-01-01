//! Translation belongs to the display layer. Never translate identifiers,
//! signals, the engine's quest data or text used to classify rewards.
use qt_engine::{Quest, Step};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ru")]
    Russian,
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // A newer or malformed language in the store must not reset other settings.
        Ok(match Value::deserialize(d)?.as_str() {
            Some("ru") => Self::Russian,
            _ => Self::English,
        })
    }
}

impl Language {
    /// Old English snapshots and stores keep their exact JSON shape.
    pub fn is_english(&self) -> bool {
        *self == Self::English
    }

    pub fn ocr_tag(self) -> &'static str {
        match self {
            Self::English => "en-US",
            Self::Russian => "ru-RU",
        }
    }

    /// Link to the page actually checked for this quest. Several English
    /// slugs have no Russian page and use the Russian campaign index.
    pub fn source_url(self, quest: &Quest) -> String {
        if self.is_english() || !quest.source_url.starts_with("https://poe2db.tw/us/") {
            return quest.source_url.clone();
        }
        self.quest(quest)["source_url"]
            .as_str()
            .filter(|url| url.starts_with("https://poe2db.tw/ru/"))
            .unwrap_or(&quest.source_url)
            .to_owned()
    }

    fn catalog(self) -> &'static Value {
        static RU: OnceLock<Value> = OnceLock::new();
        match self {
            Self::English => &Value::Null,
            Self::Russian => RU.get_or_init(|| {
                serde_json::from_str(include_str!("../../../locales/ru/quests.json"))
                    .expect("checked bundled Russian catalogue")
            }),
        }
    }

    pub(crate) fn label(self, group: &str, original: &str) -> String {
        self.catalog()[group][original]
            .as_str()
            .unwrap_or(original)
            .to_owned()
    }

    fn quest(self, quest: &Quest) -> &'static Value {
        let entry = &self.catalog()["quests"][&quest.id];
        if entry["source"] == quest.name.as_str() {
            entry
        } else {
            &Value::Null
        }
    }

    pub fn name(self, quest: &Quest) -> String {
        self.quest(quest)["name"]
            .as_str()
            .unwrap_or(&quest.name)
            .to_owned()
    }

    // Step numbers change between campaign versions. Fall back to the
    // original if a key was reused for a step with a different title.
    fn step(self, quest: &Quest, step: &Step) -> &'static Value {
        let entry = &self.quest(quest)["steps"][&step.id];
        if entry["source"] == step.title.as_str() {
            entry
        } else {
            &Value::Null
        }
    }

    pub fn title(self, quest: &Quest, step: &Step) -> String {
        self.step(quest, step)["title"]
            .as_str()
            .unwrap_or(&step.title)
            .to_owned()
    }

    /// The game can shorten the instruction on the map. Keep the HUD
    /// alternatives tied to the same checked catalogue entries as titles.
    pub fn hud_instruction(
        self,
        quest: &Quest,
        step: &Step,
    ) -> Option<(&'static str, &'static str)> {
        self.step(quest, step)["title"].as_str()?;
        match (quest.id.as_str(), step.id.as_str()) {
            ("earning-passage", "step-3") => {
                Some(("G2_1", "Найдите гиеновых рейдеров и уничтожьте их"))
            }
            ("the-trail-of-corruption-act-2", "step-7") => {
                Some(("G2_10_1", "Осмотрите Каменоломню Маудун"))
            }
            _ => None,
        }
    }

    pub fn area_name(self, original: &str) -> String {
        self.label("areas", original)
    }

    pub fn body(self, quest: &Quest, step: &Step) -> String {
        self.step(quest, step)["text"]
            .as_str()
            .unwrap_or(&step.text)
            .to_owned()
    }

    pub(crate) fn tip(self, step: &Step) -> Option<String> {
        step.tip.as_deref().map(|t| self.label("hints", t))
    }

    pub(crate) fn act(self, number: u32) -> String {
        match self {
            Self::English => format!("Act {number}"),
            Self::Russian => format!("Акт {number}"),
        }
    }

    pub(crate) fn completed(self, name: &str) -> String {
        match self {
            Self::English => format!("Quest done: {name}."),
            Self::Russian => format!("Задание «{name}» выполнено."),
        }
    }

    pub(crate) fn available(self, name: &str) -> String {
        match self {
            Self::English => format!("Now available: {name}."),
            Self::Russian => format!("Доступно задание «{name}»."),
        }
    }

    pub(crate) fn started(self, name: &str, next: Option<&str>) -> String {
        match (self, next) {
            (Self::English, Some(next)) => format!("Quest started: {name}; next: {next}."),
            (Self::English, None) => format!("Quest started: {name}."),
            (Self::Russian, Some(next)) => format!("Начато задание «{name}». Далее — {next}."),
            (Self::Russian, None) => format!("Начато задание «{name}»."),
        }
    }

    pub(crate) fn advanced(self, name: &str, done: &str, next: Option<&str>) -> String {
        match (self, next) {
            (Self::English, Some(next)) => format!("{name}: {done} done; next: {next}."),
            (Self::English, None) => format!("{name}: {done} done."),
            (Self::Russian, Some(next)) => {
                format!("«{name}». Этап «{done}» выполнен. Далее — {next}.")
            }
            (Self::Russian, None) => format!("«{name}». Этап «{done}» выполнен."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_only_quest_uses_the_checked_russian_page() {
        let data: qt_engine::QuestData =
            serde_json::from_str(include_str!("../../../data/quests.json")).unwrap();
        let quest = data.quest("the-forgotten-prisoner").unwrap();
        assert_eq!(Language::English.source_url(quest), quest.source_url);
        assert_eq!(
            Language::Russian.source_url(quest),
            "https://poe2db.tw/ru/Quest"
        );
    }

    #[test]
    fn new_or_reused_ids_keep_the_new_source() {
        let data: qt_engine::QuestData =
            serde_json::from_str(include_str!("../../../data/quests.json")).unwrap();
        let mut quest = data
            .quests
            .into_iter()
            .find(|q| q.id == "secrets-in-the-dark")
            .unwrap();
        let lang = Language::Russian;
        assert_eq!(lang.name(&quest), "Тайны в темноте");
        assert_eq!(
            lang.title(&quest, &quest.steps[2]),
            "Попросите Уну о помощи"
        );
        quest.steps[2].title = "Talk to another NPC".into();
        quest.steps[2].text = "A new instruction".into();
        assert_eq!(lang.title(&quest, &quest.steps[2]), "Talk to another NPC");
        assert_eq!(lang.body(&quest, &quest.steps[2]), "A new instruction");
        quest.name = "A replacement quest".into();
        assert_eq!(lang.name(&quest), quest.name);
        assert_eq!(lang.title(&quest, &quest.steps[0]), quest.steps[0].title);
        quest.id = "a-new-id".into();
        assert_eq!(lang.name(&quest), quest.name);
        assert_eq!(lang.label("areas", "A new area"), "A new area");
        let other = "https://example.org/us/test";
        quest.source_url = other.into();
        assert_eq!(lang.source_url(&quest), other);
    }
}
