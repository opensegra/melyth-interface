use crate::node_editor::backdrop_snapshot::{
    BackdropSnapshot, CompositorGizmoShape, GizmoCage, GizmoCross, GizmoHandleArea,
};
use crate::node_editor::group_snapshot::{
    CompositorSettings, FileOutputRow, FileOutputSnapshot, GroupSnapshot, InterfaceEntry, ItemList, ListedItem,
};
use crate::node_editor::node_editor_snapshot::{
    DataBlockTemplate, DrawnLink, DrawnNode, DrawnSocket, GeometryNodesContext, ListedBlock, NodeEditorKind,
    NodeEditorSnapshot, NodeHeaderSnapshot, NodeShape, PathCrumb, ReferenceChoices, SlotMenu, TreeRect, WarningLevel,
    ZoneShape,
};
use crate::node_editor::node_row_snapshot::{
    DrawnRow, GizmoMark, ReferenceKind, RowChoice, RowSetting, ShownNodeRowKind, VectorKind,
};
use crate::view_state::node_editor_place::NodeEditorPlace;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_action_values::grease_pencil::image::data::ImageType;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::driver::node_socket::SocketShape as DrawnSocketShape;
use melyth_action_values::rigging::driver::node_socket::SocketShape;
use melyth_action_values::rigging::driver::node_socket::SocketValue;
use melyth_action_values::rigging::material_data::MaterialLink;
use melyth_action_values::rigging::node_tree::data::NodeTreeType;
use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_document_tools::material_owner_project_part_record::PartRules;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::PictureId;
use melyth_nodes_core::node_editor_display::drawn_tree::{
    DrawnGizmoMark, DrawnItemList, DrawnTreeLink, DrawnTreeNode, DrawnTreeRow, DrawnTreeSocket, DrawnZone, TreeDrawing,
};
use melyth_action_values::node_editor::node_warnings::{NodeWarning, WarningKind};
use melyth_engine_session::compositor_gizmo_shown::CompositorGizmoView;
use melyth_operators::compositor_gizmo_engine::CompositorGizmoReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_element_core::node_editing::node_tree_drawing_reads::NodeTreeDrawingReads;
use melyth_action_values::document::preview_subject::PreviewSubject;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

use crate::node_editor::melyth_texture_node_editor::{
    texture_data_block, texture_node_drawing, texture_notice, texture_use_nodes,
};
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorGizmoSurface;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_operators::session_preset_core::file_output_settings_view::FormatRow;
use melyth_operators::session_preset_core::file_output_settings_view::file_output_settings;

const VECTOR_SHOWN_COMPONENTS: usize = 3;
const FIRST_UDIM_TILE: i32 = 1001;
const LINE_STYLE_USE_NODES: &str = "scene.view_layer.freestyle_settings.linesets.active.linestyle.use_nodes";
const ACTIVE_OBJECT_TYPE: &str = "object.type";
const WORLD_FINITE_VOLUME: &str = "scene.world.use_eevee_finite_volume";
const PICTURE_SEED: u64 = 0xcbf2_9ce4_8422_2325;
const PICTURE_PRIME: u64 = 0x0100_0000_01b3;

#[derive(Clone, Debug, PartialEq)]
pub enum NodePictureSource {
    NodePreview { subject: PreviewSubject, side: u32 },
    ViewerImage { image: u64, tile: i32, channels: String },
}

fn picture_id_of(key: &str) -> PictureId {
    PictureId(key.bytes().fold(PICTURE_SEED, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(PICTURE_PRIME)))
}

impl NodePictureSource {
    pub fn picture_id(&self) -> PictureId {
        match self {
            Self::NodePreview { subject, side } => picture_id_of(&format!("preview/{subject:?}/{side}")),
            Self::ViewerImage { image, tile, channels } => picture_id_of(&format!("viewer/{image}@{tile}/{channels}")),
        }
    }
}

pub fn tree_type_of(kind: NodeEditorKind) -> NodeTreeType {
    match kind {
        NodeEditorKind::Shader => NodeTreeType::Shader,
        NodeEditorKind::GeometryNodes => NodeTreeType::Geometry,
        NodeEditorKind::Compositor => NodeTreeType::Compositor,
        NodeEditorKind::TextureNodes => NodeTreeType::Texture,
    }
}

pub fn edits_materials(place: &NodeEditorPlace) -> bool {
    place.kind == NodeEditorKind::Shader && place.shader_kind == ShaderTreeKind::Object
}

pub fn edits_world(place: &NodeEditorPlace) -> bool {
    place.kind == NodeEditorKind::Shader && place.shader_kind == ShaderTreeKind::World
}

pub fn read_property(engine: &EngineSnapshot, path: &str) -> Option<PropertyValue> {
    use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;

    let parsed = PropertyPath::parse(path).ok()?;

    engine.property(&parsed).ok()?.value
}

pub fn followed_node_tree(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<u64> {
    let project = engine.project();
    let active = project.selection().active.and_then(|part| project.part(part));

    match place.kind {
        NodeEditorKind::Shader if place.shader_kind == ShaderTreeKind::Object => {
            let material = active.and_then(|part| project.active_material(part))?;

            project.material(material).map(|found| found.node_tree.0)
        }
        NodeEditorKind::Shader if place.shader_kind == ShaderTreeKind::World => {
            project.scene_world().map(|world| world.node_tree.0)
        }
        NodeEditorKind::GeometryNodes if place.geometry_context == GeometryNodesContext::Modifier => active
            .and_then(|part| part.modifiers.iter().find(|modifier| modifier.is_active && modifier.node_group.is_some()))
            .and_then(|modifier| modifier.node_group)
            .map(|tree| tree.0),
        NodeEditorKind::Compositor => project.active_scene()?.compositing_node_group.map(|tree| tree.0),
        _ => None,
    }
}

fn shape_of(shape: DrawnSocketShape) -> SocketShape {
    match shape {
        DrawnSocketShape::Diamond => SocketShape::Diamond,
        DrawnSocketShape::DiamondDot => SocketShape::DiamondDot,
        DrawnSocketShape::Line => SocketShape::Line,
        DrawnSocketShape::List => SocketShape::List,
        DrawnSocketShape::VolumeGrid => SocketShape::VolumeGrid,
        DrawnSocketShape::Circle => SocketShape::Circle,
    }
}

fn reference_kind_of(socket_type: Option<&str>, property: Option<&str>) -> ReferenceKind {
    match (socket_type, property) {
        (Some("MATERIAL"), _) | (_, Some("material")) => ReferenceKind::Material,
        (Some("OBJECT"), _) | (_, Some("object")) => ReferenceKind::Object,
        (Some("COLLECTION"), _) | (_, Some("collection")) => ReferenceKind::Collection,
        (_, Some("node_tree") | Some("group")) => ReferenceKind::NodeTree,
        (_, Some("texture")) => ReferenceKind::Texture,
        _ => ReferenceKind::Image,
    }
}

fn setting_of(setting: &SocketValue, socket_type: Option<&str>, property: Option<&str>) -> RowSetting {
    let reals = |numbers: &[f32]| numbers.iter().copied().map(f64::from).collect::<Vec<f64>>();
    let reference = |id: Option<u64>| RowSetting::Reference { kind: reference_kind_of(socket_type, property), id };

    match setting {
        SocketValue::Float(number) => RowSetting::Real(f64::from(*number)),
        SocketValue::Int(number) => RowSetting::Whole(i64::from(*number)),
        SocketValue::Boolean(flag) => RowSetting::Flag(*flag),
        SocketValue::Vector(numbers) => {
            RowSetting::Reals { numbers: reals(&numbers[..VECTOR_SHOWN_COMPONENTS]), kind: VectorKind::Vector }
        }
        SocketValue::Rotation(numbers) => RowSetting::Reals { numbers: reals(numbers), kind: VectorKind::Rotation },
        SocketValue::IntVector(numbers) => {
            RowSetting::Reals { numbers: numbers.iter().copied().map(f64::from).collect(), kind: VectorKind::Whole }
        }
        SocketValue::Rgba(numbers) => RowSetting::Colour(*numbers),
        SocketValue::String(text) => RowSetting::Text(text.clone()),
        SocketValue::Menu(choice) => RowSetting::Choice(choice.clone()),
        SocketValue::Object(part) => reference(part.map(|found| found.0)),
        SocketValue::Collection(collection) => reference(collection.map(|found| found.0)),
        SocketValue::DataBlock(id) => reference(*id),
        SocketValue::None => RowSetting::Absent,
    }
}

fn row_of(row: &DrawnTreeRow, sockets: &[DrawnSocket]) -> DrawnRow {
    let socket = row.socket.as_deref();
    let property = row.property.as_deref();
    let socket_type = socket.and_then(|identifier| {
        sockets
            .iter()
            .find(|candidate| candidate.identifier == identifier && candidate.is_input == row.is_input)
            .map(|candidate| candidate.socket_type.as_str())
    });
    let kind = match (row.kind, socket, property) {
        ("socket", Some(socket), _) => ShownNodeRowKind::Socket { socket: socket.to_owned(), is_input: row.is_input },
        ("property", _, Some(name)) if !name.is_empty() => ShownNodeRowKind::Property { name: name.to_owned() },
        ("panel", _, _) => {
            ShownNodeRowKind::Panel { panel: row.panel.clone().unwrap_or_default(), expanded: !row.default_closed }
        }
        ("label", _, _) => ShownNodeRowKind::Label,
        _ => ShownNodeRowKind::Widget,
    };
    let gizmo = row.gizmo.map(|mark| match mark {
        DrawnGizmoMark::Pin => GizmoMark::Pin,
        DrawnGizmoMark::Icon => GizmoMark::Icon,
    });

    DrawnRow {
        kind,
        top: row.top,
        height: row.height,
        title: row.title.clone(),
        setting: row.setting.as_ref().map_or(RowSetting::Absent, |setting| setting_of(setting, socket_type, property)),
        subtype: row.subtype.clone(),
        choices: row
            .choices
            .iter()
            .map(|choice| RowChoice { identifier: choice.identifier.clone(), name: choice.name.clone() })
            .collect(),
        minimum: row.minimum,
        maximum: row.maximum,
        inactive: row.inactive,
        gizmo,
        pinned: row.pinned,
    }
}

fn socket_of(socket: &DrawnTreeSocket) -> DrawnSocket {
    DrawnSocket {
        identifier: socket.identifier.clone(),
        name: socket.name.clone(),
        is_input: socket.is_input,
        socket_type: socket.socket_type.clone(),
        shape: shape_of(socket.shape),
        tree_point: socket.position,
        linked: socket.is_linked,
        multi_input: socket.is_multi_input,
        link_count: socket.link_count,
    }
}

fn rows_in(listed: &[DrawnTreeRow], sockets: &[DrawnSocket]) -> Vec<DrawnRow> {
    listed.iter().map(|row| row_of(row, sockets)).collect()
}

fn item_list_of(list: &DrawnItemList) -> ItemList {
    ItemList {
        key: list.key.to_owned(),
        title: list.title.to_owned(),
        items: list
            .items
            .iter()
            .map(|entry| ListedItem { name: entry.name.clone(), socket_type: entry.socket_type.clone() })
            .collect(),
        active_index: list.active_index,
        active_rows: rows_in(&list.active_rows, &[]),
        adds_only: list.adds_only,
    }
}

fn worst_warning_of(warnings: &[NodeWarning]) -> Option<WarningLevel> {
    let worst = warnings.iter().map(|warning| warning.kind).min()?;

    Some(match worst {
        WarningKind::Error => WarningLevel::Error,
        WarningKind::Warning => WarningLevel::Warning,
        WarningKind::Info => WarningLevel::Info,
    })
}

fn node_of(node: &DrawnTreeNode) -> DrawnNode {
    let sockets: Vec<DrawnSocket> = node.sockets.iter().map(socket_of).collect();
    let shape = match node.kind {
        "frame" => NodeShape::Frame,
        "reroute" => NodeShape::Reroute,
        _ => NodeShape::Node,
    };
    let [red, green, blue] = node.header_color;

    DrawnNode {
        identifier: node.identifier,
        name: node.name.clone(),
        label: node.label.clone(),
        title: node.title.clone(),
        shape,
        rect: TreeRect { left: node.rect[0], top: node.rect[1], width: node.rect[2], height: node.rect[3] },
        header_colour: Rgba::new(red, green, blue, 1.0),
        custom_colour: node.custom_color.map(|[red, green, blue]| Rgba::new(red, green, blue, 1.0)),
        selected: node.selected,
        active: node.active,
        muted: node.muted,
        collapsed: node.collapsed,
        group: node.group,
        viewer_active: node.viewer_state.map(|state| state == "active"),
        syncs_sockets: !node.sidebar_operations.is_empty(),
        sync_description: node.sync_description.clone(),
        warnings: node
            .warnings
            .iter()
            .map(|warning| warning.message.clone())
            .filter(|message| !message.is_empty())
            .collect(),
        worst_warning: worst_warning_of(&node.warnings),
        rows: rows_in(&node.rows, &sockets),
        sidebar_rows: rows_in(&node.properties, &sockets),
        idname: node.idname.clone(),
        show_options: node.show_options,
        show_preview: node.show_preview,
        preview: None,
        timing_ms: node.timing_ms,
        named_attributes: node.named_attributes.clone(),
        auto_label: node.auto_label.clone(),
        warning_propagation: node.warning_propagation.clone(),
        item_lists: node.item_lists.iter().map(item_list_of).collect(),
        file_output: None,
        sockets,
    }
}

fn link_of(link: &DrawnTreeLink) -> DrawnLink {
    DrawnLink {
        from_node: link.from_node,
        from_socket: link.from_socket.clone(),
        to_node: link.to_node,
        to_socket: link.to_socket.clone(),
        from: link.from,
        to: link.to,
        from_type: link.from_type.clone(),
        to_type: link.to_type.clone(),
        muted: link.muted,
        valid: link.valid,
        highlighted: link.highlighted,
        field: link.field,
    }
}

fn zone_of(zone: &DrawnZone) -> ZoneShape {
    let [red, green, blue, share] = zone.color;

    ZoneShape { outline: zone.outline.clone(), colour: Rgba::new(red, green, blue, share), invalid: zone.is_invalid }
}

fn group_of(drawing: &TreeDrawing, tree_type: NodeTreeType) -> GroupSnapshot {
    GroupSnapshot {
        name: drawing.name.clone(),
        description: drawing.description.clone(),
        color_tag: drawing.color_tag.clone(),
        color_tag_choices: drawing
            .color_tag_choices
            .iter()
            .map(|choice| RowChoice { identifier: choice.identifier.clone(), name: choice.name.clone() })
            .collect(),
        default_node_width: f64::from(drawing.default_group_node_width),
        shows_manage_panel: drawing.show_modifier_manage_panel,
        is_modifier: drawing.is_modifier,
        is_tool: drawing.is_tool,
        is_geometry: tree_type == NodeTreeType::Geometry,
        interface: drawing
            .interface
            .iter()
            .map(|entry| InterfaceEntry {
                identifier: entry.identifier.clone(),
                is_panel: entry.kind == "panel",
                name: entry.name.clone(),
                depth: entry.depth,
                is_input: entry.is_input,
                socket_type: entry.socket_type.clone(),
                settings: rows_in(&entry.settings, &[]),
            })
            .collect(),
        active_item: drawing.active_interface_item.clone(),
    }
}

fn block(id: u64, name: &str, fake_user: bool) -> ListedBlock {
    ListedBlock { id, name: name.to_owned(), fake_user }
}

fn reference_choices(engine: &EngineSnapshot) -> ReferenceChoices {
    let project = engine.project();

    ReferenceChoices {
        objects: project.every_part().map(|part| block(part.id.0, &part.name, false)).collect(),
        collections: project
            .collections()
            .iter()
            .map(|collection| block(collection.id.0, &collection.name, false))
            .collect(),
        materials: project
            .materials()
            .iter()
            .map(|material| block(material.id.0, &material.name, material.fake_user))
            .collect(),
        images: project.images().iter().map(|image| block(image.id.0, &image.name, image.fake_user)).collect(),
        node_trees: project
            .node_trees()
            .iter()
            .filter(|tree| !tree.embedded)
            .map(|tree| block(tree.id.0, &tree.name, tree.fake_user))
            .collect(),
        worlds: project.worlds().iter().map(|world| block(world.id.0, &world.name, world.fake_user)).collect(),
        textures: project.textures().iter().map(|texture| block(texture.id.0, &texture.name, false)).collect(),
    }
}

fn data_block_of(
    engine: &EngineSnapshot,
    place: &NodeEditorPlace,
    references: &ReferenceChoices,
) -> Option<DataBlockTemplate> {
    let project = engine.project();
    let active = project.selection().active.and_then(|part| project.part(part));
    if edits_materials(place) {
        let holds_materials = active.is_some_and(|part| part.material_owner().is_some());
        let current = active
            .and_then(|part| project.active_material(part))
            .and_then(|material| project.material(material))
            .map(|material| block(material.id.0, &material.name, material.fake_user));

        return holds_materials.then(|| DataBlockTemplate {
            kind: ReferenceKind::Material,
            current,
            candidates: references.materials.clone().into_vec(),
            new_arrives: None,
            locked: place.pinned,
        });
    }
    if edits_world(place) {
        let current = project.scene_world().map(|world| block(world.id.0, &world.name, world.fake_user));

        return Some(DataBlockTemplate {
            kind: ReferenceKind::World,
            current,
            candidates: references.worlds.clone().into_vec(),
            new_arrives: None,
            locked: place.pinned,
        });
    }
    if place.kind == NodeEditorKind::TextureNodes {
        return Some(texture_data_block(engine, place));
    }
    if place.kind == NodeEditorKind::Shader {
        return None;
    }

    let tree_type = tree_type_of(place.kind);
    let listed: Store<ListedBlock> = project
        .node_trees()
        .iter()
        .filter(|tree| tree.tree_type == tree_type && !tree.embedded)
        .map(|tree| block(tree.id.0, &tree.name, tree.fake_user))
        .collect();

    Some(DataBlockTemplate {
        kind: ReferenceKind::NodeTree,
        current: place.path.first().and_then(|root| listed.by_id(*root)).cloned(),
        candidates: listed.into_vec(),
        new_arrives: None,
        locked: false,
    })
}

fn header_of(engine: &EngineSnapshot, place: &NodeEditorPlace, references: &ReferenceChoices) -> NodeHeaderSnapshot {
    let line_style_use_nodes = (place.kind == NodeEditorKind::Shader && place.shader_kind == ShaderTreeKind::LineStyle)
        .then(|| read_property(engine, LINE_STYLE_USE_NODES))
        .flatten()
        .and_then(|found| match found {
            PropertyValue::Boolean(flag) => Some(flag),
            _ => None,
        });
    let texture_tree_use_nodes =
        (place.kind == NodeEditorKind::TextureNodes).then(|| texture_use_nodes(engine, place)).flatten();
    let data_block = data_block_of(engine, place, references);
    let project = engine.project();
    let active = project.selection().active.and_then(|part| project.part(part));
    let holds_materials = active.is_some_and(|part| part.material_owner().is_some());
    let slots = (edits_materials(place) && holds_materials).then(|| {
        let (count, active_slot) =
            active.map(|part| (part.material_slots.len(), part.active_material_index)).unwrap_or_default();
        let names = (0..count)
            .map(|slot| {
                active
                    .and_then(|found| project.slot_material(found, slot))
                    .and_then(|material| project.material(material))
                    .map(|material| material.name.clone())
                    .unwrap_or_default()
            })
            .collect();

        SlotMenu { active: active_slot, names }
    });

    NodeHeaderSnapshot {
        shows_menus: place.kind != NodeEditorKind::Shader || active.is_some(),
        shader_kind: place.shader_kind,
        geometry_context: place.geometry_context,
        texture_kind: place.texture_kind,
        texture_use_nodes: texture_tree_use_nodes,
        slots,
        data_block,
        shows_pin: !(place.kind == NodeEditorKind::GeometryNodes
            && place.geometry_context == GeometryNodesContext::Tool),
        pinned: place.pinned,
        inside_group: place.path.len() > 1,
        line_style_use_nodes,
        object_type: match read_property(engine, ACTIVE_OBJECT_TYPE) {
            Some(PropertyValue::Choice(object_type)) => Some(object_type),
            _ => None,
        },
        world_converts_volume: matches!(read_property(engine, WORLD_FINITE_VOLUME), Some(PropertyValue::Boolean(true))),
    }
}

fn crumb(title: &str, icon: &str) -> PathCrumb {
    PathCrumb { title: title.to_owned(), icon: icon.to_owned() }
}

fn object_data_crumb(engine: &EngineSnapshot, kind: ObjectKind, mesh: Option<MeshId>) -> Option<PathCrumb> {
    let project = engine.project();
    let (title, icon) = match kind {
        ObjectKind::Mesh => (&project.mesh(mesh?)?.name, "MESH_DATA"),
        ObjectKind::Curve { data: block } => (&project.curve(block)?.name, "CURVE_DATA"),
        ObjectKind::Surface { data: block } => (&project.curve(block)?.name, "SURFACE_DATA"),
        ObjectKind::Text { data: block } => (&project.curve(block)?.name, "FONT_DATA"),
        ObjectKind::Metaball { data: block } => (&project.metaball(block)?.name, "META_DATA"),
        ObjectKind::PointCloud { data: block } => (&project.point_clouds().by_id(block)?.name, "POINTCLOUD_DATA"),
        ObjectKind::HairCurves { data: block } => (&project.hair_curves().by_id(block)?.name, "CURVES_DATA"),
        ObjectKind::Volume { data: block } => (&project.volume(block)?.name, "VOLUME_DATA"),
        _ => return None,
    };

    Some(crumb(title, icon))
}

fn owner_crumbs(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Vec<PathCrumb> {
    let project = engine.project();
    let scene_owned = place.kind == NodeEditorKind::Compositor
        || (place.kind == NodeEditorKind::Shader && place.shader_kind != ShaderTreeKind::Object);
    if scene_owned {
        return vec![crumb(project.active_scene_name(), "SCENE_DATA")];
    }

    let Some(part) = project.selection().active.and_then(|part| project.part(part)) else { return Vec::new() };

    match place.kind {
        NodeEditorKind::Shader => {
            let linked_to_data =
                part.material_slots.get(part.active_material_index).is_some_and(|slot| slot.link == MaterialLink::Data);
            let data_crumb = linked_to_data.then(|| object_data_crumb(engine, part.kind, part.mesh)).flatten();

            std::iter::once(crumb(&part.name, "OBJECT_DATA")).chain(data_crumb).collect()
        }
        NodeEditorKind::GeometryNodes => vec![crumb(&part.name, "OBJECT_DATA")],
        NodeEditorKind::Compositor | NodeEditorKind::TextureNodes => Vec::new(),
    }
}

fn tree_crumb(engine: &EngineSnapshot, tree: u64) -> Option<PathCrumb> {
    let project = engine.project();
    let material = project.materials().iter().find(|material| material.node_tree.0 == tree);
    let world = project.worlds().iter().find(|world| world.node_tree.0 == tree);

    material
        .map(|material| crumb(&material.name, "MATERIAL"))
        .or_else(|| world.map(|world| crumb(&world.name, "WORLD")))
        .or_else(|| project.node_tree(NodeTreeId(tree)).map(|found| crumb(&found.name, "NODETREE")))
}

fn context_path(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Vec<PathCrumb> {
    let trees = place.path.iter().filter_map(|tree| tree_crumb(engine, *tree));

    owner_crumbs(engine, place).into_iter().chain(trees).collect()
}

fn viewer_image(engine: &EngineSnapshot) -> Option<u64> {
    engine.project().images().iter().find(|image| image.image_type == ImageType::Compositing).map(|image| image.id.0)
}

fn preview_material(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<(u64, String)> {
    let tree = place.path.first().copied()?;
    let material = engine.project().materials().iter().find(|material| material.node_tree.0 == tree)?;
    let shape = if place.options.previews_are_flat {
        "FLAT".to_owned()
    } else {
        variant_name(&material.preview_render_type).unwrap_or_else(|| "SPHERE".to_owned())
    };

    Some((material.id.0, shape))
}

fn preview_subject((material, shape): (u64, &str), place: &NodeEditorPlace, node: i32) -> Option<PreviewSubject> {
    let material = MaterialId(material);
    let shape = named_variant(shape)?;

    Some(match (place.path.len() > 1, place.tree()) {
        (true, Some(tree)) => PreviewSubject::GroupNode { material, tree: NodeTreeId(tree), node, shape },
        _ => PreviewSubject::Node { material, node, shape },
    })
}

pub fn node_editor_pictures(
    engine: &EngineSnapshot,
    place: &NodeEditorPlace,
    snapshot: &NodeEditorSnapshot,
) -> Vec<NodePictureSource> {
    let mut sources = Vec::new();

    if place.kind == NodeEditorKind::Shader
        && let Some((material, shape)) = preview_material(engine, place)
    {
        for node in snapshot.nodes.iter().filter(|node| node.show_preview && node.shape == NodeShape::Node) {
            let Some(subject) = preview_subject((material, &shape), place, node.identifier) else { continue };

            sources.push(NodePictureSource::NodePreview { subject, side: place.preview_side });
        }
    }
    if place.kind == NodeEditorKind::Compositor
        && place.options.shows_backdrop
        && let Some(image) = viewer_image(engine)
    {
        sources.push(NodePictureSource::ViewerImage {
            image,
            tile: FIRST_UDIM_TILE,
            channels: place.options.backdrop_channels.word().to_owned(),
        });
    }

    sources
}

fn backdrop_of(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<BackdropSnapshot> {
    if place.kind != NodeEditorKind::Compositor || !place.options.shows_backdrop {
        return None;
    }

    let image = viewer_image(engine)?;
    let [width_pixels, height_pixels] = engine.compositing_viewer_size()?;
    let source = NodePictureSource::ViewerImage {
        image,
        tile: FIRST_UDIM_TILE,
        channels: place.options.backdrop_channels.word().to_owned(),
    };

    Some(BackdropSnapshot { picture: source.picture_id(), width_pixels, height_pixels })
}

fn gizmo_of(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<CompositorGizmoShape> {
    let points_per_pixel = place.backdrop_points_per_pixel?;
    let view = CompositorGizmoView {
        surface: CompositorGizmoSurface::Backdrop,
        points_per_pixel,
        display_scale: place.pixels_per_point,
    };
    let reply = engine.compositor_gizmos(place.tree(), view).ok()?;

    let gizmo = reply.gizmo?;
    let handle_name = |handle| variant_name_or_empty(&handle);

    Some(CompositorGizmoShape {
        node: gizmo.node,
        cage: gizmo.cage.map(|cage| GizmoCage {
            outline: cage.outline.to_vec(),
            center: cage.center,
            is_circle: cage.is_circle,
            center_handle: cage.center_handle,
            corner_handles: cage.corner_handles,
            handle_radius_points: cage.handle_radius_points,
            rotate_handle: cage.rotate_handle,
        }),
        crosses: gizmo
            .points
            .iter()
            .map(|cross| GizmoCross { handle: handle_name(cross.handle), position: cross.position, radii: cross.radii })
            .collect(),
        handles: gizmo
            .handles
            .iter()
            .map(|area| GizmoHandleArea {
                handle: handle_name(area.handle),
                quad: area.quad,
                ellipse: area.center.zip(area.radii),
            })
            .collect(),
    })
}

fn drawn_format_rows(rows: &[FormatRow]) -> Vec<DrawnTreeRow> {
    rows.iter().map(|row| row.drawn()).collect()
}

fn file_output_of(engine: &EngineSnapshot, tree: u64, node: i32) -> Option<FileOutputSnapshot> {
    let settings = file_output_settings(engine, tree, node).ok()?;

    Some(FileOutputSnapshot {
        format_rows: rows_in(&drawn_format_rows(&settings.format_rows), &[]),
        path: settings.path,
        items: settings
            .items
            .iter()
            .map(|listed_output| FileOutputRow {
                path: listed_output.path.clone(),
                overrides: listed_output.overrides,
                format_rows: rows_in(&drawn_format_rows(&listed_output.format_rows), &[]),
            })
            .collect(),
        active_item: settings.active_item.and_then(|index| usize::try_from(index).ok()),
    })
}

fn compositor_settings_of(engine: &EngineSnapshot) -> CompositorSettings {
    let choice = |found: Option<PropertyValue>, fallback: &str| {
        found
            .and_then(|value_read| match value_read {
                PropertyValue::Choice(identifier) => Some(identifier),
                _ => None,
            })
            .unwrap_or_else(|| fallback.to_owned())
    };

    CompositorSettings {
        device: choice(read_property(engine, "scene.render.compositor_device"), "GPU"),
        precision: choice(read_property(engine, "scene.render.compositor_precision"), "AUTO"),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeSnapshotPieces {
    pub header: bool,
    pub context: bool,
}

struct DrawingPart {
    nodes: Vec<DrawnNode>,
    links: Vec<DrawnLink>,
    zones: Vec<ZoneShape>,
    group: Option<GroupSnapshot>,
    notice: Option<String>,
    backdrop: Option<BackdropSnapshot>,
    gizmo: Option<CompositorGizmoShape>,
    has_viewer_image: bool,
}

fn drawing_part_of(engine: &EngineSnapshot, place: &NodeEditorPlace) -> DrawingPart {
    let tree_drawing = match place.kind {
        NodeEditorKind::TextureNodes => None,
        _ => place.tree().and_then(|tree| engine.node_tree_drawing(tree).ok()),
    };
    let drawn = match place.kind {
        NodeEditorKind::TextureNodes => texture_node_drawing(engine, place).unwrap_or_default(),
        _ => tree_drawing.as_ref().map(|drawing| drawing.drawn.clone()).unwrap_or_default(),
    };
    let mut nodes: Vec<DrawnNode> = drawn.nodes.iter().map(node_of).collect();
    let links = drawn.links.iter().map(link_of).collect();
    let zones = drawn.zones.iter().map(zone_of).collect();
    let tree_type =
        place.tree().and_then(|tree| engine.project().node_tree(NodeTreeId(tree)).map(|found| found.tree_type));
    let group = tree_type.zip(tree_drawing.as_ref()).map(|(tree_type, drawing)| group_of(drawing, tree_type));
    let notice = match place.kind {
        NodeEditorKind::TextureNodes => texture_notice(engine, place),
        NodeEditorKind::Compositor => engine.compositing_failure().map(str::to_owned),
        _ => None,
    };

    if let Some(tree) = place.tree() {
        for node in nodes.iter_mut().filter(|node| node.active && node.idname == "CompositorNodeOutputFile") {
            node.file_output = file_output_of(engine, tree, node.identifier);
        }
    }
    if let Some((material, shape)) =
        (place.kind == NodeEditorKind::Shader).then(|| preview_material(engine, place)).flatten()
    {
        for node in nodes.iter_mut().filter(|node| node.show_preview && node.shape == NodeShape::Node) {
            let Some(subject) = preview_subject((material, &shape), place, node.identifier) else { continue };

            node.preview = Some(NodePictureSource::NodePreview { subject, side: place.preview_side }.picture_id());
        }
    }

    let compositing = place.kind == NodeEditorKind::Compositor;

    DrawingPart {
        nodes,
        links,
        zones,
        group,
        notice,
        backdrop: backdrop_of(engine, place),
        gizmo: if compositing && place.options.shows_gizmo { gizmo_of(engine, place) } else { None },
        has_viewer_image: viewer_image(engine).is_some(),
    }
}

pub fn node_editor_snapshot_patch(
    engine: &EngineSnapshot,
    place: &NodeEditorPlace,
    previous: &NodeEditorSnapshot,
    pieces: NodeSnapshotPieces,
) -> Option<NodeEditorSnapshot> {
    if previous.kind != place.kind || previous.tree != place.tree() {
        return None;
    }

    let drawing = drawing_part_of(engine, place);
    let mut next = previous.clone();

    next.nodes = drawing.nodes;
    next.links = drawing.links;
    next.zones = drawing.zones;
    next.group = drawing.group;
    next.notice = drawing.notice;
    next.backdrop = drawing.backdrop;
    next.gizmo = drawing.gizmo;
    next.has_viewer_image = drawing.has_viewer_image;
    next.render_engine = render_engine_of(engine);

    if pieces.context {
        next.references = reference_choices(engine);
        next.context_path = context_path(engine, place);
    }

    if pieces.header || pieces.context {
        next.header = header_of(engine, place, &next.references);
    }

    Some(next)
}

pub fn node_editor_snapshot(engine: &EngineSnapshot, place: &NodeEditorPlace) -> NodeEditorSnapshot {
    let drawing = drawing_part_of(engine, place);
    let references = reference_choices(engine);
    let compositing = place.kind == NodeEditorKind::Compositor;

    NodeEditorSnapshot {
        kind: place.kind,
        tree: place.tree(),
        header: header_of(engine, place, &references),
        nodes: drawing.nodes,
        links: drawing.links,
        context_path: context_path(engine, place),
        notice: drawing.notice,
        zones: drawing.zones,
        backdrop: drawing.backdrop,
        gizmo: drawing.gizmo,
        group: drawing.group,
        compositor_settings: compositing.then(|| compositor_settings_of(engine)),
        has_viewer_image: drawing.has_viewer_image,
        render_engine: render_engine_of(engine),
        references,
    }
}

fn render_engine_of(engine: &EngineSnapshot) -> RenderEngine {
    engine.project().active_scene().map(|scene| scene.render_engine).unwrap_or_default()
}
