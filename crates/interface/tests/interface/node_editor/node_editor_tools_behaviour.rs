use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_connection_values::node_select_mode::SelectMode;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::node_editor::backdrop_snapshot::{BackdropSnapshot, CompositorGizmoShape, GizmoHandleArea};
use melyth_interface::node_editor::group_snapshot::GroupSnapshot;
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{
    DrawnLink, DrawnNode, DrawnSocket, NodeEditorKind, NodeEditorSnapshot, TreeRect,
};
use melyth_interface::node_editor::node_metrics::FILL_PADDING_VIEW_UNITS;
use melyth_interface::node_editor::node_row_snapshot::{DrawnRow, GizmoMark, RowSetting, ShownNodeRowKind};
use melyth_interface::node_editor::node_sidebar_tab::SidebarTab;
use melyth_interface::node_editor::node_value_path::ViewOption;
use melyth_interface::operations::new_node::NewNode;
use melyth_interface::operations::node_editor_operator::OVERLAY_OPTIONS_CONTROL;
use melyth_interface::operations::node_editor_operator::{
    GizmoDrag, InsertRequest, InterfaceEdit, NodeEditorOperator, NodeEditorViewOperation, NodeItemEdit, OwnedSocketEnd,
    PathTool,
};
use melyth_interface::operations::node_editor_operator::{ViewOptionsEntry, ViewOptionsMenu};
use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::node_editor_tools::NodeTool;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn held(shift: bool, control: bool, option: bool) -> KeyModifiers {
    KeyModifiers { shift, control, option, command: false, numeric_pad: false }
}

fn press(at: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers, clicks: 1 }
}

fn release(at: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button, modifiers }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn node_at(identifier: i32, left: f32, top: f32) -> DrawnNode {
    DrawnNode {
        identifier,
        name: format!("Node.{identifier}"),
        title: "Node".to_owned(),
        rect: TreeRect { left, top, width: 140.0, height: 100.0 },
        sockets: vec![
            DrawnSocket {
                identifier: "Out".to_owned(),
                name: "Out".to_owned(),
                is_input: false,
                socket_type: "VALUE".to_owned(),
                tree_point: [left + 140.0, top - 30.0],
                ..DrawnSocket::default()
            },
            DrawnSocket {
                identifier: "In".to_owned(),
                name: "In".to_owned(),
                is_input: true,
                socket_type: "VALUE".to_owned(),
                tree_point: [left, top - 40.0],
                ..DrawnSocket::default()
            },
        ],
        ..DrawnNode::default()
    }
}

fn base_snapshot(nodes: Vec<DrawnNode>) -> NodeEditorSnapshot {
    NodeEditorSnapshot { kind: NodeEditorKind::Shader, tree: Some(3), nodes, ..NodeEditorSnapshot::default() }
}

fn region_with(snapshot: NodeEditorSnapshot, atlas: &mut GlyphAtlas) -> NodeEditorRegion {
    let mut region = NodeEditorRegion::new();

    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn operators_of(commands: &[RegionCommand]) -> Vec<NodeEditorOperator> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => NodeEditorOperator::parse(&operation.control_id()),
            _ => None,
        })
        .collect()
}

fn drag(
    region: &mut NodeEditorRegion,
    atlas: &mut GlyphAtlas,
    path: &[RegionPoint],
    button: LogicalPointerButton,
    modifiers: KeyModifiers,
) -> Vec<RegionCommand> {
    let (Some(first), Some(last)) = (path.first(), path.last()) else { return Vec::new() };

    let mut commands = region.respond(&press(*first, button, modifiers)).commands;

    for step in &path[1..] {
        commands.extend(region.respond(&RegionEvent::PointerMoved { point: *step, modifiers }).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands.extend(region.respond(&release(*last, button, modifiers)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

fn hit_centre(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas, control_prefix: &str) -> Option<RegionPoint> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let target = laid.hits.targets.iter().find(|target| target.control_id.starts_with(control_prefix))?;

    Some(point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height))
}

#[test]
fn every_operator_id_parses_back_to_the_same_operator() {
    let end = OwnedSocketEnd { node: 4, socket: "Base Color".to_owned() };
    let operators = vec![
        NodeEditorOperator::SelectLasso { points: vec![[1.0, 2.0], [3.5, -4.0], [0.0, 9.0]], mode: SelectMode::Extend },
        NodeEditorOperator::SelectCircle { center: [1.0, 2.0], radius: 25.0, mode: SelectMode::Subtract },
        NodeEditorOperator::SelectGrouped { by: "TYPE".to_owned(), extend: true },
        NodeEditorOperator::Translate {
            offset: [1.5, -2.0],
            snap: true,
            detach_links: true,
            insert: Some(InsertRequest { view: [0.0, -1.0, 2.0, 3.0], attaches: false, rightwards: true }),
        },
        NodeEditorOperator::TransformLocations { center: [1.0, 1.0], angle_radians: 0.5, scale: 1.0 },
        NodeEditorOperator::PathEdit { tool: PathTool::MuteLinks, points: vec![[0.0, 0.0], [10.0, 5.0]] },
        NodeEditorOperator::Link {
            from: end.clone(),
            to: OwnedSocketEnd { node: 5, socket: "Fac".to_owned() },
            picked_up: Some(end.clone()),
        },
        NodeEditorOperator::PinGizmo { socket: end.clone(), is_input: true, pinned: true },
        NodeEditorOperator::EditItems {
            node: 2,
            list: "repeat_items".to_owned(),
            edit: NodeItemEdit::Rename { index: 1, name: "A|B".to_owned() },
        },
        NodeEditorOperator::EditItems {
            node: 2,
            list: "enum_items".to_owned(),
            edit: NodeItemEdit::Remove { index: None },
        },
        NodeEditorOperator::EditInterface { edit: InterfaceEdit::AddSocket { is_input: false, panel: Some(3) } },
        NodeEditorOperator::EditInterface { edit: InterfaceEdit::SetActive { identifier: "Socket_2".to_owned() } },
        NodeEditorOperator::AddGroupAsset { asset: "nodes/Smooth.blend/Smooth".to_owned(), location: [10.0, -4.0] },
        NodeEditorOperator::DragGizmo(GizmoDrag {
            node: 3,
            handle: "scale_min_x".to_owned(),
            start: [1.0, 2.0],
            end: [3.0, 4.0],
            shift_held: true,
            backdrop_zoom: 1.5,
            backdrop_offset: [0.0, 2.0],
            gesture: 9,
        }),
        NodeEditorOperator::SampleBackdrop { pixel: [10, 20] },
        NodeEditorOperator::Duplicate { linked: true, keep_inputs: false },
        NodeEditorOperator::Paste { location: [3.0, 4.0] },
        NodeEditorOperator::SeparateFromGroup { copy: true },
        NodeEditorOperator::CollapseSelected,
        NodeEditorOperator::CollapseToggle { node: 7 },
        NodeEditorOperator::MakeLinks { replace: true },
        NodeEditorOperator::MakeLinks { replace: false },
        NodeEditorOperator::DefaultGroupWidthSet,
        NodeEditorOperator::OpenMenu { menu: "NODE_MT_context_menu".to_owned() },
    ];

    for operator in operators {
        assert_eq!(
            NodeEditorOperator::parse(&operator.operator_id()),
            Some(operator.clone()),
            "{}",
            operator.operator_id()
        );
    }
}

#[test]
fn a_control_right_drag_cuts_links_along_the_path() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);
    let path = [point(100.0, 100.0), point(150.0, 120.0), point(200.0, 140.0)];

    let commands = drag(&mut region, &mut atlas, &path, LogicalPointerButton::Secondary, held(false, true, false));
    let view = region.node_view();
    let expected: Vec<[f32; 2]> = path.iter().map(|at| view.tree_point(*at)).collect();

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::PathEdit { tool: PathTool::CutLinks, points: expected }]
    );

    Ok(())
}

#[test]
fn a_control_option_drag_on_empty_space_lassos() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);
    let path = [point(50.0, 50.0), point(90.0, 60.0), point(90.0, 120.0), point(50.0, 110.0)];

    let commands = drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, held(false, true, true));

    assert!(
        matches!(operators_of(&commands).as_slice(), [NodeEditorOperator::SelectLasso { mode: SelectMode::Extend, points }] if points.len() == 4)
    );

    Ok(())
}

#[test]
fn the_circle_tool_selects_while_dragging() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

    region.set_options(NodeAreaOptions { tool: NodeTool::SelectCircle, ..NodeAreaOptions::default() });

    let path = [point(50.0, 50.0), point(60.0, 50.0), point(70.0, 50.0)];

    let operators =
        operators_of(&drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, KeyModifiers::default()));

    assert_eq!(operators.len(), 3);
    assert!(matches!(operators[0], NodeEditorOperator::SelectCircle { mode: SelectMode::Set, .. }));
    assert!(
        operators[1..]
            .iter()
            .all(|operator| matches!(operator, NodeEditorOperator::SelectCircle { mode: SelectMode::Extend, .. }))
    );

    Ok(())
}

#[test]
fn path_tools_sweep_on_drag_even_from_a_node_and_do_nothing_on_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let cases = [
        (NodeTool::LinksCut, "node.links_cut", PathTool::CutLinks),
        (NodeTool::LinksMute, "node.links_mute", PathTool::MuteLinks),
        (NodeTool::AddReroute, "node.add_reroute", PathTool::AddReroute),
    ];

    for (tool, operator_id, expected_tool) in cases {
        let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

        region.set_options(NodeAreaOptions { tool, ..NodeAreaOptions::default() });

        let click_at = point(400.0, 300.0);

        region.respond(&press(click_at, LogicalPointerButton::Primary, KeyModifiers::default()));

        let click_commands =
            region.respond(&release(click_at, LogicalPointerButton::Primary, KeyModifiers::default())).commands;

        assert!(operators_of(&click_commands).is_empty(), "{tool:?} click should not run an operator");

        let path = [point(360.0, 300.0), point(400.0, 320.0), point(440.0, 340.0)];
        let drag_commands =
            drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, KeyModifiers::default());
        let view = region.node_view();
        let expected: Vec<[f32; 2]> = path.iter().map(|at| view.tree_point(*at)).collect();

        assert_eq!(
            operators_of(&drag_commands),
            vec![NodeEditorOperator::PathEdit { tool: expected_tool, points: expected.clone() }]
        );

        let mut one_shot_region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

        one_shot_region.perform_operator(operator_id);

        let one_shot_commands =
            drag(&mut one_shot_region, &mut atlas, &path, LogicalPointerButton::Primary, KeyModifiers::default());

        assert_eq!(
            operators_of(&one_shot_commands),
            vec![NodeEditorOperator::PathEdit { tool: expected_tool, points: expected }]
        );
    }

    Ok(())
}

#[test]
fn the_circle_tool_honours_modifiers_and_single_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 100.0, 400.0)]), &mut atlas);

    region.set_options(NodeAreaOptions { tool: NodeTool::SelectCircle, ..NodeAreaOptions::default() });

    let click_commands =
        region.respond(&press(point(150.0, 250.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands;
    let release_commands =
        region.respond(&release(point(150.0, 250.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands;

    assert!(matches!(
        operators_of(&click_commands).as_slice(),
        [NodeEditorOperator::SelectCircle { mode: SelectMode::Set, .. }]
    ));
    assert!(operators_of(&release_commands).is_empty());

    let oskey = KeyModifiers { command: true, ..KeyModifiers::default() };
    let path = [point(50.0, 50.0), point(60.0, 50.0)];

    for (modifiers, expected_mode) in [
        (held(true, false, false), SelectMode::Extend),
        (oskey, SelectMode::Subtract),
        (held(false, true, false), SelectMode::Subtract),
    ] {
        let operators = operators_of(&drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, modifiers));

        assert!(!operators.is_empty());
        assert!(operators.iter().all(|operator| matches!(
            operator,
            NodeEditorOperator::SelectCircle { mode, .. } if *mode == expected_mode
        )));
    }

    Ok(())
}

#[test]
fn the_lasso_tool_matches_set_add_and_sub_modifiers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

    region.set_options(NodeAreaOptions { tool: NodeTool::SelectLasso, ..NodeAreaOptions::default() });

    let path = [point(50.0, 50.0), point(90.0, 60.0)];
    let oskey = KeyModifiers { command: true, ..KeyModifiers::default() };

    for (modifiers, expected_mode) in [
        (KeyModifiers::default(), SelectMode::Set),
        (held(true, false, false), SelectMode::Extend),
        (oskey, SelectMode::Subtract),
        (held(false, true, false), SelectMode::Subtract),
    ] {
        let operators = operators_of(&drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, modifiers));

        assert!(matches!(
            operators.as_slice(),
            [NodeEditorOperator::SelectLasso { mode, points }] if *mode == expected_mode && points.len() == 2
        ));
    }

    Ok(())
}

#[test]
fn the_tweak_tool_only_box_selects_or_deselects_without_modifiers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

    region.set_options(NodeAreaOptions { tool: NodeTool::Tweak, ..NodeAreaOptions::default() });

    let path = [point(50.0, 50.0), point(120.0, 120.0)];
    let plain_drag =
        operators_of(&drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, KeyModifiers::default()));

    assert!(matches!(plain_drag.as_slice(), [NodeEditorOperator::SelectBox { mode: SelectMode::Set, .. }]));

    let oskey = KeyModifiers { command: true, ..KeyModifiers::default() };

    for modifiers in [held(true, false, false), oskey, held(false, true, false)] {
        let modified_drag =
            operators_of(&drag(&mut region, &mut atlas, &path, LogicalPointerButton::Primary, modifiers));

        assert!(modified_drag.is_empty());

        region.respond(&press(point(50.0, 50.0), LogicalPointerButton::Primary, modifiers));

        let click_ops = operators_of(
            &region.respond(&release(point(50.0, 50.0), LogicalPointerButton::Primary, modifiers)).commands,
        );

        assert_eq!(click_ops, vec![NodeEditorOperator::SelectClick { node: None, extend: false, deselect_all: false }]);
    }

    region.respond(&press(point(50.0, 50.0), LogicalPointerButton::Primary, KeyModifiers::default()));

    let plain_click = operators_of(
        &region.respond(&release(point(50.0, 50.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands,
    );

    assert_eq!(plain_click, vec![NodeEditorOperator::SelectClick { node: None, extend: false, deselect_all: true }]);

    Ok(())
}

#[test]
fn g_moves_selected_nodes_until_a_click_confirms() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut node = node_at(1, 0.0, 0.0);

    node.selected = true;

    let mut region = region_with(base_snapshot(vec![node]), &mut atlas);

    region.respond(&moved(point(300.0, 300.0)));
    region.respond(&key("g"));
    region.respond(&moved(point(320.0, 290.0)));

    let commands =
        region.respond(&press(point(320.0, 290.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands;

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::Translate { offset: [20.0, 10.0], snap: false, detach_links: false, insert: None }]
    );

    Ok(())
}

#[test]
fn r_rotates_and_escape_cancels_without_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut node = node_at(1, 0.0, 0.0);

    node.selected = true;

    let mut region =
        region_with(base_snapshot(vec![node, DrawnNode { selected: true, ..node_at(2, 200.0, 0.0) }]), &mut atlas);

    region.respond(&moved(point(500.0, 300.0)));
    region.respond(&key("r"));
    region.respond(&moved(point(400.0, 150.0)));

    let rotated = operators_of(&region.respond(&key("return")).commands);

    region.respond(&key("s"));
    region.respond(&moved(point(450.0, 200.0)));

    let cancelled = region.respond(&key("escape")).commands;

    assert!(
        matches!(rotated.as_slice(), [NodeEditorOperator::TransformLocations { angle_radians, scale, .. }] if *angle_radians != 0.0 && *scale == 1.0)
    );
    assert!(cancelled.is_empty());

    Ok(())
}

#[test]
fn dropping_a_free_node_on_a_link_asks_to_insert_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let first = node_at(1, -300.0, 0.0);
    let second = node_at(2, 300.0, 0.0);
    let free = node_at(3, -70.0, 200.0);
    let link = DrawnLink {
        from_node: 1,
        from_socket: "Out".to_owned(),
        to_node: 2,
        to_socket: "In".to_owned(),
        from: [-160.0, -30.0],
        to: [300.0, -40.0],
        valid: true,
        ..DrawnLink::default()
    };
    let mut region =
        region_with(NodeEditorSnapshot { links: vec![link], ..base_snapshot(vec![first, second, free]) }, &mut atlas);
    let view = region.node_view();
    let start = view.region_point(0.0, 120.0);
    let end = view.region_point(0.0, -40.0);

    let commands = drag(
        &mut region,
        &mut atlas,
        &[start, point(start.x, start.y + 40.0), end],
        LogicalPointerButton::Primary,
        KeyModifiers::default(),
    );

    assert!(operators_of(&commands).iter().any(|operator| matches!(
        operator,
        NodeEditorOperator::Translate { insert: Some(InsertRequest { attaches: true, rightwards: true, .. }), .. }
    )));

    Ok(())
}

#[test]
fn a_gizmo_pin_and_a_colour_swatch_in_a_node_answer_clicks() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut node = node_at(1, 0.0, 0.0);

    node.rows = vec![
        DrawnRow {
            kind: ShownNodeRowKind::Socket { socket: "Offset".to_owned(), is_input: true },
            top: -30.0,
            height: 20.0,
            title: "Offset".to_owned(),
            setting: RowSetting::Real(1.0),
            gizmo: Some(GizmoMark::Pin),
            ..DrawnRow::default()
        },
        DrawnRow {
            kind: ShownNodeRowKind::Socket { socket: "Color".to_owned(), is_input: true },
            top: -55.0,
            height: 20.0,
            title: "Color".to_owned(),
            setting: RowSetting::Colour([1.0, 0.5, 0.0, 1.0]),
            ..DrawnRow::default()
        },
    ];

    let mut region = region_with(base_snapshot(vec![node]), &mut atlas);

    let pin = hit_centre(&mut region, &mut atlas, "node.pin_gizmo").ok_or("no pin")?;
    let mut commands = region.respond(&press(pin, LogicalPointerButton::Primary, KeyModifiers::default())).commands;

    commands.extend(region.respond(&release(pin, LogicalPointerButton::Primary, KeyModifiers::default())).commands);

    let swatch = hit_centre(&mut region, &mut atlas, "node.1.input.rgba.Color").ok_or("no swatch")?;
    let picker = region.respond(&press(swatch, LogicalPointerButton::Primary, KeyModifiers::default())).commands;
    let chosen = region
        .respond(&RegionEvent::ColourChosen {
            control_id: "node.1.input.rgba.Color".to_owned(),
            colour: Rgba::new(0.0, 1.0, 0.0, 1.0),
        })
        .commands;

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::PinGizmo {
            socket: OwnedSocketEnd { node: 1, socket: "Offset".to_owned() },
            is_input: true,
            pinned: true
        }]
    );
    assert!(matches!(picker.as_slice(), [RegionCommand::OpenColourPicker { colour, .. }] if colour.green == 0.5));
    assert!(
        matches!(chosen.as_slice(), [RegionCommand::SetProperty { field: path, .. }] if path.path() == "node.1.input.rgba.Color")
    );

    Ok(())
}

#[test]
fn the_shader_preview_eye_toggles_and_the_preview_picture_is_drawn() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let node = DrawnNode { show_preview: true, preview: Some(PictureId(77)), ..node_at(1, 0.0, 0.0) };
    let mut region = region_with(base_snapshot(vec![node]), &mut atlas);

    region.set_options(NodeAreaOptions { shows_previews: true, ..NodeAreaOptions::default() });

    let pictures = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::Picture(mark) if mark.picture == PictureId(77)))
        .count();
    let eye = hit_centre(&mut region, &mut atlas, OperatorId::NODE_PREVIEW_TOGGLE.idname()).ok_or("no eye")?;
    let mut commands = region.respond(&press(eye, LogicalPointerButton::Primary, KeyModifiers::default())).commands;

    commands.extend(region.respond(&release(eye, LogicalPointerButton::Primary, KeyModifiers::default())).commands);

    assert_eq!(pictures, 1);
    assert_eq!(operators_of(&commands), vec![NodeEditorOperator::PreviewToggleOf { node: 1 }]);

    Ok(())
}

#[test]
fn shader_node_previews_arrive_shown_and_leave_with_the_overlays() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let node = DrawnNode { show_preview: true, preview: Some(PictureId(77)), ..node_at(1, 0.0, 0.0) };
    let mut region = region_with(base_snapshot(vec![node]), &mut atlas);
    let drawn_pictures_and_eyes = |region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas| {
        let laid_out = region.laid_out(&REGION_VIEW, atlas);
        let pictures = laid_out
            .draw
            .items
            .iter()
            .filter(|drawn| matches!(drawn, DrawItem::Picture(mark) if mark.picture == PictureId(77)))
            .count();
        let eyes = laid_out
            .hits
            .targets
            .iter()
            .filter(|target| target.control_id.starts_with(OperatorId::NODE_PREVIEW_TOGGLE.idname()))
            .count();

        (pictures, eyes)
    };

    assert!(NodeAreaOptions::default().shows_previews);
    assert_eq!(drawn_pictures_and_eyes(&mut region, &mut atlas), (1, 1));

    region.set_options(NodeAreaOptions { shows_overlays: false, ..NodeAreaOptions::default() });

    assert_eq!(drawn_pictures_and_eyes(&mut region, &mut atlas), (0, 0));

    Ok(())
}

fn backdrop_region(atlas: &mut GlyphAtlas) -> NodeEditorRegion {
    let gizmo = CompositorGizmoShape {
        node: 5,
        handles: vec![GizmoHandleArea {
            handle: "translate".to_owned(),
            quad: Some([[40.0, 40.0], [60.0, 40.0], [60.0, 60.0], [40.0, 60.0]]),
            ellipse: None,
        }],
        ..CompositorGizmoShape::default()
    };
    let snapshot = NodeEditorSnapshot {
        kind: NodeEditorKind::Compositor,
        backdrop: Some(BackdropSnapshot { picture: PictureId(9), width_pixels: 100, height_pixels: 100 }),
        gizmo: Some(gizmo),
        has_viewer_image: true,
        ..base_snapshot(vec![node_at(1, 0.0, 0.0)])
    };
    let mut region = NodeEditorRegion::new();

    region.adopt(snapshot);
    region.set_options(NodeAreaOptions { shows_backdrop: true, ..NodeAreaOptions::default() });
    region.respond(&RegionEvent::Resized { width_points: 800.0, height_points: 600.0, pixels_per_point: 1.0 });
    region.laid_out(&REGION_VIEW, atlas);

    region
}

#[test]
fn the_backdrop_is_drawn_centred_moves_with_option_middle_drag_and_its_gizmo_drags() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = backdrop_region(&mut atlas);
    let canvas = region.canvas_rect();
    let centre = point(canvas.x + 0.5 * canvas.width, canvas.y + 0.5 * canvas.height);

    let drawn = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::Picture(mark) if mark.picture == PictureId(9) => Some(mark.rect),
        _ => None,
    });
    let gizmo_commands = drag(
        &mut region,
        &mut atlas,
        &[centre, point(centre.x + 5.0, centre.y), point(centre.x + 10.0, centre.y)],
        LogicalPointerButton::Primary,
        KeyModifiers::default(),
    );

    drag(
        &mut region,
        &mut atlas,
        &[point(100.0, 100.0), point(130.0, 110.0)],
        LogicalPointerButton::Middle,
        held(false, false, true),
    );

    assert_eq!(drawn, Some(PointRect::new(centre.x - 50.0, centre.y - 50.0, 100.0, 100.0)));

    let drags: Vec<u64> = operators_of(&gizmo_commands)
        .iter()
        .filter_map(|operator| match operator {
            NodeEditorOperator::DragGizmo(drag) if drag.handle == "translate" && drag.node == 5 => Some(drag.gesture),
            _ => None,
        })
        .collect();

    assert_eq!(drags.len(), 2);
    assert_eq!(drags[0], drags[1]);
    assert_eq!(region.options().backdrop_offset, [30.0, -10.0]);

    Ok(())
}

#[test]
fn control_scroll_and_pinch_zoom_the_canvas() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);
    let before = region.node_view().zoom;

    region.respond(&RegionEvent::ModifiedScroll {
        point: point(300.0, 300.0),
        delta_x_points: 0.0,
        delta_y_points: -20.0,
        modifiers: held(false, true, false),
    });

    let scrolled = region.node_view().zoom;

    region.respond(&RegionEvent::Magnified { point: point(300.0, 300.0), scale_delta: 0.5 });

    assert!(scrolled < before);
    assert!((region.node_view().zoom - scrolled * 1.5).abs() < 1e-4);

    Ok(())
}

#[test]
fn shift_a_opens_the_add_menu_at_the_pointer() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    let commands = region.respond(&RegionEvent::KeyPressed { key: "a".to_owned(), modifiers: shift }).commands;

    assert!(
        matches!(commands.as_slice(), [RegionCommand::OpenRecordedMenu { menu, .. }] if menu == "NODE_MT_add"),
        "{commands:?}"
    );

    Ok(())
}

#[test]
fn a_plain_right_click_opens_the_context_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

    let commands =
        region.respond(&press(point(100.0, 100.0), LogicalPointerButton::Secondary, KeyModifiers::default())).commands;

    assert!(
        matches!(commands.as_slice(), [RegionCommand::OpenRecordedMenu { menu, .. }] if menu == "NODE_MT_context_menu"),
        "{commands:?}"
    );

    Ok(())
}

#[test]
fn menu_operators_and_dropped_assets_become_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut node = node_at(1, 0.0, 0.0);

    node.selected = true;

    let mut region = region_with(base_snapshot(vec![node]), &mut atlas);

    let invert = operators_of(&region.perform_operator("node.select_all.invert").commands);
    let duplicate = operators_of(&region.perform_operator(OperatorId::NODE_DUPLICATE_MOVE.idname()).commands);

    region.respond(&moved(point(420.0, 300.0)));

    let confirmed =
        region.respond(&press(point(420.0, 300.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands;
    let dropped = operators_of(&region.drop_group_asset("nodes/Lib.blend/Smooth", point(400.0, 313.0)).commands);

    assert_eq!(invert, vec![NodeEditorOperator::SelectAll { action: SelectAllAction::Invert }]);
    assert_eq!(duplicate, vec![NodeEditorOperator::Duplicate { linked: false, keep_inputs: false }]);
    assert_eq!(operators_of(&confirmed).len(), 1);
    assert!(
        matches!(dropped.as_slice(), [NodeEditorOperator::AddGroupAsset { asset, location }] if asset == "nodes/Lib.blend/Smooth" && location[0].abs() < 1.0)
    );

    Ok(())
}

#[test]
fn a_new_node_follows_the_pointer_and_goes_when_the_move_is_cancelled() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(Vec::new()), &mut atlas);
    let math = NewNode::Node { idname: "ShaderNodeMath".to_owned(), settings: Vec::new() };

    let placed = region.place_new_node(math.clone()).commands;
    let cancelled = operators_of(&region.respond(&key("escape")).commands);

    region.place_new_node(math);
    region.respond(&moved(point(420.0, 300.0)));

    let confirmed =
        region.respond(&press(point(420.0, 300.0), LogicalPointerButton::Primary, KeyModifiers::default())).commands;

    assert!(placed[0].run_operation().is_some_and(|asked| matches!(
        asked,
        PressedOperation::NodeEditor(NodeEditorOperator::AddNew { location: Some(_), .. })
    )));
    assert_eq!(cancelled, vec![NodeEditorOperator::Delete]);
    assert!(!operators_of(&confirmed).contains(&NodeEditorOperator::Delete));

    Ok(())
}

#[test]
fn the_group_tab_shows_the_group_name_and_the_overlay_menu_toggles_wire_colours() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = NodeEditorSnapshot {
        group: Some(GroupSnapshot { name: "Group".to_owned(), ..GroupSnapshot::default() }),
        ..base_snapshot(vec![node_at(1, 0.0, 0.0)])
    };
    let mut region = region_with(snapshot, &mut atlas);

    region.set_shows_sidebar(true);

    let tab =
        hit_centre(&mut region, &mut atlas, &NodeEditorViewOperation::ShowSidebarTab(SidebarTab::Group).operator_id())
            .ok_or("no Group tab")?;

    region.respond(&moved(tab));
    region.laid_out(&REGION_VIEW, &mut atlas);
    region.respond(&press(tab, LogicalPointerButton::Primary, KeyModifiers::default()));
    region.laid_out(&REGION_VIEW, &mut atlas);
    region.respond(&release(tab, LogicalPointerButton::Primary, KeyModifiers::default()));

    let name = hit_centre(&mut region, &mut atlas, "group.text.name");

    region.respond(&RegionEvent::MenuChosen {
        control_id: OVERLAY_OPTIONS_CONTROL.to_owned(),
        choice: MenuChoice::Region(PressedOperation::NodeEditorView(NodeEditorViewOperation::ChooseViewOption {
            menu: ViewOptionsMenu::Overlays,
            entry: ViewOptionsEntry::Toggle(ViewOption::WireColours),
        })),
    });

    assert_eq!(region.sidebar_tab(), SidebarTab::Group);
    assert!(name.is_some());
    assert!(!region.options().shows_wire_colours);

    Ok(())
}

#[test]
fn the_insert_offset_animation_eases_nodes_back_into_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);
    let view = region.node_view();
    let resting = view.region_rect(&TreeRect { left: 0.0, top: 0.0, width: 140.0, height: 100.0 });
    let padding = FILL_PADDING_VIEW_UNITS * view.zoom;
    let filled_width = resting.width + 2.0 * padding;
    let offset_x = resting.x - 50.0 - padding;
    let resting_x = resting.x - padding;

    region.animate_insert_offset(vec![(1, 50.0)]);

    let started = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().any(
        |drawn| matches!(drawn, DrawItem::RoundBox(shape) if (shape.rect.x - offset_x).abs() < 0.01 && (shape.rect.width - filled_width).abs() < 0.01),
    );
    let running = region.advance_animation(0.3);
    let settled = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().any(
        |drawn| matches!(drawn, DrawItem::RoundBox(shape) if (shape.rect.x - resting_x).abs() < 0.01 && (shape.rect.width - filled_width).abs() < 0.01),
    );

    assert!(started);
    assert!(!running);
    assert!(settled);

    Ok(())
}

fn drawn_texts(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_view_tab_lists_the_annotations_panel_only_with_a_tree() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut with_tree = region_with(base_snapshot(vec![node_at(1, 0.0, 0.0)]), &mut atlas);

    with_tree.set_shows_sidebar(true);
    with_tree.set_sidebar_tab(SidebarTab::View);

    assert!(drawn_texts(&mut with_tree, &mut atlas).contains(&"Annotations".to_owned()));

    let treeless = NodeEditorSnapshot { kind: NodeEditorKind::Shader, tree: None, ..NodeEditorSnapshot::default() };
    let mut without_tree = region_with(treeless, &mut atlas);

    without_tree.set_shows_sidebar(true);
    without_tree.set_sidebar_tab(SidebarTab::View);

    assert!(!drawn_texts(&mut without_tree, &mut atlas).contains(&"Annotations".to_owned()));

    Ok(())
}

#[test]
fn shift_tab_leaves_group_edit_alone_and_use_snap_node_flips_snaps() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut group = node_at(1, 0.0, 0.0);

    group.selected = true;
    group.group = Some(9);

    let mut region = region_with(base_snapshot(vec![group]), &mut atlas);
    let shift_tab =
        region.respond(&RegionEvent::KeyPressed { key: "tab".to_owned(), modifiers: held(true, false, false) });

    assert!(operators_of(&shift_tab.commands).is_empty());
    assert!(!region.snaps());

    let reply = region.perform_operator("property.use_snap_node");

    assert!(reply.redraw);
    assert!(region.snaps());

    Ok(())
}
