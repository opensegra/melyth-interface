use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::annotation_rows::{AnnotationSubject, add_annotation_content};
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::viewport_chrome::melyth_viewport_sidebar_tables_glue::OBJECT_POINTERS;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

pub fn insert_sidebar_layouts(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let part = engine.active_part();
    let mut content = properties_content_of(engine, part, None);

    add_annotation_content(engine, AnnotationSubject::Scene, &mut content);

    insert_sidebar_table_layouts(panels, content, &OBJECT_POINTERS, poll_reads, &mut |path| {
        live_property_of(engine, path)
    });
}
