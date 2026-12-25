use crate::hit_path::hit_list::{HitAction, WidgetKind};
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon, LineSegment, PictureId, PictureMark, RoundedCorners};
use melyth_interface_draw::layout_tree::{CurvePoints, RampStop};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::layout::layout_colours::{box_inner, box_outline, rgba_from_hex};
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::scope_shape::{ScopeCurve, ScopeShape};

const RAMP_TOOLTIP: &str = "Drag a stop to move it along the ramp";
const CURVE_TOOLTIP: &str = "Drag a point to shape the curve";
const RAMP_SLICES: usize = 64;
const RAMP_MARKER_POINTS: f32 = 5.0;
const CURVE_POINT_POINTS: f32 = 3.0;
const CURVE_GRID_LINES: usize = 4;
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const BLACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
const ACTIVE_MARKER: Rgba = rgba_from_hex(0xffaf_29ff);
const GRID_LINE: Rgba = rgba_from_hex(0x5858_58ff);
const CURVE_LINE: Rgba = rgba_from_hex(0xe6e6_e6ff);
const INACTIVE_CURVE_LINE: Rgba = rgba_from_hex(0x8080_80ff);
const SELECTED_POINT: Rgba = rgba_from_hex(0xffff_ffff);
const POINT: Rgba = rgba_from_hex(0x0000_00ff);
const SCOPE_BACK: Rgba = rgba_from_hex(0x0000_0066);
const SCOPE_FILL_ALPHA: f32 = 0.55;

pub const RAMP_HEIGHT_UNITS: f32 = 1.2;
pub const CURVE_HEIGHT_UNITS: f32 = 10.0;

pub struct RampWidget<'node> {
    pub control_id: &'node str,
    pub stops: &'node [RampStop],
    pub active: Option<usize>,
    pub enabled: bool,
}

pub struct CurveWidget<'node> {
    pub control_id: &'node str,
    pub curves: &'node [CurvePoints],
    pub active_curve: usize,
    pub view: [f32; 4],
    pub enabled: bool,
}

fn mixed_colour(first: Rgba, second: Rgba, factor: f32) -> Rgba {
    let mix = |from: f32, to: f32| from + (to - from) * factor;

    Rgba::new(
        mix(first.red, second.red),
        mix(first.green, second.green),
        mix(first.blue, second.blue),
        mix(first.alpha, second.alpha),
    )
}

pub fn ramp_colour_at(stops: &[RampStop], position: f32) -> Rgba {
    let Some(first) = stops.first() else { return BLACK };
    if position <= first.position {
        return first.colour;
    }

    for pair in stops.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        if position <= right.position {
            let span = right.position - left.position;
            let factor = if span > 0.0 { (position - left.position) / span } else { 1.0 };

            return mixed_colour(left.colour, right.colour, factor);
        }
    }

    stops.last().map_or(BLACK, |last| last.colour)
}

fn quad(left: f32, top: f32, right: f32, bottom: f32, colour: Rgba) -> DrawItem {
    DrawItem::Polygon(FilledPolygon {
        points: vec![
            RegionPoint { x: left, y: top },
            RegionPoint { x: right, y: top },
            RegionPoint { x: right, y: bottom },
            RegionPoint { x: left, y: bottom },
        ],
        colour,
    })
}

impl LayoutPass<'_> {
    pub fn paint_picture(&mut self, picture: u64, rect: PointRect) {
        let side = rect.height.min(rect.width);
        let square = PointRect::new(rect.x + (rect.width - side) * 0.5, rect.y, side, side);
        let shown = self.region_rect(square);

        self.draw.push(DrawItem::Picture(PictureMark { rect: shown, picture: PictureId(picture), tint: WHITE }));
    }

    pub fn paint_scope(&mut self, shape: &ScopeShape, rect: PointRect) {
        self.push_round_box(BoxPaint {
            rect,
            radius: self.theme.regular.roundness * self.metrics.unit,
            corners: RoundedCorners::ALL,
            fill_top: SCOPE_BACK,
            fill_bottom: SCOPE_BACK,
            outline: SCOPE_BACK,
            emboss: None,
        });
        self.push_clip(rect);

        match shape {
            ScopeShape::Curves { curves, filled } => {
                for curve in curves {
                    self.paint_scope_curve(curve, *filled, rect);
                }
            }
            ScopeShape::Picture { picture, square: true } => self.paint_picture(*picture, rect),
            ScopeShape::Picture { picture, square: false } => {
                let shown = self.region_rect(rect);

                self.draw.push(DrawItem::Picture(PictureMark {
                    rect: shown,
                    picture: PictureId(*picture),
                    tint: WHITE,
                }));
            }
        }

        self.pop_clip();
    }

    fn paint_scope_curve(&mut self, curve: &ScopeCurve, filled: bool, rect: PointRect) {
        let shown = self.region_rect(rect);
        let step = shown.width / curve.heights.len().saturating_sub(1).max(1) as f32;
        let points: Vec<RegionPoint> = curve
            .heights
            .iter()
            .enumerate()
            .map(|(index, height)| RegionPoint {
                x: shown.x + index as f32 * step,
                y: shown.max_y() - shown.height * height.clamp(0.0, 1.0),
            })
            .collect();

        if filled {
            let outline = std::iter::once(RegionPoint { x: shown.x, y: shown.max_y() })
                .chain(points.iter().copied())
                .chain(std::iter::once(RegionPoint { x: shown.max_x(), y: shown.max_y() }))
                .collect();
            let colour = Rgba { alpha: curve.colour.alpha * SCOPE_FILL_ALPHA, ..curve.colour };

            self.draw.push(DrawItem::Polygon(FilledPolygon { points: outline, colour }));

            return;
        }

        for pair in points.windows(2) {
            self.draw.push(DrawItem::Line(LineSegment {
                from: pair[0],
                to: pair[1],
                width_points: 1.0,
                colour: curve.colour,
            }));
        }
    }

    pub fn paint_colour_ramp(&mut self, ramp: &RampWidget<'_>, rect: PointRect) {
        let shown = self.region_rect(rect);
        let mut sorted = ramp.stops.to_vec();

        sorted.sort_by(|first, second| first.position.total_cmp(&second.position));

        let slice_width = shown.width / RAMP_SLICES as f32;

        for slice in 0..RAMP_SLICES {
            let left = shown.x + slice as f32 * slice_width;
            let centre = (slice as f32 + 0.5) / RAMP_SLICES as f32;

            self.draw.push(quad(left, shown.y, left + slice_width, shown.max_y(), ramp_colour_at(&sorted, centre)));
        }

        for (index, stop) in ramp.stops.iter().enumerate() {
            let x = shown.x + stop.position.clamp(0.0, 1.0) * shown.width;
            let colour = if ramp.active == Some(index) { ACTIVE_MARKER } else { WHITE };
            let marker = RAMP_MARKER_POINTS;

            self.draw.push(DrawItem::Line(LineSegment {
                from: RegionPoint { x, y: shown.y },
                to: RegionPoint { x, y: shown.max_y() },
                width_points: if ramp.active == Some(index) { 2.0 } else { 1.0 },
                colour,
            }));
            self.draw.push(DrawItem::Polygon(FilledPolygon {
                points: vec![
                    RegionPoint { x: x - marker, y: shown.max_y() },
                    RegionPoint { x: x + marker, y: shown.max_y() },
                    RegionPoint { x, y: shown.max_y() - marker },
                ],
                colour,
            }));
        }

        self.push_area_hit(ramp.control_id, RAMP_TOOLTIP, rect, ramp.enabled);
    }

    pub fn paint_curve_mapping(&mut self, curve: &CurveWidget<'_>, rect: PointRect) {
        let radius = self.theme.regular.roundness * self.metrics.unit;

        self.push_round_box(BoxPaint {
            rect,
            radius,
            corners: RoundedCorners::ALL,
            fill_top: box_inner(),
            fill_bottom: box_inner(),
            outline: box_outline(),
            emboss: None,
        });

        let shown = self.region_rect(rect);
        let [x_min, y_min, x_max, y_max] = curve.view;
        let width_units = (x_max - x_min).max(f32::EPSILON);
        let height_units = (y_max - y_min).max(f32::EPSILON);
        let to_region = |point: [f32; 2]| RegionPoint {
            x: shown.x + (point[0] - x_min) / width_units * shown.width,
            y: shown.max_y() - (point[1] - y_min) / height_units * shown.height,
        };

        for line in 1..CURVE_GRID_LINES {
            let fraction = line as f32 / CURVE_GRID_LINES as f32;
            let x = shown.x + fraction * shown.width;
            let y = shown.y + fraction * shown.height;

            self.draw.push(DrawItem::Line(LineSegment {
                from: RegionPoint { x, y: shown.y },
                to: RegionPoint { x, y: shown.max_y() },
                width_points: 1.0,
                colour: GRID_LINE,
            }));
            self.draw.push(DrawItem::Line(LineSegment {
                from: RegionPoint { x: shown.x, y },
                to: RegionPoint { x: shown.max_x(), y },
                width_points: 1.0,
                colour: GRID_LINE,
            }));
        }

        for (index, points) in curve.curves.iter().enumerate() {
            let is_active = index == curve.active_curve;
            let colour = if is_active { CURVE_LINE } else { INACTIVE_CURVE_LINE };

            for pair in points.points.windows(2) {
                self.draw.push(DrawItem::Line(LineSegment {
                    from: to_region(pair[0]),
                    to: to_region(pair[1]),
                    width_points: 1.5,
                    colour,
                }));
            }

            if !is_active {
                continue;
            }

            for (point_index, point) in points.points.iter().enumerate() {
                let centre = to_region(*point);
                let selected = points.selected.get(point_index).copied().unwrap_or(false);
                let size = CURVE_POINT_POINTS;

                self.draw.push(quad(
                    centre.x - size,
                    centre.y - size,
                    centre.x + size,
                    centre.y + size,
                    if selected { SELECTED_POINT } else { POINT },
                ));
            }
        }

        self.push_area_hit(curve.control_id, CURVE_TOOLTIP, rect, curve.enabled);
    }

    fn push_area_hit(&mut self, control_id: &str, tooltip: &str, rect: PointRect, enabled: bool) {
        self.push_hit(HitSpec {
            rect,
            widget: widget_id_of(control_id),
            kind: WidgetKind::Button,
            control_id,
            tooltip,
            action: HitAction::DragArea { control_id: control_id.to_owned() },
            enabled,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_mixes_its_neighbouring_stops() {
        let stops = [
            RampStop { position: 0.0, colour: Rgba::new(0.0, 0.0, 0.0, 1.0) },
            RampStop { position: 1.0, colour: Rgba::new(1.0, 1.0, 1.0, 1.0) },
        ];
        let middle = ramp_colour_at(&stops, 0.5);

        assert!((middle.red - 0.5).abs() < 1.0e-6);
        assert!((ramp_colour_at(&stops, 2.0).green - 1.0).abs() < 1.0e-6);
    }
}
