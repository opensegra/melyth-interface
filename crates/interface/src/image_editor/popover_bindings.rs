use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_screen_values::image_view_geometry::image_grid_lines::{ImageGridShape, SUBDIVISION_LIMITS, TILE_LIMITS};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

use crate::image_editor_drawing::image_editor_widgets::choice_option;
use crate::mask_overlay::mask_canvas_shown::{MASK_DISPLAY_CHOICES, MASK_OVERLAY_CHOICES, MaskCanvasShown};
use crate::panels::header_bars::{BarField, BarOperation};

use crate::image_editor::image_area_settings::{ImageAreaSettings, UvEdgeDisplay};
use crate::image_editor::image_editor_controls::{
    GIZMO_SHOW_ACTIVE_NODE, GIZMO_SHOW_NAVIGATE, OVERLAY_EDGE_DISPLAY, OVERLAY_GRID_SHAPE, OVERLAY_MASK_BLEND_FACTOR,
    OVERLAY_MASK_DISPLAY, OVERLAY_MASK_OVERLAY_MODE, OVERLAY_PASSEPARTOUT, OVERLAY_SHOW_FACES, OVERLAY_SHOW_GRID,
    OVERLAY_SHOW_GRID_OVER_IMAGE, OVERLAY_SHOW_MASK_OVERLAY, OVERLAY_SHOW_MASK_SPLINE, OVERLAY_SHOW_METADATA,
    OVERLAY_SHOW_MODIFIED_EDGES, OVERLAY_SHOW_RENDER_REGION, OVERLAY_SHOW_STRETCH, OVERLAY_SHOW_TEXT_INFO,
    OVERLAY_SHOW_UV, OVERLAY_STRETCH_KIND, OVERLAY_STRETCH_OPACITY, OVERLAY_SUBDIVISIONS_X, OVERLAY_SUBDIVISIONS_Y,
    OVERLAY_TILES_X, OVERLAY_TILES_Y, OVERLAY_UV_EDGE_OPACITY, OVERLAY_UV_FACE_OPACITY, OVERLAY_UV_OPACITY,
    PROPORTIONAL_CONNECTED, PROPORTIONAL_FALLOFF, PROPORTIONAL_SIZE, SNAP_AFFECT_MOVE, SNAP_AFFECT_ROTATE,
    SNAP_AFFECT_SCALE, SNAP_BASE, SNAP_ROTATION_INCREMENT, SNAP_ROTATION_PRECISION, SNAP_TARGET_GRID,
    SNAP_TARGET_INCREMENT, SNAP_TARGET_VERTEX,
};
use crate::image_editor::image_editor_shown::StretchKindShown;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_forms::{
    ImageForm, OVERLAY_SUBDIVISIONS_FORM, OVERLAY_TILES_FORM, SNAP_ELEMENTS_FORM, TOOLTIP_TEXT, recorded_tooltip,
};

const SHOW_OVERLAYS_READ: &str = "SpaceImageOverlay.show_overlays";
const SHOW_GRID_READ: &str = "SpaceImageOverlay.show_grid_background";
const SHOW_RENDER_SIZE_READ: &str = "SpaceImageOverlay.show_render_size";
const IMAGE_READ: &str = "SpaceImageEditor.image";
const MODE_READ: &str = "SpaceImageEditor.mode";
const UI_MODE_READ: &str = "SpaceImageEditor.ui_mode";
const SHOW_UV_EDIT_READ: &str = "SpaceImageEditor.show_uvedit";
const SHOW_RENDER_READ: &str = "SpaceImageEditor.show_render";
const SHOW_GIZMO_READ: &str = "SpaceImageEditor.show_gizmo";
const IMAGE_TYPE_READ: &str = "Image.type";
const IMAGE_SOURCE_READ: &str = "Image.source";
const GRID_SHAPE_READ: &str = "SpaceUVEditor.grid_shape_source";
const SHOW_STRETCH_READ: &str = "SpaceUVEditor.show_stretch";
const SHOW_UV_READ: &str = "SpaceUVEditor.show_uv";
const COMPOSITING_TYPE: &str = "COMPOSITING";
const IMAGE_TYPE: &str = "IMAGE";
const VIEWER_SOURCE: &str = "VIEWER";
const FILE_SOURCE: &str = "FILE";
const UV_MODE: &str = "UV";

const GRID_SHAPE_FIELD: &str = "SpaceUVEditor.grid_shape_source";
const SUBDIVISIONS_FIELD: &str = "SpaceUVEditor.custom_grid_subdivisions";
const TILES_FIELD: &str = "SpaceUVEditor.tile_grid_shape";
const STRETCH_KIND_FIELD: &str = "SpaceUVEditor.display_stretch_type";
const EDGE_DISPLAY_FIELD: &str = "SpaceUVEditor.edge_display_type";
const MASK_SPLINE_FIELD: &str = "SpaceImageEditor.show_mask_spline";
const MASK_DISPLAY_FIELD: &str = "SpaceImageEditor.mask_display_type";
const MASK_OVERLAY_FIELD: &str = "SpaceImageEditor.show_mask_overlay";
const MASK_OVERLAY_MODE_FIELD: &str = "SpaceImageEditor.mask_overlay_mode";
const SNAP_ELEMENT_FIELD: &str = "ToolSettings.snap_uv_element";
const SNAP_TARGET_FIELD: &str = "ToolSettings.snap_target";
const ROTATION_INCREMENT_FIELD: &str = "ToolSettings.snap_angle_increment_2d";
const ROTATION_PRECISION_FIELD: &str = "ToolSettings.snap_angle_increment_2d_precision";
const PROPORTIONAL_SIZE_FIELD: &str = "ToolSettings.proportional_size";
const FALLOFF_FIELD: &str = "ToolSettings.proportional_edit_falloff";

const FLAG_FIELDS: [(&str, &str); 17] = [
    ("SpaceImageOverlay.show_grid_background", OVERLAY_SHOW_GRID),
    ("SpaceUVEditor.show_grid_over_image", OVERLAY_SHOW_GRID_OVER_IMAGE),
    ("SpaceUVEditor.show_stretch", OVERLAY_SHOW_STRETCH),
    ("SpaceUVEditor.show_modified_edges", OVERLAY_SHOW_MODIFIED_EDGES),
    ("SpaceUVEditor.show_faces", OVERLAY_SHOW_FACES),
    ("SpaceUVEditor.show_uv", OVERLAY_SHOW_UV),
    ("SpaceUVEditor.show_metadata", OVERLAY_SHOW_METADATA),
    ("SpaceImageOverlay.show_text_info", OVERLAY_SHOW_TEXT_INFO),
    (SHOW_RENDER_SIZE_READ, OVERLAY_SHOW_RENDER_REGION),
    (MASK_SPLINE_FIELD, OVERLAY_SHOW_MASK_SPLINE),
    (MASK_OVERLAY_FIELD, OVERLAY_SHOW_MASK_OVERLAY),
    ("SpaceImageEditor.show_gizmo_navigate", GIZMO_SHOW_NAVIGATE),
    ("SpaceImageEditor.show_gizmo_active_node", GIZMO_SHOW_ACTIVE_NODE),
    ("ToolSettings.use_snap_translate", SNAP_AFFECT_MOVE),
    ("ToolSettings.use_snap_rotate", SNAP_AFFECT_ROTATE),
    ("ToolSettings.use_snap_scale", SNAP_AFFECT_SCALE),
    ("ToolSettings.use_proportional_connected", PROPORTIONAL_CONNECTED),
];
const FACTOR_FIELDS: [(&str, &str); 6] = [
    ("SpaceUVEditor.stretch_opacity", OVERLAY_STRETCH_OPACITY),
    ("SpaceUVEditor.uv_opacity", OVERLAY_UV_OPACITY),
    ("SpaceUVEditor.uv_face_opacity", OVERLAY_UV_FACE_OPACITY),
    ("SpaceUVEditor.uv_edge_opacity", OVERLAY_UV_EDGE_OPACITY),
    ("SpaceImageOverlay.passepartout_alpha", OVERLAY_PASSEPARTOUT),
    ("SpaceImageEditor.blend_factor", OVERLAY_MASK_BLEND_FACTOR),
];
const FACTOR_STEP: f64 = 0.01;
const FACTOR_PRECISION: u8 = 3;
const LARGEST_INCREMENT_DEGREES: f64 = 180.0;
pub const PROPORTIONAL_SIZE_LIMITS: (f64, f64) = (0.000_01, 5_000.0);
const DEGREE_UNIT: &str = "°";

#[derive(Default)]
pub struct PopoverBindings {
    pub reads: HashMap<String, ShownValue>,
    pub fields: HashMap<String, BarField>,
    pub operations: HashMap<String, BarOperation>,
    pub values: HashMap<String, ShownValue>,
}

fn factor_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: 0.0,
        maximum: 1.0,
        step: FACTOR_STEP,
        precision: FACTOR_PRECISION,
        unit: None,
        soft_range: None,
    }
}

fn whole_control(limits: (i64, i64)) -> PropertyControl {
    PropertyControl::Number {
        minimum: limits.0 as f64,
        maximum: limits.1 as f64,
        step: 1.0,
        precision: 0,
        unit: None,
        soft_range: None,
    }
}

fn size_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: PROPORTIONAL_SIZE_LIMITS.0,
        maximum: PROPORTIONAL_SIZE_LIMITS.1,
        step: FACTOR_STEP,
        precision: FACTOR_PRECISION,
        unit: None,
        soft_range: None,
    }
}

fn degree_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: 1.0,
        maximum: LARGEST_INCREMENT_DEGREES,
        step: 1.0,
        precision: 0,
        unit: Some(DEGREE_UNIT.to_owned()),
        soft_range: None,
    }
}

impl PopoverBindings {
    fn read(&mut self, path: &str, shown: ShownValue) {
        self.reads.insert(path.to_owned(), shown);
    }

    fn bind(&mut self, recorded: &str, control_id: &str, shown: ShownValue, control: Option<PropertyControl>) {
        let field = BarField { tooltip: recorded_tooltip(recorded), control, ..BarField::bound(control_id) };

        self.fields.insert(recorded.to_owned(), field);
        self.values.insert(control_id.to_owned(), shown);
    }

    fn bind_choice(&mut self, recorded: &str, control_id: &str, current: &str, options: Vec<ChoiceOption>) {
        self.bind(recorded, control_id, ShownValue::Choice(current.to_owned()), None);

        if let Some(field) = self.fields.get_mut(recorded) {
            field.options = Some(options);
        }
    }

    fn draw_form(&mut self, recorded: &str, panel_id: &str, form: ImageForm) {
        let tooltip = recorded_tooltip(recorded).unwrap_or_default();
        let drawn = form.texted(TOOLTIP_TEXT, &tooltip).drawn(panel_id);

        self.values.extend(drawn.values);
        self.operations.insert(recorded.to_owned(), BarOperation::Drawn { rows: drawn.rows });
    }
}

fn flag_values(settings: &ImageAreaSettings, snapshot: &ImageEditorSnapshot) -> HashMap<&'static str, bool> {
    let tools = &snapshot.uv_tools;

    HashMap::from([
        (OVERLAY_SHOW_GRID, settings.shows_grid),
        (OVERLAY_SHOW_GRID_OVER_IMAGE, settings.grid_over_image),
        (OVERLAY_SHOW_STRETCH, settings.shows_stretch),
        (OVERLAY_SHOW_MODIFIED_EDGES, settings.shows_modified_edges),
        (OVERLAY_SHOW_FACES, settings.shows_faces),
        (OVERLAY_SHOW_UV, settings.shows_uv),
        (OVERLAY_SHOW_METADATA, settings.shows_metadata),
        (OVERLAY_SHOW_TEXT_INFO, settings.shows_text_info),
        (OVERLAY_SHOW_RENDER_REGION, settings.shows_render_region),
        (OVERLAY_SHOW_MASK_SPLINE, snapshot.mask.canvas.shows_spline),
        (OVERLAY_SHOW_MASK_OVERLAY, snapshot.mask.canvas.shows_overlay),
        (GIZMO_SHOW_NAVIGATE, settings.shows_navigate_gizmo),
        (GIZMO_SHOW_ACTIVE_NODE, settings.shows_active_node_gizmo),
        (SNAP_AFFECT_MOVE, tools.snap_affects_move),
        (SNAP_AFFECT_ROTATE, tools.snap_affects_rotate),
        (SNAP_AFFECT_SCALE, tools.snap_affects_scale),
        (PROPORTIONAL_CONNECTED, tools.proportional_connected),
    ])
}

fn factor_values(settings: &ImageAreaSettings, mask: &MaskCanvasShown) -> HashMap<&'static str, f32> {
    HashMap::from([
        (OVERLAY_STRETCH_OPACITY, settings.stretch_opacity),
        (OVERLAY_UV_OPACITY, settings.uv_opacity),
        (OVERLAY_UV_FACE_OPACITY, settings.uv_face_opacity),
        (OVERLAY_UV_EDGE_OPACITY, settings.uv_edge_opacity),
        (OVERLAY_PASSEPARTOUT, settings.passepartout_alpha),
        (OVERLAY_MASK_BLEND_FACTOR, mask.blend_factor),
    ])
}

fn bind_reads(bindings: &mut PopoverBindings, snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) {
    let mode = settings.mode(snapshot.in_texture_paint);
    let mask = &snapshot.mask.canvas;
    let has_image = settings.image.is_some() || snapshot.shown_entry().is_some();
    let image_type = if snapshot.shows_compositing() { COMPOSITING_TYPE } else { IMAGE_TYPE };
    let image_source = if snapshot.shows_render() { VIEWER_SOURCE } else { FILE_SOURCE };
    let space_mode = if snapshot.is_uv_editor { UV_MODE } else { mode.raw_value() };
    let ui_mode = if snapshot.is_uv_editor { ImageEditorMode::View.raw_value() } else { mode.raw_value() };

    bindings.read(SHOW_OVERLAYS_READ, ShownValue::Flag(settings.shows_overlays));
    bindings.read(SHOW_GRID_READ, ShownValue::Flag(settings.shows_grid));
    bindings.read(SHOW_RENDER_SIZE_READ, ShownValue::Flag(settings.shows_render_region));
    bindings.read(IMAGE_READ, ShownValue::Flag(has_image));
    bindings.read(MODE_READ, ShownValue::Choice(space_mode.to_owned()));
    bindings.read(UI_MODE_READ, ShownValue::Choice(ui_mode.to_owned()));
    bindings.read(SHOW_UV_EDIT_READ, ShownValue::Flag(snapshot.shows_uv_editing()));
    bindings.read(SHOW_RENDER_READ, ShownValue::Flag(snapshot.shows_render()));
    bindings.read(SHOW_GIZMO_READ, ShownValue::Flag(settings.shows_gizmo));
    bindings.read(IMAGE_TYPE_READ, ShownValue::Choice(image_type.to_owned()));
    bindings.read(IMAGE_SOURCE_READ, ShownValue::Choice(image_source.to_owned()));
    bindings.read(GRID_SHAPE_READ, ShownValue::Choice(settings.grid_shape.identifier().to_uppercase()));
    bindings.read(SHOW_STRETCH_READ, ShownValue::Flag(settings.shows_stretch));
    bindings.read(SHOW_UV_READ, ShownValue::Flag(settings.shows_uv));
    bindings.read(MASK_SPLINE_FIELD, ShownValue::Flag(mask.shows_spline));
    bindings.read(MASK_OVERLAY_FIELD, ShownValue::Flag(mask.shows_overlay));
    bindings.read(MASK_OVERLAY_MODE_FIELD, ShownValue::Choice(mask.overlay_identifier().to_owned()));
}

fn pair_form(paths: [&str; 2], numbers: [i64; 2], limits: (i64, i64)) -> ImageForm {
    ImageForm::default().controlled(paths[0], whole_control(limits), ShownValue::Real(numbers[0] as f64)).controlled(
        paths[1],
        whole_control(limits),
        ShownValue::Real(numbers[1] as f64),
    )
}

fn bind_mask_choices(bindings: &mut PopoverBindings, mask: &MaskCanvasShown) {
    let displays = MASK_DISPLAY_CHOICES.map(|(identifier, title, _)| choice_option(identifier, title, None)).to_vec();
    let modes = MASK_OVERLAY_CHOICES.map(|(identifier, title, _)| choice_option(identifier, title, None)).to_vec();

    bindings.bind_choice(MASK_DISPLAY_FIELD, OVERLAY_MASK_DISPLAY, mask.display_identifier(), displays);
    bindings.bind_choice(MASK_OVERLAY_MODE_FIELD, OVERLAY_MASK_OVERLAY_MODE, mask.overlay_identifier(), modes);
}

fn bind_overlays(bindings: &mut PopoverBindings, settings: &ImageAreaSettings, mask: &MaskCanvasShown) {
    let shapes =
        ImageGridShape::ALL.iter().map(|shape| choice_option(shape.identifier(), shape.title(), None)).collect();
    let stretch_kinds = [StretchKindShown::Angle, StretchKindShown::Area]
        .iter()
        .map(|kind| choice_option(kind.identifier(), kind.title(), None))
        .collect();
    let displays =
        UvEdgeDisplay::ALL.iter().map(|display| choice_option(display.identifier(), display.title(), None)).collect();
    let subdivisions = [OVERLAY_SUBDIVISIONS_X, OVERLAY_SUBDIVISIONS_Y];
    let tiles = [OVERLAY_TILES_X, OVERLAY_TILES_Y];
    let factors = factor_values(settings, mask);

    bindings.bind_choice(GRID_SHAPE_FIELD, OVERLAY_GRID_SHAPE, settings.grid_shape.identifier(), shapes);
    bindings.bind_choice(STRETCH_KIND_FIELD, OVERLAY_STRETCH_KIND, settings.stretch_kind.identifier(), stretch_kinds);
    bindings.bind_choice(EDGE_DISPLAY_FIELD, OVERLAY_EDGE_DISPLAY, settings.edge_display.identifier(), displays);
    bindings.draw_form(
        SUBDIVISIONS_FIELD,
        OVERLAY_SUBDIVISIONS_FORM,
        pair_form(subdivisions, settings.grid_subdivisions, SUBDIVISION_LIMITS),
    );
    bindings.draw_form(TILES_FIELD, OVERLAY_TILES_FORM, pair_form(tiles, settings.tile_grid, TILE_LIMITS));

    for (recorded, control_id) in FACTOR_FIELDS {
        let factor = factors.get(control_id).copied().unwrap_or_default();

        bindings.bind(recorded, control_id, ShownValue::Real(f64::from(factor)), Some(factor_control()));
    }
}

fn bind_tool_settings(bindings: &mut PopoverBindings, snapshot: &ImageEditorSnapshot) {
    let tools = &snapshot.uv_tools;
    let elements = ImageForm::default()
        .shown(SNAP_TARGET_INCREMENT, ShownValue::Flag(tools.snap_increment))
        .shown(SNAP_TARGET_GRID, ShownValue::Flag(tools.snap_grid))
        .shown(SNAP_TARGET_VERTEX, ShownValue::Flag(tools.snap_vertex));
    let increment = ShownValue::Real(f64::from(tools.snap_rotation_increment_degrees.round()));
    let precision = ShownValue::Real(f64::from(tools.snap_rotation_precision_degrees.round()));
    let size = ShownValue::Real(f64::from(tools.proportional_size));

    bindings.draw_form(SNAP_ELEMENT_FIELD, SNAP_ELEMENTS_FORM, elements);
    bindings.bind_choice(SNAP_TARGET_FIELD, SNAP_BASE, &tools.snap_base, tools.snap_base_options.clone());
    bindings.bind(ROTATION_INCREMENT_FIELD, SNAP_ROTATION_INCREMENT, increment, Some(degree_control()));
    bindings.bind(ROTATION_PRECISION_FIELD, SNAP_ROTATION_PRECISION, precision, Some(degree_control()));
    bindings.bind(PROPORTIONAL_SIZE_FIELD, PROPORTIONAL_SIZE, size, Some(size_control()));
    bindings.bind_choice(
        FALLOFF_FIELD,
        PROPORTIONAL_FALLOFF,
        &tools.proportional_falloff,
        tools.falloff_options.clone(),
    );
}

pub fn popover_bindings(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> PopoverBindings {
    let mut bindings = PopoverBindings::default();
    let flags = flag_values(settings, snapshot);

    bind_reads(&mut bindings, snapshot, settings);
    for (recorded, control_id) in FLAG_FIELDS {
        let on = flags.get(control_id).copied().unwrap_or_default();

        bindings.bind(recorded, control_id, ShownValue::Flag(on), None);
    }

    bind_overlays(&mut bindings, settings, &snapshot.mask.canvas);
    bind_mask_choices(&mut bindings, &snapshot.mask.canvas);
    bind_tool_settings(&mut bindings, snapshot);

    bindings
}
