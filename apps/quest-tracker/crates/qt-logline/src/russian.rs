//! Russian Client.txt spellings. The log can span languages, so recognition
//! is independent of the selected display language. Only system messages
//! or canonical speakers on the caller's allowlist reach the engine.
use super::{Allowlist, EventKind, PartyChange, PointPool};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const RISU: &str = "Рису, фаридунка-отступница";

pub(super) fn risu(text: &str) -> Option<EventKind> {
    // Calls for help during combat are not requests to break the lock.
    let line = text
        .strip_prefix("<<set:F>><<set:S>><<set:FS>>")
        .unwrap_or(text)
        .trim();
    let requested = match line {
        "Скорее, сбей замок!" | "Пожалуйста! Вытащи меня отсюда!" => {
            true
        }
        "Да благословят тебя ветры!" => false,
        _ => return None,
    };
    Some(EventKind::RisuLock { requested })
}

#[derive(Deserialize)]
struct Aliases {
    classes: HashMap<String, String>,
    speakers: HashMap<String, String>,
    lines: HashMap<String, HashMap<String, String>>,
}

fn aliases() -> &'static Aliases {
    static ALIASES: OnceLock<Aliases> = OnceLock::new();
    ALIASES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../locales/ru/log.json"))
            .expect("checked Russian log aliases")
    })
}

pub(super) fn npc(speaker: &str, text: &str, allow: &Allowlist) -> Option<EventKind> {
    static MARKUP: OnceLock<Regex> = OnceLock::new();
    let speaker = aliases().speakers.get(speaker)?;
    if !allow.is_npc(speaker) {
        return None;
    }
    let canonical = aliases().lines.get(speaker).and_then(|lines| {
        let tags = MARKUP.get_or_init(|| Regex::new(r"<<set:[^>]+>>|<[^>]+>").unwrap());
        let key: String = tags
            .replace_all(text, "")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .map(|c| if c == 'ё' { 'е' } else { c })
            .collect();
        lines.get(&key)
    });
    Some(EventKind::NpcLine {
        speaker: speaker.clone(),
        text: canonical.cloned().unwrap_or_else(|| text.to_string()),
    })
}

struct Patterns {
    level: Regex,
    slain: Regex,
    points: Regex,
    weapon: Regex,
    party: Regex,
}

pub(super) fn system(message: &str) -> Option<EventKind> {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    let p = PATTERNS.get_or_init(|| Patterns {
        level: Regex::new(r"^: (\S+) \(([^)]+)\) достигает (\d+) уровня\.?$").unwrap(),
        slain: Regex::new(r"^: (\S+) был(?:а)? повержен(?:а)?\.$").unwrap(),
        points: Regex::new(r"^: Вы получили очков пассивных умений: (\d+)\.$").unwrap(),
        weapon: Regex::new(r"^: Вы получили (\d+) очк(?:о|а|ов) пассивных умений( для набора оружия)?\.$").unwrap(),
        party: Regex::new(r"^: (\S+) (входит в область|покидает область|присоединяется к области|покинул область|покинула область)\.$").unwrap(),
    });
    if let Some(c) = p.level.captures(message) {
        let class = aliases()
            .classes
            .get(&c[2])
            .cloned()
            .unwrap_or_else(|| c[2].to_string());
        return Some(EventKind::LevelUp {
            name: c[1].into(),
            class,
            level: c[3].parse().ok()?,
        });
    }
    if let Some(c) = p.slain.captures(message) {
        return Some(EventKind::Slain { name: c[1].into() });
    }
    if let Some(c) = p.points.captures(message) {
        return Some(EventKind::Points {
            pool: PointPool::Passive,
            amount: c[1].parse().ok()?,
        });
    }
    if let Some(c) = p.weapon.captures(message) {
        let pool = if c.get(2).is_some() {
            PointPool::WeaponSet
        } else {
            PointPool::Passive
        };
        return Some(EventKind::Points {
            pool,
            amount: c[1].parse().ok()?,
        });
    }
    if let Some(c) = p.party.captures(message) {
        let change = if c[2].starts_with("покин") || c[2].starts_with("покид") {
            PartyChange::Left
        } else {
            PartyChange::Joined
        };
        return Some(EventKind::Party {
            name: c[1].into(),
            change,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_message;

    #[test]
    fn russian_system_messages_and_english_with_a_cyrillic_name() {
        let allow = Allowlist::new(Vec::<String>::new(), Vec::<String>::new());
        let parse = |s| parse_message(s, &allow);
        assert_eq!(
            parse(": Пример (Тень) достигает 27 уровня"),
            parse(": Пример (Shadow) is now level 27")
        );
        assert_eq!(
            parse(": Пример (Снайпер) достигает 33 уровня."),
            parse(": Пример (Deadeye) is now level 33")
        );
        assert!(matches!(
            parse(": Пример был повержен."),
            Some(EventKind::Slain { .. })
        ));
        assert!(matches!(
            parse(": Вы получили очков пассивных умений: 2."),
            Some(EventKind::Points {
                pool: PointPool::Passive,
                amount: 2
            })
        ));
        assert!(matches!(
            parse(": Вы получили 2 очка пассивных умений для набора оружия."),
            Some(EventKind::Points {
                pool: PointPool::WeaponSet,
                amount: 2
            })
        ));
        assert!(matches!(
            parse(": Пример покидает область."),
            Some(EventKind::Party {
                change: PartyChange::Left,
                ..
            })
        ));
        assert!(parse("@Друг: Пример (Тень) достигает 99 уровня").is_none());
        assert!(parse(": Пример (Тень) достигает 99 уровня по слухам").is_none());
    }

    #[test]
    fn aliases_are_exact_allowlisted_and_not_chat() {
        let allow = Allowlist::new(["Una"], Vec::<String>::new());
        let line = "Уна: <<set:F>><<set:S>><<set:FS>>Что здесь произошло?";
        let canonical = parse_message("Una: What happened here...?", &allow).unwrap();
        assert_eq!(parse_message(line, &allow), Some(canonical));
        assert!(parse_message("Уна: Похожая фраза", &allow).is_some());
        assert!(parse_message("#Уна: Что здесь произошло?", &allow).is_none());
        assert!(parse_message("Друг: Что здесь произошло?", &allow).is_none());
        let empty = Allowlist::new(Vec::<String>::new(), Vec::<String>::new());
        assert!(parse_message(line, &empty).is_none());
    }

    #[test]
    fn russian_boss_lines_keep_distinct_campaign_endings() {
        let allow = Allowlist::new(
            ["The King in the Mists", "The Hooded One"],
            Vec::<String>::new(),
        );
        let parse = |msg| parse_message(msg, &allow).unwrap();
        assert_eq!(
            parse("Хозяин в Туманах: <<set:M>>Мы встретимся снова..."),
            parse("The King in the Mists: We will meet again...")
        );
        // HoodedMentor_GV_Beast is still in English under the Russian name.
        let ending = parse("The Hooded One: And so at last... it is done!");
        assert_eq!(parse("Скрытный: And so at last... it is done!"), ending);
        // Mentor_A6_BeastPostFight_B1_Wild is a different event.
        assert_ne!(parse("Скрытный: And so at last... it is done."), ending);
        let other = "Бремя моего бесконечного изгнания... и мук... вновь возвращается ко мне.";
        assert_eq!(
            parse(&format!("Скрытный: {other}")),
            parse(&format!("The Hooded One: {other}"))
        );
    }
}
