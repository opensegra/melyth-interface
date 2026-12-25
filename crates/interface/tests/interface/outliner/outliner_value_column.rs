use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_open_menu::OutlinerOpenMenu;
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_row_value::{RowValue, RowValueShown, TypedValueKind, ValueColumn};
use melyth_interface::outliner::outliner_snapshot::{
    OVERRIDE_FORM_HIERARCHIES, OutlinerDisplayShown, OutlinerHeaderShown, OutlinerRowKind, OutlinerSnapshot,
    RestrictionColumns, ShownOutlinerRow,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDTH_POINTS: f32 = 420.0;
const HEIGHT_POINTS: f32 = 300.0;
const HEADER_POINTS: f32 = 26.0;
const ROW_HEIGHT_POINTS: f32 = 20.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn view() -> RegionView {
    RegionView { width_points: WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn region_showing(snapshot: OutlinerSnapshot) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let mut region = OutlinerRegion::with_display("libraryOverrides");

    region.adopt(snapshot);
    region.laid_out(&view(), &mut atlas);

    Ok((region, atlas))
}

fn row_centre(index: usize, x: f32) -> RegionPoint {
    RegionPoint { x, y: HEADER_POINTS + 1.0 + ROW_HEIGHT_POINTS * index as f32 + 10.0 }
}

fn press(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn set_properties(reply: &RegionReply) -> Vec<(String, ShownValue)> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: set_value, .. } => {
                Some((path.path().to_owned(), set_value.clone()))
            }
            _ => None,
        })
        .collect()
}

fn operator_ids(reply: &RegionReply) -> Vec<String> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn valued_row(id: &str, name: &str, kind: OutlinerRowKind, shown_value: RowValue) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: String::new(),
        kind,
        value: Some(shown_value),
        ..Default::default()
    }
}

fn override_display() -> OutlinerDisplayShown {
    OutlinerDisplayShown {
        id: "libraryOverrides".to_owned(),
        title: "Library Overrides".to_owned(),
        icon: "LIBRARY_DATA_OVERRIDE".to_owned(),
        arrives: None,
    }
}

fn properties_snapshot() -> OutlinerSnapshot {
    let flag = RowValue {
        shown: RowValueShown::Flag { path: "objects[\"Cube\"].hide_render".to_owned(), on: false },
        settable: true,
        tooltip: None,
    };
    let typed = RowValue {
        shown: RowValueShown::Typed {
            path: "objects[\"Cube\"].location".to_owned(),
            text: "0, 0, 0".to_owned(),
            kind: TypedValueKind::Reals,
        },
        settable: true,
        tooltip: None,
    };

    OutlinerSnapshot {
        display: override_display(),
        header: OutlinerHeaderShown {
            shows_search: true,
            override_form: Some("PROPERTIES".to_owned()),
            ..OutlinerHeaderShown::default()
        },
        rows: vec![
            valued_row(
                "override.object.1/overrideprop.object.1.0",
                "Disable in Renders",
                OutlinerRowKind::OverrideProperty,
                flag,
            ),
            valued_row(
                "override.object.1/overrideprop.object.1.1",
                "Location",
                OutlinerRowKind::OverrideProperty,
                typed,
            ),
            valued_row(
                "override.object.1/overrideprop.object.1.2",
                "Modifiers",
                OutlinerRowKind::OverrideProperty,
                RowValue::noted("Added through override", false),
            ),
        ]
        .into(),
        columns: RestrictionColumns::valued(ValueColumn::PropertyCell, true),
        ..OutlinerSnapshot::default()
    }
}

fn hierarchies_snapshot() -> OutlinerSnapshot {
    OutlinerSnapshot {
        display: override_display(),
        header: OutlinerHeaderShown {
            shows_search: true,
            override_form: Some(OVERRIDE_FORM_HIERARCHIES.to_owned()),
            ..OutlinerHeaderShown::default()
        },
        rows: vec![valued_row(
            "file/overridegroup.object/override.object.1",
            "Cube",
            OutlinerRowKind::OverrideBase,
            RowValue::editable(false),
        )]
        .into(),
        columns: RestrictionColumns::valued(ValueColumn::EditableToggle, false),
        ..OutlinerSnapshot::default()
    }
}

#[test]
fn pressing_an_override_property_checkbox_writes_the_property_it_stands_for() -> TestOutcome {
    let (mut region, _atlas) = region_showing(properties_snapshot())?;
    let pressed = region.respond(&press(row_centre(0, WIDTH_POINTS - 70.0)));
    let written = set_properties(&pressed);

    assert_eq!(
        written,
        vec![("objects[\"Cube\"].hide_render".to_owned(), ShownValue::Flag(true))],
        "the value cell writes the overridden property, as the reference's own widget does"
    );

    Ok(())
}

#[test]
fn pressing_a_typed_override_value_opens_a_field_and_committing_it_writes_the_property() -> TestOutcome {
    let (mut region, _atlas) = region_showing(properties_snapshot())?;

    region.respond(&press(row_centre(1, WIDTH_POINTS - 70.0)));
    region.respond(&RegionEvent::TextTyped { text: "1, 2, 3".to_owned() });

    let committed =
        region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });
    let written = set_properties(&committed);

    assert_eq!(written.len(), 1, "committing the field writes once");
    assert_eq!(written[0].0, "objects[\"Cube\"].location");
    assert_eq!(written[0].1, ShownValue::Reals(vec![1.0, 2.0, 3.0]));

    Ok(())
}

#[test]
fn an_operation_label_stands_in_for_the_widget_and_is_not_pressable() -> TestOutcome {
    let (mut region, _atlas) = region_showing(properties_snapshot())?;
    let pressed = region.respond(&press(row_centre(2, WIDTH_POINTS - 70.0)));

    assert!(set_properties(&pressed).is_empty(), "a row the override only added shows its label, not a widget");

    Ok(())
}

#[test]
fn the_hierarchies_form_toggles_an_override_between_editable_and_system() -> TestOutcome {
    let (mut region, _atlas) = region_showing(hierarchies_snapshot())?;
    let pressed = region.respond(&press(row_centre(0, WIDTH_POINTS - 16.0)));
    let expected =
        OutlinerOperator::OverrideEditableToggle { row: "file/overridegroup.object/override.object.1".to_owned() };

    assert_eq!(operator_ids(&pressed), vec![expected.operator_id()]);

    Ok(())
}

#[test]
fn the_header_switches_between_the_two_override_forms() -> TestOutcome {
    let (mut region, _atlas) = region_showing(properties_snapshot())?;

    region.open_menu = Some(OutlinerOpenMenu::OverrideForm);

    let chosen = region.respond(&RegionEvent::MenuChosen {
        control_id: "lib_override_view_mode".to_owned(),
        choice: MenuChoice::Value(OVERRIDE_FORM_HIERARCHIES.to_owned()),
    });

    assert_eq!(region.view_state().override_form, OVERRIDE_FORM_HIERARCHIES);
    assert!(region.view_state().shows_override_hierarchies());
    assert_eq!(operator_ids(&chosen), vec!["outliner.view_refresh".to_owned()]);

    Ok(())
}
