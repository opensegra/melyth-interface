use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::screen::window_frames::WindowChrome;

const WINDOW_WIDTH_POINTS: f32 = 1280.0;
const WINDOW_HEIGHT_POINTS: f32 = 720.0;
const PIXELS_PER_POINT: f32 = 2.0;
const STARTUP_VIEW_SHARE: f32 = 956.0 / 1033.0;

fn layout_tree() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 4,
        direction: SplitDirection::Stacked,
        fraction: STARTUP_VIEW_SHARE,
        first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
    }
}

fn reference_pixel_rects(screen: &InterfaceScreen) -> Vec<(i64, [i64; 4])> {
    let pixels = |points: f32| (points * PIXELS_PER_POINT).round() as i64;
    let mut rects: Vec<(i64, [i64; 4])> = screen
        .every_shown_area()
        .filter(|area| !area.region().family().belongs_to_window())
        .map(|area| {
            let frame = area.frame;
            let bottom_points = WINDOW_HEIGHT_POINTS - frame.max_y();

            (area.id, [pixels(frame.x), pixels(bottom_points), pixels(frame.width), pixels(frame.height)])
        })
        .collect();

    rects.sort();

    rects
}

#[test]
fn the_layout_areas_sit_on_the_pixels_the_reference_places_them_at() {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.set_chrome(WindowChrome {
        shows_top_bar: true,
        shows_status_bar: true,
        shows_inspector: true,
        ..WindowChrome::default()
    });
    screen.adopt_workspace("layout", layout_tree(), true);
    screen.show("layout", None);

    assert_eq!(
        reference_pixel_rects(&screen),
        vec![
            (-4, [2107, 47, 449, 1089]),
            (-3, [2107, 1143, 449, 244]),
            (1, [4, 147, 2096, 1240]),
            (2, [4, 47, 2096, 93]),
        ]
    );
}

fn split(
    id: i64,
    direction: SplitDirection,
    fraction: f32,
    first: ScreenAreaTree,
    second: ScreenAreaTree,
) -> ScreenAreaTree {
    ScreenAreaTree::Split { id, direction, fraction, first: Box::new(first), second: Box::new(second) }
}

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn reference_area_and_header_rects(screen: &InterfaceScreen) -> Vec<(i64, [i64; 4], [i64; 4])> {
    let pixels = |points: f32| (points * PIXELS_PER_POINT).round() as i64;
    let window_height_pixels = (WINDOW_HEIGHT_POINTS * PIXELS_PER_POINT).round() as i64;
    let mut rects: Vec<(i64, [i64; 4], [i64; 4])> = screen
        .every_shown_area()
        .filter(|area| !area.region().family().belongs_to_window())
        .map(|area| {
            let frame = area.frame;
            let bottom_points = WINDOW_HEIGHT_POINTS - frame.max_y();
            let area_rect = [pixels(frame.x), pixels(bottom_points), pixels(frame.width), pixels(frame.height)];
            let header_rect = area
                .placed_regions()
                .iter()
                .find(|placed| placed.region == RegionType::Header)
                .filter(|placed| placed.rect.is_some())
                .map_or([0, 0, 0, 0], |placed| {
                    [
                        placed.pixels.x_min as i64,
                        window_height_pixels + placed.pixels.y_min as i64,
                        (placed.pixels.width() + 1) as i64,
                        (placed.pixels.height() + 1) as i64,
                    ]
                });

            (area.id, area_rect, header_rect)
        })
        .collect();

    rects.sort_by_key(|(id, _, _)| *id);

    rects
}

fn screen_for(workspace_id: &str, tree: ScreenAreaTree, uses_inspector: bool) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.set_chrome(WindowChrome {
        shows_top_bar: true,
        shows_status_bar: true,
        shows_inspector: true,
        ..WindowChrome::default()
    });
    screen.adopt_workspace(workspace_id, tree, uses_inspector);
    screen.show(workspace_id, None);

    screen
}

#[test]
fn stacked_workspaces_place_their_areas_and_headers_on_the_reference_pixels() {
    let shading = screen_for(
        "shading",
        split(
            7,
            SplitDirection::Stacked,
            0.500344,
            split(
                5,
                SplitDirection::SideBySide,
                0.184974,
                area(1, ScreenEditor::FileBrowser { assets: false }),
                area(2, ScreenEditor::Viewport),
            ),
            split(
                6,
                SplitDirection::SideBySide,
                0.184974,
                area(3, ScreenEditor::Image { uv: false }),
                area(4, ScreenEditor::Nodes { kind: NodeEditorKind::Shader }),
            ),
        ),
        true,
    );

    assert_eq!(
        reference_area_and_header_rects(&shading),
        vec![
            (-4, [2107, 47, 449, 1089], [2107, 1084, 449, 52]),
            (-3, [2107, 1143, 449, 244], [2107, 1335, 449, 52]),
            (1, [4, 720, 382, 667], [4, 1335, 382, 52]),
            (2, [393, 720, 1707, 667], [393, 1335, 1707, 52]),
            (3, [4, 47, 382, 666], [4, 661, 382, 52]),
            (4, [393, 47, 1707, 666], [393, 661, 1707, 52]),
        ]
    );

    let compositing = screen_for(
        "compositing",
        split(
            5,
            SplitDirection::Stacked,
            0.461115,
            split(
                6,
                SplitDirection::SideBySide,
                0.821805,
                area(1, ScreenEditor::Image { uv: false }),
                area(7, ScreenEditor::Properties { tab: "output".to_owned() }),
            ),
            split(
                4,
                SplitDirection::Stacked,
                0.927203,
                area(2, ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
                area(3, ScreenEditor::Timeline),
            ),
        ),
        false,
    );

    assert_eq!(
        reference_area_and_header_rects(&compositing),
        vec![
            (1, [4, 773, 2096, 614], [4, 1335, 2096, 52]),
            (2, [4, 104, 2552, 662], [4, 714, 2552, 52]),
            (3, [4, 47, 2552, 50], [4, 47, 2552, 50]),
            (7, [2107, 773, 449, 614], [2107, 1335, 449, 52]),
        ]
    );

    let geometry_nodes = screen_for(
        "geometry-nodes",
        split(
            7,
            SplitDirection::Stacked,
            0.461803,
            split(
                5,
                SplitDirection::SideBySide,
                0.416548,
                area(1, ScreenEditor::Spreadsheet),
                area(2, ScreenEditor::Viewport),
            ),
            split(
                6,
                SplitDirection::Stacked,
                0.861893,
                area(3, ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes }),
                area(4, ScreenEditor::Timeline),
            ),
        ),
        true,
    );

    assert_eq!(
        reference_area_and_header_rects(&geometry_nodes),
        vec![
            (-4, [2107, 47, 449, 1089], [2107, 1084, 449, 52]),
            (-3, [2107, 1143, 449, 244], [2107, 1335, 449, 52]),
            (1, [4, 772, 869, 615], [4, 1335, 869, 52]),
            (2, [880, 772, 1220, 615], [880, 1335, 1220, 52]),
            (3, [4, 147, 2096, 618], [4, 713, 2096, 52]),
            (4, [4, 47, 2096, 93], [4, 88, 2096, 52]),
        ]
    );

    let scripting = screen_for(
        "scripting",
        split(
            7,
            SplitDirection::SideBySide,
            0.355682,
            split(
                6,
                SplitDirection::Stacked,
                0.383345,
                area(1, ScreenEditor::Viewport),
                split(
                    5,
                    SplitDirection::Stacked,
                    0.729911,
                    area(2, ScreenEditor::Console),
                    area(3, ScreenEditor::Info),
                ),
            ),
            area(4, ScreenEditor::Text),
        ),
        true,
    );

    assert_eq!(
        reference_area_and_header_rects(&scripting),
        vec![
            (-4, [2107, 47, 449, 1089], [2107, 1084, 449, 52]),
            (-3, [2107, 1143, 449, 244], [2107, 1335, 449, 52]),
            (1, [4, 878, 741, 509], [4, 1335, 741, 52]),
            (2, [4, 271, 741, 600], [4, 819, 741, 52]),
            (3, [4, 47, 741, 217], [0, 0, 0, 0]),
            (4, [752, 47, 1348, 1340], [752, 1335, 1348, 52]),
        ]
    );
}
