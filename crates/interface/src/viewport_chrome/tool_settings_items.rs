use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::{BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::{BarWidth, RowLook};
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::{HEADER_READOUT_FORM, form_panel};
use crate::viewport_chrome::chrome_header_rows::{
    ChromeHeaderRows, ChromePress, PopoverPress, chrome_pressed, popover_pressed, recorded_popover_key,
};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::curves_tool_header::curves_brush_popovers;
use crate::viewport_chrome::header_layout::{VIEWPORT_SPACE, context_mode_of};
use crate::viewport_chrome::header_transform_controls::flip_command;
use crate::viewport_chrome::stroke_header_controls::{STROKE_MULTI_FRAME_PATH, stroke_header_operations};
use crate::viewport_chrome::stroke_tool_header::STROKE_COLOR_MODE_PATH;
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::tool_header_items::{
    HeaderFlag, MIRROR_AXIS_SCALE_X, active_tool_settings, aligned, flag_pressed, live_tool_settings,
};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::object_path;
use crate::viewport_chrome::viewport_popup::{brush_popups_of, mode_popups_of, stroke_popups_of, symmetry_popup_of};
use crate::viewport_chrome::viewport_popup_kind::{
    SCULPT_DYNTOPO, STROKE_COLOR, STROKE_MATERIALS, STROKE_THICKNESS, STROKE_WEIGHT_OPTIONS, ViewportPopup,
};

pub const VIEWPORT_TOOL_HEADER_REGION: &str = "tool_header";

const VIEW3D_ICON: &str = "VIEW3D";
const READOUT_PANEL: &str = "header_readout";
const READOUT_TEXT_KEY: &str = "header.readout";
const BRUSH_SELECTOR_ICON: &str = "BRUSH_DATA";
const BRUSH_SELECTOR_LEAST_WIDTH_POINTS: f32 = 140.0;
const SYMMETRY_ARROW_WIDTH_POINTS: f32 = 20.0;
const SYMMETRY_KEY_SUFFIX: &str = "_for_topbar";
const CHECKBOX_ON_ICON: &str = "CHECKBOX_HLT";
const CHECKBOX_OFF_ICON: &str = "CHECKBOX_DEHLT";
const CHECKBOX_WIDTH_POINTS: f32 = 22.0;
const DYNTOPO_TOOLTIP: &str = "Dynamic Topology Toggle";
const MESH_MIRROR_TOOLTIP: &str = "Mesh Symmetry: mirror the left and right sides of the mesh";
const MIRROR_AXES: [(&str, &str); 3] = [("x", "X"), ("y", "Y"), ("z", "Z")];

fn brush_shelf_of(mode: ChromeMode) -> Option<&'static str> {
    match mode {
        ChromeMode::Sculpt => Some("view3d_ast_brush_sculpt"),
        ChromeMode::TexturePaint => Some("view3d_ast_brush_texture_paint"),
        ChromeMode::VertexPaint => Some("view3d_ast_brush_vertex_paint"),
        ChromeMode::WeightPaint => Some("view3d_ast_brush_weight_paint"),
        ChromeMode::SculptCurves => Some("view3d_ast_brush_sculpt_curves"),
        ChromeMode::SculptGreasePencil => Some("view3d_ast_brush_gpencil_sculpt"),
        ChromeMode::PaintGreasePencil => Some("view3d_ast_brush_gpencil_paint"),
        ChromeMode::WeightGreasePencil => Some("view3d_ast_brush_gpencil_weight"),
        ChromeMode::VertexGreasePencil => Some("view3d_ast_brush_gpencil_vertex"),
        ChromeMode::Object | ChromeMode::Edit | ChromeMode::Pose | ChromeMode::ParticleEdit => None,
    }
}

fn brush_selector(snapshot: &ViewportChromeSnapshot) -> Option<BarOperation> {
    let name = snapshot.panels.tool_header.brush_name.as_deref()?;
    let shelf = brush_shelf_of(snapshot.mode)?;

    if !snapshot.active_tool_uses_brushes() {
        return None;
    }

    let shelf_choice = OperatorChoice::of_parts(vec![ChoicePart::Text(shelf.to_owned())]);

    Some(chrome_pressed(ChromePress {
        operation: PressedOperation::of_choice(OperatorId::WM_CALL_ASSET_SHELF_POPOVER, shelf_choice),
        label: Some(name),
        icon: Some(BRUSH_SELECTOR_ICON),
        tooltip: name,
        look: RowLook::PLAIN.least(BarWidth::Points(BRUSH_SELECTOR_LEAST_WIDTH_POINTS)).with_arrow().menu(),
    }))
}

fn labelled_popover(popup: TablePopup, label: &str) -> BarOperation {
    popover_pressed(
        ViewportPopup::Table(popup),
        PopoverPress { label: Some(label), icon: None, tooltip: label, look: RowLook::PLAIN.flat() },
    )
}

fn titled_popover(popup: TablePopup) -> BarOperation {
    labelled_popover(popup, popup.title)
}

fn curves_popovers(snapshot: &ViewportChromeSnapshot) -> Vec<BarOperation> {
    let popovers = snapshot.panels.tool_header.curves_brush_type.map(curves_brush_popovers).unwrap_or_default();

    popovers.into_iter().map(|(popup, label)| labelled_popover(popup, label)).collect()
}

fn stroke_popovers(snapshot: &ViewportChromeSnapshot) -> Vec<BarOperation> {
    if !snapshot.active_tool_uses_brushes() {
        return Vec::new();
    }

    let paints_color = matches!(
        snapshot.panels.value(STROKE_COLOR_MODE_PATH),
        ShownValue::Choice(color_mode) if color_mode == "VERTEXCOLOR"
    );
    let popups = match (snapshot.mode, snapshot.panels.tool_header.stroke_brush_type.as_deref()) {
        (ChromeMode::PaintGreasePencil, Some("DRAW" | "FILL")) => [
            Some(STROKE_MATERIALS),
            paints_color.then_some(STROKE_COLOR),
            snapshot.active_tool_draws_stroke_shape().then_some(STROKE_THICKNESS),
        ],
        (ChromeMode::WeightGreasePencil, Some(_)) => [Some(STROKE_WEIGHT_OPTIONS), None, None],
        (ChromeMode::VertexGreasePencil, Some("DRAW" | "REPLACE")) => [Some(STROKE_COLOR), None, None],
        _ => [None; 3],
    };

    popups.into_iter().flatten().map(titled_popover).collect()
}

fn dyntopo_checkbox(on: bool) -> BarOperation {
    flag_pressed(HeaderFlag {
        label: "",
        tooltip: DYNTOPO_TOOLTIP,
        icon: Some(if on { CHECKBOX_ON_ICON } else { CHECKBOX_OFF_ICON }),
        on,
        operation: ChromeCommand::ToggleDynamicTopology.into(),
        width_points: Some(CHECKBOX_WIDTH_POINTS),
        scale_x: None,
    })
}

fn popover_group(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    if matches!(snapshot.mode, ChromeMode::Object | ChromeMode::Edit) {
        let popup = ViewportPopup::ToolOptions;
        let press = PopoverPress {
            label: Some(popup.title()),
            icon: None,
            tooltip: popup.title(),
            look: RowLook::PLAIN.flat(),
        };

        return aligned(vec![popover_pressed(popup, press)]);
    }

    let popovers = mode_popups_of(snapshot.mode)
        .into_iter()
        .map(|popup| match (popup == SCULPT_DYNTOPO, snapshot.panels.tool_header.dynamic_topology) {
            (true, Some(on)) => aligned(vec![dyntopo_checkbox(on), titled_popover(popup)]),
            _ => titled_popover(popup),
        })
        .collect();

    aligned(popovers)
}

fn mirror_toggle(snapshot: &ViewportChromeSnapshot, object: &str, axis: &str, label: &str) -> BarOperation {
    let path = object_path(object, &format!("data.use_mirror_{axis}"));

    flag_pressed(HeaderFlag {
        label,
        tooltip: MESH_MIRROR_TOOLTIP,
        icon: None,
        on: snapshot.panels.flag(&path),
        operation: flip_command(snapshot, &path).into(),
        width_points: None,
        scale_x: Some(MIRROR_AXIS_SCALE_X),
    })
}

fn mirror_operations(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    let Some(active) = snapshot.panels.active_object.as_ref() else { return Vec::new() };

    MIRROR_AXES
        .iter()
        .flat_map(|(axis, label)| {
            let toggle = mirror_toggle(snapshot, &active.name, axis, label);

            [
                (format!("Object.use_mesh_mirror_{axis}"), toggle.clone()),
                (format!("Object.data.use_mirror_{axis}"), toggle),
            ]
        })
        .collect()
}

fn symmetry_operation(mode: ChromeMode) -> Option<(String, BarOperation)> {
    let popup = ViewportPopup::Table(symmetry_popup_of(mode)?);
    let press = PopoverPress {
        label: Some(""),
        icon: None,
        tooltip: popup.title(),
        look: RowLook::points(SYMMETRY_ARROW_WIDTH_POINTS).flat(),
    };

    Some((format!("{}{SYMMETRY_KEY_SUFFIX}", recorded_popover_key(popup)), popover_pressed(popup, press)))
}

fn brush_popover_operations(mode: ChromeMode) -> Vec<(String, BarOperation)> {
    if !mode.paints_mesh() {
        return stroke_popups_of(mode);
    }

    brush_popups_of(mode)
        .into_iter()
        .map(|popup| (recorded_popover_key(ViewportPopup::Table(popup)), titled_popover(popup)))
        .collect()
}

fn read_values(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    let stroke_type =
        snapshot.panels.tool_header.stroke_brush_type.clone().map_or(ShownValue::Missing, ShownValue::Choice);
    let pairs = [
        ("SpaceView3D.show_region_toolbar", ShownValue::Flag(true)),
        ("draw_settings", ShownValue::Flag(true)),
        ("idname_fallback", ShownValue::Flag(false)),
        ("context.mode", ShownValue::Choice(context_mode_of(snapshot).to_owned())),
        ("context.tool_mode_settings", ShownValue::Flag(snapshot.active_tool_uses_brushes())),
        ("Paint.brush", ShownValue::Flag(snapshot.panels.tool_header.brush_name.is_some())),
        ("GpSculptPaint.brush", ShownValue::Flag(snapshot.panels.tool_header.brush_name.is_some())),
        ("ID.use_sculpt_collision", ShownValue::Flag(false)),
        (
            "ToolSettings.use_grease_pencil_multi_frame_editing",
            ShownValue::Flag(snapshot.panels.flag(STROKE_MULTI_FRAME_PATH)),
        ),
        ("Brush.gpencil_brush_type", stroke_type.clone()),
        ("gpencil_sculpt_paint.brush.gpencil_sculpt_brush_type", stroke_type),
    ];

    pairs.into_iter().map(|(path, shown)| (path.to_owned(), shown)).collect()
}

fn template_key(template: PanelTemplate) -> String {
    PressedOperation::of_template(template).control_id()
}

pub struct ViewportToolHeaderBar {
    read: HashMap<String, ShownValue>,
    operations: HashMap<String, BarOperation>,
    values: HashMap<String, ShownValue>,
}

impl ViewportToolHeaderBar {
    pub fn of(snapshot: &ViewportChromeSnapshot) -> ViewportToolHeaderBar {
        let active = active_tool_settings(snapshot);
        let live = live_tool_settings(snapshot);
        let mut mode_settings: Vec<BarOperation> = brush_selector(snapshot).into_iter().collect();
        let mut values = HashMap::new();

        mode_settings.extend(live.operations);
        mode_settings.extend(curves_popovers(snapshot));
        mode_settings.extend(stroke_popovers(snapshot));
        values.extend(live.values);
        values.extend(active.values);

        let mut operations: HashMap<String, BarOperation> = HashMap::from([
            (template_key(PanelTemplate::ActiveToolSettings), aligned(active.operations)),
            (template_key(PanelTemplate::ToolModeSettings), aligned(mode_settings)),
            (template_key(PanelTemplate::PopoverGroup), popover_group(snapshot)),
        ]);

        operations.extend(brush_popover_operations(snapshot.mode));
        operations.extend(stroke_header_operations(snapshot));
        operations.extend(mirror_operations(snapshot));
        operations.extend(symmetry_operation(snapshot.mode));

        ViewportToolHeaderBar { read: read_values(snapshot), operations, values }
    }

    pub fn rows(self) -> ChromeHeaderRows {
        let fields = HashMap::new();
        let data_blocks = HashMap::new();
        let states = PanelStateContext::default();
        let bar = BarValues {
            editor_icon: VIEW3D_ICON,
            read: &self.read,
            states: &states,
            fields: &fields,
            operations: &self.operations,
            data_blocks: &data_blocks,
        };

        ChromeHeaderRows {
            rows: header_bar_rows(VIEWPORT_SPACE, VIEWPORT_TOOL_HEADER_REGION, &bar),
            values: self.values,
        }
    }
}

fn readout_header(readout: &str) -> ChromeHeaderRows {
    let values = AppWindowSnapshot::default().with_text(READOUT_TEXT_KEY, readout);
    let rows = form_panel(HEADER_READOUT_FORM, READOUT_PANEL, &values).map(|panel| panel.body).unwrap_or_default();

    ChromeHeaderRows { rows, values: HashMap::new() }
}

pub fn tool_settings_header_of(snapshot: &ViewportChromeSnapshot) -> ChromeHeaderRows {
    if let Some(readout) = snapshot.panels.transform_readout.as_deref() {
        return readout_header(readout);
    }

    ViewportToolHeaderBar::of(snapshot).rows()
}

#[cfg(test)]
#[path = "tool_settings_items_tests.rs"]
mod tool_settings_items_tests;
