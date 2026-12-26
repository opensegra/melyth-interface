use crate::layout::header_side::HeaderSide;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::region_frame::PREVIEW_HEIGHT_SHARE;
use crate::media_editors::media_editor_snapshot::{MediaEditor, ShownRegions};
use crate::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const FOOTER_HEIGHT_POINTS: f32 = 26.0;
pub const SIDEBAR_WIDTH_POINTS: f32 = 280.0;
pub const TAB_STRIP_WIDTH_POINTS: f32 = 26.0;
pub const TOOLBAR_WIDTH_POINTS: f32 = 40.0;
pub const CHANNEL_COLUMN_WIDTH_POINTS: f32 = 170.0;
pub const SCRUB_HEIGHT_POINTS: f32 = 23.0;
pub const CHANNEL_HEIGHT_POINTS: f32 = 50.0;
pub const LARGEST_CHANNEL: u32 = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MediaGeometry {
    pub header: PointRect,
    pub footer: Option<PointRect>,
    pub body: PointRect,
    pub main: PointRect,
    pub preview: Option<PointRect>,
    pub toolbar: Option<PointRect>,
    pub toolbar_tabs: Option<PointRect>,
    pub toolbar_panels: Option<PointRect>,
    pub sidebar_panels: Option<PointRect>,
    pub tab_strip: Option<PointRect>,
    pub channel_column: PointRect,
    pub strip_area: PointRect,
    pub scrub_strip: PointRect,
    pub scrubbing: Option<PointRect>,
    pub rows: PointRect,
}

fn split_off_left(rect: PointRect, width_points: f32) -> (PointRect, PointRect) {
    let width = width_points.min(rect.width).max(0.0);
    let left = PointRect::new(rect.x, rect.y, width, rect.height);
    let right = PointRect::new(rect.x + width, rect.y, (rect.width - width).max(0.0), rect.height);

    (left, right)
}

fn split_off_top(rect: PointRect, height_points: f32) -> (PointRect, PointRect) {
    let height = height_points.min(rect.height).max(0.0);
    let top = PointRect::new(rect.x, rect.y, rect.width, height);
    let bottom = PointRect::new(rect.x, rect.y + height, rect.width, (rect.height - height).max(0.0));

    (top, bottom)
}

impl MediaGeometry {
    pub fn of_region(
        editor: MediaEditor,
        regions: ShownRegions,
        sequencer_view: SequencerViewShown,
        width_points: f32,
        height_points: f32,
    ) -> Self {
        let whole = PointRect::new(0.0, 0.0, width_points.max(0.0), height_points.max(0.0));
        let header_height = if regions.header { HEADER_HEIGHT_POINTS } else { 0.0 };
        let side = if regions.header_on_bottom { HeaderSide::Bottom } else { HeaderSide::Top };
        let (header, below_header) = side.split(whole, header_height);
        let shows_footer = regions.footer && editor == MediaEditor::Sequencer;
        let footer_height = if shows_footer { FOOTER_HEIGHT_POINTS } else { 0.0 };
        let (footer, body) = if regions.footer_on_top {
            split_off_top(below_header, footer_height)
        } else {
            let (body, footer) = split_off_top(below_header, (below_header.height - footer_height).max(0.0));

            (footer, body)
        };
        let shows_scrubbing = regions.scrubbing && editor == MediaEditor::Sequencer;
        let scrubbing_height = if shows_scrubbing { SCRUB_HEIGHT_POINTS } else { 0.0 };
        let (body, scrubbing) = split_off_top(body, (body.height - scrubbing_height).max(0.0));
        let shows_sidebar = regions.sidebar;
        let sidebar_width = if shows_sidebar { SIDEBAR_WIDTH_POINTS.min(0.5 * body.width) } else { 0.0 };
        let (main, sidebar) = split_off_left(body, (body.width - sidebar_width).max(0.0));
        let (sidebar_panels, tab_strip) = split_off_left(sidebar, (sidebar.width - TAB_STRIP_WIDTH_POINTS).max(0.0));
        let shows_tool_panels = regions.toolbar && editor == MediaEditor::Clip;
        let tool_panels_width = if shows_tool_panels { SIDEBAR_WIDTH_POINTS.min(0.5 * body.width) } else { 0.0 };
        let (tool_region, main) = split_off_left(main, tool_panels_width);
        let (toolbar_tabs, toolbar_panels) = split_off_left(tool_region, TAB_STRIP_WIDTH_POINTS);
        let shows_toolbar = regions.toolbar && editor == MediaEditor::Sequencer;
        let toolbar = shows_toolbar.then(|| split_off_left(main, TOOLBAR_WIDTH_POINTS).0);
        let shows_preview = editor == MediaEditor::Sequencer && sequencer_view.shows_preview();
        let preview_height = match (shows_preview, sequencer_view.shows_timeline()) {
            (false, _) => 0.0,
            (true, false) => main.height,
            (true, true) => (PREVIEW_HEIGHT_SHARE * main.height).round(),
        };
        let (preview, timeline) = split_off_top(main, preview_height);
        let (channel_column, strip_area) = match editor {
            MediaEditor::Sequencer if sequencer_view.shows_timeline() => {
                split_off_left(timeline, CHANNEL_COLUMN_WIDTH_POINTS.min(0.5 * timeline.width))
            }
            MediaEditor::Sequencer => (PointRect::default(), PointRect::default()),
            MediaEditor::Clip => (PointRect::default(), main),
        };
        let (scrub_strip, rows) = match editor {
            MediaEditor::Sequencer => split_off_top(strip_area, SCRUB_HEIGHT_POINTS.min(strip_area.height)),
            MediaEditor::Clip => (PointRect::default(), strip_area),
        };

        Self {
            header,
            footer: shows_footer.then_some(footer),
            body,
            main,
            preview: shows_preview.then_some(preview),
            toolbar,
            toolbar_tabs: shows_tool_panels.then_some(toolbar_tabs),
            toolbar_panels: shows_tool_panels.then_some(toolbar_panels),
            sidebar_panels: shows_sidebar.then_some(sidebar_panels),
            tab_strip: shows_sidebar.then_some(tab_strip),
            channel_column,
            strip_area,
            scrub_strip,
            scrubbing: shows_scrubbing.then_some(scrubbing),
            rows,
        }
    }

    pub fn channel_top(&self, channel: u32, scroll_points: f32) -> f32 {
        self.rows.max_y() + scroll_points - channel as f32 * CHANNEL_HEIGHT_POINTS
    }

    pub fn channel_at(&self, y: f32, scroll_points: f32) -> u32 {
        let from_bottom = self.rows.max_y() + scroll_points - y;

        ((from_bottom / CHANNEL_HEIGHT_POINTS).floor() as i64 + 1).clamp(1, i64::from(LARGEST_CHANNEL)) as u32
    }

    pub fn furthest_channel_scroll(&self, channels: u32) -> f32 {
        (channels as f32 * CHANNEL_HEIGHT_POINTS - self.rows.height).max(0.0)
    }
}
