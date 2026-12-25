use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::view_state::file_format_settings::{EXPORTER_SETTING_PREFIX, FileFormatSettings};

pub const EXPORTERS: &str = "exporters";
pub const EXPORTER_FILE_PATH: &str = "exporter_file.filepath";

pub fn exporter_row_action(engine: &dyn SnapshotReads, index: usize) -> Action {
    let collection = engine.active_collection().map(|id| id.0);

    Action::File(FileAction::SetActiveCollectionExporter { collection, index })
}

pub fn exporter_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let field = path.strip_prefix(EXPORTER_SETTING_PREFIX);

    if field.is_none() && path != EXPORTER_FILE_PATH {
        return None;
    }

    let owner = engine.active_collection();
    let (exporters, index) = engine.collection_exporters(owner);
    let mut exporter = exporters.get(index)?.clone();

    match (field, shown) {
        (Some(field), _) => {
            let mut settings = FileFormatSettings::of_exporter(&exporter.export);

            if !settings.set_setting(field, shown) {
                return None;
            }

            exporter.export = settings.into_exporter()?;
        }
        (None, ShownValue::Text(file)) => exporter.filepath.clone_from(file),
        _ => return None,
    }

    Some(Action::File(FileAction::SetCollectionExporter {
        collection: owner.map(|id| id.0),
        index,
        exporter: Box::new(exporter),
    }))
}
