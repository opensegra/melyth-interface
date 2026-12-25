use std::collections::HashMap;
use std::time::Instant;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget, WidgetKind, WidgetStates};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::laid_out_region::LaidOutRegion;
use melyth_interface::layout::panel_reordering::PanelReordering;
use melyth_interface::layout::region_layout::lay_out_region;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::layout::widget_identity::widget_id_of;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::PointRect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_WIDTH_POINTS: f32 = 300.0;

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

fn operator(id: &str, label: &str) -> PanelRow {
    PressedOperation::parsed(id).map_or(PanelRow::Separator, |operation| PanelRow::Operator {
        operation,
        label: label.to_owned(),
        icon: None,
        enabled: true,
    })
}

fn choice_options() -> Vec<ChoiceOption> {
    ["Object", "Edit", "Sculpt"]
        .iter()
        .map(|label| ChoiceOption {
            identifier: label.to_uppercase(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn number_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: 0.0,
        maximum: 10.0,
        step: 0.1,
        precision: 3,
        unit: Some("m".to_owned()),
        soft_range: None,
    }
}

fn small_region() -> RegionLayout {
    let delta_panel = PanelLayout {
        id: "object_delta".to_owned(),
        title: "Delta".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: vec![
            property("object.delta", "Delta", number_control()),
            property("object.pivot", "Pivot", PropertyControl::Choice { options: choice_options(), expanded: true }),
        ],
        children: Vec::new(),
    };
    let transform_panel = PanelLayout {
        id: "object_transform".to_owned(),
        title: "Transform".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: vec![
            property("object.visible", "Visible", PropertyControl::Toggle),
            property("object.scale", "Scale", number_control()),
            property("object.mode", "Mode", PropertyControl::Choice { options: choice_options(), expanded: false }),
            PanelRow::Row {
                children: vec![operator("object.transform_apply", "Apply"), operator("object.parent_clear", "Clear")],
                aligned: true,
            },
        ],
        children: vec![delta_panel],
    };
    let relations_panel = PanelLayout {
        id: "object_relations".to_owned(),
        title: "Relations".to_owned(),
        closed: true,
        hides_header: false,
        header: Vec::new(),
        body: vec![property("relations.parent", "Parent", PropertyControl::Text)],
        children: Vec::new(),
    };

    RegionLayout { panels: vec![transform_panel, relations_panel].into(), property_split: true }
}

fn shown_values() -> HashMap<String, ShownValue> {
    HashMap::from([
        ("object.visible".to_owned(), ShownValue::Flag(true)),
        ("object.scale".to_owned(), ShownValue::Real(1.5)),
        ("object.delta".to_owned(), ShownValue::Real(0.0)),
        ("object.mode".to_owned(), ShownValue::Choice("EDIT".to_owned())),
        ("object.pivot".to_owned(), ShownValue::Choice("SCULPT".to_owned())),
        ("relations.parent".to_owned(), ShownValue::Text("Cube".to_owned())),
    ])
}

fn tall_view() -> RegionView {
    RegionView { width_points: REGION_WIDTH_POINTS, height_points: 2000.0, scroll_y_points: 0.0 }
}

fn lay_out_small_region(atlas: &mut GlyphAtlas, states: &WidgetStates, view: &RegionView) -> LaidOutRegion {
    lay_out_region(&small_region(), &shown_values(), states, &default_theme(), view, atlas, PanelReordering::ByGrip)
}

fn rects_overlap(first: &PointRect, second: &PointRect) -> bool {
    first.x < second.max_x() && second.x < first.max_x() && first.y < second.max_y() && second.y < first.max_y()
}

fn targets_named<'hits>(laid_out: &'hits LaidOutRegion, control_id: &str) -> Vec<&'hits HitTarget> {
    laid_out.hits.targets.iter().filter(|target| target.control_id == control_id).collect()
}

#[test]
fn only_a_column_that_can_be_reordered_draws_a_grip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let states = WidgetStates::default();
    let mut grips = |reordering| {
        let laid_out = lay_out_region(
            &small_region(),
            &shown_values(),
            &states,
            &default_theme(),
            &tall_view(),
            &mut atlas,
            reordering,
        );

        laid_out.hits.targets.iter().filter(|target| matches!(target.action, HitAction::DragArea { .. })).count()
    };

    assert!(grips(PanelReordering::ByGrip) > 0);
    assert_eq!(grips(PanelReordering::Fixed), 0);

    Ok(())
}

#[test]
fn hit_rects_never_overlap() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let targets = &laid_out.hits.targets;

    for (index, first) in targets.iter().enumerate() {
        for second in &targets[index + 1..] {
            assert!(
                !rects_overlap(&first.rect, &second.rect),
                "{} {:?} overlaps {} {:?}",
                first.control_id,
                first.rect,
                second.control_id,
                second.rect
            );
        }
    }

    Ok(())
}

#[test]
fn panels_stack_in_order_with_reference_heights() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let header_tops: Vec<(String, f32, f32)> = laid_out
        .hits
        .targets
        .iter()
        .filter(|target| target.kind == WidgetKind::PanelHeader)
        .map(|target| (target.control_id.clone(), target.rect.y, target.rect.height))
        .collect();

    assert_eq!(
        header_tops,
        vec![
            ("object_transform".to_owned(), 0.0, 25.0),
            ("object_delta".to_owned(), 136.0, 25.0),
            ("object_relations".to_owned(), 224.0, 25.0),
        ]
    );
    assert_eq!(laid_out.content_height_points, 251.0);

    let visible = &targets_named(&laid_out, "object.visible")[0].rect;

    assert_eq!(visible.y, 25.0 + 8.0);

    let mode = &targets_named(&laid_out, "object.mode")[0].rect;

    assert_eq!(mode.y, visible.y + 2.0 * (20.0 + 5.0));

    Ok(())
}

#[test]
fn property_split_puts_values_after_a_forty_percent_label_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let body_x = 8.0 + 8.0;
    let body_width = REGION_WIDTH_POINTS - 16.0 - 16.0;
    let label_width = ((body_width - 8.0) * 0.4_f32).floor();
    let scale = &targets_named(&laid_out, "object.scale")[0].rect;

    assert_eq!(scale.x, body_x + label_width + 8.0);
    assert_eq!(scale.max_x(), body_x + body_width);

    let label_run = laid_out.draw.items.iter().find_map(|draw_item| match draw_item {
        DrawItem::Text(run) if run.text == "Scale" => Some(run),
        _ => None,
    });
    let label_run = label_run.ok_or("the split label was not drawn")?;

    assert!(label_run.baseline_origin.x < body_x + label_width);

    let label_end = label_run.baseline_origin.x + atlas.measure_width_points("Scale", 11.0);

    assert!((label_end - (body_x + label_width - 1.0)).abs() < 0.5);

    Ok(())
}

#[test]
fn closed_panel_shows_only_its_header() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());

    assert!(targets_named(&laid_out, "relations.parent").is_empty());
    assert_eq!(targets_named(&laid_out, "object_relations").len(), 1);

    let reaches_below_header = laid_out.draw.items.iter().any(|draw_item| match draw_item {
        DrawItem::RoundBox(round_box) => round_box.rect.max_y() > 224.0 + 25.0 + 0.01,
        DrawItem::Text(run) => run.baseline_origin.y > 224.0 + 25.0,
        _ => false,
    });

    assert!(!reaches_below_header);

    Ok(())
}

#[test]
fn expanded_choice_and_aligned_row_report_elements_and_joined_corners() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let option_elements: Vec<Option<u8>> = targets_named(&laid_out, "object.pivot")
        .iter()
        .map(|target| match &target.action {
            HitAction::SetProperty { element, .. } => *element,
            _ => None,
        })
        .collect();

    assert_eq!(option_elements, vec![Some(0), Some(1), Some(2)]);

    let apply = &targets_named(&laid_out, "object.transform_apply")[0].rect;
    let clear = &targets_named(&laid_out, "object.parent_clear")[0].rect;

    assert_eq!(apply.max_x(), clear.x);

    let operator_corners: Vec<u8> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(round_box)
                if round_box.rect.y.round() == apply.y.round() && round_box.rect.height == 20.0 =>
            {
                Some(round_box.corners.0)
            }
            _ => None,
        })
        .collect();

    assert_eq!(operator_corners, vec![9, 6]);

    Ok(())
}

#[test]
fn widget_ids_survive_a_relayout_with_new_states() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let first = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let hovered_states = WidgetStates { hovered: Some(widget_id_of("object.scale")), ..WidgetStates::default() };
    let second = lay_out_small_region(&mut atlas, &hovered_states, &tall_view());
    let identities = |laid_out: &LaidOutRegion| -> Vec<(String, u32)> {
        laid_out.hits.targets.iter().map(|target| (target.control_id.clone(), target.widget.0)).collect()
    };

    assert_eq!(identities(&first), identities(&second));
    assert_ne!(first.draw, second.draw);
    assert_eq!(targets_named(&first, "object.scale")[0].widget, widget_id_of("object.scale"));

    Ok(())
}

#[test]
fn scrolling_moves_targets_and_culls_hidden_ones() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let short_view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 60.0, scroll_y_points: 100.0 };
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &short_view);

    assert_eq!(laid_out.content_height_points, 251.0);
    assert!(targets_named(&laid_out, "object.visible").is_empty());

    let delta_header = &targets_named(&laid_out, "object_delta")[0].rect;

    assert_eq!(delta_header.y, 136.0 - 100.0);
    assert!(matches!(laid_out.draw.items.first(), Some(DrawItem::ClipPush(_))));
    assert!(matches!(laid_out.draw.items.last(), Some(DrawItem::ClipPop)));

    Ok(())
}

fn large_properties_tab() -> (RegionLayout, HashMap<String, ShownValue>) {
    let mut values = HashMap::new();
    let panels: Vec<_> = (0..15)
        .map(|panel_index| {
            let body = (0..10)
                .map(|control_index| {
                    let path = format!("panel{panel_index}.control{control_index}");
                    let control = match control_index % 5 {
                        0 => PropertyControl::Toggle,
                        1 => number_control(),
                        2 => PropertyControl::Choice { options: choice_options(), expanded: control_index % 2 == 0 },
                        3 => PropertyControl::Vector {
                            length: 3,
                            minimum: -10.0,
                            maximum: 10.0,
                            precision: 2,
                            unit: None,
                        },
                        _ => PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: 3, unit: None },
                    };
                    let shown = match control_index % 5 {
                        0 => ShownValue::Flag(control_index % 2 == 0),
                        2 => ShownValue::Choice("EDIT".to_owned()),
                        3 => ShownValue::Reals(vec![1.0, 2.0, 3.0]),
                        _ => ShownValue::Real(0.5),
                    };

                    values.insert(path.clone(), shown);

                    property(&path, &format!("Setting {control_index}"), control)
                })
                .collect();
            PanelLayout {
                id: format!("panel{panel_index}"),
                title: format!("Panel {panel_index}"),
                closed: false,
                hides_header: false,
                header: Vec::new(),
                body,
                children: Vec::new(),
            }
        })
        .collect();

    (RegionLayout { panels: panels.into(), property_split: true }, values)
}

#[test]
fn prints_the_time_of_a_fifteen_panel_tab() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (layout, values) = large_properties_tab();
    let theme = default_theme();
    let states = WidgetStates::default();
    let view = RegionView { width_points: 320.0, height_points: 4000.0, scroll_y_points: 0.0 };
    let repeat_count = 50;

    let warm = lay_out_region(&layout, &values, &states, &theme, &view, &mut atlas, PanelReordering::ByGrip);
    let started = Instant::now();

    for _ in 0..repeat_count {
        let laid_out = lay_out_region(&layout, &values, &states, &theme, &view, &mut atlas, PanelReordering::ByGrip);
        assert_eq!(laid_out.hits.targets.len(), warm.hits.targets.len());
    }

    let average_micros = started.elapsed().as_secs_f64() * 1.0e6 / f64::from(repeat_count);

    println!(
        "fifteen-panel tab: {} hit targets, {} draw items, {average_micros:.1} us per layout",
        warm.hits.targets.len(),
        warm.draw.items.len()
    );
    assert!(warm.content_height_points > 0.0);

    Ok(())
}

#[test]
fn an_unfiltered_shown_node_lays_out_like_an_unaligned_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let rows = || {
        vec![
            property("object.visible", "Visible", PropertyControl::Toggle),
            operator("object.transform_apply", "Apply"),
        ]
    };
    let region_with = |body: Vec<PanelRow>| RegionLayout {
        panels: vec![PanelLayout {
            id: "object_shown".to_owned(),
            title: "Shown".to_owned(),
            closed: false,
            hides_header: false,
            header: Vec::new(),
            body,
            children: Vec::new(),
        }]
        .into(),
        property_split: true,
    };
    let shown = region_with(vec![PanelRow::Shown { condition: "object.visible".into(), children: rows() }]);
    let column = region_with(vec![PanelRow::Column { children: rows(), aligned: false, heading: None }]);
    let states = WidgetStates::default();

    let shown_out = lay_out_region(
        &shown,
        &shown_values(),
        &states,
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::ByGrip,
    );
    let column_out = lay_out_region(
        &column,
        &shown_values(),
        &states,
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::ByGrip,
    );
    let rects_of = |laid_out: &LaidOutRegion| -> Vec<PointRect> {
        laid_out.hits.targets.iter().map(|target| target.rect).collect()
    };

    assert_eq!(rects_of(&shown_out), rects_of(&column_out));
    assert_eq!(targets_named(&shown_out, "object.transform_apply").len(), 1);

    Ok(())
}

fn icon_operator(id: &str, icon: &str) -> PanelRow {
    PressedOperation::parsed(id).map_or(PanelRow::Separator, |operation| PanelRow::Operator {
        operation,
        label: String::new(),
        icon: Some(icon.to_owned()),
        enabled: true,
    })
}

fn icon_row_region() -> RegionLayout {
    let lock = PanelRow::Property {
        field: PanelField::of("object.lock".to_owned()),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: Some("DECORATE_UNLOCKED".to_owned()),
        enabled: true,
    };
    let panel = PanelLayout {
        id: "object_lists".to_owned(),
        title: "Lists".to_owned(),
        closed: false,
        hides_header: false,
        header: vec![PanelRow::Separator, icon_operator("popover.presets", "PRESET")],
        body: vec![PanelRow::Row {
            children: vec![
                property("object.scale", "", number_control()),
                PanelRow::Column { children: vec![lock], aligned: true, heading: None },
                PanelRow::Column {
                    children: vec![
                        icon_operator("list.add", "ADD"),
                        PanelRow::Separator,
                        icon_operator("list.remove", "REMOVE"),
                    ],
                    aligned: true,
                    heading: None,
                },
            ],
            aligned: false,
        }],
        children: Vec::new(),
    };

    RegionLayout { panels: vec![panel].into(), property_split: true }
}

#[test]
fn icon_only_buttons_keep_one_unit_and_the_field_takes_the_rest() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let values = HashMap::from([
        ("object.scale".to_owned(), ShownValue::Real(1.0)),
        ("object.lock".to_owned(), ShownValue::Flag(true)),
    ]);
    let laid_out = lay_out_region(
        &icon_row_region(),
        &values,
        &WidgetStates::default(),
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::ByGrip,
    );
    let field = &targets_named(&laid_out, "object.scale")[0].rect;
    let lock = &targets_named(&laid_out, "object.lock")[0].rect;
    let add = &targets_named(&laid_out, "list.add")[0].rect;
    let preset = &targets_named(&laid_out, "popover.presets")[0].rect;
    let header = &targets_named(&laid_out, "object_lists")[0].rect;
    let drawn_lock =
        laid_out.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == "DECORATE_LOCKED"));

    assert_eq!(lock.width, 20.0);
    assert_eq!(add.width, 20.0);
    assert!(field.width > 150.0, "the field keeps the free width: {field:?}");
    assert!(drawn_lock, "a set lock draws the locked icon");
    assert!(preset.x > REGION_WIDTH_POINTS - 50.0, "the preset sits at the header's right end: {preset:?}");
    assert!(header.max_x() <= preset.x, "the header toggle stops before the preset");

    Ok(())
}

fn id_pointer_region(path: &str) -> RegionLayout {
    let scene_panel = PanelLayout {
        id: "scene".to_owned(),
        title: "Sets".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: vec![property(
            path,
            "Background Scene",
            PropertyControl::IdPointer { placeholder: "Scene".to_owned(), icon: "SCENE_DATA".to_owned() },
        )],
        children: Vec::new(),
    };

    RegionLayout { panels: vec![scene_panel].into(), property_split: true }
}

fn lay_out_id_pointer(atlas: &mut GlyphAtlas, shown_name: &str) -> LaidOutRegion {
    let path = "scene.background_set";
    let values = HashMap::from([(path.to_owned(), ShownValue::Text(shown_name.to_owned()))]);

    lay_out_region(
        &id_pointer_region(path),
        &values,
        &WidgetStates::default(),
        &default_theme(),
        &tall_view(),
        atlas,
        PanelReordering::ByGrip,
    )
}

#[test]
fn an_unset_id_pointer_shows_its_type_icon_and_a_dimmed_type_name() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_id_pointer(&mut atlas, "");
    let placeholder = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text == "Scene" => Some(run),
            _ => None,
        })
        .ok_or("no placeholder text")?;
    let label = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text == "Background Scene" => Some(run),
            _ => None,
        })
        .ok_or("no label")?;

    assert!(laid_out.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == "SCENE_DATA")));
    assert!(placeholder.colour.alpha < 0.5 * label.colour.alpha, "placeholder {:?}", placeholder.colour);
    assert!(
        !laid_out.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == "PANEL_CLOSE"))
    );
    assert_eq!(targets_named(&laid_out, "scene.background_set").len(), 1);

    Ok(())
}

#[test]
fn a_set_id_pointer_shows_its_name_and_a_clear_button() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_id_pointer(&mut atlas, "Backdrop");
    let targets = targets_named(&laid_out, "scene.background_set");

    assert!(laid_out.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Text(run) if run.text == "Backdrop")));
    assert!(
        laid_out.draw.items.iter().any(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == "PANEL_CLOSE"))
    );
    assert_eq!(targets.len(), 2);
    assert!(matches!(targets[1].action, HitAction::SetProperty { element: Some(1), .. }));
    assert_eq!(targets[1].kind, WidgetKind::Button);

    Ok(())
}

#[test]
fn a_panel_header_is_one_target_so_its_id_is_not_drawn_twice() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let laid_out = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let headers = targets_named(&laid_out, "object_transform");

    assert_eq!(headers.len(), 1, "a panel header must be one control, not one strip each side of its items");

    Ok(())
}

#[test]
fn a_field_being_edited_reports_the_text_typed_so_far() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let field = widget_id_of("relations.parent");
    let mut states = WidgetStates::default();

    states.editing.widget = Some(field);
    states.editing.text = "Sphere".to_owned();

    let mut region = small_region();

    region.panels[1].closed = false;

    let laid_out = lay_out_region(
        &region,
        &shown_values(),
        &states,
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::ByGrip,
    );
    let parent_targets = targets_named(&laid_out, "relations.parent");
    let [target] = parent_targets.as_slice() else {
        return Err("the parent field was not drawn".into());
    };
    let HitAction::SetProperty { current, .. } = &target.action else {
        return Err("the parent field is not a property".into());
    };

    assert_eq!(current, &ShownValue::Text("Sphere".to_owned()));

    Ok(())
}

#[test]
fn a_preview_picture_is_drawn_square_and_centred_in_its_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let preview_points = 96.0;
    let panel = PanelLayout {
        id: "view_shading".to_owned(),
        title: "Lighting".to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: vec![PanelRow::Picture { picture: 7, height_points: preview_points }],
        children: Vec::new(),
    };
    let layout = RegionLayout { panels: vec![panel].into(), property_split: true };
    let laid_out = lay_out_region(
        &layout,
        &HashMap::new(),
        &WidgetStates::default(),
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::Fixed,
    );
    let drawn = laid_out
        .draw
        .items
        .iter()
        .find_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.rect),
            _ => None,
        })
        .ok_or("no picture drawn")?;

    assert!((drawn.width - drawn.height).abs() < 0.5, "a preview sphere is not stretched across the row");
    assert!((drawn.height - preview_points).abs() < 0.5, "it is as tall as the row it asked for");
    assert!(
        (drawn.x + drawn.width * 0.5 - REGION_WIDTH_POINTS * 0.5).abs() < 12.0,
        "and sits in the middle of the row"
    );

    Ok(())
}

#[test]
fn a_number_being_dragged_is_lifted_by_a_shadow_behind_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let resting = lay_out_small_region(&mut atlas, &WidgetStates::default(), &tall_view());
    let Some(number) = resting.hits.targets.iter().find(|target| target.kind == WidgetKind::Number) else {
        panic!("the small region has no number field")
    };

    let number_widget = number.widget;
    let number_rect = number.rect;
    let boxes_behind = |laid_out: &LaidOutRegion| {
        laid_out
            .draw
            .items
            .iter()
            .filter(|drawn| match drawn {
                DrawItem::RoundBox(painted) => {
                    painted.rect.x < number_rect.x && painted.rect.max_x() > number_rect.max_x()
                }
                _ => false,
            })
            .count()
    };
    let states = WidgetStates { dragging: Some(number_widget), ..WidgetStates::default() };
    let dragged = lay_out_small_region(&mut atlas, &states, &tall_view());

    assert!(
        boxes_behind(&dragged) > boxes_behind(&resting),
        "a dragged number draws more behind it: {} against {}",
        boxes_behind(&dragged),
        boxes_behind(&resting)
    );

    Ok(())
}

#[test]
fn a_column_heading_is_drawn_in_the_label_column_of_its_first_checkbox_only() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let panel = PanelLayout {
        id: "file_display".to_owned(),
        title: String::new(),
        closed: false,
        hides_header: true,
        header: Vec::new(),
        body: vec![PanelRow::Column {
            children: vec![
                property("file_browser.show_details_size", "Size", PropertyControl::Toggle),
                property("file_browser.show_details_datetime", "Date", PropertyControl::Toggle),
            ],
            aligned: true,
            heading: Some("Columns".to_owned()),
        }],
        children: Vec::new(),
    };
    let layout = RegionLayout { panels: vec![panel].into(), property_split: true };
    let values = HashMap::from([
        ("file_browser.show_details_size".to_owned(), ShownValue::Flag(true)),
        ("file_browser.show_details_datetime".to_owned(), ShownValue::Flag(false)),
    ]);
    let laid_out = lay_out_region(
        &layout,
        &values,
        &WidgetStates::default(),
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::Fixed,
    );
    let size = &targets_named(&laid_out, "file_browser.show_details_size")[0].rect;
    let headings: Vec<_> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) if run.text == "Columns" => Some(run),
            _ => None,
        })
        .collect();

    let [heading] = headings.as_slice() else { return Err("the heading is drawn once".into()) };

    assert!(heading.baseline_origin.x < size.x, "the heading sits in the label column left of the checkbox");
    assert!(heading.baseline_origin.y >= size.y && heading.baseline_origin.y <= size.max_y());

    Ok(())
}

#[test]
fn a_column_heading_outside_a_property_split_is_a_label_item_above_its_first_property() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let panel = PanelLayout {
        id: "file_display".to_owned(),
        title: String::new(),
        closed: false,
        hides_header: true,
        header: Vec::new(),
        body: vec![PanelRow::Column {
            children: vec![property("file_browser.show_details_size", "Size", PropertyControl::Toggle)],
            aligned: true,
            heading: Some("Columns".to_owned()),
        }],
        children: Vec::new(),
    };
    let layout = RegionLayout { panels: vec![panel].into(), property_split: false };
    let values = HashMap::from([("file_browser.show_details_size".to_owned(), ShownValue::Flag(true))]);
    let laid_out = lay_out_region(
        &layout,
        &values,
        &WidgetStates::default(),
        &default_theme(),
        &tall_view(),
        &mut atlas,
        PanelReordering::Fixed,
    );
    let size = &targets_named(&laid_out, "file_browser.show_details_size")[0].rect;
    let headings: Vec<_> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) if run.text == "Columns" => Some(run),
            _ => None,
        })
        .collect();

    let [heading] = headings.as_slice() else { return Err("the heading is drawn once".into()) };

    assert!(
        heading.baseline_origin.y < size.y,
        "interface_layout.cc:2207-2211 adds the heading as a label item before the property"
    );

    Ok(())
}
