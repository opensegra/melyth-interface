use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_editor_icons::{
    ACTION_SLOT_ICON, AUTO_NORMALIZE_ICON, FILTER_ICON, GHOST_CLEAR_ICON, GHOST_CREATE_ICON, HIDE_HIDDEN_ICON,
    MISSING_NLA_ICON, NORMALIZE_ICON, ONLY_ERRORS_ICON, ONLY_SELECTED_ICON, OVERLAY_ICON, PROPORTIONAL_OFF_ICON,
    PROPORTIONAL_ON_ICON, SHOW_HIDDEN_ICON, SNAP_OFF_ICON, SNAP_ON_ICON, pivot_icon_of,
};
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{
    AREA_AUTO_NORMALIZE, AREA_MODE, AREA_NORMALIZE, AREA_ONLY_ERRORS, AREA_ONLY_SELECTED, AREA_ONLY_SLOT_OF_ACTIVE,
    AREA_PIVOT, AREA_SHOW_HIDDEN, AREA_SHOW_MISSING_NLA, AREA_SHOWS_OVERLAYS, AREA_SHOWS_SCENE_STRIP_RANGE,
    ASSIGNED_ACTION, PROPORTIONAL_ACTION, PROPORTIONAL_CURVES, SNAP_DRIVER_KEYS, SNAP_KEYS,
};
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, HeaderFacts};
use crate::animation_editors::editor_painter::EditorPainter;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::{HeaderStrip, arrives_tooltip};
use crate::layout::kept_header::KeptHeader;
use crate::panels::header_bars::{BarField, BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::{BarWidth, RowLook};

const NORMALIZE_WIDTH_UNITS: f32 = 4.5;
const HEADER_REGION: &str = "header";
const POPOVER_PREFIX: &str = "popover.";
const DOPE_SHEET_MODES: [(&str, &str); 6] = [
    ("dope_sheet", "DOPESHEET"),
    ("action", "ACTION"),
    ("shape_key", "SHAPEKEY"),
    ("grease_pencil", "GPENCIL"),
    ("mask", "MASK"),
    ("cache_file", "CACHEFILE"),
];

type ShownValues = HashMap<String, ShownValue>;

fn editor_icon(editor: AnimationEditorKind) -> &'static str {
    match editor {
        AnimationEditorKind::DopeSheet => "ACTION",
        AnimationEditorKind::Graph => "GRAPH",
        AnimationEditorKind::Drivers => "DRIVER",
        AnimationEditorKind::NonlinearAnimation => "NLA",
    }
}

fn bar_space(editor: AnimationEditorKind) -> &'static str {
    match editor {
        AnimationEditorKind::DopeSheet => "dopesheet_editor",
        AnimationEditorKind::Graph | AnimationEditorKind::Drivers => "graph_editor",
        AnimationEditorKind::NonlinearAnimation => "nla_editor",
    }
}

fn area_type(editor: AnimationEditorKind) -> &'static str {
    match editor {
        AnimationEditorKind::DopeSheet => "DOPESHEET_EDITOR",
        AnimationEditorKind::Graph | AnimationEditorKind::Drivers => "GRAPH_EDITOR",
        AnimationEditorKind::NonlinearAnimation => "NLA_EDITOR",
    }
}

pub fn reference_mode(editor: AnimationEditorKind, header: &HeaderFacts) -> &'static str {
    match editor {
        AnimationEditorKind::Graph => "FCURVES",
        AnimationEditorKind::Drivers => "DRIVERS",
        AnimationEditorKind::NonlinearAnimation => "",
        AnimationEditorKind::DopeSheet => DOPE_SHEET_MODES
            .iter()
            .find(|(melyth, _)| *melyth == header.mode)
            .map_or("DOPESHEET", |(_, reference)| reference),
    }
}

fn read_values((editor, shows_menus): (AnimationEditorKind, bool), snapshot: &AnimationEditorsSnapshot) -> ShownValues {
    let header = &snapshot.header;
    let mode = ShownValue::Choice(reference_mode(editor, header).to_owned());
    let has_object = header.action.is_some();
    let has_action = header.action.as_ref().is_some_and(|action| action.current.is_some());
    let pairs = [
        ("SpaceDopeSheetEditor.mode", mode.clone()),
        ("SpaceGraphEditor.mode", mode.clone()),
        ("Space.mode", mode),
        ("Area.type", ShownValue::Choice(area_type(editor).to_owned())),
        ("Area.show_menus", ShownValue::Flag(shows_menus)),
        ("Space.show_markers", ShownValue::Flag(snapshot.display.show_markers)),
        ("context.object", ShownValue::Flag(has_object)),
        ("context.active_object", ShownValue::Flag(has_object)),
        ("context.active_action", ShownValue::Flag(has_action)),
        ("SpaceGraphEditor.use_normalization", ShownValue::Flag(header.normalize)),
        ("SpaceGraphEditor.has_ghost_curves", ShownValue::Flag(header.has_ghosts)),
        ("ToolSettings.use_proportional_action", ShownValue::Flag(header.proportional)),
        ("ToolSettings.use_proportional_fcurve", ShownValue::Flag(header.proportional)),
        ("SpaceDopeSheetOverlay.show_overlays", ShownValue::Flag(header.shows_overlays)),
    ];

    pairs.into_iter().map(|(path, shown)| (path.to_owned(), shown)).collect()
}

fn flag_field(path: &str, icon: &str, tooltip: &str) -> BarField {
    BarField { icon: Some(icon.to_owned()), tooltip: Some(tooltip.to_owned()), ..BarField::bound(path) }
}

fn option_label(options: &[ChoiceOption], chosen: &str) -> Option<String> {
    options.iter().find(|option| option.identifier == chosen).map(|option| option.label.clone())
}

fn bar_fields(header: &HeaderFacts) -> HashMap<String, BarField> {
    let snap_icon = if header.snaps { SNAP_ON_ICON } else { SNAP_OFF_ICON };
    let proportional_icon = if header.proportional { PROPORTIONAL_ON_ICON } else { PROPORTIONAL_OFF_ICON };
    let hidden_icon = if header.show_hidden { SHOW_HIDDEN_ICON } else { HIDE_HIDDEN_ICON };
    let pivot_title = option_label(&header.pivot_options, &header.pivot).unwrap_or_default();
    let mode = BarField {
        label: Some(option_label(&header.mode_options, &header.mode).unwrap_or_else(|| "Dope Sheet".to_owned())),
        options: Some(header.mode_options.clone()),
        tooltip: Some("Editing context being displayed".to_owned()),
        ..BarField::bound(AREA_MODE)
    };
    let pivot = BarField {
        label: Some(String::new()),
        icon: Some(pivot_icon_of(&header.pivot).to_owned()),
        options: Some(header.pivot_options.clone()),
        tooltip: Some(format!("Pivot Point: {pivot_title}")),
        ..BarField::bound(AREA_PIVOT)
    };
    let normalize = BarField {
        label: Some("Normalize".to_owned()),
        look: Some(RowLook::PLAIN.least(BarWidth::Units(NORMALIZE_WIDTH_UNITS))),
        ..flag_field(
            AREA_NORMALIZE,
            NORMALIZE_ICON,
            "Display curves in normalized range from -1 to 1, for easier editing of multiple curves with different ranges",
        )
    };
    let fields = [
        ("SpaceDopeSheetEditor.ui_mode", mode),
        ("SpaceGraphEditor.pivot_point", pivot),
        ("SpaceGraphEditor.use_normalization", normalize),
        (
            "SpaceGraphEditor.use_auto_normalization",
            flag_field(
                AREA_AUTO_NORMALIZE,
                AUTO_NORMALIZE_ICON,
                "Automatically recalculate curve normalization on every curve edit",
            ),
        ),
        (
            "DopeSheet.show_only_slot_of_active_object",
            flag_field(
                AREA_ONLY_SLOT_OF_ACTIVE,
                ACTION_SLOT_ICON,
                "Only show the slot of the active Object. Otherwise show all the Action's Slots",
            ),
        ),
        (
            "DopeSheet.show_only_selected",
            flag_field(
                AREA_ONLY_SELECTED,
                ONLY_SELECTED_ICON,
                "Only include channels relating to selected objects and data",
            ),
        ),
        (
            "DopeSheet.show_hidden",
            flag_field(AREA_SHOW_HIDDEN, hidden_icon, "Include channels from objects/bone that are not visible"),
        ),
        (
            "DopeSheet.show_missing_nla",
            flag_field(
                AREA_SHOW_MISSING_NLA,
                MISSING_NLA_ICON,
                "Include animation data-blocks with no NLA data (NLA editor only)",
            ),
        ),
        (
            "DopeSheet.show_only_errors",
            flag_field(
                AREA_ONLY_ERRORS,
                ONLY_ERRORS_ICON,
                "Only include F-Curves and drivers that are disabled or have errors",
            ),
        ),
        ("ToolSettings.use_snap_anim", flag_field(SNAP_KEYS, snap_icon, "Enable snapping when transforming keyframes")),
        (
            "ToolSettings.use_snap_driver",
            flag_field(SNAP_DRIVER_KEYS, snap_icon, "Enable snapping when transforming keys in the Driver Editor"),
        ),
        (
            "ToolSettings.use_proportional_action",
            flag_field(PROPORTIONAL_ACTION, proportional_icon, "Proportional editing in action editor"),
        ),
        (
            "ToolSettings.use_proportional_fcurve",
            flag_field(PROPORTIONAL_CURVES, proportional_icon, "Proportional editing in F-Curve editor"),
        ),
        ("SpaceDopeSheetOverlay.show_overlays", flag_field(AREA_SHOWS_OVERLAYS, OVERLAY_ICON, "Display overlays")),
    ];

    fields.into_iter().map(|(recorded, field)| (recorded.to_owned(), field)).collect()
}

fn popover(shown: AnimationPopover, icon: Option<&str>, tooltip: &str) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::AnimationPopover(shown),
        icon: icon.map(str::to_owned),
        tooltip: tooltip.to_owned(),
        look: Some(RowLook::PLAIN.menu()),
        label: None,
        enabled: true,
    }
}

const GHOST_CURVES_ARRIVES: &str = "#2758";

fn arriving(operator: OperatorId, title: &str, icon: &str) -> (String, BarOperation) {
    let pressed = BarOperation::Pressed {
        operation: PressedOperation::Arriving { issue: GHOST_CURVES_ARRIVES.to_owned(), label: title.to_owned() },
        icon: Some(icon.to_owned()),
        tooltip: arrives_tooltip(title, GHOST_CURVES_ARRIVES),
        look: None,
        label: None,
        enabled: false,
    };

    (operator.idname().to_owned(), pressed)
}

fn popover_described(shown: AnimationPopover) -> (Option<&'static str>, &'static str) {
    match shown {
        AnimationPopover::DopeSheetFilters | AnimationPopover::GraphFilters | AnimationPopover::NonlinearFilters => {
            (Some(FILTER_ICON), "Filters")
        }
        AnimationPopover::DopeSheetSnapping
        | AnimationPopover::GraphSnapping
        | AnimationPopover::DriverSnapping
        | AnimationPopover::NonlinearSnapping => (None, "Snapping"),
        AnimationPopover::DopeSheetProportional | AnimationPopover::GraphProportional => {
            (None, "Proportional Editing Falloff")
        }
        AnimationPopover::DopeSheetOverlays => (None, "Overlays"),
    }
}

fn bar_operations(editor: AnimationEditorKind, header: &HeaderFacts) -> HashMap<String, BarOperation> {
    let mut operations: HashMap<String, BarOperation> = AnimationPopover::ALL
        .into_iter()
        .map(|shown| {
            let (icon, tooltip) = popover_described(shown);

            (format!("{POPOVER_PREFIX}{}", shown.panel_id()), popover(shown, icon, tooltip))
        })
        .collect();
    let falloff = AnimationPopover::proportional_of(editor);
    let (_, falloff_tooltip) = popover_described(falloff);

    operations.insert("ToolSettings.proportional_edit_falloff".to_owned(), popover(falloff, None, falloff_tooltip));
    operations.extend([
        arriving(OperatorId::GRAPH_GHOST_CURVES_CLEAR, "Clear Ghost Curves", GHOST_CLEAR_ICON),
        arriving(OperatorId::GRAPH_GHOST_CURVES_CREATE, "Create Ghost Curves", GHOST_CREATE_ICON),
    ]);

    if let Some(action) = &header.action {
        let label = if action.current.is_some() { action.current_name.clone() } else { "New".to_owned() };
        let field = BarField {
            label: Some(label),
            options: Some(action.options.clone()),
            tooltip: Some("Action assigned to the active object".to_owned()),
            ..BarField::bound(ASSIGNED_ACTION)
        };

        operations.insert("template.action".to_owned(), BarOperation::Choice { field });
    }

    operations
}

fn shown_values(header: &HeaderFacts) -> ShownValues {
    let flags = [
        (AREA_ONLY_SLOT_OF_ACTIVE, header.only_slot_of_active),
        (AREA_ONLY_SELECTED, header.only_selected),
        (AREA_SHOW_HIDDEN, header.show_hidden),
        (AREA_SHOW_MISSING_NLA, header.show_missing_nla),
        (AREA_ONLY_ERRORS, header.only_errors),
        (SNAP_KEYS, header.snaps),
        (SNAP_DRIVER_KEYS, header.snaps),
        (PROPORTIONAL_ACTION, header.proportional),
        (PROPORTIONAL_CURVES, header.proportional),
        (AREA_SHOWS_OVERLAYS, header.shows_overlays),
        (AREA_SHOWS_SCENE_STRIP_RANGE, header.shows_scene_strip_range),
        (AREA_NORMALIZE, header.normalize),
        (AREA_AUTO_NORMALIZE, header.auto_normalize),
    ];
    let mut shown: ShownValues = flags.into_iter().map(|(path, on)| (path.to_owned(), ShownValue::Flag(on))).collect();

    shown.insert(AREA_MODE.to_owned(), ShownValue::Choice(header.mode.clone()));
    shown.insert(AREA_PIVOT.to_owned(), ShownValue::Choice(header.pivot.clone()));

    if let Some(action) = &header.action {
        shown
            .insert(ASSIGNED_ACTION.to_owned(), action.current.clone().map_or(ShownValue::Missing, ShownValue::Choice));
    }

    shown
}

pub fn header_rows(
    (editor, shows_menus): (AnimationEditorKind, bool),
    snapshot: &AnimationEditorsSnapshot,
) -> (Vec<PanelRow>, ShownValues) {
    let read = read_values((editor, shows_menus), snapshot);
    let fields = bar_fields(&snapshot.header);
    let operations = bar_operations(editor, &snapshot.header);
    let states = PanelStateContext::default();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: editor_icon(editor),
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    (header_bar_rows(bar_space(editor), HEADER_REGION, &values), shown_values(&snapshot.header))
}

pub fn lay_out_header(
    painter: &mut EditorPainter<'_>,
    header_rect: PointRect,
    (editor, shows_menus): (AnimationEditorKind, bool),
    snapshot: &AnimationEditorsSnapshot,
    (kept, strip): (&mut KeptHeader, &mut HeaderStrip),
) {
    if header_rect.height <= 0.0 || header_rect.width <= 0.0 {
        return;
    }

    let (rows, shown_values) = header_rows((editor, shows_menus), snapshot);

    kept.hold_rows(rows, shown_values, painter.theme, painter.atlas);

    let hovered = kept.show_states(painter.states);
    let laid = strip.laid_out_kept(header_rect, kept, hovered.as_deref(), editor.space(), painter.theme, painter.atlas);

    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

#[cfg(test)]
#[path = "header_rows_tests.rs"]
mod header_rows_tests;
