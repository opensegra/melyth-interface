use melyth_interface_draw::layout_tree::CurvePoints;

shown_choice!(ImageSourceShown default File {
    File => "file", "Single Image";
    Sequence => "sequence", "Image Sequence";
    Movie => "movie", "Movie";
    Generated => "generated", "Generated";
    Viewer => "viewer", "Viewer";
    Tiled => "tiled", "UDIM Tiles";
});

impl ImageSourceShown {
    pub const CHOSEN: [Self; 5] = [Self::File, Self::Sequence, Self::Movie, Self::Generated, Self::Tiled];

    pub fn is_animated(self) -> bool {
        matches!(self, Self::Sequence | Self::Movie)
    }
}

shown_choice!(GeneratedKindShown default UvGrid {
    Blank => "blank", "Blank";
    UvGrid => "uv_grid", "UV Grid";
    ColourGrid => "color_grid", "Color Grid";
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneratedShown {
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub kind: GeneratedKindShown,
    pub colour: [f32; 4],
    pub is_float: bool,
}

impl Default for GeneratedShown {
    fn default() -> Self {
        Self {
            width_pixels: 1024,
            height_pixels: 1024,
            kind: GeneratedKindShown::UvGrid,
            colour: [0.0, 0.0, 0.0, 1.0],
            is_float: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TileShown {
    pub number: i32,
    pub label: String,
    pub is_filled: bool,
}

impl TileShown {
    pub fn shown_label(&self) -> String {
        if self.label.is_empty() { self.number.to_string() } else { format!("{} {}", self.number, self.label) }
    }
}

pub const ALPHA_MODES: [(&str, &str); 4] =
    [("straight", "Straight"), ("premul", "Premultiplied"), ("channel_packed", "Channel Packed"), ("none", "None")];

#[derive(Clone, Debug, PartialEq)]
pub struct AnimatedImageShown {
    pub frame_duration: i32,
    pub frame_start: i32,
    pub frame_offset: i32,
    pub uses_cyclic: bool,
    pub uses_auto_refresh: bool,
    pub uses_deinterlace: bool,
    pub movie_frame_count: u64,
    pub missing_driver: Option<String>,
}

impl Default for AnimatedImageShown {
    fn default() -> Self {
        Self {
            frame_duration: 100,
            frame_start: 1,
            frame_offset: 0,
            uses_cyclic: false,
            uses_auto_refresh: false,
            uses_deinterlace: false,
            movie_frame_count: 0,
            missing_driver: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageDetails {
    pub source: ImageSourceShown,
    pub filepath: String,
    pub is_packed: bool,
    pub is_dirty: bool,
    pub generated: GeneratedShown,
    pub colour_space: String,
    pub alpha_mode: String,
    pub uses_half_precision: bool,
    pub uses_view_as_render: bool,
    pub seam_margin_pixels: i32,
    pub is_float: bool,
    pub has_alpha: bool,
    pub tiles: Vec<TileShown>,
    pub active_tile: usize,
    pub multiview: MultiViewShown,
    pub animated: AnimatedImageShown,
}

pub const STEREO_DISPLAY_MODES: [(&str, &str); 4] =
    [("ANAGLYPH", "Anaglyph"), ("INTERLACE", "Interlace"), ("SIDEBYSIDE", "Side-by-Side"), ("TOPBOTTOM", "Top-Bottom")];
pub const ANAGLYPH_TYPES: [(&str, &str); 3] =
    [("RED_CYAN", "Red-Cyan"), ("GREEN_MAGENTA", "Green-Magenta"), ("YELLOW_BLUE", "Yellow-Blue")];
pub const INTERLACE_TYPES: [(&str, &str); 3] = [
    ("ROW_INTERLEAVED", "Row Interleaved"),
    ("COLUMN_INTERLEAVED", "Column Interleaved"),
    ("CHECKERBOARD_INTERLEAVED", "Checkerboard Interleaved"),
];
pub const INDIVIDUAL_VIEWS: &str = "INDIVIDUAL";
pub const STEREO_VIEWS: &str = "STEREO_3D";

#[derive(Clone, Debug, PartialEq)]
pub struct StereoFormatShown {
    pub display_mode: String,
    pub anaglyph_type: String,
    pub interlace_type: String,
    pub uses_interlace_swap: bool,
    pub uses_crosseyed: bool,
    pub uses_squeezed_frame: bool,
}

impl Default for StereoFormatShown {
    fn default() -> Self {
        Self {
            display_mode: "ANAGLYPH".to_owned(),
            anaglyph_type: "RED_CYAN".to_owned(),
            interlace_type: "ROW_INTERLEAVED".to_owned(),
            uses_interlace_swap: false,
            uses_crosseyed: false,
            uses_squeezed_frame: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiViewShown {
    pub scene_uses_views: bool,
    pub uses_multiview: bool,
    pub views_format: String,
    pub stereo: StereoFormatShown,
}

impl Default for MultiViewShown {
    fn default() -> Self {
        Self {
            scene_uses_views: false,
            uses_multiview: false,
            views_format: INDIVIDUAL_VIEWS.to_owned(),
            stereo: StereoFormatShown::default(),
        }
    }
}

impl ImageDetails {
    pub fn described_pixels(&self, width_pixels: u32, height_pixels: u32) -> String {
        let channels = if self.has_alpha { "RGBA" } else { "RGB" };
        let depth = if self.is_float { "float" } else { "byte" };

        format!("{width_pixels} x {height_pixels}, {channels} {depth}")
    }
}

const FIELD_SEPARATOR: &str = ": ";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MetadataShown {
    pub top_left: Option<String>,
    pub top_right: Option<String>,
    pub top_lines: Vec<String>,
    pub note: Option<String>,
    pub bottom_lines: Vec<String>,
    pub bottom_row: Vec<String>,
}

impl MetadataShown {
    pub fn is_empty(&self) -> bool {
        self.top_left.is_none()
            && self.top_right.is_none()
            && self.top_lines.is_empty()
            && self.note.is_none()
            && self.bottom_lines.is_empty()
            && self.bottom_row.is_empty()
    }

    pub fn fields(&self) -> Vec<(&str, &str)> {
        self.top_left
            .iter()
            .chain(&self.note)
            .chain(&self.top_lines)
            .chain(&self.bottom_row)
            .chain(&self.top_right)
            .chain(&self.bottom_lines)
            .filter_map(|line| line.split_once(FIELD_SEPARATOR))
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderSlotShown {
    pub name: String,
    pub is_rendered: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderSlotsShown {
    pub slots: Vec<RenderSlotShown>,
    pub active: usize,
    pub last_rendered: Option<usize>,
    pub passes: Vec<String>,
    pub shown_pass: String,
    pub views: Vec<String>,
    pub shown_view: String,
    pub is_stereo: bool,
    pub shows_stereo: bool,
    pub metadata: MetadataShown,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageViewsShown {
    pub views: Vec<String>,
    pub view: String,
    pub is_stereo: bool,
    pub shows_stereo: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UvSculptShown {
    pub size_pixels: f64,
    pub strength: f64,
    pub falloff: String,
    pub locks_borders: bool,
    pub sculpts_all_islands: bool,
    pub relax_method: String,
    pub falloff_curve: Vec<CurvePoints>,
    pub falloff_view: [f32; 4],
}

impl Default for UvSculptShown {
    fn default() -> Self {
        Self {
            size_pixels: 100.0,
            strength: 1.0,
            falloff: "smooth".to_owned(),
            locks_borders: false,
            sculpts_all_islands: false,
            relax_method: "laplacian".to_owned(),
            falloff_curve: Vec::new(),
            falloff_view: [0.0, 0.0, 1.0, 1.0],
        }
    }
}

pub const SCULPT_FALLOFFS: [(&str, &str); 10] = [
    ("smooth", "Smooth"),
    ("smoother", "Smoother"),
    ("sphere", "Sphere"),
    ("root", "Root"),
    ("sharp", "Sharp"),
    ("lin", "Linear"),
    ("pow4", "Sharper"),
    ("invsquare", "Inverse Square"),
    ("constant", "Constant"),
    ("custom", "Custom"),
];

pub const RELAX_METHODS: [(&str, &str); 3] = [("laplacian", "Laplacian"), ("hc", "HC"), ("cotan", "Geometry")];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownSampledPixel {
    pub x: u32,
    pub y: u32,
    pub channels: usize,
    pub bytes: Option<Vec<u32>>,
    pub floats: Option<Vec<f32>>,
    pub display: [f32; 3],
    pub hsv: [f32; 3],
    pub luminance: f32,
}

impl ShownSampledPixel {
    pub fn readout_before_swatch(&self) -> String {
        let names = ["R", "G", "B", "A"];
        let mut parts = vec![format!("X:{}  Y:{}", self.x, self.y)];

        if let Some(bytes) = &self.bytes {
            parts.push(
                names
                    .iter()
                    .take(self.channels)
                    .zip(bytes)
                    .map(|(name, byte)| format!("{name}:{byte}"))
                    .collect::<Vec<_>>()
                    .join("  "),
            );
        } else if let Some(floats) = &self.floats {
            parts.push(
                names
                    .iter()
                    .take(self.channels)
                    .zip(floats)
                    .map(|(name, float)| format!("{name}:{float:.5}"))
                    .collect::<Vec<_>>()
                    .join("  "),
            );
        }

        parts.join("  |  ")
    }

    pub fn readout_after_swatch(&self) -> String {
        let display = format!("Display  R:{:.4}  G:{:.4}  B:{:.4}", self.display[0], self.display[1], self.display[2]);
        let channels =
            format!("H:{:.4}  S:{:.4}  V:{:.4}  L:{:.4}", self.hsv[0], self.hsv[1], self.hsv[2], self.luminance);

        format!("{display}  |  {channels}")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistogramShown {
    pub red: Vec<f32>,
    pub green: Vec<f32>,
    pub blue: Vec<f32>,
    pub alpha: Vec<f32>,
    pub luma: Vec<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScopesShown {
    pub histogram: HistogramShown,
    pub waveform: Vec<Vec<f32>>,
    pub waveform_columns: usize,
    pub waveform_rows: usize,
    pub vectorscope: Vec<f32>,
    pub vectorscope_side: usize,
}

shown_choice!(WaveformModeShown default Luma {
    Luma => "luma", "Luma";
    RgbParade => "rgb_parade", "Parade";
    Ycc601 => "ycc_601", "YCbCr (ITU 601)";
    Ycc709 => "ycc_709", "YCbCr (ITU 709)";
    YccJpeg => "ycc_jpeg", "YCbCr (JPEG)";
    Rgb => "rgb", "Red Green Blue";
});

shown_choice!(StretchKindShown default Angle {
    Angle => "angle", "Angle";
    Area => "area", "Area";
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScopeRequest {
    pub accuracy_percent: f32,
    pub full_resolution: bool,
    pub waveform_mode: WaveformModeShown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StretchRequest {
    pub kind: StretchKindShown,
    pub aspect: [f32; 2],
}
