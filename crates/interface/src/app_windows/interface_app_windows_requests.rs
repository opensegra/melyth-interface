use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::app_windows::preferences_pages::interface_page_choices::{InterfacePageChoices, interface_page_choices};
use crate::app_windows::preferences_pages::keymap_page_words::{
    KeymapPageWords, bound_operation_label, keymap_page_words, press_a_key_for, shortcut_kind_label,
};
use crate::app_windows::shell_design::{ShellDesignNumbers, shell_design_numbers};
use crate::app_windows::shell_menu_words::{
    ShellMenuWords, arrives_with, arriving_row, chosen_menu_path, connection_status, menu_path, operator_tooltip,
    part_follows, part_layer, searched_menu_placeholder, shell_menu_words, suggested_parts,
};
use crate::app_windows::status_bar_toggles::{StatusBarToggle, shown_status_bar_toggles};
use crate::app_windows::system_report_words::{
    MemoryReportParts, SystemReportWords, host_report_lines, memory_statistics_report, redraw_timer_report,
    system_report_words, unused_editor_settings_report,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum InterfaceAppWindowsRequest {
    StatusBarTogglesShown,
    ShellDesignNumbersAll,
    ShellMenuWordsAll,
    ShellMenuWordsSearchedMenuPlaceholder {
        menu: String,
    },
    ShellMenuWordsArrivesWith {
        arrives: String,
    },
    ShellMenuWordsArrivingRow {
        title: String,
        arrives: String,
    },
    ShellMenuWordsMenuPath {
        path: String,
        title: String,
    },
    ShellMenuWordsChosenMenuPath {
        path: String,
        title: String,
        choice: String,
    },
    ShellMenuWordsOperatorTooltip {
        id: String,
    },
    ShellMenuWordsSuggestedParts {
        client: String,
        parts: u32,
    },
    ShellMenuWordsPartLayer {
        layer: i64,
    },
    ShellMenuWordsPartFollows {
        followed: String,
    },
    ShellMenuWordsConnectionStatus {
        disconnected: bool,
        connected: bool,
    },
    KeymapPageWordsAll,
    InterfacePageChoicesAll,
    SystemReportWordsAll,
    SystemReportWordsMemoryStatisticsReport {
        parts: MemoryReportParts,
    },
    SystemReportWordsRedrawTimerReport {
        title: String,
        iterations: u32,
        average_milliseconds: f64,
        each: Vec<f64>,
    },
    SystemReportWordsUnusedEditorSettingsReport {
        removed: u64,
    },
    SystemReportWordsHostReportLines {
        system: String,
        hardware: String,
        graphics: String,
        memory_bytes: u64,
        project: String,
    },
    KeymapPageWordsShortcutKindLabel {
        is_double_tap: bool,
    },
    KeymapPageWordsBoundOperationLabel {
        operation: String,
    },
    KeymapPageWordsPressAKeyFor {
        title: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum InterfaceAppWindowsReply {
    StatusBarTogglesShown(Vec<StatusBarToggle>),
    ShellDesignNumbersAll(Box<ShellDesignNumbers>),
    ShellMenuWordsAll(Box<ShellMenuWords>),
    ShellMenuWordsSearchedMenuPlaceholder(String),
    ShellMenuWordsArrivesWith(String),
    ShellMenuWordsArrivingRow(String),
    ShellMenuWordsMenuPath(String),
    ShellMenuWordsChosenMenuPath(String),
    ShellMenuWordsOperatorTooltip(String),
    ShellMenuWordsSuggestedParts(String),
    ShellMenuWordsPartLayer(String),
    ShellMenuWordsPartFollows(String),
    ShellMenuWordsConnectionStatus(String),
    KeymapPageWordsAll(Box<KeymapPageWords>),
    InterfacePageChoicesAll(Box<InterfacePageChoices>),
    SystemReportWordsAll(Box<SystemReportWords>),
    SystemReportWordsMemoryStatisticsReport(String),
    SystemReportWordsRedrawTimerReport(String),
    SystemReportWordsUnusedEditorSettingsReport(String),
    SystemReportWordsHostReportLines(Vec<String>),
    KeymapPageWordsShortcutKindLabel(String),
    KeymapPageWordsBoundOperationLabel(String),
    KeymapPageWordsPressAKeyFor(String),
}

pub fn answer_interface_app_windows_request(request: InterfaceAppWindowsRequest) -> InterfaceAppWindowsReply {
    match request {
        InterfaceAppWindowsRequest::StatusBarTogglesShown => {
            InterfaceAppWindowsReply::StatusBarTogglesShown(shown_status_bar_toggles())
        }
        InterfaceAppWindowsRequest::ShellDesignNumbersAll => {
            InterfaceAppWindowsReply::ShellDesignNumbersAll(Box::new(shell_design_numbers()))
        }
        InterfaceAppWindowsRequest::SystemReportWordsAll => {
            InterfaceAppWindowsReply::SystemReportWordsAll(Box::new(system_report_words()))
        }
        InterfaceAppWindowsRequest::SystemReportWordsMemoryStatisticsReport { parts } => {
            InterfaceAppWindowsReply::SystemReportWordsMemoryStatisticsReport(memory_statistics_report(parts))
        }
        InterfaceAppWindowsRequest::SystemReportWordsRedrawTimerReport {
            title,
            iterations,
            average_milliseconds,
            each,
        } => InterfaceAppWindowsReply::SystemReportWordsRedrawTimerReport(redraw_timer_report(
            &title,
            iterations,
            average_milliseconds,
            each,
        )),
        InterfaceAppWindowsRequest::SystemReportWordsUnusedEditorSettingsReport { removed } => {
            InterfaceAppWindowsReply::SystemReportWordsUnusedEditorSettingsReport(unused_editor_settings_report(
                removed,
            ))
        }
        InterfaceAppWindowsRequest::SystemReportWordsHostReportLines {
            system,
            hardware,
            graphics,
            memory_bytes,
            project,
        } => InterfaceAppWindowsReply::SystemReportWordsHostReportLines(host_report_lines(
            &system,
            &hardware,
            &graphics,
            memory_bytes,
            &project,
        )),
        InterfaceAppWindowsRequest::ShellMenuWordsAll => {
            InterfaceAppWindowsReply::ShellMenuWordsAll(Box::new(shell_menu_words()))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsSearchedMenuPlaceholder { menu } => {
            InterfaceAppWindowsReply::ShellMenuWordsSearchedMenuPlaceholder(searched_menu_placeholder(&menu))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsArrivesWith { arrives } => {
            InterfaceAppWindowsReply::ShellMenuWordsArrivesWith(arrives_with(&arrives))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsArrivingRow { title, arrives } => {
            InterfaceAppWindowsReply::ShellMenuWordsArrivingRow(arriving_row(&title, &arrives))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsMenuPath { path, title } => {
            InterfaceAppWindowsReply::ShellMenuWordsMenuPath(menu_path(&path, &title))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsChosenMenuPath { path, title, choice } => {
            InterfaceAppWindowsReply::ShellMenuWordsChosenMenuPath(chosen_menu_path(&path, &title, &choice))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsOperatorTooltip { id } => {
            InterfaceAppWindowsReply::ShellMenuWordsOperatorTooltip(operator_tooltip(&id))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsSuggestedParts { client, parts } => {
            InterfaceAppWindowsReply::ShellMenuWordsSuggestedParts(suggested_parts(&client, parts))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsPartLayer { layer } => {
            InterfaceAppWindowsReply::ShellMenuWordsPartLayer(part_layer(layer))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsPartFollows { followed } => {
            InterfaceAppWindowsReply::ShellMenuWordsPartFollows(part_follows(&followed))
        }
        InterfaceAppWindowsRequest::ShellMenuWordsConnectionStatus { disconnected, connected } => {
            InterfaceAppWindowsReply::ShellMenuWordsConnectionStatus(connection_status(disconnected, connected))
        }
        InterfaceAppWindowsRequest::InterfacePageChoicesAll => {
            InterfaceAppWindowsReply::InterfacePageChoicesAll(Box::new(interface_page_choices()))
        }
        InterfaceAppWindowsRequest::KeymapPageWordsAll => {
            InterfaceAppWindowsReply::KeymapPageWordsAll(Box::new(keymap_page_words()))
        }
        InterfaceAppWindowsRequest::KeymapPageWordsShortcutKindLabel { is_double_tap } => {
            InterfaceAppWindowsReply::KeymapPageWordsShortcutKindLabel(shortcut_kind_label(is_double_tap))
        }
        InterfaceAppWindowsRequest::KeymapPageWordsBoundOperationLabel { operation } => {
            InterfaceAppWindowsReply::KeymapPageWordsBoundOperationLabel(bound_operation_label(&operation))
        }
        InterfaceAppWindowsRequest::KeymapPageWordsPressAKeyFor { title } => {
            InterfaceAppWindowsReply::KeymapPageWordsPressAKeyFor(press_a_key_for(&title))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_area_answers_the_status_bar_rows() {
        let answered = answer_interface_app_windows_request(InterfaceAppWindowsRequest::StatusBarTogglesShown);

        assert_eq!(answered, InterfaceAppWindowsReply::StatusBarTogglesShown(shown_status_bar_toggles()));
    }

    #[test]
    fn the_area_answers_the_numbers_the_shell_draws_with() {
        let answered = answer_interface_app_windows_request(InterfaceAppWindowsRequest::ShellDesignNumbersAll);

        assert_eq!(answered, InterfaceAppWindowsReply::ShellDesignNumbersAll(Box::new(shell_design_numbers())));
    }
}
