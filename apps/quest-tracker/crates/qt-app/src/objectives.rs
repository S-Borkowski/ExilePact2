//! Recognize journal rows in the Russian HUD and the world map.
//! Only the right-hand band of the foreground game window is sampled.
//! No raw words, frames, party names or other screen content leave this module.
use qt_engine::journal::{Goal, Reading};
use qt_engine::QuestData;
use qt_screen::{Image, PixelLine, PixelRect, ScreenBackend};
use qt_viewmodel::Language;

pub(crate) fn band(c: PixelRect) -> PixelRect {
    let (w, h) = (c.width(), c.height());
    let x = |v| c.left + (w * v + 1280) / 2560;
    let y = |v| c.top + (h * v + 720) / 1440;
    PixelRect::new(x(1968), y(99), x(2511), y(1131))
}
fn words(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .map(|c| match c {
            'ё' => 'е',
            'a' => 'а',
            'e' => 'е',
            'o' => 'о',
            'c' => 'с',
            'x' => 'х',
            'p' => 'р',
            'y' => 'у',
            _ => c,
        })
        .collect()
}
fn score(aa: &str, bb: &str) -> f32 {
    if aa.is_empty() || bb.is_empty() {
        return 0.;
    }
    if aa == bb {
        return 1.;
    }
    let a = aa.chars().take(185).collect::<Vec<_>>();
    let b = bb.chars().take(185).collect::<Vec<_>>();
    let n = a.len().max(b.len());
    if (a.len().abs_diff(b.len()) as f32) > 0.43 * n as f32 {
        return 0.;
    }
    let mut p: Vec<usize> = (0..=b.len()).collect();
    for (i, c) in a.iter().enumerate() {
        let mut diag = p[0];
        p[0] = i + 1;
        for (j, d) in b.iter().enumerate() {
            let old = p[j + 1];
            p[j + 1] = (diag + usize::from(c != d)).min(1 + old.min(p[j]));
            diag = old;
        }
    }
    1. - p[b.len()] as f32 / n as f32
}
struct Quest {
    id: String,
    title: String,
    act: u32,
    steps: Vec<(String, String, String)>,
    hud: Option<(String, String)>,
    supply_zones: Vec<(String, String)>,
}
/// Build once for this reader from the same version-checked translations
/// as the panel, so a stale ID cannot match a retitled step.
pub(crate) struct Catalogue(Vec<Quest>);

impl Catalogue {
    pub(crate) fn new(data: &QuestData) -> Self {
        let ru = Language::Russian;
        Self(
            data.quests
                .iter()
                .map(|q| Quest {
                    id: q.id.clone(),
                    title: words(&ru.name(q)),
                    act: q.act,
                    hud: q.steps.iter().find_map(|s| {
                        let (_, title) = ru.hud_instruction(q, s)?;
                        Some((s.id.clone(), words(title)))
                    }),
                    supply_zones: if q.steps.iter().any(|s| ru.title(q, s) == "Соберите припасы")
                    {
                        q.zones
                            .iter()
                            .filter_map(|code| {
                                let area = data.areas.get(code).filter(|a| a.act == q.act)?;
                                let name = words(&ru.area_name(&area.name));
                                (!name.is_empty()).then(|| (code.clone(), name))
                            })
                            .collect()
                    } else {
                        Vec::new()
                    },
                    steps: q
                        .steps
                        .iter()
                        .map(|s| (s.id.clone(), words(&ru.title(q, s)), words(&ru.body(q, s))))
                        .collect(),
                })
                .collect(),
        )
    }
}

fn which<'a>(db: &'a Catalogue, act: u32, name: &str) -> Option<&'a Quest> {
    let needle = words(name);
    if !(4..=72).contains(&needle.chars().count()) {
        return None;
    }
    let mut top = 0.;
    let mut second = 0.;
    let mut win = None;
    for q in db.0.iter().filter(|q| q.act == act) {
        let s = score(&needle, &q.title);
        if s > top {
            second = top;
            top = s;
            win = Some(q)
        } else if s > second {
            second = s;
        }
    }
    win.filter(|_| {
        top >= if needle.chars().count() < 8 {
            0.86
        } else {
            0.78
        } && top - second > 0.075
    })
}
fn counter(s: &str) -> Option<[u32; 2]> {
    let (l, r) = s.rsplit_once('/')?;
    let a: String = l
        .trim_end()
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let b: String = r
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let [a, b] = [a.parse::<u32>().ok()?, b.parse().ok()?];
    (b > 0 && a <= b && b <= 99999).then_some([a, b])
}
fn objective(q: &Quest, raw: &str) -> Goal {
    let count = counter(raw);
    let cleaned = if count.is_some() {
        raw.trim_end_matches(|c: char| {
            c.is_ascii_digit() || c.is_whitespace() || "()[]/.,!".contains(c)
        })
    } else {
        raw
    };
    let goal = words(cleaned);
    // Only accept a whole travel instruction with one possible destination
    // from this quest and act. Never pass raw OCR text to the overlay.
    if let Some(place) = goal
        .strip_prefix("посетитеобласть")
        .filter(|_| count.is_none())
    {
        let mut matches = q.supply_zones.iter().filter(|(_, name)| {
            name == place || (place.chars().count() >= 8 && score(place, name) >= 0.88)
        });
        if let (Some((code, _)), None) = (matches.next(), matches.next()) {
            return Goal {
                id: q.id.clone(),
                visit_area: Some(code.clone()),
                ..Default::default()
            };
        }
    }
    let supplies = goal.contains("припас")
        || goal.contains("прпас")
        || (count.is_some() && goal.contains("варрик"));
    let mut win = None;
    let mut top = 0.;
    let mut runner = 0.;
    let mut candidates = Vec::with_capacity(q.steps.len());
    for (id, title, body) in &q.steps {
        let mut s = score(&goal, title).max(score(&goal, body));
        if let Some((_, alternative)) = q.hud.as_ref().filter(|(step, _)| step == id) {
            if count.is_some() || supplies || goal.starts_with("не") || goal.contains("неуничтож")
            {
                continue;
            }
            let hud = score(&goal, alternative);
            if hud >= 0.89 {
                s = s.max(hud);
            } else if s < 0.85 {
                // The target's name alone can resemble the short heading.
                continue;
            }
        }
        if !title.is_empty() && goal.starts_with(title) {
            s = s.max(0.89);
        }
        if supplies && title == "соберитеприпасы" {
            // Long HUD text includes the specific destination. A generic
            // map objective alone may correspond to several different steps.
            let dest = body.rsplit_once("отправиться").map(|(_, d)| d);
            if let Some(dest) = dest.filter(|d| d.chars().count() > 7) {
                let tail = goal
                    .chars()
                    .rev()
                    .take(dest.chars().count())
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                let fit = score(&tail, dest);
                if fit >= 0.76 {
                    s = 0.93 + 0.07 * fit
                } else if goal.chars().count() > 32 {
                    s = s.min(0.54);
                }
            }
        }
        candidates.push((s, id, title));
        if s > top {
            runner = top;
            top = s;
            win = Some(id.clone())
        } else if s > runner {
            runner = s;
        }
    }
    // A repeated instruction can be legible even when its stage is
    // ambiguous. Require every close match to share the same title and
    // the text to match that title directly, not just the body or prefix.
    const MARGIN: f32 = 0.035;
    let tied = top - runner < MARGIN;
    let title_step = if tied && !supplies && top >= 0.78 {
        let mut close = candidates.into_iter().filter(|(s, _, _)| top - s < MARGIN);
        close.next().and_then(|(_, id, title)| {
            let shared = title.chars().count() >= 5
                && score(&goal, title) >= 0.78
                && close.all(|(_, _, other)| other == title);
            shared.then(|| id.clone())
        })
    } else {
        None
    };
    if top < 0.70 || tied {
        win = None;
    }
    Goal {
        id: q.id.clone(),
        step: win,
        title_step,
        count,
        supplies,
        ..Default::default()
    }
}
fn crop(im: &Image, rect: PixelRect, binary: bool) -> Image {
    let mut pixels = Vec::with_capacity((rect.width() * rect.height() * 4) as usize);
    for y in rect.top..rect.bottom {
        let i = ((y as usize) * im.width as usize + rect.left as usize) * 4;
        pixels.extend_from_slice(&im.bgra[i..i + rect.width() as usize * 4]);
    }
    if binary {
        for p in pixels.chunks_exact_mut(4) {
            let (b, g, r) = (p[0] as i16, p[1] as i16, p[2] as i16);
            let v = if r >= 163 && g >= 148 && b >= 80 && r - g < 47 && g - b < 105 {
                0
            } else {
                255
            };
            p.copy_from_slice(&[v, v, v, 255]);
        }
    }
    Image {
        width: rect.width() as u32,
        height: rect.height() as u32,
        bgra: pixels,
    }
}
fn heading(im: &Image, r: PixelRect) -> bool {
    let mut gold = 0;
    let mut ink = 0;
    for y in r.top.max(0)..r.bottom.min(im.height as i32) {
        for x in r.left.max(0)..r.right.min(im.width as i32) {
            let i = (y as usize * im.width as usize + x as usize) * 4;
            let px = &im.bgra[i..i + 3];
            let (b, g, r) = (px[0] as i16, px[1] as i16, px[2] as i16);
            if r > 158 && g > 135 && b > 65 {
                ink += 1;
                if r - b >= 35 && g - b > 20 && r >= g && r - g <= 52 {
                    gold += 1
                }
            }
        }
    }
    gold >= 12 && gold * 5 > ink
}
fn map_layout(im: &Image) -> bool {
    let mut total = 0;
    let mut dark = 0;
    for y in (0..im.height as usize).step_by(11) {
        for x in (6..(im.width as usize * 68 / 100)).step_by(8) {
            let i = (y * im.width as usize + x) * 4;
            let p = &im.bgra[i..i + 3];
            total += 1;
            if p[2] <= 38 && p[1] <= 38 && p[0] <= 40 {
                dark += 1
            }
        }
    }
    dark * 100 > total * 72
}
// The player can open a map page for a chapter other than the
// character's current one. Do not use a shared title from another page
// as evidence about this act.
fn map_act_ok(db: &Catalogue, act: u32, lines: &[PixelLine]) -> bool {
    let mut local = false;
    let mut ambiguous = false;
    for h in lines {
        let title = words(&h.text);
        if title.chars().count() < 4 {
            continue;
        }
        let mut here = false;
        let mut elsewhere = false;
        for q in db.0.iter().filter(|q| q.title == title) {
            if q.act == act {
                here = true;
            } else {
                elsewhere = true;
            }
        }
        if elsewhere && !here {
            return false;
        }
        if here && !elsewhere {
            local = true;
        }
        ambiguous |= here && elsewhere;
    }
    local || !ambiguous
}
fn rows(
    db: &Catalogue,
    im: &Image,
    rect: PixelRect,
    mut lines: Vec<PixelLine>,
    act: u32,
    map: bool,
) -> Reading {
    let mut out = Reading {
        act,
        map,
        top: !map,
        ..Default::default()
    };
    let normx = |x: i32| x * 543 / im.width as i32;
    let normy = |y: i32| y * 1032 / im.height as i32;
    lines.sort_by_key(|line| line.bbox.top);
    let mut last_title = 0;
    for (i, h) in lines.iter().enumerate() {
        let r = h.bbox;
        if !(9..=36).contains(&normy(r.height())) {
            continue;
        }
        let y = normy(r.top + rect.top);
        if map {
            if !(0..=34).contains(&normx(r.left)) {
                continue;
            }
        } else {
            if normx(rect.width() - r.right) > 34
                || !heading(
                    im,
                    PixelRect::new(
                        r.left + rect.left,
                        r.top + rect.top,
                        r.right + rect.left,
                        r.bottom + rect.top,
                    ),
                )
            {
                continue;
            }
        }
        let Some(q) = which(db, act, &h.text) else {
            continue;
        };
        if y - last_title < 42 && last_title != 0 {
            continue;
        }
        let mut text = String::new();
        let mut prev = 0;
        for b in lines.iter().skip(i + 1) {
            let delta = normy(b.bbox.top - r.top);
            if delta > (if map { 151 } else { 122 }) {
                break;
            }
            if delta < (if map { 33 } else { 22 }) {
                continue;
            }
            if text.is_empty() && delta > (if map { 74 } else { 55 }) {
                break;
            }
            if prev != 0 && delta - prev > if map { 37 } else { 30 } {
                break;
            }
            if !(8..=36).contains(&normy(b.bbox.height())) {
                continue;
            }
            if map {
                if normx(b.bbox.left) > 55 {
                    continue;
                }
            } else if normx(rect.width() - b.bbox.right) > 43 {
                continue;
            }
            if !text.is_empty() {
                text.push(' ')
            }
            text.push_str(&b.text);
            prev = delta;
        }
        if words(&text).chars().count() < 4 {
            continue;
        }
        last_title = y;
        if map && y < 57 {
            out.top = true;
        }
        let value = words(&text);
        if map && (value == "заданиевыполнено" || value == "заданиезавершено")
        {
            // The world map shows finished entries in dim grey. A bright
            // "quest complete" sub-step can still have its own looting steps.
            let mut max = 0;
            for yy in r.top.max(0)..r.bottom.min(rect.height()) {
                for xx in r.left.max(0)..r.right.min(rect.width()) {
                    let k = 4
                        * ((yy + rect.top) as usize * im.width as usize
                            + (xx + rect.left) as usize);
                    max = max.max(im.bgra[k + 2]);
                }
            }
            if max < 168 && score(&words(&h.text), &q.title) >= 0.9 {
                out.completed.insert(q.id.clone());
                continue;
            }
        }
        if map
            && !heading(
                im,
                PixelRect::new(
                    r.left + rect.left,
                    r.top + rect.top,
                    r.right + rect.left,
                    r.bottom + rect.top,
                ),
            )
        {
            continue;
        }
        if out.active.iter().any(|g| g.id == q.id) {
            continue;
        }
        let g = objective(q, &text);
        out.active.push(g);
    }
    out
}

pub(crate) fn recognize(
    db: &Catalogue,
    backend: &mut dyn ScreenBackend,
    im: &Image,
    act: u32,
    allow_map: bool,
) -> Option<Reading> {
    if im.width < 120
        || im.height < 250
        || im.bgra.len() != im.width as usize * im.height as usize * 4
        || im.is_black()
    {
        return None;
    }
    let x = |i: i32| (i * im.width as i32 + 271) / 543;
    let y = |i: i32| (i * im.height as i32 + 516) / 1032;
    if allow_map && map_layout(im) {
        let r = PixelRect::new(0, 0, x(383), y(1032));
        let ocr = backend.ocr(&crop(im, r, false)).ok()?;
        if !map_act_ok(db, act, &ocr) {
            return None;
        }
        let f = rows(db, im, r, ocr, act, true);
        if !f.completed.is_empty() || !f.active.is_empty() {
            return Some(f);
        }
    }
    let r = PixelRect::new(x(88), y(273), x(543), y(956));
    let ocr = backend.ocr(&crop(im, r, true)).ok()?;
    let f = rows(db, im, r, ocr, act, false);
    // No visible objectives is different from an OCR/capture error.
    Some(f)
}

#[derive(Default)]
pub(crate) struct StableRows {
    target: Option<(u64, u32)>,
    last: Option<Reading>,
    sent: Option<Reading>,
    count: u32,
}
impl StableRows {
    pub(crate) fn observe(&mut self, target: (u64, u32), now: Option<Reading>) -> Option<Reading> {
        if self.target != Some(target) {
            *self = Self {
                target: Some(target),
                ..Default::default()
            };
        }
        let Some(now) = now else {
            self.last = None;
            self.count = 0;
            return None;
        };
        if self.last.as_ref() == Some(&now) {
            self.count = self.count.saturating_add(1);
        } else {
            self.last = Some(now.clone());
            self.count = 1;
        }
        // Gaps during animations, menus and zone loading must not
        // flicker the list. Long gaps retire the live selection only.
        let need = if now.active.is_empty() && !now.map {
            12
        } else if self
            .sent
            .as_ref()
            .is_some_and(|p| !now.map && p.active.len() > now.active.len())
        {
            3
        } else {
            2
        };
        if self.count < need || self.sent.as_ref() == Some(&now) {
            return None;
        }
        self.sent = Some(now.clone());
        Some(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> &'static Catalogue {
        static DB: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();
        DB.get_or_init(|| {
            Catalogue::new(&QuestData::parse(include_str!("../../../data/quests.json")).unwrap())
        })
    }
    #[test]
    fn cross_act_map_must_not_complete_a_shared_title() {
        let line = |text: &str| PixelLine::new(text, PixelRect::new(10, 20, 120, 40));
        let shared = line("След Порчи");
        assert!(!map_act_ok(db(), 2, std::slice::from_ref(&shared)));
        assert!(!map_act_ok(
            db(),
            2,
            &[shared.clone(), line("Дорога в Клирфелл")]
        ));
        assert!(map_act_ok(db(), 2, &[shared, line("Укрощение змей")]));
    }
    #[test]
    fn repeated_names_are_act_specific() {
        assert_eq!(
            which(db(), 2, "След Порчи").unwrap().id,
            "the-trail-of-corruption-act-2"
        );
        assert_eq!(
            which(db(), 1, "След Порчи").unwrap().id,
            "the-trail-of-corruption"
        );
        assert_eq!(
            which(db(), 5, "Призыв к оружию").unwrap().id,
            "a-call-to-arms-act-5"
        );
        assert!(which(db(), 2, "Другое окно").is_none());
    }
    #[test]
    fn jamanra_shows_the_shared_title_without_choosing_a_stage() {
        use qt_engine::{Engine, Status};
        use qt_viewmodel::{build_view, Settings, UiState};
        use std::sync::Arc;

        let q = which(db(), 2, "След Порчи").unwrap();
        let data = QuestData::parse(include_str!("../../../data/quests.json")).unwrap();
        let mut engine = Engine::new(Arc::new(data));
        engine
            .load_character(&serde_json::json!({"name":"Maelis","ownership":"own"}))
            .unwrap();
        engine.pin(Some("Maelis")).unwrap();
        engine.seed_area(Some("G2_9_1"));
        let observe = |e: &mut Engine, text: &str| {
            let frame = Reading {
                act: 2,
                active: vec![objective(q, text)],
                ..Default::default()
            };
            assert!(e.observe_journal(e.journal_target().unwrap(), &frame));
        };
        observe(&mut engine, "Пройдите Путём скорби");
        engine.feed_line(
            r#"2026/03/10 19:01:01 13000 abcd1234 [DEBUG Client 17] Generating level 30 area "G2_9_2" with seed 7"#,
            true,
        );
        observe(&mut engine, "Победите Яманру");
        let settings = Settings {
            language: Language::Russian,
            screen_reading: true,
            ..Default::default()
        };
        let view = build_view(&engine, &settings, &UiState::default());
        assert!(view.game_goals);
        let row = &view.next_up[0];
        assert_eq!(row.id, q.id);
        assert_eq!(row.current_step.as_deref(), Some("Победите Яманру"));
        assert!(row.current_tip.is_none());
        // The area confirms reaching step 32. The HUD alone cannot tell
        // steps 33, 34 and 39 apart or establish a victory.
        let state = engine.quest_state("Maelis", &q.id).unwrap();
        assert_eq!(state.status, Status::InProgress);
        assert_eq!(state.current_step.as_deref(), Some("step-32"));
        let journal = &engine.character("Maelis").unwrap().journal;
        assert_eq!(journal.steps[&q.id], "step-32");
        assert!(journal.active[0].step.is_none());
        assert!(!journal.completed.contains(&q.id));
        let saved = engine.character_json("Maelis").unwrap();
        assert_eq!(saved["journal"]["active"][0]["id"], q.id);
        assert!(saved["journal"]["active"][0].get("title_step").is_none());

        observe(&mut engine, "Победите Тор Гула Осквернителя");
        assert_eq!(
            engine.character("Maelis").unwrap().journal.steps[&q.id],
            "step-35"
        );
    }
    #[test]
    fn only_a_close_match_to_the_same_title_can_break_a_display_tie() {
        let q = which(db(), 2, "След Порчи").unwrap();
        for raw in ["Победите Яманру!", "Победите Яманрy", "Победите Ямапру"]
        {
            let goal = objective(q, raw);
            assert!(goal.step.is_none());
            assert!(matches!(
                goal.title_step.as_deref(),
                Some("step-33" | "step-34" | "step-39")
            ));
        }
        // Equal scores for two different titles cannot identify a label.
        let mut pair = Quest {
            id: "pair".into(),
            hud: None,
            supply_zones: Vec::new(),
            title: "pair".into(),
            act: 2,
            steps: vec![
                ("a".into(), words("Найдите рычаг"), String::new()),
                ("b".into(), words("Найдите рычаги"), String::new()),
            ],
        };
        let unclear = objective(&pair, "Найдите рычаги №12");
        assert!(unclear.step.is_none() && unclear.title_step.is_none());
        pair.steps[1].1 = pair.steps[0].1.clone();
        let prefix = objective(&pair, "Найдите рычаг в дальнем конце зала");
        assert!(prefix.step.is_none() && prefix.title_step.is_none());
        let unknown = objective(q, "Другое окно");
        assert!(unknown.step.is_none() && unknown.title_step.is_none());
    }
    #[test]
    fn act_two_hud_and_map_use_different_words_for_the_same_step() {
        let passage = which(db(), 2, "Плата за проезд").unwrap();
        let trail = which(db(), 2, "След Порчи").unwrap();
        for (q, text, step) in [
            (
                passage,
                "Найдите гиеновых рейдеров и уничтожьте их",
                "step-3",
            ),
            (
                passage,
                "е Найдите гиеновых рейдерoв и\nуничтожьте их",
                "step-3",
            ),
            (passage, "Победите гиеновых рейдеров", "step-3"),
            (passage, "Победите Бурголома", "step-4"),
            (trail, "Осмотрите Каменоломню Маудун", "step-7"),
            (trail, "е Ocмoтрите Каменоломню\nМаудун", "step-7"),
            (trail, "Осмотрите область", "step-7"),
            (
                trail,
                "Осмотрите Каменоломню Маудун в поисках Зверя.",
                "step-7",
            ),
            (trail, "Войдите в Шахту Маудун", "step-8"),
            (trail, "Обследуйте Шахту Маудун", "step-9"),
            (trail, "Победите Руджу", "step-10"),
        ] {
            assert_eq!(objective(q, text).step.as_deref(), Some(step), "{text}");
        }
        for text in [
            "Найдите гиеновых рейдеров",
            "гиеновых рейдеров",
            "Найдите гиеновых рейдеров и не уничтожьте их",
            "Найдите гиеновых рейдеров и уничтожьте их (1/2)",
        ] {
            assert_ne!(
                objective(passage, text).step.as_deref(),
                Some("step-3"),
                "{text}"
            );
        }
        for text in [
            "Осмотрите Каменоломню",
            "Не осмотрите Каменоломню Маудун",
            "Осмотрите Каменоломню Маудун (1/2)",
            "Осмотрите Шахту Маудун",
        ] {
            assert_ne!(
                objective(trail, text).step.as_deref(),
                Some("step-7"),
                "{text}"
            );
        }
    }

    #[test]
    fn scrolling_the_map_keeps_a_specific_supply_destination_until_new_evidence() {
        use qt_viewmodel::{build_view, Settings, UiState};
        let data = QuestData::parse(include_str!("../../../data/quests.json")).unwrap();
        let mut engine = qt_engine::Engine::new(data.into());
        engine
            .load_character(&serde_json::json!({"name":"Maelis","ownership":"own"}))
            .unwrap();
        engine.pin(Some("Maelis")).unwrap();
        engine.seed_area(Some("G1_14"));
        let target = engine.journal_target().unwrap();
        let q = which(db(), 1, "Призыв к оружию").unwrap();
        let destination = "Посетите область: Лагерь Клирфелл";
        for unrelated in [
            "Посетите область: Караван Ардура",
            "Вернитесь в Лагерь Клирфелл",
            "Посетите область: Лагерь Клирфелл (1/2)",
        ] {
            assert!(objective(q, unrelated).visit_area.is_none());
        }
        let prefs = Settings {
            screen_reading: true,
            language: Language::Russian,
            only_worth_it: false,
            ..Default::default()
        };
        let instruction = |e: &qt_engine::Engine| {
            build_view(e, &prefs, &UiState::default())
                .next_up
                .into_iter()
                .find(|row| row.id == q.id)
                .unwrap()
                .current_step
                .unwrap()
        };
        let hud = Reading {
            act: 1,
            active: vec![objective(q, destination)],
            ..Default::default()
        };
        assert!(engine.observe_journal(target, &hud));
        assert_eq!(instruction(&engine), destination);
        let mut map = Reading {
            act: 1,
            map: true,
            top: true,
            active: vec![objective(q, "Соберите припасы")],
            ..Default::default()
        };
        for (top, done) in [
            (true, "reaching-clearfell"),
            (false, "the-trail-of-corruption"),
        ] {
            map.top = top;
            map.completed = [done.into()].into();
            assert!(engine.observe_journal(target, &map));
            assert!(engine
                .character("Maelis")
                .unwrap()
                .journal
                .completed
                .contains(done));
            assert_eq!(instruction(&engine), destination);
        }
        map.active[0].count = Some([74, 75]);
        assert!(engine.observe_journal(target, &map));
        assert_ne!(instruction(&engine), destination);
        assert_eq!(
            engine.character("Maelis").unwrap().journal.active[0].count,
            Some([74, 75])
        );
        assert!(engine.observe_journal(target, &hud));
        map.active[0].count = None;
        map.map = false;
        assert!(engine.observe_journal(target, &map));
        assert_ne!(instruction(&engine), destination);
        assert!(engine.observe_journal(target, &hud));
        engine.suspend_journal();
        map.map = true;
        map.top = true;
        let fresh = engine.journal_target().unwrap();
        assert!(engine.observe_journal(fresh, &map));
        assert_ne!(instruction(&engine), destination);
        assert!(engine.observe_journal(fresh, &hud));
        engine.seed_area(Some("G1_town"));
        assert!(engine.observe_journal(engine.journal_target().unwrap(), &map));
        assert_ne!(instruction(&engine), destination);
    }

    #[test]
    fn destinations_and_counts() {
        let q = which(db(), 2, "Призыв к оружию").unwrap();
        let g=objective(q,"Соберите припасы и затем поговорите с Варриком для отправления к Укреплённым воротам (125/125)");
        assert_eq!(g.step.as_deref(), Some("step-13"));
        assert_eq!(g.count, Some([125, 125]));
        let supplies = objective(q, "Соберите припасы");
        assert!(supplies.step.is_none() && supplies.title_step.is_none());
        assert_eq!(counter("задание (49/125)"), Some([49, 125]));
        assert_eq!(counter("еще 200/100"), None);
        assert_eq!(
            objective(
                which(db(), 2, "Укрощение змей").unwrap(),
                "Соберите припасы"
            )
            .step
            .as_deref(),
            Some("step-3")
        );
    }
    #[test]
    fn sustained_absence_does_not_complete_goals() {
        let mut r = StableRows::default();
        let t = (1, 2);
        let empty = Reading {
            act: 2,
            ..Default::default()
        };
        for _ in 0..11 {
            assert!(r.observe(t, Some(empty.clone())).is_none());
        }
        assert!(r.observe(t, None).is_none());
        for _ in 0..11 {
            assert!(r.observe(t, Some(empty.clone())).is_none());
        }
        let ev = r.observe(t, Some(empty.clone())).unwrap();
        assert!(ev.completed.is_empty() && ev.active.is_empty() && !ev.map);
        assert!(r.observe(t, Some(empty)).is_none());
    }
    #[test]
    fn two_matching_reads_in_one_area() {
        let mut r = StableRows::default();
        let f = Reading {
            act: 2,
            active: vec![Goal {
                id: "abc".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(r.observe((1, 2), Some(f.clone())).is_none());
        assert!(r.observe((2, 2), Some(f.clone())).is_none());
        assert!(r.observe((2, 2), None).is_none());
        assert!(r.observe((2, 2), Some(f.clone())).is_none());
        assert!(r.observe((2, 2), Some(f.clone())).is_some());
        assert!(r.observe((2, 2), Some(f.clone())).is_none());
    }
}
