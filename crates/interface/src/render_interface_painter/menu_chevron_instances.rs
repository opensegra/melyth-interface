use melyth_interface_draw::draw_list::MenuChevron;

use crate::render_interface_painter::colour_space::TargetColourSpace;
use crate::render_interface_painter::paint_instance::{PaintInstance, PaintShape};
use crate::render_interface_painter::pixel_clip::PixelClip;

const CENTRE_FACTOR: f32 = 0.52;
const WIDE_CENTRE_FACTOR: f32 = 0.32;
const WIDE_OVER_HEIGHT: f32 = 1.1;
const SIZE_FACTOR: f32 = 0.4;
const SHAPE_SCALE: f32 = 0.8;
const SHAPE_SHIFT_X: f32 = -0.05;
const DIAMOND_REACH: f32 = 0.6;
const BAR_SIZE: [f32; 2] = [0.74, 0.17];
const BAR_RADIUS: f32 = 0.01;
const BAR_SHIFT: [f32; 2] = [0.05, 0.63];
const CORNER_UVS: [[f32; 2]; 4] = [[0.0, 0.85], [0.85, 0.85], [0.0, 0.0], [0.0, 0.85]];
const TRIANGLES: [[usize; 3]; 2] = [[0, 1, 2], [2, 1, 3]];

pub struct ChevronTriangle {
    pub instance: PaintInstance,
    pub bounds: PixelClip,
}

fn diamond_corners_up() -> [[f32; 2]; 4] {
    [[0.0, DIAMOND_REACH], [DIAMOND_REACH, 0.0], [-DIAMOND_REACH, 0.0], [0.0, -DIAMOND_REACH]]
}

pub fn chevron_triangles(
    chevron: &MenuChevron,
    pixels_per_point: f32,
    colour_space: TargetColourSpace,
) -> Vec<ChevronTriangle> {
    let button = PixelClip::from_points(chevron.button, pixels_per_point);
    let (width, height) = (button.max_x - button.min_x, button.max_y - button.min_y);
    if height <= 0.0 || chevron.colour.alpha <= 0.0 {
        return Vec::new();
    }

    let centre_x = if width > height * WIDE_OVER_HEIGHT {
        button.max_x - WIDE_CENTRE_FACTOR * height
    } else {
        button.min_x + CENTRE_FACTOR * height
    };
    let centre_y = button.max_y - CENTRE_FACTOR * height;
    let size = SIZE_FACTOR * height * SHAPE_SCALE;
    let corners: Vec<[f32; 2]> = diamond_corners_up()
        .iter()
        .map(|[up_x, up_y]| {
            let turned_x = up_y + SHAPE_SHIFT_X;
            let turned_up_y = -up_x;

            [centre_x + size * turned_x, centre_y - size * turned_up_y]
        })
        .collect();
    let uvs: Vec<[f32; 2]> =
        CORNER_UVS.iter().map(|[u, v]| [size * (u - BAR_SHIFT[0]), size * (v - BAR_SHIFT[1])]).collect();
    let colour = colour_space.shader_colour(chevron.colour);
    let bar = [size * BAR_SIZE[0], size * BAR_SIZE[1], size * BAR_RADIUS, 0.0];

    TRIANGLES
        .iter()
        .map(|[first, second, third]| {
            let points = [corners[*first], corners[*second], corners[*third]];
            let bounds = PixelClip {
                min_x: points.iter().map(|point| point[0]).fold(f32::MAX, f32::min),
                min_y: points.iter().map(|point| point[1]).fold(f32::MAX, f32::min),
                max_x: points.iter().map(|point| point[0]).fold(f32::MIN, f32::max),
                max_y: points.iter().map(|point| point[1]).fold(f32::MIN, f32::max),
            };
            let instance = PaintInstance {
                shape_pixels: [points[0][0], points[0][1], points[1][0], points[1][1]],
                corner_radii_pixels: [points[2][0], points[2][1], 0.0, 0.0],
                fill_top: colour,
                fill_bottom: colour,
                outline: bar,
                emboss: [uvs[*third][0], uvs[*third][1], 0.0, 0.0],
                atlas_uv: [uvs[*first][0], uvs[*first][1], uvs[*second][0], uvs[*second][1]],
                shape_parameters: [PaintShape::MenuChevron.shader_code(), 0.0, 0.0, 0.0],
                ..PaintInstance::default()
            };

            ChevronTriangle { instance, bounds }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface_draw::point_rect::PointRect;
    use melyth_foundation::interface_draw_list::rgba::Rgba;

    #[test]
    fn a_wide_button_s_chevron_sits_a_third_of_its_height_from_the_right_edge() {
        let chevron =
            MenuChevron { button: PointRect::new(0.0, 0.0, 120.0, 20.0), colour: Rgba::new(1.0, 1.0, 1.0, 1.0) };
        let triangles = chevron_triangles(&chevron, 2.0, TargetColourSpace::WrittenAsGiven);
        let size = 0.4 * 40.0 * 0.8;
        let first = triangles[0].instance.shape_pixels;

        assert_eq!(triangles.len(), 2);
        assert!(
            (first[0] - (240.0 - 0.32 * 40.0 + size * 0.55)).abs() < 1e-4,
            "the diamond's first corner turns to the right of the centre, shifted by -0.05 of its size \
             (gpu_shader_2D_widget_base.bsl.hh:169-178, interface_widgets.cc:919-948), within 1e-4 px: {first:?}"
        );
        assert!((first[1] - (40.0 - 0.52 * 40.0)).abs() < 1e-4, "{first:?}");
    }

    #[test]
    fn the_second_triangle_mirrors_the_first_across_their_shared_edge() {
        let chevron =
            MenuChevron { button: PointRect::new(0.0, 0.0, 20.0, 20.0), colour: Rgba::new(1.0, 1.0, 1.0, 1.0) };
        let triangles = chevron_triangles(&chevron, 1.0, TargetColourSpace::WrittenAsGiven);
        let (one, other) = (&triangles[0].instance, &triangles[1].instance);

        assert_eq!(one.shape_pixels[2..4], other.shape_pixels[2..4]);
        assert_eq!(one.corner_radii_pixels[0..2], other.shape_pixels[0..2]);
        assert_eq!(one.atlas_uv[0..2], other.emboss[0..2], "corners 0 and 3 share their uv in the reference");
    }
}
