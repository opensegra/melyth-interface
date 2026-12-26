use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::panel_definition::{PanelDefinition, PanelsById};
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_tables::tab_of_panel;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tab, panels_of_tabs, region_layout_of};
use crate::viewport_chrome::automasking_settings::{AUTOMASKING_PATH, automasking_path};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::flag_set_rows::with_flag_set_rows;
use crate::viewport_chrome::melyth_viewport_panels_glue::tool_options_panel_of;
use crate::viewport_chrome::mesh_analysis_settings::MESH_ANALYSIS_PATH;
use crate::viewport_chrome::mode_overlay::ModeOverlay;
use crate::viewport_chrome::popover_transform::{ORIENTATION_PATH, SNAP_INDIVIDUAL_PATH, SNAP_TARGETS_PATH};
use crate::viewport_chrome::popover_view_options::orientation_slot_options;
use crate::viewport_chrome::setting_path::{
    CUSTOM_ORIENTATION_FIELD, LIST_MEMBER_SEPARATOR, OBJECT_SELECT_FLAG_PREFIX, OBJECT_VIEWPORT_FLAG_PREFIX,
    ORIENTATION_SLOTS_FIELD, TOOL_SETTING_PREFIX, VIEW_SETTING_PREFIX, listed_members, orientation_slot_path,
};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;

const HEADER_OWNER_ROOTS: [(&str, &str); 6] = [
    ("header:MeshAutomaskingSettings", AUTOMASKING_PATH),
    ("header:MeshStatVis", MESH_ANALYSIS_PATH),
    ("header:View3DOverlay", "view.overlays"),
    ("header:View3DShading", "view.shading"),
    ("header:SpaceView3D", "view"),
    ("header:ToolSettings", "tool"),
];

const HEADER_TABLE_POPUPS: [ViewportPopup; 9] = [
    ViewportPopup::Overlays,
    ViewportPopup::Shading,
    ViewportPopup::Proportional,
    ViewportPopup::Snapping,
    ViewportPopup::TransformOrientations,
    ViewportPopup::Gizmos,
    ViewportPopup::SculptSnapping,
    ViewportPopup::ObjectTypes,
    ViewportPopup::SculptAutomasking,
];
const ORIENTATION_SLOT_OWNER: &str = "header:TransformOrientationSlot";
const CUSTOM_ORIENTATION_OWNER: &str = "header:TransformOrientation";
const ORIENTATION_SLOT_COUNT: usize = 4;
const SCENE_ORIENTATION_SLOT: usize = 0;
const CUSTOM_ORIENTATION_STATE: &str = "orientation=custom";
const FLAG_SET_PATHS: [&str; 2] = [SNAP_TARGETS_PATH, SNAP_INDIVIDUAL_PATH];

const SHADING_CHOICE_STATES: [(&str, &str, &str); 7] = [
    ("view.shading.type", "WIREFRAME", "shading=wireframe"),
    ("view.shading.type", "MATERIAL", "shading=material"),
    ("view.shading.type", "RENDERED", "shading=rendered"),
    ("view.shading.light", "MATCAP", "shading=matcap"),
    ("view.shading.light", "FLAT", "shading=flat"),
    ("view.shading.color_type", "SINGLE", "shading=single"),
    ("view.shading.background_type", "VIEWPORT", "shading=viewport_background"),
];
const SHADING_FLAG_STATES: [(&str, &str); 3] = [
    ("view.shading.show_cavity", "shading=cavity"),
    ("view.shading.show_xray", "shading=xray"),
    ("view.shading.show_shadows", "shading=shadow"),
];
const SCENE_WORLD_PATH: &str = "view.shading.use_scene_world";
const SCENE_WORLD_STATE: &str = "shading=scene_world";
const MATERIAL_SHADING_STATE: &str = "shading=material";

const SNAP_MEMBER_STATES: [(&str, &str, &str); 5] = [
    ("tool.snap_elements_base", "VERTEX", "snap=vertex"),
    ("tool.snap_elements_base", "EDGE", "snap=edge"),
    ("tool.snap_elements_base", "VOLUME", "snap=volume"),
    ("tool.snap_elements_individual", "FACE_PROJECT", "snap=face_project"),
    ("tool.snap_elements_individual", "FACE_NEAREST", "snap=face_nearest"),
];
const PROPORTIONAL_OBJECTS_PATH: &str = "tool.use_proportional_edit_objects";
const PROPORTIONAL_ELEMENTS_PATH: &str = "tool.use_proportional_edit";
const PROPORTIONAL_STATE: &str = "proportional=on";
const AUTOMASKING_FLAG_STATES: [(&str, &str); 4] = [
    ("use_automasking_boundary_edges", "automasking=boundary_edges"),
    ("use_automasking_boundary_face_sets", "automasking=boundary_face_sets"),
    ("use_automasking_view_normal", "automasking=view_normal"),
    ("use_automasking_start_normal", "automasking=start_normal"),
];
const CAVITY_FIELDS: [&str; 2] = ["use_automasking_cavity", "use_automasking_cavity_inverted"];
const CAVITY_CURVE_FIELD: &str = "use_automasking_custom_cavity_curve";
const CAVITY_STATE: &str = "automasking=cavity";
const CAVITY_CURVE_STATE: &str = "automasking=cavity_curve";

fn tool_states_of(values: &HashMap<String, ShownValue>, mode: ChromeMode) -> Vec<&'static str> {
    let has_member =
        |path: &str, member: &str| values.get(path).is_some_and(|shown| listed_members(shown).contains(&member));
    let proportional_path =
        if mode == ChromeMode::Object { PROPORTIONAL_OBJECTS_PATH } else { PROPORTIONAL_ELEMENTS_PATH };
    let mut states: Vec<&'static str> = SNAP_MEMBER_STATES
        .iter()
        .filter(|(path, member, _)| has_member(path, member))
        .map(|(_, _, state)| *state)
        .collect();

    if matches!(values.get(proportional_path), Some(ShownValue::Flag(true))) {
        states.push(PROPORTIONAL_STATE);
    }
    if chosen_of(values, ORIENTATION_PATH)
        .and_then(crate::viewport_chrome::setting_path::custom_orientation_name)
        .is_some()
    {
        states.push(CUSTOM_ORIENTATION_STATE);
    }

    states.extend(automasking_states_of(values));

    states
}

fn automasking_states_of(values: &HashMap<String, ShownValue>) -> Vec<&'static str> {
    let is_on = |field: &str| matches!(values.get(&automasking_path(field)), Some(ShownValue::Flag(true)));
    let mut states: Vec<&'static str> =
        AUTOMASKING_FLAG_STATES.iter().filter(|(field, _)| is_on(field)).map(|(_, state)| *state).collect();

    if CAVITY_FIELDS.iter().any(|field| is_on(field)) {
        states.push(CAVITY_STATE);

        if is_on(CAVITY_CURVE_FIELD) {
            states.push(CAVITY_CURVE_STATE);
        }
    }

    states
}

fn listed_choice_properties(panels: &ViewportPanelsSnapshot) -> HashMap<String, LiveProperty> {
    panels
        .choices
        .iter()
        .map(|(path, options)| {
            let property = LiveProperty {
                value: panels.values.get(path).cloned().unwrap_or(ShownValue::Choice(String::new())),
                control: Some(PropertyControl::Choice { options: options.clone(), expanded: false }),
                settable: true,
                arrives: None,
            };

            (path.clone(), property)
        })
        .collect()
}

fn object_type_paths(reference_name: &str) -> [(String, bool); 2] {
    [
        (format!("{VIEW_SETTING_PREFIX}{OBJECT_VIEWPORT_FLAG_PREFIX}{reference_name}"), true),
        (format!("{VIEW_SETTING_PREFIX}{OBJECT_SELECT_FLAG_PREFIX}{reference_name}"), false),
    ]
}

fn insert_object_type_values(panels: &mut ViewportPanelsSnapshot) {
    let flags: Vec<(String, bool)> = panels
        .object_types
        .iter()
        .flat_map(|row| {
            object_type_paths(&row.reference_name)
                .map(|(path, viewport)| (path, if viewport { row.shown } else { row.selectable }))
        })
        .collect();

    for (path, flag) in flags {
        panels.values.insert(path, ShownValue::Flag(flag));
    }
}

fn arriving_object_type_properties(panels: &ViewportPanelsSnapshot) -> HashMap<String, LiveProperty> {
    panels
        .object_types
        .iter()
        .filter(|row| row.arrives.is_some())
        .flat_map(|row| {
            object_type_paths(&row.reference_name).map(|(path, _)| {
                let property = LiveProperty {
                    value: ShownValue::Flag(false),
                    control: None,
                    settable: false,
                    arrives: row.arrives.clone(),
                };

                (path, property)
            })
        })
        .collect()
}

fn orientation_owner_roots() -> Vec<(String, String)> {
    let slots = (0..ORIENTATION_SLOT_COUNT).map(|index| {
        (
            format!("{ORIENTATION_SLOT_OWNER}{LIST_MEMBER_SEPARATOR}{index}"),
            format!("{TOOL_SETTING_PREFIX}{ORIENTATION_SLOTS_FIELD}.{index}"),
        )
    });
    let custom = (CUSTOM_ORIENTATION_OWNER.to_owned(), format!("{TOOL_SETTING_PREFIX}{CUSTOM_ORIENTATION_FIELD}"));

    slots.chain(std::iter::once(custom)).collect()
}

fn orientation_slot_properties(
    values: &HashMap<String, ShownValue>,
    custom_names: &[String],
) -> HashMap<String, LiveProperty> {
    (0..ORIENTATION_SLOT_COUNT)
        .map(|index| {
            let path = orientation_slot_path(index);
            let follows_scene = index != SCENE_ORIENTATION_SLOT;
            let property = LiveProperty {
                value: values.get(&path).cloned().unwrap_or(ShownValue::Choice(String::new())),
                control: Some(PropertyControl::Choice {
                    options: orientation_slot_options(custom_names, follows_scene),
                    expanded: false,
                }),
                settable: true,
                arrives: None,
            };

            (path, property)
        })
        .collect()
}

fn chosen_of<'values>(values: &'values HashMap<String, ShownValue>, path: &str) -> Option<&'values str> {
    match values.get(path)? {
        ShownValue::Choice(chosen) | ShownValue::Text(chosen) => Some(chosen),
        _ => None,
    }
}

fn shading_states_of(values: &HashMap<String, ShownValue>) -> Vec<&'static str> {
    let flagged = |path: &str| matches!(values.get(path), Some(ShownValue::Flag(true)));
    let mut states: Vec<&'static str> = SHADING_CHOICE_STATES
        .iter()
        .filter(|(path, chosen, _)| chosen_of(values, path) == Some(*chosen))
        .map(|(_, _, state)| *state)
        .collect();

    states.extend(SHADING_FLAG_STATES.iter().filter(|(path, _)| flagged(path)).map(|(_, state)| *state));
    if flagged(SCENE_WORLD_PATH) && states.contains(&MATERIAL_SHADING_STATE) {
        states.retain(|state| *state != MATERIAL_SHADING_STATE);
        states.push(SCENE_WORLD_STATE);
    }

    states
}

pub fn insert_header_table_layouts(
    panels: &mut ViewportPanelsSnapshot,
    mut content: PropertiesContent,
    mode: ChromeMode,
) {
    content
        .owner_roots
        .extend(HEADER_OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())));
    content.owner_roots.extend(orientation_owner_roots());

    insert_object_type_values(panels);

    let popups: Vec<ViewportPopup> =
        HEADER_TABLE_POPUPS.into_iter().chain(ModeOverlay::ALL.into_iter().map(ViewportPopup::ModeOverlays)).collect();
    let mut header_tabs: Vec<&'static str> = popups.iter().filter_map(|popup| tab_of_panel(popup.popup_id())).collect();

    header_tabs.sort_unstable();
    header_tabs.dedup();

    let header_panels = with_flag_set_rows(panels_of_tabs(&header_tabs, &content), &FLAG_SET_PATHS);

    let mut view_states = shading_states_of(&panels.values);

    view_states.extend(tool_states_of(&panels.values, mode));

    let states = content.states.clone().with_view_states(&view_states);
    let mut live = orientation_slot_properties(&panels.values, &panels.custom_orientations);

    live.extend(listed_choice_properties(panels));
    live.extend(arriving_object_type_properties(panels));

    let header_panels_by_id = PanelsById::of(&header_panels);

    for popup in popups {
        let wanted = [popup.popup_id()];
        let kept: Vec<PanelDefinition> =
            header_panels.iter().filter(|panel| header_panels_by_id.shows(panel, &wanted)).cloned().collect();
        let layout = region_layout_of(&kept, &HashMap::new(), &live, &panels.values, &states);
        let layout = RegionLayout { property_split: false, ..layout };

        panels.table_layouts.insert(popup.popup_id().to_owned(), layout);
    }

    if let (Some(options_panel), Some(tool_tab)) = (tool_options_panel_of(mode), mode.tool_panels_tab()) {
        let tool_panels = panels_of_tab(tool_tab, &content);
        let wanted = [options_panel];
        let tool_panels_by_id = PanelsById::of(&tool_panels);
        let kept: Vec<PanelDefinition> =
            tool_panels.iter().filter(|panel| tool_panels_by_id.shows(panel, &wanted)).cloned().collect();
        let layout = region_layout_of(&kept, &HashMap::new(), &live, &panels.values, &states);

        panels.table_layouts.insert(ViewportPopup::ToolOptions.popup_id().to_owned(), layout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelLayout;
    use crate::viewport_chrome::viewport_poll_reads::VIEWPORT_DEBUG_READ;

    const VIEWPORT_DEBUG_PANEL: &str = "VIEW3D_PT_viewport_debug";

    fn lists_panel(panels: &[PanelLayout], id: &str) -> bool {
        panels.iter().any(|panel| panel.id == id || lists_panel(&panel.children, id))
    }

    fn overlays_list_viewport_debug(shown: bool) -> bool {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.values.insert(VIEWPORT_DEBUG_READ.to_owned(), ShownValue::Flag(shown));
        insert_header_table_layouts(&mut panels, PropertiesContent::default(), ChromeMode::Object);

        panels
            .table_layouts
            .get(ViewportPopup::Overlays.popup_id())
            .is_some_and(|layout| lists_panel(&layout.panels, VIEWPORT_DEBUG_PANEL))
    }

    #[test]
    fn the_overlays_popover_lists_viewport_debug_only_while_the_preference_is_on() {
        assert!(!overlays_list_viewport_debug(false));
        assert!(overlays_list_viewport_debug(true));
    }
}
