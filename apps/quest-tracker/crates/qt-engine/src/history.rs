//! Who the log before a tailer's start says is playing.
//!
//! No line marking logging in or character select has been observed in the
//! client's log (research doc, "Character detection"), so a tailer that
//! starts mid-log learns the character from no line it reads until the next
//! level-up. The shell reads the lines before
//! the start position (the same window it reads the area from) and asks
//! [`history_from_log`] whom they name, by the engine's own character rules
//! and nothing else:
//!
//! - A session starts at each session marker. A name seen in a join or leave
//!   line of a session is not the player's in that session, including for a
//!   level-up written earlier in the same session.
//! - Evidence is a level-up of a name not so excluded, or a `has received` /
//!   `has lost` line, which only ever names the player's own characters.
//! - The identity is the name of the newest evidence. Its class and level
//!   are those of that name's newest level-up the reading counted, if it has
//!   one; it is own when a reward line names it anywhere in the lines, else
//!   unconfirmed. The evidence may be in an earlier session than the newest
//!   one, and the reading says when it is.
//! - It also says whether the session holding the newest evidence left The
//!   Riverbank: that session has an area line and its newest one is not
//!   `G1_1`. A session with no area line in the lines read (the window began
//!   inside it) does not say, and counts as not having left.
//!
//! It also says whether the newest session (after the newest marker, or the
//! whole window when it holds none) is a fresh Riverbank session: its newest
//! area line is The Riverbank (`G1_1`) and it holds no evidence. Then
//! [`crate::Engine::seed_choice`] decides instead of the identity alone.
//!
//! Nothing here applies a line to an engine: the reading gives an identity,
//! never quest progress.

use std::collections::HashSet;

use qt_logline::{parse_line, Allowlist, EventKind};

use crate::engine::Ownership;

/// The area code of The Riverbank, where every new character starts.
pub const RIVERBANK: &str = "G1_1";

/// The character the lines name ([`history_from_log`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryIdentity {
    pub name: String,
    /// Empty when the lines hold no counted level-up of the name.
    pub class: String,
    /// 0 when the lines hold no counted level-up of the name.
    pub level: u32,
    /// Own when a reward line names it, else unconfirmed (a level-up alone).
    pub ownership: Ownership,
    /// The newest evidence is in an earlier session than the newest one.
    pub earlier_session: bool,
    /// The session holding the newest evidence has an area line, and its
    /// newest area line is not The Riverbank: the lines themselves show the
    /// character moved on from it. False when that session has no area line
    /// in the lines read (not established).
    pub session_left_riverbank: bool,
}

/// Why the lines name no character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoIdentity {
    /// No level-up and no reward line at all.
    NoEvidence,
    /// Level-ups only of names seen joining or leaving in their session.
    OnlyPartyMembers,
}

/// What [`history_from_log`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogHistory {
    pub identity: Result<HistoryIdentity, NoIdentity>,
    /// The newest session's newest area line is The Riverbank and the
    /// session holds no evidence: a character no line names yet stands
    /// there.
    pub fresh_riverbank: bool,
}

/// One line that names a character, in its session.
enum Named {
    LevelUp { name: String, class: String, level: u32 },
    Reward { name: String },
}

#[derive(Default)]
struct Session {
    named: Vec<Named>,
    /// Names seen joining or leaving in this session.
    party: HashSet<String>,
    newest_area: Option<String>,
}

/// Reads `lines` (oldest first) for who they say is playing, by the rules in
/// the module doc. Parsed with the same parser as every other line; the
/// lines it reads need no allowlist, so none is taken. A line cut at the
/// start of a read window is simply not recognised.
pub fn history_from_log<I>(lines: I) -> LogHistory
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let allow = Allowlist::default();
    // The lines before the first marker are a session too: the window may
    // begin inside one.
    let mut sessions = vec![Session::default()];
    for line in lines {
        let Some(ev) = parse_line(line.as_ref(), &allow) else {
            continue;
        };
        let cur = sessions.last_mut().expect("never empty");
        match ev.kind {
            EventKind::SessionStart => sessions.push(Session::default()),
            EventKind::AreaEntered { code, .. } => cur.newest_area = Some(code),
            EventKind::LevelUp { name, class, level } => {
                cur.named.push(Named::LevelUp { name, class, level })
            }
            EventKind::Received { name, .. } | EventKind::Lost { name, .. } => {
                cur.named.push(Named::Reward { name })
            }
            EventKind::Party { name, .. } => {
                cur.party.insert(name);
            }
            _ => {}
        }
    }

    let newest = sessions.len() - 1;
    let mut own: HashSet<&str> = HashSet::new();
    let mut levels: Vec<(&str, &str, u32)> = Vec::new();
    // The newest evidence: its name and its session.
    let mut last: Option<(&str, usize)> = None;
    let mut excluded_level_up = false;
    let mut newest_has_evidence = false;
    for (i, s) in sessions.iter().enumerate() {
        for n in &s.named {
            let name = match n {
                Named::LevelUp { name, class, level } => {
                    if s.party.contains(name) {
                        excluded_level_up = true;
                        continue;
                    }
                    levels.push((name, class, *level));
                    name
                }
                Named::Reward { name } => {
                    own.insert(name);
                    name
                }
            };
            last = Some((name, i));
            newest_has_evidence |= i == newest;
        }
    }

    let identity = match last {
        Some((name, session)) => {
            let (class, level) = levels
                .iter()
                .rev()
                .find(|(n, _, _)| *n == name)
                .map_or((String::new(), 0), |(_, c, l)| (c.to_string(), *l));
            Ok(HistoryIdentity {
                name: name.to_string(),
                class,
                level,
                ownership: if own.contains(name) {
                    Ownership::Own
                } else {
                    Ownership::Unconfirmed
                },
                earlier_session: session != newest,
                session_left_riverbank: sessions[session]
                    .newest_area
                    .as_deref()
                    .is_some_and(|code| code != RIVERBANK),
            })
        }
        None if excluded_level_up => Err(NoIdentity::OnlyPartyMembers),
        None => Err(NoIdentity::NoEvidence),
    };
    let fresh_riverbank =
        sessions[newest].newest_area.as_deref() == Some(RIVERBANK) && !newest_has_evidence;
    LogHistory {
        identity,
        fresh_riverbank,
    }
}
