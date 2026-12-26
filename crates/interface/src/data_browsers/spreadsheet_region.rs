use crate::layout::header_side::HeaderSide;
use std::ops::Range;

use melyth_action_values::data_keys::DataKey;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_widget;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::data_browsers::browser_colours::region_back;
use crate::data_browsers::region_painter::RegionPainter;
use crate::data_browsers::spreadsheet_commands::SpreadsheetCommand;
use crate::data_browsers::spreadsheet_filters_layout::{filters_content_height, lay_out_filters_panel};
use crate::data_browsers::spreadsheet_geometry::{
    NARROWEST_COLUMN_POINTS, SpreadsheetGeometry, SpreadsheetMetrics, TablePlacement, TableSpot, furthest_scroll_x,
    furthest_scroll_y, index_column_width, visible_rows,
};
use crate::data_browsers::spreadsheet_header_layout::{
    datasets_content_height, lay_out_datasets, lay_out_spreadsheet_footer, lay_out_spreadsheet_header,
};
use crate::data_browsers::spreadsheet_snapshot::{SpreadsheetColumnShape, SpreadsheetSnapshot};
use crate::data_browsers::spreadsheet_table_layout::{MeasuredColumn, TableView, lay_out_table};
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

mod spreadsheet_part_tree;

use spreadsheet_part_tree::{adopt_spreadsheet_sections, spreadsheet_region_reads};
const DRAG_THRESHOLD_POINTS: f32 = 3.0;
const FIT_SPACING_POINTS: f32 = 8.0;
const DIGIT_SAMPLE: &str = "0";

#[derive(Clone, Debug, PartialEq)]
enum ColumnGesture {
    Resize { column: usize, start_x: f32, start_width: f32, width: f32 },
    Move { column: usize, start_x: f32, target: Option<usize> },
}

#[derive(Clone)]
pub struct SpreadsheetRegion {
    snapshot: SpreadsheetSnapshot,
    behaviour: WidgetBehaviour,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    part_tree: SectionedPartTree,
    scroll_x_points: f32,
    scroll_y_points: f32,
    datasets_scroll_points: f32,
    filters_scroll_points: f32,
    digit_width_points: f32,
    fitted_widths: Vec<MeasuredColumn>,
    gesture: Option<ColumnGesture>,
    kept_header: KeptHeader,
    header: HeaderStrip,
    body_tree: crate::tree::placed_tree::PlacedTree,
    fresh: bool,
    shows_menus: bool,
    header_side: HeaderSide,
    footer_on_top: bool,
    painted: bool,
}

impl Default for SpreadsheetRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn reply_redrawing(commands: Vec<RegionCommand>) -> RegionReply {
    RegionReply { redraw: true, commands, ..RegionReply::default() }
}

fn clamped_scroll(scroll: f32, delta: f32, furthest: f32) -> f32 {
    (scroll - delta).clamp(0.0, furthest.max(0.0))
}

impl SpreadsheetRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        spreadsheet_region_reads(region)
    }

    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header.tree()]
    }

    pub fn new() -> Self {
        Self {
            snapshot: SpreadsheetSnapshot::default(),
            behaviour: WidgetBehaviour::new(),
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            part_tree: SectionedPartTree::new(TreePartId::SPREADSHEET),
            scroll_x_points: 0.0,
            scroll_y_points: 0.0,
            datasets_scroll_points: 0.0,
            filters_scroll_points: 0.0,
            digit_width_points: 0.0,
            fitted_widths: Vec::new(),
            gesture: None,
            kept_header: KeptHeader::default(),
            header: HeaderStrip::default(),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            fresh: false,
            shows_menus: true,
            header_side: HeaderSide::Top,
            footer_on_top: false,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &SpreadsheetSnapshot {
        &self.snapshot
    }

    pub fn scroll_points(&self) -> (f32, f32) {
        (self.scroll_x_points, self.scroll_y_points)
    }

    pub fn adopt(&mut self, snapshot: SpreadsheetSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        if snapshot.columns.len() != self.snapshot.columns.len() {
            self.gesture = None;
        }

        self.snapshot = snapshot;
        self.clamp_scrolls();
        self.forget_layout();
    }

    pub fn set_theme(&mut self, theme: InterfaceTheme) {
        if theme != *self.theme {
            self.theme = DrawnTheme::holding(theme);
            self.forget_layout();
        }
    }

    pub fn wanted_rows(&self) -> Range<usize> {
        let geometry = self.geometry();

        visible_rows(self.scroll_y_points, geometry.rows_height(), self.snapshot.total_rows, geometry.metrics)
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.behaviour.states().hovered?;

        find_target_with_widget(&self.laid_out.hits, hovered)?.tooltip.as_deref()
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.clamp_scrolls();
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    fn geometry(&self) -> SpreadsheetGeometry {
        SpreadsheetGeometry::of_region(
            self.view.width_points,
            self.view.height_points,
            self.snapshot.shows_datasets,
            self.snapshot.shows_filters_panel,
            SpreadsheetMetrics::of_widget_unit(self.theme.widget_unit_points),
            (self.header_side, self.footer_on_top),
        )
    }

    fn metrics(&self) -> SpreadsheetMetrics {
        SpreadsheetMetrics::of_widget_unit(self.theme.widget_unit_points)
    }

    fn index_width(&self) -> f32 {
        index_column_width(self.snapshot.unfiltered_row_count(), self.digit_width_points, self.metrics())
    }

    fn shown_columns(&self) -> Vec<SpreadsheetColumnShape> {
        let mut columns = self.snapshot.columns.clone();

        match &self.gesture {
            Some(ColumnGesture::Resize { column, width, .. }) => {
                if let Some(shape) = columns.get_mut(*column) {
                    shape.width_points = *width;
                }
            }
            Some(ColumnGesture::Move { column, target: Some(target), .. }) if *column < columns.len() => {
                let moved = columns.remove(*column);

                columns.insert((*target).min(columns.len()), moved);
            }
            _ => {}
        }

        columns
    }

    fn moving_position(&self) -> Option<usize> {
        match &self.gesture {
            Some(ColumnGesture::Move { column, target, .. }) => Some(target.unwrap_or(*column)),
            _ => None,
        }
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(region_back());
        hits.targets.clear();
        self.digit_width_points = atlas.measure_width_points(DIGIT_SAMPLE, self.theme.text_size_points);

        let columns = self.shown_columns();
        let index_width = self.index_width();
        let table_view = TableView {
            metrics: geometry.metrics,
            table: geometry.table,
            index_width,
            columns: &columns,
            scroll_x: self.scroll_x_points,
            scroll_y: self.scroll_y_points,
            moving_column: self.moving_position(),
        };
        let mut painter = RegionPainter::new(&mut draw, &mut hits, atlas, &self.theme, self.behaviour.states());
        let mut cuts = SectionCuts::default();

        let fitted_widths = lay_out_table(&mut painter, &table_view, &self.snapshot);

        painter.cut_section(&mut cuts, RegionType::Window);

        if let Some(area) = geometry.datasets {
            lay_out_datasets(&mut painter, area, &self.snapshot, self.datasets_scroll_points, geometry.metrics);
            painter.cut_section(&mut cuts, RegionType::Tools);
        }
        if let Some(area) = geometry.filters {
            lay_out_filters_panel(&mut painter, area, &self.snapshot, self.filters_scroll_points);
            painter.cut_section(&mut cuts, RegionType::Ui);
        }

        lay_out_spreadsheet_header(
            &mut painter,
            &geometry,
            (&self.snapshot, self.shows_menus),
            &mut self.kept_header,
            &mut self.header,
        );
        painter.cut_section(&mut cuts, RegionType::Header);
        lay_out_spreadsheet_footer(&mut painter, &geometry, &self.snapshot);
        painter.cut_section(&mut cuts, RegionType::Footer);

        let mut placed = painter.take_placed();

        for widget in &mut placed {
            widget.reads.extend(self.snapshot.reads.iter().copied());
        }

        if self.gesture.is_none() {
            self.fitted_widths = fitted_widths;
        }

        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        let widgets = self.header.tree().widget_reads().chain(self.body_tree.widget_reads());

        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };

        adopt_spreadsheet_sections(&mut self.part_tree, &self.laid_out, cuts, widgets);
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let geometry = self.geometry();
        let editing_text = self.behaviour.states().editing.widget.is_some();

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.clamp_scrolls();
                self.forget_layout();

                reply_redrawing(Vec::new())
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, clicks, .. }
                if !editing_text && geometry.table.contains(*point) =>
            {
                self.press_table(*point, *clicks, &geometry)
            }
            RegionEvent::PointerPressed { .. } | RegionEvent::PointerLeft if self.gesture.is_some() => {
                self.cancel_gesture()
            }
            RegionEvent::KeyPressed { key, .. } if key == "escape" && self.gesture.is_some() => self.cancel_gesture(),
            RegionEvent::PointerMoved { point, .. } if self.gesture.is_some() => self.move_gesture(*point, &geometry),
            RegionEvent::PointerReleased { .. } if self.gesture.is_some() => self.finish_gesture(),
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } if modifiers.shift => {
                self.scroll(*point, *delta_x_points + *delta_y_points, 0.0, &geometry)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry)
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);

        if &states_before != self.behaviour.states() {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn table_placement<'columns>(
        &self,
        geometry: &SpreadsheetGeometry,
        columns: &'columns [SpreadsheetColumnShape],
    ) -> TablePlacement<'columns> {
        TablePlacement {
            metrics: geometry.metrics,
            table: geometry.table,
            index_width: self.index_width(),
            columns,
            scroll_x: self.scroll_x_points,
            scroll_y: self.scroll_y_points,
            total_rows: self.snapshot.total_rows,
        }
    }

    fn press_table(&mut self, point: RegionPoint, clicks: u8, geometry: &SpreadsheetGeometry) -> RegionReply {
        let spot = self.table_placement(geometry, &self.snapshot.columns).locate(point);

        match spot {
            TableSpot::ColumnEdge { column } if clicks >= 2 => self.fit_column(column),
            TableSpot::ColumnEdge { column } => {
                let start_width = self.snapshot.columns.get(column).map_or(0.0, |shape| shape.width_points);

                self.gesture =
                    Some(ColumnGesture::Resize { column, start_x: point.x, start_width, width: start_width });

                RegionReply { cursor: CursorShape::HorizontalResize, ..RegionReply::default() }
            }
            TableSpot::ColumnHeading { column } => {
                self.gesture = Some(ColumnGesture::Move { column, start_x: point.x, target: None });

                RegionReply::default()
            }
            TableSpot::Cell { .. } | TableSpot::Outside => RegionReply::default(),
        }
    }

    fn fit_column(&mut self, column: usize) -> RegionReply {
        let Some(shape) = self.snapshot.columns.get(column) else { return RegionReply::default() };
        let Some(measured) = self.fitted_widths.get(column) else { return RegionReply::default() };

        let padding = 2.0 * FIT_SPACING_POINTS;
        let components = shape.components.max(1) as f32;
        let fitted = NARROWEST_COLUMN_POINTS
            .max(measured.heading_points + padding)
            .max((measured.widest_cell_points + padding) * components)
            .round();

        reply_redrawing(vec![RegionCommand::RunOperator {
            operation: crate::hit_path::pressed_operation::PressedOperation::Spreadsheet(
                SpreadsheetCommand::SetColumnWidth { name: shape.name.clone(), width_points: f64::from(fitted) },
            ),
        }])
    }

    fn move_gesture(&mut self, point: RegionPoint, geometry: &SpreadsheetGeometry) -> RegionReply {
        let target_now = self.table_placement(geometry, &self.snapshot.columns).target_at(point.x);
        let Some(gesture) = self.gesture.as_mut() else { return RegionReply::default() };

        let changed = match gesture {
            ColumnGesture::Resize { start_x, start_width, width, .. } => {
                let resized = NARROWEST_COLUMN_POINTS.max(*start_width + point.x - *start_x);
                let changed = resized != *width;

                *width = resized;

                changed
            }
            ColumnGesture::Move { start_x, target, .. } => {
                let started = target.is_some() || (point.x - *start_x).abs() >= DRAG_THRESHOLD_POINTS;
                let changed = started && *target != Some(target_now);

                if started {
                    *target = Some(target_now);
                }

                changed
            }
        };
        let cursor = match gesture {
            ColumnGesture::Resize { .. } => CursorShape::HorizontalResize,
            ColumnGesture::Move { .. } => CursorShape::Arrow,
        };

        if changed {
            self.forget_layout();
        }

        RegionReply { redraw: changed, cursor, ..RegionReply::default() }
    }

    fn finish_gesture(&mut self) -> RegionReply {
        let Some(gesture) = self.gesture.take() else { return RegionReply::default() };

        self.forget_layout();

        let command = match gesture {
            ColumnGesture::Resize { column, start_width, width, .. } if width != start_width => {
                self.snapshot.columns.get(column).map(|shape| SpreadsheetCommand::SetColumnWidth {
                    name: shape.name.clone(),
                    width_points: f64::from(width),
                })
            }
            ColumnGesture::Move { column, target: Some(target), .. } if target != column => self
                .snapshot
                .columns
                .get(column)
                .map(|shape| SpreadsheetCommand::MoveColumn { name: shape.name.clone(), target }),
            _ => None,
        };

        reply_redrawing(
            command
                .map(|command| RegionCommand::RunOperator {
                    operation: crate::hit_path::pressed_operation::PressedOperation::Spreadsheet(command),
                })
                .into_iter()
                .collect(),
        )
    }

    fn cancel_gesture(&mut self) -> RegionReply {
        self.gesture = None;
        self.forget_layout();

        reply_redrawing(Vec::new())
    }

    fn scroll(
        &mut self,
        point: RegionPoint,
        delta_x: f32,
        delta_y: f32,
        geometry: &SpreadsheetGeometry,
    ) -> RegionReply {
        let unit = self.theme.widget_unit_points;
        let before =
            (self.scroll_x_points, self.scroll_y_points, self.datasets_scroll_points, self.filters_scroll_points);

        if geometry.header.contains(point) {
            if !self.header.scrolled(delta_x, delta_y) {
                return RegionReply::default();
            }

            self.forget_layout();

            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        if geometry.table.contains(point) {
            let index_width = self.index_width();

            self.scroll_x_points = clamped_scroll(
                self.scroll_x_points,
                delta_x,
                furthest_scroll_x(index_width, &self.snapshot.columns, geometry.table.width),
            );
            self.scroll_y_points = clamped_scroll(
                self.scroll_y_points,
                delta_y,
                furthest_scroll_y(self.snapshot.total_rows, geometry.rows_height(), geometry.metrics),
            );
        } else if let Some(area) = geometry.datasets.filter(|area| area.contains(point)) {
            let furthest = datasets_content_height(self.snapshot.datasets.len(), geometry.metrics) - area.height;

            self.datasets_scroll_points = clamped_scroll(self.datasets_scroll_points, delta_y, furthest);
        } else if let Some(area) = geometry.filters.filter(|area| area.contains(point)) {
            let furthest = filters_content_height(&self.snapshot, unit) - area.height;

            self.filters_scroll_points = clamped_scroll(self.filters_scroll_points, delta_y, furthest);
        }

        let after =
            (self.scroll_x_points, self.scroll_y_points, self.datasets_scroll_points, self.filters_scroll_points);
        if after == before {
            return RegionReply::default();
        }

        self.forget_layout();

        reply_redrawing(Vec::new())
    }

    fn clamp_scrolls(&mut self) {
        let geometry = self.geometry();
        let furthest_y = furthest_scroll_y(self.snapshot.total_rows, geometry.rows_height(), geometry.metrics);
        let furthest_x = furthest_scroll_x(self.index_width(), &self.snapshot.columns, geometry.table.width);

        self.scroll_y_points = self.scroll_y_points.clamp(0.0, furthest_y);
        self.scroll_x_points = self.scroll_x_points.clamp(0.0, furthest_x);
        self.datasets_scroll_points = self.datasets_scroll_points.clamp(
            0.0,
            geometry.datasets.map_or(0.0, |area| {
                (datasets_content_height(self.snapshot.datasets.len(), geometry.metrics) - area.height).max(0.0)
            }),
        );
        self.filters_scroll_points = self.filters_scroll_points.clamp(
            0.0,
            geometry.filters.map_or(0.0, |area| {
                (filters_content_height(&self.snapshot, self.theme.widget_unit_points) - area.height).max(0.0)
            }),
        );
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn set_region_sides(&mut self, header_side: HeaderSide, footer_on_top: bool) {
        if header_side == self.header_side && footer_on_top == self.footer_on_top {
            return;
        }

        self.header_side = header_side;
        self.footer_on_top = footer_on_top;
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
