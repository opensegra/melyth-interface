use melyth_foundation::interface_theme::theme_store::with_theme_store;
use melyth_foundation::interface_theme::theme_xml::parse_theme_xml;

use crate::app_windows::app_window_error::AppWindowError;

pub fn add_theme_preset(name: &str) -> Result<String, AppWindowError> {
    Ok(with_theme_store(|store, _| store.add_preset(name))??)
}

pub fn remove_theme_preset(name: &str) -> Result<String, AppWindowError> {
    Ok(with_theme_store(|store, shade| store.remove_preset(name, shade))??)
}

pub fn save_theme_preset(name: &str) -> Result<String, AppWindowError> {
    Ok(with_theme_store(|store, _| store.save_preset(name))??)
}

pub fn reset_default_theme() -> Result<String, AppWindowError> {
    Ok(with_theme_store(|store, shade| {
        store.reset_default(shade);

        store.active_preset.clone()
    })?)
}

pub fn install_theme_xml(xml_text: &str, file_stem: &str) -> Result<String, AppWindowError> {
    let parsed = parse_theme_xml(xml_text, &file_stem.replace('_', " "))?;

    Ok(with_theme_store(|store, _| store.install_theme(parsed))?)
}
