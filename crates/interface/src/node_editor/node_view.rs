use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::node_editor::node_editor_snapshot::TreeRect;

pub const MINIMUM_ZOOM: f32 = 0.05;
pub const MAXIMUM_ZOOM: f32 = 2.31;
pub const FRAME_MARGIN_POINTS: f32 = 40.0;
pub const WHEEL_ZOOM_STEP: f32 = 0.0375;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeView {
    pub canvas: PointRect,
    pub offset_x: f32,
    pub offset_y: f32,
    pub zoom: f32,
}

impl NodeView {
    pub fn centred(canvas: PointRect) -> Self {
        Self { canvas, offset_x: 0.5 * canvas.width, offset_y: 0.5 * canvas.height, zoom: 1.0 }
    }

    pub fn framing(bounds: TreeRect, canvas: PointRect) -> Self {
        let width = bounds.width.abs();
        let height = bounds.height.abs();
        let middle_x = bounds.left + 0.5 * width;
        let middle_y = bounds.top - 0.5 * height;
        let zoom = if width <= 0.0 && height <= 0.0 {
            1.0
        } else {
            ((canvas.width - 2.0 * FRAME_MARGIN_POINTS) / width.max(1.0))
                .min((canvas.height - 2.0 * FRAME_MARGIN_POINTS) / height.max(1.0))
                .clamp(MINIMUM_ZOOM, 1.0)
        };

        Self {
            canvas,
            offset_x: 0.5 * canvas.width - middle_x * zoom,
            offset_y: 0.5 * canvas.height + middle_y * zoom,
            zoom,
        }
    }

    pub fn centred_on(&self, bounds: &TreeRect) -> Self {
        let middle_x = bounds.left + 0.5 * bounds.width;
        let middle_y = bounds.top - 0.5 * bounds.height;

        Self {
            offset_x: 0.5 * self.canvas.width - middle_x * self.zoom,
            offset_y: 0.5 * self.canvas.height + middle_y * self.zoom,
            ..*self
        }
    }

    pub fn shows_more_than(&self, bounds: &TreeRect) -> bool {
        self.canvas.width * self.canvas.height > bounds.width * bounds.height * self.zoom * self.zoom
    }

    pub fn region_point(&self, tree_x: f32, tree_y: f32) -> RegionPoint {
        RegionPoint {
            x: self.canvas.x + self.offset_x + tree_x * self.zoom,
            y: self.canvas.y + self.offset_y - tree_y * self.zoom,
        }
    }

    pub fn tree_point(&self, point: RegionPoint) -> [f32; 2] {
        [(point.x - self.canvas.x - self.offset_x) / self.zoom, (self.canvas.y + self.offset_y - point.y) / self.zoom]
    }

    pub fn region_rect(&self, rect: &TreeRect) -> PointRect {
        let corner = self.region_point(rect.left, rect.top);

        PointRect::new(corner.x, corner.y, rect.width * self.zoom, rect.height * self.zoom)
    }

    pub fn region_rect_of_band(&self, left: f32, top: f32, width: f32, height: f32) -> PointRect {
        self.region_rect(&TreeRect { left, top, width, height })
    }

    pub fn pan_by(&mut self, delta_x_points: f32, delta_y_points: f32) {
        self.offset_x += delta_x_points;
        self.offset_y += delta_y_points;
    }

    pub fn zoom_by(&mut self, factor: f32, around: RegionPoint) {
        let anchor = self.tree_point(around);
        let zoomed = (self.zoom * factor).clamp(MINIMUM_ZOOM, MAXIMUM_ZOOM);

        self.zoom = zoomed;
        self.offset_x = around.x - self.canvas.x - anchor[0] * zoomed;
        self.offset_y = around.y - self.canvas.y + anchor[1] * zoomed;
    }

    pub fn moved_to(&self, canvas: PointRect) -> Self {
        Self { canvas, ..*self }
    }
}
