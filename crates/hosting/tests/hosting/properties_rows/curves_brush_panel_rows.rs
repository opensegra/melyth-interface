use melyth_action_values::sculpt_paint::brush::common_choices::BrushCurvesSculptBrushType;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::live_header_rows;
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_content;
use melyth_interface::viewport_chrome::curves_tool_header::{curves_brush_path, curves_toolbar_action};
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

const DENSITY_MODE: &str = "curves_sculpt_settings.density_mode";

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn sculpted_curves() -> Engine {
    let mut engine = startup_engine();

    perform(&mut engine, Action::ObjectAdd(ObjectAddAction::AddEmptyHair { name: None }));
    perform(&mut engine, Action::CurvesSculpt(CurvesSculptAction::SculptmodeToggle));

    engine
}

fn brush_path(engine: &mut Engine, identifier: &str) -> String {
    curves_brush_path(&*engine.published_snapshot(), identifier)
}

fn edit_row(engine: &mut Engine, identifier: &str, edited: ShownValue) {
    let path = brush_path(engine, identifier);
    let action = property_action_of(&*engine.published_snapshot(), &path, &edited, None)
        .unwrap_or_else(|| panic!("`{path}` builds no action from {edited:?}"));

    perform(engine, action);
}

fn active_brush_type(engine: &mut Engine) -> BrushCurvesSculptBrushType {
    engine
        .published_snapshot()
        .active_brush(PaintMode::SculptCurves)
        .unwrap_or_else(|| panic!("a curves brush is active"))
        .common
        .curves_sculpt_brush_type
}

#[test]
fn a_curves_brush_row_edits_the_active_brush_in_one_undo_step() {
    let mut engine = sculpted_curves();
    let size = brush_path(&mut engine, "size");
    let before = shown_value(&mut engine, &size);

    edit_row(&mut engine, "size", ShownValue::Real(120.0));

    assert_eq!(shown_value(&mut engine, &size), ShownValue::Whole(120));

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(shown_value(&mut engine, &size), before);
}

#[test]
fn a_curves_size_row_edits_the_unified_size_only_while_it_is_unified() {
    let mut engine = sculpted_curves();
    let unified = "scene.tool_settings.curves_sculpt.unified_paint_settings";

    for (flag, root) in [(true, unified), (false, "scene.tool_settings.curves_sculpt.brush")] {
        let path = format!("{unified}.use_unified_size");
        let action = property_action_of(&*engine.published_snapshot(), &path, &ShownValue::Flag(flag), None)
            .unwrap_or_else(|| panic!("`{path}` builds no action"));

        perform(&mut engine, action);

        assert_eq!(brush_path(&mut engine, "size"), format!("{root}.size"));
    }
}

#[test]
fn curves_sculpt_mode_offers_its_own_brush_shelf() {
    let mut engine = sculpted_curves();
    let shelf = brush_shelf_content(&*engine.published_snapshot()).unwrap_or_else(|| panic!("a brush shelf"));

    assert_eq!(shelf.id, "brush_sculpt_curves");
}

#[test]
fn the_toolbar_picks_the_brush_and_the_header_shows_its_settings() {
    let mut engine = sculpted_curves();
    let picked = curves_toolbar_action(&*engine.published_snapshot(), "Density").unwrap_or_else(|| panic!("a brush"));

    perform(&mut engine, picked);

    assert_eq!(active_brush_type(&mut engine), BrushCurvesSculptBrushType::Density);
    assert_eq!(curves_toolbar_action(&*engine.published_snapshot(), "Density"), None);

    edit_row(&mut engine, DENSITY_MODE, ShownValue::Choice("REMOVE".to_owned()));

    let rows = live_header_rows(&*engine.published_snapshot(), ChromeMode::SculptCurves, &[]);
    let labels: Vec<(&str, bool)> =
        rows.iter().map(|(row, _)| (row.label.as_str(), row.enabled)).filter(|(label, _)| !label.is_empty()).collect();

    assert_eq!(labels, [("Size", true), ("Strength", true), ("Distance Min", true), ("Count Max", false)]);
}
