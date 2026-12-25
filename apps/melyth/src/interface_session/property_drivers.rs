use super::*;
use crate::interface_session::batch_rename::shows_the_same_rows;
use melyth_actions::operator_ids::Action;
use melyth_actions_core::action_performed::caller_answer::CallerAnswer;
use melyth_actions_core::action_performed::performed::Performed;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::driver_popover_form::{
    SHOW_DRIVERS_EDITOR_KEY, driver_popover_form, driver_popover_plan,
};
use melyth_interface::operations::property_animation::PropertyAnimation;
use melyth_interface::popup::form_rows::FormSpec;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::region::property_curves::{CurveSpan, driver_reference_of, property_animation_action};

pub(super) struct DriverPopover {
    popup: PopupId,
    path: String,
    anchor: SpecRect,
    shown: FormSpec,
}

impl InterfaceSession {
    pub(super) fn ran_property_animation(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::PropertyAnimation { path, edit } = operation else { return None };
        let applied = self.applied_property_animation(path, *edit);

        Some(match edit {
            PropertyAnimation::AddDriver | PropertyAnimation::EditDriver => {
                self.closed_popups();

                self.opened_driver_popover(path, self.popover_anchor())
            }
            PropertyAnimation::ViewInGraphEditor { .. } => {
                let answer = applied.as_ref().and_then(Performed::answer);

                answer.is_some_and(|range| self.framed_graph_editors(range))
            }
            _ => applied.is_some(),
        })
    }

    fn applied_property_animation(&mut self, path: &str, edit: PropertyAnimation) -> Option<Performed> {
        let action = property_animation_action(path, edit)?;
        let performed = self.melyth.engine.start_or_apply_action(Action::Animation(action)).ok()?;

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        performed
    }

    fn framed_graph_editors(&mut self, answer: &CallerAnswer) -> bool {
        let CallerAnswer::CurveRange { frames, values } = *answer else { return false };

        let span = CurveSpan { frames, values };
        let areas: Vec<i64> = self.entry.screen.every_shown_area().map(|area| area.id).collect();
        let mut framed = false;

        for area_id in areas {
            let Some(area) = self.entry.screen.area_mut(area_id) else { continue };
            let Some(region) = area.typed_region_mut::<AnimationEditorsRegion>() else { continue };

            if region.frame_curve_span(span) {
                area.region_mut().forget_painting();
                framed = true;
            }
        }

        framed
    }

    pub(super) fn popover_anchor(&self) -> SpecRect {
        let bounds = self.entry.screen.bounds();
        let (x, y) =
            self.last_pointer_point.map_or((0.5 * bounds.width, 0.5 * bounds.height), |point| (point.x, point.y));

        SpecRect { x, y, width: 0.0, height: 0.0 }
    }

    fn driver_form(&mut self, path: &str) -> Option<FormSpec> {
        let snapshot = self.melyth.engine.published_snapshot();
        let reference = driver_reference_of(&*snapshot, path)?;

        driver_popover_form(&*snapshot, path, &reference)
    }

    fn opened_driver_popover(&mut self, path: &str, anchor: SpecRect) -> bool {
        let Some(shown) = self.driver_form(path) else { return false };
        let bounds = self.entry.screen.bounds();
        let spec = PopupSpec {
            anchor,
            confine: SpecRect { x: 0.0, y: 0.0, width: bounds.width, height: bounds.height },
            placement: PopupPlacement::BelowAnchor,
            opened_seconds: 0.0,
            closes_on_leave: false,
            anchor_shows_text: false,
            content: PopupContent::Form(shown.clone()),
        };
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.driver_popover = Some(DriverPopover { popup, path: path.to_owned(), anchor, shown });

        true
    }

    fn edited_driver(&mut self, path: &str, control_id: &str, picked: &PickedValue) -> bool {
        let snapshot = self.melyth.engine.published_snapshot();
        let plan = driver_reference_of(&*snapshot, path)
            .and_then(|reference| driver_popover_plan(&*snapshot, &reference, control_id, picked));

        if !plan.is_some_and(|plan| self.melyth.engine.perform_press_plan(plan)) {
            return false;
        }

        self.melyth.note_unpublished_change();

        true
    }

    pub(super) fn answered_driver_popover(&mut self, reply: &StackReply) -> bool {
        let Some(popover) = self.dialogs.driver_popover.take() else { return false };
        let mut edited = false;
        let mut shows_editor = false;

        for choice in reply.choices.iter().filter(|choice| choice.popup == popover.popup) {
            shows_editor |= choice.control_id == SHOW_DRIVERS_EDITOR_KEY;
            edited |= self.edited_driver(&popover.path, &choice.control_id, &choice.picked);
        }

        if edited {
            self.refreshed_areas();
        }

        if shows_editor || reply.closed.contains(&popover.popup) {
            self.repaint_every_region();

            if shows_editor {
                self.run_operator(&PressedOperation::of_operator(OperatorId::SCREEN_DRIVERS_EDITOR_SHOW));
            }

            return true;
        }

        if !edited {
            self.dialogs.driver_popover = Some(popover);

            return false;
        }

        let fresh = self.driver_form(&popover.path);

        if let Some(shown) = fresh.filter(|fresh| shows_the_same_rows(&popover.shown, fresh)) {
            self.dialogs.driver_popover = Some(DriverPopover { shown, ..popover });

            return true;
        }

        self.popups.close(popover.popup);
        self.repaint_every_region();
        self.opened_driver_popover(&popover.path, popover.anchor);

        true
    }
}
