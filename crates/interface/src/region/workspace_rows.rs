use melyth_action_values::document::workspace_scene_pins::WorkspaceScenePins;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::interface::WorkspaceAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

use crate::region::clip_editor_rows::choice_row;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;
use crate::viewport_chrome::chrome_mode::ChromeMode;

const PIN_SCENE: &str = "workspace.use_pin_scene";
const OBJECT_MODE: &str = "workspace.object_mode";

const MODE_CHOICES: [(&str, &str, ObjectMode); 11] = [
    ("OBJECT", "Object Mode", ObjectMode::Object),
    ("EDIT", "Edit Mode", ObjectMode::Edit),
    ("POSE", "Pose Mode", ObjectMode::Pose),
    ("SCULPT", "Sculpt Mode", ObjectMode::Sculpt),
    ("VERTEX_PAINT", "Vertex Paint", ObjectMode::VertexPaint),
    ("WEIGHT_PAINT", "Weight Paint", ObjectMode::WeightPaint),
    ("TEXTURE_PAINT", "Texture Paint", ObjectMode::TexturePaint),
    ("SCULPT_GREASE_PENCIL", "Grease Pencil Sculpt Mode", ObjectMode::SculptGreasePencil),
    ("PAINT_GREASE_PENCIL", "Grease Pencil Draw", ObjectMode::PaintGreasePencil),
    ("VERTEX_GREASE_PENCIL", "Grease Pencil Vertex Paint", ObjectMode::VertexGreasePencil),
    ("WEIGHT_GREASE_PENCIL", "Grease Pencil Weight Paint", ObjectMode::WeightGreasePencil),
];

pub fn opening_mode_of(pins: &WorkspaceScenePins, workspace: &str) -> ChromeMode {
    let identifier = pins.opening_mode(workspace).map_or_else(
        || WorkspaceLayoutStore::default().object_mode_of(workspace).engine_mode(),
        ObjectMode::identifier,
    );

    ChromeMode::from_identifier(identifier).unwrap_or(ChromeMode::Object)
}

fn workspace_row(pins: &WorkspaceScenePins, path: &str) -> Option<LiveProperty> {
    match path {
        PIN_SCENE => {
            let active = WorkspaceShelf::active_id(pins)?;

            Some(settable_row(ShownValue::Flag(pins.pins_scene(&active)), PropertyControl::Toggle))
        }
        OBJECT_MODE => {
            let shown = opening_mode_of(pins, &WorkspaceShelf::active_id(pins)?).identifier();
            let mode = MODE_CHOICES
                .iter()
                .find(|(identifier, _, _)| *identifier == shown)
                .map_or(ObjectMode::Object, |(_, _, mode)| *mode);

            Some(choice_row(&MODE_CHOICES, mode))
        }
        _ => None,
    }
}

pub fn workspace_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    workspace_row(engine.workspace_pins(), path)
}

fn workspace_change(pins: &WorkspaceScenePins, path: &str, shown: &ShownValue) -> Option<WorkspaceAction> {
    match (path, shown) {
        (PIN_SCENE, ShownValue::Flag(wanted)) => {
            let active = WorkspaceShelf::active_id(pins)?;

            (pins.pins_scene(&active) != *wanted).then_some(WorkspaceAction::ToggleWorkspaceScenePin)
        }
        (OBJECT_MODE, ShownValue::Choice(chosen)) => {
            let (_, _, mode) = MODE_CHOICES.iter().find(|(identifier, _, _)| identifier == chosen)?;

            Some(WorkspaceAction::SetWorkspaceMode { workspace: None, mode: *mode })
        }
        _ => None,
    }
}

pub fn workspace_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    workspace_change(engine.workspace_pins(), path, shown).map(Action::Workspace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workspace_shows_its_layouts_mode_until_one_is_chosen() {
        let mut pins = WorkspaceScenePins::default();
        let active = WorkspaceShelf::active_id(&pins).unwrap_or_default();
        let shown = |pins: &WorkspaceScenePins| workspace_row(pins, OBJECT_MODE).map(|row| row.value);
        let start = WorkspaceLayoutStore::default().object_mode_of(&active).engine_mode();

        assert_eq!(shown(&pins), Some(ShownValue::Choice(start.to_owned())));

        pins.set_opening_mode(&active, ObjectMode::PaintGreasePencil);

        assert_eq!(shown(&pins), Some(ShownValue::Choice("PAINT_GREASE_PENCIL".to_owned())));
        assert_eq!(opening_mode_of(&pins, &active), ChromeMode::PaintGreasePencil);
    }

    #[test]
    fn pin_scene_toggles_only_when_it_changes() {
        let mut pins = WorkspaceScenePins::default();
        let on = ShownValue::Flag(true);

        assert_eq!(workspace_change(&pins, PIN_SCENE, &on), Some(WorkspaceAction::ToggleWorkspaceScenePin));

        WorkspaceShelf::toggle_scene_pin(&mut pins);

        assert_eq!(workspace_change(&pins, PIN_SCENE, &on), None);
        assert_eq!(workspace_row(&pins, PIN_SCENE).map(|row| row.value), Some(on));
    }

    #[test]
    fn a_chosen_mode_is_set_on_the_active_workspace() {
        let written =
            workspace_change(&WorkspaceScenePins::default(), OBJECT_MODE, &ShownValue::Choice("SCULPT".to_owned()));

        assert_eq!(written, Some(WorkspaceAction::SetWorkspaceMode { workspace: None, mode: ObjectMode::Sculpt }));
    }
}
