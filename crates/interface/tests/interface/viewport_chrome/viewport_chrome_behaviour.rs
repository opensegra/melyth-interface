use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface::viewport_chrome::chrome_command::ChromeMenu;
use std::time::{Duration, Instant};

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::draw_list::FilledPolygon;
use melyth_interface_draw::draw_list::TextRun;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, GesturePhase, NavigationCommand};
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::chrome_panels::ChromeRegionsShown;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_shading::ViewportShading;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 800.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn object_snapshot() -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.active_tool = Some("Select Box".to_owned());
    snapshot.view_info_lines = vec!["User Perspective".to_owned(), "(1) Collection | Cube".to_owned()];

    snapshot
}

fn laid_out_region(atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());
    region.laid_out(&VIEW, atlas);

    region
}

fn centre_of(region: &ViewportChromeRegion, control_id: &str) -> Result<RegionPoint, String> {
    let target = region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .ok_or_else(|| format!("no target {control_id}"))?;

    Ok(rect_centre(target.rect))
}

fn rect_centre(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn press(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn release(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn click(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, point: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(point)).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&release(point)).commands);
    region.laid_out(&VIEW, atlas);

    commands
}

fn run_operator(command: ChromeCommand) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::Chrome(command) }
}

#[test]
fn draw_list_is_transparent_and_shows_every_part() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());

    let laid_out = region.laid_out(&VIEW, &mut atlas).clone();
    let texts: Vec<&str> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect();
    let icons: Vec<&str> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(laid_out.draw.background, None);
    for expected in ["Object Mode", "View", "Select", "Add", "Object", "User Perspective", "(1) Collection | Cube"] {
        assert!(texts.contains(&expected), "missing text {expected}");
    }

    for expected in [
        "VIEW3D",
        "OBJECT_DATAMODE",
        "GIZMO",
        "OVERLAY",
        "XRAY",
        "SHADING_WIRE",
        "SHADING_SOLID",
        "SHADING_TEXTURE",
        "SHADING_RENDERED",
        "ops.generic.select_box",
        "ops.transform.translate",
        "ops.mesh.primitive_cube_add_gizmo",
        "VIEW_ZOOM",
        "VIEW_PAN",
        "VIEW_CAMERA_UNSELECTED",
        "VIEW_PERSPECTIVE",
    ] {
        assert!(icons.contains(&expected), "missing icon {expected}");
    }

    let arrow_rect = region
        .targets()
        .iter()
        .find(|target| target.control_id == "mode")
        .map(|target| target.rect)
        .ok_or("missing the mode selector")?;
    let arrow_polygons = laid_out
        .draw
        .items
        .iter()
        .filter(|drawn| match drawn {
            DrawItem::MenuChevron(chevron) => chevron.button == arrow_rect,
            _ => false,
        })
        .count();

    assert_eq!(
        arrow_polygons, 1,
        "the mode selector carries one ROUNDBOX_TRIA_MENU chevron over its own rect \
         (gpu_shader_2D_widget_base.bsl.hh:169-178)"
    );

    let grouped = region
        .targets()
        .iter()
        .find(|target| target.control_id.starts_with("viewport.tool_group."))
        .map(|target| target.rect)
        .ok_or("missing a grouped tool")?;
    let holds: Vec<&FilledPolygon> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Polygon(shape) if shape.points.len() == 3 => Some(shape),
            _ => None,
        })
        .filter(|shape| shape.points.iter().any(|point| grouped.contains(*point)))
        .collect();

    assert_eq!(holds.len(), 1, "a grouped tool draws one hold-action mark");
    assert_eq!(holds[0].points[0].y, holds[0].points[1].y, "the mark's right angle sits on its lower edge");
    assert_eq!(holds[0].points[0].x, holds[0].points[2].x, "the mark's right angle sits on its right edge");

    Ok(())
}

#[test]
fn pointer_over_the_scene_passes_through() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let scene_point = RegionPoint { x: 600.0, y: 400.0 };

    assert!(!region.hits_anything(scene_point));
    for event in [
        RegionEvent::PointerMoved { point: scene_point, modifiers: KeyModifiers::default() },
        press(scene_point),
        release(scene_point),
        RegionEvent::Scrolled { point: scene_point, delta_x_points: 0.0, delta_y_points: 3.0 },
        RegionEvent::KeyPressed { key: "a".to_owned(), modifiers: KeyModifiers::default() },
    ] {
        let reply = region.respond(&event);

        assert_eq!(reply, RegionReply::default(), "{event:?}");
        assert!(region.passes_through(), "{event:?}");
    }

    let header_point = centre_of(&region, "mode")?;

    assert!(region.hits_anything(header_point));
    region.respond(&RegionEvent::PointerMoved { point: header_point, modifiers: KeyModifiers::default() });
    assert!(!region.passes_through());

    Ok(())
}

#[test]
fn hover_on_the_same_widget_changes_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let point = centre_of(&region, "tool.Move")?;
    let moved = RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() };

    let first = region.respond(&moved);

    region.laid_out(&VIEW, &mut atlas);
    region.note_painted();

    let second = region.respond(&moved);

    assert!(first.redraw);
    assert_eq!(first.tooltip.as_deref(), Some("Move"));
    assert_eq!(second, RegionReply::default());
    assert!(!region.needs_paint());
    assert_eq!(region.hovered_tooltip(), Some("Move"));

    Ok(())
}

#[test]
fn clicking_a_tool_activates_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let point = centre_of(&region, "tool.Move")?;

    assert_eq!(
        click(&mut region, &mut atlas, point),
        vec![run_operator(ChromeCommand::ActivateTool { title: "Move".to_owned() })]
    );

    Ok(())
}

#[test]
fn a_release_away_from_the_pressed_button_runs_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let point = centre_of(&region, "tool.Move")?;

    region.respond(&press(point));
    region.laid_out(&VIEW, &mut atlas);

    let reply = region.respond(&release(RegionPoint { x: 600.0, y: 400.0 }));

    assert!(reply.commands.is_empty());

    Ok(())
}

#[test]
fn tool_group_flyout_picks_and_remembers_a_member() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let corner = centre_of(&region, "viewport.tool_group.Tweak")?;

    let opened = region.respond(&press(corner));
    let Some(RegionCommand::OpenOperationMenu { control_id, choices, .. }) = opened.commands.first() else {
        return Err("the flyout did not open".into());
    };

    assert_eq!(control_id, "tool_group");
    assert_eq!(choices.len(), 4);

    let circle = choices
        .iter()
        .find(|choice| choice.option.identifier == "Select Circle")
        .ok_or("the flyout offers Select Circle")?
        .operation
        .clone();

    assert_eq!(
        circle,
        PressedOperation::Chrome(ChromeCommand::PickGroupTool {
            head: "Tweak".to_owned(),
            title: "Select Circle".to_owned()
        })
    );

    let chosen = region
        .respond(&RegionEvent::MenuChosen { control_id: "tool_group".to_owned(), choice: MenuChoice::Region(circle) });
    let mut snapshot = object_snapshot();

    snapshot.active_tool = Some("Move".to_owned());
    region.adopt(snapshot);
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(chosen.commands, vec![run_operator(ChromeCommand::ActivateTool { title: "Select Circle".to_owned() })]);
    assert!(centre_of(&region, "tool.Select Circle").is_ok());

    Ok(())
}

#[test]
fn mode_dropdown_offers_the_object_modes() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let point = centre_of(&region, "mode")?;

    let opened = region.respond(&press(point));
    let Some(RegionCommand::OpenOperationMenu { control_id, choices, .. }) = opened.commands.first() else {
        return Err("the mode menu did not open".into());
    };

    let identifiers: Vec<&str> = choices.iter().map(|choice| choice.option.identifier.as_str()).collect();

    assert_eq!(control_id, "mode");
    assert_eq!(identifiers, ["OBJECT", "EDIT", "SCULPT", "VERTEX_PAINT", "WEIGHT_PAINT", "TEXTURE_PAINT"]);

    let edit = choices.get(1).ok_or("the mode menu offers Edit")?.operation.clone();
    let chosen =
        region.respond(&RegionEvent::MenuChosen { control_id: "mode".to_owned(), choice: MenuChoice::Region(edit) });

    assert_eq!(chosen.commands, vec![run_operator(ChromeCommand::SetMode { mode: ChromeMode::Edit })]);

    Ok(())
}

#[test]
fn header_menus_open_native_menus_by_blender_id() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);

    for (control_id, menu) in [
        ("menu.VIEW3D_MT_view", "menu.VIEW3D_MT_view"),
        ("menu.VIEW3D_MT_select_object", "menu.VIEW3D_MT_select_object"),
        ("menu.VIEW3D_MT_add", "menu.VIEW3D_MT_add"),
        ("menu.VIEW3D_MT_object", "menu.VIEW3D_MT_object"),
        ("menu.VIEW3D_PT_shading", "menu.VIEW3D_PT_shading"),
        ("menu.VIEW3D_PT_overlay", "menu.VIEW3D_PT_overlay"),
        ("menu.VIEW3D_PT_gizmo_display", "menu.VIEW3D_PT_gizmo_display"),
    ] {
        let point = centre_of(&region, control_id)?;
        let reply = region.respond(&press(point));

        region.respond(&RegionEvent::MenuDismissed { control_id: menu.to_owned() });
        region.laid_out(&VIEW, &mut atlas);

        match reply.commands.as_slice() {
            [RegionCommand::OpenRecordedMenu { menu: opened, .. }] => {
                assert_eq!(format!("menu.{opened}"), menu);
            }
            [RegionCommand::OpenHostedPopover { popover: HostedPopoverOpening::Viewport(popup), .. }] => {
                assert_eq!(ChromeMenu::Popover(*popup).id(), menu);
            }
            other => return Err(format!("{control_id} answered {other:?}").into()),
        }
    }

    let editor_type = region.respond(&press(centre_of(&region, "menu.editor_type")?));

    assert_eq!(editor_type.commands, vec![RegionCommand::RunOperator { operation: PressedOperation::EditorTypeMenu }]);

    Ok(())
}

#[test]
fn header_toggles_and_navigation_buttons_run_their_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);

    for (control_id, operator) in [
        ("shading.WIREFRAME", ChromeCommand::SetShading { shading: ViewportShading::Wireframe }),
        ("shading.RENDERED", ChromeCommand::SetShading { shading: ViewportShading::Rendered }),
        ("overlays.toggle", ChromeCommand::ToggleOverlays),
        ("gizmos.toggle", ChromeCommand::ToggleGizmos),
        ("xray.toggle", ChromeCommand::ToggleXray),
        ("viewport.navigate.view3d.view_camera", ChromeCommand::Navigate { navigation: NavigationCommand::CameraView }),
        (
            "viewport.navigate.view3d.view_persportho",
            ChromeCommand::Navigate { navigation: NavigationCommand::Projection },
        ),
    ] {
        let point = centre_of(&region, control_id)?;

        assert_eq!(click(&mut region, &mut atlas, point), vec![run_operator(operator)], "{control_id}");
    }

    let zoom = centre_of(&region, "viewport.navigate.view3d.zoom")?;
    let drag_at = |phase: GesturePhase, point: RegionPoint| {
        run_operator(ChromeCommand::DragNavigation {
            navigation: NavigationCommand::Zoom,
            phase,
            x_points: point.x,
            y_points: point.y,
        })
    };
    let moved_to = RegionPoint { x: zoom.x, y: zoom.y + 40.0 };
    let pressed = region.respond(&press(zoom));
    let dragged = region.respond(&RegionEvent::PointerMoved { point: moved_to, modifiers: KeyModifiers::default() });
    let released = region.respond(&release(moved_to));

    assert_eq!(pressed.commands, vec![drag_at(GesturePhase::Begin, zoom)]);
    assert_eq!(dragged.commands, vec![drag_at(GesturePhase::Move, moved_to)]);
    assert_eq!(released.commands, vec![drag_at(GesturePhase::End, moved_to)]);

    region.laid_out(&VIEW, &mut atlas);
    region.respond(&press(zoom));

    let clicked = region.respond(&release(zoom));

    assert_eq!(
        clicked.commands,
        vec![
            drag_at(GesturePhase::End, zoom),
            run_operator(ChromeCommand::Navigate { navigation: NavigationCommand::Zoom })
        ]
    );

    Ok(())
}

#[test]
fn a_press_right_after_a_hover_change_still_hits_its_button() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let projection = centre_of(&region, "viewport.navigate.view3d.view_persportho")?;

    region.respond(&RegionEvent::PointerMoved { point: projection, modifiers: KeyModifiers::default() });

    assert!(region.hits_anything(projection));

    region.respond(&press(projection));

    let released = region.respond(&release(projection));

    assert_eq!(
        released.commands,
        vec![run_operator(ChromeCommand::Navigate { navigation: NavigationCommand::Projection })]
    );

    Ok(())
}

#[test]
fn edit_mesh_mode_shows_its_menus_and_tools() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));

    snapshot.through_camera = true;
    region.adopt(snapshot);
    region.adopt_regions_shown(ChromeRegionsShown { tool_header: false, ..region.regions_shown() });
    region.laid_out(&VIEW, &mut atlas);

    for control_id in [
        "menu.VIEW3D_MT_select_edit_mesh",
        "menu.VIEW3D_MT_mesh_add",
        "menu.VIEW3D_MT_edit_mesh",
        "menu.VIEW3D_MT_edit_mesh_vertices",
        "menu.VIEW3D_MT_edit_mesh_edges",
        "menu.VIEW3D_MT_edit_mesh_faces",
        "menu.VIEW3D_MT_uv_map",
        "tool.Extrude Region",
        "tool.Loop Cut",
        "tool.Rip Region",
        "viewport.navigate.view3d.lock_camera",
    ] {
        centre_of(&region, control_id)?;
    }

    assert!(centre_of(&region, "viewport.navigate.view3d.view_persportho").is_err());

    Ok(())
}

#[test]
fn every_command_id_parses_back() -> TestOutcome {
    let commands = [
        ChromeCommand::ActivateTool { title: "Select Box".to_owned() },
        ChromeCommand::SetMode { mode: ChromeMode::WeightPaint },
        ChromeCommand::SetShading { shading: ViewportShading::Material },
        ChromeCommand::ToggleOverlays,
        ChromeCommand::ToggleGizmos,
        ChromeCommand::ToggleXray,
        ChromeCommand::Navigate { navigation: NavigationCommand::Zoom },
        ChromeCommand::Navigate { navigation: NavigationCommand::CameraLock },
        ChromeCommand::DragNavigation {
            navigation: NavigationCommand::Pan,
            phase: GesturePhase::Move,
            x_points: 12.5,
            y_points: -3.0,
        },
    ];

    let named: std::collections::HashSet<String> = commands.iter().map(ChromeCommand::operator_id).collect();

    assert_eq!(named.len(), commands.len(), "every command carries a name of its own");

    Ok(())
}

#[test]
fn layout_stays_inside_its_budget() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let views = [VIEW, RegionView { width_points: 1199.0, ..VIEW }];
    let mut durations: Vec<Duration> = Vec::new();

    for round in 0..200 {
        let view = views[round % 2];
        let started = Instant::now();

        region.laid_out(&view, &mut atlas);
        durations.push(started.elapsed());
    }

    durations.sort();

    let median = durations[durations.len() / 2];

    assert!(median < Duration::from_micros(200), "median layout {median:?}");

    Ok(())
}

#[test]
fn a_width_change_lays_out_the_tool_column_once_and_keeps_its_targets() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let first = region.tool_column_builds();
    let before = tool_ids(&region);

    region.laid_out(&RegionView { width_points: 1199.0, ..VIEW }, &mut atlas);
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.tool_column_builds(), first, "a width change laid the tool column out again");
    assert_eq!(tool_ids(&region), before);

    Ok(())
}

fn tool_ids(region: &ViewportChromeRegion) -> Vec<String> {
    region
        .targets()
        .iter()
        .filter(|target| target.control_id.starts_with("tool."))
        .map(|target| target.control_id.clone())
        .collect()
}

#[test]
fn a_toolbar_taller_than_its_view_scrolls_instead_of_dropping_tools() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let every_tool = tool_ids(&laid_out_region(&mut atlas));
    let short = RegionView { height_points: 260.0, ..VIEW };
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());
    region.laid_out(&short, &mut atlas);

    let first = every_tool.first().ok_or("no tools")?.clone();
    let last = every_tool.last().ok_or("no tools")?.clone();
    let shown_at_first = tool_ids(&region);
    let over_toolbar = centre_of(&region, &first)?;
    let reply =
        region.respond(&RegionEvent::Scrolled { point: over_toolbar, delta_x_points: 0.0, delta_y_points: -2000.0 });

    region.laid_out(&short, &mut atlas);

    let shown_scrolled = tool_ids(&region);

    assert!(shown_at_first.contains(&first) && !shown_at_first.contains(&last), "{shown_at_first:?}");
    assert!(reply.redraw && !region.passes_through(), "the toolbar keeps the scroll");
    assert!(shown_scrolled.contains(&last) && !shown_scrolled.contains(&first), "{shown_scrolled:?}");
    assert!(
        region
            .targets()
            .iter()
            .filter(|target| target.control_id.starts_with("tool."))
            .all(|target| target.rect.y >= 0.0 && target.rect.max_y() <= 260.0)
    );

    Ok(())
}

#[test]
fn the_gaps_between_header_buttons_belong_to_the_header_not_the_scene() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let view_menu =
        region.targets().iter().find(|target| target.control_id.ends_with("VIEW3D_MT_view")).map(|target| target.rect);
    let gap = match view_menu {
        Some(rect) => RegionPoint { x: rect.x - 2.0, y: rect.y + 0.5 * rect.height },
        None => RegionPoint { x: 600.0, y: 10.0 },
    };
    let scene = RegionPoint { x: 600.0, y: 500.0 };

    assert!(!region.hits_anything(gap), "the probe point is a gap between buttons");
    assert!(region.owns_point(gap));
    assert!(!region.owns_point(scene));

    region.respond(&RegionEvent::Scrolled { point: gap, delta_x_points: 0.0, delta_y_points: -20.0 });
    assert!(!region.passes_through(), "a scroll over a header gap stays with the header");

    region.respond(&press(gap));
    assert!(!region.passes_through(), "a press on a header gap never reaches the scene");

    region.respond(&RegionEvent::Scrolled { point: scene, delta_x_points: 0.0, delta_y_points: -20.0 });
    assert!(region.passes_through(), "a scroll over the scene still orbits it");

    Ok(())
}

fn strip_ids(region: &ViewportChromeRegion) -> Vec<String> {
    region
        .targets()
        .iter()
        .filter(|target| target.rect.y >= 26.0 && target.rect.max_y() <= 52.0)
        .map(|target| target.control_id.clone())
        .collect()
}

#[test]
fn a_tool_settings_strip_wider_than_its_view_scrolls_sideways() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let narrow = RegionView { width_points: 220.0, ..VIEW };
    let mut region = ViewportChromeRegion::new();

    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Sculpt, Some(ChromeObjectKind::Mesh));

    snapshot.active_tool = Some("Brush".to_owned());
    snapshot.panels.tool_header.brush_name = Some("Draw".to_owned());
    region.adopt(snapshot);
    region.adopt_regions_shown(ChromeRegionsShown { tool_header: true, ..region.regions_shown() });
    region.laid_out(&VIEW, &mut atlas);

    let every_setting = strip_ids(&region);
    let first = every_setting.first().ok_or("no tool settings")?.clone();
    let last = every_setting.last().ok_or("no tool settings")?.clone();

    region.laid_out(&narrow, &mut atlas);

    let shown_at_first = strip_ids(&region);
    let over_strip = centre_of(&region, &first)?;
    let reply =
        region.respond(&RegionEvent::Scrolled { point: over_strip, delta_x_points: -4000.0, delta_y_points: 0.0 });

    region.laid_out(&narrow, &mut atlas);

    let shown_scrolled = strip_ids(&region);

    assert!(shown_at_first.contains(&first) && !shown_at_first.contains(&last), "{shown_at_first:?}");
    assert!(reply.redraw && !region.passes_through(), "the strip keeps the scroll");
    assert!(shown_scrolled.contains(&last) && !shown_scrolled.contains(&first), "{shown_scrolled:?}");
    assert!(
        region
            .targets()
            .iter()
            .filter(|target| target.rect.y >= 26.0 && target.rect.max_y() <= 52.0)
            .all(|target| target.rect.x >= 0.0 && target.rect.max_x() <= 220.0)
    );

    Ok(())
}

#[test]
fn the_view_name_is_drawn_with_an_outline_and_not_a_dropped_copy() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(&mut atlas);
    let drawn = region.laid_out(&VIEW, &mut atlas);
    let runs: Vec<&TextRun> = drawn
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) if run.text == "User Perspective" => Some(run),
            _ => None,
        })
        .collect();

    assert_eq!(runs.len(), 9, "eight outline copies and the text itself");

    let text_run = runs.last().ok_or("no text run")?;
    let around: Vec<(f32, f32)> = runs[..8]
        .iter()
        .map(|run| {
            (run.baseline_origin.x - text_run.baseline_origin.x, run.baseline_origin.y - text_run.baseline_origin.y)
        })
        .collect();

    for offset in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)]
    {
        assert!(around.contains(&offset), "an outline copy sits at {offset:?}, found {around:?}");
    }

    assert!(runs[..8].iter().all(|run| run.colour != text_run.colour), "the outline is not the text's colour");

    Ok(())
}
