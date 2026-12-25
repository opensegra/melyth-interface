use melyth_actions::interface::InterfaceAction;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::image_area_settings::{SidebarTab, WorkspaceStart};
use melyth_interface::image_editor::image_editor_controls::{
    DISPLAY_CHANNELS, IMAGE_BROWSE, IMAGE_MENU, IMAGE_NEW, IMAGE_OPEN, IMAGE_UNLINK, MODE_MENU, PIN, PIVOT_POINT,
    RENDER_PASS_MENU, RENDER_SLOT_MENU, SAMPLE_SIZE, SELECT_MENU, SHOW_OVERLAYS, SIDEBAR_TAB, STICKY_SELECT,
    SYNC_SELECT, UV_MENU, VIEW_MENU,
};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::{RenderSlotShown, RenderSlotsShown};
use melyth_interface::image_editor::image_editor_snapshot::{
    ImageEditorSnapshot, ImageEntry, ShownPicture, SnapshotRequest, UvMeshShown, UvToolsShown,
};
use melyth_interface::image_editor::sidebar_layout::{shown_sidebar_tab, sidebar_tabs};
use melyth_interface::layout::region_view::RegionView;
use melyth_actions::operator_ids::Action;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDE_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const NARROW_VIEW: RegionView = RegionView { width_points: 300.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;
const HEADER_POINTS: f32 = 26.0;
const RENDER_RESULT: u64 = 5;
const VIEWER_NODE: u64 = 6;
const COLOUR_TOLERANCE: f32 = 1e-3;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn region_in(
    is_uv_editor: bool,
    snapshot: ImageEditorSnapshot,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
) -> ImageEditorRegion {
    let mut region = ImageEditorRegion::new(is_uv_editor);

    region.respond(&RegionEvent::Resized {
        width_points: view.width_points,
        height_points: view.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(snapshot);
    region.laid_out(view, atlas);

    region
}

fn header_targets(region: &mut ImageEditorRegion, view: &RegionView, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    let laid = region.laid_out(view, atlas);
    let mut targets: Vec<HitTarget> =
        laid.hits.targets.iter().filter(|target| target.rect.max_y() <= HEADER_POINTS).cloned().collect();

    targets.sort_by(|first, second| first.rect.x.total_cmp(&second.rect.x));

    targets
}

fn left_of(targets: &[HitTarget], control_id: &str) -> Option<f32> {
    targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect.x)
}

fn uv_editing_snapshot() -> ImageEditorSnapshot {
    let quad = UvMeshShown {
        object: "Cube".to_owned(),
        corner_counts: vec![4],
        uvs: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
        corner_flags: vec![0; 4],
        face_selected: vec![false],
        ..UvMeshShown::default()
    };

    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        uv_tools: UvToolsShown { snap_increment: true, uv_maps: vec!["UVMap".to_owned()], ..UvToolsShown::default() },
        uv_meshes: vec![quad],
        ..ImageEditorSnapshot::default()
    }
}

fn empty_render_result_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry {
            id: RENDER_RESULT,
            name: "Render Result".to_owned(),
            is_render_result: true,
            is_viewer: true,
            ..ImageEntry::default()
        }]
        .into(),
        picture: Some(ShownPicture {
            image: RENDER_RESULT,
            width_pixels: 1920,
            height_pixels: 1080,
            display_aspect: [1.0, 1.0],
            has_pixels: false,
        }),
        render_slots: RenderSlotsShown {
            slots: vec![RenderSlotShown { name: "Slot 1".to_owned(), is_rendered: false }],
            passes: vec!["Combined".to_owned()],
            shown_pass: "Combined".to_owned(),
            ..RenderSlotsShown::default()
        },
        answered: SnapshotRequest { shown_image: Some(RENDER_RESULT), ..SnapshotRequest::default() },
        ..ImageEditorSnapshot::default()
    }
}

fn same_colour(first: Rgba, second: Rgba) -> bool {
    (first.red - second.red).abs() < COLOUR_TOLERANCE
        && (first.green - second.green).abs() < COLOUR_TOLERANCE
        && (first.blue - second.blue).abs() < COLOUR_TOLERANCE
        && (first.alpha - second.alpha).abs() < COLOUR_TOLERANCE
}

#[test]
fn mask_is_a_choice_of_the_mode_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in(false, ImageEditorSnapshot::default(), &WIDE_VIEW, &mut atlas);
    let targets = header_targets(&mut region, &WIDE_VIEW, &mut atlas);
    let mode = targets.iter().find(|target| target.control_id == MODE_MENU).ok_or("mode menu missing")?;
    let HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } = &mode.action else {
        return Err("mode menu is not a choice".into());
    };

    let mask = options.iter().find(|option| option.identifier == "mask").ok_or("mask choice missing")?;

    assert_eq!(mask.arrives, None, "rna_space.cc:306 offers Mask beside View and Paint");
    assert_eq!(mask.icon.as_deref(), Some("MOD_MASK"));
    assert!(options.iter().filter(|option| option.arrives.is_none()).count() == 3);
    assert!(targets.iter().all(|target| !target.control_id.contains("mask")));

    Ok(())
}

#[test]
fn uv_editor_header_runs_toggles_then_menus_then_transform_then_image() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in(true, uv_editing_snapshot(), &WIDE_VIEW, &mut atlas);
    let targets = header_targets(&mut region, &WIDE_VIEW, &mut atlas);
    let order = [
        SYNC_SELECT,
        STICKY_SELECT,
        VIEW_MENU,
        SELECT_MENU,
        IMAGE_MENU,
        UV_MENU,
        PIVOT_POINT,
        IMAGE_BROWSE,
        PIN,
        SHOW_OVERLAYS,
    ];
    let lefts = order
        .iter()
        .map(|control_id| left_of(&targets, control_id).ok_or(format!("{control_id} missing")))
        .collect::<Result<Vec<f32>, String>>()?;

    assert!(lefts.windows(2).all(|pair| pair[0] < pair[1]), "header order {lefts:?}");
    assert!(left_of(&targets, MODE_MENU).is_none());
    assert!(left_of(&targets, DISPLAY_CHANNELS).is_none());

    Ok(())
}

#[test]
fn narrow_header_keeps_the_left_side_and_clips_the_right() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in(true, uv_editing_snapshot(), &NARROW_VIEW, &mut atlas);
    let targets = header_targets(&mut region, &NARROW_VIEW, &mut atlas);
    let editor_type = left_of(&targets, "menu.editor_type").ok_or("editor type missing")?;
    let sync = left_of(&targets, SYNC_SELECT).ok_or("sync missing")?;

    assert!(editor_type < 10.0, "editor type at {editor_type}");
    assert!(sync < 60.0, "sync toggle at {sync}");
    assert!(left_of(&targets, SHOW_OVERLAYS).is_none(), "overlays lies past the edge until scrolled");
    for target in &targets {
        assert!(target.rect.x < NARROW_VIEW.width_points, "{} lies wholly past the edge", target.control_id);
    }

    let over_header = RegionPoint { x: 0.5 * NARROW_VIEW.width_points, y: 0.5 * HEADER_POINTS };

    region.respond(&RegionEvent::Scrolled { point: over_header, delta_x_points: -10_000.0, delta_y_points: 0.0 });

    let scrolled = header_targets(&mut region, &NARROW_VIEW, &mut atlas);
    let overlays = left_of(&scrolled, SHOW_OVERLAYS).ok_or("overlays not reached by scrolling")?;

    assert!(overlays < NARROW_VIEW.width_points, "overlays at {overlays}");

    Ok(())
}

#[test]
fn empty_render_result_shows_its_data_block_and_slot_over_a_checker() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ImageEditorRegion::new(false);

    region.show_image(Some(RENDER_RESULT));
    region.respond(&RegionEvent::Resized {
        width_points: WIDE_VIEW.width_points,
        height_points: WIDE_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(empty_render_result_snapshot());

    let targets = header_targets(&mut region, &WIDE_VIEW, &mut atlas);

    for control_id in [IMAGE_BROWSE, IMAGE_NEW, IMAGE_OPEN, IMAGE_UNLINK, RENDER_SLOT_MENU, DISPLAY_CHANNELS] {
        assert!(left_of(&targets, control_id).is_some(), "{control_id} missing");
    }

    assert!(left_of(&targets, PIN).is_none());
    assert!(left_of(&targets, RENDER_PASS_MENU).is_none());

    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let primary = Rgba::new(0x33 as f32 / 255.0, 0x33 as f32 / 255.0, 0x33 as f32 / 255.0, 1.0);
    let secondary = Rgba::new(0x26 as f32 / 255.0, 0x26 as f32 / 255.0, 0x26 as f32 / 255.0, 1.0);
    let fills: Vec<Rgba> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(shape) => Some(shape.fill_top),
            _ => None,
        })
        .collect();

    assert!(fills.iter().any(|fill| same_colour(*fill, primary)));
    assert!(fills.iter().filter(|fill| same_colour(**fill, secondary)).count() > 10);
    assert!(!laid.draw.items.iter().any(|item| matches!(item, DrawItem::Picture(_))));

    Ok(())
}

#[test]
fn tool_icons_draw_at_tool_size_in_full_tint() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in(true, uv_editing_snapshot(), &WIDE_VIEW, &mut atlas);
    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let icon = laid
        .draw
        .items
        .iter()
        .find_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) if mark.icon == "ops.transform.translate" => Some(mark),
            _ => None,
        })
        .ok_or("move tool icon missing")?;

    assert!((icon.rect.width - 26.0).abs() < 1e-3 && (icon.rect.height - 26.0).abs() < 1e-3);
    assert!((icon.tint.alpha - 1.0).abs() < 1e-3);
    assert!(icon.tint.red > 0.85);

    Ok(())
}

#[test]
fn texture_paint_start_shows_the_tool_settings_row_and_uv_wire_only() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = ImageEditorSnapshot { in_texture_paint: true, ..uv_editing_snapshot() };
    let snapshot = ImageEditorSnapshot { is_uv_editor: false, in_edit_mode: false, ..snapshot };
    let mut region = region_in(false, snapshot.clone(), &WIDE_VIEW, &mut atlas);
    let start = WorkspaceStart {
        workspace_id: "texture-paint",
        shows_toolbar: true,
        shows_tool_settings: true,
        shows_sidebar: false,
        image: None,
    };

    assert!(region.wants_workspace_start());
    region.start_in_workspace(&start);
    assert!(!region.wants_workspace_start());
    assert!(region.geometry().tool_settings.is_some());
    assert!(region.settings().uv_face_opacity.abs() < 1e-6);

    let view = region.view_transform();
    let low = view.point_of_uv([0.25, 0.25]);
    let high = view.point_of_uv([0.75, 0.75]);
    let face = PointRect::new(low.x.min(high.x), low.y.min(high.y), (high.x - low.x).abs(), (high.y - low.y).abs());
    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let filled_faces = laid.draw.items.iter().any(|drawn_item| match drawn_item {
        DrawItem::Polygon(shape) => shape.points.iter().all(|point| face.inset(-0.5).contains(*point)),
        _ => false,
    });

    assert!(!filled_faces, "a UV face was filled although the face opacity is nil");
    assert!(laid.draw.items.iter().any(|drawn_item| matches!(drawn_item, DrawItem::Line(_))));

    region.start_in_workspace(&WorkspaceStart { shows_tool_settings: false, ..start });

    assert!(region.geometry().tool_settings.is_some());

    Ok(())
}

#[test]
fn rendering_start_shows_the_render_result_without_the_toolbar() -> TestOutcome {
    let mut region = ImageEditorRegion::new(false);

    region.start_in_workspace(&WorkspaceStart {
        workspace_id: "rendering",
        shows_toolbar: false,
        shows_tool_settings: false,
        shows_sidebar: true,
        image: Some(RENDER_RESULT),
    });
    region.adopt(empty_render_result_snapshot());

    let settings = region.settings();

    assert_eq!(settings.image, Some(RENDER_RESULT));
    assert!(!settings.shows_toolbar && settings.shows_sidebar);
    assert_eq!(shown_sidebar_tab(region.snapshot(), settings), SidebarTab::Tool);
    assert!((settings.uv_face_opacity - 1.0).abs() < 1e-6);

    Ok(())
}

#[test]
fn sidebar_tabs_follow_the_reference_order_and_polls() -> TestOutcome {
    let empty = ImageEditorRegion::new(false);

    assert_eq!(sidebar_tabs(empty.snapshot(), empty.settings()), vec![SidebarTab::Tool, SidebarTab::View]);

    let mut uv_editing = ImageEditorRegion::new(true);

    uv_editing.adopt(uv_editing_snapshot());

    assert_eq!(
        sidebar_tabs(uv_editing.snapshot(), uv_editing.settings()),
        vec![SidebarTab::Image, SidebarTab::Tool, SidebarTab::View]
    );
    assert_eq!(shown_sidebar_tab(uv_editing.snapshot(), uv_editing.settings()), SidebarTab::Image);

    let mut showing = ImageEditorRegion::new(false);

    showing.show_image(Some(RENDER_RESULT));
    showing.adopt(empty_render_result_snapshot());

    assert_eq!(
        sidebar_tabs(showing.snapshot(), showing.settings()),
        vec![SidebarTab::Tool, SidebarTab::Image, SidebarTab::View, SidebarTab::Scopes]
    );

    let mut painting = ImageEditorRegion::new(false);

    painting.show_image(Some(RENDER_RESULT));
    painting.adopt(ImageEditorSnapshot { in_texture_paint: true, ..empty_render_result_snapshot() });

    assert_eq!(
        sidebar_tabs(painting.snapshot(), painting.settings()),
        vec![SidebarTab::Tool, SidebarTab::Image, SidebarTab::View]
    );

    Ok(())
}

#[test]
fn sidebar_tabs_run_down_the_right_edge_as_turned_text() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ImageEditorRegion::new(false);

    region.start_in_workspace(&WorkspaceStart {
        workspace_id: "rendering",
        shows_toolbar: false,
        shows_tool_settings: false,
        shows_sidebar: true,
        image: Some(RENDER_RESULT),
    });
    region.respond(&RegionEvent::Resized {
        width_points: WIDE_VIEW.width_points,
        height_points: WIDE_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(empty_render_result_snapshot());

    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let tab_prefix = format!("{SIDEBAR_TAB}:");
    let tabs: Vec<_> = laid.hits.targets.iter().filter(|target| target.control_id.starts_with(&tab_prefix)).collect();

    assert_eq!(tabs.len(), 4);
    assert!(
        tabs.iter().all(|tab| tab.rect.max_x() <= WIDE_VIEW.width_points && tab.rect.x > WIDE_VIEW.width_points - 30.0)
    );
    assert!(tabs.windows(2).all(|pair| pair[0].rect.max_y() <= pair[1].rect.y));
    assert!(laid.draw.items.iter().any(|item| matches!(
        item,
        DrawItem::StyledText(styled) if styled.run.text == "Tool" && styled.quarter_turns == 1
    )));

    Ok(())
}

#[test]
fn sample_tool_size_is_a_working_field_that_reaches_the_sample_request() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ImageEditorRegion::new(false);

    region.start_in_workspace(&WorkspaceStart {
        workspace_id: "shading",
        shows_toolbar: false,
        shows_tool_settings: true,
        shows_sidebar: false,
        image: None,
    });
    region.respond(&RegionEvent::Resized {
        width_points: WIDE_VIEW.width_points,
        height_points: WIDE_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(ImageEditorSnapshot::default());

    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let size = laid.hits.targets.iter().find(|target| target.control_id == SAMPLE_SIZE).ok_or("sample size missing")?;
    let (enabled, rect) = (size.enabled, size.rect);

    assert!(enabled);

    let middle = RegionPoint { x: rect.x + rect.width / 2.0, y: rect.y + rect.height / 2.0 };
    let plain = KeyModifiers::default();

    region.respond(&RegionEvent::PointerMoved { point: middle, modifiers: plain });
    region.respond(&RegionEvent::PointerPressed {
        point: middle,
        button: LogicalPointerButton::Primary,
        modifiers: plain,
        clicks: 1,
    });
    region.respond(&RegionEvent::PointerReleased {
        point: middle,
        button: LogicalPointerButton::Primary,
        modifiers: plain,
    });
    region
        .respond(&RegionEvent::KeyPressed { key: "a".to_owned(), modifiers: KeyModifiers { command: true, ..plain } });
    region.respond(&RegionEvent::TextTyped { text: "5".to_owned() });
    region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: plain });

    assert_eq!(region.snapshot_request().sample_size, 5);

    Ok(())
}

fn viewer_node_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry {
            id: VIEWER_NODE,
            name: "Viewer Node".to_owned(),
            is_viewer: true,
            ..ImageEntry::default()
        }]
        .into(),
        picture: Some(ShownPicture {
            image: VIEWER_NODE,
            width_pixels: 960,
            height_pixels: 540,
            display_aspect: [1.0, 1.0],
            has_pixels: true,
        }),
        answered: SnapshotRequest { shown_image: Some(VIEWER_NODE), ..SnapshotRequest::default() },
        ..ImageEditorSnapshot::default()
    }
}

fn region_showing(image: u64, snapshot: ImageEditorSnapshot, atlas: &mut GlyphAtlas) -> ImageEditorRegion {
    let mut region = ImageEditorRegion::new(false);

    region.show_image(Some(image));
    region.respond(&RegionEvent::Resized {
        width_points: WIDE_VIEW.width_points,
        height_points: WIDE_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(snapshot);
    region.laid_out(&WIDE_VIEW, atlas);

    region
}

#[test]
fn a_compositing_viewer_hides_the_pin() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut viewer = region_showing(VIEWER_NODE, viewer_node_snapshot(), &mut atlas);
    let targets = header_targets(&mut viewer, &WIDE_VIEW, &mut atlas);

    assert!(left_of(&targets, IMAGE_BROWSE).is_some(), "the data-block row is drawn");
    assert!(left_of(&targets, PIN).is_none(), "a viewer image is a render and takes no pin");
    assert!(left_of(&targets, RENDER_SLOT_MENU).is_none(), "only a render result carries slots");

    Ok(())
}

#[test]
fn the_slot_menu_marks_the_last_rendered_slot_and_the_filled_ones() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = empty_render_result_snapshot();

    snapshot.render_slots.slots = vec![
        RenderSlotShown { name: "Slot 1".to_owned(), is_rendered: true },
        RenderSlotShown { name: "Slot 2".to_owned(), is_rendered: true },
        RenderSlotShown { name: "Slot 3".to_owned(), is_rendered: false },
    ];
    snapshot.render_slots.last_rendered = Some(1);

    let mut region = region_showing(RENDER_RESULT, snapshot, &mut atlas);
    let targets = header_targets(&mut region, &WIDE_VIEW, &mut atlas);
    let slot = targets.iter().find(|target| target.control_id == RENDER_SLOT_MENU).ok_or("slot menu missing")?;
    let HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } = &slot.action else {
        return Err("the slot menu is not a choice".into());
    };

    let icons: Vec<Option<&str>> = options.iter().map(|option| option.icon.as_deref()).collect();

    assert_eq!(icons, vec![Some("DOT"), Some("RENDER_RESULT"), Some("BLANK1")]);

    Ok(())
}

#[test]
fn the_wheel_over_the_slot_button_steps_through_the_slots() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_showing(RENDER_RESULT, empty_render_result_snapshot(), &mut atlas);
    let targets = header_targets(&mut region, &WIDE_VIEW, &mut atlas);
    let slot = targets.iter().find(|target| target.control_id == RENDER_SLOT_MENU).ok_or("slot menu missing")?;
    let over = RegionPoint { x: slot.rect.x + 0.5 * slot.rect.width, y: slot.rect.y + 0.5 * slot.rect.height };
    let stepped = |region: &mut ImageEditorRegion, delta_y_points: f32| {
        region
            .respond(&RegionEvent::Scrolled { point: over, delta_x_points: 0.0, delta_y_points })
            .commands
            .iter()
            .filter_map(|command| match command {
                RegionCommand::RunOperator { operation: PressedOperation::ImageEditor(command) } => {
                    command.action().cloned()
                }
                _ => None,
            })
            .collect::<Vec<Action>>()
    };

    assert_eq!(
        stepped(&mut region, -4.0),
        vec![Action::Interface(InterfaceAction::CycleRenderSlot { reverse: false })]
    );
    assert_eq!(
        stepped(&mut region, 4.0),
        vec![Action::Interface(InterfaceAction::CycleRenderSlot { reverse: true })],
        "the wheel steps back the other way"
    );

    Ok(())
}

#[test]
fn the_scopes_tab_follows_the_object_mode_in_both_editors() -> TestOutcome {
    let mut uv_editor = ImageEditorRegion::new(true);

    uv_editor.show_image(Some(RENDER_RESULT));
    uv_editor.adopt(empty_render_result_snapshot());

    assert!(
        sidebar_tabs(uv_editor.snapshot(), uv_editor.settings()).contains(&SidebarTab::Scopes),
        "the poll is the object's mode, not the editor"
    );

    let mut editing = ImageEditorRegion::new(true);

    editing.show_image(Some(RENDER_RESULT));
    editing.adopt(ImageEditorSnapshot { in_edit_mode: true, ..empty_render_result_snapshot() });

    assert!(!sidebar_tabs(editing.snapshot(), editing.settings()).contains(&SidebarTab::Scopes));

    Ok(())
}

#[test]
fn a_header_dropdown_draws_the_reference_s_chevron_pair_and_no_disclosure_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in(true, uv_editing_snapshot(), &WIDE_VIEW, &mut atlas);
    let laid = region.laid_out(&WIDE_VIEW, &mut atlas);
    let header_icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.rect.max_y() <= HEADER_POINTS => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();
    let chevrons = laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::MenuChevron(_))).count();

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
