use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::content_panels::PLANE_TRACK_IMAGE_FAMILY;
use crate::panels::data_block_template::{browse_path, browsed_family_of, template_key_of};
use crate::panels::properties_content::PropertiesContent;
use crate::region::melyth_region_data_blocks::choices_of;
use crate::region::palette_requests::named_data_block;
use crate::region::path_key_quoting::quoted;

fn shown_image_of(clip: &MovieClip) -> Option<u64> {
    let object = clip.tracking.active_object()?;

    object.plane_tracks.get(object.active_plane_track?)?.image
}

pub fn add_plane_track_image(engine: &dyn SnapshotReads, clip: &MovieClip, content: &mut PropertiesContent) {
    let family = PLANE_TRACK_IMAGE_FAMILY;
    let image = shown_image_of(clip);
    let shown = image.map_or(ShownValue::Missing, |id| ShownValue::Choice(id.to_string()));
    let name = image.and_then(|id| engine.data_block_name(DataBlockKey { kind: DataBlockKind::Image, id }));

    content.data_block_choices.push((family.to_owned(), choices_of(engine, DataBlockKind::Image)));
    content.local_values.push((browse_path(family), shown));

    if let Some(name) = name {
        content.data_block_names.push((family.to_owned(), format!("images[\"{}\"].name", quoted(&name))));
    }
}

fn assigned_image(clip: &MovieClip, name: String) -> Option<Action> {
    let path = format!("movieclips[\"{}\"].tracking.plane_tracks.active.image", quoted(&clip.name));

    Some(Action::Data(DataAction::SetProperty {
        path: PropertyPath::parse(&path).ok()?,
        value: PropertyValue::Text(name),
        scope: Default::default(),
        gesture: None,
    }))
}

pub fn plane_track_image_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    if browsed_family_of(path)? != PLANE_TRACK_IMAGE_FAMILY {
        return None;
    }

    assigned_image(engine.editors_movie_clip()?, named_data_block(engine, DataBlockKind::Image, shown)?)
}

pub fn plane_track_image_operator_request(engine: &dyn SnapshotReads, operation: &PressedOperation) -> Option<Action> {
    if template_key_of(operation, ChoiceWord::Unlink)? != PLANE_TRACK_IMAGE_FAMILY {
        return None;
    }

    assigned_image(engine.editors_movie_clip()?, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_is_assigned_by_name_to_the_clips_active_plane_track() {
        let clip = MovieClip { name: "Plate \"A\"".to_owned(), ..MovieClip::default() };
        let Some(Action::Data(DataAction::SetProperty { path, value, .. })) = assigned_image(&clip, "Sky".to_owned())
        else {
            panic!("no property is set");
        };

        assert_eq!(path.to_string(), r#"movieclips["Plate \"A\""].tracking.plane_tracks.active.image"#);
        assert_eq!(value, PropertyValue::Text("Sky".to_owned()));
    }
}
