//! Loading blueprints: the structural check is `ch-blueprint`'s; this adds
//! the data-backed ones (an essence, alloy or liquid emotion id must exist
//! for at least one of the blueprint's classes, and an essence a step binds
//! to must add a modifier a target can name on one) and holds the result.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use ch_blueprint::catalogue::{ConflictValue, Currency, Kind};
use ch_blueprint::{Binding, Blueprint, Checked, Diagnostic};
use ch_item::Item;

use crate::catalogue::data_entries;
use crate::context::{Ctx, Refusal, Target};

/// A blueprint that passed the structural and the data-backed checks.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub checked: Checked,
}

impl Resolved {
    pub fn id(&self) -> &str {
        self.checked.blueprint.id.get_ref()
    }

    pub fn blueprint(&self) -> &Blueprint {
        &self.checked.blueprint
    }

    pub fn path(&self) -> &str {
        &self.checked.path
    }
}

/// Checks that every essence, alloy and liquid emotion id the blueprint
/// names exists in the data of at least one of its classes, and that a step
/// with `bind = "essence"` has one that adds a modifier a target can name on
/// one of them: an essence may add a line that rolls in no other way, which
/// no target can be, and a step with only such essences never binds. Every
/// failure names the id's line and column.
pub fn resolve(checked: Checked) -> Result<Resolved, Vec<Diagnostic>> {
    let blueprint = &checked.blueprint;
    let classes: Vec<_> = blueprint
        .classes
        .get_ref()
        .iter()
        .filter_map(|c| ch_data::class_data_by_name(c.get_ref()))
        .collect();
    let class_names: Vec<&str> = blueprint
        .classes
        .get_ref()
        .iter()
        .map(|c| c.get_ref().as_str())
        .collect();

    let mut errors = Vec::new();
    for step in &blueprint.steps {
        let step = step.get_ref();
        for action in &step.actions {
            let currency = &action.get_ref().currency;
            let id = currency.get_ref().as_str();
            let Some(Currency::DataBacked(shape)) = Currency::of(id) else {
                continue;
            };
            if classes
                .iter()
                .any(|data| !data_entries(data, id).is_empty())
            {
                continue;
            }
            let what = match shape.kind {
                Kind::Alloy => "alloy",
                Kind::Liquid => "liquid emotion",
                _ => "essence",
            };
            errors.push(checked.at(
                currency.span(),
                format!(
                    "step `{}`: no {what} `{id}` in the data of {}",
                    step.id.get_ref(),
                    class_names.join(", ")
                ),
            ));
        }
        if step.bind.as_ref().map(|b| *b.get_ref()) != Some(Binding::Essence) {
            continue;
        }
        let entries: Vec<_> = step
            .actions
            .iter()
            .flat_map(|a| {
                let id = a.get_ref().currency.get_ref();
                classes.iter().flat_map(|data| data_entries(data, id))
            })
            .collect();
        let binds = entries
            .iter()
            .any(|e| e.essence.matches.values().any(Option::is_some));
        if let (Some(first), Some(action), false) = (entries.first(), step.actions.first(), binds) {
            errors.push(checked.at(
                action.get_ref().currency.span(),
                format!(
                    "step `{}`: `bind = \"essence\"` never binds: what {} adds ({}) is no \
                     modifier a target can name on {}",
                    step.id.get_ref(),
                    first.essence.name,
                    first.essence.lines.join(", "),
                    class_names.join(", ")
                ),
            ));
        }
    }
    if errors.is_empty() {
        Ok(Resolved { checked })
    } else {
        Err(errors)
    }
}

/// Reads, checks and resolves one blueprint file.
pub fn check_path(path: &Path) -> Result<Resolved, Vec<Diagnostic>> {
    resolve(ch_blueprint::check_file(path)?)
}

/// The `.toml` files a path names: the file itself, or a folder's
/// `.toml` files (not its subfolders), sorted by name.
pub fn toml_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    if path.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(path)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "toml"))
            .collect();
        files.sort();
        Ok(files)
    } else if path.is_file() {
        Ok(vec![path.to_path_buf()])
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no such file or folder",
        ))
    }
}

/// The blueprints the engine plans with, in load order (the shipped ones
/// sorted by file name), which is the order routes tie-break on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Engine {
    blueprints: Vec<Resolved>,
    /// Conflict values that override the shipped ones; empty in every
    /// engine but a test's ([`Engine::with_conflicts`]).
    conflicts: &'static [ConflictValue],
    /// A mark step may leave a Forgemark; off in every engine but a test's
    /// ([`Engine::with_forgemarks`]).
    forgemarks: bool,
}

impl Engine {
    /// The blueprints embedded from `apps/crafting-helper/blueprints/`.
    pub fn shipped() -> Result<Engine, Vec<Diagnostic>> {
        let mut checked = Vec::new();
        let mut errors = Vec::new();
        for result in ch_blueprint::check_shipped() {
            match result {
                Ok(c) => checked.push(c),
                Err(e) => errors.extend(e),
            }
        }
        let engine = Engine::new(checked);
        match engine {
            Ok(engine) if errors.is_empty() => Ok(engine),
            Ok(_) => Err(errors),
            Err(more) => {
                errors.extend(more);
                Err(errors)
            }
        }
    }

    /// Resolves structurally checked blueprints, in the order given.
    pub fn new(checked: Vec<Checked>) -> Result<Engine, Vec<Diagnostic>> {
        let mut resolved = Vec::new();
        let mut errors = Vec::new();
        for c in checked {
            match resolve(c) {
                Ok(r) => resolved.push(r),
                Err(e) => errors.extend(e),
            }
        }
        match Engine::from_resolved(resolved) {
            Ok(engine) if errors.is_empty() => Ok(engine),
            Ok(_) => Err(errors),
            Err(more) => {
                errors.extend(more);
                Err(errors)
            }
        }
    }

    /// Reads, checks and resolves every `.toml` file the paths name (a
    /// folder's files sorted by name).
    pub fn load(paths: &[PathBuf]) -> Result<Engine, Vec<Diagnostic>> {
        let mut resolved = Vec::new();
        let mut errors = Vec::new();
        for path in paths {
            let files = match toml_files(path) {
                Ok(files) => files,
                Err(e) => {
                    errors.push(Diagnostic {
                        path: path.display().to_string(),
                        line: 1,
                        col: 1,
                        message: e.to_string(),
                    });
                    continue;
                }
            };
            for file in files {
                match check_path(&file) {
                    Ok(r) => resolved.push(r),
                    Err(e) => errors.extend(e),
                }
            }
        }
        match Engine::from_resolved(resolved) {
            Ok(engine) if errors.is_empty() => Ok(engine),
            Ok(_) => Err(errors),
            Err(more) => {
                errors.extend(more);
                Err(errors)
            }
        }
    }

    /// Holds resolved blueprints; two with one id are refused.
    pub fn from_resolved(blueprints: Vec<Resolved>) -> Result<Engine, Vec<Diagnostic>> {
        let mut seen: HashMap<String, String> = HashMap::new();
        let mut errors = Vec::new();
        for r in &blueprints {
            if let Some(first) = seen.get(r.id()) {
                errors.push(r.checked.at(
                    r.blueprint().id.span(),
                    format!("blueprint id `{}` is also the id of {first}", r.id()),
                ));
            } else {
                seen.insert(r.id().to_string(), r.path().to_string());
            }
        }
        if errors.is_empty() {
            Ok(Engine {
                blueprints,
                conflicts: &[],
                forgemarks: false,
            })
        } else {
            Err(errors)
        }
    }

    pub fn blueprints(&self) -> &[Resolved] {
        &self.blueprints
    }

    pub fn blueprint(&self, id: &str) -> Option<&Resolved> {
        self.blueprints.iter().find(|b| b.id() == id)
    }

    /// The same engine planning with `conflicts` over the shipped conflict
    /// values (docs/models/crafting-slots-spec.md, "Swap currency and
    /// modifier conflicts"): a currency's own value, then its kind's, then
    /// the shipped one. For tests only: no setting, blueprint key or
    /// command reaches it, and `tests/conflicts.rs` fails when code outside
    /// the tests calls it.
    pub fn with_conflicts(mut self, conflicts: &'static [ConflictValue]) -> Engine {
        self.conflicts = conflicts;
        self
    }

    pub(crate) fn conflicts(&self) -> &'static [ConflictValue] {
        self.conflicts
    }

    /// The same engine, whose mark steps may leave a Forgemark
    /// (docs/models/crafting-slots-spec.md, "Marks as recovery", "Read
    /// back"). For tests only: how the game copies a Forgemark has not been
    /// measured, so the guide could not read the item after such a step. No
    /// setting, blueprint key or command reaches it, and
    /// `tests/mark_routes.rs` fails when code outside the tests calls it.
    pub fn with_forgemarks(mut self) -> Engine {
        self.forgemarks = true;
        self
    }

    /// The item as the engine plans on it, with the craft's marks switch.
    pub(crate) fn context<'a>(
        &self,
        item: &'a Item,
        targets: &[Target],
        blocked: &'a [String],
        marks: bool,
    ) -> Result<Ctx<'a>, Refusal> {
        Ctx::new(item, targets, blocked, self.conflicts).map(|ctx| ctx.with_marks(marks, self.forgemarks))
    }
}
