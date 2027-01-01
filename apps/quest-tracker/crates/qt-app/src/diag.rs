//! What the diagnostic log (`overlay.log`) may say, as functions of typed
//! values, so no caller ever writes a log line's text.
//!
//! The log is for a bug report: start and stop, the log path and mode, the
//! window handle, session starts, areas, character decisions, transitions,
//! row changes, the shortcut and errors. It never holds chat, an NPC line's text,
//! or another player's name: an event is described by its kind and the
//! fields that name a place or a quest, never by its line; party lines are
//! not described at all; and no character is ever named: the player's own
//! is "character #<token>", a token that stands for one name for the run
//! and that cannot be turned back into it, and one only taken to be own by
//! a level-up is "an unconfirmed character".

use std::hash::{BuildHasher, RandomState};
use std::sync::OnceLock;

use qt_engine::{
    CharacterNote, Engine, HistoryIdentity, LogArea, NoIdentity, Ownership, SeedChoice, SeedRule,
    Transition,
};
use qt_logline::{Event, EventKind};
use qt_tailer::Reason;
use qt_viewmodel::RowChange;

use crate::discover::{Candidates, Discovery, Found, Why};
use crate::seed::MAX_SEED_BYTES;

/// How a character appears in the log: a token when it is own, else a
/// placeholder (a level-up alone does not prove the name is the player's).
/// Never its name: a log shared in a bug report must not name the player.
pub fn character(engine: &Engine, name: Option<&str>) -> String {
    match name {
        None => "none".to_string(),
        Some(n) => match engine.character(n).map(|c| c.ownership) {
            Some(Ownership::Own) => format!("character #{}", token(n)),
            _ => "an unconfirmed character".to_string(),
        },
    }
}

/// Six hex digits for `name`, the same for the whole run so its lines can
/// be followed, and keyed at random per run so no one can check a guessed
/// name against a shared log (a plain hash would let them).
pub fn token(name: &str) -> String {
    static KEY: OnceLock<RandomState> = OnceLock::new();
    let h = KEY.get_or_init(RandomState::new).hash_one(name);
    format!("{:06x}", h & 0xff_ffff)
}

/// A live event worth a line, or `None`. Only the session marker, area
/// changes and the client version are described; NPC and system lines,
/// rewards, level-ups, deaths and party lines are not (their effect shows as
/// a transition or a character decision instead).
pub fn event(ev: &Event) -> Option<String> {
    match &ev.kind {
        EventKind::SessionStart | EventKind::LoginServer => Some("session start".to_string()),
        EventKind::ClientVersion { tag } => Some(format!("client version {tag}")),
        EventKind::AreaEntered { code, level, .. } => {
            Some(format!("area {code} (level {level})"))
        }
        EventKind::AreaName { name } => Some(format!("area name {name}")),
        _ => None,
    }
}

/// The current character changed.
pub fn decision(engine: &Engine, from: Option<&str>, to: Option<&str>) -> String {
    format!(
        "character: {} -> {}",
        character(engine, from),
        character(engine, to)
    )
}

pub fn transition(t: &Transition) -> String {
    let step = match (&t.step_from, &t.step_to) {
        (a, b) if a == b => String::new(),
        (a, b) => format!(
            ", step {} -> {}",
            a.as_deref().unwrap_or("none"),
            b.as_deref().unwrap_or("none")
        ),
    };
    format!(
        "quest {}: {} -> {}{step} ({})",
        t.quest_id,
        t.from.as_str(),
        t.to.as_str(),
        if t.live { "live" } else { "catch-up" }
    )
}

/// A live row change sent as `qt:row-change`: its id, kind and quest, never
/// its step titles or text.
pub fn row_change(c: &RowChange) -> String {
    format!("row change {} {} ({})", c.id, c.kind.as_str(), c.quest_id)
}

/// A level-1 entry to The Riverbank started a new, still unnamed character.
pub const NEW_CHARACTER: &str = "character: a new character (The Riverbank)";

/// A level-1 entry to the instance of The Riverbank a parked new character
/// was in resumed it.
pub const NEW_CHARACTER_RESUMED: &str = "character: the new character resumed (The Riverbank)";

/// The new character's start released a pin; the character its level-up
/// names is pinned in its place.
pub fn pin_released(engine: &Engine, pinned: &str) -> String {
    format!(
        "character: pin on {} released for the new character",
        character(engine, Some(pinned))
    )
}

/// What happened to the new character from The Riverbank, one line each,
/// for catch-up lines as well as live ones, so a pin given up or kept
/// during catch-up is explained.
pub fn character_note(engine: &Engine, note: &CharacterNote) -> Vec<String> {
    let opened = |line: &str, released_pin: &Option<String>| {
        let mut lines = vec![line.to_string()];
        if let Some(pin) = released_pin {
            lines.push(pin_released(engine, pin));
        }
        lines
    };
    match note {
        CharacterNote::Started { released_pin } => opened(NEW_CHARACTER, released_pin),
        CharacterNote::Resumed { released_pin } => opened(NEW_CHARACTER_RESUMED, released_pin),
        CharacterNote::Replaced { events } => vec![format!(
            "character: a parked new character replaced by another instance of The Riverbank, {events} events dropped"
        )],
        CharacterNote::Parked { restored_pin } => vec![match restored_pin {
            Some(pin) => format!(
                "character: the new character parked at a session start, pin on {} restored",
                character(engine, Some(pin))
            ),
            None => "character: the new character parked at a session start".to_string(),
        }],
        CharacterNote::Relogged { name } => vec![format!(
            "character: {} relogged in The Riverbank, kept",
            character(engine, Some(name))
        )],
        CharacterNote::Named { name } => vec![format!(
            "character: the new character named {} by a level-up",
            character(engine, Some(name))
        )],
        CharacterNote::Pinned { name } => vec![format!(
            "character: the new character's progress given to {}, pinned",
            character(engine, Some(name))
        )],
    }
}

/// The summary of a batch of catch-up lines: how many, the character they
/// left current and the area they left (the one the engine now holds,
/// which the catch-up may have changed without a live area line).
pub fn catch_up(engine: &Engine, lines: usize) -> String {
    let current = engine.current();
    let who = if current.is_none() && engine.new_character_open() {
        "a new character (The Riverbank)".to_string()
    } else {
        character(engine, current)
    };
    format!(
        "catch-up: {lines} lines read, character {who}, area {}",
        engine.current_area().unwrap_or("unknown")
    )
}

/// The area seeded from the log before a tailer's start position: its code,
/// or `none` with why. Never a line of the log.
pub fn seeded_area(found: &LogArea, offset: u64) -> String {
    match found {
        LogArea::Area(code) => format!("area from log: {code}"),
        LogArea::NoAreaLine => format!(
            "area from log: none (no area line in the {} bytes before offset {offset})",
            offset.min(MAX_SEED_BYTES)
        ),
        LogArea::MarkerAfter => {
            "area from log: none (a session marker follows the last area line)".to_string()
        }
    }
}

/// The character seeded from the log before a tailer's start, or why none
/// was, with the rule that decided (`rule <token>`): by its token or as "an
/// unconfirmed character", never by name. Written after the seed, so the
/// engine knows the character's ownership.
pub fn seeded_character(engine: &Engine, choice: &SeedChoice) -> String {
    let who = |seed: &HistoryIdentity| {
        let level = if seed.level > 0 {
            format!("level {}, ", seed.level)
        } else {
            String::new()
        };
        (character(engine, Some(&seed.name)), level)
    };
    let session = |seed: &HistoryIdentity| {
        if seed.earlier_session {
            "from an earlier session than the newest"
        } else {
            "from the newest session"
        }
    };
    let detail = match (&choice.seed, choice.rule) {
        (Some(seed), SeedRule::History) => {
            let (c, level) = who(seed);
            return format!("character from log: {c} ({level}{}; rule history)", session(seed));
        }
        (Some(seed), SeedRule::RiverbankHistory) => {
            let (c, level) = who(seed);
            return format!(
                "character from log: {c} ({level}{}, no progress past The Riverbank; rule riverbank-history)",
                session(seed)
            );
        }
        (Some(seed), SeedRule::RiverbankStage) => {
            let (c, level) = who(seed);
            return format!(
                "character from log: {c} ({level}the one stored character at The Riverbank's stage; rule riverbank-stage)"
            );
        }
        (_, SeedRule::NoEvidence(NoIdentity::NoEvidence)) => {
            "no level-up or reward line in the lines read back; rule no-evidence".to_string()
        }
        (_, SeedRule::NoEvidence(NoIdentity::OnlyPartyMembers)) => {
            "only level-ups of names seen joining or leaving; rule no-evidence".to_string()
        }
        (_, SeedRule::RiverbankPinned) => format!(
            "a fresh character's session in The Riverbank, {} stays pinned; rule riverbank-pinned",
            character(engine, engine.pinned())
        ),
        (_, SeedRule::RiverbankNone { stage_characters }) => format!(
            "a fresh character's session in The Riverbank, {stage_characters} stored characters at its stage, none until a level-up names one; rule riverbank-none"
        ),
        (None, rule) => format!("nothing to seed; rule {rule:?}"),
    };
    format!("character from log: none ({detail})")
}

/// What log discovery chose and why, what else it found, the candidates
/// with no log (a library without the game among them) and what reading
/// Steam's registry values and library lists found: one line, starting
/// `log: discovery`. A log that exists but could not be read is named with
/// `(unreadable: <error>)`, chosen or not. Paths only, never a line of a log.
pub fn discovery(candidates: &Candidates, d: &Discovery) -> String {
    let stamp = |f: &Found| match (&f.error, f.last) {
        (Some(e), _) => format!("{} (unreadable: {e})", f.path.display()),
        (None, Some(t)) => format!("{} (last line {t})", f.path.display()),
        (None, None) => format!("{} (no readable timestamp)", f.path.display()),
    };
    // The chosen log, when it could not be read, says so beside its name.
    let chosen_error = d
        .chosen
        .as_ref()
        .and_then(|c| d.found.iter().find(|f| &f.path == c))
        .and_then(|f| f.error.as_ref())
        .map(|e| format!(" (unreadable: {e})"))
        .unwrap_or_default();
    let newest = d
        .chosen
        .as_ref()
        .and_then(|c| d.found.iter().find(|f| &f.path == c))
        .and_then(|f| f.last)
        .map(|t| t.to_string())
        .unwrap_or_default();
    let mut line = match (&d.chosen, d.why) {
        (Some(c), why) => {
            let why = match why {
                Why::OnlyOne => "the only log found".to_string(),
                Why::Newest => format!("its last line is the newest, {newest}"),
                Why::Tie => format!("a tie on the newest last line, {newest}: the first in candidate order"),
                Why::NoTimestamp => {
                    "no log found has a readable timestamp: the first in candidate order".to_string()
                }
                Why::NoneFound => "chosen".to_string(),
            };
            format!("log: discovery chose {}{chosen_error} ({why})", c.display())
        }
        (None, _) => "log: discovery found no log".to_string(),
    };
    let others: Vec<String> = d
        .found
        .iter()
        .filter(|f| d.chosen.as_ref() != Some(&f.path))
        .map(stamp)
        .collect();
    if !others.is_empty() {
        line.push_str(&format!("; also found {}", others.join(", ")));
    }
    if !d.missing.is_empty() {
        let missing: Vec<String> = d.missing.iter().map(|p| p.display().to_string()).collect();
        line.push_str(&format!("; no log at {}", missing.join(", ")));
    }
    for note in &candidates.steam {
        line.push_str("; ");
        line.push_str(note);
    }
    line
}

/// A signal refused because the area was unknown.
pub fn refused(quest_id: &str) -> String {
    format!("area unknown: refused {quest_id}")
}

/// Why reading starts where it does, in words.
pub fn reason(r: Reason) -> &'static str {
    match r {
        Reason::AtEnd => "no saved position: starting at the end of the log",
        Reason::FromStart => "--from-start: reading the whole log as catch-up",
        Reason::Resumed => "resuming from the saved position",
        Reason::SavedMismatch => "the saved position no longer matches: reading the whole log",
        Reason::Appeared => "the log appeared: reading it from the start",
        Reason::Truncated => "the log was truncated: reading it from the start",
        Reason::Replaced => "the log was rewritten: reading it from the start",
        Reason::Rotated => "the log was rotated: reading the new file from the start",
    }
}
