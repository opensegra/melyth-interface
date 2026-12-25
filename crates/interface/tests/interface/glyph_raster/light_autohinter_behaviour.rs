use crate::reference_data::{INTERFACE_FONT_BYTES, ReferenceGlyph, reference_sizes};
use melyth_interface::glyph_raster::autohint::light_autohinter::{HintedGlyph, LightAutohinter};
use melyth_interface::glyph_raster::font::true_type_face::TrueTypeFace;
use melyth_interface::glyph_raster::glyph_outline::RasterGlyphOutline;

fn first_differing_point(hinted: &RasterGlyphOutline, reference: &RasterGlyphOutline) -> Option<usize> {
    let shared = hinted.points.len().min(reference.points.len());
    (0..shared)
        .find(|&index| {
            hinted.points[index] != reference.points[index] || hinted.tags[index] & 3 != reference.tags[index] & 3
        })
        .or((hinted.points.len() != reference.points.len()).then_some(shared))
}

fn glyph_mismatches(size_pixels: i64, reference: &ReferenceGlyph, hinted: &HintedGlyph) -> Vec<String> {
    let label = format!("size {size_pixels}, character U+{:04X}", reference.character);
    let mut mismatches = Vec::new();

    if let Some(index) = first_differing_point(&hinted.outline, &reference.hinted) {
        let hinted_point =
            hinted.outline.points.get(index).map(|point| (point.x, point.y, hinted.outline.tags[index] & 3));
        let reference_point =
            reference.hinted.points.get(index).map(|point| (point.x, point.y, reference.hinted.tags[index] & 3));

        mismatches.push(format!("{label}: outline point {index} is {hinted_point:?}, reference {reference_point:?}"));
    }
    if hinted.outline.contour_ends != reference.hinted.contour_ends {
        mismatches.push(format!(
            "{label}: contour ends {:?}, reference {:?}",
            hinted.outline.contour_ends, reference.hinted.contour_ends
        ));
    }
    if hinted.outline.flags != reference.hinted.flags {
        mismatches
            .push(format!("{label}: outline flags {}, reference {}", hinted.outline.flags, reference.hinted.flags));
    }

    let fields = [
        ("advance_x", hinted.advance_x, reference.advance_x),
        ("linear_horizontal_advance", hinted.linear_horizontal_advance, reference.linear_horizontal_advance),
        ("lsb_delta", hinted.lsb_delta, reference.lsb_delta),
        ("rsb_delta", hinted.rsb_delta, reference.rsb_delta),
    ];

    for (field, hinted_value, reference_value) in fields {
        if hinted_value != reference_value {
            mismatches.push(format!("{label}: {field} is {hinted_value}, reference {reference_value}"));
        }
    }

    mismatches
}

#[test]
fn light_autohinting_matches_the_reference_outlines_and_advances_at_every_interface_size() {
    let mut mismatches = Vec::new();
    let mut glyphs_checked = 0;

    for size in reference_sizes() {
        let mut face = TrueTypeFace::parse(INTERFACE_FONT_BYTES).expect("the interface font parses");

        face.set_char_size(size.size_pixels * 64);
        face.set_design_coordinates(&size.design_coordinates())
            .expect("the interface font takes its design coordinates");

        let mut autohinter = LightAutohinter::new(&face).expect("the autohinter reads the face");

        for glyph in &size.glyphs {
            match autohinter.load_glyph(&face, glyph.glyph_index) {
                Ok(hinted) => mismatches.extend(glyph_mismatches(size.size_pixels, glyph, &hinted)),
                Err(error) => mismatches.push(format!(
                    "size {}, character U+{:04X}: the glyph did not load: {error}",
                    size.size_pixels, glyph.character
                )),
            }

            glyphs_checked += 1;
        }
    }

    assert!(glyphs_checked > 0, "the reference data holds no glyphs");
    assert!(
        mismatches.is_empty(),
        "{} of {glyphs_checked} glyph fields differ from the reference; the first ten:\n{}",
        mismatches.len(),
        mismatches.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
    );
}
