use super::*;
use melyth_actions::interface::PresetAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_interface::panels::preset_lists::preset_list_of;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::popup::preset_form::{PresetDraft, PresetPick, preset_form, refusal_text};

pub(super) struct PresetPopover {
    popup: PopupId,
    panel: String,
    anchor: SpecRect,
    draft: PresetDraft,
}

fn preset_panel_named(operation: &PressedOperation) -> Option<&str> {
    match operation {
        PressedOperation::Menu { menu: panel } | PressedOperation::Popover { panel } => {
            preset_list_of(panel).map(|_| panel.as_str())
        }
        _ => None,
    }
}

impl InterfaceSession {
    pub fn load_saved_presets(&mut self) {
        if let Some(saved) = &self.user_state.saved_presets {
            self.melyth.engine.load_saved_presets(saved);
        }
    }

    pub(super) fn ran_preset_popover(&mut self, operation: &PressedOperation) -> Option<bool> {
        let panel = preset_panel_named(operation)?;

        self.closed_popups();

        Some(self.opened_preset_popover(panel, self.popover_anchor(), PresetDraft::default()))
    }

    fn opened_preset_popover(&mut self, panel: &str, anchor: SpecRect, draft: PresetDraft) -> bool {
        let Some(list) = preset_list_of(panel) else { return false };
        let saved = self.melyth.engine.published_snapshot().saved_presets(panel);
        let engine = &mut self.melyth.engine;
        let form = preset_form(panel, list, &saved, &draft, &mut |key| engine.preset_applies(key));
        let bounds = self.entry.screen.bounds();
        let spec = PopupSpec {
            anchor,
            confine: SpecRect { x: 0.0, y: 0.0, width: bounds.width, height: bounds.height },
            placement: PopupPlacement::BelowAnchor,
            opened_seconds: 0.0,
            closes_on_leave: false,
            anchor_shows_text: false,
            content: PopupContent::Form(form),
        };
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.preset_popover = Some(PresetPopover { popup, panel: panel.to_owned(), anchor, draft });

        true
    }

    fn applied_preset(&mut self, key: &str) {
        if self.melyth.engine.apply_preset(key) {
            self.melyth.note_unpublished_change();
            self.refreshed_areas();
        }
    }

    fn changed_saved_presets(&mut self, change: PresetAction) -> Option<&'static str> {
        match self.melyth.engine.apply_action(Action::Preset(change)) {
            Ok(_) => {
                self.melyth.note_unpublished_change();
                self.user_state.saved_presets = self.melyth.engine.saved_presets_text();
                self.wrote_user_state();

                None
            }
            Err(EngineSessionError::Refused { kind }) => Some(refusal_text(kind)),
            Err(EngineSessionError::ContractMismatch { .. }) => Some(refusal_text("")),
        }
    }

    pub(super) fn answered_preset_popover(&mut self, reply: &StackReply) -> bool {
        let Some(mut popover) = self.dialogs.preset_popover.take() else { return false };
        let picks: Vec<PresetPick> = reply
            .choices
            .iter()
            .filter(|choice| choice.popup == popover.popup)
            .filter_map(|choice| PresetPick::of_pick(&choice.control_id, &choice.picked))
            .collect();
        let mut redraws = false;

        for pick in picks {
            let panel = popover.panel.clone();

            match pick {
                PresetPick::Name(name) => popover.draft.name = name,
                PresetPick::Apply { key } => self.applied_preset(&key),
                PresetPick::Remove { name } => {
                    popover.draft.refused = self.changed_saved_presets(PresetAction::RemovePreset { panel, name });
                    redraws = true;
                }
                PresetPick::Add => {
                    let name = popover.draft.name.clone();
                    let refused = self.changed_saved_presets(PresetAction::AddPreset { panel, name });

                    popover.draft = match refused {
                        Some(_) => PresetDraft { refused, ..popover.draft },
                        None => PresetDraft::default(),
                    };
                    redraws = true;
                }
            }
        }

        if reply.closed.contains(&popover.popup) {
            self.repaint_every_region();

            return true;
        }

        if !redraws {
            self.dialogs.preset_popover = Some(popover);

            return false;
        }

        self.popups.close(popover.popup);
        self.repaint_every_region();
        self.opened_preset_popover(&popover.panel, popover.anchor, popover.draft);

        true
    }
}
