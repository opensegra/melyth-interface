use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::popup::tooltip_metrics::TooltipMetrics;
use melyth_interface::popup::tooltip_region::TooltipRegion;
use melyth_interface::popup::tooltip_spec::TooltipSpec;
use melyth_interface::popup::tooltip_wrapping::{TooltipWrapMode, wrapped_tooltip_lines};

use crate::support::{SCREEN_WIDTH_POINTS, TestOutcome, load_system_atlas, screen};

const TIP_MAXWIDTH: f32 = 600.0;

fn one_point_per_character(text: &str) -> f32 {
    text.chars().count() as f32
}

fn wrapped(text: &str, mode: TooltipWrapMode, room_points: f32) -> Vec<String> {
    let mut width_of = |reached: &str| one_point_per_character(reached);

    wrapped_tooltip_lines(text, mode, room_points, &mut width_of)
}

#[test]
fn a_word_longer_than_the_wrap_width_is_broken_at_the_hard_limit() {
    let unbroken = "W".repeat(100);
    let lines = wrapped(&unbroken, TooltipWrapMode::Typographical, 10.0);
    let longest = lines.iter().map(|line| line.chars().count()).max().unwrap_or_default();

    assert_eq!(
        longest, 9,
        "BLFWrapMode::HardLimit breaks a word that has no break opportunity at the last glyph that fits, \
         `overflows && advance_x != 0` (blf_font.cc:1503-1508); the tooltip asks for it on both fonts \
         (interface_region_tooltip.cc:1464-1467)"
    );
    assert_eq!(
        lines.len(),
        12,
        "100 glyphs at 9 to a line is 11 full lines and a last line of one (blf_font.cc:1497-1508)"
    );
    assert_eq!(lines.concat(), unbroken, "a hard break drops no character (blf_font.cc:1506-1507)");
}

#[test]
fn a_space_is_the_break_and_is_dropped_at_the_end_of_the_line() {
    let lines = wrapped("aaa bbb", TooltipWrapMode::Typographical, 6.0);

    assert_eq!(
        lines,
        vec!["aaa".to_owned(), "bbb".to_owned()],
        "the break before a non-space whose previous glyph was a space clips the space, `clip_bytes = 1` \
         (blf_font.cc:1520-1524)"
    );
}

#[test]
fn a_newline_always_starts_a_line_and_a_trailing_one_adds_none() {
    assert_eq!(
        wrapped("first\nsecond", TooltipWrapMode::Typographical, 600.0),
        vec!["first".to_owned(), "second".to_owned()],
        "a line feed draws the line and moves on (blf_font.cc:1515-1519)"
    );
    assert_eq!(
        wrapped("only\n", TooltipWrapMode::Typographical, 600.0),
        vec!["only".to_owned()],
        "the trailing newline is checked before the newline rule, so it draws no further line \
         (blf_font.cc:1509-1514)"
    );
    assert!(
        wrapped("", TooltipWrapMode::Typographical, 600.0).is_empty(),
        "empty text never enters the wrap loop, so `info.lines` stays 0 and the field is no lines tall \
         (blf_font.cc:1474, interface_region_tooltip.cc:1495-1497)"
    );
}

#[test]
fn a_python_path_breaks_after_its_separator_and_keeps_it_on_the_line() {
    let lines = wrapped("ab/cd/ef", TooltipWrapMode::Path, 4.0);

    assert_eq!(
        lines,
        vec!["ab/".to_owned(), "cd/".to_owned(), "ef".to_owned()],
        "BLFWrapMode::Path breaks at `/ ? & =` and leaves them at the end of the line \
         (blf_font.cc:1527-1532); the tooltip asks for Path on the monospace font \
         (interface_region_tooltip.cc:1467)"
    );
}

#[test]
fn the_wrap_width_is_six_hundred_points_and_shrinks_only_for_a_narrow_window() -> TestOutcome {
    let atlas = load_system_atlas()?;
    let metrics = TooltipMetrics::of_atlas(&atlas, 11.0);
    let narrow = 300.0;

    assert_eq!(
        metrics.wrap_width_points(SCREEN_WIDTH_POINTS),
        TIP_MAXWIDTH,
        "`min_ii(TIP_MAXWIDTH * UI_SCALE_FAC, win_size[0] - pad_x)` with TIP_MAXWIDTH 600 \
         (interface_region_tooltip.cc:95, 1459)"
    );
    assert_eq!(
        metrics.wrap_width_points(narrow),
        narrow - metrics.padding_x_span_points,
        "a window narrower than the maximum wraps at `win_size[0] - pad_x`, with no floor of its own \
         (interface_region_tooltip.cc:1459)"
    );

    Ok(())
}

#[test]
fn an_unbroken_run_of_text_cannot_make_the_tooltip_wider_than_the_wrap_width() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = TooltipSpec {
        control_id: OperatorId::OBJECT_MODIFIER_ADD.idname().to_owned(),
        label: Some("Add Modifier".to_owned()),
        description: Some("W".repeat(400)),
        ..TooltipSpec::default()
    };
    let region = TooltipRegion::new(&spec, screen().point_rect(), &mut atlas);
    let metrics = region.metrics();
    let wrap_width = metrics.wrap_width_points(SCREEN_WIDTH_POINTS);
    let (content_width, _) = region.content_points();
    let (width, _) = region.size_points();

    assert!(
        content_width <= wrap_width,
        "every line is cut at the wrap width, so the widest field cannot pass it: content {content_width} \
         against wrap {wrap_width} (blf_font.cc:1497-1508, interface_region_tooltip.cc:1509-1511)"
    );
    assert!(
        width <= wrap_width + metrics.padding_x_span_points,
        "the box is the text rect grown by one whole pad_x (interface_region_tooltip.cc:1636)"
    );

    Ok(())
}
