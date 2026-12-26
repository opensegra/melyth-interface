use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_snapshot::MarkerFlag;
use crate::animation_editors::editor_colours::{MARKER_TEXT, marker_colour, marker_selected_colour, scrub_back};
use crate::animation_editors::editor_geometry::marker_name_offset_points;

const LINE_POINTS: f32 = 1.0;
const DASH_POINTS: f32 = 6.0;
const DASH_DRAWN_POINTS: f32 = 3.0;
const LINE_END_ABOVE_BOTTOM_POINTS: f32 = 22.0;
const ICON_ABOVE_BOTTOM_POINTS: f32 = 10.0;
const NAME_ABOVE_ICON_POINTS: f32 = 5.0;
const ELEVATION_POINTS: f32 = 6.0;
const NAME_REACH_POINTS: f32 = 512.0;
const HIDDEN_CAMERA_ALPHA: f32 = 100.0 / 255.0;
const TRANSPARENT: Rgba = Rgba { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 };

#[derive(Clone, Copy, Debug)]
pub struct MarkerRow<'shown> {
    pub markers: &'shown [MarkerFlag],
    pub are_local: bool,
    pub band: PointRect,
    pub top: f32,
    pub current_frame: f32,
    pub text_size_points: f32,
    pub text_height_points: f32,
}

struct PlacedMarker<'shown> {
    marker: &'shown MarkerFlag,
    x: f32,
    next_x: f32,
    elevated: bool,
}

fn marker_icon(marker: &MarkerFlag, are_local: bool) -> &'static str {
    match (are_local, marker.camera.is_some(), marker.selected) {
        (true, _, true) => "PMARKER_SEL",
        (true, _, false) => "PMARKER",
        (false, true, true) => "OUTLINER_OB_CAMERA",
        (false, true, false) => "CAMERA_DATA",
        (false, false, true) => "MARKER_HLT",
        (false, false, false) => "MARKER",
    }
}

fn placed_markers<'shown>(row: &MarkerRow<'shown>, x_of_frame: &dyn Fn(f32) -> f32) -> Vec<PlacedMarker<'shown>> {
    let mut sorted: Vec<&MarkerFlag> = row.markers.iter().collect();

    sorted.sort_by_key(|marker| marker.frame);

    let is_current = |index: usize| {
        let after = |frame: i32| row.current_frame >= frame as f32;

        after(sorted[index].frame) && sorted.get(index + 1).is_none_or(|next| !after(next.frame))
    };
    let elevated: Vec<bool> = (0..sorted.len()).map(|index| sorted[index].selected || is_current(index)).collect();
    let x_at = |index: usize| x_of_frame(sorted[index].frame as f32).floor() + 0.5;
    let mut placed = Vec::with_capacity(sorted.len());
    let mut next_elevated_x = f32::INFINITY;

    for index in (0..sorted.len()).rev() {
        let x = x_at(index);
        let next_x = match elevated[index] {
            true => next_elevated_x,
            false if index + 1 < sorted.len() => x_at(index + 1),
            false => f32::INFINITY,
        };

        if elevated[index] {
            next_elevated_x = x;
        }

        placed.push(PlacedMarker { marker: sorted[index], x, next_x, elevated: elevated[index] });
    }

    placed.sort_by_key(|marker| marker.elevated);

    placed
}

fn push_dashed_line(draw: &mut DrawList, x: f32, [top, bottom]: [f32; 2], colour: Rgba) {
    let mut dash_bottom = bottom;

    while dash_bottom > top {
        let dash_top = (dash_bottom - DASH_DRAWN_POINTS).max(top);

        draw.push(DrawItem::Line(LineSegment {
            from: RegionPoint { x, y: dash_top },
            to: RegionPoint { x, y: dash_bottom },
            width_points: LINE_POINTS,
            colour,
        }));
        dash_bottom -= DASH_POINTS;
    }
}

fn lay_out_marker(draw: &mut DrawList, row: &MarkerRow<'_>, placed: &PlacedMarker<'_>) {
    let PlacedMarker { marker, x, next_x, elevated } = placed;
    let bottom = row.band.max_y();
    let line_colour = if marker.selected { marker_selected_colour() } else { marker_colour() };
    let icon_side = reference_scale_roots().icon_size_points();
    let icon_rect =
        PointRect::new(x - 0.5 * icon_side, bottom - ICON_ABOVE_BOTTOM_POINTS - icon_side, icon_side, icon_side);

    push_dashed_line(draw, *x, [row.top, bottom - LINE_END_ABOVE_BOTTOM_POINTS], line_colour);
    draw.push(DrawItem::Icon(IconMark {
        rect: icon_rect,
        icon: marker_icon(marker, row.are_local).to_owned(),
        tint: line_colour,
        is_idle_tool: false,
    }));

    let offset = marker_name_offset_points();
    let name_left = x + offset;
    let name_right = (next_x - offset).min(row.band.max_x());
    if name_right <= name_left {
        return;
    }

    let text_colour = if marker.selected { marker_selected_colour() } else { MARKER_TEXT };
    let (name, colour) = match &marker.camera {
        Some(camera) if camera.renders => (&camera.name, text_colour),
        Some(camera) => (&camera.name, Rgba { alpha: HIDDEN_CAMERA_ALPHA, ..text_colour }),
        None => (&marker.name, text_colour),
    };
    let raised = if *elevated { ELEVATION_POINTS } else { 0.0 };
    let name_middle = bottom - ICON_ABOVE_BOTTOM_POINTS - NAME_ABOVE_ICON_POINTS - raised;
    let baseline_y = name_middle + (0.5 * row.text_height_points).floor();

    draw.push(DrawItem::Text(TextRun {
        baseline_origin: RegionPoint { x: name_left, y: baseline_y },
        text: name.clone(),
        size_points: row.text_size_points,
        colour,
        clip: Some(PointRect::new(name_left, row.band.y, name_right - name_left, row.band.height)),
        style: TextStyle::Plain,
    }));
}

pub fn lay_out_marker_row(draw: &mut DrawList, row: &MarkerRow<'_>, x_of_frame: &dyn Fn(f32) -> f32) {
    let band = row.band;
    if band.width <= 0.0 || band.height <= 0.0 {
        return;
    }

    draw.push(DrawItem::RoundBox(RoundBox {
        rect: band,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: scrub_back(),
        fill_bottom: scrub_back(),
        outline: TRANSPARENT,
        emboss: None,
    }));
    draw.push(DrawItem::ClipPush(PointRect::new(band.x, row.top, band.width, band.max_y() - row.top)));

    let shown = band.x - NAME_REACH_POINTS..=band.max_x() + marker_name_offset_points();

    for placed in placed_markers(row, x_of_frame).iter().filter(|placed| shown.contains(&placed.x)) {
        lay_out_marker(draw, row, placed);
    }

    draw.push(DrawItem::ClipPop);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation_editors::animation_snapshot::MarkerCamera;

    fn marker(name: &str, frame: i32, selected: bool) -> MarkerFlag {
        MarkerFlag { name: name.to_owned(), frame, selected, camera: None }
    }

    fn laid_out(markers: &[MarkerFlag]) -> DrawList {
        let mut draw = DrawList::default();
        let row = MarkerRow {
            markers,
            are_local: false,
            band: PointRect::new(0.0, 66.0, 400.0, 34.0),
            top: 20.0,
            current_frame: 1.0,
            text_size_points: 11.0,
            text_height_points: 13.0,
        };

        lay_out_marker_row(&mut draw, &row, &|frame| 4.0 * frame);

        draw
    }

    fn names(draw: &DrawList) -> Vec<(String, f32, PointRect)> {
        draw.items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Text(run) => run.clip.map(|clip| (run.text.clone(), run.baseline_origin.y, clip)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_selected_marker_is_drawn_last_and_its_name_stands_higher() {
        let shown = names(&laid_out(&[marker("Second", 40, true), marker("Third", 60, false)]));

        assert_eq!(shown.iter().map(|(name, ..)| name.as_str()).collect::<Vec<_>>(), ["Third", "Second"]);
        assert_eq!(shown[0].1 - shown[1].1, ELEVATION_POINTS);
        assert_eq!(shown[1].2.max_x(), 400.0, "no other name stands as high");
    }

    #[test]
    fn a_name_ends_at_the_next_marker_and_a_bound_camera_gives_its_own() {
        let bound = MarkerFlag {
            camera: Some(MarkerCamera { name: "Wide".to_owned(), renders: true }),
            ..marker("F_40", 40, false)
        };
        let shown = names(&laid_out(&[marker("Next", 60, false), bound]));
        let wide = shown.iter().find(|(name, ..)| name == "Wide").map(|(.., clip)| clip.max_x());

        assert!(wide.is_some_and(|right| right < 240.0), "{shown:?}");
    }
}
