use std::collections::HashMap;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::reference_themes::reference_theme;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitTarget, TextEditing, WidgetStates};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::laid_out_region::LaidOutRegion;
use melyth_interface::layout::panel_reordering::PanelReordering;
use melyth_interface::layout::region_layout::lay_out_region;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::layout::widget_identity::widget_id_of;
use melyth_interface::operations::row_operation::KeyframeEdit;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use melyth_interface_draw::draw_list::{DrawItem, RoundBox, RoundedCorners};
use melyth_interface_draw::layout_tree::{ChoiceOption, LabelAlignment, LabelTone, PropertyControl};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_WIDTH_POINTS: f32 = 300.0;
const UNIT_POINTS: f32 = 20.0;
const PIXEL_POINTS: f32 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn property(path: &str, label: &str, control: PropertyControl) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: label.to_owned(),
        control,
        icon: None,
        enabled: true,
    }
}

fn icon_property(path: &str, icon: &str, control: PropertyControl) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: String::new(),
        control,
        icon: Some(icon.to_owned()),
        enabled: true,
    }
}

fn disabled_property(path: &str, label: &str, control: PropertyControl) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: label.to_owned(),
        control,
        icon: None,
        enabled: false,
    }
}

fn option_with_icon(identifier: &str, label: &str, icon: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: Some(icon.to_owned()),
        tooltip: None,
        arrives: None,
    }
}

fn number_control() -> PropertyControl {
    PropertyControl::Number { minimum: 0.0, maximum: 10.0, step: 0.1, precision: 3, unit: None, soft_range: None }
}

fn slider_control() -> PropertyControl {
    PropertyControl::Slider { minimum: 0.0, maximum: 10.0, precision: 3, unit: None }
}

fn region_of(body: Vec<PanelRow>) -> RegionLayout {
    let panel = PanelLayout {
        id: "panel".to_owned(),
        title: "Panel".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body,
        children: Vec::new(),
    };

    RegionLayout { panels: vec![panel].into(), property_split: true }
}

fn lay_out(
    body: Vec<PanelRow>,
    values: &HashMap<String, ShownValue>,
    states: &WidgetStates,
    atlas: &mut GlyphAtlas,
    width_points: f32,
) -> LaidOutRegion {
    let view = RegionView { width_points, height_points: 2000.0, scroll_y_points: 0.0 };

    lay_out_region(&region_of(body), values, states, &default_theme(), &view, atlas, PanelReordering::Fixed)
}

fn target_named<'hits>(laid_out: &'hits LaidOutRegion, control_id: &str) -> Option<&'hits HitTarget> {
    laid_out.hits.targets.iter().find(|target| target.control_id == control_id)
}

fn round_boxes(laid_out: &LaidOutRegion) -> Vec<&RoundBox> {
    laid_out
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(boxed) => Some(boxed),
            _ => None,
        })
        .collect()
}

fn polygon_count(laid_out: &LaidOutRegion) -> usize {
    laid_out.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::Polygon(_))).count()
}

fn chevron_count(laid_out: &LaidOutRegion) -> usize {
    laid_out.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::MenuChevron(_))).count()
}

fn icon_tints(laid_out: &LaidOutRegion, icon: &str) -> Vec<Rgba> {
    laid_out
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == icon => Some(mark.tint),
            _ => None,
        })
        .collect()
}

#[test]
fn a_nearly_empty_slider_fades_its_stub_and_a_half_filled_one_squares_its_right_corners() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let body = vec![property("brush.strength", "Strength", slider_control())];
    let values = |real: f64| HashMap::from([("brush.strength".to_owned(), ShownValue::Real(real))]);
    let states = WidgetStates::default();
    let nearly_empty = lay_out(body.clone(), &values(0.05), &states, &mut atlas, REGION_WIDTH_POINTS);
    let half = lay_out(body, &values(5.0), &states, &mut atlas, REGION_WIDTH_POINTS);
    let field = target_named(&nearly_empty, "brush.strength").ok_or("the slider was not laid out")?.rect;
    let radius = default_theme().slider.roundness * UNIT_POINTS;
    let fill_of = |laid_out: &LaidOutRegion| {
        round_boxes(laid_out)
            .into_iter()
            .filter(|boxed| boxed.rect.x == field.x && boxed.rect.width < field.width)
            .map(|boxed| (boxed.rect.width, boxed.fill_top.alpha, boxed.corners))
            .next()
    };
    let stub = fill_of(&nearly_empty).ok_or("the nearly empty slider painted no bar")?;
    let filled = fill_of(&half).ok_or("the half filled slider painted no bar")?;
    let squared =
        RoundedCorners(RoundedCorners::ALL.0 & !RoundedCorners::TOP_RIGHT.0 & !RoundedCorners::BOTTOM_RIGHT.0);

    assert_eq!(stub.0, 2.0 * radius);
    assert!(stub.1 < 0.2, "the stub was painted at alpha {}", stub.1);
    assert_eq!(filled.0, 0.5 * field.width);
    assert_eq!(filled.1, 1.0);
    assert_eq!(filled.2, squared);
    assert_eq!(stub.2, squared);

    Ok(())
}

#[test]
fn a_slider_embosses_only_while_its_theme_outline_is_opaque() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("brush.strength".to_owned(), ShownValue::Real(5.0))]);
    let laid_out = lay_out(
        vec![property("brush.strength", "Strength", slider_control())],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "brush.strength").ok_or("the slider was not laid out")?.rect;
    let embossed: Vec<bool> = round_boxes(&laid_out)
        .into_iter()
        .filter(|boxed| boxed.rect.x == field.x && boxed.rect.y == field.y)
        .map(|boxed| boxed.emboss.is_some())
        .collect();

    assert_eq!(default_theme().slider.outline.alpha, 1.0);
    assert_eq!(embossed, [true, false, false]);

    Ok(())
}

#[test]
fn a_checkbox_puts_its_label_nine_tenths_of_the_inset_past_the_square() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("object.visible".to_owned(), ShownValue::Flag(true))]);
    let laid_out = lay_out(
        vec![property("object.visible", "Visible", PropertyControl::Toggle)],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "object.visible").ok_or("the checkbox was not laid out")?.rect;
    let delta = ((field.height - 2.0 * PIXEL_POINTS) / 6.0).floor();
    let side = field.height - 2.0 * delta;
    let label_x = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text == "Visible" => Some(run.baseline_origin.x),
            _ => None,
        })
        .ok_or("the checkbox label was not drawn")?;

    assert_eq!(label_x, field.x + side + delta * 0.9);

    Ok(())
}

#[test]
fn a_menu_button_draws_the_reference_s_chevron_and_a_narrow_icon_only_popover_draws_none() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let options = vec![option_with_icon("CUBE", "Cube", "MESH_CUBE"), option_with_icon("CONE", "Cone", "MESH_CONE")];
    let menu = PropertyControl::Choice { options: options.clone(), expanded: false };
    let values = HashMap::from([("object.kind".to_owned(), ShownValue::Choice("CUBE".to_owned()))]);
    let states = WidgetStates::default();
    let wide =
        lay_out(vec![property("object.kind", "Kind", menu.clone())], &values, &states, &mut atlas, REGION_WIDTH_POINTS);
    let narrow_row = PanelRow::Row {
        children: (0..16).map(|index| icon_property(&format!("tool.{index}"), "MESH_CUBE", menu.clone())).collect(),
        aligned: true,
    };
    let narrow = lay_out(vec![narrow_row], &HashMap::new(), &states, &mut atlas, REGION_WIDTH_POINTS);
    let narrow_width = target_named(&narrow, "tool.0").ok_or("the icon-only menus were not laid out")?.rect;

    assert_eq!(chevron_count(&wide), 1, "widget_menubut draws one ROUNDBOX_TRIA_MENU chevron");
    assert!(narrow_width.width < narrow_width.height + 2.0, "the row was not narrow enough: {narrow_width:?}");
    assert_eq!(chevron_count(&narrow), 0);

    Ok(())
}

#[test]
fn an_edited_field_sizes_its_caret_and_selection_in_whole_pixels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("object.name".to_owned(), ShownValue::Text("Cube".to_owned()))]);
    let states = WidgetStates {
        hovered: None,
        pressed: None,
        dragging: None,
        landing: None,
        editing: TextEditing {
            widget: Some(widget_id_of("object.name")),
            text: "Cube".to_owned(),
            cursor_chars: 4,
            selection_start_chars: Some(0),
        },
    };
    let laid_out = lay_out(
        vec![property("object.name", "Name", PropertyControl::Text)],
        &values,
        &states,
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "object.name").ok_or("the text field was not laid out")?.rect;
    let caret = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Line(line) => Some(line),
            _ => None,
        })
        .ok_or("the caret was not drawn")?;
    let selection = round_boxes(&laid_out)
        .into_iter()
        .find(|boxed| boxed.rect.height == field.height - 2.0 * PIXEL_POINTS && boxed.rect.width > 0.0)
        .ok_or("the selection was not highlighted")?;

    assert_eq!(caret.width_points, 2.0 * PIXEL_POINTS);
    assert_eq!(caret.from.y, field.y + PIXEL_POINTS);
    assert_eq!(caret.to.y, field.max_y() - PIXEL_POINTS);
    assert_eq!(selection.rect.y, field.y + PIXEL_POINTS);
    assert!(selection.rect.max_x() <= field.max_x() - 2.0);

    Ok(())
}

#[test]
fn a_transparent_swatch_lies_over_the_alpha_checkerboard_and_an_opaque_one_does_not() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("material.colour".to_owned(), ShownValue::Reals(vec![0.2, 0.4, 0.6, 0.5]))]);
    let states = WidgetStates::default();
    let clipped = |laid_out: &LaidOutRegion| {
        laid_out.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::ClipPush(_))).count()
    };
    let transparent = lay_out(
        vec![property("material.colour", "Colour", PropertyControl::Colour { has_alpha: true })],
        &values,
        &states,
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let opaque = lay_out(
        vec![property("material.colour", "Colour", PropertyControl::Colour { has_alpha: false })],
        &values,
        &states,
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&transparent, "material.colour").ok_or("the swatch was not laid out")?.rect;
    let dark_squares = round_boxes(&transparent)
        .into_iter()
        .filter(|boxed| boxed.fill_top == Rgba::new(100.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0, 1.0))
        .count();
    let colour_box = round_boxes(&transparent)
        .into_iter()
        .find(|boxed| boxed.rect == field && boxed.fill_top.alpha == 0.5)
        .ok_or("the swatch colour was not painted over the checkerboard")?;

    assert!(dark_squares > 1, "the checkerboard painted {dark_squares} dark squares");
    assert_eq!(colour_box.fill_top.red, 0.2_f32);
    assert_eq!(clipped(&transparent), clipped(&opaque) + 1);
    assert!(
        !round_boxes(&opaque)
            .into_iter()
            .any(|boxed| boxed.fill_top == Rgba::new(100.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0, 1.0))
    );

    Ok(())
}

#[test]
fn a_disabled_swatch_dims_its_colour_and_leaves_its_outline_alone() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("material.colour".to_owned(), ShownValue::Reals(vec![0.2, 0.4, 0.6, 1.0]))]);
    let laid_out = lay_out(
        vec![disabled_property("material.colour", "Colour", PropertyControl::Colour { has_alpha: false })],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "material.colour").ok_or("the swatch was not laid out")?.rect;
    let swatch = round_boxes(&laid_out)
        .into_iter()
        .find(|boxed| boxed.rect == field)
        .ok_or("the disabled swatch was not painted")?;

    assert_eq!(swatch.fill_top.alpha, 0.5);
    assert_eq!(swatch.outline, default_theme().regular.outline);

    Ok(())
}

#[test]
fn an_option_row_dims_the_icons_of_the_options_it_is_not_set_to() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let options = vec![option_with_icon("CUBE", "Cube", "MESH_CUBE"), option_with_icon("CONE", "Cone", "MESH_CONE")];
    let values = HashMap::from([("object.kind".to_owned(), ShownValue::Choice("CUBE".to_owned()))]);
    let laid_out = lay_out(
        vec![property("object.kind", "Kind", PropertyControl::Choice { options, expanded: true })],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let chosen = icon_tints(&laid_out, "MESH_CUBE");
    let other = icon_tints(&laid_out, "MESH_CONE");

    assert_eq!(chosen.len(), 1);
    assert_eq!(other.len(), 1);
    assert_eq!(other[0].alpha, chosen[0].alpha * 0.75);

    Ok(())
}

#[test]
fn an_embossed_icon_sits_four_scaled_pixels_in_and_its_label_a_whole_icon_width_past_the_edge() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let options = vec![option_with_icon("CUBE", "Cube", "MESH_CUBE")];
    let values = HashMap::from([("object.kind".to_owned(), ShownValue::Choice("CUBE".to_owned()))]);
    let laid_out = lay_out(
        vec![property("object.kind", "Kind", PropertyControl::Choice { options, expanded: true })],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "object.kind").ok_or("the option row was not laid out")?.rect;
    let icon_x = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == "MESH_CUBE" => Some(mark.rect.x),
            _ => None,
        })
        .ok_or("the option icon was not drawn")?;
    let icon_size = (0.8 * UNIT_POINTS).round();

    assert_eq!(icon_x, field.x + 4.0);

    let label_x = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text == "Cube" => Some(run.baseline_origin.x),
            _ => None,
        })
        .ok_or("the option label was not drawn")?;

    assert!(label_x >= field.x + icon_size + 2.0, "the label began at {label_x} on a row from {}", field.x);

    Ok(())
}

#[test]
fn a_hovered_number_field_draws_three_zones_with_arrow_triangles_and_its_outline_alone() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([("object.scale".to_owned(), ShownValue::Real(1.5))]);
    let body = vec![property("object.scale", "Scale", number_control())];
    let hovered = WidgetStates { hovered: Some(widget_id_of("object.scale")), ..WidgetStates::default() };
    let hovered_out = lay_out(body.clone(), &values, &hovered, &mut atlas, REGION_WIDTH_POINTS);
    let resting = lay_out(body, &values, &WidgetStates::default(), &mut atlas, REGION_WIDTH_POINTS);
    let field = target_named(&hovered_out, "object.scale").ok_or("the number field was not laid out")?.rect;
    let handle_width = (field.width / 3.0).min(field.height * 0.7);
    let zones: Vec<f32> = round_boxes(&hovered_out)
        .into_iter()
        .filter(|boxed| boxed.rect.y == field.y && boxed.fill_top.alpha > 0.0)
        .map(|boxed| boxed.rect.width)
        .collect();
    let outlines = round_boxes(&hovered_out)
        .into_iter()
        .filter(|boxed| boxed.rect == field && boxed.fill_top.alpha == 0.0 && boxed.outline.alpha > 0.0)
        .count();

    assert_eq!(
        zones,
        [
            handle_width + PIXEL_POINTS,
            field.width - 2.0 * handle_width + 2.0 * PIXEL_POINTS,
            handle_width + PIXEL_POINTS
        ]
    );
    assert_eq!(outlines, 1);
    assert_eq!(polygon_count(&hovered_out), 2);
    assert_eq!(polygon_count(&resting), 0);

    Ok(())
}

#[test]
fn a_panel_header_puts_its_grip_and_its_right_hand_items_where_the_reference_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 2000.0, scroll_y_points: 0.0 };
    let panel = PanelLayout {
        id: "panel".to_owned(),
        title: "Panel".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: vec![property("object.visible", "Visible", PropertyControl::Toggle)],
        children: Vec::new(),
    };
    let layout = RegionLayout { panels: vec![panel].into(), property_split: true };
    let laid_out = lay_out_region(
        &layout,
        &HashMap::new(),
        &WidgetStates::default(),
        &default_theme(),
        &view,
        &mut atlas,
        PanelReordering::ByGrip,
    );
    let header = target_named(&laid_out, "panel").ok_or("the panel header was not laid out")?.rect;
    let grip = laid_out
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "panel.reorder")
        .ok_or("the grip was not laid out")?
        .rect;
    let grip_icon = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == "GRIP" => Some(mark.rect),
            _ => None,
        })
        .ok_or("the grip icon was not drawn")?;
    let header_right = header.x + (REGION_WIDTH_POINTS - 2.0 * 8.0);

    assert_eq!(grip.width, 1.5 * UNIT_POINTS);
    assert_eq!(grip.max_x(), header_right);
    assert_eq!(grip_icon.x, header_right - 1.15 * UNIT_POINTS);
    assert_eq!(grip_icon.max_y(), 25.0 - 0.15 * 25.0);

    Ok(())
}

#[test]
fn the_first_panel_starts_at_the_top_and_each_panel_with_a_background_pads_after_itself() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 2000.0, scroll_y_points: 0.0 };
    let panel = |id: &str| PanelLayout {
        id: id.to_owned(),
        title: "Panel".to_owned(),
        closed: true,
        hides_header: false,
        header: Vec::new(),
        body: Vec::new(),
        children: Vec::new(),
    };
    let layout = RegionLayout { panels: vec![panel("first"), panel("second")].into(), property_split: true };
    let laid_out = lay_out_region(
        &layout,
        &HashMap::new(),
        &WidgetStates::default(),
        &default_theme(),
        &view,
        &mut atlas,
        PanelReordering::Fixed,
    );
    let first = target_named(&laid_out, "first").ok_or("the first panel was not laid out")?.rect;
    let second = target_named(&laid_out, "second").ok_or("the second panel was not laid out")?.rect;

    assert_eq!(first.y, 0.0);
    assert_eq!(second.y, first.max_y() + 2.0);
    assert_eq!(laid_out.content_height_points, second.max_y() + 2.0);

    Ok(())
}

#[test]
fn a_panel_header_fades_its_arrow_as_the_header_narrows() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::new();
    let states = WidgetStates::default();
    let body = vec![property("object.visible", "Visible", PropertyControl::Toggle)];
    let wide = lay_out(body.clone(), &values, &states, &mut atlas, REGION_WIDTH_POINTS);
    let narrow = lay_out(body, &values, &states, &mut atlas, 3.0 * UNIT_POINTS);
    let arrow_alpha = |laid_out: &LaidOutRegion| icon_tints(laid_out, "DOWNARROW_HLT").first().map(|tint| tint.alpha);

    assert_eq!(arrow_alpha(&wide), Some(0.8));

    let faded = arrow_alpha(&narrow).ok_or("the narrow panel drew no arrow")?;

    assert!(faded > 0.0 && faded < 0.8, "the narrow header drew its arrow at {faded}");

    Ok(())
}

#[test]
fn a_checkbox_ticks_from_the_option_block_and_an_option_row_fills_from_the_radio_block() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let light = DrawnTheme::holding(reference_theme(ThemeShade::Light));
    let states = WidgetStates::default();
    let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 2000.0, scroll_y_points: 0.0 };
    let options = vec![option_with_icon("first", "First", "DOT"), option_with_icon("second", "Second", "DOT")];
    let checkbox = lay_out_region(
        &region_of(vec![property("object.visible", "Visible", PropertyControl::Toggle)]),
        &HashMap::from([("object.visible".to_owned(), ShownValue::Flag(true))]),
        &states,
        &light,
        &view,
        &mut atlas,
        PanelReordering::Fixed,
    );
    let row = lay_out_region(
        &region_of(vec![property("object.kind", "Kind", PropertyControl::Choice { options, expanded: true })]),
        &HashMap::from([("object.kind".to_owned(), ShownValue::Choice("first".to_owned()))]),
        &states,
        &light,
        &view,
        &mut atlas,
        PanelReordering::Fixed,
    );
    let band = target_named(&row, "object.kind").ok_or("the option row was not laid out")?.rect;

    assert_ne!(light.option.inner, light.tool.inner, "the light preset's option block is its own");
    assert_ne!(light.radio.inner, light.toggle.inner, "and so is its radio block");
    assert!(icon_tints(&checkbox, "CHECKMARK").contains(&light.option.item), "the tick is the option block's item");
    assert!(
        round_boxes(&row).into_iter().any(|boxed| boxed.rect.y == band.y && boxed.fill_top == light.radio.inner),
        "an unchosen option band fills from the radio block",
    );
    assert!(
        round_boxes(&row)
            .into_iter()
            .any(|boxed| boxed.rect.y == band.y && boxed.fill_top == light.radio.inner_selected),
        "and the chosen one from its selected inner",
    );

    Ok(())
}

fn text_run_end_x(laid_out: &LaidOutRegion, atlas: &mut GlyphAtlas, text: &str) -> Option<f32> {
    let size_points = laid_out.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::Text(run) if run.text == text => Some((run.baseline_origin.x, run.size_points)),
        _ => None,
    })?;

    Some(size_points.0 + atlas.measure_width_points(text, size_points.1))
}

#[test]
fn a_label_without_an_icon_insets_its_text_by_one_pixel_not_the_text_padding() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let label = PanelRow::StyledLabel {
        text: "Right".to_owned(),
        icon: None,
        alignment: LabelAlignment::Right,
        tone: LabelTone::Normal,
    };
    let values = HashMap::from([("object.size".to_owned(), ShownValue::Real(1.0))]);
    let laid_out = lay_out(
        vec![
            PanelRow::Split { factor: 0.4, children: vec![label, PanelRow::Separator] },
            property("object.size", "Size", number_control()),
        ],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "object.size").ok_or("the split field was not laid out")?.rect;
    let column_space = 8.0 * PIXEL_POINTS;
    let label_column_end = field.x - column_space;
    let split_label_end = text_run_end_x(&laid_out, &mut atlas, "Size").ok_or("the split label was not drawn")?;
    let right_label_end = text_run_end_x(&laid_out, &mut atlas, "Right").ok_or("the label was not drawn")?;

    assert!((split_label_end - (label_column_end - PIXEL_POINTS)).abs() < 0.01, "Size ended at {split_label_end}");
    assert!((right_label_end - (label_column_end - PIXEL_POINTS)).abs() < 0.01, "Right ended at {right_label_end}");

    Ok(())
}

#[test]
fn a_decorated_property_row_keeps_its_split_label() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let options = vec![option_with_icon("XYZ", "XYZ Euler", "BLANK1")];
    let decorator = PanelRow::Operator {
        operation: PressedOperation::Keyframe { path: "object.rotation_mode".to_owned(), edit: KeyframeEdit::Insert },
        label: String::new(),
        icon: Some("DECORATE".to_owned()),
        enabled: true,
    };
    let mode = property("object.rotation_mode", "Mode", PropertyControl::Choice { options, expanded: false });
    let values = HashMap::from([("object.rotation_mode".to_owned(), ShownValue::Choice("XYZ".to_owned()))]);
    let laid_out = lay_out(
        vec![PanelRow::Row { children: vec![mode, decorator], aligned: true }],
        &values,
        &WidgetStates::default(),
        &mut atlas,
        REGION_WIDTH_POINTS,
    );
    let field = target_named(&laid_out, "object.rotation_mode").ok_or("the mode menu was not laid out")?.rect;
    let label_end = text_run_end_x(&laid_out, &mut atlas, "Mode").ok_or("the split label was not drawn")?;

    assert!(label_end < field.x, "the label ended at {label_end}, the menu began at {}", field.x);

    Ok(())
}
