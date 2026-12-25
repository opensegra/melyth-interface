use melyth_interface::glyph_raster::glyph_outline::{OutlineVector, RasterGlyphOutline};
use melyth_interface::glyph_raster::smooth::outline_renderer::render_outline_coverage;

use crate::reference_data::reference_sizes;

const EVEN_ODD_FILL: u32 = 0x2;
const OVERLAP: u32 = 0x40;

fn rectangle_contours(rectangles: &[(i64, i64, i64, i64)], flags: u32) -> RasterGlyphOutline {
    let mut outline = RasterGlyphOutline { flags, ..Default::default() };

    for &(x_min, y_min, x_max, y_max) in rectangles {
        for (x, y) in [(x_min, y_min), (x_min, y_max), (x_max, y_max), (x_max, y_min)] {
            outline.points.push(OutlineVector { x, y });
            outline.tags.push(1);
        }

        outline.contour_ends.push((outline.points.len() - 1) as u16);
    }

    outline
}

#[test]
fn every_reference_glyph_renders_to_the_reference_coverage() {
    let mut mismatches: Vec<String> = Vec::new();
    let mut compared = 0;

    for size in reference_sizes() {
        for glyph in &size.glyphs {
            compared += 1;

            let label = format!("size {} U+{:04X}", size.size_pixels, glyph.character);
            let rendered = match render_outline_coverage(&glyph.hinted) {
                Ok(bitmap) => bitmap,
                Err(error) => {
                    mismatches.push(format!("{label}: error {error}"));
                    continue;
                }
            };
            let expected = &glyph.bitmap;
            let fields = [
                ("left", rendered.left, expected.left),
                ("top", rendered.top, expected.top),
                ("width", rendered.width as i64, expected.width as i64),
                ("rows", rendered.rows as i64, expected.rows as i64),
            ];
            if let Some((field, got, want)) = fields.iter().find(|(_, got, want)| got != want) {
                mismatches.push(format!("{label}: {field} {got} != {want}"));
                continue;
            }
            if let Some(index) = (0..rendered.coverage.len().max(expected.coverage.len()))
                .find(|&index| rendered.coverage.get(index) != expected.coverage.get(index))
            {
                mismatches.push(format!(
                    "{label}: coverage byte {index} is {:?}, the reference has {:?}",
                    rendered.coverage.get(index),
                    expected.coverage.get(index)
                ));
            }
        }
    }

    assert!(compared > 0, "the reference data has no glyphs");
    assert!(
        mismatches.is_empty(),
        "{} of {compared} glyphs differ; first ten:\n{}",
        mismatches.len(),
        mismatches.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn an_empty_outline_gives_an_empty_bitmap_at_the_origin() {
    let bitmap = render_outline_coverage(&RasterGlyphOutline::default()).expect("empty outlines render");

    assert_eq!((bitmap.left, bitmap.top, bitmap.width, bitmap.rows), (0, 0, 0, 0));
    assert!(bitmap.coverage.is_empty());
}

#[test]
fn the_even_odd_rule_empties_twice_wound_pixels_and_the_nonzero_rule_fills_them() {
    let nested_squares = [(0, 0, 256, 256), (64, 64, 192, 192)];
    let ring: [u8; 16] = [255, 255, 255, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 255, 255, 255];

    let even_odd = render_outline_coverage(&rectangle_contours(&nested_squares, EVEN_ODD_FILL)).expect("renders");
    let nonzero = render_outline_coverage(&rectangle_contours(&nested_squares, 0)).expect("renders");

    assert_eq!((even_odd.left, even_odd.top, even_odd.width, even_odd.rows), (0, 4, 4, 4));
    assert_eq!(even_odd.coverage, ring);
    assert_eq!(nonzero.coverage, [255_u8; 16]);
}

#[test]
fn the_overlap_flag_oversamples_so_overlapping_contours_count_once() {
    let overlapping_strips = [(0, 0, 32, 64), (16, 0, 48, 64)];

    let summed = render_outline_coverage(&rectangle_contours(&overlapping_strips, 0)).expect("renders");
    let oversampled = render_outline_coverage(&rectangle_contours(&overlapping_strips, OVERLAP)).expect("renders");

    assert_eq!((summed.left, summed.top, summed.width, summed.rows), (0, 1, 1, 1));
    assert_eq!(summed.coverage, [255_u8]);
    assert_eq!((oversampled.left, oversampled.top, oversampled.width, oversampled.rows), (0, 1, 1, 1));
    assert_eq!(oversampled.coverage, [192_u8]);
}

#[test]
fn a_half_pixel_edge_covers_half_a_pixel_after_the_shift_to_the_bitmap_origin() {
    let strip = rectangle_contours(&[(-64, -64, 32, 0)], 0);

    let bitmap = render_outline_coverage(&strip).expect("renders");

    assert_eq!((bitmap.left, bitmap.top, bitmap.width, bitmap.rows), (-1, 0, 2, 1));
    assert_eq!(bitmap.coverage, [255_u8, 128]);
}
