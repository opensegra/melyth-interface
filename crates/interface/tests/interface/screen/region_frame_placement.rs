use melyth_interface::layout::region_frame::{
    HEADER_SIZE_POINTS, PREVIEW_HEIGHT_SHARE, PlacedRegion, PreviewPlacement, RegionAlignment, RegionType,
};
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_region_factory::region_frames_of;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface_draw::point_rect::PointRect;

const PIXELS_PER_POINT: f32 = 2.0;
const HEADER_PIXELS: i32 = 52;
const TOOLBAR_FIRST_PIXELS: i32 = 112;
const TOOLBAR_RELAID_PIXELS: i32 = 113;
const SIDEBAR_PIXELS: i32 = 561;

fn viewport_area() -> PointRect {
    PointRect::new(0.0, 30.0, 900.0, 600.0)
}

fn placed_of(placed: &[PlacedRegion], region: RegionType) -> PlacedRegion {
    placed.iter().copied().find(|shown| shown.region == region).unwrap_or_else(|| panic!("{region:?} is not placed"))
}

fn width_pixels(shown: PlacedRegion) -> i32 {
    shown.pixels.width() + 1
}

fn height_pixels(shown: PlacedRegion) -> i32 {
    shown.pixels.height() + 1
}

#[test]
fn viewport_regions_take_the_reference_sizes_at_first_layout() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    let placed = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert_eq!(height_pixels(placed_of(&placed, RegionType::Header)), HEADER_PIXELS);
    assert_eq!(height_pixels(placed_of(&placed, RegionType::ToolHeader)), HEADER_PIXELS);
    assert_eq!(width_pixels(placed_of(&placed, RegionType::Tools)), TOOLBAR_FIRST_PIXELS);
    assert!(placed_of(&placed, RegionType::Ui).hidden);
    assert!(
        [RegionType::Header, RegionType::ToolHeader, RegionType::Tools]
            .into_iter()
            .all(|region| placed_of(&placed, region).overlaps)
    );
    assert_eq!(width_pixels(placed_of(&placed, RegionType::Window)), (900.0 * PIXELS_PER_POINT) as i32);
}

#[test]
fn the_toolbar_grows_one_pixel_on_the_second_layout_as_the_reference_rounds_its_stored_size() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    frames.placed(viewport_area(), PIXELS_PER_POINT);

    let relaid = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert_eq!(width_pixels(placed_of(&relaid, RegionType::Tools)), TOOLBAR_RELAID_PIXELS);
}

#[test]
fn the_sidebar_shown_takes_the_reference_width() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    assert!(frames.set_shown(RegionType::Ui, true));

    let placed = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert_eq!(width_pixels(placed_of(&placed, RegionType::Ui)), SIDEBAR_PIXELS);
}

#[test]
fn a_new_area_places_its_regions_at_the_screens_pixels_per_point() {
    let tree = ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport };
    let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

    screen.show("layout", Some(tree));

    let area = screen.shown_areas().iter().find(|area| area.id == 1).unwrap_or_else(|| panic!("no viewport area"));

    assert_eq!(width_pixels(placed_of(area.placed_regions(), RegionType::Tools)), TOOLBAR_FIRST_PIXELS);
    assert_eq!(height_pixels(placed_of(area.placed_regions(), RegionType::Header)), HEADER_PIXELS);
}

#[test]
fn each_workspace_opens_its_toolbar_at_the_reference_width() {
    let reference_widths = [
        ("layout", TOOLBAR_FIRST_PIXELS),
        ("modeling", 192),
        ("sculpting", 777),
        ("uv", 1044),
        ("texture-paint", 903),
        ("geometry-nodes", 1204),
    ];
    let wide_area = PointRect::new(0.0, 30.0, 1400.0, 800.0);

    for (workspace_id, reference_pixels) in reference_widths {
        let mut frames = region_frames_of(&ScreenEditor::Viewport, workspace_id, None);

        let placed = frames.placed(wide_area, PIXELS_PER_POINT);

        assert_eq!(width_pixels(placed_of(&placed, RegionType::Tools)), reference_pixels, "{workspace_id}");
    }
}

fn reference_names(editor: &ScreenEditor, workspace_id: &str) -> Vec<String> {
    let mut frames = region_frames_of(editor, workspace_id, None);

    frames
        .placed(PointRect::new(0.0, 30.0, 1000.0, 700.0), PIXELS_PER_POINT)
        .iter()
        .map(|shown| {
            let hidden = if shown.rect.is_none() { ":H" } else { "" };

            format!("{}{hidden}", shown.region.reference_name())
        })
        .collect()
}

#[test]
fn each_editor_lists_the_reference_regions_in_order_with_their_hidden_flags() {
    use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
    use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;

    let reference = [
        (ScreenEditor::Properties { tab: String::new() }, "layout", "HEADER NAVIGATION_BAR WINDOW"),
        (ScreenEditor::Timeline, "layout", "HEADER FOOTER:H CHANNELS:H UI:H WINDOW"),
        (
            ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet },
            "animation",
            "HEADER FOOTER CHANNELS UI WINDOW",
        ),
        (
            ScreenEditor::Animation { kind: AnimationEditorKind::Graph },
            "layout",
            "HEADER FOOTER:H CHANNELS:H UI:H WINDOW",
        ),
        (
            ScreenEditor::Animation { kind: AnimationEditorKind::NonlinearAnimation },
            "layout",
            "HEADER FOOTER:H CHANNELS:H UI:H WINDOW",
        ),
        (
            ScreenEditor::Viewport,
            "layout",
            "HEADER TOOL_HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H TOOLS UI:H HUD:H WINDOW",
        ),
        (
            ScreenEditor::Viewport,
            "sculpting",
            "HEADER TOOL_HEADER ASSET_SHELF ASSET_SHELF_HEADER TOOLS UI:H HUD:H WINDOW",
        ),
        (ScreenEditor::Viewport, "shading", "HEADER TOOL_HEADER ASSET_SHELF ASSET_SHELF_HEADER TOOLS:H UI:H WINDOW"),
        (
            ScreenEditor::Image { uv: true },
            "uv",
            "HEADER TOOL_HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H UI:H TOOLS WINDOW",
        ),
        (
            ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes },
            "geometry-nodes",
            "HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H UI:H TOOLS:H WINDOW",
        ),
        (
            ScreenEditor::Media { editor: MediaEditorKind::Sequencer },
            "video-editing",
            "HEADER TOOL_HEADER:H FOOTER:H SCRUBBING:H TOOLS:H CHANNELS:H UI:H PREVIEW:H WINDOW",
        ),
        (
            ScreenEditor::Media { editor: MediaEditorKind::Clip },
            "motion-tracking",
            "HEADER CHANNELS:H TOOLS:H UI:H PREVIEW:H WINDOW",
        ),
        (ScreenEditor::Spreadsheet, "geometry-nodes", "HEADER FOOTER TOOLS UI:H WINDOW"),
        (ScreenEditor::Text, "scripting", "HEADER FOOTER UI:H WINDOW"),
        (ScreenEditor::Info, "scripting", "HEADER:H WINDOW"),
        (ScreenEditor::FileBrowser { assets: false }, "shading", "HEADER TOOLS:H UI EXECUTE:H TOOL_PROPS:H WINDOW"),
    ];

    for (editor, workspace_id, names) in reference {
        assert_eq!(reference_names(&editor, workspace_id).join(" "), names, "{editor:?} in {workspace_id}");
    }
}

#[test]
fn the_media_editors_preview_frame_starts_hidden_and_shows_when_asked() {
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;

    for editor in [MediaEditorKind::Sequencer, MediaEditorKind::Clip] {
        let mut frames = region_frames_of(&ScreenEditor::Media { editor }, "layout", None);

        assert!(!frames.is_shown(RegionType::Preview), "{editor:?} starts hidden");
        assert!(frames.set_shown(RegionType::Preview, true), "{editor:?} lists the frame");
        assert!(frames.is_shown(RegionType::Preview), "{editor:?} shows it");
    }
}

#[test]
fn the_sequencer_preview_frame_follows_its_view_type() {
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;

    let area = PointRect::new(0.0, 30.0, 1000.0, 700.0);
    let below_header_points = area.height - HEADER_SIZE_POINTS as f32;
    let mut frames =
        region_frames_of(&ScreenEditor::Media { editor: MediaEditorKind::Sequencer }, "video-editing", None);

    assert!(frames.place_preview(PreviewPlacement::AboveMain, area.height));
    assert!(!frames.place_preview(PreviewPlacement::AboveMain, area.height), "placing it again changes nothing");

    let above = frames.placed(area, PIXELS_PER_POINT);
    let preview = placed_of(&above, RegionType::Preview);
    let shared_points = (PREVIEW_HEIGHT_SHARE * below_header_points).round();

    assert_eq!(preview.alignment, RegionAlignment::Top);
    assert!(preview.rect.is_some_and(|rect| (rect.height - shared_points).abs() <= 1.0), "{preview:?}");
    assert!(placed_of(&above, RegionType::Window).rect.is_some_and(|rect| rect.height > 0.0));

    assert!(frames.place_preview(PreviewPlacement::Whole, area.height));

    let whole = frames.placed(area, PIXELS_PER_POINT);
    let preview = placed_of(&whole, RegionType::Preview);

    assert_eq!(preview.alignment, RegionAlignment::None);
    assert!(preview.rect.is_some_and(|rect| (rect.height - below_header_points).abs() <= 1.0), "{preview:?}");

    assert!(frames.place_preview(PreviewPlacement::Hidden, area.height));
    assert!(!frames.is_shown(RegionType::Preview));
    assert!(placed_of(&frames.placed(area, PIXELS_PER_POINT), RegionType::Preview).rect.is_none());
}

#[test]
fn the_clip_preview_frame_takes_the_area_in_graph_and_dope_sheet_views() {
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;

    let area = PointRect::new(0.0, 30.0, 1000.0, 700.0);
    let mut frames = region_frames_of(&ScreenEditor::Media { editor: MediaEditorKind::Clip }, "motion-tracking", None);

    assert!(!frames.place_preview(PreviewPlacement::Hidden, area.height), "the clip view starts without it");
    assert!(frames.place_preview(PreviewPlacement::Whole, area.height));

    let placed = frames.placed(area, PIXELS_PER_POINT);

    assert!(placed_of(&placed, RegionType::Preview).rect.is_some_and(|rect| rect.height > 0.0));
}

#[test]
fn every_editor_can_toggle_its_header_region() {
    use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
    use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;

    let _reference = [
        (ScreenEditor::Properties { tab: String::new() }, "layout", "HEADER NAVIGATION_BAR WINDOW"),
        (ScreenEditor::Timeline, "layout", "HEADER FOOTER:H CHANNELS:H UI:H WINDOW"),
        (
            ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet },
            "animation",
            "HEADER FOOTER CHANNELS UI WINDOW",
        ),
        (
            ScreenEditor::Animation { kind: AnimationEditorKind::Graph },
            "layout",
            "HEADER FOOTER:H CHANNELS:H UI:H WINDOW",
        ),
        (
            ScreenEditor::Viewport,
            "layout",
            "HEADER TOOL_HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H TOOLS UI:H HUD:H WINDOW",
        ),
        (
            ScreenEditor::Viewport,
            "sculpting",
            "HEADER TOOL_HEADER ASSET_SHELF ASSET_SHELF_HEADER TOOLS UI:H HUD:H WINDOW",
        ),
        (ScreenEditor::Viewport, "shading", "HEADER TOOL_HEADER ASSET_SHELF ASSET_SHELF_HEADER TOOLS:H UI:H WINDOW"),
        (
            ScreenEditor::Image { uv: false },
            "rendering",
            "HEADER TOOL_HEADER:H ASSET_SHELF:H ASSET_SHELF_HEADER:H UI TOOLS:H WINDOW",
        ),
        (
            ScreenEditor::Image { uv: false },
            "texture-paint",
            "HEADER TOOL_HEADER ASSET_SHELF ASSET_SHELF_HEADER UI:H TOOLS WINDOW",
        ),
        (
            ScreenEditor::Image { uv: true },
            "uv",
            "HEADER TOOL_HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H UI:H TOOLS WINDOW",
        ),
        (
            ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes },
            "geometry-nodes",
            "HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H UI:H TOOLS:H WINDOW",
        ),
        (
            ScreenEditor::Nodes { kind: NodeEditorKind::Compositor },
            "compositing",
            "HEADER ASSET_SHELF ASSET_SHELF_HEADER UI TOOLS:H WINDOW",
        ),
        (
            ScreenEditor::Nodes { kind: NodeEditorKind::Shader },
            "shading",
            "HEADER ASSET_SHELF:H ASSET_SHELF_HEADER:H UI:H TOOLS:H WINDOW",
        ),
        (
            ScreenEditor::Media { editor: MediaEditorKind::Sequencer },
            "video-editing",
            "HEADER TOOL_HEADER:H FOOTER:H TOOLS:H CHANNELS:H UI:H WINDOW",
        ),
        (ScreenEditor::Media { editor: MediaEditorKind::Clip }, "layout", "HEADER CHANNELS:H TOOLS:H UI:H WINDOW"),
        (ScreenEditor::Spreadsheet, "geometry-nodes", "HEADER FOOTER TOOLS UI:H WINDOW"),
        (ScreenEditor::Text, "scripting", "HEADER FOOTER UI:H WINDOW"),
        (ScreenEditor::Info, "scripting", "HEADER:H WINDOW"),
        (ScreenEditor::FileBrowser { assets: false }, "shading", "HEADER TOOLS:H UI EXECUTE:H TOOL_PROPS:H WINDOW"),
    ];

    let editors = [
        ScreenEditor::Properties { tab: String::new() },
        ScreenEditor::Outliner { display: String::new() },
        ScreenEditor::Timeline,
        ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet },
        ScreenEditor::Image { uv: false },
        ScreenEditor::Nodes { kind: NodeEditorKind::Shader },
        ScreenEditor::FileBrowser { assets: false },
        ScreenEditor::Spreadsheet,
        ScreenEditor::Console,
        ScreenEditor::Info,
        ScreenEditor::Text,
    ];

    for editor in editors {
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

        screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: editor.clone() }));

        let header_hidden = |screen: &InterfaceScreen| {
            let area = screen.shown_areas().iter().find(|area| area.id == 1);

            area.map(|area| placed_of(area.placed_regions(), RegionType::Header).hidden)
        };

        assert_eq!(header_hidden(&screen), Some(false), "{editor:?} header should start shown");
        assert!(screen.toggle_area_region(1, RegionType::Header), "{editor:?} should toggle header");
        assert_eq!(header_hidden(&screen), Some(true), "{editor:?} header should be hidden");
        assert!(screen.toggle_area_region(1, RegionType::Header), "{editor:?} should toggle header back");
        assert_eq!(header_hidden(&screen), Some(false), "{editor:?} header should be shown again");
    }
}

#[test]
fn toggling_footer_and_channels_updates_placed_regions_across_editors() {
    use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;

    let cases = [
        (ScreenEditor::Timeline, RegionType::Footer, false),
        (ScreenEditor::Timeline, RegionType::Channels, false),
        (ScreenEditor::Spreadsheet, RegionType::Footer, true),
        (ScreenEditor::Text, RegionType::Footer, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet }, RegionType::Footer, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet }, RegionType::Channels, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::Graph }, RegionType::Footer, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::Graph }, RegionType::Channels, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::NonlinearAnimation }, RegionType::Footer, false),
        (ScreenEditor::Animation { kind: AnimationEditorKind::NonlinearAnimation }, RegionType::Channels, false),
        (ScreenEditor::Media { editor: MediaEditorKind::Sequencer }, RegionType::Footer, false),
        (ScreenEditor::Media { editor: MediaEditorKind::Sequencer }, RegionType::Channels, false),
        (ScreenEditor::Media { editor: MediaEditorKind::Clip }, RegionType::Channels, false),
    ];

    for (editor, region, initially_shown) in cases {
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

        screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: editor.clone() }));

        let before = screen.shown_area(1).unwrap_or_else(|| panic!("missing area for {editor:?}"));

        assert_eq!(before.is_region_shown(region), initially_shown, "{editor:?} {region:?}");
        assert_eq!(placed_of(before.placed_regions(), region).rect.is_some(), initially_shown);

        assert!(screen.toggle_area_region(1, region), "failed to toggle {region:?} on {editor:?}");

        let after = screen.shown_area(1).unwrap_or_else(|| panic!("missing area for {editor:?}"));

        assert_eq!(after.is_region_shown(region), !initially_shown, "{editor:?} {region:?}");
        assert_eq!(placed_of(after.placed_regions(), region).rect.is_some(), !initially_shown);
    }
}

#[test]
fn viewport_hud_toggles_flag_without_failing() {
    let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }));

    let before = screen.shown_area(1).unwrap_or_else(|| panic!("missing viewport area"));

    assert!(before.shows_operation_panel());
    assert!(placed_of(before.placed_regions(), RegionType::Hud).rect.is_none());

    assert!(screen.toggle_area_region(1, RegionType::Hud));

    let after = screen.shown_area(1).unwrap_or_else(|| panic!("missing viewport area"));

    assert!(!after.shows_operation_panel());
    assert!(screen.toggle_area_region(1, RegionType::Hud));
    assert!(screen.shown_area(1).is_some_and(|area| area.shows_operation_panel()));
}

#[test]
fn only_areas_with_a_last_operation_panel_toggle_it() {
    let shown_after_toggle = |editor: ScreenEditor| {
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

        screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor }));

        let toggled = screen.toggle_area_region(1, RegionType::Hud);

        (toggled, screen.shown_area(1).is_some_and(|area| area.shows_operation_panel()))
    };

    assert_eq!(shown_after_toggle(ScreenEditor::Viewport), (true, false));
    assert_eq!(shown_after_toggle(ScreenEditor::Outliner), (false, false));
}

#[test]
fn dragging_the_timeline_channels_edge_resizes_channels() {
    use melyth_interface::hit_path::region_event::{CursorShape, KeyModifiers, LogicalPointerButton, RegionEvent};
    use melyth_interface_draw::point_rect::RegionPoint;

    let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Timeline }));
    assert!(screen.toggle_area_region(1, RegionType::Channels));

    let before = placed_of(
        screen.shown_area(1).unwrap_or_else(|| panic!("missing timeline area")).placed_regions(),
        RegionType::Channels,
    )
    .rect
    .unwrap_or_else(|| panic!("channels rect missing"));
    let modifiers = KeyModifiers::default();
    let edge = RegionPoint { x: before.max_x() - 1.0, y: before.y + before.height / 2.0 };
    let dragged = RegionPoint { x: edge.x + 60.0, y: edge.y };

    let hovered = screen.respond(&RegionEvent::PointerMoved { point: edge, modifiers });

    assert_eq!(hovered.cursor, CursorShape::HorizontalResize);

    screen.respond(&RegionEvent::PointerPressed {
        point: edge,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerMoved { point: dragged, modifiers });
    screen.respond(&RegionEvent::PointerReleased { point: dragged, button: LogicalPointerButton::Primary, modifiers });

    let after = placed_of(
        screen.shown_area(1).unwrap_or_else(|| panic!("missing timeline area")).placed_regions(),
        RegionType::Channels,
    )
    .rect
    .unwrap_or_else(|| panic!("channels rect missing after drag"));

    assert!((after.width - before.width - 60.0).abs() <= 1.0);
}
#[test]
fn tool_header_and_tools_regions_toggle_across_editors() {
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
    use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;

    let cases = [
        (ScreenEditor::Image { uv: false }, "layout", RegionType::ToolHeader),
        (ScreenEditor::Image { uv: false }, "layout", RegionType::Tools),
        (ScreenEditor::Image { uv: true }, "uv", RegionType::ToolHeader),
        (ScreenEditor::Image { uv: true }, "uv", RegionType::Tools),
        (ScreenEditor::Media { editor: MediaEditorKind::Sequencer }, "layout", RegionType::ToolHeader),
        (ScreenEditor::Media { editor: MediaEditorKind::Sequencer }, "layout", RegionType::Tools),
        (ScreenEditor::Media { editor: MediaEditorKind::Clip }, "layout", RegionType::Tools),
        (ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes }, "geometry-nodes", RegionType::Tools),
        (ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }, "compositing", RegionType::Tools),
        (ScreenEditor::Nodes { kind: NodeEditorKind::Shader }, "shading", RegionType::Tools),
        (ScreenEditor::FileBrowser { assets: false }, "shading", RegionType::Tools),
        (ScreenEditor::Spreadsheet, "geometry-nodes", RegionType::Tools),
    ];

    for (editor, workspace_id, region) in cases {
        let tree = ScreenAreaTree::Area { id: 1, editor: editor.clone() };
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

        screen.show(workspace_id, Some(tree));

        let was_shown = {
            let area = screen.shown_area(1).unwrap_or_else(|| panic!("missing area for {editor:?}"));

            placed_of(area.placed_regions(), region).rect.is_some()
        };

        assert!(screen.toggle_area_region(1, region), "failed to toggle {region:?} on {editor:?}");

        let area = screen.shown_area(1).unwrap_or_else(|| panic!("missing area for {editor:?}"));
        let is_shown = placed_of(area.placed_regions(), region).rect.is_some();

        assert_ne!(is_shown, was_shown, "{region:?} visibility did not flip on {editor:?}");
    }
}

#[test]
fn toggling_asset_shelf_and_ui_regions_updates_placed_regions_for_all_editors() {
    use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
    use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
    use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;

    let shelf_editors = [
        ScreenEditor::Viewport,
        ScreenEditor::Image { uv: false },
        ScreenEditor::Image { uv: true },
        ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes },
        ScreenEditor::Nodes { kind: NodeEditorKind::Compositor },
    ];

    for editor in shelf_editors {
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);
        let tree = ScreenAreaTree::Area { id: 1, editor: editor.clone() };

        screen.show("layout", Some(tree));
        assert!(screen.toggle_area_region(1, RegionType::AssetShelf), "toggle ASSET_SHELF in {editor:?}");

        let area = screen.shown_areas().iter().find(|area| area.id == 1).unwrap_or_else(|| panic!("no area"));

        assert!(!placed_of(area.placed_regions(), RegionType::AssetShelf).hidden, "{editor:?}");
        assert!(!placed_of(area.placed_regions(), RegionType::AssetShelfHeader).hidden, "{editor:?}");
    }

    let ui_editors = [
        ScreenEditor::Viewport,
        ScreenEditor::Timeline,
        ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet },
        ScreenEditor::Animation { kind: AnimationEditorKind::Graph },
        ScreenEditor::Image { uv: false },
        ScreenEditor::Image { uv: true },
        ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes },
        ScreenEditor::Nodes { kind: NodeEditorKind::Compositor },
        ScreenEditor::Media { editor: MediaEditorKind::Sequencer },
        ScreenEditor::Media { editor: MediaEditorKind::Clip },
        ScreenEditor::Text,
        ScreenEditor::Spreadsheet,
    ];

    for editor in ui_editors {
        let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);
        let tree = ScreenAreaTree::Area { id: 1, editor: editor.clone() };

        screen.show("layout", Some(tree));
        assert!(screen.toggle_area_region(1, RegionType::Ui), "toggle UI in {editor:?}");

        let area = screen.shown_areas().iter().find(|area| area.id == 1).unwrap_or_else(|| panic!("no area"));

        assert!(!placed_of(area.placed_regions(), RegionType::Ui).hidden, "{editor:?}");
    }
}

#[test]
fn hiding_the_viewport_header_hides_its_tool_header_and_showing_restores_it() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    assert!(frames.toggled(RegionType::Header));

    let hidden = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert!(placed_of(&hidden, RegionType::Header).hidden);
    assert!(placed_of(&hidden, RegionType::ToolHeader).hidden);
    assert_eq!(placed_of(&hidden, RegionType::ToolHeader).rect, None);

    assert!(frames.toggled(RegionType::Header));

    let restored = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert!(!placed_of(&restored, RegionType::Header).hidden);
    assert!(!placed_of(&restored, RegionType::ToolHeader).hidden);
    assert_eq!(height_pixels(placed_of(&restored, RegionType::ToolHeader)), HEADER_PIXELS);
}

#[test]
fn t_after_n_hides_the_toolbar_and_keeps_the_tool_settings_row() {
    let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }));

    assert!(screen.toggle_area_region(1, RegionType::Ui), "N shows the sidebar");
    assert!(screen.toggle_area_region(1, RegionType::Tools), "T toggles the toolbar");

    let area = screen.shown_area(1).unwrap_or_else(|| panic!("missing viewport area"));
    let placed = area.placed_regions();

    assert!(placed_of(placed, RegionType::Tools).hidden, "T hides the toolbar (3D View Generic, wm.context_toggle)");
    assert!(!placed_of(placed, RegionType::ToolHeader).hidden, "the tool settings row stays");
    assert!(placed_of(placed, RegionType::ToolHeader).rect.is_some());
    assert!(!placed_of(placed, RegionType::Ui).hidden, "the sidebar stays");
}

#[test]
fn hiding_the_tool_header_first_keeps_it_hidden_when_the_header_toggles() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    assert!(frames.toggled(RegionType::ToolHeader));
    assert!(frames.toggled(RegionType::Header));
    assert!(frames.toggled(RegionType::Header));

    let placed = frames.placed(viewport_area(), PIXELS_PER_POINT);

    assert!(!placed_of(&placed, RegionType::Header).hidden);
    assert!(placed_of(&placed, RegionType::ToolHeader).hidden);
    assert_eq!(placed_of(&placed, RegionType::ToolHeader).rect, None);
}

#[test]
fn narrow_viewport_clamps_an_oversized_sidebar_and_keeps_tabs_when_smaller() {
    let mut frames = region_frames_of(&ScreenEditor::Viewport, "layout", None);

    assert!(frames.set_shown(RegionType::Ui, true));

    let narrow = PointRect::new(0.0, 30.0, 200.0, 600.0);
    let placed = frames.placed(narrow, PIXELS_PER_POINT);
    let tools = placed_of(&placed, RegionType::Tools);
    let sidebar = placed_of(&placed, RegionType::Ui);

    assert!(sidebar.rect.is_some());
    assert!(sidebar.pixels.x_min > tools.pixels.x_max);
    assert_eq!(width_pixels(sidebar), (200.0 * PIXELS_PER_POINT) as i32 - width_pixels(tools));

    let tiny = PointRect::new(0.0, 30.0, 90.0, 600.0);
    let tiny_placed = frames.placed(tiny, PIXELS_PER_POINT);
    let tiny_sidebar = placed_of(&tiny_placed, RegionType::Ui);

    assert!(tiny_sidebar.rect.is_some());
    assert_eq!(width_pixels(tiny_sidebar), (26.0 * PIXELS_PER_POINT) as i32);
}

#[test]
fn modeling_and_uv_viewports_place_the_sidebar_above_the_asset_shelf() {
    for workspace_id in ["modeling", "uv"] {
        let mut frames = region_frames_of(&ScreenEditor::Viewport, workspace_id, None);

        assert!(frames.set_shown(RegionType::Ui, true));

        let placed = frames.placed(PointRect::new(0.0, 30.0, 1400.0, 800.0), PIXELS_PER_POINT);
        let shelf = placed_of(&placed, RegionType::AssetShelf);
        let shelf_header = placed_of(&placed, RegionType::AssetShelfHeader);
        let sidebar = placed_of(&placed, RegionType::Ui);

        assert_eq!(height_pixels(shelf), 119, "{workspace_id}");
        assert_eq!(height_pixels(shelf_header), 48, "{workspace_id}");
        assert_eq!(sidebar.pixels.y_min, shelf_header.pixels.y_max + 1, "{workspace_id}");
    }
}
