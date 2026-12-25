use glam::{DVec2, Vec2};
use melyth_action_values::geometry::transform::bezier::BezierPoint;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_geometry::transform_tools::bezier;
use melyth_geometry::transform_tools::grid_snap;

use crate::reference_editor::reference_snapshot::{GridShown, OutlineShown, PixelPoint};

pub const HIT_RADIUS_POINTS: f32 = 8.0;
const FIT_MARGIN: f32 = 0.94;
const ALIGN_FIT_MARGIN: f32 = 0.9;
const SUBJECT_PADDING: f32 = 0.06;
const SMALLEST_ZOOM: f32 = 0.02;
const LARGEST_ZOOM: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceViewTransform {
    pub zoom: f32,
    pub origin: RegionPoint,
}

impl Default for ReferenceViewTransform {
    fn default() -> Self {
        Self { zoom: 1.0, origin: RegionPoint::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferencePixelRect {
    pub min: PixelPoint,
    pub max: PixelPoint,
}

impl ReferencePixelRect {
    fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    fn enclosing(points: impl Iterator<Item = PixelPoint>) -> Option<Self> {
        points.fold(None, |found: Option<ReferencePixelRect>, point| {
            Some(match found {
                Some(rect) => ReferencePixelRect {
                    min: PixelPoint::new(rect.min.x.min(point.x), rect.min.y.min(point.y)),
                    max: PixelPoint::new(rect.max.x.max(point.x), rect.max.y.max(point.y)),
                },
                None => ReferencePixelRect { min: point, max: point },
            })
        })
    }
}

impl ReferenceViewTransform {
    pub fn to_view(self, pixel: PixelPoint) -> RegionPoint {
        RegionPoint { x: self.origin.x + pixel.x * self.zoom, y: self.origin.y + pixel.y * self.zoom }
    }

    pub fn to_pixels(self, point: RegionPoint) -> PixelPoint {
        PixelPoint::new((point.x - self.origin.x) / self.zoom, (point.y - self.origin.y) / self.zoom)
    }

    pub fn image_rect(&self, width_pixels: f32, height_pixels: f32) -> PointRect {
        PointRect::new(self.origin.x, self.origin.y, width_pixels * self.zoom, height_pixels * self.zoom)
    }

    pub fn panned(&self, delta_x: f32, delta_y: f32) -> Self {
        Self { zoom: self.zoom, origin: RegionPoint { x: self.origin.x + delta_x, y: self.origin.y + delta_y } }
    }

    pub fn zoomed(&self, factor: f32, about: RegionPoint) -> Self {
        let under = self.to_pixels(about);
        let zoom = (self.zoom * factor).clamp(SMALLEST_ZOOM, LARGEST_ZOOM);

        Self { zoom, origin: RegionPoint { x: about.x - under.x * zoom, y: about.y - under.y * zoom } }
    }

    pub fn framing(
        canvas: PointRect,
        width_pixels: f32,
        height_pixels: f32,
        subject: Option<ReferencePixelRect>,
    ) -> Self {
        let whole =
            ReferencePixelRect { min: PixelPoint::default(), max: PixelPoint::new(width_pixels, height_pixels) };
        let padded = subject.map(|subject| {
            let padding = subject.height() * SUBJECT_PADDING;

            ReferencePixelRect {
                min: PixelPoint::new((subject.min.x - padding).max(0.0), (subject.min.y - padding).max(0.0)),
                max: PixelPoint::new(
                    (subject.max.x + padding).min(width_pixels),
                    (subject.max.y + padding).min(height_pixels),
                ),
            }
        });
        let framed = padded.filter(|rect| rect.width() > 0.0 && rect.height() > 0.0).unwrap_or(whole);
        let zoom = (canvas.width / framed.width().max(1.0)).min(canvas.height / framed.height().max(1.0)) * FIT_MARGIN;
        let centre = PixelPoint::new((framed.min.x + framed.max.x) / 2.0, (framed.min.y + framed.max.y) / 2.0);

        Self {
            zoom: zoom.max(SMALLEST_ZOOM),
            origin: RegionPoint {
                x: canvas.x + canvas.width / 2.0 - centre.x * zoom,
                y: canvas.y + canvas.height / 2.0 - centre.y * zoom,
            },
        }
    }

    pub fn align_fitting(canvas: PointRect, width_pixels: f32, height_pixels: f32) -> Self {
        let zoom =
            (canvas.width / width_pixels.max(1.0)).min(canvas.height / height_pixels.max(1.0)) * ALIGN_FIT_MARGIN;

        Self {
            zoom: zoom.max(SMALLEST_ZOOM),
            origin: RegionPoint {
                x: canvas.x + (canvas.width - width_pixels * zoom) / 2.0,
                y: canvas.y + (canvas.height - height_pixels * zoom) / 2.0,
            },
        }
    }
}

pub fn cutout_bounds(cutouts: &[OutlineShown]) -> Option<ReferencePixelRect> {
    ReferencePixelRect::enclosing(cutouts.iter().flat_map(|outline| {
        outline
            .points
            .iter()
            .flat_map(|point| [point.anchor, point.anchor.plus(point.handle_in), point.anchor.plus(point.handle_out)])
    }))
}

pub fn guides_bounds(top: f32, bottom: f32, center: f32) -> ReferencePixelRect {
    let subject_height = bottom - top;

    ReferencePixelRect {
        min: PixelPoint::new(center - subject_height * 0.3, top),
        max: PixelPoint::new(center + subject_height * 0.3, bottom),
    }
}

pub fn distance_points(start: RegionPoint, end: RegionPoint) -> f32 {
    (start.x - end.x).hypot(start.y - end.y)
}

fn bezier_point_of(point: &crate::reference_editor::reference_snapshot::OutlinePoint) -> BezierPoint {
    let vector = |pixel: PixelPoint| Vec2::new(pixel.x, pixel.y);

    BezierPoint {
        anchor: vector(point.anchor),
        handle_in: vector(point.handle_in),
        handle_out: vector(point.handle_out),
    }
}

pub fn segment_point(
    start: &crate::reference_editor::reference_snapshot::OutlinePoint,
    end: &crate::reference_editor::reference_snapshot::OutlinePoint,
    t: f32,
) -> PixelPoint {
    let shown = bezier::segment_point(&bezier_point_of(start), &bezier_point_of(end), t);

    PixelPoint::new(shown.x, shown.y)
}

pub fn snapped_to_grid(grid: &GridShown, pixel: PixelPoint, reach_pixels: f32) -> Option<PixelPoint> {
    let origin = DVec2::new(f64::from(grid.origin.x), f64::from(grid.origin.y));
    let point = DVec2::new(f64::from(pixel.x), f64::from(pixel.y));
    let snapped = grid_snap::snapped_to_grid(origin, f64::from(grid.spacing_pixels), point, f64::from(reach_pixels))?;

    Some(PixelPoint::new(snapped.x as f32, snapped.y as f32))
}
