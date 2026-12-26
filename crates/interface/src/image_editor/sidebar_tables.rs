use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::TextEditing;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor_drawing::image_editor_widgets::choice_option;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::{BarField, aligned_row, field_row, presented_row, tooltip_row};
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::{PanelRow, RegionLayout};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::panels_of_tab;
use crate::panels::row_look::RowLook;
use crate::region::live_property::LiveProperty;
use crate::region::mask_panel_rows::mask_field_path;
use crate::region::tab_layout::{panels_of_tabs, region_layout_of};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

use crate::image_editor::image_area_settings::{ScopeChannel, SidebarTab};
use crate::image_editor::image_editor_controls::{
    DISPLAY_ASPECT_X, DISPLAY_ASPECT_Y, HISTOGRAM_LINE, HISTOGRAM_MODE, ImageEditorPress, MASK_FRAME_END,
    MASK_FRAME_START, MASK_LAYER_ALPHA, MASK_LAYER_INVERT, MaskPress, SAMPLE_LINE_LINE, SAMPLE_LINE_MODE,
    SCOPE_ACCURACY, SCOPE_FULL_SAMPLE, SHOW_PIXEL_COORDINATES, SHOW_REPEAT, UV_CURSOR_X, UV_CURSOR_Y,
    VECTORSCOPE_ALPHA, WAVEFORM_ALPHA, WAVEFORM_MODE,
};
use crate::image_editor::image_editor_shown::{ImageSourceShown, WaveformModeShown};
use crate::image_editor::image_forms::{
    DISPLAY_ASPECT_FORM, DrawnRows, ImageForm, LABEL_TEXT, UV_CURSOR_FORM, recorded_tooltip,
};
use crate::image_editor::image_template_rows::image_template_rows;
use crate::image_editor::sidebar_template_rows::{
    SidebarFacts, active_tool_template_rows, coordinate_control, histogram_rows, mask_layer_list, metadata_rows,
    render_slot_list, sample_line_histogram_rows, tile_list, uv_coordinate_scale, uv_vertex_rows, vectorscope_rows,
    waveform_rows,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarFamily {
    Image,
    Uv,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageSidebarPanel {
    ActiveTool,
    ImageProperties,
    RenderSlots,
    UdimTiles,
    Metadata,
    UvVertex,
    Display,
    UvCursor,
    Annotation,
    MaskSettings,
    MaskLayers,
    MaskSpline,
    MaskPoint,
    MaskAnimation,
    Histogram,
    Waveform,
    Vectorscope,
    SampleLine,
    ScopeSamples,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarField {
    AspectRatio,
    Repeat,
    PixelCoordinates,
    CursorLocation,
    HistogramMode,
    HistogramLine,
    SampleLineMode,
    SampleLineLine,
    WaveformOpacity,
    WaveformMode,
    VectorscopeOpacity,
    FullSample,
    Accuracy,
    MaskFrameStart,
    MaskFrameEnd,
    MaskLayerOpacity,
    MaskLayerInvert,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarPress {
    SlotAdd,
    SlotRemove,
    TileAdd,
    TileRemove,
    TileFill,
    SampleLine,
    MaskLayerAdd,
    MaskLayerRemove,
    MaskLayerMove,
}

const SPACE_READ: &str = "context.space_data";
const IMAGE_READ: &str = "SpaceImageEditor.image";
const SHOW_RENDER_READ: &str = "SpaceImageEditor.show_render";
const IMAGE_SOURCE_READ: &str = "Image.source";
const TILED_SOURCE: &str = "TILED";
const SHOW_UV_EDIT_READ: &str = "SpaceImageEditor.show_uvedit";
const SHOW_MASK_EDIT_READ: &str = "SpaceImageEditor.show_maskedit";
const MODE_READ: &str = "SpaceImageEditor.mode";
const MASK_READ: &str = "SpaceImageEditor.mask";
const ACTIVE_LAYER_READ: &str = "MaskLayers.active";
const ACTIVE_SPLINE_READ: &str = "MaskSplines.active";
const ACTIVE_POINT_READ: &str = "MaskSplines.active_point";
const ACTIVE_OBJECT_READ: &str = "context.active_object";
const EDIT_OBJECT_READ: &str = "context.edit_object";
const OBJECT_TYPE_READ: &str = "Object.type";
const OBJECT_MODE_READ: &str = "Object.mode";
const MESH_POLYGONS_READ: &str = "Mesh.polygons";
const MESH_UV_LAYERS_READ: &str = "Mesh.uv_layers";
const MESH_TYPE: &str = "MESH";
const UV_MODE: &str = "UV";
const EDIT_MODE: &str = "EDIT";
const TEXTURE_PAINT_MODE: &str = "TEXTURE_PAINT";
const OBJECT_MODE: &str = "OBJECT";

const TABLES: [(SidebarFamily, SidebarTab, &str); 8] = [
    (SidebarFamily::Image, SidebarTab::Tool, "sidebar.image.tool"),
    (SidebarFamily::Image, SidebarTab::Image, "sidebar.image.image"),
    (SidebarFamily::Image, SidebarTab::Mask, "sidebar.image.mask"),
    (SidebarFamily::Image, SidebarTab::View, "sidebar.image.view"),
    (SidebarFamily::Image, SidebarTab::Scopes, "sidebar.image.scopes"),
    (SidebarFamily::Uv, SidebarTab::Tool, "sidebar.uv.tool"),
    (SidebarFamily::Uv, SidebarTab::Image, "sidebar.uv.image"),
    (SidebarFamily::Uv, SidebarTab::View, "sidebar.uv.view"),
];
const PANEL_POLLS: [(&str, ImageSidebarPanel); 19] = [
    ("IMAGE_PT_active_tool", ImageSidebarPanel::ActiveTool),
    ("IMAGE_PT_image_properties", ImageSidebarPanel::ImageProperties),
    ("IMAGE_PT_render_slots", ImageSidebarPanel::RenderSlots),
    ("IMAGE_PT_udim_tiles", ImageSidebarPanel::UdimTiles),
    ("IMAGE_PT_metadata", ImageSidebarPanel::Metadata),
    ("IMAGE_PT_uv", ImageSidebarPanel::UvVertex),
    ("IMAGE_PT_view_display", ImageSidebarPanel::Display),
    ("IMAGE_PT_uv_cursor", ImageSidebarPanel::UvCursor),
    ("IMAGE_PT_annotation", ImageSidebarPanel::Annotation),
    ("IMAGE_PT_mask", ImageSidebarPanel::MaskSettings),
    ("IMAGE_PT_mask_layers", ImageSidebarPanel::MaskLayers),
    ("IMAGE_PT_active_mask_spline", ImageSidebarPanel::MaskSpline),
    ("IMAGE_PT_active_mask_point", ImageSidebarPanel::MaskPoint),
    ("IMAGE_PT_mask_animation", ImageSidebarPanel::MaskAnimation),
    ("IMAGE_PT_view_histogram", ImageSidebarPanel::Histogram),
    ("IMAGE_PT_view_waveform", ImageSidebarPanel::Waveform),
    ("IMAGE_PT_view_vectorscope", ImageSidebarPanel::Vectorscope),
    ("IMAGE_PT_sample_line", ImageSidebarPanel::SampleLine),
    ("IMAGE_PT_scope_sample", ImageSidebarPanel::ScopeSamples),
];
const PANEL_FIELDS: [(ImageSidebarPanel, &str, SidebarField); 17] = [
    (ImageSidebarPanel::Display, "display_aspect", SidebarField::AspectRatio),
    (ImageSidebarPanel::Display, "show_repeat", SidebarField::Repeat),
    (ImageSidebarPanel::Display, "show_pixel_coords", SidebarField::PixelCoordinates),
    (ImageSidebarPanel::UvCursor, "cursor_location", SidebarField::CursorLocation),
    (ImageSidebarPanel::Histogram, "mode", SidebarField::HistogramMode),
    (ImageSidebarPanel::Histogram, "show_line", SidebarField::HistogramLine),
    (ImageSidebarPanel::SampleLine, "mode", SidebarField::SampleLineMode),
    (ImageSidebarPanel::SampleLine, "show_line", SidebarField::SampleLineLine),
    (ImageSidebarPanel::Waveform, "waveform_alpha", SidebarField::WaveformOpacity),
    (ImageSidebarPanel::Waveform, "waveform_mode", SidebarField::WaveformMode),
    (ImageSidebarPanel::Vectorscope, "vectorscope_alpha", SidebarField::VectorscopeOpacity),
    (ImageSidebarPanel::ScopeSamples, "use_full_resolution", SidebarField::FullSample),
    (ImageSidebarPanel::ScopeSamples, "accuracy", SidebarField::Accuracy),
    (ImageSidebarPanel::MaskSettings, "frame_start", SidebarField::MaskFrameStart),
    (ImageSidebarPanel::MaskSettings, "frame_end", SidebarField::MaskFrameEnd),
    (ImageSidebarPanel::MaskLayers, "alpha", SidebarField::MaskLayerOpacity),
    (ImageSidebarPanel::MaskLayers, "invert", SidebarField::MaskLayerInvert),
];
const PANEL_PRESSES: [(OperatorId, SidebarPress); 9] = [
    (OperatorId::IMAGE_ADD_RENDER_SLOT, SidebarPress::SlotAdd),
    (OperatorId::IMAGE_REMOVE_RENDER_SLOT, SidebarPress::SlotRemove),
    (OperatorId::IMAGE_TILE_ADD, SidebarPress::TileAdd),
    (OperatorId::IMAGE_TILE_REMOVE, SidebarPress::TileRemove),
    (OperatorId::IMAGE_TILE_FILL, SidebarPress::TileFill),
    (OperatorId::IMAGE_SAMPLE_LINE, SidebarPress::SampleLine),
    (OperatorId::MASK_LAYER_NEW, SidebarPress::MaskLayerAdd),
    (OperatorId::MASK_LAYER_REMOVE, SidebarPress::MaskLayerRemove),
    (OperatorId::MASK_LAYER_MOVE, SidebarPress::MaskLayerMove),
];
const REPEAT_FIELD: &str = "SpaceImageEditor.show_repeat";
const PIXEL_COORDINATES_FIELD: &str = "SpaceUVEditor.show_pixel_coords";
const HISTOGRAM_MODE_FIELD: &str = "Histogram.mode";
const HISTOGRAM_LINE_FIELD: &str = "Histogram.show_line";
const WAVEFORM_ALPHA_FIELD: &str = "Scopes.waveform_alpha";
const WAVEFORM_MODE_FIELD: &str = "Scopes.waveform_mode";
const VECTORSCOPE_ALPHA_FIELD: &str = "Scopes.vectorscope_alpha";
const FULL_SAMPLE_FIELD: &str = "Scopes.use_full_resolution";
const ACCURACY_FIELD: &str = "Scopes.accuracy";
const MASK_FRAME_START_FIELD: &str = "Mask.frame_start";
const MASK_FRAME_END_FIELD: &str = "Mask.frame_end";
const MASK_LAYER_ALPHA_FIELD: &str = "MaskLayer.alpha";
const MASK_LAYER_INVERT_FIELD: &str = "MaskLayer.invert";
const FRACTION_STEP: f64 = 0.01;
const FRACTION_PRECISION: u8 = 3;
const SMALLEST_ASPECT: f64 = 0.1;
const LARGEST_ASPECT: f64 = 5000.0;
const LARGEST_MASK_FRAME: f64 = 1_048_574.0;

static IMAGE_SIDEBAR_TABLES: LazyLock<ImageSidebarTables> = LazyLock::new(ImageSidebarTables::read);

pub struct SidebarContent {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
    pub editing: Option<TextEditing>,
}

struct TabledPanel {
    definition: PanelDefinition,
    family: SidebarFamily,
    tab: SidebarTab,
    poll: ImageSidebarPanel,
    fields: HashMap<String, SidebarField>,
}

struct ImageSidebarTables {
    panels: Vec<TabledPanel>,
}

#[derive(Default)]
struct ResolvedRows {
    live: HashMap<String, LiveProperty>,
    values: HashMap<String, ShownValue>,
    editing: Option<TextEditing>,
}

impl ResolvedRows {
    fn placed(&mut self, drawn: DrawnRows) -> Vec<PanelRow> {
        self.values.extend(drawn.values);
        if drawn.editing.is_some() {
            self.editing = drawn.editing;
        }

        drawn.rows
    }
}

impl ImageSidebarPanel {
    fn is_in_both_editors(self) -> bool {
        matches!(self, ImageSidebarPanel::Metadata | ImageSidebarPanel::UvVertex)
    }
}

fn family_of(facts: &SidebarFacts<'_>) -> SidebarFamily {
    if facts.snapshot.is_uv_editor { SidebarFamily::Uv } else { SidebarFamily::Image }
}

fn has_table(family: SidebarFamily, tab: SidebarTab) -> bool {
    TABLES.iter().any(|(listed, listed_tab, _)| *listed == family && *listed_tab == tab)
}

fn panel_reads(facts: &SidebarFacts<'_>) -> [(&'static str, ShownValue); 17] {
    let snapshot = facts.snapshot;
    let mask = &snapshot.mask;
    let tiled = snapshot.details.as_ref().is_some_and(|details| details.source == ImageSourceShown::Tiled);
    let mode = facts.settings.mode(snapshot.in_texture_paint);
    let edited = snapshot.uv_meshes.first().filter(|_| snapshot.in_edit_mode);
    let has_object = snapshot.in_edit_mode || snapshot.in_texture_paint;
    let object_mode = match (snapshot.in_edit_mode, snapshot.in_texture_paint) {
        (true, _) => EDIT_MODE,
        (false, true) => TEXTURE_PAINT_MODE,
        (false, false) => OBJECT_MODE,
    };
    let mesh_object = (edited.is_some() || snapshot.in_texture_paint).then_some(MESH_TYPE);
    let object_read = |shown: ShownValue| if has_object { shown } else { ShownValue::Missing };
    let mesh_read = |count: usize| edited.map_or(ShownValue::Missing, |_| ShownValue::Whole(count as i64));

    [
        (ACTIVE_OBJECT_READ, ShownValue::Flag(has_object)),
        (EDIT_OBJECT_READ, ShownValue::Flag(edited.is_some())),
        (OBJECT_TYPE_READ, mesh_object.map_or(ShownValue::Missing, |found| ShownValue::Choice(found.to_owned()))),
        (OBJECT_MODE_READ, object_read(ShownValue::Choice(object_mode.to_owned()))),
        (MESH_POLYGONS_READ, mesh_read(edited.map_or(0, |mesh| mesh.corner_counts.len()))),
        (MESH_UV_LAYERS_READ, mesh_read(edited.map_or(0, |mesh| usize::from(!mesh.uvs.is_empty())))),
        (SPACE_READ, ShownValue::Flag(true)),
        (IMAGE_READ, ShownValue::Flag(facts.settings.image.is_some())),
        (SHOW_RENDER_READ, ShownValue::Flag(snapshot.shows_render_result())),
        (IMAGE_SOURCE_READ, ShownValue::Choice(if tiled { TILED_SOURCE } else { "" }.to_owned())),
        (SHOW_UV_EDIT_READ, ShownValue::Flag(snapshot.shows_uv_editing())),
        (SHOW_MASK_EDIT_READ, ShownValue::Flag(mode == ImageEditorMode::Mask)),
        (MODE_READ, ShownValue::Choice(if snapshot.is_uv_editor { UV_MODE } else { mode.raw_value() }.to_owned())),
        (MASK_READ, ShownValue::Flag(mask.active.is_some())),
        (ACTIVE_LAYER_READ, ShownValue::Flag(mask.active_layer.is_some())),
        (ACTIVE_SPLINE_READ, ShownValue::Flag(mask.has_active_spline)),
        (ACTIVE_POINT_READ, ShownValue::Flag(mask.has_active_point)),
    ]
}

fn mask_row(row: &PanelRow, facts: &SidebarFacts<'_>, resolved: &mut ResolvedRows) -> Option<PanelRow> {
    let PanelRow::Property { field, label, control, icon, enabled } = row else { return None };
    let mask = &facts.snapshot.mask;
    let path = mask_field_path(mask.active_name()?, field.path())?;
    let shown = mask.live.get(&path)?.clone();

    resolved.live.insert(path.clone(), shown);

    Some(PanelRow::Property {
        field: PanelField::of(path),
        label: label.clone(),
        control: control.clone(),
        icon: icon.clone(),
        enabled: *enabled,
    })
}

fn collect_fields(poll: ImageSidebarPanel, rows: &[PanelRow], fields: &mut HashMap<String, SidebarField>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => {
                let identifier = field.path().rsplit('.').next().unwrap_or(field.path());
                let found = PANEL_FIELDS
                    .iter()
                    .find(|(listed, name, _)| *listed == poll && *name == identifier)
                    .map(|(_, _, found)| *found);

                if let Some(found) = found {
                    fields.insert(field.path().to_owned(), found);
                }
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. } => collect_fields(poll, children, fields),
            _ => {}
        }
    }
}

fn scope_channels() -> Vec<ChoiceOption> {
    ScopeChannel::ALL.iter().map(|channel| choice_option(channel.identifier(), channel.title(), None)).collect()
}

fn number_control(minimum: f64, maximum: f64, whole: bool) -> PropertyControl {
    let (step, precision) = if whole { (1.0, 0) } else { (FRACTION_STEP, FRACTION_PRECISION) };

    PropertyControl::Number { minimum, maximum, step, precision, unit: None, soft_range: None }
}

struct SidebarBinding<'binding> {
    control_id: &'binding str,
    recorded: &'binding str,
    control: PropertyControl,
    shown: ShownValue,
    enabled: bool,
    shows_label: bool,
}

impl SidebarBinding<'_> {
    fn drawn(self, label: &str) -> DrawnRows {
        let field = BarField {
            tooltip: recorded_tooltip(self.recorded),
            label: (!self.shows_label).then(String::new),
            ..BarField::bound(self.control_id)
        };
        let row = field_row(&field, &self.control, label, None, self.enabled);

        DrawnRows { rows: vec![row], values: HashMap::from([(self.control_id.to_owned(), self.shown)]), editing: None }
    }
}

fn binding<'binding>(
    (control_id, recorded): (&'binding str, &'binding str),
    control: PropertyControl,
    shown: ShownValue,
) -> SidebarBinding<'binding> {
    SidebarBinding { control_id, recorded, control, shown, enabled: true, shows_label: true }
}

fn flag_binding<'binding>(paths: (&'binding str, &'binding str), on: bool) -> SidebarBinding<'binding> {
    binding(paths, PropertyControl::Toggle, ShownValue::Flag(on))
}

fn channel_binding<'binding>(paths: (&'binding str, &'binding str), channel: ScopeChannel) -> SidebarBinding<'binding> {
    let control = PropertyControl::Choice { options: scope_channels(), expanded: true };

    SidebarBinding {
        shows_label: false,
        ..binding(paths, control, ShownValue::Choice(channel.identifier().to_owned()))
    }
}

fn factor_binding<'binding>(paths: (&'binding str, &'binding str), factor: f32) -> SidebarBinding<'binding> {
    binding(paths, number_control(0.0, 1.0, false), ShownValue::Real(f64::from(factor)))
}

fn frame_binding<'binding>(paths: (&'binding str, &'binding str), frame: i32) -> SidebarBinding<'binding> {
    let control = number_control(-LARGEST_MASK_FRAME, LARGEST_MASK_FRAME, true);

    binding(paths, control, ShownValue::Real(f64::from(frame)))
}

fn display_rows(field: SidebarField, label: &str, facts: &SidebarFacts<'_>) -> DrawnRows {
    let snapshot = facts.snapshot;
    let settings = facts.settings;

    match field {
        SidebarField::AspectRatio => {
            let Some(picture) = snapshot.picture.as_ref() else { return DrawnRows::default() };

            let aspect = picture.display_aspect.map(f64::from);
            let control = number_control(SMALLEST_ASPECT, LARGEST_ASPECT, false);

            ImageForm::default()
                .texted(LABEL_TEXT, label)
                .controlled(DISPLAY_ASPECT_X, control.clone(), ShownValue::Real(aspect[0]))
                .controlled(DISPLAY_ASPECT_Y, control, ShownValue::Real(aspect[1]))
                .drawn(DISPLAY_ASPECT_FORM)
        }
        SidebarField::Repeat => {
            if snapshot.picture.is_none() {
                return DrawnRows::default();
            }

            let tiled = snapshot.details.as_ref().is_some_and(|details| details.source == ImageSourceShown::Tiled);

            SidebarBinding { enabled: !tiled, ..flag_binding((SHOW_REPEAT, REPEAT_FIELD), settings.shows_repeat) }
                .drawn(label)
        }
        SidebarField::PixelCoordinates => {
            if !snapshot.shows_uv_editing() {
                return DrawnRows::default();
            }

            flag_binding((SHOW_PIXEL_COORDINATES, PIXEL_COORDINATES_FIELD), settings.shows_pixel_coordinates)
                .drawn(label)
        }
        _ => {
            let scale = uv_coordinate_scale(snapshot, settings);
            let cursor = settings.uv_cursor.map(f64::from);

            ImageForm::default()
                .texted(LABEL_TEXT, label)
                .controlled(UV_CURSOR_X, coordinate_control(), ShownValue::Real(cursor[0] * scale[0]))
                .controlled(UV_CURSOR_Y, coordinate_control(), ShownValue::Real(cursor[1] * scale[1]))
                .drawn(UV_CURSOR_FORM)
        }
    }
}

fn field_rows(field: SidebarField, label: &str, facts: &SidebarFacts<'_>) -> DrawnRows {
    let settings = facts.settings;
    let mask = &facts.snapshot.mask;

    let bound = match field {
        SidebarField::AspectRatio
        | SidebarField::Repeat
        | SidebarField::PixelCoordinates
        | SidebarField::CursorLocation => return display_rows(field, label, facts),
        SidebarField::HistogramMode => channel_binding((HISTOGRAM_MODE, HISTOGRAM_MODE_FIELD), settings.histogram_mode),
        SidebarField::HistogramLine => {
            flag_binding((HISTOGRAM_LINE, HISTOGRAM_LINE_FIELD), settings.shows_histogram_line)
        }
        SidebarField::SampleLineMode => {
            channel_binding((SAMPLE_LINE_MODE, HISTOGRAM_MODE_FIELD), settings.sample_line_mode)
        }
        SidebarField::SampleLineLine => {
            flag_binding((SAMPLE_LINE_LINE, HISTOGRAM_LINE_FIELD), settings.shows_sample_line_line)
        }
        SidebarField::WaveformOpacity => {
            factor_binding((WAVEFORM_ALPHA, WAVEFORM_ALPHA_FIELD), settings.waveform_alpha)
        }
        SidebarField::WaveformMode => {
            let modes = WaveformModeShown::ALL
                .iter()
                .map(|mode| choice_option(mode.identifier(), mode.title(), None))
                .collect();
            let control = PropertyControl::Choice { options: modes, expanded: false };
            let shown = ShownValue::Choice(settings.waveform_mode.identifier().to_owned());

            binding((WAVEFORM_MODE, WAVEFORM_MODE_FIELD), control, shown)
        }
        SidebarField::VectorscopeOpacity => {
            factor_binding((VECTORSCOPE_ALPHA, VECTORSCOPE_ALPHA_FIELD), settings.vectorscope_alpha)
        }
        SidebarField::FullSample => {
            flag_binding((SCOPE_FULL_SAMPLE, FULL_SAMPLE_FIELD), settings.scopes_full_resolution)
        }
        SidebarField::Accuracy => SidebarBinding {
            enabled: !settings.scopes_full_resolution,
            ..binding(
                (SCOPE_ACCURACY, ACCURACY_FIELD),
                number_control(0.0, 100.0, false),
                ShownValue::Real(f64::from(settings.scope_accuracy_percent)),
            )
        },
        SidebarField::MaskFrameStart => frame_binding((MASK_FRAME_START, MASK_FRAME_START_FIELD), mask.frame_start),
        SidebarField::MaskFrameEnd => frame_binding((MASK_FRAME_END, MASK_FRAME_END_FIELD), mask.frame_end),
        SidebarField::MaskLayerOpacity => {
            let Some(layer) = mask.active_layer_shown() else { return DrawnRows::default() };

            factor_binding((MASK_LAYER_ALPHA, MASK_LAYER_ALPHA_FIELD), layer.alpha)
        }
        SidebarField::MaskLayerInvert => {
            let Some(layer) = mask.active_layer_shown() else { return DrawnRows::default() };

            flag_binding((MASK_LAYER_INVERT, MASK_LAYER_INVERT_FIELD), layer.invert)
        }
    };

    bound.drawn(label)
}

fn template_rows(poll: ImageSidebarPanel, template: PanelTemplate, facts: &SidebarFacts<'_>) -> Option<DrawnRows> {
    let rows = match (poll, template) {
        (ImageSidebarPanel::ActiveTool, PanelTemplate::Icon) => active_tool_template_rows(facts),
        (ImageSidebarPanel::ImageProperties, PanelTemplate::Image) => image_template_rows(facts.snapshot),
        (ImageSidebarPanel::Metadata, PanelTemplate::Metadata) => metadata_rows(facts),
        (ImageSidebarPanel::UvVertex, PanelTemplate::UvVertex) => uv_vertex_rows(facts),
        (ImageSidebarPanel::Histogram, PanelTemplate::Histogram) => histogram_rows(facts),
        (ImageSidebarPanel::SampleLine, PanelTemplate::Histogram) => sample_line_histogram_rows(facts),
        (ImageSidebarPanel::Waveform, PanelTemplate::Waveform) => waveform_rows(facts),
        (ImageSidebarPanel::Vectorscope, PanelTemplate::Vectorscope) => vectorscope_rows(facts),
        _ => return None,
    };

    Some(rows)
}

fn list_rows(poll: ImageSidebarPanel, facts: &SidebarFacts<'_>) -> Option<DrawnRows> {
    match poll {
        ImageSidebarPanel::RenderSlots => Some(render_slot_list(facts)),
        ImageSidebarPanel::UdimTiles => Some(tile_list(facts)),
        ImageSidebarPanel::MaskLayers => Some(mask_layer_list(facts)),
        _ => None,
    }
}

fn pressed_of(
    press: SidebarPress,
    choice: &OperatorChoice,
    facts: &SidebarFacts<'_>,
) -> Option<(ImageEditorPress, bool)> {
    let snapshot = facts.snapshot;
    let tile_count = snapshot.details.as_ref().map_or(0, |details| details.tiles.len());
    let has_active_layer = snapshot.mask.active_layer_shown().is_some();

    let pressed = match press {
        SidebarPress::SlotAdd => (ImageEditorPress::SlotAdd, true),
        SidebarPress::SlotRemove => (ImageEditorPress::SlotRemove, snapshot.render_slots.slots.len() > 1),
        SidebarPress::TileAdd => (ImageEditorPress::TileAdd, true),
        SidebarPress::TileRemove => (ImageEditorPress::TileRemove, tile_count > 1),
        SidebarPress::TileFill => (ImageEditorPress::TileFill, true),
        SidebarPress::SampleLine => (ImageEditorPress::SampleLineStart, snapshot.picture.is_some()),
        SidebarPress::MaskLayerAdd => (ImageEditorPress::Mask(MaskPress::LayerAdd), true),
        SidebarPress::MaskLayerRemove => (ImageEditorPress::Mask(MaskPress::LayerRemove), true),
        SidebarPress::MaskLayerMove if !has_active_layer => return None,
        SidebarPress::MaskLayerMove if choice.is_empty() => (ImageEditorPress::Mask(MaskPress::LayerUp), true),
        SidebarPress::MaskLayerMove => (ImageEditorPress::Mask(MaskPress::LayerDown), true),
    };

    Some(pressed)
}

fn operator_rows(operation: &PressedOperation, poll: ImageSidebarPanel, facts: &SidebarFacts<'_>) -> Option<DrawnRows> {
    match operation {
        PressedOperation::Template { template, .. } => template_rows(poll, *template, facts),
        PressedOperation::List(_) => list_rows(poll, facts),
        _ => None,
    }
}

fn press_of_operator(
    operation: &PressedOperation,
    facts: &SidebarFacts<'_>,
) -> Option<Option<(ImageEditorPress, bool)>> {
    let PressedOperation::Operator { operator, choice } = operation else { return None };

    let press = PANEL_PRESSES.iter().find(|(listed, _)| listed == operator).map(|(_, press)| *press)?;

    Some(pressed_of(press, choice, facts))
}

fn pressed_operator_rows(row: &PanelRow, facts: &SidebarFacts<'_>) -> Option<Vec<PanelRow>> {
    match row {
        PanelRow::Operator { operation, label, icon, .. } => {
            let Some((pressed, offered)) = press_of_operator(operation, facts)? else { return Some(Vec::new()) };

            let shown_label = if icon.is_some() { String::new() } else { label.clone() };
            let pressed_row = PanelRow::Operator {
                operation: PressedOperation::ImagePress(pressed),
                label: shown_label,
                icon: icon.clone(),
                enabled: offered,
            };

            Some(vec![aligned_row(vec![tooltip_row(label, presented_row(RowLook::PLAIN, pressed_row))])])
        }
        _ => None,
    }
}

fn resolve_row(
    row: &PanelRow,
    panel: &TabledPanel,
    facts: &SidebarFacts<'_>,
    resolved: &mut ResolvedRows,
) -> Vec<PanelRow> {
    match row {
        PanelRow::Property { field, label, .. } => match panel.fields.get(field.path()) {
            Some(found) => {
                let drawn = field_rows(*found, label, facts);

                resolved.placed(drawn)
            }
            None => {
                if let Some(shown) = mask_row(row, facts, resolved) {
                    return vec![shown];
                }

                let unvalued =
                    LiveProperty { value: ShownValue::Missing, control: None, settable: false, arrives: None };

                resolved.live.insert(field.path().to_owned(), unvalued);

                vec![row.clone()]
            }
        },
        PanelRow::Operator { operation, .. } => match operator_rows(operation, panel.poll, facts) {
            Some(drawn) => resolved.placed(drawn),
            None => pressed_operator_rows(row, facts).unwrap_or_else(|| vec![row.clone()]),
        },
        PanelRow::Tooltip { children, .. } => match children.as_slice() {
            [child @ PanelRow::Operator { operation, .. }] => match operator_rows(operation, panel.poll, facts) {
                Some(drawn) => resolved.placed(drawn),
                None => pressed_operator_rows(child, facts).unwrap_or_else(|| vec![row.clone()]),
            },
            _ => vec![row.clone()],
        },
        PanelRow::Row { children, aligned } => {
            vec![PanelRow::Row { children: resolved_rows(children, panel, facts, resolved), aligned: *aligned }]
        }
        PanelRow::Column { children, aligned, heading } => {
            vec![PanelRow::Column {
                children: resolved_rows(children, panel, facts, resolved),
                aligned: *aligned,
                heading: heading.clone(),
            }]
        }
        PanelRow::Split { factor, children } => {
            vec![PanelRow::Split { factor: *factor, children: resolved_rows(children, panel, facts, resolved) }]
        }
        PanelRow::Boxed { children } => {
            vec![PanelRow::Boxed { children: resolved_rows(children, panel, facts, resolved) }]
        }
        PanelRow::Shown { condition, children } => vec![PanelRow::Shown {
            condition: condition.clone(),
            children: resolved_rows(children, panel, facts, resolved),
        }],
        other => vec![other.clone()],
    }
}

fn resolved_rows(
    rows: &[PanelRow],
    panel: &TabledPanel,
    facts: &SidebarFacts<'_>,
    resolved: &mut ResolvedRows,
) -> Vec<PanelRow> {
    rows.iter().flat_map(|row| resolve_row(row, panel, facts, resolved)).collect()
}

fn annotation_definition(
    panel: &TabledPanel,
    facts: &SidebarFacts<'_>,
    resolved: &mut ResolvedRows,
) -> PanelDefinition {
    let annotation = &facts.snapshot.annotation;

    resolved.live.extend(annotation.live.iter().map(|(path, property)| (path.clone(), property.clone())));

    panels_of_tabs(&[panel.definition.tab.as_str()], &annotation.content)
        .into_iter()
        .find(|found| found.id == panel.definition.id)
        .unwrap_or_else(|| panel.definition.clone())
}

impl ImageSidebarTables {
    fn read() -> Self {
        let mut panels = Vec::new();

        for (family, tab, key) in TABLES {
            for definition in panels_of_tab(key) {
                let Some(poll) = PANEL_POLLS.iter().find(|(id, _)| *id == definition.id).map(|(_, poll)| *poll) else {
                    continue;
                };

                let mut fields = HashMap::new();

                collect_fields(poll, &definition.header, &mut fields);
                collect_fields(poll, &definition.body, &mut fields);
                panels.push(TabledPanel { definition: definition.clone(), family, tab, poll, fields });
            }
        }

        Self { panels }
    }

    fn closed_at_first(&self) -> BTreeSet<String> {
        self.panels
            .iter()
            .filter(|panel| panel.definition.closed_at_first)
            .map(|panel| panel.definition.id.clone())
            .collect()
    }

    fn is_shown(&self, panel: &TabledPanel, tab: SidebarTab, facts: &SidebarFacts<'_>) -> bool {
        let family = family_of(facts);
        let in_family = panel.family == family
            || panel.poll.is_in_both_editors()
            || (panel.family == SidebarFamily::Image && !has_table(family, tab));

        panel.tab == tab && in_family
    }

    fn shown_definitions(
        &self,
        tab: SidebarTab,
        facts: &SidebarFacts<'_>,
        resolved: &mut ResolvedRows,
    ) -> Vec<PanelDefinition> {
        let mut shown: Vec<_> = self.panels.iter().filter(|panel| self.is_shown(panel, tab, facts)).collect();

        shown.sort_by_key(|panel| panel.poll == ImageSidebarPanel::Metadata);

        shown
            .into_iter()
            .map(|panel| match panel.poll {
                ImageSidebarPanel::Annotation => annotation_definition(panel, facts, resolved),
                _ => PanelDefinition {
                    header: resolved_rows(&panel.definition.header, panel, facts, resolved),
                    body: resolved_rows(&panel.definition.body, panel, facts, resolved),
                    ..panel.definition.clone()
                },
            })
            .collect()
    }
}

pub fn panels_closed_at_first() -> BTreeSet<String> {
    IMAGE_SIDEBAR_TABLES.closed_at_first()
}

pub fn sidebar_content(facts: &SidebarFacts<'_>, tab: SidebarTab, closed: &BTreeSet<String>) -> SidebarContent {
    let mut resolved = ResolvedRows::default();
    let definitions = IMAGE_SIDEBAR_TABLES.shown_definitions(tab, facts, &mut resolved);
    let ResolvedRows { live, mut values, editing } = resolved;

    values.extend(live.iter().map(|(path, property)| (path.clone(), property.value.clone())));
    values.extend(panel_reads(facts).map(|(path, shown)| (path.to_owned(), shown)));

    let opened: HashMap<String, bool> =
        definitions.iter().map(|definition| (definition.id.clone(), !closed.contains(&definition.id))).collect();
    let layout = region_layout_of(&definitions, &opened, &live, &values, &PanelStateContext::default());

    SidebarContent { layout, values, editing }
}
