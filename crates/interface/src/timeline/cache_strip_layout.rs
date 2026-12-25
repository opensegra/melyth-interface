use melyth_interface_draw::cache_strips::cache_strip_colours::cache_strip_tones;
use melyth_interface_draw::cache_strips::cache_strip_rows::{LaidOutCacheStrip, cache_strip_foot_y, laid_out_cache_strips};
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};

use crate::timeline::frame_view::FrameView;
use crate::timeline::timeline_colours::TRANSPARENT;
use crate::timeline::timeline_geometry::TimelineGeometry;
use crate::timeline::timeline_painter::TimelinePainter;
use crate::timeline::timeline_snapshot::TimelineSnapshot;

pub fn frame_area_cache_strips(
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
    widget_unit_points: f32,
) -> Vec<LaidOutCacheStrip> {
    let area = geometry.frame_area;
    if area.width <= 0.0 || area.height <= 0.0 {
        return Vec::new();
    }

    let foot_y = cache_strip_foot_y(area.max_y(), widget_unit_points);

    laid_out_cache_strips(&snapshot.cache_strips, snapshot.cache_display, foot_y, |frame| {
        area.x + view.x_of_frame(frame)
    })
}

pub fn paint_cache_strips(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let laid_out = frame_area_cache_strips(geometry, snapshot, view, painter.theme.widget_unit_points);

    for shown in laid_out {
        let (fill_top, fill_bottom) = cache_strip_tones(shown.strip.kind, shown.strip.state);

        painter.push_round_box(RoundBox {
            rect: shown.rect,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top,
            fill_bottom,
            outline: TRANSPARENT,
            emboss: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::layout::header_side::HeaderSide;
    use melyth_interface_draw::cache_strips::cache_strip::{CacheDisplaySettings, CacheStrip, CacheStripKind, CacheStripState};
    use melyth_interface_draw::cache_strips::cache_strip_rows::CACHE_STRIP_HEIGHT_POINTS;

    use crate::animation_editors::animation_snapshot::FrameRange;

    use super::*;

    const WIDGET_UNIT_POINTS: f32 = 20.0;
    const REGION_WIDTH_POINTS: f32 = 1000.0;
    const REGION_HEIGHT_POINTS: f32 = 200.0;

    fn ten_points_per_frame() -> FrameView {
        FrameView { range: FrameRange { first: 0.0, last: 100.0 }, width_points: REGION_WIDTH_POINTS }
    }

    fn cloth_strip() -> CacheStrip {
        CacheStrip {
            kind: CacheStripKind::Cloth,
            slot: 0,
            state: CacheStripState::Cached,
            frame_start: 10,
            frame_end: 19,
        }
    }

    #[test]
    fn a_strip_sits_at_the_foot_of_the_frame_area() {
        let geometry = TimelineGeometry::of_region(REGION_WIDTH_POINTS, REGION_HEIGHT_POINTS, HeaderSide::Top);
        let snapshot = TimelineSnapshot {
            cache_strips: vec![cloth_strip()],
            cache_display: CacheDisplaySettings::default(),
            ..TimelineSnapshot::default()
        };
        let laid_out = frame_area_cache_strips(&geometry, &snapshot, &ten_points_per_frame(), WIDGET_UNIT_POINTS);

        assert_eq!(laid_out.len(), 1);
        assert_eq!(laid_out[0].rect.x, 100.0);
        assert_eq!(laid_out[0].rect.width, 100.0);
        assert_eq!(laid_out[0].rect.height, CACHE_STRIP_HEIGHT_POINTS);
        assert_eq!(
            laid_out[0].rect.y, 184.0,
            "action_draw.cc:699 and :856 put a four-point band 0.6 widget units above the foot of a 200 point area"
        );
    }

    #[test]
    fn an_empty_frame_area_lays_out_nothing() {
        let geometry = TimelineGeometry::of_region(0.0, 0.0, HeaderSide::Top);
        let snapshot = TimelineSnapshot { cache_strips: vec![cloth_strip()], ..TimelineSnapshot::default() };

        assert!(frame_area_cache_strips(&geometry, &snapshot, &ten_points_per_frame(), WIDGET_UNIT_POINTS).is_empty());
    }
}
