use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub const ACTIVE_SECTION_PATH: &str = "Preferences.active_section";
pub const NAVIGATION_TAB: &str = "preferences.navigation_bar";
pub const EXECUTE_TAB: &str = "preferences.save";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PreferencesSection {
    #[default]
    Interface,
    Viewport,
    Lights,
    Editing,
    Animation,
    Extensions,
    Addons,
    Themes,
    Assets,
    Input,
    Navigation,
    Keymap,
    System,
    SaveLoad,
    FilePaths,
    DeveloperTools,
    Experimental,
}

impl PreferencesSection {
    pub const ALL: [PreferencesSection; 17] = [
        PreferencesSection::Interface,
        PreferencesSection::Viewport,
        PreferencesSection::Lights,
        PreferencesSection::Editing,
        PreferencesSection::Animation,
        PreferencesSection::Extensions,
        PreferencesSection::Addons,
        PreferencesSection::Themes,
        PreferencesSection::Assets,
        PreferencesSection::Input,
        PreferencesSection::Navigation,
        PreferencesSection::Keymap,
        PreferencesSection::System,
        PreferencesSection::SaveLoad,
        PreferencesSection::FilePaths,
        PreferencesSection::DeveloperTools,
        PreferencesSection::Experimental,
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            PreferencesSection::Interface => "INTERFACE",
            PreferencesSection::Viewport => "VIEWPORT",
            PreferencesSection::Lights => "LIGHTS",
            PreferencesSection::Editing => "EDITING",
            PreferencesSection::Animation => "ANIMATION",
            PreferencesSection::Extensions => "EXTENSIONS",
            PreferencesSection::Addons => "ADDONS",
            PreferencesSection::Themes => "THEMES",
            PreferencesSection::Assets => "ASSETS",
            PreferencesSection::Input => "INPUT",
            PreferencesSection::Navigation => "NAVIGATION",
            PreferencesSection::Keymap => "KEYMAP",
            PreferencesSection::System => "SYSTEM",
            PreferencesSection::SaveLoad => "SAVE_LOAD",
            PreferencesSection::FilePaths => "FILE_PATHS",
            PreferencesSection::DeveloperTools => "DEVELOPER_TOOLS",
            PreferencesSection::Experimental => "EXPERIMENTAL",
        }
    }

    pub fn tab(self) -> &'static str {
        match self {
            PreferencesSection::Interface => "preferences.interface",
            PreferencesSection::Viewport => "preferences.viewport",
            PreferencesSection::Lights => "preferences.lights",
            PreferencesSection::Editing => "preferences.editing",
            PreferencesSection::Animation => "preferences.animation",
            PreferencesSection::Extensions => "preferences.extensions",
            PreferencesSection::Addons => "preferences.addons",
            PreferencesSection::Themes => "preferences.themes",
            PreferencesSection::Assets => "preferences.assets",
            PreferencesSection::Input => "preferences.input",
            PreferencesSection::Navigation => "preferences.navigation",
            PreferencesSection::Keymap => "preferences.keymap",
            PreferencesSection::System => "preferences.system",
            PreferencesSection::SaveLoad => "preferences.save_and_load",
            PreferencesSection::FilePaths => "preferences.file_paths",
            PreferencesSection::DeveloperTools => "preferences.developer_tools",
            PreferencesSection::Experimental => "preferences.experimental",
        }
    }

    pub fn of_identifier(identifier: &str) -> Option<PreferencesSection> {
        PreferencesSection::ALL.into_iter().find(|section| section.identifier() == identifier)
    }

    pub fn of_value(shown: &ShownValue) -> Option<PreferencesSection> {
        match shown {
            ShownValue::Choice(identifier) | ShownValue::Text(identifier) => {
                PreferencesSection::of_identifier(identifier)
            }
            _ => None,
        }
    }
}
