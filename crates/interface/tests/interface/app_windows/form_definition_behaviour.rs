use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_definition::FormDefinition;
use melyth_interface::app_windows::form_nodes::{form, panel};
use melyth_interface::app_windows::form_pictures::shown_pictures;
use melyth_interface::app_windows::form_region::FormRegion;
use melyth_interface::app_windows::form_table::{operator, pressable_picture, text_field, toggle};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::operations::row_operation::AppWindowOperationName;
use melyth_interface::panels::panel_row::{PanelRow, RegionLayout};
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::point_rect::RegionPoint;

fn app_press(id: &str) -> PressedOperation {
    PressedOperation::parsed(id).unwrap_or_else(|| panic!("{id} names no operation"))
}

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

const FILTER_PATH: &str = "filter";

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read("/System/Library/Fonts/SFNS.ttf")?, 2.0)?)
}

fn sample_layout(_snapshot: &AppWindowSnapshot) -> RegionLayout {
    let mut kept = panel("kept", "Kept", vec![toggle("kept.flag", "Flag")]);

    kept.closed = true;

    form(vec![
        panel(
            "main",
            "Main",
            vec![
                toggle("flag", "Flag"),
                text_field(FILTER_PATH, "Filter"),
                PressedOperation::parsed("extensions.repository_activate.3")
                    .map_or(PanelRow::Separator, |operation| operator(operation, "Row Three")),
                pressable_picture(PictureId(7), 64.0, 64.0, "studio_light.choose.7"),
            ],
        ),
        kept,
    ])
}

static TOOLTIPS: [(&str, &str); 1] = [("flag", "Flag: turns the sample on")];
static POPUPS: [(&str, &str); 1] = [("extensions.", "sample.row_menu")];
static DOUBLE_CLICKS: [(&str, AppWindowOperationName); 1] =
    [("extensions.repository_activate.", AppWindowOperationName::of("extensions.package_show"))];
static LIVE: [&str; 1] = [FILTER_PATH];

fn sample_region() -> FormRegion {
    FormRegion::from_definition(
        FormDefinition::plain(sample_layout)
            .with_tooltips(&TOOLTIPS)
            .with_context_popups(&POPUPS)
            .with_double_clicks(&DOUBLE_CLICKS)
            .with_live_text(&LIVE),
    )
}

fn view() -> RegionView {
    RegionView { width_points: 400.0, height_points: 600.0, scroll_y_points: 0.0 }
}

fn target(region: &mut FormRegion, control_id: &str, atlas: &mut GlyphAtlas) -> Result<HitTarget, String> {
    region
        .laid_out(&view(), atlas)
        .hits
        .targets
        .iter()
        .find(|found| found.control_id == control_id)
        .cloned()
        .ok_or_else(|| format!("no {control_id}"))
}

fn centre(target: &HitTarget) -> RegionPoint {
    RegionPoint { x: target.rect.x + target.rect.width * 0.5, y: target.rect.y + target.rect.height * 0.5 }
}

fn press(point: RegionPoint, button: LogicalPointerButton, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point, button, modifiers: KeyModifiers::default(), clicks }
}

fn release(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

#[test]
fn hovering_a_control_shows_its_table_tooltip() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default());

    let flag = target(&mut region, "flag", &mut atlas)?;

    let reply = region.respond(&RegionEvent::PointerMoved { point: centre(&flag), modifiers: KeyModifiers::default() });

    assert_eq!(reply.tooltip.as_deref(), Some("Flag: turns the sample on"));
    assert_eq!(region.hovered_tooltip().as_deref(), Some("Flag: turns the sample on"));

    Ok(())
}

#[test]
fn right_click_opens_the_row_popup_with_its_subject() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default());

    let row = target(&mut region, "extensions.repository_activate.3", &mut atlas)?;

    let reply = region.respond(&press(centre(&row), LogicalPointerButton::Secondary, 1));

    assert_eq!(
        reply.commands,
        vec![RegionCommand::OpenPopup {
            popup: PopupIdentity::FormContext {
                popup: "sample.row_menu",
                subject: "extensions.repository_activate.3".to_owned()
            },
            anchor: row.rect
        }]
    );

    Ok(())
}

#[test]
fn double_click_runs_the_open_operator() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default());

    let row = target(&mut region, "extensions.repository_activate.3", &mut atlas)?;

    region.respond(&press(centre(&row), LogicalPointerButton::Primary, 1));
    region.respond(&release(centre(&row)));

    let reply = region.respond(&press(centre(&row), LogicalPointerButton::Primary, 2));

    assert!(reply.commands.contains(&RegionCommand::RunOperator { operation: app_press("extensions.package_show.3") }));

    Ok(())
}

#[test]
fn live_text_is_sent_on_every_keystroke() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default().with_value(FILTER_PATH, ShownValue::Text(String::new())));

    let field = target(&mut region, FILTER_PATH, &mut atlas)?;

    region.respond(&press(centre(&field), LogicalPointerButton::Primary, 1));
    region.laid_out(&view(), &mut atlas);

    let typed = region.respond(&RegionEvent::TextTyped { text: "gr".to_owned() });

    assert!(typed.commands.contains(&RegionCommand::SetProperty {
        field: FILTER_PATH.to_owned().into(),
        value: ShownValue::Text("gr".to_owned()),
        gesture: None
    }));

    Ok(())
}

#[test]
fn host_kept_panel_state_is_read_and_written_back() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default().with_value("panel_open.kept", ShownValue::Flag(true)));

    let flag = target(&mut region, "kept.flag", &mut atlas)?;

    assert!(flag.enabled);

    let header = target(&mut region, "kept", &mut atlas)?;
    let reply = region.respond(&press(centre(&header), LogicalPointerButton::Primary, 1));

    assert!(reply.commands.contains(&RegionCommand::SetProperty {
        field: "panel_open.kept".into(),
        value: ShownValue::Flag(false),
        gesture: None
    }));

    Ok(())
}

#[test]
fn pressable_picture_draws_and_runs_its_operator() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut region = sample_region();

    region.adopt(AppWindowSnapshot::default());

    let laid = region.laid_out(&view(), &mut atlas);

    assert_eq!(shown_pictures(laid), vec![PictureId(7)]);

    let picture = laid
        .draw
        .items
        .iter()
        .find_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.rect),
            _ => None,
        })
        .ok_or("no picture")?;

    assert!((picture.width - 64.0).abs() < 0.5 && (picture.height - 64.0).abs() < 0.5);

    let hit = target(&mut region, "studio_light.choose.7", &mut atlas)?;

    region.respond(&press(centre(&hit), LogicalPointerButton::Primary, 1));

    let reply = region.respond(&release(centre(&hit)));

    assert_eq!(reply.commands, vec![RegionCommand::RunOperator { operation: app_press("studio_light.choose.7") }]);

    Ok(())
}
