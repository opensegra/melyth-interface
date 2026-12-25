use crate::data_browsers::file_browser_snapshot::BrowserPrompt;
use crate::view_state::file_select_operation::{FileSelectOperation, FileSelectProperties, FileSelectRequest};
use crate::view_state::melyth_file_select::FileSelectState;
use melyth_foundation::file_browser_view::file_browser_entry::FileBrowserEntry;
use melyth_foundation::file_browser_view::file_browser_location::{FileBrowserLocation, standardized_path};
use melyth_foundation::file_browser_view::file_browser_settings::{FileBrowserSettings, FileRecursion};
use melyth_foundation::file_browser_view::file_selection::FileSelection;
use melyth_interface_draw::draw_list::PictureId;
use std::collections::{BTreeMap, BTreeSet};

pub const STANDARD_DAY_PATTERN: &str = "dd-MM-yyyy";

pub const STANDARD_TIME_PATTERN: &str = "HH:mm";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListingQuery {
    pub directory: String,
    pub search: String,
    pub depth: i64,
    pub browses_library: bool,
    pub filters_data_blocks: bool,
    pub shows_assets_only: bool,
    pub hidden_data_block_categories: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileBrowserViewState {
    pub location: FileBrowserLocation,
    pub search: String,
    pub settings: FileBrowserSettings,
    pub selection: FileSelection,
    pub bookmarks: Vec<String>,
    pub recent_files: Vec<String>,
    pub home_directory: String,
    pub project_extensions: BTreeSet<String>,
    pub utc_offset_seconds: i64,
    pub shows_places: bool,
    pub shows_path_bar: bool,
    pub shows_system: bool,
    pub shows_recent: bool,
    pub icloud_drive_path: Option<String>,
    pub opens_folders_on_single_click: bool,
    pub import_handler_labels: BTreeMap<String, String>,
    pub date_pattern: Option<String>,
    pub default_day_pattern: String,
    pub time_pattern: String,
    pub select: Option<FileSelectState>,
    pub select_operation: Option<FileSelectOperation>,
    pub select_properties: FileSelectProperties,
    pub renaming_path: Option<String>,
    pub prompt: Option<BrowserPrompt>,
    pub filters_data_blocks: bool,
    pub shows_assets_only: bool,
    pub hidden_data_block_categories: BTreeSet<String>,
    pub listed: Vec<FileBrowserEntry>,
    pub listed_query: Option<ListingQuery>,
    pub volumes: Option<Vec<String>>,
    pub pictures: BTreeMap<String, PictureId>,
    pub next_picture: u64,
}

impl FileBrowserViewState {
    pub fn new(home_directory: &str, project_extensions: BTreeSet<String>, settings: FileBrowserSettings) -> Self {
        Self {
            location: FileBrowserLocation::new(home_directory),
            search: String::new(),
            settings,
            selection: FileSelection::new(),
            bookmarks: Vec::new(),
            recent_files: Vec::new(),
            home_directory: standardized_path(home_directory),
            project_extensions,
            utc_offset_seconds: 0,
            shows_places: true,
            shows_path_bar: true,
            shows_system: true,
            shows_recent: true,
            icloud_drive_path: None,
            opens_folders_on_single_click: false,
            import_handler_labels: BTreeMap::new(),
            date_pattern: None,
            default_day_pattern: STANDARD_DAY_PATTERN.to_owned(),
            time_pattern: STANDARD_TIME_PATTERN.to_owned(),
            select: None,
            select_operation: None,
            select_properties: FileSelectProperties::default(),
            renaming_path: None,
            prompt: None,
            filters_data_blocks: true,
            shows_assets_only: false,
            hidden_data_block_categories: BTreeSet::new(),
            listed: Vec::new(),
            listed_query: None,
            volumes: None,
            pictures: BTreeMap::new(),
            next_picture: 1,
        }
    }

    pub fn browses_library(&self) -> bool {
        self.select.as_ref().is_some_and(|select| select.browses_library)
            || self.settings.recursion == FileRecursion::ProjectFile
    }

    pub fn shown_entries(&self) -> Vec<FileBrowserEntry> {
        let listed = self.settings.listed(&self.listed);

        match &self.select {
            Some(select) => listed.into_iter().filter(|entry| select.lists(entry)).collect(),
            None => listed,
        }
    }

    pub fn begin_select(&mut self, select: Option<FileSelectState>) {
        if let Some(directory) = select.as_ref().and_then(|select| select.directory.clone()) {
            self.location.go_to(&directory);
        }

        self.selection.reset();
        self.listed_query = None;
        self.select = select;
    }

    pub fn begin_file_select(&mut self, request: FileSelectRequest) {
        let FileSelectRequest { operation, directory, filename } = request;
        let select = operation.select_state(directory, filename);

        self.select_properties = FileSelectProperties::of_operation(&operation);
        self.select_operation = Some(operation);
        self.begin_select(Some(select));
    }
}
