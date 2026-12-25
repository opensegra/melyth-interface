use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::operations::row_operation::{AppWindowOperation, AppWindowOperationName};
use crate::panels::panel_row::RegionLayout;

pub type LayoutBuilder = fn(&AppWindowSnapshot) -> RegionLayout;

pub type PathTable = &'static [(&'static str, &'static str)];

pub type OperationTable = &'static [(&'static str, AppWindowOperationName)];

#[derive(Clone, Copy)]
pub struct FormDefinition {
    pub builder: LayoutBuilder,
    pub tooltips: PathTable,
    pub live_text_paths: &'static [&'static str],
    pub context_popups: PathTable,
    pub double_click_operations: OperationTable,
    pub return_operation: Option<AppWindowOperationName>,
    pub escape_operation: Option<AppWindowOperationName>,
    pub defaults: Option<fn() -> AppWindowSnapshot>,
    pub label_click_operation: Option<AppWindowOperationName>,
    pub search_filter_path: Option<&'static str>,
}

impl FormDefinition {
    pub const fn plain(builder: LayoutBuilder) -> Self {
        Self {
            builder,
            tooltips: &[],
            live_text_paths: &[],
            context_popups: &[],
            double_click_operations: &[],
            return_operation: None,
            escape_operation: None,
            defaults: None,
            label_click_operation: None,
            search_filter_path: None,
        }
    }

    pub const fn with_tooltips(self, tooltips: PathTable) -> Self {
        Self { tooltips, ..self }
    }

    pub const fn with_search_filter(self, search_filter_path: &'static str) -> Self {
        Self { search_filter_path: Some(search_filter_path), ..self }
    }

    pub const fn with_live_text(self, live_text_paths: &'static [&'static str]) -> Self {
        Self { live_text_paths, ..self }
    }

    pub const fn with_context_popups(self, context_popups: PathTable) -> Self {
        Self { context_popups, ..self }
    }

    pub const fn with_double_clicks(self, double_click_operations: OperationTable) -> Self {
        Self { double_click_operations, ..self }
    }

    pub const fn with_keys(self, return_operator: &'static str, escape_operator: &'static str) -> Self {
        Self {
            return_operation: Some(AppWindowOperationName::of(return_operator)),
            escape_operation: Some(AppWindowOperationName::of(escape_operator)),
            ..self
        }
    }

    pub const fn with_defaults(self, defaults: fn() -> AppWindowSnapshot) -> Self {
        Self { defaults: Some(defaults), ..self }
    }

    pub const fn with_label_clicks(self, label_click_operator: &'static str) -> Self {
        Self { label_click_operation: Some(AppWindowOperationName::of(label_click_operator)), ..self }
    }

    pub const fn with_escape(self, escape_operator: &'static str) -> Self {
        Self { escape_operation: Some(AppWindowOperationName::of(escape_operator)), ..self }
    }

    pub fn parse_tooltip(&self, control_id: &str) -> Option<FormTooltip> {
        let exact = self.tooltips.iter().find(|(path, _)| *path == control_id);
        let prefixed = || {
            self.tooltips.iter().find(|(path, _)| {
                path.strip_suffix(TOOLTIP_FAMILY_END).is_some_and(|family| {
                    control_id.strip_prefix(family).is_some_and(|rest| rest.starts_with(TOOLTIP_FAMILY_END))
                })
            })
        };

        exact.or_else(prefixed).map(|(_, tooltip)| FormTooltip(tooltip))
    }

    pub fn parse_context_popup(&self, control_id: &str) -> Option<FormPopupName> {
        self.context_popups
            .iter()
            .find(|(prefix, _)| control_id.starts_with(prefix))
            .map(|(_, popup)| FormPopupName(popup))
    }

    pub fn parse_double_click_operation(&self, control_id: &str) -> Option<AppWindowOperation> {
        self.double_click_operations.iter().find_map(|(control_family, operation)| {
            control_id.strip_prefix(control_family).map(|member| operation.with_argument(member))
        })
    }

    pub fn is_live_text(&self, path: &str) -> bool {
        self.live_text_paths.contains(&path)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormPopupName(pub &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormTooltip(pub &'static str);

pub const PANEL_OPEN_PREFIX: &str = "panel_open.";
pub const TOOLTIP_TEXT_PREFIX: &str = "tooltip.";
pub const TOOLTIP_FAMILY_END: char = '.';
