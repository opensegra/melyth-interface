use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_command::ChromeMenu;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind, MeshSelectKind};
use melyth_interface::viewport_chrome::header_table_layouts::insert_header_table_layouts;
use melyth_interface::viewport_chrome::mode_overlay::ModeOverlay;
use melyth_interface::viewport_chrome::setting_path::SettingChange;
use melyth_interface::viewport_chrome::slot_lists::slot_label_path;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::{ViewportActiveObject, object_path};
use melyth_interface::viewport_chrome::viewport_popup_kind::TEXTURE_PAINT_SLOTS;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 800.0, scroll_y_points: 0.0 };
const NARROW: RegionView = RegionView { width_points: 330.0, height_points: 300.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn object_snapshot() -> ViewportChromeSnapshot {
    ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh))
}

fn paint_snapshot(mode: ChromeMode) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(mode, Some(ChromeObjectKind::Mesh));

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });

    snapshot
}

fn centre_of(region: &ViewportChromeRegion, control_id: &str) -> Result<RegionPoint, String> {
    let target = region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .ok_or_else(|| format!("no target {control_id}"))?;

    Ok(RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height })
}

fn rect_of(region: &ViewportChromeRegion, control_id: &str) -> Result<PointRect, String> {
    region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .map(|target| target.rect)
        .ok_or_else(|| format!("no target {control_id}"))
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

fn run_operator(operation: PressedOperation) -> RegionCommand {
    RegionCommand::RunOperator { operation }
}

fn scroll_header(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, delta_y_points: f32) -> bool {
    let reply = region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 100.0, y: 12.0 },
        delta_x_points: 0.0,
        delta_y_points,
    });

    region.laid_out(&NARROW, atlas);

    reply.redraw
}

fn header_targets(region: &ViewportChromeRegion) -> Vec<(String, PointRect)> {
    region
        .targets()
        .iter()
        .filter(|target| target.rect.y < 26.0)
        .map(|target| (target.control_id.clone(), target.rect))
        .collect()
}

#[test]
fn narrow_header_keeps_the_left_side_and_clips_the_right() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();
    let narrow = NARROW;

    region.adopt(ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh)));
    region.laid_out(&narrow, &mut atlas);

    let targets = header_targets(&region);

    for control_id in [
        "menu.editor_type",
        "mode",
        "mesh.select_mode:vertex:false:false",
        "mesh.select_mode:edge:false:false",
        "mesh.select_mode:face:false:false",
        "menu.VIEW3D_MT_view",
    ] {
        assert!(targets.iter().any(|(id, _)| id == control_id), "{control_id} was dropped");
    }

    for (index, (first_id, first)) in targets.iter().enumerate() {
        assert!(first.x < narrow.width_points, "{first_id} lies wholly past the edge");
        for (second_id, second) in targets.iter().skip(index + 1) {
            let overlaps = first.x < second.max_x() && second.x < first.max_x();

            assert!(!overlaps, "{first_id} overlaps {second_id}");
        }
    }

    assert!(!targets.iter().any(|(id, _)| id.starts_with("shading.")));
    assert!(region.laid_out(&narrow, &mut atlas).draw.items.iter().any(|item| matches!(item, DrawItem::ClipPush(_))));

    Ok(())
}

#[test]
fn modeling_width_header_shows_the_transform_group_between_menus_and_shading() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();
    let modeling = RegionView { width_points: 1065.0, height_points: 700.0, scroll_y_points: 0.0 };

    region.adopt(ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh)));
    region.laid_out(&modeling, &mut atlas);

    let targets = header_targets(&region);
    let x_of = |control_id: &str| {
        targets.iter().find(|(id, _)| id == control_id).map(|(_, rect)| rect.x).ok_or(format!("no {control_id}"))
    };
    let last_menu = x_of("menu.VIEW3D_MT_uv_map")?;
    let orientation = x_of("menu.VIEW3D_PT_transform_orientations")?;
    let pivot = x_of("menu.VIEW3D_PT_pivot_point")?;
    let snap = x_of("setting:tool.use_snap")?;
    let snapping = x_of("menu.VIEW3D_PT_snapping")?;
    let proportional = x_of("setting:tool.use_proportional_edit")?;
    let falloff = x_of("menu.VIEW3D_PT_proportional_edit")?;
    let shading = x_of("shading.SOLID")?;

    assert!(last_menu < orientation && orientation < pivot && pivot < snap && snap < snapping);
    assert!(snapping < proportional && proportional < falloff && falloff < shading);

    Ok(())
}

#[test]
fn select_mode_buttons_set_the_mesh_select_mode_with_shift_extending() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh)));
    region.laid_out(&VIEW, &mut atlas);

    let edge = centre_of(&region, "mesh.select_mode:edge:false:false")?;
    let plain = click(&mut region, &mut atlas, edge);
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    region.respond(&press(edge));
    region.laid_out(&VIEW, &mut atlas);

    let extended = region.respond(&RegionEvent::PointerReleased {
        point: edge,
        button: LogicalPointerButton::Primary,
        modifiers: shift,
    });

    assert_eq!(plain, vec![run_operator(ChromeCommand::select_mesh_mode(MeshSelectKind::Edge, false, false).into())]);
    assert_eq!(
        extended.commands,
        vec![run_operator(ChromeCommand::select_mesh_mode(MeshSelectKind::Edge, true, false).into())]
    );

    Ok(())
}

#[test]
fn object_mode_has_no_select_mode_buttons_and_paint_modes_no_transform_group() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());
    region.laid_out(&VIEW, &mut atlas);
    assert!(centre_of(&region, "mesh.select_mode:vertex:false:false").is_err());
    assert!(centre_of(&region, "setting:tool.use_proportional_edit_objects").is_ok());

    region.adopt(ViewportChromeSnapshot::of_mode(ChromeMode::TexturePaint, Some(ChromeObjectKind::Mesh)));
    region.laid_out(&VIEW, &mut atlas);
    assert!(centre_of(&region, "menu.VIEW3D_PT_transform_orientations").is_err());

    Ok(())
}

#[test]
fn scrolling_over_a_clipped_header_moves_it_and_stops_at_both_ends() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh)));
    region.laid_out(&NARROW, &mut atlas);

    let start = rect_of(&region, "menu.editor_type")?;
    let inner = rect_of(&region, "menu.VIEW3D_MT_view")?;

    assert!(!scroll_header(&mut region, &mut atlas, 40.0));
    assert_eq!(rect_of(&region, "menu.editor_type")?, start);
    assert!(scroll_header(&mut region, &mut atlas, -40.0));
    assert_eq!(rect_of(&region, "menu.VIEW3D_MT_view")?.x, inner.x - 40.0);
    assert!(scroll_header(&mut region, &mut atlas, -10_000.0));

    let shading = rect_of(&region, "menu.VIEW3D_PT_shading")?;

    assert!(shading.max_x() <= NARROW.width_points && shading.max_x() >= NARROW.width_points - 8.0);
    assert!(!scroll_header(&mut region, &mut atlas, -40.0));
    assert!(scroll_header(&mut region, &mut atlas, 10_000.0));
    assert_eq!(rect_of(&region, "menu.editor_type")?, start);

    let below = region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 200.0, y: 200.0 },
        delta_x_points: 0.0,
        delta_y_points: -40.0,
    });

    assert!(!below.redraw);
    assert!(region.passes_through());

    Ok(())
}

#[test]
fn a_header_that_fits_does_not_scroll() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());
    region.laid_out(&VIEW, &mut atlas);

    let reply = region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 600.0, y: 12.0 },
        delta_x_points: 30.0,
        delta_y_points: 0.0,
    });

    assert!(!reply.redraw);
    assert!(!region.passes_through());

    Ok(())
}

#[test]
fn texture_paint_header_shows_its_mask_slots_and_masking() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();
    let mut snapshot = paint_snapshot(ChromeMode::TexturePaint);

    snapshot.panels.values.insert(slot_label_path(TEXTURE_PAINT_SLOTS), ShownValue::Text("Base Color".to_owned()));
    region.adopt(snapshot);
    region.laid_out(&VIEW, &mut atlas);

    let mask = rect_of(&region, "setting:objects[\"Cube\"].data.use_paint_mask")?;
    let slots = rect_of(&region, "menu.VIEW3D_PT_slots_projectpaint")?;
    let masking = rect_of(&region, "menu.VIEW3D_PT_mask")?;
    let mode = rect_of(&region, "mode")?;

    assert!(mode.max_x() < mask.x && mask.max_x() < slots.x && slots.max_x() < masking.x);
    assert!(rect_of(&region, "setting:objects[\"Cube\"].data.use_paint_mask_vertex").is_err());
    assert!(rect_of(&region, "menu.VIEW3D_PT_transform_orientations").is_err());

    let drawn = region.laid_out(&VIEW, &mut atlas);

    assert!(drawn.draw.items.iter().any(|item| matches!(item, DrawItem::Text(run) if run.text == "Base Color")));

    let point = centre_of(&region, "setting:objects[\"Cube\"].data.use_paint_mask")?;
    let commands = click(&mut region, &mut atlas, point);
    let path = object_path("Cube", "data.use_paint_mask");
    let flip = SettingChange::new(&path, ShownValue::Flag(true));

    assert_eq!(commands, vec![run_operator(PressedOperation::Setting(flip))]);

    Ok(())
}

#[test]
fn weight_and_vertex_paint_headers_show_both_masks_and_their_slots() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    for (mode, slots, extra) in [
        (ChromeMode::WeightPaint, "menu.VIEW3D_PT_slots_vertex_groups", Some("menu.VIEW3D_PT_sculpt_snapping")),
        (ChromeMode::VertexPaint, "menu.VIEW3D_PT_slots_color_attributes", None),
    ] {
        region.adopt(paint_snapshot(mode));
        region.laid_out(&VIEW, &mut atlas);

        let face = rect_of(&region, "setting:objects[\"Cube\"].data.use_paint_mask")?;
        let vertex = rect_of(&region, "setting:objects[\"Cube\"].data.use_paint_mask_vertex")?;

        assert_eq!(face.max_x(), vertex.x);
        rect_of(&region, slots)?;

        if let Some(extra) = extra {
            rect_of(&region, extra)?;
        }
    }

    Ok(())
}

#[test]
fn edit_mesh_header_opens_the_mesh_edit_overlay_popover() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();
    let snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));

    region.adopt(snapshot.clone());
    region.laid_out(&VIEW, &mut atlas);

    let overlays = rect_of(&region, "menu.VIEW3D_PT_overlay")?;
    let edit_mesh = rect_of(&region, "menu.VIEW3D_PT_overlay_edit_mesh")?;
    let reply = region.respond(&press(centre_of(&region, "menu.VIEW3D_PT_overlay_edit_mesh")?));

    assert_eq!(overlays.max_x(), edit_mesh.x);
    assert!(matches!(
        reply.commands.as_slice(),
        [RegionCommand::OpenHostedPopover { popover: HostedPopoverOpening::Viewport(popup), .. }]
            if ChromeMenu::Popover(*popup).id() == "menu.VIEW3D_PT_overlay_edit_mesh"
    ));

    let popup = ViewportPopup::every()
        .find(|shown| shown.popup_id() == "VIEW3D_PT_overlay_edit_mesh")
        .ok_or("no edit mesh overlays")?;
    let mut tabled = snapshot.clone();
    let edit_mesh_content = PropertiesContent {
        states: PanelStateContext::of_recorded("object=mesh", &["object=mesh,mode=edit"], &[], None),
        ..PropertiesContent::default()
    };

    insert_header_table_layouts(&mut tabled.panels, edit_mesh_content, ChromeMode::Edit);

    let ids: Vec<String> = popup.layout_of(&tabled).panels.into_iter().map(|panel| panel.id).collect();
    let general: Vec<String> =
        ViewportPopup::Overlays.layout_of(&tabled).panels.into_iter().map(|panel| panel.id).collect();

    assert_eq!(popup, ViewportPopup::ModeOverlays(ModeOverlay::EditMesh));
    assert_eq!(ids.first().map(String::as_str), Some("VIEW3D_PT_overlay_edit_mesh"));
    assert_eq!(general, vec!["VIEW3D_PT_overlay".to_owned()]);

    region.adopt(object_snapshot());
    region.laid_out(&VIEW, &mut atlas);
    assert!(rect_of(&region, "menu.VIEW3D_PT_overlay_edit_mesh").is_err());

    Ok(())
}

#[test]
fn a_header_laid_out_again_builds_no_new_items_until_the_snapshot_moves() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ViewportChromeRegion::new();

    region.adopt(object_snapshot());
    region.laid_out(&VIEW, &mut atlas);

    let first = region.header_item_builds();

    assert_eq!(first, 1, "the header's items are built once for the first layout");

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.header_item_builds(), first, "opening the sidebar built the header's item list again");

    let mode = centre_of(&region, "mode")?;

    click(&mut region, &mut atlas, mode);

    assert_eq!(region.header_item_builds(), first, "a click built the header's item list again");

    region.adopt(paint_snapshot(ChromeMode::Sculpt));
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.header_item_builds(), first + 1, "a changed snapshot left the header showing the old mode");

    Ok(())
}

#[test]
fn a_chrome_setting_command_becomes_the_setting_operation_once() {
    let change = SettingChange::new("scene.tool_settings.use_snap", ShownValue::Flag(true));
    let from_command = PressedOperation::from(ChromeCommand::ChangeSetting { change: change.clone() });

    assert_eq!(from_command, PressedOperation::Setting(change.clone()));
    assert_eq!(from_command.chrome_command(), Some(ChromeCommand::ChangeSetting { change }));
}
