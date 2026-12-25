use melyth_action_values::sculpt_paint::physics_curves::CurvesSculptTool;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::live_header_rows;
use melyth_interface::region::curves_brush_rows::{BRUSH_TYPE, DENSITY_MODE, curves_brush_path};
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::curves_tool_header::curves_toolbar_action;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn sculpted_curves() -> Engine {
    let mut engine = startup_engine();

    perform(&mut engine, Action::ObjectAdd(ObjectAddAction::AddEmptyHair { name: None }));
    perform(&mut engine, Action::CurvesSculpt(CurvesSculptAction::SculptmodeToggle));

    engine
}

fn edit_row(engine: &mut Engine, identifier: &str, edited: ShownValue) {
    let path = curves_brush_path(identifier);
    let action = property_action_of(&*engine.published_snapshot(), &path, &edited, None)
        .unwrap_or_else(|| panic!("`{path}` builds no action from {edited:?}"));

    perform(engine, action);
}

fn active_tool(engine: &mut Engine) -> CurvesSculptTool {
    engine.published_snapshot().curves_sculpt_settings().tool
}

#[test]
fn a_curves_brush_row_edits_the_active_tools_brush_in_one_undo_step() {
    let mut engine = sculpted_curves();
    let size = curves_brush_path("size");
    let before = shown_value(&mut engine, &size);

    edit_row(&mut engine, "size", ShownValue::Real(120.0));

    assert_eq!(shown_value(&mut engine, &size), ShownValue::Whole(120));

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(shown_value(&mut engine, &size), before);

    edit_row(&mut engine, BRUSH_TYPE, ShownValue::Choice("PUFF".to_owned()));

    assert_eq!(active_tool(&mut engine), CurvesSculptTool::Puff);
}

#[test]
fn the_toolbar_picks_the_brush_and_the_header_shows_its_settings() {
    let mut engine = sculpted_curves();
    let picked = curves_toolbar_action(&*engine.published_snapshot(), "Density").unwrap_or_else(|| panic!("a brush"));

    perform(&mut engine, picked);

    assert_eq!(active_tool(&mut engine), CurvesSculptTool::Density);
    assert_eq!(curves_toolbar_action(&*engine.published_snapshot(), "Density"), None);

    edit_row(&mut engine, DENSITY_MODE, ShownValue::Choice("REMOVE".to_owned()));

    let rows = live_header_rows(&*engine.published_snapshot(), ChromeMode::SculptCurves, &[]);
    let labels: Vec<(&str, bool)> =
        rows.iter().map(|(row, _)| (row.label.as_str(), row.enabled)).filter(|(label, _)| !label.is_empty()).collect();

    assert_eq!(labels, [("Size", true), ("Strength", true), ("Distance Min", true), ("Count Max", false)]);
}
