use crate::layout::default_theme::default_theme;
use crate::layout::header_side::{HeaderSide, in_strip_rows};
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::outliner::outliner_operator::OutlinerColumn;
use crate::outliner::outliner_row_value::ValueColumn;
use crate::outliner::outliner_snapshot::{OutlinerRowKind, OutlinerSnapshot, RestrictionColumns, ShownOutlinerRow};
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const UNIT_POINTS: f32 = 20.0;
pub const ROW_HEIGHT_POINTS: f32 = 20.0;
const TOP_OFFSET_PIXELS: f32 = 2.0;
pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const SCROLL_BAR_POINTS: f32 = 0.45 * UNIT_POINTS + 2.0;
pub const ICON_POINTS: f32 = 16.0;
pub const ICON_INSET_POINTS: f32 = 2.0;
pub const DISCLOSURE_TOP_POINTS: f32 = 3.0;
pub const TEXT_GAP_POINTS: f32 = 4.0;
pub const TEXT_BASELINE_FROM_BOTTOM_POINTS: f32 = 5.0;
pub const HIGHLIGHT_PADDING_X_POINTS: f32 = 3.0;
pub const USERS_COLUMN_POINTS: f32 = 1.2 * UNIT_POINTS;
pub const POPOVER_PADDING_POINTS: f32 = 4.0;
pub const PROPERTY_CELL_POINTS: f32 = 7.5 * UNIT_POINTS;

pub fn popover_width_points() -> f32 {
    let roots = reference_scale_roots();

    roots.popover_width_points(roots.default_popover_width_units(), default_theme().text_size_points)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderControl {
    EditorType,
    DisplayMode,
    Search,
    SearchClear,
    FilterPopover,
    TypeFilterToggle,
    TypeFilterKind,
    NewCollection,
    Purge,
    EditMenu,
    CollapsedMenus,
    OverrideForm,
    KeyingSet,
}

impl HeaderControl {
    pub const fn control_id(self) -> &'static str {
        match self {
            Self::EditorType => "menu.editor_type",
            Self::DisplayMode => "display_mode",
            Self::Search => "search",
            Self::SearchClear => "search.clear",
            Self::FilterPopover => "options",
            Self::TypeFilterToggle => "filter_by_type",
            Self::TypeFilterKind => "type",
            Self::NewCollection => "new_collection",
            Self::Purge => "purge",
            Self::EditMenu => "menu.OUTLINER_MT_edit_datablocks",
            Self::CollapsedMenus => "menu.OUTLINER_MT_editor_menus",
            Self::OverrideForm => "lib_override_view_mode",
            Self::KeyingSet => "keying_set",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowZone {
    Mode,
    Disclosure,
    Icon,
    Name,
    Lock,
    FakeUser,
    Value,
    Column(OutlinerColumn),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerSpot {
    Header(HeaderControl),
    HeaderSpace,
    Popover(Option<usize>),
    Row { index: usize, zone: RowZone },
    BelowRows,
    Outside,
}

pub fn rows_height_points(view_height_points: f32) -> f32 {
    (view_height_points - HEADER_HEIGHT_POINTS).max(0.0)
}

pub fn top_offset_points(pixels_per_point: f32) -> f32 {
    TOP_OFFSET_PIXELS / pixels_per_point.max(f32::MIN_POSITIVE)
}

pub fn content_height_points(row_count: usize, top_offset_points: f32) -> f32 {
    2.0 * top_offset_points + row_count as f32 * ROW_HEIGHT_POINTS
}

pub fn rows_top_points(side: HeaderSide) -> f32 {
    match side {
        HeaderSide::Top => HEADER_HEIGHT_POINTS,
        HeaderSide::Bottom => 0.0,
    }
}

pub fn header_bar_rect(side: HeaderSide, width_points: f32, height_points: f32) -> PointRect {
    side.split(PointRect::new(0.0, 0.0, width_points.max(0.0), height_points.max(0.0)), HEADER_HEIGHT_POINTS).0
}

pub fn row_region_top(index: usize, scroll_y_points: f32, top_offset_points: f32, side: HeaderSide) -> f32 {
    rows_top_points(side) + top_offset_points + index as f32 * ROW_HEIGHT_POINTS - scroll_y_points
}

pub fn tree_left_points(snapshot: &OutlinerSnapshot) -> f32 {
    let mode_width = if snapshot.columns.shows_mode { UNIT_POINTS } else { 0.0 };
    let warning_width = if snapshot.columns.shows_warning { UNIT_POINTS } else { 0.0 };
    let columns_offset = mode_width + warning_width;

    match snapshot.rows.first() {
        Some(first) if first.kind == OutlinerRowKind::SceneCollection && first.depth == 0 => {
            columns_offset - UNIT_POINTS
        }
        _ => columns_offset,
    }
}

pub fn warning_left_points(columns: RestrictionColumns) -> Option<f32> {
    columns.shows_warning.then_some(if columns.shows_mode { UNIT_POINTS } else { 0.0 })
}

pub fn value_column_points(columns: RestrictionColumns) -> f32 {
    match columns.value_column {
        ValueColumn::Absent => 0.0,
        ValueColumn::EditableToggle => UNIT_POINTS,
        ValueColumn::PropertyCell => PROPERTY_CELL_POINTS,
    }
}

pub fn value_left_points(columns: RestrictionColumns, width_points: f32) -> Option<f32> {
    (!columns.value_column.is_absent()).then(|| width_points - value_column_points(columns) - SCROLL_BAR_POINTS)
}

pub fn row_left_points(tree_left: f32, row: &ShownOutlinerRow) -> f32 {
    tree_left + row.depth as f32 * UNIT_POINTS
}

pub fn shows_disclosure(row: &ShownOutlinerRow) -> bool {
    row.has_children && row.kind != OutlinerRowKind::SceneCollection
}

pub fn shown_columns(columns: RestrictionColumns) -> impl Iterator<Item = OutlinerColumn> {
    OutlinerColumn::ALL.into_iter().rev().filter(move |column| columns.shows(*column))
}

pub fn columns_width_points(columns: RestrictionColumns) -> f32 {
    let count = shown_columns(columns).count();
    let users = if columns.shows_users { USERS_COLUMN_POINTS } else { 0.0 };
    let value_column = value_column_points(columns);
    let room = count as f32 * UNIT_POINTS + users + value_column;

    if room == 0.0 { 0.0 } else { room + SCROLL_BAR_POINTS }
}

pub fn column_left_points(columns: RestrictionColumns, column: OutlinerColumn, width_points: f32) -> Option<f32> {
    let position = shown_columns(columns).position(|shown| shown == column)?;

    Some(width_points - ((position + 1) as f32 * UNIT_POINTS + SCROLL_BAR_POINTS))
}

pub fn users_left_points(width_points: f32) -> f32 {
    width_points - USERS_COLUMN_POINTS - SCROLL_BAR_POINTS
}

pub fn tree_right_points(columns: RestrictionColumns, width_points: f32) -> f32 {
    (width_points - columns_width_points(columns)).max(0.0)
}

pub fn lock_left_points(columns: RestrictionColumns, width_points: f32) -> f32 {
    tree_right_points(columns, width_points) - UNIT_POINTS
}

pub fn icon_rect_at(left: f32, top: f32) -> PointRect {
    PointRect::new(left + ICON_INSET_POINTS, top + ICON_INSET_POINTS, ICON_POINTS, ICON_POINTS)
}

pub fn popover_rect(
    filter: PointRect,
    entry_count: usize,
    (view_width, view_height): (f32, f32),
    side: HeaderSide,
) -> PointRect {
    let wanted = entry_count as f32 * ROW_HEIGHT_POINTS + 2.0 * POPOVER_PADDING_POINTS;
    let width = popover_width_points();
    let left = (filter.max_x() - width).min(view_width - width - 2.0).max(2.0);

    match side {
        HeaderSide::Top => {
            let top = HEADER_HEIGHT_POINTS + 2.0;

            PointRect::new(left, top, width, wanted.min((view_height - top - 2.0).max(0.0)))
        }
        HeaderSide::Bottom => {
            let bottom = (view_height - HEADER_HEIGHT_POINTS - 2.0).max(0.0);
            let height = wanted.min((bottom - 2.0).max(0.0));

            PointRect::new(left, bottom - height, width, height)
        }
    }
}

pub fn popover_entry_top(popover: PointRect, index: usize, scroll_points: f32) -> f32 {
    popover.y + POPOVER_PADDING_POINTS + index as f32 * ROW_HEIGHT_POINTS - scroll_points
}

pub struct PointerQuery<'snapshot> {
    pub snapshot: &'snapshot OutlinerSnapshot,
    pub width_points: f32,
    pub height_points: f32,
    pub scroll_y_points: f32,
    pub top_offset_points: f32,
    pub header_side: HeaderSide,
    pub header: Option<HeaderControl>,
    pub popover: Option<PointRect>,
    pub popover_scroll_points: f32,
}

fn zone_in_row(query: &PointerQuery<'_>, row: &ShownOutlinerRow, x: f32) -> RowZone {
    let snapshot = query.snapshot;
    let columns = snapshot.columns;
    let column = shown_columns(columns).find(|column| {
        row.restriction(*column).is_some()
            && column_left_points(columns, *column, query.width_points)
                .is_some_and(|left| x >= left && x < left + UNIT_POINTS)
    });
    let left = row_left_points(tree_left_points(snapshot), row);
    let users_left = users_left_points(query.width_points);
    let lock_left = lock_left_points(columns, query.width_points);
    let value_left = value_left_points(columns, query.width_points);

    if row.value.is_some() && value_left.is_some_and(|value_left| x >= value_left) {
        return RowZone::Value;
    }

    match column {
        Some(column) => RowZone::Column(column),
        None if columns.shows_users && row.users.is_some() && x >= users_left && x < users_left + UNIT_POINTS => {
            RowZone::FakeUser
        }
        None if row.locked.is_some() && x >= lock_left && x < lock_left + UNIT_POINTS => RowZone::Lock,
        None if columns.shows_mode && row.editing_mode.is_some() && x < UNIT_POINTS => RowZone::Mode,
        None if shows_disclosure(row) && x >= left && x < left + UNIT_POINTS => RowZone::Disclosure,
        None if x >= left + UNIT_POINTS && x < left + 2.0 * UNIT_POINTS => RowZone::Icon,
        None => RowZone::Name,
    }
}

pub fn locate_pointer(query: &PointerQuery<'_>, point: RegionPoint) -> PointerSpot {
    if point.x < 0.0 || point.x >= query.width_points || point.y < 0.0 || point.y >= query.height_points {
        return PointerSpot::Outside;
    }

    if let Some(popover) = query.popover.filter(|popover| popover.contains(point)) {
        let offset = point.y - popover.y - POPOVER_PADDING_POINTS + query.popover_scroll_points;
        let entry = (offset >= 0.0).then(|| (offset / ROW_HEIGHT_POINTS) as usize);

        return PointerSpot::Popover(entry.filter(|index| *index < query.snapshot.filter_entries.len()));
    }
    if in_strip_rows(header_bar_rect(query.header_side, query.width_points, query.height_points), point) {
        return query.header.map_or(PointerSpot::HeaderSpace, PointerSpot::Header);
    }

    let content_y = point.y - rows_top_points(query.header_side) + query.scroll_y_points - query.top_offset_points;
    if content_y < 0.0 {
        return PointerSpot::BelowRows;
    }

    let index = (content_y / ROW_HEIGHT_POINTS) as usize;
    let Some(row) = query.snapshot.rows.get(index) else { return PointerSpot::BelowRows };

    PointerSpot::Row { index, zone: zone_in_row(query, row, point.x) }
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::point_rect::PointRect;

    use super::POPOVER_PADDING_POINTS;
    use crate::layout::header_side::HeaderSide;

    use super::ROW_HEIGHT_POINTS;

    use super::popover_rect;

    use super::popover_width_points;

    use super::users_left_points;

    const REFERENCE_POPOVER_WIDTH_POINTS: f32 = 200.0;

    #[test]
    fn the_filter_popover_is_the_reference_s_ten_widget_units_wide() {
        let filter = PointRect::new(280.0, 3.0, 20.0, 20.0);
        let popover = popover_rect(filter, 6, (320.0, 400.0), HeaderSide::Top);

        assert_eq!(popover_width_points(), REFERENCE_POPOVER_WIDTH_POINTS);
        assert_eq!(popover.width, REFERENCE_POPOVER_WIDTH_POINTS);
        assert_eq!(popover.max_x(), filter.max_x());
        assert_eq!(popover.height, 6.0 * ROW_HEIGHT_POINTS + 2.0 * POPOVER_PADDING_POINTS);
    }

    #[test]
    fn the_users_column_sits_the_reference_s_thirty_five_points_from_the_right_edge() {
        let width_points = 400.0;

        assert_eq!(width_points - users_left_points(width_points), 35.0);
    }
}
