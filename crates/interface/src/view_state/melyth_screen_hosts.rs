use melyth_action_values::document::history_marker::HistoryMarker;
use melyth_actions::render_gpu_core::OrbitCamera;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::popup::shelf_view::ShelfView;
use crate::text_editors::info_log::{InfoLog, InfoReportKind};
use melyth_actions::outliner_view::outliner_settings::{OutlinerFilters, OutlinerSearch};
use melyth_foundation::file_browser_view::file_browser_settings::FileBrowserSettings;
use melyth_foundation::file_browser_view::file_browser_settings_store::FileBrowserSettingsStore;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use std::collections::BTreeMap;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::screen::screen_area_tree::KeptSettings;
use crate::view_state::asset_browser_view_state::AssetBrowserViewState;
use crate::view_state::file_browser_view_state::FileBrowserViewState;
use crate::view_state::file_select_operation::{FileSelectReply, PROJECT_EXTENSION};
use crate::view_state::l16_tools_host_state::L16ToolsHostState;
use crate::view_state::node_editor_place::NodeEditorPlace;
use crate::view_state::playback_hold::PlaybackHold;
use crate::view_state::screen_view_inputs::ScreenViewStamp;
use crate::view_state::spreadsheet_view_settings::SpreadsheetViewSettings;

pub const STANDARD_PREVIEW_SIDE: u32 = 120;

pub type AreaKey = (String, i64);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedOutlinerView {
    pub filters: OutlinerFilters,
    pub search: OutlinerSearch,
    pub open_state: BTreeMap<String, bool>,
}

pub struct SpreadsheetHost {
    pub settings: SpreadsheetViewSettings,
    pub shown_rows: Option<Range<usize>>,
}

pub struct ScreenHosts {
    pub node_places: HashMap<AreaKey, NodeEditorPlace>,
    pub file_browsers: HashMap<AreaKey, FileBrowserViewState>,
    pub asset_browsers: HashMap<AreaKey, AssetBrowserViewState>,
    pub spreadsheets: HashMap<AreaKey, SpreadsheetHost>,
    pub info_log: InfoLog,
    pub shows_melyth_tools: bool,
    pub preview_side: u32,
    pub preferences_values: Option<AppWindowSnapshot>,
    pub outliner_saved: HashMap<String, SavedOutlinerView>,
    pub shown_images: HashMap<AreaKey, u64>,
    pub unpinned_image: Option<u64>,
    pub last_operation_owner: Option<(HistoryMarker, AreaKey)>,
    pub drawn_view_cameras: HashMap<u32, OrbitCamera>,
    pub chrome_digests: HashMap<AreaKey, u64>,
    pub shelf_views: HashMap<String, ShelfView>,
    pub shelf_view_revision: u64,
    pub shelf_tool: Option<String>,
    pub view_stamp: ScreenViewStamp,
    pub file_select_reply: Option<FileSelectReply>,
    pub l16_tools: HashMap<AreaKey, L16ToolsHostState>,
    pub playback_hold: PlaybackHold,
}

impl Default for ScreenHosts {
    fn default() -> Self {
        Self {
            node_places: HashMap::new(),
            file_browsers: HashMap::new(),
            asset_browsers: HashMap::new(),
            spreadsheets: HashMap::new(),
            info_log: InfoLog::default(),
            shows_melyth_tools: false,
            preview_side: STANDARD_PREVIEW_SIDE,
            preferences_values: None,
            outliner_saved: HashMap::new(),
            shown_images: HashMap::new(),
            unpinned_image: None,
            last_operation_owner: None,
            drawn_view_cameras: HashMap::new(),
            chrome_digests: HashMap::new(),
            shelf_views: HashMap::new(),
            shelf_view_revision: 0,
            shelf_tool: None,
            view_stamp: ScreenViewStamp::default(),
            file_select_reply: None,
            l16_tools: HashMap::new(),
            playback_hold: PlaybackHold::default(),
        }
    }
}

fn forget_unshown<Settings>(
    held: &mut HashMap<AreaKey, Settings>,
    kind: KeptSettings,
    shown: &HashSet<(AreaKey, KeptSettings)>,
) -> usize {
    let held_before = held.len();

    held.retain(|key, _| shown.contains(&(key.clone(), kind)));

    held_before - held.len()
}

impl ScreenHosts {
    pub fn forget_unshown_settings(&mut self, shown: &HashSet<(AreaKey, KeptSettings)>) -> usize {
        forget_unshown(&mut self.chrome_digests, KeptSettings::Viewport, shown);

        forget_unshown(&mut self.l16_tools, KeptSettings::Viewport, shown)
            + forget_unshown(&mut self.node_places, KeptSettings::Nodes, shown)
            + forget_unshown(&mut self.file_browsers, KeptSettings::Files, shown)
            + forget_unshown(&mut self.asset_browsers, KeptSettings::Assets, shown)
            + forget_unshown(&mut self.spreadsheets, KeptSettings::Spreadsheet, shown)
    }

    pub fn node_place(&mut self, key: &AreaKey, kind: NodeEditorKind) -> &mut NodeEditorPlace {
        let preview_side = self.preview_side;
        let place = self
            .node_places
            .entry(key.clone())
            .or_insert_with(|| NodeEditorPlace { kind, ..NodeEditorPlace::default() });

        place.kind = kind;
        place.preview_side = preview_side;

        place
    }

    pub fn file_browser(&mut self, key: &AreaKey) -> &mut FileBrowserViewState {
        self.file_browsers.entry(key.clone()).or_insert_with(|| {
            let home = home_directory();
            let standard = FileBrowserSettings::default();
            let settings = FileBrowserSettingsStore::starting_settings(
                &format!("{}#{}", key.0, key.1),
                standard.filters,
                standard.shows_hidden,
            );
            let mut state = FileBrowserViewState::new(&home, BTreeSet::from([PROJECT_EXTENSION.to_owned()]), settings);

            state.shows_places = OtherEditor::FileBrowser.shows_toolbar_at_first(&key.0);

            state
        })
    }

    pub fn asset_browser(&mut self, key: &AreaKey) -> &mut AssetBrowserViewState {
        self.asset_browsers.entry(key.clone()).or_insert_with(|| {
            let mut state = AssetBrowserViewState::new();

            state.shows_places = OtherEditor::AssetBrowser.shows_toolbar_at_first(&key.0);

            state
        })
    }

    pub fn record_operator(&mut self, operator: &str) {
        self.info_log.record(InfoReportKind::Operation, &format!("melyth.ops.{operator}()"));
    }

    pub fn shelf_view(&mut self, shelf_id: &str, preview_points: f32) -> &mut ShelfView {
        self.shelf_views.entry(shelf_id.to_owned()).or_insert_with(|| ShelfView::starting(preview_points, true))
    }

    pub fn adopt_shelf_tool(&mut self, tool: Option<String>) -> bool {
        if self.shelf_tool == tool {
            return false;
        }

        self.shelf_tool = tool;

        true
    }

    pub fn note_shelf_view_changed(&mut self) {
        self.shelf_view_revision += 1;
    }

    pub fn spreadsheet(&mut self, key: &AreaKey) -> &mut SpreadsheetHost {
        self.spreadsheets
            .entry(key.clone())
            .or_insert_with(|| SpreadsheetHost { settings: SpreadsheetViewSettings::default(), shown_rows: None })
    }
}

pub fn home_directory() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "/".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_of_an_area_are_forgotten_once_it_shows_another_editor() {
        let mut hosts = ScreenHosts::default();
        let key = |area| ("layout".to_owned(), area);

        hosts.spreadsheet(&key(1));
        hosts.spreadsheet(&key(2));
        hosts.spreadsheet(&key(3));

        let shown = HashSet::from([(key(1), KeptSettings::Spreadsheet), (key(2), KeptSettings::Nodes)]);

        assert_eq!(hosts.forget_unshown_settings(&shown), 2);
        assert!(hosts.spreadsheets.contains_key(&key(1)));
        assert_eq!(hosts.forget_unshown_settings(&shown), 0);
    }
}
