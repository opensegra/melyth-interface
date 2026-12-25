use melyth_action_values::grease_pencil::annotation::AnnotationOwnerKind;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::annotation_action::AnnotationAction;
use melyth_actions::grease_pencil_data_action::LayerListDirection;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::annotation_facts::{AnnotationFacts, AnnotationLayerFacts};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::data_block_template::{new_family_of, unlinked_family_of};
use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::panels::property_definitions::property_definition;
use crate::region::live_property::LiveProperty;

pub const ANNOTATION_LAYERS: &str = "layers";
pub const ANNOTATION_FAMILY: &str = "annotation";

const ANNOTATION_OWNER: &str = "AnnotationOwner";
const LAYER_OWNER: &str = "AnnotationLayer";
pub const TOOL_THICKNESS_PATH: &str = "scene.tool_settings.annotation_thickness";
const OWNER_PREFIX: &str = "annotated.";
const NAME_SUFFIX: &str = "annotation.name";
const LAYER_SUFFIX: &str = "annotation.layer";
const SCENE_WORD: &str = "scene";
const IMAGE_WORD: &str = "image";
const CLIP_WORD: &str = "clip";
const ACTIVE: &str = "active";
const OPACITY: &str = "annotation_opacity";
const CUSTOM_COLORS: &str = "annotation_onion_use_custom_color";
const ENGINE_ARRIVES: &str = "#3104";
const OPACITY_PRECISION: u8 = 3;
const LAYER_SETTINGS: [&str; 10] = [
    "lock",
    "lock_frame",
    OPACITY,
    "thickness",
    "use_annotation_onion_skinning",
    CUSTOM_COLORS,
    "annotation_onion_before_range",
    "annotation_onion_after_range",
    "annotation_onion_before_color",
    "annotation_onion_after_color",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnotationSubject {
    Scene,
    Image(u64),
    Clip(u64),
}

impl AnnotationSubject {
    fn owner(self) -> Option<AnnotationOwnerKind> {
        Some(match self {
            Self::Scene => AnnotationOwnerKind::Scene,
            Self::Image(_) => AnnotationOwnerKind::Image,
            Self::Clip(_) => AnnotationOwnerKind::Clip,
        })
    }

    fn owner_id(self) -> Option<u64> {
        match self {
            Self::Scene => None,
            Self::Image(id) | Self::Clip(id) => Some(id),
        }
    }

    fn type_name(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Image(_) => "Image",
            Self::Clip(_) => "MovieClip",
        }
    }

    fn root(self) -> String {
        match self {
            Self::Scene => format!("{OWNER_PREFIX}{SCENE_WORD}"),
            Self::Image(id) => format!("{OWNER_PREFIX}{IMAGE_WORD}.{id}"),
            Self::Clip(id) => format!("{OWNER_PREFIX}{CLIP_WORD}.{id}"),
        }
    }

    fn layer_root(self) -> String {
        format!("{}.{LAYER_SUFFIX}", self.root())
    }

    pub fn setting_paths(self) -> Vec<String> {
        let layer_root = self.layer_root();

        LAYER_SETTINGS
            .iter()
            .map(|identifier| format!("{layer_root}.{identifier}"))
            .chain([format!("{}.{NAME_SUFFIX}", self.root()), TOOL_THICKNESS_PATH.to_owned()])
            .collect()
    }

    fn of_path(path: &str) -> Option<(Self, &str)> {
        let (word, rest) = path.strip_prefix(OWNER_PREFIX)?.split_once('.')?;

        if word == SCENE_WORD {
            return Some((Self::Scene, rest));
        }

        let (id, rest) = rest.split_once('.')?;
        let id = id.parse().ok()?;

        match word {
            IMAGE_WORD => Some((Self::Image(id), rest)),
            CLIP_WORD => Some((Self::Clip(id), rest)),
            _ => None,
        }
    }

    fn annotation(self, engine: &dyn SnapshotReads) -> Option<AnnotationFacts> {
        engine.annotation_facts(self.owner()?, self.owner_id())
    }
}

pub fn is_annotation_row_path(path: &str) -> bool {
    path == TOOL_THICKNESS_PATH || AnnotationSubject::of_path(path).is_some()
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
        CUSTOM_COLORS => ShownValue::Flag(layer.use_custom_onion_colors),
        "annotation_onion_before_range" => ShownValue::Whole(i64::from(layer.onion_before_range)),
        "annotation_onion_after_range" => ShownValue::Whole(i64::from(layer.onion_after_range)),
        "annotation_onion_before_color" => shown_colour(layer.onion_before_color),
        "annotation_onion_after_color" => shown_colour(layer.onion_after_color),
        _ => return None,
    })
}

fn layer_identifier_of(rest: &str) -> Option<&str> {
    rest.strip_prefix(LAYER_SUFFIX)?.strip_prefix('.')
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
    let (subject, rest) = AnnotationSubject::of_path(path)?;

    if rest == NAME_SUFFIX {
        return Some(LiveProperty {
            value: ShownValue::Text(subject.annotation(engine)?.name),
            control: Some(PropertyControl::Text),
            settable: false,
            arrives: Some(ENGINE_ARRIVES.to_owned()),
        });
    }

    let identifier = layer_identifier_of(rest)?;

    layer_property(subject.annotation(engine)?.active()?, identifier)
}

fn layer_setting_action(subject: AnnotationSubject, layer: &str, identifier: &str, shown: ShownValue) -> Action {
    Action::Annotation(AnnotationAction::AnnotationPropertySet {
        owner: subject.owner(),
        owner_id: subject.owner_id(),
        layer: Some(layer.to_owned()),
        property: Some(identifier.to_owned()),
        value: Some(shown),
        gesture: None,
    })
}

pub fn annotation_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let (subject, rest) = AnnotationSubject::of_path(path)?;
    let identifier = layer_identifier_of(rest)?;
    let facts = subject.annotation(engine)?;
    let layer = facts.active()?;

    layer_property(layer, identifier)
        .filter(|property| property.settable)
        .map(|_| layer_setting_action(subject, &layer.name, identifier, shown.clone()))
}

fn listed_index(layer_count: usize, index: usize) -> Option<usize> {
    layer_count.checked_sub(index + 1)
}

fn layer_list(facts: &AnnotationFacts) -> ListContent {
    ListContent {
        rows: facts.layers.iter().rev().map(|layer| layer.name.clone()).collect(),
        active: facts.active_layer.and_then(|index| listed_index(facts.layers.len(), index)),
        arrival: None,
        checks: Vec::new(),
    }
}

pub fn annotation_layer_request(engine: &dyn SnapshotReads, subject: AnnotationSubject, row: usize) -> Option<Action> {
    let facts = subject.annotation(engine)?;
    let layer = facts.layers.get(listed_index(facts.layers.len(), row)?)?;

    Some(layer_setting_action(subject, &layer.name, ACTIVE, ShownValue::Flag(true)))
}

pub fn new_annotation_action(subject: AnnotationSubject) -> Action {
    Action::Annotation(AnnotationAction::AnnotationAdd { owner: subject.owner(), owner_id: subject.owner_id() })
}

pub fn unlinked_annotation_action(subject: AnnotationSubject) -> Action {
    Action::Annotation(AnnotationAction::DataUnlink { owner: subject.owner(), owner_id: subject.owner_id() })
}

fn moved_layer_direction(choice: &OperatorChoice) -> LayerListDirection {
    match choice.parts() {
        [ChoicePart::Word(ChoiceWord::Down)] => LayerListDirection::Down,
        _ => LayerListDirection::Up,
    }
}

fn layer_operator_action(subject: AnnotationSubject, operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    let (owner, owner_id) = (subject.owner(), subject.owner_id());

    let built = match operator {
        OperatorId::GPENCIL_ANNOTATION_ADD => return Some(new_annotation_action(subject)),
        OperatorId::GPENCIL_DATA_UNLINK => return Some(unlinked_annotation_action(subject)),
        OperatorId::GPENCIL_LAYER_ANNOTATION_ADD => AnnotationAction::LayerAnnotationAdd { owner, owner_id },
        OperatorId::GPENCIL_LAYER_ANNOTATION_REMOVE => AnnotationAction::LayerAnnotationRemove { owner, owner_id },
        OperatorId::GPENCIL_LAYER_ANNOTATION_MOVE => {
            AnnotationAction::LayerAnnotationMove { owner, owner_id, direction: Some(moved_layer_direction(choice)) }
        }
        OperatorId::GPENCIL_ANNOTATION_ACTIVE_FRAME_DELETE => {
            AnnotationAction::AnnotationActiveFrameDelete { owner, owner_id }
        }
        _ => return None,
    };

    Some(Action::Annotation(built))
}

pub fn annotation_press_action(
    engine: &dyn SnapshotReads,
    subject: AnnotationSubject,
    operation: &PressedOperation,
) -> Option<Action> {
    match operation {
        PressedOperation::ListRow(row) if row.list == ANNOTATION_LAYERS => {
            annotation_layer_request(engine, subject, row.index)
        }
        PressedOperation::Operator { operator, choice } => layer_operator_action(subject, *operator, choice),
        PressedOperation::Template { .. } if new_family_of(operation) == Some(ANNOTATION_FAMILY) => {
            Some(new_annotation_action(subject))
        }
        PressedOperation::Template { .. } if unlinked_family_of(operation) == Some(ANNOTATION_FAMILY) => {
            Some(unlinked_annotation_action(subject))
        }
        _ => None,
    }
}

pub fn add_annotation_content(engine: &dyn SnapshotReads, subject: AnnotationSubject, content: &mut PropertiesContent) {
    content.owner_roots.push((LAYER_OWNER.to_owned(), subject.layer_root()));

    let Some(facts) = subject.annotation(engine) else { return };

    content.owner_roots.push((ANNOTATION_OWNER.to_owned(), subject.root()));
    content.add_list((ANNOTATION_LAYERS.to_owned(), layer_list(&facts)));
}

pub fn annotation_poll_reads(
    engine: &dyn SnapshotReads,
    subject: Option<AnnotationSubject>,
) -> [(&'static str, ShownValue); 5] {
    let facts = subject.and_then(|found| found.annotation(engine));
    let layer_count = facts.as_ref().map_or(0, |found| found.layers.len());
    let has_active_layer = facts.as_ref().is_some_and(|found| found.active().is_some());
    let owner_type = subject.map_or(ShownValue::Missing, |found| ShownValue::Choice(found.type_name().to_owned()));

    [
        ("context.annotation_data_owner", ShownValue::Flag(subject.is_some())),
        ("context.annotation_data_owner.rna_type", owner_type),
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
            shown_keyframe: None,
            color: [0.38, 0.61, 0.78],
            opacity: 1.0,
            thickness_pixels: 3,
            show_in_front: true,
            use_onion_skinning: false,
            use_custom_onion_colors: false,
            onion_before_range: 4,
            onion_after_range: 1,
            onion_before_color: [0.302, 0.851, 0.302],
            onion_after_color: [0.25, 0.1, 1.0],
        }
    }

    #[test]
    fn the_list_shows_the_newest_layer_first_and_marks_the_active_one() {
        let facts = AnnotationFacts {
            id: 0,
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
    fn a_row_path_names_its_owner_and_its_layer_setting() {
        for subject in [AnnotationSubject::Scene, AnnotationSubject::Image(4), AnnotationSubject::Clip(7)] {
            let path = format!("{}.lock", subject.layer_root());
            let (found, rest) = AnnotationSubject::of_path(&path).unwrap_or_else(|| panic!("{path} names an owner"));

            assert_eq!(found, subject);
            assert_eq!(layer_identifier_of(rest), Some("lock"));
        }

        assert_eq!(layer_identifier_of(NAME_SUFFIX), None);
        assert!(AnnotationSubject::of_path("annotated.image.first.annotation.name").is_none());
        assert!(!is_annotation_row_path("scene.name"));
        assert!(matches!(control_of(OPACITY), Some(PropertyControl::Slider { .. })));
        assert!(matches!(control_of("annotation_onion_after_color"), Some(PropertyControl::Colour { .. })));
    }
}
