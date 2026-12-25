use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::engine_request::PaintFrame;
use crate::image_editor::image_area_settings::ImageCentre;
use crate::region::annotation_canvas::CanvasPlaces;
use melyth_screen_values::image_view_geometry::image_view_fitting;

pub const UV_SPACE_PIXELS: f64 = 256.0;
pub const ZOOM_STEP: f64 = 1.259_921_049_894_873;
pub const SMALLEST_ZOOM: f64 = 1.0 / 128.0;
pub const LARGEST_ZOOM: f64 = 512.0;
const FRAME_SELECTED_MARGIN: f64 = 1.4;
const LARGEST_FRAME_SELECTED_ZOOM: f64 = 100.0;
const SMALLEST_SPAN: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageViewTransform {
    pub canvas: PointRect,
    pub pixels_per_point: f64,
    pub image_width_pixels: f64,
    pub image_height_pixels: f64,
    pub aspect: [f64; 2],
    pub zoom: f64,
    pub centre: ImageCentre,
}

pub fn clamped_zoom(zoom: f64) -> f64 {
    zoom.clamp(SMALLEST_ZOOM, LARGEST_ZOOM)
}

impl ImageViewTransform {
    pub fn with_annotation_places<Shown>(&self, shown: impl FnOnce(&CanvasPlaces<'_>) -> Shown) -> Shown {
        let to_canvas = |point| self.uv_at(point);
        let to_region = |uv| self.point_of_uv(uv);

        shown(&CanvasPlaces { area: self.canvas, to_canvas: &to_canvas, to_region: &to_region })
    }

    pub fn fitting_zoom(
        canvas: PointRect,
        image_pixels: [f64; 2],
        aspect: [f64; 2],
        pixels_per_point: f64,
        fits: bool,
    ) -> f64 {
        let canvas_points = [f64::from(canvas.width), f64::from(canvas.height)];

        image_view_fitting::fitting_zoom(canvas_points, image_pixels, aspect, pixels_per_point, fits)
    }

    pub fn points_per_pixel(&self) -> f64 {
        self.zoom / self.pixels_per_point
    }

    pub fn image_rect(&self) -> PointRect {
        let per_pixel = self.points_per_pixel();
        let width = self.image_width_pixels * self.aspect[0] * per_pixel;
        let height = self.image_height_pixels * self.aspect[1] * per_pixel;
        let middle_x = f64::from(self.canvas.x) + 0.5 * f64::from(self.canvas.width)
            - self.centre.x_pixels * self.aspect[0] * per_pixel;
        let middle_y = f64::from(self.canvas.y)
            + 0.5 * f64::from(self.canvas.height)
            + self.centre.y_pixels * self.aspect[1] * per_pixel;

        PointRect::new((middle_x - 0.5 * width) as f32, (middle_y - 0.5 * height) as f32, width as f32, height as f32)
    }

    pub fn point_of_uv(&self, uv: [f32; 2]) -> RegionPoint {
        let rect = self.image_rect();

        RegionPoint { x: rect.x + uv[0] * rect.width, y: rect.max_y() - uv[1] * rect.height }
    }

    pub fn uv_at(&self, point: RegionPoint) -> [f32; 2] {
        let rect = self.image_rect();

        [(point.x - rect.x) / rect.width.max(1.0), (rect.max_y() - point.y) / rect.height.max(1.0)]
    }

    pub fn pixel_at(&self, point: RegionPoint) -> [f64; 2] {
        let rect = self.image_rect();
        let per_pixel = self.points_per_pixel();

        [
            (f64::from(point.x) - f64::from(rect.x)) / (self.aspect[0] * per_pixel),
            (f64::from(rect.max_y()) - f64::from(point.y)) / (self.aspect[1] * per_pixel),
        ]
    }

    pub fn centre_keeping(&self, pixel: [f64; 2], point: RegionPoint, zoom: f64) -> ImageCentre {
        let per_pixel = zoom / self.pixels_per_point;
        let canvas_middle_x = f64::from(self.canvas.x) + 0.5 * f64::from(self.canvas.width);
        let canvas_middle_y = f64::from(self.canvas.y) + 0.5 * f64::from(self.canvas.height);

        ImageCentre {
            x_pixels: pixel[0]
                - 0.5 * self.image_width_pixels
                - (f64::from(point.x) - canvas_middle_x) / (self.aspect[0] * per_pixel),
            y_pixels: pixel[1] - 0.5 * self.image_height_pixels
                + (f64::from(point.y) - canvas_middle_y) / (self.aspect[1] * per_pixel),
        }
    }

    pub fn panned_centre(&self, delta_x_points: f32, delta_y_points: f32) -> ImageCentre {
        let per_pixel = self.points_per_pixel();

        ImageCentre {
            x_pixels: self.centre.x_pixels - f64::from(delta_x_points) / (self.aspect[0] * per_pixel),
            y_pixels: self.centre.y_pixels + f64::from(delta_y_points) / (self.aspect[1] * per_pixel),
        }
    }

    pub fn framing_of_uvs(&self, low: [f32; 2], high: [f32; 2]) -> (f64, ImageCentre) {
        let middle = [0.5 * f64::from(low[0] + high[0]), 0.5 * f64::from(low[1] + high[1])];
        let span =
            [f64::from(high[0] - low[0]) * FRAME_SELECTED_MARGIN, f64::from(high[1] - low[1]) * FRAME_SELECTED_MARGIN];
        let shown = [self.image_width_pixels * self.aspect[0], self.image_height_pixels * self.aspect[1]];
        let zoom = (f64::from(self.canvas.width) * self.pixels_per_point / (span[0] * shown[0]).max(SMALLEST_SPAN))
            .min(f64::from(self.canvas.height) * self.pixels_per_point / (span[1] * shown[1]).max(SMALLEST_SPAN))
            .min(LARGEST_FRAME_SELECTED_ZOOM);
        let centre = ImageCentre {
            x_pixels: ((middle[0] - 0.5) * shown[0]).round(),
            y_pixels: ((middle[1] - 0.5) * shown[1]).round(),
        };

        (clamped_zoom(zoom), centre)
    }
}

impl ImageViewTransform {
    pub fn region_pixel_of(&self, point: RegionPoint) -> [f32; 2] {
        let scale = self.pixels_per_point as f32;

        [(point.x - self.canvas.x) * scale, (self.canvas.max_y() - point.y) * scale]
    }

    pub fn paint_frame(&self, image: u64) -> PaintFrame {
        let rect = self.image_rect();
        let scale = self.pixels_per_point as f32;

        PaintFrame {
            image,
            region_size_pixels: [self.canvas.width * scale, self.canvas.height * scale],
            image_origin_pixels: [(rect.x - self.canvas.x) * scale, (self.canvas.max_y() - rect.max_y()) * scale],
            pixels_per_texel: (self.aspect[0] * self.points_per_pixel() * self.pixels_per_point) as f32,
        }
    }
}
