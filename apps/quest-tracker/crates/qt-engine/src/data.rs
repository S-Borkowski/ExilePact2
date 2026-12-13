//! The quest data file (`data/quests.json`): its typed form and the validator
//! that checks a file against the contract before the engine ever sees it.
//!
//! Validation walks the JSON value by hand rather than leaning on serde's
//! errors, so every failure names the quest (by id, or by index when the id
//! itself is the problem) and the field path inside it, e.g.
//! `quest "beira": field "steps[0].signals[1].speaker": "Nobody" is not in npcs`.
//! Only a value that passed is turned into the typed structs.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::sync::OnceLock;

use qt_logline::{Allowlist, PointPool};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The `schema` number this crate reads and writes.
pub const SCHEMA: u64 = 1;

/// A quest's status for one character (Context "Quest state rules").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Locked,
    Available,
    InProgress,
    Done,
    Skipped,
    Unknown,
}

impl Status {
    pub const NAMES: [&'static str; 6] = [
        "locked",
        "available",
        "in_progress",
        "done",
        "skipped",
        "unknown",
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Locked => "locked",
            Status::Available => "available",
            Status::InProgress => "in_progress",
            Status::Done => "done",
            Status::Skipped => "skipped",
            Status::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Whether a quest is worth doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Worth {
    Yes,
    Optional,
    No,
}

impl Worth {
    pub const NAMES: [&'static str; 3] = ["yes", "optional", "no"];
}

/// How much of a quest the log can follow on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Detection {
    Auto,
    Partial,
    Manual,
}

impl Detection {
    pub const NAMES: [&'static str; 3] = ["auto", "partial", "manual"];

    /// The manual-tick marker shows for `partial` and `manual`.
    pub fn needs_tick(self) -> bool {
        self != Detection::Auto
    }
}

/// How a fact in the data file is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Evidence {
    #[serde(rename = "measured")]
    Measured,
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "not-established")]
    NotEstablished,
}

impl Evidence {
    pub const NAMES: [&'static str; 3] = ["measured", "static", "not-established"];
}

/// What a reward gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RewardCategory {
    PassivePoints,
    WeaponSetPoints,
    Spirit,
    Resistance,
    Life,
    Mana,
    Attribute,
    Charm,
    Flask,
    Defences,
    OtherStat,
    SkillGem,
    SupportGem,
    Ascendancy,
    Item,
    Unlock,
    Story,
}

impl RewardCategory {
    pub const NAMES: [&'static str; 17] = [
        "passive_points",
        "weapon_set_points",
        "spirit",
        "resistance",
        "life",
        "mana",
        "attribute",
        "charm",
        "flask",
        "defences",
        "other_stat",
        "skill_gem",
        "support_gem",
        "ascendancy",
        "item",
        "unlock",
        "story",
    ];

    /// The categories that are a permanent character stat (worth `yes`).
    pub fn is_permanent_stat(self) -> bool {
        use RewardCategory::*;
        matches!(
            self,
            PassivePoints
                | WeaponSetPoints
                | Spirit
                | Resistance
                | Life
                | Mana
                | Attribute
                | Charm
                | Flask
                | Defences
                | OtherStat
        )
    }
}

/// A resistance reward's element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Fire,
    Cold,
    Lightning,
    Chaos,
    All,
}

impl Element {
    pub const NAMES: [&'static str; 5] = ["fire", "cold", "lightning", "chaos", "all"];
}

/// Sorts the stat text of a `has received` line into a reward category, for
/// `reward` signals that name a category instead of an exact text. The order
/// matters: `Life Recovery from Flasks` is a flask reward, not a life one.
pub fn classify_stat(stat: &str) -> RewardCategory {
    let has = |needle: &str| stat.contains(needle);
    if has("Weapon Set Passive Skill Point") {
        RewardCategory::WeaponSetPoints
    } else if has("Passive Skill Point") {
        RewardCategory::PassivePoints
    } else if has("Flask") {
        RewardCategory::Flask
    } else if has("Charm") {
        RewardCategory::Charm
    } else if has("Spirit") {
        RewardCategory::Spirit
    } else if has("Resistance") {
        RewardCategory::Resistance
    } else if has("maximum Life") {
        RewardCategory::Life
    } else if has("maximum Mana") {
        RewardCategory::Mana
    } else if has("Strength") || has("Dexterity") || has("Intelligence") || has("Attributes") {
        RewardCategory::Attribute
    } else if has("Defences") || has("Armour") || has("Evasion") || has("Energy Shield") {
        RewardCategory::Defences
    } else {
        RewardCategory::OtherStat
    }
}

/// One condition the log (or the engine's own state) can satisfy. A list of
/// signals fires when any one of them fires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Signal {
    /// Entering an area, by its code (`Generating level ... area "<code>"`)
    /// or by its display name (`[SCENE] Set Source [<name>]`).
    Area {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// An allowlisted speaker's line, optionally an exact line and in an area.
    Npc {
        speaker: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        area: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<String>,
    },
    /// An allowlisted speakerless line, optionally in an area.
    System {
        line: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        area: Option<String>,
    },
    /// A `has received` line of the character, by exact stat text or category.
    Reward {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        category: Option<RewardCategory>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        area: Option<String>,
    },
    /// A `You have received <n> ... Passive Skill Points.` line.
    Points {
        #[serde(rename = "type")]
        pool: PointPool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        area: Option<String>,
    },
    /// The character's level is at least `min` (evaluated against its state).
    Level { min: u32 },
    /// A level-up line to exactly `level`, logged while the current area is
    /// `area`, of the character the engine takes the level-up as (the new
    /// character it names, an own, active or pinned character's own, or an
    /// unknown name made active as unconfirmed; never a party member's).
    /// Event-based, unlike `level`: kept as evidence when the line happens,
    /// never read from the character's state, so a character already past
    /// `level` never fires it.
    LevelUp { level: u32, area: String },
    /// Another quest has this status (evaluated at computation time).
    Quest { id: String, status: Status },
    /// What the opt-in screen reader saw in one area: a boss's bar going or
    /// its kill remark (`boss`), the QUEST COMPLETE banner in an NPC's
    /// dialogue window (`npc`), or the character's remark at a quest moment
    /// (`key`, the poe2db key of its `remarks` rows). It sits on a step,
    /// or, a `bar_gone` or a `quest_complete` only, in a quest's `done`
    /// list, where the bar's going or the banner finishes the quest; never
    /// in `unlock`, `start` or `window_closes`. It fires only on a screen event
    /// ([`crate::Engine::apply_screen`]), never on a log line, and is kept
    /// as evidence like a log signal.
    Screen {
        what: ScreenWhat,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boss: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        npc: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        area: String,
    },
}

impl Signal {
    /// `level` and `quest` signals are read from the character's state when a
    /// status is computed; every other kind fires on a log event (or, for
    /// `screen`, a screen event) and is kept as evidence.
    pub fn is_state_based(&self) -> bool {
        matches!(self, Signal::Level { .. } | Signal::Quest { .. })
    }

    /// A `screen` signal's kind and the name it reads (its `boss`, its `npc`
    /// for `quest_complete`, or its `key` for `remark`); `None` for every
    /// other kind.
    pub fn screen(&self) -> Option<(ScreenWhat, &str)> {
        match self {
            Signal::Screen {
                what,
                boss,
                npc,
                key,
                ..
            } => {
                let name = match what {
                    ScreenWhat::QuestComplete => npc.as_deref(),
                    ScreenWhat::BarGone | ScreenWhat::KillRemark => boss.as_deref(),
                    ScreenWhat::Remark => key.as_deref(),
                };
                Some((*what, name.unwrap_or_default()))
            }
            _ => None,
        }
    }
}

/// What a `screen` signal reads (Context "Design: quest data and the
/// engine").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenWhat {
    /// The boss's name left the boss bar's band (it names a `boss`).
    BarGone,
    /// The character's kill remark for the boss, by its text in `remarks`
    /// (it names a `boss`).
    KillRemark,
    /// The QUEST COMPLETE banner in the NPC's dialogue window (it names an
    /// `npc`).
    QuestComplete,
    /// The character's remark at a quest moment, by the texts of every
    /// class's `remarks` rows of its key (it names a `key`).
    Remark,
}

impl ScreenWhat {
    pub const NAMES: [&'static str; 4] = ["bar_gone", "kill_remark", "quest_complete", "remark"];

    pub fn as_str(self) -> &'static str {
        match self {
            ScreenWhat::BarGone => "bar_gone",
            ScreenWhat::KillRemark => "kill_remark",
            ScreenWhat::QuestComplete => "quest_complete",
            ScreenWhat::Remark => "remark",
        }
    }
}

impl fmt::Display for ScreenWhat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One remark text of a class: what a `kill_remark` screen signal for
/// `boss`, or a `remark` screen signal for `key`, matches the character's
/// line against. `key` is the name of the moment (e.g. the remark after a
/// boss's kill), the same on poe2db's class pages and in the game's own
/// tables; `text` is the short spoken line, stored verbatim. Only the rows
/// of a `kill_remark` boss name a `boss`; absent in the file means none.
///
/// A row says where its text came from in exactly one of two fields:
/// `source_url`, the poe2db class page it was read from, or `source`, the
/// game table and client version it was read from (the classes whose
/// poe2db page carries no campaign remarks). `fetched` is the date of
/// either read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remark {
    pub class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<String>,
    pub key: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub fetched: String,
}

/// One playable class and the ascendancies a character of it can take, as
/// the game writes them in a level-up line (`<name> (<class>) is now level
/// <n>` names the class until the character ascends and the ascendancy
/// after). Only [`QuestData::base_class`] reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub name: String,
    pub ascendancies: Vec<String>,
    pub source_url: String,
    pub fetched: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub name: String,
    pub act: u32,
    pub evidence: Evidence,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reward {
    pub category: RewardCategory,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<Element>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub title: String,
    pub text: String,
    pub signals: Vec<Signal>,
    /// The owner's short "how to find it" text, shown under the step: one
    /// line of at most [`TIP_MAX_CHARS`] characters, curated by hand (the
    /// poe2db extract never writes it). Absent in the file means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}

/// The longest a step's `tip` may be, in characters.
pub const TIP_MAX_CHARS: usize = 120;

/// The step id a screen outcome or demand carries when the signal is in the
/// quest's `done` list, not on a step. No step may use it.
pub const DONE_STEP_ID: &str = "done";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    pub id: String,
    pub name: String,
    pub act: u32,
    pub poe2db_type: String,
    pub giver: Option<String>,
    pub zones: Vec<String>,
    pub rewards: Vec<Reward>,
    pub worth: Worth,
    pub worth_reason: String,
    pub steps: Vec<Step>,
    pub unlock: Vec<Signal>,
    /// Signals that make the quest in progress before any step fires (a
    /// talk the log does not record, read from a later event); absent in
    /// the file means empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start: Vec<Signal>,
    pub done: Vec<Signal>,
    pub window_closes: Vec<Signal>,
    pub detection: Detection,
    pub evidence: Evidence,
    pub source_url: String,
    pub fetched: String,
    #[serde(default)]
    pub notes: String,
    /// The quest's `done` signals are a later event, not its own completion,
    /// so a done status is an inference (absent in the file means false).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub done_inferred: bool,
}

/// The whole quest data file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestData {
    pub schema: u64,
    pub game_version: String,
    pub poe2db_fetched: String,
    pub source: String,
    pub source_note: String,
    pub npcs: Vec<String>,
    pub system_lines: Vec<String>,
    /// The playable classes and their ascendancies; absent in the file
    /// means empty, and then no name resolves ([`QuestData::base_class`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Class>,
    pub areas: BTreeMap<String, Area>,
    pub quests: Vec<Quest>,
    /// The classes' remark texts the `kill_remark` and `remark` screen
    /// signals match; absent in the file means empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remarks: Vec<Remark>,
}

/// Why a data file was refused: which quest (when the problem is inside one),
/// which field, and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataError {
    /// The quest's id, or `#<index>` when it has no usable id.
    pub quest: Option<String>,
    /// The field path, e.g. `steps[0].signals[1].speaker`.
    pub field: String,
    pub message: String,
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.quest {
            Some(q) => write!(f, "quest {q:?}: field {:?}: {}", self.field, self.message),
            None => write!(f, "field {:?}: {}", self.field, self.message),
        }
    }
}

impl std::error::Error for DataError {}

impl QuestData {
    /// Parses and validates a data file's text.
    pub fn parse(text: &str) -> Result<QuestData, DataError> {
        let value: Value = serde_json::from_str(text).map_err(|e| DataError {
            quest: None,
            field: String::new(),
            message: format!("not valid JSON: {e}"),
        })?;
        QuestData::from_value(&value)
    }

    /// Reads, parses and validates a data file.
    pub fn load(path: &Path) -> Result<QuestData, DataError> {
        let text = std::fs::read_to_string(path).map_err(|e| DataError {
            quest: None,
            field: String::new(),
            message: format!("cannot read {}: {e}", path.display()),
        })?;
        QuestData::parse(&text)
    }

    /// Validates an already parsed value against the contract.
    pub fn from_value(value: &Value) -> Result<QuestData, DataError> {
        validate(value)?;
        serde_json::from_value(value.clone()).map_err(|e| DataError {
            quest: None,
            field: String::new(),
            message: format!("passed validation but did not deserialise: {e}"),
        })
    }

    /// The parser's allowlist: the data's `npcs` and `system_lines`.
    pub fn allowlist(&self) -> Allowlist {
        Allowlist::new(self.npcs.iter().cloned(), self.system_lines.iter().cloned())
    }

    pub fn quest(&self, id: &str) -> Option<&Quest> {
        self.quests.iter().find(|q| q.id == id)
    }

    /// The base class of a class field as a level-up line gives it: a class
    /// is its own base, an ascendancy's base is its class, and any other
    /// name (an unknown one, the empty string, any name while the file has
    /// no `classes` table) has none. Matched exactly, as the game writes it.
    pub fn base_class(&self, name: &str) -> Option<&str> {
        self.classes
            .iter()
            .find(|c| c.name == name || c.ascendancies.iter().any(|a| a == name))
            .map(|c| c.name.as_str())
    }

    /// The kill-remark texts of every class for `boss`, in file order.
    pub fn remark_texts(&self, boss: &str) -> Vec<&str> {
        self.remarks
            .iter()
            .filter(|r| r.boss.as_deref() == Some(boss))
            .map(|r| r.text.as_str())
            .collect()
    }

    /// The remark texts of every class for `key`, in file order: what a
    /// `remark` screen signal for `key` matches.
    pub fn key_texts(&self, key: &str) -> Vec<&str> {
        self.remarks
            .iter()
            .filter(|r| r.key == key)
            .map(|r| r.text.as_str())
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

/// Where a signal list sits in a quest, for the one rule that depends on it:
/// a `screen` signal sits on a step, or, a `bar_gone` or a
/// `quest_complete` only, in `done`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Step,
    Done,
    /// `unlock`, `start` or `window_closes`.
    Other,
}

struct Checker<'a> {
    quest: Option<String>,
    npcs: HashSet<&'a str>,
    system_lines: HashSet<&'a str>,
    areas: HashSet<&'a str>,
    quest_ids: HashSet<&'a str>,
    /// The bosses the `remarks` table has a text for.
    remark_bosses: HashSet<&'a str>,
    /// The keys the `remarks` table has a row of.
    remark_keys: HashSet<&'a str>,
}

impl Checker<'_> {
    fn err(&self, field: &str, message: impl Into<String>) -> DataError {
        DataError {
            quest: self.quest.clone(),
            field: field.to_string(),
            message: message.into(),
        }
    }

    fn object<'v>(&self, v: &'v Value, field: &str) -> Result<&'v Map<String, Value>, DataError> {
        v.as_object()
            .ok_or_else(|| self.err(field, format!("must be an object, found {}", kind_of(v))))
    }

    fn array<'v>(&self, v: &'v Value, field: &str) -> Result<&'v Vec<Value>, DataError> {
        v.as_array()
            .ok_or_else(|| self.err(field, format!("must be a list, found {}", kind_of(v))))
    }

    fn string<'v>(&self, v: &'v Value, field: &str) -> Result<&'v str, DataError> {
        v.as_str()
            .ok_or_else(|| self.err(field, format!("must be a string, found {}", kind_of(v))))
    }

    fn nonempty<'v>(&self, v: &'v Value, field: &str) -> Result<&'v str, DataError> {
        let s = self.string(v, field)?;
        if s.trim().is_empty() {
            return Err(self.err(field, "must not be empty"));
        }
        Ok(s)
    }

    /// A step's `tip`: non-empty after trimming, one line, at most
    /// [`TIP_MAX_CHARS`] characters.
    fn tip(&self, v: &Value, field: &str) -> Result<(), DataError> {
        let s = self.nonempty(v, field)?;
        if s.contains(['\n', '\r']) {
            return Err(self.err(field, "must be one line"));
        }
        let n = s.chars().count();
        if n > TIP_MAX_CHARS {
            return Err(self.err(
                field,
                format!("is {n} characters long, at most {TIP_MAX_CHARS} allowed"),
            ));
        }
        Ok(())
    }

    fn positive(&self, v: &Value, field: &str) -> Result<u64, DataError> {
        match v.as_u64() {
            Some(n) if n >= 1 && n <= u32::MAX as u64 => Ok(n),
            _ => Err(self.err(
                field,
                format!("must be a whole number of 1 or more, found {v}"),
            )),
        }
    }

    fn one_of(&self, v: &Value, field: &str, allowed: &[&str]) -> Result<(), DataError> {
        let s = self.string(v, field)?;
        if allowed.contains(&s) {
            Ok(())
        } else {
            Err(self.err(field, format!("{s:?} is not one of {}", allowed.join(", "))))
        }
    }

    fn date(&self, v: &Value, field: &str) -> Result<(), DataError> {
        let s = self.string(v, field)?;
        if is_date(s) {
            Ok(())
        } else {
            Err(self.err(field, format!("{s:?} is not a YYYY-MM-DD date")))
        }
    }

    fn strings(&self, v: &Value, field: &str) -> Result<(), DataError> {
        for (i, item) in self.array(v, field)?.iter().enumerate() {
            self.nonempty(item, &format!("{field}[{i}]"))?;
        }
        Ok(())
    }

    /// Fails on a missing required key or any key outside the two lists.
    fn keys(
        &self,
        map: &Map<String, Value>,
        prefix: &str,
        required: &[&str],
        optional: &[&str],
    ) -> Result<(), DataError> {
        for key in required {
            if !map.contains_key(*key) {
                return Err(self.err(&join(prefix, key), "is missing"));
            }
        }
        for key in map.keys() {
            if !required.contains(&key.as_str()) && !optional.contains(&key.as_str()) {
                return Err(self.err(&join(prefix, key), "is not a field of the contract"));
            }
        }
        Ok(())
    }

    fn area_code(&self, v: &Value, field: &str) -> Result<(), DataError> {
        let code = self.nonempty(v, field)?;
        if self.areas.contains(code) {
            Ok(())
        } else {
            Err(self.err(field, format!("area code {code:?} is not in areas")))
        }
    }

    /// A signal list; `place` is where it sits, which decides whether a
    /// `screen` signal may be in it: any on a step, a `bar_gone` or a
    /// `quest_complete` in `done` (the bar's going or the banner finishes
    /// the quest), none anywhere else.
    fn signals(&self, v: &Value, field: &str, place: Place) -> Result<(), DataError> {
        for (i, s) in self.array(v, field)?.iter().enumerate() {
            self.signal(s, &format!("{field}[{i}]"), place)?;
        }
        Ok(())
    }

    fn signal(&self, v: &Value, path: &str, place: Place) -> Result<(), DataError> {
        let m = self.object(v, path)?;
        let kind_field = join(path, "kind");
        let kind = match m.get("kind") {
            Some(k) => self.string(k, &kind_field)?,
            None => return Err(self.err(&kind_field, "is missing")),
        };
        let (required, optional): (&[&str], &[&str]) = match kind {
            "area" => (&["kind"], &["code", "name"]),
            "npc" => (&["kind", "speaker"], &["area", "line"]),
            "system" => (&["kind", "line"], &["area"]),
            "reward" => (&["kind"], &["text", "category", "area"]),
            "points" => (&["kind", "type"], &["area"]),
            "level" => (&["kind", "min"], &[]),
            "level_up" => (&["kind", "level", "area"], &[]),
            "quest" => (&["kind", "id", "status"], &[]),
            "screen" => (&["kind", "what", "area"], &["boss", "npc", "key"]),
            other => {
                return Err(self.err(
                    &kind_field,
                    format!(
                        "unknown signal kind {other:?} (one of area, npc, system, reward, points, level, level_up, quest, screen)"
                    ),
                ))
            }
        };
        if kind == "screen" {
            let finishing = matches!(
                m.get("what").and_then(Value::as_str),
                Some("bar_gone" | "quest_complete")
            );
            let allowed = match place {
                Place::Step => true,
                Place::Done => finishing,
                Place::Other => false,
            };
            if !allowed {
                return Err(self.err(
                    &kind_field,
                    "a screen signal sits on a step, or as a bar_gone or quest_complete in done, and nowhere else",
                ));
            }
        }
        self.keys(m, path, required, optional)?;
        if let Some(a) = m.get("area") {
            self.area_code(a, &join(path, "area"))?;
        }
        match kind {
            "area" => match (m.get("code"), m.get("name")) {
                (Some(c), None) => self.area_code(c, &join(path, "code"))?,
                (None, Some(n)) => {
                    self.nonempty(n, &join(path, "name"))?;
                }
                _ => return Err(self.err(path, "an area signal needs exactly one of code or name")),
            },
            "npc" => {
                let f = join(path, "speaker");
                let speaker = self.nonempty(&m["speaker"], &f)?;
                if !self.npcs.contains(speaker) {
                    return Err(self.err(&f, format!("{speaker:?} is not in npcs")));
                }
                if let Some(l) = m.get("line") {
                    self.nonempty(l, &join(path, "line"))?;
                }
            }
            "system" => {
                let f = join(path, "line");
                let line = self.nonempty(&m["line"], &f)?;
                if !self.system_lines.contains(line) {
                    return Err(self.err(&f, format!("{line:?} is not in system_lines")));
                }
            }
            "reward" => match (m.get("text"), m.get("category")) {
                (Some(t), None) => {
                    self.nonempty(t, &join(path, "text"))?;
                }
                (None, Some(c)) => {
                    self.one_of(c, &join(path, "category"), &RewardCategory::NAMES)?
                }
                _ => {
                    return Err(self.err(
                        path,
                        "a reward signal needs exactly one of text or category",
                    ))
                }
            },
            "points" => self.one_of(&m["type"], &join(path, "type"), &["passive", "weapon_set"])?,
            "level" => {
                self.positive(&m["min"], &join(path, "min"))?;
            }
            "level_up" => {
                // No level-up reaches level 1; the area was checked above.
                let f = join(path, "level");
                if self.positive(&m["level"], &f)? < 2 {
                    return Err(self.err(
                        &f,
                        format!("must be 2 or more (no level-up reaches level 1), found {}", m["level"]),
                    ));
                }
            }
            "quest" => {
                let f = join(path, "id");
                let id = self.nonempty(&m["id"], &f)?;
                if !self.quest_ids.contains(id) {
                    return Err(self.err(&f, format!("names no quest: {id:?}")));
                }
                self.one_of(&m["status"], &join(path, "status"), &Status::NAMES)?;
            }
            "screen" => {
                let f = join(path, "what");
                self.one_of(&m["what"], &f, &ScreenWhat::NAMES)?;
                let what = m["what"].as_str().expect("checked");
                let want = match what {
                    "quest_complete" => "npc",
                    "remark" => "key",
                    _ => "boss",
                };
                for other in ["boss", "npc", "key"] {
                    if other != want && m.contains_key(other) {
                        return Err(self.err(
                            &join(path, other),
                            format!("a {what} screen signal names a {want} and no {other}"),
                        ));
                    }
                }
                let Some(name) = m.get(want) else {
                    return Err(self.err(
                        &join(path, want),
                        format!("is missing (a {what} screen signal names a {want})"),
                    ));
                };
                let f = join(path, want);
                let name = self.nonempty(name, &f)?;
                if what == "kill_remark" && !self.remark_bosses.contains(name) {
                    return Err(self.err(&f, format!("{name:?} has no text in remarks")));
                }
                if what == "remark" && !self.remark_keys.contains(name) {
                    return Err(self.err(&f, format!("{name:?} has no row in remarks")));
                }
            }
            _ => unreachable!("kind checked above"),
        }
        Ok(())
    }

    fn quest(&self, q: &Map<String, Value>) -> Result<(), DataError> {
        self.keys(
            q,
            "",
            &[
                "id",
                "name",
                "act",
                "poe2db_type",
                "giver",
                "zones",
                "rewards",
                "worth",
                "worth_reason",
                "steps",
                "unlock",
                "done",
                "window_closes",
                "detection",
                "evidence",
                "source_url",
                "fetched",
            ],
            &["notes", "done_inferred", "start"],
        )?;
        self.nonempty(&q["name"], "name")?;
        self.positive(&q["act"], "act")?;
        self.nonempty(&q["poe2db_type"], "poe2db_type")?;
        if !q["giver"].is_null() {
            self.nonempty(&q["giver"], "giver")?;
        }
        self.strings(&q["zones"], "zones")?;
        for (i, r) in self.array(&q["rewards"], "rewards")?.iter().enumerate() {
            let p = format!("rewards[{i}]");
            let m = self.object(r, &p)?;
            self.keys(m, &p, &["category", "text"], &["element"])?;
            self.one_of(
                &m["category"],
                &join(&p, "category"),
                &RewardCategory::NAMES,
            )?;
            self.nonempty(&m["text"], &join(&p, "text"))?;
            let is_res = m["category"].as_str() == Some("resistance");
            match m.get("element") {
                Some(e) if is_res => self.one_of(e, &join(&p, "element"), &Element::NAMES)?,
                Some(_) => {
                    return Err(self.err(
                        &join(&p, "element"),
                        "only a resistance reward has an element",
                    ))
                }
                None if is_res => {
                    return Err(self.err(
                        &join(&p, "element"),
                        "is missing (a resistance reward names its element)",
                    ))
                }
                None => {}
            }
        }
        self.one_of(&q["worth"], "worth", &Worth::NAMES)?;
        self.nonempty(&q["worth_reason"], "worth_reason")?;
        let mut step_ids = HashSet::new();
        for (i, s) in self.array(&q["steps"], "steps")?.iter().enumerate() {
            let p = format!("steps[{i}]");
            let m = self.object(s, &p)?;
            self.keys(m, &p, &["id", "title", "text", "signals"], &["tip"])?;
            let id = self.nonempty(&m["id"], &join(&p, "id"))?;
            if !step_ids.insert(id) {
                return Err(self.err(&join(&p, "id"), format!("duplicate step id {id:?}")));
            }
            if id == DONE_STEP_ID {
                return Err(self.err(
                    &join(&p, "id"),
                    format!("{id:?} is reserved: a screen outcome names a done-list fire by it"),
                ));
            }
            self.nonempty(&m["title"], &join(&p, "title"))?;
            self.string(&m["text"], &join(&p, "text"))?;
            self.signals(&m["signals"], &join(&p, "signals"), Place::Step)?;
            if let Some(t) = m.get("tip") {
                self.tip(t, &join(&p, "tip"))?;
            }
        }
        self.signals(&q["unlock"], "unlock", Place::Other)?;
        if let Some(st) = q.get("start") {
            self.signals(st, "start", Place::Other)?;
        }
        self.signals(&q["done"], "done", Place::Done)?;
        self.signals(&q["window_closes"], "window_closes", Place::Other)?;
        self.one_of(&q["detection"], "detection", &Detection::NAMES)?;
        self.one_of(&q["evidence"], "evidence", &Evidence::NAMES)?;
        let url = self.string(&q["source_url"], "source_url")?;
        if !is_quest_url(url) {
            return Err(self.err(
                "source_url",
                format!("{url:?} is not a https://poe2db.tw/us/<page> URL"),
            ));
        }
        self.date(&q["fetched"], "fetched")?;
        if let Some(n) = q.get("notes") {
            self.string(n, "notes")?;
        }
        if let Some(d) = q.get("done_inferred") {
            if !d.is_boolean() {
                return Err(self.err(
                    "done_inferred",
                    format!("must be true or false, found {}", kind_of(d)),
                ));
            }
        }
        Ok(())
    }
}

fn validate(value: &Value) -> Result<(), DataError> {
    let mut c = Checker {
        quest: None,
        npcs: HashSet::new(),
        system_lines: HashSet::new(),
        areas: HashSet::new(),
        quest_ids: HashSet::new(),
        remark_bosses: HashSet::new(),
        remark_keys: HashSet::new(),
    };
    let top = c.object(value, "")?;
    c.keys(
        top,
        "",
        &[
            "schema",
            "game_version",
            "poe2db_fetched",
            "source",
            "source_note",
            "npcs",
            "system_lines",
            "areas",
            "quests",
        ],
        &["classes", "remarks"],
    )?;
    if top["schema"].as_u64() != Some(SCHEMA) {
        return Err(c.err(
            "schema",
            format!("must be {SCHEMA}, found {}", top["schema"]),
        ));
    }
    c.nonempty(&top["game_version"], "game_version")?;
    c.date(&top["poe2db_fetched"], "poe2db_fetched")?;
    let source = c.string(&top["source"], "source")?;
    if !source.starts_with("https://poe2db.tw/") {
        return Err(c.err(
            "source",
            format!("{source:?} is not a https://poe2db.tw/ URL"),
        ));
    }
    c.nonempty(&top["source_note"], "source_note")?;

    c.strings(&top["npcs"], "npcs")?;
    c.strings(&top["system_lines"], "system_lines")?;
    let npcs = top["npcs"].as_array().expect("checked");
    let system_lines = top["system_lines"].as_array().expect("checked");
    c.npcs = npcs.iter().filter_map(Value::as_str).collect();
    c.system_lines = system_lines.iter().filter_map(Value::as_str).collect();

    let areas = c.object(&top["areas"], "areas")?;
    for (code, area) in areas {
        let p = format!("areas.{code}");
        let m = c.object(area, &p)?;
        c.keys(m, &p, &["name", "act", "evidence"], &[])?;
        c.nonempty(&m["name"], &join(&p, "name"))?;
        c.positive(&m["act"], &join(&p, "act"))?;
        c.one_of(&m["evidence"], &join(&p, "evidence"), &Evidence::NAMES)?;
    }
    c.areas = areas.keys().map(String::as_str).collect();

    // The classes: every class and ascendancy name is one a level-up line
    // can carry, so none is empty and none is used twice.
    if let Some(classes) = top.get("classes") {
        let mut names: HashSet<&str> = HashSet::new();
        for (i, class) in c.array(classes, "classes")?.iter().enumerate() {
            let p = format!("classes[{i}]");
            let m = c.object(class, &p)?;
            c.keys(m, &p, &["name", "ascendancies", "source_url", "fetched"], &[])?;
            let name = c.nonempty(&m["name"], &join(&p, "name"))?;
            if !names.insert(name) {
                return Err(c.err(&join(&p, "name"), format!("{name:?} is named twice in classes")));
            }
            let f = join(&p, "ascendancies");
            for (k, a) in c.array(&m["ascendancies"], &f)?.iter().enumerate() {
                let f = format!("{f}[{k}]");
                let ascendancy = c.nonempty(a, &f)?;
                if !names.insert(ascendancy) {
                    return Err(c.err(&f, format!("{ascendancy:?} is named twice in classes")));
                }
            }
            let url = c.string(&m["source_url"], &join(&p, "source_url"))?;
            if !is_quest_url(url) {
                return Err(c.err(
                    &join(&p, "source_url"),
                    format!("{url:?} is not a https://poe2db.tw/us/<page> URL"),
                ));
            }
            c.date(&m["fetched"], &join(&p, "fetched"))?;
        }
    }

    // The remarks' shape first, so `kill_remark` and `remark` signals can be
    // checked against their bosses and keys; whose bosses they are, and
    // which signal names a row with no boss, comes after the quests.
    let remarks: &[Value] = match top.get("remarks") {
        Some(r) => c.array(r, "remarks")?,
        None => &[],
    };
    for (i, r) in remarks.iter().enumerate() {
        let p = format!("remarks[{i}]");
        let m = c.object(r, &p)?;
        let fields = ["class", "key", "text", "fetched"];
        c.keys(m, &p, &fields, &["boss", "source_url", "source"])?;
        for f in ["class", "boss", "key", "text"] {
            if let Some(v) = m.get(f) {
                c.nonempty(v, &join(&p, f))?;
            }
        }
        // Where the text came from: a poe2db class page or a game table,
        // never both and never neither.
        match (m.get("source_url"), m.get("source")) {
            (Some(u), None) => {
                let url = c.string(u, &join(&p, "source_url"))?;
                if !is_quest_url(url) {
                    return Err(c.err(
                        &join(&p, "source_url"),
                        format!("{url:?} is not a https://poe2db.tw/us/<page> URL"),
                    ));
                }
            }
            (None, Some(s)) => {
                c.nonempty(s, &join(&p, "source"))?;
            }
            (Some(_), Some(_)) => {
                return Err(c.err(
                    &join(&p, "source"),
                    "a remark has a source_url or a source, not both",
                ));
            }
            (None, None) => {
                return Err(c.err(
                    &join(&p, "source_url"),
                    "is missing (a remark names its poe2db source_url or its table source)",
                ));
            }
        }
        c.date(&m["fetched"], &join(&p, "fetched"))?;
    }
    c.remark_bosses = remarks.iter().filter_map(|r| r["boss"].as_str()).collect();
    c.remark_keys = remarks.iter().filter_map(|r| r["key"].as_str()).collect();

    let quests = c.array(&top["quests"], "quests")?;
    // First pass: every quest is an object with a well-formed, unique id, so
    // `quest` signals can be checked against the full set.
    let mut first_index: HashMap<&str, usize> = HashMap::new();
    for (i, q) in quests.iter().enumerate() {
        c.quest = Some(format!("#{i}"));
        let m = c.object(q, "")?;
        let id = match m.get("id") {
            Some(v) => c.nonempty(v, "id")?,
            None => return Err(c.err("id", "is missing")),
        };
        c.quest = Some(id.to_string());
        if !is_kebab(id) {
            return Err(c.err("id", format!("{id:?} is not kebab-case")));
        }
        if let Some(prev) = first_index.insert(id, i) {
            return Err(c.err("id", format!("duplicate id (quests #{prev} and #{i})")));
        }
    }
    c.quest_ids = first_index.keys().copied().collect();
    for q in quests {
        let m = q.as_object().expect("checked");
        c.quest = m["id"].as_str().map(str::to_string);
        c.quest(m)?;
    }
    c.quest = None;

    // A remark with a boss is for a boss the data knows: one a `bar_gone`
    // signal reads, on a step or in a `done` list, or a listed speaker. One
    // with no boss is for a key a `remark` signal names; any other is an
    // orphan.
    let mut bosses: HashSet<&str> = c.npcs.clone();
    let mut keys: HashSet<&str> = HashSet::new();
    for q in quests {
        for s in q["done"].as_array().expect("checked") {
            if s["kind"] == "screen" && s["what"] == "bar_gone" {
                bosses.extend(s["boss"].as_str());
            }
        }
        for step in q["steps"].as_array().expect("checked") {
            for s in step["signals"].as_array().expect("checked") {
                if s["kind"] == "screen" && s["what"] == "bar_gone" {
                    bosses.extend(s["boss"].as_str());
                }
                if s["kind"] == "screen" && s["what"] == "remark" {
                    keys.extend(s["key"].as_str());
                }
            }
        }
    }
    for (i, r) in remarks.iter().enumerate() {
        match r["boss"].as_str() {
            Some(boss) if !bosses.contains(boss) => {
                return Err(c.err(
                    &format!("remarks[{i}].boss"),
                    format!("{boss:?} is neither the boss of a bar_gone signal nor in npcs"),
                ));
            }
            Some(_) => {}
            None => {
                let key = r["key"].as_str().expect("checked");
                if !keys.contains(key) {
                    return Err(c.err(
                        &format!("remarks[{i}].key"),
                        format!("{key:?} has no boss and no remark signal names it"),
                    ));
                }
            }
        }
    }
    Ok(())
}

fn join(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_string()
    } else {
        format!("{prefix}.{key}")
    }
}

fn kind_of(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    }
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("built-in pattern"))
}

/// `kebab-case`: lower-case letters and digits in dash-separated runs.
pub fn is_kebab(id: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(&RE, r"^[a-z0-9]+(?:-[a-z0-9]+)*$").is_match(id)
}

/// `https://poe2db.tw/us/<page>`, the page one path segment without spaces,
/// query or fragment.
pub fn is_quest_url(url: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    re(&RE, r"^https://poe2db\.tw/us/[^/\s?#]+$").is_match(url)
}

/// `YYYY-MM-DD`, a real calendar date.
pub fn is_date(text: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let Some(c) = re(&RE, r"^(\d{4})-(\d{2})-(\d{2})$").captures(text) else {
        return false;
    };
    let (y, m, d): (u32, u32, u32) = (
        c[1].parse().unwrap(),
        c[2].parse().unwrap(),
        c[3].parse().unwrap(),
    );
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_texts_sort_into_categories() {
        let cases = [
            ("+10% to Cold Resistance", RewardCategory::Resistance),
            (
                "+5% to all Elemental Resistances",
                RewardCategory::Resistance,
            ),
            ("+30 to Spirit", RewardCategory::Spirit),
            ("+20 to maximum Life", RewardCategory::Life),
            ("5% increased maximum Mana", RewardCategory::Mana),
            ("+1 Charm Slot", RewardCategory::Charm),
            (
                "30% increased Life Recovery from Flasks",
                RewardCategory::Flask,
            ),
            ("+5 to Strength", RewardCategory::Attribute),
            ("15% increased Global Defences", RewardCategory::Defences),
            (
                "30% increased Global Armour, Evasion and Energy Shield",
                RewardCategory::Defences,
            ),
            ("3% increased Movement Speed", RewardCategory::OtherStat),
        ];
        for (text, want) in cases {
            assert_eq!(classify_stat(text), want, "{text}");
        }
    }

    #[test]
    fn dates_ids_and_urls() {
        assert!(is_date("2026-10-24"));
        assert!(is_date("2024-02-29"));
        assert!(!is_date("2026-02-29"));
        assert!(!is_date("2026-13-01"));
        assert!(!is_date("26-10-24"));
        assert!(is_kebab("the-king-in-the-mists"));
        assert!(!is_kebab("The_King"));
        assert!(!is_kebab("a--b"));
        assert!(is_quest_url("https://poe2db.tw/us/Reaching_Clearfell"));
        assert!(!is_quest_url("http://poe2db.tw/us/Reaching_Clearfell"));
        assert!(!is_quest_url("https://poe2db.tw/us/"));
        assert!(!is_quest_url("https://example.com/us/Reaching_Clearfell"));
    }

    #[test]
    fn enum_name_lists_match_serde() {
        for name in Status::NAMES {
            let s: Status = serde_json::from_value(Value::String(name.into())).unwrap();
            assert_eq!(s.as_str(), name);
        }
        for name in RewardCategory::NAMES {
            let _: RewardCategory = serde_json::from_value(Value::String(name.into())).unwrap();
        }
        for name in Evidence::NAMES {
            let _: Evidence = serde_json::from_value(Value::String(name.into())).unwrap();
        }
        for name in Element::NAMES {
            let _: Element = serde_json::from_value(Value::String(name.into())).unwrap();
        }
    }

    /// A data file with one class entry and one remark row, each given as
    /// JSON text.
    fn with_tables(classes: &str, remark: &str) -> Result<QuestData, DataError> {
        let text = format!(
            r#"{{"schema":1,"game_version":"x","poe2db_fetched":"2026-10-25",
            "source":"https://poe2db.tw/us/Quest","source_note":"n",
            "npcs":["The Miller"],"system_lines":[],"classes":{classes},"areas":{{}},"quests":[],
            "remarks":[{remark}]}}"#
        );
        QuestData::parse(&text)
    }

    const PAGE: &str = r#""source_url":"https://poe2db.tw/us/Ascendancy_class","fetched":"2026-12-13""#;
    const ROW: &str = r#"{"class":"Duelist","boss":"The Miller","key":"MillerKillComment","text":"A line.",
        "source_url":"https://poe2db.tw/us/Duelist","fetched":"2026-12-13"}"#;

    #[test]
    fn classes_table_validates_and_resolves() {
        let classes = format!(
            r#"[{{"name":"Duelist","ascendancies":["Master at Arms","Knight"],{PAGE}}},
                {{"name":"Shadow","ascendancies":[],{PAGE}}}]"#
        );
        let d = with_tables(&classes, ROW).unwrap();
        assert_eq!(d.base_class("Duelist"), Some("Duelist"));
        assert_eq!(d.base_class("Master at Arms"), Some("Duelist"));
        assert_eq!(d.base_class("Knight"), Some("Duelist"));
        assert_eq!(d.base_class("Shadow"), Some("Shadow"));
        // Exact names only: no other name, case or prefix resolves.
        for other in ["", "Templar", "duelist", "Master", "Master at Arms "] {
            assert_eq!(d.base_class(other), None, "{other:?}");
        }
        // No table: nothing resolves, and the file still loads.
        let bare = r#"{"schema":1,"game_version":"x","poe2db_fetched":"2026-10-25",
            "source":"https://poe2db.tw/us/Quest","source_note":"n",
            "npcs":[],"system_lines":[],"areas":{},"quests":[]}"#;
        let d = QuestData::parse(bare).unwrap();
        assert!(d.classes.is_empty());
        assert_eq!(d.base_class("Duelist"), None);
    }

    #[test]
    fn classes_table_refusals_name_the_entry() {
        let refused = |classes: &str, field: &str| {
            let e = with_tables(classes, ROW).expect_err(classes);
            assert_eq!(e.field, field, "{e}");
        };
        refused(&format!(r#"[{{"name":"","ascendancies":[],{PAGE}}}]"#), "classes[0].name");
        refused(&format!(r#"[{{"name":"Duelist","ascendancies":[""],{PAGE}}}]"#), "classes[0].ascendancies[0]");
        // A name used twice: as two classes, as a class and an ascendancy,
        // and as an ascendancy of two classes.
        refused(
            &format!(r#"[{{"name":"Duelist","ascendancies":[],{PAGE}}},{{"name":"Duelist","ascendancies":[],{PAGE}}}]"#),
            "classes[1].name",
        );
        refused(
            &format!(r#"[{{"name":"Duelist","ascendancies":["Knight"],{PAGE}}},{{"name":"Knight","ascendancies":[],{PAGE}}}]"#),
            "classes[1].name",
        );
        refused(
            &format!(r#"[{{"name":"Duelist","ascendancies":["Knight"],{PAGE}}},{{"name":"Shadow","ascendancies":["Knight"],{PAGE}}}]"#),
            "classes[1].ascendancies[0]",
        );
        refused(
            r#"[{"name":"Duelist","ascendancies":[],"fetched":"2026-12-13"}]"#,
            "classes[0].source_url",
        );
        refused(
            r#"[{"name":"Duelist","ascendancies":[],"source_url":"https://poe2db.tw/us/Ascendancy_class"}]"#,
            "classes[0].fetched",
        );
        refused(
            r#"[{"name":"Duelist","ascendancies":[],"source_url":"https://example.com/x","fetched":"2026-12-13"}]"#,
            "classes[0].source_url",
        );
    }

    #[test]
    fn remark_names_one_source() {
        // A poe2db page.
        let d = with_tables("[]", ROW).unwrap();
        assert_eq!(d.remarks[0].source_url.as_deref(), Some("https://poe2db.tw/us/Duelist"));
        assert_eq!(d.remarks[0].source, None);
        // A game table.
        let table = r#"{"class":"Duelist","boss":"The Miller","key":"MillerKillComment","text":"A line.",
            "source":"game table charactertextaudio.datc64, client 1.0.0","fetched":"2026-12-13"}"#;
        let d = with_tables("[]", table).unwrap();
        assert_eq!(d.remarks[0].source_url, None);
        assert!(d.remarks[0].source.as_deref().unwrap().contains("charactertextaudio"));
        let back = serde_json::to_value(&d).unwrap();
        assert!(back["remarks"][0].get("source_url").is_none(), "{back}");
        // Both, and neither.
        let both = r#"{"class":"Duelist","boss":"The Miller","key":"MillerKillComment","text":"A line.",
            "source_url":"https://poe2db.tw/us/Duelist","source":"game table","fetched":"2026-12-13"}"#;
        let e = with_tables("[]", both).unwrap_err();
        assert_eq!(e.field, "remarks[0].source", "{e}");
        let neither = r#"{"class":"Duelist","boss":"The Miller","key":"MillerKillComment","text":"A line.",
            "fetched":"2026-12-13"}"#;
        let e = with_tables("[]", neither).unwrap_err();
        assert_eq!(e.field, "remarks[0].source_url", "{e}");
        let empty = r#"{"class":"Duelist","boss":"The Miller","key":"MillerKillComment","text":"A line.",
            "source":"","fetched":"2026-12-13"}"#;
        let e = with_tables("[]", empty).unwrap_err();
        assert_eq!(e.field, "remarks[0].source", "{e}");
    }

    #[test]
    fn empty_data_file_validates() {
        let text = r#"{"schema":1,"game_version":"x","poe2db_fetched":"2026-10-25",
            "source":"https://poe2db.tw/us/Quest","source_note":"n",
            "npcs":[],"system_lines":[],"areas":{},"quests":[]}"#;
        QuestData::parse(text).unwrap();
    }
}
