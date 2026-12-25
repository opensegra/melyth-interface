use crate::image_editor::image_editor_shown::{StretchKindShown, WaveformModeShown};
use crate::image_editor::mask_editor_tools::MaskEditorTool;
use crate::image_editor::uv_editor_tools::{BoxPurpose, OneShotSelect, UvEditorTool};
use crate::layout::header_side::HeaderSide;
use melyth_actions::annotation_action::AnnotateMode;
use melyth_actions_core::uv::uv_action::UvSelectOperation;
use melyth_screen_values::image_view_geometry::image_grid_lines::ImageGridShape;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewEditorTool {
    #[default]
    Sample,
    Annotate,
    AnnotateLine,
    AnnotatePolygon,
    AnnotateEraser,
}

impl ViewEditorTool {
    pub const ALL: [Self; 5] =
        [Self::Sample, Self::Annotate, Self::AnnotateLine, Self::AnnotatePolygon, Self::AnnotateEraser];

    pub fn title(self) -> &'static str {
        match self {
            Self::Sample => "Sample",
            Self::Annotate => "Annotate",
            Self::AnnotateLine => "Annotate Line",
            Self::AnnotatePolygon => "Annotate Polygon",
            Self::AnnotateEraser => "Annotate Eraser",
        }
    }

    pub fn from_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.title() == title)
    }

    pub fn annotate_mode(self) -> Option<AnnotateMode> {
        match self {
            Self::Annotate => Some(AnnotateMode::Draw),
            Self::AnnotateLine => Some(AnnotateMode::DrawStraight),
            Self::AnnotatePolygon => Some(AnnotateMode::DrawPoly),
            Self::AnnotateEraser => Some(AnnotateMode::Eraser),
            Self::Sample => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShownChannels {
    #[default]
    ColourAlpha,
    Colour,
    Alpha,
    Red,
    Green,
    Blue,
}

impl ShownChannels {
    pub const ALL: [Self; 6] = [Self::ColourAlpha, Self::Colour, Self::Alpha, Self::Red, Self::Green, Self::Blue];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::ColourAlpha => "color_alpha",
            Self::Colour => "color",
            Self::Alpha => "alpha",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::ColourAlpha => "Color & Alpha",
            Self::Colour => "Color",
            Self::Alpha => "Alpha",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
        }
    }

    pub fn engine_name(self) -> &'static str {
        match self {
            Self::ColourAlpha => "COLOR_ALPHA",
            Self::Colour => "COLOR",
            Self::Alpha => "ALPHA",
            Self::Red => "RED",
            Self::Green => "GREEN",
            Self::Blue => "BLUE",
        }
    }

    pub fn slot(self) -> u64 {
        self as u64
    }

    pub fn from_slot(slot: u64) -> Option<Self> {
        usize::try_from(slot).ok().and_then(|index| Self::ALL.get(index).copied())
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::ColourAlpha => "IMAGE_RGB_ALPHA",
            Self::Colour => "IMAGE_RGB",
            Self::Alpha => "IMAGE_ALPHA",
            Self::Red => "COLOR_RED",
            Self::Green => "COLOR_GREEN",
            Self::Blue => "COLOR_BLUE",
        }
    }

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|channels| channels.identifier() == identifier)
    }
}

shown_choice!(UvEdgeDisplay default Outline {
    Outline => "outline", "Outline";
    Dash => "dash", "Dash";
    Black => "black", "Black";
    White => "white", "White";
});

shown_choice!(SidebarTab default Image {
    Image => "image", "Image";
    Tool => "tool", "Tool";
    Mask => "mask", "Mask";
    View => "view", "View";
    Scopes => "scopes", "Scopes";
});

shown_choice!(ScopeChannel default Rgb {
    Luma => "luma", "Luma";
    Rgb => "rgb", "RGB";
    Red => "red", "R";
    Green => "green", "G";
    Blue => "blue", "B";
    Alpha => "alpha", "A";
});

const WORKSPACES_WITHOUT_UV_FACES: [&str; 2] = ["texture-paint", "shading"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceStart<'start> {
    pub workspace_id: &'start str,
    pub shows_toolbar: bool,
    pub shows_tool_settings: bool,
    pub shows_sidebar: bool,
    pub image: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageCentre {
    pub x_pixels: f64,
    pub y_pixels: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageAreaSettings {
    pub image: Option<u64>,
    pub followed_image: Option<u64>,
    pub chosen_mode: Option<ImageEditorMode>,
    pub is_pinned: bool,
    pub zoom: Option<f64>,
    pub centre: ImageCentre,
    pub channels: ShownChannels,
    pub shows_repeat: bool,
    pub shows_gizmo: bool,
    pub shows_navigate_gizmo: bool,
    pub shows_active_node_gizmo: bool,
    pub shows_overlays: bool,
    pub shows_grid: bool,
    pub grid_over_image: bool,
    pub grid_shape: ImageGridShape,
    pub shows_faces: bool,
    pub shows_modified_edges: bool,
    pub edge_display: UvEdgeDisplay,
    pub uv_opacity: f32,
    pub uv_face_opacity: f32,
    pub uv_edge_opacity: f32,
    pub uv_cursor: [f32; 2],
    pub shows_pixel_coordinates: bool,
    pub shows_sidebar: bool,
    pub sidebar_tab: Option<SidebarTab>,
    pub shows_toolbar: bool,
    pub shows_tool_settings: bool,
    pub shows_metadata: bool,
    pub shows_text_info: bool,
    pub shows_render_region: bool,
    pub passepartout_alpha: f32,
    pub shows_uv: bool,
    pub grid_subdivisions: [i64; 2],
    pub tile_grid: [i64; 2],
    pub shows_stretch: bool,
    pub stretch_kind: StretchKindShown,
    pub stretch_opacity: f32,
    pub uv_tool: UvEditorTool,
    pub mask_tool: MaskEditorTool,
    pub view_tool: ViewEditorTool,
    pub uv_tool_select_mode: UvSelectOperation,
    pub uv_circle_radius_pixels: f64,
    pub one_shot_select: OneShotSelect,
    pub locks_bounds: bool,
    pub live_unwrap: bool,
    pub histogram_mode: ScopeChannel,
    pub shows_histogram_line: bool,
    pub waveform_alpha: f32,
    pub waveform_mode: WaveformModeShown,
    pub vectorscope_alpha: f32,
    pub scope_accuracy_percent: f32,
    pub scopes_full_resolution: bool,
    pub sample_line_mode: ScopeChannel,
    pub shows_sample_line_line: bool,
    pub sample_line: Option<[[f32; 2]; 2]>,
    pub draws_sample_line: bool,
    pub sample_pixel: Option<[u32; 2]>,
    pub sample_size: u32,
    pub boxing: Option<BoxPurpose>,
    pub remembered_tools: Vec<(String, String)>,
    pub shows_menus: bool,
    pub header_side: HeaderSide,
}

impl Default for ImageAreaSettings {
    fn default() -> Self {
        Self {
            image: None,
            followed_image: None,
            chosen_mode: None,
            is_pinned: false,
            zoom: None,
            centre: ImageCentre::default(),
            channels: ShownChannels::ColourAlpha,
            shows_repeat: false,
            shows_gizmo: true,
            shows_navigate_gizmo: true,
            shows_active_node_gizmo: true,
            shows_overlays: true,
            shows_grid: true,
            grid_over_image: false,
            grid_shape: ImageGridShape::Dynamic,
            shows_faces: true,
            shows_modified_edges: false,
            edge_display: UvEdgeDisplay::Outline,
            uv_opacity: 1.0,
            uv_face_opacity: 1.0,
            uv_edge_opacity: 1.0,
            uv_cursor: [0.0, 0.0],
            shows_pixel_coordinates: false,
            shows_sidebar: false,
            sidebar_tab: None,
            shows_toolbar: true,
            shows_tool_settings: false,
            shows_metadata: false,
            shows_text_info: false,
            shows_render_region: false,
            passepartout_alpha: 0.5,
            shows_uv: true,
            grid_subdivisions: [10, 10],
            tile_grid: [1, 1],
            shows_stretch: false,
            stretch_kind: StretchKindShown::Angle,
            stretch_opacity: 1.0,
            uv_tool: UvEditorTool::SelectBox,
            mask_tool: MaskEditorTool::SelectBox,
            view_tool: ViewEditorTool::Sample,
            uv_tool_select_mode: UvSelectOperation::Set,
            uv_circle_radius_pixels: 25.0,
            one_shot_select: OneShotSelect::None,
            locks_bounds: false,
            live_unwrap: false,
            histogram_mode: ScopeChannel::Rgb,
            shows_histogram_line: false,
            waveform_alpha: 0.3,
            waveform_mode: WaveformModeShown::Luma,
            vectorscope_alpha: 0.3,
            scope_accuracy_percent: 30.0,
            scopes_full_resolution: false,
            sample_line_mode: ScopeChannel::Rgb,
            shows_sample_line_line: false,
            sample_line: None,
            draws_sample_line: false,
            sample_pixel: None,
            sample_size: 1,
            boxing: None,
            remembered_tools: Vec::new(),
            shows_menus: true,
            header_side: HeaderSide::Top,
        }
    }
}

impl ImageAreaSettings {
    pub fn mode(&self, in_texture_paint: bool) -> ImageEditorMode {
        self.chosen_mode.unwrap_or(if in_texture_paint { ImageEditorMode::Paint } else { ImageEditorMode::View })
    }

    pub fn show_image(&mut self, image: Option<u64>) {
        if self.image != image {
            self.zoom = None;
            self.centre = ImageCentre::default();
        }

        self.image = image;
    }

    pub fn start_in_workspace(&mut self, start: &WorkspaceStart<'_>) {
        self.shows_toolbar = start.shows_toolbar;
        self.shows_tool_settings = start.shows_tool_settings;
        self.shows_sidebar = start.shows_sidebar;
        if WORKSPACES_WITHOUT_UV_FACES.contains(&start.workspace_id) {
            self.uv_face_opacity = 0.0;
        }
        if self.image.is_none() {
            self.show_image(start.image);
        }
    }

    pub fn follow_image(&mut self, image: Option<u64>) {
        let Some(image) = image.filter(|image| Some(*image) != self.followed_image) else { return };

        self.followed_image = Some(image);

        if !self.is_pinned {
            self.show_image(Some(image));
        }
    }
}
