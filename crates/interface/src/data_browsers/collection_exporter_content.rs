use melyth_action_values::rigging::collection::exporter::CollectionExporter;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::options_windows::collection_exporters_options::{
    EXPORTER_KIND_TEXT, collection_exporters_layout,
};
use crate::data_browsers::file_format_values::file_format_values;
use crate::panels::panel_row::PanelLayout;
use crate::panels::properties_content::PropertiesContent;
use crate::region::collection_exporter_rows::{EXPORTER_FILE_PATH, EXPORTERS};
use crate::region::melyth_region_lists::listed;
use crate::view_state::file_format_settings::{EXPORTER_SETTING_PREFIX, FileFormatSettings};

const SHOWS_A_COLLECTION: &str = "properties_editor.shows_a_collection";
const HAS_EXPORTERS: &str = "properties_editor.collection_has_exporters";
const EXPORTER_TITLE: &str = "exporter.title";
const EXPORTER_DEFAULT_FILE: &str = "exporter.default_file";
const EXPORTER_IS_OPEN: &str = "exporter_file.is_open";
const EXPORT_FORM_PREFIX: &str = "export.";
const SCENE_OWNER: &str = "scene";

fn exporter_values(exporter: &CollectionExporter, default_file: &str) -> AppWindowSnapshot {
    let settings = FileFormatSettings::of_exporter(&exporter.export);
    let mut snapshot = file_format_values(&settings);

    snapshot.values = snapshot
        .values
        .into_iter()
        .map(|(field, shown)| (format!("{EXPORTER_SETTING_PREFIX}{field}"), shown))
        .collect();

    snapshot
        .with_value(EXPORTER_FILE_PATH, ShownValue::Text(exporter.filepath.clone()))
        .with_value(EXPORTER_IS_OPEN, ShownValue::Flag(exporter.is_open))
        .with_text(EXPORTER_KIND_TEXT, settings.form_id().trim_start_matches(EXPORT_FORM_PREFIX))
        .with_text(EXPORTER_TITLE, exporter.export.handler_label())
        .with_text(EXPORTER_DEFAULT_FILE, default_file)
}

pub fn named_apart(layouts: Vec<PanelLayout>, suffix: &str) -> Vec<PanelLayout> {
    layouts
        .into_iter()
        .map(|layout| PanelLayout {
            id: format!("{}{suffix}", layout.id),
            children: named_apart(layout.children, suffix),
            ..layout
        })
        .collect()
}

pub fn add_collection_exporters(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let owner = engine.active_collection();
    let (exporters, active) = engine.collection_exporters(owner);
    let names = exporters.iter().map(|exporter| exporter.name.clone()).collect();

    content.add_list((EXPORTERS.to_owned(), listed(names, Some(active))));
    content.local_values.extend([
        (SHOWS_A_COLLECTION.to_owned(), ShownValue::Flag(owner.is_some())),
        (HAS_EXPORTERS.to_owned(), ShownValue::Flag(!exporters.is_empty())),
    ]);

    let Some(exporter) = exporters.get(active) else { return };

    let default_file = engine.default_export_file(owner, active).unwrap_or_default();
    let snapshot = exporter_values(exporter, &default_file);
    let owner_name = owner.map_or_else(|| SCENE_OWNER.to_owned(), |id| id.0.to_string());
    let layouts = collection_exporters_layout(&snapshot).panels.into_vec();
    let mut shown: Vec<(String, ShownValue)> = snapshot.values.into_iter().collect();

    shown.sort_by(|(first, _), (second, _)| first.cmp(second));

    content.exporter_panels = named_apart(layouts, &format!(".{owner_name}.{}", exporter.name));
    content.local_values.extend(shown);
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::collection::exporter::ExporterSettings;

    fn exporter_of(handler: &str) -> CollectionExporter {
        let export = ExporterSettings::for_handler(handler).unwrap_or_else(|| panic!("{handler} has no settings"));

        CollectionExporter { name: "First".to_owned(), filepath: String::new(), is_open: true, export }
    }

    #[test]
    fn every_format_shows_its_settings_under_the_exporter_s_panel() {
        for handler in ["IO_FH_obj", "IO_FH_stl", "IO_FH_ply", "IO_FH_fbx", "IO_FH_usd", "IO_FH_alembic", "IO_FH_gltf2"]
        {
            let exporter = exporter_of(handler);
            let snapshot = exporter_values(&exporter, "Parts.obj");
            let layouts = collection_exporters_layout(&snapshot).panels.into_vec();

            assert_eq!(layouts.len(), 1, "{handler}");
            assert_eq!(layouts[0].title, exporter.export.handler_label());
            assert!(!layouts[0].closed && !layouts[0].children.is_empty(), "{handler}");
        }
    }

    #[test]
    fn a_renamed_panel_takes_its_children_with_it() {
        let snapshot = exporter_values(&exporter_of("IO_FH_obj"), "Parts.obj");
        let layouts = named_apart(collection_exporters_layout(&snapshot).panels.into_vec(), ".7.First");

        assert!(layouts[0].id.ends_with(".7.First"));
        assert!(layouts[0].children.iter().all(|child| child.id.ends_with(".7.First")));
    }
}
