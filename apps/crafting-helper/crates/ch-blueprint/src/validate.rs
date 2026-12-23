//! The structural validator: reads a blueprint's text into the model and
//! refuses what is wrong with it, every error as one
//! `<path>:<line>:<col>: <message>` line.
//!
//! It runs in three passes, each reporting everything it finds before the
//! next one starts:
//!
//! 1. TOML syntax, from the parser's spans.
//! 2. The shape: unknown and missing keys, values of the wrong type, a word
//!    that is not one of a key's values. This pass walks the parsed
//!    document against [`TOP`] rather than leaving it to serde, which stops
//!    at the first problem.
//! 3. The meaning, on the model: the id against the file stem, classes,
//!    currency and omen ids, omens against their currency, goals against
//!    what the action can produce, step ids and go-tos, empty lists, the
//!    keys only one order takes, `relies_on` against the known facts, a
//!    step's `say` against the omens its actions carry, the one-crafted
//!    rules (two crafted steps with no removal between them, a crafted step
//!    a miss repeats, anything crafted after a modifier nothing removes),
//!    the Fracturing Orb's four fracturable modifiers, and the jewel rule
//!    (no Greater or Perfect currency on a jewel blueprint).
//!
//! What needs the modifier data (an essence, alloy or liquid that exists
//! for none of the blueprint's classes) is `ch-engine`'s check.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use serde::Deserialize;
use toml::de::{DeTable, DeValue};

use crate::catalogue::{
    self, Currency, Effect, Kind, ANNULMENT, CHAOS_ORBS, CLASSES, EXALTED_ORBS,
    GREATER_EXALTATION, GREATER_OMEN, LORD_OMEN, LORD_OMENS, NOT_ESTABLISHED, PERMANENT_CRAFTED, SIDE_OMEN,
};
use crate::model::{
    Action, Binding, Blueprint, Goal, Order, Rarity, Side, SideRule, Span, Spanned, Step, Transition, When,
};

/// One validation error.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Diagnostic {
    /// The path the file was read as.
    pub path: String,
    /// 1-based.
    pub line: usize,
    /// 1-based, in characters.
    pub col: usize,
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}: {}", self.path, self.line, self.col, self.message)
    }
}

/// The 1-based line and column (in characters) of a byte offset.
pub fn line_col(text: &str, offset: usize) -> (usize, usize) {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = &text[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let col = before[line_start..].chars().count() + 1;
    (line, col)
}

/// A blueprint that passed the structural validator, with the text its
/// spans point into.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub path: String,
    pub text: String,
    pub blueprint: Blueprint,
}

impl Checked {
    /// An error at `span` of this blueprint's text (`ch-engine`'s
    /// data-backed errors use it).
    pub fn at(&self, span: Span, message: impl Into<String>) -> Diagnostic {
        diagnostic(&self.path, &self.text, span, message)
    }
}

fn diagnostic(path: &str, text: &str, span: Span, message: impl Into<String>) -> Diagnostic {
    let (line, col) = line_col(text, span.start);
    Diagnostic {
        path: path.to_string(),
        line,
        col,
        message: message.into(),
    }
}

/// Reads and validates the blueprint file at `path`.
pub fn check_file(path: &Path) -> Result<Checked, Vec<Diagnostic>> {
    let shown = path.display().to_string();
    match std::fs::read_to_string(path) {
        Ok(text) => check(&shown, &text),
        Err(e) => Err(vec![Diagnostic {
            path: shown,
            line: 1,
            col: 1,
            message: format!("cannot read the file: {e}"),
        }]),
    }
}

/// Validates a blueprint's text, read from `path` (whose file stem the `id`
/// must equal). Returns every error found, in file order.
pub fn check(path: &str, text: &str) -> Result<Checked, Vec<Diagnostic>> {
    let mut errors = Errors {
        path,
        text,
        list: Vec::new(),
    };

    let (root, syntax) = DeTable::parse_recoverable(text);
    for e in &syntax {
        errors.push(e.span().unwrap_or(0..0), e.message().trim().to_string());
    }
    if !errors.list.is_empty() {
        return Err(errors.finish());
    }

    walk(&mut errors, root.get_ref(), root.span(), TOP, "the top level");
    if !errors.list.is_empty() {
        return Err(errors.finish());
    }

    let blueprint = match Blueprint::deserialize(toml::de::Deserializer::from(root)) {
        Ok(b) => b,
        Err(e) => {
            // The shape pass should have caught it; report it all the same.
            errors.push(e.span().unwrap_or(0..0), e.message().trim().to_string());
            return Err(errors.finish());
        }
    };

    meaning(&mut errors, &blueprint);
    if !errors.list.is_empty() {
        return Err(errors.finish());
    }
    Ok(Checked {
        path: path.to_string(),
        text: text.to_string(),
        blueprint,
    })
}

struct Errors<'a> {
    path: &'a str,
    text: &'a str,
    list: Vec<Diagnostic>,
}

impl Errors<'_> {
    fn push(&mut self, span: Span, message: impl Into<String>) {
        self.list.push(diagnostic(self.path, self.text, span, message));
    }

    fn finish(mut self) -> Vec<Diagnostic> {
        self.list.sort();
        self.list.dedup();
        self.list
    }
}

// ---------------------------------------------------------------------------
// Pass 2: the shape.

/// The type a key's value must have.
#[derive(Clone, Copy)]
enum Ty {
    Str,
    Uint,
    Bool,
    /// One of these words.
    Word(&'static [&'static str]),
    /// A list of these words.
    Words(&'static [&'static str]),
    StrList,
    Transition,
    /// An inline or standard table.
    Table(&'static [Field], &'static str),
    /// An array of tables (`[[name]]`, or an inline array of tables).
    Tables(&'static [Field], &'static str),
}

#[derive(Clone, Copy)]
struct Field {
    key: &'static str,
    ty: Ty,
    required: bool,
}

const fn req(key: &'static str, ty: Ty) -> Field {
    Field { key, ty, required: true }
}

const fn opt(key: &'static str, ty: Ty) -> Field {
    Field { key, ty, required: false }
}

/// The keys of a start alternative (`[[start]]`).
const START: &[Field] = &[
    opt("rarity", Ty::Words(Rarity::NAMES)),
    opt("wanted_at_least", Ty::Uint),
    opt("wanted_prefixes_at_least", Ty::Uint),
    opt("wanted_suffixes_at_least", Ty::Uint),
    opt("fractured_wanted", Ty::Bool),
    opt("unwanted_at_most", Ty::Uint),
    opt("essence_binds", Ty::Bool),
    opt("blocked_side", Ty::Bool),
    opt("closable_side", Ty::Bool),
    opt("one_side_open", Ty::Bool),
    opt("desecrated_unwanted", Ty::Bool),
    opt("modifiers_at_least", Ty::Uint),
    opt("modifiers_at_most", Ty::Uint),
    opt("fractured", Ty::Bool),
    opt("fracture_fits", Ty::Bool),
];

/// The keys of a step's `requires`, `until` and `guard`: a start's and more.
const STEP_CONDITION: &[Field] = &[
    opt("rarity", Ty::Words(Rarity::NAMES)),
    opt("wanted_at_least", Ty::Uint),
    opt("wanted_prefixes_at_least", Ty::Uint),
    opt("wanted_suffixes_at_least", Ty::Uint),
    opt("fractured_wanted", Ty::Bool),
    opt("unwanted_at_most", Ty::Uint),
    opt("essence_binds", Ty::Bool),
    opt("blocked_side", Ty::Bool),
    opt("closable_side", Ty::Bool),
    opt("one_side_open", Ty::Bool),
    opt("desecrated_unwanted", Ty::Bool),
    opt("modifiers_at_least", Ty::Uint),
    opt("modifiers_at_most", Ty::Uint),
    opt("fractured", Ty::Bool),
    opt("fracture_fits", Ty::Bool),
    opt("free_prefixes_at_least", Ty::Uint),
    opt("free_suffixes_at_least", Ty::Uint),
    opt("no_desecrated", Ty::Bool),
    opt("unrevealed", Ty::Bool),
    opt("wanted_remaining_at_most", Ty::Uint),
    opt("wanted_remaining_exactly", Ty::Uint),
];

/// The keys of an action (`[[step.action]]`).
const ACTION: &[Field] = &[req("currency", Ty::Str), opt("omens", Ty::StrList)];

/// The keys of a step (`[[step]]`).
const STEP: &[Field] = &[
    req("id", Ty::Str),
    req("say", Ty::Str),
    req("goal", Ty::Word(Goal::NAMES)),
    opt("side", Ty::Word(Step::SIDE_WORDS)),
    opt("bind", Ty::Word(Binding::NAMES)),
    opt("requires", Ty::Table(STEP_CONDITION, "a step's `requires`")),
    opt("when", Ty::Word(When::NAMES)),
    opt("until", Ty::Table(STEP_CONDITION, "a step's `until`")),
    opt("action", Ty::Tables(ACTION, "[[step.action]]")),
    opt("on_hit", Ty::Transition),
    opt("on_miss", Ty::Transition),
    opt("guard", Ty::Table(STEP_CONDITION, "a step's `guard`")),
];

/// The keys of a blueprint file.
const TOP: &[Field] = &[
    req("id", Ty::Str),
    req("name", Ty::Str),
    req("classes", Ty::StrList),
    req("source", Ty::Str),
    opt("notes", Ty::Str),
    opt("order", Ty::Word(Order::NAMES)),
    opt("relies_on", Ty::StrList),
    opt("start", Ty::Tables(START, "[[start]]")),
    opt("step", Ty::Tables(STEP, "[[step]]")),
];

fn walk(errors: &mut Errors<'_>, table: &DeTable<'_>, span: Span, fields: &[Field], place: &str) {
    for (key, value) in table.iter() {
        let name: &str = key.get_ref();
        match fields.iter().find(|f| f.key == name) {
            Some(field) => check_value(errors, field, value),
            None if std::ptr::eq(fields, START) && STEP_CONDITION.iter().any(|f| f.key == name) => {
                errors.push(
                    key.span(),
                    format!("`{name}` is a step condition (`requires`, `until`, `guard`), not a start one"),
                );
            }
            None => {
                let known: Vec<&str> = fields.iter().map(|f| f.key).collect();
                errors.push(
                    key.span(),
                    format!("unknown key `{name}` in {place} (known: {})", known.join(", ")),
                );
            }
        }
    }
    for field in fields.iter().filter(|f| f.required) {
        if !table.iter().any(|(k, _)| k.get_ref().as_ref() == field.key) {
            errors.push(span.clone(), format!("missing key `{}` in {place}", field.key));
        }
    }
}

fn check_value(errors: &mut Errors<'_>, field: &Field, value: &Spanned<DeValue<'_>>) {
    let key = field.key;
    let span = value.span();
    match (field.ty, value.get_ref()) {
        (Ty::Str, DeValue::String(_)) => {}
        (Ty::Str, _) => errors.push(span, format!("`{key}` must be a string")),
        (Ty::Bool, DeValue::Boolean(_)) => {}
        (Ty::Bool, _) => errors.push(span, format!("`{key}` must be true or false")),
        (Ty::Uint, DeValue::Integer(n)) if uint(n).is_some() => {}
        (Ty::Uint, _) => errors.push(span, format!("`{key}` must be a whole number, 0 or more")),
        (Ty::Word(words), DeValue::String(s)) => check_word(errors, key, words, s, span),
        (Ty::Word(words), _) => errors.push(span, format!("`{key}` must be one of {}", words.join(", "))),
        (Ty::Transition, DeValue::String(s)) => {
            if let Err(why) = Transition::parse(s) {
                errors.push(span, format!("`{key}`: {why}"));
            }
        }
        (Ty::Transition, _) => errors.push(span, format!("`{key}` must be a string")),
        (Ty::StrList, DeValue::Array(items)) => {
            for item in items.iter() {
                if !matches!(item.get_ref(), DeValue::String(_)) {
                    errors.push(item.span(), format!("`{key}` must hold strings only"));
                }
            }
        }
        (Ty::Words(words), DeValue::Array(items)) => {
            for item in items.iter() {
                match item.get_ref() {
                    DeValue::String(s) => check_word(errors, key, words, s, item.span()),
                    _ => errors.push(item.span(), format!("`{key}` must hold strings only")),
                }
            }
        }
        (Ty::StrList | Ty::Words(_), _) => errors.push(span, format!("`{key}` must be a list")),
        (Ty::Table(fields, place), DeValue::Table(t)) => walk(errors, t, span, fields, place),
        (Ty::Table(..), _) => errors.push(span, format!("`{key}` must be a table")),
        (Ty::Tables(fields, place), DeValue::Array(items)) => {
            for item in items.iter() {
                match item.get_ref() {
                    DeValue::Table(t) => walk(errors, t, item.span(), fields, place),
                    _ => errors.push(item.span(), format!("`{key}` must hold tables only")),
                }
            }
        }
        (Ty::Tables(_, place), _) => {
            errors.push(span, format!("`{key}` must be written as {place} tables"));
        }
    }
}

fn check_word(errors: &mut Errors<'_>, key: &str, words: &[&str], value: &str, span: Span) {
    if !words.contains(&value) {
        errors.push(span, format!("`{key}` is `{value}`, not one of {}", words.join(", ")));
    }
}

/// A TOML integer that fits a `u32`.
fn uint(n: &toml::de::DeInteger<'_>) -> Option<u32> {
    u32::from_str_radix(n.as_str(), n.radix()).ok()
}

// ---------------------------------------------------------------------------
// Pass 3: the meaning.

fn meaning(errors: &mut Errors<'_>, b: &Blueprint) {
    let stem = Path::new(errors.path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if b.id.get_ref() != &stem {
        errors.push(
            b.id.span(),
            format!("id `{}` is not the file name `{stem}`", b.id.get_ref()),
        );
    }
    for (what, value) in [("name", &b.name), ("source", &b.source)] {
        if value.get_ref().trim().is_empty() {
            errors.push(value.span(), format!("`{what}` is empty"));
        }
    }

    if b.classes.get_ref().is_empty() {
        errors.push(b.classes.span(), "`classes` names no class");
    }
    for class in b.classes.get_ref() {
        let class_name = class.get_ref().as_str();
        if CLASSES.contains(&class_name) {
            continue;
        }
        let retired = RETIRED_CLASSES.iter().find(|(name, _)| format!("`{class_name}`") == *name);
        let message = match retired {
            Some((name, why)) => format!("unknown class {name}: {why}"),
            None => format!("unknown class `{class_name}` (the data's classes: {})", CLASSES.join(", ")),
        };
        errors.push(class.span(), message);
    }

    let order = b.order();
    if let (Order::State, Some(word), None) = (order, &b.order, &b.relies_on) {
        errors.push(
            word.span(),
            "`order = \"state\"` needs `relies_on`: the not-established facts the route relies on, `[]` for none",
        );
    }
    if let Some(relies) = &b.relies_on {
        let mut named: Vec<&str> = Vec::new();
        for fact in relies.get_ref() {
            let fact_id = fact.get_ref().as_str();
            if named.contains(&fact_id) {
                errors.push(fact.span(), format!("`relies_on`: `{fact_id}` is named twice"));
                continue;
            }
            named.push(fact_id);
            if !NOT_ESTABLISHED.contains(&fact_id) {
                errors.push(
                    fact.span(),
                    format!(
                        "`relies_on`: `{fact_id}` is not a not-established fact (known: {})",
                        NOT_ESTABLISHED.join(", ")
                    ),
                );
            }
        }
    }

    if b.starts.is_empty() {
        errors.push(0..0, "no [[start]]: a blueprint needs at least one start alternative");
    }
    if b.steps.is_empty() {
        errors.push(0..0, "no [[step]]: a blueprint needs at least one step");
    }

    let mut first: HashMap<&str, Span> = HashMap::new();
    for step in &b.steps {
        let id = step.get_ref().id.get_ref().as_str();
        match first.get(id) {
            Some(at) => {
                let (line, _) = line_col(errors.text, at.start);
                let span = step.get_ref().id.span();
                errors.push(span, format!("duplicate step id `{id}` (first on line {line})"));
            }
            None => {
                first.insert(id, step.get_ref().id.span());
            }
        }
    }

    for step in &b.steps {
        check_step(errors, step, &first, order);
    }
    if order == Order::Listed {
        check_listed_conditions(errors, b);
    }
    check_crafted(errors, b, order);
    check_permanent_crafted(errors, b);
    check_jewel_grades(errors, b);
}

/// The condition keys only a state-ordered blueprint reads
/// ([`crate::model::Condition::STATE_ONLY_KEYS`]), refused in a listed
/// one's starts and steps: its guide never asks them.
fn check_listed_conditions(errors: &mut Errors<'_>, b: &Blueprint) {
    let state_only = |cond: &crate::model::Condition| {
        [("fractured", &cond.fractured), ("fracture_fits", &cond.fracture_fits)]
            .into_iter()
            .filter_map(|(key, value)| value.as_ref().map(|v| (key, v.span())))
            .collect::<Vec<_>>()
    };
    let steps = b.steps.iter().map(|s| s.get_ref()).flat_map(|s| [&s.requires, &s.until, &s.guard]);
    let conditions = b.starts.iter().map(Some).chain(steps.map(Option::as_ref)).flatten();
    for cond in conditions {
        for (key, span) in state_only(cond.get_ref()) {
            errors.push(span, format!("`{key}` needs `order = \"state\"`"));
        }
    }
}

/// The classes a game version took away, each with what to name instead;
/// the name as the error shows it, so a search for the quoted class finds
/// only code that still uses it.
const RETIRED_CLASSES: &[(&str, &str)] = &[(
    "`Shields`",
    "since 1.0 the game has `Tower Shields`, `Crest Shields` and `Targes` in its place; name those the blueprint is for",
)];

/// The first action of a step that places a crafted modifier: an essence
/// of any grade (the special ones too), an alloy or a liquid emotion, or
/// the `swap` placeholder that stands for one. Since 0.5 an item holds one
/// crafted modifier (the spec's `one-crafted-one-desecrated` and
/// `alloy-counts-as-crafted`).
fn crafted_action(step: &Step) -> Option<&Spanned<Action>> {
    step.actions.iter().find(|a| {
        matches!(
            Currency::of(a.get_ref().currency.get_ref()),
            Some(Currency::DataBacked(_) | Currency::Swap)
        )
    })
}

/// Whether an action of the step can take a modifier off: an Orb of
/// Annulment or a Chaos Orb of any grade.
fn has_removal(step: &Step) -> bool {
    step.actions.iter().any(|a| {
        let id = a.get_ref().currency.get_ref().as_str();
        id == ANNULMENT || CHAOS_ORBS.contains(&id)
    })
}

/// The one-crafted rules. Two steps that place a crafted modifier need a
/// step that can remove one between them, in file order; that removal may
/// still miss the first one, so this is a plausibility check, not a proof.
/// One exception: in state order, a step bound to `essence` that follows
/// another step bound to `essence` (`fractured-essence-swap`'s
/// `essence-crystallised`, which adds the essence's modifier back after a
/// removal took it) is not a second crafted modifier. Every `essence`-bound
/// step shares the one essence binding, so both aim at the same target; a
/// state-ordered step whose target is on the item is not a candidate, so
/// the second runs only while the first one's modifier is gone. Listed
/// order, which takes the steps as the file lists them, gets no exception,
/// nor does any other binding, a missing one or a permanent crafted
/// modifier.
/// In listed order a crafted step that is not `manual` may not repeat:
/// neither a miss that goes to `repeat` (written or by default) nor an
/// `until`, since the second use finds the first one's modifier on the item.
fn check_crafted(errors: &mut Errors<'_>, b: &Blueprint, order: Order) {
    let essence_bound = |s: &Step| s.bind.as_ref().is_some_and(|b| *b.get_ref() == Binding::Essence);
    // The last crafted step, whether its modifier never comes off (that
    // one's error is `check_permanent_crafted`'s) and whether it is bound to
    // `essence`.
    let mut previous: Option<(&str, bool, bool)> = None;
    let mut removal_since = false;
    for step in &b.steps {
        let s = step.get_ref();
        let id = s.id.get_ref();
        let Some(crafted) = crafted_action(s) else {
            removal_since |= has_removal(s);
            continue;
        };
        let currency = &crafted.get_ref().currency;
        let second = match (previous, removal_since) {
            (Some((before, false, essence_before)), false) => {
                let readd = order == Order::State && essence_before && essence_bound(s);
                (!readd).then_some(before)
            }
            _ => None,
        };
        if let Some(before) = second {
            errors.push(
                currency.span(),
                format!(
                    "step `{id}`: `{}` places a second crafted modifier after step `{before}`, with no annulment or Chaos Orb between them; an item holds one crafted modifier",
                    currency.get_ref()
                ),
            );
        }
        previous = Some((
            id.as_str(),
            PERMANENT_CRAFTED.contains(&currency.get_ref().as_str()),
            essence_bound(s),
        ));
        removal_since = false;

        if order != Order::Listed || *s.goal.get_ref() == Goal::Manual {
            continue;
        }
        if let Some(until) = &s.until {
            errors.push(
                until.span(),
                format!("step `{id}`: `until` repeats a step that places a crafted modifier; an item holds one"),
            );
        }
        if s.miss_transition() == Transition::Repeat {
            let (span, how) = match &s.on_miss {
                Some(t) => (t.span(), ""),
                None => (currency.span(), " by default"),
            };
            errors.push(
                span,
                format!(
                    "step `{id}`: a miss repeats{how} a step that places a crafted modifier; an item holds one, so say where a miss goes (`on_miss`)"
                ),
            );
        }
    }
}

/// What a step places as a crafted modifier, with the span to blame: an
/// action's currency, or, on a step with no action, a currency its `say`
/// names, since the player is told to use it all the same.
fn crafted_by(step: &Step) -> Option<(String, Span)> {
    if let Some(action) = crafted_action(step) {
        let currency = &action.get_ref().currency;
        return Some((currency.get_ref().clone(), currency.span()));
    }
    if !step.actions.is_empty() {
        return None;
    }
    said_crafted(step.say.get_ref()).map(|id| (id, step.say.span()))
}

/// The essence, alloy or liquid emotion a text names, as the game writes
/// them: capitalised words, `of` and `the` allowed inside (`Essence of the
/// Breach`, `Ancient Potent Liquid Melancholy`).
fn said_crafted(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for start in 0..words.len() {
        if !words[start].starts_with(char::is_uppercase) {
            continue;
        }
        let mut named = None;
        let mut name = String::new();
        for word in &words[start..] {
            let bare = word.trim_end_matches(|c: char| !c.is_alphanumeric());
            let inside = !name.is_empty() && (bare == "of" || bare == "the");
            if !inside && !bare.starts_with(char::is_uppercase) {
                break;
            }
            name.push_str(bare);
            if !inside && catalogue::data_backed(&catalogue::id_from_name(&name)).is_some() {
                named = Some(catalogue::id_from_name(&name));
            }
            // A comma or a bracket ends the name.
            if bare.len() != word.len() {
                break;
            }
            name.push(' ');
        }
        if named.is_some() {
            return named;
        }
    }
    None
}

/// The modifiers that arrive fractured as well as crafted
/// ([`PERMANENT_CRAFTED`]): nothing removes one, so after the step that
/// places it no later step may place a crafted modifier, whatever removal is
/// between them, and no later Fracturing Orb works.
fn check_permanent_crafted(errors: &mut Errors<'_>, b: &Blueprint) {
    let mut permanent: Option<(&str, String)> = None;
    for step in &b.steps {
        let s = step.get_ref();
        let id = s.id.get_ref();
        let crafted = crafted_by(s);
        if let Some((before, placed)) = &permanent {
            if let Some((currency, span)) = crafted {
                errors.push(
                    span,
                    format!(
                        "step `{id}`: `{currency}` places a crafted modifier after step `{before}`, whose `{placed}` modifier is fractured as well as crafted since 1.0: nothing removes it, and an item holds one crafted modifier"
                    ),
                );
            } else if let Some(orb) = fracture_action(s) {
                errors.push(
                    orb.get_ref().currency.span(),
                    format!(
                        "step `{id}`: `{}` after step `{before}`, whose `{placed}` modifier is fractured since 1.0; the orb needs an item with no fractured modifier",
                        orb.get_ref().currency.get_ref()
                    ),
                );
            }
            continue;
        }
        if let Some((currency, _)) = crafted.filter(|(c, _)| PERMANENT_CRAFTED.contains(&c.as_str())) {
            permanent = Some((id.as_str(), currency));
        }
    }
}

/// The first action of a step that fractures.
fn fracture_action(step: &Step) -> Option<&Spanned<Action>> {
    step.actions
        .iter()
        .find(|a| Currency::of(a.get_ref().currency.get_ref()).map(Currency::effect) == Some(Effect::Fracture))
}

/// On a blueprint for jewels alone, no currency with a Minimum Modifier
/// Level (the Greater and Perfect orbs): a jewel's modifiers have one level
/// each, so such an orb only costs more than the plain one.
fn check_jewel_grades(errors: &mut Errors<'_>, b: &Blueprint) {
    let classes = b.classes.get_ref();
    if classes.is_empty() || classes.iter().any(|c| c.get_ref() != "Jewels") {
        return;
    }
    for step in &b.steps {
        let s = step.get_ref();
        for action in &s.actions {
            let currency = &action.get_ref().currency;
            let Some(Currency::Static(e)) = Currency::of(currency.get_ref()) else {
                continue;
            };
            if e.kind == Kind::Currency && e.min_modifier_level.is_some() {
                errors.push(
                    currency.span(),
                    format!(
                        "step `{}`: `{}` on a jewel blueprint; a jewel's modifiers have one level each, so a Minimum Modifier Level only adds cost (use the plain orb)",
                        s.id.get_ref(),
                        e.id
                    ),
                );
            }
        }
    }
}

fn check_step(errors: &mut Errors<'_>, step: &Spanned<Step>, ids: &HashMap<&str, Span>, order: Order) {
    let s = step.get_ref();
    let goal = *s.goal.get_ref();
    let id = s.id.get_ref();
    if id.trim().is_empty() {
        errors.push(s.id.span(), "the step `id` is empty");
    }
    if s.say.get_ref().trim().is_empty() {
        errors.push(s.say.span(), format!("step `{id}`: `say` is empty"));
    }
    match order {
        Order::State => {
            let listed_only = [
                ("requires", s.requires.as_ref().map(Spanned::span)),
                ("until", s.until.as_ref().map(Spanned::span)),
                ("on_hit", s.on_hit.as_ref().map(Spanned::span)),
                ("on_miss", s.on_miss.as_ref().map(Spanned::span)),
            ];
            for (key, span) in listed_only {
                if let Some(span) = span {
                    errors.push(
                        span,
                        format!(
                            "step `{id}`: `{key}` has no place in a state-ordered blueprint, whose next step is the first one whose `guard` holds"
                        ),
                    );
                }
            }
        }
        Order::Listed => {
            if let Some(rule) = &s.side_rule {
                errors.push(
                    rule.span(),
                    format!("step `{id}`: `side = \"{}\"` needs `order = \"state\"`", rule.get_ref()),
                );
            }
            if let Some(guard) = &s.guard {
                errors.push(guard.span(), format!("step `{id}`: `guard` needs `order = \"state\"`"));
            }
            if matches!(goal, Goal::RemoveDown | Goal::Reroll) {
                errors.push(s.goal.span(), format!("step `{id}`: a `{goal}` step needs `order = \"state\"`"));
            }
            if matches!(goal, Goal::Mark | Goal::LastResort | Goal::Forge) {
                errors.push(
                    s.goal.span(),
                    format!("step `{id}`: a `{goal}` step needs `order = \"state\"`: whether one can be taken is picked from the item as it stands, not from a place in a list"),
                );
            }
        }
    }
    if let Some(rule) = &s.side_rule {
        if *rule.get_ref() == SideRule::Unwanted && goal != Goal::RemoveDown {
            errors.push(
                rule.span(),
                format!("step `{id}`: `side = \"unwanted\"` is for a `remove-down` step, not a `{goal}` one"),
            );
        }
        if *rule.get_ref() == SideRule::ToMark && goal != Goal::Fill {
            errors.push(
                rule.span(),
                format!("step `{id}`: `side = \"to-mark\"` is for a `fill` step, not a `{goal}` one"),
            );
        }
        if *rule.get_ref() == SideRule::Safe {
            check_safe_side(errors, s, rule.span());
        }
    }
    check_reroll_actions(errors, s, order);
    for t in [&s.on_hit, &s.on_miss].into_iter().flatten() {
        if let Transition::Goto(target) = t.get_ref() {
            if !ids.contains_key(target.as_str()) {
                errors.push(
                    t.span(),
                    format!("step `{id}`: `goto:{target}` names no step of this blueprint"),
                );
            }
        }
    }
    if matches!(goal, Goal::Reveal | Goal::Convert) && s.bind.is_none() {
        errors.push(
            s.goal.span(),
            format!("step `{id}`: a `{goal}` step needs `bind` (the target it must produce)"),
        );
    }
    if let (Some(when), None) = (&s.when, &s.bind) {
        errors.push(when.span(), format!("step `{id}`: `when = \"bound\"` needs `bind`"));
    }
    if s.actions.is_empty() && goal != Goal::Manual {
        errors.push(
            s.goal.span(),
            format!("step `{id}` has no [[step.action]] alternatives (only a `manual` step may have none)"),
        );
    }
    for action in &s.actions {
        check_action(errors, s, action.get_ref());
    }
    check_side_desecration(errors, s);
    check_mark_keys(errors, s);
    check_say(errors, s);
}

/// A `mark` step marks the missed modifier it finds, a `last-resort` step the
/// modifier in a target's way, and a `forge` step finishes every Forgemark
/// and Bloodmark at once, so none of them takes a target or a side
/// (docs/models/crafting-slots-spec.md, "Marks as recovery" and "The
/// last-resort mark").
fn check_mark_keys(errors: &mut Errors<'_>, step: &Step) {
    let id = step.id.get_ref();
    let goal = *step.goal.get_ref();
    let picks = match goal {
        Goal::Mark => "the missed modifier it marks",
        Goal::LastResort => "the modifier in a target's way",
        Goal::Forge => "the Forgemarks and Bloodmarks on the item",
        _ => return,
    };
    if let Some(bind) = &step.bind {
        errors.push(
            bind.span(),
            format!("step `{id}`: a `{goal}` step takes no `bind`; it works on {picks}"),
        );
    }
    let side = step.side.as_ref().map(Spanned::span);
    if let Some(span) = side.or(step.side_rule.as_ref().map(Spanned::span)) {
        errors.push(
            span,
            format!("step `{id}`: a `{goal}` step takes no `side`; it works on {picks}"),
        );
    }
}

/// `side = "safe"` picks the side of a swap currency's Crystallisation omen
/// (docs/models/crafting-slots-spec.md, "Side rules"), so it is for an
/// `add-wanted` step that has only swap currencies and names such an omen.
fn check_safe_side(errors: &mut Errors<'_>, step: &Step, span: Span) {
    let id = step.id.get_ref();
    let goal = *step.goal.get_ref();
    if goal != Goal::AddWanted {
        errors.push(
            span,
            format!("step `{id}`: `side = \"safe\"` is for an `add-wanted` step, not a `{goal}` one"),
        );
        return;
    }
    for action in &step.actions {
        let currency = &action.get_ref().currency;
        let swaps = match Currency::of(currency.get_ref()) {
            Some(Currency::Swap) => true,
            Some(Currency::DataBacked(d)) => d.effect == Effect::Swap,
            _ => false,
        };
        if !swaps {
            errors.push(
                currency.span(),
                format!(
                    "step `{id}`: `side = \"safe\"` is for a swap currency, whose removal it keeps off the targets; `{}` is none",
                    currency.get_ref()
                ),
            );
        }
    }
    let named = |a: &Spanned<Action>| a.get_ref().omens.iter().any(|o| o.get_ref() == SIDE_OMEN);
    if !step.actions.iter().any(named) {
        errors.push(
            span,
            format!("step `{id}`: `side = \"safe\"` picks the side of a Crystallisation omen, and no alternative names `{SIDE_OMEN}`"),
        );
    }
}

/// The `swap` placeholder's alternatives (docs/models/crafting-slots-spec.md,
/// "Safe swaps"): `swap` alone, or `swap` alone and then `swap` with
/// `side-omen` on a step with `side = "safe"`. The target picks the
/// currency and the item the omen's side, so neither is written.
fn check_swap_alternatives(errors: &mut Errors<'_>, step: &Step) {
    let id = step.id.get_ref();
    let swap = catalogue::SWAP;
    let mut by_name = false;
    let mut side_omen = None;
    for action in &step.actions {
        let action = action.get_ref();
        if action.currency.get_ref() != swap {
            continue;
        }
        for omen in &action.omens {
            if omen.get_ref() == SIDE_OMEN {
                side_omen.get_or_insert(omen.span());
            } else {
                by_name = true;
                errors.push(
                    omen.span(),
                    format!(
                        "step `{id}`: `{swap}` takes no omen by name (`{}`); `{SIDE_OMEN}` on a second alternative is the Crystallisation omen of the side `safe` picks",
                        omen.get_ref()
                    ),
                );
            }
        }
    }
    // Its own error, not also one on the shape.
    if by_name {
        return;
    }
    let shape: Vec<(bool, usize)> = step
        .actions
        .iter()
        .map(|a| (a.get_ref().currency.get_ref() == swap, a.get_ref().omens.len()))
        .collect();
    match shape.as_slice() {
        [(true, 0)] => {}
        [(true, 0), (true, 1)] => {
            let safe = step.side_rule.as_ref().is_some_and(|r| *r.get_ref() == SideRule::Safe);
            if let Some(span) = side_omen.filter(|_| !safe) {
                errors.push(
                    span,
                    format!("step `{id}`: `{SIDE_OMEN}` on `{swap}` needs `side = \"safe\"`, which picks the side its removal is safe on"),
                );
            }
        }
        [(true, 1), ..] => errors.push(
            step.actions[0].get_ref().currency.span(),
            format!(
                "step `{id}`: the first alternative is `{swap}` without an omen: the omen costs extra, so it is taken only where the plain swap may take a target"
            ),
        ),
        _ => errors.push(
            step.actions[0].get_ref().currency.span(),
            format!(
                "step `{id}`: `{swap}` is the step's one alternative, or the first of two whose second is `{swap}` with `{SIDE_OMEN}`; the target picks the currency"
            ),
        ),
    }
}

/// The chaos reroll's own actions (docs/models/crafting-slots-spec.md,
/// "Chaos reroll" and "Safe swaps"): a `reroll` step takes a Chaos Orb of
/// any grade with no omen (Omen of Whittling makes it a removal), a
/// `remove-down` step an Orb of Annulment, and the `swap` placeholder is
/// for an `add-wanted` step of a state-ordered blueprint, with no `bind`
/// and no currency beside it ([`check_swap_alternatives`]): the currency it
/// resolves to is the target's.
fn check_reroll_actions(errors: &mut Errors<'_>, step: &Step, order: Order) {
    let id = step.id.get_ref();
    let goal = *step.goal.get_ref();
    for action in &step.actions {
        let action = action.get_ref();
        let currency = &action.currency;
        let written = currency.get_ref().as_str();
        let first_omen = action.omens.first().map(Spanned::span);
        match goal {
            Goal::Reroll if !CHAOS_ORBS.contains(&written) => errors.push(
                currency.span(),
                format!("step `{id}`: a `reroll` step takes a Chaos Orb ({}), not `{written}`", CHAOS_ORBS.join(", ")),
            ),
            Goal::Reroll if first_omen.is_some() => errors.push(
                first_omen.clone().unwrap_or_default(),
                format!("step `{id}`: a `reroll` step's Chaos Orb takes no omen; with Omen of Whittling it is a removal"),
            ),
            Goal::RemoveDown if written != ANNULMENT => errors.push(
                currency.span(),
                format!("step `{id}`: a `remove-down` step takes `{ANNULMENT}`, not `{written}`"),
            ),
            _ => {}
        }
        if written != catalogue::SWAP {
            continue;
        }
        if order != Order::State {
            errors.push(currency.span(), format!("step `{id}`: `{written}` needs `order = \"state\"`"));
        }
        if goal != Goal::AddWanted {
            errors.push(
                currency.span(),
                format!("step `{id}`: `{written}` is for an `add-wanted` step, not a `{goal}` one"),
            );
        }
    }
    let swap = catalogue::SWAP;
    if step.actions.iter().any(|a| a.get_ref().currency.get_ref() == swap) {
        check_swap_alternatives(errors, step);
        if let Some(bind) = &step.bind {
            errors.push(
                bind.span(),
                format!("step `{id}`: a `{swap}` step takes no `bind`; it aims at the first missing target a swap currency aims at"),
            );
        }
    }
}

/// A desecration tied to a side (its `side`) or to a target (its `bind`)
/// carries `side-omen`, or a Necromancy omen by name, on its first
/// alternative: without one the desecrated modifier may land on either
/// side, and the step's instruction could not say which. A later
/// alternative may be the plain bone, taken when the omen is blocked.
fn check_side_desecration(errors: &mut Errors<'_>, step: &Step) {
    if *step.goal.get_ref() != Goal::Desecrate {
        return;
    }
    if step.side.is_none() && step.side_rule.is_none() && step.bind.is_none() {
        return;
    }
    let Some(first) = step.actions.first() else {
        return;
    };
    let necromancy = first.get_ref().omens.iter().any(|omen| match omen.get_ref().as_str() {
        SIDE_OMEN => true,
        id => catalogue::entry(id)
            .and_then(|e| e.omen)
            .is_some_and(|o| o.fits == catalogue::OmenFits::Desecration && o.side.is_some()),
    });
    if !necromancy {
        let id = step.id.get_ref();
        errors.push(
            first.get_ref().currency.span(),
            format!(
                "step `{id}`: a `desecrate` step with a `side` or `bind` needs `{SIDE_OMEN}` or a Necromancy omen on its first [[step.action]], so the desecrated modifier lands on that side"
            ),
        );
    }
}

/// A step's `say` promises no omen its actions lack: when it names an omen
/// (by its English name, or without the leading "Omen of" where two or more
/// words are left, "Dextral Exaltation"), an action carries that omen; when
/// it mentions an omen at all (the word, or a name), an action carries one.
/// `side-omen` counts as both of its currency's side omens, `greater-omen`
/// as Omen of Greater Exaltation, `lord-omen` as each lord omen.
fn check_say(errors: &mut Errors<'_>, step: &Step) {
    let id = step.id.get_ref();
    let say = step.say.get_ref().to_lowercase();

    let mut carries_one = false;
    let mut carried: Vec<&str> = Vec::new();
    for action in &step.actions {
        let action = action.get_ref();
        let currency = Currency::of(action.currency.get_ref());
        for omen in &action.omens {
            carries_one = true;
            match omen.get_ref().as_str() {
                SIDE_OMEN => {
                    for side in [Side::Prefix, Side::Suffix] {
                        if let Some(e) = currency.and_then(|c| c.side_omen(side)) {
                            carried.push(e.id);
                        }
                    }
                }
                GREATER_OMEN => carried.push(GREATER_EXALTATION),
                LORD_OMEN => carried.extend(LORD_OMENS.iter().map(|(_, omen)| *omen)),
                other => carried.push(other),
            }
        }
    }

    let mut mentions = say
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word == "omen" || word == "omens");
    let mut lacking = false;
    for entry in catalogue::CATALOGUE.iter().filter(|e| e.kind == Kind::Omen) {
        if !omen_phrases(entry.name).iter().any(|p| has_phrase(&say, p)) {
            continue;
        }
        mentions = true;
        if !carried.contains(&entry.id) {
            lacking = true;
            errors.push(
                step.say.span(),
                format!("step `{id}`: `say` names {}, which no action of the step carries", entry.name),
            );
        }
    }
    if mentions && !carries_one && !lacking {
        errors.push(
            step.say.span(),
            format!("step `{id}`: `say` mentions an omen, but no action of the step carries one"),
        );
    }
}

/// The lowercase phrases that name an omen in a step's text: its English
/// name, and the name without "Omen of" (and "the") when two or more words
/// are left. "Light" or "Whittling" alone name nothing.
fn omen_phrases(name: &str) -> Vec<String> {
    let full = name.to_lowercase();
    let mut phrases = vec![full.clone()];
    let short = full.strip_prefix("omen of ").unwrap_or(&full);
    let short = short.strip_prefix("the ").unwrap_or(short);
    if short.split_whitespace().count() >= 2 {
        phrases.push(short.to_string());
    }
    phrases
}

/// Whether `phrase` is in `text` as whole words.
fn has_phrase(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + phrase.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

fn check_action(errors: &mut Errors<'_>, step: &Step, action: &crate::model::Action) {
    let id = step.id.get_ref();
    let goal = *step.goal.get_ref();
    let currency_id = action.currency.get_ref().as_str();
    let currency = Currency::of(currency_id);
    match currency {
        None if catalogue::entry(currency_id).is_some_and(|e| e.kind == Kind::Omen) => errors.push(
            action.currency.span(),
            format!("step `{id}`: `{currency_id}` is an omen, not a currency; list it in `omens`"),
        ),
        None => errors.push(
            action.currency.span(),
            format!("step `{id}`: unknown currency `{currency_id}`"),
        ),
        // Refused on every goal: neither a Sanguar currency's mark nor
        // Bloodstone of Sevira's effect can be read, so no step could say
        // what the item is afterwards.
        Some(Currency::Static(e)) if e.effect == Effect::Mark && e.mark.is_none() => {
            let why = if currency_id == "bloodstone-of-sevira" {
                "no effect text is known for it"
            } else {
                "it marks a modifier to be raised a tier, and its text does not say which modifier it stands for"
            };
            errors.push(
                action.currency.span(),
                format!("step `{id}`: no blueprint may use `{currency_id}`: {why}"),
            );
        }
        Some(Currency::Static(e)) if e.effect == Effect::Mark && !e.effect.serves(goal) => errors.push(
            action.currency.span(),
            format!(
                "step `{id}`: `{currency_id}` leaves a Forgemark or a Bloodmark for the Forgemaster's Bench; only a `mark` or `last-resort` step takes it, not a `{goal}` one"
            ),
        ),
        Some(c) if !c.effect().serves(goal) => errors.push(
            action.currency.span(),
            format!(
                "step `{id}`: `{currency_id}` ({}) cannot meet the `{goal}` goal",
                effect_words(c.effect())
            ),
        ),
        Some(_) => {}
    }

    let mut seen: Vec<&str> = Vec::new();
    let mut sides: Vec<(Side, &str)> = Vec::new();
    for omen in &action.omens {
        let omen_id = omen.get_ref().as_str();
        let span = omen.span();
        if seen.contains(&omen_id) {
            errors.push(span, format!("step `{id}`: `{omen_id}` is named twice on one action"));
            continue;
        }
        seen.push(omen_id);

        if omen_id == GREATER_OMEN {
            let on_an_exalt = matches!(currency, Some(Currency::Static(e)) if EXALTED_ORBS.contains(&e.id));
            // An unknown currency has had its error.
            if currency.is_some() && !on_an_exalt {
                errors.push(
                    span,
                    format!(
                        "step `{id}`: `{GREATER_OMEN}` on `{currency_id}`; it is for an Exalted Orb ({})",
                        EXALTED_ORBS.join(", ")
                    ),
                );
            }
            continue;
        }

        if omen_id == LORD_OMEN {
            // An unknown currency has had its error.
            if currency.is_some() && currency != Some(Currency::Desecrate) {
                errors.push(
                    span,
                    format!("step `{id}`: `{LORD_OMEN}` on `{currency_id}`; it is for `{}`", catalogue::DESECRATE),
                );
            }
            continue;
        }

        if omen_id == SIDE_OMEN {
            if step.bind.is_none() && step.side.is_none() && step.side_rule.is_none() {
                errors.push(
                    span.clone(),
                    format!("step `{id}`: `{SIDE_OMEN}` needs the step's `bind` or `side` to pick a side"),
                );
            }
            if let Some(c) = currency {
                if c.side_omen(Side::Prefix).is_none() && c.side_omen(Side::Suffix).is_none() {
                    errors.push(
                        span,
                        format!("step `{id}`: `{SIDE_OMEN}` on `{currency_id}`, which has no Sinistral or Dextral omen"),
                    );
                }
            }
            continue;
        }

        let Some(entry) = catalogue::entry(omen_id) else {
            errors.push(span, format!("step `{id}`: unknown omen `{omen_id}`"));
            continue;
        };
        let Some(spec) = entry.omen else {
            errors.push(
                span,
                format!("step `{id}`: `{omen_id}` is not an omen; an action has one currency"),
            );
            continue;
        };
        if let Some(c) = currency {
            if !c.takes(&spec) {
                errors.push(
                    span,
                    format!("step `{id}`: `{omen_id}` does not modify `{currency_id}` (it modifies {})", fits_words(spec.fits)),
                );
            }
        }
        if let Some(side) = spec.side {
            sides.push((side, omen_id));
        }
    }
    if sides.iter().any(|(s, _)| *s == Side::Prefix) && sides.iter().any(|(s, _)| *s == Side::Suffix) {
        errors.push(
            action.currency.span(),
            format!("step `{id}`: both a Sinistral and a Dextral omen on one action"),
        );
    }
    if !sides.is_empty() && seen.contains(&SIDE_OMEN) {
        errors.push(
            action.currency.span(),
            format!("step `{id}`: `{SIDE_OMEN}` beside `{}` on one action", sides[0].1),
        );
    }
    if seen.contains(&GREATER_OMEN) && seen.contains(&GREATER_EXALTATION) {
        errors.push(
            action.currency.span(),
            format!("step `{id}`: `{GREATER_OMEN}` beside `{GREATER_EXALTATION}` on one action"),
        );
    }
    if seen.contains(&LORD_OMEN) {
        if let Some((_, lord)) = LORD_OMENS.iter().find(|(_, omen)| seen.contains(omen)) {
            errors.push(
                action.currency.span(),
                format!("step `{id}`: `{LORD_OMEN}` beside `{lord}` on one action"),
            );
        }
    }
}

fn effect_words(effect: catalogue::Effect) -> &'static str {
    use catalogue::Effect::*;
    match effect {
        Transmute => "makes a Normal item Magic",
        Augment => "adds to a Magic item",
        Upgrade => "makes a Magic item Rare",
        Alchemy => "makes an item Rare with four modifiers",
        Add => "adds a modifier",
        Swap => "removes one modifier and adds one",
        Remove => "removes only",
        Convert => "converts modifiers",
        Desecrate => "desecrates",
        Reveal => "reveals",
        RerollValues => "rerolls values only",
        Fracture => "fractures",
        Manual => "is manual",
        Omen => "is an omen",
        Mark => "leaves a Forgemark or a Bloodmark for the Forgemaster's Bench",
        Forge => "is the Forgemaster's Bench, which finishes every Forgemark and Bloodmark",
    }
}

fn fits_words(fits: catalogue::OmenFits) -> String {
    use catalogue::OmenFits::*;
    match fits {
        Currencies(ids) => ids.join(", "),
        SwapEssences => "Perfect and special essences and alloys".to_string(),
        Desecration => "bones and `desecrate`".to_string(),
        Reveal => "`reveal`".to_string(),
        Nothing => "nothing known".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Condition, SideRule};

    #[test]
    fn the_shape_pass_knows_the_models_condition_keys() {
        let start: Vec<&str> = START.iter().map(|f| f.key).collect();
        assert_eq!(start, Condition::START_KEYS);
        let step: Vec<&str> = STEP_CONDITION.iter().map(|f| f.key).collect();
        let both: Vec<&str> = Condition::START_KEYS
            .iter()
            .chain(Condition::STEP_ONLY_KEYS)
            .copied()
            .collect();
        assert_eq!(step, both);
        let guard = STEP.iter().find(|f| f.key == "guard").map(|f| f.ty);
        assert!(matches!(guard, Some(Ty::Table(fields, _)) if std::ptr::eq(fields, STEP_CONDITION)));
    }

    #[test]
    fn a_steps_side_takes_the_sides_then_the_rules() {
        let words: Vec<&str> = Side::NAMES.iter().chain(SideRule::NAMES).copied().collect();
        assert_eq!(words, Step::SIDE_WORDS);
    }

    #[test]
    fn omens_are_named_by_whole_phrases() {
        assert_eq!(omen_phrases("Omen of Light"), ["omen of light"]);
        assert_eq!(omen_phrases("Omen of Dextral Exaltation"), ["omen of dextral exaltation", "dextral exaltation"]);
        assert_eq!(omen_phrases("Omen of the Sovereign"), ["omen of the sovereign"]);
        assert!(has_phrase("exalt (dextral exaltation)", "dextral exaltation"));
        assert!(!has_phrase("sinistral or dextral exaltations", "dextral exaltation"));
        assert!(!has_phrase("omen of lights", "omen of light"));
    }

    #[test]
    fn a_say_names_a_crafted_currency_by_its_capitalised_name() {
        let named = |text: &str| said_crafted(text);
        assert_eq!(
            named("Use an Ancient Potent Liquid Melancholy for the Very Large radius").as_deref(),
            Some("ancient-potent-liquid-melancholy")
        );
        assert_eq!(named("Essence of the Breach, for quality").as_deref(), Some("essence-of-the-breach"));
        assert_eq!(named("Use a Transcendent Alloy").as_deref(), Some("transcendent-alloy"));
        assert_eq!(named("Last, the final liquid: an essence or an alloy"), None);
        assert_eq!(named("Reaver Catalysts up to 40% attack quality"), None);
    }

    #[test]
    fn line_col_counts_characters_from_one() {
        let text = "a = 1\nbé = 2\n";
        assert_eq!(line_col(text, 0), (1, 1));
        assert_eq!(line_col(text, 6), (2, 1));
        // "é" is two bytes: the byte after it is column 3.
        assert_eq!(line_col(text, 9), (2, 3));
    }
}
