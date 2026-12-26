use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_texts::{TemplateText, template_pairs, template_text};
use melyth_foundation::names::name_words::words_after;
use melyth_foundation::names::name_words::words_before;

const SHAPES_TABLE: &str = include_str!("../../data/interface/panels/data_block_shapes.tsv");
const STATIC_TEMPLATES_TABLE: &str = include_str!("../../data/interface/panels/data_block_static_templates.tsv");
const PATH_SEPARATOR: char = '.';
const SHOWN_FAKE_USER: &str = "1";

#[derive(Clone, Copy, PartialEq, Eq)]
enum TemplateAction {
    Wired,
    Arriving,
    Absent,
}

impl TemplateAction {
    fn of_table(text: &str) -> TemplateAction {
        if text == template_text(TemplateText::DataBlockWired) {
            return TemplateAction::Wired;
        }

        if text == template_text(TemplateText::DataBlockAbsent) {
            return TemplateAction::Absent;
        }

        TemplateAction::Arriving
    }
}

struct TemplateShape {
    type_icon: String,
    type_title: &'static str,
    browse: TemplateAction,
    shows_fake_user: bool,
    new: TemplateAction,
    unlink: TemplateAction,
    open: Option<OperatorId>,
}

struct StaticTemplate {
    template: PanelTemplate,
    family: &'static str,
    name_path: &'static str,
}

fn static_template_of(line: &'static str) -> Option<(&'static str, StaticTemplate)> {
    let mut fields = line.split('\t');
    let panel_id = fields.next()?;
    let template = PanelTemplate::named(fields.next()?)?;
    let family = fields.next()?;
    let name_path = fields.next()?;

    Some((panel_id, StaticTemplate { template, family, name_path }))
}

static STATIC_TEMPLATES: LazyLock<HashMap<&'static str, StaticTemplate>> =
    LazyLock::new(|| STATIC_TEMPLATES_TABLE.lines().filter_map(static_template_of).collect());

pub fn with_static_templates(panels: Vec<PanelDefinition>, content: &PropertiesContent) -> Vec<PanelDefinition> {
    panels
        .into_iter()
        .map(|panel| match STATIC_TEMPLATES.get(panel.id.as_str()) {
            Some(template) => PanelDefinition { body: templated_nodes(&panel.body, template, content), ..panel },
            None => panel,
        })
        .collect()
}

fn templated_nodes(nodes: &[PanelRow], template: &StaticTemplate, content: &PropertiesContent) -> Vec<PanelRow> {
    nodes
        .iter()
        .map(|node| match node {
            PanelRow::Operator { operation, .. } if operation == &PressedOperation::of_template(template.template) => {
                data_block_template(template.family, content, Some(template.name_path))
            }
            PanelRow::Row { children, aligned } => {
                PanelRow::Row { children: templated_nodes(children, template, content), aligned: *aligned }
            }
            PanelRow::Column { children, aligned, heading } => PanelRow::Column {
                children: templated_nodes(children, template, content),
                aligned: *aligned,
                heading: heading.clone(),
            },
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition: condition.clone(), children: templated_nodes(children, template, content) }
            }
            other => other.clone(),
        })
        .collect()
}

pub fn browse_path(family: &str) -> String {
    format!("{}{PATH_SEPARATOR}{family}", template_text(TemplateText::BrowsePrefix))
}

pub fn browsed_family_of(path: &str) -> Option<&str> {
    words_after(path, &[template_text(TemplateText::BrowsePrefix)], PATH_SEPARATOR)
}

fn template_family_of(operation: &PressedOperation, verb: ChoiceWord) -> Option<&str> {
    let PressedOperation::Template { template: PanelTemplate::Id, choice } = operation else { return None };
    if choice.first_word() != Some(verb) {
        return None;
    }

    choice.part_name(1).map(family_word_of).filter(|family| !family.is_empty())
}

pub fn template_key_of(operation: &PressedOperation, verb: ChoiceWord) -> Option<String> {
    let PressedOperation::Template { template: PanelTemplate::Id, choice } = operation else { return None };

    words_after(&choice.text(), &[verb.name()], PATH_SEPARATOR).map(str::to_owned)
}

fn template_choice(verb: ChoiceWord, family: &str) -> OperatorChoice {
    OperatorChoice::parse_choice(&format!("{}.{family}", verb.name()))
}

pub fn new_family_of(operation: &PressedOperation) -> Option<&str> {
    template_family_of(operation, ChoiceWord::New)
}

pub fn unlinked_family_of(operation: &PressedOperation) -> Option<&str> {
    template_family_of(operation, ChoiceWord::Unlink)
}

pub fn pointer_key(family: &str, path: &str) -> String {
    format!("{family}{PATH_SEPARATOR}{path}")
}

pub fn pointer_of_key(key: &str) -> Option<(&str, &str)> {
    key.split_once(PATH_SEPARATOR)
}

pub fn data_block_template(family: &str, content: &PropertiesContent, name_path: Option<&str>) -> PanelRow {
    let shape = template_shape(family, content.table_of(family_word_of(family)));
    let mut children = vec![browse_node(family, &shape, content)];

    let Some(name_path) = name_path else {
        if shape.new != TemplateAction::Absent {
            let new_label = template_text(TemplateText::DataBlockNewLabel);

            children.push(template_button(family, ChoiceWord::New, new_label, TemplateText::DataBlockNewIcon, &shape));
        }
        children.extend(open_button(family, template_text(TemplateText::DataBlockOpenLabel), &shape));

        return PanelRow::Row { children, aligned: true };
    };

    let name_word = template_text(TemplateText::DataBlockNameWord);
    let owner = words_before(name_path, &[name_word], PATH_SEPARATOR).unwrap_or(name_path);
    let fake_user_field = template_text(TemplateText::DataBlockFakeUserField);

    children.push(PanelRow::Property {
        field: PanelField::of(name_path.to_owned()),
        label: String::new(),
        control: PropertyControl::Text,
        icon: None,
        enabled: true,
    });
    if shape.shows_fake_user {
        children.push(PanelRow::Tooltip {
            text: template_text(TemplateText::DataBlockFakeUserTooltip).to_owned(),
            children: vec![PanelRow::Property {
                field: PanelField::of(format!("{owner}{PATH_SEPARATOR}{fake_user_field}")),
                label: String::new(),
                control: PropertyControl::Toggle,
                icon: Some(template_text(TemplateText::DataBlockFakeUserIcon).to_owned()),
                enabled: true,
            }],
        });
    }
    if shape.new != TemplateAction::Absent {
        children.push(template_button(family, ChoiceWord::New, "", TemplateText::DataBlockDuplicateIcon, &shape));
    }
    children.extend(open_button(family, "", &shape));
    if shape.unlink != TemplateAction::Absent {
        children.push(template_button(family, ChoiceWord::Unlink, "", TemplateText::DataBlockUnlinkIcon, &shape));
    }

    PanelRow::Row { children, aligned: true }
}

fn browse_node(family: &str, shape: &TemplateShape, content: &PropertiesContent) -> PanelRow {
    let tooltip = template_text(TemplateText::DataBlockBrowseTooltip).replace("{title}", shape.type_title);
    let options =
        content.data_block_choices_of(family).or_else(|| content.data_block_choices_of(family_word_of(family)));
    let browsed_path = content
        .bare_path_of(template_text(TemplateText::BrowsePrefix), family)
        .map_or_else(|| browse_path(family), str::to_owned);
    let wired = shape.browse == TemplateAction::Wired && options.is_some();

    PanelRow::Tooltip {
        text: if wired { tooltip } else { arriving(&tooltip) },
        children: vec![PanelRow::Property {
            field: PanelField::of(browsed_path),
            label: String::new(),
            control: PropertyControl::Choice { options: options.unwrap_or_default().to_vec(), expanded: false },
            icon: Some(shape.type_icon.clone()),
            enabled: wired,
        }],
    }
}

fn arriving(tooltip: &str) -> String {
    template_text(TemplateText::DataBlockArriving).replace("{tooltip}", tooltip)
}

fn template_button(family: &str, verb: ChoiceWord, label: &str, icon: TemplateText, shape: &TemplateShape) -> PanelRow {
    let (wired, title) = match verb {
        ChoiceWord::New => (shape.new == TemplateAction::Wired, TemplateText::DataBlockNewTooltip),
        _ => (shape.unlink == TemplateAction::Wired, TemplateText::DataBlockUnlinkTooltip),
    };
    let title = template_text(title).replace("{title}", shape.type_title);

    PanelRow::Tooltip {
        text: if wired { title } else { arriving(&title) },
        children: vec![PanelRow::Operator {
            operation: PressedOperation::Template {
                template: PanelTemplate::Id,
                choice: template_choice(verb, family),
            },
            label: label.to_owned(),
            icon: Some(template_text(icon).to_owned()),
            enabled: wired,
        }],
    }
}

fn open_button(family: &str, label: &str, shape: &TemplateShape) -> Option<PanelRow> {
    let operator = shape.open?;
    let (_, pointer) = pointer_of_key(family)?;

    Some(PanelRow::Tooltip {
        text: template_text(TemplateText::DataBlockOpenTooltip).replace("{title}", shape.type_title),
        children: vec![PanelRow::Operator {
            operation: PressedOperation::Operator {
                operator,
                choice: OperatorChoice::of_parts(vec![ChoicePart::Text(pointer.to_owned())]),
            },
            label: label.to_owned(),
            icon: Some(template_text(TemplateText::DataBlockOpenIcon).to_owned()),
            enabled: true,
        }],
    })
}

fn family_word_of(family: &str) -> &str {
    family.split(PATH_SEPARATOR).next().unwrap_or(family)
}

fn shape_line_of(family: &str) -> Option<&'static str> {
    let any = template_text(TemplateText::DataBlockAnyFamily);
    let line_of = |wanted: &str| SHAPES_TABLE.lines().find(|line| line.split('\t').next() == Some(wanted));

    line_of(family).or_else(|| line_of(family_word_of(family))).or_else(|| line_of(any))
}

fn type_icon_of(icon: &str, family: &str, data_table: &str) -> String {
    let family = family_word_of(family);

    if family != template_text(TemplateText::DataBlockDataFamily) {
        return icon.to_owned();
    }

    let kind = words_after(data_table, &[family], PATH_SEPARATOR).unwrap_or(data_table);

    match template_pairs(TemplateText::DataBlockKindIcons).find(|(listed, _)| *listed == kind) {
        Some((_, kind_icon)) => kind_icon.to_owned(),
        None => icon.replace(template_text(TemplateText::DataBlockKindPlaceholder), &kind.to_uppercase()),
    }
}

fn template_shape(family: &str, data_table: &str) -> TemplateShape {
    let fields: Vec<&'static str> = shape_line_of(family).map(|line| line.split('\t').collect()).unwrap_or_default();
    let field = |index: usize| fields.get(index).copied().unwrap_or_default();

    TemplateShape {
        type_icon: type_icon_of(field(1), family, data_table),
        type_title: field(2),
        browse: TemplateAction::of_table(field(3)),
        shows_fake_user: field(4) == SHOWN_FAKE_USER,
        new: TemplateAction::of_table(field(5)),
        unlink: TemplateAction::of_table(field(6)),
        open: OperatorId::from_idname(field(7)),
    }
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::layout_tree::ChoiceOption;

    use super::*;

    fn operations_in(rows: &[PanelRow]) -> Vec<(PressedOperation, bool)> {
        let mut found = Vec::new();

        for row in rows {
            if let PanelRow::Operator { operation, enabled, .. } = row {
                found.push((operation.clone(), *enabled));
            }

            found.extend(operations_in(row.child_rows()));
        }

        found
    }

    fn text_of(node: &PanelRow) -> String {
        format!("{node:?}")
    }

    fn content_with(family: &str, table: &str) -> PropertiesContent {
        let option = ChoiceOption {
            identifier: "4".to_owned(),
            label: "Other".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        };

        PropertiesContent {
            tables: vec![(family.to_owned(), table.to_owned())].into(),
            data_block_choices: vec![(family.to_owned(), vec![option])],
            ..PropertiesContent::default()
        }
    }

    #[test]
    fn an_object_row_browses_and_names() {
        let row = data_block_template("object", &content_with("object", ""), Some("objects[\"Cube\"].name"));
        let PanelRow::Row { children, aligned: true } = &row else { panic!("an aligned row") };

        assert_eq!(children.len(), 2);
        assert!(text_of(&row).contains("template_id.object"));
        assert!(text_of(&row).contains("label: \"Other\""));
        assert!(!text_of(&row).contains("arrives in"));
        assert!(!text_of(&row).contains("use_fake_user"));
    }

    #[test]
    fn mesh_data_adds_the_shield_and_browses() {
        let row = data_block_template("data", &content_with("data", "data.mesh"), Some("objects[\"Cube\"].data.name"));

        assert!(text_of(&row).contains("MESH_DATA"));
        assert!(text_of(&row).contains("objects[\\\"Cube\\\"].data.use_fake_user"));
        assert!(!text_of(&row).contains("arrives in"));
        assert!(!text_of(&row).contains("\"new."));
    }

    #[test]
    fn a_world_row_has_working_new_and_unlink() {
        let row = data_block_template("world", &content_with("world", ""), Some("world.name"));

        let operations = operations_in(std::slice::from_ref(&row));

        assert!(
            operations.iter().any(|(operation, enabled)| unlinked_family_of(operation) == Some("world") && *enabled)
        );
        assert!(operations.iter().any(|(operation, enabled)| new_family_of(operation) == Some("world") && *enabled));
        assert!(!text_of(&row).contains("arrives in"));
    }

    #[test]
    fn an_empty_material_slot_offers_new() {
        let row = data_block_template("material", &content_with("material", ""), None);

        assert!(text_of(&row).contains("label: \"New\""));
        assert!(!text_of(&row).contains("\"unlink."));
    }

    #[test]
    fn the_new_button_names_itself_only_while_nothing_is_assigned() {
        let empty = text_of(&data_block_template("world", &content_with("world", ""), None));
        let assigned = text_of(&data_block_template("world", &content_with("world", ""), Some("world.name")));

        assert!(empty.contains("ADD") && empty.contains("label: \"New\""));
        assert!(!empty.contains("DUPLICATE"));
        assert!(assigned.contains("DUPLICATE"));
        assert!(!assigned.contains("label: \"New\""));
    }

    #[test]
    fn static_tabs_replace_their_placeholders_with_templates() {
        let placeholder = PanelRow::Operator {
            operation: PressedOperation::of_template(PanelTemplate::Id),
            label: "Data-Block".to_owned(),
            icon: None,
            enabled: true,
        };
        let panel = PanelDefinition {
            id: "SCENE_PT_context_scene".to_owned(),
            tab: "scene".to_owned(),
            title: String::new(),
            parent: None,
            closed_at_first: false,
            hides_header: true,
            shown_when: None,
            header: Vec::new(),
            body: vec![placeholder],
        };
        let built = with_static_templates(vec![panel], &content_with("scene", ""));
        let text = format!("{built:?}");
        let body = built.first().map(|panel| panel.body.as_slice()).unwrap_or_default();
        let names_the_scene =
            body.iter().flat_map(|row| row.child_rows()).any(|row| row.property_path() == Some("scene.name"));

        assert!(!text.contains("Data-Block"), "{text}");
        assert!(names_the_scene, "{text}");
        assert!(operations_in(body).iter().any(|(operation, _)| new_family_of(operation) == Some("scene")), "{text}");
    }

    #[test]
    fn an_image_pointer_opens_a_file_into_its_own_path() {
        let key = pointer_key("image", "objects[\"Empty\"].data");
        let row = data_block_template(&key, &content_with(&key, ""), None);
        let operations = operations_in(std::slice::from_ref(&row));
        let opened = operations.iter().find_map(|(operation, _)| match operation {
            PressedOperation::Operator { operator: OperatorId::IMAGE_OPEN, choice } => Some(choice.text()),
            _ => None,
        });

        assert_eq!(opened.as_deref(), Some("objects[\"Empty\"].data"));
        assert!(text_of(&row).contains("label: \"Open\""));
    }

    #[test]
    fn template_ids_round_trip() {
        assert_eq!(browsed_family_of(&browse_path("world")), Some("world"));

        let template = |qualifier: &str| PressedOperation::Template {
            template: PanelTemplate::Id,
            choice: OperatorChoice::parse_choice(qualifier),
        };

        assert_eq!(new_family_of(&template("new.material")), Some("material"));
        assert_eq!(unlinked_family_of(&template("unlink.world")), Some("world"));
    }
}
