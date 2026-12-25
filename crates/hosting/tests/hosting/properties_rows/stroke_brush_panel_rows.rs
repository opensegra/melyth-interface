use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;
use melyth_action_values::grease_pencil::mode_parts::GreasePencilModeParts;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::grease_pencil_data_action::GreasePencilDataAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::live_header_rows;
use melyth_hosting::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_content;
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::region::stroke_brush_owner::{stroke_brush_name, stroke_brush_type};
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::stroke_tool_header::stroke_toolbar_action;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

const DRAW: ObjectMode = ObjectMode::PaintGreasePencil;
const DRAW_SIZE: &str = "scene.tool_settings.gpencil_paint.brush.size";

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn drawn_strokes() -> Engine {
    let mut engine = startup_engine();

    perform(
        &mut engine,
        Action::GreasePencilData(GreasePencilDataAction::GreasePencilAdd {
            kind: Some(GreasePencilTemplateKind::Stroke),
            radius_metres: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
            stroke_depth_order: Default::default(),
            use_lights: Default::default(),
            use_in_front: Default::default(),
            stroke_depth_offset: Default::default(),
        }),
    );

    let part = engine.document.project.active_part().unwrap_or_else(|| panic!("the added object is active"));
    let parts = GreasePencilModeParts { mode: DRAW, parts: vec![part] };

    engine
        .execute(Command::SetGreasePencilMode { mode: Some(parts) }, Source::User, None)
        .unwrap_or_else(|error| panic!("Draw mode is set: {error}"));

    engine
}

#[test]
fn a_stroke_brush_row_edits_the_active_brush_in_one_undo_step() {
    let mut engine = drawn_strokes();
    let before = shown_value(&mut engine, DRAW_SIZE);
    let action = property_action_of(&*engine.published_snapshot(), DRAW_SIZE, &ShownValue::Real(120.0), None)
        .unwrap_or_else(|| panic!("the size row builds no action"));

    perform(&mut engine, action);

    assert_eq!(shown_value(&mut engine, DRAW_SIZE), ShownValue::Whole(120));

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(shown_value(&mut engine, DRAW_SIZE), before);
}

#[test]
fn the_erase_tool_chooses_an_eraser_and_the_header_shows_its_settings() {
    let mut engine = drawn_strokes();
    let picked =
        stroke_toolbar_action(&*engine.published_snapshot(), "Erase").unwrap_or_else(|| panic!("an eraser is chosen"));

    perform(&mut engine, picked);

    let snapshot = engine.published_snapshot();

    assert_eq!(stroke_brush_type(&*snapshot, DRAW).as_deref(), Some("ERASE"));
    assert_eq!(stroke_brush_name(&*snapshot, DRAW).as_deref(), Some("Eraser Hard"));
    assert_eq!(stroke_toolbar_action(&*snapshot, "Erase"), None);

    let rows = live_header_rows(&*snapshot, ChromeMode::PaintGreasePencil, &[]);
    let labels: Vec<&str> = rows.iter().map(|(row, _)| row.label.as_str()).filter(|label| !label.is_empty()).collect();

    assert_eq!(labels, ["Size", "Strength", "Active Layer", "Keep Caps"]);
}

#[test]
fn draw_mode_offers_its_own_brush_shelf() {
    let mut engine = drawn_strokes();
    let shelf = brush_shelf_content(&*engine.published_snapshot()).unwrap_or_else(|| panic!("a brush shelf"));

    assert_eq!(shelf.id, "brush_gpencil_paint");
}

#[test]
fn draw_mode_reads_the_curves_and_owners_of_its_brush() {
    let mut engine = drawn_strokes();
    let snapshot = engine.published_snapshot();
    let content = properties_content_of(&*snapshot, snapshot.active_part(), None);

    for curve in ["size", "strength", "jitter", "random_pressure", "random_strength", "random_uv", "stroke_thickness"] {
        assert!(content.curve_of(curve).is_some(), "{curve}");
    }

    assert_eq!(content.root_of("tool", "Paint"), Some("scene.tool_settings.gpencil_paint"));
}

#[test]
fn pinning_the_material_of_a_stroke_brush_is_one_edit() {
    let mut engine = drawn_strokes();
    let pin = "scene.tool_settings.gpencil_paint.brush.gpencil_settings.use_material_pin";
    let action = property_action_of(&*engine.published_snapshot(), pin, &ShownValue::Flag(true), None)
        .unwrap_or_else(|| panic!("the pin builds no action"));

    perform(&mut engine, action);

    assert_eq!(shown_value(&mut engine, pin), ShownValue::Flag(true));
}
