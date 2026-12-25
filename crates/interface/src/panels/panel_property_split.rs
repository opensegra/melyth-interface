use crate::panels::panel_property_split_table::PANEL_PROPERTY_SPLITS;

pub fn drawn_property_split(panel_id: &str) -> Option<bool> {
    let index = PANEL_PROPERTY_SPLITS.binary_search_by(|entry| entry.panel_id.cmp(panel_id)).ok()?;

    Some(PANEL_PROPERTY_SPLITS[index].splits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_by_panel_id_without_repeats() {
        let unsorted = PANEL_PROPERTY_SPLITS.windows(2).find(|pair| pair[0].panel_id >= pair[1].panel_id);

        assert_eq!(unsorted, None);
    }

    #[test]
    fn panels_read_the_split_their_draw_code_sets() {
        assert_eq!(drawn_property_split("VIEW3D_PT_shading_options_shadow"), Some(true));
        assert_eq!(drawn_property_split("VIEW3D_PT_collections"), Some(false));
        assert_eq!(drawn_property_split("VIEW3D_PT_shading_lighting"), None);
        assert_eq!(drawn_property_split("VIEW3D_PT_shading_color"), None);
    }
}
