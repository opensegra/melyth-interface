use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::animation_player_region::{
    FRACTION_PATH, MISSING_TEXT, PICTURE_HEIGHT_PATH, PICTURE_PATH, PICTURE_WIDTH_PATH, SCRUB_PATH,
    SHOWS_INDICATOR_PATH,
};
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::dialog_windows::about_window::APP_ICON_PICTURE;
use melyth_interface::app_windows::dialog_windows::check_views_window::{
    LINES_LIST_PREFIX, PICTURE_HEIGHT_PREFIX, PICTURE_WIDTH_PREFIX, RUNNING_PATH, VIEWS_LIST,
};
use melyth_interface::app_windows::dialog_windows::proposal_window::{ADD_OPERATOR, PARTS_LIST};
use melyth_interface::app_windows::dialog_windows::quadriflow_window::{
    CONFIRM_OPERATOR, MODE_PATH, TARGET_EDGE_LENGTH_PATH, TARGET_FACES_PATH,
};
use melyth_interface::app_windows::dialog_windows::studio_light_windows::{
    CHOSEN_PATH, LIGHTS_LIST, OPEN_CHOOSER_OPERATOR,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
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
    RegionView { width_points: 760.0, height_points: 600.0, scroll_y_points: 0.0 }
}

fn pictures(window: &mut AppWindow, atlas: &mut GlyphAtlas) -> Vec<PictureId> {
    window
        .laid_out(&shown_view(), atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.picture),
            _ => None,
        })
        .collect()
}

fn target(window: &mut AppWindow, control_id: &str, atlas: &mut GlyphAtlas) -> Option<HitTarget> {
    window.laid_out(&shown_view(), atlas).hits.targets.iter().find(|found| found.control_id == control_id).cloned()
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn entry(id: &str, label: &str, picture: u64) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), detail: String::new(), enabled: true, picture }
}

fn ran(id: &str) -> Vec<RegionCommand> {
    vec![RegionCommand::RunOperator { operation: app_press(id) }]
}

#[test]
fn about_draws_the_app_icon() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("about")?;

    window.adopt(AppWindowSnapshot::default());

    assert_eq!(pictures(&mut window, &mut atlas), vec![PictureId(APP_ICON_PICTURE)]);

    Ok(())
}

#[test]
fn studio_light_button_shows_the_chosen_preview_and_the_chooser_lists_every_light() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let lights = vec![entry("studio.sl", "Studio", 11), entry("rim.sl", "Rim", 12), entry("paint.sl", "Paint", 13)];
    let snapshot = AppWindowSnapshot::default()
        .with_list(LIGHTS_LIST, lights)
        .with_value(CHOSEN_PATH, ShownValue::Text("rim.sl".to_owned()));
    let mut button = AppWindow::open("studio_light_button")?;

    button.adopt(snapshot.clone());

    assert_eq!(pictures(&mut button, &mut atlas), vec![PictureId(12)]);
    assert!(target(&mut button, OPEN_CHOOSER_OPERATOR, &mut atlas).is_some());

    let mut chooser = AppWindow::open("studio_light_chooser")?;

    chooser.adopt(snapshot);
    assert_eq!(pictures(&mut chooser, &mut atlas), vec![PictureId(11), PictureId(12), PictureId(13)]);
    assert!(target(&mut chooser, "studio_light.choose.paint.sl", &mut atlas).is_some());

    Ok(())
}

#[test]
fn quadriflow_shows_the_target_of_its_mode_and_confirms_on_return() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("quadriflow_remesh")?;

    window.adopt(AppWindowSnapshot::default().with_value(MODE_PATH, ShownValue::Text("FACES".to_owned())));
    assert!(target(&mut window, TARGET_FACES_PATH, &mut atlas).is_some());

    window.adopt(AppWindowSnapshot::default().with_value(MODE_PATH, ShownValue::Text("EDGE".to_owned())));
    assert!(target(&mut window, TARGET_FACES_PATH, &mut atlas).is_none());
    assert!(target(&mut window, TARGET_EDGE_LENGTH_PATH, &mut atlas).is_some());
    assert_eq!(window.respond(&key("return")).commands, ran(CONFIRM_OPERATOR));

    window.adopt(AppWindowSnapshot::default());

    let faces = target(&mut window, TARGET_FACES_PATH, &mut atlas).ok_or("no faces")?;
    let faces_range = match &faces.action {
        HitAction::SetProperty { control: PropertyControl::Number { soft_range, maximum, .. }, current, .. } => {
            Some((*soft_range, *maximum, current.clone()))
        }
        _ => None,
    };
    let (soft, hard_maximum, shown) = faces_range.ok_or("faces is not a number")?;

    assert_eq!(soft.map(|range| (range.minimum, range.maximum)), Some((1.0, 100_000.0)));
    assert_eq!(hard_maximum, f64::from(i32::MAX));
    assert_eq!(shown, ShownValue::Whole(4000));

    Ok(())
}

#[test]
fn proposal_counts_chosen_parts_and_disables_add_when_none() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let parts = vec![entry("0", "Head", 2), entry("1", "Arm", 3)];
    let mut window = AppWindow::open("proposal")?;

    window.adopt(AppWindowSnapshot::default().with_list(PARTS_LIST, parts.clone()));

    let add = target(&mut window, ADD_OPERATOR, &mut atlas).ok_or("no add")?;

    assert!(!add.enabled);
    window.adopt(
        AppWindowSnapshot::default().with_list(PARTS_LIST, parts).with_value("proposal.part.1", ShownValue::Flag(true)),
    );
    assert_eq!(
        target(&mut window, ADD_OPERATOR, &mut atlas).and_then(|found| found.tooltip).as_deref(),
        Some("Add 1 Part")
    );
    assert!(pictures(&mut window, &mut atlas).contains(&PictureId(3)));

    Ok(())
}

#[test]
fn check_views_cards_show_their_picture_and_line_tooltips() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("check_views")?;
    let snapshot = AppWindowSnapshot::default()
        .with_list(VIEWS_LIST, vec![entry("front", "Body", 1000)])
        .with_value(&format!("{PICTURE_WIDTH_PREFIX}front"), ShownValue::Whole(440))
        .with_value(&format!("{PICTURE_HEIGHT_PREFIX}front"), ShownValue::Whole(880))
        .with_list(&format!("{LINES_LIST_PREFIX}front"), vec![entry("fit", "Outline fits photo: 80%", 2000)])
        .with_text("tooltip.picture.2000", "How much of the traced outline sits on edges")
        .with_value(RUNNING_PATH, ShownValue::Flag(false));

    window.adopt(snapshot);

    assert!(pictures(&mut window, &mut atlas).contains(&PictureId(1000)));

    let icon = target(&mut window, "picture.2000", &mut atlas).ok_or("no icon target")?;

    assert_eq!(icon.tooltip.as_deref(), Some("How much of the traced outline sits on edges"));

    Ok(())
}

#[test]
fn animation_player_fits_the_frame_scrubs_and_forwards_keys() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("animation_player")?;

    window.adopt(
        AppWindowSnapshot::default()
            .with_value(PICTURE_PATH, ShownValue::Whole(8))
            .with_value(PICTURE_WIDTH_PATH, ShownValue::Whole(1920))
            .with_value(PICTURE_HEIGHT_PATH, ShownValue::Whole(1080))
            .with_value(SHOWS_INDICATOR_PATH, ShownValue::Flag(true))
            .with_value(FRACTION_PATH, ShownValue::Real(0.5)),
    );

    let laid = window.laid_out(&shown_view(), &mut atlas);
    let frame = laid
        .draw
        .items
        .iter()
        .find_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.rect),
            _ => None,
        })
        .ok_or("no frame")?;

    assert!((frame.width - 760.0).abs() < 0.5 && (frame.height - 427.5).abs() < 0.5);

    let point = RegionPoint { x: 190.0, y: 300.0 };
    let modifiers = KeyModifiers::default();
    let scrub = window.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });

    assert_eq!(
        scrub.commands,
        vec![RegionCommand::SetProperty {
            field: SCRUB_PATH.to_owned().into(),
            value: ShownValue::Real(0.25),
            gesture: None
        }]
    );

    let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let stepped = window.respond(&RegionEvent::KeyPressed { key: "left".to_owned(), modifiers: shifted });

    assert_eq!(stepped.commands, ran("player.key.shift.left"));

    window.adopt(AppWindowSnapshot::default().with_text(MISSING_TEXT, "Missing frame 12"));

    let missing = window.laid_out(&shown_view(), &mut atlas);

    assert!(
        missing.draw.items.iter().any(|item| matches!(item, DrawItem::Text(run) if run.text == "Missing frame 12"))
    );

    Ok(())
}
