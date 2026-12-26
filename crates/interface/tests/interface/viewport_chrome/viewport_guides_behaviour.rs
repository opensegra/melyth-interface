use std::time::{Duration, Instant};

use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_engine_session::camera_guides::CameraGuides;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::properties_content::ListRowOperator;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, GesturePhase};
use melyth_interface::viewport_chrome::chrome_drag::QUAD_CENTRE_PATH;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::setting_path::{SettingChange, SettingOwner};
use melyth_interface::viewport_chrome::sidebar_tab::SidebarTab;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::sidebar_view_panels::{
    COLLECTION_ISOLATE_PREFIX, COLLECTION_SHOWN_PREFIX, QUAD_SHOWN_PATH,
};
use melyth_interface::viewport_chrome::slot_lists::{SlotRow, slot_list_layout, slot_popup_of};
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_guides_snapshot::{
    AxesStyle, CameraFrameFacts, CursorFacts, CursorStroke, HelplineFacts, HelplineShape, ModalPointer,
    PlaybackRateFacts, QuadFacts, ScreenAxisFacts, ViewportQuadCorner,
};
use melyth_interface::viewport_chrome::viewport_poll_reads::viewport_poll_reads;
use melyth_interface::viewport_chrome::viewport_popup::mode_popups_of;
use melyth_interface::viewport_chrome::viewport_popup_kind::TEXTURE_PAINT_MASKING;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_interface::viewport_chrome::viewport_sidebar_snapshot::{
    CollectionMark, CollectionRowFacts, CollectionsFacts, CustomPropertyFacts, CustomPropertyKind, PointMedianFacts,
};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 800.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn axis(axis_index: usize, positive: bool, right: f32, up: f32) -> ScreenAxisFacts {
    let sign = if positive { 1.0 } else { -1.0 };

    ScreenAxisFacts { axis_index, positive, right: sign * right, up: sign * up, colour: Rgba::new(1.0, 0.2, 0.3, 1.0) }
}

fn guided_snapshot() -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));
    let guides = &mut snapshot.panels.guides;

    guides.axes = vec![
        axis(1, false, 0.0, 0.0),
        axis(0, false, 1.0, 0.0),
        axis(2, false, 0.0, 1.0),
        axis(0, true, 1.0, 0.0),
        axis(2, true, 0.0, 1.0),
        axis(1, true, 0.0, 0.0),
    ];
    guides.axes_style = AxesStyle::Interactive;
    guides.axes_size_points = Some(80.0);
    guides.pixels_per_point = 2.0;
    snapshot.view_info_lines = vec!["User Perspective".to_owned()];

    snapshot
}

fn region_with(snapshot: ViewportChromeSnapshot, atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

fn target_rect(region: &ViewportChromeRegion, control_id: &str) -> Result<PointRect, String> {
    region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .map(|target| target.rect)
        .ok_or_else(|| format!("no target {control_id}"))
}

fn moved(point: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers }
}

fn pressed(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn released(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn chrome_commands(commands: &[RegionCommand]) -> Vec<ChromeCommand> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => operation.chrome_command(),
            _ => None,
        })
        .collect()
}

fn line_count(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas) -> usize {
    region.laid_out(&VIEW, atlas).draw.items.iter().filter(|draw_item| matches!(draw_item, DrawItem::Line(_))).count()
}

#[test]
fn a_helpline_hides_the_cursor_only_while_it_draws_the_pointer_itself() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();
    let helpline = HelplineFacts {
        shape: HelplineShape::Spring,
        centre: RegionPoint { x: 400.0, y: 400.0 },
        pointer: RegionPoint { x: 500.0, y: 450.0 },
        ..HelplineFacts::default()
    };
    let mut plain = region_with(snapshot.clone(), &mut atlas);
    let lines_without = line_count(&mut plain, &mut atlas);

    snapshot.panels.guides.helpline = Some(helpline.clone());

    let mut region = region_with(snapshot.clone(), &mut atlas);
    let reply = region.respond(&moved(RegionPoint { x: 600.0, y: 600.0 }, KeyModifiers::default()));

    assert!(reply.hides_cursor);
    assert!(line_count(&mut region, &mut atlas) > lines_without + 6);

    snapshot.panels.guides.helpline = Some(HelplineFacts { shape: HelplineShape::Error, ..helpline });

    let mut stopped = region_with(snapshot, &mut atlas);

    assert!(!stopped.respond(&moved(RegionPoint { x: 600.0, y: 600.0 }, KeyModifiers::default())).hides_cursor);
    assert_eq!(HelplineShape::Spring.modal_pointer(), ModalPointer::Hidden);
    assert_eq!(HelplineShape::Error.modal_pointer(), ModalPointer::Stop);

    Ok(())
}

#[test]
fn a_move_helpline_leaves_its_pointer_to_the_window_system_and_draws_none_of_its_own() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();
    let mut plain = region_with(snapshot.clone(), &mut atlas);
    let lines_without = line_count(&mut plain, &mut atlas);

    snapshot.panels.guides.helpline = Some(HelplineFacts {
        shape: HelplineShape::Move,
        centre: RegionPoint { x: 400.0, y: 400.0 },
        pointer: RegionPoint { x: 500.0, y: 450.0 },
        ..HelplineFacts::default()
    });

    let mut region = region_with(snapshot, &mut atlas);
    let reply = region.respond(&moved(RegionPoint { x: 600.0, y: 600.0 }, KeyModifiers::default()));

    assert_eq!(HelplineShape::Move.modal_pointer(), ModalPointer::FourDirectionArrow);
    assert!(!reply.hides_cursor);
    assert_eq!(line_count(&mut region, &mut atlas), lines_without);

    Ok(())
}

#[test]
fn axes_ball_drag_orbits_and_a_click_looks_along_the_axis() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(guided_snapshot(), &mut atlas);
    let ball = target_rect(&region, "viewport.axes")?;
    let middle = RegionPoint { x: ball.x + 0.5 * ball.width, y: ball.y + 0.5 * ball.height };
    let mut commands = region.respond(&pressed(middle)).commands;

    for step in 1..=3 {
        let point = RegionPoint { x: middle.x + 10.0 * step as f32, y: middle.y };

        commands.extend(region.respond(&moved(point, KeyModifiers::default())).commands);
    }

    commands.extend(region.respond(&released(RegionPoint { x: middle.x + 30.0, y: middle.y })).commands);

    let phases: Vec<GesturePhase> = chrome_commands(&commands)
        .into_iter()
        .filter_map(|command| match command {
            ChromeCommand::OrbitView { phase, .. } => Some(phase),
            _ => None,
        })
        .collect();

    assert_eq!(phases.first(), Some(&GesturePhase::Begin));
    assert_eq!(phases.last(), Some(&GesturePhase::End));
    assert!(phases.contains(&GesturePhase::Move));
    assert!(!chrome_commands(&commands).iter().any(|command| matches!(command, ChromeCommand::LookAlong { .. })));

    region.laid_out(&VIEW, &mut atlas);

    let arm = 0.5 * (ball.width - 17.0) - 2.0;
    let x_bubble = RegionPoint { x: middle.x + arm, y: middle.y };
    let mut clicked = region.respond(&pressed(x_bubble)).commands;

    clicked.extend(region.respond(&released(x_bubble)).commands);
    assert!(
        chrome_commands(&clicked).contains(&ChromeCommand::LookAlong { axis_index: 0, positive: true }),
        "{clicked:?}"
    );

    Ok(())
}

#[test]
fn quad_view_draws_separators_and_its_centre_handle_moves_the_split() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();

    snapshot.panels.guides.quad = Some(QuadFacts { width_share: 0.5, height_share_from_bottom: 0.5 });

    let mut region = region_with(snapshot, &mut atlas);
    let handle = target_rect(&region, "viewport.quad.centre")?;
    let start = RegionPoint { x: handle.x + 0.5 * handle.width, y: handle.y + 0.5 * handle.height };
    let mut commands = region.respond(&pressed(start)).commands;
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };

    commands.extend(region.respond(&moved(RegionPoint { x: start.x + 120.0, y: start.y }, control)).commands);
    commands.extend(region.respond(&released(RegionPoint { x: start.x + 120.0, y: start.y })).commands);

    let change = chrome_commands(&commands)
        .into_iter()
        .find_map(|command| match command {
            ChromeCommand::ChangeSetting { change } if change.path == QUAD_CENTRE_PATH => Some(change),
            _ => None,
        })
        .ok_or("no quad centre change")?;

    assert_eq!(change.owner(), SettingOwner::View);
    let ShownValue::Reals(reals) = change.value else { return Err("quad centre is not reals".into()) };

    assert!(reals[0] > 0.55 && reals[0] < 0.65, "{reals:?}");
    assert_eq!(reals[2], 1.0);

    let quad = QuadFacts { width_share: 0.25, height_share_from_bottom: 0.75 };
    let rects = quad.corner_rects(PointRect::new(0.0, 0.0, 400.0, 200.0), 1.0);
    let rect_of = |corner: ViewportQuadCorner| rects.iter().find(|(at, _)| *at == corner).map(|(_, rect)| *rect);

    assert_eq!(rect_of(ViewportQuadCorner::TopLeft).map(|rect| rect.width), Some(99.5));
    assert_eq!(rect_of(ViewportQuadCorner::BottomRight).map(|rect| rect.y), Some(50.5));
    assert_eq!(ViewportQuadCorner::TopRight.side_name(), None);

    Ok(())
}

#[test]
fn playback_rate_line_leads_the_view_info() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();

    snapshot.panels.guides.playback_rate =
        Some(PlaybackRateFacts { text: "fps: 12.40".to_owned(), falls_behind: true });

    let mut region = region_with(snapshot, &mut atlas);
    let texts: Vec<String> = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();
    let rate = texts.iter().position(|text| text == "fps: 12.40").ok_or("no fps line")?;
    let title = texts.iter().position(|text| text == "User Perspective").ok_or("no view title")?;

    assert!(rate < title);

    Ok(())
}

fn missing_property() -> LiveProperty {
    LiveProperty { value: ShownValue::Missing, control: None, settable: false, arrives: None }
}

fn sidebar_region(snapshot: ViewportChromeSnapshot, tab: SidebarTab, atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();
    let mut snapshot = snapshot;

    let poll_reads = viewport_poll_reads(&snapshot, RenderEngine::default());

    insert_sidebar_table_layouts(&mut snapshot.panels, PropertiesContent::default(), &[], &poll_reads, &mut |_| {
        missing_property()
    });
    region.adopt(snapshot);
    region.toggle_sidebar();
    region.laid_out(&VIEW, atlas);

    let tab_id = tab.control_id();
    let tab_rect = region.targets().iter().find(|target| target.control_id == tab_id).map(|target| target.rect);

    if let Some(rect) = tab_rect {
        let point = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };

        region.respond(&moved(point, KeyModifiers::default()));
        region.laid_out(&VIEW, atlas);
        region.respond(&pressed(point));
        region.laid_out(&VIEW, atlas);
        region.respond(&released(point));
        region.laid_out(&VIEW, atlas);
    }

    region
}

#[test]
fn view_tab_lists_collections_and_quad_view_flags() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();
    let row = |id: u64, name: &str, shown: bool| CollectionRowFacts {
        id,
        name: name.to_owned(),
        starts_group: false,
        mark: CollectionMark::HoldsObjects,
        shown,
        parent_shown: true,
    };

    snapshot.panels.sidebar.collections =
        Some(CollectionsFacts { local: true, rows: vec![row(7, "Props", true), row(9, "Lights", false)] });
    snapshot.panels.values.insert(QUAD_SHOWN_PATH.to_owned(), ShownValue::Flag(true));
    snapshot.panels.sidebar.cameras = vec!["Camera".to_owned()];

    let region = sidebar_region(snapshot, SidebarTab::View, &mut atlas);
    let ids: Vec<&str> = region.targets().iter().map(|target| target.control_id.as_str()).collect();
    let isolate = SettingChange::new(&format!("{COLLECTION_ISOLATE_PREFIX}7"), ShownValue::Flag(true)).operator_id();

    assert!(ids.iter().any(|id| id.contains("VIEW3D_PT_collections")), "{ids:?}");
    assert!(ids.iter().any(|id| id.contains("VIEW3D_PT_quad_view")), "{ids:?}");
    assert!(ids.iter().any(|id| id.contains("view.use_local_camera")), "{ids:?}");

    let collections_closed = !ids.iter().any(|id| id.contains(COLLECTION_SHOWN_PREFIX));

    assert!(collections_closed || ids.iter().any(|id| *id == isolate));

    Ok(())
}

#[test]
fn item_tab_shows_custom_properties_and_point_median() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();

    snapshot.panels.sidebar.custom_properties =
        vec![CustomPropertyFacts { name: "prop".to_owned(), kind: CustomPropertyKind::Real }];

    let object_region = sidebar_region(snapshot.clone(), SidebarTab::Item, &mut atlas);

    assert!(object_region.targets().iter().any(|target| target.control_id.contains("VIEW3D_PT_context_properties")));

    snapshot.panels.in_edit_mode = true;
    snapshot.panels.sidebar.point_median = Some(PointMedianFacts {
        heading: "Median:".to_owned(),
        points: 3,
        single: false,
        radius: true,
        tilt: true,
        ..PointMedianFacts::default()
    });

    let edit_region = sidebar_region(snapshot, SidebarTab::Item, &mut atlas);
    let ids: Vec<&str> = edit_region.targets().iter().map(|target| target.control_id.as_str()).collect();

    assert!(ids.iter().any(|id| id.contains("median.point.location")), "{ids:?}");
    assert!(ids.iter().any(|id| id.contains("median.point.tilt@degrees")), "{ids:?}");

    Ok(())
}

#[test]
fn paint_modes_offer_slot_lists_and_keep_texture_masking_out_of_the_tool_header() {
    assert_eq!(
        slot_popup_of(ChromeMode::WeightPaint).map(|(popup, _)| popup.panel_id),
        Some("VIEW3D_PT_slots_vertex_groups")
    );
    assert!(!mode_popups_of(ChromeMode::TexturePaint).contains(&TEXTURE_PAINT_MASKING));
    assert!(ViewportPopup::every().find(|shown| shown.popup_id() == "VIEW3D_PT_slots_color_attributes").is_some());

    let (popup, _) = slot_popup_of(ChromeMode::VertexPaint).unwrap_or((TEXTURE_PAINT_MASKING, ""));
    let rows = [
        SlotRow {
            label: "Col".to_owned(),
            operation: Some(PressedOperation::ListRow(ListRowOperator {
                list: "color_attributes".to_owned(),
                index: 0,
            })),
            active: true,
        },
        SlotRow { label: "Attribute".to_owned(), operation: None, active: false },
    ];
    let layout = slot_list_layout(popup, &rows);
    let body = &layout.panels[0].body;

    assert!(matches!(&body[0], PanelRow::Operator { icon: Some(icon), .. } if icon == "RADIOBUT_ON"));
    assert!(matches!(&body[1], PanelRow::Label { .. }));
}

fn crossed_cursor() -> CursorFacts {
    let centre = RegionPoint { x: 200.0, y: 200.0 };
    let stroke = CursorStroke {
        from: RegionPoint { x: 205.0, y: 200.0 },
        to: RegionPoint { x: 217.0, y: 200.0 },
        colour: Rgba::new(0.0, 0.0, 0.0, 1.0),
    };

    CursorFacts { centre, strokes: vec![stroke; 12] }
}

#[test]
fn the_scene_cursor_draws_a_dashed_ring_and_its_arms() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(guided_snapshot(), &mut atlas);
    let without = line_count(&mut region, &mut atlas);
    let mut shown = guided_snapshot();

    shown.panels.guides.cursor = Some(crossed_cursor());
    region.adopt(shown);

    assert_eq!(line_count(&mut region, &mut atlas), without + 24);

    Ok(())
}

#[test]
fn guided_chrome_lays_out_in_under_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();

    snapshot.panels.guides.quad = Some(QuadFacts { width_share: 0.5, height_share_from_bottom: 0.5 });
    snapshot.panels.guides.helpline =
        Some(HelplineFacts { shape: HelplineShape::Trackball, ..HelplineFacts::default() });
    snapshot.panels.guides.proportional_circle = Some((RegionPoint { x: 300.0, y: 300.0 }, 120.0));
    snapshot.panels.guides.cursor = Some(crossed_cursor());

    let mut region = region_with(snapshot.clone(), &mut atlas);
    let mut slowest = Duration::ZERO;

    for round in 0..20 {
        let mut changed = snapshot.clone();

        changed.panels.guides.proportional_circle = Some((RegionPoint { x: 300.0, y: 300.0 }, 120.0 + round as f32));
        region.adopt(changed);

        let started = Instant::now();

        region.laid_out(&VIEW, &mut atlas);
        slowest = slowest.max(started.elapsed());
    }

    assert!(slowest < Duration::from_millis(1), "slowest layout took {slowest:?}");

    Ok(())
}

#[test]
fn a_guide_change_rebuilds_no_kept_part_and_redraws_the_guide() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();

    snapshot.panels.guides.proportional_circle = Some((RegionPoint { x: 300.0, y: 300.0 }, 120.0));

    let mut region = region_with(snapshot.clone(), &mut atlas);
    let builds = (region.header_item_builds(), region.tool_column_builds(), region.tool_settings_item_builds());
    let circle_before = region.laid_out(&VIEW, &mut atlas).draw.items.clone();

    snapshot.panels.guides.proportional_circle = Some((RegionPoint { x: 300.0, y: 300.0 }, 140.0));
    region.adopt(snapshot.clone());

    let circle_after = region.laid_out(&VIEW, &mut atlas).draw.items.clone();

    assert_ne!(circle_before, circle_after, "the circle is drawn at its new radius");
    assert_eq!(
        (region.header_item_builds(), region.tool_column_builds(), region.tool_settings_item_builds()),
        builds,
        "a guide change rebuilds no header, tool column or tool settings item"
    );
    assert_eq!(region.snapshot().panels.guides.proportional_circle, snapshot.panels.guides.proportional_circle);

    snapshot.overlays_shown = !snapshot.overlays_shown;
    region.adopt(snapshot.clone());
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.snapshot(), &snapshot, "a change outside the guides is adopted whole");
    assert!(region.header_item_builds() > builds.0, "a change outside the guides rebuilds the header items");

    Ok(())
}

fn painted_with(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, wanted: Rgba) -> usize {
    region
        .laid_out(&VIEW, atlas)
        .draw
        .items
        .iter()
        .filter(|draw_item| match draw_item {
            DrawItem::Line(line) => line.colour == wanted,
            DrawItem::Text(run) => run.colour == wanted,
            _ => false,
        })
        .count()
}

#[test]
fn a_camera_view_draws_its_frame_guides_and_name() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = guided_snapshot();
    let mut plain = region_with(snapshot.clone(), &mut atlas);
    let lines_without = line_count(&mut plain, &mut atlas);

    snapshot.panels.guides.camera_frame = Some(CameraFrameFacts {
        frame: PointRect::new(200.0, 200.0, 800.0, 450.0),
        passepartout_alpha: Some(0.5),
        guides: Some(CameraGuides {
            composition: vec![[[0.0, 0.5], [1.0, 0.5]]],
            composition_color: [0.25, 0.5, 0.75, 1.0],
            ..CameraGuides::default()
        }),
        name: Some("Camera".to_owned()),
        locks_camera: false,
    });

    let mut region = region_with(snapshot, &mut atlas);
    let shows_name = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .any(|draw_item| matches!(draw_item, DrawItem::Text(run) if run.text == "Camera"));

    assert!(shows_name, "the camera's name stands under its frame");
    assert!(painted_with(&mut region, &mut atlas, Rgba::new(0.25, 0.5, 0.75, 1.0)) > 10, "the guide is dashed");
    assert!(line_count(&mut region, &mut atlas) > lines_without + 100, "the frame is dashed on all four sides");

    Ok(())
}
