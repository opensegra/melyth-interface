use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const THEME_PATH: &str = "themes.theme";
pub const THEME_PRESET_PATH: &str = "themes.preset";
pub const THEME_PANEL: &str = "USERPREF_PT_theme";
pub const COLOUR_SETS_PANEL: &str = "USERPREF_PT_theme_color_sets";
pub const BONE_COLOUR_SETS_PANEL: &str = "USERPREF_PT_theme_bone_color_sets";
pub const COLLECTION_COLOURS_PANEL: &str = "USERPREF_PT_theme_collection_colors";
pub const STRIP_COLOURS_PANEL: &str = "USERPREF_PT_theme_strip_colors";

const THEMES_FORM: &str = include_str!("../../../data/interface/forms/preferences_themes.tsv");

pub fn themes_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(THEMES_FORM, snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelLayout;
    use crate::panels::panel_row::PanelRow;

    fn panel_ids(panels: &[PanelLayout]) -> Vec<String> {
        let mut found = Vec::new();

        for shown in panels {
            found.push(shown.id.clone());
            found.extend(panel_ids(&shown.children));
        }

        found
    }

    #[test]
    fn every_theme_panel_the_reference_registers_is_drawn_once() {
        let drawn = panel_ids(&themes_page_layout(&AppWindowSnapshot::default()).panels);
        let expected = [
            THEME_PANEL,
            "USERPREF_PT_theme_user_interface",
            "USERPREF_PT_theme_interface_panel",
            "USERPREF_PT_theme_interface_state",
            "USERPREF_PT_theme_interface_icons",
            "USERPREF_PT_theme_text_style",
            "USERPREF_PT_theme_interface_gizmos",
            "USERPREF_PT_theme_interface_styles",
            "USERPREF_PT_theme_interface_transparent_checker",
            COLOUR_SETS_PANEL,
            BONE_COLOUR_SETS_PANEL,
            COLLECTION_COLOURS_PANEL,
            STRIP_COLOURS_PANEL,
        ];

        assert_eq!(drawn, expected, "space_userpref.py:3041 and :3092-:3103 register these thirteen, in this order");
    }

    #[test]
    fn no_two_rows_of_the_theme_page_answer_to_the_same_control_id() {
        let drawn = themes_page_layout(&AppWindowSnapshot::default());
        let mut seen = std::collections::BTreeSet::new();

        for id in control_ids(&drawn.panels) {
            assert!(seen.insert(id.clone()), "{id} is drawn twice, so a click cannot say which row it meant");
        }
    }

    fn control_ids(panels: &[PanelLayout]) -> Vec<String> {
        let mut found = Vec::new();

        for shown in panels {
            for node in shown.header.iter().chain(shown.body.iter()) {
                found.extend(node_control_ids(node));
            }

            found.extend(control_ids(&shown.children));
        }

        found
    }

    fn node_control_ids(node: &PanelRow) -> Vec<String> {
        match node {
            PanelRow::Operator { operation, .. } => vec![operation.control_id()],
            PanelRow::Property { field: path, .. } => vec![path.path().to_owned()],
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Boxed { children } => children.iter().flat_map(node_control_ids).collect(),
            _ => Vec::new(),
        }
    }
}
