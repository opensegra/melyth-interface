use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::{REFERENCE_DEFAULT_TEXT_POINTS, reference_scale_roots};
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, TextEditing, WidgetKind, WidgetStates};
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::header_strip::{
    EDGE_INSET_POINTS, HEADER_HEIGHT_POINTS, HeaderItem, HeaderShown, HeaderStrip, ITEM_GAP_POINTS, LaidOutHeader,
    SEPARATOR_WIDTH_POINTS, apply_widget_states, lay_out_header, offered_choice,
};
use melyth_interface::layout::header_widget::{HeaderControl, NumberFace, NumberFill};
use melyth_interface::layout::interface_metrics::{InterfaceMetrics, SeparatorPlacement};
use melyth_interface::layout::widget_identity::widget_id_of;
use melyth_interface_draw::draw_list::{DrawItem, RoundBox, TextRun};
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

const TEXT_MARGIN_UNITS: f32 = 0.4;
const SPACER_WIDTH_UNITS: f32 = 0.3;
const SPACER_PAD_POINTS: f32 = 8.0;
const MIRROR_SCALE_X: f32 = 0.6;
const OPERATOR_TEXT_UNITS: f32 = 1.5;
const PULLDOWN_TEXT_UNITS: f32 = 0.75;
const POPOVER_TEXT_UNITS: f32 = 1.25;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

fn system_atlas() -> GlyphAtlas {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

    GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
}

fn mode_options() -> Vec<ChoiceOption> {
    vec![offered_choice("view", "View", Some("IMAGE")), offered_choice("paint", "Paint", Some("BRUSH"))]
}

#[test]
fn each_header_is_cleared_with_its_own_space_s_header_colour_and_nothing_else() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Button(HeaderControl::new("render", "Render").labelled("Render"))];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);

    for space in [SpaceKind::View3d, SpaceKind::Outliner, SpaceKind::Properties, SpaceKind::Node] {
        let laid = lay_out_header(bar, &items, HeaderShown::in_space(space), &theme, &mut atlas);
        let backdrop = laid.draw.items.iter().find_map(|drawn| match drawn {
            DrawItem::RoundBox(box_item) if box_item.rect == bar => Some(box_item.fill_top),
            _ => None,
        });
        let header = space_colours(space).header;

        assert_eq!(
            backdrop,
            Some(Rgba { alpha: 1.0, ..header }),
            "ED_region_header_draw clears the region with TH_HEADER, and a header that does not overlap takes \
             frame_buffer_clear's three bytes at full alpha"
        );
        assert!(
            !laid.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Line(line) if line.from.y == line.to.y)),
            "the reference draws no rule under a header"
        );
    }

    let outliner = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::Outliner), &theme, &mut atlas);
    let view_3d = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

    assert_ne!(
        outliner.draw.items.first(),
        view_3d.draw.items.first(),
        "space_outliner's header is 282828 where space_view3d's is 303030"
    );
}

#[test]
fn a_choice_row_hits_one_target_per_option() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Choice {
        control: HeaderControl::new("uv_select_mode", "UV select mode"),
        options: mode_options(),
        current: "paint".to_owned(),
        hovered_option: Some(0),
    }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let elements: Vec<Option<u8>> = laid
        .targets
        .iter()
        .map(|target| match &target.action {
            HitAction::SetProperty { element, .. } => *element,
            _ => None,
        })
        .collect();

    assert_eq!(laid.targets.len(), 2);
    assert_eq!(elements, [Some(0), Some(1)]);
    assert!(laid.targets[1].rect.x > laid.targets[0].rect.x);
    assert_eq!(laid.targets[0].control_id, "uv_select_mode");
}

#[test]
fn two_stretches_centre_the_middle_group() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Button(HeaderControl::new("left", "Left").labelled("Left")),
        HeaderItem::Flexible,
        HeaderItem::Button(HeaderControl::new("middle", "Middle").labelled("Middle")),
        HeaderItem::Flexible,
        HeaderItem::Button(HeaderControl::new("right", "Right").labelled("Right")),
    ];
    let bar = PointRect::new(0.0, 0.0, 600.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let middle = laid.targets[1].rect;
    let right = laid.targets[2].rect;
    let spacer_width = SPACER_WIDTH_UNITS * theme.widget_unit_points;
    let pad = (SPACER_PAD_POINTS * reference_scale_roots().ui_scale_factor).trunc();
    let middle_centre_x = 0.5 * bar.width - 0.5 * spacer_width - pad;
    let centred = middle.x + 0.5 * middle.width;

    assert!(!laid.scrolls());
    assert!((centred - middle_centre_x).abs() <= 0.5, "the middle group sat at {centred} against {middle_centre_x}");
    assert_eq!(right.x, bar.width - right.width - pad);
}

#[test]
fn a_number_item_draws_its_label_and_value_and_hits_one_number_target() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Number {
        control: HeaderControl::new("scene.frame_start", "Start Frame").labelled("Start").sized(80.0),
        value_text: "24".to_owned(),
        editing: None,
    }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let drawn: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(laid.targets.len(), 1);
    assert_eq!(laid.targets[0].kind, WidgetKind::Number);
    assert_eq!(laid.targets[0].rect.width, 80.0);
    assert_eq!(drawn, ["24".to_owned(), "Start".to_owned()]);
}

#[test]
fn an_edited_number_draws_the_typed_text_in_place_of_its_value() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let mut items = vec![HeaderItem::Number {
        control: HeaderControl::new("scene.frame_current", "Current Frame").sized(60.0),
        value_text: "24".to_owned(),
        editing: None,
    }];
    let states = WidgetStates {
        hovered: None,
        pressed: None,
        dragging: None,
        landing: None,
        editing: TextEditing {
            widget: Some(widget_id_of("scene.frame_current")),
            text: "37".to_owned(),
            cursor_chars: 2,
            selection_start_chars: None,
        },
    };

    apply_widget_states(&mut items, &states);

    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let drawn: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(drawn, ["37".to_owned()]);
}

fn text_runs_of(laid: &LaidOutHeader) -> Vec<TextRun> {
    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.clone()),
            _ => None,
        })
        .collect()
}

fn painted_boxes_of(laid: &LaidOutHeader) -> Vec<RoundBox> {
    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(boxed) => Some(boxed.clone()),
            _ => None,
        })
        .collect()
}

fn round_boxes_of(laid: &LaidOutHeader) -> Vec<PointRect> {
    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(boxed) => Some(boxed.rect),
            _ => None,
        })
        .collect()
}

fn editing_text(control_id: &str, text: &str, cursor_chars: usize, anchor: Option<usize>) -> WidgetStates {
    WidgetStates {
        hovered: None,
        pressed: None,
        dragging: None,
        landing: None,
        editing: TextEditing {
            widget: Some(widget_id_of(control_id)),
            text: text.to_owned(),
            cursor_chars,
            selection_start_chars: anchor,
        },
    }
}

#[test]
fn a_slider_number_paints_the_share_of_its_width_its_value_fills() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Number {
        control: HeaderControl::new("brush.strength", "Strength")
            .labelled("Strength")
            .sized(100.0)
            .filled(NumberFill { face: NumberFace::Slider, fraction: 0.5 }),
        value_text: "0.500".to_owned(),
        editing: None,
    }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let field = laid.targets[0].rect;
    let filled = round_boxes_of(&laid)
        .into_iter()
        .find(|rect| rect.x == field.x && rect.height == field.height && rect.width < field.width);

    assert_eq!(laid.targets[0].kind, WidgetKind::Slider);
    assert_eq!(filled.map(|rect| rect.width), Some(50.0));
}

#[test]
fn a_number_with_no_fill_paints_no_bar() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Number {
        control: HeaderControl::new("scene.frame_current", "Current Frame").sized(100.0),
        value_text: "24".to_owned(),
        editing: None,
    }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let field = laid.targets[0].rect;
    let narrower = round_boxes_of(&laid).into_iter().any(|rect| rect.x == field.x && rect.width < field.width);

    assert_eq!(laid.targets[0].kind, WidgetKind::Number);
    assert!(!narrower, "a number field with no fill painted a bar");
}

#[test]
fn a_selection_in_an_edited_number_paints_a_highlight_behind_the_typed_text() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let number = |control_id: &str| {
        vec![HeaderItem::Number {
            control: HeaderControl::new(control_id, "Current Frame").sized(100.0),
            value_text: "24".to_owned(),
            editing: None,
        }]
    };
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid_with = |anchor: Option<usize>, atlas: &mut GlyphAtlas| {
        let mut items = number("scene.frame_current");

        apply_widget_states(&mut items, &editing_text("scene.frame_current", "370", 3, anchor));

        lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, atlas)
    };
    let selected = laid_with(Some(0), &mut atlas);
    let plain = laid_with(None, &mut atlas);
    let field = selected.targets[0].rect;
    let highlight =
        round_boxes_of(&selected).into_iter().find(|rect| rect.height == field.height - 4.0 && rect.width > 0.0);

    assert!(highlight.is_some(), "the selected characters were not highlighted");
    assert!(!round_boxes_of(&plain).into_iter().any(|rect| rect.height == field.height - 4.0));
}

#[test]
fn a_swatch_paints_its_colour_and_hits_one_target() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let colour = Rgba::new(0.25, 0.5, 0.75, 1.0);
    let items = vec![HeaderItem::Swatch { control: HeaderControl::new("brush.colour", "Colour").sized(48.0), colour }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let filled = laid.draw.items.iter().any(|drawn| match drawn {
        DrawItem::RoundBox(boxed) => boxed.fill_top == colour && boxed.rect.width == 48.0,
        _ => false,
    });

    assert_eq!(laid.targets.len(), 1);
    assert_eq!(laid.targets[0].kind, WidgetKind::Colour);
    assert!(filled, "the swatch did not paint its colour");
}

#[test]
fn a_mark_paints_its_label_and_answers_no_pointer() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Mark(HeaderControl::new("viewport.tool_settings.readout", "").labelled("D: 1.5").flat()),
        HeaderItem::Button(HeaderControl::new("after", "After").labelled("After")),
    ];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let drawn: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(drawn, ["D: 1.5".to_owned(), "After".to_owned()]);
    assert_eq!(laid.targets.len(), 1);
    assert_eq!(laid.targets[0].control_id, "after");
}

#[test]
fn the_strip_s_spacings_are_the_reference_s_measured_numbers() {
    let metrics = InterfaceMetrics::from_scale_roots(reference_scale_roots(), REFERENCE_DEFAULT_TEXT_POINTS);

    assert_eq!(ITEM_GAP_POINTS, metrics.template_space);
    assert_eq!(SEPARATOR_WIDTH_POINTS, metrics.separator_points(SeparatorPlacement::Panel, 1.0));
    assert_eq!(EDGE_INSET_POINTS, TEXT_MARGIN_UNITS * metrics.unit);
    assert_eq!(HEADER_HEIGHT_POINTS, metrics.unit + 6.0 * metrics.scale_roots.ui_scale_factor);
}

#[test]
fn a_header_pulldown_pads_by_three_quarters_of_a_unit_and_a_chevroned_popover_by_the_compact_pad() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Menu(HeaderControl::new("one", "One").labelled("Render").with_arrow()),
        HeaderItem::Menu(HeaderControl::new("two", "Two").labelled("Render")),
    ];
    let bar = PointRect::new(0.0, 0.0, 400.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let text_width = atlas.measure_width_points("Render", theme.text_size_points).trunc();
    let popover = text_width + (POPOVER_TEXT_UNITS * theme.widget_unit_points).ceil();
    let pulldown = text_width + (PULLDOWN_TEXT_UNITS * theme.widget_unit_points).ceil();

    assert_eq!(
        laid.targets[0].rect.width, popover,
        "item_menu() leaves text_pad_compact in place for a header popover with no icon, so its width is the text \
         plus ceil(1.25 * UI_UNIT_X), while only a chevron-less pulldown drops to 0.75 \
         (melyth/source/melyth/editors/interface/interface_layout.cc:415, :2965-2976)"
    );
    assert_eq!(laid.targets[1].rect.width, pulldown);
    assert!(popover > pulldown, "the popover pad is the wider of the two");
    assert_eq!(laid.targets[0].rect.x, EDGE_INSET_POINTS);
    assert_eq!(laid.targets[1].rect.x, EDGE_INSET_POINTS + popover + ITEM_GAP_POINTS);
}

#[test]
fn a_chevroned_label_is_clipped_to_its_button_and_fits_inside_the_compact_pad() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let unit = theme.widget_unit_points;
    let orientation = HeaderControl::new("orientation", "Orientation").labelled("Global").with_arrow();
    let items = vec![HeaderItem::Menu(orientation)];
    let bar = PointRect::new(0.0, 0.0, 400.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let button = laid.targets[0].rect;
    let text = text_runs_of(&laid).into_iter().find(|run| run.text == "Global").expect("the label was not drawn");
    let clip = text.clip.expect("the label was drawn with no clip rectangle");
    let chevron_room = (6.0 * button.height) / 10.0;
    let drawn_width = atlas.measure_width_points("Global", theme.text_size_points);

    assert_eq!(
        clip.max_x(),
        button.max_x() - chevron_room,
        "widget_menubut() takes (6 * height) / 10 off xmax before the text is drawn, so the label is clipped to \
         what is left of the button (melyth/source/melyth/editors/interface/interface_widgets.cc:4185-4186)"
    );
    assert!(clip.x >= button.x, "and the label is clipped to its own button, not to the whole bar");
    assert!(
        text.baseline_origin.x + drawn_width <= clip.max_x(),
        "the compact pad of 1.25 units covers the 0.4-unit text margin and the 0.6-height chevron room, so \
         \"Global\" fits inside the clip (interface_layout.cc:415, interface_widgets.cc:4185-4186)"
    );
    assert!(
        (POPOVER_TEXT_UNITS * unit).ceil() >= TEXT_MARGIN_UNITS * unit + chevron_room,
        "ceil(1.25 * {unit}) must cover 0.4 * {unit} of text margin plus {chevron_room} of chevron room"
    );
}

#[test]
fn a_chevroned_popover_always_paints_the_menu_box_while_a_pulldown_paints_none_until_hovered() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Menu(HeaderControl::new("popover", "Popover").labelled("Global").flat().with_arrow()),
        HeaderItem::Menu(HeaderControl::new("pulldown", "Pulldown").labelled("View").flat()),
    ];
    let bar = PointRect::new(0.0, 0.0, 400.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let hovered = lay_out_header(
        bar,
        &items,
        HeaderShown { scrolled_points: 0.0, hovered: Some("pulldown"), space: SpaceKind::View3d },
        &theme,
        &mut atlas,
    );
    let popover_rect = laid.targets[0].rect;
    let pulldown_rect = laid.targets[1].rect;
    let box_at = |laid: &LaidOutHeader, rect: PointRect| {
        painted_boxes_of(laid).into_iter().find(|boxed| boxed.rect.x == rect.x && boxed.rect.width == rect.width)
    };
    let popover_box = box_at(&laid, popover_rect).expect("the chevroned popover painted no box");

    assert_eq!(
        popover_box.outline, theme.menu.outline,
        "a header popover is a Menu button drawn by widget_menubut(), whose widget_init() leaves draw_inner and \
         draw_outline on, so it always shows wcol_menu.outline 0x3d3d3dff \
         (melyth/source/melyth/editors/interface/interface_widgets.cc:597-611, :4159-4187, :5311-5315; \
         melyth/release/datafiles/userdef/userdef_default_theme.c:132-141)"
    );
    assert_eq!(popover_box.fill_top, theme.menu.inner, "and wcol_menu.inner 0x282828ff behind it");
    assert!(popover_box.emboss.is_some(), "and the emboss line, since the outline is not transparent");
    assert!(
        box_at(&laid, pulldown_rect).is_none(),
        "while widget_pulldownbut() paints nothing at all over an opaque region background until the button is \
         hovered (interface_widgets.cc:4768-4797)"
    );

    let lit = box_at(&hovered, pulldown_rect).expect("the hovered pulldown painted no box");

    assert_eq!(
        lit.fill_top, theme.pulldown.inner_selected,
        "a hovered pulldown copies wcol_pulldown.inner_sel 0xffffff1a into inner \
         (interface_widgets.cc:4781-4784; userdef_default_theme.c:142-151)"
    );
    assert_eq!(
        lit.outline, theme.pulldown.outline_selected,
        "and keeps wcol_pulldown's own transparent outline, so no border is drawn around a header menu"
    );
    assert_eq!(lit.outline.alpha, 0.0, "wcol_pulldown.outline_sel is 0x3d3d3d00");
    assert!(lit.emboss.is_none(), "widgetbase_draw() skips the emboss when the outline is fully transparent");
}

#[test]
fn a_menu_button_draws_the_reference_s_chevron_and_a_plain_button_draws_none() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let chevroned = vec![HeaderItem::Menu(HeaderControl::new("one", "One").labelled("View").with_arrow())];
    let plain = vec![HeaderItem::Menu(HeaderControl::new("one", "One").labelled("View"))];
    let bar = PointRect::new(0.0, 0.0, 400.0, HEADER_HEIGHT_POINTS);
    let chevrons_of = |items: &[HeaderItem], atlas: &mut GlyphAtlas| {
        lay_out_header(bar, items, HeaderShown::in_space(SpaceKind::View3d), &theme, atlas)
            .draw
            .items
            .iter()
            .filter(|drawn| matches!(drawn, DrawItem::MenuChevron(_)))
            .count()
    };

    assert_eq!(chevrons_of(&chevroned, &mut atlas), 1, "one ROUNDBOX_TRIA_MENU chevron per menu button");
    assert_eq!(chevrons_of(&plain, &mut atlas), 0);
}

#[test]
fn an_icon_only_header_button_is_one_unit_wide() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![HeaderItem::Button(HeaderControl::new("snap", "Snap").with_icon("SNAP_ON").with_arrow())];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

    assert_eq!(laid.targets[0].rect.width, theme.widget_unit_points);
}

#[test]
fn each_item_family_takes_the_reference_s_pad_on_the_widget_unit() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let unit = theme.widget_unit_points;
    let items = vec![
        HeaderItem::Menu(HeaderControl::new("view", "View").labelled("View").with_arrow()),
        HeaderItem::Button(HeaderControl::new("apply", "Apply").labelled("View")),
        HeaderItem::Mark(HeaderControl::new("readout", "").labelled("View").flat()),
        HeaderItem::Button(HeaderControl::new("snap", "Snap").with_icon("SNAP_ON")),
        HeaderItem::Menu(HeaderControl::new("overlays", "Overlays").with_icon("OVERLAY").with_arrow()),
        HeaderItem::Menu(HeaderControl::new("shading", "Shading").labelled("View").with_icon("SHADING").with_arrow()),
    ];
    let bar = PointRect::new(0.0, 0.0, 600.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let text = atlas.measure_width_points("View", theme.text_size_points).trunc();
    let widths: Vec<f32> = laid.targets.iter().map(|target| target.rect.width).collect();
    let mark_width = laid.targets[2].rect.x - (laid.targets[1].rect.max_x() + 2.0 * ITEM_GAP_POINTS);

    assert_eq!(laid.targets.len(), 5, "a label answers no pointer, so it keeps no hit target");
    assert_eq!(widths[0], text + (POPOVER_TEXT_UNITS * unit).ceil());
    assert_eq!(widths[1], text + (OPERATOR_TEXT_UNITS * unit).ceil());
    assert_eq!(mark_width, text + (0.25 * unit).ceil());
    assert_eq!(widths[2], unit);
    assert_eq!(widths[3], 1.6 * unit);
    assert_eq!(widths[4], text + (2.2 * unit).ceil());
}

#[test]
fn a_number_field_is_as_wide_as_its_name_and_one_pad_whatever_its_value_reads() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let number = |value_text: &str| {
        vec![HeaderItem::Number {
            control: HeaderControl::new("scene.frame_current", "Current Frame").labelled("Frame"),
            value_text: value_text.to_owned(),
            editing: None,
        }]
    };
    let bar = PointRect::new(0.0, 0.0, 600.0, HEADER_HEIGHT_POINTS);
    let short = lay_out_header(bar, &number("1"), HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let long = lay_out_header(bar, &number("1048574"), HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let name = atlas.measure_width_points("Frame", theme.text_size_points).trunc();

    assert_eq!(short.targets[0].rect.width, name + (1.5 * theme.widget_unit_points).ceil());
    assert_eq!(long.targets[0].rect.width, short.targets[0].rect.width);
}

#[test]
fn a_spacer_keeps_three_tenths_of_a_unit_when_there_is_no_spare_room() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Button(HeaderControl::new("left", "Left").labelled("Left").sized(200.0)),
        HeaderItem::Flexible,
        HeaderItem::Button(HeaderControl::new("right", "Right").labelled("Right").sized(200.0)),
    ];
    let bar = PointRect::new(0.0, 0.0, 420.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let left = laid.targets[0].rect;
    let right = laid.targets[1].rect;

    assert_eq!(right.x - left.max_x(), 2.0 * ITEM_GAP_POINTS + SPACER_WIDTH_UNITS * theme.widget_unit_points);
}

#[test]
fn the_middle_group_lands_in_the_same_place_whatever_the_side_groups_weigh() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let strip = |left_width: f32, right_width: f32| {
        vec![
            HeaderItem::Button(HeaderControl::new("left", "Left").labelled("Left").sized(left_width)),
            HeaderItem::Flexible,
            HeaderItem::Button(HeaderControl::new("middle", "Middle").labelled("Middle").sized(60.0)),
            HeaderItem::Flexible,
            HeaderItem::Button(HeaderControl::new("right", "Right").labelled("Right").sized(right_width)),
        ]
    };
    let bar = PointRect::new(0.0, 0.0, 600.0, HEADER_HEIGHT_POINTS);
    let middle_x = |items: &[HeaderItem], atlas: &mut GlyphAtlas| {
        lay_out_header(bar, items, HeaderShown::in_space(SpaceKind::View3d), &theme, atlas).targets[1].rect.x
    };
    let even = middle_x(&strip(40.0, 40.0), &mut atlas);
    let heavy_left = middle_x(&strip(160.0, 40.0), &mut atlas);
    let heavy_right = middle_x(&strip(40.0, 160.0), &mut atlas);

    assert_eq!(even, heavy_left);
    assert_eq!(even, heavy_right);
    assert!((even + 30.0 - 0.5 * bar.width).abs() < 16.0, "the middle group sat at {even}");
}

#[test]
fn an_item_scrolled_half_out_answers_only_inside_the_bar() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Button(HeaderControl::new("first", "First").labelled("First").sized(120.0)),
        HeaderItem::Button(HeaderControl::new("second", "Second").labelled("Second").sized(120.0)),
        HeaderItem::Button(HeaderControl::new("third", "Third").labelled("Third").sized(120.0)),
    ];
    let bar = PointRect::new(0.0, 0.0, 200.0, HEADER_HEIGHT_POINTS);
    let shown = HeaderShown { scrolled_points: 100.0, hovered: None, space: SpaceKind::View3d };
    let laid = lay_out_header(bar, &items, shown, &theme, &mut atlas);

    for target in &laid.targets {
        assert!(target.rect.x >= bar.x, "{} answers at {}", target.control_id, target.rect.x);
        assert!(target.rect.max_x() <= bar.max_x(), "{} reaches {}", target.control_id, target.rect.max_x());
    }

    assert_eq!(laid.targets[0].control_id, "first");
    assert_eq!(laid.targets[0].rect.x, 0.0);
    assert!(laid.targets[0].rect.width < 120.0);
}

#[test]
fn a_narrow_header_reports_what_it_hides() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Menu(HeaderControl::new("one", "One").labelled("One").with_arrow()),
        HeaderItem::Menu(HeaderControl::new("two", "Two").labelled("Two").with_arrow()),
    ];
    let laid = lay_out_header(
        PointRect::new(0.0, 0.0, 40.0, HEADER_HEIGHT_POINTS),
        &items,
        HeaderShown::in_space(SpaceKind::View3d),
        &theme,
        &mut atlas,
    );

    assert!(laid.scrolls());
    assert!(laid.hidden_points() > 0.0);
}

#[test]
fn a_separator_is_an_item_in_the_row_with_the_row_s_gap_on_both_sides() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = vec![
        HeaderItem::Button(HeaderControl::new("left", "Left").labelled("Left").sized(60.0)),
        HeaderItem::Separator,
        HeaderItem::Button(HeaderControl::new("right", "Right").labelled("Right").sized(60.0)),
    ];
    let bar = PointRect::new(0.0, 0.0, 400.0, HEADER_HEIGHT_POINTS);
    let laid = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let left = laid.targets[0].rect;
    let right = laid.targets[1].rect;

    assert_eq!(laid.targets.len(), 2, "the reference's separator button answers no pointer, so it keeps no target");
    assert_eq!(
        right.x - left.max_x(),
        SEPARATOR_WIDTH_POINTS + 2.0 * ITEM_GAP_POINTS,
        "the separator is a 6-point button in the row (interface_layout.cc:3453-3456) and the row spaces every item \
         but the last (interface_layout.cc:3944-3950), so two groups parted by one sit 16 points apart"
    );
}

#[test]
fn a_horizontally_scaled_toggle_is_measured_at_the_scaled_unit_and_then_scaled_again() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let unit = reference_scale_roots().widget_unit_points();
    let axis_text_points = atlas.measure_width_points("X", REFERENCE_DEFAULT_TEXT_POINTS);
    let items = vec![HeaderItem::Toggle {
        control: HeaderControl::new("use_mesh_mirror_x", "Mirror").labelled("X").scaled_x(MIRROR_SCALE_X),
        on: false,
    }];
    let plain = vec![HeaderItem::Toggle {
        control: HeaderControl::new("use_mesh_mirror_x", "Mirror").labelled("X"),
        on: false,
    }];
    let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
    let scaled = lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let unscaled = lay_out_header(bar, &plain, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
    let wanted = (axis_text_points.trunc() + (MIRROR_SCALE_X * unit * OPERATOR_TEXT_UNITS).ceil()) * MIRROR_SCALE_X;

    assert!(
        (scaled.targets[0].rect.width - wanted).abs() < 0.01,
        "row_for_mirror sets sub.scale_x = 0.6, so text_icon_width_ex measures at UI_UNIT_X * scale_x and \
         ui_item_scale then multiplies the width by the same 0.6 (scripts/startup/mel_ui/space_view3d.py:159-182, \
         source/melyth/editors/interface/interface_layout.cc:430, :413, :5480-5502, :5520); the strip laid out \
         {} against {wanted}",
        scaled.targets[0].rect.width
    );
    assert!(
        scaled.targets[0].rect.width < unscaled.targets[0].rect.width,
        "and a scaled mirror toggle is narrower than an unscaled one, which is why no axis button is 22 points"
    );
}

fn crowded_items() -> Vec<HeaderItem> {
    (0..24)
        .map(|number| {
            let named = format!("header.button.{number}");

            HeaderItem::Button(
                HeaderControl::new(&named, "An item in a crowded header").labelled(&format!("Item {number}")),
            )
        })
        .collect()
}

#[test]
fn a_header_too_narrow_for_its_items_scrolls_and_one_that_fits_does_not() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = crowded_items();
    let mut narrow = HeaderStrip::default();
    let mut roomy = HeaderStrip::default();

    narrow.laid_out(
        PointRect::new(0.0, 0.0, 240.0, HEADER_HEIGHT_POINTS),
        &items,
        None,
        SpaceKind::View3d,
        &theme,
        &mut atlas,
    );
    roomy.laid_out(
        PointRect::new(0.0, 0.0, 4000.0, HEADER_HEIGHT_POINTS),
        &items,
        None,
        SpaceKind::View3d,
        &theme,
        &mut atlas,
    );

    assert!(narrow.scrolls(), "a header narrower than its items hides some of them");
    assert!(!roomy.scrolls(), "a header with room for every item never scrolls");
    assert!(!roomy.scrolled(-40.0, 0.0), "and a scroll over it moves nothing");
}

fn shows_item(laid: &LaidOutHeader, number: u32) -> bool {
    let named = format!("header.button.{number}");

    laid.targets.iter().any(|target| target.control_id == named)
}

#[test]
fn scrolling_a_header_brings_the_items_it_was_hiding_into_reach() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = crowded_items();
    let bar = PointRect::new(0.0, 0.0, 240.0, HEADER_HEIGHT_POINTS);
    let mut strip = HeaderStrip::default();
    let first = strip.laid_out(bar, &items, None, SpaceKind::View3d, &theme, &mut atlas);

    assert!(shows_item(&first, 0), "a header at rest starts at its first item");
    assert!(!shows_item(&first, 23), "and its last item is out of reach");

    assert!(strip.scrolled(-100_000.0, 0.0), "the strip takes the scroll");

    let scrolled = strip.laid_out(bar, &items, None, SpaceKind::View3d, &theme, &mut atlas);

    assert!(shows_item(&scrolled, 23), "scrolled to the far end, the last item is in reach");
    assert!(!shows_item(&scrolled, 0), "and the first has gone by");
}

#[test]
fn a_header_never_scrolls_past_what_it_hides() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = crowded_items();
    let bar = PointRect::new(0.0, 0.0, 240.0, HEADER_HEIGHT_POINTS);
    let mut strip = HeaderStrip::default();
    let laid = strip.laid_out(bar, &items, None, SpaceKind::View3d, &theme, &mut atlas);

    strip.scrolled(-100_000.0, 0.0);

    assert_eq!(strip.offset_points(), laid.hidden_points(), "the far end is everything it hides, no further");

    strip.scrolled(100_000.0, 0.0);

    assert_eq!(strip.offset_points(), 0.0, "and the near end is the first item");
}

#[test]
fn a_header_that_grows_room_gives_back_what_it_was_scrolled_by() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let items = crowded_items();
    let mut strip = HeaderStrip::default();

    strip.laid_out(
        PointRect::new(0.0, 0.0, 240.0, HEADER_HEIGHT_POINTS),
        &items,
        None,
        SpaceKind::View3d,
        &theme,
        &mut atlas,
    );
    strip.scrolled(-100_000.0, 0.0);

    assert!(strip.offset_points() > 0.0);

    strip.laid_out(
        PointRect::new(0.0, 0.0, 4000.0, HEADER_HEIGHT_POINTS),
        &items,
        None,
        SpaceKind::View3d,
        &theme,
        &mut atlas,
    );

    assert_eq!(strip.offset_points(), 0.0, "a window made wider leaves no item out of reach");
    assert!(!strip.scrolls());
}
