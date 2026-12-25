use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::layout::default_theme::default_theme;

const BAR_WIDTH_UNITS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintedProgressBar {
    pub track: PointRect,
    pub filled: PointRect,
    pub radius_points: f32,
    pub track_inner: Rgba,
    pub track_outline: Rgba,
    pub filled_inner: Rgba,
    pub text: Rgba,
}

pub fn progress_bar_width_points() -> f32 {
    BAR_WIDTH_UNITS * default_theme().widget_unit_points
}

pub fn painted_progress_bar(track: PointRect, fraction_done: f32) -> PaintedProgressBar {
    let colours = default_theme().progress;
    let radius_points = colours.roundness * default_theme().widget_unit_points;

    let filled_width = (track.width * fraction_done).max(radius_points);
    let filled_inner = Rgba { alpha: colours.inner.alpha, ..colours.item };

    PaintedProgressBar {
        track,
        filled: PointRect::new(track.x, track.y, filled_width, track.height),
        radius_points,
        track_inner: colours.inner,
        track_outline: colours.outline,
        filled_inner,
        text: colours.text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_takes_the_progress_block_s_own_colours_and_radius() {
        let painted = painted_progress_bar(PointRect::new(0.0, 0.0, 120.0, 20.0), 0.5);
        let theme = default_theme();

        assert_eq!(painted.radius_points, theme.progress.roundness * theme.widget_unit_points);
        assert_eq!(painted.track_inner, theme.progress.inner);
        assert_eq!(painted.track_outline, theme.progress.outline);
        assert_eq!(painted.filled_inner, Rgba { alpha: theme.progress.inner.alpha, ..theme.progress.item });
        assert_ne!(painted.filled_inner, painted.track_inner);
        assert_eq!(painted.filled.width, 60.0);
    }

    #[test]
    fn a_bar_with_nothing_done_still_shows_its_own_radius() {
        let painted = painted_progress_bar(PointRect::new(0.0, 0.0, 120.0, 20.0), 0.0);

        assert_eq!(painted.filled.width, painted.radius_points);
    }

    #[test]
    fn a_placed_bar_is_five_widget_units_wide() {
        assert_eq!(progress_bar_width_points(), 5.0 * default_theme().widget_unit_points);
    }
}
