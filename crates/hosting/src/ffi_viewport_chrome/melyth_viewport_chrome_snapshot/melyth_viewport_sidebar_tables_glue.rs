use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::outliner::shown_property_standings::shown_property_standings;
use melyth_interface::panels::template_widgets::SPLINE_MESSAGES;
use melyth_interface::region::annotation_rows::{AnnotationSubject, add_annotation_content};
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::melyth_region_physics_lists::POINT_CACHES;
use melyth_interface::region::selected_curve_rows::{selected_curve_poll_reads, selected_curve_row};
use melyth_interface::region::spline_messages::spline_messages;
use melyth_interface::viewport_chrome::melyth_viewport_sidebar_tables_glue::OBJECT_POINTERS;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

const POINT_CACHES_READ: &str = "PointCache.point_caches";
const SPLINE_OWNER: &str = "Spline";

pub fn insert_sidebar_layouts(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let part = engine.active_part();
    let mut content = properties_content_of(engine, part, None);

    let curves = engine.selected_curve_status();
    let mut reads = poll_reads.to_vec();

    add_annotation_content(engine, AnnotationSubject::Scene, &mut content);
    reads.extend(selected_curve_poll_reads(curves.as_ref()));

    let point_caches = content.list(POINT_CACHES).map_or(0, |caches| caches.rows.len());

    reads.push((POINT_CACHES_READ, ShownValue::Whole(point_caches as i64)));

    let spline = content.owner_roots.iter().find(|(owner, _)| owner == SPLINE_OWNER).map(|(_, root)| root.clone());
    let messages = spline.map(|root| spline_messages(engine, &root)).unwrap_or_default();

    content.computed_texts.extend(messages.into_iter().map(|message| (SPLINE_MESSAGES.to_owned(), message)));

    insert_sidebar_table_layouts(panels, content, &OBJECT_POINTERS, &reads, &mut |path| {
        let curve_row = curves.as_ref().and_then(|status| selected_curve_row(status, path));

        curve_row.unwrap_or_else(|| live_property_of(engine, path))
    });
    panels.standings = shown_property_standings(engine, panels.values.keys().cloned());
}
