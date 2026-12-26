use crate::hit_path::hit_list::{HitAction, WidgetKind};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon, LineSegment, PictureId, PictureMark, RoundedCorners};
use melyth_interface_draw::layout_tree::RampStop;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::layout_colours::rgba_from_hex;
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::scope_shape::{ScopeCurve, ScopeShape};

const RAMP_TOOLTIP: &str = "Drag a stop to move it along the ramp";
const RAMP_SLICES: usize = 64;
const RAMP_MARKER_POINTS: f32 = 5.0;
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const BLACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
const ACTIVE_MARKER: Rgba = rgba_from_hex(0xffaf_29ff);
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

    pub fn push_area_hit(&mut self, control_id: &str, tooltip: &str, rect: PointRect, enabled: bool) {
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
