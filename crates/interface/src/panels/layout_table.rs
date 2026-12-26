use std::collections::HashMap;

use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::cache_operator_site::CacheOperatorSite;
use crate::panels::id_pointer_types::id_pointer_control;
use crate::panels::list_site::ListSite;
use crate::panels::modifier_command::command_of;
use crate::panels::modifier_widget_keys::{FALLOFF_CURVE_KEY, PROFILE_KEY};
use crate::panels::modifier_widget_nodes::ModifierWidgetSite;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{PropertiesContent, StackKind};
use crate::panels::property_definitions::property_definition;

const PART_NAME_FIELDS: [&str; 11] = [
    "bone_from",
    "bone_to",
    "mask_tex_map_bone",
    "mask_tex_uv_layer",
    "object_path",
    "particle_uv",
    "subtarget",
    "target_layer",
    "texture_coords_bone",
    "tree_node_filter",
    "uv_layer",
];

const DEFAULT_LABEL: &str = "-";
const ARRIVAL_FLAG: &str = "arrives=";
const POINTER_FLAG: &str = "pointer=";
const ICON_FLAG: &str = "icon=";
const ROOT_MARK: char = '$';
const INDEX_MARK: char = '#';
const INVERT_ICON: &str = "ARROW_LEFTRIGHT";
const SUBPANEL_KEYWORD: &str = "subpanel";
const END_SUBPANEL_KEYWORD: &str = "endsubpanel";
const NODE_KEYWORD: &str = "node";
const HEADER_SECTION: &str = "header";
const NO_PARENT: &str = "-1";
const CACHE_OPERATOR_FAMILY: &str = "ptcache";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutLine {
    pub depth: usize,
    pub condition: Option<&'static str>,
    pub kind: &'static str,
    pub arguments: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubpanelLines {
    pub reference_id: &'static str,
    pub title: &'static str,
    pub parent: Option<usize>,
    pub condition: Option<&'static str>,
    pub closed_at_first: bool,
    pub header: Vec<LayoutLine>,
    pub body: Vec<LayoutLine>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardLines {
    pub body: Vec<LayoutLine>,
    pub subpanels: Vec<SubpanelLines>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardSubpanel {
    pub reference_id: &'static str,
    pub title: String,
    pub parent: Option<usize>,
    pub condition: Option<String>,
    pub closed_at_first: bool,
    pub header: Vec<PanelRow>,
    pub body: Vec<PanelRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardLayout {
    pub body: Vec<PanelRow>,
    pub subpanels: Vec<CardSubpanel>,
}

pub fn parsed_layouts(sources: &[&'static str], keyword: &'static str) -> HashMap<&'static str, CardLines> {
    let mut cards: HashMap<&'static str, CardLines> = HashMap::new();
    let mut current: Option<&'static str> = None;
    let mut in_subpanel = false;

    for line in sources.iter().flat_map(|source| source.lines()) {
        let fields: Vec<&'static str> = line.split('\t').collect();
        match fields.first().copied() {
            Some(name) if name == keyword => {
                current = fields.get(1).copied();
                in_subpanel = false;

                if let Some(card) = current {
                    cards.entry(card).or_default();
                }
            }
            Some(SUBPANEL_KEYWORD) => {
                in_subpanel = true;
                if let Some(found) = current.and_then(|card| cards.get_mut(card)) {
                    found.subpanels.push(subpanel_lines_of(&fields));
                }
            }
            Some(END_SUBPANEL_KEYWORD) => in_subpanel = false,
            Some(NODE_KEYWORD) => {
                let Some(found) = current.and_then(|card| cards.get_mut(card)) else { continue };
                let Some(parsed) = layout_line_of(&fields) else { continue };

                let in_header = fields.get(1) == Some(&HEADER_SECTION);

                match (in_subpanel, found.subpanels.last_mut()) {
                    (true, Some(subpanel)) if in_header => subpanel.header.push(parsed),
                    (true, Some(subpanel)) => subpanel.body.push(parsed),
                    _ => found.body.push(parsed),
                }
            }
            _ => {}
        }
    }

    cards
}

fn subpanel_lines_of(fields: &[&'static str]) -> SubpanelLines {
    let listed = |index: usize| fields.get(index).copied().filter(|field| !field.is_empty());

    SubpanelLines {
        reference_id: fields.get(5).copied().unwrap_or_default(),
        title: fields.get(1).copied().unwrap_or_default(),
        parent: listed(2).filter(|field| *field != NO_PARENT).and_then(|field| field.parse().ok()),
        condition: listed(3),
        closed_at_first: listed(4).is_none_or(|field| field == "1"),
        ..SubpanelLines::default()
    }
}

pub fn layout_line_of(fields: &[&'static str]) -> Option<LayoutLine> {
    let depth = fields.get(2)?.parse().ok()?;
    let condition = fields.get(3).copied().filter(|condition| !condition.is_empty());
    let kind = fields.get(4).copied()?;
    let arguments = fields.get(5..).map(<[&str]>::to_vec).unwrap_or_default();

    Some(LayoutLine { depth, condition, kind, arguments })
}

pub struct LayoutBuilder<'entry> {
    pub struct_name: &'entry str,
    pub base_struct: &'entry str,
    pub root: &'entry str,
    pub object_root: &'entry str,
    pub names_definitions: bool,
    pub index: usize,
    pub content: &'entry PropertiesContent,
}

impl LayoutBuilder<'_> {
    fn parse_layout_operation(&self, id: &str) -> Option<PressedOperation> {
        if let Some(operator) = id.strip_suffix(INDEX_MARK) {
            return PressedOperation::parsed(&format!("{operator}{}", self.index));
        }

        let cache = id
            .split_once('.')
            .filter(|(family, _)| *family == CACHE_OPERATOR_FAMILY && self.names_definitions)
            .map(|(_, operator)| operator);
        let Some(operator) = cache else { return PressedOperation::parsed(id) };

        Some(PressedOperation::Cache(CacheOperatorSite { card: self.index, operator: operator.to_owned() }))
    }

    pub fn rooted_condition(&self, condition: &str) -> String {
        condition.replace(ROOT_MARK, &format!("{}.", self.root))
    }

    fn definition_key(&self, identifier: &str) -> String {
        let own = format!("{}.{identifier}", self.struct_name);

        if property_definition(&own).is_some() {
            return own;
        }

        format!("{}.{identifier}", self.base_struct)
    }

    fn property(&self, root: &str, identifier: &str, named: &str, label: &str, flags: &str) -> PanelRow {
        let definition = if self.names_definitions {
            property_definition(named)
        } else {
            property_definition(&self.definition_key(identifier))
        };
        let shown_label = match (label, definition) {
            (DEFAULT_LABEL, Some(found)) => found.name.clone(),
            (DEFAULT_LABEL, None) => identifier.rsplit('.').next().unwrap_or(identifier).to_owned(),
            (given, _) => given.to_owned(),
        };
        let mut control = definition.map_or(PropertyControl::Text, |found| found.control.clone());

        if control == PropertyControl::Text && names_a_part(identifier) {
            control = PropertyControl::Search { options: Vec::new() };
        }

        let mut icon = None;
        let mut arrival = "";

        for flag in flags.split(',').filter(|flag| !flag.is_empty()) {
            if let Some(found) = flag.strip_prefix(ARRIVAL_FLAG) {
                arrival = found;
                continue;
            }

            if let Some(pointed_type) = flag.strip_prefix(POINTER_FLAG) {
                if let Some(found) = id_pointer_control(pointed_type) {
                    control = found;
                }

                continue;
            }

            match flag {
                "expands" => {
                    if let PropertyControl::Choice { expanded, .. } = &mut control {
                        *expanded = true;
                    }
                }
                "slider" => {
                    if let PropertyControl::Number { minimum, maximum, precision, .. } = control {
                        control = PropertyControl::Slider { minimum, maximum, precision, unit: None };
                    }
                }
                other => icon = other.strip_prefix(ICON_FLAG).map(str::to_owned),
            }
        }

        let row = PanelRow::Property {
            field: PanelField::of(format!("{root}.{identifier}")),
            label: shown_label.clone(),
            control,
            icon,
            enabled: true,
        };

        self.arriving(row, &shown_label, arrival)
    }

    fn site(&self) -> ModifierWidgetSite<'_> {
        ModifierWidgetSite { root: self.root, stack: StackKind::Modifier, index: self.index, content: self.content }
    }

    fn arriving(&self, node: PanelRow, label: &str, arrival: &str) -> PanelRow {
        if arrival.is_empty() {
            return node;
        }

        PanelRow::Tooltip { text: format!("{label}: arrives in {arrival}"), children: vec![disabled(node)] }
    }

    fn named_property(&self, root: &str, arguments: &[&'static str]) -> PanelRow {
        let argument = |index: usize| arguments.get(index).copied().unwrap_or_default();

        if self.names_definitions {
            return self.property(root, argument(0), argument(1), argument(2), argument(3));
        }

        self.property(root, argument(0), "", argument(1), argument(2))
    }

    pub fn node_of(&self, line: &LayoutLine) -> Option<PanelRow> {
        let argument = |index: usize| line.arguments.get(index).copied().unwrap_or_default();

        let node = match line.kind {
            "prop" => self.named_property(self.root, &line.arguments),
            "objprop" => self.named_property(self.object_root, &line.arguments),
            "operator" => self.arriving(
                PanelRow::Operator {
                    operation: self.parse_layout_operation(argument(0))?,
                    label: argument(1).to_owned(),
                    icon: Some(argument(2).to_owned()).filter(|icon| !icon.is_empty()),
                    enabled: argument(3).is_empty(),
                },
                argument(1),
                argument(3),
            ),
            "list" => self.arriving(
                PanelRow::Operator {
                    operation: PressedOperation::List(ListSite {
                        list: argument(0).to_owned(),
                        card: Some(self.index),
                        rows: argument(2).parse().unwrap_or_default(),
                    }),
                    label: argument(1).to_owned(),
                    icon: None,
                    enabled: argument(3).is_empty(),
                },
                argument(1),
                argument(3),
            ),
            "vgroup" => {
                let group = self.property(self.root, argument(0), "", argument(2), "");
                if argument(1).is_empty() {
                    group
                } else {
                    let invert = self.property(self.root, argument(1), "", "", &format!("icon={INVERT_ICON}"));

                    PanelRow::Row { children: vec![group, invert], aligned: true }
                }
            }
            "curve" => PanelRow::Shown {
                condition: format!("{}.{} == \"CURVE\"", self.root, argument(0)).into(),
                children: vec![self.site().curve_node(FALLOFF_CURVE_KEY)?],
            },
            "profile" => self.site().curve_node(PROFILE_KEY)?,
            "mapping" => self.site().curve_node(argument(0))?,
            "ramp" => self.site().ramp_node(argument(0))?,
            "computed" => self.site().computed_node(argument(0), argument(1))?,
            "projectors" => self.site().projector_nodes()?,
            "cachefile" => self.site().cache_file_nodes(),
            "cachetime" => self.site().cache_time_nodes()?,
            "cachevelocity" => self.site().cache_velocity_nodes()?,
            "cachelayers" => self.site().cache_layer_nodes()?,
            "active" => {
                PanelRow::ActiveWhen { condition: self.rooted_condition(argument(0)).into(), children: Vec::new() }
            }
            "enabled" => {
                PanelRow::EnabledWhen { condition: self.rooted_condition(argument(0)).into(), children: Vec::new() }
            }
            "tooltip" => PanelRow::Tooltip { text: argument(0).to_owned(), children: Vec::new() },
            "label" => PanelRow::Label { text: argument(0).to_owned(), icon: None },
            "separator" => PanelRow::Separator,
            "row" => PanelRow::Row { children: Vec::new(), aligned: argument(0) == "1" },
            "column" => PanelRow::Column { children: Vec::new(), aligned: argument(0) == "1", heading: None },
            "boxed" => PanelRow::Boxed { children: Vec::new() },
            "command" => PanelRow::Operator {
                operation: PressedOperation::Modifier(command_of(argument(0).to_owned(), self.index, argument(2))),
                label: argument(1).to_owned(),
                icon: None,
                enabled: true,
            },
            _ => return None,
        };

        Some(node)
    }

    pub fn nested(&self, lines: &[LayoutLine]) -> Vec<PanelRow> {
        let mut open: Vec<(usize, PanelRow, Option<String>)> = Vec::new();
        let mut top = Vec::new();

        for line in lines {
            let Some(node) = self.node_of(line) else { continue };

            close_levels(&mut open, &mut top, line.depth);
            open.push((line.depth, node, line.condition.map(|condition| self.rooted_condition(condition))));
        }

        close_levels(&mut open, &mut top, 0);

        top
    }

    pub fn card_layout(&self, lines: &CardLines) -> CardLayout {
        CardLayout {
            body: self.nested(&lines.body),
            subpanels: lines
                .subpanels
                .iter()
                .map(|subpanel| CardSubpanel {
                    reference_id: subpanel.reference_id,
                    title: subpanel.title.to_owned(),
                    parent: subpanel.parent,
                    condition: subpanel.condition.map(|condition| self.rooted_condition(condition)),
                    closed_at_first: subpanel.closed_at_first,
                    header: self.nested(&subpanel.header),
                    body: self.nested(&subpanel.body),
                })
                .collect(),
        }
    }
}

fn names_a_part(identifier: &str) -> bool {
    identifier.contains("vertex_group") || PART_NAME_FIELDS.contains(&identifier)
}

fn disabled(node: PanelRow) -> PanelRow {
    match node {
        PanelRow::Operator { operation, label, icon, .. } => {
            PanelRow::Operator { operation, label, icon, enabled: false }
        }
        other => other,
    }
}

fn close_levels(open: &mut Vec<(usize, PanelRow, Option<String>)>, top: &mut Vec<PanelRow>, depth: usize) {
    while open.last().is_some_and(|(level, _, _)| *level >= depth) {
        let Some((_, node, condition)) = open.pop() else { break };

        let closed = match condition {
            Some(condition) => PanelRow::Shown { condition: condition.into(), children: vec![node] },
            None => node,
        };

        match open.last_mut() {
            Some((
                _,
                PanelRow::Row { children, .. }
                | PanelRow::Column { children, .. }
                | PanelRow::Boxed { children }
                | PanelRow::ActiveWhen { children, .. }
                | PanelRow::EnabledWhen { children, .. }
                | PanelRow::Tooltip { children, .. },
                _,
            )) => children.push(closed),
            Some(_) | None => top.push(closed),
        }
    }
}
