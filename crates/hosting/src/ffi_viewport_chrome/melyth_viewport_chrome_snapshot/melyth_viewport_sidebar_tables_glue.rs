use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::viewport_chrome::melyth_viewport_sidebar_tables_glue::OBJECT_POINTERS;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn insert_sidebar_layouts(
    panels: &mut ViewportPanelsSnapshot,
    engine: &EngineSnapshot,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let part = engine.project().active_part();
    let content = properties_content_of(engine, part, None);

    insert_sidebar_table_layouts(panels, content, &OBJECT_POINTERS, poll_reads, &mut |path| {
        live_property_of(engine, path)
    });
}
