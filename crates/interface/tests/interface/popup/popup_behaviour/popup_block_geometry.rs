use melyth_interface::popup::form_rows::{FormRow, FormSpec};
use melyth_interface::popup::popup_block_metrics::popup_block_metrics;
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::{TestOutcome, at, load_system_atlas, open_in, spec_of};

const WIDGET_UNIT_POINTS: f32 = 20.0;
const BLOCK_MARGIN_POINTS: f32 = 10.0;
const BUTTON_SPACE_Y_POINTS: f32 = 2.0;
const BUTTON_SPACE_X_POINTS: f32 = 8.0;
const SEPARATOR_POINTS: f32 = 6.0;
const SPLIT_FACTOR: f32 = 0.4;
const FORM_WIDTH_POINTS: f32 = 240.0;

fn toggle_row(key: &str, label: &str) -> FormRow {
    FormRow::Toggle { key: key.to_owned(), label: label.to_owned(), on: false, enabled: true, arrives: None }
}

#[test]
fn a_popup_block_is_padded_by_half_a_widget_unit() {
    let metrics = popup_block_metrics();

    assert_eq!(
        metrics.block_margin_points, BLOCK_MARGIN_POINTS,
        "a popover's block margin is `U.widget_unit / 2`, 10 points at the factory widget unit of 20 \
         (interface_region_popover.cc:148, versioning_userdef.cc:1032)"
    );
}

#[test]
fn stacked_rows_are_a_widget_unit_tall_and_two_points_apart() {
    let metrics = popup_block_metrics();

    assert_eq!(
        metrics.row_points, WIDGET_UNIT_POINTS,
        "a layout row is UI_UNIT_Y, the widget unit (interface_layout.cc:1643)"
    );
    assert_eq!(
        metrics.row_gap_points, BUTTON_SPACE_Y_POINTS,
        "a column's spacing is `style->buttonspacey`, 2 (interface_style.cc:110, interface_layout.cc:5113)"
    );
    assert_eq!(
        metrics.button_gap_points, BUTTON_SPACE_X_POINTS,
        "a row's spacing is `style->buttonspacex`, 8 (interface_style.cc:109, interface_layout.cc:4966)"
    );
    assert_eq!(
        metrics.separator_points, SEPARATOR_POINTS,
        "a separator outside a menu is `6.0f * UI_SCALE_FAC` (interface_layout.cc:3454-3455)"
    );
    assert_eq!(
        metrics.label_share, SPLIT_FACTOR,
        "a label and its control split at UI_ITEM_PROP_SEP_DIVIDE, 0.4 (interface_layout.cc:79)"
    );
}

#[test]
fn a_popup_with_a_title_puts_its_first_row_one_unit_and_one_gap_below_the_margin() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let form = FormSpec {
        title: Some("Transform Orientations".to_owned()),
        rows: vec![toggle_row("orientation.global", "Global"), toggle_row("orientation.local", "Local")],
        width_points: Some(FORM_WIDTH_POINTS),
    };

    open_in(&mut stack, &mut atlas, spec_of(PopupContent::Form(form), at(400.0, 200.0), PopupPlacement::BelowAnchor))?;

    let rect = stack.popups().first().ok_or("no form")?.rect;
    let wanted_height = 2.0 * BLOCK_MARGIN_POINTS + 3.0 * WIDGET_UNIT_POINTS + 2.0 * BUTTON_SPACE_Y_POINTS;

    assert_eq!(
        rect.height, wanted_height,
        "the reference's popover is the block margin (U.widget_unit / 2 = 10) around a title row and two \
         rows of UI_UNIT_Y = 20, spaced by style->buttonspacey = 2, so 10 + 20 + 2 + 20 + 2 + 20 + 10 = 84 \
         (interface_region_popover.cc:148, interface_style.cc:110, interface_layout.cc:1643, 5113)"
    );
    assert_eq!(rect.width, FORM_WIDTH_POINTS);

    Ok(())
}

#[test]
fn a_separator_row_is_six_points_tall_in_a_popup_block() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let form = FormSpec {
        title: None,
        rows: vec![toggle_row("pivot.median", "Median Point"), FormRow::Separator],
        width_points: Some(FORM_WIDTH_POINTS),
    };

    open_in(&mut stack, &mut atlas, spec_of(PopupContent::Form(form), at(400.0, 200.0), PopupPlacement::BelowAnchor))?;

    let rect = stack.popups().first().ok_or("no form")?.rect;
    let wanted_height = 2.0 * BLOCK_MARGIN_POINTS + WIDGET_UNIT_POINTS + BUTTON_SPACE_Y_POINTS + SEPARATOR_POINTS;

    assert_eq!(
        rect.height, wanted_height,
        "`Layout::separator` makes a `6.0f * UI_SCALE_FAC` tall item outside a menu block, so the block is \
         10 + 20 + 2 + 6 + 10 = 48 (interface_layout.cc:3454-3455)"
    );

    Ok(())
}
