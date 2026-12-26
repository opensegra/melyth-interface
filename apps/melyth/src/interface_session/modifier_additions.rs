use super::*;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::operations::node_group_modifier::NodeGroupModifier;
use melyth_interface::screen::area_family::AreaFamily;

fn group_action(group: NodeGroupModifier, use_selected_objects: bool) -> Action {
    match group {
        NodeGroupModifier::BundledAsset { key } => Action::Modifier(ModifierAction::AddAssetModifier {
            asset: key,
            asset_library_type: None,
            asset_library_identifier: None,
            use_selected_objects,
        }),
        NodeGroupModifier::ObjectGroup { tree, .. } => {
            Action::Modifier(ModifierAction::AddNodeGroupModifier { tree, use_selected_objects })
        }
        NodeGroupModifier::StripGroup { tree, .. } => {
            Action::Sequencer(SequencerAction::StripModifierAddNodeGroup { node_group: Some(tree), asset: None })
        }
    }
}

fn chosen_over_selection(choice: &OperatorChoice) -> Option<OperatorChoice> {
    if choice.is_empty() || choice.names(ChoiceWord::UseSelectedObjects) {
        return None;
    }

    let mut parts = choice.parts().to_vec();

    parts.push(ChoicePart::Word(ChoiceWord::UseSelectedObjects));

    Some(OperatorChoice::of_parts(parts))
}

impl InterfaceSession {
    pub(super) fn ran_modifier_addition(&mut self, operation: &PressedOperation) -> Option<bool> {
        let over_selection = self.entry.screen.focused_tool_family() == AreaFamily::Viewport;
        let group = match operation {
            PressedOperation::NodeGroupModifier(group) => group.clone(),
            PressedOperation::Operator { operator: OperatorId::OBJECT_MODIFIER_ADD_NODE_GROUP, choice } => {
                NodeGroupModifier::of_recorded_choice(&choice.text())?
            }
            PressedOperation::Operator { operator: OperatorId::OBJECT_MODIFIER_ADD, choice } if over_selection => {
                let choice = chosen_over_selection(choice)?;

                return Some(self.run_operator(&PressedOperation::of_choice(OperatorId::OBJECT_MODIFIER_ADD, choice)));
            }
            _ => return None,
        };

        Some(self.applied_reported_action(group_action(group, over_selection)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_modifier_added_over_the_selection_is_asked_for_once() {
        let bevel = OperatorChoice::parse_choice("bevel");
        let over_selection = chosen_over_selection(&bevel).unwrap_or_else(|| panic!("a kind was chosen"));

        assert_eq!(over_selection.first_name(), Some("bevel"));
        assert!(over_selection.names(ChoiceWord::UseSelectedObjects));
        assert_eq!(chosen_over_selection(&over_selection), None);
        assert_eq!(chosen_over_selection(&OperatorChoice::NONE), None);
    }

    #[test]
    fn a_strip_group_is_added_to_the_strip_and_an_object_group_to_the_objects() {
        let strip = NodeGroupModifier::StripGroup { tree: 4, name: "Glow".to_owned() };
        let object = NodeGroupModifier::ObjectGroup { tree: 5, name: "Scatter".to_owned() };

        assert_eq!(
            group_action(strip, true),
            Action::Sequencer(SequencerAction::StripModifierAddNodeGroup { node_group: Some(4), asset: None })
        );
        assert_eq!(
            group_action(object, true),
            Action::Modifier(ModifierAction::AddNodeGroupModifier { tree: 5, use_selected_objects: true })
        );
    }
}
