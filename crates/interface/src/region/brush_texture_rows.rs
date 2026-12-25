use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_sculpt::sculpt_action::SculptAction;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::brush_texture_template::{BRUSH_MASK_TEXTURE_FAMILY, BRUSH_TEXTURE_FAMILY};
use crate::panels::data_block_template::{browse_path, browsed_family_of, template_key_of};
use crate::panels::properties_content::PropertiesContent;
use crate::region::melyth_region_content::{IMAGE_PAINT_SETTINGS, paint_settings_name, viewport_mode_of};
use crate::region::melyth_region_data_blocks::choices_of;
use crate::region::melyth_region_previews::{PropertiesPreview, preview_picture_id};
use crate::region::palette_requests::named_data_block;
use crate::region::path_key_quoting::quoted;

const TEXTURE_SLOTS: [(&str, &str); 2] =
    [(BRUSH_TEXTURE_FAMILY, "texture_slot"), (BRUSH_MASK_TEXTURE_FAMILY, "mask_texture_slot")];

fn slot_path_of(engine: &dyn SnapshotReads, family: &str) -> Option<PropertyPath> {
    let settings = paint_settings_name(viewport_mode_of(engine)).unwrap_or(IMAGE_PAINT_SETTINGS);
    let (_, slot) = TEXTURE_SLOTS.iter().find(|(listed, _)| *listed == family)?;

    PropertyPath::parse(&format!("scene.tool_settings.{settings}.brush.{slot}.texture")).ok()
}

fn texture_in_slot(engine: &dyn SnapshotReads, family: &str) -> Option<String> {
    match engine.property_value(&slot_path_of(engine, family)?)? {
        PropertyValue::Text(name) => Some(name).filter(|name| !name.is_empty()),
        _ => None,
    }
}

pub fn add_brush_textures(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    for (family, _) in TEXTURE_SLOTS {
        if slot_path_of(engine, family).is_none() {
            continue;
        }

        let chosen = texture_in_slot(engine, family)
            .and_then(|name| Some((engine.data_block_id(DataBlockKind::Texture, &name)?, name)));
        let shown = chosen.as_ref().map_or(ShownValue::Missing, |(id, _)| ShownValue::Choice(id.to_string()));

        content.data_block_choices.push((family.to_owned(), choices_of(engine, DataBlockKind::Texture)));
        content.local_values.push((browse_path(family), shown));

        if let Some((id, name)) = chosen {
            content.data_block_names.push((family.to_owned(), format!("textures[\"{}\"].name", quoted(&name))));
            content.pictures.push((family.to_owned(), preview_picture_id(PropertiesPreview::Texture(id))));
        }
    }
}

fn assigned_texture(engine: &dyn SnapshotReads, family: &str, name: String) -> Option<Action> {
    Some(Action::Data(DataAction::SetProperty {
        path: slot_path_of(engine, family)?,
        value: PropertyValue::Text(name),
        scope: Default::default(),
        gesture: None,
    }))
}

pub fn brush_texture_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let family = browsed_family_of(path)?;
    if !TEXTURE_SLOTS.iter().any(|(listed, _)| *listed == family) {
        return None;
    }

    assigned_texture(engine, family, named_data_block(engine, DataBlockKind::Texture, shown)?)
}

pub fn brush_texture_operator_request(engine: &dyn SnapshotReads, operation: &PressedOperation) -> Option<Action> {
    if let Some(family) = template_key_of(operation, ChoiceWord::New) {
        let mask = match family.as_str() {
            BRUSH_TEXTURE_FAMILY => false,
            BRUSH_MASK_TEXTURE_FAMILY => true,
            _ => return None,
        };

        return Some(Action::Sculpt(SculptAction::NewBrushTexture { mask: Some(mask), paint_mode: None }));
    }

    assigned_texture(engine, &template_key_of(operation, ChoiceWord::Unlink)?, String::new())
}
