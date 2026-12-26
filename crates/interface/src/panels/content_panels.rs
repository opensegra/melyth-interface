use std::collections::HashSet;

use crate::operations::row_operation::PanelTemplate;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;

use crate::panels::action_template::action_template_rows;
use crate::panels::custom_property_rows::with_custom_property_rows;
use crate::panels::data_block_template::{data_block_template, pointer_key};
use crate::panels::decorator_columns::with_decorator_columns;
use crate::panels::exporter_panels::{EXPORTERS_PANEL, exporter_panels};
use crate::panels::list_box_node::list_node;
use crate::panels::list_side_buttons::{is_list_button, list_side_column, list_with_side_column};
use crate::panels::list_site::{ListSite, list_of_key};
use crate::panels::node_view_rows::{node_view_rows, panel_input_of, whole_node_rows};
use crate::panels::palette_rows::{PAINT_CURVE_FAMILY, PALETTE_FAMILY};
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_tables::panels_of_tab;
use crate::panels::physics_panels::physics_panels;
use crate::panels::properties_content::{PropertiesContent, StackKind};
use crate::panels::repeated_rows::{number_rows, parted_element_rows};
use crate::panels::stack_panels::{rooted_path, stack_panels};
use crate::panels::stroke_layer_rows::{MASK_LAYERS_LIST, layer_tree_node, mask_list_node};
use crate::panels::template_widgets::{TemplateSite, template_widget_nodes};
use crate::panels::transform_lock_rows::with_lock_columns;

const MATERIAL_FAMILY: &str = "material";
const SHAPE_KEY_LIST: &str = "shape_keys";
const SHAPE_KEY_TITLE: &str = "Shape Keys";
const BONE_CONSTRAINTS_TAB: &str = "bone_constraints";
const STRIP_MODIFIERS_TAB: &str = "stripModifier";
const PANEL_TEMPLATES: [(&str, &str, &str, &str); 5] = [
    ("CLIP_PT_annotation", "annotation", "AnnotationOwner", "annotation"),
    ("IMAGE_PT_annotation", "annotation", "AnnotationOwner", "annotation"),
    ("NODE_PT_annotation", "annotation", "AnnotationOwner", "annotation"),
    ("SEQUENCER_PT_annotation", "annotation", "AnnotationOwner", "annotation"),
    ("VIEW3D_PT_grease_pencil", "annotation", "AnnotationOwner", "annotation"),
];
const DATA_TAB: &str = "data";
const EMPTY_TABLE: &str = "data.empty";
const EMPTY_IMAGE_PANEL: &str = "DATA_PT_empty_image";
const BOUND_TEMPLATES: [(&str, &str, &str, &str, &str); 13] = [
    ("DATA_PT_camera_background_image", "source", "image", "CameraBackgroundImage", "image"),
    ("DATA_PT_camera_background_image", "use_camera_clip", "movieclip", "CameraBackgroundImage", "clip"),
    ("DATA_PT_font", "Regular", "font", "Curve", "font"),
    ("DATA_PT_font", "Bold", "font", "Curve", "font_bold"),
    ("DATA_PT_font", "Italic", "font", "Curve", "font_italic"),
    ("DATA_PT_font", "Bold & Italic", "font", "Curve", "font_bold_italic"),
    (EMPTY_IMAGE_PANEL, "", "image", "Object", "data"),
    ("DATA_PT_speaker", "", "sound", "Speaker", "sound"),
    ("OBJECT_PT_light_linking", "", "light_linking", "Object", "light_linking.receiver_collection"),
    ("OBJECT_PT_shadow_linking", "", "light_linking", "Object", "light_linking.blocker_collection"),
    ("PARTICLE_PT_context_particles", "", "particle", "ParticleSystem", "settings"),
    ("VIEWLAYER_PT_freestyle_lineset", "", "linestyle", "FreestyleLineSet", "linestyle"),
    ("VIEWLAYER_PT_freestyle_linestyle_texture", "", "linestyle_texture", "FreestyleLineStyle", "active_texture"),
];
pub const PLANE_TRACK_IMAGE_FAMILY: &str = "plane_track_image";

const NAMED_BLOCK_PANELS: [(&str, &str); 9] = [
    ("TOPBAR_PT_grease_pencil_vertex_color", PALETTE_FAMILY),
    ("VIEW3D_PT_tools_brush_swatches", PALETTE_FAMILY),
    ("VIEW3D_PT_tools_grease_pencil_brush_vertex_palette", PALETTE_FAMILY),
    ("VIEW3D_PT_tools_grease_pencil_v3_brush_mix_palette", PALETTE_FAMILY),
    ("VIEW3D_PT_tools_grease_pencil_v3_brush_settings", MATERIAL_FAMILY),
    ("IMAGE_PT_paint_swatches", PALETTE_FAMILY),
    ("VIEW3D_PT_tools_brush_stroke", PAINT_CURVE_FAMILY),
    ("IMAGE_PT_paint_stroke", PAINT_CURVE_FAMILY),
    ("CLIP_PT_plane_track", PLANE_TRACK_IMAGE_FAMILY),
];

pub fn bound_pointers(content: &PropertiesContent) -> Vec<(&'static str, String)> {
    let mut pointers = Vec::new();

    for (panel, _, family, owner, identifier) in BOUND_TEMPLATES {
        if panel == EMPTY_IMAGE_PANEL && content.table_of(DATA_TAB) != EMPTY_TABLE {
            continue;
        }

        let root = content.owner_roots.iter().find(|(key, _)| key.rsplit(':').next() == Some(owner));
        let path = root.map(|(_, root)| format!("{root}.{identifier}"));

        pointers.extend(path.map(|path| (family, path)));
    }

    pointers
}

pub fn panels_with_content(tab: &str, content: &PropertiesContent) -> Vec<PanelDefinition> {
    let table = content.table_of(tab);
    let family = table.split('.').next().unwrap_or(table);
    let mut panels = Vec::new();

    for found in panels_of_tab(table) {
        let panel_root = content.panel_root_of(&found.id);
        let root_of_path = |path: &str| rooted_row_path(content, family, panel_root, path);
        let row_owners =
            if panel_root.is_some() { owners_of_rows([&found.header, &found.body]) } else { HashSet::new() };
        let root_of_read = |path: &str| rooted_read_path(content, family, panel_root, &row_owners, path);
        let mut expansion = Expansion {
            content,
            family,
            panel_id: &found.id,
            stack: None,
            shows_physics: false,
            previous_identifier: None,
            previous_word: None,
        };
        let mut header = visible_rows(&found.header, content);
        let (element_rows, body_rows) = parted_element_rows(&found.id, &found.body);
        let mut body = visible_rows(&body_rows, content);

        root_rows(&mut header, &root_of_path, true);
        root_rows(&mut body, &root_of_path, true);
        root_conditions(&mut header, &root_of_read);
        root_conditions(&mut body, &root_of_read);

        let header = expansion.expanded_nodes(&header);
        let mut body = with_decorator_columns(with_lock_columns(expansion.expanded_nodes(&body), content), content);

        for (index, roots) in content.elements_of(&found.id).iter().enumerate() {
            body.extend(drawn_element_rows(&element_rows, (&found.id, family, index), &content.of_element(roots)));
        }

        panels.push(PanelDefinition {
            id: found.id.clone(),
            tab: found.tab.clone(),
            title: found.title.clone(),
            parent: found.parent.clone(),
            closed_at_first: found.closed_at_first,
            hides_header: found.hides_header,
            shown_when: found.shown_when.as_ref().map(|condition| condition.rooted(&root_of_read)),
            header,
            body,
        });

        if let Some(kind) = expansion.stack {
            let mut cards = stack_panels(kind, content, tab);

            if matches!(kind, StackKind::LineStyle(_) | StackKind::StyleModule) {
                cards.iter_mut().for_each(|card| card.parent = Some(found.id.clone()));
            }

            panels.extend(cards);
        }
        if found.id == EXPORTERS_PANEL {
            panels.extend(exporter_panels(&content.exporter_panels, tab));
        }
        if expansion.shows_physics {
            panels.extend(physics_panels(content, tab));
        }
    }

    with_custom_property_rows(panels, content)
}

fn drawn_element_rows(
    rows: &[PanelRow],
    (panel_id, family, index): (&str, &str, usize),
    content: &PropertiesContent,
) -> Vec<PanelRow> {
    let mut drawn = visible_rows(rows, content);

    root_rows(&mut drawn, &|path| rooted_row_path(content, family, None, path), true);
    root_conditions(&mut drawn, &|path| rooted_read_path(content, family, None, &HashSet::new(), path));
    number_rows(&mut drawn, index);

    let mut expansion = Expansion {
        content,
        family,
        panel_id,
        stack: None,
        shows_physics: false,
        previous_identifier: None,
        previous_word: None,
    };

    with_decorator_columns(with_lock_columns(expansion.expanded_nodes(&drawn), content), content)
}

pub fn rooted_row_path(
    content: &PropertiesContent,
    family: &str,
    panel_root: Option<&str>,
    path: &str,
) -> Option<String> {
    let root_word = path.split(['.', '[']).next().unwrap_or(path);

    let holds_element = owner_of(path).is_none() && path.contains('[');

    if root_word == "scene" || root_word == "render" || holds_element {
        return None;
    }
    if let Some(root) = panel_root {
        let identifier = path.split_once('.').map_or(path, |(_, identifier)| identifier);

        return Some(format!("{root}.{identifier}"));
    }
    let Some((owner, _)) = path.split_once('.') else {
        return content.bare_path_of(family, path).map(str::to_owned);
    };

    let root = content.row_root_of(path).or_else(|| content.root_of(family, owner));

    root.map(|root| rooted_path(path, root))
}

fn owner_of(path: &str) -> Option<&str> {
    path.split_once('.')
        .map(|(owner, _)| owner)
        .filter(|owner| owner.starts_with(|first: char| first.is_ascii_uppercase()))
}

fn owners_of_rows(regions: [&Vec<PanelRow>; 2]) -> HashSet<String> {
    let mut owners = HashSet::new();
    let mut waiting: Vec<&PanelRow> = regions.into_iter().flatten().collect();

    while let Some(row) = waiting.pop() {
        owners.extend(row.property_path().and_then(owner_of).map(str::to_owned));
        waiting.extend(row.child_rows());
    }

    owners
}

fn rooted_read_path(
    content: &PropertiesContent,
    family: &str,
    panel_root: Option<&str>,
    row_owners: &HashSet<String>,
    path: &str,
) -> Option<String> {
    let owner = owner_of(path)?;
    let shared_root = panel_root.filter(|_| row_owners.contains(owner));

    rooted_row_path(content, family, shared_root, path)
}

fn root_conditions(rows: &mut [PanelRow], root_of_read: &dyn Fn(&str) -> Option<String>) {
    for row in rows {
        match row {
            PanelRow::Shown { condition, children }
            | PanelRow::ActiveWhen { condition, children }
            | PanelRow::EnabledWhen { condition, children } => {
                *condition = condition.rooted(root_of_read);
                root_conditions(children, root_of_read);
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Pulldown { children }
            | PanelRow::Bar { children }
            | PanelRow::Presented { children, .. }
            | PanelRow::Indented { children, .. } => root_conditions(children, root_of_read),
            _ => {}
        }
    }
}

fn visible_rows(nodes: &[PanelRow], content: &PropertiesContent) -> Vec<PanelRow> {
    if content.hidden_rows.is_empty() {
        return nodes.to_vec();
    }

    nodes
        .iter()
        .filter(|node| !matches!(node, PanelRow::Property { field: path, .. } if content.hidden_rows.iter().any(|row| row == path.path())))
        .map(|node| match node {
            PanelRow::Row { children, aligned } => {
                PanelRow::Row { children: visible_rows(children, content), aligned: *aligned }
            }
            PanelRow::Column { children, aligned, heading } => {
                PanelRow::Column { children: visible_rows(children, content), aligned: *aligned, heading: heading.clone() }
            }
            PanelRow::Split { factor, children } => {
                PanelRow::Split { factor: *factor, children: visible_rows(children, content) }
            }
            PanelRow::Boxed { children } => PanelRow::Boxed { children: visible_rows(children, content) },
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition: condition.clone(), children: visible_rows(children, content) }
            }
            other => other.clone(),
        })
        .collect()
}

fn root_rows(rows: &mut Vec<PanelRow>, root_of_path: &dyn Fn(&str) -> Option<String>, needs_owner: bool) {
    rows.retain_mut(|row| {
        match row {
            PanelRow::Property { field, .. } => {
                if let Some(rooted) = root_of_path(field.path()) {
                    *field = PanelField::of(rooted);
                } else if needs_owner
                    && field
                        .path()
                        .split_once('.')
                        .is_some_and(|(owner, _)| owner.starts_with(|first: char| first.is_ascii_uppercase()))
                {
                    return false;
                }
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. } => root_rows(children, root_of_path, needs_owner),
            PanelRow::ActiveWhen { children, .. }
            | PanelRow::EnabledWhen { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Indented { children, .. } => root_rows(children, root_of_path, false),
            _ => {}
        }

        true
    });
}

fn stack_kind_of(operation: &PressedOperation, family: &str) -> Option<StackKind> {
    if let PressedOperation::Template { template: PanelTemplate::LineStyleModifiers, choice } = operation {
        return LineStyleModifierStack::named(&choice.text()).map(StackKind::LineStyle);
    }

    match operation.template()? {
        PanelTemplate::StyleModules => Some(StackKind::StyleModule),
        PanelTemplate::Modifiers if family == STRIP_MODIFIERS_TAB => Some(StackKind::StripModifier),
        PanelTemplate::Modifiers => Some(StackKind::Modifier),
        PanelTemplate::ShaderEffects => Some(StackKind::ShaderEffect),
        PanelTemplate::Constraints if family == BONE_CONSTRAINTS_TAB => Some(StackKind::BoneConstraint),
        PanelTemplate::Constraints => Some(StackKind::ObjectConstraint),
        _ => None,
    }
}

fn listed_site_of(operation: &PressedOperation) -> Option<ListSite> {
    match operation {
        PressedOperation::List(site) => Some(site.clone()),
        PressedOperation::ListPlaceholder { list } => {
            let (list, card) = list_of_key(list);

            Some(ListSite { list: list.to_owned(), card, rows: 0 })
        }
        _ => None,
    }
}

struct Expansion<'content> {
    content: &'content PropertiesContent,
    family: &'content str,
    panel_id: &'content str,
    stack: Option<StackKind>,
    shows_physics: bool,
    previous_identifier: Option<String>,
    previous_word: Option<String>,
}

impl Expansion<'_> {
    fn id_template_row(&self) -> PanelRow {
        let (content, family) = (self.content, self.family);

        if let Some((block, owner, identifier)) = bound_template_of(self.panel_id, self.previous_word.as_deref()) {
            let Some(root) = content.root_of(family, owner) else { return data_block_template(block, content, None) };

            let key = pointer_key(block, &format!("{root}.{identifier}"));

            return data_block_template(&key, content, content.data_block_name_of(&key));
        }
        if let Some((_, block, owner, identifier)) = PANEL_TEMPLATES.iter().find(|(panel, ..)| *panel == self.panel_id)
        {
            let name_path = content.root_of(family, owner).map(|root| format!("{root}.{identifier}.name"));

            return data_block_template(block, content, name_path.as_deref());
        }

        let named_block = NAMED_BLOCK_PANELS.iter().find(|(panel, _)| *panel == self.panel_id);
        let block = named_block.map_or(family, |(_, block)| *block);
        let name_path = content.data_block_name_of(block);

        match content.pointer_of(block) {
            Some(path) => data_block_template(&pointer_key(block, path), content, name_path),
            None => data_block_template(block, content, name_path),
        }
    }

    fn expanded_nodes(&mut self, nodes: &[PanelRow]) -> Vec<PanelRow> {
        let mut expanded = Vec::with_capacity(nodes.len());
        let mut index = 0;

        while index < nodes.len() {
            let node = &nodes[index];

            index += 1;
            if let Some(mut main_nodes) = self.side_column_owner(node) {
                let main = main_nodes.remove(0);
                let gathers_every_button = matches!(
                    node,
                    PanelRow::Operator {
                        operation: PressedOperation::Template { template: PanelTemplate::AssetShelfPopover, choice },
                        ..
                    } if choice.is_empty()
                );
                let (buttons, rest): (Vec<PanelRow>, Vec<PanelRow>) = if gathers_every_button {
                    nodes[index..].iter().cloned().partition(is_list_button)
                } else {
                    let buttons_end = nodes[index..]
                        .iter()
                        .position(|next| !is_list_button(next))
                        .map_or(nodes.len(), |end| index + end);

                    (nodes[index..buttons_end].to_vec(), nodes[buttons_end..].to_vec())
                };

                expanded.push(list_with_side_column(main, &buttons));
                expanded.extend(main_nodes);
                expanded.extend(self.expanded_nodes(&rest));

                break;
            }

            self.expand_node(node, &mut expanded);
        }

        expanded
    }

    fn side_column_owner(&self, node: &PanelRow) -> Option<Vec<PanelRow>> {
        let PanelRow::Operator { operation, .. } = node else { return None };

        match operation.template()? {
            PanelTemplate::ShapeKeyTree => {
                Some(vec![list_node(SHAPE_KEY_LIST, SHAPE_KEY_TITLE, self.content.list(SHAPE_KEY_LIST), 0)])
            }
            PanelTemplate::GreasePencilLayerTree => Some(vec![layer_tree_node(self.content.stroke_layers.as_ref())]),
            PanelTemplate::AssetShelfPopover => {
                let site = TemplateSite {
                    template: PanelTemplate::AssetShelfPopover,
                    panel_id: self.panel_id,
                    previous_identifier: self.previous_identifier.as_deref(),
                    family: self.family,
                };

                template_widget_nodes(&site, self.content).filter(|nodes| !nodes.is_empty())
            }
            _ => None,
        }
    }

    fn expand_node(&mut self, node: &PanelRow, expanded: &mut Vec<PanelRow>) {
        let (content, family) = (self.content, self.family);

        match node {
            PanelRow::Property { field: path, .. } => {
                let identifier = path.rsplit('.').next().unwrap_or(path).to_owned();

                self.previous_word = Some(identifier.clone());
                self.previous_identifier = Some(identifier);
                expanded.push(node.clone());
            }
            PanelRow::Label { text, .. } => {
                self.previous_word = Some(text.clone());
                expanded.push(node.clone());
            }
            PanelRow::Operator { operation, .. } if stack_kind_of(operation, family).is_some() => {
                self.stack = stack_kind_of(operation, family);
            }
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::Physics, choice },
                ..
            } if choice.is_empty() => {
                self.shows_physics = true;
            }
            PanelRow::Operator { operation, label, .. } if listed_site_of(operation).is_some() => {
                let Some(site) = listed_site_of(operation) else { return };

                let key = site.key();

                expanded.push(match &content.stroke_layers {
                    Some(lists) if key == MASK_LAYERS_LIST => mask_list_node(lists, site.rows),
                    _ => list_node(&key, label, content.list(&key), site.rows),
                });
            }
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::NodeView, choice },
                ..
            } if choice.is_empty() => match panel_input_of(self.panel_id) {
                Some(input) => expanded.extend(node_view_rows(family, input, content)),
                None => expanded.extend(whole_node_rows(family, content)),
            },
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::Id, choice },
                ..
            } if choice.is_empty() => {
                expanded.push(self.id_template_row());
            }
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::Action, choice },
                enabled: true,
                ..
            } => expanded.extend(action_template_rows(family, choice, content)),
            PanelRow::Operator { operation, .. } => {
                let Some(template) = operation.template() else {
                    expanded.push(node.clone());
                    return;
                };

                let widget = TemplateSite {
                    template,
                    panel_id: self.panel_id,
                    previous_identifier: self.previous_identifier.as_deref(),
                    family,
                };

                match template_widget_nodes(&widget, content) {
                    Some(nodes) => expanded.extend(nodes),
                    None => expanded.push(node.clone()),
                }
            }
            PanelRow::Row { children, aligned } => {
                let row_children = self.expanded_nodes(children);
                let holds_list = children.iter().any(holds_list_operator);
                let row_children = if holds_list {
                    row_children
                        .into_iter()
                        .map(|child| match child {
                            PanelRow::Column { children, .. } => list_side_column(&children),
                            other => other,
                        })
                        .collect()
                } else {
                    row_children
                };

                expanded.push(PanelRow::Row { children: row_children, aligned: *aligned })
            }
            PanelRow::Column { children, aligned, heading } => expanded.push(PanelRow::Column {
                children: self.expanded_nodes(children),
                aligned: *aligned,
                heading: heading.clone(),
            }),
            PanelRow::Split { factor, children } => {
                expanded.push(PanelRow::Split { factor: *factor, children: self.expanded_nodes(children) })
            }
            PanelRow::Boxed { children } => expanded.push(PanelRow::Boxed { children: self.expanded_nodes(children) }),
            PanelRow::Shown { condition, children } => {
                expanded.push(PanelRow::Shown { condition: condition.clone(), children: self.expanded_nodes(children) })
            }
            PanelRow::ActiveWhen { condition, children } => expanded
                .push(PanelRow::ActiveWhen { condition: condition.clone(), children: self.expanded_nodes(children) }),
            PanelRow::EnabledWhen { condition, children } => expanded
                .push(PanelRow::EnabledWhen { condition: condition.clone(), children: self.expanded_nodes(children) }),
            PanelRow::Tooltip { text, children } => {
                expanded.push(PanelRow::Tooltip { text: text.clone(), children: self.expanded_nodes(children) })
            }
            PanelRow::Inactive { children } => {
                expanded.push(PanelRow::Inactive { children: self.expanded_nodes(children) })
            }
            PanelRow::Pulldown { children } => {
                expanded.push(PanelRow::Pulldown { children: self.expanded_nodes(children) })
            }
            PanelRow::Bar { children } => expanded.push(PanelRow::Bar { children: self.expanded_nodes(children) }),
            PanelRow::Indented { levels, children } => {
                expanded.push(PanelRow::Indented { levels: *levels, children: self.expanded_nodes(children) })
            }
            PanelRow::Presented { look, children } => {
                expanded.push(PanelRow::Presented { look: *look, children: self.expanded_nodes(children) })
            }
            other => expanded.push(other.clone()),
        }
    }
}

fn bound_template_of(
    panel_id: &str,
    previous_word: Option<&str>,
) -> Option<(&'static str, &'static str, &'static str)> {
    let bound_of = |word: &str| {
        BOUND_TEMPLATES
            .iter()
            .find(|(panel, after, ..)| *panel == panel_id && *after == word)
            .map(|(_, _, family, owner, identifier)| (*family, *owner, *identifier))
    };

    previous_word.and_then(bound_of).or_else(|| bound_of(""))
}

fn holds_list_operator(node: &PanelRow) -> bool {
    match node {
        PanelRow::Operator { operation, .. } => listed_site_of(operation).is_some(),
        PanelRow::Boxed { children } | PanelRow::Column { children, .. } => children.iter().any(holds_list_operator),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::list_box_node::DEFAULT_LIST_ROWS;
    use crate::panels::panel_state_context::PanelStateContext;
    use crate::panels::properties_content::{ListContent, ListRowOperator, StackEntry};
    use crate::panels::template_texts::{TemplateText, template_text};
    use melyth_action_values::rigging::line_style::data::LineStyleModifierStack;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;
    use std::collections::BTreeMap;

    fn cube_content() -> PropertiesContent {
        PropertiesContent {
            tables: vec![("data".to_owned(), "data.mesh".to_owned())].into(),
            owner_roots: vec![
                ("Object".to_owned(), "objects[\"Cube\"]".to_owned()),
                ("data:Mesh".to_owned(), "objects[\"Cube\"].data".to_owned()),
            ],
            modifiers: vec![StackEntry {
                name: "Bevel".to_owned(),
                type_identifier: "BEVEL".to_owned(),
                struct_name: "BevelModifier".to_owned(),
                path: "objects[\"Cube\"].modifiers[\"Bevel\"]".to_owned(),
            }],
            lists: BTreeMap::from([(
                "vertex_groups".to_owned(),
                ListContent {
                    rows: vec!["Group".to_owned()],
                    active: Some(0),
                    arrival: None,
                    checks: Vec::new(),
                    icons: Vec::new(),
                },
            )]),
            ..PropertiesContent::default()
        }
    }

    fn holds_operation(nodes: &[PanelRow], wanted: &PressedOperation) -> bool {
        nodes.iter().any(|node| {
            matches!(node, PanelRow::Operator { operation, .. } if operation == wanted)
                || holds_operation(node.child_rows(), wanted)
        })
    }

    fn property_paths(nodes: &[PanelRow], paths: &mut Vec<String>) {
        for node in nodes {
            paths.extend(node.property_path().map(str::to_owned));
            property_paths(node.child_rows(), paths);
        }
    }

    #[test]
    fn object_rows_read_the_active_object() {
        let panels = panels_with_content("object", &cube_content());
        let mut paths = Vec::new();

        for panel in &panels {
            property_paths(&panel.body, &mut paths);
        }

        assert!(paths.iter().any(|path| path == "objects[\"Cube\"].location[0]"));
        assert!(paths.iter().any(|path| path == "objects[\"Cube\"].lock_location[2]"));
    }

    #[test]
    fn an_element_row_reads_one_element_of_its_owner() {
        let content = PropertiesContent {
            owner_roots: vec![("Object".to_owned(), "objects[\"Cube\"]".to_owned())],
            ..PropertiesContent::default()
        };
        let rooted = |path: &str| rooted_row_path(&content, "object", None, path);

        assert_eq!(rooted("Object.lock_location[2]"), Some("objects[\"Cube\"].lock_location[2]".to_owned()));
        assert_eq!(rooted("objects[\"Cube\"].lock_location[2]"), None);
    }

    #[test]
    fn a_light_s_conditions_read_the_same_light_as_its_rows() {
        let root = "objects[\"Light\"].data";
        let content = PropertiesContent {
            tables: vec![("data".to_owned(), "data.light".to_owned())].into(),
            owner_roots: ["Light", "AreaLight", "SpotLight", "SunLight", "PointLight"]
                .map(|owner| (format!("data:{owner}"), root.to_owned()))
                .to_vec(),
            ..PropertiesContent::default()
        };
        let panels = panels_with_content("data", &content);
        let light = panels.iter().find(|panel| panel.id == "CYCLES_LIGHT_PT_light").expect("the light panel");
        let shown_fields = |kind: &str| {
            let values = HashMap::from([(format!("{root}.type"), ShownValue::Choice(kind.to_owned()))]);

            light
                .body
                .iter()
                .filter_map(|row| match row {
                    PanelRow::Shown { condition, children } => condition
                        .is_met(&values, &PanelStateContext::default())
                        .then(|| children[0].property_path().map(str::to_owned))
                        .flatten(),
                    _ => None,
                })
                .collect::<Vec<String>>()
        };

        assert!(shown_fields("AREA").contains(&format!("{root}.shape")));
        assert!(!shown_fields("POINT").contains(&format!("{root}.shape")));
        assert!(!shown_fields("POINT").contains(&format!("{root}.angle")));
        assert!(shown_fields("SUN").contains(&format!("{root}.angle")));
    }

    #[test]
    fn the_modifier_tab_lists_one_panel_per_modifier() {
        let panels = panels_with_content("modifiers", &cube_content());
        let titles: Vec<&str> =
            panels.iter().filter(|panel| panel.parent.is_none()).map(|panel| panel.title.as_str()).collect();

        assert_eq!(titles, ["Modifiers", "Bevel"]);
    }

    #[test]
    fn shape_keys_list_as_selectable_rows() {
        let mut content = cube_content();

        content.add_list((
            "shape_keys".to_owned(),
            ListContent {
                rows: vec!["Basis".to_owned()],
                active: Some(0),
                arrival: None,
                checks: Vec::new(),
                icons: Vec::new(),
            },
        ));

        let panels = panels_with_content("data", &content);
        let keys = panels.iter().find(|panel| panel.id == "DATA_PT_shape_keys");

        let basis = PressedOperation::ListRow(ListRowOperator { list: "shape_keys".to_owned(), index: 0 });

        assert!(keys.is_some_and(|panel| holds_operation(&panel.body, &basis)), "{keys:?}");
    }

    #[test]
    fn an_owned_ik_row_takes_its_owner_root() {
        let mut content = cube_content();

        content.tables = vec![("data".to_owned(), "data.armature".to_owned())].into();
        content.owner_roots.push(("Itasc".to_owned(), "objects[\"Rig\"].pose.ik_param".to_owned()));

        let mut paths = Vec::new();

        for panel in panels_with_content("data", &content) {
            property_paths(&panel.body, &mut paths);
        }

        assert!(paths.iter().any(|path| path == "objects[\"Rig\"].pose.ik_param.precision"), "{paths:?}");
    }

    #[test]
    fn list_row_operators_round_trip() {
        let row = ListRowOperator { list: "vertex_groups".to_owned(), index: 4 };

        assert_eq!(ListRowOperator::parse(&row.id()), Some(row));
    }

    #[test]
    fn the_data_tab_lists_the_vertex_groups() {
        let panels = panels_with_content("data", &cube_content());
        let groups = panels.iter().find(|panel| panel.id == "DATA_PT_vertex_groups");
        let listed = groups.is_some_and(|panel| {
            format!("{:?}", panel.body).contains("Group")
                && format!("{:?}", panel.body).contains(template_text(TemplateText::ListActiveRowIcon))
        });

        assert!(listed);
    }

    fn list_box_rows(nodes: &[PanelRow]) -> Option<Vec<PanelRow>> {
        for node in nodes {
            match node {
                PanelRow::Boxed { children } => match children.as_slice() {
                    [PanelRow::Column { children, .. }] => return Some(children.clone()),
                    other => {
                        if let Some(found) = list_box_rows(other) {
                            return Some(found);
                        }
                    }
                },
                PanelRow::Row { children, .. }
                | PanelRow::Column { children, .. }
                | PanelRow::Split { children, .. }
                | PanelRow::Tooltip { children, .. }
                | PanelRow::Shown { children, .. } => {
                    if let Some(found) = list_box_rows(children) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }

        None
    }

    fn listed_rows(panel_id: &str, list_id: &str, rows: Vec<String>) -> Vec<PanelRow> {
        let mut content = cube_content();

        content.lists = BTreeMap::from([(
            list_id.to_owned(),
            ListContent { rows, active: None, arrival: None, checks: Vec::new(), icons: Vec::new() },
        )]);

        let panels = panels_with_content("data", &content);
        let found = panels.iter().find(|panel| panel.id == panel_id).expect("the panel holding the list");

        list_box_rows(&found.body).expect("a list box")
    }

    #[test]
    fn an_empty_list_keeps_the_row_count_its_table_names() {
        let uv_maps = listed_rows("DATA_PT_uv_texture", "uv_layers", Vec::new());
        let groups = listed_rows("DATA_PT_vertex_groups", "vertex_groups", Vec::new());

        assert_eq!(uv_maps.len(), 2);
        assert_eq!(groups.len(), 3);
        assert!(uv_maps.iter().all(|row| matches!(row, PanelRow::Label { text, .. } if text.is_empty())));
    }

    #[test]
    fn a_short_list_is_padded_to_the_same_height() {
        let rows = listed_rows("DATA_PT_vertex_groups", "vertex_groups", vec!["Group".to_owned()]);
        let blanks = rows.iter().filter(|row| matches!(row, PanelRow::Label { text, .. } if text.is_empty())).count();

        assert_eq!(rows.len(), 3);
        assert_eq!(blanks, 2);
        assert!(matches!(&rows[0], PanelRow::Operator { label, .. } if label == "Group"));
    }

    #[test]
    fn a_list_without_a_row_count_falls_back_to_the_default_height() {
        let node = list_node("shape_keys", "Shape Keys", Some(&ListContent::default()), 0);
        let PanelRow::Boxed { children } = &node else { panic!("a boxed list") };
        let [PanelRow::Column { children: rows, .. }] = children.as_slice() else { panic!("one column") };

        assert_eq!(rows.len(), DEFAULT_LIST_ROWS);
    }

    #[test]
    fn a_list_site_round_trips_its_row_count() {
        let site = ListSite { list: "vertex_groups".to_owned(), card: None, rows: 3 };

        assert_eq!(ListSite::parse(&site.id()), Some(site));
    }

    #[test]
    fn every_brush_card_keeps_its_specials_menu_beside_the_preview() {
        use crate::panels::template_widgets::brush_card_key;

        for table in ["tool.sculpt", "tool.texture_paint", "tool.vertex_paint", "tool.weight_paint"] {
            let content = PropertiesContent {
                tables: vec![("tool".to_owned(), table.to_owned())].into(),
                pictures: vec![(brush_card_key().to_owned(), 7)],
                computed_texts: vec![(brush_card_key().to_owned(), "Paint Hard".to_owned())],
                ..PropertiesContent::default()
            };
            let panels = panels_with_content("tool", &content);
            let card = panels.iter().find(|panel| panel.id == "VIEW3D_PT_tools_brush_select");
            let body = card.map(|panel| format!("{:?}", panel.body)).unwrap_or_default();

            assert!(body.contains("Picture { picture: 7"), "{table}: {body}");
            assert!(body.contains("DOWNARROW_HLT"), "{table}: {body}");
            assert!(!body.contains("label: \"Brush Specials\""), "{table}: {body}");
        }
    }
}
