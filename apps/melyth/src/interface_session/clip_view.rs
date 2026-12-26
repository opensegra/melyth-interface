use super::*;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::mask_overlay::mask_transform_modal::MaskModalKind;
use melyth_interface::media_editors::clip_view_navigation::ClipViewNavigation;
use melyth_interface::media_editors::media_editor_region::clip_canvas_presses::CanvasAnswer;
use melyth_interface::region::annotation_canvas::annotate_mode_of;
use melyth_interface::screen::melyth_screen_operator::{OperatorEventOutcome, operator_area_of_screen};
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;

const ZOOM_TOLERANCE: f32 = 1e-4;

impl InterfaceSession {
    pub(super) fn ran_canvas_annotation(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::GPENCIL_ANNOTATE, choice } = operation else {
            return None;
        };

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let media = area.typed_region_mut::<MediaPartRegion>()?;

        Some(media.region.arm_annotation(annotate_mode_of(choice)))
    }

    pub(super) fn ran_clip_mask_transform(&mut self, operation: &PressedOperation) -> Option<bool> {
        let kind = MaskModalKind::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;

        area.typed_region_mut::<MediaPartRegion>()?.region.start_canvas_transform(kind)
    }

    fn operated_media(&mut self) -> Option<&mut MediaPartRegion> {
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;

        area.typed_region_mut::<MediaPartRegion>()
    }

    pub(super) fn clip_canvas_holds_keys(&mut self) -> bool {
        self.operated_media().is_some_and(|media| media.region.holds_keys())
    }

    pub(super) fn matched_clip_picking(&mut self) {
        let Some(shown) = self.operated_media().and_then(|media| media.region.clip_pick_view()) else { return };

        let snapshot = self.melyth.engine.published_snapshot();
        let editor = snapshot.clip_editor();
        let held = editor.marker_display;
        let zoom = editor.view.zoom;
        let display = shown.display;
        let matches_display = held.show_marker_pattern == display.show_marker_pattern
            && held.show_marker_search == display.show_marker_search
            && held.hide_disabled == display.hides_disabled;

        if !matches_display {
            self.applied_setter_action(Action::Clip(ClipAction::MarkerDisplaySet {
                show_marker_pattern: Some(display.show_marker_pattern),
                show_marker_search: Some(display.show_marker_search),
                hide_disabled: Some(display.hides_disabled),
            }));
        }
        if let Some(ratio) = shown.points_per_pixel.filter(|ratio| (ratio - zoom).abs() > ZOOM_TOLERANCE * zoom) {
            self.applied_setter_action(Action::Clip(ClipAction::ViewZoomRatio { ratio: Some(ratio) }));
        }
    }

    pub(super) fn clip_canvas_outcome(&mut self, operation: &PressedOperation) -> Option<OperatorEventOutcome> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let answer = area.typed_region_mut::<MediaPartRegion>()?.region.answer_clip_operator(*operator, choice)?;

        area.region_mut().forget_painting();

        Some(match answer {
            CanvasAnswer::PassedOn => OperatorEventOutcome::PassedThrough,
            CanvasAnswer::Taken => OperatorEventOutcome::Finished,
            CanvasAnswer::Applied { actions, passes_on } => {
                for action in actions {
                    self.applied_setter_action(action);
                }

                self.refreshed_areas();

                if passes_on { OperatorEventOutcome::PassedThrough } else { OperatorEventOutcome::Finished }
            }
        })
    }

    pub(super) fn ran_clip_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let navigation = ClipViewNavigation::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let navigated = area.typed_region_mut::<MediaPartRegion>()?.region.navigate_clip_view(navigation);

        if navigated {
            area.region_mut().forget_painting();
        }

        Some(navigated)
    }
}
