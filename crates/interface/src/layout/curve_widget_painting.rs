use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::view_theme::{AXIS_X, AXIS_Y};
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::layout_tree::CurvePoints;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::layout_pass::LayoutPass;

const CURVE_TOOLTIP: &str = "Drag a point to shape the curve";
const POINT_SIZE_POINTS: f32 = 6.0;
const SELECTED_POINT_SCALE: f32 = 1.2;
const ACTIVE_POINT_SCALE: f32 = 1.4;
const POINT_OUTLINE_SCALE: f32 = 1.4;
const SELECTED_POINT_OUTLINE_SCALE: f32 = 1.8;
const LINE_WIDTH_POINTS: f32 = 1.0;
const LIMIT_WIDTH_POINTS: f32 = 2.0;
const FINE_GRID_STEP: f32 = 0.25;
const COARSE_GRID_STEP: f32 = 1.0;
const HUE_GRID_STEP: f32 = 1.0 / 6.0;
const FINE_GRID_ALPHA: f32 = 64.0 / 255.0;
const COARSE_GRID_ALPHA: f32 = 92.0 / 255.0;
const HUE_GRID_COLOUR: Rgba = Rgba::new(0.0, 0.0, 0.0, 48.0 / 255.0);
const AXIS_ALPHA: f32 = 128.0 / 255.0;
const DISABLED_FADE: f32 = 1.0 / 3.0;
const CLOSEST_GRID_POINTS: f32 = 3.0;
const HUE_SLICES: usize = 96;

pub struct CurveWidget<'node> {
    pub control_id: &'node str,
    pub curves: &'node [CurvePoints],
    pub active_curve: usize,
    pub view: [f32; 4],
    pub enabled: bool,
}

struct ViewedCurve {
    shown: PointRect,
    view: [f32; 4],
    fade: f32,
}

impl ViewedCurve {
    fn x_of(&self, x: f32) -> f32 {
        let [x_min, _, x_max, _] = self.view;

        self.shown.x + (x - x_min) / (x_max - x_min) * self.shown.width
    }

    fn y_of(&self, y: f32) -> f32 {
        let [_, y_min, _, y_max] = self.view;

        self.shown.max_y() - (y - y_min) / (y_max - y_min) * self.shown.height
    }

    fn at(&self, point: [f32; 2]) -> RegionPoint {
        RegionPoint { x: self.x_of(point[0]), y: self.y_of(point[1]) }
    }

    fn faded(&self, colour: Rgba, alpha: f32) -> Rgba {
        Rgba { alpha: alpha * self.fade, ..colour }
    }

    fn column(&self, x: f32, colour: Rgba) -> DrawItem {
        let x = self.x_of(x);

        line_between(
            RegionPoint { x, y: self.shown.y },
            RegionPoint { x, y: self.shown.max_y() },
            LINE_WIDTH_POINTS,
            colour,
        )
    }

    fn level(&self, y: f32, colour: Rgba) -> DrawItem {
        let y = self.y_of(y);

        line_between(
            RegionPoint { x: self.shown.x, y },
            RegionPoint { x: self.shown.max_x(), y },
            LINE_WIDTH_POINTS,
            colour,
        )
    }

    fn grid(&self, step: f32, colour: Rgba) -> Vec<DrawItem> {
        let [x_min, y_min, x_max, y_max] = self.view;
        let steps_in = |low: f32, high: f32, length: f32| {
            let is_readable = step / (high - low) * length >= CLOSEST_GRID_POINTS;
            let first = (low / step).ceil() as i32;
            let last = if is_readable { (high / step).floor() as i32 } else { first - 1 };

            (first..=last).map(move |index| index as f32 * step)
        };
        let columns = steps_in(x_min, x_max, self.shown.width).map(|x| self.column(x, colour));
        let levels = steps_in(y_min, y_max, self.shown.height).map(|y| self.level(y, colour));

        columns.chain(levels).collect()
    }

    fn hue_backdrop(&self) -> Vec<DrawItem> {
        let (top, bottom) = (self.y_of(1.0), self.y_of(0.0));
        let slice_width = (self.x_of(1.0) - self.x_of(0.0)) / HUE_SLICES as f32;

        (0..HUE_SLICES)
            .map(|slice| {
                let left = self.x_of(0.0) + slice as f32 * slice_width;
                let corners = [[left, top], [left + slice_width, top], [left + slice_width, bottom], [left, bottom]];

                DrawItem::Polygon(FilledPolygon {
                    points: corners.map(|[x, y]| RegionPoint { x, y }).to_vec(),
                    colour: hue_colour((slice as f32 + 0.5) / HUE_SLICES as f32),
                })
            })
            .collect()
    }

    fn point_mark(&self, point: [f32; 2], size: f32, colour: Rgba) -> DrawItem {
        let centre = self.at(point);

        DrawItem::RoundBox(RoundBox {
            rect: PointRect::new(centre.x - size / 2.0, centre.y - size / 2.0, size, size),
            radius_points: size / 2.0,
            corners: RoundedCorners::ALL,
            fill_top: colour,
            fill_bottom: colour,
            outline: TRANSPARENT,
            emboss: None,
        })
    }
}

fn line_between(from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) -> DrawItem {
    DrawItem::Line(LineSegment { from, to, width_points, colour })
}

fn box_wire(shown: PointRect, width_points: f32, colour: Rgba) -> [DrawItem; 4] {
    let corners = [
        RegionPoint { x: shown.x, y: shown.y },
        RegionPoint { x: shown.max_x(), y: shown.y },
        RegionPoint { x: shown.max_x(), y: shown.max_y() },
        RegionPoint { x: shown.x, y: shown.max_y() },
    ];

    [0, 1, 2, 3].map(|side| line_between(corners[side], corners[(side + 1) % 4], width_points, colour))
}

fn hue_colour(hue: f32) -> Rgba {
    let channel = |shift: f32| (((hue + shift).fract() * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);

    Rgba::new(channel(0.0), channel(2.0 / 3.0), channel(1.0 / 3.0), 1.0)
}

fn has_size(view: [f32; 4]) -> bool {
    let [x_min, y_min, x_max, y_max] = view;

    x_max > x_min && y_max > y_min
}

impl LayoutPass<'_> {
    pub fn paint_curve_mapping(&mut self, curve: &CurveWidget<'_>, rect: PointRect) {
        let Some(points) = curve.curves.get(curve.active_curve) else { return };

        if !has_size(curve.view) {
            return;
        }

        let fade = if curve.enabled { 1.0 } else { DISABLED_FADE };
        let viewed = ViewedCurve { shown: self.region_rect(rect), view: curve.view, fade };

        self.push_clip(rect);
        self.paint_curve_backdrop(&viewed, points);
        self.paint_curve_line(&viewed, points);
        self.paint_curve_points(&viewed, points);
        self.pop_clip();

        let outline = Rgba { alpha: 1.0, ..self.theme.curve.outline };

        self.draw.items.extend(box_wire(viewed.shown, LINE_WIDTH_POINTS, outline));
        self.push_area_hit(curve.control_id, CURVE_TOOLTIP, rect, curve.enabled);
    }

    fn paint_curve_backdrop(&mut self, viewed: &ViewedCurve, points: &CurvePoints) {
        if points.spans_hues {
            self.draw.items.extend(viewed.hue_backdrop());
            self.draw.items.extend(viewed.grid(HUE_GRID_STEP, HUE_GRID_COLOUR));

            return;
        }

        let colours = &self.theme.curve;
        let (inner, limit, grid) = (colours.inner, colours.item, colours.outline_selected);
        let shown = viewed.shown;

        self.draw.push(DrawItem::Polygon(FilledPolygon {
            points: vec![
                RegionPoint { x: shown.x, y: shown.y },
                RegionPoint { x: shown.max_x(), y: shown.y },
                RegionPoint { x: shown.max_x(), y: shown.max_y() },
                RegionPoint { x: shown.x, y: shown.max_y() },
            ],
            colour: viewed.faded(inner, inner.alpha),
        }));

        if let Some([x_min, y_min, x_max, y_max]) = points.limits {
            let (corner, opposite) = (viewed.at([x_min, y_max]), viewed.at([x_max, y_min]));
            let limits = PointRect::new(corner.x, corner.y, opposite.x - corner.x, opposite.y - corner.y);

            self.draw.items.extend(box_wire(limits, LIMIT_WIDTH_POINTS, viewed.faded(limit, limit.alpha)));
        }

        self.draw.items.extend(viewed.grid(FINE_GRID_STEP, viewed.faded(grid, FINE_GRID_ALPHA)));
        self.draw.items.extend(viewed.grid(COARSE_GRID_STEP, viewed.faded(grid, COARSE_GRID_ALPHA)));
        self.draw.push(viewed.level(0.0, viewed.faded(AXIS_X.rgba(), AXIS_ALPHA)));
        self.draw.push(viewed.column(0.0, viewed.faded(AXIS_Y.rgba(), AXIS_ALPHA)));
    }

    fn paint_curve_line(&mut self, viewed: &ViewedCurve, points: &CurvePoints) {
        let colours = &self.theme.curve;
        let fill = viewed.faded(colours.item, colours.item.alpha);
        let stroke = viewed.faded(colours.inner_selected, colours.inner_selected.alpha);
        let line = if points.line.is_empty() { &points.points } else { &points.line };

        if !points.ground.is_empty() {
            let outline = line.iter().chain(&points.ground).map(|point| viewed.at(*point)).collect();

            self.draw.push(DrawItem::Polygon(FilledPolygon { points: outline, colour: fill }));
        }

        for pair in line.windows(2) {
            self.draw.push(line_between(viewed.at(pair[0]), viewed.at(pair[1]), LINE_WIDTH_POINTS, stroke));
        }
    }

    fn paint_curve_points(&mut self, viewed: &ViewedCurve, points: &CurvePoints) {
        let colours = &self.theme.curve;
        let size = POINT_SIZE_POINTS;
        let plain = viewed.faded(colours.text, 1.0);
        let chosen = viewed.faded(colours.text_selected, 1.0);
        let behind = viewed.faded(colours.inner_selected, colours.inner_selected.alpha);
        let is_selected = |index: usize| points.selected.get(index).copied().unwrap_or(false);
        let mut marks = Vec::new();

        if points.spans_hues {
            marks.extend(points.points.iter().enumerate().map(|(index, point)| {
                let scale = if is_selected(index) { SELECTED_POINT_OUTLINE_SCALE } else { POINT_OUTLINE_SCALE };

                viewed.point_mark(*point, size * scale, behind)
            }));
        }

        for shows_selected in [false, true] {
            let (scale, colour) = if shows_selected { (SELECTED_POINT_SCALE, chosen) } else { (1.0, plain) };
            let drawn = points.points.iter().enumerate().filter(|(index, _)| is_selected(*index) == shows_selected);

            marks.extend(drawn.map(|(_, point)| viewed.point_mark(*point, size * scale, colour)));
        }

        if let Some(point) = points.active.and_then(|index| points.points.get(index)) {
            marks.push(viewed.point_mark(*point, size * ACTIVE_POINT_SCALE, chosen));
        }

        self.draw.items.extend(marks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_view() -> ViewedCurve {
        ViewedCurve { shown: PointRect::new(10.0, 20.0, 100.0, 50.0), view: [0.0, 0.0, 1.0, 1.0], fade: 1.0 }
    }

    #[test]
    fn the_view_s_corners_land_on_the_widget_s_corners() {
        let viewed = unit_view();
        let (low, high) = (viewed.at([0.0, 0.0]), viewed.at([1.0, 1.0]));

        assert_eq!((low.x, low.y), (10.0, 70.0));
        assert_eq!((high.x, high.y), (110.0, 20.0));
    }

    #[test]
    fn a_grid_too_dense_to_read_is_left_out() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);

        assert_eq!(unit_view().grid(FINE_GRID_STEP, colour).len(), 10);
        assert!(unit_view().grid(0.01, colour).is_empty());
    }

    #[test]
    fn a_disabled_curve_is_faded_to_a_third() {
        let viewed = ViewedCurve { fade: DISABLED_FADE, ..unit_view() };

        assert!((viewed.faded(Rgba::new(1.0, 1.0, 1.0, 1.0), 0.9).alpha - 0.3).abs() < 1.0e-6);
    }

    #[test]
    fn the_hues_start_at_red_and_pass_green_at_a_third() {
        let (red, green) = (hue_colour(0.0), hue_colour(1.0 / 3.0));

        assert!(red.red > 0.99 && red.green < 0.01 && red.blue < 0.01);
        assert!(green.green > 0.99 && green.red < 0.01 && green.blue < 0.01);
    }
}
