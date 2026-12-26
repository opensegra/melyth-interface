use std::collections::HashMap;

use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::named_panels::active_name::{active_name_plan, active_name_reads, marker_name_plan, marker_name_reads};
use crate::named_panels::named_panel::{NamedPanel, NamingPlace};
use crate::named_panels::node_tool_panels::{node_tool_errors, node_tool_plan, node_tool_reads};
use crate::named_panels::repository_rows::{
    DIRECTORY_FIELD, SOURCE_FIELD, repository_list, repository_reads, repository_rename, repository_request,
    repository_row_action, source_control,
};
use crate::named_panels::shelf_display::{ShelfDisplayShown, shelf_display_control};
use crate::panels::list_row_names::{REPOSITORIES, named_row};
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::tab_of_panel;
use crate::panels::properties_content::{ListRowOperator, PropertiesContent};
use crate::panels::template_widgets::REGISTRATION_ERRORS;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tab, property_paths_of, region_layout_of};

const OWN_ROOTS: [&str; 11] = [
    "UserExtensionRepo",
    "Strip",
    "Node",
    "NlaStrip",
    "Bone",
    "Object",
    "TimelineMarker",
    "AssetShelf",
    "PreferencesView",
    "NodeTree",
    "GeometryNodeTree",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedPanelShown {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
}

fn panel_content(engine: &dyn SnapshotReads, panel: NamedPanel, place: &NamingPlace) -> PropertiesContent {
    let mut content = PropertiesContent::default();

    content.owner_roots.extend(OWN_ROOTS.map(|owner| (owner.to_owned(), owner.to_owned())));

    if panel == NamedPanel::ExtensionRepositories {
        let listed = engine
            .active_extension_repository()
            .map(|active| repository_list(active.repositories, Some(active.index)))
            .unwrap_or_default();

        content.add_list((REPOSITORIES.to_owned(), listed));
    }
    if panel == NamedPanel::NodeToolOptions {
        let errors = node_tool_errors(engine, place.space);

        content.computed_texts.extend(errors.into_iter().map(|error| (REGISTRATION_ERRORS.to_owned(), error)));
    }

    content
}

fn shown_panels(panel: NamedPanel, content: &PropertiesContent) -> Vec<PanelDefinition> {
    let mut panels = tab_of_panel(panel.panel_id()).map(|tab| panels_of_tab(tab, content)).unwrap_or_default();

    for shown in &mut panels {
        shown.hides_header |= shown.id == panel.panel_id();
    }

    panels
}

fn panel_reads(
    engine: &dyn SnapshotReads,
    panel: NamedPanel,
    place: &NamingPlace,
    shelf: &ShelfDisplayShown,
) -> Vec<(String, ShownValue)> {
    match panel {
        NamedPanel::ExtensionRepositories => repository_reads(engine.active_extension_repository().as_ref()),
        NamedPanel::NodeToolModes | NamedPanel::NodeToolOptions | NamedPanel::NodeToolTypes => {
            node_tool_reads(engine, place.space)
        }
        NamedPanel::RenameActive => active_name_reads(engine, place.space),
        NamedPanel::RenameMarker => marker_name_reads(engine, place),
        NamedPanel::ShelfDisplay => shelf.reads(),
    }
}

fn own_control(path: &str) -> Option<PropertyControl> {
    if path == SOURCE_FIELD {
        return Some(source_control());
    }

    shelf_display_control(path)
}

pub fn named_panel_shown(
    engine: &dyn SnapshotReads,
    panel: NamedPanel,
    place: &NamingPlace,
    shelf: &ShelfDisplayShown,
) -> NamedPanelShown {
    let panels = shown_panels(panel, &panel_content(engine, panel, place));
    let read: HashMap<String, ShownValue> = panel_reads(engine, panel, place, shelf).into_iter().collect();
    let mut paths = property_paths_of(&panels);

    paths.extend(read.keys().cloned());

    let live: HashMap<String, LiveProperty> = paths
        .into_iter()
        .map(|path| {
            let found = LiveProperty {
                value: read.get(&path).cloned().unwrap_or(ShownValue::Missing),
                control: own_control(&path),
                settable: path != DIRECTORY_FIELD,
                arrives: None,
            };

            (path, found)
        })
        .collect();
    let values: HashMap<String, ShownValue> =
        live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();
    let layout = region_layout_of(&panels, &HashMap::new(), &live, &values, &PanelStateContext::default());

    NamedPanelShown { layout, values }
}

pub fn named_panel_plan(
    engine: &dyn SnapshotReads,
    panel: NamedPanel,
    place: &NamingPlace,
    path: &str,
    shown: &ShownValue,
) -> Option<PressPlan> {
    match panel {
        NamedPanel::NodeToolModes | NamedPanel::NodeToolOptions | NamedPanel::NodeToolTypes => {
            node_tool_plan(engine, place.space, path, shown)
        }
        NamedPanel::RenameActive => active_name_plan(engine, place.space, shown),
        NamedPanel::RenameMarker => marker_name_plan(engine, place, shown),
        NamedPanel::ShelfDisplay => None,
        NamedPanel::ExtensionRepositories => {
            let active = engine.active_extension_repository()?;
            let edit = match named_row(path) {
                Some(row) => repository_rename(active.repositories, row.index, shown),
                None => repository_request(&active, path, shown),
            };

            edit.map(PressPlan::of_action)
        }
    }
}

pub fn named_panel_row_plan(engine: &dyn SnapshotReads, row: &ListRowOperator) -> Option<PressPlan> {
    if row.list != REPOSITORIES {
        return None;
    }

    repository_row_action(engine.active_extension_repository()?.repositories, row.index).map(PressPlan::of_action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_panel_is_recorded_and_hides_its_own_header() {
        for panel in NamedPanel::ALL {
            let panels = shown_panels(panel, &PropertiesContent::default());
            let first = panels.iter().find(|shown| shown.id == panel.panel_id());

            assert!(first.is_some_and(|shown| shown.hides_header), "{}", panel.panel_id());
        }
    }

    #[test]
    fn a_node_tool_popover_shows_its_own_panel_alone() {
        for panel in NamedPanel::ALL.into_iter().filter(|panel| panel.edits_a_node_tool()) {
            assert_eq!(shown_panels(panel, &PropertiesContent::default()).len(), 1, "{}", panel.panel_id());
        }
    }

    #[test]
    fn the_repository_settings_are_folded_under_advanced() {
        let panels = shown_panels(NamedPanel::ExtensionRepositories, &PropertiesContent::default());
        let folded: Vec<&str> =
            panels.iter().filter(|shown| shown.closed_at_first).map(|shown| shown.title.as_str()).collect();

        assert_eq!(folded, ["Advanced"]);
    }
}
