use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::{ChoiceOption, LabelAlignment, LabelTone, PropertyControl, SoftRange};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_nodes::{form, headless_panel};
use melyth_interface::app_windows::form_table::{heading, label_with_tooltip, property};
use melyth_interface::app_windows::form_region::FormRegion;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::{PanelRow, RegionLayout};

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

const SEED_PATH: &str = "seed";
const MODE_PATH: &str = "mode";

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read("/System/Library/Fonts/SFNS.ttf")?, 2.0)?)
}

fn option(identifier: &str, arrives: Option<&str>) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: identifier.to_uppercase(),
        icon: None,
        tooltip: Some(format!("Use {identifier}")),
        arrives: arrives.map(str::to_owned),
    }
}

fn sample_layout(_snapshot: &AppWindowSnapshot) -> RegionLayout {
    let seed = PropertyControl::Number {
        minimum: 0.0,
        maximum: 1000.0,
        step: 1.0,
        precision: 0,
        unit: None,
        soft_range: Some(SoftRange { minimum: 0.0, maximum: 10.0 }),
    };
    let modes =
        PropertyControl::Choice { options: vec![option("ratio", None), option("mask", Some("#1211"))], expanded: true };

    form(vec![headless_panel(
        "sample",
        vec![
            label_with_tooltip("Pointer bindings", "These cannot be changed yet"),
            heading("Include"),
            PanelRow::StyledLabel {
                text: "Saved".to_owned(),
                icon: None,
                alignment: LabelAlignment::Left,
                tone: LabelTone::Error,
            },
            property(SEED_PATH, "Seed", seed),
            property(MODE_PATH, "Mode", modes),
        ],
    )])
}

fn view() -> RegionView {
    RegionView { width_points: 400.0, height_points: 400.0, scroll_y_points: 0.0 }
}

fn region() -> FormRegion {
    let mut shown = FormRegion::new(sample_layout);

    shown.adopt(
        AppWindowSnapshot::default()
            .with_value(SEED_PATH, ShownValue::Whole(5))
            .with_value(MODE_PATH, ShownValue::Choice("ratio".to_owned())),
    );

    shown
}

fn targets(shown: &mut FormRegion, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    shown.laid_out(&view(), atlas).hits.targets.clone().into_vec()
}

fn centre(target: &HitTarget) -> RegionPoint {
    RegionPoint { x: target.rect.x + target.rect.width * 0.5, y: target.rect.y + target.rect.height * 0.5 }
}

#[test]
fn tooltip_wrapped_label_makes_a_hover_only_target() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut shown = region();
    let label = targets(&mut shown, &mut atlas)
        .into_iter()
        .find(|target| target.control_id == "label.Pointer bindings")
        .ok_or("no label target")?;

    assert_eq!(label.action, HitAction::ShowTooltip);
    assert_eq!(label.tooltip.as_deref(), Some("These cannot be changed yet"));

    let point = centre(&label);
    let moved = shown.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

    assert_eq!(moved.tooltip.as_deref(), Some("These cannot be changed yet"));

    let pressed = shown.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert!(pressed.commands.is_empty());

    Ok(())
}

#[test]
fn heading_is_right_aligned_and_error_label_sits_on_the_report_colour() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut shown = region();
    let laid = shown.laid_out(&view(), &mut atlas);
    let text_x = |wanted: &str| {
        laid.draw.items.iter().find_map(|draw_item| match draw_item {
            DrawItem::Text(run) if run.text == wanted => Some(run.baseline_origin.x),
            _ => None,
        })
    };
    let heading_x = text_x("Include").ok_or("no heading")?;
    let saved_x = text_x("Saved").ok_or("no report label")?;

    assert!(heading_x > 300.0, "heading starts at {heading_x}");
    assert!(saved_x < 100.0);

    let report_red = laid.draw.items.iter().any(|draw_item| {
        matches!(draw_item, DrawItem::RoundBox(shape) if (shape.fill_top.red - 0.6).abs() < 0.01 && shape.fill_top.green < 0.1)
    });

    assert!(report_red);

    Ok(())
}

#[test]
fn arriving_option_is_disabled_with_its_arrival_in_the_tooltip() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut shown = region();
    let options: Vec<HitTarget> =
        targets(&mut shown, &mut atlas).into_iter().filter(|target| target.control_id == MODE_PATH).collect();
    let mask = options.iter().find(|target| target.action == HitAction::ShowTooltip).ok_or("no arriving option")?;
    let ratio = options.iter().find(|target| target.action != HitAction::ShowTooltip).ok_or("no usable option")?;

    assert_eq!(mask.tooltip.as_deref(), Some("Use mask\nArrives in #1211"));
    assert_eq!(ratio.tooltip.as_deref(), Some("Use ratio"));

    let point = centre(mask);
    let modifiers = KeyModifiers::default();
    let mut commands = shown
        .respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 })
        .commands;

    commands.extend(
        shown
            .respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers })
            .commands,
    );
    assert!(commands.is_empty());

    let chosen = shown.respond(&RegionEvent::MenuChosen {
        control_id: MODE_PATH.to_owned(),
        choice: MenuChoice::Value("mask".to_owned()),
    });

    assert!(chosen.commands.is_empty());

    Ok(())
}

#[test]
fn dragging_stays_in_the_soft_range_and_typing_reaches_the_hard_range() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut shown = region();
    let seed =
        targets(&mut shown, &mut atlas).into_iter().find(|target| target.control_id == SEED_PATH).ok_or("no seed")?;
    let start = centre(&seed);
    let modifiers = KeyModifiers::default();

    shown.respond(&RegionEvent::PointerPressed {
        point: start,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });

    let nudged = RegionPoint { x: start.x + 5.0, y: start.y };

    shown.respond(&RegionEvent::PointerMoved { point: nudged, modifiers });

    let far = RegionPoint { x: start.x + 2000.0, y: start.y };
    let dragged = shown.respond(&RegionEvent::PointerMoved { point: far, modifiers });
    let dragged_to = dragged.commands.iter().rev().find_map(|command| match command {
        RegionCommand::SetProperty { value: ShownValue::Whole(number), .. } => Some(*number),
        _ => None,
    });

    assert_eq!(dragged_to, Some(10));
    shown.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers });
    shown.respond(&RegionEvent::PointerReleased { point: far, button: LogicalPointerButton::Primary, modifiers });

    shown.laid_out(&view(), &mut atlas);
    shown.respond(&RegionEvent::PointerPressed {
        point: start,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    shown.respond(&RegionEvent::PointerReleased { point: start, button: LogicalPointerButton::Primary, modifiers });
    shown.laid_out(&view(), &mut atlas);
    shown.respond(&RegionEvent::KeyPressed {
        key: "a".to_owned(),
        modifiers: KeyModifiers { command: true, ..modifiers },
    });
    for _ in 0..4 {
        shown.respond(&RegionEvent::KeyPressed { key: "delete".to_owned(), modifiers });
    }

    shown.respond(&RegionEvent::TextTyped { text: "500".to_owned() });

    let typed = shown.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers });

    assert!(typed.commands.contains(&RegionCommand::SetProperty {
        field: SEED_PATH.to_owned().into(),
        value: ShownValue::Whole(500),
        gesture: None
    }));

    Ok(())
}
