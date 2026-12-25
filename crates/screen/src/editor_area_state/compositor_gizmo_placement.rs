use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct CompositorGizmoPlacement {
    pub image_rect: ScreenRect,
    pub image_size: ScreenSize,
}

impl CompositorGizmoPlacement {
    pub fn new(image_rect: ScreenRect, image_size: ScreenSize) -> CompositorGizmoPlacement {
        CompositorGizmoPlacement { image_rect, image_size }
    }

    pub fn points_per_pixel(&self) -> f64 {
        self.image_rect.width.abs() / self.image_size.width.max(1.0)
    }

    pub fn points_per_row(&self) -> f64 {
        self.image_rect.height.abs() / self.image_size.height.max(1.0)
    }

    pub fn point(&self, pixel: &[f64]) -> ScreenPoint {
        let [x, y] = pixel else { return ScreenPoint::default() };

        ScreenPoint::new(
            self.image_rect.min_x() + x * self.points_per_pixel(),
            self.image_rect.max_y() - y * self.points_per_row(),
        )
    }

    pub fn pixel(&self, point: ScreenPoint) -> ScreenPoint {
        ScreenPoint::new(
            (point.x - self.image_rect.min_x()) / self.points_per_pixel(),
            (self.image_rect.max_y() - point.y) / self.points_per_row(),
        )
    }

    pub fn backdrop(
        image_size: ScreenSize,
        canvas: ScreenSize,
        zoom: f64,
        offset: ScreenSize,
        display_scale: f64,
    ) -> CompositorGizmoPlacement {
        let scale = display_scale.max(1.0);
        let size = ScreenSize::new(image_size.width * zoom / scale, image_size.height * zoom / scale);
        let middle =
            ScreenPoint::new(canvas.width / 2.0 + offset.width / scale, canvas.height / 2.0 - offset.height / scale);

        CompositorGizmoPlacement::new(
            ScreenRect::new(middle.x - size.width / 2.0, middle.y - size.height / 2.0, size.width, size.height),
            image_size,
        )
    }
}
