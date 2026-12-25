pub const PLAYHEAD_TEXT_PADDING_POINTS: f32 = 4.0;
pub const PLAYHEAD_BOX_MIN_WIDTH_POINTS: f32 = 24.0;
pub const PLAYHEAD_BOX_MARGIN_POINTS: f32 = 2.0;
pub const PLAYHEAD_BOX_RADIUS_POINTS: f32 = 4.0;
pub const PLAYHEAD_STALK_POINTS: f32 = 3.0;
pub const PLAYHEAD_SHADOW_POINTS: f32 = 1.0;
pub const PLAYHEAD_TIP_HALF_WIDTH_POINTS: f32 = 6.0;
pub const PLAYHEAD_TIP_HEIGHT_POINTS: f32 = 6.0;
pub const PLAYHEAD_TIP_OVERLAP_POINTS: f32 = 2.0;
pub const PLAYHEAD_TEXT_DROP_FACTOR: f32 = 0.38;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayheadTipRow {
    pub half_width_points: f32,
    pub above_base_points: f32,
}

pub fn playhead_box_width_points(text_width_points: f32) -> f32 {
    (text_width_points + 2.0 * PLAYHEAD_TEXT_PADDING_POINTS).max(PLAYHEAD_BOX_MIN_WIDTH_POINTS)
}

pub fn playhead_box_height_points(strip_height_points: f32) -> f32 {
    (strip_height_points - 2.0 * PLAYHEAD_BOX_MARGIN_POINTS).max(0.0)
}

pub fn playhead_stalk_shadow_width_points() -> f32 {
    PLAYHEAD_STALK_POINTS + 2.0 * PLAYHEAD_SHADOW_POINTS
}

pub fn playhead_tip_rows() -> [PlayheadTipRow; PLAYHEAD_TIP_HEIGHT_POINTS as usize] {
    std::array::from_fn(|row| {
        let above_base_points = row as f32 + 0.5;

        PlayheadTipRow {
            half_width_points: PLAYHEAD_TIP_HALF_WIDTH_POINTS * (PLAYHEAD_TIP_HEIGHT_POINTS - above_base_points)
                / PLAYHEAD_TIP_HEIGHT_POINTS,
            above_base_points,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_playhead_takes_the_reference_s_own_box_margin_and_stalk() {
        assert_eq!(
            PLAYHEAD_BOX_MARGIN_POINTS, 2.0,
            "box_margin = 2.0f * UI_SCALE_FAC (blender/source/blender/editors/animation/time_scrub_ui.cc:113)"
        );
        assert_eq!(
            PLAYHEAD_SHADOW_POINTS, 1.0,
            "shadow_width = UI_SCALE_FAC (blender/source/blender/editors/animation/time_scrub_ui.cc:114)"
        );
        assert_eq!(
            PLAYHEAD_STALK_POINTS, 3.0,
            "2 * U.pixelsize + 1 of fill (blender/source/blender/editors/animation/time_scrub_ui.cc:152-160)"
        );
        assert_eq!(
            playhead_stalk_shadow_width_points(),
            5.0,
            "the fill plus a shadow each side (blender/source/blender/editors/animation/time_scrub_ui.cc:152-165)"
        );
    }

    #[test]
    fn the_playhead_box_is_the_label_plus_two_pads_and_never_under_the_reference_s_minimum() {
        assert_eq!(playhead_box_width_points(4.0), 24.0);
        assert_eq!(playhead_box_width_points(40.0), 48.0);
        assert_eq!(playhead_box_height_points(23.0), 19.0);
        assert_eq!(playhead_box_height_points(1.0), 0.0);
    }

    #[test]
    fn the_playhead_tip_narrows_over_the_reference_s_six_rows() {
        let rows = playhead_tip_rows();

        assert_eq!(rows.len(), PLAYHEAD_TIP_HEIGHT_POINTS as usize, "the tip is as many rows as it is points tall");
        assert_eq!(rows[0], PlayheadTipRow { half_width_points: 5.5, above_base_points: 0.5 });
        assert_eq!(rows[5], PlayheadTipRow { half_width_points: 0.5, above_base_points: 5.5 });
    }
}
