use melyth_action_values::rigging::collection::importer::CollectionImporter;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::data_browsers::collection_exporter_content::named_apart;
use crate::panels::panel_row::PanelLayout;
use crate::panels::properties_content::PropertiesContent;
use crate::region::collection_importer_rows::{IMPORTER_FILE_PATH, importer_title};

const COLLECTION_IMPORTER_FORM: &str = include_str!("../../data/interface/forms/options_collection_importer.tsv");
const HAS_IMPORTER: &str = "properties_editor.collection_has_importer";
const IMPORTER_TITLE: &str = "importer.title";
const IMPORTER_IS_OPEN: &str = "importer_file.is_open";

fn importer_layouts(importer: &CollectionImporter, collection: u64) -> Vec<PanelLayout> {
    let snapshot = AppWindowSnapshot::default()
        .with_value(IMPORTER_FILE_PATH, ShownValue::Text(importer.filepath.clone()))
        .with_value(IMPORTER_IS_OPEN, ShownValue::Flag(importer.is_open))
        .with_text(IMPORTER_TITLE, &importer_title(&importer.handler));
    let layouts = form_of_table(COLLECTION_IMPORTER_FORM, &snapshot).panels.into_vec();

    named_apart(layouts, &format!(".{collection}"))
}

pub fn add_collection_importer(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let owner = engine.active_collection();
    let importer = owner.and_then(|id| Some((id.0, engine.collection(id)?.importer.as_ref()?)));

    content.local_values.push((HAS_IMPORTER.to_owned(), ShownValue::Flag(importer.is_some())));

    if let Some((collection, importer)) = importer {
        content.local_values.push((IMPORTER_FILE_PATH.to_owned(), ShownValue::Text(importer.filepath.clone())));
        content.importer_panels = importer_layouts(importer, collection);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_importer_shows_its_format_and_the_file_it_reads() {
        let importer =
            CollectionImporter { handler: "IO_FH_stl".to_owned(), filepath: "//part.stl".to_owned(), is_open: true };
        let layouts = importer_layouts(&importer, 7);

        assert_eq!(layouts.len(), 1);
        assert_eq!(layouts[0].title, "STL");
        assert!(layouts[0].id.ends_with(".7") && !layouts[0].closed);
        assert_eq!(layouts[0].body.len(), 1);
    }
}
