use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_foundation::raster::DisplayChannels;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderShown, HeaderStrip};
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::node_editor::node_area_options::NodeAreaOptions;
use crate::node_editor::node_editor_snapshot::{
    DataBlockTemplate, GeometryNodesContext, NodeEditorKind, NodeEditorSnapshot, NodeHeaderSnapshot, TextureTreeKind,
};
use crate::node_editor::node_painter::NodePainter;
use crate::node_editor::node_row_snapshot::ReferenceKind;
use crate::node_editor::node_value_path::{HeaderField, NodeValuePath, ViewOption};
use crate::operations::node_editor_operator::{
    NodeEditorOperator, NodeEditorViewOperation, ViewOptionsEntry, ViewOptionsMenu,
};
use crate::panels::header_bars::{BarDataBlock, BarField, BarOperation, BarValues, HeldBlock, header_bar_rows};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;

const NODE_SPACE: &str = "node_editor";
const HEADER_REGION: &str = "header";
const EDITED_ID_USE_NODES: &str = "SpaceNodeEditor.id.use_nodes";
const NAME_FIELD_LEAST_UNITS: f32 = 4.0;
const NAME_FIELD_MOST_UNITS: f32 = 8.0;
const NAME_FIELD_PADDING_POINTS: f32 = 8.0;
const COMPOSITOR_SEQUENCER_ARRIVES: &str = "#159";
const COMPOSITOR_SCOPE_CONTROL: &str = "header.node_tree_sub_type";
const DATA_BLOCK_TEMPLATES: [&str; 9] = [
    "template.ID.active_material",
    "template.ID.world",
    "template.ID.linestyle",
    "template.ID.texture",
    "template.ID.active_texture",
    "template.ID.node_tree",
    "template.ID.compositing_node_group",
    "template.ID.node_group",
    "template.ID.selected_node_group",
];

type ShownValues = HashMap<String, ShownValue>;
type ModeEntry = (&'static str, &'static str, &'static str);

const SHADER_MODES: [ModeEntry; 3] =
    [("OBJECT", "Object", "OBJECT_DATA"), ("WORLD", "World", "WORLD_DATA"), ("LINESTYLE", "Line Style", "LINE_DATA")];
const GEOMETRY_MODES: [ModeEntry; 2] = [("MODIFIER", "Modifier", "MODIFIER_DATA"), ("TOOL", "Tool", "TOOL_SETTINGS")];
const TEXTURE_MODES: [ModeEntry; 3] =
    [("WORLD", "World", "WORLD_DATA"), ("BRUSH", "Brush", "BRUSH_DATA"), ("LINESTYLE", "Line Style", "LINE_DATA")];
const COMPOSITOR_MODES: [ModeEntry; 2] = [("SCENE", "Scene", "SCENE_DATA"), ("SEQUENCER", "Sequencer", "SEQUENCE")];

fn choice_options(entries: &[(String, String)]) -> Vec<ChoiceOption> {
    entries
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: identifier.clone(),
            label: label.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn choice_with_icons(entries: &[ModeEntry]) -> Vec<ChoiceOption> {
    entries
        .iter()
        .map(|(identifier, label, icon)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: Some((*icon).to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn header_path(field: HeaderField) -> String {
    NodeValuePath::Header(field).to_path()
}

fn view_path(option: ViewOption) -> String {
    NodeValuePath::View(option).to_path()
}

fn editor_icon(kind: NodeEditorKind) -> &'static str {
    match kind {
        NodeEditorKind::Shader => "NODE_MATERIAL",
        NodeEditorKind::Compositor => "NODE_COMPOSITING",
        NodeEditorKind::GeometryNodes => "GEOMETRY_NODES",
        NodeEditorKind::TextureNodes => "NODE_TEXTURE",
    }
}

fn shader_mode(kind: ShaderTreeKind) -> ModeEntry {
    match kind {
        ShaderTreeKind::Object => SHADER_MODES[0],
        ShaderTreeKind::World => SHADER_MODES[1],
        ShaderTreeKind::LineStyle => SHADER_MODES[2],
    }
}

fn geometry_mode(context: GeometryNodesContext) -> ModeEntry {
    match context {
        GeometryNodesContext::Modifier => GEOMETRY_MODES[0],
        GeometryNodesContext::Tool => GEOMETRY_MODES[1],
    }
}

fn texture_mode(kind: TextureTreeKind) -> ModeEntry {
    match kind {
        TextureTreeKind::World => TEXTURE_MODES[0],
        TextureTreeKind::Brush => TEXTURE_MODES[1],
        TextureTreeKind::LineStyle => TEXTURE_MODES[2],
    }
}

fn sub_type_mode(snapshot: &NodeEditorSnapshot) -> ModeEntry {
    match snapshot.kind {
        NodeEditorKind::GeometryNodes => geometry_mode(snapshot.header.geometry_context),
        _ => COMPOSITOR_MODES[0],
    }
}

fn block_icon(kind: ReferenceKind) -> &'static str {
    match kind {
        ReferenceKind::Material => "MATERIAL",
        ReferenceKind::NodeTree => "NODETREE",
        ReferenceKind::Image => "IMAGE_DATA",
        ReferenceKind::Object => "OBJECT_DATA",
        ReferenceKind::Collection => "OUTLINER_COLLECTION",
        ReferenceKind::World => "WORLD",
        ReferenceKind::Texture => "TEXTURE",
    }
}

fn flag(on: bool) -> ShownValue {
    ShownValue::Flag(on)
}

fn word(text: &str) -> ShownValue {
    ShownValue::Choice(text.to_owned())
}

fn read_values(snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions) -> ShownValues {
    let header = &snapshot.header;
    let held = header.data_block.as_ref().is_some_and(|block| block.current.is_some());
    let has_tree = snapshot.tree.is_some();
    let mut read = HashMap::from([
        ("SpaceNodeEditor.tree_type".to_owned(), word(snapshot.kind.tree_type())),
        ("SpaceNodeEditor.shader_type".to_owned(), word(shader_mode(header.shader_kind).0)),
        ("SpaceNodeEditor.texture_type".to_owned(), word(texture_mode(header.texture_kind).0)),
        ("SpaceNodeEditor.node_tree_sub_type".to_owned(), word(sub_type_mode(snapshot).0)),
        ("SpaceNodeEditor.id".to_owned(), flag(has_tree)),
        ("SpaceNodeEditor.id_from".to_owned(), flag(held)),
        ("SpaceNodeEditor.pin".to_owned(), flag(header.pinned)),
        ("SpaceNodeEditor.node_tree".to_owned(), flag(has_tree)),
        ("SpaceNodeEditor.path".to_owned(), ShownValue::Whole(if header.inside_group { 2 } else { 1 })),
        ("SpaceNodeEditor.show_backdrop".to_owned(), flag(options.shows_backdrop)),
        ("SpaceNodeEditor.show_gizmo".to_owned(), flag(options.shows_gizmo)),
        ("SpaceNodeOverlay.show_overlays".to_owned(), flag(options.shows_overlays)),
        ("Area.show_menus".to_owned(), flag(options.shows_menus)),
        ("context.object".to_owned(), flag(header.shows_menus)),
        ("Scene.world".to_owned(), flag(held)),
        ("World.use_eevee_finite_volume".to_owned(), flag(header.world_converts_volume)),
        ("Linesets.active".to_owned(), flag(header.line_style_use_nodes.is_some())),
        ("Scene.compositing_node_group".to_owned(), flag(held)),
        ("modifiers.active".to_owned(), flag(held)),
        ("Modifier.type".to_owned(), word("NODES")),
        ("Modifier.node_group".to_owned(), flag(held)),
    ]);

    if let Some(object_type) = &header.object_type {
        read.insert("Object.type".to_owned(), word(object_type));
    }

    read
}

fn mode_field(path: String, chosen: ModeEntry, entries: &[ModeEntry], tooltip: &str) -> BarField {
    let (_, label, icon) = chosen;

    BarField {
        label: Some(label.to_owned()),
        icon: Some(icon.to_owned()),
        options: Some(choice_with_icons(entries)),
        tooltip: Some(tooltip.to_owned()),
        ..BarField::bound(path)
    }
}

fn sub_type_field(snapshot: &NodeEditorSnapshot) -> BarField {
    if snapshot.kind == NodeEditorKind::GeometryNodes {
        return mode_field(
            header_path(HeaderField::GeometryContext),
            geometry_mode(snapshot.header.geometry_context),
            &GEOMETRY_MODES,
            "Geometry Nodes Type: edit a modifier's node group or a tool's",
        );
    }

    let mut options = choice_with_icons(&COMPOSITOR_MODES);

    if let Some(sequencer) = options.last_mut() {
        sequencer.arrives = Some(COMPOSITOR_SEQUENCER_ARRIVES.to_owned());
    }

    BarField {
        label: Some("Scene".to_owned()),
        icon: Some("SCENE_DATA".to_owned()),
        options: Some(options),
        tooltip: Some("Compositor Type: the Sequencer's compositing node groups arrive with #159".to_owned()),
        enabled: false,
        ..BarField::bound(COMPOSITOR_SCOPE_CONTROL)
    }
}

fn use_nodes_field(field: HeaderField, tooltip: &str, uses_nodes: Option<bool>, pinned: bool) -> BarField {
    let on = uses_nodes.unwrap_or_default();

    BarField {
        icon: Some((if on { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" }).to_owned()),
        tooltip: Some(tooltip.to_owned()),
        enabled: !pinned,
        ..BarField::bound(header_path(field))
    }
}

fn edited_id_use_nodes_field(header: &NodeHeaderSnapshot) -> BarField {
    match header.line_style_use_nodes {
        Some(uses_nodes) => use_nodes_field(
            HeaderField::LineStyleUseNodes,
            "Use Nodes: use shader nodes for the line style",
            Some(uses_nodes),
            header.pinned,
        ),
        None => use_nodes_field(
            HeaderField::TextureUseNodes,
            "Use Nodes: use texture nodes for this texture",
            header.texture_use_nodes,
            header.pinned,
        ),
    }
}

fn view_field(option: ViewOption, icon: Option<&str>, tooltip: &str) -> BarField {
    BarField { icon: icon.map(str::to_owned), tooltip: Some(tooltip.to_owned()), ..BarField::bound(view_path(option)) }
}

fn backdrop_channels_field(options: &NodeAreaOptions) -> BarField {
    let entries: Vec<(String, String)> =
        DisplayChannels::ALL.iter().map(|channels| (channels.word().to_owned(), channels.title().to_owned())).collect();

    BarField {
        label: Some(String::new()),
        icon: Some(options.backdrop_channels.icon().to_owned()),
        options: Some(choice_options(&entries)),
        tooltip: Some("Display Channels: channels of the image to draw".to_owned()),
        ..BarField::bound(view_path(ViewOption::BackdropChannels))
    }
}

fn bar_fields(snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions) -> HashMap<String, BarField> {
    let header = &snapshot.header;
    let fields = [
        (
            "SpaceNodeEditor.shader_type",
            mode_field(
                header_path(HeaderField::ShaderKind),
                shader_mode(header.shader_kind),
                &SHADER_MODES,
                "Shader Type: edit the active object's material, the world's or a line style's shaders",
            ),
        ),
        (
            "SpaceNodeEditor.texture_type",
            mode_field(
                header_path(HeaderField::TextureKind),
                texture_mode(header.texture_kind),
                &TEXTURE_MODES,
                "Texture Type: type of data to take texture from",
            ),
        ),
        ("SpaceNodeEditor.node_tree_sub_type", sub_type_field(snapshot)),
        (EDITED_ID_USE_NODES, edited_id_use_nodes_field(header)),
        (
            "SpaceNodeEditor.show_backdrop",
            view_field(ViewOption::Backdrop, None, "Backdrop: use active Viewer node output as backdrop"),
        ),
        ("SpaceNodeEditor.backdrop_channels", backdrop_channels_field(options)),
        (
            "SpaceNodeEditor.show_gizmo",
            view_field(ViewOption::Gizmo, Some("GIZMO"), "Show Gizmo: show gizmos of all types"),
        ),
        (
            "ToolSettings.use_snap_node",
            view_field(
                ViewOption::Snap,
                Some(if options.snaps { "SNAP_ON" } else { "SNAP_OFF" }),
                "Snap: snap nodes to the grid while moving them",
            ),
        ),
        (
            "SpaceNodeOverlay.show_overlays",
            view_field(
                ViewOption::Overlays,
                Some("OVERLAY"),
                "Show Overlays: display overlays such as wire colors and the context path",
            ),
        ),
    ];

    fields.into_iter().map(|(recorded, field)| (recorded.to_owned(), field)).collect()
}

fn view_choice(menu: ViewOptionsMenu, entry: ViewOptionsEntry, label: &str, icon: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: NodeEditorViewOperation::ChooseViewOption { menu, entry }.operator_id(),
        label: label.to_owned(),
        icon: Some(icon.to_owned()),
        tooltip: None,
        arrives: None,
    }
}

fn option_entry(menu: ViewOptionsMenu, option: ViewOption, label: &str, on: bool) -> ChoiceOption {
    view_choice(menu, ViewOptionsEntry::Toggle(option), label, if on { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" })
}

fn overlay_options(kind: NodeEditorKind, options: &NodeAreaOptions) -> Vec<ChoiceOption> {
    let menu = ViewOptionsMenu::Overlays;
    let mut entries = vec![
        option_entry(menu, ViewOption::WireColours, "Wire Colors", options.shows_wire_colours),
        option_entry(menu, ViewOption::RerouteLabels, "Reroute Auto Labels", options.shows_reroute_labels),
        option_entry(menu, ViewOption::ContextPath, "Context Path", options.shows_context_path),
        option_entry(menu, ViewOption::Annotations, "Annotations", options.shows_annotations),
    ];

    if kind == NodeEditorKind::Shader {
        let radio = |on: bool| if on { "RADIOBUT_ON" } else { "RADIOBUT_OFF" };

        entries.push(option_entry(menu, ViewOption::Previews, "Previews", options.shows_previews));
        entries.push(view_choice(
            menu,
            ViewOptionsEntry::PreviewShape { flat: true },
            "Flat",
            radio(options.previews_are_flat),
        ));
        entries.push(view_choice(
            menu,
            ViewOptionsEntry::PreviewShape { flat: false },
            "3D",
            radio(!options.previews_are_flat),
        ));
    }
    if kind == NodeEditorKind::GeometryNodes {
        entries.push(option_entry(menu, ViewOption::Timings, "Timings", options.shows_timings));
        entries.push(option_entry(
            menu,
            ViewOption::NamedAttributes,
            "Named Attributes",
            options.shows_named_attributes,
        ));
    }

    entries
}

fn gizmo_options(options: &NodeAreaOptions) -> Vec<ChoiceOption> {
    vec![option_entry(
        ViewOptionsMenu::Gizmos,
        ViewOption::ActiveNodeGizmo,
        "Active Node",
        options.shows_active_node_gizmo,
    )]
}

fn slot_field(snapshot: &NodeEditorSnapshot) -> BarField {
    let header = &snapshot.header;
    let names = header.slots.as_ref().map(|slots| slots.names.as_slice()).unwrap_or_default();
    let active = header.slots.as_ref().map_or(0, |slots| slots.active);
    let entries: Vec<(String, String)> =
        names.iter().enumerate().map(|(index, name)| (index.to_string(), format!("{}: {name}", index + 1))).collect();
    let label = if names.is_empty() { "Slot".to_owned() } else { format!("Slot {}", active + 1) };

    BarField {
        label: Some(label),
        options: Some(choice_options(&entries)),
        tooltip: Some("Slot: the active material slot".to_owned()),
        enabled: !names.is_empty() && !header.pinned,
        ..BarField::bound(header_path(HeaderField::MaterialSlot))
    }
}

fn pressed(operator: NodeEditorOperator, icon: &str, tooltip: &str, look: Option<RowLook>) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::NodeEditor(operator),
        icon: Some(icon.to_owned()),
        tooltip: tooltip.to_owned(),
        look,
        label: None,
        enabled: true,
    }
}

fn bar_operations(snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions) -> HashMap<String, BarOperation> {
    let pinned = snapshot.header.pinned;
    let operations = [
        (
            "SpaceNodeEditor.pin",
            pressed(
                NodeEditorOperator::TogglePin,
                if pinned { "PINNED" } else { "UNPINNED" },
                "Pin: keep showing this node tree when the active object changes",
                Some(RowLook::PLAIN.flat().pressed(pinned)),
            ),
        ),
        (
            "node.tree_path_parent",
            pressed(NodeEditorOperator::ExitGroup, "FILE_PARENT", "Parent Node Tree: go to the parent node tree", None),
        ),
        (
            "popover.NODE_PT_overlay",
            BarOperation::Options {
                tooltip: "Overlays".to_owned(),
                options: overlay_options(snapshot.kind, options),
                enabled: true,
            },
        ),
        (
            "popover.NODE_PT_gizmo_display",
            BarOperation::Options { tooltip: "Gizmos".to_owned(), options: gizmo_options(options), enabled: true },
        ),
        ("popover.NODE_PT_material_slots", BarOperation::Choice { field: slot_field(snapshot) }),
    ];

    operations.into_iter().map(|(recorded, operation)| (recorded.to_owned(), operation)).collect()
}

fn name_field_width_points(painter: &mut NodePainter<'_>, text: &str) -> f32 {
    let unit = painter.theme.widget_unit_points;
    let natural = (painter.measure(text, painter.theme.text_size_points) + 2.0 * NAME_FIELD_PADDING_POINTS).ceil();

    natural.clamp(NAME_FIELD_LEAST_UNITS * unit, NAME_FIELD_MOST_UNITS * unit)
}

fn bar_data_block(
    painter: &mut NodePainter<'_>,
    template: &DataBlockTemplate,
    shown: &mut ShownValues,
) -> BarDataBlock {
    let entries: Vec<(String, String)> = template
        .candidates
        .iter()
        .map(|block| {
            (block.id.to_string(), if block.fake_user { format!("F {}", block.name) } else { block.name.clone() })
        })
        .collect();
    let browse_path = header_path(HeaderField::NodeTree);
    let current = template.current.as_ref().map(|block| block.id.to_string()).unwrap_or_default();

    shown.insert(browse_path.clone(), ShownValue::Choice(current));

    let held = template.current.as_ref().map(|block| {
        let name_path = header_path(HeaderField::DataBlockName);
        let fake_user_path = header_path(HeaderField::DataBlockFakeUser);

        shown.insert(name_path.clone(), ShownValue::Text(block.name.clone()));
        shown.insert(fake_user_path.clone(), ShownValue::Flag(block.fake_user));

        HeldBlock {
            name_path,
            name_width_points: name_field_width_points(painter, &block.name),
            fake_user_path,
            fake_user: block.fake_user,
            copy: PressedOperation::NodeEditor(NodeEditorOperator::CopyDataBlock),
            unlink: PressedOperation::NodeEditor(NodeEditorOperator::UnlinkDataBlock),
        }
    });
    let new_tooltip = template.new_arrives.as_deref().map_or_else(
        || "New: add a new data-block and show it here".to_owned(),
        |arrives| format!("New arrives with {arrives}"),
    );

    BarDataBlock {
        browse_path,
        browse_icon: block_icon(template.kind).to_owned(),
        candidates: choice_options(&entries),
        enabled: !template.locked,
        held,
        new: PressedOperation::NodeEditor(NodeEditorOperator::NewDataBlock),
        new_tooltip,
        new_enabled: template.new_arrives.is_none(),
    }
}

fn bound_shown_values(snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions) -> ShownValues {
    let header = &snapshot.header;
    let mode = |path: HeaderField, chosen: ModeEntry| (header_path(path), word(chosen.0));
    let active_slot = header.slots.as_ref().map_or(0, |slots| slots.active).to_string();

    HashMap::from([
        mode(HeaderField::ShaderKind, shader_mode(header.shader_kind)),
        mode(HeaderField::TextureKind, texture_mode(header.texture_kind)),
        mode(HeaderField::GeometryContext, geometry_mode(header.geometry_context)),
        (COMPOSITOR_SCOPE_CONTROL.to_owned(), word(COMPOSITOR_MODES[0].0)),
        (header_path(HeaderField::LineStyleUseNodes), flag(header.line_style_use_nodes.unwrap_or_default())),
        (header_path(HeaderField::TextureUseNodes), flag(header.texture_use_nodes.unwrap_or_default())),
        (header_path(HeaderField::MaterialSlot), word(&active_slot)),
        (view_path(ViewOption::Backdrop), flag(options.shows_backdrop)),
        (view_path(ViewOption::BackdropChannels), word(options.backdrop_channels.word())),
        (view_path(ViewOption::Gizmo), flag(options.shows_gizmo)),
        (view_path(ViewOption::Snap), flag(options.snaps)),
        (view_path(ViewOption::Overlays), flag(options.shows_overlays)),
    ])
}

pub fn lay_out_header(
    painter: &mut NodePainter<'_>,
    header: PointRect,
    snapshot: &NodeEditorSnapshot,
    options: &NodeAreaOptions,
    strip: &mut HeaderStrip,
    kept: &mut KeptHeader,
    rebuild_items: bool,
) {
    if header.width <= 0.0 || header.height <= 0.0 {
        return;
    }

    if rebuild_items || kept.is_empty() {
        let fields = bar_fields(snapshot, options);
        let mut shown_values = bound_shown_values(snapshot, options);
        let operations = bar_operations(snapshot, options);
        let data_blocks: HashMap<String, BarDataBlock> = match &snapshot.header.data_block {
            Some(template) => {
                let block = bar_data_block(painter, template, &mut shown_values);

                DATA_BLOCK_TEMPLATES.iter().map(|template_id| ((*template_id).to_owned(), block.clone())).collect()
            }
            None => HashMap::new(),
        };
        let read = read_values(snapshot, options);
        let states = PanelStateContext::default();
        let values = BarValues {
            editor_icon: editor_icon(snapshot.kind),
            read: &read,
            states: &states,
            fields: &fields,
            operations: &operations,
            data_blocks: &data_blocks,
        };

        kept.hold_rows(header_bar_rows(NODE_SPACE, HEADER_REGION, &values), shown_values, painter.theme, painter.atlas);
    }

    let hovered = kept.show_states(painter.states);
    let shown =
        HeaderShown { scrolled_points: strip.offset_points(), hovered: hovered.as_deref(), space: SpaceKind::Node };
    let laid = lay_out_kept_header(header, kept, shown, painter.theme, painter.atlas);

    strip.adopt_laid(&laid);
    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, header.width);
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}
