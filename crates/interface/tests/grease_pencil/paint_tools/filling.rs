use glam::Vec2;
use melyth_grease_pencil::painting::fill_delaunay::DelaunayBoundary;
use melyth_grease_pencil::painting::fill_delaunay::DelaunayFillSettings;
use melyth_grease_pencil::painting::fill_delaunay::delaunay_fill_outlines;
use melyth_grease_pencil::painting::fill_pixels::BoundaryStroke;
use melyth_grease_pencil::painting::fill_pixels::PixelFillSettings;
use melyth_grease_pencil::painting::fill_pixels::pixel_fill_outlines;

fn square_pixels(low: f32, high: f32) -> Vec<Vec2> {
    vec![Vec2::new(low, low), Vec2::new(high, low), Vec2::new(high, high), Vec2::new(low, high)]
}

fn square_boundary() -> BoundaryStroke {
    BoundaryStroke {
        pixels: square_pixels(30.0, 100.0),
        radii_pixels: vec![2.0; 4],
        visible: vec![true; 4],
        cyclic: true,
    }
}

fn pixel_settings(invert: bool) -> PixelFillSettings {
    PixelFillSettings { invert, dilate_pixels: 1, radius_scale: 1.0, pixel_scale: 1.0, fit_to_view: false }
}

#[test]
fn clicking_inside_a_closed_square_fills_it() {
    let outlines = pixel_fill_outlines(
        &[square_boundary()],
        &[],
        Vec2::new(65.0, 65.0),
        Vec2::new(200.0, 200.0),
        &pixel_settings(false),
    );

    assert_eq!(outlines.len(), 1);
    assert!(outlines[0].iter().all(|pixel| pixel.x >= 25.0 && pixel.x <= 105.0 && pixel.y >= 25.0 && pixel.y <= 105.0));
}

#[test]
fn clicking_outside_every_boundary_fills_nothing() {
    let outlines = pixel_fill_outlines(
        &[square_boundary()],
        &[],
        Vec2::new(115.0, 115.0),
        Vec2::new(200.0, 200.0),
        &pixel_settings(false),
    );

    assert!(outlines.is_empty());
}

#[test]
fn an_inverted_fill_outlines_the_area_outside_the_click() {
    let outlines = pixel_fill_outlines(
        &[square_boundary()],
        &[],
        Vec2::new(65.0, 65.0),
        Vec2::new(200.0, 200.0),
        &pixel_settings(true),
    );

    assert!(!outlines.is_empty());
}

#[test]
fn the_delaunay_solver_fills_a_closed_square() {
    let boundary = DelaunayBoundary { pixels: square_pixels(30.0, 100.0), cyclic: true };
    let settings = DelaunayFillSettings { invert: false, internal_gaps: false, gap_factor: 0.0 };

    let outlines = delaunay_fill_outlines(&[boundary], Vec2::new(65.0, 65.0), &settings).unwrap_or_default();

    assert!(!outlines.is_empty());
    assert!(
        outlines
            .iter()
            .flatten()
            .all(|pixel| pixel.x >= 29.0 && pixel.x <= 101.0 && pixel.y >= 29.0 && pixel.y <= 101.0)
    );
}
