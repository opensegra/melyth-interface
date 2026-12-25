use melyth_screen_values::image_view_geometry::image_view_fitting;
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ImageViewGeometry {
    pub canvas: ScreenSize,
    pub pixels_per_point: f64,
    pub image_size: ScreenSize,
    pub aspect: ScreenSize,
    pub zoom: f64,
    pub centre: ScreenPoint,
}

impl ImageViewGeometry {
    pub fn points_per_pixel(&self) -> f64 {
        self.zoom / self.pixels_per_point
    }

    pub fn shown_size(&self) -> ScreenSize {
        ScreenSize::new(
            self.image_size.width * self.aspect.width * self.points_per_pixel(),
            self.image_size.height * self.aspect.height * self.points_per_pixel(),
        )
    }

    pub fn image_rect(&self) -> ScreenRect {
        let size = self.shown_size();
        let middle = ScreenPoint::new(
            self.canvas.width / 2.0 - self.centre.x * self.aspect.width * self.points_per_pixel(),
            self.canvas.height / 2.0 + self.centre.y * self.aspect.height * self.points_per_pixel(),
        );

        ScreenRect::new(middle.x - size.width / 2.0, middle.y - size.height / 2.0, size.width, size.height)
    }

    pub fn pixel(&self, point: ScreenPoint) -> ScreenPoint {
        let rect = self.image_rect();

        ScreenPoint::new(
            (point.x - rect.min_x()) / (self.aspect.width * self.points_per_pixel()),
            (rect.max_y() - point.y) / (self.aspect.height * self.points_per_pixel()),
        )
    }

    pub fn fitting_zoom(
        canvas: ScreenSize,
        image_size: ScreenSize,
        aspect: ScreenSize,
        pixels_per_point: f64,
        fits: bool,
    ) -> f64 {
        image_view_fitting::fitting_zoom(
            [canvas.width, canvas.height],
            [image_size.width, image_size.height],
            [aspect.width, aspect.height],
            pixels_per_point,
            fits,
        )
    }
}
