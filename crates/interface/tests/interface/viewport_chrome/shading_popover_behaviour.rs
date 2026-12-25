use melyth_interface_draw::draw_list::{DrawItem, RoundedCorners};
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::header_table_layouts::insert_header_table_layouts;
use melyth_interface::viewport_chrome::setting_path::SettingChange;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_interface::viewport_chrome::viewport_shading::ViewportShading;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const STUDIO_LIGHT_PATH: &str = "view.shading.studio_light";
const COLOUR_TYPE_PATH: &str = "view.shading.color_type";
const LIGHT_NAMES: [&str; 6] = ["Default", "basic.sl", "outdoor.sl", "paint.sl", "rim.sl", "studio.sl"];

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn option_of(name: &str) -> ChoiceOption {
    ChoiceOption { identifier: name.to_owned(), label: name.to_owned(), icon: None, tooltip: None, arrives: None }
}

fn shading_snapshot() -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.shading = ViewportShading::Solid;
    snapshot.panels.values.insert("view.shading.light".to_owned(), ShownValue::Choice("STUDIO".to_owned()));
    snapshot.panels.values.insert(STUDIO_LIGHT_PATH.to_owned(), ShownValue::Choice("outdoor.sl".to_owned()));
    snapshot.panels.values.insert(COLOUR_TYPE_PATH.to_owned(), ShownValue::Choice("MATERIAL".to_owned()));
    snapshot
        .panels
        .choices
        .insert(STUDIO_LIGHT_PATH.to_owned(), LIGHT_NAMES.iter().map(|name| option_of(name)).collect());
    snapshot
        .panels
        .option_pictures
        .insert(STUDIO_LIGHT_PATH.to_owned(), (0..LIGHT_NAMES.len() as u64).map(|index| 500 + index).collect());
    insert_header_table_layouts(&mut snapshot.panels, PropertiesContent::default(), ChromeMode::Object);

    snapshot
}

fn popover_of(snapshot: ViewportChromeSnapshot, atlas: &mut GlyphAtlas) -> (ViewportPopoverRegion, RegionView) {
    let mut region = ViewportPopoverRegion::new(ViewportPopup::Shading);

    region.adopt(snapshot);

    let (width_points, height_points) = region.preferred_size(atlas);
    let view = RegionView { width_points, height_points, scroll_y_points: 0.0 };

    region.laid_out(&view, atlas);

    (region, view)
}

fn texts_of(region: &mut ViewportPopoverRegion, view: &RegionView, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(view, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

fn targets_of(
    region: &mut ViewportPopoverRegion,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
    path: &str,
) -> Vec<PointRect> {
    region
        .laid_out(view, atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.control_id == path)
        .map(|target| target.rect)
        .collect()
}

#[test]
fn the_popover_opens_with_the_viewport_shading_title() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let texts = texts_of(&mut region, &view, &mut atlas);

    assert!(texts.iter().any(|text| text == "Viewport Shading"), "{texts:?}");

    Ok(())
}

#[test]
fn the_colour_section_labels_wireframe_object_and_background() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let texts = texts_of(&mut region, &view, &mut atlas);

    for label in ["Wireframe", "Object", "Background"] {
        assert!(texts.iter().any(|text| text == label), "{label} missing from {texts:?}");
    }

    for option in ["Material", "Random", "Attribute", "Texture", "Custom"] {
        assert!(texts.iter().any(|text| text == option), "{option} missing from {texts:?}");
    }

    assert!(!texts.iter().any(|text| text == "Wire Color"), "{texts:?}");

    Ok(())
}

#[test]
fn the_object_colour_row_is_six_buttons_across_two_rows() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let buttons = targets_of(&mut region, &view, &mut atlas, COLOUR_TYPE_PATH);

    assert_eq!(buttons.len(), 6, "{buttons:?}");

    let mut tops: Vec<f32> = buttons.iter().map(|rect| rect.y).collect();

    tops.dedup();
    assert_eq!(tops.len(), 2, "{buttons:?}");
    assert_eq!(buttons.iter().filter(|rect| rect.y == tops[0]).count(), 3);
    assert_eq!(buttons.iter().filter(|rect| rect.y == tops[1]).count(), 3);
    assert!(buttons[0].height < buttons[0].width, "{:?}", buttons[0]);

    Ok(())
}

#[test]
fn pressing_each_object_colour_button_sets_its_own_option() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let buttons = targets_of(&mut region, &view, &mut atlas, COLOUR_TYPE_PATH);
    let mut chosen = Vec::new();

    for button in buttons {
        let point = RegionPoint { x: button.x + 0.5 * button.width, y: button.y + 0.5 * button.height };
        let pressed = RegionEvent::PointerPressed {
            point,
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        };

        for command in region.respond(&pressed).commands {
            if let RegionCommand::RunOperator { operation } = command {
                chosen.push(operation.control_id());
            }
        }
    }

    assert_eq!(
        chosen,
        ["MATERIAL", "OBJECT", "RANDOM", "VERTEX", "TEXTURE", "SINGLE"]
            .map(|identifier| SettingChange {
                path: COLOUR_TYPE_PATH.to_owned(),
                value: ShownValue::Choice(identifier.to_owned()),
                gesture: None,
            }
            .operator_id())
            .to_vec()
    );

    Ok(())
}

fn icon_view_of_row(row: &PanelRow) -> Option<(usize, Vec<u64>)> {
    match row {
        PanelRow::Property { control: PropertyControl::IconView { options, pictures }, .. } => {
            Some((options.len(), pictures.clone()))
        }
        _ => row.child_rows().iter().find_map(icon_view_of_row),
    }
}

fn icon_view_of_panel(panel: &PanelLayout) -> Option<(usize, Vec<u64>)> {
    panel.body.iter().find_map(icon_view_of_row).or_else(|| panel.children.iter().find_map(icon_view_of_panel))
}

#[test]
fn the_studio_light_row_carries_a_picture_for_every_option() -> TestOutcome {
    let snapshot = shading_snapshot();
    let mut region = ViewportPopoverRegion::new(ViewportPopup::Shading);

    region.adopt(snapshot);

    let carried = region.layout().panels.iter().find_map(icon_view_of_panel).ok_or("no icon view row")?;

    assert_eq!(carried, (LIGHT_NAMES.len(), (500..506).collect::<Vec<u64>>()));

    Ok(())
}

#[test]
fn pressing_the_studio_light_row_asks_for_the_grid_of_previews() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let preview = targets_of(&mut region, &view, &mut atlas, STUDIO_LIGHT_PATH)
        .first()
        .copied()
        .ok_or("no studio light target")?;
    let point = RegionPoint { x: preview.x + 0.5 * preview.width, y: preview.y + 0.5 * preview.height };
    let pressed = RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    };
    let asked = region.respond(&pressed).commands;

    let Some(RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below }) = asked.first() else {
        return Err(format!("no grid asked for: {asked:?}").into());
    };

    assert_eq!(control_id, STUDIO_LIGHT_PATH);
    assert_eq!(options.iter().map(|option| option.identifier.as_str()).collect::<Vec<_>>(), LIGHT_NAMES);
    assert_eq!(*pictures, (500..506).collect::<Vec<u64>>());
    assert_eq!(chosen.as_deref(), Some("outdoor.sl"));
    assert_eq!(*below, preview);

    Ok(())
}

#[test]
fn the_studio_light_row_draws_the_chosen_light_preview() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let pictures: Vec<u64> = region
        .laid_out(&view, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.picture.0),
            _ => None,
        })
        .collect();

    assert_eq!(pictures, vec![502]);

    Ok(())
}

#[test]
fn a_light_with_no_preview_leaves_the_row_out() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = shading_snapshot();

    snapshot.panels.option_pictures.remove(STUDIO_LIGHT_PATH);

    let (mut region, view) = popover_of(snapshot, &mut atlas);

    assert!(targets_of(&mut region, &view, &mut atlas, STUDIO_LIGHT_PATH).is_empty());

    Ok(())
}

#[test]
fn the_press_on_a_preview_never_opens_a_name_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let preview = targets_of(&mut region, &view, &mut atlas, STUDIO_LIGHT_PATH)
        .first()
        .copied()
        .ok_or("no studio light target")?;
    let point = RegionPoint { x: preview.x + 0.5 * preview.width, y: preview.y + 0.5 * preview.height };
    let pressed = RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    };

    assert!(!region.respond(&pressed).commands.iter().any(|command| matches!(command, RegionCommand::OpenMenu { .. })));

    Ok(())
}

#[test]
fn a_light_chosen_in_the_grid_sets_the_shading_light() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);

    region.laid_out(&view, &mut atlas);

    let chosen = RegionEvent::MenuChosen {
        control_id: STUDIO_LIGHT_PATH.to_owned(),
        choice: MenuChoice::Value("studio.sl".to_owned()),
    };
    let asked: Vec<RegionCommand> = region.respond(&chosen).commands;

    assert_eq!(
        asked,
        vec![RegionCommand::RunOperator {
            operation: SettingChange {
                path: STUDIO_LIGHT_PATH.to_owned(),
                value: ShownValue::Choice("studio.sl".to_owned()),
                gesture: None,
            }
            .into()
        }]
    );

    Ok(())
}

#[test]
fn the_preview_row_is_a_property_the_grid_can_set() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let sets_property = region
        .laid_out(&view, &mut atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.control_id == STUDIO_LIGHT_PATH)
        .all(
            |target| matches!(&target.action, HitAction::SetProperty { field: path, .. } if path == STUDIO_LIGHT_PATH),
        );

    assert!(sets_property);

    Ok(())
}

#[test]
fn the_popover_block_sits_a_half_unit_inside_a_backdrop_rounded_on_every_corner() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_of(shading_snapshot(), &mut atlas);
    let block_width = region.width_points();
    let backdrop = match region.laid_out(&view, &mut atlas).draw.items.first() {
        Some(DrawItem::RoundBox(round_box)) => Some((round_box.rect.width, round_box.radius_points, round_box.corners)),
        _ => None,
    };
    let leftmost =
        region.laid_out(&view, &mut atlas).hits.targets.iter().map(|target| target.rect.x).fold(f32::MAX, f32::min);

    assert_eq!(view.width_points, block_width + 20.0);
    assert_eq!(
        backdrop,
        Some((block_width + 20.0, 4.0, RoundedCorners::ALL)),
        "a popover's backdrop is rounded on every corner (interface_widgets.cc:5993)"
    );
    assert!(leftmost >= 10.0, "the block starts a half widget unit inside the popover, not at its edge");

    Ok(())
}
