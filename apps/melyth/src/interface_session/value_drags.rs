use super::*;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::object_path;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::value_drag::{DragRequest, ValueDrag};
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

const CANCEL_KEY: &str = "escape";

fn number_at(snapshot: &EngineSnapshot, path: &PropertyPath) -> Option<f64> {
    snapshot.property(path).ok()?.value?.as_float()
}

fn dragged_objects(snapshot: &EngineSnapshot, attribute: &str) -> Vec<(PropertyPath, f64)> {
    let active = snapshot.active_part();
    let mut selected = snapshot.selected_parts();

    selected.sort_by_key(|part| Some(*part) != active);

    selected
        .into_iter()
        .filter_map(|part| snapshot.project().part(part))
        .filter(|part| !part.locked)
        .filter_map(|part| {
            let path = PropertyPath::parse(&object_path(&part.name, attribute)).ok()?;
            let start = number_at(snapshot, &path)?;

            Some((path, start))
        })
        .collect()
}

impl InterfaceSession {
    pub(super) fn ran_value_drag(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::WM_CONTEXT_MODAL_MOUSE, choice } = operation else {
            return None;
        };
        let request = DragRequest::of_row(&choice.text())?;

        Some(self.started_value_drag(request))
    }

    fn started_value_drag(&mut self, request: DragRequest) -> bool {
        let snapshot = self.melyth.engine.published_snapshot();
        let mut dragged = dragged_objects(&snapshot, request.setting.attribute).into_iter();
        let Some(first) = dragged.next() else {
            self.entry.hosts.info_log.record(InfoReportKind::Warning, &request.nothing_to_drag());
            self.refreshed_areas();

            return true;
        };

        let reaches_others = dragged.next().is_some();
        let gesture = self.next_gizmo_gesture;
        let pointer_x_pixels = self.last_pointer_point.map(|point| self.pointer_pixels(point));

        self.next_gizmo_gesture += 1;
        self.dialogs.value_drag = Some(ValueDrag::started(request, first, reaches_others, gesture, pointer_x_pixels));

        true
    }

    fn pointer_pixels(&self, point: RegionPoint) -> f64 {
        f64::from(point.x * self.pixels_per_point)
    }

    pub(super) fn responded_value_drag(&mut self, event: &RegionEvent) -> bool {
        let Some(drag) = self.dialogs.value_drag.take() else { return false };

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                let x_pixels = self.pointer_pixels(*point);

                self.dialogs.value_drag = self.dragged_value(drag, x_pixels, modifiers.shift);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => self.refreshed_areas(),
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => self.cancelled_drag(&drag),
            RegionEvent::KeyPressed { key, .. } if key == CANCEL_KEY => self.cancelled_drag(&drag),
            RegionEvent::Resized { .. } | RegionEvent::PointerLeft => {
                self.dialogs.value_drag = Some(drag);

                return false;
            }
            _ => self.dialogs.value_drag = Some(drag),
        }

        true
    }

    fn dragged_value(&mut self, mut drag: ValueDrag, x_pixels: f64, precise: bool) -> Option<ValueDrag> {
        let moved: Action = drag.moved_to(x_pixels, precise);

        if let Err(refusal) = self.melyth.engine.start_or_apply_action(moved) {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());
            self.cancelled_drag(&drag);

            return None;
        }

        self.melyth.note_unpublished_change();

        if let Some(shown) = number_at(&self.melyth.engine.published_snapshot(), drag.path()) {
            drag.note_shown(shown);
        }

        self.refreshed_areas();

        Some(drag)
    }

    fn cancelled_drag(&mut self, drag: &ValueDrag) {
        self.melyth.engine.session().cancel_gesture(drag.gesture());
        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    pub(super) fn value_drag_hints(&self) -> Option<Vec<StatusHint>> {
        let drag = self.dialogs.value_drag.as_ref()?;

        Some(vec![
            StatusHint::from_pair("move", &drag.status_text()),
            StatusHint::from_pair("click:left", "Confirm"),
            StatusHint::from_pair("click:right", "Cancel"),
            StatusHint::from_pair("shift", "Precision"),
        ])
    }
}
