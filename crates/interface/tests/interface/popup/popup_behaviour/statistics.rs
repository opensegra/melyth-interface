use std::collections::BTreeSet;

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::popup::form_rows::FormRow;
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_requests::{PopupReply, PopupRequest, answer_popup_request};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::popup::statistics_form::{
    ALLOCATOR_HEADING, PROCESS_HEADING, REGIONS_HEADING, STATISTICS_WIDTH_POINTS, StatisticsRegionBytes,
    SystemStatisticsFigures, UNCOUNTED_HEADING, UNKNOWN_READING, grouped_count,
};

use crate::support::{TestOutcome, at, key, load_system_atlas, open_in, pressed, spec_of};

const MEBIBYTE: u64 = 1_048_576;

fn figures(footprint_megabytes: f64, vertices: u64) -> SystemStatisticsFigures {
    SystemStatisticsFigures {
        footprint_megabytes: Some(footprint_megabytes),
        peak_megabytes: Some(600.0),
        processor_percent: Some(12.4),
        heap_megabytes: Some(80.0),
        gpu_megabytes: Some(40.0),
        graphics_megabytes: Some(50.0),
        engine_heap_bytes: Some(30 * MEBIBYTE),
        engine_heap_peak_bytes: Some(35 * MEBIBYTE),
        image_count: Some(2),
        image_bytes: Some(8 * MEBIBYTE),
        regions: Some(StatisticsRegionBytes {
            malloc_dirty_bytes: 100 * MEBIBYTE,
            surface_bytes: 20 * MEBIBYTE,
            driver_bytes: 10 * MEBIBYTE,
            framework_bytes: 60 * MEBIBYTE,
            unlabelled_bytes: 5 * MEBIBYTE,
            stack_bytes: MEBIBYTE,
            code_resident_bytes: 90 * MEBIBYTE,
        }),
        frame_milliseconds: Some(4.256),
        frames_per_second: Some(60),
        selected_objects: 0,
        objects: 1,
        vertices,
        triangles: 1_000_000,
        references: 3,
    }
}

fn readings_of(rows: &[FormRow]) -> Vec<(String, String)> {
    rows.iter()
        .filter_map(|row| match row {
            FormRow::Reading { key, reading, .. } => Some((key.clone(), reading.clone())),
            _ => None,
        })
        .collect()
}

fn reading_of(rows: &[FormRow], wanted: &str) -> Option<String> {
    readings_of(rows).into_iter().find(|(key, _)| key == wanted).map(|(_, reading)| reading)
}

fn shown_texts(stack: &mut PopupStack, atlas: &mut GlyphAtlas) -> Vec<String> {
    stack
        .composed(atlas)
        .map(|composed| {
            composed
                .items
                .iter()
                .filter_map(|drawn| match drawn {
                    DrawItem::Text(run) => Some(run.text.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn form_rows(stack: &PopupStack) -> Vec<FormRow> {
    match stack.popups().first().map(|popup| &popup.region) {
        Some(PopupRegion::Form(region)) => region.rows().to_vec(),
        _ => Vec::new(),
    }
}

#[test]
fn the_statistics_form_has_every_section_and_one_row_per_reading() {
    let form = figures(504.5, 12_345).statistics_form();
    let headings: Vec<&str> = form
        .rows
        .iter()
        .filter_map(|row| match row {
            FormRow::Heading { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let readings = readings_of(&form.rows);
    let keys: BTreeSet<&str> = readings.iter().map(|(key, _)| key.as_str()).collect();

    assert_eq!(
        headings,
        [PROCESS_HEADING, ALLOCATOR_HEADING, REGIONS_HEADING, UNCOUNTED_HEADING, "Rendering", "Scene"],
        "a heading says whose figure follows it: the system's view of the process, the engine allocator's \
         own tally (the one the status bar shows, `MEM_get_memory_in_use`, info_stats.cc:797-799), the \
         process's memory regions, and what the footprint leaves out"
    );
    assert_eq!(readings.len(), 22);
    assert_eq!(keys.len(), readings.len(), "every reading has its own key");
    assert_eq!(form.width_points, Some(STATISTICS_WIDTH_POINTS));
    assert_eq!(
        reading_of(&form.rows, "memory").as_deref(),
        Some("504.5 MiB"),
        "the reference formats every memory figure with `BLI_str_format_byte_unit(..., base_10 = false)`, \
         whose units are B, KiB, MiB, GiB, TiB, PiB over a base of 1024 (string.cc:1209-1237, \
         info_stats.cc:798)"
    );
    assert_eq!(reading_of(&form.rows, "cpu").as_deref(), Some("12%"));
    assert_eq!(reading_of(&form.rows, "engine_data").as_deref(), Some("30.0 MiB"));
    assert_eq!(reading_of(&form.rows, "interface_heap").as_deref(), Some("50.0 MiB"));
    assert_eq!(reading_of(&form.rows, "heap_free").as_deref(), Some("20.0 MiB"));
    assert_eq!(reading_of(&form.rows, "gpu_and_drivers").as_deref(), Some("60.0 MiB"));
    assert_eq!(reading_of(&form.rows, "other").as_deref(), Some("258.5 MiB"));
    assert_eq!(reading_of(&form.rows, "reference_images").as_deref(), Some("2 \u{b7} 8.0 MiB"));
    assert_eq!(reading_of(&form.rows, "mean_frame").as_deref(), Some("4.26 ms"));
    assert_eq!(reading_of(&form.rows, "objects").as_deref(), Some("0 selected of 1"));
    assert_eq!(reading_of(&form.rows, "vertices").as_deref(), Some("12,345"));
}

#[test]
fn unmeasured_figures_read_as_a_dash_and_counts_are_grouped() {
    let form = SystemStatisticsFigures::default().statistics_form();

    assert_eq!(reading_of(&form.rows, "memory").as_deref(), Some(UNKNOWN_READING));
    assert_eq!(reading_of(&form.rows, "other").as_deref(), Some(UNKNOWN_READING));
    assert_eq!(reading_of(&form.rows, "reference_images").as_deref(), Some(UNKNOWN_READING));
    assert_eq!(grouped_count(0), "0");
    assert_eq!(grouped_count(999), "999");
    assert_eq!(grouped_count(1_000), "1,000");
    assert_eq!(grouped_count(1_234_567), "1,234,567");
}

#[test]
fn refreshing_updates_the_readings_in_place_without_adding_rows_or_text() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let first = figures(504.5, 12_345).statistics_form();
    let row_count = first.rows.len();
    let (popup, _) = open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(first), at(900.0, 20.0), PopupPlacement::BelowAnchor),
    )?;
    let texts_before = shown_texts(&mut stack, &mut atlas);
    let rect_before = stack.popups().first().ok_or("no popup")?.rect;

    let mut last_reply = None;

    for tick in 0..5_u32 {
        let fresh = figures(510.0 + f64::from(tick), 20_000 + u64::from(tick)).statistics_form();

        last_reply = Some(stack.refresh_readings(popup, &fresh.rows));
    }

    let rows = form_rows(&stack);
    let texts_after = shown_texts(&mut stack, &mut atlas);
    let rect_after = stack.popups().first().ok_or("no popup")?.rect;
    let unchanged = stack.refresh_readings(popup, &figures(514.0, 20_004).statistics_form().rows);

    assert_eq!(stack.popups().len(), 1, "refreshing never opens another popup");
    assert_eq!(rows.len(), row_count, "refreshing never adds rows");
    assert_eq!(texts_after.len(), texts_before.len(), "every reading is drawn once");
    assert_eq!(rect_after, rect_before, "the popup stays where it opened");
    assert_eq!(reading_of(&rows, "memory").as_deref(), Some("514.0 MiB"));
    assert_eq!(reading_of(&rows, "vertices").as_deref(), Some("20,004"));
    assert_eq!(texts_after.iter().filter(|text| text.as_str() == "514.0 MiB").count(), 1);
    assert!(!texts_after.iter().any(|text| text == "504.5 MiB"), "the old reading is gone");
    assert!(last_reply.is_some_and(|reply| reply.redraw));
    assert!(!unchanged.redraw, "the same readings need no redraw");

    Ok(())
}

#[test]
fn the_statistics_popup_closes_on_escape_and_on_an_outside_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let content = || PopupContent::Form(figures(504.5, 1).statistics_form());

    let (escaped, _) =
        open_in(&mut stack, &mut atlas, spec_of(content(), at(900.0, 20.0), PopupPlacement::BelowAnchor))?;
    let after_escape = stack.respond(&key("escape"), 0.0, &mut atlas);
    let (pressed_away, _) =
        open_in(&mut stack, &mut atlas, spec_of(content(), at(900.0, 20.0), PopupPlacement::BelowAnchor))?;
    let after_press = stack.respond(&pressed(10.0, 800.0), 0.0, &mut atlas);

    assert_eq!(after_escape.closed, vec![escaped]);
    assert_eq!(after_press.closed, vec![pressed_away]);
    assert!(stack.is_empty());

    Ok(())
}

#[test]
fn the_request_area_builds_the_statistics_form() {
    let figures = figures(504.5, 7);
    let reply = answer_popup_request(PopupRequest::StatisticsForm { figures: figures.clone() });

    assert_eq!(reply, PopupReply::StatisticsForm(figures.statistics_form()));
}
