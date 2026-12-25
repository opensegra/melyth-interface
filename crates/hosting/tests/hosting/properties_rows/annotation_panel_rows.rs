use melyth_actions::annotation_action::AnnotationAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::annotation_rows::{
    ANNOTATION_LAYERS, AnnotationSubject, add_annotation_content, annotation_layer_request, annotation_poll_reads,
    new_annotation_action,
};
use melyth_interface::region::property_press::property_action_of;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

const BEFORE_RANGE: &str = "annotated.scene.annotation.layer.annotation_onion_before_range";
const NAME: &str = "annotated.scene.annotation.name";
const LINK: &str = "annotated.scene.annotation.link";
const CUSTOM_COLORS: &str = "annotated.scene.annotation.layer.annotation_onion_use_custom_color";

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn layer_rows(engine: &mut Engine) -> (Vec<String>, Option<usize>) {
    let mut content = PropertiesContent::default();

    add_annotation_content(&*engine.published_snapshot(), AnnotationSubject::Scene, &mut content);

    content.list(ANNOTATION_LAYERS).map(|list| (list.rows.clone(), list.active)).unwrap_or_default()
}

#[test]
fn an_onion_skin_row_edits_the_active_layer_in_one_undo_step() {
    let mut engine = startup_engine();

    assert_eq!(shown_value(&mut engine, BEFORE_RANGE), ShownValue::Missing);

    perform(&mut engine, new_annotation_action(AnnotationSubject::Scene));

    let before = shown_value(&mut engine, BEFORE_RANGE);
    let edit = property_action_of(&*engine.published_snapshot(), BEFORE_RANGE, &ShownValue::Whole(9), None)
        .unwrap_or_else(|| panic!("the row builds an action"));

    perform(&mut engine, edit);
    assert_eq!(shown_value(&mut engine, BEFORE_RANGE), ShownValue::Whole(9));

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));
    assert_eq!(shown_value(&mut engine, BEFORE_RANGE), before);

    let custom = property_action_of(&*engine.published_snapshot(), CUSTOM_COLORS, &ShownValue::Flag(true), None)
        .unwrap_or_else(|| panic!("the custom colours row builds an action"));

    perform(&mut engine, custom);
    assert_eq!(shown_value(&mut engine, CUSTOM_COLORS), ShownValue::Flag(true));
}

#[test]
fn the_name_row_renames_the_annotation_and_the_list_shows_it() {
    let mut engine = startup_engine();

    perform(&mut engine, new_annotation_action(AnnotationSubject::Scene));

    let rename = property_action_of(&*engine.published_snapshot(), NAME, &ShownValue::Text("Notes".to_owned()), None)
        .unwrap_or_else(|| panic!("the name row builds an action"));

    perform(&mut engine, rename);
    assert_eq!(shown_value(&mut engine, NAME), ShownValue::Text("Notes".to_owned()));

    let rows = engine.published_snapshot().annotation_rows();
    let linked = rows.iter().find(|row| row.name == "Notes").map(|row| ShownValue::Choice(row.id.to_string()));

    assert_eq!(Some(shown_value(&mut engine, LINK)), linked);
}

#[test]
fn a_press_on_a_listed_layer_makes_it_the_active_one() {
    let mut engine = startup_engine();

    assert_eq!(layer_rows(&mut engine), (Vec::new(), None));

    perform(&mut engine, new_annotation_action(AnnotationSubject::Scene));
    perform(&mut engine, Action::Annotation(AnnotationAction::LayerAnnotationAdd { owner: None, owner_id: None }));

    assert_eq!(layer_rows(&mut engine), (vec!["Note.001".to_owned(), "Note".to_owned()], Some(0)));

    let press = annotation_layer_request(&*engine.published_snapshot(), AnnotationSubject::Scene, 1)
        .unwrap_or_else(|| panic!("a listed layer"));

    perform(&mut engine, press);
    assert_eq!(layer_rows(&mut engine).1, Some(1));

    let reads = annotation_poll_reads(&*engine.published_snapshot(), Some(AnnotationSubject::Scene));

    assert!(reads.contains(&("Annotation.layers", ShownValue::Whole(2))));
    assert!(reads.contains(&("context.active_annotation_layer", ShownValue::Flag(true))));
}

#[test]
fn an_editor_without_an_image_or_a_clip_offers_no_annotation() {
    let mut engine = startup_engine();
    let reads = annotation_poll_reads(&*engine.published_snapshot(), None);

    assert!(reads.contains(&("context.annotation_data_owner", ShownValue::Flag(false))));
    assert!(reads.contains(&("context.annotation_data", ShownValue::Flag(false))));
    assert!(reads.contains(&("Annotation.layers", ShownValue::Whole(0))));
}
