use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::draw_list::{DrawItem, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_interface::popup::menu_list_region::{
    CLIP_ARROW_FROM_BOTTOM_POINTS, LIST_PADDING_POINTS, POPUP_BOUNDS_POINTS, drawn_row_text, row_text_width_points,
};
use melyth_interface::popup::menu_list_spec::{MINIMUM_WIDTH_POINTS, MenuListSpec, MenuRow, ROW_HEIGHT_POINTS};
use melyth_interface::popup::menu_row_places::SEPARATOR_HEIGHT_POINTS;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::{TestOutcome, at, load_system_atlas, open_in, spec_of};
use melyth_interface_draw::point_rect::RegionPoint;

const WIDGET_UNIT_POINTS: f32 = 20.0;
const ICON_SIDE_POINTS: f32 = 16.0;

fn row(key: &str, label: &str) -> MenuRow {
    MenuRow { key: key.to_owned(), label: label.to_owned(), ..MenuRow::default() }
}

fn drawn_items(spec: MenuListSpec) -> Result<Vec<DrawItem>, Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(spec), at(300.0, 300.0), PopupPlacement::BelowAnchor),
    )?;

    let composed = stack.composed(&mut atlas).ok_or("nothing composed")?;

    Ok(composed.items.clone())
}

fn drawn_boxes(items: &[DrawItem]) -> Vec<(PointRect, f32)> {
    items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(round_box) if round_box.outline.alpha > 0.0 => {
                Some((round_box.rect, round_box.radius_points))
            }
            _ => None,
        })
        .collect()
}

fn first_round_box(items: &[DrawItem]) -> Option<(PointRect, f32)> {
    drawn_boxes(items).first().copied()
}

fn icon_rect(items: &[DrawItem], icon_name: &str) -> Option<PointRect> {
    items.iter().find_map(|draw_item| match draw_item {
        DrawItem::Icon(mark) if mark.icon == icon_name => Some(mark.rect),
        _ => None,
    })
}

fn text_left(items: &[DrawItem], text: &str) -> Option<f32> {
    items.iter().find_map(|draw_item| match draw_item {
        DrawItem::Text(run) if run.text == text => Some(run.baseline_origin.x),
        _ => None,
    })
}

#[test]
fn a_menu_row_is_one_widget_unit_tall() {
    assert_eq!(
        ROW_HEIGHT_POINTS, WIDGET_UNIT_POINTS,
        "the reference's menu row is UI_UNIT_Y tall (interface_layout.cc, UI_interface_c.hh:2347)"
    );
}

#[test]
fn a_menu_pads_its_rows_by_a_fifth_of_the_unit() {
    assert_eq!(
        LIST_PADDING_POINTS,
        0.2 * WIDGET_UNIT_POINTS,
        "UI_MENU_PADDING is int(0.2 * UI_UNIT_Y) (interface_intern.hh:67)"
    );
}

#[test]
fn a_menu_separator_is_seven_points_tall() {
    assert_eq!(
        SEPARATOR_HEIGHT_POINTS, 7.0,
        "Layout::separator gives a menu 7 * UI_SCALE_FAC (interface_layout.cc:3455)"
    );
}

#[test]
fn a_menu_panel_is_rounded_by_its_theme_roundness() -> TestOutcome {
    let items = drawn_items(MenuListSpec { rows: vec![row("one", "One")], ..MenuListSpec::default() })?;
    let (_, radius) = first_round_box(&items).ok_or("no panel drawn")?;
    let theme = drawn_theme();

    assert_eq!(
        radius,
        theme.menu_back.roundness * theme.widget_unit_points,
        "widget_radius_from_zoom is roundness * widget_unit (interface_widgets.cc:3186)"
    );

    Ok(())
}

#[test]
fn a_highlighted_row_is_inset_an_eighth_of_the_unit() -> TestOutcome {
    let mut only = row("one", "One");

    only.icon = Some("MESH_CUBE".to_owned());

    let spec = MenuListSpec { rows: vec![only], highlighted: Some("one".to_owned()), ..MenuListSpec::default() };
    let items = drawn_items(spec)?;
    let boxes = drawn_boxes(&items);
    let (panel, _) = *boxes.first().ok_or("no panel drawn")?;
    let (highlight, radius) = *boxes.get(1).ok_or("no highlight drawn")?;
    let row_left = panel.x + LIST_PADDING_POINTS;
    let inset = 0.125 * WIDGET_UNIT_POINTS;
    let theme = drawn_theme();

    assert!(
        (highlight.x - (row_left + inset)).abs() < 0.01,
        "widget_menu_itembut insets the row's backdrop by 0.125 * widget_unit (interface_widgets.cc:4810), got {} against {}",
        highlight.x,
        row_left + inset
    );
    assert_eq!(radius, theme.menu_item.roundness * theme.widget_unit_points, "the backdrop takes the same formula");

    Ok(())
}

#[test]
fn a_row_icon_sits_a_fifth_of_the_unit_from_the_row_edge() -> TestOutcome {
    let mut only = row("one", "One");

    only.icon = Some("MESH_CUBE".to_owned());

    let items = drawn_items(MenuListSpec { rows: vec![only], ..MenuListSpec::default() })?;
    let panel = first_round_box(&items).ok_or("no panel drawn")?.0;
    let icon = icon_rect(&items, "MESH_CUBE").ok_or("no icon drawn")?;
    let row_left = panel.x + LIST_PADDING_POINTS;

    assert!(
        (icon.x - (row_left + 0.2 * WIDGET_UNIT_POINTS)).abs() < 0.01,
        "draw_menu_item draws the icon at xmin + 0.2 * UI_UNIT_X (interface_widgets.cc:6359), got {}",
        icon.x - row_left
    );
    assert_eq!(icon.width, ICON_SIDE_POINTS, "the icon is UI_ICON_SIZE wide");

    Ok(())
}

#[test]
fn a_row_label_clears_a_square_icon_slot() -> TestOutcome {
    let mut only = row("one", "Cube");

    only.icon = Some("MESH_CUBE".to_owned());

    let items = drawn_items(MenuListSpec { rows: vec![only], ..MenuListSpec::default() })?;
    let panel = first_round_box(&items).ok_or("no panel drawn")?.0;
    let label = text_left(&items, "Cube").ok_or("no label drawn")?;
    let row_left = panel.x + LIST_PADDING_POINTS;
    let padding = 0.25 * ROW_HEIGHT_POINTS;

    assert!(
        (label - (row_left + padding + ROW_HEIGHT_POINTS)).abs() < 0.01,
        "draw_menu_item shifts the text by the padding and a square the row's height (interface_widgets.cc:6295), got {}",
        label - row_left
    );

    Ok(())
}

#[test]
fn a_submenu_row_draws_the_reference_triangle() -> TestOutcome {
    let mut parent = row("menu.mesh", "Mesh");

    parent.submenu = vec![row(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname(), "Cube")];

    let items = drawn_items(MenuListSpec { rows: vec![parent], ..MenuListSpec::default() })?;
    let triangles = items
        .iter()
        .filter(|draw_item| matches!(draw_item, DrawItem::Polygon(polygon) if polygon.points.len() == 3))
        .count();

    assert_eq!(triangles, 1, "widget_draw_submenu_tria draws a triangle, not a glyph (interface_widgets.cc:1469)");
    assert!(icon_rect(&items, "chevron.right").is_none(), "a system icon is not the reference's submenu arrow");

    Ok(())
}

#[test]
fn a_toggled_row_draws_the_reference_checkbox_either_way() -> TestOutcome {
    let mut on = row("one", "On");
    let mut off = row("two", "Off");

    on.checked = Some(true);
    off.checked = Some(false);

    let items = drawn_items(MenuListSpec { rows: vec![on, off], ..MenuListSpec::default() })?;

    assert!(
        icon_rect(&items, "CHECKBOX_HLT").is_some(),
        "a menu's boolean row draws CHECKBOX_HLT when on (interface_layout.cc:2043)"
    );
    assert!(icon_rect(&items, "CHECKBOX_DEHLT").is_some(), "and CHECKBOX_DEHLT when off, rather than nothing at all");

    Ok(())
}

#[test]
fn a_one_of_many_row_draws_the_reference_radio_mark_either_way() -> TestOutcome {
    let mut chosen = row("one", "Chosen");
    let mut other = row("two", "Other");

    chosen.checked = Some(true);
    chosen.one_of_many = true;
    other.checked = Some(false);
    other.one_of_many = true;

    let items = drawn_items(MenuListSpec { rows: vec![chosen, other], ..MenuListSpec::default() })?;

    assert!(
        icon_rect(&items, "RADIOBUT_ON").is_some(),
        "only one value can be chosen, so the row draws RADIOBUT_ON (interface_layout.cc:2058)"
    );
    assert!(icon_rect(&items, "RADIOBUT_OFF").is_some(), "and RADIOBUT_OFF for the values not chosen");
    assert!(
        icon_rect(&items, "CHECKBOX_HLT").is_none() && icon_rect(&items, "CHECKBOX_DEHLT").is_none(),
        "a checkbox belongs to a boolean or a multi-value enum, not to a one-of-many row"
    );

    Ok(())
}

fn panel_corners(items: &[DrawItem]) -> Option<RoundedCorners> {
    items.iter().find_map(|draw_item| match draw_item {
        DrawItem::RoundBox(round_box) if round_box.outline.alpha > 0.0 => Some(round_box.corners),
        _ => None,
    })
}

#[test]
fn a_drop_down_squares_only_the_corner_the_button_touches() -> TestOutcome {
    let rounded =
        RoundedCorners(RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0 | RoundedCorners::TOP_RIGHT.0);
    let items = drawn_items(MenuListSpec {
        rows: vec![row(OperatorId::OBJECT_DELETE.idname(), "Delete")],
        ..MenuListSpec::default()
    })?;

    assert_eq!(
        panel_corners(&items),
        Some(rounded),
        "widget_menu_back rounds the secondary direction's corners too (interface_widgets.cc:3423)"
    );

    Ok(())
}

#[test]
fn a_submenu_rounds_all_four_corners() -> TestOutcome {
    let items = drawn_items(MenuListSpec {
        rows: vec![row(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname(), "Cube")],
        opened_as_submenu: true,
        ..MenuListSpec::default()
    })?;

    assert_eq!(
        panel_corners(&items),
        Some(RoundedCorners::ALL),
        "a menu two levels deep is BLOCK_POPUP, which keeps CNR_ALL (interface_widgets.cc:3411)"
    );

    Ok(())
}

#[test]
fn a_menu_with_no_owning_button_is_at_least_nine_widget_units_wide() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let spec = MenuListSpec { rows: vec![row("one", "A"), row("two", "B")], ..MenuListSpec::default() };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(spec), at(300.0, 300.0), PopupPlacement::FirstRowOnAnchor),
    )?;

    let rect = stack.popups().first().ok_or("no menu")?.rect;

    assert_eq!(
        MINIMUM_WIDTH_POINTS,
        9.0 * WIDGET_UNIT_POINTS,
        "UI_MENU_WIDTH_MIN is `UI_UNIT_Y * 9` (interface_intern.hh:69)"
    );
    assert_eq!(
        rect.width, MINIMUM_WIDTH_POINTS,
        "a menu opened with no button, or from one with no text, takes UI_MENU_WIDTH_MIN as its \
         minimum bounds (interface_region_menu_popup.cc:260, 264)"
    );

    Ok(())
}

#[test]
fn a_menu_opened_from_a_button_is_at_least_as_wide_as_the_button() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let spec = MenuListSpec { rows: vec![row("one", "A")], ..MenuListSpec::default() };
    let anchor = SpecRect { x: 300.0, y: 40.0, width: 400.0, height: 26.0 };

    open_in(&mut stack, &mut atlas, spec_of(PopupContent::MenuList(spec), anchor, PopupPlacement::BelowAnchor))?;

    let rect = stack.popups().first().ok_or("no menu")?.rect;

    assert_eq!(
        rect.width, anchor.width,
        "`minwidth = BLI_rctf_size_x(&pup->but->rect)` for a menu opened from a button with text \
         (interface_region_menu_popup.cc:256)"
    );

    Ok(())
}

#[test]
fn a_row_s_measured_text_carries_its_shortcut_behind_the_reference_s_separator() {
    let mut undo = row(OperatorId::ED_UNDO.idname(), "Undo");

    undo.shortcut = Some("Ctrl Z".to_owned());

    assert_eq!(
        drawn_row_text(&undo),
        "Undo|Ctrl Z",
        "button_add_shortcut appends UI_SEP_CHAR and the shortcut to the button's own string, and \
         block_bounds_calc_text measures that whole drawstr (interface.cc:420, UI_interface_c.hh:100)"
    );
    assert_eq!(drawn_row_text(&row(OperatorId::OBJECT_DELETE.idname(), "Delete")), "Delete");
}

#[test]
fn a_menu_column_is_the_widest_row_s_text_plus_the_reference_s_bounds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let rows = vec![row("one", "Set Origin to Center of Mass (Volume)"), row("two", "Shade Smooth by Angle")];
    let widest = rows.iter().map(|each| row_text_width_points(each, &mut atlas)).fold(0.0_f32, f32::max);
    let spec = MenuListSpec { rows, ..MenuListSpec::default() };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(spec), at(300.0, 300.0), PopupPlacement::FirstRowOnAnchor),
    )?;

    let rect = stack.popups().first().ok_or("no menu")?.rect;
    let wanted = (widest + POPUP_BOUNDS_POINTS + 2.0 * LIST_PADDING_POINTS).ceil();

    assert!(wanted > MINIMUM_WIDTH_POINTS, "the labels must outgrow the floor to measure the formula, {wanted}");
    assert_eq!(
        rect.width, wanted,
        "block_bounds_calc_text makes a column the widest drawstr plus the block's bounds, 2.5 * UI_UNIT_X \
         for a popup menu (interface.cc:482, regions/interface_region_menu_popup.cc:360, interface.cc:585)"
    );

    Ok(())
}

#[test]
fn an_icon_a_shortcut_column_and_a_submenu_arrow_do_not_widen_the_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let label = "Set Origin to Center of Mass (Volume)";
    let mut dressed = row("one", label);

    dressed.icon = Some("MESH_CUBE".to_owned());
    dressed.submenu = vec![row("two", "Cube")];

    let bare_width = row_text_width_points(&row("one", label), &mut atlas);

    assert_eq!(
        row_text_width_points(&dressed, &mut atlas),
        bare_width,
        "the reference measures the drawstr alone: the icon column, the submenu arrow and \
         UI_MENU_SUBMENU_PADDING all live inside the block's bounds (interface.cc:420-424)"
    );

    Ok(())
}

#[test]
fn a_menu_opened_from_an_icon_only_button_takes_the_nine_unit_minimum() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let spec = MenuListSpec { rows: vec![row("one", "A")], ..MenuListSpec::default() };
    let chevron = SpecRect { x: 300.0, y: 40.0, width: 24.0, height: 26.0 };
    let opened = PopupSpec {
        anchor_shows_text: false,
        ..spec_of(PopupContent::MenuList(spec), chevron, PopupPlacement::BelowAnchor)
    };

    open_in(&mut stack, &mut atlas, opened)?;

    let rect = stack.popups().first().ok_or("no menu")?.rect;

    assert_eq!(
        rect.width, MINIMUM_WIDTH_POINTS,
        "`minwidth` is the button's width only when the button has text; an icon-only button takes \
         UI_MENU_WIDTH_MIN (regions/interface_region_menu_popup.cc:253-264)"
    );

    Ok(())
}

fn triangles(items: &[DrawItem]) -> Vec<Vec<RegionPoint>> {
    items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Polygon(polygon) if polygon.points.len() == 3 => Some(polygon.points.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_submenu_arrow_ends_at_the_row_s_own_padded_edge() -> TestOutcome {
    let mut parent = row("menu.mesh", "Mesh");

    parent.submenu = vec![row(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname(), "Cube")];

    let items = drawn_items(MenuListSpec { rows: vec![parent], ..MenuListSpec::default() })?;
    let panel = first_round_box(&items).ok_or("no panel drawn")?.0;
    let points = triangles(&items).first().cloned().ok_or("no arrow drawn")?;
    let tip_x = points.iter().map(|point| point.x).fold(f32::MIN, f32::max);
    let item_inset = 0.125 * WIDGET_UNIT_POINTS;
    let box_width = ICON_SIDE_POINTS - 2.0;
    let wanted = panel.max_x() - LIST_PADDING_POINTS - item_inset - 0.5 * box_width + 0.2 * box_width;

    assert!(
        (tip_x - wanted).abs() < 0.01,
        "widget_draw_submenu_tria puts a 0.4-scaled ICON_DEFAULT_WIDTH box against the item rect's own \
         xmax, which widget_menu_itembut has already inset by 0.125 * widget_unit \
         (interface_widgets.cc:1469-1490, :4809-4811), got {tip_x} against {wanted}"
    );

    Ok(())
}

#[test]
fn a_clipped_menu_draws_the_reference_s_clip_triangles() -> TestOutcome {
    let rows: Vec<MenuRow> = (0..80).map(|index| row(&format!("row{index}"), "Row")).collect();
    let items = drawn_items(MenuListSpec { rows, ..MenuListSpec::default() })?;
    let panel = first_round_box(&items).ok_or("no panel drawn")?.0;
    let drawn = triangles(&items);
    let arrow = drawn.last().cloned().ok_or("no clip arrow drawn")?;
    let tip = arrow.first().copied().ok_or("no tip")?;
    let base_left = arrow.get(1).copied().ok_or("no base")?;
    let base_right = arrow.get(2).copied().ok_or("no base")?;

    assert_eq!(
        base_right.x - base_left.x,
        0.3 * WIDGET_UNIT_POINTS,
        "draw_icon_tri's base is 2 * 0.15 * widget_unit across (interface_widgets.cc:564-580)"
    );
    assert!(
        (tip.y - base_left.y - 0.3 * WIDGET_UNIT_POINTS).abs() < 0.01,
        "and reaches 0.05 * widget_unit past the point it is drawn at, with its base 0.25 behind it"
    );
    assert!(
        (base_left.y - (panel.max_y() - CLIP_ARROW_FROM_BOTTOM_POINTS - 0.05 * WIDGET_UNIT_POINTS)).abs() < 0.01,
        "draw_clip_tri draws the bottom arrow at the block's ymin plus 10 scaled points \
         (interface_widgets.cc:5898-5903)"
    );

    Ok(())
}
