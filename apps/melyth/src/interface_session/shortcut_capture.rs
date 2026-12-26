use super::*;
use melyth_actions::keymap::shortcut::Shortcut;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::shortcut_edit::SHORTCUT_ICON;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;

use crate::host_keymap::bound_key_of;
use crate::interface_session::preferences_file::SHORTCUTS_PATH;

pub(super) fn centred_popup_spec(width_points: f32, height_points: f32, content: PopupContent) -> PopupSpec {
    PopupSpec {
        anchor: SpecRect { x: 0.5 * width_points, y: 0.5 * height_points, width: 0.0, height: 0.0 },
        confine: SpecRect { x: 0.0, y: 0.0, width: width_points, height: height_points },
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content,
    }
}

impl InterfaceSession {
    pub(super) fn began_shortcut_edit(&mut self, choice: &MenuChoice) -> bool {
        let MenuChoice::Region(PressedOperation::Shortcut(edit)) = choice else { return false };

        if let ShortcutEdit::Remove { binding } = edit {
            self.applied_shortcut_edit(edit, binding.shortcut.clone());

            return true;
        }

        let prompt_report = TextBubbleSpec {
            lines: edit.key_prompt_lines().map(str::to_owned).to_vec(),
            icon: Some(SHORTCUT_ICON.to_owned()),
            icon_tint: None,
            max_width_points: None,
        };
        let Some(prompt) = self.opened_centred_report(prompt_report) else { return true };

        self.capturing_shortcut = Some((edit.clone(), prompt));

        true
    }

    pub(super) fn responded_shortcut_capture(&mut self, event: &RegionEvent) -> bool {
        let Some((edit, prompt)) = self.capturing_shortcut.take() else { return false };

        match event {
            RegionEvent::KeyPressed { key, modifiers } => {
                self.closed_shortcut_prompt(prompt);

                if key != ESCAPE_KEY {
                    let pressed = Shortcut::pressed(&bound_key_of(key), modifier_flags_of(*modifiers));

                    self.applied_shortcut_edit(&edit, pressed);
                }
            }
            RegionEvent::PointerPressed { .. } => self.closed_shortcut_prompt(prompt),
            RegionEvent::TextTyped { .. } => self.capturing_shortcut = Some((edit, prompt)),
            _ => {
                self.capturing_shortcut = Some((edit, prompt));

                return false;
            }
        }

        true
    }

    fn applied_shortcut_edit(&mut self, edit: &ShortcutEdit, pressed: Shortcut) {
        let Err(clash) = edit.applied(pressed) else {
            self.note_changed_preferences(std::iter::once(SHORTCUTS_PATH));
            self.repaint_every_window();
            self.refreshed_areas();

            return;
        };

        let refusal = TextBubbleSpec {
            lines: vec![clash.message()],
            icon: Some("ERROR".to_owned()),
            icon_tint: None,
            max_width_points: None,
        };

        self.opened_centred_report(refusal);
    }

    pub(super) fn opened_centred_report(&mut self, report: TextBubbleSpec) -> Option<PopupId> {
        let bounds = self.entry.screen.bounds();
        let spec = centred_popup_spec(bounds.width, bounds.height, PopupContent::Report(report));
        let (id, reply) = self.popups.open(spec, &mut self.atlas).ok()?;

        self.dismissed_popup_openers(&reply);

        Some(id)
    }

    fn closed_shortcut_prompt(&mut self, prompt: PopupId) {
        let reply = self.popups.close(prompt);

        self.dismissed_popup_openers(&reply);
        self.repaint_every_region();
    }
}
