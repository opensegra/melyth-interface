use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::suggested_steps::{SuggestedForm, SuggestedStep, SuggestedSteps};
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 800.0, scroll_y_points: 0.0 };
const FIRST_STEP: &str = "held_action:0";
const SECOND_STEP: &str = "held_action:1";
const SCRIPT_CONTROL_ID: &str = FIRST_STEP;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn step(label: &str, held: usize) -> SuggestedStep {
    SuggestedStep { label: label.to_owned(), why: format!("{label} is what the project asks for next"), held }
}

fn suggested_snapshot(form: SuggestedForm) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.next_steps = SuggestedSteps {
        form,
        steps: vec![step("New Material", 0), step("Add Armature", 1)],
        script: Some(SuggestedStep {
            label: "Run 2 Steps".to_owned(),
            why: "New Material, then Add Armature, as one undo step".to_owned(),
            held: 0,
        }),
    };

    snapshot
}

fn shown_region(
    snapshot: ViewportChromeSnapshot,
    atlas: &mut GlyphAtlas,
) -> Result<ViewportChromeRegion, Box<dyn std::error::Error>> {
    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    Ok(region)
}

fn rect_of(region: &ViewportChromeRegion, control_id: &str) -> Option<PointRect> {
    region.targets().iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn tooltip_of(region: &ViewportChromeRegion, control_id: &str) -> Option<String> {
    region.targets().iter().find(|target| target.control_id == control_id)?.tooltip.clone()
}

fn centre_of(region: &ViewportChromeRegion, control_id: &str) -> Result<RegionPoint, String> {
    let rect = rect_of(region, control_id).ok_or_else(|| format!("no target {control_id}"))?;

    Ok(RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height })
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

fn operator_ids(commands: &[RegionCommand]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_viewport_offers_its_next_steps_as_a_strip_in_the_scene() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let region = shown_region(suggested_snapshot(SuggestedForm::Steps), &mut atlas)?;
    let first = rect_of(&region, FIRST_STEP).ok_or("no first step")?;
    let second = rect_of(&region, SECOND_STEP).ok_or("no second step")?;

    assert!(second.x > first.x, "the steps keep the order the engine ranked them in");
    assert!(first.y > VIEW.height_points * 0.5, "the strip sits low in the view, clear of the header");
    assert!(first.max_y() < VIEW.height_points, "the strip stays inside the view");
    assert_eq!(tooltip_of(&region, FIRST_STEP), Some("New Material is what the project asks for next".to_owned()));
    assert!(region.owns_point(RegionPoint { x: first.x - 2.0, y: first.y + 2.0 }), "the band belongs to the strip");

    Ok(())
}

#[test]
fn a_click_on_a_step_applies_that_step_and_a_press_alone_applies_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = shown_region(suggested_snapshot(SuggestedForm::Steps), &mut atlas)?;
    let point = centre_of(&region, FIRST_STEP)?;
    let pressed = region.respond(&press(point));

    region.laid_out(&VIEW, &mut atlas);

    assert!(operator_ids(&pressed.commands).is_empty(), "a press alone applies nothing");

    let released = region.respond(&release(point));

    assert_eq!(operator_ids(&released.commands), [ChromeCommand::ApplyHeldAction { index: 0 }.operator_id()]);

    Ok(())
}

#[test]
fn a_click_on_the_script_asks_for_the_plan_the_engine_wrote() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = shown_region(suggested_snapshot(SuggestedForm::Script), &mut atlas)?;
    let point = centre_of(&region, SCRIPT_CONTROL_ID)?;

    assert_eq!(
        region.targets().iter().filter(|target| target.control_id.starts_with("held_action:")).count(),
        1,
        "the script form offers one plan, not the steps as well"
    );
    assert_eq!(
        tooltip_of(&region, SCRIPT_CONTROL_ID),
        Some("New Material, then Add Armature, as one undo step".to_owned())
    );

    region.respond(&press(point));
    region.laid_out(&VIEW, &mut atlas);

    let applied = operator_ids(&region.respond(&release(point)).commands);

    assert_eq!(
        applied,
        [ChromeCommand::ApplyHeldAction { index: 0 }.operator_id()],
        "the plan button names the held action the chrome kept for it"
    );

    Ok(())
}

#[test]
fn escape_dismisses_the_strip_until_the_project_asks_for_something_else() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = suggested_snapshot(SuggestedForm::Steps);
    let mut region = shown_region(snapshot.clone(), &mut atlas)?;
    let dismissal =
        region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

    region.laid_out(&VIEW, &mut atlas);

    assert!(dismissal.redraw, "the dismissal redraws the view without the strip");
    assert_eq!(rect_of(&region, FIRST_STEP), None);

    region.respond(&RegionEvent::KeyPressed { key: "tab".to_owned(), modifiers: KeyModifiers::default() });

    assert!(region.passes_through(), "every other key still reaches the viewport's keymap");

    let mut moved_on = snapshot;

    moved_on.next_steps.steps = vec![step("Shade Smooth", 0)];
    region.adopt(moved_on);
    region.laid_out(&VIEW, &mut atlas);

    assert!(rect_of(&region, FIRST_STEP).is_some(), "new suggestions are offered again");

    Ok(())
}

#[test]
fn nothing_offered_draws_no_strip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let region = shown_region(ViewportChromeSnapshot::of_mode(ChromeMode::Object, None), &mut atlas)?;

    assert_eq!(rect_of(&region, FIRST_STEP), None);
    assert_eq!(rect_of(&region, SCRIPT_CONTROL_ID), None);

    Ok(())
}
