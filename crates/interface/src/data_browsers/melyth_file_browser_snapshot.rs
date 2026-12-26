use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::view_state::file_browser_view_state::{FileBrowserViewState, ListingQuery};

use crate::data_browsers::file_browser_commands::{
    BrowserBoxMode, BrowserSelectAll, BrowserWalkDirection, FileBrowserCommand,
};
use crate::data_browsers::file_browser_snapshot::{
    BrowserChoice, BrowserDisplayMode, BrowserEntry, BrowserKind, BrowserKindFilter, BrowserPlace, BrowserPlaceSection,
    BrowserPrompt, BrowserSortColumn, FileBrowserSnapshot, FileFormatShown, OperatorFlagShown, OperatorPanelShown,
};
use crate::data_browsers::file_format_values::file_format_values;
use crate::hit_path::region_event::RegionCommand;
use melyth_action_values::interface_text::date_display::{CalendarMoment, formatted};
use melyth_foundation::file_browser_view::file_bookmarks::FileBookmarks;
use melyth_foundation::file_browser_view::file_browser_entry::{FileBrowserEntry, FileKind, lowercased_path_extension};
use melyth_foundation::file_browser_view::file_browser_location::{
    FileBrowserLocation, parent_path, standardized_path,
};
use melyth_foundation::file_browser_view::file_browser_settings::{
    FileBrowserSettings, FileDisplayMode, FileRecursion, FileSortMethod,
};
use melyth_foundation::file_browser_view::file_name_number::incremented_file_name;
use melyth_foundation::file_browser_view::file_selection::{FileBoxMode, FileSelectionAllAction, FileWalkDirection};
use melyth_foundation::file_browser_view::library_browse_place::library_browse_place_of;
use melyth_foundation::file_system::file_operations::{FileOperationFailure, FileOperationOutcome, PathKind};
use melyth_foundation::file_system::io_requests::{IoReply, IoRequest, answer_io_request};
use melyth_interface_draw::draw_list::PictureId;

use crate::data_browsers::library_browse_listing::{LibraryBrowseCategory, library_browse_entries};
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name_or_empty;

const ICLOUD_DRIVE_TITLE: &str = "iCloud Drive";
const VOLUMES_DIRECTORY: &str = "/Volumes";
const STARTUP_DISK_TITLE: &str = "Macintosh HD";
const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileBrowserOutcome {
    Unchanged,
    Changed,
    OpenProject(String),
    ImportFile(String),
    FileSelected(Vec<String>),
    SelectCancelled,
}

fn listed_entries(
    directory: &str,
    search: &str,
    package_extensions: &BTreeSet<String>,
    depth: i64,
) -> Vec<FileBrowserEntry> {
    let request = IoRequest::FileBrowserLocationEntries {
        directory: PathBuf::from(directory),
        matching: search.to_owned(),
        package_extensions: package_extensions.clone(),
        depth,
    };

    match answer_io_request(request) {
        IoReply::FileBrowserLocationEntries(entries) => entries,
        _ => Vec::new(),
    }
}

fn shown_data_block_categories(state: &FileBrowserViewState) -> Vec<LibraryBrowseCategory> {
    if !state.filters_data_blocks {
        return LibraryBrowseCategory::ALL.to_vec();
    }

    LibraryBrowseCategory::ALL
        .into_iter()
        .filter(|category| !state.hidden_data_block_categories.contains(category.identifier()))
        .collect()
}

pub fn refresh_file_browser_listing(state: &mut FileBrowserViewState) -> bool {
    let query = ListingQuery {
        directory: state.location.directory().to_owned(),
        search: state.search.clone(),
        depth: state.settings.recursion.depth(),
        browses_library: state.browses_library(),
        filters_data_blocks: state.filters_data_blocks,
        shows_assets_only: state.shows_assets_only,
        hidden_data_block_categories: state.hidden_data_block_categories.clone(),
    };
    if state.listed_query.as_ref() == Some(&query) {
        return false;
    }

    let before: Vec<String> = state.shown_entries().into_iter().map(|entry| entry.path).collect();

    let mut packages = state.project_extensions.clone();

    if let Some(select) = &state.select {
        packages.extend(select.extensions.iter().cloned());
    }

    let inside_library = query.browses_library.then(|| library_browse_place_of(&query.directory)).flatten();

    state.listed = match &inside_library {
        Some(place) => library_browse_entries(
            place,
            &shown_data_block_categories(state),
            state.filters_data_blocks && state.shows_assets_only,
        ),
        None => listed_entries(&query.directory, &query.search, &packages, query.depth),
    };
    state.listed_query = Some(query);

    let after: Vec<String> = state.shown_entries().into_iter().map(|entry| entry.path).collect();

    state.selection.follow(&before, &after);

    true
}

fn kind_identifier(kind: FileKind) -> String {
    variant_name_or_empty(&kind)
}

fn kind_of_identifier(identifier: &str) -> Option<FileKind> {
    named_variant(identifier)
}

fn kind_icon(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Folder => "FILE_FOLDER",
        FileKind::Project => "FILE_BLEND",
        FileKind::Backup => "FILE_BACKUP",
        FileKind::Image => "FILE_IMAGE",
        FileKind::Movie => "FILE_MOVIE",
        FileKind::Script => "FILE_SCRIPT",
        FileKind::Font => "FILE_FONT",
        FileKind::Sound => "FILE_SOUND",
        FileKind::Text => "FILE_TEXT",
        FileKind::Volume => "FILE_VOLUME",
        FileKind::Other => "FILE",
    }
}

fn size_text(bytes: i64) -> String {
    let shown_bytes = bytes.max(0);
    let decimal_bytes = shown_bytes as f64;

    if shown_bytes == 0 {
        "Zero KB".to_owned()
    } else if shown_bytes < 1_000 {
        format!("{shown_bytes} bytes")
    } else if shown_bytes < 1_000_000 {
        format!("{:.0} KB", decimal_bytes / 1_000.0)
    } else if shown_bytes < 1_000_000_000 {
        format!("{:.1} MB", decimal_bytes / 1_000_000.0)
    } else {
        format!("{:.2} GB", decimal_bytes / 1_000_000_000.0)
    }
}

fn civil_date_of_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let shifted = days_since_epoch + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (year, u32::try_from(month).unwrap_or(1), u32::try_from(day).unwrap_or(1))
}

fn date_text(modified_seconds: f64, state: &FileBrowserViewState) -> String {
    let local_seconds = modified_seconds.floor() as i64 + state.utc_offset_seconds;
    let (year, month, day) = civil_date_of_days(local_seconds.div_euclid(SECONDS_PER_DAY));
    let second_of_day = local_seconds.rem_euclid(SECONDS_PER_DAY);
    let moment = CalendarMoment {
        year,
        month,
        day,
        hour: u32::try_from(second_of_day / 3_600).unwrap_or(0),
        minute: u32::try_from(second_of_day % 3_600 / 60).unwrap_or(0),
    };

    let day_pattern = state.date_pattern.as_deref().unwrap_or(&state.default_day_pattern);

    format!("{} {}", formatted(moment, day_pattern), formatted(moment, &state.time_pattern))
}

fn import_handler_label<'state>(state: &'state FileBrowserViewState, entry: &FileBrowserEntry) -> Option<&'state str> {
    state.import_handler_labels.get(&lowercased_path_extension(&entry.path)).map(String::as_str)
}

fn entry_tooltip(entry: &FileBrowserEntry, state: &FileBrowserViewState) -> String {
    if entry.is_directory {
        return if state.opens_folders_on_single_click {
            "Click to open this folder".to_owned()
        } else {
            "Double-click to open this folder".to_owned()
        };
    }

    match (entry.kind, import_handler_label(state, entry)) {
        (FileKind::Project | FileKind::Backup, _) => "Double-click to open this project".to_owned(),
        (_, Some(label)) => format!("Double-click: {label}"),
        (_, None) => entry.name.clone(),
    }
}

fn display_mode_of(mode: FileDisplayMode) -> BrowserDisplayMode {
    match mode {
        FileDisplayMode::VerticalList => BrowserDisplayMode::VerticalList,
        FileDisplayMode::HorizontalList => BrowserDisplayMode::HorizontalList,
        FileDisplayMode::Thumbnails => BrowserDisplayMode::Thumbnails,
    }
}

fn file_display_mode_of(mode: BrowserDisplayMode) -> FileDisplayMode {
    match mode {
        BrowserDisplayMode::VerticalList => FileDisplayMode::VerticalList,
        BrowserDisplayMode::HorizontalList => FileDisplayMode::HorizontalList,
        BrowserDisplayMode::Thumbnails => FileDisplayMode::Thumbnails,
    }
}

fn sort_of(sort: FileSortMethod) -> BrowserSortColumn {
    match sort {
        FileSortMethod::Name => BrowserSortColumn::Name,
        FileSortMethod::FileExtension => BrowserSortColumn::Extension,
        FileSortMethod::Modified => BrowserSortColumn::Modified,
        FileSortMethod::Size => BrowserSortColumn::Size,
    }
}

fn file_sort_of(sort: BrowserSortColumn) -> FileSortMethod {
    match sort {
        BrowserSortColumn::Name | BrowserSortColumn::AssetCatalog => FileSortMethod::Name,
        BrowserSortColumn::Extension => FileSortMethod::FileExtension,
        BrowserSortColumn::Modified => FileSortMethod::Modified,
        BrowserSortColumn::Size => FileSortMethod::Size,
    }
}

fn place(title: &str, icon: &str, path: &str, directory: &str) -> BrowserPlace {
    let path = standardized_path(path);

    BrowserPlace {
        title: title.to_owned(),
        icon: icon.to_owned(),
        current: path == directory,
        path,
        enabled: true,
        depth: 0,
    }
}

fn volume_places(state: &mut FileBrowserViewState, directory: &str) -> Vec<BrowserPlace> {
    let volumes = state.volumes.get_or_insert_with(|| {
        listed_entries(VOLUMES_DIRECTORY, "", &BTreeSet::new(), 0)
            .into_iter()
            .filter(|entry| entry.is_directory && entry.name != STARTUP_DISK_TITLE)
            .map(|entry| entry.path)
            .collect()
    });
    let mounted =
        volumes.iter().map(|path| place(path.rsplit('/').next().unwrap_or(path), "DISK_DRIVE", path, directory));

    let cloud = state.icloud_drive_path.iter().map(|path| place(ICLOUD_DRIVE_TITLE, "INTERNET", path, directory));

    cloud.chain(std::iter::once(place(STARTUP_DISK_TITLE, "DISK_DRIVE", "/", directory))).chain(mounted).collect()
}

fn file_browser_places(state: &mut FileBrowserViewState) -> Vec<BrowserPlaceSection> {
    let directory = state.location.directory().to_owned();
    let home = state.home_directory.clone();
    let mut sections = vec![BrowserPlaceSection {
        title: "Volumes".to_owned(),
        places: volume_places(state, &directory),
        adds_bookmark: false,
    }];

    if state.shows_system {
        let system = [
            ("Home", "HOME", ""),
            ("Desktop", "DESKTOP", "Desktop"),
            ("Documents", "DOCUMENTS", "Documents"),
            ("Downloads", "IMPORT", "Downloads"),
            ("Applications", "FILE_FOLDER", "Applications"),
            ("Movies", "FILE_MOVIE", "Movies"),
            ("Music", "FILE_SOUND", "Music"),
            ("Pictures", "FILE_IMAGE", "Pictures"),
        ];

        sections.push(BrowserPlaceSection {
            title: "System".to_owned(),
            places: system
                .iter()
                .map(|(title, icon, folder)| place(title, icon, &format!("{home}/{folder}"), &directory))
                .collect(),
            adds_bookmark: false,
        });
    }

    sections.push(BrowserPlaceSection {
        title: "Bookmarks".to_owned(),
        places: state
            .bookmarks
            .iter()
            .map(|path| place(path.rsplit('/').next().unwrap_or(path), "BOOKMARKS", path, &directory))
            .collect(),
        adds_bookmark: true,
    });

    let recent: BTreeSet<String> = state.recent_files.iter().map(|path| parent_path(path)).collect();

    if state.shows_recent && !recent.is_empty() {
        sections.push(BrowserPlaceSection {
            title: "Recent".to_owned(),
            places: recent
                .iter()
                .map(|path| place(path.rsplit('/').next().unwrap_or(path), "RECOVER_LAST", path, &directory))
                .collect(),
            adds_bookmark: false,
        });
    }

    sections
}

fn thumbnail_of(state: &mut FileBrowserViewState, entry: &FileBrowserEntry) -> Option<PictureId> {
    if entry.is_directory {
        return None;
    }

    let next = PictureId(state.next_picture);
    let picture = *state.pictures.entry(entry.path.clone()).or_insert(next);

    if picture == next {
        state.next_picture += 1;
    }

    Some(picture)
}

pub fn file_browser_thumbnail_sources(state: &FileBrowserViewState) -> Vec<(PictureId, String)> {
    state.pictures.iter().map(|(path, picture)| (*picture, path.clone())).collect()
}

fn browser_entry(entry: &FileBrowserEntry, index: usize, state: &mut FileBrowserViewState) -> BrowserEntry {
    let thumbnail =
        if state.settings.display_mode == FileDisplayMode::Thumbnails { thumbnail_of(state, entry) } else { None };

    BrowserEntry {
        thumbnail,
        dragged: None,
        path: entry.path.clone(),
        name: entry.name.clone(),
        icon: kind_icon(entry.kind).to_owned(),
        is_directory: entry.is_directory,
        is_hidden: entry.is_hidden,
        size_text: entry.size_bytes.map(size_text).unwrap_or_default(),
        date_text: entry.modified_seconds.map(|seconds| date_text(seconds, state)).unwrap_or_default(),
        tooltip: entry_tooltip(entry, state),
        selected: state.selection.contains(index),
    }
}

pub fn file_browser_snapshot(state: &mut FileBrowserViewState) -> FileBrowserSnapshot {
    refresh_file_browser_listing(state);

    let shown = state.shown_entries();
    let settings = &state.settings;
    let empty_note = if state.search.is_empty() {
        "This folder is empty.".to_owned()
    } else {
        format!("Nothing here matches \u{201c}{}\u{201d}.", state.search)
    };
    let mut snapshot = FileBrowserSnapshot {
        kind: BrowserKind::Files,
        directory: state.location.directory().to_owned(),
        search: state.search.clone(),
        can_go_back: state.location.can_go_back(),
        can_go_forward: state.location.can_go_forward(),
        can_go_up: state.location.can_go_up(),
        display_mode: display_mode_of(settings.display_mode),
        thumbnail_points: settings.display_size_points as f32,
        recursion: settings.recursion.raw_value().to_owned(),
        recursions: FileRecursion::ALL_CASES
            .into_iter()
            .map(|level| BrowserChoice {
                identifier: level.raw_value().to_owned(),
                title: level.title().to_owned(),
                arrives: None,
            })
            .collect(),
        sort: sort_of(settings.sort_method),
        reversed: settings.reversed,
        shows_size: settings.shows_size,
        shows_date: settings.shows_date,
        filters_files: settings.filters,
        shows_hidden: settings.shows_hidden,
        kind_filters: FileKind::ALL_CASES
            .into_iter()
            .filter(|kind| *kind != FileKind::Other)
            .map(|kind| BrowserKindFilter {
                identifier: kind_identifier(kind),
                title: kind.filter_title().to_owned(),
                icon: kind_icon(kind).to_owned(),
                shown: settings.shown_kinds.contains(&kind),
            })
            .collect(),
        shows_places: state.shows_places,
        shows_path_bar: state.shows_path_bar,
        active: state.selection.active(),
        renaming: state.renaming_path.as_ref().and_then(|path| shown.iter().position(|entry| entry.path == *path)),
        opens_folders_on_single_click: state.opens_folders_on_single_click,
        prompt: state.prompt.clone(),
        empty_note,
        unavailable_note: None,
        select: state.select.as_ref().map(|select| select.bar(&shown)),
        operator_panel: operator_panel_of(state),
        browses_library: state.browses_library(),
        filters_data_blocks: state.filters_data_blocks,
        shows_assets_only: state.shows_assets_only,
        data_block_filters: LibraryBrowseCategory::ALL
            .into_iter()
            .map(|category| BrowserKindFilter {
                identifier: category.identifier().to_owned(),
                title: category.title().to_owned(),
                icon: category.icon().to_owned(),
                shown: !state.hidden_data_block_categories.contains(category.identifier()),
            })
            .collect(),
        ..FileBrowserSnapshot::default()
    };

    let shown_paths: BTreeSet<&str> = shown.iter().map(|entry| entry.path.as_str()).collect();

    state.pictures.retain(|path, _| shown_paths.contains(path.as_str()));
    snapshot.entries = shown.iter().enumerate().map(|(index, entry)| browser_entry(entry, index, state)).collect();
    snapshot.places = file_browser_places(state);

    snapshot
}

fn operator_panel_of(state: &FileBrowserViewState) -> Option<OperatorPanelShown> {
    let operation = state.select_operation.as_ref().filter(|operation| operation.shows_operator_properties())?;

    let flags = operation
        .flags()
        .iter()
        .map(|flag| OperatorFlagShown {
            path: flag.path(),
            label: flag.label().to_owned(),
            tooltip: flag.tooltip().to_owned(),
            shown: state.select_properties.flag(*flag),
        })
        .collect();

    let format = state
        .format_settings
        .as_ref()
        .map(|settings| FileFormatShown { form_id: settings.form_id(), values: file_format_values(settings) });

    Some(OperatorPanelShown { title: operation.title(), flags, format })
}

fn select_all(state: &mut FileBrowserViewState, all: BrowserSelectAll, count: usize) {
    let action = match all {
        BrowserSelectAll::Toggle if state.selection.selected().is_empty() => FileSelectionAllAction::Select,
        BrowserSelectAll::Toggle | BrowserSelectAll::Deselect => FileSelectionAllAction::Deselect,
        BrowserSelectAll::Select => FileSelectionAllAction::Select,
        BrowserSelectAll::Invert => FileSelectionAllAction::Invert,
    };

    state.selection.all(action, count);
}

fn typed_directory(state: &FileBrowserViewState, typed: &str) -> String {
    let trimmed = typed.trim();
    let expanded = match trimmed.strip_prefix('~') {
        Some(rest) => format!("{}{rest}", state.home_directory),
        None => trimmed.to_owned(),
    };

    if expanded.starts_with('/') {
        standardized_path(&expanded)
    } else {
        standardized_path(&format!("{}/{expanded}", state.location.directory()))
    }
}

fn walk_direction_of(direction: BrowserWalkDirection) -> FileWalkDirection {
    match direction {
        BrowserWalkDirection::Up => FileWalkDirection::Up,
        BrowserWalkDirection::Down => FileWalkDirection::Down,
        BrowserWalkDirection::Left => FileWalkDirection::Left,
        BrowserWalkDirection::Right => FileWalkDirection::Right,
    }
}

fn box_mode_of(mode: BrowserBoxMode) -> FileBoxMode {
    match mode {
        BrowserBoxMode::Set => FileBoxMode::Set,
        BrowserBoxMode::Add => FileBoxMode::Add,
        BrowserBoxMode::Subtract => FileBoxMode::Subtract,
    }
}

fn change_directory(state: &mut FileBrowserViewState, change: impl FnOnce(&mut FileBrowserLocation)) {
    let before = state.location.directory().to_owned();

    change(&mut state.location);

    if state.location.directory() != before {
        state.selection.reset();
    }
}

fn pick_for_select(state: &mut FileBrowserViewState, index: usize) {
    let shown = state.shown_entries();

    if let (Some(select), Some(entry)) = (state.select.as_mut(), shown.get(index)) {
        select.picks(entry);
    }
}

fn execute_select(state: &mut FileBrowserViewState) -> FileBrowserOutcome {
    let shown = state.shown_entries();
    let Some(select) = &state.select else { return FileBrowserOutcome::Unchanged };

    select
        .chosen_paths(state.location.directory(), &shown, state.selection.selected())
        .map_or(FileBrowserOutcome::Unchanged, FileBrowserOutcome::FileSelected)
}

fn open_entry(state: &mut FileBrowserViewState, index: usize) -> FileBrowserOutcome {
    let shown = state.shown_entries();
    let Some(entry) = shown.get(index) else { return FileBrowserOutcome::Unchanged };

    let enters_library = state.select.as_ref().is_some_and(|select| select.enters_library_file(entry));

    if entry.is_directory || enters_library {
        let path = entry.path.clone();

        change_directory(state, |location| location.go_to(&path));

        return FileBrowserOutcome::Changed;
    }
    if state.select.is_some() {
        pick_for_select(state, index);

        return execute_select(state);
    }

    match entry.kind {
        FileKind::Project | FileKind::Backup => FileBrowserOutcome::OpenProject(entry.path.clone()),
        _ if import_handler_label(state, entry).is_some() => FileBrowserOutcome::ImportFile(entry.path.clone()),
        _ => FileBrowserOutcome::Unchanged,
    }
}

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn problem_text(path: &str, failure: FileOperationFailure) -> String {
    let name = name_of(path);

    match failure {
        FileOperationFailure::AlreadyExists => {
            format!("\u{201c}{name}\u{201d} already exists here. Choose another name.")
        }
        FileOperationFailure::NotFound => {
            format!("\u{201c}{name}\u{201d} is no longer there. Refresh the list and try again.")
        }
        FileOperationFailure::PermissionDenied => {
            format!("You may not change \u{201c}{name}\u{201d}. Check the folder's permissions and try again.")
        }
        FileOperationFailure::InvalidName => {
            format!("\u{201c}{name}\u{201d} is not a valid name. Use a name without a slash.")
        }
        FileOperationFailure::NoTrash => {
            format!("\u{201c}{name}\u{201d} could not be moved to the Trash. Move it to the Trash yourself.")
        }
        FileOperationFailure::Unexpected => format!("\u{201c}{name}\u{201d} could not be changed. Try again."),
    }
}

fn note_outcome(state: &mut FileBrowserViewState, outcome: &FileOperationOutcome) -> Option<String> {
    match outcome {
        FileOperationOutcome::Done { path } => Some(path.clone()),
        FileOperationOutcome::Failed { path, failure } => {
            state.prompt = Some(BrowserPrompt::Problem { message: problem_text(path, *failure) });

            None
        }
    }
}

fn relist(state: &mut FileBrowserViewState) {
    state.listed_query = None;
    refresh_file_browser_listing(state);
}

fn create_new_folder(state: &mut FileBrowserViewState) {
    let directory = PathBuf::from(state.location.directory());
    let IoReply::FileBrowserLocationNewFolderName(name) =
        answer_io_request(IoRequest::FileBrowserLocationNewFolderName { directory: directory.clone() })
    else {
        return;
    };
    let IoReply::FileCreateDirectory(outcome) =
        answer_io_request(IoRequest::FileCreateDirectory { path: directory.join(&name), with_parents: false })
    else {
        return;
    };
    let Some(made) = note_outcome(state, &outcome) else { return };

    relist(state);

    let shown = state.shown_entries();

    if let Some(index) = shown.iter().position(|entry| entry.path == made) {
        state.selection.click(Some(index), false, false, shown.len());
        state.renaming_path = Some(made);
    }
}

fn finish_rename(state: &mut FileBrowserViewState, new_name: &str) {
    let Some(path) = state.renaming_path.take() else { return };
    if name_of(&path) == new_name {
        return;
    }

    let IoReply::FileRename(outcome) =
        answer_io_request(IoRequest::FileRename { path: PathBuf::from(&path), new_name: new_name.to_owned() })
    else {
        return;
    };

    note_outcome(state, &outcome);
    relist(state);
}

fn trash_selected(state: &mut FileBrowserViewState) {
    let shown = state.shown_entries();
    let paths: Vec<PathBuf> = state
        .selection
        .selected()
        .iter()
        .filter_map(|index| shown.get(*index))
        .map(|entry| PathBuf::from(&entry.path))
        .collect();
    if paths.is_empty() {
        return;
    }

    let IoReply::FileMoveToTrash(outcomes) = answer_io_request(IoRequest::FileMoveToTrash { paths }) else { return };

    for outcome in &outcomes {
        note_outcome(state, outcome);
    }

    state.selection.reset();
    relist(state);
}

fn follow_typed_path(state: &mut FileBrowserViewState, typed: &str) {
    let target = typed_directory(state, typed);
    let IoReply::FilePathKind(kind) = answer_io_request(IoRequest::FilePathKind { path: PathBuf::from(&target) })
    else {
        return;
    };

    match kind {
        PathKind::Directory => change_directory(state, |location| location.go_to(&target)),
        PathKind::File => change_directory(state, |location| location.go_to(&parent_path(&target))),
        PathKind::Missing => state.prompt = Some(BrowserPrompt::CreateDirectory { path: target }),
    }
}

fn create_prompted_directory(state: &mut FileBrowserViewState) {
    let Some(BrowserPrompt::CreateDirectory { path }) = state.prompt.take() else { return };
    let IoReply::FileCreateDirectory(outcome) =
        answer_io_request(IoRequest::FileCreateDirectory { path: PathBuf::from(&path), with_parents: true })
    else {
        return;
    };

    if note_outcome(state, &outcome).is_some() {
        change_directory(state, |location| location.go_to(&path));
    }
}

fn apply_setting(settings: &mut FileBrowserSettings, command: FileBrowserCommand) -> bool {
    match command {
        FileBrowserCommand::SortByColumn(sort) => {
            let method = file_sort_of(sort);

            if settings.sort_method == method {
                settings.reversed = !settings.reversed;
            } else {
                settings.sort_method = method;
                settings.reversed = false;
            }
        }
        FileBrowserCommand::SetDisplayMode(mode) => settings.display_mode = file_display_mode_of(mode),
        FileBrowserCommand::SetSortMethod(sort) => settings.sort_method = file_sort_of(sort),
        FileBrowserCommand::SetRecursion(identifier) => {
            let Some(level) = FileRecursion::ALL_CASES.into_iter().find(|level| level.raw_value() == identifier) else {
                return false;
            };

            settings.recursion = level;
        }
        FileBrowserCommand::SetDisplaySizePoints(points) => {
            settings.display_size_points = points.clamp(
                *FileBrowserSettings::DISPLAY_SIZE_RANGE.start(),
                *FileBrowserSettings::DISPLAY_SIZE_RANGE.end(),
            );
        }
        FileBrowserCommand::SetUseFilter(used) => settings.filters = used,
        FileBrowserCommand::SetShowHidden(shown) => settings.shows_hidden = shown,
        FileBrowserCommand::SetShowsSize(shown) => settings.shows_size = shown,
        FileBrowserCommand::SetShowsDate(shown) => settings.shows_date = shown,
        FileBrowserCommand::SetReversed(reversed) => settings.reversed = reversed,
        FileBrowserCommand::ToggleHiddenFiles => settings.shows_hidden = !settings.shows_hidden,
        FileBrowserCommand::SetKindShown { identifier, shown } => {
            let Some(kind) = kind_of_identifier(&identifier) else { return false };

            if shown {
                settings.shown_kinds.insert(kind);
            } else {
                settings.shown_kinds.remove(&kind);
            }
        }
        _ => return false,
    }

    true
}

fn changed_library_filter(state: &mut FileBrowserViewState, command: &FileBrowserCommand) -> bool {
    match command {
        FileBrowserCommand::SetFiltersDataBlocks(filters) => state.filters_data_blocks = *filters,
        FileBrowserCommand::SetShowsAssetsOnly(only) => state.shows_assets_only = *only,
        FileBrowserCommand::SetDataBlockKindShown { identifier, shown } => {
            let Some(category) = LibraryBrowseCategory::of_identifier(identifier) else { return false };

            if *shown {
                state.hidden_data_block_categories.remove(category.identifier());
            } else {
                state.hidden_data_block_categories.insert(category.identifier().to_owned());
            }
        }
        _ => return false,
    }

    state.listed_query = None;

    true
}

pub fn apply_file_browser_command(state: &mut FileBrowserViewState, command: &RegionCommand) -> FileBrowserOutcome {
    let Some(command) = FileBrowserCommand::of_region_command(command) else { return FileBrowserOutcome::Unchanged };

    let count = state.shown_entries().len();

    match command {
        FileBrowserCommand::GoBack => change_directory(state, FileBrowserLocation::go_back),
        FileBrowserCommand::GoForward => change_directory(state, FileBrowserLocation::go_forward),
        FileBrowserCommand::GoUp => change_directory(state, FileBrowserLocation::go_up),
        FileBrowserCommand::Refresh => state.listed_query = None,
        FileBrowserCommand::AddBookmark => {
            state.bookmarks = FileBookmarks::add(&state.bookmarks, state.location.directory());
        }
        FileBrowserCommand::RemoveBookmark { path } => {
            state.bookmarks = FileBookmarks::remove(&state.bookmarks, &path);
        }
        FileBrowserCommand::GoTo { path } => change_directory(state, |location| location.go_to(&path)),
        FileBrowserCommand::Select { index, extend, fill } => {
            state.selection.click(Some(index), extend, fill, count);
            pick_for_select(state, index);
        }
        FileBrowserCommand::SelectNone => state.selection.click(None, false, false, count),
        FileBrowserCommand::Open { index } => return open_entry(state, index),
        FileBrowserCommand::Walk(walk) => state.selection.walk(
            walk_direction_of(walk.direction),
            i64::try_from(walk.columns).unwrap_or(1),
            walk.rows_are_columns,
            walk.extend,
            walk.fill,
            count,
        ),
        FileBrowserCommand::BoxSelect { indices, mode } => state.selection.box_select(&indices, box_mode_of(mode)),
        FileBrowserCommand::SetDirectory(typed) => follow_typed_path(state, &typed),
        FileBrowserCommand::NewFolder => create_new_folder(state),
        FileBrowserCommand::StartRename => {
            let shown = state.shown_entries();

            state.renaming_path =
                state.selection.active().and_then(|active| shown.get(active)).map(|entry| entry.path.clone());
        }
        FileBrowserCommand::FinishRename(new_name) => finish_rename(state, &new_name),
        FileBrowserCommand::CancelRename => state.renaming_path = None,
        FileBrowserCommand::Delete => trash_selected(state),
        FileBrowserCommand::CreateDirectory => create_prompted_directory(state),
        FileBrowserCommand::DismissPrompt => state.prompt = None,
        FileBrowserCommand::SetSearch(search) => state.search = search,
        FileBrowserCommand::SetShowsPlaces(shown) => state.shows_places = shown,
        FileBrowserCommand::SetFilename(typed) => {
            if let Some(select) = state.select.as_mut() {
                select.filename = typed;
            }
        }
        FileBrowserCommand::SetOperatorFlag { flag, shown } => state.select_properties.set_flag(flag, shown),
        FileBrowserCommand::SetFormatSetting { field, shown } => {
            if !state.set_format_setting(&field, &shown) {
                return FileBrowserOutcome::Unchanged;
            }
        }
        FileBrowserCommand::RestoreOperatorDefaults => {
            if !state.restore_operator_defaults() {
                return FileBrowserOutcome::Unchanged;
            }
        }
        FileBrowserCommand::SelectAll(all) => select_all(state, all, count),
        FileBrowserCommand::CleanupBookmarks => {
            state.bookmarks = FileBookmarks::cleanup(&state.bookmarks, |path| Path::new(path).is_dir());
        }
        FileBrowserCommand::MoveBookmark(bookmark_move) => {
            let directory = state.location.directory().to_owned();
            let Some(moved) = FileBookmarks::move_bookmark(&state.bookmarks, &directory, bookmark_move) else {
                return FileBrowserOutcome::Unchanged;
            };

            state.bookmarks = moved;
        }
        FileBrowserCommand::ResetRecent => state.recent_files.clear(),
        FileBrowserCommand::IncrementFilename(increment) => {
            let Some(select) = state.select.as_mut() else { return FileBrowserOutcome::Unchanged };

            select.filename = incremented_file_name(&select.filename, increment);
        }
        FileBrowserCommand::ExecuteSelect => return execute_select(state),
        FileBrowserCommand::CancelSelect if state.select.is_some() => return FileBrowserOutcome::SelectCancelled,
        setting => {
            if changed_library_filter(state, &setting) {
                return FileBrowserOutcome::Changed;
            }

            if !apply_setting(&mut state.settings, setting) {
                return FileBrowserOutcome::Unchanged;
            }
        }
    }

    FileBrowserOutcome::Changed
}
