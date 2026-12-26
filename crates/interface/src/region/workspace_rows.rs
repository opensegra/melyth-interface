use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::workspace_scene_pins::WorkspaceScenePins;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::interface::WorkspaceAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

use crate::region::clip_editor_rows::choice_row;
use crate::region::live_property::LiveProperty;
use crate::region::melyth_region_data_blocks::choices_of;
use crate::region::text_editor_rows::settable_row;
use crate::viewport_chrome::chrome_mode::ChromeMode;

const WORKSPACE_PREFIXES: [&str; 2] = ["workspace.", "WorkSpace."];
const PIN_SCENE: &str = "use_pin_scene";
const OBJECT_MODE: &str = "object_mode";
const SEQUENCER_SCENE: &str = "sequencer_scene";
const SCENE_TIME_SYNC: &str = "use_scene_time_sync";
const NO_SCENE: &str = "none";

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

fn workspace_field(path: &str) -> Option<&str> {
    WORKSPACE_PREFIXES.iter().find_map(|prefix| path.strip_prefix(prefix))
}

fn sequencer_scene_row(pins: &WorkspaceScenePins, scenes: Vec<ChoiceOption>) -> Option<LiveProperty> {
    let chosen = pins.sequencer_scene(&WorkspaceShelf::active_id(pins)?).map(|scene| scene.to_string());
    let none = ChoiceOption {
        identifier: NO_SCENE.to_owned(),
        label: "None".to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    };
    let options: Vec<ChoiceOption> = std::iter::once(none).chain(scenes).collect();
    let shown = chosen
        .filter(|chosen| options.iter().any(|option| option.identifier == *chosen))
        .unwrap_or_else(|| NO_SCENE.to_owned());

    Some(settable_row(ShownValue::Choice(shown), PropertyControl::Choice { options, expanded: false }))
}

fn workspace_row(pins: &WorkspaceScenePins, field: &str) -> Option<LiveProperty> {
    match field {
        SCENE_TIME_SYNC => {
            let active = WorkspaceShelf::active_id(pins)?;

            Some(settable_row(ShownValue::Flag(pins.syncs_scene_time(&active)), PropertyControl::Toggle))
        }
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
    let pins = engine.workspace_pins();

    match workspace_field(path)? {
        SEQUENCER_SCENE => sequencer_scene_row(pins, choices_of(engine, DataBlockKind::Scene)),
        field => workspace_row(pins, field),
    }
}

fn workspace_change(pins: &WorkspaceScenePins, field: &str, shown: &ShownValue) -> Option<WorkspaceAction> {
    match (field, shown) {
        (SEQUENCER_SCENE, ShownValue::Choice(chosen)) => {
            let scene = if chosen == NO_SCENE { None } else { Some(chosen.parse().ok()?) };

            Some(WorkspaceAction::SetSequencerScene { workspace: None, scene })
        }
        (SCENE_TIME_SYNC, ShownValue::Flag(enabled)) => {
            Some(WorkspaceAction::SetSceneTimeSync { workspace: None, enabled: *enabled })
        }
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
    workspace_change(engine.workspace_pins(), workspace_field(path)?, shown).map(Action::Workspace)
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
    fn the_sequencer_scene_is_picked_from_the_scenes_or_none() {
        let mut pins = WorkspaceScenePins::default();
        let active = WorkspaceShelf::active_id(&pins).unwrap_or_default();
        let scene = ChoiceOption {
            identifier: "7".to_owned(),
            label: "Edit".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        };
        let shown = |pins: &WorkspaceScenePins| sequencer_scene_row(pins, vec![scene.clone()]).map(|row| row.value);
        let chosen = |scene: &str| ShownValue::Choice(scene.to_owned());

        assert_eq!(workspace_field("WorkSpace.sequencer_scene"), workspace_field("workspace.sequencer_scene"));
        assert_eq!(shown(&pins), Some(chosen(NO_SCENE)));
        assert_eq!(
            workspace_change(&pins, SEQUENCER_SCENE, &chosen("7")),
            Some(WorkspaceAction::SetSequencerScene { workspace: None, scene: Some(7) })
        );

        pins.set_sequencer_scene(&active, Some(7));

        assert_eq!(shown(&pins), Some(chosen("7")));
        assert_eq!(
            workspace_change(&pins, SEQUENCER_SCENE, &chosen(NO_SCENE)),
            Some(WorkspaceAction::SetSequencerScene { workspace: None, scene: None })
        );

        pins.set_sequencer_scene(&active, Some(8));

        assert_eq!(shown(&pins), Some(chosen(NO_SCENE)), "a scene that is gone is not shown");
    }

    #[test]
    fn scene_time_sync_is_a_switch_of_the_active_workspace() {
        let mut pins = WorkspaceScenePins::default();
        let active = WorkspaceShelf::active_id(&pins).unwrap_or_default();
        let on = ShownValue::Flag(true);

        assert_eq!(
            workspace_change(&pins, SCENE_TIME_SYNC, &on),
            Some(WorkspaceAction::SetSceneTimeSync { workspace: None, enabled: true })
        );

        pins.set_scene_time_sync(&active, true);

        assert_eq!(workspace_row(&pins, SCENE_TIME_SYNC).map(|row| row.value), Some(on));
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
