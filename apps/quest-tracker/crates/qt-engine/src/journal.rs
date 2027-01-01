//! Per-character quest evidence from the on-screen objective list. Only validated catalogue IDs and counts
//! survive a read. A missing or obscured row never completes a quest.
use crate::QuestData;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// A catalogue entry used only for its title when several stages
    /// share the instruction. Never save it or count it as progress.
    #[serde(skip)]
    pub title_step: Option<String>,
    /// Display context for an unreadable instruction in this visit only.
    /// Neither field establishes a step or goes into a saved character.
    #[serde(skip)]
    pub last_step: Option<String>,
    #[serde(skip)]
    pub visit_area: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<[u32; 2]>,
    // Identical titles with several destinations on the map. The HUD
    // supplies the destination, so the map cannot guess a step number.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub supplies: bool,
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Reading {
    pub act: u32,
    pub map: bool,
    pub top: bool,
    pub active: Vec<Goal>,
    pub completed: BTreeSet<String>,
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    /// A goal read before travelling cannot override newer log signals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    pub act: u32,
    pub active: Vec<Goal>,
    pub steps: BTreeMap<String, String>,
    pub completed: BTreeSet<String>,
    // Persist the last counts for short map objectives, but require
    // fresh evidence before prioritising the list after loading a save.
    #[serde(skip)]
    pub(crate) live: bool,
}

impl Journal {
    pub fn in_area(&self, area: Option<&str>) -> bool {
        self.live && area.is_some() && area == self.area.as_deref() && !self.active.is_empty()
    }
    pub fn empty(&self) -> bool {
        self.active.is_empty() && self.steps.is_empty() && self.completed.is_empty()
    }
    pub fn contains_active(&self, area: Option<&str>, id: &str) -> bool {
        self.in_area(area) && self.active.iter().any(|e| e.id == id)
    }
    pub(crate) fn merge(&mut self, data: &QuestData, frame: &Reading, area: Option<&str>) -> bool {
        if !data.quests.iter().any(|q| q.act == frame.act) {
            return false;
        }
        let valid = |id: &str| data.quest(id).filter(|q| q.act == frame.act);
        let mut next = self.clone();
        if self.area.as_deref() != area {
            next.active.clear();
            next.live = false;
            next.area = area.map(str::to_owned);
        }
        // An explicit empty HUD reading is sent only after sustained
        // absence. Clear the live selection, never claim completion.
        if !frame.map && frame.active.is_empty() {
            if self.active.is_empty() {
                return false;
            }
            self.active.clear();
            return true;
        }
        let mut seen = BTreeSet::new();
        let mut goals = Vec::new();
        if frame.map {
            for id in &frame.completed {
                if valid(id).is_some() {
                    next.completed.insert(id.clone());
                }
            }
        }
        for mut row in frame.active.iter().take(14).cloned() {
            let Some(q) = valid(&row.id) else { continue };
            if !seen.insert(row.id.clone()) || frame.completed.contains(&row.id) {
                continue;
            }
            if row
                .step
                .as_ref()
                .is_some_and(|id| !q.steps.iter().any(|s| s.id == *id))
            {
                continue;
            }
            if row.step.is_some()
                || row.supplies
                || row
                    .title_step
                    .as_ref()
                    .is_some_and(|id| !q.steps.iter().any(|s| s.id == *id))
            {
                row.title_step = None;
            }
            if row.count.is_some_and(|[a, b]| b == 0 || b > 99999 || a > b) {
                row.count = None;
            }
            row.last_step = None;
            if row.visit_area.as_ref().is_some_and(|code| {
                row.step.is_some()
                    || row.title_step.is_some()
                    || row.supplies
                    || row.count.is_some()
                    || Some(code.as_str()) == area
                    || !q.zones.contains(code)
                    || !data.areas.get(code).is_some_and(|a| a.act == frame.act)
            }) {
                row.visit_area = None;
            }
            let prev = next.active.iter().find(|e| e.id == row.id);
            if let Some(prev) = prev {
                if next.live
                    && next.act == frame.act
                    && row.step.is_none()
                    && row.title_step.is_none()
                    && row.count.is_none()
                    && row.visit_area.is_none()
                {
                    if frame.map && row.supplies && prev.visit_area.is_some() {
                        // Scrolling the map shortens a HUD return trip to
                        // "Collect supplies". A fresh HUD or count wins.
                        row = prev.clone();
                    } else if !row.supplies {
                        row.last_step = prev.step.clone().or_else(|| prev.last_step.clone());
                    }
                }
                if row.step.is_none() && frame.map && row.supplies && prev.supplies {
                    row.step = prev.step.clone();
                }
                if row.step == prev.step
                    && row.visit_area == prev.visit_area
                    && row.count.is_none()
                    && frame.map
                {
                    row.count = prev.count;
                }
            }
            if let Some(step) = &row.step {
                next.steps.insert(row.id.clone(), step.clone());
            }
            goals.push(row);
        }
        for row in &goals {
            if !frame.map {
                next.completed.remove(&row.id);
            }
        }
        if !goals.is_empty() && (!frame.map || frame.top) {
            next.act = frame.act;
            // A map view is a scrollable subset. Preserve other live rows
            // from this visit, never a suspended list from an earlier one.
            if frame.map && next.live && self.act == frame.act {
                for g in &next.active {
                    if !goals.iter().any(|r| r.id == g.id) {
                        goals.push(g.clone());
                    }
                }
            }
            next.active = goals;
            next.live = true;
        } else if frame.map && self.act == frame.act {
            for row in goals {
                if let Some(old) = next.active.iter_mut().find(|g| g.id == row.id) {
                    *old = row;
                }
            }
        }
        next.active.retain(|e| !next.completed.contains(&e.id));
        if *self == next || (next.empty() && self.empty()) {
            return false;
        }
        *self = next;
        true
    }
}
