use super::*;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::text_editors::info_log::InfoReportKind;

const EXPORTER_OPERATORS: [OperatorId; 3] = [
    OperatorId::COLLECTION_EXPORTER_ADD,
    OperatorId::COLLECTION_EXPORTER_REMOVE,
    OperatorId::COLLECTION_EXPORTER_EXPORT,
];

fn exporter_action(engine: &dyn SnapshotReads, operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    let owner = engine.active_collection();
    let collection = owner.map(|id| id.0);
    let (_, index) = engine.collection_exporters(owner);

    let built = match operator {
        OperatorId::COLLECTION_EXPORTER_ADD => {
            FileAction::AddCollectionExporter { collection, handler: choice.free_text()?.to_owned() }
        }
        OperatorId::COLLECTION_EXPORTER_REMOVE => FileAction::RemoveCollectionExporter { collection, index },
        OperatorId::COLLECTION_EXPORTER_EXPORT => FileAction::ExportCollectionExporter { collection, index },
        _ => return None,
    };

    Some(Action::File(built))
}

impl InterfaceSession {
    pub(super) fn ran_collection_exporter(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        if !EXPORTER_OPERATORS.contains(operator) {
            return None;
        }

        let action = exporter_action(&*self.melyth.engine.published_snapshot(), *operator, choice)?;

        if let Err(refusal) = self.melyth.engine.start_or_apply_action(action) {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());

            return Some(false);
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        Some(true)
    }
}
