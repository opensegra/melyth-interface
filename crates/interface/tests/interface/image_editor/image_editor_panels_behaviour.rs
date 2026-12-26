use melyth_action_values::document::preferences::mapping_edits::{CurveMappingEdit, CurveMappingOwner};
use melyth_action_values::grease_pencil::stereo_formats::{AnaglyphType, StereoDisplayMode};
use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorGizmoHandle;
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::data::{DataAction, FileAction};
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::image_editor_controls::{
    MODE_MENU, SCULPT_FALLOFF_CURVE, SHOW_PIXEL_COORDINATES, SIDEBAR_TAB, SLOT_RENAME, SLOT_ROW_PREFIX,
    SNAP_AFFECT_MOVE, SNAP_AFFECT_ROTATE, SNAP_AFFECT_SCALE, SNAP_BASE, SNAP_MENU, SNAP_ROTATION_INCREMENT,
    SNAP_ROTATION_PRECISION, SNAP_TARGET_GRID, SNAP_TARGET_INCREMENT, SNAP_TARGET_VERTEX, STEREO_DISPLAY_MODE,
    TOOL_GROUP_PREFIX,
};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::{
    ImageDetails, ImageSourceShown, MultiViewShown, RenderSlotShown, STEREO_VIEWS,
};
use melyth_interface::image_editor::image_editor_snapshot::{
    CORNER_VERTEX_SELECTED, ImageEditorSnapshot, ImageEntry, ShownPicture, UvMeshShown, UvToolsShown,
};
use melyth_interface::image_editor::node_gizmo_shown::{GizmoHandleShown, NodeGizmoShown};
use melyth_interface::image_editor::uv_editor_tools::UvEditorTool;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::layout_tree::{CurvePoints, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn plain() -> KeyModifiers {
    KeyModifiers::default()
}

fn press(at: RegionPoint, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers: plain(), clicks }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers: plain() }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: plain() }
}

fn chosen(control_id: &str, identifier: &str) -> RegionEvent {
    RegionEvent::MenuChosen { control_id: control_id.to_owned(), choice: MenuChoice::Value(identifier.to_owned()) }
}

fn region_with(is_uv_editor: bool, snapshot: ImageEditorSnapshot, atlas: &mut GlyphAtlas) -> ImageEditorRegion {
    let mut region = ImageEditorRegion::new(is_uv_editor);

    region.respond(&RegionEvent::Resized {
        width_points: REGION_VIEW.width_points,
        height_points: REGION_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn target_rect(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn requests(commands: &[RegionCommand]) -> Vec<Action> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::ImageEditor(command) } => {
                command.action().cloned()
            }
            _ => None,
        })
        .collect()
}

fn action_names(commands: &[RegionCommand]) -> Vec<String> {
    requests(commands).iter().map(|action| action.name().to_owned()).collect()
}

fn open_sidebar_tab(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, tab: &str) {
    if !region.settings().shows_sidebar {
        region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: plain() });
    }

    let tab_target = format!("{SIDEBAR_TAB}:{tab}");
    let Some(rect) = target_rect(region, atlas, &tab_target) else {
        panic!("sidebar tab {tab_target} missing");
    };

    let at = centre_of(rect);

    region.respond(&press(at, 1));
    region.respond(&release(at));
    region.laid_out(&REGION_VIEW, atlas);
}

fn uv_snapshot() -> ImageEditorSnapshot {
    let mut mesh = UvMeshShown { object: "Grid".to_owned(), ..UvMeshShown::default() };

    mesh.corner_counts.push(4);
    mesh.uvs.extend([[0.2, 0.2], [0.6, 0.2], [0.6, 0.6], [0.2, 0.6]]);
    mesh.corner_flags.extend([CORNER_VERTEX_SELECTED; 4]);
    mesh.face_selected.push(true);

    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        uv_meshes: vec![mesh],
        ..ImageEditorSnapshot::default()
    }
}

fn picked_uv_tool(tool: UvEditorTool, atlas: &mut GlyphAtlas, snapshot: ImageEditorSnapshot) -> ImageEditorRegion {
    let mut region = region_with(true, snapshot, atlas);

    region.respond(&chosen(&format!("{TOOL_GROUP_PREFIX}Select Box"), "Select Box"));
    region.laid_out(&REGION_VIEW, atlas);

    let control_id = format!("image_editor.tool.{}", tool.title());

    if let Some(rect) = target_rect(&mut region, atlas, &control_id) {
        region.respond(&moved(centre_of(rect)));
        region.laid_out(&REGION_VIEW, atlas);
        region.respond(&press(centre_of(rect), 1));
        region.respond(&release(centre_of(rect)));
        region.laid_out(&REGION_VIEW, atlas);
    }

    region
}

fn viewer_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry { id: 3, name: "Viewer Node".to_owned(), is_viewer: true, ..ImageEntry::default() }]
            .into(),
        active_texture_image: Some(3),
        picture: Some(ShownPicture {
            image: 3,
            width_pixels: 400,
            height_pixels: 200,
            display_aspect: [1.0, 1.0],
            has_pixels: true,
        }),
        ..ImageEditorSnapshot::default()
    }
}

#[test]
fn held_relax_keeps_dabbing_each_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = picked_uv_tool(UvEditorTool::Relax, &mut atlas, uv_snapshot());

    assert_eq!(region.settings().uv_tool, UvEditorTool::Relax);

    let at = region.view_transform().point_of_uv([0.4, 0.4]);

    region.respond(&moved(at));
    assert_eq!(
        action_names(&region.respond(&press(at, 1)).commands),
        vec!["begin_gesture", "realtime_drag_begin", "uv_sculpt"]
    );
    assert!(region.wants_frames());
    for _ in 0..3 {
        assert_eq!(action_names(&region.advance_time(1.0 / 60.0).commands), vec!["uv_sculpt"]);
    }

    assert_eq!(action_names(&region.respond(&release(at)).commands), vec!["end_gesture"]);
    assert!(!region.wants_frames());
    assert!(region.advance_time(1.0 / 60.0).commands.is_empty());

    let mut grab = picked_uv_tool(UvEditorTool::Grab, &mut atlas, uv_snapshot());

    grab.respond(&moved(at));
    grab.respond(&press(at, 1));
    assert!(!grab.wants_frames(), "Grab moves only with the pointer");

    Ok(())
}

#[test]
fn custom_falloff_draws_the_curve_widget_and_edits_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = uv_snapshot();

    snapshot.uv_sculpt.falloff = "custom".to_owned();
    snapshot.uv_sculpt.falloff_curve = vec![CurvePoints {
        points: vec![[0.0, 1.0], [1.0, 0.0]],
        selected: vec![false, false],
        ..CurvePoints::default()
    }];

    let mut region = picked_uv_tool(UvEditorTool::Relax, &mut atlas, snapshot);

    open_sidebar_tab(&mut region, &mut atlas, "tool");

    let curve = target_rect(&mut region, &mut atlas, SCULPT_FALLOFF_CURVE).ok_or("curve widget missing")?;

    assert!(curve.x >= REGION_VIEW.width_points - 240.0 && curve.height > 60.0);

    let start = RegionPoint { x: curve.x + 0.25 * curve.width, y: curve.y + 0.5 * curve.height };
    let end = RegionPoint { x: start.x + 10.0, y: start.y };

    region.respond(&moved(start));

    let mut commands = region.respond(&press(start, 1)).commands;

    commands.extend(region.respond(&moved(end)).commands);
    commands.extend(region.respond(&release(end)).commands);

    let edits = requests(&commands);

    assert_eq!(edits.len(), 2, "a click and a drag, got {edits:?}");
    let [
        Action::Data(DataAction::EditCurveMapping {
            owner: CurveMappingOwner::UvSculpt,
            edit: CurveMappingEdit::Click { .. },
            gesture: clicked,
        }),
        Action::Data(DataAction::EditCurveMapping {
            owner: CurveMappingOwner::UvSculpt,
            edit: CurveMappingEdit::DragSelection { .. },
            gesture: dragged,
        }),
    ] = edits.as_slice()
    else {
        return Err(format!("expected a click then a drag on the sculpt falloff, got {edits:?}").into());
    };

    assert_eq!(clicked, dragged);

    Ok(())
}

#[test]
fn active_node_gizmo_drags_the_viewer_cage() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, viewer_snapshot(), &mut atlas);
    let request = region.snapshot_request();
    let points_per_pixel = request.node_gizmo_points_per_pixel.ok_or("the viewer asks for its gizmo")?;

    assert!(points_per_pixel > 0.0);

    let mut shown = viewer_snapshot();

    shown.node_gizmo = Some(NodeGizmoShown {
        node: 5,
        kind: "box_mask".to_owned(),
        image_size: [400.0, 200.0],
        outline: Some([[100.0, 50.0], [300.0, 50.0], [300.0, 150.0], [100.0, 150.0]]),
        is_circle: false,
        rotate_handle: Some([200.0, 170.0]),
        handles: vec![GizmoHandleShown {
            handle: CompositorGizmoHandle::Translate,
            quad: Some([[110.0, 60.0], [290.0, 60.0], [290.0, 140.0], [110.0, 140.0]]),
            centre: None,
            radii: None,
        }],
    });
    shown.answered = request;
    region.adopt(shown);
    region.laid_out(&REGION_VIEW, &mut atlas);

    let view = region.view_transform();
    let start = view.point_of_uv([0.5, 0.5]);
    let end = view.point_of_uv([0.6, 0.5]);

    assert_eq!(action_names(&region.respond(&press(start, 1)).commands), vec!["begin_gesture", "realtime_drag_begin"]);

    let dragged = requests(&region.respond(&moved(end)).commands);
    let [drag] = dragged.as_slice() else { return Err(format!("expected one drag, got {dragged:?}").into()) };

    let Action::Node(NodeAction::DragCompositorGizmo {
        node: 5,
        handle: CompositorGizmoHandle::Translate,
        end: end_pixels,
        ..
    }) = drag
    else {
        return Err(format!("expected a translate drag of node 5, got {drag:?}").into());
    };

    assert!((end_pixels[0] - 240.0).abs() < 0.5 && (end_pixels[1] - 100.0).abs() < 0.5);
    assert_eq!(action_names(&region.respond(&release(end)).commands), vec!["end_gesture"]);

    Ok(())
}

#[test]
fn multi_view_rows_set_the_whole_stereo_format() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = viewer_snapshot();

    snapshot.images[0].is_viewer = false;

    let mut details = ImageDetails { source: ImageSourceShown::File, ..ImageDetails::default() };

    details.multiview = MultiViewShown {
        scene_uses_views: true,
        uses_multiview: true,
        views_format: STEREO_VIEWS.to_owned(),
        ..MultiViewShown::default()
    };
    details.multiview.stereo.uses_squeezed_frame = true;
    snapshot.details = Some(details);

    let mut region = region_with(false, snapshot, &mut atlas);

    open_sidebar_tab(&mut region, &mut atlas, "image");

    target_rect(&mut region, &mut atlas, STEREO_DISPLAY_MODE).ok_or("stereo mode row missing")?;

    let commands = requests(&region.respond(&chosen(STEREO_DISPLAY_MODE, "SIDEBYSIDE")).commands);
    let [set] = commands.as_slice() else { return Err(format!("expected one setting, got {commands:?}").into()) };

    let Action::File(FileAction::SetImageSettings { stereo_3d_format: Some(format), .. }) = set else {
        return Err(format!("expected a stereo format setting, got {set:?}").into());
    };

    assert_eq!(format.display.display_mode, StereoDisplayMode::SideBySide);
    assert!(format.use_squeezed_frame);
    assert_eq!(format.display.anaglyph_type, AnaglyphType::RedCyan);

    Ok(())
}

#[test]
fn double_clicking_a_render_slot_renames_it_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = viewer_snapshot();

    snapshot.images[0] =
        ImageEntry { id: 3, name: "Render Result".to_owned(), is_render_result: true, ..ImageEntry::default() };
    snapshot.render_slots.slots = vec![
        RenderSlotShown { name: "Slot 1".to_owned(), is_rendered: true },
        RenderSlotShown { name: "Slot 2".to_owned(), is_rendered: false },
    ];

    let mut region = region_with(false, snapshot, &mut atlas);

    open_sidebar_tab(&mut region, &mut atlas, "image");

    let row = target_rect(&mut region, &mut atlas, &format!("{SLOT_ROW_PREFIX}1")).ok_or("slot row missing")?;

    region.respond(&moved(centre_of(row)));
    region.respond(&press(centre_of(row), 1));
    region.respond(&release(centre_of(row)));
    region.laid_out(&REGION_VIEW, &mut atlas);

    let started = region.respond(&press(centre_of(row), 2)).commands;

    assert_eq!(started, vec![RegionCommand::StartTextEditing { control_id: SLOT_RENAME.to_owned() }]);
    region.respond(&RegionEvent::TextTyped { text: "Final".to_owned() });

    let finished = region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: plain() }).commands;

    assert_eq!(finished.first(), Some(&RegionCommand::EndTextEditing));
    assert_eq!(
        requests(&finished),
        vec![Action::Interface(InterfaceAction::SetRenderSlot { index: 1, name: Some("Final".to_owned()) })]
    );

    Ok(())
}

#[test]
fn paint_mode_tool_tab_hosts_the_shared_brush_panels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, viewer_snapshot(), &mut atlas);

    assert!(region.tool_panels_mut().is_none());

    region.respond(&chosen(MODE_MENU, "paint"));
    open_sidebar_tab(&mut region, &mut atlas, "tool");
    assert!(region.shows_tool_panels());
    assert!(region.tool_panels_mut().is_some(), "the host feeds the brush panels through this");

    let mut uv_region = region_with(true, uv_snapshot(), &mut atlas);

    open_sidebar_tab(&mut uv_region, &mut atlas, "tool");
    assert!(uv_region.tool_panels_mut().is_none());

    Ok(())
}

#[test]
fn the_pixel_coordinates_row_follows_uv_editing_and_leaves_over_a_render() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editing = region_with(true, uv_snapshot(), &mut atlas);

    open_sidebar_tab(&mut editing, &mut atlas, "view");

    assert!(target_rect(&mut editing, &mut atlas, SHOW_PIXEL_COORDINATES).is_some(), "editing UVs shows the row");

    let mut outside = region_with(true, ImageEditorSnapshot { in_edit_mode: false, ..uv_snapshot() }, &mut atlas);

    open_sidebar_tab(&mut outside, &mut atlas, "view");

    assert!(target_rect(&mut outside, &mut atlas, SHOW_PIXEL_COORDINATES).is_none(), "object mode drops the row");

    let over_viewer = ImageEditorSnapshot { is_uv_editor: true, in_edit_mode: true, ..viewer_snapshot() };
    let mut viewing = region_with(true, over_viewer, &mut atlas);

    open_sidebar_tab(&mut viewing, &mut atlas, "view");

    assert!(
        target_rect(&mut viewing, &mut atlas, SHOW_PIXEL_COORDINATES).is_none(),
        "a viewer image is not UV editing"
    );

    Ok(())
}

#[test]
fn the_snapping_popover_draws_its_recorded_rows_with_the_rotation_increment_in_degrees() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tools = UvToolsShown { snap_increment: true, snap_rotation_increment_degrees: 15.0, ..UvToolsShown::default() };
    let mut region = region_with(true, ImageEditorSnapshot { uv_tools: tools, ..uv_snapshot() }, &mut atlas);
    let snapping = target_rect(&mut region, &mut atlas, SNAP_MENU).ok_or("snap menu missing")?;
    let at = centre_of(snapping);

    region.respond(&moved(at));
    region.respond(&press(at, 1));
    region.respond(&release(at));

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let shown: Vec<&str> = laid.hits.targets.iter().map(|target| target.control_id.as_str()).collect();

    for control_id in [
        SNAP_TARGET_INCREMENT,
        SNAP_TARGET_GRID,
        SNAP_TARGET_VERTEX,
        SNAP_BASE,
        SNAP_AFFECT_MOVE,
        SNAP_AFFECT_ROTATE,
        SNAP_AFFECT_SCALE,
        SNAP_ROTATION_INCREMENT,
        SNAP_ROTATION_PRECISION,
    ] {
        assert!(shown.contains(&control_id), "{control_id} is drawn from the recorded rows: {shown:?}");
    }

    let increment = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == SNAP_ROTATION_INCREMENT)
        .ok_or("rotation increment missing")?;
    let HitAction::SetProperty { control: PropertyControl::Number { maximum, unit, .. }, current, .. } =
        &increment.action
    else {
        return Err(format!("the rotation increment is a number: {:?}", increment.action).into());
    };

    assert_eq!(unit.as_deref(), Some("°"));
    assert_eq!(*maximum, 180.0);
    assert_eq!(current, &ShownValue::Real(15.0));

    Ok(())
}
