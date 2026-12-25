use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::draw_list::{DrawItem, TextFace};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::popup::popup_error::PopupError;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::popup::tooltip_colours::{TooltipColourId, TooltipColours};
use melyth_interface::popup::tooltip_metrics::TooltipMetrics;
use melyth_interface::popup::tooltip_region::TooltipRegion;
use melyth_interface::popup::tooltip_spec::{TooltipFieldStyle, TooltipSpec, tooltip_fields_of};

use crate::support::{SCREEN_HEIGHT_POINTS, SCREEN_WIDTH_POINTS, TestOutcome, load_system_atlas, moved, screen};

const TIP_PADDING_X: f32 = 1.95;
const TIP_PADDING_Y: f32 = 1.28;
const TIP_MAXWIDTH: f32 = 600.0;
const TIP_SPACER: f32 = 0.3;
const POINTER_OFFSET_SHARE: f32 = 0.2;
const POPUP_MARGIN_POINTS: f32 = 12.0;
const VALUE_BACKGROUND_SHARE: f32 = 0.2;
const DIMMED_BACKGROUND_SHARE: f32 = 0.5;

fn moving_tool_tooltip() -> TooltipSpec {
    TooltipSpec {
        control_id: OperatorId::TRANSFORM_TRANSLATE.idname().to_owned(),
        label: Some("Move".to_owned()),
        description: Some("Move selected items".to_owned()),
        operator_shortcut: Some("G".to_owned()),
        python_name: Some("bpy.ops.transform.translate()".to_owned()),
        shows_python: true,
        ..TooltipSpec::default()
    }
}

fn region_of(spec: &TooltipSpec, atlas: &mut GlyphAtlas) -> TooltipRegion {
    TooltipRegion::new(spec, screen().point_rect(), atlas)
}

fn spec_for(content: PopupContent, anchor: SpecRect) -> PopupSpec {
    PopupSpec {
        anchor,
        confine: screen(),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content,
    }
}

fn near(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.01
}

fn same_colour(left: Rgba, right: Rgba) -> bool {
    near(left.red, right.red) && near(left.green, right.green) && near(left.blue, right.blue)
}

#[test]
fn a_tooltip_holds_the_reference_s_parts_in_the_reference_s_order() {
    let fields = tooltip_fields_of(&moving_tool_tooltip());
    let said: Vec<(String, TooltipFieldStyle)> = fields.iter().map(|field| (field.text.clone(), field.style)).collect();

    assert_eq!(
        said,
        vec![
            ("Move".to_owned(), TooltipFieldStyle::Header),
            (String::new(), TooltipFieldStyle::Spacer),
            ("Move selected items.".to_owned(), TooltipFieldStyle::Header),
            (String::new(), TooltipFieldStyle::Spacer),
            ("Shortcut: G".to_owned(), TooltipFieldStyle::Normal),
            (String::new(), TooltipFieldStyle::Spacer),
            ("Python: bpy.ops.transform.translate()".to_owned(), TooltipFieldStyle::Monospace),
        ],
        "the reference builds label, spacer, tip with a full stop, Shortcut and a padded mono Python line \
         (interface_region_tooltip.cc:1009-1125, 1292-1304)"
    );
}

#[test]
fn a_label_only_tooltip_stops_after_the_heading() {
    let spec = TooltipSpec { label_only: true, ..moving_tool_tooltip() };
    let fields = tooltip_fields_of(&spec);

    assert_eq!(
        fields.iter().map(|field| (field.text.clone(), field.style)).collect::<Vec<(String, TooltipFieldStyle)>>(),
        [
            ("Move".to_owned(), TooltipFieldStyle::Header),
            (String::new(), TooltipFieldStyle::Spacer),
            ("Move selected items.".to_owned(), TooltipFieldStyle::Header),
        ],
        "a quick tip keeps the label, its spacer and the tip, and returns before the shortcut and Python lines \
         (interface_region_tooltip.cc:1068-1077 adds the label and spacer unconditionally, 1080-1093 the tip, \
         and only 1109-1112 returns on is_quick_tip)"
    );
}

#[test]
fn a_disabled_control_says_why_in_the_alert_colour() {
    let spec = TooltipSpec {
        control_id: OperatorId::OBJECT_DELETE.idname().to_owned(),
        label: Some("Delete".to_owned()),
        disabled_because: Some("Nothing is selected".to_owned()),
        ..TooltipSpec::default()
    };
    let fields = tooltip_fields_of(&spec);
    let disabled = fields.iter().find(|field| field.text.starts_with("Disabled: "));

    assert!(
        disabled.is_some_and(|field| field.colour_id == TooltipColourId::Alert),
        "the reference adds `Disabled: {{}}` as TIP_STYLE_NORMAL in TIP_LC_ALERT \
         (interface_region_tooltip.cc:1289-1294)"
    );
}

#[test]
fn the_tooltip_colours_are_the_reference_s_blends() {
    let colours = TooltipColours::of_drawn_theme();
    let value_red = (1.0 - VALUE_BACKGROUND_SHARE) * colours.main.red + VALUE_BACKGROUND_SHARE * colours.inner.red;
    let dimmed_red = (1.0 - DIMMED_BACKGROUND_SHARE) * colours.main.red + DIMMED_BACKGROUND_SHARE * colours.inner.red;

    assert!(
        same_colour(colours.normal, colours.main),
        "`normal_color` is a copy of `main_color`, the theme's tooltip text (interface_region_tooltip.cc:193-194)"
    );
    assert!(
        near(colours.value.red, value_red),
        "`value_color` mixes the text 0.2 towards the tooltip background (interface_region_tooltip.cc:196-198)"
    );
    assert!(
        near(colours.dimmed.red, dimmed_red),
        "`dimmed_color` mixes the text 0.5 towards the tooltip background (interface_region_tooltip.cc:200-202)"
    );
    assert!(
        colours.active.blue > colours.active.red,
        "`active_color` starts at the light blue 0.4, 0.55, 0.75 pushed 0.3 towards the text \
         (interface_region_tooltip.cc:204-208)"
    );
}

#[test]
fn the_tooltip_padding_wrapping_and_spacer_are_the_reference_s_own() -> TestOutcome {
    let atlas = load_system_atlas()?;
    let metrics = TooltipMetrics::of_atlas(&atlas, 11.0);
    let line = metrics.line_height_points;

    assert!(
        near(metrics.padding_x_span_points, line * TIP_PADDING_X),
        "pad_x is `data->lineh * TIP_PADDING_X` with TIP_PADDING_X 1.95 (interface_region_tooltip.cc:88, 170)"
    );
    assert!(
        near(metrics.padding_y_span_points, line * TIP_PADDING_Y),
        "pad_y is `data->lineh * TIP_PADDING_Y` with TIP_PADDING_Y 1.28 (interface_region_tooltip.cc:89, 171)"
    );
    assert!(
        near(metrics.spacer_points, line * TIP_SPACER),
        "a spacer field is `data->lineh * TIP_SPACER` tall, TIP_SPACER 0.3 (interface_region_tooltip.cc:87, 342)"
    );
    assert!(
        near(metrics.inset_x_points(), 0.5 * metrics.padding_x_span_points),
        "the drawn box insets the text by half of pad_x (interface_region_tooltip.cc:227-228)"
    );
    assert!(
        near(metrics.wrap_width_points(SCREEN_WIDTH_POINTS), TIP_MAXWIDTH),
        "wrap_width is `min_ii(TIP_MAXWIDTH * UI_SCALE_FAC, win_size[0] - pad_x)` with TIP_MAXWIDTH 600 \
         (interface_region_tooltip.cc:91, 1459)"
    );
    assert!(
        near(metrics.wrap_width_points(300.0), 300.0 - metrics.padding_x_span_points),
        "a window narrower than TIP_MAXWIDTH wraps at `win_size[0] - pad_x` (interface_region_tooltip.cc:1459)"
    );
    assert!(
        near(metrics.pointer_offset_points, line * POINTER_OFFSET_SHARE),
        "the tooltip is offset from the pointer by `h * 0.2` (interface_region_tooltip.cc:1521, 1523)"
    );
    assert!(
        near(metrics.popup_margin_points, POPUP_MARGIN_POINTS),
        "UI_POPUP_MARGIN is `UI_SCALE_FAC * 12` (interface_intern.hh:1504)"
    );

    Ok(())
}

#[test]
fn a_tooltip_is_as_wide_as_its_text_plus_one_whole_pad_x() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = moving_tool_tooltip();
    let region = region_of(&spec, &mut atlas);
    let metrics = region.metrics();
    let (content_width, content_height) = region.content_points();
    let (width, height) = region.size_points();

    assert!(
        near(width, content_width + metrics.padding_x_span_points),
        "`BLI_rcti_pad(&rect_i, pad_x * 0.5, pad_y * 0.5)` grows the text rect by a whole pad on each axis \
         (interface_region_tooltip.cc:1636)"
    );
    assert!(
        near(height, content_height + metrics.padding_y_span_points),
        "`BLI_rcti_pad(&rect_i, pad_x * 0.5, pad_y * 0.5)` grows the text rect by a whole pad on each axis \
         (interface_region_tooltip.cc:1636)"
    );

    Ok(())
}

#[test]
fn a_tooltip_hangs_below_its_control_at_the_pointer_s_x() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let control = PointRect::new(400.0, 100.0, 60.0, 20.0);
    let spec = TooltipSpec { pointer_x_points: Some(430.0), ..moving_tool_tooltip() };
    let region = region_of(&spec, &mut atlas);
    let metrics = region.metrics();
    let placed = region.placed_at(&spec, control, screen().point_rect());

    assert!(
        near(placed.x, 430.0 - metrics.pointer_offset_points - metrics.padding_x_span_points),
        "`rect_fl.xmin = init_position[0] - (h * 0.2) - (pad_x * 0.5)` and the pad then grows it by another \
         half pad_x (interface_region_tooltip.cc:1521, 1636)"
    );
    assert!(
        near(placed.y, control.max_y() + 0.5 * metrics.popup_margin_points + metrics.pointer_offset_points),
        "the tooltip starts below the control's edge, `init_position[1] -= UI_POPUP_MARGIN / 2` and then \
         `ymax = init_position[1] - (h * 0.2)` (interface_region_tooltip.cc:1523, 1762-1763)"
    );

    Ok(())
}

#[test]
fn a_tooltip_at_the_screen_edge_is_pulled_back_inside() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let control = PointRect::new(SCREEN_WIDTH_POINTS - 20.0, 40.0, 20.0, 20.0);
    let spec = TooltipSpec { pointer_x_points: Some(SCREEN_WIDTH_POINTS - 4.0), ..moving_tool_tooltip() };
    let region = region_of(&spec, &mut atlas);
    let metrics = region.metrics();
    let placed = region.placed_at(&spec, control, screen().point_rect());

    assert!(
        placed.max_x() <= SCREEN_WIDTH_POINTS - metrics.clamp_pad_x_points + 0.01,
        "`rect_clamp.xmax = win_size[0] - clamp_pad_x` with `clamp_pad_x = 5 * UI_SCALE_FAC + pad_x * 0.5` \
         (interface_region_tooltip.cc:1619-1626), so the padded box ends 5 points inside the window"
    );
    assert!(
        placed.max_y() <= SCREEN_HEIGHT_POINTS,
        "the tooltip never leaves the window (interface_region_tooltip.cc:1619-1631)"
    );

    Ok(())
}

#[test]
fn the_python_line_is_drawn_in_the_monospace_face() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = moving_tool_tooltip();
    let mut region = region_of(&spec, &mut atlas);
    let drawn = region.laid_out(&mut atlas).draw.items.clone();
    let monospaced: Vec<&str> = drawn
        .iter()
        .filter_map(|drawn_item| match drawn_item {
            DrawItem::StyledText(styled) if styled.face == TextFace::Monospace => Some(styled.run.text.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(
        monospaced,
        vec!["Python: bpy.ops.transform.translate()"],
        "TIP_STYLE_MONO draws with `blf_mono_font`, and only the Python line is mono here \
         (interface_region_tooltip.cc:265-278, 1292-1298)"
    );

    Ok(())
}

#[test]
fn a_tooltip_opens_without_closing_the_menu_under_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let anchor = SpecRect { x: 400.0, y: 100.0, width: 60.0, height: 20.0 };

    stack.open(spec_for(PopupContent::Tooltip(moving_tool_tooltip()), anchor), &mut atlas)?;

    let opened = stack.popups().first().ok_or("no tooltip")?;

    assert_eq!(opened.kind, "tooltip");
    assert!(!opened.rules.modal, "a tooltip is not modal: it takes no input and replaces no popup");
    assert!(
        opened.rules.any_input_closes,
        "the reference removes the tooltip on a press, a wheel, the middle button and a pan \
         (interface_handlers.cc:10516-10520)"
    );

    Ok(())
}

#[test]
fn a_shown_tooltip_stays_put_until_the_pointer_leaves_the_control() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let anchor = SpecRect { x: 400.0, y: 100.0, width: 60.0, height: 20.0 };

    let (opened, _) = stack.open(spec_for(PopupContent::Tooltip(moving_tool_tooltip()), anchor), &mut atlas)?;
    let nudged = stack.respond(&moved(431.0, 111.0), 0.1, &mut atlas);
    let further_inside = stack.respond(&moved(455.0, 118.0), 0.2, &mut atlas);
    let left = stack.respond(&moved(500.0, 300.0), 0.3, &mut atlas);

    assert!(
        nudged.closed.is_empty(),
        "motion within U.drag_threshold_mouse of the resting point changes nothing \
         (interface_handlers.cc:10481-10485, DNA_userdef_types.h:1211)"
    );
    assert!(
        further_inside.closed.is_empty(),
        "with the tooltip showing the reference resets it only for a tall label, so motion that stays \
         inside the control neither moves nor closes it (interface_handlers.cc:10470-10479)"
    );
    assert_eq!(
        left.closed,
        vec![opened],
        "a move outside the control's rect exits the button, and button_activate_exit clears the tooltip \
         (interface_handlers.cc:10443-10462, 9811-9814)"
    );
    assert_eq!(
        stack.settled_tooltip_pass(0.4),
        None,
        "with nothing rested on, no pass is due (interface_handlers.cc:9324-9332)"
    );

    Ok(())
}

#[test]
fn a_tooltip_the_reference_would_not_arm_never_reaches_the_stack() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let anchor = SpecRect { x: 400.0, y: 100.0, width: 60.0, height: 20.0 };
    let empty = TooltipSpec { control_id: "view3d.region.background".to_owned(), ..TooltipSpec::default() };

    assert!(
        matches!(
            stack.open(spec_for(PopupContent::Tooltip(empty), anchor), &mut atlas),
            Err(PopupError::NothingToShow)
        ),
        "a control with no field returns nullptr from the reference's tooltip init, so no region is created \
         (interface_region_tooltip.cc:1411, 1695-1718)"
    );

    stack.note_showing_tooltips(false);

    assert!(
        matches!(
            stack.open(spec_for(PopupContent::Tooltip(moving_tool_tooltip()), anchor), &mut atlas),
            Err(PopupError::TooltipSuppressed)
        ),
        "with `U.flag & USER_TOOLTIPS` off and no force the reference arms no timer at all \
         (interface_handlers.cc:9352)"
    );
    assert!(stack.is_empty(), "nothing was opened");

    Ok(())
}
