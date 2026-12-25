use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelLayout;
use crate::viewport_chrome::chrome_command::{ChromeCommand, WeightCommand};
use crate::viewport_chrome::chrome_forms::{SIDEBAR_PANELS_FORM, listed_entry, titled_form_panel, with_flag};
use crate::viewport_chrome::setting_path::{MEDIAN_SETTING_PREFIX, WEIGHT_SETTING_PREFIX};
use crate::viewport_chrome::sidebar_view_panels::{meta_element_panel, point_median_panel};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::{MedianFacts, VertexWeightsFacts};

pub const MEDIAN_GLOBAL_PATH: &str = "view.median_global";

const TRANSFORM_PANEL_ID: &str = "VIEW3D_PT_transform";
const TRANSFORM_PANEL_TITLE: &str = "Transform";
const WEIGHTS_PANEL_ID: &str = "VIEW3D_PT_vgroup";
const WEIGHTS_PANEL_TITLE: &str = "Vertex Weights";
const WEIGHT_GROUPS_LIST: &str = "sidebar.weight_groups";
const WEIGHT_LOCKED_KEY: &str = "sidebar.weight_locked:";
const ACTIVE_GROUP_ICON: &str = "RADIOBUT_ON";

pub fn median_path(field: &str) -> String {
    format!("{MEDIAN_SETTING_PREFIX}{field}")
}

pub fn weight_path(group: usize) -> String {
    format!("{WEIGHT_SETTING_PREFIX}{group}")
}

pub fn weight_operation(command: WeightCommand, group: Option<usize>) -> PressedOperation {
    PressedOperation::Chrome(ChromeCommand::RunWeightCommand { command, group })
}

fn titled(panel: Option<PanelLayout>) -> PanelLayout {
    PanelLayout {
        id: TRANSFORM_PANEL_ID.to_owned(),
        title: TRANSFORM_PANEL_TITLE.to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: panel.map(|shown| shown.body).unwrap_or_default(),
        children: Vec::new(),
    }
}

fn mesh_median_values(median: Option<MedianFacts>) -> AppWindowSnapshot {
    let vertices = median.map_or(0, |facts| facts.vertices);
    let edges = median.map_or(0, |facts| facts.edges);
    let values = with_flag(AppWindowSnapshot::default(), "sidebar.vertices", vertices > 0);
    let values = with_flag(values, "sidebar.single_vertex", vertices == 1);
    let values = with_flag(values, "sidebar.edges", edges > 0);

    with_flag(values, "sidebar.single_edge", edges == 1)
}

pub fn edit_transform_panel(snapshot: &ViewportChromeSnapshot) -> PanelLayout {
    if let Some(element) = &snapshot.panels.sidebar.meta_element {
        return titled(meta_element_panel(element.as_ref()));
    }

    if let Some(points) = &snapshot.panels.sidebar.point_median {
        return titled(point_median_panel(points));
    }

    let values = mesh_median_values(snapshot.panels.median);

    titled_form_panel(SIDEBAR_PANELS_FORM, "mesh_median", &values, TRANSFORM_PANEL_ID, TRANSFORM_PANEL_TITLE)
}

fn weight_group_operations(values: AppWindowSnapshot, group: usize) -> AppWindowSnapshot {
    let commands = [
        ("weight.active", WeightCommand::SetActiveWeightGroup),
        ("weight.paste", WeightCommand::PasteVertexWeight),
        ("weight.delete", WeightCommand::DeleteVertexWeight),
    ];

    commands.into_iter().fold(values, |values, (key, command)| {
        values.with_operation(&format!("{key}:{group}"), weight_operation(command, Some(group)))
    })
}

pub fn vertex_weights_panel(weights: &VertexWeightsFacts) -> PanelLayout {
    let mut values = with_flag(AppWindowSnapshot::default(), "sidebar.weight_copy_disabled", weights.copy_disabled)
        .with_operation("weight.normalize", weight_operation(WeightCommand::NormalizeActiveVertex, None))
        .with_operation("weight.copy", weight_operation(WeightCommand::CopyActiveVertexWeights, None));
    let mut entries = Vec::new();

    for row in &weights.rows {
        values = with_flag(values, &format!("{WEIGHT_LOCKED_KEY}{}", row.group), row.locked);
        values = weight_group_operations(values, row.group);
        entries.push(listed_entry(row.group.to_string(), row.name.clone(), if row.active { ACTIVE_GROUP_ICON } else { "" }));
    }

    let values = values.with_list(WEIGHT_GROUPS_LIST, entries);

    titled_form_panel(SIDEBAR_PANELS_FORM, "vertex_weights", &values, WEIGHTS_PANEL_ID, WEIGHTS_PANEL_TITLE)
}
