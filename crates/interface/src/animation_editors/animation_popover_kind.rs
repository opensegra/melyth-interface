use std::collections::HashMap;
use std::sync::LazyLock;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{
    DOPE_SHEET_FILTERS_POPOVER, DOPE_SHEET_PROPORTIONAL_POPOVER, DOPE_SHEET_SNAPPING_POPOVER, DRIVER_SNAPPING_POPOVER,
    GRAPH_FILTERS_POPOVER, GRAPH_PROPORTIONAL_POPOVER, GRAPH_SNAPPING_POPOVER, MENU_WORD, NLA_FILTERS_POPOVER,
    NLA_SNAPPING_POPOVER, OVERLAYS_POPOVER,
};
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_foundation::names::name_words::words_after;

const DECLARED_WIDTH_UNITS: [(&str, f32); 3] =
    [("DOPESHEET_PT_overlay", 10.0), ("DOPESHEET_PT_proportional_edit", 8.0), ("GRAPH_PT_proportional_edit", 8.0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimationPopover {
    DopeSheetFilters,
    GraphFilters,
    NonlinearFilters,
    DopeSheetSnapping,
    GraphSnapping,
    DriverSnapping,
    NonlinearSnapping,
    DopeSheetProportional,
    GraphProportional,
    DopeSheetOverlays,
}

impl AnimationPopover {
    pub const ALL: [Self; 10] = [
        Self::DopeSheetFilters,
        Self::GraphFilters,
        Self::NonlinearFilters,
        Self::DopeSheetSnapping,
        Self::GraphSnapping,
        Self::DriverSnapping,
        Self::NonlinearSnapping,
        Self::DopeSheetProportional,
        Self::GraphProportional,
        Self::DopeSheetOverlays,
    ];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::DopeSheetFilters => DOPE_SHEET_FILTERS_POPOVER,
            Self::GraphFilters => GRAPH_FILTERS_POPOVER,
            Self::NonlinearFilters => NLA_FILTERS_POPOVER,
            Self::DopeSheetSnapping => DOPE_SHEET_SNAPPING_POPOVER,
            Self::GraphSnapping => GRAPH_SNAPPING_POPOVER,
            Self::DriverSnapping => DRIVER_SNAPPING_POPOVER,
            Self::NonlinearSnapping => NLA_SNAPPING_POPOVER,
            Self::DopeSheetProportional => DOPE_SHEET_PROPORTIONAL_POPOVER,
            Self::GraphProportional => GRAPH_PROPORTIONAL_POPOVER,
            Self::DopeSheetOverlays => OVERLAYS_POPOVER,
        }
    }

    pub fn filters_of(editor: AnimationEditorKind) -> Self {
        match editor {
            AnimationEditorKind::DopeSheet => Self::DopeSheetFilters,
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => Self::GraphFilters,
            AnimationEditorKind::NonlinearAnimation => Self::NonlinearFilters,
        }
    }

    pub fn snapping_of(editor: AnimationEditorKind) -> Self {
        match editor {
            AnimationEditorKind::DopeSheet => Self::DopeSheetSnapping,
            AnimationEditorKind::Graph => Self::GraphSnapping,
            AnimationEditorKind::Drivers => Self::DriverSnapping,
            AnimationEditorKind::NonlinearAnimation => Self::NonlinearSnapping,
        }
    }

    pub fn proportional_of(editor: AnimationEditorKind) -> Self {
        match editor {
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => Self::GraphProportional,
            AnimationEditorKind::DopeSheet | AnimationEditorKind::NonlinearAnimation => Self::DopeSheetProportional,
        }
    }

    pub fn panel_id(self) -> &'static str {
        let control_id = self.control_id();

        words_after(control_id, &[MENU_WORD], '.').unwrap_or(control_id)
    }

    pub fn width_units(self) -> f32 {
        static WIDTHS: LazyLock<HashMap<&'static str, f32>> =
            LazyLock::new(|| DECLARED_WIDTH_UNITS.iter().copied().collect());

        WIDTHS.get(self.panel_id()).copied().unwrap_or_else(|| reference_scale_roots().default_popover_width_units())
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::DopeSheetFilters | Self::GraphFilters | Self::NonlinearFilters => "Filters",
            Self::DopeSheetSnapping | Self::GraphSnapping | Self::DriverSnapping | Self::NonlinearSnapping => {
                "Snapping"
            }
            Self::DopeSheetProportional | Self::GraphProportional => "Proportional Editing",
            Self::DopeSheetOverlays => "Overlays",
        }
    }

    pub fn editor(self) -> AnimationEditorKind {
        match self {
            Self::DopeSheetFilters
            | Self::DopeSheetSnapping
            | Self::DopeSheetProportional
            | Self::DopeSheetOverlays => AnimationEditorKind::DopeSheet,
            Self::GraphFilters | Self::GraphSnapping | Self::GraphProportional => AnimationEditorKind::Graph,
            Self::DriverSnapping => AnimationEditorKind::Drivers,
            Self::NonlinearFilters | Self::NonlinearSnapping => AnimationEditorKind::NonlinearAnimation,
        }
    }

    pub fn searched(self) -> bool {
        matches!(self, Self::DopeSheetFilters | Self::GraphFilters | Self::NonlinearFilters)
    }
}
