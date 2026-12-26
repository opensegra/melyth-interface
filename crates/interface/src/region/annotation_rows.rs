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
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::data_block_template::{new_family_of, unlinked_family_of};
use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::panels::property_definitions::property_definition;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

pub const ANNOTATION_LAYERS: &str = "layers";
pub const ANNOTATION_FAMILY: &str = "annotation";

const ANNOTATION_OWNER: &str = "AnnotationOwner";
const LAYER_OWNER: &str = "AnnotationLayer";
pub const TOOL_THICKNESS_PATH: &str = "scene.tool_settings.annotation_thickness";
const OWNER_PREFIX: &str = "annotated.";
const NAME_SUFFIX: &str = "annotation.name";
const LINK_SUFFIX: &str = "annotation.link";
const BROWSE_KEY: &str = "template_id:annotation";
const LAYER_SUFFIX: &str = "annotation.layer";
const SCENE_WORD: &str = "scene";
const IMAGE_WORD: &str = "image";
const CLIP_WORD: &str = "clip";
const TRACK_WORD: &str = "track";
const NODE_TREE_WORD: &str = "node_tree";
const ACTIVE: &str = "active";
const OPACITY: &str = "annotation_opacity";
const OPACITY_PRECISION: u8 = 3;
const COLOR: &str = "color";
const LAYER_SETTINGS: [&str; 11] = [
    COLOR,
    "lock",
    "lock_frame",
    OPACITY,
    "thickness",
    "use_annotation_onion_skinning",
    "annotation_onion_use_custom_color",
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
    Track(u64),
    NodeTree(u64),
}

impl AnnotationSubject {
    pub fn owner(self) -> Option<AnnotationOwnerKind> {
        Some(match self {
            Self::Scene => AnnotationOwnerKind::Scene,
            Self::Image(_) => AnnotationOwnerKind::Image,
            Self::Clip(_) => AnnotationOwnerKind::Clip,
            Self::Track(_) => AnnotationOwnerKind::Track,
            Self::NodeTree(_) => AnnotationOwnerKind::NodeTree,
        })
    }

    pub fn owner_id(self) -> Option<u64> {
        match self {
            Self::Scene => None,
            Self::Image(id) | Self::Clip(id) | Self::Track(id) | Self::NodeTree(id) => Some(id),
        }
    }

    fn type_name(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Image(_) => "Image",
            Self::Clip(_) => "MovieClip",
            Self::Track(_) => "MovieTrackingTrack",
            Self::NodeTree(_) => "NodeTree",
        }
    }

    fn root(self) -> String {
        match self {
            Self::Scene => format!("{OWNER_PREFIX}{SCENE_WORD}"),
            Self::Image(id) => format!("{OWNER_PREFIX}{IMAGE_WORD}.{id}"),
            Self::Clip(id) => format!("{OWNER_PREFIX}{CLIP_WORD}.{id}"),
            Self::Track(id) => format!("{OWNER_PREFIX}{TRACK_WORD}.{id}"),
            Self::NodeTree(id) => format!("{OWNER_PREFIX}{NODE_TREE_WORD}.{id}"),
        }
    }

    fn layer_root(self) -> String {
        format!("{}.{LAYER_SUFFIX}", self.root())
    }

    pub fn color_path(self) -> String {
        format!("{}.{COLOR}", self.layer_root())
    }

    pub fn setting_paths(self) -> Vec<String> {
        let layer_root = self.layer_root();

        LAYER_SETTINGS
            .iter()
            .map(|identifier| format!("{layer_root}.{identifier}"))
            .chain([
                format!("{}.{NAME_SUFFIX}", self.root()),
                format!("{}.{LINK_SUFFIX}", self.root()),
                TOOL_THICKNESS_PATH.to_owned(),
            ])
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
            TRACK_WORD => Some((Self::Track(id), rest)),
            NODE_TREE_WORD => Some((Self::NodeTree(id), rest)),
            _ => None,
        }
    }

    pub fn annotation(self, engine: &dyn SnapshotReads) -> Option<AnnotationFacts> {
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
        COLOR => shown_colour(layer.color),
        "lock" => ShownValue::Flag(layer.locked),
        "lock_frame" => ShownValue::Flag(layer.lock_frame),
        OPACITY => ShownValue::Real(f64::from(layer.opacity)),
        "thickness" => ShownValue::Whole(i64::from(layer.thickness_pixels)),
        "use_annotation_onion_skinning" => ShownValue::Flag(layer.use_onion_skinning),
        "annotation_onion_use_custom_color" => ShownValue::Flag(layer.use_custom_onion_colors),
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
    Some(LiveProperty {
        value: layer_setting(layer, identifier)?,
        control: control_of(identifier),
        settable: true,
        arrives: None,
    })
}

fn annotation_choices(engine: &dyn SnapshotReads) -> Vec<ChoiceOption> {
    engine
        .annotation_rows()
        .into_iter()
        .map(|row| ChoiceOption {
            identifier: row.id.to_string(),
            label: row.name,
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn annotation_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let (subject, rest) = AnnotationSubject::of_path(path)?;

    if rest == NAME_SUFFIX {
        return Some(settable_row(ShownValue::Text(subject.annotation(engine)?.name), PropertyControl::Text));
    }

    if rest == LINK_SUFFIX {
        let linked = subject.annotation(engine);
        let shown = linked.map_or(ShownValue::Missing, |facts| ShownValue::Choice(facts.id.to_string()));
        let control = PropertyControl::Choice { options: annotation_choices(engine), expanded: false };

        return Some(settable_row(shown, control));
    }

    let identifier = layer_identifier_of(rest)?;

    layer_property(subject.annotation(engine)?.active()?, identifier)
}

fn layer_setting_action(
    subject: AnnotationSubject,
    layer: &str,
    (identifier, shown): (&str, ShownValue),
    gesture: Option<u64>,
) -> Action {
    Action::Annotation(AnnotationAction::AnnotationPropertySet {
        owner: subject.owner(),
        owner_id: subject.owner_id(),
        layer: Some(layer.to_owned()),
        property: Some(identifier.to_owned()),
        value: Some(shown),
        gesture,
    })
}

fn data_block_change(subject: AnnotationSubject, rest: &str, shown: &ShownValue) -> Option<AnnotationAction> {
    let (owner, owner_id) = (subject.owner(), subject.owner_id());

    match (rest, shown) {
        (NAME_SUFFIX, ShownValue::Text(name)) => {
            Some(AnnotationAction::RenameAnnotation { owner, owner_id, name: name.clone() })
        }
        (LINK_SUFFIX, ShownValue::Choice(identifier)) => {
            Some(AnnotationAction::LinkAnnotation { owner, owner_id, annotation: identifier.parse().ok()? })
        }
        _ => None,
    }
}

pub fn annotation_request(
    engine: &dyn SnapshotReads,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    let (subject, rest) = AnnotationSubject::of_path(path)?;

    if let Some(change) = data_block_change(subject, rest, shown) {
        return Some(Action::Annotation(change));
    }

    let identifier = layer_identifier_of(rest)?;
    let facts = subject.annotation(engine)?;
    let layer = facts.active()?;

    layer_setting(layer, identifier)
        .map(|_| layer_setting_action(subject, &layer.name, (identifier, shown.clone()), gesture))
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
        icons: Vec::new(),
    }
}

pub fn annotation_layer_request(engine: &dyn SnapshotReads, subject: AnnotationSubject, row: usize) -> Option<Action> {
    let facts = subject.annotation(engine)?;
    let layer = facts.layers.get(listed_index(facts.layers.len(), row)?)?;

    Some(layer_setting_action(subject, &layer.name, (ACTIVE, ShownValue::Flag(true)), None))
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
    content.bare_paths.push((BROWSE_KEY.to_owned(), format!("{}.{LINK_SUFFIX}", subject.root())));
    content.data_block_choices.push((ANNOTATION_FAMILY.to_owned(), annotation_choices(engine)));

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
    fn every_layer_row_shows_its_setting_and_can_be_set() {
        let layer = layer_named("Note");
        let before = layer_property(&layer, "annotation_onion_before_range");
        let custom = layer_property(&layer, "annotation_onion_use_custom_color");

        assert_eq!(before.as_ref().map(|property| property.value.clone()), Some(ShownValue::Whole(4)));
        assert!(before.is_some_and(|property| property.settable && property.arrives.is_none()));
        assert!(custom.is_some_and(|property| property.settable && property.arrives.is_none()));
        assert!(layer_property(&layer, "pass_index").is_none());
    }

    #[test]
    fn the_name_and_the_list_change_the_owner_s_annotation() {
        let subject = AnnotationSubject::NodeTree(9);
        let renamed = data_block_change(subject, NAME_SUFFIX, &ShownValue::Text("Notes".to_owned()));
        let linked = data_block_change(subject, LINK_SUFFIX, &ShownValue::Choice("12".to_owned()));

        assert!(matches!(renamed, Some(AnnotationAction::RenameAnnotation { owner_id: Some(9), .. })));
        assert!(matches!(linked, Some(AnnotationAction::LinkAnnotation { annotation: 12, .. })));
        assert!(data_block_change(subject, LINK_SUFFIX, &ShownValue::Text("12".to_owned())).is_none());
    }

    #[test]
    fn a_row_path_names_its_owner_and_its_layer_setting() {
        let subjects = [
            AnnotationSubject::Scene,
            AnnotationSubject::Image(4),
            AnnotationSubject::Clip(7),
            AnnotationSubject::Track(7),
            AnnotationSubject::NodeTree(9),
        ];

        for subject in subjects {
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
