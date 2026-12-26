use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_curves::curves_actions::CurveAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::object_facts::ObjectFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::properties_content::{ElementRoots, PropertiesContent};
use crate::panels::repeated_rows::{CAMERA_BACKGROUND_PANEL, TEXT_BOX_PANEL};
use crate::region::path_key_quoting::quoted;
use crate::region::pointer_pickers::{CLIP_POINTER, IMAGE_POINTER, add_pointer_picker};
use crate::region::strip_tab_reading::read_property;

const IMAGE_SOURCE: &str = "IMAGE";

fn read_name(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    match read_property(engine, path)? {
        PropertyValue::Text(name) | PropertyValue::Choice(name) if !name.is_empty() => Some(name),
        _ => None,
    }
}

fn camera_backgrounds_path(engine: &dyn SnapshotReads, object: &str) -> Option<String> {
    let camera = read_name(engine, &format!("objects[\"{}\"].data.name", quoted(object)))?;

    Some(format!("cameras[\"{}\"].background_images", quoted(&camera)))
}

fn background_roots(root: &str, source: &str, image: Option<&str>, clip: Option<&str>) -> ElementRoots {
    let image = image.map(|name| format!("images[\"{}\"]", quoted(name)));
    let clip = clip.map(|name| format!("movieclips[\"{}\"]", quoted(name)));
    let shown = if source == IMAGE_SOURCE { &image } else { &clip };
    let named = |owner: &str, root: &Option<String>| root.clone().map(|root| (owner.to_owned(), root));
    let color_space = clip.as_ref().map(|clip| format!("{clip}.colorspace_settings"));

    [
        Some(("CameraBackgroundImage".to_owned(), root.to_owned())),
        Some(("MovieClipUser".to_owned(), format!("{root}.clip_user"))),
        Some(("ImageUser".to_owned(), format!("{root}.image_user"))),
        named("ID", shown),
        named("Image", &image),
        named("MovieClip", &clip),
        named("ColorManagedInputColorspaceSettings", &color_space),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn add_camera_backgrounds(engine: &dyn SnapshotReads, object: &str, content: &mut PropertiesContent) {
    let Some(backgrounds) = camera_backgrounds_path(engine, object) else { return };

    let mut elements = Vec::new();

    while let Some(source) = read_name(engine, &format!("{backgrounds}[{}].source", elements.len())) {
        let root = format!("{backgrounds}[{}]", elements.len());
        let (image_path, clip_path) = (format!("{root}.image"), format!("{root}.clip"));
        let (image, clip) = (read_name(engine, &image_path), read_name(engine, &clip_path));

        add_pointer_picker(engine, (IMAGE_POINTER, &image_path), content);
        add_pointer_picker(engine, (CLIP_POINTER, &clip_path), content);
        elements.push(background_roots(&root, &source, image.as_deref(), clip.as_deref()));
    }

    content.repeated_rows.push((CAMERA_BACKGROUND_PANEL.to_owned(), elements));
}

fn add_text_boxes(engine: &dyn SnapshotReads, object: &str, content: &mut PropertiesContent) {
    let box_path = |index: usize| format!("objects[\"{}\"].data.text_boxes[{index}]", quoted(object));
    let elements = (0..)
        .map(box_path)
        .take_while(|root| read_property(engine, &format!("{root}.width")).is_some())
        .map(|root| vec![("TextBox".to_owned(), root)])
        .collect();

    content.repeated_rows.push((TEXT_BOX_PANEL.to_owned(), elements));
}

pub fn add_repeated_rows(engine: &dyn SnapshotReads, object: &ObjectFacts, content: &mut PropertiesContent) {
    if matches!(object.kind, ObjectKind::Camera { .. }) {
        add_camera_backgrounds(engine, &object.name, content);
    }
    if object.kind.text().is_some() {
        add_text_boxes(engine, &object.name, content);
    }
}

pub fn repeated_row_request(
    engine: &dyn SnapshotReads,
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<Action> {
    let part = engine.active_part()?;

    if operator == OperatorId::VIEW3D_CAMERA_BACKGROUND_IMAGE_ADD {
        return Some(Action::Object(ObjectAction::AddCameraBackgroundImage {
            part: Some(part.0),
            image: None,
            paths: Vec::new(),
        }));
    }

    let index = choice.number_of(ChoiceWord::Index)? as u32;

    match operator {
        OperatorId::VIEW3D_CAMERA_BACKGROUND_IMAGE_REMOVE => {
            Some(Action::Object(ObjectAction::RemoveCameraBackgroundImage { part: part.0, index }))
        }
        OperatorId::FONT_TEXTBOX_REMOVE => Some(Action::Curve(CurveAction::RemoveTextBox { index })),
        OperatorId::CLIP_RELOAD => {
            let backgrounds = camera_backgrounds_path(engine, &engine.object_facts(part)?.name)?;
            let name = read_name(engine, &format!("{backgrounds}[{index}].clip"))?;
            let clip = engine.data_block_id(DataBlockKind::MovieClip, &name)?;

            Some(Action::Clip(ClipAction::Reload { clip: Some(MovieClipId(clip)) }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_of<'roots>(roots: &'roots ElementRoots, owner: &str) -> Option<&'roots str> {
        roots.iter().find(|(listed, _)| listed == owner).map(|(_, root)| root.as_str())
    }

    #[test]
    fn a_backgrounds_name_row_follows_its_source() {
        let root = "cameras[\"Camera\"].background_images[1]";
        let of_source = |source: &str| background_roots(root, source, Some("Plan"), Some("Shot"));

        assert_eq!(root_of(&of_source("IMAGE"), "ID"), Some("images[\"Plan\"]"));
        assert_eq!(root_of(&of_source("MOVIE_CLIP"), "ID"), Some("movieclips[\"Shot\"]"));
        assert_eq!(
            root_of(&of_source("MOVIE_CLIP"), "MovieClipUser"),
            Some("cameras[\"Camera\"].background_images[1].clip_user")
        );
    }

    #[test]
    fn an_empty_background_has_no_image_rows() {
        let roots = background_roots("cameras[\"Camera\"].background_images[0]", "IMAGE", None, None);

        assert_eq!(root_of(&roots, "Image"), None);
        assert_eq!(root_of(&roots, "ID"), None);
    }
}
