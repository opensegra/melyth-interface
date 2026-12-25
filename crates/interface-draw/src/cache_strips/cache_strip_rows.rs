use crate::point_rect::PointRect;

use crate::cache_strips::cache_strip::{CacheDisplaySettings, CacheStrip, CacheStripKind};

pub const CACHE_STRIP_HEIGHT_POINTS: f32 = 4.0;
pub const CACHE_STRIP_BOTTOM_UNITS: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaidOutCacheStrip {
    pub strip: CacheStrip,
    pub rect: PointRect,
}

pub fn cache_strip_foot_y(area_bottom_y: f32, widget_unit_points: f32) -> f32 {
    area_bottom_y - CACHE_STRIP_BOTTOM_UNITS * widget_unit_points
}

fn shown_strips(strips: &[CacheStrip], display: CacheDisplaySettings) -> Vec<CacheStrip> {
    if !display.shows_cache {
        return Vec::new();
    }

    let mut shown: Vec<CacheStrip> = strips.iter().copied().filter(|strip| display.shows_kind(strip.kind)).collect();

    shown.sort_by_key(|strip| (strip.kind.stacked_at(), strip.slot, strip.frame_start));

    shown
}

fn strip_rows(shown: &[CacheStrip]) -> Vec<(CacheStripKind, u32)> {
    let mut rows: Vec<(CacheStripKind, u32)> = Vec::new();

    for strip in shown {
        let row = (strip.kind, strip.slot);

        if !rows.contains(&row) {
            rows.push(row);
        }
    }

    rows
}

pub fn laid_out_cache_strips(
    strips: &[CacheStrip],
    display: CacheDisplaySettings,
    foot_y: f32,
    x_of_frame: impl Fn(f32) -> f32,
) -> Vec<LaidOutCacheStrip> {
    let shown = shown_strips(strips, display);
    if shown.is_empty() {
        return Vec::new();
    }

    let rows = strip_rows(&shown);
    let mut laid_out: Vec<LaidOutCacheStrip> = Vec::new();

    for strip in shown {
        let Some(row) = rows.iter().position(|held| *held == (strip.kind, strip.slot)) else {
            continue;
        };

        let left = x_of_frame(strip.frame_start as f32);
        let right = x_of_frame(strip.frame_end as f32 + 1.0);
        let top = foot_y - (row as f32 + 1.0) * CACHE_STRIP_HEIGHT_POINTS;
        let rect = PointRect::new(left, top, (right - left).max(0.0), CACHE_STRIP_HEIGHT_POINTS);

        laid_out.push(LaidOutCacheStrip { strip, rect });
    }

    laid_out
}

#[cfg(test)]
mod tests {
    use crate::cache_strips::cache_strip::CacheStripState;

    use super::*;

    const WIDGET_UNIT_POINTS: f32 = 20.0;
    const REGION_HEIGHT_POINTS: f32 = 200.0;
    const POINTS_PER_FRAME: f32 = 10.0;

    fn ten_points_per_frame(frame: f32) -> f32 {
        frame * POINTS_PER_FRAME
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

    fn strips_of(strips: &[CacheStrip], display: CacheDisplaySettings) -> Vec<LaidOutCacheStrip> {
        let foot_y = cache_strip_foot_y(REGION_HEIGHT_POINTS, WIDGET_UNIT_POINTS);

        laid_out_cache_strips(strips, display, foot_y, ten_points_per_frame)
    }

    #[test]
    fn the_foot_sits_one_scroll_handle_above_the_area_bottom() {
        assert_eq!(
            cache_strip_foot_y(REGION_HEIGHT_POINTS, WIDGET_UNIT_POINTS),
            188.0,
            "V2D_SCROLL_HANDLE_HEIGHT is 0.6 of the widget unit (UI_view2d.hh:92), and action_draw.cc:699 \
             translates the strips up by it"
        );
    }

    #[test]
    fn a_span_at_known_frames_lands_at_known_points() {
        let laid_out = strips_of(&[cloth_strip()], CacheDisplaySettings::default());

        assert_eq!(laid_out.len(), 1);
        assert_eq!(laid_out[0].rect.x, 100.0);
        assert_eq!(
            laid_out[0].rect.width, 100.0,
            "action_draw.cc:689 draws a segment to segment_end + 1.0, so ten cached frames are ten frames wide"
        );
        assert_eq!(laid_out[0].rect.height, CACHE_STRIP_HEIGHT_POINTS);
        assert_eq!(laid_out[0].rect.y, 184.0);
    }

    #[test]
    fn the_reference_order_stacks_the_soft_body_below_the_cloth() {
        let laid_out = strips_of(&[cloth_strip(), soft_body_strip()], CacheDisplaySettings::default());
        let soft_body = laid_out.iter().find(|shown| shown.strip.kind == CacheStripKind::SoftBody);
        let cloth = laid_out.iter().find(|shown| shown.strip.kind == CacheStripKind::Cloth);

        assert_eq!(soft_body.map(|shown| shown.rect.y), Some(184.0));
        assert_eq!(cloth.map(|shown| shown.rect.y), Some(180.0));
    }

    #[test]
    fn each_slot_of_one_kind_takes_a_row_of_its_own() {
        let second = CacheStrip { slot: 1, ..cloth_strip() };
        let laid_out = strips_of(&[second, cloth_strip()], CacheDisplaySettings::default());
        let rows: Vec<f32> = laid_out.iter().map(|shown| shown.rect.y).collect();

        assert_eq!(rows, [184.0, 180.0]);
        assert_eq!(laid_out[0].strip.slot, 0);
    }

    #[test]
    fn a_toggle_turned_off_takes_its_own_strips_away_and_leaves_the_rest() {
        let without_cloth = CacheDisplaySettings { cloth: false, ..CacheDisplaySettings::default() };
        let laid_out = strips_of(&[cloth_strip(), soft_body_strip()], without_cloth);

        assert_eq!(laid_out.len(), 1);
        assert_eq!(laid_out[0].strip.kind, CacheStripKind::SoftBody);
        assert_eq!(laid_out[0].rect.y, 184.0, "the soft body moves to the lowest row");
    }

    #[test]
    fn show_cache_turned_off_takes_every_strip_away() {
        let hidden = CacheDisplaySettings { shows_cache: false, ..CacheDisplaySettings::default() };

        assert!(strips_of(&[cloth_strip(), soft_body_strip()], hidden).is_empty());
    }
}
