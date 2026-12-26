use super::*;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use melyth_interface::animation_editors::animation_editor_paths::CURSOR_VALUE;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::view_framing::ViewFraming;
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::timeline::timeline_region::TimelineRegion;

impl InterfaceSession {
    pub(super) fn ran_animation_framing(&mut self, operation: &PressedOperation) -> Option<bool> {
        let framing = ViewFraming::of_operator(operation.operator()?)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let framed = match area.typed_region_mut::<TimelineRegion>() {
            Some(timeline) => timeline.frame_timeline(framing),
            None => area.typed_region_mut::<AnimationEditorsRegion>()?.frame_view(framing),
        };

        if framed {
            area.region_mut().forget_painting();
        }

        Some(framed)
    }

    pub(super) fn ran_graph_local_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::GRAPH_LOCAL_VIEW, choice } = operation else {
            return None;
        };

        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let area = self.entry.screen.area_mut(area_id)?;
        let region = area.typed_region_mut::<AnimationEditorsRegion>()?;

        if !region.toggle_local_view(!choice.names(ChoiceWord::NoFrameSelected)) {
            return Some(false);
        }

        area.region_mut().forget_painting();
        self.entry.screen.forget_area_values(area_id);
        self.entry.screen.ask_area(area_id);
        self.refreshed_areas();

        Some(true)
    }

    pub(super) fn ran_file_framing(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator()? != OperatorId::FILE_VIEW_SELECTED {
            return None;
        }

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let framed = area.typed_region_mut::<FileBrowserRegion>()?.frame_selected();

        if framed {
            area.region_mut().forget_painting();
        }

        Some(framed)
    }

    pub(super) fn ran_graph_cursor_snap(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator()? != OperatorId::GRAPH_SNAP_CURSOR_VALUE {
            return None;
        }

        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let region = self.entry.screen.area_mut(area_id)?.typed_region_mut::<AnimationEditorsRegion>()?;
        let editor = region.editor();

        if !editor.uses_values() {
            return Some(false);
        }

        let Some(average) = region.snapshot().average_selected_key_value() else { return Some(true) };

        let area_key = editor_area_key(&self.shown_workspace()?, area_id);
        let shown = ShownValue::Real(f64::from(average));

        apply_animation_editors_property(&mut self.melyth, editor, &area_key, CURSOR_VALUE, (&shown, None));
        self.entry.screen.forget_area_values(area_id);
        self.entry.screen.ask_area(area_id);
        self.refreshed_areas();

        Some(true)
    }
}
