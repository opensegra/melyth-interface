use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_controls::{
    ISLAND_ICON, ImageEditorPress, MESH_EDGE_ICON, MESH_FACE_ICON, MESH_VERTEX_ICON, PIVOT_POINT, PROPORTIONAL_EDIT,
    PROPORTIONAL_OFF_ICON, PROPORTIONAL_ON_ICON, SELECT_ISLAND, SNAP_GRID_ICON, SNAP_INCREMENT_ICON, SNAP_OFF_ICON,
    SNAP_ON_ICON, SNAP_VERTEX_ICON, STICKY_ICON, STICKY_SELECT, SYNC_SELECT, SYNC_SELECT_ICON, USE_SNAP, UV_EDGE_ICON,
    UV_FACE_ICON, UV_MAP, UV_MAP_ICON, UV_SELECT_MODE, UV_VERTEX_ICON,
};
use crate::image_editor::image_editor_snapshot::{UvSelectModeShown, UvStickyShown, UvToolsShown};
use crate::layout::header_strip::offered_choice;
use crate::panels::header_bars::{BarField, BarOperation, icon_keyed};
use crate::panels::row_look::RowLook;

const UV_SELECT_OPERATOR: &str = "uv.select_mode";
const EDIT_MODE_TEMPLATE: &str = "template.edit_mode_selection";
const RECORDED_UV_ICONS: [&str; 3] = ["UV_VERTEXSEL", "UV_EDGESEL", "UV_FACESEL"];
const EDIT_MODE_PARTS: [&str; 3] = ["VERTEXSEL", "EDGESEL", "FACESEL"];

fn uv_mode_icon(mode: UvSelectModeShown) -> &'static str {
    match mode {
        UvSelectModeShown::Vertex => UV_VERTEX_ICON,
        UvSelectModeShown::Edge => UV_EDGE_ICON,
        UvSelectModeShown::Face => UV_FACE_ICON,
    }
}

fn mesh_mode_icon(mode: UvSelectModeShown) -> &'static str {
    match mode {
        UvSelectModeShown::Vertex => MESH_VERTEX_ICON,
        UvSelectModeShown::Edge => MESH_EDGE_ICON,
        UvSelectModeShown::Face => MESH_FACE_ICON,
    }
}

fn mode_title(mode: UvSelectModeShown) -> &'static str {
    match mode {
        UvSelectModeShown::Vertex => "Vertex",
        UvSelectModeShown::Edge => "Edge",
        UvSelectModeShown::Face => "Face",
    }
}

fn sticky_options() -> Vec<ChoiceOption> {
    UvStickyShown::ALL.iter().map(|sticky| offered_choice(sticky.identifier(), sticky.title(), None)).collect()
}

fn uv_map_options(tools: &UvToolsShown) -> Vec<ChoiceOption> {
    tools.uv_maps.iter().map(|name| offered_choice(name, name, Some(UV_MAP_ICON))).collect()
}

fn chosen_icon(options: &[ChoiceOption], chosen: &str) -> String {
    options.iter().find(|option| option.identifier == chosen).and_then(|option| option.icon.clone()).unwrap_or_default()
}

fn snap_element_icon(tools: &UvToolsShown) -> Option<&'static str> {
    let elements = [
        (tools.snap_increment, SNAP_INCREMENT_ICON),
        (tools.snap_grid, SNAP_GRID_ICON),
        (tools.snap_vertex, SNAP_VERTEX_ICON),
    ];
    let mut chosen = elements.iter().filter(|(on, _)| *on).map(|(_, icon)| *icon);

    match (chosen.next(), chosen.next()) {
        (Some(icon), None) => Some(icon),
        (None, _) => Some(SNAP_INCREMENT_ICON),
        _ => None,
    }
}

fn described(path: &str, icon: &str, tooltip: &str) -> BarField {
    BarField {
        label: Some(String::new()),
        icon: Some(icon.to_owned()),
        tooltip: Some(tooltip.to_owned()),
        ..BarField::bound(path)
    }
}

fn menu_press(press: ImageEditorPress, icon: Option<&str>, tooltip: &str) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::ImagePress(press),
        icon: icon.map(str::to_owned),
        tooltip: tooltip.to_owned(),
        look: Some(RowLook::PLAIN.menu()),
        label: None,
        enabled: true,
    }
}

pub fn uv_fields(tools: &UvToolsShown, pivot_tooltip: &str) -> Vec<(String, BarField)> {
    let pivot_icon = chosen_icon(&tools.pivot_options, &tools.pivot);
    let snap_icon = if tools.use_snap { SNAP_ON_ICON } else { SNAP_OFF_ICON };
    let proportional_icon = if tools.proportional { PROPORTIONAL_ON_ICON } else { PROPORTIONAL_OFF_ICON };
    let active_map = tools.active_uv_map.clone().or_else(|| tools.uv_maps.first().cloned()).unwrap_or_default();
    let fields = [
        (
            "ToolSettings.use_uv_select_sync",
            described(SYNC_SELECT, SYNC_SELECT_ICON, "UV Sync Selection: keep the UV and mesh selection in sync"),
        ),
        (
            "ToolSettings.use_uv_select_island",
            described(
                SELECT_ISLAND,
                ISLAND_ICON,
                "UV Island Selection: picks and region selections take whole islands",
            ),
        ),
        (
            "ToolSettings.uv_sticky_select_mode",
            BarField {
                options: Some(sticky_options()),
                ..described(
                    STICKY_SELECT,
                    STICKY_ICON,
                    "Sticky Selection Mode: how a pick extends to corners of the same vertex",
                )
            },
        ),
        (
            "SpaceImageEditor.pivot_point",
            BarField {
                options: Some(tools.pivot_options.clone()),
                ..described(PIVOT_POINT, &pivot_icon, pivot_tooltip)
            },
        ),
        (
            "ToolSettings.use_snap_uv",
            described(
                USE_SNAP,
                snap_icon,
                "Snap: moves, turns and scales in the UV Editor snap while dragging. Hold Control to swap",
            ),
        ),
        (
            "ToolSettings.use_proportional_edit",
            described(
                PROPORTIONAL_EDIT,
                proportional_icon,
                "Proportional Editing: transforms also move nearby unselected UVs, fading with distance",
            ),
        ),
        (
            "UVLoopLayers.active",
            BarField {
                label: Some(active_map),
                options: Some(uv_map_options(tools)),
                control: Some(PropertyControl::Choice { options: Vec::new(), expanded: false }),
                enabled: !tools.uv_maps.is_empty(),
                ..described(UV_MAP, UV_MAP_ICON, "UV Map: the active UV map the UV Editor shows and edits")
            },
        ),
    ];

    fields.into_iter().map(|(recorded, field)| (recorded.to_owned(), field)).collect()
}

fn uv_select_mode_button(mode: UvSelectModeShown) -> BarOperation {
    let option = offered_choice(mode.identifier(), mode_title(mode), Some(uv_mode_icon(mode)));
    let field = BarField {
        control: Some(PropertyControl::Choice { options: Vec::new(), expanded: true }),
        options: Some(vec![option]),
        ..described(UV_SELECT_MODE, uv_mode_icon(mode), "UV select mode")
    };

    BarOperation::Choice { field }
}

fn mesh_select_mode_button(mode: UvSelectModeShown, on: bool) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::ImagePress(ImageEditorPress::MeshSelectMode(mode)),
        icon: Some(mesh_mode_icon(mode).to_owned()),
        tooltip: "Mesh select mode, shared with the 3D view while UV Sync Selection is on".to_owned(),
        look: Some(RowLook::PLAIN.pressed(on)),
        label: None,
        enabled: true,
    }
}

pub fn uv_operations(tools: &UvToolsShown) -> Vec<(String, BarOperation)> {
    let falloff_icon = chosen_icon(&tools.falloff_options, &tools.proportional_falloff);
    let snap_icon = snap_element_icon(tools);
    let mut operations: Vec<(String, BarOperation)> = UvSelectModeShown::ALL
        .iter()
        .zip(RECORDED_UV_ICONS)
        .map(|(mode, recorded)| (icon_keyed(UV_SELECT_OPERATOR, recorded), uv_select_mode_button(*mode)))
        .collect();

    operations.extend(UvSelectModeShown::ALL.iter().zip(EDIT_MODE_PARTS).enumerate().map(|(index, (mode, part))| {
        (icon_keyed(EDIT_MODE_TEMPLATE, part), mesh_select_mode_button(*mode, tools.mesh_select_modes[index]))
    }));
    operations.extend([
        (
            "popover.IMAGE_PT_snapping".to_owned(),
            menu_press(
                ImageEditorPress::SnapMenu,
                snap_icon,
                "Snapping: what UV transforms snap to, from which point, and for which transforms",
            ),
        ),
        (
            "ToolSettings.proportional_edit_falloff".to_owned(),
            menu_press(
                ImageEditorPress::ProportionalMenu,
                Some(&falloff_icon),
                "Proportional falloff and Connected Only",
            ),
        ),
    ]);

    operations
}

pub fn uv_shown(tools: &UvToolsShown, shown: &mut HashMap<String, ShownValue>) {
    let active_map = tools.active_uv_map.clone().or_else(|| tools.uv_maps.first().cloned()).unwrap_or_default();

    shown.insert(SYNC_SELECT.to_owned(), ShownValue::Flag(tools.sync_select));
    shown.insert(SELECT_ISLAND.to_owned(), ShownValue::Flag(tools.select_island));
    shown.insert(STICKY_SELECT.to_owned(), ShownValue::Choice(tools.sticky.identifier().to_owned()));
    shown.insert(UV_SELECT_MODE.to_owned(), ShownValue::Choice(tools.select_mode.identifier().to_owned()));
    shown.insert(PIVOT_POINT.to_owned(), ShownValue::Choice(tools.pivot.clone()));
    shown.insert(USE_SNAP.to_owned(), ShownValue::Flag(tools.use_snap));
    shown.insert(PROPORTIONAL_EDIT.to_owned(), ShownValue::Flag(tools.proportional));
    shown.insert(UV_MAP.to_owned(), ShownValue::Choice(active_map));
}
