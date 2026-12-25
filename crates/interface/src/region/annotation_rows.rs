use melyth_action_values::grease_pencil::annotation::AnnotationOwnerKind;
use melyth_actions::annotation_action::AnnotationAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::annotation_facts::{AnnotationFacts, AnnotationLayerFacts};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::panels::property_definitions::property_definition;
use crate::region::live_property::LiveProperty;

pub const ANNOTATION_LAYERS: &str = "layers";

const ANNOTATION_OWNER: &str = "AnnotationOwner";
const ANNOTATION_OWNER_ROOT: &str = "annotated.scene";
const LAYER_OWNER: &str = "AnnotationLayer";
const NAME_PATH: &str = "annotated.scene.annotation.name";
const LAYER_ROOT: &str = "annotated.scene.annotation.layer";
const ACTIVE: &str = "active";
const OPACITY: &str = "annotation_opacity";
const CUSTOM_COLORS: &str = "annotation_onion_use_custom_color";
const ENGINE_ARRIVES: &str = "#3104";
const OPACITY_PRECISION: u8 = 3;

fn scene_annotation(engine: &dyn SnapshotReads) -> Option<AnnotationFacts> {
    engine.annotation_facts(AnnotationOwnerKind::Scene, None)
}

fn shown_colour(channels: [f32; 3]) -> ShownValue {
    ShownValue::Reals(channels.iter().map(|channel| f64::from(*channel)).collect())
}

fn layer_setting(layer: &AnnotationLayerFacts, identifier: &str) -> Option<ShownValue> {
    Some(match identifier {
        "lock" => ShownValue::Flag(layer.locked),
        "lock_frame" => ShownValue::Flag(layer.lock_frame),
        OPACITY => ShownValue::Real(f64::from(layer.opacity)),
        "thickness" => ShownValue::Whole(i64::from(layer.thickness_pixels)),
        "use_annotation_onion_skinning" => ShownValue::Flag(layer.use_onion_skinning),
        CUSTOM_COLORS => ShownValue::Flag(true),
        "annotation_onion_before_range" => ShownValue::Whole(i64::from(layer.onion_before_range)),
        "annotation_onion_after_range" => ShownValue::Whole(i64::from(layer.onion_after_range)),
        "annotation_onion_before_color" => shown_colour(layer.onion_before_color),
        "annotation_onion_after_color" => shown_colour(layer.onion_after_color),
        _ => return None,
    })
}

fn layer_identifier_of(path: &str) -> Option<&str> {
    path.strip_prefix(LAYER_ROOT)?.strip_prefix('.')
}

fn control_of(identifier: &str) -> Option<PropertyControl> {
    if identifier == OPACITY {
        return Some(PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: OPACITY_PRECISION, unit: None });
    }

    property_definition(&format!("{LAYER_OWNER}.{identifier}")).map(|definition| definition.control.clone())
}

fn layer_property(layer: &AnnotationLayerFacts, identifier: &str) -> Option<LiveProperty> {
    let waits = identifier == CUSTOM_COLORS;

    Some(LiveProperty {
        value: layer_setting(layer, identifier)?,
        control: control_of(identifier),
        settable: !waits,
        arrives: waits.then(|| ENGINE_ARRIVES.to_owned()),
    })
}

pub fn annotation_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if path == NAME_PATH {
        return Some(LiveProperty {
            value: ShownValue::Text(scene_annotation(engine)?.name),
            control: Some(PropertyControl::Text),
            settable: false,
            arrives: Some(ENGINE_ARRIVES.to_owned()),
        });
    }

    let identifier = layer_identifier_of(path)?;

    layer_property(scene_annotation(engine)?.active()?, identifier)
}

fn layer_setting_action(layer: &str, identifier: &str, shown: ShownValue) -> Action {
    Action::Annotation(AnnotationAction::AnnotationPropertySet {
        owner: Some(AnnotationOwnerKind::Scene),
        owner_id: None,
        layer: Some(layer.to_owned()),
        property: Some(identifier.to_owned()),
        value: Some(shown),
    })
}

pub fn annotation_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let identifier = layer_identifier_of(path)?;
    let facts = scene_annotation(engine)?;
    let layer = facts.active()?;

    layer_property(layer, identifier)
        .filter(|property| property.settable)
        .map(|_| layer_setting_action(&layer.name, identifier, shown.clone()))
}

fn listed_index(layer_count: usize, index: usize) -> Option<usize> {
    layer_count.checked_sub(index + 1)
}

fn layer_list(facts: &AnnotationFacts) -> ListContent {
    ListContent {
        rows: facts.layers.iter().rev().map(|layer| layer.name.clone()).collect(),
        active: facts.active_layer.and_then(|index| listed_index(facts.layers.len(), index)),
        arrival: None,
    }
}

pub fn annotation_layer_request(engine: &dyn SnapshotReads, row: usize) -> Option<Action> {
    let facts = scene_annotation(engine)?;
    let layer = facts.layers.get(listed_index(facts.layers.len(), row)?)?;

    Some(layer_setting_action(&layer.name, ACTIVE, ShownValue::Flag(true)))
}

pub fn new_annotation_action() -> Action {
    Action::Annotation(AnnotationAction::AnnotationAdd { owner: Some(AnnotationOwnerKind::Scene), owner_id: None })
}

pub fn unlinked_annotation_action() -> Action {
    Action::Annotation(AnnotationAction::DataUnlink { owner: Some(AnnotationOwnerKind::Scene), owner_id: None })
}

pub fn add_annotation_content(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    content.owner_roots.push((LAYER_OWNER.to_owned(), LAYER_ROOT.to_owned()));

    let Some(facts) = scene_annotation(engine) else { return };

    content.owner_roots.push((ANNOTATION_OWNER.to_owned(), ANNOTATION_OWNER_ROOT.to_owned()));
    content.add_list((ANNOTATION_LAYERS.to_owned(), layer_list(&facts)));
}

pub fn annotation_poll_reads(engine: &dyn SnapshotReads) -> [(&'static str, ShownValue); 5] {
    let facts = scene_annotation(engine);
    let layer_count = facts.as_ref().map_or(0, |found| found.layers.len());
    let has_active_layer = facts.as_ref().is_some_and(|found| found.active().is_some());

    [
        ("context.annotation_data_owner", ShownValue::Flag(true)),
        ("context.annotation_data_owner.rna_type", ShownValue::Choice("Scene".to_owned())),
        ("context.annotation_data", ShownValue::Flag(facts.is_some())),
        ("Annotation.layers", ShownValue::Whole(i64::try_from(layer_count).unwrap_or(i64::MAX))),
        ("context.active_annotation_layer", ShownValue::Flag(has_active_layer)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer_named(name: &str) -> AnnotationLayerFacts {
        AnnotationLayerFacts {
            name: name.to_owned(),
            hidden: false,
            locked: false,
            lock_frame: false,
            frame_count: 0,
            shows_keyframe: false,
            color: [0.38, 0.61, 0.78],
            opacity: 1.0,
            thickness_pixels: 3,
            show_in_front: true,
            use_onion_skinning: false,
            onion_before_range: 4,
            onion_after_range: 1,
            onion_before_color: [0.302, 0.851, 0.302],
            onion_after_color: [0.25, 0.1, 1.0],
        }
    }

    #[test]
    fn the_list_shows_the_newest_layer_first_and_marks_the_active_one() {
        let facts = AnnotationFacts {
            name: "Annotations".to_owned(),
            users: 1,
            layers: vec![layer_named("Note"), layer_named("Note.001"), layer_named("Note.002")],
            active_layer: Some(0),
        };
        let list = layer_list(&facts);

        assert_eq!(list.rows, ["Note.002", "Note.001", "Note"]);
        assert_eq!(list.active, Some(2));
        assert_eq!(listed_index(3, 0), Some(2));
        assert_eq!(listed_index(0, 0), None);
    }

    #[test]
    fn a_layer_row_shows_its_setting_and_only_custom_colours_wait() {
        let layer = layer_named("Note");
        let before = layer_property(&layer, "annotation_onion_before_range");
        let custom = layer_property(&layer, CUSTOM_COLORS);

        assert_eq!(before.as_ref().map(|property| property.value.clone()), Some(ShownValue::Whole(4)));
        assert!(before.is_some_and(|property| property.settable && property.arrives.is_none()));
        assert!(custom.is_some_and(|property| !property.settable && property.arrives.is_some()));
        assert!(layer_property(&layer, "pass_index").is_none());
    }

    #[test]
    fn only_paths_under_the_layer_name_a_layer_setting() {
        assert_eq!(layer_identifier_of("annotated.scene.annotation.layer.lock"), Some("lock"));
        assert_eq!(layer_identifier_of(NAME_PATH), None);
        assert!(matches!(control_of(OPACITY), Some(PropertyControl::Slider { .. })));
        assert!(matches!(control_of("annotation_onion_after_color"), Some(PropertyControl::Colour { .. })));
    }
}
