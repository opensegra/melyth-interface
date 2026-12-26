use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::popup::popup_identity::PopupIdentity;
use std::time::{Duration, Instant};

use melyth_action_values::grease_pencil::image::data::GeneratedImageType;
use melyth_actions::data::FileAction;
use melyth_actions::mesh::MeshSelectAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::production::production_action::ProductionAction;
use melyth_actions_core::uv::uv_action::{UvAction, UvSelectAllAction, UvSelectOperation as UvSelectMode};
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::{REFERENCE_DEFAULT_TEXT_POINTS, reference_scale_roots};
use melyth_foundation::mesh::ElementKind;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use melyth_interface::image_editor::image_area_settings::ShownChannels;
use melyth_interface::image_editor::image_editor_controls::ImageEditorPress;
use melyth_interface::image_editor::image_editor_controls::{
    DIALOG_CONFIRM, DISPLAY_CHANNELS, IMAGE_BROWSE, IMAGE_MENU, IMAGE_NEW, IMAGE_OPEN, MESH_SELECT_MODE_PREFIX,
    MODE_MENU, OVERLAY_MENU, OVERLAY_SHOW_METADATA, PIN, SELECT_MENU, SHOW_GIZMO, SHOW_OVERLAYS, SHOW_REPEAT,
    SIDEBAR_TAB, SYNC_SELECT, UV_MENU, UV_SELECT_MODE, UV_VERTEX_X, VIEW_MENU,
};
use melyth_interface::image_editor::image_editor_geometry::{HEADER_HEIGHT_POINTS, SIDEBAR_WIDTH_POINTS};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::ImageDetails;
use melyth_interface::image_editor::image_editor_snapshot::{
    CORNER_VERTEX_SELECTED, ImageEditorSnapshot, ImageEntry, ShownPicture, UvMeshShown, UvSelectModeShown, UvToolsShown,
};
use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use melyth_interface::image_editor::image_menu_table::ImageMenuName;
use melyth_interface::image_editor::image_menus::{ImageMenuEntry, ImageMenuRow};
use melyth_interface::image_editor::image_pictures::{picture_id_of, picture_parts_of};
use melyth_interface::image_editor::image_tool_field::ImageToolField;
use melyth_interface::image_editor::popover_layout::PopoverKind;
use melyth_interface::image_editor_drawing::image_editor_colours::{
    UV_CURSOR_ARM_DASH, UV_CURSOR_ARM_GAP, UV_CURSOR_DIAMOND_DASH, UV_CURSOR_DIAMOND_GAP,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, PictureId, TextFace};
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;
const UV_TOLERANCE: f32 = 1e-3;
const PIXEL_TOLERANCE: f64 = 1e-2;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn plain() -> KeyModifiers {
    KeyModifiers::default()
}

fn press(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

fn release(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers }
}

fn moved(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers }
}

fn key(name: &str, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers }
}

fn grid_mesh(cells: u32, selected_cell: Option<u32>) -> UvMeshShown {
    let mut mesh = UvMeshShown { object: "Grid".to_owned(), ..UvMeshShown::default() };
    let step = 1.0 / cells as f32;

    for row in 0..cells {
        for column in 0..cells {
            let (u, v) = (column as f32 * step, row as f32 * step);
            let selected = selected_cell == Some(row * cells + column);

            mesh.corner_counts.push(4);
            mesh.uvs.extend([[u, v], [u + step, v], [u + step, v + step], [u, v + step]]);
            mesh.corner_flags.extend([if selected { CORNER_VERTEX_SELECTED } else { 0 }; 4]);
            mesh.face_selected.push(selected);
        }
    }

    mesh
}

fn uv_snapshot(cells: u32) -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        images: vec![ImageEntry { id: 7, name: "Checker".to_owned(), ..ImageEntry::default() }].into(),
        uv_tools: UvToolsShown {
            sync_select: false,
            select_mode: UvSelectModeShown::Vertex,
            snap_increment: true,
            pivot: "MEDIAN_POINT".to_owned(),
            pivot_options: vec![ChoiceOption {
                identifier: "MEDIAN_POINT".to_owned(),
                label: "Median Point".to_owned(),
                icon: Some("PIVOT_MEDIAN".to_owned()),
                tooltip: None,
                arrives: None,
            }],
            proportional_falloff: "smooth".to_owned(),
            uv_maps: vec!["UVMap".to_owned()],
            active_uv_map: Some("UVMap".to_owned()),
            ..UvToolsShown::default()
        },
        uv_meshes: vec![grid_mesh(cells, Some(0))],
        ..ImageEditorSnapshot::default()
    }
}

fn picture_snapshot() -> ImageEditorSnapshot {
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
    point(rect.x + 0.5 * rect.width, rect.y + 0.5 * rect.height)
}

fn click(
    region: &mut ImageEditorRegion,
    atlas: &mut GlyphAtlas,
    at: RegionPoint,
    modifiers: KeyModifiers,
) -> Vec<RegionCommand> {
    region.respond(&moved(at, modifiers));
    region.laid_out(&REGION_VIEW, atlas);

    let mut commands = region.respond(&press(at, modifiers)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at, modifiers)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

fn requests(commands: &[RegionCommand]) -> Vec<Action> {
    editor_commands(commands).into_iter().filter_map(|command| command.action().cloned()).collect()
}

fn action_names(commands: &[RegionCommand]) -> Vec<String> {
    requests(commands).iter().map(|action| action.name().to_owned()).collect()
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

fn menu_item(menu_item: ImageMenuItem) -> MenuChoice {
    MenuChoice::Region(PressedOperation::ImagePress(ImageEditorPress::MenuItem(menu_item)))
}

#[test]
fn header_sits_on_top_and_canvas_fills_the_rest() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);

    let mode = target_rect(&mut region, &mut atlas, MODE_MENU).ok_or("mode menu missing")?;
    let channels = target_rect(&mut region, &mut atlas, DISPLAY_CHANNELS).ok_or("channels missing")?;

    let editor_type = target_rect(&mut region, &mut atlas, "menu.editor_type").ok_or("editor type missing")?;

    assert!(editor_type.x < 10.0 && editor_type.max_x() <= mode.x);
    assert!(mode.x < 60.0 && mode.y >= 0.0 && mode.max_y() <= HEADER_HEIGHT_POINTS);
    assert!(channels.max_x() > REGION_VIEW.width_points - 10.0 && channels.max_x() <= REGION_VIEW.width_points);
    for control in [VIEW_MENU, IMAGE_MENU, IMAGE_BROWSE, PIN, SHOW_GIZMO, SHOW_OVERLAYS] {
        let rect = target_rect(&mut region, &mut atlas, control).ok_or(control)?;
        assert!(rect.max_y() <= HEADER_HEIGHT_POINTS, "{control} leaves the header");
    }

    let view = region.view_transform();

    assert_eq!(
        view.canvas,
        PointRect::new(
            0.0,
            HEADER_HEIGHT_POINTS,
            REGION_VIEW.width_points,
            REGION_VIEW.height_points - HEADER_HEIGHT_POINTS
        )
    );

    let image = view.image_rect();

    assert!(
        (image.width - 256.0).abs() < 0.01 && (image.height - 128.0).abs() < 0.01,
        "512 by 256 at zoom 1 on a 2x screen is 256 by 128 points, got {image:?}"
    );
    assert!((image.x + 0.5 * image.width - 600.0).abs() < 0.01);

    Ok(())
}

#[test]
fn picture_fills_the_image_rect_and_repeats_when_asked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let image = region.view_transform().image_rect();
    let pictures = |region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas| -> Vec<(PointRect, PictureId)> {
        region
            .laid_out(&REGION_VIEW, atlas)
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Picture(mark) => Some((mark.rect, mark.picture)),
                _ => None,
            })
            .collect()
    };

    let shown = pictures(&mut region, &mut atlas);

    assert_eq!(shown, vec![(image, picture_id_of(7, ShownChannels::ColourAlpha))]);
    assert_eq!(picture_parts_of(shown[0].1), Some((7, ShownChannels::ColourAlpha)));

    region.respond(&RegionEvent::MenuChosen {
        control_id: DISPLAY_CHANNELS.to_owned(),
        choice: MenuChoice::Value("alpha".to_owned()),
    });

    let alpha = pictures(&mut region, &mut atlas);

    assert_eq!(alpha.first().map(|(_, picture)| *picture), Some(picture_id_of(7, ShownChannels::Alpha)));
    assert!(region.wants_snapshot(), "the channels are part of the snapshot request");

    let display = target_rect(&mut region, &mut atlas, DISPLAY_CHANNELS).ok_or("channels missing")?;

    assert!(display.max_y() <= HEADER_HEIGHT_POINTS);
    region.respond(&key("n", plain()));

    let view_tab = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == format!("{SIDEBAR_TAB}:view"))
        .map(|target| target.rect)
        .ok_or("view tab missing")?;

    click(&mut region, &mut atlas, centre_of(view_tab), plain());

    let repeat = target_rect(&mut region, &mut atlas, SHOW_REPEAT).ok_or("repeat missing")?;

    click(&mut region, &mut atlas, centre_of(repeat), plain());
    assert!(region.settings().shows_repeat);

    let canvas_width = region.view_transform().canvas.width;
    let expected_columns = (canvas_width / image.width).ceil() as usize;

    assert!(pictures(&mut region, &mut atlas).len() >= expected_columns * 4, "repeated tiles cover the canvas");

    Ok(())
}

#[test]
fn image_template_offers_new_and_open_without_an_image() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, ImageEditorSnapshot::default(), &mut atlas);

    let new_rect = target_rect(&mut region, &mut atlas, IMAGE_NEW).ok_or("new missing")?;
    let open_rect = target_rect(&mut region, &mut atlas, IMAGE_OPEN).ok_or("open missing")?;

    assert!(open_rect.x > new_rect.x);

    let commands = click(&mut region, &mut atlas, centre_of(new_rect), plain());

    assert!(commands.is_empty(), "New opens the region's own dialog, got {commands:?}");
    assert!(matches!(region.popover().map(|open| &open.kind), Some(PopoverKind::NewImage(_))));

    let confirm = target_rect(&mut region, &mut atlas, DIALOG_CONFIRM).ok_or("confirm missing")?;
    let commands = click(&mut region, &mut atlas, centre_of(confirm), plain());
    let [request] = requests(&commands).try_into().map_err(|_| "one new image request")?;
    let Action::File(FileAction::NewImage { width, generated_type, .. }) = request else {
        return Err(format!("expected a new image, got {request:?}").into());
    };

    assert_eq!(width, 1024);
    assert_eq!(generated_type, GeneratedImageType::Blank);
    assert!(region.popover().is_none());

    region.adopt(ImageEditorSnapshot {
        images: vec![ImageEntry { id: 12, name: "Untitled".to_owned(), ..ImageEntry::default() }].into(),
        ..ImageEditorSnapshot::default()
    });
    assert_eq!(region.settings().image, Some(12), "the created image is shown");

    Ok(())
}

#[test]
fn shown_image_follows_the_active_texture_unless_pinned() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);

    assert_eq!(region.settings().image, Some(7));

    let pin = target_rect(&mut region, &mut atlas, PIN).ok_or("pin missing")?;

    assert!(click(&mut region, &mut atlas, centre_of(pin), plain()).is_empty());
    assert!(region.settings().is_pinned);

    let mut other = picture_snapshot();

    other.images.push(ImageEntry { id: 9, name: "Other".to_owned(), ..ImageEntry::default() });
    other.active_texture_image = Some(9);
    region.adopt(other.clone());
    assert_eq!(region.settings().image, Some(7));

    let mut unpinned = ImageEditorRegion::new(false);

    unpinned.adopt(other);
    assert_eq!(unpinned.settings().image, Some(9));
    assert!(unpinned.wants_snapshot(), "a newly shown image asks for a snapshot of it");

    Ok(())
}

#[test]
fn uv_header_shows_uv_controls_in_edit_mode() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(4), &mut atlas);

    for control in [SELECT_MENU, UV_MENU, SYNC_SELECT, UV_SELECT_MODE] {
        target_rect(&mut region, &mut atlas, control).ok_or(control)?;
    }

    let sync = target_rect(&mut region, &mut atlas, SYNC_SELECT).ok_or("sync missing")?;
    let commands = editor_commands(&click(&mut region, &mut atlas, centre_of(sync), plain()));

    assert_eq!(
        commands,
        vec![ImageEditorCommand::SetToolSetting {
            field: ImageToolField::UvSyncSelect,
            setting: RequestArgument::Flag(true)
        }]
    );

    let mut synced = uv_snapshot(4);

    synced.uv_tools.sync_select = true;
    region.adopt(synced);

    let edge_id = format!("{MESH_SELECT_MODE_PREFIX}edge");
    let edge = target_rect(&mut region, &mut atlas, &edge_id).ok_or("mesh edge mode missing")?;
    let commands = requests(&click(&mut region, &mut atlas, centre_of(edge), plain()));

    assert!(matches!(
        commands.as_slice(),
        [Action::MeshSelect(MeshSelectAction::SetMeshSelectMode { kind: ElementKind::Edge, .. })]
    ));

    Ok(())
}

#[test]
fn canvas_click_picks_the_uv_under_the_pointer() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(4), &mut atlas);
    let view = region.view_transform();
    let target = view.point_of_uv([0.25, 0.75]);

    let commands = requests(&click(&mut region, &mut atlas, target, plain()));
    let [pick] = commands.as_slice() else {
        return Err(format!("expected one pick, got {commands:?}").into());
    };

    let Action::Uv(UvAction::Select { location, radius: Some(radius), extend, .. }) = pick else {
        return Err(format!("expected a uv pick, got {pick:?}").into());
    };

    assert!((location[0] - 0.25).abs() < UV_TOLERANCE && (location[1] - 0.75).abs() < UV_TOLERANCE);
    assert!((radius - 12.0 / view.image_rect().width).abs() < UV_TOLERANCE);
    assert_eq!(*extend, Some(false));

    let shift = KeyModifiers { shift: true, ..plain() };
    let commands = requests(&click(&mut region, &mut atlas, target, shift));

    assert!(matches!(commands.first(), Some(Action::Uv(UvAction::Select { extend: Some(true), .. }))));

    let option = KeyModifiers { option: true, ..plain() };

    assert_eq!(action_names(&click(&mut region, &mut atlas, target, option)), vec!["uv_select_loop".to_owned()]);

    Ok(())
}

#[test]
fn canvas_drag_box_selects_between_the_corners() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(4), &mut atlas);
    let view = region.view_transform();
    let start = view.point_of_uv([0.1, 0.9]);
    let end = view.point_of_uv([0.6, 0.2]);
    let control = KeyModifiers { control: true, ..plain() };

    region.respond(&press(start, control));

    let reply = region.respond(&moved(end, control));

    assert!(reply.redraw);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(
        laid.draw
            .items
            .iter()
            .any(|drawn| matches!(drawn, DrawItem::Line(line) if (line.from.x - start.x.min(end.x)).abs() < 0.01))
    );

    let commands = requests(&region.respond(&release(end, control)).commands);

    let [selected] = commands.as_slice() else {
        return Err(format!("expected one box, got {commands:?}").into());
    };

    let Action::Uv(UvAction::SelectBox { low, high, mode, .. }) = selected else {
        return Err(format!("expected a box select, got {selected:?}").into());
    };

    assert_eq!(*mode, Some(UvSelectMode::Subtract));

    let tolerance = UV_TOLERANCE;

    assert!((low[0] - 0.1).abs() < tolerance && (low[1] - 0.2).abs() < tolerance);
    assert!((high[0] - 0.6).abs() < tolerance && (high[1] - 0.9).abs() < tolerance);

    Ok(())
}

#[test]
fn keys_select_all_and_open_the_sidebar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(4), &mut atlas);

    let commands = requests(&region.respond(&key("a", plain())).commands);

    assert_eq!(commands, vec![Action::Uv(UvAction::SelectAll { operation: Some(UvSelectAllAction::Select) })]);

    let commands = requests(&region.respond(&key("a", KeyModifiers { option: true, ..plain() })).commands);

    assert_eq!(commands, vec![Action::Uv(UvAction::SelectAll { operation: Some(UvSelectAllAction::Deselect) })]);

    assert!(region.respond(&key("n", plain())).redraw);
    assert!(region.settings().shows_sidebar);
    assert_eq!(region.view_transform().canvas.width, REGION_VIEW.width_points - SIDEBAR_WIDTH_POINTS);

    let field = target_rect(&mut region, &mut atlas, UV_VERTEX_X).ok_or("uv vertex field missing")?;

    assert!(field.x >= REGION_VIEW.width_points - SIDEBAR_WIDTH_POINTS);

    Ok(())
}

#[test]
fn view_menu_opens_with_its_options_and_frames_all() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let view_menu = target_rect(&mut region, &mut atlas, VIEW_MENU).ok_or("view menu missing")?;

    let commands = click(&mut region, &mut atlas, centre_of(view_menu), plain());
    let [RegionCommand::OpenPopup { popup: PopupIdentity::ImageMenu(opened), anchor }] = commands.as_slice() else {
        return Err(format!("expected the View popup, got {commands:?}").into());
    };

    assert_eq!(opened.popup_id(), VIEW_MENU);
    assert_eq!(*anchor, view_menu);

    let menu = region.menu(*opened).ok_or("view menu spec missing")?;

    assert_eq!(menu.title, "View");

    let frame_all =
        menu.rows.iter().find(|row| row.item() == Some(ImageMenuItem::ImageViewAll)).ok_or("frame all row missing")?;

    assert!(frame_all.enabled && frame_all.checked.is_none());

    let sidebar = menu
        .rows
        .iter()
        .find(|row| row.item() == Some(ImageMenuItem::PropertyShowRegionUi))
        .ok_or("sidebar row missing")?;

    assert_eq!(sidebar.checked, Some(false));

    let realtime = menu
        .rows
        .iter()
        .find(|row| row.item() == Some(ImageMenuItem::PropertyUseRealtimeUpdate))
        .ok_or("realtime row")?;

    assert!(realtime.enabled && realtime.arrives.is_none() && realtime.checked == Some(true));

    let zoom = menu.rows.iter().find(|row| row.opens_menu()).ok_or("zoom submenu missing")?;

    assert!(zoom.children.iter().any(|row| row.item() == Some(ImageMenuItem::ImageViewZoomRatio21)));

    region.respond(&RegionEvent::Scrolled { point: point(600.0, 300.0), delta_x_points: 40.0, delta_y_points: 0.0 });

    let panned = region.view_transform().centre;

    assert!(panned.x_pixels.abs() > 1.0);

    region.respond(&RegionEvent::MenuChosen {
        control_id: VIEW_MENU.to_owned(),
        choice: menu_item(ImageMenuItem::ImageViewAll),
    });

    let framed = region.view_transform();

    assert_eq!(framed.centre.x_pixels, 0.0);
    assert_eq!(framed.zoom, 1.0);

    Ok(())
}

#[test]
fn realtime_updates_turns_off_for_the_area_and_every_drag_asks_the_other_areas_to_hold() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(2), &mut atlas);

    region.set_area_key("uv-editing#3");

    let menu = region.image_menu_of(ImageMenuName::ImageMtView);
    let realtime = menu
        .rows
        .iter()
        .find(|row| row.item() == Some(ImageMenuItem::PropertyUseRealtimeUpdate))
        .ok_or("realtime row")?;

    assert_eq!(realtime.checked, Some(true), "Realtime Updates starts on, as the reference does");

    let turned_off = region.respond(&RegionEvent::MenuChosen {
        control_id: VIEW_MENU.to_owned(),
        choice: menu_item(ImageMenuItem::PropertyUseRealtimeUpdate),
    });
    let turned_off = requests(&turned_off.commands);
    let set = turned_off.iter().find_map(|request| match request {
        Action::Production(ProductionAction::RealtimeUpdateSet { area, use_realtime_update }) => {
            Some((area.clone(), *use_realtime_update))
        }
        _ => None,
    });

    assert_eq!(set, Some(("uv-editing#3".to_owned(), false)));

    region.adopt(ImageEditorSnapshot { holds_other_areas_during_drag: true, ..uv_snapshot(2) });
    region.laid_out(&REGION_VIEW, &mut atlas);

    let menu = region.image_menu_of(ImageMenuName::ImageMtView);
    let realtime = menu
        .rows
        .iter()
        .find(|row| row.item() == Some(ImageMenuItem::PropertyUseRealtimeUpdate))
        .ok_or("realtime row")?;

    assert_eq!(realtime.checked, Some(false), "the row reads the area's own state");

    let inside_canvas = region.view_transform().point_of_uv([0.5, 0.5]);

    region.respond(&moved(inside_canvas, plain()));

    let started = region.respond(&RegionEvent::MenuChosen {
        control_id: VIEW_MENU.to_owned(),
        choice: menu_item(ImageMenuItem::TransformTranslate),
    });
    let started = requests(&started.commands);
    let actions: Vec<&str> = started.iter().map(Action::name).collect();

    assert!(actions.contains(&"begin_gesture") && actions.contains(&"realtime_drag_begin"), "{actions:?}");

    let hold = started.iter().find_map(|request| match request {
        Action::Production(ProductionAction::RealtimeDragBegin { area, parts }) => Some((area.clone(), parts.clone())),
        _ => None,
    });

    assert_eq!(hold, Some(("uv-editing#3".to_owned(), Vec::new())));

    Ok(())
}

#[test]
fn command_zoom_scroll_keeps_the_pixel_under_the_pointer() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let at = point(700.0, 300.0);
    let before = region.view_transform().pixel_at(at);

    region.respond(&moved(at, KeyModifiers { command: true, ..plain() }));
    region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: 30.0 });

    let after_view = region.view_transform();
    let after = after_view.pixel_at(at);

    assert!(after_view.zoom > 1.25);
    assert!(
        (before[0] - after[0]).abs() < PIXEL_TOLERANCE && (before[1] - after[1]).abs() < PIXEL_TOLERANCE,
        "pixel under the pointer moved from {before:?} to {after:?}"
    );

    Ok(())
}

#[test]
fn pinch_and_modified_scroll_zoom_around_the_pointer() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let at = point(650.0, 320.0);
    let before = region.view_transform().pixel_at(at);

    region.respond(&RegionEvent::Magnified { point: at, scale_delta: 0.5 });

    let pinched = region.view_transform();

    assert!((pinched.zoom - 1.5).abs() < 1e-9);

    let after = pinched.pixel_at(at);

    assert!((before[0] - after[0]).abs() < PIXEL_TOLERANCE && (before[1] - after[1]).abs() < PIXEL_TOLERANCE);

    let command = KeyModifiers { command: true, ..plain() };

    region.respond(&RegionEvent::ModifiedScroll {
        point: at,
        delta_x_points: 0.0,
        delta_y_points: -20.0,
        modifiers: command,
    });
    assert!((region.view_transform().zoom - 1.5 * 0.8).abs() < 1e-9);

    Ok(())
}

#[test]
fn uv_layout_draws_every_vertex_and_lays_out_under_one_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(10), &mut atlas);

    region.respond(&key("n", plain()));
    region.laid_out(&REGION_VIEW, &mut atlas);

    let dots = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::RoundBox(round_box) if round_box.rect.width == 4.0 && round_box.radius_points == 2.0))
        .count();

    assert_eq!(dots, 400, "one dot per corner of a 10 by 10 grid");

    let mut timings = Vec::new();

    for round in 0..40 {
        let wiggle = if round % 2 == 0 { 30.0 } else { -30.0 };

        region.respond(&RegionEvent::Scrolled {
            point: point(400.0, 300.0),
            delta_x_points: wiggle,
            delta_y_points: 0.0,
        });

        let started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        timings.push(started.elapsed());
    }

    timings.sort();

    let median = timings[timings.len() / 2];

    println!("image editor laid_out median {median:?}, slowest {:?}", timings[timings.len() - 1]);
    assert!(median < Duration::from_millis(1), "laid_out took {median:?}");

    Ok(())
}

fn is_checker_secondary(fill: Rgba) -> bool {
    let secondary = 0x26 as f32 / 255.0;

    (fill.red - secondary).abs() < 1e-3
        && (fill.green - secondary).abs() < 1e-3
        && (fill.blue - secondary).abs() < 1e-3
        && (fill.alpha - 1.0).abs() < 1e-3
}

fn menu_keys(region: &ImageEditorRegion, menu: ImageMenuName) -> Vec<String> {
    region.image_menu_of(menu).rows.iter().map(ImageMenuRow::key).collect()
}

#[test]
fn the_view_menu_lists_the_render_items_only_for_a_render() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let render_items = [
        OperatorId::IMAGE_RENDER_BORDER.idname(),
        OperatorId::IMAGE_CLEAR_RENDER_BORDER.idname(),
        OperatorId::IMAGE_CYCLE_RENDER_SLOT.idname(),
        "image.cycle_render_slot.reverse",
    ];
    let file_image = region_with(false, picture_snapshot(), &mut atlas);
    let listed = menu_keys(&file_image, ImageMenuName::ImageMtView);

    assert!(
        render_items.iter().all(|key| !listed.contains(&(*key).to_owned())),
        "a file image lists no render menu_item"
    );

    let mut viewer_snapshot = picture_snapshot();

    viewer_snapshot.images[0].is_viewer = true;

    let viewer = region_with(false, viewer_snapshot, &mut atlas);
    let menu = viewer.image_menu_of(ImageMenuName::ImageMtView);

    for key in render_items {
        let row = menu.rows.iter().find(|row| row.key() == key).ok_or(format!("{key} missing"))?;

        assert!(row.enabled, "{key} is listed and runs");
    }

    Ok(())
}

#[test]
fn the_image_menu_drops_replace_and_reload_for_a_render_and_draws_one_of_pack_and_unpack() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut loose = picture_snapshot();

    loose.details = Some(ImageDetails { filepath: "/tmp/checker.png".to_owned(), ..ImageDetails::default() });

    let file_image = region_with(false, loose, &mut atlas);
    let listed = menu_keys(&file_image, ImageMenuName::ImageMtImage);

    assert!(
        listed.contains(&OperatorId::IMAGE_REPLACE.idname().to_owned())
            && listed.contains(&OperatorId::IMAGE_RELOAD.idname().to_owned())
    );
    assert!(
        listed.contains(&OperatorId::IMAGE_PACK.idname().to_owned())
            && !listed.contains(&OperatorId::IMAGE_UNPACK.idname().to_owned())
    );

    let mut packed = picture_snapshot();

    packed.details =
        Some(ImageDetails { filepath: "/tmp/checker.png".to_owned(), is_packed: true, ..ImageDetails::default() });

    let packed_image = region_with(false, packed, &mut atlas);
    let packed_rows = packed_image.image_menu_of(ImageMenuName::ImageMtImage).rows;
    let unpack =
        packed_rows.iter().find(|row| row.item() == Some(ImageMenuItem::ImageUnpack)).ok_or("unpack missing")?;

    assert!(unpack.starts_group, "the one packing menu_item opens its own group");
    assert!(packed_rows.iter().all(|row| row.item() != Some(ImageMenuItem::ImagePack)));

    let mut viewer_snapshot = picture_snapshot();

    viewer_snapshot.images[0].is_viewer = true;

    let viewer = region_with(false, viewer_snapshot, &mut atlas);
    let viewer_rows = menu_keys(&viewer, ImageMenuName::ImageMtImage);

    assert!(
        !viewer_rows.contains(&OperatorId::IMAGE_REPLACE.idname().to_owned())
            && !viewer_rows.contains(&OperatorId::IMAGE_RELOAD.idname().to_owned())
    );

    Ok(())
}

#[test]
fn the_checker_shows_under_a_loaded_image_in_eight_point_squares() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let image_rect = region.view_transform().image_rect();
    let squares: Vec<PointRect> = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) if is_checker_secondary(shape.fill_top) => Some(shape.rect),
            _ => None,
        })
        .collect();
    let whole: Vec<&PointRect> = squares
        .iter()
        .filter(|square| (square.width - 8.0).abs() < 1e-3 && (square.height - 8.0).abs() < 1e-3)
        .collect();

    assert!(whole.len() > 100, "{} whole checker squares under the image", whole.len());
    assert!(
        whole.iter().all(|square| (square.x / 8.0).fract().abs() < 1e-3 && (square.y / 8.0).fract().abs() < 1e-3),
        "the checker is anchored to the region, not the canvas"
    );
    assert!(
        squares.iter().all(|square| square.x >= image_rect.x - 1e-3 && square.y >= image_rect.y - 1e-3),
        "the checker stays behind the image"
    );

    Ok(())
}

#[test]
fn a_menu_row_that_opens_a_menu_carries_that_menu_s_own_rows() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let region = region_with(false, picture_snapshot(), &mut atlas);
    let rows = region.image_menu_of(ImageMenuName::ImageMtImage).rows;
    let invert = rows
        .iter()
        .find(|row| row.entry == ImageMenuEntry::Submenu(ImageMenuName::ImageMtImageInvert))
        .ok_or("invert missing")?;

    assert!(invert.opens_menu(), "Invert opens a menu of its own");
    assert!(
        invert.children.iter().any(|child| child.key().starts_with(OperatorId::IMAGE_INVERT.idname())),
        "a row that opens a menu carries that menu's rows, so the region draws the reference's triangle"
    );
    assert!(
        rows.iter().all(|row| !row.label.contains('\u{25b8}')),
        "the submenu arrow is geometry, never a character the interface font has no glyph for"
    );

    Ok(())
}

#[test]
fn the_two_d_cursor_draws_a_dashed_diamond_and_four_dashed_arms() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(2), &mut atlas);
    let centre = region.view_transform().point_of_uv(region.settings().uv_cursor);
    let segments: Vec<LineSegment> = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(segment) => Some(segment.clone()),
            _ => None,
        })
        .collect();
    let at = |segment: &LineSegment, from: (f32, f32), to: (f32, f32)| {
        (segment.from.x - (centre.x + from.0)).abs() < 0.01
            && (segment.from.y - (centre.y + from.1)).abs() < 0.01
            && (segment.to.x - (centre.x + to.0)).abs() < 0.01
            && (segment.to.y - (centre.y + to.1)).abs() < 0.01
    };
    let diamond_edge = segments
        .iter()
        .any(|segment| at(segment, (-12.8, 0.0), (0.0, 12.8)) && segment.colour == UV_CURSOR_DIAMOND_GAP);
    let arm =
        segments.iter().any(|segment| at(segment, (-5.12, 0.0), (-25.6, 0.0)) && segment.colour == UV_CURSOR_ARM_GAP);
    let diamond_dashes = segments.iter().filter(|segment| segment.colour == UV_CURSOR_DIAMOND_DASH).count();
    let arm_dashes = segments
        .iter()
        .filter(|segment| segment.colour == UV_CURSOR_ARM_DASH && (segment.to.y - segment.from.y).abs() < 0.01)
        .count();

    assert!(diamond_edge, "no diamond edge at 0.05 of 256 points against its dash colour");
    assert!(arm, "no axis arm from 0.020 to 0.1 of 256 points against its dash colour");
    assert!(diamond_dashes >= 4, "the diamond is not dashed: {diamond_dashes} dashes");
    assert!(arm_dashes >= 2, "the arms are not dashed: {arm_dashes} dashes");

    Ok(())
}

#[test]
fn the_metadata_overlay_steps_its_lines_by_the_font_s_own_height() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = picture_snapshot();

    snapshot.images =
        vec![ImageEntry { id: 7, name: "Render Result".to_owned(), is_render_result: true, ..ImageEntry::default() }]
            .into();
    snapshot.render_slots.metadata = MetadataBoxes {
        top_lines: vec!["Date: 2026-11-28".to_owned(), "RenderTime: 00:12.34".to_owned()],
        ..MetadataBoxes::default()
    };

    let mut region = region_with(false, snapshot, &mut atlas);
    let overlays = target_rect(&mut region, &mut atlas, OVERLAY_MENU).ok_or("overlay menu missing")?;

    click(&mut region, &mut atlas, centre_of(overlays), plain());

    let toggle = target_rect(&mut region, &mut atlas, OVERLAY_SHOW_METADATA).ok_or("metadata toggle missing")?;

    click(&mut region, &mut atlas, centre_of(toggle), plain());
    assert!(region.settings().shows_metadata, "the metadata overlay is on");

    let size_points = REFERENCE_DEFAULT_TEXT_POINTS;
    let line_metrics = atlas.line_metrics_in(TextFace::Monospace, size_points);
    let height = line_metrics.ascent_points - line_metrics.descent_points;
    let step = height + height / 8.0;
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let baselines: Vec<f32> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::StyledText(styled)
                if styled.face == TextFace::Monospace
                    && (styled.run.text.starts_with("Date:") || styled.run.text.starts_with("RenderTime:")) =>
            {
                Some(styled.run.baseline_origin.y)
            }
            _ => None,
        })
        .collect();

    assert_eq!(baselines.len(), 2, "both metadata lines are drawn in the monospaced face");
    assert!((baselines[1] - baselines[0] - step).abs() < 0.01, "metadata pitch {}", baselines[1] - baselines[0]);

    Ok(())
}

#[test]
fn a_sidebar_popover_is_as_wide_as_the_reference_s_panel_declares() {
    let roots = reference_scale_roots();
    let text_points = REFERENCE_DEFAULT_TEXT_POINTS;

    assert_eq!(PopoverKind::Overlays.width_units(), Some(14.0));
    assert_eq!(PopoverKind::Gizmos.width_units(), Some(8.0));
    assert_eq!(PopoverKind::Proportional.width_units(), Some(8.0));
    assert_eq!(PopoverKind::Snapping.width_units(), Some(10.0));
    assert_eq!(PopoverKind::SculptOptions.width_units(), Some(10.0));
    assert_eq!(roots.popover_width_points(8.0, text_points), 160.0);
    assert_eq!(roots.popover_width_points(10.0, text_points), 200.0);
    assert_eq!(roots.popover_width_points(14.0, text_points), 280.0);
}
