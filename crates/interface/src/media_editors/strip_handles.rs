use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::media_colours::STRIP_TEXT;
use crate::media_editors::media_editor_snapshot::SequencerStrip;
use crate::media_editors::media_painter::MediaPainter;

const DRAWN_HANDLE_POINTS: f32 = 5.0;
pub const PRESSED_HANDLE_POINTS: f32 = 15.0;
const NARROWEST_STRIP_POINTS: f32 = 25.0;
const HANDLE_RADIUS_POINTS: f32 = 3.0;
const FRAME_NUMBER_GAP_POINTS: f32 = 20.0;
const FRAME_NUMBER_HEIGHT_FACTOR: f32 = 0.4;
const LEFT_CORNERS: RoundedCorners = RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0);
const RIGHT_CORNERS: RoundedCorners = RoundedCorners(RoundedCorners::TOP_RIGHT.0 | RoundedCorners::BOTTOM_RIGHT.0);

pub struct HandlesShown {
    pub left: bool,
    pub right: bool,
    pub strip_selected: bool,
    pub takes_handles: bool,
    pub moving: bool,
    pub frames: (f32, f32),
    pub outline: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PointedStrip {
    pub strip: String,
    pub side: Option<StripSide>,
    pub with_neighbour: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PlacedStrip<'shown> {
    pub strip: &'shown SequencerStrip,
    pub rect: PointRect,
    pub locked: bool,
}

impl PlacedStrip<'_> {
    fn handle_points(&self) -> f32 {
        PRESSED_HANDLE_POINTS.min(0.25 * self.rect.width)
    }

    fn holds(&self, point: RegionPoint) -> bool {
        let padding = self.handle_points() / 3.0;

        (self.rect.y..=self.rect.max_y()).contains(&point.y)
            && (self.rect.x - padding..=self.rect.max_x() + padding).contains(&point.x)
    }

    fn distance_to_body(&self, x: f32) -> f32 {
        let left = self.rect.x + self.handle_points();
        let right = self.rect.max_x() - self.handle_points();

        (left - x).max(x - right).max(0.0)
    }

    fn side_at(&self, x: f32) -> Option<StripSide> {
        if !self.strip.takes_handles || self.locked || self.rect.width < NARROWEST_STRIP_POINTS {
            return None;
        }
        if x <= self.rect.x + self.handle_points() {
            return Some(StripSide::Left);
        }

        (x >= self.rect.max_x() - self.handle_points()).then_some(StripSide::Right)
    }

    fn touches(&self, other: &PlacedStrip<'_>) -> bool {
        self.strip.frame_end == other.strip.frame_start || self.strip.frame_start == other.strip.frame_end
    }
}

pub fn pointed_strip(placed: &[PlacedStrip<'_>], point: RegionPoint) -> Option<PointedStrip> {
    let mut under: Vec<&PlacedStrip<'_>> = placed.iter().filter(|strip| strip.holds(point)).collect();

    under.sort_by(|first, second| first.distance_to_body(point.x).total_cmp(&second.distance_to_body(point.x)));

    let nearest = under.first()?;
    let side = nearest.side_at(point.x);
    let with_neighbour = match (under.as_slice(), side) {
        ([_, other], Some(side)) => {
            nearest.touches(other) && other.side_at(point.x).is_some_and(|across| across != side)
        }
        _ => false,
    };

    Some(PointedStrip { strip: nearest.strip.id.clone(), side, with_neighbour })
}

fn paint_frame_numbers(painter: &mut MediaPainter<'_>, rect: PointRect, handles: &HandlesShown, width: f32) {
    let (first, last) = (handles.frames.0 as i64, handles.frames.1 as i64);
    let both_width = painter.measure(&format!("{first}{last}"));

    if rect.width < FRAME_NUMBER_GAP_POINTS + both_width {
        return;
    }

    let margin = 1.2 * width;
    let height = FRAME_NUMBER_HEIGHT_FACTOR * rect.height;
    let row = PointRect::new(rect.x + margin, rect.max_y() - height, rect.width - 2.0 * margin, height);

    if handles.left || handles.moving {
        painter.push_text(&first.to_string(), row, TextAlignment::Left, STRIP_TEXT);
    }
    if handles.right || handles.moving {
        painter.push_text(&(last - 1).to_string(), row, TextAlignment::Right, STRIP_TEXT);
    }
}

pub fn paint_handles(painter: &mut MediaPainter<'_>, rect: PointRect, handles: &HandlesShown) {
    if !handles.strip_selected {
        return;
    }

    let width = DRAWN_HANDLE_POINTS.min(0.25 * rect.width);

    if handles.takes_handles && rect.width >= NARROWEST_STRIP_POINTS {
        let left = PointRect::new(rect.x, rect.y, width, rect.height);
        let right = PointRect::new(rect.max_x() - width, rect.y, width, rect.height);

        for (selected, side, corners) in [(handles.left, left, LEFT_CORNERS), (handles.right, right, RIGHT_CORNERS)] {
            if selected {
                painter.push_round_box(RoundBox {
                    rect: side,
                    radius_points: HANDLE_RADIUS_POINTS,
                    corners,
                    fill_top: handles.outline,
                    fill_bottom: handles.outline,
                    outline: handles.outline,
                    emboss: None,
                });
            }
        }
    }

    paint_frame_numbers(painter, rect, handles, width);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(id: &str, frame_start: f32, frame_end: f32) -> SequencerStrip {
        SequencerStrip { id: id.to_owned(), frame_start, frame_end, takes_handles: true, ..SequencerStrip::default() }
    }

    fn placed(strip: &SequencerStrip) -> PlacedStrip<'_> {
        let rect = PointRect::new(strip.frame_start, 0.0, strip.frame_end - strip.frame_start, 20.0);

        PlacedStrip { strip, rect, locked: false }
    }

    fn pointed(strips: &[PlacedStrip<'_>], x: f32) -> Option<(String, Option<StripSide>, bool)> {
        pointed_strip(strips, RegionPoint { x, y: 10.0 })
            .map(|pointed| (pointed.strip, pointed.side, pointed.with_neighbour))
    }

    #[test]
    fn a_press_near_an_end_finds_that_handle_even_just_outside_the_strip() {
        let only = strip("1", 100.0, 300.0);
        let strips = [placed(&only)];

        assert_eq!(pointed(&strips, 96.0), Some(("1".to_owned(), Some(StripSide::Left), false)));
        assert_eq!(pointed(&strips, 200.0), Some(("1".to_owned(), None, false)));
        assert_eq!(pointed(&strips, 304.0), Some(("1".to_owned(), Some(StripSide::Right), false)));
        assert_eq!(pointed(&strips, 310.0), None);
    }

    #[test]
    fn a_press_between_two_touching_strips_takes_both_handles() {
        let (first, second) = (strip("1", 100.0, 300.0), strip("2", 300.0, 500.0));
        let strips = [placed(&first), placed(&second)];

        assert_eq!(pointed(&strips, 299.0), Some(("1".to_owned(), Some(StripSide::Right), true)));
        assert_eq!(pointed(&strips, 301.0), Some(("2".to_owned(), Some(StripSide::Left), true)));
        assert_eq!(pointed(&strips, 290.0), Some(("1".to_owned(), Some(StripSide::Right), false)));
    }

    #[test]
    fn a_locked_or_a_very_short_strip_offers_no_handle() {
        let (long, short) = (strip("1", 100.0, 300.0), strip("2", 400.0, 420.0));
        let strips = [PlacedStrip { locked: true, ..placed(&long) }, placed(&short)];

        assert_eq!(pointed(&strips, 101.0), Some(("1".to_owned(), None, false)));
        assert_eq!(pointed(&strips, 401.0), Some(("2".to_owned(), None, false)));
    }
}
