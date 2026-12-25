use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::data::FileAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions_core::uv::uv_action::{UvAction, UvSculptTool, UvSelectOperation, UvUnwrapMethod};
use melyth_interface_draw::draw_list::{DrawItem, TextFace};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::canvas_gestures::CanvasGesture;
use melyth_interface::image_editor::editor_icons::image_editor_icons;
use melyth_interface::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use melyth_interface::image_editor::image_editor_controls::ImageEditorPress;
use melyth_interface::image_editor::image_editor_controls::{
    GIZMO_MENU, GIZMO_SHOW_ACTIVE_NODE, GIZMO_SHOW_NAVIGATE, IMAGE_MENU, MODE_MENU, OVERLAY_MENU,
    OVERLAY_SUBDIVISIONS_X, OVERLAY_TILES_X, SNAP_MENU, SNAP_TARGET_GRID, TOOL_GROUP_PREFIX, TOOL_PREFIX, UV_MENU,
};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::ShownSampledPixel;
use melyth_interface::image_editor::image_editor_snapshot::{
    CORNER_VERTEX_SELECTED, ImageEditorSnapshot, ImageEntry, PaintHeaderRow, ShownPicture, UvMeshShown, UvToolsShown,
};
use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use melyth_interface::image_editor::image_tool_field::ImageToolField;
use melyth_interface::image_editor::popover_layout::PopoverKind;
use melyth_interface::image_editor::uv_editor_tools::OneShotSelect;
use melyth_interface::image_editor::uv_editor_tools::UvEditorTool;
use melyth_interface::image_editor_drawing::image_editor_colours::READOUT_BACK;
use melyth_interface::layout::region_view::RegionView;
use melyth_actions::operator_ids::Action;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
pub(crate) const REGION_VIEW: RegionView =
    RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;

pub(crate) type TestOutcome = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

pub(crate) fn plain() -> KeyModifiers {
    KeyModifiers::default()
}

pub(crate) fn press_with(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

pub(crate) fn release_with(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers }
}

pub(crate) fn moved_with(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers }
}

pub(crate) fn press(at: RegionPoint) -> RegionEvent {
    press_with(at, plain())
}

pub(crate) fn release(at: RegionPoint) -> RegionEvent {
    release_with(at, plain())
}

pub(crate) fn moved(at: RegionPoint) -> RegionEvent {
    moved_with(at, plain())
}

fn picked(control_id: &str, menu_item: ImageMenuItem) -> RegionEvent {
    RegionEvent::MenuChosen {
        control_id: control_id.to_owned(),
        choice: MenuChoice::Region(PressedOperation::ImagePress(ImageEditorPress::MenuItem(menu_item))),
    }
}

pub(crate) fn chosen(control_id: &str, identifier: &str) -> RegionEvent {
    RegionEvent::MenuChosen { control_id: control_id.to_owned(), choice: MenuChoice::Value(identifier.to_owned()) }
}

fn grid_mesh(cells: u32) -> UvMeshShown {
    let mut mesh = UvMeshShown { object: "Grid".to_owned(), ..UvMeshShown::default() };
    let step = 1.0 / cells as f32;

    for row in 0..cells {
        for column in 0..cells {
            let (u, v) = (column as f32 * step, row as f32 * step);
            let selected = row == 0 && column == 0;

            mesh.corner_counts.push(4);
            mesh.uvs.extend([[u, v], [u + step, v], [u + step, v + step], [u, v + step]]);
            mesh.corner_flags.extend([if selected { CORNER_VERTEX_SELECTED } else { 0 }; 4]);
            mesh.face_selected.push(selected);
        }
    }

    mesh
}

pub(crate) fn uv_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        uv_tools: UvToolsShown { snap_increment: true, ..UvToolsShown::default() },
        uv_meshes: vec![grid_mesh(4)],
        ..ImageEditorSnapshot::default()
    }
}

pub(crate) fn picture_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry { id: 7, name: "Checker".to_owned(), ..ImageEntry::default() }].into(),
        active_texture_image: Some(7),
        picture: Some(ShownPicture {
            image: 7,
            width_pixels: 512,
            height_pixels: 256,
            display_aspect: [1.0, 1.0],
            has_pixels: true,
        }),
        ..ImageEditorSnapshot::default()
    }
}

pub(crate) fn region_with(
    is_uv_editor: bool,
    snapshot: ImageEditorSnapshot,
    atlas: &mut GlyphAtlas,
) -> ImageEditorRegion {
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

pub(crate) fn target_rect(
    region: &mut ImageEditorRegion,
    atlas: &mut GlyphAtlas,
    control_id: &str,
) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

pub(crate) fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

pub(crate) fn click(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    region.respond(&moved(at));
    region.laid_out(&REGION_VIEW, atlas);

    let mut commands = region.respond(&press(at)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

pub(crate) fn drag_with(
    region: &mut ImageEditorRegion,
    atlas: &mut GlyphAtlas,
    path: &[RegionPoint],
    modifiers: KeyModifiers,
) -> Vec<RegionCommand> {
    let Some((first, rest)) = path.split_first() else { return Vec::new() };

    let mut commands = region.respond(&press_with(*first, modifiers)).commands;

    for at in rest {
        commands.extend(region.respond(&moved_with(*at, modifiers)).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands.extend(region.respond(&release_with(*rest.last().unwrap_or(first), modifiers)).commands);

    commands
}

pub(crate) fn drag(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, path: &[RegionPoint]) -> Vec<RegionCommand> {
    drag_with(region, atlas, path, plain())
}

fn editor_commands(commands: &[RegionCommand]) -> Vec<ImageEditorCommand> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::ImageEditor(command) } => Some(command.clone()),
            _ => None,
        })
        .collect()
}

pub(crate) fn requests(commands: &[RegionCommand]) -> Vec<Action> {
    editor_commands(commands).into_iter().filter_map(|command| command.action().cloned()).collect()
}

pub(crate) fn action_names(commands: &[RegionCommand]) -> Vec<String> {
    names_of(&requests(commands))
}

fn names_of(actions: &[Action]) -> Vec<String> {
    actions.iter().map(|action| action.name().to_owned()).collect()
}

pub(crate) fn pick_tool(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, tool: UvEditorTool) -> TestOutcome {
    let control_id = format!("{TOOL_PREFIX}{}", tool.title());
    let commands = match target_rect(region, atlas, &control_id) {
        Some(rect) => click(region, atlas, centre_of(rect)),
        None => {
            let flyout = format!("{TOOL_GROUP_PREFIX}Select Box");

            target_rect(region, atlas, &flyout).ok_or(flyout.clone())?;

            let commands = region.respond(&chosen(&flyout, tool.title())).commands;

            region.laid_out(&REGION_VIEW, atlas);

            commands
        }
    };

    assert!(commands.is_empty(), "picking a UV tool changes only the area, got {commands:?}");
    assert_eq!(region.settings().uv_tool, tool);
    target_rect(region, atlas, &control_id).ok_or("the picked tool shows in its slot")?;

    Ok(())
}

#[test]
fn tool_column_lists_the_uv_tools_and_switches_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let canvas = region.view_transform().canvas;

    for title in ["Cursor", "Move", "Rotate", "Scale", "Transform", "Rip Region", "Grab", "Relax", "Pinch"] {
        let rect = target_rect(&mut region, &mut atlas, &format!("{TOOL_PREFIX}{title}")).ok_or(title)?;
        assert!(rect.x < canvas.x + 50.0 && rect.y >= canvas.y, "{title} sits in the column at the canvas's left");
    }

    assert_eq!(region.active_tool().as_deref(), Some("Select Box"));
    pick_tool(&mut region, &mut atlas, UvEditorTool::Cursor)?;

    let view = region.view_transform();

    click(&mut region, &mut atlas, view.point_of_uv([0.5, 0.25]));

    let cursor = region.settings().uv_cursor;

    assert!((cursor[0] - 0.5).abs() < 1e-3 && (cursor[1] - 0.25).abs() < 1e-3);

    let icons = image_editor_icons();

    assert!(icons.contains(&"ops.generic.cursor") && icons.contains(&"brush.uv_sculpt.grab"));

    Ok(())
}

#[test]
fn circle_and_lasso_tools_select_by_region() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    pick_tool(&mut region, &mut atlas, UvEditorTool::SelectCircle)?;

    let view = region.view_transform();

    let path = [view.point_of_uv([0.2, 0.2]), view.point_of_uv([0.3, 0.3])];
    let actions = requests(&drag(&mut region, &mut atlas, &path));

    assert_eq!(actions.iter().map(Action::name).collect::<Vec<_>>(), vec!["uv_select_circle", "uv_select_circle"]);
    assert!(matches!(actions[0], Action::Uv(UvAction::SelectCircle { mode: Some(UvSelectOperation::Set), .. })));
    assert!(matches!(actions[1], Action::Uv(UvAction::SelectCircle { mode: Some(UvSelectOperation::Add), .. })));

    pick_tool(&mut region, &mut atlas, UvEditorTool::SelectLasso)?;

    let lasso = [
        view.point_of_uv([0.1, 0.1]),
        view.point_of_uv([0.6, 0.1]),
        view.point_of_uv([0.6, 0.6]),
        view.point_of_uv([0.1, 0.6]),
    ];
    let commands = requests(&drag(&mut region, &mut atlas, &lasso));
    let [selected] = commands.as_slice() else { return Err(format!("expected one lasso, got {commands:?}").into()) };

    let Action::Uv(UvAction::SelectLasso { points, .. }) = selected else {
        return Err(format!("expected a lasso, got {selected:?}").into());
    };

    assert_eq!(points.len(), 4);

    Ok(())
}

#[test]
fn tweak_drag_moves_the_selection_in_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    pick_tool(&mut region, &mut atlas, UvEditorTool::Tweak)?;

    let view = region.view_transform();

    let path = [view.point_of_uv([0.0, 0.0]), view.point_of_uv([0.05, 0.0]), view.point_of_uv([0.1, 0.0])];
    let commands = requests(&drag(&mut region, &mut atlas, &path));
    let names: Vec<&str> = commands.iter().map(Action::name).collect();

    assert_eq!(names, vec!["begin_gesture", "realtime_drag_begin", "uv_transform", "uv_transform", "end_gesture"]);

    let gesture = commands[0].field("gesture");

    assert!(
        gesture.is_some()
            && commands
                .iter()
                .filter(|request| request.name() != "realtime_drag_begin")
                .all(|request| request.field("gesture") == gesture)
    );

    let total: f32 = commands
        .iter()
        .filter_map(|request| match request {
            Action::Uv(UvAction::Transform { translate: Some(step), .. }) => Some(step[0]),
            _ => None,
        })
        .sum();

    assert!((total - 0.1).abs() < 1e-3, "the steps add up to the drag, got {total}");

    Ok(())
}

#[test]
fn g_key_moves_with_the_pointer_until_a_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();
    let start = view.point_of_uv([0.5, 0.5]);

    region.respond(&moved(start));

    let begun =
        action_names(&region.respond(&RegionEvent::KeyPressed { key: "g".to_owned(), modifiers: plain() }).commands);

    assert_eq!(begun, vec!["begin_gesture", "realtime_drag_begin"]);
    assert!(matches!(region.gesture(), Some(CanvasGesture::Modal(modal)) if modal.follows_pointer));
    assert_eq!(action_names(&region.respond(&moved(view.point_of_uv([0.6, 0.5]))).commands), vec!["uv_transform"]);

    let ended = requests(&region.respond(&press(view.point_of_uv([0.6, 0.5]))).commands);

    assert!(matches!(ended.first(), Some(Action::Interface(InterfaceAction::EndGesture { cancel: false, .. }))));
    assert!(region.gesture().is_none());

    Ok(())
}

#[test]
fn sculpt_brush_dabs_and_shows_its_ring() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    pick_tool(&mut region, &mut atlas, UvEditorTool::Relax)?;

    let view = region.view_transform();

    let path = [view.point_of_uv([0.3, 0.3]), view.point_of_uv([0.35, 0.3])];
    let commands = requests(&drag(&mut region, &mut atlas, &path));
    let names: Vec<&str> = commands.iter().map(Action::name).collect();

    assert_eq!(names, vec!["begin_gesture", "realtime_drag_begin", "uv_sculpt", "uv_sculpt", "end_gesture"]);
    assert!(matches!(commands[2], Action::Uv(UvAction::Sculpt { tool: UvSculptTool::Relax, .. })));

    region.respond(&moved(view.point_of_uv([0.5, 0.5])));

    let ring_lines = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::Line(_)))
        .count();

    assert!(ring_lines >= 48, "the brush ring is drawn around the pointer");

    Ok(())
}

#[test]
fn uv_faces_are_filled_polygons() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    let polygons = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::Polygon(polygon) if polygon.points.len() == 4))
        .count();

    assert_eq!(polygons, 16, "one polygon per face of a 4 by 4 grid");

    Ok(())
}

#[test]
fn paint_mode_strokes_send_begin_move_and_end() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);

    region.respond(&chosen(MODE_MENU, "paint"));
    region.laid_out(&REGION_VIEW, &mut atlas);

    let view = region.view_transform();

    let path = [view.point_of_uv([0.5, 0.5]), view.point_of_uv([0.55, 0.5])];
    let commands = editor_commands(&drag(&mut region, &mut atlas, &path));
    let [
        ImageEditorCommand::PaintBegin { frame, point_pixels, .. },
        ImageEditorCommand::PaintMove { .. },
        ImageEditorCommand::PaintEnd { .. },
    ] = commands.as_slice()
    else {
        return Err(format!("expected a stroke, got {commands:?}").into());
    };

    assert_eq!(frame.image, 7);

    let image = view.image_rect();
    let expected_x = (image.x + 0.5 * image.width - view.canvas.x) * PIXELS_PER_POINT;

    assert!((point_pixels[0] - expected_x).abs() < 0.01);

    Ok(())
}

#[test]
fn sample_tool_asks_for_the_pixel_and_shows_the_readout() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let view = region.view_transform();
    let at = view.point_of_uv([0.25, 0.5]);

    region.respond(&press(at));
    assert_eq!(region.settings().sample_pixel, Some([128, 128]));
    assert_eq!(region.snapshot_request().sample_pixel, Some([128, 128]));
    assert!(region.wants_snapshot());

    let mut sampled = picture_snapshot();

    sampled.sample = Some(ShownSampledPixel {
        x: 128,
        y: 128,
        channels: 4,
        bytes: Some(vec![255, 0, 0, 255]),
        display: [1.0, 0.0, 0.0],
        ..Default::default()
    });
    sampled.answered = region.snapshot_request();
    region.adopt(sampled);

    let canvas = region.view_transform().canvas;
    let unit = reference_scale_roots().widget_unit_points();
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let band = laid
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) if shape.fill_top == READOUT_BACK => Some(shape.rect),
            _ => None,
        })
        .ok_or("no readout band")?;
    let swatch = laid
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) if shape.fill_top == Rgba::new(1.0, 0.0, 0.0, 1.0) => Some(shape.rect),
            _ => None,
        })
        .ok_or("no readout swatch")?;
    let monospaced = laid
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::StyledText(styled) if styled.face == TextFace::Monospace))
        .count();

    assert!((band.width - canvas.width).abs() < 0.01, "readout band width {}", band.width);
    assert!((band.height - unit).abs() < 0.01, "readout band height {}", band.height);
    assert!((swatch.width - 1.5 * unit).abs() < 0.01, "swatch width {}", swatch.width);
    assert!((swatch.height - 0.7 * unit).abs() < 0.01, "swatch height {}", swatch.height);
    assert_eq!(monospaced, 2, "the readout is drawn in the monospaced face, either side of the swatch");

    region.respond(&release(at));
    assert_eq!(region.settings().sample_pixel, None);

    Ok(())
}

#[test]
fn overlay_and_snapping_popovers_open_and_drive_settings() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    let overlays = target_rect(&mut region, &mut atlas, OVERLAY_MENU).ok_or("overlay menu missing")?;

    click(&mut region, &mut atlas, centre_of(overlays));
    assert_eq!(region.popover().map(|open| &open.kind), Some(&PopoverKind::Overlays));
    target_rect(&mut region, &mut atlas, OVERLAY_SUBDIVISIONS_X).ok_or("subdivisions missing")?;
    target_rect(&mut region, &mut atlas, OVERLAY_TILES_X).ok_or("tiles missing")?;
    assert!(target_rect(&mut region, &mut atlas, MODE_MENU).is_none(), "an open popover takes the clicks");

    click(&mut region, &mut atlas, RegionPoint { x: 300.0, y: 600.0 });
    assert!(region.popover().is_none(), "a click outside closes it");

    let snapping = target_rect(&mut region, &mut atlas, SNAP_MENU).ok_or("snap menu missing")?;

    click(&mut region, &mut atlas, centre_of(snapping));

    let grid = target_rect(&mut region, &mut atlas, SNAP_TARGET_GRID).ok_or("grid target missing")?;
    let commands = editor_commands(&click(&mut region, &mut atlas, centre_of(grid)));

    assert_eq!(
        commands,
        vec![
            ImageEditorCommand::SetToolSetting {
                field: ImageToolField::UvSnapGrid,
                setting: RequestArgument::Flag(true)
            },
            ImageEditorCommand::SetToolSetting {
                field: ImageToolField::UvSnapIncrement,
                setting: RequestArgument::Flag(false)
            },
        ]
    );

    Ok(())
}

#[test]
fn menu_keys_act_through_engine_commands_and_region_state() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    let commands = requests(&region.respond(&picked(UV_MENU, ImageMenuItem::UvUnwrap)).commands);

    assert!(matches!(
        commands.as_slice(),
        [Action::Uv(UvAction::Unwrap { in_uv_editor: Some(true), method: Some(UvUnwrapMethod::Conformal), .. })]
    ));
    assert!(region.respond(&picked(UV_MENU, ImageMenuItem::UvSelectBox)).commands.is_empty());
    assert_eq!(region.settings().one_shot_select, OneShotSelect::Box);
    region.respond(&picked(UV_MENU, ImageMenuItem::PropertyLockBounds));
    assert!(region.settings().locks_bounds);
    assert_eq!(region.menu_item_state(ImageMenuItem::PropertyLockBounds).on, Some(true));
    assert!(!region.menu_item_state(ImageMenuItem::ImageSaveSequence).enabled);

    let mut image_region = region_with(false, picture_snapshot(), &mut atlas);
    let commands = requests(&image_region.respond(&picked(IMAGE_MENU, ImageMenuItem::ImageInvertInvertR)).commands);

    assert_eq!(
        commands,
        vec![Action::File(FileAction::InvertImage {
            image: 7,
            invert_r: true,
            invert_g: false,
            invert_b: false,
            invert_a: false,
        })]
    );
    image_region.respond(&picked(IMAGE_MENU, ImageMenuItem::ImageResize));
    assert!(matches!(
        image_region.popover().map(|open| &open.kind),
        Some(PopoverKind::ResizeImage { size_pixels: [512, 256], .. })
    ));

    let host = image_region.respond(&picked(IMAGE_MENU, ImageMenuItem::ImageSaveAs)).commands;

    assert_eq!(
        host,
        vec![RegionCommand::RunOperator { operation: PressedOperation::of_operator(OperatorId::IMAGE_SAVE_AS) }]
    );

    Ok(())
}

const SIZE_PATH: &str = "scene.tool_settings.image_paint.brush.size";
const PRESSURE_PATH: &str = "scene.tool_settings.image_paint.brush.use_pressure_size";
const COLOUR_PATH: &str = "scene.tool_settings.image_paint.brush.color";

fn paint_header_row(path: &str, shown: ShownValue, control: PropertyControl) -> PaintHeaderRow {
    PaintHeaderRow { path: path.to_owned(), label: String::new(), value: shown, control, icon: None }
}

fn texture_paint_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        in_texture_paint: true,
        paint_header: vec![
            paint_header_row(
                COLOUR_PATH,
                ShownValue::Reals(vec![1.0, 0.5, 0.0]),
                PropertyControl::Colour { has_alpha: false },
            ),
            paint_header_row(
                SIZE_PATH,
                ShownValue::Whole(50),
                PropertyControl::Number {
                    minimum: 1.0,
                    maximum: 500.0,
                    step: 1.0,
                    precision: 0,
                    unit: None,
                    soft_range: None,
                },
            ),
            paint_header_row(PRESSURE_PATH, ShownValue::Flag(false), PropertyControl::Toggle),
        ],
        paint_popovers: vec![
            ("VIEW3D_PT_tools_brush_stroke".to_owned(), "Stroke".to_owned()),
            ("IMAGE_PT_tools_imagepaint_symmetry".to_owned(), "Tiling".to_owned()),
        ],
        ..picture_snapshot()
    }
}

#[test]
fn texture_paint_strip_drives_brush_settings_and_opens_popovers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, texture_paint_snapshot(), &mut atlas);

    region.apply_menu_item(ImageMenuItem::PropertyShowRegionToolHeader);
    region.laid_out(&REGION_VIEW, &mut atlas);

    let pressure = target_rect(&mut region, &mut atlas, PRESSURE_PATH).ok_or("pressure toggle missing")?;
    let toggled = click(&mut region, &mut atlas, centre_of(pressure));

    assert!(toggled.iter().any(|command| matches!(
        command,
        RegionCommand::SetProperty { field: path, value: ShownValue::Flag(true), .. } if path == PRESSURE_PATH
    )));
    assert!(target_rect(&mut region, &mut atlas, SIZE_PATH).is_some());

    let colour = target_rect(&mut region, &mut atlas, COLOUR_PATH).ok_or("colour swatch missing")?;
    let picked = click(&mut region, &mut atlas, centre_of(colour));

    assert!(picked.iter().any(|command| matches!(
        command,
        RegionCommand::OpenColourPicker { control_id, .. } if control_id == COLOUR_PATH
    )));

    let reply = region.respond(&RegionEvent::ColourChosen {
        control_id: COLOUR_PATH.to_owned(),
        colour: Rgba::new(0.0, 1.0, 0.0, 1.0),
    });

    assert!(reply.commands.iter().any(|command| matches!(
        command,
        RegionCommand::SetProperty { field: path, value: ShownValue::Reals(rgb), .. } if path == COLOUR_PATH && rgb == &vec![0.0, 1.0, 0.0]
    )));

    let tiling_id = "menu.IMAGE_PT_tools_imagepaint_symmetry";
    let tiling = target_rect(&mut region, &mut atlas, tiling_id).ok_or("tiling popover missing")?;
    let opened = click(&mut region, &mut atlas, centre_of(tiling));

    assert!(opened.iter().any(|command| matches!(
        command,
        RegionCommand::OpenMenu { control_id, .. } if control_id == tiling_id
    )));

    Ok(())
}

#[test]
fn paint_strip_fills_from_the_space_mode_without_a_painted_object() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region =
        region_with(false, ImageEditorSnapshot { in_texture_paint: false, ..texture_paint_snapshot() }, &mut atlas);

    region.respond(&chosen(MODE_MENU, "paint"));
    region.apply_menu_item(ImageMenuItem::PropertyShowRegionToolHeader);
    region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(region.shows_paint_shelf(), "the brush shelf follows the space's mode");
    assert!(region.snapshot_request().in_paint_mode, "the snapshot is asked for the paint rows");
    assert!(target_rect(&mut region, &mut atlas, SIZE_PATH).is_some(), "brush size missing from the strip");
    assert!(target_rect(&mut region, &mut atlas, PRESSURE_PATH).is_some(), "pressure toggle missing from the strip");

    Ok(())
}

#[test]
fn uv_region_tools_respect_keymap_modifiers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();

    let shift = KeyModifiers { shift: true, ..plain() };
    let command = KeyModifiers { command: true, ..plain() };
    let control = KeyModifiers { control: true, ..plain() };
    let cases = [
        (plain(), UvSelectOperation::Set),
        (shift, UvSelectOperation::Add),
        (command, UvSelectOperation::Subtract),
        (control, UvSelectOperation::Subtract),
    ];

    pick_tool(&mut region, &mut atlas, UvEditorTool::SelectBox)?;

    let box_path = [view.point_of_uv([0.1, 0.1]), view.point_of_uv([0.4, 0.4])];

    for (modifiers, expected_mode) in cases {
        let actions = requests(&drag_with(&mut region, &mut atlas, &box_path, modifiers));
        assert!(matches!(
            actions.as_slice(),
            [Action::Uv(UvAction::SelectBox { mode: Some(mode), .. })] if *mode == expected_mode
        ));
    }

    pick_tool(&mut region, &mut atlas, UvEditorTool::SelectCircle)?;

    let circle_at = view.point_of_uv([0.2, 0.2]);

    for (modifiers, expected_mode) in cases {
        let pressed = requests(&region.respond(&press_with(circle_at, modifiers)).commands);

        assert!(matches!(
            pressed.as_slice(),
            [Action::Uv(UvAction::SelectCircle { mode: Some(mode), .. })] if *mode == expected_mode
        ));
        region.respond(&release_with(circle_at, modifiers));
    }

    pick_tool(&mut region, &mut atlas, UvEditorTool::SelectLasso)?;

    let lasso_path = [
        view.point_of_uv([0.1, 0.1]),
        view.point_of_uv([0.5, 0.1]),
        view.point_of_uv([0.5, 0.5]),
        view.point_of_uv([0.1, 0.5]),
    ];

    for (modifiers, expected_mode) in cases {
        let actions = requests(&drag_with(&mut region, &mut atlas, &lasso_path, modifiers));
        assert!(matches!(
            actions.as_slice(),
            [Action::Uv(UvAction::SelectLasso { mode: Some(mode), .. })] if *mode == expected_mode
        ));
    }

    Ok(())
}

#[test]
fn tweak_tool_selects_on_press_and_click_like_reference() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();

    pick_tool(&mut region, &mut atlas, UvEditorTool::Tweak)?;

    let selected_uv = view.point_of_uv([0.0, 0.0]);

    assert!(region.respond(&press_with(selected_uv, plain())).commands.is_empty());

    let click_release = requests(&region.respond(&release_with(selected_uv, plain())).commands);

    assert!(matches!(
        click_release.as_slice(),
        [Action::Uv(UvAction::Select { extend: Some(false), toggle: Some(false), .. })]
    ));

    let unselected_uv = view.point_of_uv([0.5, 0.5]);
    let unselected_press = requests(&region.respond(&press_with(unselected_uv, plain())).commands);

    assert!(matches!(
        unselected_press.as_slice(),
        [Action::Uv(UvAction::Select { extend: Some(false), toggle: Some(false), .. })]
    ));

    let dragged = requests(&region.respond(&moved_with(view.point_of_uv([0.6, 0.5]), plain())).commands);

    assert_eq!(
        dragged.iter().map(Action::name).collect::<Vec<_>>(),
        vec!["begin_gesture", "realtime_drag_begin", "uv_transform"]
    );
    region.respond(&release_with(view.point_of_uv([0.6, 0.5]), plain()));

    let empty_uv = view.point_of_uv([1.5, 1.5]);
    let empty_press = requests(&region.respond(&press_with(empty_uv, plain())).commands);

    assert!(matches!(
        empty_press.as_slice(),
        [Action::Uv(UvAction::Select { extend: Some(false), toggle: Some(false), .. })]
    ));
    region.respond(&release_with(empty_uv, plain()));

    let shift = KeyModifiers { shift: true, ..plain() };
    let shift_press = requests(&region.respond(&press_with(unselected_uv, shift)).commands);

    assert!(matches!(
        shift_press.as_slice(),
        [Action::Uv(UvAction::Select { extend: Some(true), toggle: Some(true), .. })]
    ));
    assert!(region.respond(&release_with(unselected_uv, shift)).commands.is_empty());

    Ok(())
}

#[test]
fn gizmos_popover_offers_active_node_only_for_a_compositing_image() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut plain_image = region_with(false, picture_snapshot(), &mut atlas);
    let gizmos = target_rect(&mut plain_image, &mut atlas, GIZMO_MENU).ok_or("gizmo popover button missing")?;

    click(&mut plain_image, &mut atlas, centre_of(gizmos));
    assert_eq!(plain_image.popover().map(|open| &open.kind), Some(&PopoverKind::Gizmos));
    assert!(target_rect(&mut plain_image, &mut atlas, GIZMO_SHOW_NAVIGATE).is_some(), "navigate row missing");
    assert!(
        target_rect(&mut plain_image, &mut atlas, GIZMO_SHOW_ACTIVE_NODE).is_none(),
        "a file image has no active node gizmo"
    );

    let mut viewer_snapshot = picture_snapshot();

    viewer_snapshot.images[0].is_viewer = true;

    let mut viewer = region_with(false, viewer_snapshot, &mut atlas);

    click(&mut viewer, &mut atlas, centre_of(gizmos));
    assert!(target_rect(&mut viewer, &mut atlas, GIZMO_SHOW_ACTIVE_NODE).is_some(), "active node row missing");

    Ok(())
}

#[test]
fn uv_move_rotate_and_scale_tools_transform_the_selection_in_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();

    pick_tool(&mut region, &mut atlas, UvEditorTool::Move)?;

    let move_path = [view.point_of_uv([0.5, 0.5]), view.point_of_uv([0.65, 0.5])];
    let move_commands = requests(&drag(&mut region, &mut atlas, &move_path));

    assert_eq!(names_of(&move_commands), vec!["begin_gesture", "realtime_drag_begin", "uv_transform", "end_gesture"]);

    let total_translate: f32 = move_commands
        .iter()
        .filter_map(|request| match request {
            Action::Uv(UvAction::Transform { translate: Some(step), .. }) => Some(step[0]),
            _ => None,
        })
        .sum();

    assert!((total_translate - 0.15).abs() < 1e-3, "moved {total_translate}");

    pick_tool(&mut region, &mut atlas, UvEditorTool::Rotate)?;

    let median = uv_snapshot().selected_uv_median().ok_or("no median")?;
    let rotate_start = view.point_of_uv([median[0] + 0.2, median[1]]);
    let rotate_end = view.point_of_uv([median[0], median[1] + 0.2]);
    let rotate_commands = requests(&drag(&mut region, &mut atlas, &[rotate_start, rotate_end]));

    assert_eq!(names_of(&rotate_commands), vec!["begin_gesture", "realtime_drag_begin", "uv_transform", "end_gesture"]);

    let total_rotate: f32 = rotate_commands
        .iter()
        .filter_map(|request| match request {
            Action::Uv(UvAction::Transform { rotate: Some(angle), .. }) => Some(*angle),
            _ => None,
        })
        .sum();

    assert!((total_rotate - std::f32::consts::FRAC_PI_2).abs() < 1e-2, "rotated {total_rotate}");

    pick_tool(&mut region, &mut atlas, UvEditorTool::Scale)?;

    let scale_start = view.point_of_uv([median[0] + 0.1, median[1]]);
    let scale_end = view.point_of_uv([median[0] + 0.2, median[1]]);
    let scale_commands = requests(&drag(&mut region, &mut atlas, &[scale_start, scale_end]));

    assert_eq!(names_of(&scale_commands), vec!["begin_gesture", "realtime_drag_begin", "uv_transform", "end_gesture"]);

    let total_scale: f32 = scale_commands
        .iter()
        .filter_map(|request| match request {
            Action::Uv(UvAction::Transform { scale: Some(factor), .. }) => Some(factor[0]),
            _ => None,
        })
        .product();

    assert!((total_scale - 2.0).abs() < 0.05, "scaled {total_scale}");

    Ok(())
}

#[test]
fn uv_rotate_wraps_across_negative_x_axis_and_uses_cursor_pivot() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = uv_snapshot();

    snapshot.uv_tools.pivot = "CURSOR".to_owned();

    let mut region = region_with(true, snapshot, &mut atlas);
    let view = region.view_transform();

    pick_tool(&mut region, &mut atlas, UvEditorTool::Cursor)?;
    click(&mut region, &mut atlas, view.point_of_uv([0.5, 0.5]));
    pick_tool(&mut region, &mut atlas, UvEditorTool::Rotate)?;

    let start = view.point_of_uv([0.1, 0.48]);
    let end = view.point_of_uv([0.1, 0.52]);
    let commands = requests(&drag(&mut region, &mut atlas, &[start, end]));
    let (angle, pivot) = commands
        .iter()
        .find_map(|request| match request {
            Action::Uv(UvAction::Transform { rotate: Some(angle), pivot: Some(pivot), .. }) => Some((*angle, *pivot)),
            _ => None,
        })
        .ok_or("missing uv_transform rotate")?;

    assert!(angle.abs() < 0.25, "crossing -x wraps to a small angle, got {angle}");
    assert!((pivot[0] - 0.5).abs() < 1e-4 && (pivot[1] - 0.5).abs() < 1e-4, "cursor pivot {pivot:?}");

    Ok(())
}

#[test]
fn an_image_new_press_from_a_key_row_opens_the_dialog_as_image_new_invoke_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);

    region.show_new_image_dialog();

    assert!(matches!(region.popover().map(|open| &open.kind), Some(PopoverKind::NewImage(_))));
    assert!(region.holds_dialog(), "the dialog takes the keys until it is confirmed or cancelled");

    Ok(())
}

#[test]
fn alt_n_opens_new_image_dialog_outside_mask_mode_and_n_toggles_sidebar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let option_only = KeyModifiers { option: true, ..plain() };

    assert!(!region.settings().shows_sidebar);
    assert!(region.popover().is_none());

    let reply = region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: option_only });

    assert!(reply.redraw);
    assert!(matches!(region.popover().map(|open| &open.kind), Some(PopoverKind::NewImage(_))));
    assert!(!region.settings().shows_sidebar, "alt+N must not toggle the sidebar");

    region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: plain() });
    assert!(region.popover().is_none());

    region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: plain() });
    assert!(region.settings().shows_sidebar, "plain N toggles the sidebar");

    region.respond(&chosen(MODE_MENU, "mask"));
    assert!(region.edits_masks());

    region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: option_only });
    assert!(region.popover().is_none(), "alt+N in Mask mode must not open the New Image dialog");
    assert!(region.settings().shows_sidebar, "alt+N in Mask mode must not toggle the sidebar");

    Ok(())
}
