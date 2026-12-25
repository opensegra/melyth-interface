use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::editor_area_state::node_tree_rect::NodeTreeRect;

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct NodeViewTransform {
    pub offset: ScreenPoint,
    pub zoom: f64,
}

impl NodeViewTransform {
    pub const MINIMUM_ZOOM: f64 = 0.05;
    pub const MAXIMUM_ZOOM: f64 = 2.31;

    pub fn new(offset: ScreenPoint, zoom: f64) -> NodeViewTransform {
        NodeViewTransform { offset, zoom }
    }

    pub fn centred(size: ScreenSize) -> NodeViewTransform {
        NodeViewTransform::new(ScreenPoint::new(size.width / 2.0, size.height / 2.0), 1.0)
    }

    pub fn screen(&self, tree_point: ScreenPoint) -> ScreenPoint {
        ScreenPoint::new(self.offset.x + tree_point.x * self.zoom, self.offset.y - tree_point.y * self.zoom)
    }

    pub fn tree(&self, screen_point: ScreenPoint) -> ScreenPoint {
        ScreenPoint::new((screen_point.x - self.offset.x) / self.zoom, (self.offset.y - screen_point.y) / self.zoom)
    }

    pub fn screen_rect(&self, rect: &[f64]) -> ScreenRect {
        let [left, top, width, height] = NodeTreeRect::sides(rect);
        let corner = self.screen(ScreenPoint::new(left, top));

        ScreenRect::new(corner.x, corner.y, width * self.zoom, height * self.zoom)
    }

    pub fn zoom_by(&mut self, factor: f64, screen_point: ScreenPoint) {
        let anchor = self.tree(screen_point);
        let zoomed = (self.zoom * factor).clamp(Self::MINIMUM_ZOOM, Self::MAXIMUM_ZOOM);

        self.zoom = zoomed;
        self.offset = ScreenPoint::new(screen_point.x - anchor.x * zoomed, screen_point.y + anchor.y * zoomed);
    }

    pub fn pan_by(&mut self, delta: ScreenSize) {
        self.offset.x += delta.width;
        self.offset.y += delta.height;
    }

    pub fn framing(bounds: ScreenRect, size: ScreenSize, margin: f64) -> NodeViewTransform {
        let bounds_width = bounds.width.abs();
        let bounds_height = bounds.height.abs();

        if bounds_width <= 0.0 && bounds_height <= 0.0 {
            return NodeViewTransform::new(
                ScreenPoint::new(size.width / 2.0 - bounds.mid_x(), size.height / 2.0 + bounds.mid_y()),
                1.0,
            );
        }

        let fitted = ((size.width - 2.0 * margin) / bounds_width.max(1.0))
            .min((size.height - 2.0 * margin) / bounds_height.max(1.0));
        let zoom = fitted.clamp(Self::MINIMUM_ZOOM, 1.0);

        NodeViewTransform::new(
            ScreenPoint::new(size.width / 2.0 - bounds.mid_x() * zoom, size.height / 2.0 + bounds.mid_y() * zoom),
            zoom,
        )
    }
}
