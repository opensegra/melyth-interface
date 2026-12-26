use super::*;
use melyth_action_values::animation_core_values::marker_operations::MarkerOperation;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::animation_area::editor_drag_step::EditorDragStep;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::animation_area_engine_requests::AnimationAreaEngineRequest;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_hosting::ffi_editor_snapshots::melyth_animation_editors_engine::answer_area_request;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::melyth_animation_editors_commands::DRAG_AREA_SUFFIX;
use melyth_interface::animation_editors::melyth_animation_editors_engine::marker_target_of;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::timeline::timeline_region::TimelineRegion;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::marker_drag::MarkerDrag;

fn moves_markers(snapshot: &dyn SnapshotReads, target: MarkerTarget) -> bool {
    let Some(timing) = snapshot.scene_timing() else { return false };

    !timing.markers_locked && (target != MarkerTarget::Scene || timing.markers.iter().any(|marker| marker.selected))
}

impl InterfaceSession {
    pub(super) fn ran_marker_drag(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };
        let duplicates = *operator == OperatorId::MARKER_DUPLICATE;
        let from_held_button = *choice == OperatorChoice::of_word(ChoiceWord::Tweak);

        if !(choice.is_empty() || from_held_button) || !(duplicates || *operator == OperatorId::MARKER_MOVE) {
            return None;
        }

        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let (editor, points_per_frame) = self.marker_plot(area_id)?;
        let area = editor_area_key(&self.shown_workspace()?, area_id);
        let snapshot = self.melyth.engine.published_snapshot();
        let target = editor.map_or(MarkerTarget::Scene, |kind| marker_target_of(&*snapshot, kind, &area));

        if !moves_markers(&*snapshot, target) {
            return None;
        }
        if duplicates && !self.duplicated_markers(target) {
            return Some(false);
        }

        let started = self.started_marker_drag(format!("{area}{DRAG_AREA_SUFFIX}"), points_per_frame, target);

        self.dialogs.marker_drag =
            self.dialogs.marker_drag.take().map(|drag| drag.confirming_on_release(from_held_button));

        Some(started)
    }

    pub(super) fn ran_marker_box(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::MARKER_SELECT_BOX, choice } = operation else {
            return None;
        };

        if !choice.is_empty() {
            return None;
        }

        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let area = self.entry.screen.area_mut(area_id)?;

        if let Some(region) = area.typed_region_mut::<AnimationEditorsRegion>() {
            return Some(region.box_armed);
        }
        if let Some(region) = area.typed_region_mut::<TimelineRegion>() {
            return Some(region.arm_marker_box());
        }

        area.typed_region_mut::<MediaPartRegion>().map(|media| media.region.arm_marker_box())
    }

    pub(super) fn timeline_holds_keys(&self) -> bool {
        operator_area_of_screen(&self.entry.screen)
            .and_then(|area_id| self.entry.screen.shown_area(area_id))
            .and_then(|area| area.typed_region::<TimelineRegion>())
            .is_some_and(TimelineRegion::holds_marker_box)
    }

    fn marker_plot(&mut self, area_id: i64) -> Option<(Option<AnimationEditorKind>, f32)> {
        let area = self.entry.screen.area_mut(area_id)?;

        if let Some(region) = area.typed_region_mut::<AnimationEditorsRegion>() {
            return Some((Some(region.editor()), region.axes(&region.geometry()).points_per_frame()));
        }
        if let Some(region) = area.typed_region_mut::<TimelineRegion>() {
            return Some((None, region.points_per_frame()));
        }

        area.typed_region_mut::<MediaPartRegion>().map(|media| (None, media.region.points_per_frame()))
    }

    fn duplicated_markers(&mut self, target: MarkerTarget) -> bool {
        let duplicate = Action::Animation(AnimationAction::EditMarkers {
            operation: MarkerOperation::Duplicate { frames: 0 },
            pose_markers_of: target.pose_markers_of().map(ActionId),
        });

        if let Err(refusal) = self.melyth.engine.start_or_apply_action(duplicate) {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());

            return false;
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        true
    }

    fn started_marker_drag(&mut self, area: String, points_per_frame: f32, target: MarkerTarget) -> bool {
        let started = answer_area_request(
            &mut self.melyth,
            AnimationAreaEngineRequest::EditorDragStart {
                area: area.clone(),
                is_live: true,
                step: EditorDragStep::MarkerMove { target },
                control_held: false,
            },
        );

        if started {
            let start_x = self.last_pointer_point.map(|point| point.x);

            self.dialogs.marker_drag = Some(MarkerDrag::started(area, points_per_frame, start_x));
        }

        started
    }

    pub(super) fn responded_marker_drag(&mut self, event: &RegionEvent) -> bool {
        let Some(mut drag) = self.dialogs.marker_drag.take() else { return false };

        match event {
            RegionEvent::PointerMoved { point, .. } => {
                if drag.moved_to(point.x) {
                    self.moved_markers(&drag);
                }
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.finished_marker_drag(&drag, false);

                return true;
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.finished_marker_drag(&drag, true);

                return true;
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. }
                if drag.confirms_on_release() =>
            {
                self.finished_marker_drag(&drag, false);

                return false;
            }
            RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                "escape" => {
                    self.finished_marker_drag(&drag, true);

                    return true;
                }
                "return" | "enter" | "kp_enter" => {
                    self.finished_marker_drag(&drag, false);

                    return true;
                }
                typed => {
                    if drag.typed_key(typed) {
                        self.moved_markers(&drag);
                    }
                }
            },
            RegionEvent::Resized { .. } | RegionEvent::PointerLeft => {
                self.dialogs.marker_drag = Some(drag);

                return false;
            }
            _ => {}
        }

        self.dialogs.marker_drag = Some(drag);

        true
    }

    fn moved_markers(&mut self, drag: &MarkerDrag) {
        answer_area_request(
            &mut self.melyth,
            AnimationAreaEngineRequest::EditorDragUpdate {
                area: drag.area().to_owned(),
                frames: f64::from(drag.frames()),
                values: 0.0,
                control_held: false,
            },
        );
        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    fn finished_marker_drag(&mut self, drag: &MarkerDrag, cancelled: bool) {
        answer_area_request(
            &mut self.melyth,
            AnimationAreaEngineRequest::EditorDragFinish { area: drag.area().to_owned(), cancelled },
        );
        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    pub(super) fn marker_drag_hints(&self) -> Option<Vec<StatusHint>> {
        let drag = self.dialogs.marker_drag.as_ref()?;

        Some(vec![
            StatusHint::from_pair("move", &drag.status_text()),
            StatusHint::from_pair("click:left", "Confirm"),
            StatusHint::from_pair("click:right", "Cancel"),
        ])
    }
}
