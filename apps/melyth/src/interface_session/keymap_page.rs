use super::*;
use std::path::Path;

use crate::interface_session::preferences_file::SHORTCUTS_PATH;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_actions::interface::PresetAction;
use melyth_actions::keymap::keymap_binding::{BlenderKeymap, KeymapBinding, KeymapPreferences};
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_actions::keymap_requests::keyconfig_presets::KeyconfigPresetStore;
use melyth_actions::keymap_requests::keymap_conflicts::{conflict_sentence, keymap_conflicts};
use melyth_actions::keymap_requests::keymap_file::KeymapFile;
use melyth_actions::operator_ids::Action;
use melyth_actions::operator_names::shell_operator_confirmations::ShellOperatorConfirmation;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::keymap_rows::{KEYMAP_ACTIVE_PREFIX, KEYMAP_PREFERENCE_PREFIX, KEYMAP_PRESET_PATH};
use melyth_interface::popup::keymap_preset_form::{KeymapPresetAnswer, keymap_preset_form, typed_preset_name};
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::view_state::media_file_operation::MediaFileOperation;
use melyth_json_edge::json_files::{read_json_file, write_json_file};

const NEW_PRESET_NAME: &str = "New Preset";
const REMOVE_PROMPT: &str = "Remove Keymap Configuration";
const REMOVE_ACTION: &str = "Delete";
const EVERY_KEYMAP: &str = "all";
const KEYMAP_EXTENSION: &str = "json";

pub(super) struct KeymapPresetDialog {
    popup: PopupId,
    name: String,
}

pub(super) fn keymap_preset_confirmation(operator: OperatorId) -> Option<ShellOperatorConfirmation> {
    if operator != OperatorId::WM_KEYCONFIG_PRESET_REMOVE {
        return None;
    }

    let active = HeldKeymap::active_preset();

    (!KeyconfigPresetStore::is_built_in(&active)).then(|| ShellOperatorConfirmation {
        prompt: REMOVE_PROMPT.to_owned(),
        message: Some(active),
        action: REMOVE_ACTION.to_owned(),
    })
}

fn listed_binding(keymap: &BlenderKeymap, identity: &str) -> Option<KeymapBinding> {
    keymap.listed().into_iter().find(|binding| binding.identity() == identity)
}

fn restore_bindings(keymap: &mut BlenderKeymap, restored: &str) {
    let changed: Vec<KeymapBinding> = keymap
        .listed()
        .into_iter()
        .filter(|binding| binding.keymap == restored)
        .filter(|binding| keymap.is_added(binding) || keymap.override_of(binding).is_some())
        .collect();

    for binding in &changed {
        keymap.restore(binding);
    }
}

fn choose_setting(id: &str, chosen: &ShownValue) {
    let Some(preference) = KeymapPreferences::all().iter().find(|preference| preference.id == id) else { return };
    let choice = match chosen {
        ShownValue::Flag(on) => on.to_string(),
        ShownValue::Choice(choice) | ShownValue::Text(choice) => choice.clone(),
        _ => return,
    };

    HeldKeymap::change_choices(|keymap| KeymapPreferences::set(&choice, preference, keymap));
}

fn switch_binding(identity: &str, active: bool) {
    HeldKeymap::change_overrides(|keymap| {
        let Some(binding) = listed_binding(keymap, identity) else { return };

        if active {
            keymap.restore(&binding);
        } else {
            keymap.remove(&binding);
        }
    });
}

fn preset_name_of(path: &str) -> String {
    Path::new(path).file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default()
}

impl InterfaceSession {
    pub fn load_saved_keymap_presets(&mut self) {
        HeldKeymap::load_presets(self.user_state.keymap_presets.clone());
    }

    fn kept_keymap_presets(&mut self) {
        self.user_state.keymap_presets = HeldKeymap::preset_store();
        self.wrote_user_state();
    }

    fn note_changed_keymap(&mut self) -> bool {
        self.note_changed_preferences(std::iter::once(SHORTCUTS_PATH));
        self.repaint_every_window();
        self.refreshed_areas();

        true
    }

    fn reported_keymap(&mut self, icon: &str, sentence: String) -> bool {
        self.opened_centred_report(TextBubbleSpec {
            lines: vec![sentence],
            icon: Some(icon.to_owned()),
            icon_tint: None,
            max_width_points: None,
        })
        .is_some()
    }

    fn changed_presets(&mut self, change: PresetAction) -> bool {
        if let Err(refusal) = self.melyth.engine.apply_action(Action::Preset(change)) {
            return self.reported_keymap("ERROR", refusal.to_string());
        }

        self.melyth.note_unpublished_change();
        self.kept_keymap_presets();

        self.note_changed_keymap()
    }

    pub(super) fn changed_keymap_setting(&mut self, entry: &PreferenceSet) -> bool {
        if entry.path == KEYMAP_PRESET_PATH {
            if let ShownValue::Choice(name) | ShownValue::Text(name) = &entry.value {
                HeldKeymap::choose_preset(name);
            }
        } else if let Some(id) = entry.path.strip_prefix(KEYMAP_PREFERENCE_PREFIX) {
            choose_setting(id, &entry.value);
        } else if let Some(identity) = entry.path.strip_prefix(KEYMAP_ACTIVE_PREFIX) {
            switch_binding(identity, entry.value == ShownValue::Flag(true));
        } else {
            return false;
        }

        self.note_changed_preferences(std::iter::once(SHORTCUTS_PATH));

        true
    }

    fn opened_keymap_preset_dialog(&mut self) -> bool {
        self.closed_popups();

        let bounds = self.entry.screen.bounds();
        let content = PopupContent::Form(keymap_preset_form(NEW_PRESET_NAME));
        let spec = centred_popup_spec(bounds.width, bounds.height, content);
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.keymap_preset = Some(KeymapPresetDialog { popup, name: NEW_PRESET_NAME.to_owned() });

        true
    }

    pub(super) fn answered_keymap_preset(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.keymap_preset.take() else { return false };
        let mut answer = None;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            dialog.name = typed_preset_name(&choice.control_id, &choice.picked).unwrap_or(dialog.name);
            answer = answer.or(KeymapPresetAnswer::of_control(&choice.control_id));
        }

        if answer.is_none() && !reply.closed.contains(&dialog.popup) {
            self.dialogs.keymap_preset = Some(dialog);

            return false;
        }

        self.repaint_every_region();
        if answer == Some(KeymapPresetAnswer::Add) {
            self.changed_presets(PresetAction::AddKeyconfigPreset { name: dialog.name });
        }

        true
    }

    pub(super) fn ran_keymap_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };
        let named = choice.text();

        match *operator {
            OperatorId::WM_KEYCONFIG_PRESET_ADD if named.is_empty() => Some(self.opened_keymap_preset_dialog()),
            OperatorId::WM_KEYCONFIG_PRESET_ADD => {
                Some(self.changed_presets(PresetAction::AddKeyconfigPreset { name: named }))
            }
            OperatorId::WM_KEYCONFIG_PRESET_REMOVE => {
                let name = if named.is_empty() { HeldKeymap::active_preset() } else { named };

                Some(self.changed_presets(PresetAction::RemoveKeyconfigPreset { name }))
            }
            OperatorId::PREFERENCES_KEYMAP_RESTORE => {
                HeldKeymap::change_overrides(|keymap| match named.as_str() {
                    EVERY_KEYMAP => keymap.reset_all(),
                    restored => restore_bindings(keymap, restored),
                });

                Some(self.note_changed_keymap())
            }
            OperatorId::PREFERENCES_KEYITEM_RESTORE | OperatorId::PREFERENCES_KEYITEM_REMOVE => {
                switch_binding(&named, *operator == OperatorId::PREFERENCES_KEYITEM_RESTORE);

                Some(self.note_changed_keymap())
            }
            OperatorId::PREFERENCES_KEYCONFIG_TEST => {
                let sentence = HeldKeymap::read(|keymap| conflict_sentence(&keymap_conflicts(keymap)));

                Some(self.reported_keymap("INFO", sentence))
            }
            _ => None,
        }
    }

    pub(super) fn ran_keymap_file(&mut self, media: &MediaFileOperation, path: &str) {
        match media {
            MediaFileOperation::ImportKeymap => self.imported_keymap(path),
            MediaFileOperation::ExportKeymap => self.exported_keymap(path),
            _ => {}
        }
    }

    fn imported_keymap(&mut self, path: &str) {
        let read = match read_json_file::<KeymapFile>(Path::new(path)) {
            Ok(read) => read,
            Err(error) => {
                self.reported_keymap("ERROR", format!("The keymap was not read: {error}"));

                return;
            }
        };

        if let Err(refusal) = HeldKeymap::import_preset(&preset_name_of(path), &read) {
            self.reported_keymap("ERROR", refusal.to_string());

            return;
        }

        self.kept_keymap_presets();
        self.note_changed_keymap();
    }

    fn exported_keymap(&mut self, path: &str) {
        let written = Path::new(path).with_extension(KEYMAP_EXTENSION);

        if let Err(error) = write_json_file(&written, &HeldKeymap::exported_file()) {
            self.reported_keymap("ERROR", format!("The keymap was not written: {error}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use melyth_actions::keymap::keymap_binding::KeymapChoices;
    use melyth_actions::keymap::shortcut::{ModifierFlags, Shortcut};

    use super::*;

    #[test]
    fn restoring_a_keymap_leaves_the_other_keymaps_changed() {
        let mut keymap = BlenderKeymap::loaded(&BTreeMap::new(), KeymapChoices::default()).0;
        let first_of = |keymap: &BlenderKeymap, named: &str| {
            let found = keymap.listed().into_iter().find(|binding| binding.keymap == named);

            found.unwrap_or_else(|| panic!("{named} has keys"))
        };
        let (window, mesh) = (first_of(&keymap, "Window"), first_of(&keymap, "Mesh"));
        let modifiers = ModifierFlags::CONTROL.union(ModifierFlags::OPTION).union(ModifierFlags::SHIFT);
        let operator = OperatorId::VIEW3D_TOGGLE_XRAY.idname();
        let added = keymap.add(operator, "Toggle X-Ray", "Window", Shortcut::pressed("j", modifiers));

        assert_eq!(added, Ok(()));

        keymap.remove(&window);
        keymap.remove(&mesh);
        restore_bindings(&mut keymap, "Window");

        assert!(keymap.override_of(&window).is_none());
        assert!(keymap.override_of(&mesh).is_some());
        assert!(keymap.added_bindings().is_empty());
    }

    #[test]
    fn a_keymap_file_names_its_preset() {
        assert_eq!(preset_name_of("/work/My Keys.json"), "My Keys");
        assert_eq!(preset_name_of(""), "");
    }
}
