use glam::Vec2;
use melyth_action_values::tracking::tracker::StabilizationFilter;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_engine_session::clip_lens_view::{ClipLensView, ClipStableFrame};

const CLEAR: [f32; 4] = [0.0; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StableSampling {
    pub frame: ClipStableFrame,
    pub filter: StabilizationFilter,
}

impl StableSampling {
    pub fn of(clip: &MovieClip, lens: &ClipLensView) -> Option<StableSampling> {
        lens.stable_frame.map(|frame| StableSampling { frame, filter: clip.tracking.stabilization.filter_type })
    }

    pub fn code_bits(&self) -> [u64; 7] {
        let places = self.frame.to_stable.to_cols_array();
        let filter = match self.filter {
            StabilizationFilter::Nearest => 0,
            StabilizationFilter::Bilinear => 1,
            StabilizationFilter::Bicubic => 2,
        };

        [
            u64::from(places[0].to_bits()),
            u64::from(places[1].to_bits()),
            u64::from(places[2].to_bits()),
            u64::from(places[3].to_bits()),
            u64::from(places[4].to_bits()),
            u64::from(places[5].to_bits()),
            filter,
        ]
    }
}

#[derive(Clone, Copy)]
pub struct FramePixels<'read> {
    pub rgba: &'read [f32],
    pub width: usize,
    pub height: usize,
}

impl FramePixels<'_> {
    fn pixel(&self, column: i64, row: i64) -> [f32; 4] {
        if column < 0 || row < 0 || column >= self.width as i64 || row >= self.height as i64 {
            return CLEAR;
        }

        let start = (row as usize * self.width + column as usize) * 4;

        self.rgba.get(start..start + 4).and_then(|pixel| pixel.try_into().ok()).unwrap_or(CLEAR)
    }

    fn weighed<const SIDE: usize>(&self, corner: (i64, i64), across: [f32; SIDE], up: [f32; SIDE]) -> [f32; 4] {
        let mut colour = [0.0; 3];
        let mut alpha = 0.0;

        for (row, row_weight) in up.into_iter().enumerate() {
            for (column, column_weight) in across.into_iter().enumerate() {
                let sampled = self.pixel(corner.0 + column as i64, corner.1 + row as i64);
                let weight = row_weight * column_weight * sampled[3];

                for channel in 0..3 {
                    colour[channel] += weight * sampled[channel];
                }

                alpha += weight;
            }
        }

        if alpha <= 0.0 {
            return CLEAR;
        }

        [colour[0] / alpha, colour[1] / alpha, colour[2] / alpha, alpha]
    }

    fn sampled_at(&self, place: Vec2, filter: StabilizationFilter) -> [f32; 4] {
        let size = Vec2::new(self.width as f32, self.height as f32);

        if place.cmplt(-size.recip() * 2.0).any() || place.cmpgt(Vec2::ONE + size.recip() * 2.0).any() {
            return CLEAR;
        }
        if filter == StabilizationFilter::Nearest {
            let pixel_point = (place * size).floor();

            return self.pixel(pixel_point.x as i64, pixel_point.y as i64);
        }

        let pixel_point = place * size - 0.5;
        let lowest = pixel_point.floor();
        let share = pixel_point - lowest;
        let corner = (lowest.x as i64, lowest.y as i64);

        if filter == StabilizationFilter::Bilinear {
            return self.weighed(corner, [1.0 - share.x, share.x], [1.0 - share.y, share.y]);
        }

        self.weighed((corner.0 - 1, corner.1 - 1), spline_weights(share.x), spline_weights(share.y))
    }
}

fn spline_weights(share: f32) -> [f32; 4] {
    let rest = 1.0 - share;
    let squared = share * share;
    let cubed = squared * share;

    [
        rest * rest * rest / 6.0,
        (3.0 * cubed - 6.0 * squared + 4.0) / 6.0,
        (-3.0 * cubed + 3.0 * squared + 3.0 * share + 1.0) / 6.0,
        cubed / 6.0,
    ]
}

pub fn stabilized_pixels(source: FramePixels<'_>, sampling: StableSampling) -> Vec<f32> {
    let to_stored = sampling.frame.to_stable.inverse();

    if !to_stored.is_finite() {
        return source.rgba.to_vec();
    }

    let size = Vec2::new(source.width as f32, source.height as f32);

    (0..source.height)
        .flat_map(|row| (0..source.width).map(move |column| (column, row)))
        .flat_map(|(column, row)| {
            let shown = Vec2::new(column as f32 + 0.5, row as f32 + 0.5) / size;

            source.sampled_at(to_stored.transform_point2(shown), sampling.filter)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use glam::Affine2;

    use super::*;

    const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

    fn moved_by_one_pixel(filter: StabilizationFilter) -> Vec<f32> {
        let rgba = [RED, BLUE].concat();
        let frame = ClipStableFrame { to_stable: Affine2::from_translation(Vec2::new(0.5, 0.0)) };

        stabilized_pixels(FramePixels { rgba: &rgba, width: 2, height: 1 }, StableSampling { frame, filter })
    }

    #[test]
    fn a_moved_frame_leaves_a_clear_edge_behind() {
        for filter in [StabilizationFilter::Nearest, StabilizationFilter::Bilinear] {
            let moved = moved_by_one_pixel(filter);

            assert!(moved[3].abs() < 1e-5, "the first column has no picture: {moved:?}");
            assert!((moved[4] - 1.0).abs() < 1e-5 && (moved[7] - 1.0).abs() < 1e-5, "{moved:?}");
        }
    }

    #[test]
    fn spline_weights_add_up_to_one() {
        for share in [0.0, 0.25, 0.5, 0.9] {
            assert!((spline_weights(share).iter().sum::<f32>() - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn another_filter_is_another_picture() {
        let frame = ClipStableFrame { to_stable: Affine2::IDENTITY };
        let coded = |filter| StableSampling { frame, filter }.code_bits();

        assert_ne!(coded(StabilizationFilter::Nearest), coded(StabilizationFilter::Bicubic));
    }
}
