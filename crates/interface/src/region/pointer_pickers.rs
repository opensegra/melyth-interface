use melyth_action_values::document::object_links::LightLinkingSide;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_curves::curves_actions::CurveAction;
use melyth_actions::actions_physics::particle_action::ParticleAction;
use melyth_actions::data::DataAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::content_panels::bound_pointers;
use crate::panels::data_block_template::{
    browse_path, browsed_family_of, pointer_key, pointer_of_key, template_key_of,
};
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property_reading::parse_engine_path;
use crate::region::path_key_quoting::quoted;

pub const DATA_POINTER: &str = "data";
pub const TEXTURE_POINTER: &str = "texture";
pub const IMAGE_POINTER: &str = "image";
pub const CLIP_POINTER: &str = "movieclip";
const FONT_POINTER: &str = "font";
const PARTICLE_POINTER: &str = "particle";
const LIGHT_LINKING_POINTER: &str = "light_linking";
const BLOCKER_FIELD: &str = "blocker_collection";

const POINTED_COLLECTIONS: [(&str, Option<&str>); 10] = [
    (DATA_POINTER, None),
    (TEXTURE_POINTER, Some("textures")),
    (IMAGE_POINTER, Some("images")),
    (CLIP_POINTER, Some("movieclips")),
    (FONT_POINTER, Some("fonts")),
    ("sound", Some("sounds")),
    (PARTICLE_POINTER, Some("particles")),
    (LIGHT_LINKING_POINTER, Some("collections")),
    ("linestyle", Some("linestyles")),
    ("linestyle_texture", Some("textures")),
];

fn pointed_collection_of(family: &str) -> Option<Option<&'static str>> {
    POINTED_COLLECTIONS.iter().find(|(listed, _)| *listed == family).map(|(_, collection)| *collection)
}

fn name_path_of(family: &str, path: &str, name: &str) -> String {
    match pointed_collection_of(family).flatten() {
        Some(collection) => format!("{collection}[\"{}\"].name", quoted(name)),
        None => format!("{path}.name"),
    }
}

pub fn add_pointer_picker(engine: &dyn SnapshotReads, (family, path): (&str, &str), content: &mut PropertiesContent) {
    let key = pointer_key(family, path);

    if content.data_block_choices_of(&key).is_some() {
        return;
    }

    let Some(reading) = parse_engine_path(path).ok().and_then(|parsed| engine.property_reading(&parsed)) else {
        return;
    };
    let name = match reading.value {
        Some(PropertyValue::Text(name) | PropertyValue::Choice(name)) if !name.is_empty() => Some(name),
        _ => None,
    };
    let options = reading.choices.into_iter().map(|row| ChoiceOption {
        identifier: row.identifier,
        label: row.name,
        icon: None,
        tooltip: None,
        arrives: None,
    });

    content.data_block_choices.push((key.clone(), options.collect()));
    content.local_values.push((browse_path(&key), name.clone().map_or(ShownValue::Missing, ShownValue::Choice)));

    if let Some(name) = name {
        content.data_block_names.push((key, name_path_of(family, path, &name)));
    }
}

pub fn add_pointer_pickers(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    for (family, path) in content.pointers.clone() {
        add_pointer_picker(engine, (&family, &path), content);
    }
    for (family, path) in bound_pointers(content) {
        add_pointer_picker(engine, (family, &path), content);
    }
}

fn assigned_pointer(path: &str, name: String) -> Option<Action> {
    Some(Action::Data(DataAction::SetProperty {
        path: parse_engine_path(path).ok()?,
        value: PropertyValue::Text(name),
        scope: Default::default(),
        gesture: None,
    }))
}

pub fn pointer_browse_request(path: &str, shown: &ShownValue) -> Option<Action> {
    let (family, pointer) = pointer_of_key(browsed_family_of(path)?)?;
    let ShownValue::Choice(name) = shown else { return None };

    pointed_collection_of(family)?;

    assigned_pointer(pointer, name.clone())
}

fn new_pointed_request(family: &str, pointer: &str) -> Option<Action> {
    match family {
        TEXTURE_POINTER => {
            Some(Action::Data(DataAction::NewPropertyTexture { path: parse_engine_path(pointer).ok()? }))
        }
        PARTICLE_POINTER => Some(Action::Particle(ParticleAction::New { part: None, system: None })),
        LIGHT_LINKING_POINTER => {
            let linking = match pointer.rsplit('.').next() {
                Some(BLOCKER_FIELD) => LightLinkingSide::Blockers,
                _ => LightLinkingSide::Receivers,
            };

            Some(Action::Object(ObjectAction::LightLinkingCollectionNew { linking }))
        }
        _ => None,
    }
}

pub fn pointer_operator_request(operation: &PressedOperation) -> Option<Action> {
    if let Some(key) = template_key_of(operation, ChoiceWord::New) {
        let (family, pointer) = pointer_of_key(&key)?;

        return new_pointed_request(family, pointer);
    }

    let key = template_key_of(operation, ChoiceWord::Unlink)?;
    let (family, pointer) = pointer_of_key(&key)?;

    pointed_collection_of(family)?;

    if family == FONT_POINTER {
        let slot = pointer.rsplit('.').next()?.to_owned();

        return Some(Action::Curve(CurveAction::UnlinkFont { slot }));
    }

    assigned_pointer(pointer, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::row_operation::PanelTemplate;
    use melyth_action_values::operator_connection::choice::OperatorChoice;

    fn template(qualifier: &str) -> PressedOperation {
        PressedOperation::Template { template: PanelTemplate::Id, choice: OperatorChoice::parse_choice(qualifier) }
    }

    fn written(request: Option<Action>) -> (String, PropertyValue) {
        match request {
            Some(Action::Data(DataAction::SetProperty { path, value, .. })) => (path.to_string(), value),
            other => panic!("no property is set: {other:?}"),
        }
    }

    #[test]
    fn a_browsed_name_is_written_to_the_pointers_own_path() {
        let path = browse_path(&pointer_key(DATA_POINTER, "objects[\"Cube.001\"].data"));
        let request = pointer_browse_request(&path, &ShownValue::Choice("Sphere".to_owned()));

        assert_eq!(
            written(request),
            ("objects[\"Cube.001\"].data".to_owned(), PropertyValue::Text("Sphere".to_owned()))
        );
        assert!(pointer_browse_request("template_id.world", &ShownValue::Choice("1".to_owned())).is_none());
    }

    #[test]
    fn unlinking_clears_the_pointer_and_a_font_slot_returns_to_its_built_in_font() {
        let request = pointer_operator_request(&template("unlink.sound.speakers[\"Speaker\"].sound"));

        assert_eq!(written(request), ("speakers[\"Speaker\"].sound".to_owned(), PropertyValue::Text(String::new())));

        let font = pointer_operator_request(&template("unlink.font.objects[\"Text\"].data.font_bold"));

        assert!(matches!(font, Some(Action::Curve(CurveAction::UnlinkFont { slot })) if slot == "font_bold"));
    }

    #[test]
    fn new_gives_each_side_of_light_linking_its_collection() {
        let new = |field: &str| {
            pointer_operator_request(&template(&format!("new.light_linking.objects[\"Lamp\"].light_linking.{field}")))
        };

        assert!(matches!(
            new("receiver_collection"),
            Some(Action::Object(ObjectAction::LightLinkingCollectionNew { linking: LightLinkingSide::Receivers }))
        ));
        assert!(matches!(
            new("blocker_collection"),
            Some(Action::Object(ObjectAction::LightLinkingCollectionNew { linking: LightLinkingSide::Blockers }))
        ));
    }
}
