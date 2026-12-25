use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const SCROLL_WIDTH_UNITS: f32 = 0.45;
const SCROLL_BORDER_LINES: f32 = 2.0;
const PAGE_FRACTION: f32 = 0.8;

pub fn scroll_bar_width_points() -> f32 {
    let roots = reference_scale_roots();

    SCROLL_WIDTH_UNITS * roots.widget_unit_points() + SCROLL_BORDER_LINES * f32::from(roots.pixel_size_lines)
}

pub fn scroll_thumb_rect(track: PointRect, shown_fraction: f32, scrolled_fraction: f32) -> PointRect {
    let thumb_height = (track.height * shown_fraction).max(track.width * 2.0).min(track.height);
    let thumb_y = track.y + (track.height - thumb_height) * scrolled_fraction.clamp(0.0, 1.0);

    PointRect::new(track.x, thumb_y, track.width, thumb_height)
}

#[derive(Clone)]
struct DrawnScroller {
    track: PointRect,
    thumb: PointRect,
    content_height: f32,
    shown_height: f32,
}

#[derive(Clone, Default)]
pub struct ScrollerBar {
    drawn: Option<DrawnScroller>,
    grabbed_at: Option<f32>,
    paged_points: Option<f32>,
}

impl ScrollerBar {
    pub fn note_drawn(&mut self, track: PointRect, content_height: f32, shown_height: f32, scrolled_fraction: f32) {
        let thumb = scroll_thumb_rect(track, shown_height / content_height, scrolled_fraction);

        self.drawn = Some(DrawnScroller { track, thumb, content_height, shown_height });
    }

    pub fn forget_drawn(&mut self) {
        self.drawn = None;
        self.grabbed_at = None;
        self.paged_points = None;
    }

    pub fn takes_press(&mut self, point: RegionPoint) -> bool {
        let Some(drawn) = self.drawn.as_ref() else { return false };

        if !drawn.track.contains(point) {
            return false;
        }

        let page = PAGE_FRACTION * drawn.shown_height;

        match point.y {
            above if above < drawn.thumb.y => self.paged_points = Some(-page),
            below if below >= drawn.thumb.max_y() => self.paged_points = Some(page),
            _ => self.grabbed_at = Some(point.y),
        }

        true
    }

    pub fn is_held(&self) -> bool {
        self.grabbed_at.is_some() || self.paged_points.is_some()
    }

    pub fn dragged_points(&mut self, point: RegionPoint) -> Option<f32> {
        let drawn = self.drawn.as_ref()?;
        let grabbed = self.grabbed_at?;
        let moved = point.y - grabbed;

        if moved == 0.0 || drawn.track.height <= 0.0 {
            return None;
        }

        self.grabbed_at = Some(point.y);

        Some(moved * drawn.content_height / drawn.track.height)
    }

    pub fn released_points(&mut self) -> Option<f32> {
        self.grabbed_at = None;

        self.paged_points.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar() -> ScrollerBar {
        let mut bar = ScrollerBar::default();

        bar.note_drawn(PointRect::new(190.0, 0.0, 10.0, 100.0), 400.0, 100.0, 0.0);

        bar
    }

    #[test]
    fn the_scroll_bar_is_the_reference_s_view_two_d_scroller_width() {
        assert_eq!(scroll_bar_width_points(), 11.0);
    }

    #[test]
    fn a_press_beside_the_track_is_left_to_the_region() {
        assert!(!bar().takes_press(RegionPoint { x: 100.0, y: 50.0 }));
    }

    #[test]
    fn dragging_the_thumb_scrolls_by_the_content_over_track_ratio() {
        let mut bar = bar();

        assert!(bar.takes_press(RegionPoint { x: 195.0, y: 10.0 }));
        assert_eq!(bar.dragged_points(RegionPoint { x: 195.0, y: 20.0 }), Some(40.0));
        assert_eq!(bar.released_points(), None);
    }

    #[test]
    fn pressing_the_track_below_the_thumb_pages_forward_on_release() {
        let mut bar = bar();

        assert!(bar.takes_press(RegionPoint { x: 195.0, y: 90.0 }));
        assert_eq!(bar.dragged_points(RegionPoint { x: 195.0, y: 95.0 }), None);
        assert_eq!(bar.released_points(), Some(80.0));
    }

    #[test]
    fn pressing_the_track_above_the_thumb_pages_back_on_release() {
        let mut bar = ScrollerBar::default();

        bar.note_drawn(PointRect::new(190.0, 0.0, 10.0, 100.0), 400.0, 100.0, 1.0);

        assert!(bar.takes_press(RegionPoint { x: 195.0, y: 10.0 }));
        assert_eq!(bar.released_points(), Some(-80.0));
    }
}
