use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::screen::area_spacing::{
    AREA_GAP_POINTS, AREA_TOP_INSET_POINTS, HEADER_HEIGHT_POINTS, SCREEN_SIDE_MARGIN_POINTS, SCREEN_TOP_MARGIN_POINTS,
};
use crate::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor, whole_pixel_points};

pub const TOP_BAR_AREA: i64 = -1;
pub const WORKSPACE_SIDEBAR_AREA: i64 = -2;
pub const INSPECTOR_OUTLINER_AREA: i64 = -3;
pub const INSPECTOR_PROPERTIES_AREA: i64 = -4;
pub const STATUS_BAR_AREA: i64 = -5;
pub const INSPECTOR_SECOND_OUTLINER_AREA: i64 = -6;
pub const EDGE_REACH_POINTS: f32 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub struct WindowChrome {
    pub shows_top_bar: bool,
    pub top_bar_height_points: f32,
    pub shows_sidebar: bool,
    pub sidebar_width_points: f32,
    pub widest_sidebar_points: f32,
    pub compact_sidebar_points: f32,
    pub shows_inspector: bool,
    pub inspector_width_points: f32,
    pub outliner_share: f32,
    pub paired_outliner_shares: [f32; 2],
    pub shows_status_bar: bool,
    pub status_bar_height_points: f32,
    pub narrowest_column_points: f32,
    pub widest_inspector_points: f32,
    pub compact_inspector_points: f32,
    pub inspector_tab: String,
    pub inspector_outliner_display: String,
    pub inspector_second_outliner_display: Option<String>,
    pub inspector_editors: Vec<(i64, ScreenEditor)>,
}

impl Default for WindowChrome {
    fn default() -> Self {
        Self {
            shows_top_bar: false,
            top_bar_height_points: 26.0,
            shows_sidebar: false,
            sidebar_width_points: 220.0,
            widest_sidebar_points: 280.0,
            compact_sidebar_points: 120.0,
            shows_inspector: false,
            inspector_width_points: 224.5,
            outliner_share: 191.0 / 1033.0,
            paired_outliner_shares: [204.0 / 1033.0, 221.0 / 1033.0],
            shows_status_bar: false,
            status_bar_height_points: 23.5,
            narrowest_column_points: 44.0,
            widest_inspector_points: 640.0,
            compact_inspector_points: 150.0,
            inspector_tab: "object".to_owned(),
            inspector_outliner_display: "viewLayer".to_owned(),
            inspector_second_outliner_display: None,
            inspector_editors: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowEdge {
    Sidebar,
    Inspector,
    InspectorDivider,
}

impl WindowEdge {
    pub fn name(self) -> &'static str {
        match self {
            WindowEdge::Sidebar => "sidebar",
            WindowEdge::Inspector => "inspector",
            WindowEdge::InspectorDivider => "inspector_divider",
        }
    }

    pub fn is_vertical(self) -> bool {
        !matches!(self, WindowEdge::InspectorDivider)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowEdgeLine {
    pub edge: WindowEdge,
    pub line: PointRect,
}

impl WindowEdgeLine {
    pub fn grab_rect(&self) -> PointRect {
        if self.edge.is_vertical() {
            PointRect::new(self.line.x - EDGE_REACH_POINTS, self.line.y, 2.0 * EDGE_REACH_POINTS, self.line.height)
        } else {
            PointRect::new(self.line.x, self.line.y - EDGE_REACH_POINTS, self.line.width, 2.0 * EDGE_REACH_POINTS)
        }
    }
}

fn grown_screen_rect(middle: PointRect, meets_the_sidebar: bool) -> PointRect {
    let side = AREA_GAP_POINTS / 2.0 - SCREEN_SIDE_MARGIN_POINTS;
    let leading = if meets_the_sidebar { 0.0 } else { side };
    let top = AREA_TOP_INSET_POINTS - SCREEN_TOP_MARGIN_POINTS;
    let bottom = AREA_GAP_POINTS / 2.0;

    PointRect::new(middle.x - leading, middle.y - top, middle.width + leading + side, middle.height + top + bottom)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowFrames {
    pub tree: PointRect,
    pub sidebar: Option<PointRect>,
    pub inspector: Option<PointRect>,
    pub parts: Vec<ScreenAreaFrame>,
    pub edges: Vec<WindowEdgeLine>,
}

impl WindowChrome {
    pub fn frames(
        &self,
        width_points: f32,
        height_points: f32,
        uses_inspector: bool,
        pixels_per_point: f32,
    ) -> WindowFrames {
        let mut frames = WindowFrames::default();
        let mut middle = PointRect::new(0.0, 0.0, width_points.max(0.0), height_points.max(0.0));

        if self.shows_top_bar {
            let height = self.top_bar_height_points.min(middle.height);

            frames.parts.push(window_part(
                TOP_BAR_AREA,
                ScreenEditor::TopBar,
                PointRect::new(0.0, 0.0, middle.width, height),
            ));
            middle = PointRect::new(middle.x, height, middle.width, middle.height - height);
        }
        if self.shows_status_bar {
            let height = self.status_bar_height_points.min(middle.height);
            let bar = PointRect::new(middle.x, middle.max_y() - height, middle.width, height);

            frames.parts.push(window_part(STATUS_BAR_AREA, ScreenEditor::StatusBar, bar));
            middle.height -= height;
        }
        if self.shows_sidebar {
            let width = self.sidebar_width_points.min(middle.width);
            let column = PointRect::new(middle.x, middle.y, width, middle.height);

            frames.parts.push(window_part(WORKSPACE_SIDEBAR_AREA, ScreenEditor::WorkspaceSidebar, column));
            frames.edges.push(WindowEdgeLine {
                edge: WindowEdge::Sidebar,
                line: PointRect::new(column.max_x(), column.y, 0.0, column.height),
            });
            frames.sidebar = Some(column);
            middle = PointRect::new(middle.x + width, middle.y, middle.width - width, middle.height);
        }

        middle = grown_screen_rect(middle, self.shows_sidebar);

        if self.shows_inspector && uses_inspector {
            let width = (self.inspector_width_points + AREA_GAP_POINTS).min(middle.width);
            let column = PointRect::new(middle.max_x() - width, middle.y, width, middle.height);

            self.place_inspector(column, pixels_per_point, &mut frames);
            frames.inspector = Some(column);
            middle.width -= width;
        }

        frames.tree = middle;

        frames
    }

    pub fn adopt_edge_point(&mut self, edge: WindowEdge, point: RegionPoint, frames: &WindowFrames) -> bool {
        let before = self.clone();

        match (edge, frames.inspector) {
            (WindowEdge::Sidebar, _) => {
                if let Some(column) = frames.sidebar {
                    self.sidebar_width_points =
                        (point.x - column.x).clamp(self.narrowest_column_points, self.widest_sidebar_points);
                }
            }
            (WindowEdge::Inspector, Some(column)) => {
                self.inspector_width_points = (column.max_x() - point.x - AREA_GAP_POINTS)
                    .clamp(self.narrowest_column_points, self.widest_inspector_points);
            }
            (WindowEdge::InspectorDivider, Some(column)) if column.height > 2.0 * HEADER_HEIGHT_POINTS => {
                let smallest = HEADER_HEIGHT_POINTS / column.height;
                let share = ((point.y - column.y) / column.height).clamp(smallest, 1.0 - smallest);

                match self.inspector_second_outliner_display.is_some() {
                    true => self.paired_outliner_shares[0] = share,
                    false => self.outliner_share = share,
                }
            }
            _ => {}
        }

        *self != before
    }

    fn inspector_editor(&self, part: i64, standard: ScreenEditor) -> ScreenEditor {
        self.inspector_editors.iter().find(|(chosen, _)| *chosen == part).map_or(standard, |(_, editor)| editor.clone())
    }

    fn place_inspector(&self, column: PointRect, pixels_per_point: f32, frames: &mut WindowFrames) {
        frames.edges.push(WindowEdgeLine {
            edge: WindowEdge::Inspector,
            line: PointRect::new(column.x, column.y, 0.0, column.height),
        });

        let properties = self
            .inspector_editor(INSPECTOR_PROPERTIES_AREA, ScreenEditor::Properties { tab: self.inspector_tab.clone() });

        if column.width < self.compact_inspector_points || column.height <= 2.0 * HEADER_HEIGHT_POINTS {
            frames.parts.push(inspector_top_part(INSPECTOR_PROPERTIES_AREA, properties, column));

            return;
        }

        let second_display =
            self.inspector_second_outliner_display.clone().filter(|_| column.height > 3.0 * HEADER_HEIGHT_POINTS);
        let outliner_count = if second_display.is_some() { 2.0 } else { 1.0 };
        let shares = match second_display.is_some() {
            true => self.paired_outliner_shares,
            false => [self.outliner_share, 0.0],
        };
        let tallest = (column.height - HEADER_HEIGHT_POINTS) / outliner_count;
        let below_outliner = whole_pixel_points(column.height * (1.0 - shares[0]), pixels_per_point);
        let below_second = whole_pixel_points(column.height * (1.0 - shares[0] - shares[1]), pixels_per_point);
        let outliner_height = (column.height - below_outliner).clamp(HEADER_HEIGHT_POINTS, tallest);
        let second_height = (below_outliner - below_second).clamp(0.0, tallest);
        let outliner = self.inspector_editor(
            INSPECTOR_OUTLINER_AREA,
            ScreenEditor::Outliner { display: self.inspector_outliner_display.clone() },
        );
        let outliners_height = outliner_height + second_height;

        frames.parts.push(inspector_top_part(
            INSPECTOR_OUTLINER_AREA,
            outliner,
            PointRect::new(column.x, column.y, column.width, outliner_height),
        ));
        if let Some(display) = second_display {
            frames.parts.push(window_part(
                INSPECTOR_SECOND_OUTLINER_AREA,
                self.inspector_editor(INSPECTOR_SECOND_OUTLINER_AREA, ScreenEditor::Outliner { display }),
                PointRect::new(column.x, column.y + outliner_height, column.width, second_height),
            ));
        }

        frames.parts.push(window_part(
            INSPECTOR_PROPERTIES_AREA,
            properties,
            PointRect::new(column.x, column.y + outliners_height, column.width, column.height - outliners_height),
        ));
        frames.edges.push(WindowEdgeLine {
            edge: WindowEdge::InspectorDivider,
            line: PointRect::new(column.x, column.y + outliner_height, column.width, 0.0),
        });
    }
}

fn window_part(id: i64, editor: ScreenEditor, rect: PointRect) -> ScreenAreaFrame {
    ScreenAreaFrame { id, editor, rect, meets_window_top: false }
}

fn inspector_top_part(id: i64, editor: ScreenEditor, rect: PointRect) -> ScreenAreaFrame {
    ScreenAreaFrame { id, editor, rect, meets_window_top: true }
}
