use melyth_action_values::sculpt_paint::brush::common_choices::{BrushImageBrushType, BrushSculptBrushType};
use melyth_action_values::sculpt_paint::brush::common_settings::BrushCommonSettings;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::panel_tables::panels_of_tab;
use melyth_interface::region::tab_layout::property_paths_of;
use melyth_interface::viewport_chrome::brush_capability_reads::brush_capability_reads;
use melyth_interface::viewport_chrome::paint_context_panels::paint_context_panel_of;
use melyth_interface::viewport_chrome::viewport_popup_kind::TABLE_POPUPS;

const CAPABILITIES: &str = "BrushCapabilities";
const SCULPT_CAPABILITIES: &str = "BrushCapabilitiesSculpt.";

fn supported(brush: &BrushCommonSettings, owner: &str) -> Vec<String> {
    brush_capability_reads(brush)
        .into_iter()
        .filter(|(_, shown)| *shown == ShownValue::Flag(true))
        .filter_map(|(read, _)| read.strip_prefix(owner).map(str::to_owned))
        .collect()
}

fn sculpt_brush(kind: BrushSculptBrushType) -> BrushCommonSettings {
    BrushCommonSettings { sculpt_brush_type: kind, ..BrushCommonSettings::default() }
}

#[test]
fn every_paint_mode_has_its_recorded_context_panel() {
    for mode in PaintMode::ALL {
        let Some(shown) = paint_context_panel_of(mode) else {
            assert_eq!(mode, PaintMode::SculptCurves, "every other mode has a context panel");

            continue;
        };
        let panels = panels_of_tab(shown.tab);

        assert_eq!(panels.len(), 1, "{mode:?} has one context panel");
        assert_eq!(panels[0].id, shown.popup.panel_id);
        assert_eq!(panels[0].title, shown.popup.title);
        assert!(!panels[0].body.is_empty(), "{mode:?} shows rows");
        assert!(TABLE_POPUPS.contains(&shown.popup));
    }
}

#[test]
fn a_sculpt_brush_offers_only_the_settings_of_its_type() {
    let offered = |kind| supported(&sculpt_brush(kind), SCULPT_CAPABILITIES);

    assert_eq!(offered(BrushSculptBrushType::Paint), ["has_color"]);
    assert_eq!(offered(BrushSculptBrushType::Draw), ["has_auto_smooth"]);
    assert_eq!(offered(BrushSculptBrushType::Layer), ["has_auto_smooth", "has_height"]);
    assert_eq!(
        offered(BrushSculptBrushType::SnakeHook),
        ["has_auto_smooth", "has_normal_weight", "has_pinch_factor", "has_rake_factor"]
    );
    assert!(offered(BrushSculptBrushType::Mask).is_empty());
}

#[test]
fn a_fill_brush_has_a_colour_and_no_radius() {
    let fill = BrushCommonSettings { image_brush_type: BrushImageBrushType::Fill, ..BrushCommonSettings::default() };

    assert_eq!(supported(&fill, "BrushCapabilitiesImagePaint."), ["has_color"]);
}

#[test]
fn every_capability_a_context_panel_reads_is_supplied() {
    let supplied: Vec<&str> =
        brush_capability_reads(&BrushCommonSettings::default()).into_iter().map(|(read, _)| read).collect();

    for mode in PaintMode::ALL {
        let Some(shown) = paint_context_panel_of(mode) else { continue };

        let paths = property_paths_of(panels_of_tab(shown.tab));

        for read in paths.iter().filter(|path| path.starts_with(CAPABILITIES)) {
            assert!(supplied.contains(&read.as_str()), "{read} in {mode:?} has no value");
        }
    }
}
