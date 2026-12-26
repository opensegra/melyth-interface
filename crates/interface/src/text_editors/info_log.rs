use std::collections::BTreeSet;

use melyth_actions_core::action_performed::report::ReportLevel;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const INFO_LOG_CAPACITY: usize = 500;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum InfoReportKind {
    Operation,
    Property,
    Debug,
    Info,
    Warning,
    Error,
}

impl InfoReportKind {
    pub fn of_level(level: ReportLevel) -> InfoReportKind {
        match level {
            ReportLevel::Debug => InfoReportKind::Debug,
            ReportLevel::Info => InfoReportKind::Info,
            ReportLevel::Warning => InfoReportKind::Warning,
            ReportLevel::Error => InfoReportKind::Error,
        }
    }

    pub fn banner_icon(self) -> &'static str {
        match self {
            InfoReportKind::Operation => "CHECKMARK",
            InfoReportKind::Property => "OPTIONS",
            InfoReportKind::Debug => "SYSTEM",
            InfoReportKind::Info => "STATUS_INFO_FILLED",
            InfoReportKind::Warning => "STATUS_WARNING_FILLED",
            InfoReportKind::Error => "STATUS_ERROR_FILLED",
        }
    }
}

impl InfoReportKind {
    pub fn icon(self) -> &'static str {
        match self {
            InfoReportKind::Operation => "CHECKMARK",
            InfoReportKind::Property => "OPTIONS",
            InfoReportKind::Debug => "SYSTEM",
            InfoReportKind::Info => "INFO",
            InfoReportKind::Warning => "ERROR",
            InfoReportKind::Error => "CANCEL",
        }
    }
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct InfoReport {
    pub id: i64,
    pub kind: InfoReportKind,
    pub text: String,
}

impl InfoReport {
    pub fn banner_seconds(&self) -> f64 {
        if self.kind == InfoReportKind::Error { 10.0 } else { 5.0 }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum ReportSelectAll {
    Select,
    Deselect,
    Invert,
    Toggle,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum ReportRangeMode {
    Set,
    Add,
    Subtract,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct InfoLog {
    reports: Vec<InfoReport>,
    selected: BTreeSet<i64>,
    banner: Option<InfoReport>,
    next_id: i64,
    #[serde(skip)]
    property_path: String,
    #[serde(skip)]
    property_gesture: Option<u64>,
}

fn listed(words: impl Iterator<Item = String>) -> String {
    format!("({})", words.collect::<Vec<_>>().join(", "))
}

fn flag_word(on: bool) -> String {
    if on { "True" } else { "False" }.to_owned()
}

fn assigned_text(shown: &ShownValue) -> String {
    match shown {
        ShownValue::Flag(on) => flag_word(*on),
        ShownValue::Whole(whole) => whole.to_string(),
        ShownValue::Real(real) => real.to_string(),
        ShownValue::Flags(flags) => listed(flags.iter().map(|on| flag_word(*on))),
        ShownValue::Reals(reals) => listed(reals.iter().map(f64::to_string)),
        ShownValue::Choice(text) | ShownValue::Text(text) => format!("{text:?}"),
        ShownValue::Missing => "None".to_owned(),
    }
}

impl InfoLog {
    pub fn reports(&self) -> &[InfoReport] {
        &self.reports
    }

    pub fn selected(&self) -> &BTreeSet<i64> {
        &self.selected
    }

    pub fn banner(&self) -> Option<&InfoReport> {
        self.banner.as_ref()
    }

    pub fn record(&mut self, kind: InfoReportKind, text: &str) {
        let report = InfoReport { id: self.next_id, kind, text: text.to_owned() };

        self.reports.push(report.clone());
        if !matches!(kind, InfoReportKind::Operation | InfoReportKind::Property | InfoReportKind::Debug) {
            self.banner = Some(report);
        }

        self.next_id += 1;

        if self.reports.len() > INFO_LOG_CAPACITY {
            let dropped: Vec<i64> =
                self.reports.drain(..self.reports.len() - INFO_LOG_CAPACITY).map(|report| report.id).collect();

            for id in dropped {
                self.selected.remove(&id);
            }
        }
    }

    pub fn record_property(&mut self, path: &str, shown: &ShownValue, gesture: Option<u64>) {
        let text = format!("{path} = {}", assigned_text(shown));

        if gesture.is_some()
            && gesture == self.property_gesture
            && path == self.property_path
            && let Some(last) = self.reports.last_mut().filter(|last| last.kind == InfoReportKind::Property)
        {
            last.text = text;
            return;
        }

        self.record(InfoReportKind::Property, &text);
        path.clone_into(&mut self.property_path);
        self.property_gesture = gesture;
    }

    pub fn pick(&mut self, id: Option<i64>, extend: bool) {
        let Some(id) = id else { return };
        if self.reports.binary_search_by_key(&id, |report| report.id).is_err() {
            return;
        }

        if !extend {
            self.selected.clear();
        }

        if !self.selected.remove(&id) {
            self.selected.insert(id);
        }
    }

    pub fn select_range(&mut self, start: Option<i64>, end: Option<i64>, mode: ReportRangeMode) {
        let Some(first) = self.reports.first().map(|report| report.id) else { return };
        let Some(last) = self.reports.last().map(|report| report.id) else { return };

        let low = start.unwrap_or(first).min(end.unwrap_or(last));
        let high = start.unwrap_or(first).max(end.unwrap_or(last));
        let range: BTreeSet<i64> =
            self.reports.iter().map(|report| report.id).filter(|id| (low..=high).contains(id)).collect();

        match mode {
            ReportRangeMode::Set => self.selected = range,
            ReportRangeMode::Add => self.selected.extend(range),
            ReportRangeMode::Subtract => self.selected.retain(|id| !range.contains(id)),
        }
    }

    pub fn select_all(&mut self, action: ReportSelectAll) {
        let all: BTreeSet<i64> = self.reports.iter().map(|report| report.id).collect();

        self.selected = match action {
            ReportSelectAll::Select => all,
            ReportSelectAll::Deselect => BTreeSet::new(),
            ReportSelectAll::Invert => all.difference(&self.selected).copied().collect(),
            ReportSelectAll::Toggle => {
                if self.selected.is_empty() {
                    all
                } else {
                    BTreeSet::new()
                }
            }
        };
    }

    pub fn delete_selected(&mut self) {
        let selected = std::mem::take(&mut self.selected);

        self.reports.retain(|report| !selected.contains(&report.id));
    }

    pub fn selected_text(&self) -> String {
        self.reports
            .iter()
            .filter(|report| self.selected.contains(&report.id))
            .map(|report| format!("{}\n", report.text))
            .collect()
    }

    pub fn step_text(
        (previous_epoch, previous_steps): (u64, u64),
        (epoch, steps): (u64, u64),
        undo: Option<&str>,
        undo_by: Option<&str>,
    ) -> Option<String> {
        let label = undo?;

        if epoch != previous_epoch || steps <= previous_steps {
            return None;
        }

        Some(match undo_by {
            Some(client) => format!("{label} — by {client}"),
            None => label.to_owned(),
        })
    }

    pub fn record_steps(&mut self, previous: (u64, u64), now: (u64, u64), undo: Option<&str>, undo_by: Option<&str>) {
        let Some(text) = Self::step_text(previous, now, undo, undo_by) else { return };

        self.record(InfoReportKind::Operation, &text);
    }

    pub fn remove_all(&mut self) {
        self.reports.clear();
        self.selected.clear();
    }
}
