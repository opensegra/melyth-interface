use std::collections::BTreeMap;

use melyth_action_values::document::preferences::scope::ScopeWaveformMode;
use melyth_actions_core::uv::{UvSelectOperation, UvStretchKind};
use melyth_foundation::raster::{DisplayChannels, Histogram};
use melyth_action_values::screen_rect::ScreenPoint;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::editor_area_state::uv_editor_state::{UVEdgeDisplay, UVEditorTool, UVModal, UVSelectTool};
use melyth_screen_values::image_view_geometry::image_grid_lines::ImageGridShape;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
pub enum ScopeChannel {
    #[serde(rename = "LUMA")]
    Luma,
    #[default]
    #[serde(rename = "RGB")]
    Rgb,
    #[serde(rename = "R")]
    Red,
    #[serde(rename = "G")]
    Green,
    #[serde(rename = "B")]
    Blue,
    #[serde(rename = "A")]
    Alpha,
}

impl ScopeChannel {
    pub const ALL: [ScopeChannel; 6] = [
        ScopeChannel::Luma,
        ScopeChannel::Rgb,
        ScopeChannel::Red,
        ScopeChannel::Green,
        ScopeChannel::Blue,
        ScopeChannel::Alpha,
    ];

    pub fn raw_value(self) -> &'static str {
        match self {
            ScopeChannel::Luma => "LUMA",
            ScopeChannel::Rgb => "RGB",
            ScopeChannel::Red => "R",
            ScopeChannel::Green => "G",
            ScopeChannel::Blue => "B",
            ScopeChannel::Alpha => "A",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ScopeChannel::Luma => "Luma",
            ScopeChannel::Rgb => "RGB",
            ScopeChannel::Red => "R",
            ScopeChannel::Green => "G",
            ScopeChannel::Blue => "B",
            ScopeChannel::Alpha => "A",
        }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ImageSampleLine {
    pub start: ScreenPoint,
    pub end: ScreenPoint,
}

impl ImageSampleLine {
    pub fn new(start: ScreenPoint, end: ScreenPoint) -> ImageSampleLine {
        ImageSampleLine { start, end }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(default, rename_all = "snake_case")]
pub struct ImageAreaState {
    pub image: Option<u64>,
    pub chosen_mode: Option<ImageEditorMode>,
    pub is_pinned: bool,
    pub zoom: Option<f64>,
    pub centre: ScreenPoint,
    pub channels: DisplayChannels,
    pub shows_repeat: bool,
    pub shows_metadata: bool,
    pub shows_gizmo: bool,
    pub shows_navigate_gizmo: bool,
    pub shows_active_node_gizmo: bool,
    pub shows_overlays: bool,
    pub shows_grid: bool,
    pub grid_over_image: bool,
    pub grid_shape: ImageGridShape,
    pub grid_subdivisions: Vec<i64>,
    pub tile_grid: Vec<i64>,
    pub shows_stretch: bool,
    pub stretch_kind: UvStretchKind,
    pub stretch_opacity: f64,
    pub uv_opacity: f64,
    pub edge_display: UVEdgeDisplay,
    pub shows_modified_edges: bool,
    pub shows_faces: bool,
    pub shows_uv: bool,
    pub uv_face_opacity: f64,
    pub uv_edge_opacity: f64,
    pub uv_cursor: ScreenPoint,
    pub uv_modal: Option<UVModal>,
    pub uv_select_tool: UVSelectTool,
    pub uv_tool: UVEditorTool,
    pub uv_tool_select_mode: UvSelectOperation,
    pub uv_circle_radius: f64,
    pub locks_bounds: bool,
    pub shows_pixel_coordinates: bool,
    pub live_unwrap: bool,
    pub followed_image: Option<u64>,
    pub asks_new_image: bool,
    pub histogram_mode: ScopeChannel,
    pub shows_histogram_line: bool,
    pub waveform_alpha: f64,
    pub waveform_mode: ScopeWaveformMode,
    pub vectorscope_alpha: f64,
    pub scope_accuracy: f64,
    pub scopes_full_resolution: bool,
    pub draws_sample_line: bool,
    pub sample_line: Option<ImageSampleLine>,
    pub sample_line_histogram: Option<Histogram>,
    pub sample_line_mode: ScopeChannel,
    pub shows_sample_line_line: bool,
}

impl Default for ImageAreaState {
    fn default() -> ImageAreaState {
        ImageAreaState {
            image: None,
            chosen_mode: None,
            is_pinned: false,
            zoom: None,
            centre: ScreenPoint::default(),
            channels: DisplayChannels::ColorAlpha,
            shows_repeat: false,
            shows_metadata: false,
            shows_gizmo: true,
            shows_navigate_gizmo: true,
            shows_active_node_gizmo: true,
            shows_overlays: true,
            shows_grid: true,
            grid_over_image: false,
            grid_shape: ImageGridShape::Dynamic,
            grid_subdivisions: vec![10, 10],
            tile_grid: vec![1, 1],
            shows_stretch: false,
            stretch_kind: UvStretchKind::Angle,
            stretch_opacity: 1.0,
            uv_opacity: 1.0,
            edge_display: UVEdgeDisplay::Outline,
            shows_modified_edges: false,
            shows_faces: true,
            shows_uv: true,
            uv_face_opacity: 1.0,
            uv_edge_opacity: 1.0,
            uv_cursor: ScreenPoint::default(),
            uv_modal: None,
            uv_select_tool: UVSelectTool::Box,
            uv_tool: UVEditorTool::SelectBox,
            uv_tool_select_mode: UvSelectOperation::Set,
            uv_circle_radius: 25.0,
            locks_bounds: false,
            shows_pixel_coordinates: false,
            live_unwrap: false,
            followed_image: None,
            asks_new_image: false,
            histogram_mode: ScopeChannel::Rgb,
            shows_histogram_line: false,
            waveform_alpha: 0.3,
            waveform_mode: ScopeWaveformMode::Luma,
            vectorscope_alpha: 0.3,
            scope_accuracy: 30.0,
            scopes_full_resolution: false,
            draws_sample_line: false,
            sample_line: None,
            sample_line_histogram: None,
            sample_line_mode: ScopeChannel::Rgb,
            shows_sample_line_line: false,
        }
    }
}

impl ImageAreaState {
    pub fn stored_or_default(stored: Option<ImageAreaState>) -> ImageAreaState {
        stored.unwrap_or_default()
    }

    pub fn mode(&self, viewport_mode: ViewportMode) -> ImageEditorMode {
        ImageEditorMode::shown(self.chosen_mode, viewport_mode)
    }
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ImageAreaStore {
    areas: BTreeMap<String, ImageAreaState>,
    focused_area: Option<String>,
}

impl ImageAreaStore {
    pub fn state(&self, area: &str) -> ImageAreaState {
        ImageAreaState::stored_or_default(self.areas.get(area).cloned())
    }

    pub fn areas(&self) -> &BTreeMap<String, ImageAreaState> {
        &self.areas
    }

    pub fn focused_area(&self) -> Option<&str> {
        self.focused_area.as_deref()
    }

    pub fn update(&mut self, area: &str, change: impl FnOnce(&mut ImageAreaState)) {
        let mut changed = self.state(area);

        change(&mut changed);

        if self.areas.get(area) != Some(&changed) {
            self.areas.insert(area.to_owned(), changed);
        }
    }

    pub fn focus(&mut self, area: &str) {
        self.focused_area = Some(area.to_owned());
    }

    pub fn show(&mut self, image: Option<u64>, area: &str) {
        self.update(area, |shown| {
            if shown.image != image {
                shown.zoom = None;
                shown.centre = ScreenPoint::default();
            }

            shown.image = image;
        });
    }

    pub fn follow(&mut self, image: Option<u64>, area: &str) {
        let shown = self.state(area);

        let Some(image) = image.filter(|image| Some(*image) != shown.followed_image) else { return };

        self.update(area, |state| state.followed_image = Some(image));

        if !shown.is_pinned {
            self.show(Some(image), area);
        }
    }
}
