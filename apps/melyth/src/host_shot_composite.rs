use melyth_interface_draw::point_rect::PointRect;

pub struct ViewportPixels {
    pub content: PointRect,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub rgba: Vec<u8>,
}

fn blended(over: u8, under: u8, alpha: u8) -> u8 {
    let kept = u32::from(under) * u32::from(255 - alpha) / 255;

    (u32::from(over) + kept).min(255) as u8
}

pub fn composed_shot(
    interface: &[u8],
    (width_pixels, height_pixels): (u32, u32),
    pixels_per_point: f32,
    viewports: &[ViewportPixels],
) -> Vec<u8> {
    let mut canvas = interface.to_vec();

    for viewport in viewports {
        let left = (viewport.content.x * pixels_per_point).round() as i64;
        let top = (viewport.content.y * pixels_per_point).round() as i64;

        for row in 0..viewport.height_pixels {
            let y = top + i64::from(row);

            if y < 0 || y >= i64::from(height_pixels) {
                continue;
            }

            for column in 0..viewport.width_pixels {
                let x = left + i64::from(column);

                if x < 0 || x >= i64::from(width_pixels) {
                    continue;
                }

                let into = ((y * i64::from(width_pixels) + x) * 4) as usize;
                let from = ((row * viewport.width_pixels + column) * 4) as usize;

                if into + 3 >= canvas.len() || from + 3 >= viewport.rgba.len() {
                    continue;
                }

                let alpha = canvas[into + 3];

                for channel in 0..3 {
                    canvas[into + channel] = blended(canvas[into + channel], viewport.rgba[from + channel], alpha);
                }

                canvas[into + 3] = 255;
            }
        }
    }

    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transparent_interface_shows_the_view_under_it() {
        let interface = vec![0_u8; 4 * 4];
        let viewport = ViewportPixels {
            content: PointRect::new(0.0, 0.0, 2.0, 2.0),
            width_pixels: 2,
            height_pixels: 2,
            rgba: vec![30, 60, 90, 255, 30, 60, 90, 255, 30, 60, 90, 255, 30, 60, 90, 255],
        };
        let composed = composed_shot(&interface, (2, 2), 1.0, &[viewport]);

        assert_eq!(&composed[0..4], &[30, 60, 90, 255]);
    }

    #[test]
    fn an_opaque_interface_pixel_stays_as_it_is() {
        let interface = vec![10, 20, 30, 255];
        let viewport = ViewportPixels {
            content: PointRect::new(0.0, 0.0, 1.0, 1.0),
            width_pixels: 1,
            height_pixels: 1,
            rgba: vec![200, 200, 200, 255],
        };
        let composed = composed_shot(&interface, (1, 1), 1.0, &[viewport]);

        assert_eq!(composed, vec![10, 20, 30, 255]);
    }
}
