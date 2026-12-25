use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::bar_items::bar_items_of;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::header_strip::{HeaderItem, offered_choice};
use melyth_interface::layout::header_widget::HeaderGroup;
use melyth_interface::layout::kept_header::KeptHeader;
use melyth_interface::panels::header_bars::{
    aligned_row, choice_menu_row, control_row, editor_type_row, menu_row, presented_row, property_row, toggle_row,
    tooltip_row,
};
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::row_look::RowLook;
use melyth_interface::timeline::timeline_operators::{TimelineOperation, TimelinePopup};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

fn system_atlas() -> GlyphAtlas {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

    GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
}

fn translated(rows: &[PanelRow], values: &HashMap<String, ShownValue>) -> Vec<HeaderItem> {
    let mut atlas = system_atlas();
    let theme = default_theme();

    bar_items_of(rows, values, &theme, &mut atlas)
}

#[test]
fn a_bar_s_rows_become_the_strip_s_items_in_order_with_the_spacer_and_separators() {
    let rows = vec![PanelRow::Bar {
        children: vec![
            editor_type_row("TIME"),
            PanelRow::Separator,
            menu_row("TIME_MT_view", "View"),
            PanelRow::FlexibleSpace,
            tooltip_row(
                "Play Animation",
                control_row(PressedOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY), "", Some("PLAY")),
            ),
        ],
    }];
    let items = translated(&rows, &HashMap::new());

    assert_eq!(items.len(), 5);
    assert!(matches!(&items[1], HeaderItem::Separator));
    assert!(matches!(&items[3], HeaderItem::Flexible));

    let HeaderItem::Menu(editor_type) = &items[0] else { panic!("the editor type is not a menu: {:?}", items[0]) };
    let HeaderItem::Menu(view) = &items[2] else { panic!("the view menu is not a menu: {:?}", items[2]) };
    let HeaderItem::Button(play) = &items[4] else { panic!("play is not a button: {:?}", items[4]) };

    assert!(editor_type.arrow);
    assert_eq!(
        editor_type.action,
        Some(HitAction::RunOperator { operation: PressedOperation::EditorTypeMenu }),
        "the editor type menu keeps its own press"
    );
    assert!(!view.arrow && !view.paints_box_when_idle(), "a header menu is a flat pulldown");
    assert_eq!(view.label.as_deref(), Some("View"));
    assert_eq!(play.control_id, "screen.animation_play");
    assert_eq!(
        play.action,
        Some(HitAction::RunOperator { operation: PressedOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY) }),
        "a bar's button presses its typed operation"
    );
    assert_eq!(play.tooltip, "Play Animation");
    assert_eq!(play.icon.as_deref(), Some("PLAY"));
}

#[test]
fn an_aligned_row_joins_its_controls_and_a_look_sizes_and_presses_them() {
    let unit = default_theme().widget_unit_points;
    let rows = vec![aligned_row(vec![
        presented_row(
            RowLook::units(1.0).pressed(true),
            control_row(PressedOperation::Timeline(TimelineOperation::ToggleAutoKeying), "", Some("REC")),
        ),
        presented_row(
            RowLook::units(1.0).menu(),
            control_row(PressedOperation::Timeline(TimelineOperation::Popup(TimelinePopup::AutoKeying)), "", None),
        ),
    ])];
    let items = translated(&rows, &HashMap::new());

    let [HeaderItem::Toggle { control: keying, on: true }, HeaderItem::Menu(settings)] = items.as_slice() else {
        panic!("the row did not translate to a pressed toggle and a menu: {items:?}")
    };

    assert_eq!(keying.group, HeaderGroup::in_row(0, 2));
    assert_eq!(settings.group, HeaderGroup::in_row(1, 2));
    assert_eq!(keying.fixed_width_points, Some(unit));
    assert!(settings.arrow);
}

#[test]
fn properties_read_their_shown_values_and_press_as_property_changes() {
    let values = HashMap::from([
        ("image_editor.pin".to_owned(), ShownValue::Flag(true)),
        ("image_editor.mode".to_owned(), ShownValue::Choice("paint".to_owned())),
        ("scene.frame_current".to_owned(), ShownValue::Whole(24)),
    ]);
    let options = vec![offered_choice("view", "View", Some("IMAGE")), offered_choice("paint", "Paint", Some("BRUSH"))];
    let frame =
        PropertyControl::Number { minimum: 0.0, maximum: 250.0, step: 1.0, precision: 0, unit: None, soft_range: None };
    let rows = vec![
        toggle_row("image_editor.pin", "PINNED"),
        choice_menu_row("image_editor.mode", "Paint", options.clone(), Some("BRUSH")),
        property_row("scene.frame_current", "", frame, None),
    ];
    let items = translated(&rows, &values);

    let [HeaderItem::Toggle { control: pin, on: true }, HeaderItem::Menu(mode), HeaderItem::Number { value_text, .. }] =
        items.as_slice()
    else {
        panic!("the properties did not translate to a toggle, a menu and a number: {items:?}")
    };

    assert!(matches!(&pin.action, Some(HitAction::SetProperty { current: ShownValue::Flag(true), .. })));
    assert!(mode.arrow);
    assert_eq!(mode.label.as_deref(), Some("Paint"));
    assert!(matches!(
        &mode.action,
        Some(HitAction::SetProperty { field: path, current: ShownValue::Choice(chosen), .. })
            if path == "image_editor.mode" && chosen == "paint"
    ));
    assert_eq!(value_text, "24");
}

#[test]
fn an_empty_presented_row_is_a_gap_of_its_width() {
    let rows = vec![PanelRow::Presented { look: RowLook::points(12.0), children: Vec::new() }];
    let items = translated(&rows, &HashMap::new());

    assert_eq!(items, vec![HeaderItem::Gap(12.0)]);
}

#[test]
fn a_kept_header_translates_its_rows_again_only_when_they_or_their_values_change() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let rows =
        || vec![PanelRow::Bar { children: vec![menu_row("IMAGE_MT_view", "View"), toggle_row("pin", "PINNED")] }];
    let values = |on: bool| HashMap::from([("pin".to_owned(), ShownValue::Flag(on))]);
    let mut kept = KeptHeader::default();

    assert!(kept.hold_rows(rows(), values(false), &theme, &mut atlas));

    let held = kept.items().as_ptr();

    assert!(!kept.hold_rows(rows(), values(false), &theme, &mut atlas), "unchanged rows were translated again");
    assert_eq!(kept.items().as_ptr(), held);
    assert!(kept.hold_rows(rows(), values(true), &theme, &mut atlas));
    assert!(matches!(kept.items().get(1), Some(HeaderItem::Toggle { on: true, .. })));
}
