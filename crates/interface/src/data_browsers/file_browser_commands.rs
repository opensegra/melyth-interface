use crate::data_browsers::asset_browser_settings::AssetSettingChange;
use crate::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use crate::view_state::file_format_settings::{FORMAT_SETTING_PREFIX, format_setting_path};
use crate::view_state::file_select_operation::FileSelectFlag;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_foundation::file_browser_view::file_bookmarks::FileBookmarkMove;
use std::collections::BTreeSet;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::data_browsers::file_browser_snapshot::{BrowserDisplayMode, BrowserSortColumn};
use melyth_foundation::names::name_words::words_after;

pub const GO_BACK: &str = OperatorId::FILE_PREVIOUS.idname();
pub const GO_FORWARD: &str = OperatorId::FILE_NEXT.idname();
pub const GO_UP: &str = OperatorId::FILE_PARENT.idname();
pub const REFRESH: &str = OperatorId::FILE_REFRESH.idname();
pub const ADD_BOOKMARK: &str = OperatorId::FILE_BOOKMARK_ADD.idname();
pub const REMOVE_BOOKMARK: &str = OperatorId::FILE_BOOKMARK_DELETE.idname();
pub const SELECT_NONE: &str = "file.select_none";
pub const DIRECTORY_PATH: &str = "file_browser.directory";
pub const SEARCH_PATH: &str = "file_browser.filter_search";
pub const DISPLAY_MODE_PATH: &str = "file_browser.display_type";
pub const SORT_PATH: &str = "file_browser.sort_method";
pub const RECURSION_PATH: &str = "file_browser.recursion_level";
pub const DISPLAY_SIZE_PATH: &str = "file_browser.display_size";
pub const RENAME_PATH: &str = "file_browser.rename";
pub const NEW_FOLDER: &str = OperatorId::FILE_DIRECTORY_NEW.idname();
pub const START_RENAME: &str = OperatorId::FILE_RENAME.idname();
pub const CANCEL_RENAME: &str = "file.rename_cancel";
pub const DELETE: &str = OperatorId::FILE_DELETE.idname();
pub const CREATE_DIRECTORY: &str = "file.directory_create";
pub const DISMISS_PROMPT: &str = "file.prompt_dismiss";
pub const FILENAME_PATH: &str = "file_browser.filename";
pub const SELECT_EXECUTE: &str = "file.select_execute";
pub const SELECT_CANCEL: &str = OperatorId::FILE_CANCEL.idname();
pub const OPEN_POPUP: &str = "file_browser.open_popup";
pub const MENU_PREFIX: &str = "menu.";
pub const DISPLAY_SIZE_RANGE: (i64, i64) = (16, 256);
pub const USE_FILTER_PATH: &str = "file_browser.use_filter";
pub const SHOW_HIDDEN_PATH: &str = "file_browser.show_hidden";
pub const SOURCE_LIST_PATH: &str = "file_browser.show_region_toolbar";
pub const SHOWS_SIZE_PATH: &str = "file_browser.show_details_size";
pub const SHOWS_DATE_PATH: &str = "file_browser.show_details_datetime";
pub const REVERSED_PATH: &str = "file_browser.use_sort_invert";
pub const ASSET_LIBRARY_PATH: &str = "file_browser.asset_library";
pub const DATA_BLOCK_FILTER_PATH: &str = "file_browser.use_filter_blendid";
pub const ASSETS_ONLY_PATH: &str = "file_browser.use_filter_asset_only";
pub const ASSET_DETAILS_TOGGLE: &str = "property.show_region_tool_props";
pub const ASSET_ROOT: &str = "file_browser.asset";
pub const ASSET_METADATA_ROOT: &str = "file_browser.asset_metadata";
pub const ASSET_NAME_PATH: &str = "file_browser.asset.name";
pub const ASSET_SOURCE_PATH: &str = "file_browser.asset.asset_path_dummy";
pub const ASSET_FIELD_PREFIX: &str = "file_browser.asset_metadata.";
pub const ASSET_CATALOG_ID_PATH: &str = "file_browser.asset_metadata.catalog_id";
pub const ASSET_CATALOG_NAME_PATH: &str = "file_browser.asset_metadata.catalog_simple_name";
pub const ASSET_PREFERS_OWN_IMPORT_PATH: &str = "file_browser.asset_metadata.use_preferred_import_method";
pub const ASSET_IMPORT_METHOD_PATH: &str = "file_browser.asset_metadata.preferred_import_method";
pub const FILE_BROWSER_ROOT: &str = "file_browser";
pub const DATA_BLOCK_KIND_ROOT: &str = "file_browser.filter_id";
const DATA_BLOCK_KIND_PREFIX: &str = "file_browser.filter_id.";
const KIND_FILTER_PREFIX: &str = "file_browser.use_filter_";
const RECORDED_KIND_NAMES: [(&str, &str); 1] = [("project", "melyth")];
const GO_TO: &str = OperatorId::FILE_SELECT_BOOKMARK.idname();
const SELECT: &str = OperatorId::FILE_SELECT.idname();
const OPEN: &str = OperatorId::FILE_EXECUTE.idname();
const SORT_COLUMN: &str = "file.sort_column";
const BOX_SELECT: &str = OperatorId::FILE_SELECT_BOX.idname();
const WALK: &str = OperatorId::FILE_SELECT_WALK.idname();
const SELECT_ALL: &str = OperatorId::FILE_SELECT_ALL.idname();
const CLEANUP_BOOKMARKS: &str = OperatorId::FILE_BOOKMARK_CLEANUP.idname();
const MOVE_BOOKMARK: &str = OperatorId::FILE_BOOKMARK_MOVE.idname();
const RESET_RECENT: &str = OperatorId::FILE_RESET_RECENT.idname();
const TOGGLE_HIDDEN_FILES: &str = OperatorId::FILE_HIDEDOT.idname();
const RESTORE_OPERATOR_DEFAULTS: &str = OperatorId::WM_OPERATOR_DEFAULTS.idname();
const INCREMENT_FILENAME: &str = OperatorId::FILE_FILENUM.idname();

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BrowserBoxMode {
    Set,
    Add,
    Subtract,
}

impl BrowserBoxMode {
    fn word(self) -> &'static str {
        match self {
            BrowserBoxMode::Set => "set",
            BrowserBoxMode::Add => "add",
            BrowserBoxMode::Subtract => "subtract",
        }
    }

    fn of_word(word: &str) -> Option<BrowserBoxMode> {
        [BrowserBoxMode::Set, BrowserBoxMode::Add, BrowserBoxMode::Subtract]
            .into_iter()
            .find(|mode| mode.word() == word)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BrowserWalkDirection {
    Up,
    Down,
    Left,
    Right,
}

impl BrowserWalkDirection {
    pub fn of_key(key: &str) -> Option<BrowserWalkDirection> {
        match key {
            "up" => Some(BrowserWalkDirection::Up),
            "down" => Some(BrowserWalkDirection::Down),
            "left" => Some(BrowserWalkDirection::Left),
            "right" => Some(BrowserWalkDirection::Right),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            BrowserWalkDirection::Up => "up",
            BrowserWalkDirection::Down => "down",
            BrowserWalkDirection::Left => "left",
            BrowserWalkDirection::Right => "right",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BrowserSelectAll {
    Toggle,
    Select,
    Deselect,
    Invert,
}

impl BrowserSelectAll {
    fn of_choice(choice: &OperatorChoice) -> BrowserSelectAll {
        match choice.first_word() {
            Some(ChoiceWord::Select) => BrowserSelectAll::Select,
            Some(ChoiceWord::Deselect) => BrowserSelectAll::Deselect,
            Some(ChoiceWord::Invert) => BrowserSelectAll::Invert,
            _ => BrowserSelectAll::Toggle,
        }
    }

    fn word(self) -> &'static str {
        match self {
            BrowserSelectAll::Toggle => "toggle",
            BrowserSelectAll::Select => "select",
            BrowserSelectAll::Deselect => "deselect",
            BrowserSelectAll::Invert => "invert",
        }
    }
}

fn bookmark_move_of(choice: &OperatorChoice) -> FileBookmarkMove {
    match choice.first_word() {
        Some(ChoiceWord::Bottom) => FileBookmarkMove::Bottom,
        Some(ChoiceWord::Up) => FileBookmarkMove::Up,
        Some(ChoiceWord::Down) => FileBookmarkMove::Down,
        _ => FileBookmarkMove::Top,
    }
}

fn bookmark_move_word(bookmark_move: FileBookmarkMove) -> &'static str {
    match bookmark_move {
        FileBookmarkMove::Top => "top",
        FileBookmarkMove::Bottom => "bottom",
        FileBookmarkMove::Up => "up",
        FileBookmarkMove::Down => "down",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BrowserWalk {
    pub direction: BrowserWalkDirection,
    pub columns: usize,
    pub rows_are_columns: bool,
    pub extend: bool,
    pub fill: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FileBrowserCommand {
    GoBack,
    GoForward,
    GoUp,
    Refresh,
    AddBookmark,
    RemoveBookmark { path: String },
    GoTo { path: String },
    Select { index: usize, extend: bool, fill: bool },
    SelectNone,
    Open { index: usize },
    Walk(BrowserWalk),
    BoxSelect { indices: BTreeSet<usize>, mode: BrowserBoxMode },
    SortByColumn(BrowserSortColumn),
    SetDirectory(String),
    SetSearch(String),
    SetDisplayMode(BrowserDisplayMode),
    SetSortMethod(BrowserSortColumn),
    SetRecursion(String),
    SetDisplaySizePoints(i64),
    NewFolder,
    StartRename,
    FinishRename(String),
    CancelRename,
    Delete,
    CreateDirectory,
    DismissPrompt,
    SetUseFilter(bool),
    SetShowHidden(bool),
    SetShowsPlaces(bool),
    SetShowsSize(bool),
    SetShowsDate(bool),
    SetReversed(bool),
    SetKindShown { identifier: String, shown: bool },
    SetAssetLibrary(String),
    SetFiltersDataBlocks(bool),
    SetShowsAssetsOnly(bool),
    SetDataBlockKindShown { identifier: String, shown: bool },
    SetAssetSetting(AssetSettingChange),
    SetFilename(String),
    ExecuteSelect,
    CancelSelect,
    OpenPopup { popup: FileBrowserPopover },
    ToggleAssetDetails,
    SetOperatorFlag { flag: FileSelectFlag, shown: bool },
    SelectAll(BrowserSelectAll),
    CleanupBookmarks,
    MoveBookmark(FileBookmarkMove),
    ResetRecent,
    ToggleHiddenFiles,
    IncrementFilename(i64),
    SetFormatSetting { field: String, shown: ShownValue },
    RestoreOperatorDefaults,
}

pub fn go_to_operator_id(path: &str) -> String {
    format!("{GO_TO}:{path}")
}

pub fn remove_bookmark_operator_id(path: &str) -> String {
    format!("{REMOVE_BOOKMARK}:{path}")
}

pub fn select_operator_id(index: usize, extend: bool, fill: bool) -> String {
    let extend_word = if extend { "_extend" } else { "" };
    let fill_word = if fill { "_fill" } else { "" };

    format!("{SELECT}{extend_word}{fill_word}:{index}")
}

pub fn open_operator_id(index: usize) -> String {
    format!("{OPEN}:{index}")
}

pub fn sort_column_operator_id(sort: BrowserSortColumn) -> String {
    format!("{SORT_COLUMN}:{}", sort.identifier())
}

pub fn box_select_operator_id(indices: &BTreeSet<usize>, mode: BrowserBoxMode) -> String {
    let listed: Vec<String> = indices.iter().map(usize::to_string).collect();

    format!("{BOX_SELECT}_{}:{}", mode.word(), listed.join(","))
}

pub fn walk_operator_id(walk: BrowserWalk) -> String {
    format!(
        "{WALK}:{}:{}:{}:{}:{}",
        walk.direction.word(),
        walk.columns,
        u8::from(walk.rows_are_columns),
        u8::from(walk.extend),
        u8::from(walk.fill)
    )
}

fn parse_walk(argument: &str) -> Option<FileBrowserCommand> {
    let words: Vec<&str> = argument.split(':').collect();
    let [direction, columns, rows_are_columns, extend, fill] = words.as_slice() else { return None };

    let direction = BrowserWalkDirection::of_key(direction)?;
    let flag = |word: &str| match word {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    };

    Some(FileBrowserCommand::Walk(BrowserWalk {
        direction,
        columns: columns.parse().ok()?,
        rows_are_columns: flag(rows_are_columns)?,
        extend: flag(extend)?,
        fill: flag(fill)?,
    }))
}

pub fn open_popup_operator_id(popup_id: &str) -> String {
    format!("{OPEN_POPUP}:{popup_id}")
}

pub fn kind_filter_path(identifier: &str) -> String {
    let recorded =
        RECORDED_KIND_NAMES.iter().find(|(kind, _)| *kind == identifier).map_or(identifier, |(_, recorded)| *recorded);

    format!("{KIND_FILTER_PREFIX}{recorded}")
}

fn kind_of_filter_path(path: &str) -> Option<&str> {
    let recorded = path.strip_prefix(KIND_FILTER_PREFIX).filter(|recorded| !recorded.is_empty())?;

    Some(RECORDED_KIND_NAMES.iter().find(|(_, name)| *name == recorded).map_or(recorded, |(kind, _)| *kind))
}

pub fn data_block_kind_path(identifier: &str) -> String {
    format!("{DATA_BLOCK_KIND_PREFIX}{identifier}")
}

fn parse_select(name: &str, argument: &str) -> Option<FileBrowserCommand> {
    let suffix = name.strip_prefix(SELECT)?;
    let (extend, fill) = match suffix {
        "" => (false, false),
        "_extend" => (true, false),
        "_fill" => (false, true),
        "_extend_fill" => (true, true),
        _ => return None,
    };

    argument.parse().ok().map(|index| FileBrowserCommand::Select { index, extend, fill })
}

fn parse_box_select(name: &str, argument: &str) -> Option<FileBrowserCommand> {
    let mode = BrowserBoxMode::of_word(name.strip_prefix(BOX_SELECT)?.strip_prefix('_')?)?;
    let indices = argument
        .split(',')
        .filter(|listed| !listed.is_empty())
        .map(|listed| listed.parse::<usize>().ok())
        .collect::<Option<BTreeSet<usize>>>()?;

    Some(FileBrowserCommand::BoxSelect { indices, mode })
}

pub(crate) fn parse_operator(operator_id: &str) -> Option<FileBrowserCommand> {
    match operator_id {
        GO_BACK => return Some(FileBrowserCommand::GoBack),
        GO_FORWARD => return Some(FileBrowserCommand::GoForward),
        GO_UP => return Some(FileBrowserCommand::GoUp),
        REFRESH => return Some(FileBrowserCommand::Refresh),
        ADD_BOOKMARK => return Some(FileBrowserCommand::AddBookmark),
        SELECT_NONE => return Some(FileBrowserCommand::SelectNone),
        NEW_FOLDER => return Some(FileBrowserCommand::NewFolder),
        START_RENAME => return Some(FileBrowserCommand::StartRename),
        CANCEL_RENAME => return Some(FileBrowserCommand::CancelRename),
        DELETE => return Some(FileBrowserCommand::Delete),
        CREATE_DIRECTORY => return Some(FileBrowserCommand::CreateDirectory),
        DISMISS_PROMPT => return Some(FileBrowserCommand::DismissPrompt),
        SELECT_EXECUTE => return Some(FileBrowserCommand::ExecuteSelect),
        SELECT_CANCEL => return Some(FileBrowserCommand::CancelSelect),
        _ => {}
    }

    let (name, argument) = operator_id.split_once(':')?;

    match name {
        GO_TO if !argument.is_empty() => Some(FileBrowserCommand::GoTo { path: argument.to_owned() }),
        REMOVE_BOOKMARK if !argument.is_empty() => {
            Some(FileBrowserCommand::RemoveBookmark { path: argument.to_owned() })
        }
        OPEN => argument.parse().ok().map(|index| FileBrowserCommand::Open { index }),
        WALK => parse_walk(argument),
        SORT_COLUMN => BrowserSortColumn::of_identifier(argument).map(FileBrowserCommand::SortByColumn),
        _ if name.starts_with(BOX_SELECT) => parse_box_select(name, argument),
        _ => parse_select(name, argument),
    }
}

pub(crate) fn parse_property(path: &str, shown: &ShownValue) -> Option<FileBrowserCommand> {
    if let Some(field) = path.strip_prefix(FORMAT_SETTING_PREFIX) {
        return Some(FileBrowserCommand::SetFormatSetting { field: field.to_owned(), shown: shown.clone() });
    }

    if let Some(change) = AssetSettingChange::of_property(path, shown) {
        return Some(FileBrowserCommand::SetAssetSetting(change));
    }

    match (path, shown) {
        (DIRECTORY_PATH, ShownValue::Text(text)) => Some(FileBrowserCommand::SetDirectory(text.clone())),
        (SEARCH_PATH, ShownValue::Text(text)) => Some(FileBrowserCommand::SetSearch(text.clone())),
        (FILENAME_PATH, ShownValue::Text(text)) => Some(FileBrowserCommand::SetFilename(text.clone())),
        (DISPLAY_MODE_PATH, ShownValue::Choice(identifier)) => {
            BrowserDisplayMode::of_identifier(identifier).map(FileBrowserCommand::SetDisplayMode)
        }
        (SORT_PATH, ShownValue::Choice(identifier)) => {
            BrowserSortColumn::of_identifier(identifier).map(FileBrowserCommand::SetSortMethod)
        }
        (RECURSION_PATH, ShownValue::Choice(identifier)) => Some(FileBrowserCommand::SetRecursion(identifier.clone())),
        (DISPLAY_SIZE_PATH, ShownValue::Whole(points)) => Some(FileBrowserCommand::SetDisplaySizePoints(*points)),
        (DISPLAY_SIZE_PATH, ShownValue::Real(points)) => {
            Some(FileBrowserCommand::SetDisplaySizePoints(points.round() as i64))
        }
        (RENAME_PATH, ShownValue::Text(name)) => Some(FileBrowserCommand::FinishRename(name.clone())),
        (USE_FILTER_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetUseFilter(*flag)),
        (SHOW_HIDDEN_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetShowHidden(*flag)),
        (SOURCE_LIST_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetShowsPlaces(*flag)),
        (SHOWS_SIZE_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetShowsSize(*flag)),
        (SHOWS_DATE_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetShowsDate(*flag)),
        (REVERSED_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetReversed(*flag)),
        (ASSET_LIBRARY_PATH, ShownValue::Choice(identifier)) => {
            Some(FileBrowserCommand::SetAssetLibrary(identifier.clone()))
        }
        (DATA_BLOCK_FILTER_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetFiltersDataBlocks(*flag)),
        (ASSETS_ONLY_PATH, ShownValue::Flag(flag)) => Some(FileBrowserCommand::SetShowsAssetsOnly(*flag)),
        (_, ShownValue::Flag(flag)) => {
            if let Some(operator_flag) = FileSelectFlag::of_path(path) {
                return Some(FileBrowserCommand::SetOperatorFlag { flag: operator_flag, shown: *flag });
            }
            if let Some(identifier) =
                words_after(path, &["file_browser", "filter_id"], '.').filter(|identifier| !identifier.is_empty())
            {
                return Some(FileBrowserCommand::SetDataBlockKindShown {
                    identifier: identifier.to_owned(),
                    shown: *flag,
                });
            }

            let identifier = kind_of_filter_path(path)?;

            Some(FileBrowserCommand::SetKindShown { identifier: identifier.to_owned(), shown: *flag })
        }
        _ => None,
    }
}

impl FileBrowserCommand {
    pub fn of_operator(operator: OperatorId, choice: &OperatorChoice) -> Option<FileBrowserCommand> {
        let command = match operator {
            OperatorId::FILE_PREVIOUS => FileBrowserCommand::GoBack,
            OperatorId::FILE_NEXT => FileBrowserCommand::GoForward,
            OperatorId::FILE_PARENT => FileBrowserCommand::GoUp,
            OperatorId::FILE_REFRESH => FileBrowserCommand::Refresh,
            OperatorId::FILE_BOOKMARK_ADD => FileBrowserCommand::AddBookmark,
            OperatorId::FILE_BOOKMARK_CLEANUP => FileBrowserCommand::CleanupBookmarks,
            OperatorId::FILE_BOOKMARK_MOVE => FileBrowserCommand::MoveBookmark(bookmark_move_of(choice)),
            OperatorId::FILE_RESET_RECENT => FileBrowserCommand::ResetRecent,
            OperatorId::FILE_HIDEDOT => FileBrowserCommand::ToggleHiddenFiles,
            OperatorId::FILE_FILENUM => FileBrowserCommand::IncrementFilename(
                choice.number_of(ChoiceWord::Increment).map_or(1, |increment| increment.round() as i64),
            ),
            OperatorId::FILE_SELECT_ALL => FileBrowserCommand::SelectAll(BrowserSelectAll::of_choice(choice)),
            OperatorId::FILE_DIRECTORY_NEW => FileBrowserCommand::NewFolder,
            OperatorId::FILE_RENAME => FileBrowserCommand::StartRename,
            OperatorId::FILE_DELETE => FileBrowserCommand::Delete,
            OperatorId::FILE_EXECUTE => FileBrowserCommand::ExecuteSelect,
            OperatorId::FILE_CANCEL => FileBrowserCommand::CancelSelect,
            OperatorId::WM_OPERATOR_DEFAULTS => FileBrowserCommand::RestoreOperatorDefaults,
            _ => return None,
        };

        Some(command)
    }

    pub fn operator_id(&self) -> String {
        match self {
            FileBrowserCommand::GoBack => GO_BACK.to_owned(),
            FileBrowserCommand::GoForward => GO_FORWARD.to_owned(),
            FileBrowserCommand::GoUp => GO_UP.to_owned(),
            FileBrowserCommand::Refresh => REFRESH.to_owned(),
            FileBrowserCommand::AddBookmark => ADD_BOOKMARK.to_owned(),
            FileBrowserCommand::RemoveBookmark { path } => remove_bookmark_operator_id(path),
            FileBrowserCommand::GoTo { path } => go_to_operator_id(path),
            FileBrowserCommand::Select { index, extend, fill } => select_operator_id(*index, *extend, *fill),
            FileBrowserCommand::SelectNone => SELECT_NONE.to_owned(),
            FileBrowserCommand::Open { index } => open_operator_id(*index),
            FileBrowserCommand::Walk(walk) => walk_operator_id(*walk),
            FileBrowserCommand::BoxSelect { indices, mode } => box_select_operator_id(indices, *mode),
            FileBrowserCommand::SortByColumn(sort) => sort_column_operator_id(*sort),
            FileBrowserCommand::NewFolder => NEW_FOLDER.to_owned(),
            FileBrowserCommand::StartRename => START_RENAME.to_owned(),
            FileBrowserCommand::CancelRename => CANCEL_RENAME.to_owned(),
            FileBrowserCommand::Delete => DELETE.to_owned(),
            FileBrowserCommand::CreateDirectory => CREATE_DIRECTORY.to_owned(),
            FileBrowserCommand::DismissPrompt => DISMISS_PROMPT.to_owned(),
            FileBrowserCommand::ExecuteSelect => SELECT_EXECUTE.to_owned(),
            FileBrowserCommand::CancelSelect => SELECT_CANCEL.to_owned(),
            FileBrowserCommand::OpenPopup { popup } => open_popup_operator_id(popup.popup_id()),
            FileBrowserCommand::ToggleAssetDetails => ASSET_DETAILS_TOGGLE.to_owned(),
            FileBrowserCommand::SetDirectory(_) => DIRECTORY_PATH.to_owned(),
            FileBrowserCommand::SetSearch(_) => SEARCH_PATH.to_owned(),
            FileBrowserCommand::SetDisplayMode(_) => DISPLAY_MODE_PATH.to_owned(),
            FileBrowserCommand::SetSortMethod(_) => SORT_PATH.to_owned(),
            FileBrowserCommand::SetRecursion(_) => RECURSION_PATH.to_owned(),
            FileBrowserCommand::SetDisplaySizePoints(_) => DISPLAY_SIZE_PATH.to_owned(),
            FileBrowserCommand::FinishRename(_) => RENAME_PATH.to_owned(),
            FileBrowserCommand::SetUseFilter(_) => USE_FILTER_PATH.to_owned(),
            FileBrowserCommand::SetShowHidden(_) => SHOW_HIDDEN_PATH.to_owned(),
            FileBrowserCommand::SetShowsPlaces(_) => SOURCE_LIST_PATH.to_owned(),
            FileBrowserCommand::SetShowsSize(_) => SHOWS_SIZE_PATH.to_owned(),
            FileBrowserCommand::SetShowsDate(_) => SHOWS_DATE_PATH.to_owned(),
            FileBrowserCommand::SetReversed(_) => REVERSED_PATH.to_owned(),
            FileBrowserCommand::SetKindShown { identifier, .. } => kind_filter_path(identifier),
            FileBrowserCommand::SetAssetLibrary(_) => ASSET_LIBRARY_PATH.to_owned(),
            FileBrowserCommand::SetFiltersDataBlocks(_) => DATA_BLOCK_FILTER_PATH.to_owned(),
            FileBrowserCommand::SetShowsAssetsOnly(_) => ASSETS_ONLY_PATH.to_owned(),
            FileBrowserCommand::SetDataBlockKindShown { identifier, .. } => data_block_kind_path(identifier),
            FileBrowserCommand::SetAssetSetting(change) => change.path(),
            FileBrowserCommand::SetFilename(_) => FILENAME_PATH.to_owned(),
            FileBrowserCommand::SetOperatorFlag { flag, .. } => flag.path(),
            FileBrowserCommand::SelectAll(all) => format!("{SELECT_ALL}.{}", all.word()),
            FileBrowserCommand::CleanupBookmarks => CLEANUP_BOOKMARKS.to_owned(),
            FileBrowserCommand::MoveBookmark(bookmark_move) => {
                format!("{MOVE_BOOKMARK}.{}", bookmark_move_word(*bookmark_move))
            }
            FileBrowserCommand::ResetRecent => RESET_RECENT.to_owned(),
            FileBrowserCommand::ToggleHiddenFiles => TOGGLE_HIDDEN_FILES.to_owned(),
            FileBrowserCommand::SetFormatSetting { field, .. } => format_setting_path(field),
            FileBrowserCommand::RestoreOperatorDefaults => RESTORE_OPERATOR_DEFAULTS.to_owned(),
            FileBrowserCommand::IncrementFilename(increment) => format!("{INCREMENT_FILENAME}.increment_{increment}"),
        }
    }
}
