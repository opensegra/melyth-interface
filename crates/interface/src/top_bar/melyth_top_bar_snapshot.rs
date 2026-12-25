use crate::top_bar::top_bar_operation::TopBarOperation;
use crate::top_bar::top_bar_snapshot::TopBarSnapshot;
use melyth_actions::data::DataAction;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

pub fn top_bar_snapshot(engine: &EngineSnapshot) -> TopBarSnapshot {
    let project = engine.project();
    let active_scene = project.scenes().get(project.active_scene_index());

    TopBarSnapshot {
        scenes: project.scenes().iter().map(|scene| scene.name.clone()).collect(),
        active_scene: active_scene.map(|scene| scene.name.clone()).unwrap_or_default(),
        scene_pinned: WorkspaceShelf::active_id(&engine.view().workspace_pins)
            .is_some_and(|workspace| engine.view().workspace_pins.pins_scene(&workspace)),
        view_layers: active_scene
            .map(|scene| scene.view_layers.iter().map(|layer| layer.name.clone()).collect())
            .unwrap_or_default(),
        active_view_layer: active_scene.map(|scene| scene.active_view_layer_name().to_owned()).unwrap_or_default(),
        ..TopBarSnapshot::default()
    }
}

pub fn top_bar_action_of(engine: &EngineSnapshot, operation: &TopBarOperation) -> Option<DataAction> {
    let project = engine.project();

    match operation {
        TopBarOperation::ActivateScene { name } => {
            let scene = project.scenes().iter().find(|scene| &scene.name == name)?;

            Some(DataAction::SetActiveScene { scene: scene.id.0 })
        }
        TopBarOperation::ActivateViewLayer { name } => {
            let scene = project.scenes().get(project.active_scene_index())?;
            let index = scene.view_layers.iter().position(|layer| &layer.name == name)?;

            Some(DataAction::SetActiveViewLayer { index })
        }
        TopBarOperation::NewScene { kind } => Some(DataAction::NewScene { kind: *kind }),
        TopBarOperation::AddViewLayer { kind } => Some(DataAction::AddViewLayer { kind: *kind }),
        TopBarOperation::DeleteScene => Some(DataAction::DeleteScene { scene: None }),
        TopBarOperation::RemoveViewLayer => Some(DataAction::RemoveViewLayer { index: None }),
        TopBarOperation::ShowStatistics | TopBarOperation::CheckViews => None,
    }
}
