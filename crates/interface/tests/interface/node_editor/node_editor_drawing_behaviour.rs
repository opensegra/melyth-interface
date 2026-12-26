use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{
    DrawnLink, DrawnNode, DrawnSocket, NodeEditorKind, NodeEditorSnapshot, NodeHeaderSnapshot, TreeRect, ZoneShape,
};
use melyth_interface::node_editor::node_metrics::{FILL_PADDING_VIEW_UNITS, NodeMetrics, PREVIEW_OUTLINE_VIEW_UNITS};
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, PictureId, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };
const CANVAS_BACK: Rgba = Rgba::new(26.0 / 255.0, 26.0 / 255.0, 26.0 / 255.0, 1.0);
const FAINT_OUTLINE: Rgba = Rgba::new(1.0, 1.0, 1.0, 38.0 / 255.0);
const SELECTED_OUTLINE: Rgba = Rgba::new(237.0 / 255.0, 87.0 / 255.0, 0.0, 1.0);
const CLASS_COLOUR: Rgba = Rgba::new(0.2, 0.4, 0.3, 1.0);
const GRID_DOT: Rgba = Rgba::new(48.0 / 255.0, 48.0 / 255.0, 48.0 / 255.0, 1.0);
const CHECKER_DARK: Rgba = Rgba::new(100.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0, 1.0);
const CHECKER_LIGHT: Rgba = Rgba::new(160.0 / 255.0, 160.0 / 255.0, 160.0 / 255.0, 1.0);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn plain_node(identifier: i32, left: f32, top: f32) -> DrawnNode {
    DrawnNode {
        identifier,
        name: format!("Math.{identifier}"),
        title: "Add".to_owned(),
        rect: TreeRect { left, top, width: 140.0, height: 100.0 },
        header_colour: CLASS_COLOUR,
        sockets: vec![DrawnSocket {
            identifier: "Result".to_owned(),
            name: "Result".to_owned(),
            is_input: false,
            socket_type: "VALUE".to_owned(),
            tree_point: [left + 140.0, top - 30.0],
            ..DrawnSocket::default()
        }],
        ..DrawnNode::default()
    }
}

fn snapshot_of(nodes: Vec<DrawnNode>) -> NodeEditorSnapshot {
    NodeEditorSnapshot {
        kind: NodeEditorKind::Shader,
        tree: Some(7),
        header: NodeHeaderSnapshot { shows_menus: true, ..NodeHeaderSnapshot::default() },
        nodes,
        ..NodeEditorSnapshot::default()
    }
}

fn region_with(snapshot: NodeEditorSnapshot, atlas: &mut GlyphAtlas) -> NodeEditorRegion {
    let mut region = NodeEditorRegion::new();

    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn round_boxes(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> Vec<RoundBox> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

fn lines(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas) -> Vec<LineSegment> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(segment) => Some(segment.clone()),
            _ => None,
        })
        .collect()
}

fn node_rect(region: &NodeEditorRegion, node: &DrawnNode) -> PointRect {
    region.node_view().region_rect(&node.rect)
}

fn outline_of(shapes: &[RoundBox], rect: PointRect, pixel: f32) -> Option<Rgba> {
    shapes
        .iter()
        .find(|shape| {
            (shape.rect.x - (rect.x - pixel)).abs() < 0.01
                && (shape.rect.width - (rect.width + 2.0 * pixel)).abs() < 0.01
                && shape.outline.alpha > 0.0
        })
        .map(|shape| shape.outline)
}

fn picture_rect(region: &mut NodeEditorRegion, atlas: &mut GlyphAtlas, picture: PictureId) -> Option<PointRect> {
    region.laid_out(&REGION_VIEW, atlas).draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::Picture(mark) if mark.picture == picture => Some(mark.rect),
        _ => None,
    })
}

fn rings_around(shapes: &[RoundBox], rect: PointRect) -> usize {
    let centre_x = rect.x + 0.5 * rect.width;
    let centre_y = rect.y + 0.5 * rect.height;

    shapes
        .iter()
        .filter(|shape| {
            shape.outline.alpha > 0.0
                && shape.rect.width > rect.width
                && (shape.rect.x + 0.5 * shape.rect.width - centre_x).abs() < 0.01
                && (shape.rect.y + 0.5 * shape.rect.height - centre_y).abs() < 0.01
        })
        .count()
}

fn fill_of(shapes: &[RoundBox], rect: PointRect) -> Option<RoundBox> {
    let padding = FILL_PADDING_VIEW_UNITS;

    shapes
        .iter()
        .find(|shape| {
            (shape.rect.x - (rect.x - padding)).abs() < 0.01
                && (shape.rect.width - (rect.width + 2.0 * padding)).abs() < 0.01
                && (shape.rect.height - (rect.height + 2.0 * padding)).abs() < 0.01
        })
        .cloned()
}

#[test]
fn node_metrics_come_from_the_widget_unit() {
    let standard = NodeMetrics::of_widget_unit(20.0);
    let larger = NodeMetrics::of_widget_unit(30.0);

    assert_eq!(standard.corner_radius_points(), 4.0);
    assert_eq!(standard.socket_radius_points(), 5.0);
    assert_eq!(standard.row_height_points(), 20.0);
    assert_eq!(standard.title_inset_points(), 24.0);
    assert_eq!(standard.header_icon_points(), 16.0);
    assert_eq!(standard.pixel_points(), 1.0);
    assert_eq!(larger.corner_radius_points(), 6.0);
    assert_eq!(larger.socket_radius_points(), 7.5);
    assert_eq!(larger.row_height_points(), 30.0);
    assert_eq!(larger.title_inset_points(), 36.0);
    assert_eq!(larger.pixel_points(), 1.5);
}

#[test]
fn the_snap_grid_step_follows_the_interface_scale_not_the_widget_unit() {
    let standard = NodeMetrics::of_widget_unit(20.0);
    let larger = NodeMetrics::of_widget_unit(30.0);

    assert_eq!(standard.grid_step_points(), 20.0);
    assert_eq!(larger.grid_step_points(), 20.0);
}

#[test]
fn a_larger_widget_unit_grows_the_node_radius_and_header() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let node = plain_node(1, 0.0, 0.0);
    let mut region = region_with(snapshot_of(vec![node.clone()]), &mut atlas);
    let standard = fill_of(&round_boxes(&mut region, &mut atlas), node_rect(&region, &node))
        .ok_or("no node body at the standard unit")?;

    region.set_theme(InterfaceTheme { widget_unit_points: 30.0, ..*default_theme() });
    region.laid_out(&REGION_VIEW, &mut atlas);

    let grown =
        fill_of(&round_boxes(&mut region, &mut atlas), node_rect(&region, &node)).ok_or("no node body at unit 30")?;
    let headers = round_boxes(&mut region, &mut atlas);
    let header = headers
        .iter()
        .find(|shape| shape.corners == RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0))
        .ok_or("no node header")?;

    assert_eq!(standard.radius_points, 4.0 + FILL_PADDING_VIEW_UNITS);
    assert_eq!(grown.radius_points, 6.0 + FILL_PADDING_VIEW_UNITS);
    assert!(
        (header.rect.height - (30.0 + 2.0 * FILL_PADDING_VIEW_UNITS)).abs() < 0.01,
        "header height {}",
        header.rect.height
    );

    Ok(())
}

#[test]
fn an_unselected_node_keeps_a_faint_outline_and_selection_recolours_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let node = plain_node(1, 0.0, 0.0);
    let mut region = region_with(snapshot_of(vec![node.clone()]), &mut atlas);
    let rect = node_rect(&region, &node);
    let shapes = round_boxes(&mut region, &mut atlas);
    let plain = outline_of(&shapes, rect, 1.0).ok_or("no outline on the unselected node")?;
    let outlines = rings_around(&shapes, rect);

    let mut selected = plain_node(1, 0.0, 0.0);

    selected.selected = true;

    let mut region = region_with(snapshot_of(vec![selected]), &mut atlas);
    let shapes = round_boxes(&mut region, &mut atlas);
    let picked = outline_of(&shapes, rect, 1.0).ok_or("no outline on the selected node")?;
    let rings = rings_around(&shapes, rect);

    assert_eq!(plain, FAINT_OUTLINE);
    assert_eq!(picked, SELECTED_OUTLINE);
    assert_eq!(outlines, 1);
    assert_eq!(rings, 1);

    Ok(())
}

#[test]
fn a_muted_node_blends_its_header_and_body_towards_the_canvas() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut muted = plain_node(1, 0.0, 0.0);

    muted.muted = true;

    let mut region = region_with(snapshot_of(vec![muted.clone()]), &mut atlas);
    let rect = node_rect(&region, &muted);
    let shapes = round_boxes(&mut region, &mut atlas);
    let header = shapes
        .iter()
        .find(|shape| shape.corners == RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0))
        .ok_or("no muted header")?;
    let body = fill_of(&shapes, rect).ok_or("no muted body")?;
    let expected_header_red = CLASS_COLOUR.red + (CANVAS_BACK.red - CLASS_COLOUR.red) * 0.6;

    assert!((header.fill_top.red - expected_header_red).abs() < 0.001, "header red {}", header.fill_top.red);
    assert!((header.fill_top.alpha - 0.8).abs() < 0.001, "header alpha {}", header.fill_top.alpha);
    assert!(body.fill_top.red < 0.19 && body.fill_top.red > CANVAS_BACK.red, "body red {}", body.fill_top.red);

    Ok(())
}

#[test]
fn a_collapsed_node_is_one_all_round_box_in_the_header_colour() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut collapsed = plain_node(1, 0.0, 0.0);

    collapsed.collapsed = true;
    collapsed.rect.height = 20.0;

    let mut region = region_with(snapshot_of(vec![collapsed.clone()]), &mut atlas);
    let rect = node_rect(&region, &collapsed);
    let shapes = round_boxes(&mut region, &mut atlas);
    let whole = fill_of(&shapes, rect).ok_or("no collapsed box")?;
    let header_boxes = shapes
        .iter()
        .filter(|shape| shape.corners == RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0))
        .count();

    assert_eq!(whole.corners, RoundedCorners::ALL);
    assert_eq!(whole.fill_top, CLASS_COLOUR);
    assert_eq!(header_boxes, 0);

    Ok(())
}

#[test]
fn the_canvas_is_cleared_to_the_reference_back_colour_and_the_grid_fades_by_level() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_of(vec![plain_node(1, 0.0, 0.0)]), &mut atlas);
    let shapes = round_boxes(&mut region, &mut atlas);
    let canvas = shapes.first().ok_or("nothing drawn")?;
    let dots: Vec<&RoundBox> = shapes
        .iter()
        .filter(|shape| {
            shape.fill_top.red == GRID_DOT.red
                && shape.fill_top.green == GRID_DOT.green
                && (shape.radius_points - 0.5 * shape.rect.width).abs() < 0.001
        })
        .collect();
    let sizes: Vec<f32> = {
        let mut widths: Vec<f32> = dots.iter().map(|dot| dot.rect.width).collect();

        widths.sort_by(f32::total_cmp);
        widths.dedup();

        widths
    };

    assert_eq!(canvas.fill_top, CANVAS_BACK);
    assert!(!dots.is_empty(), "no round grid dots");
    assert!(sizes.len() >= 2, "one dot size only: {sizes:?}");

    for _ in 0..40 {
        region.respond(&RegionEvent::ModifiedScroll {
            point: RegionPoint { x: 400.0, y: 300.0 },
            delta_x_points: 0.0,
            delta_y_points: -20.0,
            modifiers: KeyModifiers { control: true, ..KeyModifiers::default() },
        });
    }

    let zoomed_out = round_boxes(&mut region, &mut atlas);
    let faded = zoomed_out.iter().any(|shape| {
        shape.fill_top.red == GRID_DOT.red
            && (shape.radius_points - 0.5 * shape.rect.width).abs() < 0.001
            && shape.fill_top.alpha < 1.0
    });

    assert!(region.node_view().zoom < 0.16, "zoom {}", region.node_view().zoom);
    assert!(faded, "no faded grid level when zoomed out");

    Ok(())
}

#[test]
fn a_field_link_is_dashed_by_length_and_a_plain_link_is_not() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let link = |field: bool| DrawnLink {
        from_node: 1,
        from_socket: "Result".to_owned(),
        to_node: 2,
        to_socket: "Value".to_owned(),
        from: [140.0, -30.0],
        to: [400.0, -30.0],
        from_type: "VALUE".to_owned(),
        to_type: "VALUE".to_owned(),
        valid: true,
        field,
        ..DrawnLink::default()
    };
    let shown = |field: bool, atlas: &mut GlyphAtlas| {
        let mut snapshot = snapshot_of(vec![plain_node(1, 0.0, 0.0), plain_node(2, 400.0, 0.0)]);

        snapshot.links = vec![link(field)];

        let mut region = region_with(snapshot, atlas);

        lines(&mut region, atlas)
    };
    let plain = shown(false, &mut atlas);
    let dashed = shown(true, &mut atlas);
    let widest = plain.iter().map(|segment| segment.width_points).fold(0.0_f32, f32::max);
    let faded_pieces = dashed.iter().filter(|segment| segment.colour.alpha < 1.0).count();

    assert!((widest - 4.5).abs() < 0.001, "widest plain link pass {widest}");
    assert!(dashed.len() > plain.len(), "a dash never split a segment: {} vs {}", dashed.len(), plain.len());
    assert!(faded_pieces > 0, "no faded dash gaps");

    Ok(())
}

#[test]
fn a_link_on_a_selected_node_shifts_towards_the_edge_select_colour() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = snapshot_of(vec![plain_node(1, 0.0, 0.0), plain_node(2, 400.0, 0.0)]);

    snapshot.links = vec![DrawnLink {
        from_node: 1,
        from_socket: "Result".to_owned(),
        to_node: 2,
        to_socket: "Value".to_owned(),
        from: [140.0, -30.0],
        to: [400.0, -30.0],
        from_type: "VALUE".to_owned(),
        to_type: "VALUE".to_owned(),
        valid: true,
        ..DrawnLink::default()
    }];

    let mut plain_region = region_with(snapshot.clone(), &mut atlas);
    let plain = lines(&mut plain_region, &mut atlas);

    snapshot.nodes[0].selected = true;

    let mut selected_region = region_with(snapshot, &mut atlas);
    let selected = lines(&mut selected_region, &mut atlas);
    let brightest = |drawn: &[LineSegment]| {
        drawn
            .iter()
            .filter(|segment| (segment.width_points - 2.5).abs() < 0.001)
            .map(|segment| segment.colour.red)
            .fold(0.0_f32, f32::max)
    };

    assert!(brightest(&selected) > brightest(&plain), "{} vs {}", brightest(&selected), brightest(&plain));

    Ok(())
}

#[test]
fn a_zone_is_filled_once_and_lends_its_outline_to_the_nodes_inside_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let zone_colour = Rgba::new(0.4, 0.25, 0.38, 0.2);
    let mut snapshot = snapshot_of(vec![plain_node(1, 0.0, 0.0)]);

    snapshot.zones = vec![ZoneShape {
        outline: vec![[-40.0, 40.0], [200.0, 40.0], [200.0, -160.0], [-40.0, -160.0]],
        colour: zone_colour,
        theme_path: "",
        invalid: false,
    }];

    let node = snapshot.nodes[0].clone();
    let mut region = region_with(snapshot, &mut atlas);
    let rect = node_rect(&region, &node);
    let drawn_lines = lines(&mut region, &mut atlas);
    let shapes = round_boxes(&mut region, &mut atlas);
    let outline = outline_of(&shapes, rect, 1.0).ok_or("no node outline")?;
    let back_fills = drawn_lines.iter().filter(|segment| segment.colour == CANVAS_BACK).count();

    assert_eq!(back_fills, 0);
    assert_eq!(outline, Rgba::new(zone_colour.red, zone_colour.green, zone_colour.blue, 1.0));

    Ok(())
}

#[test]
fn a_node_preview_sits_on_an_alpha_checker_under_a_black_outline() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let node = DrawnNode { show_preview: true, preview: Some(PictureId(77)), ..plain_node(1, 0.0, 0.0) };
    let mut region = region_with(snapshot_of(vec![node]), &mut atlas);

    region.set_options(NodeAreaOptions { shows_previews: true, ..NodeAreaOptions::default() });
    region.laid_out(&REGION_VIEW, &mut atlas);

    let shapes = round_boxes(&mut region, &mut atlas);
    let dark = shapes.iter().filter(|shape| shape.fill_top == CHECKER_DARK).count();
    let light = shapes.iter().filter(|shape| shape.fill_top == CHECKER_LIGHT).count();
    let preview = picture_rect(&mut region, &mut atlas, PictureId(77)).ok_or("no preview picture")?;
    let outline = shapes
        .iter()
        .find(|shape| shape.outline == Rgba::new(0.0, 0.0, 0.0, 1.0) && (shape.radius_points - 2.0).abs() < 0.001)
        .ok_or("no black preview outline at half the basis radius")?;

    assert!(dark > 1, "no dark checker squares");
    assert!(light > 1, "no light checker squares");
    assert!(
        (outline.rect.width - (preview.width + 2.0 * PREVIEW_OUTLINE_VIEW_UNITS)).abs() < 0.01,
        "preview outline width {} against picture {}",
        outline.rect.width,
        preview.width
    );
    assert!(
        (outline.rect.x - (preview.x - PREVIEW_OUTLINE_VIEW_UNITS)).abs() < 0.01,
        "preview outline left {} against picture {}",
        outline.rect.x,
        preview.x
    );

    Ok(())
}

#[test]
fn a_group_node_draws_two_dimmer_copies_beneath_its_body() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let group = DrawnNode { group: Some(3), ..plain_node(1, 0.0, 0.0) };
    let plain = plain_node(2, 300.0, 0.0);
    let mut region = region_with(snapshot_of(vec![group.clone(), plain.clone()]), &mut atlas);
    let rect = node_rect(&region, &group);
    let beside = node_rect(&region, &plain);
    let shapes = round_boxes(&mut region, &mut atlas);
    let bottoms = RoundedCorners(RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0);
    let copies: Vec<&RoundBox> = shapes.iter().filter(|shape| shape.corners == bottoms).collect();
    let body = fill_of(&shapes, rect).ok_or("no group body")?;

    assert_eq!(copies.len(), 2, "expected two group copies");
    assert!(copies.iter().all(|copy| copy.rect.y >= rect.max_y() - 2.0), "a copy is not below the body");
    assert!(copies.iter().all(|copy| copy.rect.width < body.rect.width), "a copy is not narrower");
    assert!(copies.iter().all(|copy| copy.fill_top.red < body.fill_top.red), "a copy is not dimmer");
    assert!(
        shapes.iter().filter(|shape| shape.corners == bottoms && shape.rect.x > beside.x).count() == 0,
        "a plain node drew a group copy"
    );

    Ok(())
}
