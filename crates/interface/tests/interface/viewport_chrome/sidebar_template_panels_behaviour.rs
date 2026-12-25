use std::collections::HashMap;

use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::recorded_tables::recorded_panel;
use melyth_interface::panels::template_widgets::with_active_tool_texts;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::tab_layout::{panels_of_tabs, region_layout_of};
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::setting_path::SettingOwner;
use melyth_interface::viewport_chrome::sidebar_panels::SIDEBAR_TOOL_TABLE;
use melyth_interface::viewport_chrome::sidebar_panels::sidebar_layout;
use melyth_interface::viewport_chrome::sidebar_tab::SidebarTab;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::sidebar_view_panels::{
    COLLECTION_ISOLATE_PREFIX, QUAD_CLIPS_PATH, QUAD_LOCKS_PATH, QUAD_SHOWN_PATH, QUAD_SYNCS_PATH, custom_property_path,
};
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_poll_reads::viewport_poll_reads;
use melyth_interface::viewport_chrome::viewport_sidebar_snapshot::{
    CollectionMark, CollectionRowFacts, CollectionsFacts, CustomPropertyFacts, CustomPropertyKind,
};

use crate::viewport_chrome_harness::panels_snapshot;

const PROPERTIES_PANEL: &str = "VIEW3D_PT_context_properties";
const COLLECTIONS_PANEL: &str = "VIEW3D_PT_collections";
const QUAD_VIEW_PANEL: &str = "VIEW3D_PT_quad_view";

fn with_tables(mut snapshot: ViewportChromeSnapshot) -> ViewportChromeSnapshot {
    let poll_reads = viewport_poll_reads(&snapshot, RenderEngine::default());

    insert_sidebar_table_layouts(&mut snapshot.panels, PropertiesContent::default(), &[], &poll_reads, &mut |_| {
        LiveProperty { value: ShownValue::Missing, control: None, settable: true, arrives: None }
    });

    snapshot
}

fn fields_of(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => found.push(field.path().to_owned()),
            PanelRow::Operator { operation, .. } => found.push(operation.control_id()),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::EnabledWhen { children, .. } => fields_of(children, found),
            _ => {}
        }
    }
}

fn panel_of(snapshot: &ViewportChromeSnapshot, tab: SidebarTab, panel_id: &str) -> Option<PanelLayout> {
    sidebar_layout(tab, snapshot).panels.iter().find(|panel| panel.id == panel_id).cloned()
}

#[test]
fn the_item_tab_properties_panel_is_the_tables_panel_holding_the_objects_custom_properties() {
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.sidebar.custom_properties =
        vec![CustomPropertyFacts { name: "weight".to_owned(), kind: CustomPropertyKind::Real }];

    let snapshot = with_tables(snapshot);
    let panel = panel_of(&snapshot, SidebarTab::Item, PROPERTIES_PANEL);
    let recorded = recorded_panel(PROPERTIES_PANEL);
    let mut fields = Vec::new();

    if let Some(panel) = &panel {
        fields_of(&panel.body, &mut fields);
    }

    let weight = custom_property_path("weight");

    assert_eq!(panel.as_ref().map(|shown| shown.title.as_str()), recorded.map(|found| found.title.as_str()));
    assert_eq!(panel.as_ref().map(|shown| shown.closed), recorded.map(|found| found.closed_at_first));
    assert_eq!(fields, vec![weight.clone()], "the template row expands to the object's custom properties");
    assert_eq!(SettingOwner::parse(&weight), SettingOwner::Custom, "the row writes the object's custom property");
}

#[test]
fn the_view_tab_collections_panel_is_the_tables_panel_listing_each_collection() {
    let mut snapshot = panels_snapshot(ChromeMode::Object);
    let row = |id: u64, name: &str| CollectionRowFacts {
        id,
        name: name.to_owned(),
        starts_group: false,
        mark: CollectionMark::HoldsObjects,
        shown: true,
        parent_shown: true,
    };

    snapshot.panels.sidebar.collections =
        Some(CollectionsFacts { local: false, rows: vec![row(4, "Props"), row(5, "Lights")] });

    let snapshot = with_tables(snapshot);
    let panel = panel_of(&snapshot, SidebarTab::View, COLLECTIONS_PANEL);
    let recorded = recorded_panel(COLLECTIONS_PANEL);
    let mut fields = Vec::new();

    if let Some(panel) = &panel {
        fields_of(&panel.body, &mut fields);
    }

    assert_eq!(panel.as_ref().map(|shown| shown.title.as_str()), recorded.map(|found| found.title.as_str()));
    assert!(fields.iter().any(|field| field.contains(&format!("{COLLECTION_ISOLATE_PREFIX}4"))), "{fields:?}");
    assert!(fields.iter().any(|field| field.contains(&format!("{COLLECTION_ISOLATE_PREFIX}5"))), "{fields:?}");
}

#[test]
fn the_view_tab_quad_view_panel_is_the_recorded_panel_bound_to_the_quad_view_settings() {
    let mut hidden = panels_snapshot(ChromeMode::Object);

    hidden.panels.values.insert(QUAD_SHOWN_PATH.to_owned(), ShownValue::Flag(false));

    let hidden = with_tables(hidden);
    let mut shown = panels_snapshot(ChromeMode::Object);

    shown.panels.values.insert(QUAD_SHOWN_PATH.to_owned(), ShownValue::Flag(true));

    let shown = with_tables(shown);
    let panel = panel_of(&shown, SidebarTab::View, QUAD_VIEW_PANEL);
    let recorded = recorded_panel(QUAD_VIEW_PANEL);
    let mut fields = Vec::new();

    if let Some(panel) = &panel {
        fields_of(&panel.body, &mut fields);
    }

    assert!(panel_of(&hidden, SidebarTab::View, QUAD_VIEW_PANEL).is_none());
    assert_eq!(panel.as_ref().map(|found| found.title.as_str()), recorded.map(|found| found.title.as_str()));
    assert_eq!(fields, vec![QUAD_LOCKS_PATH.to_owned(), QUAD_SYNCS_PATH.to_owned(), QUAD_CLIPS_PATH.to_owned()]);
}

fn labels_of(rows: &[PanelRow], found: &mut Vec<(String, Option<String>)>) {
    for row in rows {
        match row {
            PanelRow::Label { text, icon } => found.push((text.clone(), icon.clone())),
            PanelRow::Operator { operation, .. } => found.push((operation.control_id(), None)),
            other => labels_of(other.child_rows(), found),
        }
    }
}

#[test]
fn the_active_tool_panel_names_the_tool_from_its_recorded_template_with_the_tool_s_icon() {
    let mut snapshot = panels_snapshot(ChromeMode::Object);
    let mut content = PropertiesContent::default();

    snapshot.active_tool = Some("Select Box".to_owned());

    let icon = snapshot.active_tool_entry().map(|entry| entry.icon.clone()).unwrap_or_default();

    with_active_tool_texts(&mut content, "Select Box", &icon);

    let tool_panels = panels_of_tabs(&[SIDEBAR_TOOL_TABLE], &content);
    let layout =
        region_layout_of(&tool_panels, &HashMap::new(), &HashMap::new(), &snapshot.panels.values, &content.states);

    snapshot.panels.table_layouts.insert(SIDEBAR_TOOL_TABLE.to_owned(), layout);

    let panel = panel_of(&snapshot, SidebarTab::Tool, "VIEW3D_PT_active_tool");
    let mut labels = Vec::new();

    if let Some(panel) = &panel {
        labels_of(&panel.body, &mut labels);
    }

    let named: Vec<_> = labels.iter().filter(|(text, _)| text == "    Select Box").collect();

    assert!(!icon.is_empty());
    assert_eq!(named, vec![&("    Select Box".to_owned(), Some(icon.clone()))], "{labels:?}");
    assert!(!labels.iter().any(|(text, _)| text.contains("active_tool_name")), "{labels:?}");
}
