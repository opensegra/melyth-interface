use crate::panels::data_block_template::data_block_template;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;

pub const BRUSH_TEXTURE_FAMILY: &str = "brush_texture";
pub const BRUSH_MASK_TEXTURE_FAMILY: &str = "brush_mask_texture";
const MASK_PANELS: [&str; 2] = ["VIEW3D_PT_tools_mask_texture", "IMAGE_PT_tools_mask_texture"];
const TEXTURE_PREVIEW_POINTS: f32 = 120.0;

pub fn brush_texture_rows(panel_id: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    let family = if MASK_PANELS.contains(&panel_id) { BRUSH_MASK_TEXTURE_FAMILY } else { BRUSH_TEXTURE_FAMILY };
    let preview =
        content.picture_of(family).map(|picture| PanelRow::Picture { picture, height_points: TEXTURE_PREVIEW_POINTS });
    let picker = data_block_template(family, content, content.data_block_name_of(family));

    preview.into_iter().chain([picker]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mask_panel_edits_the_mask_slot_and_an_assigned_texture_shows_its_picture() {
        let content = PropertiesContent {
            pictures: vec![(BRUSH_TEXTURE_FAMILY.to_owned(), 7)],
            data_block_names: vec![(BRUSH_TEXTURE_FAMILY.to_owned(), "textures[\"Clouds\"].name".to_owned())],
            ..PropertiesContent::default()
        };
        let texture = brush_texture_rows("VIEW3D_PT_tools_brush_texture", &content);
        let mask = brush_texture_rows("VIEW3D_PT_tools_mask_texture", &content);

        assert!(matches!(texture[0], PanelRow::Picture { picture: 7, .. }));
        assert!(format!("{:?}", texture[1]).contains("textures[\\\"Clouds\\\"].name"));
        assert_eq!(mask.len(), 1);
        assert!(format!("{:?}", mask[0]).contains(BRUSH_MASK_TEXTURE_FAMILY));
    }
}
