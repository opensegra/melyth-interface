use crate::viewport_chrome::last_operation_fields::{
    FieldControl, NESTED_SEPARATOR, operation_field_of, operation_fields_of,
};
use crate::viewport_chrome::last_operation_layout::{
    NODE_TOOL_KIND, NODE_TOOL_TABLE, NodeToolControl, NodeToolInput, axis_path, node_tool_input_path, node_tool_layout,
    operation_path,
};
use crate::viewport_chrome::setting_path::{ReflectedField, parse_reflected_field};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_action_values::document::modifier_stack::ModifierNodeInput;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::part::transform::PartTransform;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::driver::node_socket::SocketValue;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::operator_ids::Action;
use melyth_operators::editing_mesh_core::mesh_attribute_edits::engine::AttributeLayers;
use melyth_operators::editing_mesh_core::mesh_attribute_edits::mesh_attribute_reads::MeshAttributeReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ACTION_FIELD: &str = "action";

pub const SELECT_MODE_KEY: &str = "@select_mode";

pub const SELECT_EDGE_KEY: &str = "@select_edge";

pub const RANDOM_ACTION_KEY: &str = "@action";

pub const DESELECT_CHOICE: &str = "deselect";

pub const SELECT_CHOICE: &str = "select";

pub const USE_VIEW_KEY: &str = "@use_view";

pub const VIEW_ROTATION_KEY: &str = "view_rotation";

pub const DIMENSIONS_MODE_KEY: &str = "@dimensions_mode";

pub const EXTERIOR_INTERIOR_MODE: &str = "exterior_interior";

pub const MAJOR_MINOR_MODE: &str = "major_minor";

pub const EXTERIOR_RADIUS_KEY: &str = "@exterior_radius";

pub const INTERIOR_RADIUS_KEY: &str = "@interior_radius";

pub const MAJOR_RADIUS_KEY: &str = "major_radius_metres";

pub const MINOR_RADIUS_KEY: &str = "minor_radius_metres";

pub const MAJOR_RADIUS_DEFAULT_METRES: f64 = 1.0;

pub const MINOR_RADIUS_DEFAULT_METRES: f64 = 0.25;

pub const ADD_KIND_PREFIX: &str = "add_";

pub const ALIGN_KEY: &str = "align";

pub const ROTATION_KEY: &str = "reference_euler_radians";

pub const COLLECTION_KEY: &str = "collection";

pub const LAYER_INDEX_MARK: char = '#';

pub const LAYER_KEYS: [&str; 2] = ["layers_select_src", "layers_select_dst"];

pub const MIRROR_KEY: &str = "mirror";

pub const USE_VERTS_KEY: &str = "use_verts";

pub const DISSOLVE_SELECTION_KIND: &str = "dissolve_selection";

pub static TORUS_BY_EXTERIOR_AND_INTERIOR: AtomicBool = AtomicBool::new(false);

pub fn choice_options(pairs: &[(&str, &str)]) -> Vec<ChoiceOption> {
    pairs
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn text_at(action: &Action, key: &str) -> Option<String> {
    match action.field(key)? {
        ShownValue::Choice(text) | ShownValue::Text(text) => Some(text),
        _ => None,
    }
}

pub fn real_at(action: &Action, key: &str) -> Option<f64> {
    match action.field(key)? {
        ShownValue::Real(real) => Some(real),
        ShownValue::Whole(whole) => Some(whole as f64),
        _ => None,
    }
}

pub fn flag_at(action: &Action, key: &str) -> Option<bool> {
    match action.field(key)? {
        ShownValue::Flag(flag) => Some(flag),
        _ => None,
    }
}

pub fn reals_at(action: &Action, key: &str) -> Vec<f64> {
    match action.field(key) {
        Some(ShownValue::Reals(reals)) => reals,
        _ => Vec::new(),
    }
}

pub fn is_field_shown(shown: &ShownValue) -> bool {
    !matches!(shown, ShownValue::Text(_) | ShownValue::Missing)
}

pub fn three_of(reals: &[f64]) -> [f32; 3] {
    let at = |index: usize| reals.get(index).copied().unwrap_or(0.0) as f32;

    [at(0), at(1), at(2)]
}

pub fn shown_from_world(world: &[f64]) -> Vec<f64> {
    let placed = PartTransform { translation_metres: three_of(world), ..PartTransform::default() };

    placed.in_reference_axes().translation_metres.iter().map(|metres| f64::from(*metres)).collect()
}

pub fn world_from_shown(shown: &[f64]) -> Vec<f64> {
    let typed = PartTransform { translation_metres: three_of(shown), ..PartTransform::default() };

    PartTransform::from_reference_axes(&typed).translation_metres.iter().map(|metres| f64::from(*metres)).collect()
}

pub fn insert_value(panels: &mut ViewportPanelsSnapshot, key: &str, shown: ShownValue) {
    panels.values.insert(operation_path(key), shown);
}

pub fn select_mode_name(engine: &EngineSnapshot) -> &'static str {
    let mode = &engine.project().mesh_select_mode();

    if mode.vertex {
        "vertex"
    } else if mode.edge {
        "edge"
    } else {
        "face"
    }
}

pub fn edits_a_mesh(engine: &EngineSnapshot) -> bool {
    let project = engine.project();
    let is_mesh =
        project.active_part().and_then(|id| project.parts().by_id(id)).is_some_and(|part| part.kind.is_mesh());

    is_mesh && !project.editing().is_empty()
}

pub fn similar_choices(engine: &EngineSnapshot) -> Vec<ChoiceOption> {
    let vertices = [
        ("vertex_normal", "Normal"),
        ("vertex_faces", "Amount of Adjacent Faces"),
        ("vertex_groups", "Vertex Groups"),
        ("vertex_edges", "Amount of Connecting Edges"),
        ("vertex_crease", "Vertex Crease"),
    ];
    let edges = [
        ("edge_length", "Length"),
        ("edge_direction", "Direction"),
        ("edge_faces", "Amount of Faces Around an Edge"),
        ("edge_face_angle", "Face Angles"),
        ("edge_crease", "Crease"),
        ("edge_bevel", "Bevel"),
        ("edge_seam", "Seam"),
        ("edge_sharp", "Sharpness"),
        ("edge_freestyle", "Freestyle Edge Marks"),
    ];
    let faces = [
        ("face_material", "Material"),
        ("face_area", "Area"),
        ("face_sides", "Polygon Sides"),
        ("face_perimeter", "Perimeter"),
        ("face_normal", "Normal"),
        ("face_coplanar", "Coplanar"),
        ("face_smooth", "Flat/Smooth"),
        ("face_freestyle", "Freestyle Face Marks"),
    ];

    match select_mode_name(engine) {
        "vertex" => choice_options(&vertices),
        "edge" => choice_options(&edges),
        _ => choice_options(&faces),
    }
}

pub fn merge_choices(action: &Action) -> Vec<ChoiceOption> {
    let kind = text_at(action, "kind").unwrap_or_default();
    let at_selected =
        [("first", "At First"), ("last", "At Last")].into_iter().filter(|(identifier, _)| *identifier == kind.as_str());
    let listed: Vec<(&str, &str)> = [("center", "At Center"), ("cursor", "At Cursor"), ("collapse", "Collapse")]
        .into_iter()
        .chain(at_selected)
        .collect();

    choice_options(&listed)
}

pub fn curve_edit_choices(action: &Action) -> Option<(Vec<ChoiceOption>, &'static str)> {
    let edit = text_at(action, "edit.edit")?;

    match edit.as_str() {
        "set_handle_type" => Some((
            choice_options(&[
                ("automatic", "Automatic"),
                ("vector", "Vector"),
                ("aligned", "Aligned"),
                ("free_align", "Free"),
                ("toggle_free_align", "Toggle Free/Align"),
            ]),
            "automatic",
        )),
        "set_spline_type" => {
            Some((choice_options(&[("poly", "Poly"), ("bezier", "Bézier"), ("nurbs", "NURBS")]), "poly"))
        }
        "delete" => Some((choice_options(&[("vertices", "Vertices"), ("segments", "Segments")]), "vertices")),
        _ => None,
    }
}

pub fn transfer_type(action: &Action) -> String {
    text_at(action, "data_type").unwrap_or_else(|| "VGROUP_WEIGHTS".to_owned())
}

pub fn mix_mode_choices(action: &Action) -> Vec<ChoiceOption> {
    let data_type = transfer_type(action);
    let data_type = data_type.as_str();
    let thresholds = ["VGROUP_WEIGHTS", "SHARP_EDGE", "SEAM", "FREESTYLE_EDGE", "COLOR_VERTEX", "COLOR_CORNER"];
    let advanced = ["VGROUP_WEIGHTS", "COLOR_VERTEX", "COLOR_CORNER"];
    let mut listed = vec![("REPLACE", "Replace")];

    if thresholds.contains(&data_type) {
        listed.extend([("ABOVE_THRESHOLD", "Above Threshold"), ("BELOW_THRESHOLD", "Below Threshold")]);
    }
    if advanced.contains(&data_type) {
        listed.extend([("MIX", "Mix"), ("ADD", "Add"), ("SUB", "Subtract"), ("MUL", "Multiply")]);
    }

    choice_options(&listed)
}

pub fn colour_layer_names(layers: &AttributeLayers, domain: &str) -> Vec<String> {
    let named = |data_type: &str| {
        layers
            .color_attributes
            .iter()
            .filter(|row| {
                variant_name_or_empty(&row.domain) == domain && variant_name_or_empty(&row.data_type) == data_type
            })
            .map(|row| row.name.clone())
            .collect::<Vec<String>>()
    };

    [named("color"), named("byte_color")].concat()
}

pub fn transfer_layer_names(engine: &EngineSnapshot, action: &Action) -> Vec<String> {
    let data_type = transfer_type(action);
    let Some(layers) = engine.mesh_attribute_layers(None) else {
        return Vec::new();
    };

    match data_type.as_str() {
        "VGROUP_WEIGHTS" => layers.vertex_groups.iter().map(|group| group.name.clone()).collect(),
        "UV" => layers.uv_maps.clone(),
        "COLOR_VERTEX" => colour_layer_names(&layers, "point"),
        "COLOR_CORNER" => colour_layer_names(&layers, "corner"),
        _ => Vec::new(),
    }
}

pub fn layer_shown(action: &Action, key: &str) -> String {
    match action.field(key) {
        Some(ShownValue::Whole(index)) => format!("{LAYER_INDEX_MARK}{index}"),
        Some(ShownValue::Choice(text) | ShownValue::Text(text)) => text,
        _ => "ACTIVE".to_owned(),
    }
}

pub fn is_single_layer(action: &Action, key: &str) -> bool {
    match action.field(key) {
        Some(ShownValue::Choice(text) | ShownValue::Text(text)) => text == "ACTIVE",
        _ => true,
    }
}

pub fn layer_choices(fixed: &[(&str, &str)], names: &[String]) -> Vec<ChoiceOption> {
    let mut options = choice_options(fixed);

    options.extend(names.iter().enumerate().map(|(index, name)| ChoiceOption {
        identifier: format!("{LAYER_INDEX_MARK}{index}"),
        label: name.clone(),
        icon: None,
        tooltip: None,
        arrives: None,
    }));

    options
}

pub fn insert_layer_choices(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, action: &Action) {
    let names = transfer_layer_names(engine, action);
    let reverse = flag_at(action, "use_reverse_transfer").unwrap_or(false);
    let source_single = is_single_layer(action, LAYER_KEYS[0]);
    let destination_single = is_single_layer(action, LAYER_KEYS[1]);
    let source_fixed: Vec<(&str, &str)> = if !reverse || destination_single {
        vec![("ACTIVE", "Active Layer"), ("ALL", "All Layers")]
    } else {
        vec![("ALL", "All Layers")]
    };
    let destination_fixed: Vec<(&str, &str)> = if reverse || source_single {
        vec![("ACTIVE", "Active Layer"), ("NAME", "By Name"), ("INDEX", "By Order")]
    } else {
        vec![("NAME", "By Name"), ("INDEX", "By Order")]
    };

    panels.choices.insert(operation_path(LAYER_KEYS[0]), layer_choices(&source_fixed, &names));
    panels.choices.insert(operation_path(LAYER_KEYS[1]), layer_choices(&destination_fixed, &[]));

    for key in LAYER_KEYS {
        insert_value(panels, key, ShownValue::Choice(layer_shown(action, key)));
    }
}

pub fn insert_collection_choices(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, action: &Action) {
    let options: Vec<ChoiceOption> = engine
        .project()
        .every_collection()
        .map(|collection| ChoiceOption {
            identifier: collection.id.0.to_string(),
            label: collection.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();
    let chosen = match action.field(COLLECTION_KEY) {
        Some(ShownValue::Whole(id)) => Some(id.to_string()),
        _ => None,
    }
    .or_else(|| options.first().map(|option| option.identifier.clone()))
    .unwrap_or_default();

    panels.choices.insert(operation_path(COLLECTION_KEY), options);
    insert_value(panels, COLLECTION_KEY, ShownValue::Choice(chosen));
}

pub fn insert_listed_choices(
    panels: &mut ViewportPanelsSnapshot,
    engine: &EngineSnapshot,
    kind: &str,
    action: &Action,
) {
    match kind {
        "select_similar" => {
            panels.choices.insert(operation_path("type"), similar_choices(engine));
        }
        "merge_vertices" => {
            panels.choices.insert(operation_path("kind"), merge_choices(action));
        }
        "edit_curve_points" => {
            if let Some((options, fallback)) = curve_edit_choices(action) {
                let chosen = text_at(action, "edit.type").unwrap_or_else(|| fallback.to_owned());

                panels.choices.insert(operation_path("edit.type"), options);
                insert_value(panels, "edit.type", ShownValue::Choice(chosen));
            }
        }
        "data_transfer" => {
            panels.choices.insert(operation_path("mix_mode"), mix_mode_choices(action));
            insert_layer_choices(panels, engine, action);
        }
        "datalayout_transfer" => insert_layer_choices(panels, engine, action),
        "add_collection_instance" => insert_collection_choices(panels, engine, action),
        _ => {}
    }
}

pub fn insert_field_values(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, kind: &str, action: &Action) {
    let Some(fields) = operation_fields_of(kind) else { return };

    for field in fields {
        let key = field.key;

        if let ReflectedField { name: base, in_degrees: true } = parse_reflected_field(key) {
            if let Some(radians) = real_at(action, base) {
                insert_value(panels, key, ShownValue::Real(radians.to_degrees()));
            }

            continue;
        }

        match &field.control {
            FieldControl::Axes => {
                for axis in 0.. {
                    let Some(shown) = action.field(&format!("{key}{NESTED_SEPARATOR}{axis}")) else { break };

                    panels.values.insert(axis_path(key, axis), ShownValue::Flag(shown == ShownValue::Flag(true)));
                }
            }
            FieldControl::Vector { world, radians, .. } if *world || *radians => {
                let stored = reals_at(action, key);

                if !stored.is_empty() {
                    let shown = if *world {
                        shown_from_world(&stored)
                    } else {
                        stored.iter().map(|radians| radians.to_degrees()).collect()
                    };

                    insert_value(panels, key, ShownValue::Reals(shown));
                }
            }
            _ if key.contains(NESTED_SEPARATOR) => {
                if let Some(shown) = action.field(key).filter(is_field_shown) {
                    insert_value(panels, key, shown);
                }
            }
            _ => {}
        }

        if key == MIRROR_KEY && action.field(MIRROR_KEY).is_none() {
            insert_value(panels, key, ShownValue::Flag(edits_a_mesh(engine)));
        }
    }
}

pub fn insert_nested_values(panels: &mut ViewportPanelsSnapshot, action: &Action) {
    action.visit_fields("", &mut |path, shown| {
        if path.matches(NESTED_SEPARATOR).count() == 1 && is_field_shown(&shown) {
            insert_value(panels, path, shown);
        }
    });
}

pub fn insert_synthetic_values(
    panels: &mut ViewportPanelsSnapshot,
    engine: &EngineSnapshot,
    kind: &str,
    action: &Action,
) {
    insert_value(panels, SELECT_MODE_KEY, ShownValue::Choice(select_mode_name(engine).to_owned()));
    insert_value(panels, SELECT_EDGE_KEY, ShownValue::Flag(engine.project().mesh_select_mode().edge));

    let deselects = flag_at(action, "deselect").unwrap_or(false);

    insert_value(
        panels,
        RANDOM_ACTION_KEY,
        ShownValue::Choice(if deselects { DESELECT_CHOICE } else { SELECT_CHOICE }.to_owned()),
    );
    insert_value(
        panels,
        USE_VIEW_KEY,
        ShownValue::Flag(matches!(action.field(VIEW_ROTATION_KEY), Some(ShownValue::Reals(_)))),
    );

    let by_exterior = TORUS_BY_EXTERIOR_AND_INTERIOR.load(Ordering::Relaxed);
    let major = real_at(action, MAJOR_RADIUS_KEY).unwrap_or(MAJOR_RADIUS_DEFAULT_METRES);
    let minor = real_at(action, MINOR_RADIUS_KEY).unwrap_or(MINOR_RADIUS_DEFAULT_METRES);

    insert_value(
        panels,
        DIMENSIONS_MODE_KEY,
        ShownValue::Choice(if by_exterior { EXTERIOR_INTERIOR_MODE } else { MAJOR_MINOR_MODE }.to_owned()),
    );
    insert_value(panels, EXTERIOR_RADIUS_KEY, ShownValue::Real(major + minor));
    insert_value(panels, INTERIOR_RADIUS_KEY, ShownValue::Real(major - minor));

    if kind == DISSOLVE_SELECTION_KIND && action.field(USE_VERTS_KEY).is_none() {
        insert_value(panels, USE_VERTS_KEY, ShownValue::Flag(!engine.project().mesh_select_mode().face));
    }
}

pub fn numeric_range(minimum: Option<f32>, maximum: Option<f32>) -> (f64, f64) {
    (minimum.map_or(-1.0e9, f64::from), maximum.map_or(1.0e9, f64::from))
}

pub fn listed_ids<'a>(named: impl Iterator<Item = (u64, &'a str)>) -> NodeToolControl {
    let none =
        ChoiceOption { identifier: String::new(), label: String::new(), icon: None, tooltip: None, arrives: None };
    let options = std::iter::once(none)
        .chain(named.map(|(id, name)| ChoiceOption {
            identifier: id.to_string(),
            label: name.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        }))
        .collect();

    NodeToolControl::Listed { options }
}

pub fn node_tool_control(
    engine: &EngineSnapshot,
    socket_type: &str,
    minimum: Option<f32>,
    maximum: Option<f32>,
) -> Option<NodeToolControl> {
    let project = engine.project();
    let (low, high) = numeric_range(minimum, maximum);

    match socket_type {
        "VALUE" => Some(NodeToolControl::Number { minimum: low, maximum: high }),
        "INT" => Some(NodeToolControl::Whole { minimum: low, maximum: high }),
        "BOOLEAN" => Some(NodeToolControl::Toggle),
        "VECTOR" | "INT_VECTOR" | "ROTATION" => Some(NodeToolControl::Vector { length: 3 }),
        "RGBA" => Some(NodeToolControl::Colour),
        "STRING" => Some(NodeToolControl::Text),
        "OBJECT" => Some(listed_ids(project.parts().iter().map(|part| (part.id.0, part.name.as_str())))),
        "COLLECTION" => {
            Some(listed_ids(project.every_collection().map(|collection| (collection.id.0, collection.name.as_str()))))
        }
        "MATERIAL" => {
            Some(listed_ids(project.materials().iter().map(|material| (material.id.0, material.name.as_str()))))
        }
        "IMAGE" => Some(listed_ids(project.images().iter().map(|image| (image.id.0, image.name.as_str())))),
        _ => None,
    }
}

pub fn socket_type_name<Named: serde::Serialize>(socket_type: &Named) -> String {
    variant_name_or_empty(socket_type)
}

pub fn shown_of_setting(setting: &SocketValue) -> ShownValue {
    let wide = |numbers: &[f32]| numbers.iter().copied().map(f64::from).collect::<Vec<f64>>();
    let id_choice = |id: Option<u64>| ShownValue::Choice(id.map(|id| id.to_string()).unwrap_or_default());

    match setting {
        SocketValue::Rotation(radians) => ShownValue::Reals(wide(radians).into_iter().map(f64::to_degrees).collect()),
        SocketValue::Vector(numbers) => ShownValue::Reals(wide(&numbers[..3])),
        SocketValue::IntVector(numbers) => ShownValue::Reals(numbers.iter().copied().map(f64::from).collect()),
        SocketValue::Object(part) => id_choice(part.map(|found| found.0)),
        SocketValue::Collection(collection) => id_choice(collection.map(|found| found.0)),
        SocketValue::DataBlock(id) => id_choice(*id),
        SocketValue::String(text) => ShownValue::Text(text.clone()),
        SocketValue::Float(number) => ShownValue::Real(f64::from(*number)),
        SocketValue::Int(number) => ShownValue::Whole(i64::from(*number)),
        SocketValue::Boolean(flag) => ShownValue::Flag(*flag),
        SocketValue::Rgba(numbers) => ShownValue::Reals(wide(numbers)),
        SocketValue::Menu(choice) => ShownValue::Choice(choice.clone()),
        SocketValue::None => ShownValue::Missing,
    }
}

pub fn node_tool_inputs(action: &Action) -> Option<(u64, &[ModifierNodeInput])> {
    match action {
        Action::Node(NodeAction::ExecuteNodeGroup { tree, inputs, .. }) => Some((*tree, inputs.as_slice())),
        _ => None,
    }
}

pub fn stored_setting<'a>(inputs: &'a [ModifierNodeInput], identifier: &str) -> Option<&'a SocketValue> {
    inputs.iter().find(|input| input.identifier == identifier)?.setting.as_ref()
}

pub fn insert_node_tool(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, action: &Action) {
    let Some((tree_id, stored)) = node_tool_inputs(action) else { return };
    let Some(tree) = engine.project().node_trees().iter().find(|tree| tree.id.0 == tree_id) else { return };

    let mut inputs = Vec::new();

    for socket in tree.interface.inputs() {
        let Some(control) =
            node_tool_control(engine, &socket_type_name(&socket.socket_type), socket.min_value, socket.max_value)
        else {
            continue;
        };

        let setting = stored_setting(stored, &socket.identifier).unwrap_or(&socket.default_value);

        panels.values.insert(node_tool_input_path(&socket.identifier), shown_of_setting(setting));
        inputs.push(NodeToolInput { identifier: socket.identifier.clone(), label: socket.name.clone(), control });
    }

    panels.table_layouts.insert(NODE_TOOL_TABLE.to_owned(), node_tool_layout(&inputs));
}

pub fn insert_operation_specials(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot) {
    let Some(action) = engine.last_operation().filter(|last| last.adjustable).map(|last| last.action.clone()) else {
        return;
    };
    let Some(kind) = text_at(&action, ACTION_FIELD) else { return };

    if kind == NODE_TOOL_KIND {
        insert_node_tool(panels, engine, &action);

        return;
    }

    insert_nested_values(panels, &action);
    insert_synthetic_values(panels, engine, &kind, &action);
    insert_field_values(panels, engine, &kind, &action);
    insert_listed_choices(panels, engine, &kind, &action);
}

pub fn socket_setting(socket_type: &str, shown: &ShownValue, current: Option<&SocketValue>) -> Option<SocketValue> {
    let reals = match shown {
        ShownValue::Reals(reals) => reals.clone(),
        _ => Vec::new(),
    };
    let id = match shown {
        ShownValue::Choice(text) | ShownValue::Text(text) => text.parse::<u64>().ok(),
        _ => None,
    };

    match (socket_type, shown) {
        ("VALUE", ShownValue::Real(real)) => Some(SocketValue::Float(*real as f32)),
        ("VALUE", ShownValue::Whole(whole)) => Some(SocketValue::Float(*whole as f32)),
        ("INT", ShownValue::Whole(whole)) => i32::try_from(*whole).ok().map(SocketValue::Int),
        ("INT", ShownValue::Real(real)) => Some(SocketValue::Int(real.round() as i32)),
        ("BOOLEAN", ShownValue::Flag(flag)) => Some(SocketValue::Boolean(*flag)),
        ("VECTOR", ShownValue::Reals(_)) => {
            let fourth = match current {
                Some(SocketValue::Vector(held)) => held[3],
                _ => 0.0,
            };
            let [x, y, z] = three_of(&reals);

            Some(SocketValue::Vector([x, y, z, fourth]))
        }
        ("INT_VECTOR", ShownValue::Reals(_)) => {
            Some(SocketValue::IntVector(three_of(&reals).map(|component| component.round() as i32)))
        }
        ("ROTATION", ShownValue::Reals(_)) => Some(SocketValue::Rotation(three_of(&reals).map(f32::to_radians))),
        ("RGBA", ShownValue::Reals(_)) => {
            let alpha = reals.get(3).copied().unwrap_or(1.0) as f32;
            let [red, green, blue] = three_of(&reals);

            Some(SocketValue::Rgba([red, green, blue, alpha]))
        }
        ("STRING", ShownValue::Text(text) | ShownValue::Choice(text)) => Some(SocketValue::String(text.clone())),
        ("OBJECT", _) => Some(SocketValue::Object(id.map(PartId))),
        ("COLLECTION", _) => Some(SocketValue::Collection(id.map(CollectionId))),
        ("MATERIAL" | "IMAGE", _) => Some(SocketValue::DataBlock(id)),
        _ => None,
    }
}

pub fn changed_node_input(
    engine: &EngineSnapshot,
    operation: &mut Action,
    identifier: &str,
    shown: &ShownValue,
) -> bool {
    let Action::Node(NodeAction::ExecuteNodeGroup { tree: tree_id, inputs, .. }) = operation else { return false };
    let Some(tree) = engine.project().node_trees().iter().find(|tree| tree.id.0 == *tree_id) else { return false };
    let Some(socket) = tree.interface.inputs().into_iter().find(|socket| socket.identifier == identifier) else {
        return false;
    };
    let Some(setting) =
        socket_setting(&socket_type_name(&socket.socket_type), shown, stored_setting(inputs, identifier))
    else {
        return false;
    };

    inputs.retain(|input| input.identifier != identifier);
    inputs.push(ModifierNodeInput {
        identifier: identifier.to_owned(),
        setting: Some(setting),
        ..ModifierNodeInput::default()
    });

    true
}

pub fn changed_axis(operation: &mut Action, key: &str, axis: &str, shown: &ShownValue) -> bool {
    let (Ok(axis), ShownValue::Flag(_)) = (axis.parse::<usize>(), shown) else { return false };

    operation.set_field(&format!("{key}{NESTED_SEPARATOR}{axis}"), shown)
}

pub fn changed_torus_radius(operation: &mut Action, key: &str, shown: &ShownValue) -> bool {
    let ShownValue::Real(typed) = shown else { return false };

    let major = real_at(operation, MAJOR_RADIUS_KEY).unwrap_or(MAJOR_RADIUS_DEFAULT_METRES);
    let minor = real_at(operation, MINOR_RADIUS_KEY).unwrap_or(MINOR_RADIUS_DEFAULT_METRES);
    let (changed_major, changed_minor) = if key == EXTERIOR_RADIUS_KEY {
        ((typed + major - minor) / 2.0, (typed - major + minor) / 2.0)
    } else {
        ((major + minor + typed) / 2.0, (major + minor - typed) / 2.0)
    };

    operation.set_field(MAJOR_RADIUS_KEY, &ShownValue::Real(changed_major))
        && operation.set_field(MINOR_RADIUS_KEY, &ShownValue::Real(changed_minor))
}

pub fn changed_field(operation: &mut Action, kind: &str, key: &str, shown: &ShownValue) -> Option<bool> {
    let field = operation_field_of(kind, key)?;

    match (&field.control, shown) {
        (FieldControl::Vector { world: true, .. }, ShownValue::Reals(reals)) => {
            Some(operation.set_field(key, &ShownValue::Reals(world_from_shown(reals))))
        }
        (FieldControl::Vector { radians: true, .. }, ShownValue::Reals(reals)) => {
            let radians: Vec<f64> = reals.iter().map(|degrees| degrees.to_radians()).collect();

            Some(operation.set_field(key, &ShownValue::Reals(radians)))
        }
        (FieldControl::Listed { .. }, ShownValue::Choice(text)) if key == COLLECTION_KEY => {
            Some(text.parse::<i64>().is_ok_and(|id| operation.set_field(key, &ShownValue::Whole(id))))
        }
        (FieldControl::Listed { .. }, ShownValue::Choice(text)) if LAYER_KEYS.contains(&key) => {
            let changed = match text.strip_prefix(LAYER_INDEX_MARK) {
                Some(index) => ShownValue::Whole(index.parse::<i64>().unwrap_or_default()),
                None => ShownValue::Choice(text.clone()),
            };

            Some(operation.set_field(key, &changed))
        }
        _ if key.contains(NESTED_SEPARATOR) => Some(operation.set_field(key, shown)),
        _ => None,
    }
}
