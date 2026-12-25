use std::collections::BTreeSet;

use crate::data_browsers::file_browser_snapshot::FileSelectBar;
use melyth_foundation::file_browser_view::file_browser_entry::{FileBrowserEntry, FileKind, lowercased_path_extension};
use melyth_foundation::file_browser_view::library_browse_place::{
    is_inside_library_browse_file, is_library_browse_file,
};
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct FileSelectState {
    pub action_title: String,
    #[serde(default)]
    pub saves: bool,
    #[serde(default)]
    pub picks_directory: bool,
    #[serde(default)]
    pub allows_multiple: bool,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub kinds: Vec<FileKind>,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub directory: Option<String>,
    #[serde(default)]
    pub browses_library: bool,
}

impl FileSelectState {
    pub fn lists(&self, entry: &FileBrowserEntry) -> bool {
        if self.browses_library {
            return entry.is_directory || is_inside_library_browse_file(&entry.path);
        }

        let unfiltered = self.extensions.is_empty() && self.kinds.is_empty();
        let read =
            self.extensions.contains(&lowercased_path_extension(&entry.path)) || self.kinds.contains(&entry.kind);

        entry.is_directory || (!self.picks_directory && (unfiltered || read))
    }

    pub fn enters_library_file(&self, entry: &FileBrowserEntry) -> bool {
        self.browses_library && !entry.is_directory && is_library_browse_file(&entry.path)
    }

    pub fn bar(&self, shown: &[FileBrowserEntry]) -> FileSelectBar {
        let named = self.named_file();

        FileSelectBar {
            action_title: self.action_title.clone(),
            filename: self.filename.clone(),
            names_file: !self.picks_directory,
            overwrites: self.saves
                && !named.is_empty()
                && shown.iter().any(|entry| !entry.is_directory && entry.name == named),
        }
    }

    pub fn picks(&mut self, entry: &FileBrowserEntry) {
        if !entry.is_directory && !self.picks_directory {
            self.filename = entry.name.clone();
        }
    }

    pub fn named_file(&self) -> String {
        let typed = self.filename.trim();

        if typed.is_empty() || !self.saves {
            return typed.to_owned();
        }

        let has_listed_extension = self.extensions.contains(&lowercased_path_extension(typed));

        match self.extensions.first() {
            Some(extension) if !has_listed_extension => format!("{typed}.{extension}"),
            _ => typed.to_owned(),
        }
    }

    pub fn chosen_paths(
        &self,
        directory: &str,
        shown: &[FileBrowserEntry],
        selected: &BTreeSet<usize>,
    ) -> Option<Vec<String>> {
        if self.picks_directory {
            return Some(vec![directory.to_owned()]);
        }

        if self.allows_multiple {
            let files: Vec<String> = selected
                .iter()
                .filter_map(|index| shown.get(*index))
                .filter(|entry| !entry.is_directory)
                .map(|entry| entry.path.clone())
                .collect();

            if files.len() > 1 {
                return Some(files);
            }
        }

        let named = self.named_file();

        if named.is_empty() {
            return None;
        }

        Some(vec![path_in(directory, &named)])
    }
}

pub fn path_in(directory: &str, name: &str) -> String {
    if name.starts_with('/') {
        return name.to_owned();
    }

    format!("{}/{name}", directory.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> FileBrowserEntry {
        FileBrowserEntry {
            path: format!("/work/{name}"),
            name: name.to_owned(),
            is_directory: false,
            modified_seconds: None,
            size_bytes: None,
            kind: FileKind::Other,
            is_hidden: false,
        }
    }

    fn saving() -> FileSelectState {
        FileSelectState {
            action_title: "Export OBJ".to_owned(),
            saves: true,
            extensions: vec!["obj".to_owned()],
            filename: "cube".to_owned(),
            ..FileSelectState::default()
        }
    }

    #[test]
    fn a_saved_name_gains_the_first_extension_and_reports_an_overwrite() {
        let shown = vec![file("cube.obj")];
        let state = saving();

        assert_eq!(state.chosen_paths("/work/", &shown, &BTreeSet::new()), Some(vec!["/work/cube.obj".to_owned()]));
        assert!(state.bar(&shown).overwrites);
    }

    #[test]
    fn an_open_lists_only_the_files_it_reads_and_returns_every_selected_file() {
        let shown = vec![file("a.obj"), file("b.obj"), file("notes.txt")];
        let state = FileSelectState {
            action_title: "Import OBJ".to_owned(),
            allows_multiple: true,
            extensions: vec!["obj".to_owned()],
            ..FileSelectState::default()
        };

        assert!(state.lists(&shown[0]) && !state.lists(&shown[2]));
        assert!(FileSelectState { kinds: vec![FileKind::Other], ..FileSelectState::default() }.lists(&shown[2]));
        assert_eq!(
            state.chosen_paths("/work", &shown, &BTreeSet::from([0, 1])),
            Some(vec!["/work/a.obj".to_owned(), "/work/b.obj".to_owned()])
        );
        assert_eq!(state.chosen_paths("/work", &shown, &BTreeSet::new()), None);
    }

    #[test]
    fn a_library_browse_lists_folders_libraries_and_the_blocks_inside_one() {
        let state = FileSelectState { browses_library: true, allows_multiple: true, ..FileSelectState::default() };
        let library = file("props.melyth");
        let block = FileBrowserEntry { path: "/work/props.melyth/Object/Cube".to_owned(), ..file("Cube") };
        let mut folder = file("textures");

        folder.is_directory = true;

        assert!(
            state.lists(&library) && state.lists(&folder) && state.lists(&block),
            "wm_files_link.cc:485-491 asks for FILE_TYPE_FOLDER | FILE_TYPE_BLENDER | FILE_TYPE_BLENDERLIB"
        );
        assert!(!state.lists(&file("notes.txt")), "the same filter leaves out an unrelated file");
        assert!(state.enters_library_file(&library) && !state.enters_library_file(&block));
    }

    #[test]
    fn a_folder_pick_returns_the_shown_folder() {
        let state = FileSelectState { picks_directory: true, ..FileSelectState::default() };

        assert_eq!(
            state.chosen_paths("/work/textures", &[], &BTreeSet::new()),
            Some(vec!["/work/textures".to_owned()])
        );
    }
}
