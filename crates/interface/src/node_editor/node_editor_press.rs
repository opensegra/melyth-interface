use crate::hit_path::pressed_operation::PressedOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use melyth_action_values::document::property_scope::PropertyScope;
use melyth_action_values::grease_pencil::image::data::ImageType;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorBackdropView;
use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_action_values::rigging::node_tree_data::ShaderOwner;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::actions_nodes::added_node_subject::AddedNodeSubject;
use melyth_actions::actions_nodes::nodes_actions::NodeRead;
use melyth_actions::actions_sculpt::SculptAction;
use melyth_actions::data::DataAction;
use melyth_actions::data::file_actions::file_action::FileRead;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::mesh::MeshDataAction;
use melyth_actions::node_operations::{NodeOperation, NodeSelection};
use melyth_actions::object::{ModifierAction, ObjectDataAction};
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_actions::production::production_action::ProductionAction;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;

use crate::node_editor::consolidated_item_operators::{
    ACTIVE_INTERFACE_OPERATOR_IDS, AliasedItemEdit, active_interface_edit_of, parse_aliased_interface_edit,
    parse_aliased_item_edit, parse_aliased_zone_operator_id, published_node_operator_ids,
};
use crate::node_editor::melyth_node_editor_aliased_operators::interface_operation;
use crate::node_editor::melyth_node_editor_commands::{LINE_STYLE_USE_NODES, ONE_PIXEL, RENAME_POPUP, quoted_name};
use crate::node_editor::melyth_node_editor_outcome::{
    NodeEditorAreaRequest, NodeEditorOutcome, applied_outcome, reference_id,
};
use crate::node_editor::melyth_node_editor_snapshot::{active_material_of, edits_materials, edits_world, tree_type_of};
use crate::node_editor::melyth_node_editor_texture_values::{
    texture_input_value, texture_node_number, texture_property_value, texture_socket_index,
};
use crate::node_editor::melyth_node_editor_values::{
    clicked_node, interface_setting_of, node_operation, plain_edit_of, property_value_of, scene_value_of, selection_of,
    socket_ref,
};
use crate::node_editor::melyth_texture_node_editor::{texture_of_place, texture_tree_of_place};
use crate::node_editor::new_node_press::{
    TexturePlace, new_node_plan, new_texture_node_action, swapped_node_plan, swapped_texture_node_action,
};
use crate::node_editor::node_editor_snapshot::{GeometryNodesContext, NodeEditorKind, TextureTreeKind};
use crate::node_editor::node_value_path::{HeaderField, NodeValuePath, SocketSideWord};
use crate::operations::node_editor_operator::{DroppedDataBlock, GizmoDrag, InsertRequest, NodeEditorOperator};
use crate::view_state::node_editor_place::NodeEditorPlace;

pub struct NodeTranslation {
    pub tree: u64,
    pub detach: Option<PressPlan>,
    pub translate: Option<PressPlan>,
    pub insert: Option<InsertRequest>,
    pub uses_insert_offset: bool,
}

pub struct InsertedOnLink {
    pub node: i32,
    pub previous: i32,
    pub next: i32,
}

pub enum NodeEditorPress {
    Outcome(NodeEditorOutcome),
    Plan(PressPlan),
    PlanThenArea(PressPlan, NodeEditorAreaRequest),
    CreateTree { action: Box<Action>, tool: bool },
    Translate(NodeTranslation),
    DragGizmo(NodeRead),
    SampleBackdrop(FileRead),
}

fn failed() -> NodeEditorPress {
    NodeEditorPress::Outcome(applied_outcome(false))
}

fn area_press(request: NodeEditorAreaRequest) -> NodeEditorPress {
    NodeEditorPress::Outcome(NodeEditorOutcome::Area(request))
}

fn edit_nodes_plan(tree: u64, operation: NodeOperation) -> PressPlan {
    PressPlan::of_action(NodeAction::EditNodes { tree, operation, gesture: None })
}

fn select_nodes_plan(tree: u64, selection: NodeSelection) -> PressPlan {
    PressPlan::of_action(NodeAction::SelectNodes { tree, selection })
}

fn tree_property_plan(tree: u64, property: &str, setting: PropertyValue) -> PressPlan {
    PressPlan::of_action(NodeAction::SetNodeTreeProperty { tree, property: property.to_owned(), setting })
}

fn property_plan(path: &str, written: PropertyValue, gesture: Option<u64>) -> PressPlan {
    let Ok(path) = PropertyPath::parse(path) else { return PressPlan::default() };

    PressPlan::of_action(DataAction::SetProperty { path, value: written, scope: PropertyScope::Active, gesture })
}

#[derive(Clone, Debug)]
enum PreparedNodeAlias {
    Operator(NodeEditorOperator),
    ActiveInterface(OperatorId),
    Item(AliasedItemEdit),
}

type NodeAliasKey = (OperatorId, OperatorChoice);

static PREPARED_NODE_ALIASES: LazyLock<HashMap<NodeAliasKey, PreparedNodeAlias>> = LazyLock::new(prepared_node_aliases);

fn parse_alias_key(published_id: &str) -> Option<NodeAliasKey> {
    let PressedOperation::Operator { operator, choice } = PressedOperation::parsed(published_id)? else {
        return None;
    };

    Some((operator, choice))
}

fn parse_prepared_alias(published_id: &str) -> Option<PreparedNodeAlias> {
    if let Some(melyth_id) = parse_aliased_zone_operator_id(published_id) {
        return NodeEditorOperator::parse(melyth_id).map(PreparedNodeAlias::Operator);
    }
    if let Some(edit) = parse_aliased_interface_edit(published_id) {
        return Some(PreparedNodeAlias::Operator(NodeEditorOperator::EditInterface { edit }));
    }
    if let Some(operator) = OperatorId::from_idname(published_id)
        && ACTIVE_INTERFACE_OPERATOR_IDS.contains(&published_id)
    {
        return Some(PreparedNodeAlias::ActiveInterface(operator));
    }

    parse_aliased_item_edit(published_id).map(PreparedNodeAlias::Item)
}

fn prepared_node_aliases() -> HashMap<NodeAliasKey, PreparedNodeAlias> {
    published_node_operator_ids()
        .iter()
        .filter_map(|published_id| Some((parse_alias_key(published_id)?, parse_prepared_alias(published_id)?)))
        .collect()
}

pub fn resolve_node_editor_operation(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<NodeEditorOperator> {
    let prepared = PREPARED_NODE_ALIASES.get(&(operator, choice.clone()))?;

    match prepared {
        PreparedNodeAlias::Operator(resolved) => Some(resolved.clone()),
        PreparedNodeAlias::ActiveInterface(operator) => active_interface_operator(engine, place, *operator),
        PreparedNodeAlias::Item(aliased) => aliased_item_operator(engine, place, aliased),
    }
}

fn active_interface_operator(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    operator: OperatorId,
) -> Option<NodeEditorOperator> {
    let tree = engine.node_tree(NodeTreeId(place.tree()?))?;
    let active = tree.active_interface_item.clone()?;
    let edit = active_interface_edit_of(operator, &active)?;

    Some(NodeEditorOperator::EditInterface { edit })
}

fn aliased_item_operator(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    aliased: &AliasedItemEdit,
) -> Option<NodeEditorOperator> {
    let tree = engine.node_tree(NodeTreeId(place.tree()?))?;
    let active = tree.active_node?;
    let node = tree.node(active)?;

    if node.idname != aliased.owner_idname {
        return None;
    }

    Some(NodeEditorOperator::EditItems { node: active, list: aliased.list.to_owned(), edit: aliased.edit.clone() })
}

pub fn created_tree_outcome(engine: &dyn SnapshotReads, created: &[u64]) -> NodeEditorOutcome {
    match created.iter().copied().find(|id| engine.node_tree(NodeTreeId(*id)).is_some()) {
        Some(tree) => NodeEditorOutcome::Area(NodeEditorAreaRequest::ShowTree(Some(tree))),
        None => applied_outcome(false),
    }
}

pub fn tool_tree_settings_plan(tree: u64) -> PressPlan {
    let mut plan = PressPlan::default();

    for (property, flag) in [("is_modifier", false), ("is_tool", true), ("fake_user", true)] {
        plan.adopt(tree_property_plan(tree, property, PropertyValue::Boolean(flag)));
    }

    plan
}

fn data_block_press(place: &NodeEditorPlace, operator: &NodeEditorOperator) -> NodeEditorPress {
    let action: Action = match operator {
        NodeEditorOperator::NewDataBlock | NodeEditorOperator::CopyDataBlock if edits_materials(place) => {
            ObjectDataAction::NewMaterial { part: None }.into()
        }
        NodeEditorOperator::UnlinkDataBlock if edits_materials(place) => {
            ObjectDataAction::SetSlotMaterial { part: None, slot: None, material: None }.into()
        }
        NodeEditorOperator::NewDataBlock | NodeEditorOperator::CopyDataBlock if edits_world(place) => {
            MeshDataAction::NewWorld.into()
        }
        NodeEditorOperator::UnlinkDataBlock if edits_world(place) => {
            MeshDataAction::SetSceneWorld { world: None }.into()
        }
        NodeEditorOperator::NewDataBlock if place.kind == NodeEditorKind::TextureNodes => match place.texture_kind {
            TextureTreeKind::Brush => SculptAction::NewBrushTexture { mask: None, paint_mode: None }.into(),
            TextureTreeKind::LineStyle => DataAction::NewLineStyleTexture.into(),
            TextureTreeKind::World => return failed(),
        },
        NodeEditorOperator::NewModifierNodeGroup | NodeEditorOperator::NewDataBlock
            if place.kind == NodeEditorKind::GeometryNodes
                && place.geometry_context == GeometryNodesContext::Modifier =>
        {
            let action = ModifierAction::NewGeometryNodesModifier { part: None }.into();

            return NodeEditorPress::CreateTree { action: Box::new(action), tool: false };
        }
        NodeEditorOperator::NewToolNodeGroup | NodeEditorOperator::NewDataBlock => {
            let tool = matches!(operator, NodeEditorOperator::NewToolNodeGroup)
                || (place.kind == NodeEditorKind::GeometryNodes
                    && place.geometry_context == GeometryNodesContext::Tool);
            let name = tool.then(|| "Tool".to_owned());
            let action = NodeAction::NewNodeTree { tree_type: tree_type_of(place.kind), name }.into();

            return NodeEditorPress::CreateTree { action: Box::new(action), tool };
        }
        NodeEditorOperator::CopyDataBlock => match place.path.first() {
            Some(root) => {
                return NodeEditorPress::CreateTree {
                    action: Box::new(NodeAction::DuplicateNodeTree { tree: *root }.into()),
                    tool: false,
                };
            }
            None => return failed(),
        },
        NodeEditorOperator::UnlinkDataBlock => return area_press(NodeEditorAreaRequest::ShowTree(None)),
        _ => return failed(),
    };

    NodeEditorPress::Plan(PressPlan::of_action(action))
}

fn texture_tree_operator_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    operator: &NodeEditorOperator,
) -> NodeEditorPress {
    let Some(texture) = texture_of_place(engine, place) else { return failed() };

    let (texture, group) = (texture.0, place.path.last().copied());
    let active = texture_tree_of_place(engine, place).and_then(|tree| tree.active).map(|node| node.0);
    let texture_place = TexturePlace { texture, group };
    let action = match operator {
        NodeEditorOperator::AddNew { node, location } => {
            match new_texture_node_action(texture_place, node, location.unwrap_or_default()) {
                Some(action) => action,
                None => return failed(),
            }
        }
        NodeEditorOperator::SwapFor { node } => {
            match active.and_then(|active| swapped_texture_node_action(texture_place, node, vec![active])) {
                Some(action) => action,
                None => return failed(),
            }
        }
        NodeEditorOperator::SelectClick { node, .. } => {
            ProductionAction::TextureNodeActivate { texture, node: node.map(texture_node_number), group }
        }
        NodeEditorOperator::SelectAll { action } if *action == SelectAllAction::Deselect => {
            ProductionAction::TextureNodeActivate { texture, node: None, group }
        }
        NodeEditorOperator::Translate { offset, .. } => match active {
            Some(node) => ProductionAction::TextureNodeMove { texture, nodes: vec![node], offset: *offset, group },
            None => return failed(),
        },
        NodeEditorOperator::Delete | NodeEditorOperator::DeleteReconnect => match active {
            Some(node) => ProductionAction::TextureNodeDelete { texture, nodes: vec![node], group },
            None => return failed(),
        },
        NodeEditorOperator::MuteToggle => match active {
            Some(node) => ProductionAction::TextureNodeMuteToggle { texture, nodes: vec![node], group },
            None => return failed(),
        },
        NodeEditorOperator::Unlink { to } => ProductionAction::TextureNodeUnlink {
            texture,
            node: texture_node_number(to.node),
            socket: texture_socket_index(&to.socket),
            group,
        },
        NodeEditorOperator::Link { from, to, .. } => ProductionAction::TextureNodeLink {
            texture,
            from_node: texture_node_number(from.node),
            from_socket: texture_socket_index(&from.socket),
            to_node: texture_node_number(to.node),
            to_socket: texture_socket_index(&to.socket),
            group,
        },
        _ => return failed(),
    };

    NodeEditorPress::Plan(PressPlan::of_action(action))
}

fn texture_tree_property_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    parsed: &NodeValuePath,
    shown: &ShownValue,
) -> NodeEditorPress {
    let Some(texture) = texture_of_place(engine, place) else { return failed() };

    let (texture, group) = (texture.0, place.path.last().copied());
    let action = match parsed {
        NodeValuePath::Property { node, kind, name } => {
            let Some(setting) = texture_property_value(kind, shown) else { return failed() };

            ProductionAction::TextureNodeSetProperty {
                texture,
                node: texture_node_number(*node),
                property: name.clone(),
                value: setting,
                group,
            }
        }
        NodeValuePath::Socket { node, side, kind, socket } if *side == SocketSideWord::Input => {
            let Some(input_value) = texture_input_value(kind, shown) else { return failed() };

            ProductionAction::TextureNodeSetInput {
                texture,
                node: texture_node_number(*node),
                socket: texture_socket_index(socket),
                value: input_value,
                group,
            }
        }
        _ => return failed(),
    };

    NodeEditorPress::Plan(PressPlan::of_action(action))
}

pub fn insert_on_link_plan(
    engine: &dyn SnapshotReads,
    tree: u64,
    request: &InsertRequest,
) -> (PressPlan, Option<InsertedOnLink>) {
    let operation = NodeOperation::InsertOnHighlightedLink { view: request.view, attaches: request.attaches };
    let plan = edit_nodes_plan(tree, operation);
    let Some(found) = engine.node_tree(NodeTreeId(tree)) else { return (plan, None) };

    let joined = engine.link_to_insert_on(NodeTreeId(tree), request.view, request.attaches);
    let mut selected = found.nodes.iter().filter(|node| node.selected);
    let node = selected.next().filter(|_| selected.next().is_none()).map(|node| node.identifier);
    let inserted = node.zip(joined).map(|(node, joined)| InsertedOnLink {
        node,
        previous: joined.from_node,
        next: joined.to_node,
    });

    (plan, inserted)
}

pub fn insert_offset_plan(tree: u64, inserted: &InsertedOnLink, rightwards: bool) -> PressPlan {
    edit_nodes_plan(
        tree,
        NodeOperation::InsertOffset {
            node: inserted.node,
            previous: inserted.previous,
            next: inserted.next,
            rightwards,
        },
    )
}

pub fn node_locations_x(engine: &dyn SnapshotReads, tree: u64) -> BTreeMap<i32, f32> {
    engine
        .node_tree(NodeTreeId(tree))
        .map(|found| found.nodes.iter().map(|node| (node.identifier, node.location[0])).collect())
        .unwrap_or_default()
}

pub fn moved_offsets(before: &BTreeMap<i32, f32>, after: &BTreeMap<i32, f32>) -> Vec<(i32, f32)> {
    after
        .iter()
        .filter_map(|(moved, x)| {
            let by = x - before.get(moved).copied()?;

            (by != 0.0).then_some((*moved, by))
        })
        .collect()
}

fn drag_gizmo_press(place: &NodeEditorPlace, drag: &GizmoDrag) -> NodeEditorPress {
    let Some(handle) = named_variant(&drag.handle) else { return failed() };

    NodeEditorPress::DragGizmo(NodeRead::CompositorBackdropDrag {
        tree: place.tree(),
        node: drag.node,
        handle,
        start: drag.start,
        end: drag.end,
        shift_held: drag.shift_held,
        backdrop: CompositorBackdropView { zoom: drag.backdrop_zoom, offset: drag.backdrop_offset },
    })
}

fn sample_backdrop_press(engine: &dyn SnapshotReads, pixel: [i64; 2]) -> NodeEditorPress {
    let image =
        engine.images().into_iter().find(|image| image.image_type == ImageType::Compositing).map(|image| image.id.0);
    let (Some(image), Ok(x), Ok(y)) = (image, u32::try_from(pixel[0]), u32::try_from(pixel[1])) else {
        return failed();
    };

    NodeEditorPress::SampleBackdrop(FileRead::SampleImage { image, x, y, size: ONE_PIXEL })
}

fn default_group_width_plan(engine: &dyn SnapshotReads, tree: u64) -> PressPlan {
    let width = engine
        .node_tree(NodeTreeId(tree))
        .and_then(|found| found.active_node.and_then(|active| found.node(active)))
        .filter(|node| node.group == Some(NodeTreeId(tree)))
        .map(|node| node.width);
    let Some(width) = width else { return PressPlan::default() };

    tree_property_plan(tree, "default_group_node_width", PropertyValue::Float(f64::from(width)))
}

fn tree_operator_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    tree: u64,
    operator: &NodeEditorOperator,
) -> NodeEditorPress {
    if place.kind == NodeEditorKind::TextureNodes {
        return texture_tree_operator_press(engine, place, operator);
    }
    if let Some(selection) = selection_of(operator) {
        return NodeEditorPress::Plan(select_nodes_plan(tree, selection));
    }
    if let Some(operation) = plain_edit_of(operator, place) {
        return NodeEditorPress::Plan(edit_nodes_plan(tree, operation));
    }

    let plan = match operator {
        NodeEditorOperator::Translate { offset, snap, detach_links, insert } => {
            return NodeEditorPress::Translate(NodeTranslation {
                tree,
                detach: detach_links.then(|| edit_nodes_plan(tree, NodeOperation::DetachLinks)),
                translate: (*offset != [0.0, 0.0]).then(|| {
                    edit_nodes_plan(
                        tree,
                        NodeOperation::Translate { offset: *offset, attach_to_frames: true, snap: *snap },
                    )
                }),
                insert: *insert,
                uses_insert_offset: place.options.uses_insert_offset,
            });
        }
        NodeEditorOperator::Link { from, to, picked_up } => {
            let mut plan = PressPlan::default();

            if let Some(picked) = picked_up {
                plan.adopt(edit_nodes_plan(tree, NodeOperation::Unlink { to: socket_ref(picked) }));
            }

            plan.adopt(edit_nodes_plan(
                tree,
                NodeOperation::Link { from: socket_ref(from), to: socket_ref(to), replace: true },
            ));

            plan.in_one_undo_step()
        }
        NodeEditorOperator::CutNodes => {
            let mut plan = edit_nodes_plan(tree, NodeOperation::Copy);

            plan.adopt(edit_nodes_plan(tree, NodeOperation::DeleteReconnect));

            plan.in_one_undo_step()
        }
        NodeEditorOperator::CollapseHideUnused => edit_nodes_plan(tree, NodeOperation::CollapseHideUnused),
        NodeEditorOperator::JoinNamed => {
            return NodeEditorPress::PlanThenArea(
                edit_nodes_plan(tree, NodeOperation::Join),
                NodeEditorAreaRequest::OpenMenu(RENAME_POPUP.to_owned()),
            );
        }
        NodeEditorOperator::CollapseToggle { node } => select_then_edit_plan(tree, *node, NodeOperation::Collapse),
        NodeEditorOperator::PreviewToggleOf { node } => {
            select_then_edit_plan(tree, *node, NodeOperation::TogglePreview)
        }
        NodeEditorOperator::EditInterface { edit } => {
            PressPlan::of_action(NodeAction::EditNodeInterface { tree, operation: interface_operation(edit) })
        }
        NodeEditorOperator::UpdateScript { node } => {
            PressPlan::of_action(NodeAction::UpdateScriptNode { tree, node: *node })
        }
        NodeEditorOperator::DefaultGroupWidthSet => default_group_width_plan(engine, tree),
        NodeEditorOperator::AddNew { node, location } => new_node_plan(tree, node, location.unwrap_or_default()),
        NodeEditorOperator::SwapFor { node } => swapped_node_plan(tree, node),
        NodeEditorOperator::AddGroupAsset { asset, location } => {
            PressPlan::of_action(NodeAction::AddNodeGroupAsset { tree, asset: asset.clone(), location: *location })
        }
        NodeEditorOperator::AddDataBlock { block, location } => PressPlan::of_action(NodeAction::AddDataBlockNode {
            tree,
            location: *location,
            added: match *block {
                DroppedDataBlock::Object(object) => AddedNodeSubject::Object { object },
                DroppedDataBlock::Collection(collection) => AddedNodeSubject::Collection { collection },
                DroppedDataBlock::Material(material) => AddedNodeSubject::Material { material },
            },
        }),
        NodeEditorOperator::AddGroupInputNode { location, shown_sockets } => edit_nodes_plan(
            tree,
            NodeOperation::AddGroupInputNode { location: *location, shown_sockets: shown_sockets.clone() },
        ),
        NodeEditorOperator::AddImportNodes { paths, location } => {
            edit_nodes_plan(tree, NodeOperation::AddImportNodes { paths: paths.clone(), location: *location })
        }
        NodeEditorOperator::AddImageFiles { paths, location } => PressPlan::of_action(NodeAction::AddImageNodes {
            tree,
            paths: paths.clone(),
            location: *location,
            shader_owner: if edits_world(place) { ShaderOwner::World } else { ShaderOwner::Material },
        }),
        NodeEditorOperator::DragGizmo(drag) => return drag_gizmo_press(place, drag),
        _ => return failed(),
    };

    NodeEditorPress::Plan(plan)
}

fn select_then_edit_plan(tree: u64, node: i32, operation: NodeOperation) -> PressPlan {
    let mut plan = select_nodes_plan(tree, clicked_node(node));

    plan.adopt(edit_nodes_plan(tree, operation));

    plan.in_one_undo_step()
}

pub fn node_editor_operator_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    operator: &NodeEditorOperator,
) -> NodeEditorPress {
    match operator {
        NodeEditorOperator::EnterGroup { group, node } => {
            area_press(NodeEditorAreaRequest::EnterGroup { group: *group, node: *node })
        }
        NodeEditorOperator::ExitGroup => area_press(NodeEditorAreaRequest::ExitGroup),
        NodeEditorOperator::TogglePin => area_press(NodeEditorAreaRequest::TogglePin),
        NodeEditorOperator::OpenMenu { menu } => area_press(NodeEditorAreaRequest::OpenMenu(menu.clone())),
        NodeEditorOperator::RenderChanged => {
            area_press(NodeEditorAreaRequest::RunAppOperator(PressedOperation::of_operator(OperatorId::RENDER_RENDER)))
        }
        NodeEditorOperator::ReadViewLayers => {
            NodeEditorPress::Plan(PressPlan::of_action(InterfaceAction::ReadViewLayers))
        }
        NodeEditorOperator::Annotate { action } => NodeEditorPress::Plan(PressPlan::of_action(action.as_ref().clone())),
        NodeEditorOperator::SampleBackdrop { pixel } => sample_backdrop_press(engine, *pixel),
        NodeEditorOperator::NewDataBlock | NodeEditorOperator::CopyDataBlock | NodeEditorOperator::UnlinkDataBlock => {
            data_block_press(place, operator)
        }
        _ if place.kind == NodeEditorKind::TextureNodes => texture_tree_operator_press(engine, place, operator),
        _ => match place.tree() {
            Some(tree) => tree_operator_press(engine, place, tree, operator),
            None => failed(),
        },
    }
}

fn header_owner_path(engine: &dyn SnapshotReads, place: &NodeEditorPlace) -> Option<String> {
    if edits_materials(place) {
        let material = active_material_of(engine)?;

        return Some(format!("materials[\"{}\"]", quoted_name(&material.name)));
    }
    if edits_world(place) {
        return engine.scene_world().map(|world| format!("worlds[\"{}\"]", quoted_name(&world.name)));
    }

    None
}

fn owned_setting_plan(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    (owner_property, tree_property): (&str, &str),
    written: PropertyValue,
) -> PressPlan {
    match (header_owner_path(engine, place), place.path.first().copied()) {
        (Some(path), _) => property_plan(&format!("{path}.{owner_property}"), written, None),
        (None, Some(root)) => tree_property_plan(root, tree_property, written),
        (None, None) => PressPlan::default(),
    }
}

fn header_field_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    field: HeaderField,
    shown: &ShownValue,
) -> NodeEditorPress {
    let plan = match (field, shown) {
        (HeaderField::NodeTree, _) if edits_materials(place) => {
            PressPlan::of_action(ObjectDataAction::SetSlotMaterial {
                part: None,
                slot: None,
                material: reference_id(shown),
            })
        }
        (HeaderField::NodeTree, _) if edits_world(place) => {
            PressPlan::of_action(MeshDataAction::SetSceneWorld { world: reference_id(shown) })
        }
        (HeaderField::NodeTree, _) => return area_press(NodeEditorAreaRequest::ShowTree(reference_id(shown))),
        (HeaderField::DataBlockName, ShownValue::Text(name)) => {
            owned_setting_plan(engine, place, ("name", "name"), PropertyValue::Text(name.clone()))
        }
        (HeaderField::DataBlockFakeUser, ShownValue::Flag(flag)) => {
            owned_setting_plan(engine, place, ("use_fake_user", "fake_user"), PropertyValue::Boolean(*flag))
        }
        (HeaderField::MaterialSlot, ShownValue::Choice(slot)) => match slot.parse::<usize>() {
            Ok(slot) => PressPlan::of_action(ObjectDataAction::SetActiveMaterialSlot { part: None, slot }),
            Err(_) => return failed(),
        },
        (HeaderField::LineStyleUseNodes, ShownValue::Flag(flag)) => {
            property_plan(LINE_STYLE_USE_NODES, PropertyValue::Boolean(*flag), None)
        }
        (HeaderField::TextureKind, ShownValue::Choice(choice)) => {
            let kind = match choice.as_str() {
                "BRUSH" => TextureTreeKind::Brush,
                "LINESTYLE" => TextureTreeKind::LineStyle,
                _ => TextureTreeKind::World,
            };

            return area_press(NodeEditorAreaRequest::SetTextureKind(kind));
        }
        (HeaderField::TextureUseNodes, ShownValue::Flag(flag)) => {
            let Some(texture) = texture_of_place(engine, place) else { return failed() };

            PressPlan::of_action(ProductionAction::TextureUseNodes { texture: texture.0, use_nodes: *flag })
        }
        (HeaderField::ShaderKind, ShownValue::Choice(choice)) => {
            let kind = match choice.as_str() {
                "WORLD" => ShaderTreeKind::World,
                "LINESTYLE" => ShaderTreeKind::LineStyle,
                _ => ShaderTreeKind::Object,
            };

            return area_press(NodeEditorAreaRequest::SetShaderKind(kind));
        }
        (HeaderField::GeometryContext, ShownValue::Choice(choice)) => {
            let context = if choice == "TOOL" { GeometryNodesContext::Tool } else { GeometryNodesContext::Modifier };

            return area_press(NodeEditorAreaRequest::SetGeometryContext(context));
        }
        _ => return failed(),
    };

    NodeEditorPress::Plan(plan)
}

fn header_colour_of(engine: &dyn SnapshotReads, tree: u64, node: i32) -> Option<[f32; 3]> {
    engine.node_header_color(NodeTreeId(tree), node)
}

pub fn node_editor_property_press(
    engine: &dyn SnapshotReads,
    place: &NodeEditorPlace,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> NodeEditorPress {
    let Some(parsed) = NodeValuePath::parse(path) else { return failed() };

    match &parsed {
        NodeValuePath::Header(field) => return header_field_press(engine, place, *field, shown),
        NodeValuePath::Scene { path } => {
            let Some(written) = scene_value_of(shown) else { return failed() };

            return NodeEditorPress::Plan(property_plan(path, written, gesture));
        }
        _ => {}
    }

    if place.kind == NodeEditorKind::TextureNodes {
        return texture_tree_property_press(engine, place, &parsed, shown);
    }

    let Some(tree) = place.tree() else { return failed() };

    let plan = match &parsed {
        NodeValuePath::Group { kind, property } => match property_value_of(kind, shown) {
            Some(setting) => tree_property_plan(tree, property, setting),
            None => return failed(),
        },
        NodeValuePath::Interface { .. } => match interface_setting_of(&parsed, shown) {
            Some(operation) => PressPlan::of_action(NodeAction::EditNodeInterface { tree, operation }),
            None => return failed(),
        },
        NodeValuePath::UseCustomColour { node } if *shown == ShownValue::Flag(true) => {
            match header_colour_of(engine, tree, *node) {
                Some(colour) => edit_nodes_plan(tree, NodeOperation::SetColor { node: *node, color: Some(colour) }),
                None => return failed(),
            }
        }
        _ => match node_operation(&parsed, shown) {
            Some(operation) => PressPlan::of_action(NodeAction::EditNodes { tree, operation, gesture }),
            None => return failed(),
        },
    };

    NodeEditorPress::Plan(plan)
}
