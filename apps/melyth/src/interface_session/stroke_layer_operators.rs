use super::*;
use melyth_actions::grease_pencil_data_action::GreasePencilDataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::text_editors::info_log::InfoReportKind;

fn stroke_layer_action(engine: &dyn SnapshotReads, operation: &PressedOperation) -> Option<Action> {
    let PressedOperation::Operator { operator, choice } = operation else { return None };
    let named = choice.free_text()?;

    match *operator {
        OperatorId::GREASE_PENCIL_LAYER_MASK_ADD => {
            Some(Action::GreasePencilData(GreasePencilDataAction::LayerMaskAdd { name: Some(named.to_owned()) }))
        }
        OperatorId::WM_CONTEXT_TOGGLE if named.starts_with("grease_pencils[") => {
            let ShownValue::Flag(is_on) = live_property_of(engine, named).value else { return None };

            property_action_of(engine, named, &ShownValue::Flag(!is_on), None)
        }
        _ => None,
    }
}

impl InterfaceSession {
    pub(super) fn ran_stroke_layer_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let action = stroke_layer_action(&*self.melyth.engine.published_snapshot(), operation)?;

        if let Err(refusal) = self.melyth.engine.start_or_apply_action(action) {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());

            return Some(false);
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        Some(true)
    }
}
