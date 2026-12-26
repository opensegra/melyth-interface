use crate::layout::header_side::HeaderSide;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const SCRUB_HEIGHT_POINTS: f32 = 23.0;
pub const CHANNEL_HEIGHT_UNITS: f32 = 0.8;
pub const CHANNEL_SKIP_UNITS: f32 = 0.1;
pub const NLA_TRACK_HEIGHT_UNITS: f32 = 1.2;
pub const CHANNEL_LIST_WIDTH_POINTS: f32 = 200.0;
pub const SIDEBAR_WIDTH_POINTS: f32 = 220.0;
pub const MARKER_BAND_POINTS: f32 = 34.0;
const SMALLEST_KEYFRAME_SCALE: f32 = 0.1;
pub const KEY_ICON_UNITS: f32 = 0.5;
pub const CURVE_PICK_RADIUS_POINTS: f32 = 8.0;
pub const CHANNEL_ICON_UNITS: f32 = 0.8;
pub const CHANNEL_INDENT_UNITS: f32 = 0.35;
pub const CHANNEL_NO_EXPAND_PAD_UNITS: f32 = 0.2;
pub const CHANNEL_TEXT_DROP_UNITS: f32 = 0.2;
pub const COLOUR_BAND_UNITS: f32 = 0.3;
pub const COLOUR_BAND_VISIBILITY_FACTOR: f32 = 1.5;
pub const SLIDER_WIDTH_UNITS: f32 = 4.0;
pub const RENAME_LEAST_WIDTH_UNITS: f32 = 1.0;
pub const SCROLL_BAR_UNITS: f32 = 0.45;
pub const SCROLL_BAR_OUTLINE_LINES: f32 = 2.0;
pub const MARKER_NAME_ICON_FACTOR: f32 = 0.6;
pub const GROUP_COLOUR_RECT_ICON_FACTOR: f32 = 0.5;
pub const SMALLEST_GRID_GAP_POINTS: f32 = 45.0;
pub const SMALLEST_VALUE_GAP_POINTS: f32 = 30.0;
pub const RULER_BASELINE_BELOW_CENTRE_POINTS: f32 = 4.0;

pub fn widget_unit_points() -> f32 {
    reference_scale_roots().widget_unit_points()
}

pub fn usable_keyframe_scale(factor: f32) -> f32 {
    if factor < SMALLEST_KEYFRAME_SCALE { 1.0 } else { factor }
}

pub fn keyframe_scale_factor() -> f32 {
    static HELD: DrawnNumber = DrawnNumber::new("dopesheet_editor.keyframe_scale_factor", 1.0);

    usable_keyframe_scale(HELD.drawn())
}

pub fn channel_row_points() -> f32 {
    CHANNEL_HEIGHT_UNITS * keyframe_scale_factor() * widget_unit_points()
}

pub fn channel_skip_points() -> f32 {
    CHANNEL_SKIP_UNITS * widget_unit_points()
}

pub fn channel_step_points() -> f32 {
    channel_row_points() + channel_skip_points()
}

pub fn nla_track_points() -> f32 {
    NLA_TRACK_HEIGHT_UNITS * widget_unit_points()
}

pub fn row_height_points_of(editor: AnimationEditorKind) -> f32 {
    match editor {
        AnimationEditorKind::NonlinearAnimation => nla_track_points(),
        AnimationEditorKind::DopeSheet | AnimationEditorKind::Graph | AnimationEditorKind::Drivers => {
            channel_row_points()
        }
    }
}

pub fn row_step_points_of(editor: AnimationEditorKind) -> f32 {
    row_height_points_of(editor) + channel_skip_points()
}

pub fn plain_key_icon_side_points() -> f32 {
    KEY_ICON_UNITS * widget_unit_points()
}

pub fn key_icon_side_points() -> f32 {
    keyframe_scale_factor() * plain_key_icon_side_points()
}

pub fn channel_icon_width_points() -> f32 {
    CHANNEL_ICON_UNITS * widget_unit_points()
}

pub fn channel_indent_points() -> f32 {
    CHANNEL_INDENT_UNITS * widget_unit_points()
}

pub fn channel_no_expand_pad_points() -> f32 {
    CHANNEL_NO_EXPAND_PAD_UNITS * widget_unit_points()
}

pub fn channel_text_drop_points() -> f32 {
    CHANNEL_TEXT_DROP_UNITS * widget_unit_points()
}

pub fn colour_band_width_points() -> f32 {
    COLOUR_BAND_UNITS * widget_unit_points()
}

pub fn colour_band_visibility_offset_points() -> f32 {
    COLOUR_BAND_VISIBILITY_FACTOR * colour_band_width_points()
}

pub fn group_colour_rect_width_points() -> f32 {
    GROUP_COLOUR_RECT_ICON_FACTOR * channel_icon_width_points()
}

pub fn slider_width_points() -> f32 {
    SLIDER_WIDTH_UNITS * widget_unit_points()
}

pub fn rename_least_width_points() -> f32 {
    RENAME_LEAST_WIDTH_UNITS * widget_unit_points()
}

pub fn scroll_bar_width_points() -> f32 {
    let roots = reference_scale_roots();

    SCROLL_BAR_UNITS * roots.widget_unit_points() + SCROLL_BAR_OUTLINE_LINES * f32::from(roots.pixel_size_lines)
}

pub fn marker_name_offset_points() -> f32 {
    MARKER_NAME_ICON_FACTOR * reference_scale_roots().icon_size_points()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditorGeometry {
    pub header: PointRect,
    pub channel_list: PointRect,
    pub canvas: PointRect,
    pub scrub_strip: PointRect,
    pub plot: PointRect,
    pub rows: PointRect,
    pub marker_band: Option<PointRect>,
    pub sidebar: Option<PointRect>,
    pub footer: Option<PointRect>,
    pub row_height_points: f32,
    pub row_step_points: f32,
}

impl EditorGeometry {
    pub fn of_region(
        editor: AnimationEditorKind,
        width_points: f32,
        height_points: f32,
        channels_shown: bool,
        sidebar_shown: bool,
        markers_shown: bool,
        side: HeaderSide,
    ) -> Self {
        let width = width_points.max(0.0);
        let whole = PointRect::new(0.0, 0.0, width, height_points.max(0.0));
        let (header, body) = side.split(whole, HEADER_HEIGHT_POINTS);

        Self { header, ..Self::of_body(editor, body, (channels_shown, sidebar_shown, markers_shown)) }
    }

    pub fn with_footer(self, editor: AnimationEditorKind, side: HeaderSide, markers_shown: bool) -> Self {
        let body = PointRect::new(0.0, self.canvas.y, self.header.width, self.canvas.height);
        let (footer, body) = side.split(body, HEADER_HEIGHT_POINTS);
        let regions = (self.channel_list.width > 0.0, self.sidebar.is_some(), markers_shown);

        Self { header: self.header, footer: Some(footer), ..Self::of_body(editor, body, regions) }
    }

    fn of_body(
        editor: AnimationEditorKind,
        body: PointRect,
        (channels_shown, sidebar_shown, markers_shown): (bool, bool, bool),
    ) -> Self {
        let width = body.width;
        let (body_y, body_height) = (body.y, body.height);
        let list_width = if channels_shown { CHANNEL_LIST_WIDTH_POINTS.min(width * 0.5) } else { 0.0 };
        let sidebar_width = if sidebar_shown { SIDEBAR_WIDTH_POINTS.min((width - list_width) * 0.5) } else { 0.0 };
        let canvas_width = (width - list_width - sidebar_width).max(0.0);
        let canvas = PointRect::new(list_width, body_y, canvas_width, body_height);
        let scrub_height = SCRUB_HEIGHT_POINTS.min(body_height);
        let scrub_strip = PointRect::new(canvas.x, body_y, canvas_width, scrub_height);
        let marker_height =
            if markers_shown { MARKER_BAND_POINTS.min(body_height - scrub_height).max(0.0) } else { 0.0 };
        let plot_height = (body_height - scrub_height - marker_height).max(0.0);
        let plot = PointRect::new(canvas.x, scrub_strip.max_y(), canvas_width, plot_height);
        let first_row_skip = channel_skip_points().min((body_height - scrub_height).max(0.0));
        let rows_height = (body_height - scrub_height - first_row_skip).max(0.0);

        Self {
            header: PointRect::default(),
            footer: None,
            channel_list: PointRect::new(0.0, body_y, list_width, body_height),
            canvas,
            scrub_strip,
            plot,
            rows: PointRect::new(0.0, scrub_strip.max_y() + first_row_skip, list_width + canvas_width, rows_height),
            marker_band: markers_shown.then(|| PointRect::new(canvas.x, plot.max_y(), canvas_width, marker_height)),
            sidebar: sidebar_shown.then(|| PointRect::new(canvas.max_x(), body_y, sidebar_width, body_height)),
            row_height_points: row_height_points_of(editor),
            row_step_points: row_step_points_of(editor),
        }
    }

    pub fn row_top(&self, index: usize, scroll_points: f32) -> f32 {
        self.rows.y + index as f32 * self.row_step_points - scroll_points
    }

    pub fn row_at(&self, y: f32, scroll_points: f32) -> Option<usize> {
        let offset = y - self.rows.y + scroll_points;
        if offset < 0.0 || y < self.rows.y {
            return None;
        }

        Some((offset / self.row_step_points).floor() as usize)
    }

    pub fn visible_rows(&self, count: usize, scroll_points: f32) -> std::ops::Range<usize> {
        let step = self.row_step_points;
        let first = (scroll_points / step).floor().max(0.0) as usize;
        let shown = (self.rows.height / step).ceil() as usize + 1;

        first.min(count)..(first + shown).min(count)
    }

    pub fn in_canvas_body(&self, point: RegionPoint) -> bool {
        self.canvas.contains(point) && !self.scrub_strip.contains(point)
    }
}
