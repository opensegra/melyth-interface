use crate::data_browsers::asset_browser_settings::preferred_import_methods;
use crate::data_browsers::asset_details_layout::{IMPORT_PANEL, PREVIEW_PANEL, TAGS_LIST, TAGS_PANEL};
use crate::data_browsers::file_browser_commands::{
    ASSET_CATALOG_ID_PATH, ASSET_FIELD_PREFIX, ASSET_IMPORT_METHOD_PATH, ASSET_NAME_PATH, ASSET_PREFERS_OWN_IMPORT_PATH,
};
use crate::data_browsers::file_browser_snapshot::{
    AssetCatalogueShown, AssetDetails, AssetImportShown, AssetMetadataField, AssetTagShown, BrowserChoice, BrowserEntry,
};
use crate::hit_path::drag_payload::{DraggedAssetSource, library_file_of};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::RegionCommand;
use crate::panels::list_row_names::named_row;
use crate::view_state::asset_browser_view_state::AssetBrowserViewState;
use melyth_action_values::asset_catalog::id::CatalogId;
use melyth_action_values::asset_catalog::library_listing::AssetListEntry;
use melyth_action_values::asset_catalog::metadata::{AssetImportMethod, AssetMetadataChange};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

const CURRENT_FILE: &str = "Current File";
const PANELS_CLOSED_AT_FIRST: [&str; 1] = [IMPORT_PANEL];

#[derive(Clone, Debug, PartialEq)]
pub enum AssetDetailEdit {
    Rename(String),
    Metadata(AssetMetadataChange),
}

fn metadata_text_change(field: &str, text: &str) -> Option<AssetMetadataChange> {
    let text = text.to_owned();

    match field {
        "author" => Some(AssetMetadataChange::Author { text }),
        "description" => Some(AssetMetadataChange::Description { text }),
        "copyright" => Some(AssetMetadataChange::Copyright { text }),
        "license" => Some(AssetMetadataChange::License { text }),
        _ => None,
    }
}

impl AssetDetailEdit {
    fn of_property(path: &str, shown: &ShownValue) -> Option<AssetDetailEdit> {
        if let (Some(row), ShownValue::Text(name)) = (named_row(path), shown) {
            let renamed = AssetMetadataChange::TagName { index: row.index, name: name.clone() };

            return (row.list == TAGS_LIST).then_some(AssetDetailEdit::Metadata(renamed));
        }

        let change = match (path, shown) {
            (ASSET_NAME_PATH, ShownValue::Text(name)) => return Some(AssetDetailEdit::Rename(name.clone())),
            (ASSET_PREFERS_OWN_IMPORT_PATH, ShownValue::Flag(enabled)) => {
                AssetMetadataChange::UseOwnImportMethod { enabled: *enabled }
            }
            (ASSET_IMPORT_METHOD_PATH, ShownValue::Choice(chosen)) => {
                let (method, ..) =
                    preferred_import_methods().into_iter().find(|(_, identifier, _)| *identifier == chosen.as_str())?;

                AssetMetadataChange::PreferredImportMethod { method }
            }
            (ASSET_CATALOG_ID_PATH, ShownValue::Text(typed)) => {
                AssetMetadataChange::CatalogId { catalog_id: CatalogId::parse(typed.trim())? }
            }
            (_, ShownValue::Text(text)) => metadata_text_change(path.strip_prefix(ASSET_FIELD_PREFIX)?, text)?,
            _ => return None,
        };

        Some(AssetDetailEdit::Metadata(change))
    }

    pub fn of_command(command: &RegionCommand) -> Option<AssetDetailEdit> {
        match command {
            RegionCommand::SetProperty { field: path, value: shown, .. } => AssetDetailEdit::of_property(path, shown),
            RegionCommand::RunOperator { operation: PressedOperation::ListRow(row) } if row.list == TAGS_LIST => {
                Some(AssetDetailEdit::Metadata(AssetMetadataChange::ActiveTag { index: row.index }))
            }
            _ => None,
        }
    }
}

pub fn toggle_details_panel(state: &mut AssetBrowserViewState, panel: &str) {
    if !state.toggled_details.remove(panel) {
        state.toggled_details.insert(panel.to_owned());
    }
}

fn import_identifier(method: AssetImportMethod) -> &'static str {
    preferred_import_methods()
        .into_iter()
        .find(|(listed, ..)| *listed == method)
        .map(|(_, identifier, _)| identifier)
        .unwrap_or_default()
}

fn import_shown(asset: &AssetListEntry, is_local: bool) -> AssetImportShown {
    AssetImportShown {
        prefers_own_method: asset.metadata.use_own_import_method,
        method: import_identifier(asset.metadata.preferred_import_method).to_owned(),
        methods: preferred_import_methods()
            .into_iter()
            .map(|(_, identifier, title)| BrowserChoice {
                identifier: identifier.to_owned(),
                title: title.to_owned(),
                arrives: None,
            })
            .collect(),
        method_is_editable: is_local,
    }
}

fn source_path_of(asset: &AssetListEntry, entry: &BrowserEntry) -> String {
    match entry.dragged.as_deref().map(|dragged| &dragged.source) {
        Some(DraggedAssetSource::ThisProject { .. }) => CURRENT_FILE.to_owned(),
        Some(DraggedAssetSource::Library { path, .. }) => {
            library_file_of(path, &asset.name).unwrap_or_else(|| asset.file_path.clone())
        }
        None => asset.file_path.clone(),
    }
}

pub fn asset_details_of(asset: &AssetListEntry, entry: &BrowserEntry, state: &AssetBrowserViewState) -> AssetDetails {
    let metadata = &asset.metadata;
    let is_local = asset.local_data_block.is_some();
    let field = |identifier: &str, label: &str, text: &str| AssetMetadataField {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        text: text.to_owned(),
        editable: is_local,
    };
    let is_open = |panel: &str| PANELS_CLOSED_AT_FIRST.contains(&panel) == state.toggled_details.contains(panel);

    AssetDetails {
        name: asset.name.clone(),
        name_is_editable: is_local,
        source_path: source_path_of(asset, entry),
        is_local,
        is_online: asset.is_online_only,
        fields: vec![
            field("description", "Description", &metadata.description),
            field("license", "License", &metadata.license),
            field("copyright", "Copyright", &metadata.copyright),
            field("author", "Author", &metadata.author),
        ],
        import: Some(import_shown(asset, is_local)),
        preview: entry.thumbnail,
        kind_icon: entry.icon.clone(),
        catalogue: state.shows_catalogue_details.then(|| AssetCatalogueShown {
            identifier: metadata.catalog_id.to_string(),
            simple_name: metadata.catalog_simple_name.clone(),
        }),
        tags: metadata
            .tags
            .iter()
            .enumerate()
            .map(|(index, tag)| AssetTagShown {
                name: tag.name.clone(),
                active: usize::try_from(metadata.active_tag).is_ok_and(|active| active == index),
            })
            .collect(),
        import_expanded: is_open(IMPORT_PANEL),
        preview_expanded: is_open(PREVIEW_PANEL),
        tags_expanded: is_open(TAGS_PANEL),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::panel_field::PanelField;
    use crate::panels::list_row_names::row_name_path;
    use crate::panels::properties_content::ListRowOperator;
    use melyth_action_values::asset_catalog::data_block::AssetIdType;
    use melyth_action_values::asset_catalog::metadata::AssetMetadata;
    use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;

    fn listed(name: &str) -> AssetListEntry {
        AssetListEntry {
            name: name.to_owned(),
            id_type: AssetIdType::Object,
            weak_reference: AssetWeakReference::default(),
            metadata: AssetMetadata::default(),
            file_path: "/lib/props.melyth".to_owned(),
            local_data_block: None,
            is_online_only: false,
            online_files: Vec::new(),
            preview_url: None,
        }
    }

    fn typed(path: &str, text: &str) -> RegionCommand {
        RegionCommand::SetProperty {
            field: PanelField::of(path.to_owned()),
            value: ShownValue::Text(text.to_owned()),
            gesture: None,
        }
    }

    #[test]
    fn a_library_asset_is_shown_but_not_edited_and_import_starts_closed() {
        let mut state = AssetBrowserViewState::new();
        let details = asset_details_of(&listed("Chair"), &BrowserEntry::default(), &state);

        assert!(!details.name_is_editable && details.fields.iter().all(|field| !field.editable));
        assert!(!details.import_expanded && details.preview_expanded && details.tags_expanded);
        assert!(details.catalogue.is_none());

        toggle_details_panel(&mut state, IMPORT_PANEL);
        toggle_details_panel(&mut state, TAGS_PANEL);

        let toggled = asset_details_of(&listed("Chair"), &BrowserEntry::default(), &state);

        assert!(toggled.import_expanded && !toggled.tags_expanded);
    }

    #[test]
    fn the_sidebar_rows_become_metadata_edits() {
        let author = AssetDetailEdit::of_command(&typed("file_browser.asset_metadata.author", "Ada"));
        let name = AssetDetailEdit::of_command(&typed(ASSET_NAME_PATH, "Stool"));
        let row = ListRowOperator { list: TAGS_LIST.to_owned(), index: 1 };
        let tag = AssetDetailEdit::of_command(&typed(&row_name_path(&row), "wood"));

        assert_eq!(author, Some(AssetDetailEdit::Metadata(AssetMetadataChange::Author { text: "Ada".to_owned() })));
        assert_eq!(name, Some(AssetDetailEdit::Rename("Stool".to_owned())));
        assert_eq!(
            tag,
            Some(AssetDetailEdit::Metadata(AssetMetadataChange::TagName { index: 1, name: "wood".to_owned() }))
        );
        assert_eq!(AssetDetailEdit::of_command(&typed(ASSET_CATALOG_ID_PATH, "not an id")), None);
    }
}
