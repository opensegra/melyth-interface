use super::*;
use melyth_hosting::ffi_screen::repeated_operations::{repeated_last_operation, repeated_recent_operation};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface::screen::repeat_history_menu::{repeat_history_menu, repeated_index};
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

impl InterfaceSession {
    pub(super) fn ran_repeat_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        let ran = match *operator {
            OperatorId::SCREEN_REPEAT_LAST => repeated_last_operation(&mut self.melyth),
            OperatorId::SCREEN_REPEAT_HISTORY => match repeated_index(choice) {
                Some(index) => repeated_recent_operation(&mut self.melyth, index),
                None => return Some(self.open_repeat_history()),
            },
            OperatorId::SCREEN_REDO_LAST => return Some(self.open_last_operation()),
            _ => return None,
        };

        if ran {
            self.refreshed_areas();
        }

        Some(ran)
    }

    fn open_repeat_history(&mut self) -> bool {
        let Some(menu) = repeat_history_menu(&self.melyth.engine.history_facts().repeatable_operators) else {
            return false;
        };

        self.open_operator_enum_menu(&menu, self.entry.screen.hovered_area())
    }

    fn open_last_operation(&mut self) -> bool {
        let snapshot = self.melyth.engine.published_snapshot();
        let marker = snapshot.undo_marker();
        let adjusts = snapshot.last_operation().is_some_and(|last| last.adjustable && last.marker == marker);

        if !adjusts {
            return false;
        }

        let bounds = self.entry.screen.bounds();
        let anchor = match self.last_pointer_point {
            Some(point) => PointRect::new(point.x, point.y, 0.0, 0.0),
            None => bounds,
        };
        let view = viewport_area_of_screen(&self.entry.screen)
            .and_then(|area| self.entry.screen.every_shown_area().find(|shown| shown.id == area))
            .and_then(|shown| shown.bound_view);
        let host = HostedKey::Viewport { view, popup: ViewportPopup::LastOperation };

        if self.popups.open(hosted_popover_spec(host, anchor, bounds), &mut self.atlas).is_err() {
            return false;
        }

        self.pumped_hosted_popups();

        true
    }
}
