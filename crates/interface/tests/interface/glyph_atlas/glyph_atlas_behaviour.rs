use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::glyph_raster::reference_gamma::gamma_corrected_coverage;
use melyth_interface_draw::draw_list::{TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const LABEL_SIZE_POINTS: f32 = 13.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

const REFERENCE_TEXT: &str = include_str!("../glyph_raster/data/inter_reference.txt");

fn load_interface_atlas(pixels_per_point: f32) -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(INTERFACE_FONT_BYTES, pixels_per_point)?)
}

fn reference_bitmap_line(size_pixels: u32, character: char) -> Option<Vec<i64>> {
    let glyph_line = format!("glyph {size_pixels} {} ", u32::from(character));
    let mut lines = REFERENCE_TEXT.lines().skip_while(|line| !line.starts_with(&glyph_line));
    let bitmap_line = lines.find(|line| line.starts_with("bitmap "))?;
    let words: Vec<&str> = bitmap_line.split_whitespace().collect();
    let mut numbers: Vec<i64> = words[1..5].iter().filter_map(|word| word.parse().ok()).collect();
    let hex = words.get(5).copied().unwrap_or("");

    numbers.extend((0..hex.len() / 2).filter_map(|index| i64::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()));

    Some(numbers)
}

fn label_run(text: &str, clip: Option<PointRect>) -> TextRun {
    TextRun {
        baseline_origin: RegionPoint { x: 10.0, y: 20.0 },
        text: text.to_owned(),
        size_points: LABEL_SIZE_POINTS,
        colour: Rgba::grey(1.0),
        clip,
        style: TextStyle::Plain,
    }
}

#[test]
fn widths_are_positive_and_add_up_within_one_point() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;

    let render_width = atlas.measure_width_points("Render", LABEL_SIZE_POINTS);
    let ing_width = atlas.measure_width_points("ing", LABEL_SIZE_POINTS);
    let rendering_width = atlas.measure_width_points("Rendering", LABEL_SIZE_POINTS);

    assert!(render_width > 0.0 && ing_width > 0.0 && rendering_width > 0.0);
    assert!((render_width + ing_width - rendering_width).abs() < 1.0);

    Ok(())
}

#[test]
fn cached_measurement_of_a_hundred_labels_is_fast() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;
    let labels: Vec<String> = (0..100).map(|index| format!("Property Label {index}")).collect();

    for label in &labels {
        atlas.measure_width_points(label, LABEL_SIZE_POINTS);
    }

    let started = Instant::now();
    let total_width: f32 = labels.iter().map(|label| atlas.measure_width_points(label, LABEL_SIZE_POINTS)).sum();
    let elapsed = started.elapsed();

    assert!(total_width > 0.0);
    assert!(elapsed < Duration::from_millis(2), "cached measurement took {elapsed:?}");

    Ok(())
}

#[test]
fn quads_land_inside_the_atlas_and_on_whole_pixels() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;

    let quads = atlas.glyph_quads(&label_run("Rendering Settings", None));
    let (coverage, width_pixels, height_pixels) = atlas.atlas_pixels();

    assert_eq!(quads.len(), "RenderingSettings".len());
    assert_eq!(coverage.len(), (width_pixels * height_pixels) as usize);
    assert!(coverage.iter().any(|coverage_byte| *coverage_byte > 0));
    for quad in &quads {
        let [u_start, v_start, u_end, v_end] = quad.atlas_uv;

        assert!(0.0 <= u_start && u_start < u_end && u_end <= 1.0);
        assert!(0.0 <= v_start && v_start < v_end && v_end <= 1.0);
        assert_eq!((quad.rect.x * 2.0).fract(), 0.0);
        assert_eq!((quad.rect.y * 2.0).fract(), 0.0);
        assert!(quad.rect.width > 0.0 && quad.rect.height > 0.0);
    }

    Ok(())
}

#[test]
fn clip_drops_glyphs_entirely_outside_it() -> TestOutcome {
    let mut atlas = load_interface_atlas(1.0)?;
    let every_quad = atlas.glyph_quads(&label_run("Rendering", None));
    let narrow_clip = PointRect::new(0.0, 0.0, 25.0, 40.0);

    let clipped_quads = atlas.glyph_quads(&label_run("Rendering", Some(narrow_clip)));

    assert!(!clipped_quads.is_empty());
    assert!(clipped_quads.len() < every_quad.len());
    assert!(clipped_quads.iter().all(|quad| quad.rect.x < narrow_clip.max_x()));

    Ok(())
}

#[test]
fn revision_bumps_only_when_a_new_glyph_is_added() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;
    let first_revision = atlas.atlas_revision();

    atlas.measure_width_points("Render", LABEL_SIZE_POINTS);
    assert_eq!(atlas.atlas_revision(), first_revision);
    atlas.glyph_quads(&label_run("Render", None));

    let rendered_revision = atlas.atlas_revision();

    assert!(rendered_revision > first_revision);
    atlas.glyph_quads(&label_run("Render", None));
    atlas.glyph_quads(&label_run("Rend", None));
    assert_eq!(atlas.atlas_revision(), rendered_revision);
    atlas.glyph_quads(&label_run("Rendering", None));

    assert!(atlas.atlas_revision() > rendered_revision);

    Ok(())
}

#[test]
fn changing_pixels_per_point_clears_the_cache() -> TestOutcome {
    let mut atlas = load_interface_atlas(1.0)?;
    let one_x_width = atlas.measure_width_points("Rendering", LABEL_SIZE_POINTS);

    atlas.glyph_quads(&label_run("Rendering", None));

    let before_change = atlas.atlas_revision();

    atlas.set_pixels_per_point(1.0);
    assert_eq!(atlas.atlas_revision(), before_change);
    atlas.set_pixels_per_point(2.0);

    assert!(atlas.atlas_revision() > before_change);

    let two_x_width = atlas.measure_width_points("Rendering", LABEL_SIZE_POINTS);
    let fresh_two_x_width = load_interface_atlas(2.0)?.measure_width_points("Rendering", LABEL_SIZE_POINTS);

    assert!(one_x_width > 0.0);
    assert_eq!(two_x_width, fresh_two_x_width);

    Ok(())
}

#[test]
fn fitted_text_ends_with_an_ellipsis_inside_the_width() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;

    let untouched = atlas.fitted_text("Render", LABEL_SIZE_POINTS, 200.0);
    let fitted = atlas.fitted_text("Rendering Settings Panel", LABEL_SIZE_POINTS, 60.0);
    let nothing = atlas.fitted_text("Rendering", LABEL_SIZE_POINTS, 1.0);

    assert_eq!(untouched, "Render");
    assert!(fitted.ends_with('\u{2026}') && fitted.len() > '\u{2026}'.len_utf8());
    assert!(atlas.measure_width_points(&fitted, LABEL_SIZE_POINTS) <= 60.0 + 0.5);
    assert_eq!(nothing, "");

    Ok(())
}

#[test]
fn line_metrics_scale_with_size() -> TestOutcome {
    let atlas = load_interface_atlas(2.0)?;

    let small = atlas.line_metrics(10.0);
    let large = atlas.line_metrics(20.0);

    assert!(small.ascent_points > 0.0 && small.descent_points > 0.0);
    assert!((large.ascent_points - 2.0 * small.ascent_points).abs() < 1e-4);

    Ok(())
}

#[test]
fn rejects_bytes_that_are_not_a_font() -> TestOutcome {
    let rejected = GlyphAtlas::new(&[0, 1, 2, 3], 2.0);

    assert!(matches!(rejected, Err(GlyphAtlasError::FontRejected { .. })));
    assert!(matches!(GlyphAtlas::new(&[], 0.0), Err(GlyphAtlasError::InvalidPixelsPerPoint { .. })));

    Ok(())
}

#[test]
fn a_drawn_glyph_carries_freetypes_gamma_corrected_coverage_at_the_reference_position() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;
    let run = TextRun {
        baseline_origin: RegionPoint { x: 10.0, y: 20.0 },
        text: "a".to_owned(),
        size_points: 11.0,
        colour: Rgba::grey(1.0),
        clip: None,
        style: TextStyle::Plain,
    };
    let reference = reference_bitmap_line(22, 'a').ok_or("the reference data has no 22 px a")?;
    let (left, top, width, rows) = (reference[0], reference[1], reference[2] as usize, reference[3] as usize);

    let quads = atlas.glyph_quads(&run);
    let (coverage, side_pixels, _) = atlas.atlas_pixels();

    assert_eq!(quads.len(), 1);

    let quad = quads[0];

    assert_eq!((quad.rect.x * 2.0) as i64, 20 + left);
    assert_eq!((quad.rect.y * 2.0) as i64, 40 - top);
    assert_eq!(((quad.rect.width * 2.0) as usize, (quad.rect.height * 2.0) as usize), (width, rows));

    let slot_x = (quad.atlas_uv[0] * side_pixels as f32).round() as usize;
    let slot_y = (quad.atlas_uv[1] * side_pixels as f32).round() as usize;

    for row in 0..rows {
        for column in 0..width {
            let expected = gamma_corrected_coverage(reference[4 + row * width + column] as u8);
            let drawn = coverage[(slot_y + row) * side_pixels as usize + slot_x + column];

            assert_eq!(drawn, expected, "row {row} column {column}");
        }
    }

    Ok(())
}

#[test]
fn building_an_atlas_prepares_the_thread_renderer_before_the_first_measure() -> TestOutcome {
    let atlas = load_interface_atlas(2.0)?;

    assert!(atlas.is_renderer_prepared());

    Ok(())
}

fn covered_bytes_under(atlas: &GlyphAtlas, atlas_uv: [f32; 4]) -> usize {
    let (coverage, width_pixels, height_pixels) = atlas.atlas_pixels();
    let [u_start, v_start, u_end, v_end] = atlas_uv;
    let columns = (u_start * width_pixels as f32) as usize..(u_end * width_pixels as f32) as usize;
    let rows = (v_start * height_pixels as f32) as usize..(v_end * height_pixels as f32) as usize;

    rows.flat_map(|row| columns.clone().map(move |column| row * width_pixels as usize + column))
        .filter(|at| coverage.get(*at).is_some_and(|coverage_byte| *coverage_byte > 0))
        .count()
}

#[test]
fn an_emoji_the_interface_face_lacks_draws_from_the_emoji_face() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;

    let quads = atlas.glyph_quads(&label_run("easier to use \u{1F64F}", None));
    let Some(emoji) = quads.last().cloned() else { return Err("the label draws glyphs".into()) };

    let aspect = emoji.rect.width / emoji.rect.height;

    assert_eq!(quads.len(), "easiertouse".len() + 1, "the emoji draws one glyph of its own");
    assert!(emoji.rect.height > LABEL_SIZE_POINTS * 0.6, "the emoji is drawn at text size: {:?}", emoji.rect);
    assert!(
        (0.75..=1.35).contains(&aspect),
        "the emoji is the face's square pictograph, not a missing-glyph box: {aspect}"
    );
    assert!(covered_bytes_under(&atlas, emoji.atlas_uv) > 40, "the emoji glyph has coverage in the atlas");

    Ok(())
}

#[test]
fn a_menu_path_separator_no_face_has_draws_its_stand_in() -> TestOutcome {
    let mut atlas = load_interface_atlas(2.0)?;

    let separator = atlas.glyph_quads(&label_run("\u{25B8}", None));
    let stand_in = atlas.glyph_quads(&label_run("\u{25B6}", None));
    let missing = atlas.glyph_quads(&label_run("\u{25B9}", None));
    let ([separator], [stand_in], [missing]) = (separator.as_slice(), stand_in.as_slice(), missing.as_slice()) else {
        return Err("each character draws one glyph".into());
    };

    assert_eq!(separator.rect, stand_in.rect, "the separator is drawn with its stand-in");
    assert_ne!(separator.rect, missing.rect, "the separator is not the missing-glyph box");
    assert!(covered_bytes_under(&atlas, separator.atlas_uv) > 10, "the separator has coverage in the atlas");

    Ok(())
}
