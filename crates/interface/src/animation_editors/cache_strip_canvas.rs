use melyth_interface_draw::cache_strips::cache_strip_colours::cache_strip_tones;
use melyth_interface_draw::cache_strips::cache_strip_rows::{LaidOutCacheStrip, cache_strip_foot_y, laid_out_cache_strips};
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};

use crate::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_colours::TRANSPARENT;
use crate::animation_editors::editor_geometry::EditorGeometry;
use crate::animation_editors::editor_painter::EditorPainter;

pub fn canvas_foot_cache_strips(
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
    widget_unit_points: f32,
) -> Vec<LaidOutCacheStrip> {
    let canvas = geometry.canvas;
    if canvas.width <= 0.0 || canvas.height <= 0.0 {
        return Vec::new();
    }

    let foot_y = cache_strip_foot_y(canvas.max_y(), widget_unit_points);

    laid_out_cache_strips(&snapshot.cache_strips, snapshot.cache_display, foot_y, |frame| axes.x_of_frame(frame))
}

pub fn lay_out_cache_strips(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) {
    let laid_out = canvas_foot_cache_strips(geometry, snapshot, axes, painter.theme.widget_unit_points);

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

    use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
    use crate::animation_editors::animation_snapshot::{ChannelLine, ChannelLineKind, FrameRange};
    use crate::animation_editors::canvas_axes::ValueRange;

    use super::*;

    const WIDGET_UNIT_POINTS: f32 = 20.0;
    const REGION_WIDTH_POINTS: f32 = 1000.0;
    const REGION_HEIGHT_POINTS: f32 = 400.0;

    fn dope_sheet_geometry() -> EditorGeometry {
        EditorGeometry::of_region(
            AnimationEditorKind::DopeSheet,
            REGION_WIDTH_POINTS,
            REGION_HEIGHT_POINTS,
            true,
            false,
            false,
            HeaderSide::Top,
        )
    }

    fn axes_of(geometry: &EditorGeometry) -> CanvasAxes {
        CanvasAxes { frames: FrameRange { first: 0.0, last: 100.0 }, values: ValueRange::OPENING, plot: geometry.plot }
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

    fn soft_body_strip() -> CacheStrip {
        CacheStrip {
            kind: CacheStripKind::SoftBody,
            slot: 0,
            state: CacheStripState::Baked,
            frame_start: 1,
            frame_end: 4,
        }
    }

    fn snapshot_with(strips: Vec<CacheStrip>, cache_display: CacheDisplaySettings) -> AnimationEditorsSnapshot {
        let mut snapshot =
            AnimationEditorsSnapshot { cache_strips: strips, cache_display, ..AnimationEditorsSnapshot::default() };

        snapshot.channels = (0..3)
            .map(|index| ChannelLine::new(&format!("channel {index}"), "Location", ChannelLineKind::Curve))
            .collect();

        snapshot
    }

    fn strips_of(snapshot: &AnimationEditorsSnapshot) -> Vec<LaidOutCacheStrip> {
        let geometry = dope_sheet_geometry();

        canvas_foot_cache_strips(&geometry, snapshot, &axes_of(&geometry), WIDGET_UNIT_POINTS)
    }

    #[test]
    fn the_strips_land_below_the_channel_rows() {
        let snapshot = snapshot_with(vec![cloth_strip(), soft_body_strip()], CacheDisplaySettings::default());
        let geometry = dope_sheet_geometry();
        let laid_out = strips_of(&snapshot);
        let last_row_bottom = geometry.row_top(snapshot.channels.len() - 1, 0.0) + geometry.row_height_points;

        assert_eq!(laid_out.len(), 2);

        for shown in &laid_out {
            assert!(
                shown.rect.y > last_row_bottom,
                "action_draw.cc:699 translates a strip up from the foot of the region by V2D_SCROLL_HANDLE_HEIGHT, \
                 below every channel row: strip top {} against the last row's foot {last_row_bottom}",
                shown.rect.y
            );
            assert!(shown.rect.max_y() <= geometry.canvas.max_y(), "a strip stays inside the canvas");
        }
    }

    #[test]
    fn a_span_at_known_frames_lands_at_the_foot_of_the_canvas() {
        let snapshot = snapshot_with(vec![cloth_strip()], CacheDisplaySettings::default());
        let geometry = dope_sheet_geometry();
        let laid_out = strips_of(&snapshot);
        let points_per_frame = geometry.plot.width / 100.0;

        assert_eq!(laid_out.len(), 1);
        assert_eq!(laid_out[0].rect.x, geometry.plot.x + 10.0 * points_per_frame);
        assert_eq!(laid_out[0].rect.width, 10.0 * points_per_frame);
        assert_eq!(laid_out[0].rect.height, CACHE_STRIP_HEIGHT_POINTS);
        assert_eq!(
            laid_out[0].rect.y,
            REGION_HEIGHT_POINTS - 0.6 * WIDGET_UNIT_POINTS - CACHE_STRIP_HEIGHT_POINTS,
            "the band is 4.0 * UI_SCALE_FAC * U.pixelsize tall (action_draw.cc:856) and sits 0.6 widget units \
             above the foot (UI_view2d.hh:92)"
        );
    }

    #[test]
    fn the_cache_menu_takes_a_kind_away_from_the_dope_sheet_too() {
        let without_cloth = CacheDisplaySettings { cloth: false, ..CacheDisplaySettings::default() };
        let hidden = CacheDisplaySettings { shows_cache: false, ..CacheDisplaySettings::default() };
        let strips = vec![cloth_strip(), soft_body_strip()];
        let shown = strips_of(&snapshot_with(strips.clone(), without_cloth));

        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].strip.kind, CacheStripKind::SoftBody);
        assert!(strips_of(&snapshot_with(strips, hidden)).is_empty());
    }

    #[test]
    fn a_dope_sheet_with_no_cached_frames_lays_out_nothing() {
        let snapshot = snapshot_with(Vec::new(), CacheDisplaySettings::default());

        assert!(strips_of(&snapshot).is_empty());
    }
}
