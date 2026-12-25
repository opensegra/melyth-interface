use std::path::{Path, PathBuf};

use melyth_foundation::file_system;
#[cfg(debug_assertions)]
use melyth_render_core::interface_icons::icon_set::REFERENCE_ICON_SET;
use melyth_render_core::interface_icons::icon_set::{MELYTH_ICON_SET, install_icon_set};
use melyth_screen_values::workspace::Workspace;
use melyth_session::user_state::user_state_path;

use crate::host_menu_sections::shows_melyth_tools;

pub const INTERFACE_STYLE_ARGUMENT: &str = "-interfaceStyle";
pub const ICON_SET_ARGUMENT: &str = "-iconSet";

const ICON_SETS_FOLDER: &str = "Icon Sets";
const ICON_PACK_SUFFIX: &str = "pack";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InterfaceStyle {
    #[default]
    Melyth,
    Classic,
}

impl InterfaceStyle {
    pub const ALL: [InterfaceStyle; 2] = [InterfaceStyle::Melyth, InterfaceStyle::Classic];

    pub fn id(self) -> &'static str {
        match self {
            InterfaceStyle::Melyth => "MELYTH",
            InterfaceStyle::Classic => "CLASSIC",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            InterfaceStyle::Melyth => "Melyth",
            InterfaceStyle::Classic => "Classic",
        }
    }

    pub fn named(id: &str) -> Option<InterfaceStyle> {
        Self::ALL.into_iter().find(|style| style.id().eq_ignore_ascii_case(id))
    }

    pub fn icon_set_id(self) -> &'static str {
        match self {
            InterfaceStyle::Melyth => MELYTH_ICON_SET,
            #[cfg(debug_assertions)]
            InterfaceStyle::Classic => REFERENCE_ICON_SET,
            #[cfg(not(debug_assertions))]
            InterfaceStyle::Classic => MELYTH_ICON_SET,
        }
    }

    pub fn workspaces(self) -> &'static [Workspace] {
        match self {
            InterfaceStyle::Melyth => Workspace::shown(shows_melyth_tools()),
            InterfaceStyle::Classic => Workspace::blender(),
        }
    }
}

pub fn argument_after<'arguments>(arguments: &'arguments [String], name: &str) -> Option<&'arguments str> {
    let place = arguments.iter().position(|argument| argument == name)?;

    arguments.get(place + 1).map(String::as_str)
}

pub fn icon_sets_folder() -> Option<PathBuf> {
    user_state_path()?.parent().map(|folder| folder.join(ICON_SETS_FOLDER))
}

pub fn install_icon_sets_in(folder: &Path) -> Vec<String> {
    let Ok(listed) = file_system::read_dir(folder) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = listed
        .filter_map(|listed| listed.ok().map(|file| file.path()))
        .filter(|path| path.extension().is_some_and(|suffix| suffix == ICON_PACK_SUFFIX))
        .collect();
    let mut refused = Vec::new();

    paths.sort();

    for path in paths {
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else { continue };
        let installed = file_system::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|pack| install_icon_set(name, name, pack).map_err(|error| error.to_string()));

        if let Err(reason) = installed {
            refused.push(format!("the icon set {} was not installed: {reason}", path.display()));
        }
    }

    refused
}
