use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_texts::{TemplateText, template_pairs, template_text};
use melyth_foundation::names::name_words::words_after;

const PATH_SEPARATOR: char = '.';
const LABEL_SPLIT_FACTOR: f32 = 0.4;

pub fn remove_link_choice() -> &'static str {
    template_text(TemplateText::NodeViewRemoveChoice)
}

pub fn nothing_linked() -> &'static str {
    template_text(TemplateText::NodeViewNothingLinked)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeViewPath<'path> {
    Link { owner: &'path str, input: &'path str },
    Socket { owner: &'path str, input: &'path str, socket: &'path str },
}

pub fn node_view_link_path(owner: &str, input: &str) -> String {
    format!("{}.{owner}.{input}", template_text(TemplateText::NodeViewPrefix))
}

pub fn node_view_socket_path(owner: &str, input: &str, socket: &str) -> String {
    format!("{}.{owner}.{input}.{socket}", template_text(TemplateText::NodeViewPrefix))
}

pub fn node_view_path_of(path: &str) -> Option<NodeViewPath<'_>> {
    let prefix = template_text(TemplateText::NodeViewPrefix);
    let mut parts = words_after(path, &[prefix], PATH_SEPARATOR)?.splitn(3, PATH_SEPARATOR);
    let owner = parts.next().filter(|owner| !owner.is_empty())?;
    let input = parts.next().filter(|input| !input.is_empty())?;

    match parts.next() {
        Some(socket) if !socket.is_empty() => Some(NodeViewPath::Socket { owner, input, socket }),
        Some(_) => None,
        None => Some(NodeViewPath::Link { owner, input }),
    }
}

pub fn panel_input_of(panel_id: &str) -> Option<&'static str> {
    template_pairs(TemplateText::NodeViewPanelInputs)
        .find(|(suffix, _)| panel_id.ends_with(suffix))
        .map(|(_, input)| input)
}

fn link_button(owner: &str, input: &str, content: &PropertiesContent) -> PanelRow {
    match content.node_view_of(owner, input) {
        Some(view) => PanelRow::Property {
            field: PanelField::of(node_view_link_path(owner, input)),
            label: String::new(),
            control: PropertyControl::Choice { options: view.options.clone(), expanded: false },
            icon: None,
            enabled: true,
        },
        None => PanelRow::Tooltip {
            text: template_text(TemplateText::NodeViewLinkTooltip).replace("{input}", input),
            children: vec![PanelRow::Operator {
                operation: PressedOperation::Template {
                    template: PanelTemplate::NodeView,
                    choice: OperatorChoice::of_word(ChoiceWord::Link),
                },
                label: nothing_linked().to_owned(),
                icon: None,
                enabled: false,
            }],
        },
    }
}

pub fn node_view_rows(owner: &str, input: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    let mut rows = vec![PanelRow::Split {
        factor: LABEL_SPLIT_FACTOR,
        children: vec![
            PanelRow::StyledLabel {
                text: input.to_owned(),
                icon: None,
                alignment: LabelAlignment::Right,
                tone: LabelTone::Normal,
            },
            link_button(owner, input, content),
        ],
    }];
    let sockets = content.node_view_of(owner, input).map(|view| view.sockets.as_slice()).unwrap_or_default();

    if !sockets.is_empty() {
        rows.push(PanelRow::Separator);
    }

    rows.extend(sockets.iter().map(|socket| PanelRow::Property {
        field: PanelField::of(node_view_socket_path(owner, input, &socket.identifier)),
        label: socket.name.clone(),
        control: socket.control.clone(),
        icon: None,
        enabled: true,
    }));

    rows
}

pub fn whole_node_rows(owner: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    let inputs: Vec<&str> =
        content.node_views.iter().filter(|view| view.owner == owner).map(|view| view.input.as_str()).collect();

    if inputs.is_empty() {
        return vec![link_button(owner, nothing_linked(), content)];
    }

    inputs.into_iter().flat_map(|input| node_view_rows(owner, input, content)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::properties_content::{NodeViewContent, SurfaceSocketContent};

    fn background_view() -> NodeViewContent {
        NodeViewContent {
            owner: "world".to_owned(),
            input: "Surface".to_owned(),
            options: Vec::new(),
            sockets: vec![
                SurfaceSocketContent {
                    identifier: "Color".to_owned(),
                    name: "Color".to_owned(),
                    control: PropertyControl::Colour { has_alpha: false },
                },
                SurfaceSocketContent {
                    identifier: "Strength".to_owned(),
                    name: "Strength".to_owned(),
                    control: PropertyControl::Number {
                        minimum: 0.0,
                        maximum: 1.0e6,
                        step: 0.1,
                        precision: 3,
                        unit: None,
                        soft_range: None,
                    },
                },
            ],
        }
    }

    #[test]
    fn a_linked_background_shows_its_menu_colour_and_strength() {
        let content = PropertiesContent { node_views: vec![background_view()], ..PropertiesContent::default() };
        let rows = node_view_rows("world", "Surface", &content);
        let text = format!("{rows:?}");

        assert_eq!(rows.len(), 4);
        assert!(text.contains("node_view.world.Surface"));
        assert!(text.contains("node_view.world.Surface.Strength"));
        assert!(!text.contains("arrives in"));
    }

    #[test]
    fn without_a_tree_the_link_button_waits_for_its_issue() {
        let rows = node_view_rows("material", "Volume", &PropertiesContent::default());

        assert_eq!(rows.len(), 1);
        assert!(format!("{rows:?}").contains("arrives in #140"));
    }

    #[test]
    fn a_whole_node_view_lists_every_input_of_its_owner_and_never_a_placeholder() {
        let content = PropertiesContent { node_views: vec![background_view()], ..PropertiesContent::default() };
        let rows = whole_node_rows("world", &content);
        let empty = whole_node_rows("texture", &PropertiesContent::default());

        assert_eq!(rows, node_view_rows("world", "Surface", &content));
        assert_eq!(empty.len(), 1);
        assert!(format!("{empty:?}").contains("arrives in #140"));
    }

    #[test]
    fn node_view_paths_round_trip() {
        assert_eq!(
            node_view_path_of(&node_view_socket_path("material", "Surface", "Base Color")),
            Some(NodeViewPath::Socket { owner: "material", input: "Surface", socket: "Base Color" })
        );
        assert_eq!(
            node_view_path_of(&node_view_link_path("world", "Volume")),
            Some(NodeViewPath::Link { owner: "world", input: "Volume" })
        );
        assert_eq!(node_view_path_of("world.color"), None);
        assert_eq!(panel_input_of("EEVEE_MATERIAL_PT_displacement"), Some("Displacement"));
    }
}
