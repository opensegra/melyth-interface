use super::*;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_script::extension_action::ExtensionAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::apply_media_editor_operator;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::melyth_media_editors_snapshot::sequencer_view_type_of;
use melyth_interface::screen::context_setters::{
    ContextSetter, toggled_choice, toggled_clip_mode, toggled_sequencer_view,
};
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::text_editors::console_region::ConsoleRegion;
use melyth_interface::text_editors::text_editor_region::TextEditorRegion;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::chrome_shading_of;
use melyth_interface::viewport_chrome::viewport_shading::ViewportShading;

const TEXT_SIZE_STEP_POINTS: f32 = 1.0;

impl InterfaceSession {
    pub(super) fn ran_context_setter(&mut self, operation: &PressedOperation) -> Option<bool> {
        let ran = match ContextSetter::of_operation(operation)? {
            ContextSetter::ContinueOffline => {
                self.applied_setter_action(Action::Extension(ExtensionAction::UserprefContinueOffline))
            }
            ContextSetter::StepTextSize { smaller } => {
                return Some(self.stepped_text_size(if smaller {
                    -TEXT_SIZE_STEP_POINTS
                } else {
                    TEXT_SIZE_STEP_POINTS
                }));
            }
            ContextSetter::ToggleSequencerView => {
                let view_type =
                    toggled_sequencer_view(sequencer_view_type_of(&*self.melyth.engine.published_snapshot()));

                self.applied_sequencer_view(MediaEditorOperator::SetViewType { view_type })
            }
            ContextSetter::ToggleClipMode => {
                let mode = toggled_clip_mode(self.melyth.engine.published_snapshot().clip_editor().mode);

                self.applied_setter_action(Action::Clip(ClipAction::ModeSet { mode: Some(mode) }))
            }
            ContextSetter::ToggleShading { from, to } => return Some(self.toggled_shading(from, to)),
            ContextSetter::ShowRenderSlot { index } => {
                self.applied_setter_action(Action::Interface(InterfaceAction::SetRenderSlot { index, name: None }))
            }
        };

        if ran {
            self.refreshed_areas();
        }

        Some(ran)
    }

    pub(super) fn applied_setter_action(&mut self, action: Action) -> bool {
        let applied = self.melyth.engine.start_or_apply_action(action).is_ok();

        if applied {
            self.melyth.note_unpublished_change();
        }

        applied
    }

    pub(super) fn finished_setter_action(&mut self, action: Action) -> bool {
        let performed = self.melyth.engine.start_or_apply_action(action).ok().flatten();
        let finished = performed.is_some_and(|performed| performed.is_finished());

        if finished {
            self.melyth.note_unpublished_change();
        }

        finished
    }

    fn applied_sequencer_view(&mut self, operator: MediaEditorOperator) -> bool {
        let applied = apply_media_editor_operator(&mut self.melyth, operator);

        if applied {
            self.melyth.note_unpublished_change();
        }

        applied
    }

    fn stepped_text_size(&mut self, steps_points: f32) -> bool {
        let Some(area) = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))
        else {
            return false;
        };

        let stepped = if let Some(editor) = area.typed_region_mut::<TextEditorRegion>() {
            editor.stepped_text_size(steps_points)
        } else if let Some(console) = area.typed_region_mut::<ConsoleRegion>() {
            console.stepped_text_size(steps_points)
        } else {
            return false;
        };

        if stepped {
            area.region_mut().forget_painting();
        }

        stepped
    }

    fn toggled_shading(&mut self, from: ViewportShading, to: ViewportShading) -> bool {
        let area = operator_area_of_screen(&self.entry.screen);
        let shown = self
            .entry
            .screen
            .every_shown_area()
            .find(|shown| Some(shown.id) == area)
            .and_then(|shown| shown.bound_view)
            .and_then(|view| self.melyth.views.get(&view))
            .map(|view| chrome_shading_of(view.chosen_shading.kind));
        let Some(shown) = shown else { return false };
        let shading = toggled_choice(&shown, from, to);

        self.run_operator(&PressedOperation::Chrome(ChromeCommand::SetShading { shading }))
    }
}
