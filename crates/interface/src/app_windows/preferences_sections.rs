use std::collections::HashMap;
use std::sync::LazyLock;

use crate::app_windows::form_definition::{FormDefinition, LayoutBuilder, PathTable};
use crate::app_windows::preferences_pages::addons_page::addons_page_layout;
use crate::app_windows::preferences_pages::animation_page::animation_page_layout;
use crate::app_windows::preferences_pages::drivers_page::drivers_page_layout;
use crate::app_windows::preferences_pages::editing_page::editing_page_layout;
use crate::app_windows::preferences_pages::experimental_page::experimental_page_layout;
use crate::app_windows::preferences_pages::file_paths_page::file_paths_page_layout;
use crate::app_windows::preferences_pages::general_page::general_page_layout;
use crate::app_windows::preferences_pages::get_extensions_page::get_extensions_page_layout;
use crate::app_windows::preferences_pages::input_page::input_page_layout;
use crate::app_windows::preferences_pages::interface_page::interface_page_layout;
use crate::app_windows::preferences_pages::keymap_page::{KEYMAP_CONTEXT_POPUPS, KEYMAP_LIVE_TEXT, keymap_page_layout};
use crate::app_windows::preferences_pages::lights_page::lights_page_layout;
use crate::app_windows::preferences_pages::navigation_page::navigation_page_layout;
use crate::app_windows::preferences_pages::ndof_page::ndof_page_layout;
use crate::app_windows::preferences_pages::page_tooltips::{
    ADDONS_TOOLTIPS, ANIMATION_TOOLTIPS, DRIVERS_TOOLTIPS, EDITING_TOOLTIPS, FILE_PATHS_TOOLTIPS, GENERAL_TOOLTIPS,
    GET_EXTENSIONS_TOOLTIPS, INPUT_TOOLTIPS, INTERFACE_TOOLTIPS, KEYMAP_TOOLTIPS, LIGHTS_TOOLTIPS, NAVIGATION_TOOLTIPS,
    NDOF_TOOLTIPS, SAVE_AND_LOAD_TOOLTIPS, SYSTEM_TOOLTIPS, VIEWPORT_TOOLTIPS,
};
use crate::app_windows::preferences_pages::save_and_load_page::save_and_load_page_layout;
use crate::app_windows::preferences_pages::system_page::system_page_layout;
use crate::app_windows::preferences_pages::themes_page::themes_page_layout;
use crate::app_windows::preferences_pages::viewport_page::viewport_page_layout;

pub struct PreferencesSection {
    pub id: &'static str,
    pub title: &'static str,
    pub arrives: Option<&'static str>,
    pub form: Option<FormDefinition>,
    pub starts_group: bool,
}

const fn built(id: &'static str, title: &'static str, builder: LayoutBuilder) -> PreferencesSection {
    PreferencesSection { id, title, arrives: None, form: Some(FormDefinition::plain(builder)), starts_group: false }
}

const fn opening_group(section: PreferencesSection) -> PreferencesSection {
    PreferencesSection { starts_group: true, ..section }
}

const fn described(
    id: &'static str,
    title: &'static str,
    builder: LayoutBuilder,
    tooltips: PathTable,
) -> PreferencesSection {
    PreferencesSection {
        id,
        title,
        arrives: None,
        form: Some(FormDefinition::plain(builder).with_tooltips(tooltips)),
        starts_group: false,
    }
}

pub const GENERAL_SECTION: &str = "general";
pub const DRIVERS_SECTION: &str = "drivers";
pub const NDOF_PAGE: &str = "ndof";
pub const ADDONS_SECTION: &str = "addons";
pub const GET_EXTENSIONS_SECTION: &str = "extensions";

pub const EXPERIMENTAL_SECTION: &str = "experimental";

pub const SEARCH_TEXT: &str = "preferences.search";

pub static PREFERENCES_SECTIONS: [PreferencesSection; 17] = [
    described(GENERAL_SECTION, "General", general_page_layout, &GENERAL_TOOLTIPS),
    opening_group(described("interface", "Interface", interface_page_layout, &INTERFACE_TOOLTIPS)),
    described("viewport", "Viewport", viewport_page_layout, &VIEWPORT_TOOLTIPS),
    described("lights", "Lights", lights_page_layout, &LIGHTS_TOOLTIPS),
    described("editing", "Editing", editing_page_layout, &EDITING_TOOLTIPS),
    described("animation", "Animation", animation_page_layout, &ANIMATION_TOOLTIPS),
    opening_group(described(
        GET_EXTENSIONS_SECTION,
        "Get Extensions",
        get_extensions_page_layout,
        &GET_EXTENSIONS_TOOLTIPS,
    )),
    opening_group(described(ADDONS_SECTION, "Add-ons", addons_page_layout, &ADDONS_TOOLTIPS)),
    built("themes", "Themes", themes_page_layout),
    opening_group(described("input", "Input", input_page_layout, &INPUT_TOOLTIPS)),
    described("navigation", "Navigation", navigation_page_layout, &NAVIGATION_TOOLTIPS),
    PreferencesSection {
        id: "keymap",
        title: "Keymap",
        arrives: None,
        starts_group: false,
        form: Some(
            FormDefinition::plain(keymap_page_layout)
                .with_tooltips(&KEYMAP_TOOLTIPS)
                .with_context_popups(&KEYMAP_CONTEXT_POPUPS)
                .with_live_text(&KEYMAP_LIVE_TEXT),
        ),
    },
    opening_group(described("system", "System", system_page_layout, &SYSTEM_TOOLTIPS)),
    described(DRIVERS_SECTION, "Drivers", drivers_page_layout, &DRIVERS_TOOLTIPS),
    described("save_and_load", "Save & Load", save_and_load_page_layout, &SAVE_AND_LOAD_TOOLTIPS),
    described("file_paths", "File Paths", file_paths_page_layout, &FILE_PATHS_TOOLTIPS),
    opening_group(built(EXPERIMENTAL_SECTION, "Experimental", experimental_page_layout)),
];

static UNLISTED_PAGES: [(&str, FormDefinition); 1] =
    [(NDOF_PAGE, FormDefinition::plain(ndof_page_layout).with_tooltips(&NDOF_TOOLTIPS))];

static PAGE_FORMS_BY_SECTION: LazyLock<HashMap<&'static str, FormDefinition>> = LazyLock::new(|| {
    let mut map: HashMap<&'static str, FormDefinition> =
        PREFERENCES_SECTIONS.iter().filter_map(|listed| listed.form.map(|form| (listed.id, form))).collect();

    for (id, form) in UNLISTED_PAGES {
        map.entry(id).or_insert(form);
    }

    map
});

pub fn preferences_page_form(section: &str) -> Option<FormDefinition> {
    PAGE_FORMS_BY_SECTION.get(section).copied().map(|form| form.with_search_filter(SEARCH_TEXT))
}
