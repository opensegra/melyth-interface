use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_host::view_local_collections::{
    isolate_collection, show_collection, use_local_collections, view_collections_of,
};
use melyth_action_values::document::part::id::PartId;
use melyth_interface::viewport_chrome::viewport_setting_press::{custom_setting_plan, point_median_setting_plan};

use melyth_action_values::rigging::collection::CollectionId;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::viewport_chrome::melyth_viewport_sidebar_glue::{
    insert_custom_properties, insert_meta_element, insert_point_median, insert_view_values, mark_of,
};
use melyth_interface_orchestrator::ffi_view::view::view_core::View;

use melyth_interface::viewport_chrome::sidebar_view_panels::{LOCAL_CAMERA_PATH, VIEWS_FORMAT_PATH};
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_interface::viewport_chrome::viewport_sidebar_snapshot::{CollectionRowFacts, CollectionsFacts};

use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_view_layer_core::view_collections::ViewCollections;
use melyth_rigging_core::project_values::defined_settings::DefinedSettingsRules;
use std::collections::HashSet;

pub fn insert_sidebar_view_facts(panels: &mut ViewportPanelsSnapshot, shown: &View) {
    panels.sidebar.through_camera_frame = shown.is_through_camera();
    insert_view_values(panels, shown);
}

pub fn insert_sidebar_facts(
    panels: &mut ViewportPanelsSnapshot,
    engine: &EngineSnapshot,
    local_camera: Option<u64>,
    hidden_here: Option<&HashSet<u64>>,
    median_global: bool,
) {
    let project = engine.project();
    let cameras = project.parts().iter().filter(|part| part.kind.camera().is_some()).map(|part| part.name.clone());
    let chosen_camera = local_camera.and_then(|id| project.parts().by_id(PartId(id))).map(|part| part.name.clone());
    let views_format = project.active_scene().and_then(|scene| scene.render.choice("RenderSettings", "views_format"));

    panels.sidebar.cameras = cameras.collect();
    panels.sidebar.collections = Some(collections_of(engine, hidden_here));
    panels.values.insert(VIEWS_FORMAT_PATH.to_owned(), ShownValue::Choice(views_format.unwrap_or_default()));
    panels.values.insert(LOCAL_CAMERA_PATH.to_owned(), ShownValue::Choice(chosen_camera.unwrap_or_default()));

    let in_edit_mode = !project.editing().is_empty();
    let edits_mesh =
        project.active_part().and_then(|id| project.parts().by_id(id)).is_some_and(|part| part.mesh.is_some());

    insert_custom_properties(panels, engine);
    if in_edit_mode {
        insert_meta_element(panels, engine);
    }
    if in_edit_mode && !edits_mesh && panels.sidebar.meta_element.is_none() {
        insert_point_median(panels, engine, median_global);
    }
}

pub fn apply_collection_setting(
    melyth: &mut MelythEngine,
    view: u32,
    field: &str,
    shown_value: &ShownValue,
) -> Option<bool> {
    let field = field.strip_prefix("collections.")?;
    let flag = matches!(shown_value, ShownValue::Flag(true));
    let collection_of = |prefix: &str| field.strip_prefix(prefix).and_then(|id| id.parse::<u64>().ok());

    if field == "local" {
        return Some(use_local_collections(melyth, view, flag));
    }
    if let Some(collection) = collection_of("shown:") {
        return Some(show_collection(melyth, view, collection, flag));
    }

    let extend = matches!(shown_value, ShownValue::Flag(true));

    collection_of("isolate:").map(|collection| isolate_collection(melyth, view, collection, extend))
}

pub fn apply_custom_setting(
    melyth: &mut MelythEngine,
    name: &str,
    shown_value: &ShownValue,
    gesture: Option<u64>,
) -> bool {
    let plan = custom_setting_plan(&melyth.engine.published_snapshot(), name, shown_value, gesture);

    melyth.engine.perform_press_plan(plan)
}

pub fn apply_point_median_setting(
    melyth: &mut MelythEngine,
    field: &str,
    shown_value: &ShownValue,
    gesture: Option<u64>,
    global: bool,
) -> bool {
    let plan = point_median_setting_plan(field, shown_value, gesture, global);

    melyth.engine.perform_press_plan(plan)
}

fn collections_of(engine: &EngineSnapshot, hidden_here: Option<&HashSet<u64>>) -> CollectionsFacts {
    let selected: HashSet<u64> = engine.project().selection().selected.iter().map(|part| part.0).collect();
    let name_of = |id: u64| engine.project().collections().by_id(CollectionId(id)).map(|found| found.name.clone());
    let rows = ViewCollections::panel_rows(&view_collections_of(&engine.project), &selected, hidden_here)
        .into_iter()
        .map(|row| CollectionRowFacts {
            id: row.collection,
            name: name_of(row.collection).unwrap_or_default(),
            starts_group: row.starts_group,
            mark: mark_of(row.mark),
            shown: row.is_shown,
            parent_shown: row.is_parent_shown,
        })
        .collect();

    CollectionsFacts { local: hidden_here.is_some(), rows }
}
