use crate::hit_path::drag_payload::{DraggedAsset, DraggedAssetSource};
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::library_choices::{AssetLibraryChoices, ListedAssetLibrary};
use melyth_action_values::asset_catalog::library_listing::AssetListEntry;
use melyth_action_values::asset_catalog::library_reference::AssetLibraryReference;
use melyth_action_values::asset_catalog::metadata::AssetImportMethod;
use melyth_action_values::asset_catalog::weak_reference::{AssetLibraryType, AssetWeakReference};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use std::collections::BTreeSet;

pub const ASSET_FILTER_ROOT: &str = "file_browser.filter_asset_id";
pub const ASSET_ACCESS_PATH: &str = "file_browser.asset_access";
pub const IMPORT_METHOD_PATH: &str = "file_browser.import_method";
pub const INSTANCES_ON_LINK_PATH: &str = "file_browser.instance_collections_on_link";
pub const INSTANCES_ON_APPEND_PATH: &str = "file_browser.instance_collections_on_append";
pub const LIST_DISPLAY_SIZE_PATH: &str = "file_browser.list_display_size";
pub const LIST_COLUMN_SIZE_PATH: &str = "file_browser.list_column_size";
const LIST_DISPLAY_SIZE_RANGE: (i64, i64) = (16, 128);
const LIST_COLUMN_SIZE_RANGE: (i64, i64) = (32, 750);
const STARTING_LIST_DISPLAY_SIZE: i64 = 32;
const STARTING_LIST_COLUMN_SIZE: i64 = 220;

const EXTENDED_FILTERS: [&str; 27] = [
    "experimental_filter_annotations",
    "experimental_filter_armature",
    "experimental_filter_cachefile",
    "experimental_filter_camera",
    "experimental_filter_curve",
    "experimental_filter_curves",
    "experimental_filter_font",
    "experimental_filter_grease_pencil",
    "experimental_filter_image",
    "experimental_filter_lattice",
    "experimental_filter_light",
    "experimental_filter_light_probe",
    "experimental_filter_linestyle",
    "experimental_filter_mask",
    "experimental_filter_mesh",
    "experimental_filter_metaball",
    "experimental_filter_movie_clip",
    "experimental_filter_paint_curve",
    "experimental_filter_palette",
    "experimental_filter_particle_settings",
    "experimental_filter_pointcloud",
    "experimental_filter_sound",
    "experimental_filter_speaker",
    "experimental_filter_text",
    "experimental_filter_texture",
    "experimental_filter_volume",
    "experimental_filter_work_space",
];

pub fn type_filter(id_type: AssetIdType) -> &'static str {
    match id_type {
        AssetIdType::Brush => "filter_brush",
        AssetIdType::Material => "filter_material",
        AssetIdType::Collection => "filter_group",
        AssetIdType::Object => "filter_object",
        AssetIdType::Action => "filter_action",
        AssetIdType::World => "filter_world",
        AssetIdType::NodeTree => "filter_node_tree",
        AssetIdType::Scene => "filter_scene",
    }
}

fn every_filter() -> impl Iterator<Item = &'static str> {
    AssetIdType::ALL.into_iter().map(type_filter).chain(EXTENDED_FILTERS)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssetAccess {
    #[default]
    OnlineAndOffline,
    OnlyOnline,
    OnlyOffline,
}

impl AssetAccess {
    const ALL: [AssetAccess; 3] = [AssetAccess::OnlineAndOffline, AssetAccess::OnlyOnline, AssetAccess::OnlyOffline];

    pub fn identifier(self) -> &'static str {
        match self {
            AssetAccess::OnlineAndOffline => "ALL",
            AssetAccess::OnlyOnline => "ONLY_ONLINE",
            AssetAccess::OnlyOffline => "ONLY_OFFLINE",
        }
    }

    fn of_identifier(identifier: &str) -> Option<AssetAccess> {
        AssetAccess::ALL.into_iter().find(|access| access.identifier() == identifier)
    }

    fn shows(self, is_online_only: bool) -> bool {
        match self {
            AssetAccess::OnlineAndOffline => true,
            AssetAccess::OnlyOnline => is_online_only,
            AssetAccess::OnlyOffline => !is_online_only,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssetImportChoice {
    #[default]
    FollowPreferences,
    Method(AssetImportMethod),
}

impl AssetImportChoice {
    const ALL: [AssetImportChoice; 5] = [
        AssetImportChoice::FollowPreferences,
        AssetImportChoice::Method(AssetImportMethod::Link),
        AssetImportChoice::Method(AssetImportMethod::Append),
        AssetImportChoice::Method(AssetImportMethod::AppendReuse),
        AssetImportChoice::Method(AssetImportMethod::Pack),
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            AssetImportChoice::FollowPreferences => "FOLLOW_PREFS",
            AssetImportChoice::Method(AssetImportMethod::Link) => "LINK",
            AssetImportChoice::Method(AssetImportMethod::Append) => "APPEND",
            AssetImportChoice::Method(AssetImportMethod::AppendReuse) => "APPEND_REUSE",
            AssetImportChoice::Method(AssetImportMethod::Pack) => "PACK",
        }
    }

    fn title(self) -> &'static str {
        match self {
            AssetImportChoice::FollowPreferences => "Follow Asset or Preferences",
            AssetImportChoice::Method(AssetImportMethod::Link) => "Link",
            AssetImportChoice::Method(AssetImportMethod::Append) => "Append",
            AssetImportChoice::Method(AssetImportMethod::AppendReuse) => "Append (Reuse Data)",
            AssetImportChoice::Method(AssetImportMethod::Pack) => "Pack",
        }
    }

    fn icon(self) -> Option<&'static str> {
        match self {
            AssetImportChoice::FollowPreferences => None,
            AssetImportChoice::Method(AssetImportMethod::Link) => Some("LINK_BLEND"),
            AssetImportChoice::Method(AssetImportMethod::Append | AssetImportMethod::AppendReuse) => {
                Some("APPEND_BLEND")
            }
            AssetImportChoice::Method(AssetImportMethod::Pack) => Some("PACKAGE"),
        }
    }

    fn of_identifier(identifier: &str) -> Option<AssetImportChoice> {
        AssetImportChoice::ALL.into_iter().find(|choice| choice.identifier() == identifier)
    }
}

pub fn preferred_import_methods() -> [(AssetImportMethod, &'static str, &'static str); 4] {
    [AssetImportMethod::Link, AssetImportMethod::Append, AssetImportMethod::AppendReuse, AssetImportMethod::Pack].map(
        |method| {
            let choice = AssetImportChoice::Method(method);

            (method, choice.identifier(), choice.title())
        },
    )
}

pub fn import_method_options(links: bool) -> Vec<ChoiceOption> {
    AssetImportChoice::ALL
        .into_iter()
        .filter(|choice| links || *choice != AssetImportChoice::Method(AssetImportMethod::Link))
        .map(|choice| ChoiceOption {
            identifier: choice.identifier().to_owned(),
            label: choice.title().to_owned(),
            icon: choice.icon().map(str::to_owned),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum AssetSettingChange {
    Filter { identifier: String, shown: bool },
    Access(AssetAccess),
    Import(AssetImportChoice),
    InstancesOnLink(bool),
    InstancesOnAppend(bool),
    ListDisplaySize(i64),
    ListColumnSize(i64),
}

fn whole_points(shown: &ShownValue) -> Option<i64> {
    match shown {
        ShownValue::Whole(points) => Some(*points),
        ShownValue::Real(points) => Some(points.round() as i64),
        _ => None,
    }
}

impl AssetSettingChange {
    pub fn of_property(path: &str, shown: &ShownValue) -> Option<AssetSettingChange> {
        match (path, shown) {
            (ASSET_ACCESS_PATH, ShownValue::Choice(chosen)) => {
                AssetAccess::of_identifier(chosen).map(AssetSettingChange::Access)
            }
            (IMPORT_METHOD_PATH, ShownValue::Choice(chosen)) => {
                AssetImportChoice::of_identifier(chosen).map(AssetSettingChange::Import)
            }
            (INSTANCES_ON_LINK_PATH, ShownValue::Flag(flag)) => Some(AssetSettingChange::InstancesOnLink(*flag)),
            (INSTANCES_ON_APPEND_PATH, ShownValue::Flag(flag)) => Some(AssetSettingChange::InstancesOnAppend(*flag)),
            (LIST_DISPLAY_SIZE_PATH, _) => whole_points(shown).map(AssetSettingChange::ListDisplaySize),
            (LIST_COLUMN_SIZE_PATH, _) => whole_points(shown).map(AssetSettingChange::ListColumnSize),
            (_, ShownValue::Flag(flag)) => {
                let identifier = path.strip_prefix(ASSET_FILTER_ROOT)?.strip_prefix('.')?;

                every_filter()
                    .any(|filter| filter == identifier)
                    .then(|| AssetSettingChange::Filter { identifier: identifier.to_owned(), shown: *flag })
            }
            _ => None,
        }
    }

    pub fn path(&self) -> String {
        match self {
            AssetSettingChange::Filter { identifier, .. } => format!("{ASSET_FILTER_ROOT}.{identifier}"),
            AssetSettingChange::Access(_) => ASSET_ACCESS_PATH.to_owned(),
            AssetSettingChange::Import(_) => IMPORT_METHOD_PATH.to_owned(),
            AssetSettingChange::InstancesOnLink(_) => INSTANCES_ON_LINK_PATH.to_owned(),
            AssetSettingChange::InstancesOnAppend(_) => INSTANCES_ON_APPEND_PATH.to_owned(),
            AssetSettingChange::ListDisplaySize(_) => LIST_DISPLAY_SIZE_PATH.to_owned(),
            AssetSettingChange::ListColumnSize(_) => LIST_COLUMN_SIZE_PATH.to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssetBrowserSettings {
    pub hidden_filters: BTreeSet<String>,
    pub access: AssetAccess,
    pub import: AssetImportChoice,
    pub instances_on_link: bool,
    pub instances_on_append: bool,
    pub list_display_size: i64,
    pub list_column_size: i64,
}

impl Default for AssetBrowserSettings {
    fn default() -> Self {
        Self {
            hidden_filters: BTreeSet::new(),
            access: AssetAccess::default(),
            import: AssetImportChoice::default(),
            instances_on_link: true,
            instances_on_append: false,
            list_display_size: STARTING_LIST_DISPLAY_SIZE,
            list_column_size: STARTING_LIST_COLUMN_SIZE,
        }
    }
}

impl AssetBrowserSettings {
    pub fn adopt(&mut self, change: AssetSettingChange) {
        match change {
            AssetSettingChange::Filter { identifier, shown: true } => {
                self.hidden_filters.remove(&identifier);
            }
            AssetSettingChange::Filter { identifier, shown: false } => {
                self.hidden_filters.insert(identifier);
            }
            AssetSettingChange::Access(access) => self.access = access,
            AssetSettingChange::Import(import) => self.import = import,
            AssetSettingChange::InstancesOnLink(flag) => self.instances_on_link = flag,
            AssetSettingChange::InstancesOnAppend(flag) => self.instances_on_append = flag,
            AssetSettingChange::ListDisplaySize(points) => {
                self.list_display_size = points.clamp(LIST_DISPLAY_SIZE_RANGE.0, LIST_DISPLAY_SIZE_RANGE.1);
            }
            AssetSettingChange::ListColumnSize(points) => {
                self.list_column_size = points.clamp(LIST_COLUMN_SIZE_RANGE.0, LIST_COLUMN_SIZE_RANGE.1);
            }
        }
    }

    pub fn shows(&self, entry: &AssetListEntry) -> bool {
        !self.hidden_filters.contains(type_filter(entry.id_type)) && self.access.shows(entry.is_online_only)
    }

    pub fn shown_values(&self) -> Vec<(String, ShownValue)> {
        let chosen = |identifier: &str| ShownValue::Choice(identifier.to_owned());
        let mut values = vec![
            (ASSET_ACCESS_PATH.to_owned(), chosen(self.access.identifier())),
            (IMPORT_METHOD_PATH.to_owned(), chosen(self.import.identifier())),
            (INSTANCES_ON_LINK_PATH.to_owned(), ShownValue::Flag(self.instances_on_link)),
            (INSTANCES_ON_APPEND_PATH.to_owned(), ShownValue::Flag(self.instances_on_append)),
            (LIST_DISPLAY_SIZE_PATH.to_owned(), ShownValue::Whole(self.list_display_size)),
            (LIST_COLUMN_SIZE_PATH.to_owned(), ShownValue::Whole(self.list_column_size)),
        ];

        values.extend(every_filter().map(|identifier| {
            (format!("{ASSET_FILTER_ROOT}.{identifier}"), ShownValue::Flag(!self.hidden_filters.contains(identifier)))
        }));

        values
    }

    fn import_method_of(&self, entry: &AssetListEntry, library: &ListedAssetLibrary) -> AssetImportMethod {
        if entry.weak_reference.asset_library_type == AssetLibraryType::Essentials {
            return AssetImportMethod::AppendReuse;
        }

        match self.import {
            AssetImportChoice::Method(method) => method,
            AssetImportChoice::FollowPreferences if entry.metadata.use_own_import_method => {
                entry.metadata.preferred_import_method
            }
            AssetImportChoice::FollowPreferences => library.import_method.unwrap_or_default(),
        }
    }

    fn uses_instance(&self, import_method: AssetImportMethod) -> bool {
        match import_method {
            AssetImportMethod::Link | AssetImportMethod::Pack => self.instances_on_link,
            AssetImportMethod::Append | AssetImportMethod::AppendReuse => self.instances_on_append,
        }
    }

    pub fn dragged_asset(&self, entry: &AssetListEntry, choices: &AssetLibraryChoices) -> Option<DraggedAsset> {
        let source = match &entry.local_data_block {
            Some(block) => DraggedAssetSource::ThisProject { data_block: block.id },
            None if entry.is_online_only => return None,
            None => {
                let library = library_holding(&entry.weak_reference, choices)?;
                let folder = library.path.as_deref()?.trim_end_matches('/');
                let import_method = self.import_method_of(entry, library);

                DraggedAssetSource::Library {
                    path: format!("{folder}/{}", entry.weak_reference.relative_asset_identifier),
                    import_method,
                    uses_instance: self.uses_instance(import_method),
                }
            }
        };

        Some(DraggedAsset { name: entry.name.clone(), id_type: entry.id_type, source })
    }
}

fn library_holding<'choices>(
    reference: &AssetWeakReference,
    choices: &'choices AssetLibraryChoices,
) -> Option<&'choices ListedAssetLibrary> {
    choices.libraries.iter().find(|listed| match (&listed.library, reference.asset_library_type) {
        (AssetLibraryReference::Essentials, AssetLibraryType::Essentials) => true,
        (AssetLibraryReference::Custom { name }, AssetLibraryType::Custom) => {
            *name == reference.asset_library_identifier
        }
        _ => false,
    })
}

pub fn links_from(library: &AssetLibraryReference, choices: &AssetLibraryChoices) -> bool {
    !choices.libraries.iter().any(|listed| {
        listed.library == *library && listed.is_remote && matches!(library, AssetLibraryReference::Custom { .. })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chair() -> AssetListEntry {
        AssetListEntry {
            name: "Chair".to_owned(),
            id_type: AssetIdType::Collection,
            weak_reference: AssetWeakReference {
                asset_library_type: AssetLibraryType::Custom,
                asset_library_identifier: "Props".to_owned(),
                relative_asset_identifier: "seats.melyth/Collection/Chair".to_owned(),
            },
            metadata: Default::default(),
            file_path: "seats.melyth".to_owned(),
            local_data_block: None,
            is_online_only: false,
            online_files: Vec::new(),
            preview_url: None,
        }
    }

    fn props(import_method: AssetImportMethod) -> AssetLibraryChoices {
        AssetLibraryChoices {
            libraries: vec![ListedAssetLibrary {
                library: AssetLibraryReference::Custom { name: "Props".to_owned() },
                name: "Props".to_owned(),
                path: Some("/work/props/".to_owned()),
                is_editable: true,
                is_remote: false,
                has_remote_part: false,
                import_method: Some(import_method),
            }],
            online_access: false,
            bundled_modifiers: Vec::new(),
        }
    }

    #[test]
    fn a_library_asset_follows_its_library_until_the_browser_or_the_asset_says_otherwise() {
        let mut settings = AssetBrowserSettings::default();
        let mut entry = chair();
        let choices = props(AssetImportMethod::Pack);
        let source = |settings: &AssetBrowserSettings, entry: &AssetListEntry| {
            settings.dragged_asset(entry, &choices).map(|dragged| dragged.source)
        };
        let from_library = |import_method, uses_instance| {
            Some(DraggedAssetSource::Library {
                path: "/work/props/seats.melyth/Collection/Chair".to_owned(),
                import_method,
                uses_instance,
            })
        };

        assert_eq!(source(&settings, &entry), from_library(AssetImportMethod::Pack, true));

        entry.metadata.use_own_import_method = true;
        entry.metadata.preferred_import_method = AssetImportMethod::Append;

        assert_eq!(source(&settings, &entry), from_library(AssetImportMethod::Append, false));

        settings.adopt(AssetSettingChange::Import(AssetImportChoice::Method(AssetImportMethod::Link)));

        assert_eq!(source(&settings, &entry), from_library(AssetImportMethod::Link, true));
    }

    #[test]
    fn a_type_filter_turned_off_hides_that_type_and_reads_back() {
        let mut settings = AssetBrowserSettings::default();
        let path = "file_browser.filter_asset_id.filter_group";
        let Some(change) = AssetSettingChange::of_property(path, &ShownValue::Flag(false)) else {
            panic!("the row is not a setting")
        };

        assert_eq!(change.path(), path);
        assert!(settings.shows(&chair()));

        settings.adopt(change);

        assert!(!settings.shows(&chair()));
        assert!(settings.shown_values().contains(&(path.to_owned(), ShownValue::Flag(false))));
    }
}
