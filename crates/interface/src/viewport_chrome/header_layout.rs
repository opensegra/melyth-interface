use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

use crate::hit_path::hit_list::{TextEditing, WidgetStates};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderShown};
use crate::panels::header_bars::{BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_command::{ChromeCommand, NavigationCommand};
use crate::viewport_chrome::chrome_header_rows::{
    ChromeHeaderRows, KeptChromeHeader, PopoverPress, icon_toggle_pressed, popover_pressed, recorded_popover_key,
};
use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use crate::viewport_chrome::header_button_widths::{icon_menu_width_points, joined_arrow_width_points};
use crate::viewport_chrome::header_left_controls::left_operations;
use crate::viewport_chrome::header_transform_controls::centre_operations;
use crate::viewport_chrome::mode_overlay::ModeOverlay;
use crate::viewport_chrome::setting_path::{PROPORTIONAL_ELEMENTS_SETTING_PATH, PROPORTIONAL_OBJECTS_SETTING_PATH};
use crate::viewport_chrome::stroke_header_controls::{
    STROKE_GUIDE_PATH, STROKE_PLACEMENT_PATH, stroke_header_operations, stroke_setting_path,
};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::object_path;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;
use crate::viewport_chrome::viewport_shading::ViewportShading;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const VIEWPORT_SPACE: &str = "view_3d";
pub const VIEWPORT_HEADER_REGION: &str = "header";

const VIEW3D_ICON: &str = "VIEW3D";
const OVERLAY_ICON: &str = "OVERLAY";
const GIZMO_ICON: &str = "GIZMO";
const XRAY_ICON: &str = "XRAY";
const XRAY_OPERATOR: &str = "view3d.toggle_xray";
const COLOR_TYPE_PATH: &str = "view.shading.color_type";
const DEFAULT_COLOR_TYPE: &str = "MATERIAL";
const DISPLAY_TYPE: &str = "TEXTURED";
const DEFAULT_STROKE_PLACEMENT: &str = "ORIGIN";
const GREASE_PENCIL_TYPE: &str = "GREASEPENCIL";

fn object_type_of(snapshot: &ViewportChromeSnapshot) -> &'static str {
    if ChromeMode::GREASE_PENCIL_MODES.contains(&snapshot.mode) {
        return GREASE_PENCIL_TYPE;
    }

    match snapshot.object_kind {
        Some(ChromeObjectKind::Mesh) => "MESH",
        Some(ChromeObjectKind::Curve) => "CURVE",
        Some(ChromeObjectKind::Surface) => "SURFACE",
        Some(ChromeObjectKind::Text) => "FONT",
        Some(ChromeObjectKind::Metaball) => "META",
        Some(ChromeObjectKind::Lattice) => "LATTICE",
        Some(ChromeObjectKind::Armature) => "ARMATURE",
        Some(ChromeObjectKind::PointCloud) => "POINTCLOUD",
        Some(ChromeObjectKind::HairCurves) => "CURVES",
        Some(ChromeObjectKind::Other) | None => "EMPTY",
    }
}

fn paint_mask_flag(snapshot: &ViewportChromeSnapshot, field: &str) -> bool {
    snapshot
        .panels
        .active_object
        .as_ref()
        .is_some_and(|active| snapshot.panels.flag(&object_path(&active.name, &format!("data.{field}"))))
}

pub fn context_mode_of(snapshot: &ViewportChromeSnapshot) -> &'static str {
    snapshot.mode.tool_record_mode(snapshot.object_kind).unwrap_or(snapshot.mode.identifier())
}

fn header_read_values(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    let choice = |word: &str| ShownValue::Choice(word.to_owned());
    let mode = snapshot.mode;
    let has_object = snapshot.panels.active_object.is_some() || mode != ChromeMode::Object;
    let context_mode = context_mode_of(snapshot);
    let color_type = snapshot.panels.choice(COLOR_TYPE_PATH).unwrap_or(DEFAULT_COLOR_TYPE);
    let placement = snapshot.panels.choice(STROKE_PLACEMENT_PATH).unwrap_or(DEFAULT_STROKE_PLACEMENT);
    let stroke_flag = |field: &str| ShownValue::Flag(snapshot.panels.flag(&stroke_setting_path(field)));
    let pairs = [
        ("context.active_object", ShownValue::Flag(has_object)),
        ("context.edit_object", ShownValue::Flag(mode == ChromeMode::Edit)),
        ("context.pose_object", ShownValue::Flag(mode == ChromeMode::Pose)),
        ("context.mode", choice(context_mode)),
        ("Object.mode", choice(mode.identifier())),
        ("Object.type", choice(object_type_of(snapshot))),
        ("Object.display_type", choice(DISPLAY_TYPE)),
        ("Area.show_menus", ShownValue::Flag(!snapshot.menus_collapsed)),
        ("View3DShading.type", choice(snapshot.shading.identifier())),
        ("View3DShading.color_type", choice(color_type)),
        ("PreferencesExperimental.use_sculpt_texture_paint", ShownValue::Flag(false)),
        ("SpaceView3D.show_gizmo", ShownValue::Flag(snapshot.gizmos_shown)),
        ("View3DOverlay.show_overlays", ShownValue::Flag(snapshot.overlays_shown)),
        (
            "ToolSettings.use_proportional_edit",
            ShownValue::Flag(snapshot.panels.flag(PROPORTIONAL_ELEMENTS_SETTING_PATH)),
        ),
        (
            "ToolSettings.use_proportional_edit_objects",
            ShownValue::Flag(snapshot.panels.flag(PROPORTIONAL_OBJECTS_SETTING_PATH)),
        ),
        ("ToolSettings.gpencil_stroke_placement_view3d", choice(placement)),
        ("GPencilSculptGuide.use_guide", ShownValue::Flag(snapshot.panels.flag(STROKE_GUIDE_PATH))),
        ("ToolSettings.use_gpencil_select_mask_point", stroke_flag("use_gpencil_select_mask_point")),
        ("ToolSettings.use_gpencil_select_mask_stroke", stroke_flag("use_gpencil_select_mask_stroke")),
        ("ToolSettings.use_gpencil_select_mask_segment", stroke_flag("use_gpencil_select_mask_segment")),
        ("ID.use_paint_mask", ShownValue::Flag(paint_mask_flag(snapshot, "use_paint_mask"))),
        ("ID.use_paint_mask_vertex", ShownValue::Flag(paint_mask_flag(snapshot, "use_paint_mask_vertex"))),
    ];

    pairs.into_iter().map(|(path, shown)| (path.to_owned(), shown)).collect()
}

fn joined_arrow(popup: ViewportPopup) -> (String, BarOperation) {
    let look = RowLook::points(joined_arrow_width_points()).embossed().with_arrow();

    (
        recorded_popover_key(popup),
        popover_pressed(popup, PopoverPress { label: Some(""), icon: None, tooltip: "", look }),
    )
}

fn mode_overlay(overlay: ModeOverlay) -> (String, BarOperation) {
    let popup = ViewportPopup::ModeOverlays(overlay);
    let look = RowLook::points(icon_menu_width_points()).embossed().with_arrow();
    let pressed = popover_pressed(
        popup,
        PopoverPress { label: Some(""), icon: Some(overlay.icon()), tooltip: overlay.title(), look },
    );

    (recorded_popover_key(popup), pressed)
}

fn object_types(snapshot: &ViewportChromeSnapshot) -> (String, BarOperation) {
    let popup = ViewportPopup::ObjectTypes;
    let look = RowLook::points(icon_menu_width_points()).flat().with_arrow();
    let icon = snapshot.panels.object_types_icon.as_str();

    (
        recorded_popover_key(popup),
        popover_pressed(popup, PopoverPress { label: Some(""), icon: Some(icon), tooltip: popup.title(), look }),
    )
}

fn shadings(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let operations = ViewportShading::ALL
        .into_iter()
        .map(|shading| {
            icon_toggle_pressed(
                ChromeCommand::SetShading { shading }.into(),
                shading.icon(),
                shading.tooltip(),
                snapshot.shading == shading,
            )
        })
        .collect();

    BarOperation::Each { operations }
}

fn right_operations(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    let mut operations = vec![
        object_types(snapshot),
        (
            "SpaceView3D.show_gizmo".to_owned(),
            icon_toggle_pressed(
                ChromeCommand::ToggleGizmos.into(),
                GIZMO_ICON,
                "Show Gizmo: show gizmos in the viewport",
                snapshot.gizmos_shown,
            ),
        ),
        joined_arrow(ViewportPopup::Gizmos),
        (
            "View3DOverlay.show_overlays".to_owned(),
            icon_toggle_pressed(
                ChromeCommand::ToggleOverlays.into(),
                OVERLAY_ICON,
                "Show Overlays: display overlays like gizmos and outlines",
                snapshot.overlays_shown,
            ),
        ),
        joined_arrow(ViewportPopup::Overlays),
        (
            XRAY_OPERATOR.to_owned(),
            icon_toggle_pressed(
                ChromeCommand::ToggleXray.into(),
                XRAY_ICON,
                "Toggle X-Ray: transparent scene display",
                snapshot.xray_shown,
            ),
        ),
        ("View3DShading.type".to_owned(), shadings(snapshot)),
        joined_arrow(ViewportPopup::Shading),
    ];

    operations.extend(ModeOverlay::ALL.into_iter().map(mode_overlay));

    operations
}

pub struct ViewportHeaderBar {
    read: HashMap<String, ShownValue>,
    operations: HashMap<String, BarOperation>,
    states: PanelStateContext,
}

impl ViewportHeaderBar {
    pub fn of(snapshot: &ViewportChromeSnapshot) -> ViewportHeaderBar {
        let mut operations: HashMap<String, BarOperation> = left_operations(snapshot).into_iter().collect();

        operations.extend(centre_operations(snapshot));
        operations.extend(stroke_header_operations(snapshot));
        operations.extend(right_operations(snapshot));

        ViewportHeaderBar { read: header_read_values(snapshot), operations, states: PanelStateContext::default() }
    }

    pub fn rows(&self) -> ChromeHeaderRows {
        let fields = HashMap::new();
        let data_blocks = HashMap::new();
        let values = BarValues {
            editor_icon: VIEW3D_ICON,
            read: &self.read,
            states: &self.states,
            fields: &fields,
            operations: &self.operations,
            data_blocks: &data_blocks,
        };

        ChromeHeaderRows {
            rows: header_bar_rows(VIEWPORT_SPACE, VIEWPORT_HEADER_REGION, &values),
            values: HashMap::new(),
        }
    }
}

fn header_of(snapshot: &ViewportChromeSnapshot) -> ChromeHeaderRows {
    ViewportHeaderBar::of(snapshot).rows()
}

pub fn shown_states(canvas: &ChromeCanvas<'_>) -> WidgetStates {
    WidgetStates {
        hovered: canvas.states.hovered.or(canvas.states.menu_opener),
        pressed: canvas.states.pressed,
        dragging: None,
        landing: None,
        editing: TextEditing::default(),
    }
}

pub struct ChromeHeaderShown<'shown> {
    pub snapshot: &'shown ViewportChromeSnapshot,
    pub snapshot_generation: u64,
    pub bar: PointRect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChromeHeaderCuts {
    pub opening_end: (usize, usize),
    pub fixed_end: Option<(usize, usize)>,
}

pub fn lay_out_header(
    canvas: &mut ChromeCanvas<'_>,
    kept: &mut KeptChromeHeader,
    header: &ChromeHeaderShown<'_>,
    strip: &mut HeaderStrip,
) -> ChromeHeaderCuts {
    let first = (canvas.draw.items.len(), canvas.hits.targets.len());
    let bar = header.bar;

    if bar.width <= 0.0 || bar.height <= 0.0 {
        return ChromeHeaderCuts { opening_end: first, fixed_end: None };
    }

    let snapshot = header.snapshot;

    kept.hold_for(header.snapshot_generation, || header_of(snapshot), canvas.theme, canvas.atlas);

    let states = shown_states(canvas);
    let hovered = kept.show_states(&states);
    let shown =
        HeaderShown { scrolled_points: strip.offset_points(), hovered: hovered.as_deref(), space: SpaceKind::View3d };
    let laid = kept.laid_out(bar, shown, canvas.theme, canvas.atlas);

    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, header.bar.width);

    let offset = |(draws, targets): (usize, usize)| (first.0 + draws, first.1 + targets);
    let cuts = ChromeHeaderCuts { opening_end: offset(laid.opening_end), fixed_end: laid.fixed_end.map(offset) };

    canvas.draw.items.extend(laid.draw.items);

    canvas.hits.targets.extend(laid.targets);

    cuts
}

pub fn navigation_tooltip(navigation: NavigationCommand) -> &'static str {
    match navigation {
        NavigationCommand::Zoom => "Zoom View: zoom in or out in the view, drag to zoom",
        NavigationCommand::Pan => "Pan View: move the view, drag to pan",
        NavigationCommand::CameraView => "View Camera: toggle the camera view",
        NavigationCommand::Projection => "Perspective/Orthographic: switch the current view projection",
        NavigationCommand::CameraLock => "Lock Camera to View: navigating moves the active camera",
    }
}

#[cfg(test)]
#[path = "header_layout_tests.rs"]
mod header_layout_tests;
