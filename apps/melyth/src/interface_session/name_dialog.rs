use super::*;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_interface::popup::name_dialog_form::{NameDialogAnswer, name_dialog_form, typed_dialog_name};
use melyth_interface::popup::popup_reply::StackReply;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NamedThing {
    KeymapPreset,
    StudioLight,
    PoseAsset,
    StripChannel { channel: u32 },
}

pub(super) struct NameDialog {
    popup: PopupId,
    name: String,
    thing: NamedThing,
}

impl NamedThing {
    fn title(self) -> &'static str {
        match self {
            Self::KeymapPreset => "Add Custom Keymap Configuration",
            Self::StudioLight => "Save Custom Studio Light",
            Self::PoseAsset => "Create Pose Asset",
            Self::StripChannel { .. } => "Rename Channel",
        }
    }

    fn first_name(self) -> &'static str {
        match self {
            Self::KeymapPreset => "New Preset",
            Self::StudioLight => "StudioLight",
            Self::PoseAsset => "Pose",
            Self::StripChannel { .. } => "Channel",
        }
    }
}

impl InterfaceSession {
    pub(super) fn opened_name_dialog(&mut self, thing: NamedThing) -> bool {
        self.opened_name_dialog_for(thing, thing.first_name())
    }

    pub(super) fn opened_name_dialog_for(&mut self, thing: NamedThing, first_name: &str) -> bool {
        self.closed_popups();

        let bounds = self.entry.screen.bounds();
        let content = PopupContent::Form(name_dialog_form(thing.title(), first_name));
        let spec = centred_popup_spec(bounds.width, bounds.height, content);
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.name_dialog = Some(NameDialog { popup, name: first_name.to_owned(), thing });

        true
    }

    pub(super) fn answered_name_dialog(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.name_dialog.take() else { return false };
        let mut answer = None;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            dialog.name = typed_dialog_name(&choice.control_id, &choice.picked).unwrap_or(dialog.name);
            answer = answer.or(NameDialogAnswer::of_control(&choice.control_id));
        }

        if answer.is_none() && !reply.closed.contains(&dialog.popup) {
            self.dialogs.name_dialog = Some(dialog);

            return false;
        }

        self.repaint_every_region();
        if answer == Some(NameDialogAnswer::Accept) {
            match dialog.thing {
                NamedThing::KeymapPreset => self.added_keymap_preset(dialog.name),
                NamedThing::StudioLight => self.saved_studio_light(dialog.name),
                NamedThing::PoseAsset => self.created_pose_asset(dialog.name),
                NamedThing::StripChannel { channel } => self.renamed_strip_channel(channel, dialog.name),
            };
        }

        true
    }
}
