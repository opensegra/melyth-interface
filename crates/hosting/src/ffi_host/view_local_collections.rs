use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_actions::data::CollectionAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_document_tools::model::other::Project;
use melyth_foundation::data_block_store::Store;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_operators::session_view_layer_core::view_collections::{ViewCollection, ViewCollections};
use std::collections::HashSet;

pub fn view_collections_of(project: &Project) -> Store<ViewCollection> {
    project
        .collections()
        .iter()
        .map(|collection| ViewCollection {
            id: collection.id.0,
            parent: collection.parent.map(|parent| parent.0),
            objects: collection.objects.iter().map(|part| part.0).collect(),
            is_excluded: collection.excluded,
            is_hidden: collection.hidden,
            is_unselectable: collection.unselectable,
            is_disabled_in_viewports: collection.disabled_in_viewports,
        })
        .collect()
}

pub fn hidden_here_of(shown: &View) -> Option<HashSet<u64>> {
    shown.local_collections().map(|hidden| hidden.iter().map(|collection| collection.0).collect())
}

pub fn set_hidden_here(shown: &mut View, hidden: Option<HashSet<u64>>) {
    shown.set_local_collections(hidden.map(|ids| ids.into_iter().map(CollectionId).collect()));
}

pub fn use_local_collections(melyth: &mut MelythEngine, view: u32, local: bool) -> bool {
    let starting = local.then(|| ViewCollections::starting_hidden_here(&view_collections_of(melyth.engine.project())));
    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    set_hidden_here(shown, starting);

    true
}

pub fn show_collection(melyth: &mut MelythEngine, view: u32, collection: u64, shown_flag: bool) -> bool {
    let MelythEngine { engine, views, .. } = melyth;
    let Some(shown) = views.get_mut(&view) else { return false };
    let Some(hidden_here) = hidden_here_of(shown) else {
        let command = Command::SetCollectionHidden { id: CollectionId(collection), hidden: !shown_flag };

        return engine.perform_press_plan(PressPlan::of_command(command, None));
    };

    let Some(toggled) = ViewCollections::toggled_here(collection, &hidden_here, &view_collections_of(engine.project()))
    else {
        return false;
    };

    set_hidden_here(shown, Some(toggled));

    true
}

pub fn isolate_collection(melyth: &mut MelythEngine, view: u32, collection: u64, extend: bool) -> bool {
    let MelythEngine { engine, views, .. } = melyth;
    let Some(shown) = views.get_mut(&view) else { return false };
    let Some(hidden_here) = hidden_here_of(shown) else {
        let action = Action::Collection(CollectionAction::HideCollection { collection, extend: Some(extend) });

        return engine.start_or_apply_action(action).is_ok();
    };

    let Some(isolated) =
        ViewCollections::isolated_here(collection, extend, &hidden_here, &view_collections_of(engine.project()))
    else {
        return false;
    };

    set_hidden_here(shown, Some(isolated));

    true
}
