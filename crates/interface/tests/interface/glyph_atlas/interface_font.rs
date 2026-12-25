use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn the_bundled_interface_font_builds_an_atlas_that_measures_text() -> TestOutcome {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let width_points = atlas.measure_width_points("Scene Collection", 11.0);

    assert!(width_points > 50.0 && width_points < 120.0, "measured {width_points} points");

    Ok(())
}
