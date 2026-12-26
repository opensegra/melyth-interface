pub const THEME_ROOT: &str = "Theme.";

fn editor_owner(editor: &str) -> Option<&'static str> {
    let owner = match editor {
        "view_3d" => "ThemeView3D",
        "graph_editor" => "ThemeGraphEditor",
        "file_browser" => "ThemeFileBrowser",
        "nla_editor" => "ThemeNLAEditor",
        "dopesheet_editor" => "ThemeDopeSheet",
        "image_editor" => "ThemeImageEditor",
        "sequence_editor" => "ThemeSequenceEditor",
        "properties" => "ThemeProperties",
        "text_editor" => "ThemeTextEditor",
        "node_editor" => "ThemeNodeEditor",
        "outliner" => "ThemeOutliner",
        "info" => "ThemeInfo",
        "preferences" => "ThemePreferences",
        "console" => "ThemeConsole",
        "clip_editor" => "ThemeClipEditor",
        "spreadsheet" => "ThemeSpreadsheet",
        _ => return None,
    };

    Some(owner)
}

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
        ["common", "anim", identifier] => ("ThemeCommonAnim", identifier),
        ["common", "curves", identifier] => ("ThemeCommonCurves", identifier),
        ["bone_color_sets", _, identifier] => ("ThemeBoneColorSet", identifier),
        ["collection_color", _, identifier] => ("ThemeCollectionColor", identifier),
        ["strip_color", _, identifier] => ("ThemeStripColor", identifier),
        [editor, identifier] => (editor_owner(editor)?, identifier),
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
        assert_eq!(control("Theme.node_editor.grid"), Some(PropertyControl::Colour { has_alpha: false }));
        assert_eq!(control("Theme.common.anim.long_key"), Some(PropertyControl::Colour { has_alpha: true }));
        assert_eq!(control("Theme.collection_color.0.color"), Some(PropertyControl::Colour { has_alpha: false }));
        assert_eq!(control("Theme.node_editor.nothing"), None);
    }
}
