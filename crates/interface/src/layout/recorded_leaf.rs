use std::ops::Range;

use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::panels::panel_row::PanelRow;

#[derive(Clone, Debug, PartialEq)]
pub struct RecordedLeaf {
    pub leaf: PanelRow,
    pub rect: PointRect,
    pub split_here: bool,
    pub neighbours: AlignedNeighbours,
    pub inactive: bool,
    pub pulldown: bool,
    pub tooltip_override: Option<String>,
    pub scroll_y_points: f32,
    pub draw_range: Range<usize>,
    pub hit_range: Range<usize>,
}

impl RecordedLeaf {
    pub fn read_path(&self) -> Option<&str> {
        self.leaf.property_path()
    }
}
