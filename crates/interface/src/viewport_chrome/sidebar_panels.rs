use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use crate::viewport_chrome::sidebar_edit_panels::{edit_transform_panel, vertex_weights_panel};
use crate::viewport_chrome::sidebar_tab::SidebarTab;
use crate::viewport_chrome::sidebar_transform_panel::object_transform_panel;
use crate::viewport_chrome::sidebar_view_panels::{collections_panel, custom_properties_panel};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

pub const LOCK_OBJECT_PATH: &str = "view.lock_object";
pub const NO_LOCK_OBJECT: &str = "";
pub const SIDEBAR_TOOL_TABLE: &str = "sidebar.tool";
pub const SIDEBAR_ITEM_TABLE: &str = "sidebar.item";
pub const SIDEBAR_VIEW_TABLE: &str = "sidebar.view";
pub const SIDEBAR_ANIMATION_TABLE: &str = "sidebar.animation";
pub const SIDEBAR_GLTF_TABLE: &str = "sidebar.gltf_variants";
pub const SIDEBAR_TABLES: [&str; 4] =
    [SIDEBAR_ITEM_TABLE, SIDEBAR_VIEW_TABLE, SIDEBAR_ANIMATION_TABLE, SIDEBAR_GLTF_TABLE];
pub const CURSOR_LOCATION_PATH: &str = "scene.cursor.location";

fn tool_panels(snapshot: &ViewportChromeSnapshot) -> Vec<PanelLayout> {
    snapshot
        .panels
        .table_layouts
        .get(SIDEBAR_TOOL_TABLE)
        .map(|table| table.panels.clone().into_vec())
        .unwrap_or_default()
}

pub fn object_choices(objects: &[String]) -> Vec<ChoiceOption> {
    std::iter::once(ChoiceOption {
        identifier: NO_LOCK_OBJECT.to_owned(),
        label: "None".to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    })
    .chain(objects.iter().map(|name| ChoiceOption {
        identifier: name.clone(),
        label: name.clone(),
        icon: Some("OBJECT_DATA".to_owned()),
        tooltip: None,
        arrives: None,
    }))
    .collect()
}

fn template_panel(template: PanelTemplate, snapshot: &ViewportChromeSnapshot) -> Option<Option<PanelLayout>> {
    let shown = match template {
        PanelTemplate::Transform if snapshot.panels.in_edit_mode => Some(edit_transform_panel(snapshot)),
        PanelTemplate::Transform => Some(object_transform_panel(snapshot)),
        PanelTemplate::VertexWeights => snapshot.panels.vertex_weights.as_ref().map(vertex_weights_panel),
        PanelTemplate::CustomProperties => custom_properties_panel(snapshot),
        PanelTemplate::Collections => snapshot.panels.sidebar.collections.as_ref().and_then(collections_panel),
        _ => return None,
    };

    Some(shown)
}

fn template_of(nodes: &[PanelRow]) -> Option<PanelTemplate> {
    match nodes {
        [PanelRow::Operator { operation, .. }] => operation.template(),
        _ => None,
    }
}

fn with_templates(panel: PanelLayout, snapshot: &ViewportChromeSnapshot) -> Option<PanelLayout> {
    let Some(shown) = template_of(&panel.body).and_then(|template| template_panel(template, snapshot)) else {
        return Some(panel);
    };

    shown.filter(|drawn| !drawn.body.is_empty()).map(|drawn| PanelLayout { body: drawn.body, ..panel })
}

fn table_panels(table: &str, snapshot: &ViewportChromeSnapshot) -> Vec<PanelLayout> {
    snapshot
        .panels
        .table_layouts
        .get(table)
        .map(|layout| layout.panels.iter().cloned().filter_map(|panel| with_templates(panel, snapshot)).collect())
        .unwrap_or_default()
}

pub fn sidebar_layout(tab: SidebarTab, snapshot: &ViewportChromeSnapshot) -> RegionLayout {
    let panels = match tab {
        SidebarTab::Item => table_panels(SIDEBAR_ITEM_TABLE, snapshot),
        SidebarTab::Tool => tool_panels(snapshot),
        SidebarTab::View => table_panels(SIDEBAR_VIEW_TABLE, snapshot),
        SidebarTab::Animation => table_panels(SIDEBAR_ANIMATION_TABLE, snapshot),
        SidebarTab::GltfVariants => table_panels(SIDEBAR_GLTF_TABLE, snapshot),
    };

    RegionLayout { panels: panels.into(), property_split: true }
}
