use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::region::annotation_rows::AnnotationSubject;
use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

const ERASER_TITLE: &str = "Annotate Eraser";
const PLACEMENT_PATH: &str = "scene.tool_settings.annotation_stroke_placement_view3d";
const ENDPOINTS_PATH: &str = "scene.tool_settings.use_annotation_stroke_endpoints";
const ONLY_SELECTED_PATH: &str = "scene.tool_settings.use_annotation_project_only_selected";
const SURFACE: &str = "SURFACE";

fn header_row(engine: &dyn SnapshotReads, path: String, label: &str) -> Option<(LiveHeaderRow, ShownValue)> {
    let property = live_property_of(engine, &path);
    let control = match property.control? {
        PropertyControl::Choice { options, .. } => PropertyControl::Choice { options, expanded: false },
        control => control,
    };

    Some((LiveHeaderRow { label: label.to_owned(), path, control, icon: None, enabled: true }, property.value))
}

pub fn annotation_header_rows(engine: &dyn SnapshotReads, tool: &str) -> Vec<(LiveHeaderRow, ShownValue)> {
    if tool == ERASER_TITLE {
        return Vec::new();
    }

    let mut rows = vec![(AnnotationSubject::Scene.color_path(), ""), (PLACEMENT_PATH.to_owned(), "Placement")];

    if live_property_of(engine, PLACEMENT_PATH).value == ShownValue::Choice(SURFACE.to_owned()) {
        rows.extend([
            (ENDPOINTS_PATH.to_owned(), "Only Endpoints"),
            (ONLY_SELECTED_PATH.to_owned(), "Project Onto Selected"),
        ]);
    }

    rows.into_iter()
        .filter_map(|(path, label)| header_row(engine, path, label))
        .filter(|(_, shown)| *shown != ShownValue::Missing)
        .collect()
}
