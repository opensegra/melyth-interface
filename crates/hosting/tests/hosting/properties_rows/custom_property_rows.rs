use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::io::export::custom_property::CustomValue;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::custom_property_content::CustomPropertiesContent;
use melyth_interface::panels::custom_property_rows::choice_of_path;
use melyth_interface::region::custom_property_owners::shown_property_owners;
use melyth_interface::region::custom_property_reading::{
    CustomPropertyPath, custom_properties_content, custom_property_operator_request,
};
use melyth_interface::region::property_press::property_action_of;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn shown_owners(engine: &mut Engine) -> Vec<CustomPropertiesContent> {
    let snapshot = engine.published_snapshot();
    let part = snapshot.active_part();
    let object = part.and_then(|id| snapshot.object_facts(id));
    let owners = shown_property_owners(&*snapshot, (part, object.as_ref()), snapshot.scene_facts().as_ref(), None);

    custom_properties_content(&*snapshot, owners)
}

fn owner_of(engine: &mut Engine, member: &str) -> CustomPropertiesContent {
    shown_owners(engine)
        .into_iter()
        .find(|shown| shown.member == member)
        .unwrap_or_else(|| panic!("the startup scene shows {member}"))
}

#[test]
fn new_edit_and_remove_reach_the_owner_the_tab_shows() {
    let mut engine = startup_engine();

    for member in ["object", "object.data", "material", "scene", "world", "view_layer", "workspace"] {
        let owner = owner_of(&mut engine, member);
        let add = custom_property_operator_request(OperatorId::WM_PROPERTIES_ADD, &choice_of_path(&owner.owner))
            .unwrap_or_else(|| panic!("New works for {member}"));

        assert!(owner.properties.is_empty(), "{member}");

        perform(&mut engine, add);

        let added = owner_of(&mut engine, member).properties;
        let path = added.first().map(|property| property.path.clone()).unwrap_or_else(|| panic!("{member} has one"));

        assert_eq!(shown_value(&mut engine, &path), ShownValue::Real(1.0), "{member}");

        let edit = property_action_of(&*engine.published_snapshot(), &path, &ShownValue::Real(0.25), None)
            .unwrap_or_else(|| panic!("{member} takes a number"));

        perform(&mut engine, edit);
        assert_eq!(shown_value(&mut engine, &path), ShownValue::Real(0.25), "{member}");

        perform(&mut engine, Action::Interface(InterfaceAction::Undo));
        assert_eq!(shown_value(&mut engine, &path), ShownValue::Real(1.0), "{member}");

        let remove = custom_property_operator_request(OperatorId::WM_PROPERTIES_REMOVE, &choice_of_path(&path))
            .unwrap_or_else(|| panic!("{member} removes"));

        perform(&mut engine, remove);
        assert!(owner_of(&mut engine, member).properties.is_empty(), "{member}");
    }
}

#[test]
fn a_row_path_finds_the_property_it_names() {
    let mut engine = startup_engine();
    let owner = owner_of(&mut engine, "object");
    let add = custom_property_operator_request(OperatorId::WM_PROPERTIES_ADD, &choice_of_path(&owner.owner))
        .unwrap_or_else(|| panic!("New works"));

    perform(&mut engine, add);

    let path = CustomPropertyPath::parse(&format!("{}:prop", owner.owner)).unwrap_or_else(|| panic!("a path"));
    let snapshot = engine.published_snapshot();

    assert!(matches!(path.owner, PropertyOwner::Object(_)));
    assert_eq!(path.property(&*snapshot).map(|found| found.value.clone()), Some(CustomValue::Float(1.0)));
}
