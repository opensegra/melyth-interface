use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::header_table_layouts::insert_header_table_layouts;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;

pub fn insert_header_layouts(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, mode: ChromeMode) {
    let part = engine.project().active_part();
    let content = properties_content_of(engine, part, None);

    insert_header_table_layouts(panels, content, mode);
}
