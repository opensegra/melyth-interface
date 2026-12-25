use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::view_collections::{ViewCollections, view_collections};
use melyth_actions::data::CollectionAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use std::collections::HashSet;

pub fn hidden_here_of(shown: &View) -> Option<HashSet<u64>> {
    shown.local_collections().map(|hidden| hidden.iter().map(|collection| collection.0).collect())
}

pub fn set_hidden_here(shown: &mut View, hidden: Option<HashSet<u64>>) {
    shown.set_local_collections(hidden.map(|ids| ids.into_iter().map(CollectionId).collect()));
}

pub fn use_local_collections(melyth: &mut MelythEngine, view: u32, local: bool) -> bool {
    let starting = local.then(|| {
        ViewCollections::starting_hidden_here(&view_collections(melyth.engine.published_snapshot().collections()))
    });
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

    let Some(toggled) = ViewCollections::toggled_here(
        collection,
        &hidden_here,
        &view_collections(engine.published_snapshot().collections()),
    ) else {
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

    let Some(isolated) = ViewCollections::isolated_here(
        collection,
        extend,
        &hidden_here,
        &view_collections(engine.published_snapshot().collections()),
    ) else {
        return false;
    };

    set_hidden_here(shown, Some(isolated));

    true
}
