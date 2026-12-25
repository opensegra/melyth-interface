use crate::panels::modifier_command::ModifierCommand;
use crate::panels::node_modifier_keys::{
    NODE_ATTRIBUTE_PREFIX, NODE_GROUP_COPY, NODE_GROUP_MOVE_TO_NODES, NODE_GROUP_NEW, NODE_GROUP_PREFIX,
    NODE_GROUP_UNLINK, NODE_INPUT_PREFIX, NODE_INPUT_USE_ATTRIBUTE, NODE_OUTPUT_PREFIX,
};
use crate::panels::node_modifier_panel::NodeModifierPath;
use crate::panels::properties_content::{NodeInputContent, NodeModifierContent, NodeWarningContent, PropertiesContent};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::driver::node_socket::SocketValue;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_actions::operator_ids::Action;
use melyth_nodes_core::node_editor_display::node_warnings::WarningKind;
use melyth_operators::editing_mesh_core::mesh_attribute_edits::mesh_attribute_reads::MeshAttributeReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_element_core::modifier_node_listing::{
    ModifierNodeListing, ModifierNodeRow, ModifierNodeRowKind, modifier_node_listing,
};

const NODES_MODIFIER: &str = "NodesModifier";
const UNBOUNDED: f64 = 1.0e9;

fn warning_icon(kind: WarningKind) -> &'static str {
    match kind {
        WarningKind::Error => "CANCEL",
        WarningKind::Warning => "ERROR",
        WarningKind::Info => "INFO",
    }
}

fn warnings_title(listing: &ModifierNodeListing) -> String {
    [(WarningKind::Error, "Errors"), (WarningKind::Warning, "Warnings"), (WarningKind::Info, "Info")]
        .into_iter()
        .filter_map(|(kind, title)| {
            let count = listing.warnings.iter().filter(|warning| warning.kind == kind).count();

            (count > 0).then(|| format!("{title} ({count})"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn reals_of(channels: &[f32], length: usize) -> Vec<f64> {
    channels.iter().take(length).copied().map(f64::from).collect()
}

fn part_name(engine: &EngineSnapshot, part: Option<u64>) -> String {
    part.and_then(|id| engine.project().parts().by_id(PartId(id))).map(|found| found.name.clone()).unwrap_or_default()
}

fn collection_name(engine: &EngineSnapshot, collection: Option<u64>) -> String {
    collection
        .and_then(|id| engine.project().collections().by_id(CollectionId(id)))
        .map(|found| found.name.clone())
        .unwrap_or_default()
}

fn input_control(engine: &EngineSnapshot, row: &ModifierNodeRow) -> (PropertyControl, ShownValue, bool) {
    let minimum = row.min_value.map_or(-UNBOUNDED, f64::from);
    let maximum = row.max_value.map_or(UNBOUNDED, f64::from);
    let number = |step: f64, precision: u8| PropertyControl::Number {
        minimum,
        maximum,
        step,
        precision,
        unit: None,
        soft_range: None,
    };
    let vector = |precision: u8| PropertyControl::Vector { length: 3, minimum, maximum, precision, unit: None };

    match &row.value {
        SocketValue::Float(real) => (number(0.1, 3), ShownValue::Real(f64::from(*real)), true),
        SocketValue::Int(whole) => (number(1.0, 0), ShownValue::Whole(i64::from(*whole)), true),
        SocketValue::Boolean(flag) => (PropertyControl::Toggle, ShownValue::Flag(*flag), true),
        SocketValue::Vector(channels) => (vector(3), ShownValue::Reals(reals_of(channels, 3)), true),
        SocketValue::Rotation(channels) => (vector(3), ShownValue::Reals(reals_of(channels, 3)), true),
        SocketValue::IntVector(channels) => {
            (vector(0), ShownValue::Reals(channels.iter().copied().map(f64::from).collect()), true)
        }
        SocketValue::Rgba(channels) => {
            (PropertyControl::Colour { has_alpha: true }, ShownValue::Reals(reals_of(channels, 4)), true)
        }
        SocketValue::String(text) => (PropertyControl::Text, ShownValue::Text(text.clone()), true),
        SocketValue::Object(part) => {
            (PropertyControl::Text, ShownValue::Text(part_name(engine, part.map(|found| found.0))), true)
        }
        SocketValue::Collection(collection) => {
            (PropertyControl::Text, ShownValue::Text(collection_name(engine, collection.map(|found| found.0))), true)
        }
        SocketValue::Menu(chosen) => {
            let options = row
                .menu_items
                .iter()
                .map(|menu_entry| ChoiceOption {
                    identifier: menu_entry.clone(),
                    label: menu_entry.clone(),
                    icon: None,
                    tooltip: None,
                    arrives: None,
                })
                .collect();

            (
                PropertyControl::Choice { options, expanded: false },
                ShownValue::Choice(chosen.clone()),
                !row.menu_items.is_empty(),
            )
        }
        _ => (PropertyControl::Text, ShownValue::Missing, false),
    }
}

fn node_content_of(
    engine: &EngineSnapshot,
    index: usize,
    listing: &ModifierNodeListing,
) -> (NodeModifierContent, Vec<(String, ShownValue)>) {
    let mut locals = vec![(
        NodeModifierPath { prefix: NODE_GROUP_PREFIX, index, identifier: String::new() }.path(),
        ShownValue::Choice(listing.node_group.as_ref().map(|group| group.name.clone()).unwrap_or_default()),
    )];
    let inputs = listing
        .rows
        .iter()
        .map(|row| {
            let (control, shown, settable) = input_control(engine, row);
            let identifier = row.identifier.clone();
            let is_panel = row.kind == ModifierNodeRowKind::Panel;

            if !is_panel {
                locals.push((
                    NodeModifierPath { prefix: NODE_INPUT_PREFIX, index, identifier: identifier.clone() }.path(),
                    shown.clone(),
                ));
                locals.push((
                    NodeModifierPath { prefix: NODE_ATTRIBUTE_PREFIX, index, identifier: identifier.clone() }.path(),
                    ShownValue::Text(row.attribute_name.clone()),
                ));
            }

            NodeInputContent {
                identifier,
                name: row.name.clone(),
                description: row.description.clone(),
                depth: row.depth,
                is_panel,
                control,
                shown,
                settable,
                takes_attribute: row.takes_attribute,
                uses_attribute: row.uses_attribute,
                attribute_name: row.attribute_name.clone(),
                is_unused: row.is_unused,
            }
        })
        .collect();
    let outputs = listing
        .output_rows
        .iter()
        .map(|output| {
            locals.push((
                NodeModifierPath { prefix: NODE_OUTPUT_PREFIX, index, identifier: output.identifier.clone() }.path(),
                ShownValue::Text(output.attribute_name.clone()),
            ));

            (output.identifier.clone(), output.name.clone(), output.attribute_name.clone())
        })
        .collect();
    let content = NodeModifierContent {
        node_group: listing.node_group.as_ref().map(|group| group.name.clone()),
        group_choices: listing.geometry_groups.iter().map(|group| group.name.clone()).collect(),
        inputs,
        outputs,
        warnings_title: warnings_title(listing),
        warnings: listing
            .warnings
            .iter()
            .map(|warning| NodeWarningContent {
                icon: warning_icon(warning.kind).to_owned(),
                message: warning.message.clone(),
            })
            .collect(),
        named_attributes: listing
            .named_attributes
            .iter()
            .map(|attribute| (attribute.name.clone(), attribute.usage.join(", ")))
            .collect(),
        attribute_names: Vec::new(),
    };

    (content, locals)
}

pub fn add_node_modifier_content(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    let Some(part) = part else { return };

    let indices: Vec<usize> = engine
        .project()
        .parts()
        .by_id(part)
        .map(|found| {
            found
                .modifiers
                .iter()
                .enumerate()
                .filter(|(_, modifier)| modifier.settings.struct_name() == NODES_MODIFIER)
                .map(|(index, _)| index)
                .collect()
        })
        .unwrap_or_default();

    if indices.is_empty() {
        return;
    }

    let attribute_names: Vec<String> = engine
        .mesh_attribute_layers(Some(part.0))
        .map(|layers| layers.attributes.iter().map(|attribute| attribute.name.clone()).collect())
        .unwrap_or_default();

    for index in indices {
        let Some(listing) = modifier_node_listing(engine, part, index) else { continue };

        let (mut listed, locals) = node_content_of(engine, index, &listing);

        listed.attribute_names.clone_from(&attribute_names);

        content.local_values.extend(locals);
        content.node_modifiers.push((index, listed));
    }
}

fn modifier_name_of(engine: &EngineSnapshot, index: usize) -> Option<(u64, String)> {
    let part = engine.project().active_part()?;
    let found = engine.project().parts().by_id(part)?;

    Some((part.0, found.modifiers.get(index)?.name.clone()))
}

fn channel_of(channels: &[f64], place: usize, fill: f64) -> f32 {
    channels.get(place).copied().unwrap_or(fill) as f32
}

fn four_of(channels: &[f64], fill: f64) -> [f32; 4] {
    [
        channel_of(channels, 0, fill),
        channel_of(channels, 1, fill),
        channel_of(channels, 2, fill),
        channel_of(channels, 3, fill),
    ]
}

fn three_of(channels: &[f64], fill: f64) -> [f32; 3] {
    [channel_of(channels, 0, fill), channel_of(channels, 1, fill), channel_of(channels, 2, fill)]
}

fn setting_of(
    engine: &EngineSnapshot,
    part: u64,
    index: usize,
    identifier: &str,
    shown: &ShownValue,
) -> Option<SocketValue> {
    let listing = modifier_node_listing(engine, PartId(part), index)?;
    let row = listing.rows.iter().find(|row| row.identifier == identifier)?;
    let held = row.value.clone();

    let setting = match (&held, shown) {
        (SocketValue::Float(_), ShownValue::Real(real)) => SocketValue::Float(*real as f32),
        (SocketValue::Int(_), ShownValue::Whole(whole)) => SocketValue::Int(*whole as i32),
        (SocketValue::Boolean(_), ShownValue::Flag(flag)) => SocketValue::Boolean(*flag),
        (SocketValue::Vector(_), ShownValue::Reals(channels)) => SocketValue::Vector(four_of(channels, 0.0)),
        (SocketValue::Rotation(_), ShownValue::Reals(channels)) => SocketValue::Rotation(three_of(channels, 0.0)),
        (SocketValue::IntVector(_), ShownValue::Reals(channels)) => {
            SocketValue::IntVector(three_of(channels, 0.0).map(|channel| channel.round() as i32))
        }
        (SocketValue::Rgba(_), ShownValue::Reals(channels)) => SocketValue::Rgba(four_of(channels, 1.0)),
        (SocketValue::String(_), ShownValue::Text(text)) => SocketValue::String(text.clone()),
        (SocketValue::Menu(_), ShownValue::Choice(text) | ShownValue::Text(text)) => SocketValue::Menu(text.clone()),
        (SocketValue::Object(_), ShownValue::Text(name)) => SocketValue::Object(
            engine.project().parts().iter().find(|candidate| candidate.name == *name).map(|found| found.id),
        ),
        (SocketValue::Collection(_), ShownValue::Text(name)) => SocketValue::Collection(
            engine
                .project()
                .collections()
                .iter()
                .find(|candidate| candidate.name == *name)
                .map(|found| CollectionId(found.id.0)),
        ),
        _ => return None,
    };

    Some(setting)
}

pub fn node_modifier_property_request(engine: &EngineSnapshot, path: &str, shown: &ShownValue) -> Option<Action> {
    let parsed = NodeModifierPath::parse(path)?;
    let (part, modifier) = modifier_name_of(engine, parsed.index)?;
    let text = match shown {
        ShownValue::Text(text) | ShownValue::Choice(text) => Some(text.clone()),
        _ => None,
    };

    match parsed.prefix {
        NODE_GROUP_PREFIX => {
            let name = text?;
            let tree = engine.project().node_trees().iter().find(|tree| tree.name == name).map(|tree| tree.id.0);

            Some(Action::Modifier(ModifierAction::SetModifierNodeGroup { part: Some(part), modifier, tree }))
        }
        NODE_ATTRIBUTE_PREFIX => Some(Action::Modifier(ModifierAction::SetModifierNodeInput {
            part: Some(part),
            modifier,
            identifier: parsed.identifier,
            setting: None,
            use_attribute: None,
            attribute_name: Some(text?),
        })),
        NODE_OUTPUT_PREFIX => Some(Action::Modifier(ModifierAction::SetModifierOutputAttribute {
            part: Some(part),
            modifier,
            identifier: parsed.identifier,
            attribute_name: text?,
        })),
        _ => {
            let setting = setting_of(engine, part, parsed.index, &parsed.identifier, shown)?;

            Some(Action::Modifier(ModifierAction::SetModifierNodeInput {
                part: Some(part),
                modifier,
                identifier: parsed.identifier,
                setting: Some(setting),
                use_attribute: None,
                attribute_name: None,
            }))
        }
    }
}

pub fn node_modifier_command_request(command: &ModifierCommand, part: u64, modifier: &str) -> Option<Action> {
    let field = |key: &str| command.fields.iter().find(|(found, _)| found == key).map(|(_, shown)| shown.as_str());
    let modifier = modifier.to_owned();

    let built = match command.action.as_str() {
        NODE_GROUP_NEW => ModifierAction::NewModifierNodeGroup { part: Some(part), modifier, copy: false },
        NODE_GROUP_COPY => ModifierAction::NewModifierNodeGroup { part: Some(part), modifier, copy: true },
        NODE_GROUP_UNLINK => ModifierAction::SetModifierNodeGroup { part: Some(part), modifier, tree: None },
        NODE_GROUP_MOVE_TO_NODES => ModifierAction::MoveModifierToNodes {
            part: Some(part),
            modifier: Some(modifier),
            use_selected_objects: false,
        },
        NODE_INPUT_USE_ATTRIBUTE => ModifierAction::SetModifierNodeInput {
            part: Some(part),
            modifier,
            identifier: field("identifier")?.to_owned(),
            setting: None,
            use_attribute: Some(field("use_attribute")? == "true"),
            attribute_name: None,
        },
        _ => return None,
    };

    Some(Action::Modifier(built))
}
