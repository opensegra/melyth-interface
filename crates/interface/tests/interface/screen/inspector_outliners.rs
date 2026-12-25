use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::screen::area_spacing::AREA_GAP_POINTS;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::screen::window_frames::{
    INSPECTOR_OUTLINER_AREA, INSPECTOR_PROPERTIES_AREA, INSPECTOR_SECOND_OUTLINER_AREA, WindowChrome, WindowFrames,
};

const WINDOW_WIDTH_POINTS: f32 = 1300.0;
const WINDOW_HEIGHT_POINTS: f32 = 760.0;

fn inspector_chrome(second: Option<&str>) -> WindowChrome {
    WindowChrome {
        shows_inspector: true,
        inspector_second_outliner_display: second.map(str::to_owned),
        ..WindowChrome::default()
    }
}

fn part(frames: &WindowFrames, id: i64) -> Option<(PointRect, ScreenEditor)> {
    frames.parts.iter().find(|part| part.id == id).map(|part| (part.rect, part.editor.clone()))
}

#[test]
fn a_second_outliner_stacks_under_the_view_layer_outliner_above_the_properties() -> Result<(), &'static str> {
    let frames = inspector_chrome(Some("blenderFile")).frames(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, true, 2.0);
    let (first, first_editor) = part(&frames, INSPECTOR_OUTLINER_AREA).ok_or("no first outliner")?;
    let (second, second_editor) = part(&frames, INSPECTOR_SECOND_OUTLINER_AREA).ok_or("no second outliner")?;
    let (properties, _) = part(&frames, INSPECTOR_PROPERTIES_AREA).ok_or("no properties")?;

    assert_eq!(first_editor, ScreenEditor::Outliner { display: "viewLayer".to_owned() });
    assert_eq!(second_editor, ScreenEditor::Outliner { display: "blenderFile".to_owned() });
    assert_eq!(first.max_y(), second.y);
    assert!(second.height > first.height, "{} is not taller than {}", second.height, first.height);
    assert_eq!(second.max_y(), properties.y);
    assert_eq!(properties.max_y(), WINDOW_HEIGHT_POINTS + AREA_GAP_POINTS / 2.0);

    Ok(())
}

#[test]
fn without_a_second_outliner_the_properties_follow_the_first() -> Result<(), &'static str> {
    let frames = inspector_chrome(None).frames(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, true, 2.0);
    let (first, _) = part(&frames, INSPECTOR_OUTLINER_AREA).ok_or("no first outliner")?;
    let (properties, _) = part(&frames, INSPECTOR_PROPERTIES_AREA).ok_or("no properties")?;

    assert!(part(&frames, INSPECTOR_SECOND_OUTLINER_AREA).is_none());
    assert_eq!(first.max_y(), properties.y);

    Ok(())
}

#[test]
fn an_inspector_part_shows_the_editor_chosen_from_its_editor_type_menu() -> Result<(), &'static str> {
    let chrome = WindowChrome {
        inspector_editors: vec![(INSPECTOR_PROPERTIES_AREA, ScreenEditor::Image { uv: false })],
        ..inspector_chrome(None)
    };
    let frames = chrome.frames(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, true, 2.0);
    let (_, properties_part) = part(&frames, INSPECTOR_PROPERTIES_AREA).ok_or("no properties part")?;
    let (_, outliner_part) = part(&frames, INSPECTOR_OUTLINER_AREA).ok_or("no outliner part")?;

    assert_eq!(properties_part, ScreenEditor::Image { uv: false });
    assert_eq!(outliner_part, ScreenEditor::Outliner { display: "viewLayer".to_owned() });

    Ok(())
}
