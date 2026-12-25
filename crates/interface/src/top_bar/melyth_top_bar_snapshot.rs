use crate::top_bar::top_bar_operation::TopBarOperation;
use crate::top_bar::top_bar_snapshot::TopBarSnapshot;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::scene_data::DEFAULT_VIEW_LAYER_NAME;
use melyth_actions::data::DataAction;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn top_bar_snapshot(engine: &EngineSnapshot) -> TopBarSnapshot {
    let view_layers = engine.scene_facts().map(|scene| scene.view_layers).unwrap_or_default();
    let active_view_layer = view_layers.active.and_then(|index| view_layers.names.get(index)).cloned();

    TopBarSnapshot {
        scenes: engine.data_block_rows(DataBlockKind::Scene).into_iter().map(|scene| scene.name).collect(),
        active_scene: engine.active_scene_name().to_owned(),
        scene_pinned: engine.scene_is_pinned(),
        active_view_layer: active_view_layer.unwrap_or_else(|| DEFAULT_VIEW_LAYER_NAME.to_owned()),
        view_layers: view_layers.names,
        ..TopBarSnapshot::default()
    }
}

pub fn top_bar_action_of(engine: &EngineSnapshot, operation: &TopBarOperation) -> Option<DataAction> {
    match operation {
        TopBarOperation::ActivateScene { name } => {
            let scene = engine.data_block_id(DataBlockKind::Scene, name)?;

            Some(DataAction::SetActiveScene { scene })
        }
        TopBarOperation::ActivateViewLayer { name } => {
            let index = engine.scene_facts()?.view_layers.names.iter().position(|layer| layer == name)?;

            Some(DataAction::SetActiveViewLayer { index })
        }
        TopBarOperation::NewScene { kind } => Some(DataAction::NewScene { kind: *kind }),
        TopBarOperation::AddViewLayer { kind } => Some(DataAction::AddViewLayer { kind: *kind }),
        TopBarOperation::DeleteScene => Some(DataAction::DeleteScene { scene: None }),
        TopBarOperation::RemoveViewLayer => Some(DataAction::RemoveViewLayer { index: None }),
        TopBarOperation::ShowStatistics | TopBarOperation::CheckViews => None,
    }
}
