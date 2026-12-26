use super::*;
use crate::interface_session::name_dialog::NamedThing;
use melyth_action_values::rigging::studio_light_library::StudioLightKind;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::panels::studio_light_rows::named_light;
use melyth_interface::preferences_editor::engine_preferences::{PreferenceGroup, solid_light_values};

impl InterfaceSession {
    pub(super) fn ran_studio_light_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::PREFERENCES_STUDIOLIGHT_NEW if choice.text().is_empty() => {
                Some(self.opened_name_dialog(NamedThing::StudioLight))
            }
            OperatorId::PREFERENCES_STUDIOLIGHT_UNINSTALL => {
                let (kind, name) = named_light(choice)?;

                Some(self.changed_studio_lights(InterfaceAction::UninstallStudioLight { name, kind }))
            }
            OperatorId::PREFERENCES_STUDIOLIGHT_COPY_SETTINGS => {
                let (_, name) = named_light(choice)?;

                Some(self.copied_studio_light(&name))
            }
            _ => None,
        }
    }

    pub(super) fn saved_studio_light(&mut self, name: String) -> bool {
        self.changed_studio_lights(InterfaceAction::SaveStudioLight { name })
    }

    fn changed_studio_lights(&mut self, change: InterfaceAction) -> bool {
        if let Err(refusal) = self.melyth.engine.apply_action(Action::Interface(change)) {
            return self.reported_sentence("ERROR", refusal.to_string());
        }

        self.melyth.note_unpublished_change();
        self.repaint_every_window();
        self.refreshed_areas();

        true
    }

    fn copied_studio_light(&mut self, name: &str) -> bool {
        let snapshot = self.melyth.engine.published_snapshot();
        let listed = snapshot.studio_lights(StudioLightKind::Studio);
        let Some(light) = listed.iter().find(|entry| entry.name == name).and_then(|entry| entry.light) else {
            return self.reported_sentence("ERROR", format!("The settings of {name} were not read"));
        };
        let copied = solid_light_values(&light);

        self.note_changed_preferences(copied.keys().map(String::as_str));
        self.preferences_state.window.values.extend(copied);
        self.sent_preferences(&[PreferenceGroup::SolidLights]);
        self.repaint_every_window();
        self.refreshed_areas();

        true
    }
}
