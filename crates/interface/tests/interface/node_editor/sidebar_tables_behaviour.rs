use melyth_action_values::engine::render_engine::RenderEngine;
use std::collections::BTreeSet;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::node_editor::group_snapshot::{CompositorSettings, GroupSnapshot};
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_snapshot::{DrawnNode, NodeEditorKind, NodeEditorSnapshot};
use melyth_interface::node_editor::node_sidebar_tab::SidebarTab;
use melyth_interface::node_editor::node_value_path::NodeValuePath;
use melyth_interface::node_editor::sidebar_tables::{
    ANNOTATION_PANEL, COMPOSITOR_DEVICE_PATH, COMPOSITOR_PRECISION_PATH, CUSTOM_PROPERTIES_PANEL, GENERIC_PANEL,
    GROUP_PANEL, NODE_TAB, OPTIONS_TAB, PROPERTIES_PANEL, QUALITY_PANEL, SidebarContent, TEXTURE_MAPPING_PANEL,
    panels_closed_at_first, sidebar_content,
};
use melyth_interface::node_editor::sidebar_template_rows::GROUP_SOCKETS_PANEL;
use melyth_interface::panels::custom_property_content::{
    CustomPropertiesContent, CustomPropertyContent, CustomPropertyShape,
};
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::recorded_tables::{RecordedRowKind, recorded_panels_of_tab};
use melyth_interface::region::custom_property_panel::{ACTIVE_NODE_MEMBER, CustomPropertyPanelShown};
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface_draw::layout_tree::PropertyControl;

const ACTIVE_NODE: i32 = 4;

fn property_rows(rows: &[PanelRow], found: &mut Vec<(String, String)>) {
    for row in rows {
        match row {
            PanelRow::Property { field, label, .. } => found.push((field.path().to_owned(), label.clone())),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. } => property_rows(children, found),
            _ => {}
        }
    }
}

fn panel_properties(content: &SidebarContent, panel_id: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let panel: Option<&PanelLayout> = content.layout.panels.iter().find(|panel| panel.id == panel_id);

    if let Some(panel) = panel {
        property_rows(&panel.body, &mut found);
    }

    found
}

fn panel_ids(content: &SidebarContent) -> Vec<String> {
    content.layout.panels.iter().map(|panel| panel.id.clone()).collect()
}

fn recorded_property_titles(tab: &str, panel_id: &str) -> Vec<String> {
    recorded_panels_of_tab(tab)
        .iter()
        .filter(|panel| panel.id == panel_id)
        .flat_map(|panel| panel.body.iter())
        .filter(|row| row.kind == RecordedRowKind::Property)
        .map(|row| row.title.clone())
        .collect()
}

fn active_node() -> DrawnNode {
    DrawnNode {
        identifier: ACTIVE_NODE,
        name: "Blur".to_owned(),
        label: "Soften".to_owned(),
        title: "Blur".to_owned(),
        active: true,
        selected: true,
        show_options: true,
        warning_propagation: Some("ALL".to_owned()),
        ..DrawnNode::default()
    }
}

fn compositor_snapshot(device: &str) -> NodeEditorSnapshot {
    NodeEditorSnapshot {
        kind: NodeEditorKind::Compositor,
        tree: Some(2),
        nodes: vec![active_node()],
        compositor_settings: Some(CompositorSettings { device: device.to_owned(), precision: "AUTO".to_owned() }),
        ..NodeEditorSnapshot::default()
    }
}

fn content_of(snapshot: &NodeEditorSnapshot, tab: SidebarTab) -> SidebarContent {
    sidebar_content(snapshot, tab, &NodeAreaOptions::default(), &panels_closed_at_first())
}

#[test]
fn the_node_tab_is_built_from_its_generated_table_with_every_recorded_row() {
    let content = content_of(&compositor_snapshot("GPU"), SidebarTab::Node);
    let rows = panel_properties(&content, GENERIC_PANEL);
    let titles: Vec<String> = rows.iter().map(|(_, label)| label.clone()).collect();
    let paths: Vec<&str> = rows.iter().map(|(path, _)| path.as_str()).collect();
    let name_path = NodeValuePath::Name { node: ACTIVE_NODE }.to_path();

    assert_eq!(titles, recorded_property_titles(NODE_TAB, GENERIC_PANEL));
    assert_eq!(panel_ids(&content), vec![GENERIC_PANEL, PROPERTIES_PANEL, CUSTOM_PROPERTIES_PANEL]);
    assert!(!panel_ids(&content).contains(&TEXTURE_MAPPING_PANEL.to_owned()), "a blur node carries no texture mapping");
    assert_eq!(paths.first().copied(), Some(name_path.as_str()));
    assert_eq!(content.values.get(&name_path), Some(&ShownValue::Text("Blur".to_owned())));

    for path in paths {
        assert!(NodeValuePath::parse(path).is_some(), "{path} routes to a typed node value");
    }
}

#[test]
fn the_node_tab_shows_nothing_without_an_active_node_and_keeps_its_closed_panels() {
    let snapshot = NodeEditorSnapshot { nodes: Vec::new(), ..compositor_snapshot("GPU") };
    let content = content_of(&snapshot, SidebarTab::Node);
    let closed = panels_closed_at_first();

    assert!(panel_ids(&content).is_empty(), "every Node tab panel polls the active node");
    assert!(closed.contains(CUSTOM_PROPERTIES_PANEL), "the table opens Custom Properties closed");
    assert!(!closed.contains(GENERIC_PANEL));
}

#[test]
fn the_performance_panel_shows_precision_only_on_the_gpu_and_its_device_row_reaches_the_scene() {
    let gpu = content_of(&compositor_snapshot("GPU"), SidebarTab::Options);
    let cpu = content_of(&compositor_snapshot("CPU"), SidebarTab::Options);
    let gpu_paths: Vec<String> = panel_properties(&gpu, QUALITY_PANEL).into_iter().map(|(path, _)| path).collect();
    let cpu_paths: Vec<String> = panel_properties(&cpu, QUALITY_PANEL).into_iter().map(|(path, _)| path).collect();

    assert_eq!(recorded_property_titles(OPTIONS_TAB, QUALITY_PANEL), vec!["Device", "Precision"]);
    assert_eq!(gpu_paths, vec![COMPOSITOR_DEVICE_PATH, COMPOSITOR_PRECISION_PATH]);
    assert_eq!(cpu_paths, vec![COMPOSITOR_DEVICE_PATH]);
    assert_eq!(gpu.values.get(COMPOSITOR_DEVICE_PATH), Some(&ShownValue::Choice("GPU".to_owned())));
    assert_eq!(
        NodeValuePath::parse(COMPOSITOR_DEVICE_PATH),
        Some(NodeValuePath::Scene { path: COMPOSITOR_DEVICE_PATH.to_owned() })
    );
}

#[test]
fn the_group_tab_is_built_from_its_table_with_the_group_sockets_after_it() {
    let group = GroupSnapshot { name: "Group".to_owned(), is_geometry: true, ..GroupSnapshot::default() };
    let snapshot =
        NodeEditorSnapshot { kind: NodeEditorKind::GeometryNodes, group: Some(group), ..compositor_snapshot("GPU") };
    let content = content_of(&snapshot, SidebarTab::Group);
    let ids = panel_ids(&content);
    let rows = panel_properties(&content, GROUP_PANEL);
    let name_path = NodeValuePath::Group { kind: "text".to_owned(), property: "name".to_owned() }.to_path();

    assert_eq!(ids.first().map(String::as_str), Some(GROUP_PANEL));
    assert_eq!(ids.get(1).map(String::as_str), Some(GROUP_SOCKETS_PANEL));
    assert_eq!(rows.first().map(|(path, _)| path.as_str()), Some(name_path.as_str()));
    assert_eq!(content.values.get(&name_path), Some(&ShownValue::Text("Group".to_owned())));
    assert!(rows.iter().any(|(_, label)| label == "Modifier"), "a geometry group shows its usage rows");

    let shader_group = NodeEditorSnapshot {
        kind: NodeEditorKind::Shader,
        group: Some(GroupSnapshot { name: "Group".to_owned(), ..GroupSnapshot::default() }),
        ..compositor_snapshot("GPU")
    };
    let shader_rows = panel_properties(&content_of(&shader_group, SidebarTab::Group), GROUP_PANEL);

    assert!(!shader_rows.iter().any(|(_, label)| label == "Modifier"), "only a geometry group has usage rows");
}

#[test]
fn an_unvalued_table_row_is_shown_disabled() {
    let content = content_of(&compositor_snapshot("GPU"), SidebarTab::View);
    let mut disabled = Vec::new();

    for panel in content.layout.panels.iter() {
        collect_disabled(&panel.body, &mut disabled);
    }

    assert!(disabled.iter().any(|path| path.ends_with("annotation_source")), "{disabled:?}");
}

fn collect_disabled(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Property { field, enabled: false, .. } => found.push(field.path().to_owned()),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Tooltip { children, .. } => collect_disabled(children, found),
            _ => {}
        }
    }
}

#[test]
fn the_backdrop_rows_read_the_area_options() {
    let options = NodeAreaOptions { shows_backdrop: true, ..NodeAreaOptions::default() };
    let content = sidebar_content(&compositor_snapshot("GPU"), SidebarTab::View, &options, &BTreeSet::new());

    assert_eq!(content.values.get("view.show_backdrop"), Some(&ShownValue::Flag(true)));
}

#[test]
fn the_texture_mapping_panel_reads_the_active_node_and_the_render_engine_its_poll_names() {
    let texture = DrawnNode { idname: "ShaderNodeTexImage".to_owned(), ..active_node() };
    let shading = |render_engine: RenderEngine, node: DrawnNode| NodeEditorSnapshot {
        kind: NodeEditorKind::Shader,
        tree: Some(2),
        nodes: vec![node],
        render_engine,
        ..NodeEditorSnapshot::default()
    };
    let shows = |snapshot: &NodeEditorSnapshot| {
        panel_ids(&content_of(snapshot, SidebarTab::Node)).contains(&TEXTURE_MAPPING_PANEL.to_owned())
    };

    assert!(shows(&shading(RenderEngine::Workbench, texture.clone())), "COMPAT_ENGINES holds BLENDER_WORKBENCH");
    assert!(!shows(&shading(RenderEngine::RealTime, texture)), "BLENDER_EEVEE is not in COMPAT_ENGINES");
    assert!(!shows(&shading(RenderEngine::Workbench, active_node())), "a blur node has no texture_mapping");
}

#[test]
fn the_annotation_panel_offers_a_new_annotation_until_the_tree_has_one() {
    let snapshot = NodeEditorSnapshot { tree: Some(9), root_tree: Some(9), ..compositor_snapshot("GPU") };
    let content = content_of(&snapshot, SidebarTab::View);

    assert!(panel_ids(&content).contains(&ANNOTATION_PANEL.to_owned()));
    assert!(!content.values.contains_key("annotated.node_tree.9.annotation.name"));
}

#[test]
fn a_property_of_the_active_node_is_listed_with_its_live_value() {
    let path = "custom_property.node.2.7:fade".to_owned();
    let fade = CustomPropertyContent {
        path: path.clone(),
        name: "fade".to_owned(),
        shape: CustomPropertyShape::Single(PropertyControl::Toggle),
    };
    let owned = CustomPropertiesContent {
        member: ACTIVE_NODE_MEMBER,
        owner: "custom_property.node.2.7".to_owned(),
        properties: vec![fade],
    };
    let live = LiveProperty {
        value: ShownValue::Flag(true),
        control: Some(PropertyControl::Toggle),
        settable: true,
        arrives: None,
    };
    let mut snapshot = compositor_snapshot("GPU");

    snapshot.active_node_properties = CustomPropertyPanelShown {
        content: PropertiesContent { custom_properties: vec![owned], ..PropertiesContent::default() },
        live: [(path.clone(), live)].into_iter().collect(),
    };

    let content = content_of(&snapshot, SidebarTab::Node);

    assert_eq!(content.values.get(&path), Some(&ShownValue::Flag(true)));

    let opened = sidebar_content(&snapshot, SidebarTab::Node, &NodeAreaOptions::default(), &BTreeSet::new());
    let shown = panel_properties(&opened, CUSTOM_PROPERTIES_PANEL);

    assert_eq!(shown.first().map(|(shown_path, _)| shown_path.as_str()), Some(path.as_str()));
}
