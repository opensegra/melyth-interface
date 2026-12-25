use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::dialog_windows::about_window::{
    COPIED_PATH, COPY_VERSION_OPERATOR, VERSION_LINE_TEXT,
};
use melyth_interface::app_windows::dialog_windows::person_question_window::{
    ALLOW_OPERATOR, DENY_OPERATOR, QUESTION_TEXT,
};
use melyth_interface::app_windows::dialog_windows::report_banner_window::{
    BANNER_KIND_TEXT, BANNER_PICTURE_PATH, BANNER_TEXT, BANNER_TOOLTIP, OPEN_INFO_LOG_OPERATOR,
};
use melyth_interface::app_windows::dialog_windows::welcome_window::{
    CAN_RECOVER_PATH, NEW_GENERAL_OPERATOR, OPEN_OPERATOR, RECENT_LIST, RECOVER_OPERATOR, TEMPLATES_LIST,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

fn app_press(id: &str) -> PressedOperation {
    PressedOperation::parsed(id).unwrap_or_else(|| panic!("{id} names no operation"))
}

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read("/System/Library/Fonts/SFNS.ttf")?, 2.0)?)
}

fn shown_view() -> RegionView {
    RegionView { width_points: 520.0, height_points: 400.0, scroll_y_points: 0.0 }
}

fn targets(window: &mut AppWindow, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    window.laid_out(&shown_view(), atlas).hits.targets.clone().into_vec()
}

fn texts(window: &mut AppWindow, atlas: &mut GlyphAtlas) -> Vec<String> {
    window
        .laid_out(&shown_view(), atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

fn click_control(
    window: &mut AppWindow,
    control_id: &str,
    atlas: &mut GlyphAtlas,
) -> Result<Vec<RegionCommand>, String> {
    let target = targets(window, atlas)
        .into_iter()
        .find(|target| target.control_id == control_id)
        .ok_or_else(|| format!("no control {control_id}"))?;
    let point = RegionPoint { x: target.rect.x + target.rect.width * 0.5, y: target.rect.y + target.rect.height * 0.5 };
    let modifiers = KeyModifiers::default();
    let mut commands = window
        .respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 })
        .commands;

    commands.extend(
        window
            .respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers })
            .commands,
    );

    Ok(commands)
}

fn ran(id: &str) -> Vec<RegionCommand> {
    vec![RegionCommand::RunOperator { operation: app_press(id) }]
}

fn entry(id: &str, label: &str, detail: &str, enabled: bool) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), detail: detail.to_owned(), enabled, picture: 0 }
}

#[test]
fn welcome_lists_templates_recent_files_and_recover_state() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("welcome")?;

    window.adopt(
        AppWindowSnapshot::default()
            .with_list(
                TEMPLATES_LIST,
                vec![entry("0", "2D Animation", "", true), entry("1", "Sculpting", "#900", false)],
            )
            .with_list(RECENT_LIST, vec![entry("0", "robot", "/tmp/robot.melyth", true)]),
    );

    let found = targets(&mut window, &mut atlas);
    let recover = found.iter().find(|target| target.control_id == RECOVER_OPERATOR).ok_or("no recover")?;

    assert!(!recover.enabled);
    assert!(found.iter().any(|target| target.control_id == "welcome.new.0" && target.enabled));
    assert!(found.iter().any(|target| target.control_id.starts_with("arriving.#900") && !target.enabled));
    assert_eq!(click_control(&mut window, "welcome.recent.0", &mut atlas)?, ran("welcome.recent.0"));
    assert_eq!(click_control(&mut window, NEW_GENERAL_OPERATOR, &mut atlas)?, ran(NEW_GENERAL_OPERATOR));
    assert_eq!(click_control(&mut window, OPEN_OPERATOR, &mut atlas)?, ran(OPEN_OPERATOR));

    window.adopt(AppWindowSnapshot::default().with_value(CAN_RECOVER_PATH, ShownValue::Flag(true)));
    assert_eq!(click_control(&mut window, RECOVER_OPERATOR, &mut atlas)?, ran(RECOVER_OPERATOR));

    Ok(())
}

#[test]
fn about_shows_the_version_and_follows_the_copied_state() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("about")?;

    window.adopt(AppWindowSnapshot::default().with_text(VERSION_LINE_TEXT, "Version 0.0.1 (abc1234)"));

    assert!(texts(&mut window, &mut atlas).iter().any(|text| text == "Version 0.0.1 (abc1234)"));
    assert_eq!(click_control(&mut window, COPY_VERSION_OPERATOR, &mut atlas)?, ran(COPY_VERSION_OPERATOR));
    window.adopt(AppWindowSnapshot::default().with_value(COPIED_PATH, ShownValue::Flag(true)));
    assert!(texts(&mut window, &mut atlas).iter().any(|text| text == "Copied"));

    Ok(())
}

#[test]
fn report_banner_is_empty_without_a_report_and_opens_the_log() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("report_banner")?;

    window.adopt(AppWindowSnapshot::default());
    assert!(targets(&mut window, &mut atlas).is_empty());

    window.adopt(
        AppWindowSnapshot::default()
            .with_text(BANNER_TEXT, "Saved robot.melyth")
            .with_text(BANNER_KIND_TEXT, "error")
            .with_value(BANNER_PICTURE_PATH, ShownValue::Whole(3)),
    );

    let laid = window.laid_out(&shown_view(), &mut atlas);

    assert!(laid.draw.items.iter().any(|item| matches!(item, DrawItem::Picture(mark) if mark.picture.0 == 3)));
    assert!(laid.draw.items.iter().any(|item| matches!(item, DrawItem::RoundBox(_))));

    let banner = targets(&mut window, &mut atlas)
        .into_iter()
        .find(|target| target.control_id == "label.Saved robot.melyth")
        .ok_or("no banner label")?;

    assert_eq!(banner.tooltip.as_deref(), Some(BANNER_TOOLTIP));

    let point = RegionPoint { x: banner.rect.x + banner.rect.width * 0.5, y: banner.rect.y + banner.rect.height * 0.5 };
    let pressed = window.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert_eq!(pressed.commands, ran(OPEN_INFO_LOG_OPERATOR));

    Ok(())
}

#[test]
fn person_question_answers_allow_or_deny() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("person_question")?;

    window.adopt(AppWindowSnapshot::default().with_text(QUESTION_TEXT, "Delete every object?"));

    assert!(texts(&mut window, &mut atlas).iter().any(|text| text.contains("Delete every object?")));
    assert_eq!(click_control(&mut window, ALLOW_OPERATOR, &mut atlas)?, ran(ALLOW_OPERATOR));
    assert_eq!(click_control(&mut window, DENY_OPERATOR, &mut atlas)?, ran(DENY_OPERATOR));

    Ok(())
}
