use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::outliner::outliner_property_cell::{path_segments, titled_words};
use crate::panels::modifier_widget_keys::{
    CACHE_FILE_OPEN, CACHE_FILE_RELOAD, CACHE_FILE_UNLINK, CACHE_LAYER_ADD, CACHE_LAYER_MOVE, CACHE_LAYER_REMOVE,
};
use crate::panels::node_modifier_keys::{NODE_GROUP_COPY, NODE_GROUP_UNLINK, NODE_INPUT_USE_ATTRIBUTE};
use melyth_actions::operator_names::{description_of, name_of};

const FILE_WORDS: [(&str, &str); 2] =
    [(CACHE_FILE_OPEN, "Choose a cache file"), (CACHE_LAYER_ADD, "Add a cache layer from a file")];

const MODIFIER_WORDS: [(&str, &str); 7] = [
    (CACHE_FILE_UNLINK, "Stop using this cache file"),
    (CACHE_FILE_RELOAD, "Read the cache file again"),
    (CACHE_LAYER_REMOVE, "Remove the chosen cache layer"),
    (CACHE_LAYER_MOVE, "Move the chosen cache layer in the list"),
    (NODE_GROUP_COPY, "Duplicate this node group"),
    (NODE_GROUP_UNLINK, "Stop using this node group"),
    (NODE_INPUT_USE_ATTRIBUTE, "Switch between a value and a named attribute"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlWords {
    pub label: String,
    pub description: Option<String>,
}

impl ControlWords {
    fn labelled(label: String) -> Option<Self> {
        (!label.is_empty()).then_some(Self { label, description: None })
    }

    fn of_operator(id: &str) -> Option<Self> {
        name_of(id).map(|name| Self { label: name.to_owned(), description: description_of(id).map(str::to_owned) })
    }
}

fn listed_words(words: &[(&str, &str)], key: &str) -> String {
    words.iter().find(|(listed, _)| *listed == key).map_or_else(|| titled_words(key), |(_, said)| (*said).to_owned())
}

fn words_of_operation(operation: &PressedOperation) -> Option<ControlWords> {
    match operation {
        PressedOperation::InArea { operation, .. } => words_of_operation(operation),
        PressedOperation::Operator { operator, .. } => ControlWords::of_operator(operator.idname()),
        PressedOperation::Stack(operator) => ControlWords::labelled(operator.verb.label().to_owned()),
        PressedOperation::Modifier(command) => {
            ControlWords::labelled(listed_words(&MODIFIER_WORDS, command.action.as_str()))
        }
        PressedOperation::FileOpen { kind, .. } => ControlWords::labelled(listed_words(&FILE_WORDS, kind.as_str())),
        other => ControlWords::of_operator(&other.control_id()),
    }
}

fn words_of_property(path: &str) -> Option<ControlWords> {
    let segments = path_segments(path);
    let named = segments.iter().rev().find(|segment| !segment.starts_with('['))?;

    ControlWords::labelled(titled_words(named))
}

pub fn words_of_silent_control(target: &HitTarget) -> Option<ControlWords> {
    match &target.action {
        HitAction::RunOperator { operation } => words_of_operation(operation),
        HitAction::SetProperty { field, .. } => words_of_property(field.path()),
        HitAction::ChooseOperation { .. } => ControlWords::of_operator(&target.control_id),
        HitAction::TogglePanel { .. } | HitAction::Scroll | HitAction::DragArea { .. } | HitAction::ShowTooltip => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::modifier_command::ModifierCommand;
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;
    use melyth_interface_draw::layout_tree::PropertyControl;

    fn pressing(operation: PressedOperation) -> HitTarget {
        HitTarget { action: HitAction::RunOperator { operation }, ..HitTarget::default() }
    }

    fn setting(path: &str) -> HitTarget {
        let action = HitAction::SetProperty {
            field: path.to_owned().into(),
            control: PropertyControl::Toggle,
            current: ShownValue::Flag(true),
            element: None,
        };

        HitTarget { action, ..HitTarget::default() }
    }

    fn label_of(target: &HitTarget) -> Option<String> {
        words_of_silent_control(target).map(|words| words.label)
    }

    #[test]
    fn an_icon_only_operator_says_the_name_and_description_it_is_recorded_with() {
        let words = words_of_silent_control(&pressing(PressedOperation::of_operator(OperatorId::TRANSFORM_ROTATE)));

        assert_eq!(
            words,
            Some(ControlWords { label: "Rotate".to_owned(), description: Some("Rotate selected items".to_owned()) })
        );
    }

    #[test]
    fn an_icon_only_property_says_the_last_name_in_its_path() {
        assert_eq!(
            label_of(&setting("object.modifiers[\"Bevel.001\"].show_viewport")).as_deref(),
            Some("Show Viewport")
        );
        assert_eq!(label_of(&setting("object.location[2]")).as_deref(), Some("Location"));
        assert_eq!(label_of(&setting("")), None);
    }

    #[test]
    fn an_icon_only_modifier_button_says_what_it_does() {
        let command =
            ModifierCommand { action: CACHE_FILE_RELOAD.to_owned(), index: 0, fields: Vec::new(), part_only: false };

        assert_eq!(
            label_of(&pressing(PressedOperation::Modifier(command))).as_deref(),
            Some("Read the cache file again")
        );
    }

    #[test]
    fn an_area_that_only_scrolls_stays_silent() {
        let target = HitTarget { action: HitAction::Scroll, ..HitTarget::default() };

        assert_eq!(words_of_silent_control(&target), None);
    }
}
