use super::*;
use std::path::Path;

use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::sequencer::strip::StripColorTag;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_action_values::ModifierCopyType;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::region::path_key_quoting::quoted;
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::region::strip_tab_reading::{active_strip_of, read_property};
use melyth_interface::text_editors::info_log::InfoReportKind;

use crate::interface_session::name_dialog::NamedThing;

const STRIP_CHOICE: &str = "strip";
const MOST_NUMBERED_NAMES: u32 = 999;

fn color_tag_of(choice: Option<&str>) -> Option<StripColorTag> {
    let Some(choice) = choice else { return Some(StripColorTag::None) };

    Some(match choice {
        "none" => StripColorTag::None,
        "color_01" => StripColorTag::Color01,
        "color_02" => StripColorTag::Color02,
        "color_03" => StripColorTag::Color03,
        "color_04" => StripColorTag::Color04,
        "color_05" => StripColorTag::Color05,
        "color_06" => StripColorTag::Color06,
        "color_07" => StripColorTag::Color07,
        "color_08" => StripColorTag::Color08,
        "color_09" => StripColorTag::Color09,
        _ => return None,
    })
}

fn opened_sound_name(engine: &dyn SnapshotReads, path: &Path) -> Option<String> {
    let file = path.file_name()?.to_str()?;
    let filepath_of = |name: &str| read_property(engine, &format!("sounds[\"{}\"].filepath", quoted(name)));
    let names = std::iter::once(file.to_owned()).chain((1..=MOST_NUMBERED_NAMES).map(|n| format!("{file}.{n:03}")));

    names
        .map_while(|name| filepath_of(&name).map(|filepath| (name, filepath)))
        .filter(|(_, filepath)| matches!(filepath, PropertyValue::Text(shown) if Path::new(shown) == path))
        .last()
        .map(|(name, _)| name)
}

impl InterfaceSession {
    pub(super) fn ran_strip_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::SEQUENCER_STRIP_COLOR_TAG_SET => {
                let color = color_tag_of(choice.first_name())?;

                Some(self.applied_strip_action(SequencerAction::StripColorTagSet { color: Some(color) }))
            }
            OperatorId::SEQUENCER_STRIP_MODIFIER_ADD => {
                let kind = choice.first_name()?.to_ascii_uppercase();

                Some(self.applied_strip_action(SequencerAction::StripModifierAdd { kind }))
            }
            OperatorId::SEQUENCER_STRIP_MODIFIER_COPY => {
                let kind = match choice.first_name()? {
                    "append" => ModifierCopyType::Append,
                    _ => ModifierCopyType::Replace,
                };

                Some(self.applied_strip_action(SequencerAction::StripModifierCopy { kind: Some(kind), modifier: None }))
            }
            OperatorId::SOUND_OPEN => {
                let snapshot = self.melyth.engine.published_snapshot();
                let strip = active_strip_of(&*snapshot).map(|strip| strip.name.clone());

                self.dialogs.sound_open_strip = strip.filter(|_| choice.first_name() == Some(STRIP_CHOICE));

                None
            }
            _ => None,
        }
    }

    pub(super) fn ran_channel_rename(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::MediaEditor(MediaEditorOperator::RenameChannel { channel, name }) = operation else {
            return None;
        };

        Some(self.opened_name_dialog_for(NamedThing::StripChannel { channel: *channel }, name))
    }

    pub(super) fn renamed_strip_channel(&mut self, channel: u32, name: String) -> bool {
        self.applied_strip_action(SequencerAction::RenameChannel { channel: channel as i32, name })
    }

    fn applied_strip_action(&mut self, action: SequencerAction) -> bool {
        self.applied_reported_action(Action::Sequencer(action))
    }

    pub(super) fn applied_reported_action(&mut self, action: Action) -> bool {
        let applied = self.melyth.engine.start_or_apply_action(action);

        if let Err(error) = &applied {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &error.to_string());
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        applied.is_ok()
    }

    pub(super) fn gave_opened_sound_to_strip(&mut self, file: &str) {
        let Some(strip) = self.dialogs.sound_open_strip.take() else { return };

        let snapshot = self.melyth.engine.published_snapshot();
        let Some(sound) = opened_sound_name(&*snapshot, Path::new(file)) else { return };

        let pointer = format!("scene.sequence_editor.strips_all[\"{}\"].sound", quoted(&strip));

        if let Some(action) = property_action_of(&*snapshot, &pointer, &ShownValue::Text(sound), None) {
            self.applied_reported_action(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_color_rows_name_their_tag() {
        assert_eq!(color_tag_of(None), Some(StripColorTag::None));
        assert_eq!(color_tag_of(Some("color_07")), Some(StripColorTag::Color07));
        assert_eq!(color_tag_of(Some("color_10")), None);
    }
}
