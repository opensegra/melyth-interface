use std::collections::BTreeSet;

use melyth_foundation::file_browser_view::file_browser_settings::FileBrowserSettings;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::data_browsers::file_browser_commands::ASSET_DETAILS_TOGGLE;
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::melyth_file_browser_snapshot::file_browser_snapshot;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};
use melyth_interface::view_state::file_browser_view_state::FileBrowserViewState;
use melyth_interface::view_state::file_select_operation::{FileSelectFlag, FileSelectOperation, FileSelectRequest};

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const AREA: PointRect = PointRect { x: 40.0, y: 80.0, width: 1_000.0, height: 600.0 };
const MODIFIERS: KeyModifiers =
    KeyModifiers { shift: false, control: false, option: false, command: false, numeric_pad: false };

type TestOutcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn browser_area(assets: bool) -> ScreenArea {
    let placed =
        ScreenAreaFrame { id: 1, editor: ScreenEditor::FileBrowser { assets }, rect: AREA, meets_window_top: false };

    ScreenArea::new(&placed, 2.0, "shading")
}

fn options_rect(area: &ScreenArea) -> Option<PointRect> {
    area.placed_regions().iter().find(|frame| frame.region == RegionType::ToolProps).and_then(|frame| frame.rect)
}

fn control_rect(area: &mut ScreenArea, atlas: &mut GlyphAtlas, id: &str) -> Option<PointRect> {
    let content = area.content;
    let view = RegionView { width_points: content.width, height_points: content.height, scroll_y_points: 0.0 };

    area.region_mut()
        .append_translated_items(&mut Vec::new(), &view, content, atlas)
        .into_iter()
        .find(|target| target.control_id == id)
        .map(|target| target.rect)
}

fn press(area: &mut ScreenArea, point: RegionPoint) {
    area.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: MODIFIERS,
        clicks: 1,
    });
}

fn release(area: &mut ScreenArea, point: RegionPoint) {
    area.respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: MODIFIERS });
}

fn toggle_options(area: &mut ScreenArea, atlas: &mut GlyphAtlas) -> TestOutcome {
    let toggle = control_rect(area, atlas, ASSET_DETAILS_TOGGLE).ok_or("options toggle missing")?;
    let point = RegionPoint { x: toggle.x + toggle.width / 2.0, y: toggle.y + toggle.height / 2.0 };

    press(area, point);
    release(area, point);

    Ok(())
}

#[test]
fn options_toggles_and_resizes_the_asset_and_operator_frames() -> TestOutcome {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;

    for assets in [false, true] {
        let mut area = browser_area(assets);

        assert!(options_rect(&area).is_none());

        if !assets {
            assert!(control_rect(&mut area, &mut atlas, ASSET_DETAILS_TOGGLE).is_none());

            let mut state = FileBrowserViewState::new("/work", BTreeSet::new(), FileBrowserSettings::default());
            let region = area.typed_region_mut::<FileBrowserRegion>().ok_or("file browser part missing")?;

            state.begin_file_select(FileSelectRequest::of_operation(FileSelectOperation::Link));
            region.adopt(file_browser_snapshot(&mut state));
            assert!(area.show_region(RegionType::Execute, true));
        }

        toggle_options(&mut area, &mut atlas)?;

        let original = options_rect(&area).ok_or("options frame did not open")?;
        let left_edge = RegionPoint { x: original.x, y: original.y + original.height / 2.0 };
        let dragged = RegionPoint { x: left_edge.x - 60.0, y: left_edge.y };

        press(&mut area, left_edge);
        area.respond(&RegionEvent::PointerMoved { point: dragged, modifiers: MODIFIERS });
        release(&mut area, dragged);

        let resized = options_rect(&area).ok_or("options frame collapsed while widening")?;

        assert!(resized.width > original.width);

        if !assets {
            let flag = FileSelectFlag::RelativePath.path();
            let rect = control_rect(&mut area, &mut atlas, &flag).ok_or("operator option missing after resize")?;

            assert!(resized.contains(RegionPoint { x: rect.x, y: rect.y }));
            assert!(rect.x < original.x);
        }

        let edge = RegionPoint { x: resized.x, y: resized.y + resized.height / 2.0 };
        let collapsed = RegionPoint { x: resized.max_x() - 1.0, y: edge.y };

        press(&mut area, edge);
        area.respond(&RegionEvent::PointerMoved { point: collapsed, modifiers: MODIFIERS });
        release(&mut area, collapsed);

        assert!(options_rect(&area).is_none());
        toggle_options(&mut area, &mut atlas)?;
        assert!(options_rect(&area).is_some());
        toggle_options(&mut area, &mut atlas)?;
        assert!(options_rect(&area).is_none());

        if !assets {
            assert!(control_rect(&mut area, &mut atlas, &FileSelectFlag::RelativePath.path()).is_none());
        }
    }

    Ok(())
}
