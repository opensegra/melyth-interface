use crate::layout::header_side::HeaderSide;
use std::collections::BTreeSet;
use std::ops::Range;

use melyth_foundation::interface_theme::interface_scale::{REFERENCE_DEFAULT_TEXT_POINTS, reference_scale_roots};
use melyth_foundation::interface_theme::reference_metric_factors::measured_unit_factor;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::data_browsers::file_browser_snapshot::{BrowserDisplayMode, BrowserKind};
use crate::screen::region_frame_tables::FILE_TOOL_PROPS_POINTS;

const HEADER_UNSCALED_POINTS: f32 = 20.0;
const HEADER_PADDING_UNSCALED_POINTS: f32 = 6.0;
const PATH_BAR_LAYOUT_SCALE: f32 = 1.3;
const BUTTON_SPACE_Y_METRIC: &str = "button_space_y";
pub const BAR_PADDING_POINTS: f32 = 3.0;
pub const BAR_MARGIN_POINTS: f32 = 6.0;
pub const BAR_GAP_POINTS: f32 = 6.0;
pub const PATH_MINIMUM_POINTS: f32 = 40.0;
pub const SEARCH_MINIMUM_POINTS: f32 = 40.0;
pub const SEARCH_NATURAL_POINTS: f32 = 124.0;
pub const PLACES_WIDTH_POINTS: f32 = 150.0;
pub const ASSET_DETAILS_WIDTH_POINTS: f32 = 240.0;
pub const LIST_PADDING_POINTS: f32 = 8.0;
pub const DATE_COLUMN_POINTS: f32 = 140.0;
pub const SIZE_COLUMN_POINTS: f32 = 80.0;
pub const COMPACT_WIDTH_POINTS: f32 = 360.0;
pub const DATE_SHOWN_WIDTH_POINTS: f32 = 300.0;
pub const SIZE_SHOWN_WIDTH_POINTS: f32 = 220.0;
pub const HORIZONTAL_COLUMN_POINTS: f32 = 200.0;
pub const THUMBNAIL_PADDING_POINTS: f32 = 12.0;
pub const THUMBNAIL_LABEL_POINTS: f32 = 20.0;
pub const GRID_SPACING_POINTS: f32 = 8.0;
pub const ASSET_TILE_PADDING_FACTOR: f32 = 0.15;
pub const ASSET_TILE_TEXT_LINES: f32 = 2.0;
pub const EXECUTE_ROW_POINTS: f32 = 26.0;
pub const EXECUTE_PADDING_POINTS: f32 = 6.0;
pub const EXECUTE_BUTTON_POINTS: f32 = 96.0;

pub fn area_header_points() -> f32 {
    (HEADER_UNSCALED_POINTS + HEADER_PADDING_UNSCALED_POINTS) * reference_scale_roots().ui_scale_factor
}

pub fn row_points() -> f32 {
    reference_scale_roots().widget_unit_points()
}

pub fn bar_button_points() -> f32 {
    (PATH_BAR_LAYOUT_SCALE * reference_scale_roots().widget_unit_points()).round()
}

pub fn bar_arrow_points() -> f32 {
    reference_scale_roots().widget_unit_points()
}

pub fn bar_row_pitch_points() -> f32 {
    let spacing = measured_unit_factor(BUTTON_SPACE_Y_METRIC) * reference_scale_roots().widget_unit_points();

    bar_button_points() + spacing
}

pub fn execute_bar_points() -> f32 {
    EXECUTE_ROW_POINTS + 2.0 * EXECUTE_PADDING_POINTS
}

pub fn navigation_group_points() -> f32 {
    5.0 * bar_button_points() + 2.0 * BAR_GAP_POINTS
}

pub fn filter_group_points(search_points: f32) -> f32 {
    search_points + 2.0 * BAR_GAP_POINTS + 4.0 * bar_button_points() + 2.0 * bar_arrow_points()
}

pub fn path_bar_rows(width: f32) -> usize {
    let room = width - 2.0 * BAR_MARGIN_POINTS;
    let one_row =
        navigation_group_points() + PATH_MINIMUM_POINTS + BAR_GAP_POINTS + filter_group_points(SEARCH_NATURAL_POINTS);

    if room >= one_row { 1 } else { 2 }
}

pub fn path_bar_points(width: f32) -> f32 {
    path_bar_rows(width) as f32 * bar_row_pitch_points() + 2.0 * BAR_PADDING_POINTS
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FileBrowserGeometry {
    pub area_header: PointRect,
    pub path_bar: Option<PointRect>,
    pub places: Option<PointRect>,
    pub asset_details: Option<PointRect>,
    pub tool_props: Option<PointRect>,
    pub files: PointRect,
    pub column_heads: Option<PointRect>,
    pub entries: PointRect,
    pub execute_bar: Option<PointRect>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrowserRegionsShown {
    pub path_bar: bool,
    pub places: bool,
    pub execute_bar: bool,
    pub asset_details: bool,
    pub tool_props: bool,
}

impl FileBrowserGeometry {
    pub fn of_region(width: f32, height: f32, mode: BrowserDisplayMode, shown: BrowserRegionsShown) -> Self {
        let BrowserRegionsShown {
            path_bar: shows_path_bar,
            places: shows_places,
            execute_bar: shows_execute_bar,
            asset_details: shows_asset_details,
            tool_props: shows_tool_props,
        } = shown;
        let header_height = area_header_points().min(height);
        let path_bar_height = if shows_path_bar { path_bar_points(width).min(height - header_height) } else { 0.0 };
        let bars_height = header_height + path_bar_height;
        let execute_height =
            if shows_execute_bar { execute_bar_points().min((height - bars_height).max(0.0)) } else { 0.0 };
        let places_width = if shows_places { PLACES_WIDTH_POINTS.min(width) } else { 0.0 };
        let body_height = (height - bars_height - execute_height).max(0.0);
        let room_beside_places = (width - places_width).max(0.0);
        let details_width = if shows_asset_details { ASSET_DETAILS_WIDTH_POINTS.min(room_beside_places) } else { 0.0 };
        let room_beside_details = room_beside_places - details_width;
        let tool_props_width =
            if shows_tool_props { (FILE_TOOL_PROPS_POINTS as f32).min(room_beside_details) } else { 0.0 };
        let files = PointRect::new(places_width, bars_height, room_beside_details - tool_props_width, body_height);
        let column_heads = (mode == BrowserDisplayMode::VerticalList)
            .then(|| PointRect::new(files.x, files.y, files.width, row_points().min(files.height)));
        let heads_height = column_heads.map_or(0.0, |heads| heads.height);

        Self {
            area_header: PointRect::new(0.0, 0.0, width, header_height),
            path_bar: shows_path_bar.then(|| PointRect::new(0.0, header_height, width, path_bar_height)),
            places: shows_places.then(|| PointRect::new(0.0, bars_height, places_width, body_height)),
            asset_details: shows_asset_details
                .then(|| PointRect::new(files.max_x() + tool_props_width, bars_height, details_width, body_height)),
            tool_props: shows_tool_props
                .then(|| PointRect::new(files.max_x(), bars_height, tool_props_width, body_height)),
            files,
            column_heads,
            entries: PointRect::new(
                files.x,
                files.y + heads_height,
                files.width,
                (files.height - heads_height).max(0.0),
            ),
            execute_bar: shows_execute_bar
                .then(|| PointRect::new(0.0, bars_height + body_height, width, execute_height)),
        }
    }
    pub fn with_header_side(self, side: HeaderSide) -> Self {
        if side == HeaderSide::Top {
            return self;
        }

        let height = self.area_header.height;
        let lifted = |rect: PointRect| PointRect::new(rect.x, rect.y - height, rect.width, rect.height);
        let bottom = [self.execute_bar, Some(self.entries), self.places]
            .into_iter()
            .flatten()
            .map(|rect| rect.max_y())
            .fold(self.files.max_y(), f32::max);

        Self {
            area_header: PointRect::new(self.area_header.x, bottom - height, self.area_header.width, height),
            path_bar: self.path_bar.map(lifted),
            places: self.places.map(lifted),
            asset_details: self.asset_details.map(lifted),
            tool_props: self.tool_props.map(lifted),
            files: lifted(self.files),
            column_heads: self.column_heads.map(lifted),
            entries: lifted(self.entries),
            execute_bar: self.execute_bar.map(lifted),
        }
    }

    pub(super) fn with_options_region(mut self, rect: Option<PointRect>, kind: BrowserKind) -> Self {
        let Some(rect) = rect else { return self };

        let width = (rect.x - self.files.x).max(0.0);

        self.files.width = width;
        self.entries.width = width;
        if let Some(heads) = &mut self.column_heads {
            heads.width = width;
        }

        match kind {
            BrowserKind::Files => self.tool_props = Some(rect),
            BrowserKind::Assets => self.asset_details = Some(rect),
        }

        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileMetrics {
    pub padding_points: f32,
    pub label_points: f32,
    pub spacing_points: f32,
}

impl TileMetrics {
    pub fn of_kind(kind: BrowserKind) -> TileMetrics {
        match kind {
            BrowserKind::Files => TileMetrics {
                padding_points: THUMBNAIL_PADDING_POINTS,
                label_points: THUMBNAIL_LABEL_POINTS,
                spacing_points: GRID_SPACING_POINTS,
            },
            BrowserKind::Assets => {
                let roots = reference_scale_roots();
                let border_points = (ASSET_TILE_PADDING_FACTOR * roots.widget_unit_points()).round();

                TileMetrics {
                    padding_points: border_points,
                    label_points: (ASSET_TILE_TEXT_LINES * REFERENCE_DEFAULT_TEXT_POINTS * roots.ui_scale_factor)
                        .round(),
                    spacing_points: 2.0 * border_points,
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryGrid {
    pub mode: BrowserDisplayMode,
    pub area: PointRect,
    pub thumbnail_points: f32,
    pub row_points: f32,
    pub column_points: f32,
    pub scroll_points: f32,
    pub tile: TileMetrics,
}

impl EntryGrid {
    pub fn rows_per_column(&self) -> usize {
        (((self.area.height - 2.0 * LIST_PADDING_POINTS) / self.row_points).floor() as usize).max(1)
    }

    pub fn tile_width(&self) -> f32 {
        self.thumbnail_points + 2.0 * self.tile.padding_points
    }

    pub fn tile_height(&self) -> f32 {
        self.thumbnail_points + 2.0 * self.tile.padding_points + self.tile.label_points
    }

    pub fn thumbnail_columns(&self) -> usize {
        (((self.area.width - LIST_PADDING_POINTS) / (self.tile_width() + self.tile.spacing_points)).floor() as usize)
            .max(1)
    }

    pub fn scrolls_sideways(&self) -> bool {
        self.mode == BrowserDisplayMode::HorizontalList
    }

    pub fn walk_columns(&self) -> (usize, bool) {
        match self.mode {
            BrowserDisplayMode::VerticalList => (1, false),
            BrowserDisplayMode::HorizontalList => (self.rows_per_column(), true),
            BrowserDisplayMode::Thumbnails => (self.thumbnail_columns(), false),
        }
    }

    pub fn content_extent(&self, count: usize) -> f32 {
        match self.mode {
            BrowserDisplayMode::VerticalList => count as f32 * self.row_points,
            BrowserDisplayMode::HorizontalList => {
                let columns = count.div_ceil(self.rows_per_column());

                2.0 * LIST_PADDING_POINTS + columns as f32 * (self.column_points + GRID_SPACING_POINTS)
            }
            BrowserDisplayMode::Thumbnails => {
                let rows = count.div_ceil(self.thumbnail_columns());

                2.0 * LIST_PADDING_POINTS + rows as f32 * (self.tile_height() + self.tile.spacing_points)
            }
        }
    }

    pub fn visible_extent(&self) -> f32 {
        if self.scrolls_sideways() { self.area.width } else { self.area.height }
    }

    pub fn furthest_scroll(&self, count: usize) -> f32 {
        (self.content_extent(count) - self.visible_extent()).max(0.0)
    }

    pub fn entry_rect(&self, index: usize) -> PointRect {
        let area = self.area;

        match self.mode {
            BrowserDisplayMode::VerticalList => {
                let row = self.row_points;

                PointRect::new(area.x, area.y + index as f32 * row - self.scroll_points, area.width, row)
            }
            BrowserDisplayMode::HorizontalList => {
                let rows = self.rows_per_column();
                let column = index / rows;
                let row = index % rows;

                PointRect::new(
                    area.x + LIST_PADDING_POINTS + column as f32 * (self.column_points + GRID_SPACING_POINTS)
                        - self.scroll_points,
                    area.y + LIST_PADDING_POINTS + row as f32 * self.row_points,
                    self.column_points,
                    self.row_points,
                )
            }
            BrowserDisplayMode::Thumbnails => {
                let columns = self.thumbnail_columns();
                let column = index % columns;
                let row = index / columns;

                PointRect::new(
                    area.x + LIST_PADDING_POINTS + column as f32 * (self.tile_width() + self.tile.spacing_points),
                    area.y + LIST_PADDING_POINTS + row as f32 * (self.tile_height() + self.tile.spacing_points)
                        - self.scroll_points,
                    self.tile_width(),
                    self.tile_height(),
                )
            }
        }
    }

    pub fn visible_entries(&self, count: usize) -> Range<usize> {
        let (first, last) = match self.mode {
            BrowserDisplayMode::VerticalList => {
                let first = (self.scroll_points / self.row_points).floor().max(0.0) as usize;
                let last = ((self.scroll_points + self.area.height) / self.row_points).ceil().max(0.0) as usize;

                (first, last)
            }
            BrowserDisplayMode::HorizontalList => {
                let step = self.column_points + GRID_SPACING_POINTS;
                let first_column = ((self.scroll_points - LIST_PADDING_POINTS) / step).floor().max(0.0) as usize;
                let last_column = ((self.scroll_points + self.area.width) / step).ceil().max(0.0) as usize;
                let rows = self.rows_per_column();

                (first_column * rows, (last_column + 1) * rows)
            }
            BrowserDisplayMode::Thumbnails => {
                let step = self.tile_height() + self.tile.spacing_points;
                let first_row = ((self.scroll_points - LIST_PADDING_POINTS) / step).floor().max(0.0) as usize;
                let last_row = ((self.scroll_points + self.area.height) / step).ceil().max(0.0) as usize;
                let columns = self.thumbnail_columns();

                (first_row * columns, (last_row + 1) * columns)
            }
        };
        let first = first.min(count);

        first..last.min(count).max(first)
    }

    pub fn entry_at(&self, point: RegionPoint, count: usize) -> Option<usize> {
        if !self.area.contains(point) {
            return None;
        }

        self.visible_entries(count).find(|index| self.entry_rect(*index).contains(point))
    }

    pub fn entries_touching(&self, selection_box: PointRect, count: usize) -> BTreeSet<usize> {
        (0..count)
            .filter(|index| {
                let rect = self.entry_rect(*index);

                rect.x < selection_box.max_x()
                    && rect.max_x() > selection_box.x
                    && rect.y < selection_box.max_y()
                    && rect.max_y() > selection_box.y
            })
            .collect()
    }
}

pub fn box_between(start: RegionPoint, end: RegionPoint) -> PointRect {
    PointRect::new(start.x.min(end.x), start.y.min(end.y), (end.x - start.x).abs(), (end.y - start.y).abs())
}
