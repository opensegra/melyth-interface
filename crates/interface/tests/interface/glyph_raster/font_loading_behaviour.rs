use melyth_interface::glyph_raster::font::true_type_face::TrueTypeFace;
use melyth_interface::glyph_raster::glyph_outline::RasterGlyphOutline;
use melyth_interface::glyph_raster::glyph_raster_error::GlyphRasterError;
use melyth_interface::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

use crate::reference_data::{INTERFACE_FONT_BYTES, ReferenceSize, reference_sizes};

const REPORTED_MISMATCH_COUNT: usize = 10;

fn face_at_reference_size(size: &ReferenceSize) -> Result<TrueTypeFace, GlyphRasterError> {
    let mut face = TrueTypeFace::parse(INTERFACE_FONT_BYTES)?;

    face.set_char_size(size.size_pixels * 64);
    face.set_design_coordinates(&size.design_coordinates())?;

    Ok(face)
}

fn outline_mismatch(loaded: &RasterGlyphOutline, expected: &RasterGlyphOutline) -> Option<String> {
    let loaded_tags: Vec<u8> = loaded.tags.iter().map(|tag| tag & 3).collect();
    let expected_tags: Vec<u8> = expected.tags.iter().map(|tag| tag & 3).collect();

    if loaded.points != expected.points {
        let first_difference = loaded.points.iter().zip(&expected.points).position(|(left, right)| left != right);
        return Some(format!(
            "points differ ({} loaded, {} expected, first difference at {:?})",
            loaded.points.len(),
            expected.points.len(),
            first_difference
        ));
    }
    if loaded_tags != expected_tags {
        return Some(format!("tags differ: {loaded_tags:?} against {expected_tags:?}"));
    }
    if loaded.contour_ends != expected.contour_ends {
        return Some(format!("contour ends differ: {:?} against {:?}", loaded.contour_ends, expected.contour_ends));
    }
    if loaded.flags != expected.flags {
        return Some(format!("flags differ: {} against {}", loaded.flags, expected.flags));
    }

    None
}

#[test]
fn every_reference_size_normalizes_and_sizes_as_freetype_does() -> Result<(), GlyphRasterError> {
    let mut mismatches = Vec::new();

    for size in reference_sizes() {
        let face = face_at_reference_size(&size)?;
        let metrics = face.size_metrics();
        let label = format!("size {} px", size.size_pixels);

        if face.normalized_coordinates() != size.normalized.as_slice() {
            mismatches.push(format!(
                "{label}: normalized {:?} against {:?}",
                face.normalized_coordinates(),
                size.normalized
            ));
        }

        let measured = [
            ("x_scale", metrics.x_scale, size.x_scale),
            ("y_scale", metrics.y_scale, size.y_scale),
            ("x_ppem", i64::from(metrics.x_ppem), size.x_ppem),
            ("ascender", metrics.ascender, size.ascender),
            ("descender", metrics.descender, size.descender),
            ("height", metrics.height, size.height),
        ];

        for (field, loaded, expected) in measured {
            if loaded != expected {
                mismatches.push(format!("{label}: {field} {loaded} against {expected}"));
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "{} size mismatches, first {}:\n{}",
        mismatches.len(),
        REPORTED_MISMATCH_COUNT,
        mismatches.iter().take(REPORTED_MISMATCH_COUNT).cloned().collect::<Vec<_>>().join("\n")
    );

    Ok(())
}

#[test]
fn every_reference_glyph_loads_unscaled_as_freetype_does() -> Result<(), GlyphRasterError> {
    let mut mismatches = Vec::new();
    let mut glyph_total = 0;

    for size in reference_sizes() {
        let face = face_at_reference_size(&size)?;
        for glyph in &size.glyphs {
            glyph_total += 1;

            let label = format!("size {} px, U+{:04X}", size.size_pixels, glyph.character);
            let glyph_index = face.glyph_index(glyph.character);
            if glyph_index != glyph.glyph_index {
                mismatches.push(format!("{label}: glyph index {glyph_index} against {}", glyph.glyph_index));
                continue;
            }

            let loaded = match face.unscaled_glyph(glyph_index) {
                Ok(loaded) => loaded,
                Err(error) => {
                    mismatches.push(format!("{label}: failed to load: {error}"));
                    continue;
                }
            };

            if let Some(difference) = outline_mismatch(&loaded.outline, &glyph.unscaled) {
                mismatches.push(format!("{label}: {difference}"));
            }
            if loaded.metrics.horizontal_advance != glyph.unscaled_advance {
                mismatches.push(format!(
                    "{label}: advance {} against {}",
                    loaded.metrics.horizontal_advance, glyph.unscaled_advance
                ));
            }
        }
    }

    assert!(glyph_total > 0, "the reference data holds no glyphs");
    assert!(
        mismatches.is_empty(),
        "{} of {glyph_total} glyph loads mismatch, first {}:\n{}",
        mismatches.len(),
        REPORTED_MISMATCH_COUNT,
        mismatches.iter().take(REPORTED_MISMATCH_COUNT).cloned().collect::<Vec<_>>().join("\n")
    );

    Ok(())
}

#[test]
fn every_reference_character_is_in_the_unicode_walk() {
    let face = TrueTypeFace::parse(INTERFACE_FONT_BYTES).expect("the interface font parses");
    let walk = face.mapped_characters();
    let mut missing = Vec::new();

    for size in reference_sizes() {
        for glyph in &size.glyphs {
            if !walk.contains(&(glyph.character, glyph.glyph_index)) {
                missing.push(format!("U+{:04X} -> {}", glyph.character, glyph.glyph_index));
            }
        }
    }

    assert!(walk.windows(2).all(|pair| pair[0].0 < pair[1].0), "the walk is not in ascending character order");
    assert!(
        missing.is_empty(),
        "missing from the walk: {}",
        missing.into_iter().take(REPORTED_MISMATCH_COUNT).collect::<Vec<_>>().join(", ")
    );
}

#[test]
fn clearing_design_coordinates_returns_to_the_default_instance() {
    let mut face = TrueTypeFace::parse(INTERFACE_FONT_BYTES).expect("the interface font parses");

    face.set_design_coordinates(&[20 << 16, 400 << 16]).expect("the interface font accepts 20 px");

    face.set_design_coordinates(&[]).expect("the interface font accepts an empty coordinate list");

    assert_eq!(face.variation_axes().iter().map(|axis| axis.tag).collect::<Vec<_>>(), [*b"opsz", *b"wght"]);
    assert_eq!(face.normalized_coordinates(), &[0, 0]);
}
