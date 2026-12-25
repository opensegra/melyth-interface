use super::*;
use melyth_action_values::operator_connection::operator_call::OperatorCall;
use melyth_action_values::operator_connection::operator_readiness::Readiness;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::size_edit::{SIZE_EDIT_OPERATORS, size_edit_start};

const NOT_OVER_THE_SURFACE: &str = "Cursor must be over the surface mesh";

impl InterfaceSession {
    pub(super) fn ran_size_edit(&mut self, operation: &PressedOperation) -> Option<bool> {
        let operator = operation.operator().filter(|operator| SIZE_EDIT_OPERATORS.contains(operator))?;

        Some(self.started_size_edit(operator))
    }

    fn started_size_edit(&mut self, operator: OperatorId) -> bool {
        let hovered = self.entry.screen.hovered_area();
        let Some(place) = self.hovered_pointer_place(hovered, KeyModifiers::default()) else { return false };

        let readiness = self.melyth.engine.operator_readiness(operator, &OperatorCall::default());

        if readiness.is_some_and(|readiness| !matches!(readiness, Readiness::Ready)) {
            return false;
        }

        let snapshot = self.melyth.engine.published_snapshot();
        let start = self
            .melyth
            .views
            .get(&place.view)
            .and_then(|view| size_edit_start(&*snapshot, operator, &view.view_projection(), view.pixels_per_point));
        let Some(start) = start else { return false };

        let pixel = Vec2::new(place.pixel.0 as f32, place.pixel.1 as f32);
        let mut began = false;

        self.melyth.with_session(place.view, |view, session| began = view.begin_size_edit(session, start, pixel));

        if !began {
            self.entry.hosts.info_log.record(InfoReportKind::Error, NOT_OVER_THE_SURFACE);
        }

        self.tag_views_changed_by(Some(place.view));
        self.refreshed_areas();

        true
    }

    pub(super) fn responded_size_edit(&mut self, view_id: u32, event: &RegionEvent) -> bool {
        let confirms_on_release = self
            .melyth
            .views
            .get(&view_id)
            .and_then(|view| view.size_edit.as_ref())
            .is_some_and(|open| open.edit.confirms_on_release());

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                let Some(pixel) = self.gizmo_pixel_of(view_id, *point) else { return true };

                self.melyth.with_session(view_id, |view, _| view.follow_size_edit(pixel, modifiers.shift));
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } if confirms_on_release => {}
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.confirmed_size_edit(view_id);
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } if confirms_on_release => {
                self.confirmed_size_edit(view_id);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.melyth.with_session(view_id, |view, _| view.cancel_size_edit());
            }
            RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                "escape" => self.melyth.with_session(view_id, |view, _| view.cancel_size_edit()),
                "return" | "kp_enter" => self.confirmed_size_edit(view_id),
                _ => {}
            },
            _ => return false,
        }

        true
    }

    fn confirmed_size_edit(&mut self, view_id: u32) {
        let mut confirmed = Ok(false);

        self.melyth.with_session(view_id, |view, session| confirmed = view.confirm_size_edit(session));

        match confirmed {
            Ok(_) => self.melyth.note_unpublished_change(),
            Err(refusal) => self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string()),
        }
    }

    pub(super) fn size_edit_hints(&self) -> Option<Vec<StatusHint>> {
        let open = self.melyth.views.values().find_map(|view| view.size_edit.as_ref())?;
        let mut hints = vec![
            StatusHint::from_pair("move", &open.edit.status_text()),
            StatusHint::from_pair("click:left", "Confirm"),
            StatusHint::from_pair("click:right", "Cancel"),
        ];

        if open.edit.is_precise_with_shift() {
            hints.push(StatusHint::from_pair("shift", "Precision Mode"));
        }

        Some(hints)
    }
}
