use std::time::{Duration, Instant};

use melyth_connection_values::node_select_mode::SelectMode;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{
    DrawnLink, DrawnNode, DrawnSocket, NodeEditorKind, NodeEditorSnapshot, NodeHeaderSnapshot, PathCrumb, TreeRect,
};
use melyth_interface::node_editor::node_metrics::FILL_PADDING_VIEW_UNITS;
use melyth_interface::node_editor::node_row_snapshot::{DrawnRow, RowSetting, ShownNodeRowKind};
use melyth_interface::node_editor::node_value_path::{NodeValuePath, SocketSideWord};
use melyth_interface::operations::node_editor_operator::{NodeEditorOperator, OwnedSocketEnd};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };
const HEADER_POINTS: f32 = 26.0;
const LAYOUT_BUDGET: Duration = Duration::from_millis(1);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press_with(at: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers, clicks }
}

fn press(at: RegionPoint) -> RegionEvent {
    press_with(at, LogicalPointerButton::Primary, KeyModifiers::default(), 1)
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() }
}

fn input_socket(identifier: &str, socket_type: &str, tree_point: [f32; 2]) -> DrawnSocket {
    DrawnSocket {
        identifier: identifier.to_owned(),
        name: identifier.to_owned(),
        is_input: true,
        socket_type: socket_type.to_owned(),
        tree_point,
        ..DrawnSocket::default()
    }
}

fn output_socket(identifier: &str, socket_type: &str, tree_point: [f32; 2]) -> DrawnSocket {
    DrawnSocket { is_input: false, ..input_socket(identifier, socket_type, tree_point) }
}

fn socket_row(socket: &str, top: f32, setting: RowSetting) -> DrawnRow {
    DrawnRow {
        kind: ShownNodeRowKind::Socket { socket: socket.to_owned(), is_input: true },
        top,
        height: 20.0,
        title: socket.to_owned(),
        setting,
        ..DrawnRow::default()
    }
}

fn math_node(identifier: i32, left: f32, top: f32) -> DrawnNode {
    DrawnNode {
        identifier,
        name: format!("Math.{identifier}"),
        title: "Add".to_owned(),
        rect: TreeRect { left, top, width: 140.0, height: 100.0 },
        header_colour: Rgba::new(0.2, 0.3, 0.4, 1.0),
        rows: vec![
            socket_row("Value", top - 30.0, RowSetting::Absent),
            socket_row("Clamp", top - 50.0, RowSetting::Flag(false)),
            socket_row("Amount", top - 70.0, RowSetting::Real(0.5)),
        ],
        sockets: vec![
            output_socket("Result", "VALUE", [left + 140.0, top - 30.0]),
            input_socket("Value", "VALUE", [left, top - 40.0]),
            input_socket("Amount", "VALUE", [left, top - 80.0]),
        ],
        ..DrawnNode::default()
    }
}

fn one_node_snapshot() -> NodeEditorSnapshot {
    NodeEditorSnapshot {
        kind: NodeEditorKind::Shader,
        tree: Some(7),
        header: NodeHeaderSnapshot { shows_menus: true, ..NodeHeaderSnapshot::default() },
        nodes: vec![math_node(1, 0.0, 0.0)],
        ..NodeEditorSnapshot::default()
    }
}

fn two_node_snapshot() -> NodeEditorSnapshot {
    NodeEditorSnapshot { nodes: vec![math_node(1, -200.0, 50.0), math_node(2, 60.0, 50.0)], ..one_node_snapshot() }
}

fn tree_of(count: usize) -> NodeEditorSnapshot {
    let nodes: Vec<DrawnNode> = (0..count)
        .map(|index| math_node(index as i32, 180.0 * (index % 6) as f32, -140.0 * (index / 6) as f32))
        .collect();
    let links: Vec<DrawnLink> = (1..count)
        .map(|index| DrawnLink {
            from_node: index as i32 - 1,
            from_socket: "Result".to_owned(),
            to_node: index as i32,
            to_socket: "Value".to_owned(),
            from: nodes[index - 1].sockets[0].tree_point,
            to: nodes[index].sockets[1].tree_point,
            from_type: "VALUE".to_owned(),
            to_type: "VALUE".to_owned(),
            valid: true,
            ..DrawnLink::default()
        })
        .collect();

    NodeEditorSnapshot { nodes, links, ..one_node_snapshot() }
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
    from: RegionPoint,
    to: RegionPoint,
) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(from)).commands;

    for step in 1..=4 {
        let t = step as f32 / 4.0;

        commands
            .extend(region.respond(&moved(point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t))).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands.extend(region.respond(&release(to)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

fn click(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&moved(at)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&press(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

fn filled_rect(zoom: f32, rect: PointRect) -> PointRect {
    let padding = FILL_PADDING_VIEW_UNITS * zoom;

    PointRect::new(rect.x - padding, rect.y - padding, rect.width + 2.0 * padding, rect.height + 2.0 * padding)
}

fn has_box_at(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas, expected: PointRect) -> bool {
    let filled = filled_rect(region.node_view().zoom, expected);

    region.laid_out(&REGION_VIEW, atlas).draw.items.iter().any(|drawn| match drawn {
        DrawItem::RoundBox(round_box) => {
            (round_box.rect.x - filled.x).abs() < 0.01
                && (round_box.rect.y - filled.y).abs() < 0.01
                && (round_box.rect.width - filled.width).abs() < 0.01
                && (round_box.rect.height - filled.height).abs() < 0.01
        }
        _ => false,
    })
}

#[test]
fn a_tree_shown_first_keeps_the_editor_zoom_and_centres_the_tree_origin_and_home_frames_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let canvas_middle_y = HEADER_POINTS + 0.5 * (600.0 - HEADER_POINTS);

    assert!(has_box_at(&mut region, &mut atlas, PointRect::new(400.0, canvas_middle_y, 140.0, 100.0)));
    assert_eq!(region.node_view().zoom, 1.0);

    framed(&mut region);

    assert!(has_box_at(&mut region, &mut atlas, PointRect::new(330.0, canvas_middle_y - 50.0, 140.0, 100.0)));

    Ok(())
}

fn framed(region: &mut NodeEditorRegion) {
    region.respond(&RegionEvent::PointerMoved {
        point: RegionPoint { x: 400.0, y: 300.0 },
        modifiers: KeyModifiers::default(),
    });
    region.respond(&RegionEvent::KeyPressed { key: "home".to_owned(), modifiers: KeyModifiers::default() });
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

fn socket_circle_count(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> usize {
    let side = 10.0 * region.node_view().zoom;

    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| match drawn {
            DrawItem::RoundBox(round_box) => {
                (round_box.rect.width - side).abs() < 0.01 && (round_box.rect.height - side).abs() < 0.01
            }
            _ => false,
        })
        .count()
}

fn tall_node_snapshot(height: f32) -> NodeEditorSnapshot {
    let mut node = math_node(1, 0.0, 0.0);

    node.title = "Principled BSDF".to_owned();
    node.rect.height = height;

    NodeEditorSnapshot { nodes: vec![node], ..one_node_snapshot() }
}

#[test]
fn a_tall_node_framed_with_home_below_a_third_of_full_size_still_shows_its_title_rows_and_sockets() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(tall_node_snapshot(1800.0), &mut atlas);

    framed(&mut region);

    let zoom = region.node_view().zoom;
    let texts = drawn_texts(&mut region, &mut atlas);

    assert!(zoom > 0.2 && zoom < 0.35, "zoom {zoom}");
    assert!(texts.iter().any(|text| text == "Principled BSDF"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Amount"), "{texts:?}");
    assert_eq!(socket_circle_count(&mut region, &mut atlas), 3);

    Ok(())
}

#[test]
fn a_node_framed_with_home_at_a_fifth_of_full_size_or_less_keeps_its_title_and_drops_its_sockets() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(tall_node_snapshot(3000.0), &mut atlas);

    framed(&mut region);

    let zoom = region.node_view().zoom;
    let texts = drawn_texts(&mut region, &mut atlas);

    assert!(zoom <= 0.2, "zoom {zoom}");
    assert!(texts.iter().any(|text| text == "Principled BSDF"), "{texts:?}");
    assert_eq!(socket_circle_count(&mut region, &mut atlas), 0);

    Ok(())
}

#[test]
fn the_header_offers_the_node_menus_and_reports_the_add_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let add = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "menu.NODE_MT_add")
        .map(|target| point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height))
        .ok_or("no Add menu")?;

    assert!(add.y < HEADER_POINTS);

    let commands = click(&mut region, &mut atlas, add);

    assert_eq!(operators_of(&commands), vec![NodeEditorOperator::OpenMenu { menu: "NODE_MT_add".to_owned() }]);

    Ok(())
}

#[test]
fn clicking_a_node_header_selects_it_and_clicking_empty_space_deselects() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let view = region.node_view();

    let header = view.region_point(70.0, -10.0);

    assert_eq!(
        operators_of(&click(&mut region, &mut atlas, header)),
        vec![NodeEditorOperator::SelectClick { node: Some(1), extend: false, deselect_all: true }]
    );

    let empty = view.region_point(-300.0, 200.0);

    assert_eq!(
        operators_of(&click(&mut region, &mut atlas, empty)),
        vec![NodeEditorOperator::SelectClick { node: None, extend: false, deselect_all: true }]
    );

    Ok(())
}

#[test]
fn sockets_are_hit_where_they_are_drawn_and_a_drag_between_them_links() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(two_node_snapshot(), &mut atlas);
    let view = region.node_view();
    let output = view.region_point(-60.0, 20.0);
    let input = view.region_point(60.0, 10.0);

    let commands = drag(&mut region, &mut atlas, output, point(input.x + 3.0, input.y - 2.0));

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::Link {
            from: OwnedSocketEnd { node: 1, socket: "Result".to_owned() },
            to: OwnedSocketEnd { node: 2, socket: "Value".to_owned() },
            picked_up: None,
        }]
    );

    Ok(())
}

#[test]
fn dragging_a_linked_input_into_empty_space_unlinks_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = two_node_snapshot();

    snapshot.links.push(DrawnLink {
        from_node: 1,
        from_socket: "Result".to_owned(),
        to_node: 2,
        to_socket: "Value".to_owned(),
        from: [-60.0, 20.0],
        to: [60.0, 10.0],
        valid: true,
        ..DrawnLink::default()
    });

    let mut region = region_with(snapshot, &mut atlas);
    let view = region.node_view();

    let commands = drag(&mut region, &mut atlas, view.region_point(60.0, 10.0), view.region_point(20.0, 200.0));

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::Unlink { to: OwnedSocketEnd { node: 2, socket: "Value".to_owned() } }]
    );

    Ok(())
}

#[test]
fn dragging_a_node_selects_it_moves_it_on_screen_and_translates_on_release() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let view = region.node_view();
    let start = view.region_point(70.0, -90.0);

    let mut commands = region.respond(&press(start)).commands;

    commands.extend(region.respond(&moved(point(start.x + 40.0, start.y + 20.0))).commands);

    let moved_rect = view.region_rect(&TreeRect { left: 40.0, top: -20.0, width: 140.0, height: 100.0 });

    assert!(has_box_at(&mut region, &mut atlas, moved_rect));
    commands.extend(region.respond(&release(point(start.x + 40.0, start.y + 20.0))).commands);

    assert_eq!(
        operators_of(&commands),
        vec![
            NodeEditorOperator::SelectClick { node: Some(1), extend: false, deselect_all: true },
            NodeEditorOperator::Translate { offset: [40.0, -20.0], snap: false, detach_links: false, insert: None },
        ]
    );

    Ok(())
}

#[test]
fn a_box_drag_on_empty_space_selects_in_tree_units() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let view = region.node_view();
    let from = view.region_point(-50.0, 50.0);
    let to = view.region_point(200.0, -150.0);

    let commands = drag(&mut region, &mut atlas, from, to);

    assert_eq!(
        operators_of(&commands),
        vec![NodeEditorOperator::SelectBox { corners: [[-50.0, 50.0], [200.0, -150.0]], mode: SelectMode::Set }]
    );

    Ok(())
}

#[test]
fn a_middle_drag_pans_the_canvas_without_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let before = region.node_view();
    let start = point(100.0, 100.0);

    let mut commands =
        region.respond(&press_with(start, LogicalPointerButton::Middle, KeyModifiers::default(), 1)).commands;

    commands.extend(region.respond(&moved(point(150.0, 130.0))).commands);
    commands.extend(region.respond(&release(point(150.0, 130.0))).commands);

    let after = region.node_view();

    assert!(commands.is_empty());
    assert_eq!((after.offset_x - before.offset_x, after.offset_y - before.offset_y), (50.0, 30.0));

    Ok(())
}

#[test]
fn delete_and_select_all_keys_run_their_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);

    let deleted = region.respond(&RegionEvent::KeyPressed { key: "x".to_owned(), modifiers: KeyModifiers::default() });
    let selected = region.respond(&RegionEvent::KeyPressed { key: "a".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(operators_of(&deleted.commands), vec![NodeEditorOperator::Delete]);
    assert_eq!(operators_of(&selected.commands).len(), 1);

    Ok(())
}

#[test]
fn a_checkbox_row_in_a_node_sets_its_socket_value() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let view = region.node_view();
    let checkbox = view.region_point(14.0, -60.0);

    let commands = click(&mut region, &mut atlas, checkbox);
    let path = NodeValuePath::Socket {
        node: 1,
        side: SocketSideWord::Input,
        kind: "boolean".to_owned(),
        socket: "Clamp".to_owned(),
    };

    assert_eq!(
        commands,
        vec![RegionCommand::SetProperty { field: path.to_path().into(), value: ShownValue::Flag(true), gesture: None }]
    );

    Ok(())
}

#[test]
fn dragging_a_number_row_sets_the_socket_value_as_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let view = region.node_view();
    let field = view.region_point(70.0, -80.0);

    let commands = drag(&mut region, &mut atlas, field, point(field.x + 60.0, field.y));
    let changes: Vec<(&str, Option<u64>)> = commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, gesture, .. } => Some((path.path(), *gesture)),
            _ => None,
        })
        .collect();

    assert!(!changes.is_empty());
    assert!(changes.iter().all(|(path, gesture)| *path == "node.1.input.float.Amount" && gesture.is_some()));
    assert!(changes.windows(2).all(|pair| pair[0].1 == pair[1].1));

    Ok(())
}

#[test]
fn the_snap_toggle_is_kept_by_the_region() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let snap = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "view.use_snap")
        .map(|target| point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height))
        .ok_or("no snap toggle")?;

    let commands = click(&mut region, &mut atlas, snap);

    assert!(commands.is_empty());
    assert!(region.snaps());

    Ok(())
}

#[test]
fn the_sidebar_shows_the_active_node_name_field() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = one_node_snapshot();

    snapshot.nodes[0].active = true;
    snapshot.nodes[0].selected = true;

    let mut region = region_with(snapshot, &mut atlas);

    region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: KeyModifiers::default() });

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let name = laid.hits.targets.iter().find(|target| target.control_id == "node.1.name").ok_or("no name field")?;

    assert!(name.rect.x >= 800.0 - 240.0);

    Ok(())
}

#[test]
fn a_thirty_node_tree_is_laid_out_in_under_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let first = tree_of(30);
    let mut second = first.clone();

    second.nodes[0].selected = true;

    let mut region = region_with(first.clone(), &mut atlas);
    let mut timings = Vec::new();

    for round in 0..21 {
        region.adopt(if round % 2 == 0 { second.clone() } else { first.clone() });

        let started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        timings.push(started.elapsed());
    }

    timings.sort();

    let median = timings[timings.len() / 2];

    println!("30-node layout median {median:?}");

    assert!(median < LAYOUT_BUDGET, "median {median:?}");

    Ok(())
}

fn header_targets(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> Vec<(String, PointRect)> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.rect.y < HEADER_POINTS)
        .map(|target| (target.control_id.clone(), target.rect))
        .collect()
}

fn drawn_icons(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> Vec<(String, PointRect)> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some((mark.icon.clone(), mark.rect)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_header_starts_with_the_editor_type_and_draws_its_menus_plain() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let targets = header_targets(&mut region, &mut atlas);
    let order: Vec<&str> = targets.iter().take(6).map(|(control_id, _)| control_id.as_str()).collect();
    let view_menu = targets.iter().find(|(control_id, _)| control_id == "menu.NODE_MT_view").ok_or("no View")?.1;
    let boxes_behind_view = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::RoundBox(shape) if shape.rect == view_menu))
        .count();
    let icons = drawn_icons(&mut region, &mut atlas);

    assert_eq!(
        order,
        vec![
            "menu.editor_type",
            "header.shader_type",
            "menu.NODE_MT_view",
            "menu.NODE_MT_select",
            "menu.NODE_MT_add",
            "menu.NODE_MT_node"
        ]
    );
    assert_eq!(boxes_behind_view, 0);
    assert!(icons.iter().any(|(icon, rect)| icon == "NODE_MATERIAL" && rect.y < HEADER_POINTS));
    assert!(icons.iter().any(|(icon, rect)| icon == "OBJECT_DATA" && rect.y < HEADER_POINTS));

    Ok(())
}

#[test]
fn the_compositor_header_names_its_backdrop_and_its_scene_scope() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = NodeEditorSnapshot { kind: NodeEditorKind::Compositor, ..one_node_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);
    let targets = region.laid_out(&REGION_VIEW, &mut atlas).hits.targets.clone();
    let scope =
        targets.iter().find(|target| target.control_id == "header.node_tree_sub_type").ok_or("no Scene picker")?;
    let backdrop = targets.iter().find(|target| target.control_id == "view.show_backdrop").ok_or("no Backdrop")?;
    let channels =
        targets.iter().find(|target| target.control_id == "view.backdrop_channels").ok_or("no channel menu")?;

    assert!(!scope.enabled);
    assert!(backdrop.rect.width > 40.0);
    assert_eq!(channels.rect.x, backdrop.rect.max_x());

    Ok(())
}

#[test]
fn the_context_path_draws_an_icon_before_each_title() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let crumb = |title: &str, icon: &str| PathCrumb { title: title.to_owned(), icon: icon.to_owned() };
    let snapshot = NodeEditorSnapshot {
        context_path: vec![crumb("Cube", "OBJECT_DATA"), crumb("Cube", "MESH_DATA"), crumb("Material", "MATERIAL")],
        ..one_node_snapshot()
    };
    let mut region = region_with(snapshot, &mut atlas);
    let crumbs: Vec<String> = drawn_icons(&mut region, &mut atlas)
        .into_iter()
        .filter(|(_, rect)| rect.y > HEADER_POINTS && rect.y < HEADER_POINTS + 40.0)
        .map(|(icon, _)| icon)
        .collect();

    assert_eq!(crumbs, vec!["OBJECT_DATA", "RIGHTARROW", "MESH_DATA", "RIGHTARROW", "MATERIAL"]);

    Ok(())
}

#[test]
fn a_header_menu_opens_from_a_press_that_no_pointer_move_came_before() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let targets = header_targets(&mut region, &mut atlas);
    let view_menu = targets.iter().find(|(control_id, _)| control_id == "menu.NODE_MT_view").ok_or("no View")?.1;
    let centre = RegionPoint { x: view_menu.x + 0.5 * view_menu.width, y: view_menu.y + 0.5 * view_menu.height };
    let mut commands = region.respond(&press(centre)).commands;

    region.laid_out(&REGION_VIEW, &mut atlas);
    commands.extend(region.respond(&release(centre)).commands);

    assert_eq!(operators_of(&commands), vec![NodeEditorOperator::OpenMenu { menu: "NODE_MT_view".to_owned() }]);

    Ok(())
}

#[test]
fn a_click_on_the_backdrop_button_turns_the_backdrop_on() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = NodeEditorSnapshot { kind: NodeEditorKind::Compositor, ..one_node_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);
    let backdrop = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "view.show_backdrop")
        .map(|target| target.rect)
        .ok_or("no Backdrop")?;
    let before = region.options().shows_backdrop;

    click(
        &mut region,
        &mut atlas,
        RegionPoint { x: backdrop.x + 0.5 * backdrop.width, y: backdrop.y + 0.5 * backdrop.height },
    );

    assert_ne!(region.options().shows_backdrop, before);

    Ok(())
}

#[test]
fn a_header_options_menu_draws_the_reference_s_chevron_pair_and_no_disclosure_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let header_icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.rect.max_y() <= HEADER_POINTS => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();
    let chevrons = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::MenuChevron(chevron) => Some(chevron),
            _ => None,
        })
        .filter(|chevron| chevron.button.max_y() <= HEADER_POINTS)
        .count();

    assert!(
        !header_icons.contains(&"DOWNARROW_HLT"),
        "ICON_DOWNARROW_HLT is the panel disclosure icon alone \
         (blender/source/blender/editors/interface/interface_layout.cc:5021, \
         blender/source/blender/editors/interface/interface_panel.cc:1151): {header_icons:?}"
    );
    assert!(
        chevrons > 0,
        "an icon-less forced menu draws shape_preset_trias_from_rect_menu pairs \
         (blender/source/blender/editors/interface/interface_layout.cc:2966-2998, \
         blender/source/blender/editors/interface/interface_widgets.cc:4160-4186)"
    );

    Ok(())
}

#[test]
fn the_compositor_header_draws_its_recorded_controls_in_the_reference_s_order() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = NodeEditorSnapshot { kind: NodeEditorKind::Compositor, ..one_node_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);
    let targets = header_targets(&mut region, &mut atlas);
    let position = |wanted: &str| targets.iter().position(|(control_id, _)| control_id == wanted);
    let order = [
        "menu.editor_type",
        "header.node_tree_sub_type",
        "menu.NODE_MT_view",
        "view.show_backdrop",
        "view.backdrop_channels",
        "view.show_gizmo",
        "view.use_snap",
        "view.show_overlays",
    ];
    let found: Vec<Option<usize>> = order.iter().map(|control_id| position(control_id)).collect();

    assert!(found.iter().all(Option::is_some), "{order:?} {targets:?}");
    assert!(found.windows(2).all(|pair| pair[0] < pair[1]), "{found:?}");

    Ok(())
}

#[test]
fn an_unchanged_frame_after_the_recorded_header_repaints_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_node_snapshot(), &mut atlas);
    let first = header_targets(&mut region, &mut atlas);

    region.note_painted();

    let second = header_targets(&mut region, &mut atlas);

    assert!(!region.needs_paint());
    assert_eq!(first, second);

    Ok(())
}
