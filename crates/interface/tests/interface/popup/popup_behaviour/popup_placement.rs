use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::{
    InterfaceScaleRoots, REFERENCE_DEFAULT_DPI, REFERENCE_DEFAULT_LINE_WIDTH_LINES, reference_scale_roots,
};
use melyth_interface::glyph_atlas::text_style_look::widget_text_points;
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::menu_list_spec::ROW_HEIGHT_POINTS;
use melyth_interface::popup::popover_arrow::popover_arrow_polygons;
use melyth_interface::popup::popup_geometry::{
    ANCHOR_OVERLAP_POINTS, POPUP_REGION_MARGIN_POINTS, PopupPlacement, allowed_area, anchor_trim_limit_points,
    menu_padding_points, opens_below_its_anchor, opens_right_of_its_anchor, place_popup, popover_arrow_points,
    popup_region_frame, shadow_allowance_points, trimmed_to_anchor_width,
};
use melyth_interface::popup::popup_painter::{ICON_POINTS, UNIT_POINTS};
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::support::{SCREEN_HEIGHT_POINTS, SCREEN_WIDTH_POINTS, TestOutcome};

const CHEVRON_ANCHOR_X: f32 = 100.0;
const CHEVRON_ANCHOR_WIDTH: f32 = 24.0;
const HEADER_HEIGHT: f32 = 26.0;
const POPOVER_WIDTH: f32 = 200.0;
const POPOVER_HEIGHT: f32 = 300.0;

fn screen() -> PointRect {
    PointRect::new(0.0, 0.0, SCREEN_WIDTH_POINTS, SCREEN_HEIGHT_POINTS)
}

fn chevron_anchor_at(x: f32) -> PointRect {
    PointRect::new(x, 0.0, CHEVRON_ANCHOR_WIDTH, HEADER_HEIGHT)
}

fn placed(placement: PopupPlacement, anchor: PointRect) -> PointRect {
    place_popup(placement, anchor, POPOVER_WIDTH, POPOVER_HEIGHT, RegionPoint { x: 0.0, y: 0.0 }, screen())
}

#[test]
fn a_chevron_popover_is_centred_on_its_anchor() -> TestOutcome {
    let anchor = chevron_anchor_at(CHEVRON_ANCHOR_X);
    let popover = placed(PopupPlacement::CentredBelowAnchor, anchor);

    assert_eq!(popover.x + 0.5 * popover.width, anchor.x + 0.5 * anchor.width);
    assert_eq!(
        popover.y,
        anchor.max_y() - ANCHOR_OVERLAP_POINTS + popover_arrow_points(),
        "the reference overlaps the button's edge by offset_overlap (interface_region_popup.cc:249, 261) and then \
         pushes a popover away by `U.widget_unit / 2` to leave room for its arrow \
         (interface_region_popup.cc:838-841)"
    );
    assert_eq!(popover.width, POPOVER_WIDTH);

    Ok(())
}

#[test]
fn a_pulldown_menu_keeps_its_left_edge_on_its_anchor() -> TestOutcome {
    let anchor = chevron_anchor_at(CHEVRON_ANCHOR_X);
    let menu = placed(PopupPlacement::BelowAnchor, anchor);

    assert_eq!(menu.x, anchor.x);

    Ok(())
}

#[test]
fn a_popup_is_held_the_reference_s_ten_points_from_the_window_s_side() -> TestOutcome {
    let near_right = chevron_anchor_at(SCREEN_WIDTH_POINTS - CHEVRON_ANCHOR_WIDTH);
    let popover = placed(PopupPlacement::CentredBelowAnchor, near_right);
    let margin = reference_scale_roots().screen_margin_points();

    assert_eq!(margin, 10.0);
    assert_eq!(popover.max_x(), SCREEN_WIDTH_POINTS - margin);

    let near_left = chevron_anchor_at(0.0);

    assert_eq!(placed(PopupPlacement::CentredBelowAnchor, near_left).x, margin);

    Ok(())
}

#[test]
fn the_window_s_top_margin_follows_the_scale_and_its_sides_do_not() -> TestOutcome {
    let allowed = allowed_area(screen());
    let roots = reference_scale_roots();
    let doubled = InterfaceScaleRoots::from_dpi(2.0 * REFERENCE_DEFAULT_DPI, REFERENCE_DEFAULT_LINE_WIDTH_LINES);

    assert_eq!(allowed.x, roots.screen_margin_points());
    assert_eq!(allowed.y, roots.popup_top_margin_points());
    assert_eq!(allowed.max_x(), SCREEN_WIDTH_POINTS - roots.screen_margin_points());
    assert_eq!(allowed.max_y(), SCREEN_HEIGHT_POINTS - roots.screen_margin_points());
    assert_eq!(doubled.screen_margin_points(), roots.screen_margin_points());
    assert_eq!(doubled.popup_top_margin_points(), 2.0 * roots.popup_top_margin_points());

    Ok(())
}

#[test]
fn a_popover_that_cannot_hang_below_its_anchor_opens_above_it() -> TestOutcome {
    let low =
        PointRect::new(CHEVRON_ANCHOR_X, SCREEN_HEIGHT_POINTS - HEADER_HEIGHT, CHEVRON_ANCHOR_WIDTH, HEADER_HEIGHT);
    let popover = placed(PopupPlacement::CentredBelowAnchor, low);

    assert_eq!(
        popover.max_y(),
        low.y + ANCHOR_OVERLAP_POINTS - popover_arrow_points(),
        "a popover with no room below opens above its anchor, overlapping its top edge by one point and \
         leaving half a widget unit for its arrow (interface_region_popup.cc:249, 838-841)"
    );

    Ok(())
}

#[test]
fn the_direction_flips_against_the_whole_window_and_the_reference_s_shadow_allowance() -> TestOutcome {
    let window = screen();
    let low = PointRect::new(CHEVRON_ANCHOR_X, SCREEN_HEIGHT_POINTS - 100.0, CHEVRON_ANCHOR_WIDTH, HEADER_HEIGHT);
    let room_below_points = window.max_y() - low.max_y();

    assert_eq!(
        shadow_allowance_points(),
        4.0,
        "`size_y` is the block plus `0.2f * UI_UNIT_Y`, 4 at the factory unit (interface_region_popup.cc:144-145)"
    );
    assert!(
        opens_below_its_anchor(low, room_below_points - shadow_allowance_points() - 1.0, window),
        "the reference's `down` tests `butrct.ymin - size_y > 0` against the raw window, not the \
         screen-margin inset (interface_region_popup.cc:169-170)"
    );
    assert!(!opens_below_its_anchor(low, room_below_points - shadow_allowance_points() + 1.0, window));

    let middle = PointRect::new(CHEVRON_ANCHOR_X, 0.5 * SCREEN_HEIGHT_POINTS, CHEVRON_ANCHOR_WIDTH, HEADER_HEIGHT);

    assert!(
        !opens_below_its_anchor(middle, 2.0 * SCREEN_HEIGHT_POINTS, window),
        "with room on neither side the reference takes the roomier one (interface_region_popup.cc:177-181)"
    );

    Ok(())
}

#[test]
fn a_submenu_hangs_one_point_over_its_row_and_a_menu_padding_above_it() -> TestOutcome {
    let row = PointRect::new(300.0, 200.0, 180.0, 20.0);
    let submenu = place_popup(
        PopupPlacement::BesideAnchor,
        row,
        POPOVER_WIDTH,
        POPOVER_HEIGHT,
        RegionPoint { x: 0.0, y: 0.0 },
        screen(),
    );

    assert_eq!(menu_padding_points(), 4.0, "UI_MENU_PADDING is `int(0.2f * UI_UNIT_Y)` (interface_intern.hh:67)");
    assert_eq!(
        submenu.x,
        row.max_x() - ANCHOR_OVERLAP_POINTS,
        "a UI_DIR_RIGHT block starts at `butrct.xmax - offset_overlap` (interface_region_popup.cc:261)"
    );
    assert_eq!(
        submenu.y,
        row.y - menu_padding_points(),
        "a UI_DIR_RIGHT block with a UI_DIR_DOWN secondary puts its top at `butrct.ymax + UI_MENU_PADDING` \
         (interface_region_popup.cc:257, 266)"
    );

    Ok(())
}

#[test]
fn a_submenu_with_no_room_to_its_right_opens_to_its_left() -> TestOutcome {
    let row = PointRect::new(SCREEN_WIDTH_POINTS - 200.0, 200.0, 180.0, 20.0);

    assert!(!opens_right_of_its_anchor(row, POPOVER_WIDTH, screen()));

    let submenu = place_popup(
        PopupPlacement::BesideAnchor,
        row,
        POPOVER_WIDTH,
        POPOVER_HEIGHT,
        RegionPoint { x: 0.0, y: 0.0 },
        screen(),
    );

    assert_eq!(
        submenu.max_x(),
        row.x + ANCHOR_OVERLAP_POINTS,
        "a UI_DIR_LEFT block ends at `butrct.xmin + offset_overlap` (interface_region_popup.cc:252)"
    );

    Ok(())
}

#[test]
fn a_block_only_slightly_wider_than_its_button_is_trimmed_to_it() -> TestOutcome {
    let anchor = PointRect::new(CHEVRON_ANCHOR_X, 0.0, 120.0, HEADER_HEIGHT);

    assert_eq!(
        anchor_trim_limit_points(),
        10.0,
        "the reference trims a block within `0.5f * U.widget_unit` of the button (interface_region_popup.cc:115-116)"
    );
    assert_eq!(trimmed_to_anchor_width(anchor.width + 9.0, anchor.width), anchor.width);
    assert_eq!(trimmed_to_anchor_width(anchor.width + 11.0, anchor.width), anchor.width + 11.0);

    let menu = place_popup(
        PopupPlacement::BelowAnchor,
        anchor,
        anchor.width + 5.0,
        POPOVER_HEIGHT,
        RegionPoint { x: 0.0, y: 0.0 },
        screen(),
    );

    assert_eq!(menu.width, anchor.width);

    Ok(())
}

#[test]
fn a_popup_s_region_leaves_the_reference_s_shadow_room_on_every_side() -> TestOutcome {
    let block = PointRect::new(200.0, 300.0, 240.0, 120.0);
    let frame = popup_region_frame(block);
    let roots = reference_scale_roots();

    assert_eq!(POPUP_REGION_MARGIN_POINTS, 12.0, "UI_POPUP_MARGIN is `UI_SCALE_FAC * 12` (interface_intern.hh:1504)");
    assert_eq!(frame.x, block.x - POPUP_REGION_MARGIN_POINTS);
    assert_eq!(frame.max_x(), block.max_x() + POPUP_REGION_MARGIN_POINTS);
    assert_eq!(
        frame.y,
        block.y - roots.popup_top_margin_points(),
        "the region's top takes UI_POPUP_MENU_TOP, not UI_POPUP_MARGIN (interface_region_popup.cc:866)"
    );
    assert_eq!(frame.max_y(), block.max_y() + POPUP_REGION_MARGIN_POINTS);

    Ok(())
}

#[test]
fn a_popup_taller_than_the_window_is_cut_at_the_margins_not_slid_up() -> TestOutcome {
    let window = screen();
    let allowed = allowed_area(window);
    let anchor = PointRect::new(CHEVRON_ANCHOR_X, 0.5 * SCREEN_HEIGHT_POINTS, CHEVRON_ANCHOR_WIDTH, HEADER_HEIGHT);
    let tall = place_popup(
        PopupPlacement::BelowAnchor,
        anchor,
        POPOVER_WIDTH,
        2.0 * SCREEN_HEIGHT_POINTS,
        RegionPoint { x: 0.0, y: 0.0 },
        window,
    );

    assert_eq!(
        (tall.y, tall.max_y()),
        (allowed.y, allowed.max_y()),
        "popup_block_clip takes `ymin = max(ymin, margin)` and `ymax = min(ymax, win - UI_POPUP_MENU_TOP)`: it \
         cuts the block where a menu is taller than the window, and only the x axis is shifted \
         (regions/interface_region_popup.cc:490-504)"
    );

    Ok(())
}

#[test]
fn a_popover_s_arrow_fills_the_gap_the_panel_hangs_by() -> TestOutcome {
    let panel = PointRect::new(100.0, 200.0, 220.0, 300.0);
    let inner = Rgba::new(0.1, 0.1, 0.1, 1.0);
    let outline = Rgba::new(0.0, 0.0, 0.0, 1.0);
    let half_points = popover_arrow_points();
    let arrows = popover_arrow_polygons(panel, 150.0, true, inner, outline);
    let outlined = arrows.first().cloned().ok_or("no arrow outline drawn")?;
    let filled = arrows.get(1).cloned().ok_or("no arrow fill drawn")?;

    assert_eq!(arrows.len(), 2, "draw_popover_back_impl draws the outline triangle and then the inner one");
    assert_eq!(outlined.colour, outline);
    assert_eq!(filled.colour, inner);
    assert_eq!(
        (outlined.points[0].y, outlined.points[2].y),
        (panel.y, panel.y - half_points),
        "its base is on the panel's own edge and its tip half a widget unit outside, pointing back at the \
         button (interface_widgets.cc:5998-6013)"
    );
    assert_eq!(outlined.points[2].x, 150.0, "it is centred on the button, not on the panel");
    assert_eq!(
        outlined.points[1].x - outlined.points[0].x,
        2.0 * half_points,
        "the base is `unit_half` either side of that centre"
    );
    assert_eq!(
        filled.points[0].y,
        panel.y + 1.0,
        "the inner triangle steps `round(U.pixelsize * 1.41)` back into the panel, leaving a point of outline \
         (interface_widgets.cc:6016)"
    );

    let against_the_edge = popover_arrow_polygons(panel, panel.x, true, inner, outline);

    assert_eq!(
        against_the_edge.first().map(|arrow| arrow.points[2].x),
        Some(panel.x + reference_scale_roots().widget_unit_points()),
        "the centre is clamped a whole unit from each edge (interface_widgets.cc:5977-5981)"
    );

    let above = popover_arrow_polygons(panel, 150.0, false, inner, outline);

    assert_eq!(
        above.first().map(|arrow| (arrow.points[0].y, arrow.points[2].y)),
        Some((panel.max_y(), panel.max_y() + half_points)),
        "a popover that opened upwards wears its arrow under its bottom edge (interface_widgets.cc:6004-6005)"
    );

    Ok(())
}

#[test]
fn a_hosted_chevron_popover_opens_centred_below_its_anchor_as_the_reference_places_it() {
    let spec = hosted_popover_spec(HostedKey::Splash, chevron_anchor_at(CHEVRON_ANCHOR_X), screen());

    assert_eq!(spec.placement, PopupPlacement::CentredBelowAnchor, "interface_region_popover.cc:137-141");
}

#[test]
fn the_menu_metrics_are_the_reference_s() {
    assert_eq!(ANCHOR_OVERLAP_POINTS, 1.0, "interface_region_popup.cc:247 (max(U.pixelsize, 1))");
    assert_eq!(ROW_HEIGHT_POINTS, 20.0, "a menu row is one widget unit (UI_UNIT_Y)");
    assert_eq!(widget_text_points(), 11.0, "the widget text style's points");
    assert_eq!(UNIT_POINTS, 20.0, "the widget unit");
    assert_eq!(ICON_POINTS, 16.0, "interface_widgets.cc:6363 (UI_ICON_SIZE)");
}
