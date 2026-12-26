use melyth_action_values::rigging::collection::exporter::ExporterSettings;
use melyth_action_values::rigging::collection::importer::CollectionImporter;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub const IMPORTER_FILE_PATH: &str = "importer_file.filepath";
pub const IMPORTER_HANDLERS: [&str; 7] =
    ["IO_FH_alembic", "IO_FH_usd", "IO_FH_obj", "IO_FH_ply", "IO_FH_stl", "IO_FH_fbx", "IO_FH_gltf2"];

pub fn importer_title(handler: &str) -> String {
    ExporterSettings::for_handler(handler)
        .map_or_else(|| format!("Undefined {handler}"), |settings| settings.handler_label().to_owned())
}

pub fn importer_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    if path != IMPORTER_FILE_PATH {
        return None;
    }

    let ShownValue::Text(file) = shown else { return None };
    let collection = engine.active_collection()?;
    let importer = engine.collection(collection)?.importer.clone()?;

    Some(Action::File(FileAction::SetCollectionImporter {
        collection: collection.0,
        importer: Box::new(CollectionImporter { filepath: file.clone(), ..importer }),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_import_format_has_a_name_and_an_unknown_one_says_so() {
        assert!(IMPORTER_HANDLERS.iter().all(|handler| !importer_title(handler).starts_with("Undefined")));
        assert_eq!(importer_title("IO_FH_other"), "Undefined IO_FH_other");
    }
}
