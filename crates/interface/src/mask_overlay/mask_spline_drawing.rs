use melyth_action_values::mask::data_block::MaskDisplayType;
use melyth_action_values::mask::spline::MaskHandleType;
use melyth_engine_session::mask_drawing::{MaskHandleShown, MaskPointShown, MaskSplineShown};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;

const BLACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const CLEAR: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
const SPLINE_SELECTED: Rgba = Rgba::new(1.0, 0.0, 0.0, 1.0);
const SPLINE_PLAIN: Rgba = Rgba::new(HALF_LEVEL, 0.0, 0.0, 1.0);
const FEATHER_SELECTED: Rgba = Rgba::new(0.0, 1.0, 0.0, 1.0);
const FEATHER_PLAIN: Rgba = Rgba::new(0.0, HALF_LEVEL, 0.0, 1.0);
const POINT_SELECTED: Rgba = Rgba::new(1.0, 0.521_569, 0.0, 1.0);
const CENTRE_PLAIN: Rgba = Rgba::new(1.0, 1.0, 0.0, 1.0);
const HANDLE_BACK: Rgba = Rgba::grey(0.376_471);
const HANDLE_FREE: Rgba = Rgba::new(0.454_902, 0.349_02, 0.0, 1.0);
const HANDLE_AUTO: Rgba = Rgba::new(0.454_902, 0.050_98, 0.0, 1.0);
const HANDLE_ALIGNED: Rgba = Rgba::new(0.082_353, 0.439_216, 0.0, 1.0);
const HALF_LEVEL: f32 = 128.0 / 255.0;
const FLAT_CURVE_ALPHA: f32 = 128.0 / 255.0;
const FLAT_FEATHER_ALPHA: f32 = 64.0 / 255.0;
const BACK_WIDTH_POINTS: f32 = 3.0;
const LINE_WIDTH_POINTS: f32 = 1.0;
const DASH_POINTS: f32 = 2.0;
const POINT_SIDE_POINTS: f32 = 10.0;
const SMALL_POINT_SHARE: f32 = 0.7;
const HANDLE_FILL_ALPHA: f32 = 0.25;
const HANDLE_RING_POINTS: f32 = 1.5;
const CENTRE_SIDE_POINTS: f32 = 12.0;

struct SplineDrawing<'drawing> {
    items: Vec<DrawItem>,
    place: &'drawing dyn Fn([f32; 2]) -> RegionPoint,
    display_type: MaskDisplayType,
    interface_scale: f32,
}

struct CurveStroke {
    colour: Rgba,
    in_active_layer: bool,
    is_feather: bool,
    closed: bool,
}

fn faded(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

fn averaged(first: Rgba, second: Rgba) -> Rgba {
    Rgba::new(
        0.5 * (first.red + second.red),
        0.5 * (first.green + second.green),
        0.5 * (first.blue + second.blue),
        first.alpha,
    )
}

fn layer_tinted(colour: Rgba, in_active_layer: bool) -> Rgba {
    if in_active_layer { colour } else { averaged(colour, Rgba::grey(HALF_LEVEL)) }
}

fn spline_colour(spline: &MaskSplineShown) -> Rgba {
    match (spline.selected, spline.active) {
        (true, true) => WHITE,
        (true, false) => SPLINE_SELECTED,
        (false, _) => SPLINE_PLAIN,
    }
}

fn point_colour(selected: bool, active: bool) -> Rgba {
    match (selected, active) {
        (true, true) => WHITE,
        (true, false) => POINT_SELECTED,
        (false, _) => BLACK,
    }
}

fn handle_line_colour(handle_type: MaskHandleType) -> Option<Rgba> {
    match handle_type {
        MaskHandleType::Free => Some(HANDLE_FREE),
        MaskHandleType::Auto => Some(HANDLE_AUTO),
        MaskHandleType::Aligned | MaskHandleType::AlignedDoubleside => Some(HANDLE_ALIGNED),
        MaskHandleType::Vector => None,
    }
}

fn point_between(from: RegionPoint, to: RegionPoint, share: f32) -> RegionPoint {
    RegionPoint { x: from.x + (to.x - from.x) * share, y: from.y + (to.y - from.y) * share }
}

fn dashes_of(path: &[RegionPoint], dash_points: f32) -> Vec<(RegionPoint, RegionPoint)> {
    let mut dashes = Vec::new();
    let mut lit = true;
    let mut left_in_dash = dash_points;

    for pair in path.windows(2) {
        let length = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        if !length.is_finite() || length <= 0.0 {
            continue;
        }

        let mut walked = 0.0;

        while walked < length {
            let step = left_in_dash.min(length - walked);
            if lit {
                let from = point_between(pair[0], pair[1], walked / length);
                let to = point_between(pair[0], pair[1], (walked + step) / length);

                dashes.push((from, to));
            }

            walked += step;
            left_in_dash -= step;
            if left_in_dash <= f32::EPSILON * length.max(1.0) {
                lit = !lit;
                left_in_dash = dash_points;
            }
            if step <= f32::EPSILON * length {
                break;
            }
        }
    }

    dashes
}

impl SplineDrawing<'_> {
    fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.items.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    fn push_path(&mut self, path: &[RegionPoint], width_points: f32, colour: Rgba) {
        for pair in path.windows(2) {
            self.push_line(pair[0], pair[1], width_points, colour);
        }
    }

    fn push_disc(&mut self, centre: RegionPoint, side_points: f32, fill: Rgba, outline: Rgba) {
        let half = 0.5 * side_points;

        self.items.push(DrawItem::RoundBox(RoundBox {
            rect: PointRect::new(centre.x - half, centre.y - half, side_points, side_points),
            radius_points: half,
            corners: RoundedCorners::ALL,
            fill_top: fill,
            fill_bottom: fill,
            outline,
            emboss: None,
        }));
    }

    fn push_curve(&mut self, curve: &[[f32; 2]], stroke: &CurveStroke) {
        let mut path: Vec<RegionPoint> = curve.iter().map(|position| (self.place)(*position)).collect();
        if path.len() < 2 {
            return;
        }
        if stroke.closed {
            path.push(path[0]);
        }

        let line = layer_tinted(stroke.colour, stroke.in_active_layer);
        let back = layer_tinted(BLACK, stroke.in_active_layer);

        match self.display_type {
            MaskDisplayType::Outline => {
                self.push_path(&path, BACK_WIDTH_POINTS, back);
                self.push_path(&path, LINE_WIDTH_POINTS, line);
            }
            MaskDisplayType::Dash => {
                self.push_path(&path, LINE_WIDTH_POINTS, back);
                for (from, to) in dashes_of(&path, DASH_POINTS) {
                    self.push_line(from, to, LINE_WIDTH_POINTS, line);
                }
            }
            MaskDisplayType::Black | MaskDisplayType::White => {
                let level = if self.display_type == MaskDisplayType::Black { BLACK } else { WHITE };
                let (flat, alpha) = if stroke.is_feather {
                    (averaged(level, stroke.colour), FLAT_FEATHER_ALPHA)
                } else {
                    (level, FLAT_CURVE_ALPHA)
                };

                self.push_path(&path, LINE_WIDTH_POINTS, faded(layer_tinted(flat, stroke.in_active_layer), alpha));
            }
        }
    }

    fn push_handle(&mut self, point: &MaskPointShown, handle: &MaskHandleShown) {
        let Some(line) = handle_line_colour(handle.handle_type) else { return };

        let from = (self.place)(point.position);
        let to = (self.place)(handle.position);
        let ring = point_colour(handle.selected, point.active);
        let side = POINT_SIDE_POINTS * self.interface_scale;

        if self.display_type == MaskDisplayType::Outline {
            self.push_line(from, to, BACK_WIDTH_POINTS, HANDLE_BACK);
        }

        self.push_line(from, to, LINE_WIDTH_POINTS, line);
        self.push_disc(to, side, faded(ring, HANDLE_FILL_ALPHA), ring);
        self.push_disc(to, side - HANDLE_RING_POINTS, CLEAR, ring);
    }

    fn push_spline(&mut self, spline: &MaskSplineShown) {
        let in_active_layer = spline.in_active_layer;
        let feather_colour = if spline.selected { FEATHER_SELECTED } else { FEATHER_PLAIN };
        let small_side = SMALL_POINT_SHARE * POINT_SIDE_POINTS * self.interface_scale;

        for feather in &spline.feathers {
            let stroke =
                CurveStroke { colour: feather_colour, in_active_layer, is_feather: true, closed: spline.cyclic };

            self.push_curve(feather, &stroke);
        }

        let stroke =
            CurveStroke { colour: spline_colour(spline), in_active_layer, is_feather: false, closed: spline.cyclic };

        self.push_curve(&spline.curve, &stroke);
        for feather in &spline.feather_points {
            let centre = (self.place)(feather.position);

            self.push_disc(centre, small_side, point_colour(feather.selected, feather.active), CLEAR);
        }

        for point in &spline.points {
            for handle in &point.handles {
                self.push_handle(point, handle);
            }

            let centre = (self.place)(point.position);

            self.push_disc(centre, small_side, point_colour(point.selected, point.active), CLEAR);
        }

        if let Some(centre) = spline.centre {
            let fill = if spline.active { WHITE } else { CENTRE_PLAIN };
            let centre = (self.place)(centre);

            self.push_disc(centre, CENTRE_SIDE_POINTS * self.interface_scale, fill, BLACK);
        }
    }
}

pub fn mask_spline_items(
    shown: &MaskCanvasShown,
    interface_scale: f32,
    place: &dyn Fn([f32; 2]) -> RegionPoint,
) -> Vec<DrawItem> {
    if !shown.shows_spline {
        return Vec::new();
    }

    let mut drawing = SplineDrawing { items: Vec::new(), place, display_type: shown.display_type, interface_scale };

    for spline in &shown.drawing.splines {
        drawing.push_spline(spline);
    }

    drawing.items
}

pub fn mask_point_in(picture: PointRect, position: [f32; 2]) -> RegionPoint {
    let longest = picture.width.max(picture.height);

    RegionPoint {
        x: picture.x + 0.5 * picture.width + (position[0] - 0.5) * longest,
        y: picture.y + 0.5 * picture.height - (position[1] - 0.5) * longest,
    }
}

pub fn mask_position_in(picture: PointRect, point: RegionPoint) -> [f32; 2] {
    let longest = picture.width.max(picture.height).max(1.0);

    [
        (point.x - picture.x - 0.5 * picture.width) / longest + 0.5,
        (picture.y + 0.5 * picture.height - point.y) / longest + 0.5,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_engine_session::mask_drawing::MaskDrawing;

    fn line_spline(in_active_layer: bool) -> MaskSplineShown {
        MaskSplineShown {
            in_active_layer,
            active: true,
            selected: true,
            cyclic: false,
            curve: vec![[0.0, 0.0], [10.0, 0.0]],
            feathers: Vec::new(),
            feather_points: Vec::new(),
            points: Vec::new(),
            centre: None,
        }
    }

    fn lines_of(display_type: MaskDisplayType, in_active_layer: bool) -> Vec<LineSegment> {
        let shown = MaskCanvasShown {
            drawing: MaskDrawing { splines: vec![line_spline(in_active_layer)] },
            display_type,
            ..MaskCanvasShown::default()
        };
        let place = |position: [f32; 2]| RegionPoint { x: position[0], y: position[1] };

        mask_spline_items(&shown, 1.0, &place)
            .into_iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Line(line) => Some(line),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn an_outlined_spline_has_a_wide_black_line_under_its_own() {
        let lines = lines_of(MaskDisplayType::Outline, true);

        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].width_points, lines[0].colour), (BACK_WIDTH_POINTS, BLACK));
        assert_eq!((lines[1].width_points, lines[1].colour), (LINE_WIDTH_POINTS, WHITE));
    }

    #[test]
    fn a_dashed_spline_lights_every_other_dash() {
        let lines = lines_of(MaskDisplayType::Dash, true);
        let lit: f32 = lines[1..].iter().map(|line| line.to.x - line.from.x).sum();

        assert_eq!(lines.len(), 4);
        assert!((lit - 6.0).abs() < 1e-4, "{lit} of 10 points are lit");
    }

    #[test]
    fn a_spline_of_another_layer_is_greyed() {
        let lines = lines_of(MaskDisplayType::Outline, false);

        assert!((lines[1].colour.red - 0.5 * (1.0 + HALF_LEVEL)).abs() < 1e-6);
        assert!((lines[0].colour.red - 0.5 * HALF_LEVEL).abs() < 1e-6);
    }

    #[test]
    fn a_hidden_spline_draws_nothing() {
        let shown = MaskCanvasShown {
            drawing: MaskDrawing { splines: vec![line_spline(true)] },
            shows_spline: false,
            ..MaskCanvasShown::default()
        };

        assert!(mask_spline_items(&shown, 1.0, &|_| RegionPoint { x: 0.0, y: 0.0 }).is_empty());
    }

    #[test]
    fn mask_space_is_centred_on_the_shorter_side() {
        let picture = PointRect::new(0.0, 0.0, 200.0, 100.0);
        let centre = mask_point_in(picture, [0.5, 0.5]);
        let corner = mask_point_in(picture, [0.0, 0.25]);

        assert_eq!((centre.x, centre.y), (100.0, 50.0));
        assert_eq!((corner.x, corner.y), (0.0, 100.0));
        assert_eq!(mask_position_in(picture, corner), [0.0, 0.25]);
    }
}
