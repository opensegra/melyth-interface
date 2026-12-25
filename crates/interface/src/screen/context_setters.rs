use crate::hit_path::pressed_operation::PressedOperation;
use crate::viewport_chrome::viewport_shading::ViewportShading;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_action_values::video_editing::clip_editor_kinds::ClipEditorMode;

const CONTINUE_OFFLINE: &str = "wm.context_set_boolean.preferences.extensions.use_online_access_handled";
const LARGER_TEXT: &str = "wm.context_cycle_int.space_data.font_size";
const SMALLER_TEXT: &str = "wm.context_cycle_int.space_data.font_size.reverse";
const SEQUENCER_VIEW: &str = "wm.context_toggle_enum.space_data.view_type.sequencer.preview";
const CLIP_MODE: &str = "wm.context_toggle_enum.space_data.mode.tracking.mask";
const SHADING_PREFIX: &str = "wm.context_toggle_enum.space_data.shading.type.";
const RENDER_SLOT: &str = "wm.context_set_int.space_data.image.render_slots.active_index";
const NUMBER_PREFIX: &str = ".value_";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSetter {
    ContinueOffline,
    StepTextSize { smaller: bool },
    ToggleSequencerView,
    ToggleClipMode,
    ToggleShading { from: ViewportShading, to: ViewportShading },
    ShowRenderSlot { index: usize },
}

pub fn toggled_choice<Choice: PartialEq>(shown: &Choice, first: Choice, second: Choice) -> Choice {
    if *shown == second { first } else { second }
}

pub fn toggled_sequencer_view(shown: SequencerViewType) -> SequencerViewType {
    toggled_choice(&shown, SequencerViewType::Sequencer, SequencerViewType::Preview)
}

pub fn toggled_clip_mode(shown: ClipEditorMode) -> ClipEditorMode {
    toggled_choice(&shown, ClipEditorMode::Tracking, ClipEditorMode::Mask)
}

impl ContextSetter {
    pub fn of_operation(operation: &PressedOperation) -> Option<ContextSetter> {
        let names_a_setter = matches!(
            operation.operator()?,
            OperatorId::WM_CONTEXT_SET_BOOLEAN
                | OperatorId::WM_CONTEXT_SET_INT
                | OperatorId::WM_CONTEXT_CYCLE_INT
                | OperatorId::WM_CONTEXT_TOGGLE_ENUM
        );

        if !names_a_setter {
            return None;
        }

        Self::of_control(&operation.control_id())
    }

    fn of_control(control_id: &str) -> Option<ContextSetter> {
        match control_id {
            CONTINUE_OFFLINE => return Some(Self::ContinueOffline),
            LARGER_TEXT => return Some(Self::StepTextSize { smaller: false }),
            SMALLER_TEXT => return Some(Self::StepTextSize { smaller: true }),
            SEQUENCER_VIEW => return Some(Self::ToggleSequencerView),
            CLIP_MODE => return Some(Self::ToggleClipMode),
            _ => {}
        }

        if let Some(kinds) = control_id.strip_prefix(SHADING_PREFIX) {
            let (from, to) = kinds.split_once('.')?;
            let shading_of = |kind: &str| ViewportShading::from_identifier(&kind.to_uppercase());

            return Some(Self::ToggleShading { from: shading_of(from)?, to: shading_of(to)? });
        }

        let number = match control_id.strip_prefix(RENDER_SLOT)? {
            "" => return Some(Self::ShowRenderSlot { index: 0 }),
            number => number.strip_prefix(NUMBER_PREFIX)?,
        };

        Some(Self::ShowRenderSlot { index: number.parse().ok()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recorded_setter_reads_as_its_step() {
        let read = ContextSetter::of_control;

        assert_eq!(read(LARGER_TEXT), Some(ContextSetter::StepTextSize { smaller: false }));
        assert_eq!(read(SMALLER_TEXT), Some(ContextSetter::StepTextSize { smaller: true }));
        assert_eq!(read(RENDER_SLOT), Some(ContextSetter::ShowRenderSlot { index: 0 }));
        assert_eq!(
            read("wm.context_set_int.space_data.image.render_slots.active_index.value_7"),
            Some(ContextSetter::ShowRenderSlot { index: 7 })
        );
        assert_eq!(
            read("wm.context_toggle_enum.space_data.shading.type.wireframe.solid"),
            Some(ContextSetter::ToggleShading { from: ViewportShading::Wireframe, to: ViewportShading::Solid })
        );
        assert_eq!(read("wm.context_set_int.scene.sequence_editor.overlay_frame"), None);
    }

    #[test]
    fn a_toggle_takes_the_second_choice_unless_it_is_shown() {
        assert_eq!(toggled_sequencer_view(SequencerViewType::Sequencer), SequencerViewType::Preview);
        assert_eq!(toggled_sequencer_view(SequencerViewType::SequencerPreview), SequencerViewType::Preview);
        assert_eq!(toggled_sequencer_view(SequencerViewType::Preview), SequencerViewType::Sequencer);
        assert_eq!(toggled_clip_mode(ClipEditorMode::Mask), ClipEditorMode::Tracking);
    }
}
