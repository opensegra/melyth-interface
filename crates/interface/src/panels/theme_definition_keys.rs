pub const THEME_ROOT: &str = "Theme.";

pub fn theme_definition_key(path: &str) -> Option<String> {
    let steps: Vec<&str> = path.strip_prefix(THEME_ROOT)?.split('.').collect();
    let (owner, identifier) = match steps.as_slice() {
        ["user_interface", "wcol_state", identifier] => ("ThemeWidgetStateColors", identifier),
        ["user_interface", _, identifier] => ("ThemeWidgetColors", identifier),
        ["user_interface", identifier] => ("ThemeUserInterface", identifier),
        ["regions", "asset_shelf", identifier] => ("ThemeRegionsAssetShelf", identifier),
        ["regions", "channels", identifier] => ("ThemeRegionsChannels", identifier),
        ["regions", "scrubbing", identifier] => ("ThemeRegionsScrubbing", identifier),
        ["regions", "sidebars", identifier] => ("ThemeRegionsSidebars", identifier),
        ["style", _, identifier] => ("ThemeFontStyle", identifier),
        ["view_3d", "space", "gradients", identifier] => ("ThemeGradientColors", identifier),
        ["view_3d", "space", identifier] => ("ThemeSpaceGradient", identifier),
        [_, "space", identifier] => ("ThemeSpaceGeneric", identifier),
        _ => return None,
    };

    Some(format!("{owner}.{identifier}"))
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::layout_tree::PropertyControl;

    use crate::panels::property_definitions::property_definition;

    #[test]
    fn a_theme_path_takes_the_definition_of_the_block_it_names() {
        let control = |path| property_definition(path).map(|definition| definition.control.clone());

        assert_eq!(control("Theme.user_interface.wcol_box.inner"), Some(PropertyControl::Colour { has_alpha: true }));
        assert_eq!(control("Theme.outliner.space.back"), Some(PropertyControl::Colour { has_alpha: false }));
        assert_eq!(control("Theme.user_interface.wcol_box.show_shaded"), Some(PropertyControl::Toggle));
        assert_eq!(control("Theme.user_interface.wcol_box.nothing"), None);
        assert_eq!(control("Theme.active_preset"), None);
    }
}
