use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::modifier_command::ModifierCommand;
use crate::panels::node_modifier_keys::{
    NODE_ATTRIBUTE_PREFIX, NODE_GROUP_COPY, NODE_GROUP_MOVE_TO_NODES, NODE_GROUP_NEW, NODE_GROUP_PREFIX,
    NODE_GROUP_UNLINK, NODE_INPUT_PREFIX, NODE_INPUT_USE_ATTRIBUTE, NODE_OUTPUT_PREFIX,
};
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{NodeInputContent, NodeModifierContent};
use crate::panels::template_texts::{TemplateText, template_pairs, template_text};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeModifierPath {
    pub prefix: &'static str,
    pub index: usize,
    pub identifier: String,
}

impl NodeModifierPath {
    pub fn path(&self) -> String {
        if self.identifier.is_empty() {
            return format!("{}{}", self.prefix, self.index);
        }

        format!("{}{}.{}", self.prefix, self.index, self.identifier)
    }

    pub fn parse(path: &str) -> Option<Self> {
        let prefixes = [NODE_INPUT_PREFIX, NODE_ATTRIBUTE_PREFIX, NODE_OUTPUT_PREFIX, NODE_GROUP_PREFIX];
        let prefix = prefixes.into_iter().find(|prefix| path.starts_with(prefix))?;
        let rest = path.strip_prefix(prefix)?;
        let (index, identifier) = rest.split_once('.').unwrap_or((rest, ""));

        Some(Self { prefix, index: index.parse().ok()?, identifier: identifier.to_owned() })
    }
}

struct NodePanelBuilder<'panel> {
    root: &'panel str,
    index: usize,
    listed: &'panel NodeModifierContent,
}

impl NodePanelBuilder<'_> {
    fn path(&self, prefix: &'static str, identifier: &str) -> String {
        NodeModifierPath { prefix, index: self.index, identifier: identifier.to_owned() }.path()
    }

    fn command(
        &self,
        action: &str,
        label: Option<TemplateText>,
        icon: TemplateText,
        fields: &[(&str, &str)],
    ) -> PanelRow {
        let command = ModifierCommand {
            action: action.to_owned(),
            index: self.index,
            fields: fields.iter().map(|(key, shown)| ((*key).to_owned(), (*shown).to_owned())).collect(),
            part_only: false,
        };

        PanelRow::Operator {
            operation: PressedOperation::Modifier(command),
            label: label.map(template_text).unwrap_or_default().to_owned(),
            icon: Some(template_text(icon).to_owned()),
            enabled: true,
        }
    }

    fn disclosure(&self, title: &str, toggle: TemplateText, children: Vec<PanelRow>) -> Vec<PanelRow> {
        let path = format!("{}.{}", self.root, template_text(toggle));

        vec![
            PanelRow::Property {
                field: PanelField::of(path.clone()),
                label: title.to_owned(),
                control: PropertyControl::Toggle,
                icon: Some(template_text(TemplateText::DisclosureIcon).to_owned()),
                enabled: true,
            },
            PanelRow::Shown { condition: path.into(), children },
        ]
    }

    fn group_selector(&self) -> PanelRow {
        let options = self
            .listed
            .group_choices
            .iter()
            .map(|name| ChoiceOption {
                identifier: name.clone(),
                label: name.clone(),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect();
        let chooser = PanelRow::Property {
            field: PanelField::of(self.path(NODE_GROUP_PREFIX, "")),
            label: template_text(TemplateText::NodeGroupLabel).to_owned(),
            control: PropertyControl::Choice { options, expanded: false },
            icon: Some(template_text(TemplateText::NodeTreeIcon).to_owned()),
            enabled: !self.listed.group_choices.is_empty(),
        };
        let buttons = match self.listed.node_group {
            Some(_) => vec![
                self.command(NODE_GROUP_COPY, None, TemplateText::DataBlockDuplicateIcon, &[]),
                self.command(NODE_GROUP_UNLINK, None, TemplateText::DataBlockUnlinkIcon, &[]),
                self.command(
                    NODE_GROUP_MOVE_TO_NODES,
                    Some(TemplateText::MoveToNodesLabel),
                    TemplateText::NodeTreeIcon,
                    &[],
                ),
            ],
            None => {
                let new_label = Some(TemplateText::DataBlockNewLabel);

                vec![self.command(NODE_GROUP_NEW, new_label, TemplateText::DataBlockNewIcon, &[])]
            }
        };
        let mut children = vec![chooser];

        children.extend(buttons);

        PanelRow::Shown {
            condition: format!("{}.{}", self.root, template_text(TemplateText::GroupSelectorField)).into(),
            children: vec![PanelRow::Row { children, aligned: true }],
        }
    }

    fn input_node(&self, input: &NodeInputContent) -> PanelRow {
        let row = self.input_row(input);
        if input.depth == 0 {
            return row;
        }

        PanelRow::Indented { levels: u8::try_from(input.depth).unwrap_or(u8::MAX), children: vec![row] }
    }

    fn attribute_search(&self, input: &NodeInputContent) -> Option<PanelRow> {
        if self.listed.attribute_names.is_empty() {
            return None;
        }

        let options = self
            .listed
            .attribute_names
            .iter()
            .map(|name| ChoiceOption {
                identifier: name.clone(),
                label: name.clone(),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect();

        Some(PanelRow::Tooltip {
            text: template_text(TemplateText::AttributeSearchTooltip).to_owned(),
            children: vec![PanelRow::Property {
                field: PanelField::of(self.path(NODE_ATTRIBUTE_PREFIX, &input.identifier)),
                label: String::new(),
                control: PropertyControl::Choice { options, expanded: false },
                icon: Some(template_text(TemplateText::AttributeSearchIcon).to_owned()),
                enabled: true,
            }],
        })
    }

    fn input_row(&self, input: &NodeInputContent) -> PanelRow {
        if input.is_panel {
            return PanelRow::Label { text: input.name.clone(), icon: None };
        }

        let field = if input.uses_attribute {
            PanelRow::Property {
                field: PanelField::of(self.path(NODE_ATTRIBUTE_PREFIX, &input.identifier)),
                label: input.name.clone(),
                control: PropertyControl::Text,
                icon: None,
                enabled: true,
            }
        } else {
            PanelRow::Property {
                field: PanelField::of(self.path(NODE_INPUT_PREFIX, &input.identifier)),
                label: input.name.clone(),
                control: input.control.clone(),
                icon: None,
                enabled: input.settable,
            }
        };
        let mut row = field;

        if input.uses_attribute
            && let Some(search) = self.attribute_search(input)
        {
            row = PanelRow::Row { children: vec![row, search], aligned: true };
        }
        if input.takes_attribute {
            let toggled = template_text(match input.uses_attribute {
                true => TemplateText::FalseWord,
                false => TemplateText::TrueWord,
            });
            let identifier_field = template_text(TemplateText::CommandIdentifierField);
            let use_attribute_field = template_text(TemplateText::CommandUseAttributeField);
            let toggle = self.command(
                NODE_INPUT_USE_ATTRIBUTE,
                None,
                TemplateText::AttributeToggleIcon,
                &[(identifier_field, &input.identifier), (use_attribute_field, toggled)],
            );

            row = match row {
                PanelRow::Row { mut children, aligned } => {
                    children.push(toggle);
                    PanelRow::Row { children, aligned }
                }
                single => PanelRow::Row { children: vec![single, toggle], aligned: true },
            };
        }
        if !input.description.is_empty() {
            row = PanelRow::Tooltip { text: input.description.clone(), children: vec![row] };
        }
        if input.is_unused {
            row = PanelRow::Inactive { children: vec![row] };
        }

        row
    }

    fn named_attribute_nodes(&self) -> Vec<PanelRow> {
        if self.listed.named_attributes.is_empty() {
            let text = template_text(TemplateText::NoNamedAttributes).to_owned();

            return vec![PanelRow::Label { text, icon: Some(template_text(TemplateText::InfoIcon).to_owned()) }];
        }

        self.listed
            .named_attributes
            .iter()
            .map(|(name, usage)| PanelRow::Split {
                factor: 0.5,
                children: vec![
                    PanelRow::Label { text: usage.clone(), icon: None },
                    PanelRow::Label { text: name.clone(), icon: None },
                ],
            })
            .collect()
    }

    fn nodes(&self) -> Vec<PanelRow> {
        let mut nodes = vec![self.group_selector()];

        nodes.extend(self.listed.inputs.iter().map(|input| self.input_node(input)));

        if !self.listed.warnings.is_empty() {
            let warnings = self
                .listed
                .warnings
                .iter()
                .map(|warning| PanelRow::Tooltip {
                    text: warning.message.clone(),
                    children: vec![PanelRow::Label { text: warning.message.clone(), icon: Some(warning.icon.clone()) }],
                })
                .collect();
            nodes.extend(self.disclosure(&self.listed.warnings_title, TemplateText::WarningsToggle, warnings));
        }
        if !self.listed.outputs.is_empty() {
            let outputs = self
                .listed
                .outputs
                .iter()
                .map(|(identifier, name, _)| PanelRow::Tooltip {
                    text: template_text(TemplateText::OutputAttributeTooltip).to_owned(),
                    children: vec![PanelRow::Property {
                        field: PanelField::of(self.path(NODE_OUTPUT_PREFIX, identifier)),
                        label: name.clone(),
                        control: PropertyControl::Text,
                        icon: None,
                        enabled: true,
                    }],
                })
                .collect();
            let title = template_text(TemplateText::OutputAttributesTitle);

            nodes.extend(self.disclosure(title, TemplateText::OutputAttributesToggle, outputs));
        }

        let bake = template_pairs(TemplateText::BakeFields).map(|(identifier, label)| self.property(identifier, label));
        let bake_title = template_text(TemplateText::BakeTitle);
        let mut manage = self.disclosure(bake_title, TemplateText::BakeToggle, bake.collect());
        let named = self.named_attribute_nodes();

        let named_title = template_text(TemplateText::NamedAttributesTitle);

        manage.extend(self.disclosure(named_title, TemplateText::NamedAttributesToggle, named));
        nodes.push(PanelRow::Shown {
            condition: format!("{}.{}", self.root, template_text(TemplateText::ManageField)).into(),
            children: self.disclosure(template_text(TemplateText::ManageTitle), TemplateText::ManageToggle, manage),
        });

        nodes
    }

    fn property(&self, identifier: &str, label: &str) -> PanelRow {
        let owner = template_text(TemplateText::NodesModifierOwner);
        let definition = crate::panels::property_definitions::property_definition(&format!("{owner}.{identifier}"));

        PanelRow::Property {
            field: PanelField::of(format!("{}.{identifier}", self.root)),
            label: label.to_owned(),
            control: definition.map_or(PropertyControl::Text, |found| found.control.clone()),
            icon: None,
            enabled: true,
        }
    }
}

pub fn node_modifier_nodes(root: &str, index: usize, listed: &NodeModifierContent) -> Vec<PanelRow> {
    NodePanelBuilder { root, index, listed }.nodes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;

    fn operations_in(rows: &[PanelRow]) -> Vec<PressedOperation> {
        let mut found = Vec::new();

        for row in rows {
            if let PanelRow::Operator { operation, .. } = row {
                found.push(operation.clone());
            }

            found.extend(operations_in(row.child_rows()));
        }

        found
    }

    fn input(identifier: &str, takes_attribute: bool, is_unused: bool) -> NodeInputContent {
        NodeInputContent {
            identifier: identifier.to_owned(),
            name: identifier.to_owned(),
            description: String::new(),
            depth: 0,
            is_panel: false,
            control: PropertyControl::Toggle,
            shown: ShownValue::Flag(true),
            settable: true,
            takes_attribute,
            uses_attribute: false,
            attribute_name: String::new(),
            is_unused,
        }
    }

    #[test]
    fn node_modifier_paths_round_trip() {
        let path = NodeModifierPath { prefix: NODE_INPUT_PREFIX, index: 2, identifier: "Socket_3".to_owned() };
        let group = NodeModifierPath { prefix: NODE_GROUP_PREFIX, index: 0, identifier: String::new() };

        assert_eq!(NodeModifierPath::parse(&path.path()), Some(path));
        assert_eq!(NodeModifierPath::parse(&group.path()), Some(group));
        assert_eq!(NodeModifierPath::parse("objects[\"Cube\"].name"), None);
    }

    #[test]
    fn inputs_show_their_attribute_toggle_and_unused_ones_are_inactive() {
        let listed = NodeModifierContent {
            node_group: Some("Geometry Nodes".to_owned()),
            group_choices: vec!["Geometry Nodes".to_owned()],
            inputs: vec![input("Socket_2", true, false), input("Socket_3", false, true)],
            outputs: vec![("Socket_4".to_owned(), "Mask".to_owned(), String::new())],
            attribute_names: vec!["height".to_owned()],
            ..NodeModifierContent::default()
        };
        let nodes = node_modifier_nodes("objects[\"Cube\"].modifiers[\"GeometryNodes\"]", 1, &listed);
        let debug = format!("{nodes:?}");

        assert!(debug.contains("properties_node_input.1.Socket_2"));

        let toggles_socket_two = operations_in(&nodes).iter().any(|operation| {
            matches!(operation, PressedOperation::Modifier(command)
                if command.action == NODE_INPUT_USE_ATTRIBUTE
                    && command.index == 1
                    && command.fields.iter().any(|(key, shown)| key == "identifier" && shown == "Socket_2")
                    && command.fields.iter().any(|(key, shown)| key == "use_attribute" && shown == "true"))
        });

        assert!(toggles_socket_two, "{debug}");
        assert!(nodes.iter().any(|node| matches!(node, PanelRow::Inactive { .. })));
        assert!(debug.contains("properties_node_output.1.Socket_4"));
        assert!(debug.contains("open_manage_panel"));
    }

    #[test]
    fn nested_inputs_indent_and_attribute_inputs_offer_the_geometry_s_attributes() {
        let nested = NodeInputContent { depth: 2, uses_attribute: true, ..input("Socket_5", true, false) };
        let listed = NodeModifierContent {
            inputs: vec![nested],
            attribute_names: vec!["height".to_owned(), "UVMap".to_owned()],
            ..NodeModifierContent::default()
        };
        let nodes = node_modifier_nodes("objects[\"Cube\"].modifiers[\"GeometryNodes\"]", 0, &listed);
        let indented = nodes.iter().find_map(|node| match node {
            PanelRow::Indented { levels, children } => Some((*levels, format!("{children:?}"))),
            _ => None,
        });
        let Some((levels, inner)) = indented else { panic!("no indented row: {nodes:?}") };

        assert_eq!(levels, 2);
        assert!(inner.contains("VIEWZOOM") && inner.contains("UVMap"));
        assert!(inner.contains("properties_node_attribute.0.Socket_5"));
    }
}
