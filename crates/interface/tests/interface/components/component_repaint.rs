#![cfg(test)]

use melyth_action_values::operator_connection::OperatorId;
use std::collections::{BTreeSet, HashMap};
use std::hint::black_box;
use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::components::component_kind::{ComponentKind, component_of_leaf};
use melyth_interface::components::component_paint_context::ComponentPaintContext;
use melyth_interface::components::leaf_widget::LeafWidget;
use melyth_interface::components::reference_button_roles::{REFERENCE_BUTTON_ROLES, role_of_reference_button};
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, WidgetStates};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::layout_leaf::{LeafNeighbours, measure_layout_leaf, paint_layout_leaf};
use melyth_interface::layout::leaf_paint_context::LeafPaintContext;
use melyth_interface::layout::panel_reordering::PanelReordering;
use melyth_interface::layout::region_layout::lay_out_region;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::TreePartId;
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::{
    ChoiceOption, CurvePoints, LabelAlignment, LabelTone, PropertyControl, RampStop,
};
use melyth_interface_draw::point_rect::PointRect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REFERENCE_BUTTON_TYPES: [&str; 49] = [
    "But",
    "Row",
    "Text",
    "TextBox",
    "Menu",
    "ButMenu",
    "Num",
    "NumSlider",
    "Toggle",
    "ToggleN",
    "IconToggle",
    "IconToggleN",
    "ButToggle",
    "Checkbox",
    "CheckboxN",
    "Color",
    "Tab",
    "Popover",
    "Scroll",
    "Block",
    "Label",
    "KeyEvent",
    "HsvCube",
    "Pulldown",
    "Roundbox",
    "ColorBand",
    "Unitvec",
    "Curve",
    "CurveProfile",
    "ListBox",
    "ListRow",
    "HsvCircle",
    "TrackPreview",
    "SearchMenu",
    "Extra",
    "PreviewTile",
    "HotkeyEvent",
    "Image",
    "Histogram",
    "Waveform",
    "Vectorscope",
    "Progress",
    "NodeSocket",
    "Sepr",
    "SeprLine",
    "SeprSpacer",
    "Grip",
    "Decorator",
    "ViewItem",
];
const ANCHOR_OPERATOR: &str = OperatorId::OBJECT_SELECT_ALL.idname();
const REGION_WIDTH_POINTS: f32 = 300.0;
const WIDGETS: usize = 2_000;
const WIDGETS_PER_PANEL: usize = 12;
const WIDGETS_PER_REGION: usize = 84;
const INTERACTION_BUDGET_MICROSECONDS: f64 = 1_000.0;
const BATCHES: usize = 5;

fn load_atlas() -> GlyphAtlas {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH).expect("system font");

    GlyphAtlas::new(&font_bytes, 2.0).expect("atlas")
}

fn options() -> Vec<ChoiceOption> {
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

fn property(path: &str, control: PropertyControl) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: "Value".to_owned(),
        control,
        icon: None,
        enabled: true,
    }
}

fn number_control() -> PropertyControl {
    PropertyControl::Number { minimum: 0.0, maximum: 10.0, step: 0.1, precision: 3, unit: None, soft_range: None }
}

fn every_leaf_kind() -> Vec<PanelRow> {
    vec![
        property("toggle", PropertyControl::Toggle),
        property("number", number_control()),
        property("slider", PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: 3, unit: None }),
        property("choice_row", PropertyControl::Choice { options: options(), expanded: true }),
        property("choice_menu", PropertyControl::Choice { options: options(), expanded: false }),
        property("colour", PropertyControl::Colour { has_alpha: true }),
        property(
            "vector",
            PropertyControl::Vector { length: 3, minimum: -10.0, maximum: 10.0, precision: 2, unit: None },
        ),
        property("text", PropertyControl::Text),
        property(
            "pointer",
            PropertyControl::IdPointer { placeholder: "Material".to_owned(), icon: "MATERIAL".to_owned() },
        ),
        PanelRow::Operator {
            operation: PressedOperation::of_operator(OperatorId::OBJECT_DELETE),
            label: "Delete".to_owned(),
            icon: None,
            enabled: true,
        },
        PanelRow::Label { text: "Plain label".to_owned(), icon: None },
        PanelRow::StyledLabel {
            text: "Warning label".to_owned(),
            icon: None,
            alignment: LabelAlignment::Left,
            tone: LabelTone::Warning,
        },
        PanelRow::ColourRamp {
            control_id: "ramp".to_owned(),
            stops: vec![
                RampStop { position: 0.0, colour: Rgba::new(0.0, 0.0, 0.0, 1.0) },
                RampStop { position: 1.0, colour: Rgba::new(1.0, 1.0, 1.0, 1.0) },
            ],
            active: Some(0),
            enabled: true,
        },
        PanelRow::CurveMapping {
            control_id: "curve".to_owned(),
            curves: vec![CurvePoints {
                points: vec![[0.0, 0.0], [1.0, 1.0]],
                selected: vec![false, true],
                ..CurvePoints::default()
            }],
            active_curve: 0,
            view: [0.0, 0.0, 1.0, 1.0],
            enabled: true,
        },
    ]
}

fn shown_values() -> HashMap<String, ShownValue> {
    HashMap::from([
        ("toggle".to_owned(), ShownValue::Flag(true)),
        ("number".to_owned(), ShownValue::Real(2.5)),
        ("slider".to_owned(), ShownValue::Real(0.25)),
        ("choice_row".to_owned(), ShownValue::Choice("EDIT".to_owned())),
        ("choice_menu".to_owned(), ShownValue::Choice("SCULPT".to_owned())),
        ("colour".to_owned(), ShownValue::Reals(vec![0.8, 0.2, 0.1, 1.0])),
        ("vector".to_owned(), ShownValue::Reals(vec![1.0, 2.0, 3.0])),
        ("text".to_owned(), ShownValue::Text("Cube".to_owned())),
        ("pointer".to_owned(), ShownValue::Text("Material.001".to_owned())),
    ])
}

fn anchor_y(drawn: &DrawItem) -> Option<f32> {
    match drawn {
        DrawItem::RoundBox(shape) => Some(shape.rect.y),
        DrawItem::Text(run) => Some(run.baseline_origin.y),
        DrawItem::StyledText(styled) => Some(styled.run.baseline_origin.y),
        DrawItem::Icon(mark) => Some(mark.rect.y),
        DrawItem::Line(segment) => Some(segment.from.y),
        DrawItem::Picture(mark) => Some(mark.rect.y),
        DrawItem::HorizontalFade(fade) => Some(fade.rect.y),
        DrawItem::Polygon(polygon) => polygon.points.first().map(|point| point.y),
        _ => None,
    }
}

fn reference_button_names() -> Vec<String> {
    REFERENCE_BUTTON_TYPES.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn every_reference_button_type_has_exactly_one_role() {
    let names = reference_button_names();
    let listed: BTreeSet<&str> = REFERENCE_BUTTON_ROLES.iter().map(|(name, _)| *name).collect();
    let in_header: BTreeSet<&str> = names.iter().map(String::as_str).collect();

    assert_eq!(names.len(), 49, "{names:?}");
    assert_eq!(listed, in_header);
    assert_eq!(listed.len(), REFERENCE_BUTTON_ROLES.len());

    for name in &names {
        assert!(role_of_reference_button(name).is_some(), "{name}");
    }
}

#[test]
fn every_leaf_has_a_component_with_a_painter_now() {
    for leaf in every_leaf_kind() {
        let kind = component_of_leaf(&leaf).expect("a leaf maps to a component");

        assert_eq!(kind.painter_arrives_in(), None, "{kind:?}");
    }

    assert!(ComponentKind::Histogram.painter_arrives_in().is_some());
}

#[test]
fn a_leaf_painted_alone_is_what_the_whole_region_paints_for_it() {
    let theme = default_theme();
    let values = shown_values();
    let states = WidgetStates::default();
    let mut atlas = load_atlas();
    let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 2_000.0, scroll_y_points: 0.0 };

    for leaf in every_leaf_kind() {
        let anchor = PanelRow::Operator {
            operation: PressedOperation::of_operator(OperatorId::OBJECT_SELECT_ALL),
            label: "Anchor".to_owned(),
            icon: None,
            enabled: true,
        };
        let panel = PanelLayout {
            id: "panel".to_owned(),
            title: "Panel".to_owned(),
            closed: false,
            hides_header: false,
            header: Vec::new(),
            body: vec![anchor, leaf.clone()],
            children: Vec::new(),
        };
        let region = RegionLayout { panels: vec![panel].into(), property_split: false };
        let whole = lay_out_region(&region, &values, &states, &theme, &view, &mut atlas, PanelReordering::Fixed);
        let anchor_rect = whole
            .hits
            .targets
            .iter()
            .find(|target| matches!(&target.action, HitAction::RunOperator { operation } if operation.control_id() == ANCHOR_OPERATOR))
            .map(|target| target.rect)
            .expect("the anchor's hit");
        let height = measure_layout_leaf(&leaf, false, &theme);
        let mut context = LeafPaintContext {
            values: &values,
            states: &states,
            theme: &theme,
            atlas: &mut atlas,
            property_split: false,
            zoom: 1.0,
        };
        let probe = paint_layout_leaf(
            &leaf,
            PointRect::new(anchor_rect.x, 0.0, anchor_rect.width, height),
            LeafNeighbours::default(),
            &mut context,
        );
        let first = probe.draw.items.first().expect("the leaf paints something");
        let first_y = anchor_y(first).expect("an anchored first item");

        let matched = whole.draw.items.iter().filter_map(anchor_y).any(|region_y| {
            let leaf_y = region_y - first_y;
            let alone = paint_layout_leaf(
                &leaf,
                PointRect::new(anchor_rect.x, leaf_y, anchor_rect.width, height),
                LeafNeighbours::default(),
                &mut context,
            );

            whole.draw.items.windows(alone.draw.items.len()).any(|window| window == alone.draw.items.as_slice())
                && alone.hits.targets.iter().all(|hit| whole.hits.targets.contains(hit))
        });

        assert!(matched, "{leaf:?} painted alone does not match the region");
    }
}

struct ComponentWindow {
    tree: InterfaceTree<LeafWidget>,
    context: ComponentPaintContext,
    region_layout: RegionLayout,
    region_values: HashMap<String, ShownValue>,
}

fn build_component_window() -> ComponentWindow {
    let part = TreePartId::TEST;
    let mut values = HashMap::new();
    let mut tree = InterfaceTree::with_capacity(WIDGETS * 11 / 10);
    let window = tree.add_window(part);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, part).expect("workspace");
    let area = tree.add_container(workspace, InterfaceNodeKind::Area, part).expect("area");
    let mut regions = Vec::new();
    let mut region_layout = RegionLayout { panels: Store::new(), property_split: false };
    let mut made = 0;

    while made < WIDGETS {
        let region = tree.add_container(area, InterfaceNodeKind::Region, part).expect("region");

        regions.push(region);

        let mut in_region = 0;

        while in_region < WIDGETS_PER_REGION && made < WIDGETS {
            let panel = tree.add_container(region, InterfaceNodeKind::Panel, part).expect("panel");
            let mut body = Vec::new();

            for _ in 0..WIDGETS_PER_PANEL.min(WIDGETS - made) {
                let path = format!("object.value_{made}");
                let leaf = property(&path, number_control());

                values.insert(path, ShownValue::Real(made as f64));

                let key = DataKey { owner_id: 1, field: made as u32 };

                tree.add_widget(
                    panel,
                    part,
                    LeafWidget { leaf: leaf.clone(), neighbours: LeafNeighbours::default() },
                    &[key],
                )
                .expect("widget");
                if regions.len() == 1 {
                    body.push(leaf);
                }

                made += 1;
                in_region += 1;
            }

            if regions.len() == 1 {
                region_layout.panels.push(PanelLayout {
                    id: format!("panel_{made}"),
                    title: "Panel".to_owned(),
                    closed: false,
                    hides_header: false,
                    header: Vec::new(),
                    body,
                    children: Vec::new(),
                });
            }
        }
    }

    let mut context = ComponentPaintContext {
        values: values.clone(),
        states: WidgetStates::default(),
        theme: *default_theme(),
        atlas: load_atlas(),
        property_split: false,
    };

    for region in regions {
        tree.set_region_rect(
            region,
            TreeNodeRect { x: 0.0, y: 0.0, width: REGION_WIDTH_POINTS, height: 4_000.0 },
            &mut context,
        )
        .expect("region rect");
    }

    tree.clear_frame_changes();

    ComponentWindow { tree, context, region_layout, region_values: values }
}

fn best_microseconds_per_step(steps: usize, mut step: impl FnMut(usize)) -> f64 {
    let mut best = f64::MAX;

    for batch in 0..BATCHES {
        let start = Instant::now();

        for position in 0..steps {
            step(batch * steps + position);
        }

        best = best.min(start.elapsed().as_secs_f64() * 1e6 / steps as f64);
    }

    best
}

#[test]
fn a_property_change_repaints_one_component_within_budget() {
    let mut window = build_component_window();
    let ComponentWindow { tree, context, region_layout, region_values } = &mut window;

    let mut repainted = 0;
    let component_microseconds = best_microseconds_per_step(200, |step| {
        let field = ((step * 7) % WIDGETS) as u32;

        context.values.insert(format!("object.value_{field}"), ShownValue::Real(step as f64));

        let radius = tree.apply_change_set(&[DataKey { owner_id: 1, field }], |_, _, _| {}, context);

        repainted = radius.widgets_repainted;
        tree.clear_frame_changes();
    });
    let marks_of_one_widget = tree
        .region_nodes()
        .next()
        .and_then(|region| tree.region_buffer(region).ok())
        .map(|buffer| {
            buffer.instances.iter().filter(|mark| !matches!(mark, WidgetMark::Empty)).count() / WIDGETS_PER_REGION
        })
        .unwrap_or_default();

    let view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 4_000.0, scroll_y_points: 0.0 };
    let states = WidgetStates::default();
    let region_microseconds = best_microseconds_per_step(20, |_| {
        black_box(lay_out_region(
            region_layout,
            region_values,
            &states,
            &context.theme,
            &view,
            &mut context.atlas,
            PanelReordering::Fixed,
        ));
    });

    if let Ok(directory) = std::env::var("MELYTH_RECORD_MEASUREMENTS") {
        let recorded = format!(
            "{{\"test\": \"crates/interface/tests/interface/components/component_repaint.rs\", \"figures\": [\n  \
             {{\"measure\": \"a number property changes, {WIDGETS} widgets: tree and component\", \"figure\": \"{component_microseconds:.1} µs, {repainted} widget repainted, {marks_of_one_widget} marks per widget\", \"verdict\": \"budget {INTERACTION_BUDGET_MICROSECONDS} µs\"}},\n  \
             {{\"measure\": \"the same region of {WIDGETS_PER_REGION} widgets laid out whole (today's model)\", \"figure\": \"{region_microseconds:.1} µs\", \"verdict\": \"for comparison\"}},\n  \
             {{\"measure\": \"the reference's button types with a role\", \"figure\": \"49 of 49\", \"verdict\": \"every one\"}}\n]}}\n"
        );
        std::fs::write(std::path::Path::new(&directory).join("part-0.2.json"), recorded).expect("measurements written");
    }

    assert_eq!(repainted, 1);
    assert!(component_microseconds < INTERACTION_BUDGET_MICROSECONDS, "{component_microseconds:.1} µs");
    assert!(component_microseconds < region_microseconds, "{component_microseconds:.1} vs {region_microseconds:.1} µs");
}
