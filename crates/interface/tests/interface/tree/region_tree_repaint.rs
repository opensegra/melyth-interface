#![cfg(test)]

use std::collections::HashMap;
use std::time::Instant;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_nodes::{form, panel};
use melyth_interface::app_windows::form_table::real_number;
use melyth_interface::app_windows::preferences_sections::PREFERENCES_SECTIONS;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetStates;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::leaf_paint_context::LeafPaintContext;
use melyth_interface::layout::panel_reordering::PanelReordering;
use melyth_interface::layout::region_layout::{lay_out_region, record_region};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::RegionLayout;
use melyth_interface::tree::kept_region::{ChangedValues, InputRevision, KeptRegion, RegionInputs};
use melyth_interface::tree::region_tree::RegionTree;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const HEAVY_WIDGETS: usize = 2_000;
const WIDGETS_PER_PANEL: usize = 20;
const INTERACTION_BUDGET_MICROSECONDS: f64 = 1_000.0;
const TIMED_CHANGES: usize = 7;
const REGION_WIDTH_POINTS: f32 = 420.0;
const HEAVY_LAYOUT_REVISION: u64 = 1;
const CHANGED_PATH: &str = "object.value_50_7";

fn load_atlas() -> GlyphAtlas {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH).expect("system font");

    GlyphAtlas::new(&font_bytes, 2.0).expect("atlas")
}

fn preferences_pages() -> Vec<(&'static str, RegionLayout)> {
    let snapshot = AppWindowSnapshot::default();

    PREFERENCES_SECTIONS
        .iter()
        .filter_map(|section| section.form.as_ref().map(|form| (section.id, (form.builder)(&snapshot))))
        .collect()
}

fn values_for(paths: &[String], offset: f64) -> HashMap<String, ShownValue> {
    paths.iter().enumerate().map(|(index, path)| (path.clone(), ShownValue::Real(index as f64 + offset))).collect()
}

fn region_inputs<'frame>(
    layout: &'frame RegionLayout,
    values: &'frame HashMap<String, ShownValue>,
    (states, theme, view): (&'frame WidgetStates, &'frame InterfaceTheme, &'frame RegionView),
) -> RegionInputs<'frame> {
    RegionInputs { layout, values, states, theme, view, reordering: PanelReordering::Fixed }
}

#[test]
fn repainting_only_the_changed_readers_gives_what_a_whole_layout_gives_on_every_preferences_page() {
    let theme = *default_theme();
    let states = WidgetStates::default();
    let mut atlas = load_atlas();
    let pages = preferences_pages();
    let mut leaves_checked = 0;

    assert!(pages.len() > 10, "the preferences pages are the regions under test");

    for (page, layout) in &pages {
        for scroll_y_points in [0.0, 120.0, 480.0] {
            let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 900.0, scroll_y_points };
            let probe =
                record_region(layout, &HashMap::new(), &states, &theme, &view, &mut atlas, PanelReordering::Fixed);
            let paths: Vec<String> =
                probe.leaves.iter().filter_map(|leaf| leaf.read_path().map(str::to_owned)).collect();
            let before = values_for(&paths, 0.0);
            let after = values_for(&paths, 0.5);
            let recorded = record_region(layout, &before, &states, &theme, &view, &mut atlas, PanelReordering::Fixed);

            assert_eq!(
                recorded.laid_out,
                lay_out_region(layout, &before, &states, &theme, &view, &mut atlas, PanelReordering::Fixed),
                "{page}: recording changes nothing it paints"
            );

            leaves_checked += recorded.leaves.len();

            let mut tree = RegionTree::build(recorded);
            let changed: Vec<&str> = paths.iter().map(String::as_str).collect();
            let mut context = LeafPaintContext {
                values: &after,
                states: &states,
                theme: &theme,
                atlas: &mut atlas,
                property_split: layout.property_split,
                zoom: 1.0,
            };

            tree.repaint_paths(&changed, &mut context);

            let whole = lay_out_region(layout, &after, &states, &theme, &view, &mut atlas, PanelReordering::Fixed);

            assert!(tree.tracks_values(), "{page}");
            assert_eq!(tree.laid_out(), &whole, "{page}, scrolled {scroll_y_points}");
        }
    }

    assert!(leaves_checked > 500, "{leaves_checked} leaves checked");
}

fn heavy_region() -> (RegionLayout, HashMap<String, ShownValue>) {
    let mut values = HashMap::new();
    let panels = (0..HEAVY_WIDGETS / WIDGETS_PER_PANEL)
        .map(|panel_index| {
            let body = (0..WIDGETS_PER_PANEL)
                .map(|row| {
                    let path = format!("object.value_{panel_index}_{row}");

                    values.insert(path.clone(), ShownValue::Real(row as f64));

                    real_number(&path, "Value", 0.0, 1_000.0, 0.1, 3)
                })
                .collect();

            panel(&format!("panel_{panel_index}"), &format!("Panel {panel_index}"), body)
        })
        .collect();

    (form(panels), values)
}

#[test]
fn a_value_change_compared_and_a_value_change_listed_paint_the_same_region() {
    let theme = *default_theme();
    let states = WidgetStates::default();
    let mut atlas = load_atlas();
    let (layout, mut values) = heavy_region();
    let view = RegionView { width_points: 320.0, height_points: 100_000.0, scroll_y_points: 0.0 };
    let changed = [CHANGED_PATH.to_owned()];
    let placed = InputRevision { layout: HEAVY_LAYOUT_REVISION, changed_values: ChangedValues::Listed(&[]) };
    let one_change = InputRevision { layout: HEAVY_LAYOUT_REVISION, changed_values: ChangedValues::Listed(&changed) };
    let mut listed = KeptRegion::default();
    let mut compared = KeptRegion::default();

    listed.laid_out_revised(region_inputs(&layout, &values, (&states, &theme, &view)), placed, &mut atlas);
    compared.laid_out(region_inputs(&layout, &values, (&states, &theme, &view)), &mut atlas);
    values.insert(CHANGED_PATH.to_owned(), ShownValue::Real(42.0));
    listed.laid_out_revised(region_inputs(&layout, &values, (&states, &theme, &view)), one_change, &mut atlas);
    compared.laid_out(region_inputs(&layout, &values, (&states, &theme, &view)), &mut atlas);

    assert_eq!(listed.current(), compared.current());
    assert_eq!((listed.rebuilds(), compared.rebuilds()), (1, 1));
}

#[test]
fn a_value_change_in_a_two_thousand_widget_region_repaints_its_one_reader_within_budget() {
    let theme = *default_theme();
    let states = WidgetStates::default();
    let mut atlas = load_atlas();
    let (layout, mut values) = heavy_region();
    let view = RegionView { width_points: 320.0, height_points: 100_000.0, scroll_y_points: 0.0 };
    let mut kept = KeptRegion::default();

    let placed = InputRevision { layout: HEAVY_LAYOUT_REVISION, changed_values: ChangedValues::Listed(&[]) };
    let changed = [CHANGED_PATH.to_owned()];
    let one_change = InputRevision { layout: HEAVY_LAYOUT_REVISION, changed_values: ChangedValues::Listed(&changed) };

    kept.laid_out_revised(region_inputs(&layout, &values, (&states, &theme, &view)), placed, &mut atlas);

    let mut best_microseconds = f64::MAX;

    for change in 0..TIMED_CHANGES {
        values.insert(CHANGED_PATH.to_owned(), ShownValue::Real(100.0 + change as f64));

        let started = Instant::now();

        kept.laid_out_revised(region_inputs(&layout, &values, (&states, &theme, &view)), one_change, &mut atlas);

        best_microseconds = best_microseconds.min(started.elapsed().as_secs_f64() * 1_000_000.0);

        assert_eq!(kept.last_radius().widgets_repainted, 1);
        assert_eq!(kept.last_radius().nodes_laid_out, 0);
    }

    let whole = lay_out_region(&layout, &values, &states, &theme, &view, &mut atlas, PanelReordering::Fixed);

    assert_eq!(kept.rebuilds(), 1, "a value change never rebuilds the region");
    assert_eq!(kept.current(), Some(&whole));
    assert!(
        best_microseconds < INTERACTION_BUDGET_MICROSECONDS,
        "one value change took {best_microseconds:.0} us against {INTERACTION_BUDGET_MICROSECONDS} us"
    );
}
