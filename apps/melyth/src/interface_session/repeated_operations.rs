use super::*;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_hosting::ffi_screen::repeated_operations::{repeated_last_operation, repeated_recent_operation};
use melyth_interface::screen::repeat_history_menu::{repeat_history_menu, repeated_index};
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;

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
        let adjusts = snapshot.shown_operation().is_some_and(|last| last.adjustable && last.is_current);

        if !adjusts {
            return false;
        }

        self.open_viewport_popover_at_pointer(ViewportPopup::LastOperation)
    }
}
