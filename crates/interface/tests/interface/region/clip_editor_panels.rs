use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::panels::panel_row::PanelLayout;
use melyth_interface::region::interface_region::InterfaceRegion;
use melyth_interface::region::live_property::LiveProperty;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REVISION: u64 = 1;
const SIDEBAR_WIDTH_POINTS: f32 = 360.0;
const SIDEBAR_HEIGHT_POINTS: f32 = 4000.0;
const CURSOR_PANEL: &str = "CLIP_PT_2d_cursor";
const CLIP_PIVOT_POINT_PATH: &str = "SpaceClipEditor.pivot_point";
const CLIP_MODE_PATH: &str = "SpaceClipEditor.mode";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn reading(shown: &str) -> LiveProperty {
    LiveProperty { value: ShownValue::Choice(shown.to_owned()), control: None, settable: true, arrives: None }
}

fn clip_sidebar(tab: &str) -> InterfaceRegion {
    let mut region = InterfaceRegion::new(SIDEBAR_WIDTH_POINTS, SIDEBAR_HEIGHT_POINTS);

    region.show_tab(tab);

    region
}

fn drawn_panels(region: &mut InterfaceRegion, atlas: &mut GlyphAtlas) -> Vec<PanelLayout> {
    region.laid_out(atlas);

    region.region_layout().panels.clone().into_vec()
}

#[test]
fn the_clip_editors_mask_tab_draws_the_reference_mask_panels_in_its_own_order() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = clip_sidebar("sidebar.clip.mask");
    let drawn = drawn_panels(&mut region, &mut atlas);
    let titles: Vec<&str> = drawn.iter().map(|panel| panel.title.as_str()).collect();

    assert_eq!(
        titles,
        ["Mask Settings", "Mask Layers", "Active Spline", "Active Point", "Animation"],
        "space_clip.py:2063-2067 registers CLIP_PT_mask, _mask_layers, _active_mask_spline, \
         _active_mask_point and _mask_animation in the Mask category, in that order"
    );

    Ok(())
}

#[test]
fn the_mask_tabs_settings_and_animation_panels_start_closed_as_the_reference_closes_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = clip_sidebar("sidebar.clip.mask");
    let drawn = drawn_panels(&mut region, &mut atlas);
    let closed: Vec<(&str, bool)> = drawn.iter().map(|panel| (panel.id.as_str(), panel.closed)).collect();

    assert_eq!(
        closed,
        [
            ("CLIP_PT_mask", true),
            ("CLIP_PT_mask_layers", false),
            ("CLIP_PT_active_mask_spline", false),
            ("CLIP_PT_active_mask_point", false),
            ("CLIP_PT_mask_animation", true),
        ],
        "properties_mask_common.py:55 and :235 give MASK_PT_mask and MASK_PT_animation \
         mel_options = DEFAULT_CLOSED, and MASK_PT_layers, _spline and _point none"
    );

    Ok(())
}

#[test]
fn the_view_tab_asks_the_engine_for_the_pivot_point_and_the_mode_the_cursor_panel_polls() {
    let region = clip_sidebar("sidebar.clip.view");
    let asked = region.property_paths();

    assert!(
        asked.iter().any(|path| path == CLIP_PIVOT_POINT_PATH),
        "space_clip.py:1092 polls sc.pivot_point, so the region reads it: {asked:?}"
    );
    assert!(
        asked.iter().any(|path| path == CLIP_MODE_PATH),
        "space_clip.py:1092 polls sc.mode, so the region reads it: {asked:?}"
    );
}

#[test]
fn the_two_dimensional_cursor_panel_follows_the_pivot_point_and_the_mask_mode() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut panel_ids = |pivot_point: &str, mode: &str| {
        let mut region = clip_sidebar("sidebar.clip.view");

        region.adopt_values(
            REVISION,
            HashMap::from([
                (CLIP_PIVOT_POINT_PATH.to_owned(), reading(pivot_point)),
                (CLIP_MODE_PATH.to_owned(), reading(mode)),
            ]),
        );

        drawn_panels(&mut region, &mut atlas).iter().map(|panel| panel.id.clone()).collect::<Vec<String>>()
    };

    assert!(
        panel_ids("CURSOR", "TRACKING").iter().any(|id| id == CURSOR_PANEL),
        "space_clip.py:1092 shows CLIP_PT_2d_cursor when the pivot point is the cursor"
    );
    assert!(
        panel_ids("MEDIAN_POINT", "MASK").iter().any(|id| id == CURSOR_PANEL),
        "space_clip.py:1092 shows CLIP_PT_2d_cursor in Mask mode whatever the pivot point"
    );

    let in_tracking = panel_ids("MEDIAN_POINT", "TRACKING");

    assert!(
        !in_tracking.iter().any(|id| id == CURSOR_PANEL),
        "space_clip.py:1092 hides CLIP_PT_2d_cursor in Tracking mode when the pivot point is not the cursor: \
         {in_tracking:?}"
    );
    assert!(
        in_tracking.iter().any(|id| id == "CLIP_PT_annotation"),
        "space_clip.py:1283-1287 keeps CLIP_PT_annotation in the View category whatever the pivot point: \
         {in_tracking:?}"
    );

    Ok(())
}
