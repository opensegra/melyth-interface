use super::*;
use std::path::Path;
use std::process::{Child, Command};

use crate::interface_style::argument_after;
use melyth_action_values::asset_catalog::active_asset_browser::BrowsedAsset;
use melyth_action_values::asset_catalog::library_listing::ASSET_FILE_EXTENSION;
use melyth_action_values::asset_catalog::library_reference::AssetLibraryReference;
use melyth_action_values::asset_catalog::weak_reference::{AssetLibraryType, AssetWeakReference};
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::operator_ids::Action;

pub const OPEN_FILE_ARGUMENT: &str = "--open-file";
const FILE_REVEALER: &str = "/usr/bin/open";
const REVEAL_FLAG: &str = "-R";
const MANAGED_FILE: &str =
    "Selected asset is contained in a file managed by the asset system, manual edits should be avoided";
const NOT_OPENED: &str = "The file could not be opened";

fn started_with_file(file: &str) -> std::io::Result<Child> {
    Command::new(std::env::current_exe()?).arg(OPEN_FILE_ARGUMENT).arg(file).spawn()
}

fn revealed(file: &Path) -> bool {
    Command::new(FILE_REVEALER).arg(REVEAL_FLAG).arg(file).status().is_ok_and(|status| status.success())
}

impl InterfaceSession {
    pub fn open_file_of_arguments(&mut self, arguments: &[String]) -> bool {
        argument_after(arguments, OPEN_FILE_ARGUMENT).is_some_and(|file| {
            let opened = opened_project_file(&mut self.melyth, std::path::PathBuf::from(file));

            self.refreshed_areas();

            opened
        })
    }

    pub(super) fn browsed_asset(&self) -> Option<BrowsedAsset> {
        let workspace = self.entry.screen.shown_workspace()?;
        let browsed =
            |area: i64| self.entry.hosts.asset_browsers.get(&(workspace.to_owned(), area))?.active_asset.clone();

        self.entry
            .screen
            .hovered_area()
            .and_then(browsed)
            .or_else(|| self.entry.screen.every_shown_area().find_map(|area| browsed(area.id)))
    }

    pub(super) fn ran_asset_file_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let opens = match operation.operator()? {
            OperatorId::ASSET_OPEN_CONTAINING_BLEND_FILE => true,
            OperatorId::ASSET_BROWSE_CONTAINING_BLEND_FILE => false,
            _ => return None,
        };
        let asset = self.browsed_asset()?;

        Some(match opens {
            true => self.opened_asset_file(&asset.weak_reference, &asset.file_path),
            false => self.revealed_asset_file(&asset),
        })
    }

    pub(super) fn opened_asset_file(&mut self, asset: &AssetWeakReference, file: &str) -> bool {
        if file.ends_with(ASSET_FILE_EXTENSION) {
            return self.reported_sentence("WARNING", MANAGED_FILE.to_owned());
        }

        let asked = Action::Asset(AssetAction::OpenAssetBlendFile { asset: asset.clone() });

        if let Err(refusal) = self.melyth.engine.apply_action(asked) {
            return self.reported_sentence("ERROR", refusal.to_string());
        }

        match started_with_file(file) {
            Ok(opened) => self.dialogs.asset_file_windows.push(opened),
            Err(_) => return self.reported_sentence("ERROR", NOT_OPENED.to_owned()),
        }

        true
    }

    fn revealed_asset_file(&mut self, asset: &BrowsedAsset) -> bool {
        let asked = Action::Asset(AssetAction::BrowseAssetBlendFile { asset: asset.weak_reference.clone() });

        if let Err(refusal) = self.melyth.engine.apply_action(asked) {
            return self.reported_sentence("ERROR", refusal.to_string());
        }

        let shown = match asset.weak_reference.asset_library_type {
            AssetLibraryType::Local => self.melyth.engine.document_path().is_some_and(revealed),
            _ => revealed(Path::new(&asset.file_path)),
        };

        shown || self.reported_sentence("ERROR", NOT_OPENED.to_owned())
    }

    pub(super) fn refreshed_edited_assets(&mut self) -> bool {
        let before = self.dialogs.asset_file_windows.len();

        self.dialogs.asset_file_windows.retain_mut(|window| matches!(window.try_wait(), Ok(None)));

        if self.dialogs.asset_file_windows.len() == before {
            return false;
        }

        let refresh =
            AssetAction::RefreshAssetLibrary { library: AssetLibraryReference::All, use_remote_listing: None };

        self.applied_setter_action(Action::Asset(refresh));
        self.refreshed_areas();

        true
    }
}
