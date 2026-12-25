use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::image_editor::melyth_image_editor_snapshot::active_paint_tool;
use melyth_interface::image_editor::tool_column::paint_tool_icon;
use melyth_interface::image_editor::tool_panels::TOOL_PANELS_TAB;
use melyth_interface::panels::active_part_panel_context::scene_panel_states;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::template_widgets::with_active_tool_texts;
use melyth_interface::region::brush_texture_rows::add_brush_textures;
use melyth_interface::region::image_paint_requests::IMAGE_PAINT_MODE;
use melyth_interface::region::melyth_region_content::{IMAGE_PAINT_SETTINGS, paint_owner_roots, roots, scene_facts_of};
use melyth_interface::region::melyth_region_widgets::add_widget_content;
use melyth_interface::region::paint_curve_requests::add_paint_curves;
use melyth_interface::region::palette_requests::add_palette;
use melyth_interface::region::unified_paint_owner::unified_row_roots;
use melyth_interface::viewport_chrome::viewport_popup_kind::IMAGE_PAINT_PANELS_TAB;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::interface_region_content::melyth_region_properties::melyth_region_brush_subject::add_brush_card;

const PAINTED_BASE_STATE: &str = "object=mesh";
const PAINTED_STATE: &str = "object=mesh,mode=texture_paint";

pub fn image_paint_content_of(engine: &dyn SnapshotReads) -> PropertiesContent {
    let mut content = PropertiesContent {
        tables: vec![(TOOL_PANELS_TAB.to_owned(), IMAGE_PAINT_PANELS_TAB.to_owned())].into(),
        row_roots: unified_row_roots(engine, &format!("scene.tool_settings.{IMAGE_PAINT_SETTINGS}")),
        owner_roots: roots(&paint_owner_roots(IMAGE_PAINT_SETTINGS)),
        ..PropertiesContent::default()
    };
    let scene_states = scene_panel_states(engine.scene_facts().as_ref().map(scene_facts_of).as_ref());
    let subject = add_brush_card(engine, ViewportMode::TexturePaint, &mut content);

    content.states = PanelStateContext::of_recorded(PAINTED_BASE_STATE, &[PAINTED_STATE], &scene_states, subject);
    if let Some(title) = active_paint_tool(engine) {
        with_active_tool_texts(&mut content, &title, paint_tool_icon(&title).unwrap_or_default());
    }

    add_palette(engine, Some(IMAGE_PAINT_MODE), &mut content);
    add_brush_textures(engine, Some(IMAGE_PAINT_MODE), &mut content);
    add_paint_curves(engine, IMAGE_PAINT_MODE, &mut content);
    add_widget_content(engine, ViewportMode::TexturePaint, Some(IMAGE_PAINT_MODE), None, &mut content);

    let family = IMAGE_PAINT_PANELS_TAB.split('.').next().unwrap_or(IMAGE_PAINT_PANELS_TAB);

    for (ramp_family, _) in &mut content.ramps {
        *ramp_family = family.to_owned();
    }

    content
}
