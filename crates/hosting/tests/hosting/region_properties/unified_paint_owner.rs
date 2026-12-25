use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::session_client_core::job_runner::start_or_apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_interface::panels::content_panels::panels_with_content;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::live_header_rows;
use melyth_hosting::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::region::unified_paint_owner::paint_owner_root_of;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::melyth_viewport_tool_header_glue::DIRECTION_IDENTIFIER;
use melyth_interface::viewport_chrome::paint_context_panels::paint_context_panel_of;

const PAINT: &str = "scene.tool_settings.sculpt";
const UNIFIED: &str = "scene.tool_settings.sculpt.unified_paint_settings";
const BRUSH: &str = "scene.tool_settings.sculpt.brush";
const BRUSH_SETTINGS: &str = "VIEW3D_PT_tools_brush_settings";

fn sculpting_cube() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let part = engine.document.project.parts().iter().find(|part| part.name == "Cube").map(|part| part.id);
    let action = Action::Object(ObjectAction::ToggleSculptMode);

    let selected = engine.document.project.selected_parts().clone();

    engine
        .execute(Command::SetSelection { selected, active: part }, Source::User, None)
        .unwrap_or_else(|error| panic!("the cube is active: {error}"));

    let applied = start_or_apply_action(&mut engine, ActionContext { window: None, source: Source::User }, action);

    assert!(applied.is_ok(), "sculpt mode starts");
    assert!(!engine.document.project.sculpting().is_empty(), "the cube is sculpted");

    engine
}

fn property_paths(nodes: &[PanelRow], paths: &mut Vec<String>) {
    for node in nodes {
        match node {
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Shown { children, .. } => property_paths(children, paths),
            _ => paths.extend(node.property_path().map(str::to_owned)),
        }
    }
}

fn brush_settings_paths(engine: &EngineSnapshot) -> Vec<String> {
    paths_of_panel(engine, "tool", BRUSH_SETTINGS)
}

fn paths_of_panel(engine: &EngineSnapshot, tab: &str, panel_id: &str) -> Vec<String> {
    let part = engine.project().active_part();
    let content = properties_content_of(engine, part, None);
    let mut paths = Vec::new();

    for panel in panels_with_content(tab, &content).iter().filter(|panel| panel.id == panel_id) {
        property_paths(&panel.body, &mut paths);
    }

    paths
}

fn assert_owned_by(paths: &[String], identifier: &str, owner: &str, other: &str) {
    assert!(paths.contains(&format!("{owner}.{identifier}")), "{identifier} reads {owner}: {paths:?}");
    assert!(!paths.contains(&format!("{other}.{identifier}")), "{identifier} never reads {other}: {paths:?}");
}

#[test]
fn brush_settings_rows_read_the_owner_prop_unified_picks() {
    let mut engine = sculpting_cube();
    let paths = brush_settings_paths(&*engine.published_snapshot());

    assert_owned_by(&paths, "size", UNIFIED, BRUSH);
    assert_owned_by(&paths, "color", UNIFIED, BRUSH);
    assert_owned_by(&paths, "strength", BRUSH, UNIFIED);
    assert_owned_by(&paths, "use_pressure_size", BRUSH, UNIFIED);
    assert_eq!(
        paint_owner_root_of(&*engine.published_snapshot(), PAINT, "size"),
        UNIFIED,
        "the header reads the same owner"
    );

    let mut modes = engine.document.project.paint_modes().clone();
    let unified = &mut modes.mode_mut(PaintMode::Sculpt).unified;

    unified.use_unified_size = false;
    unified.use_unified_strength = true;
    unified.use_unified_color = false;
    engine.execute(Command::SetPaintModes { modes: Box::new(modes) }, Source::User, None).expect("the modes are set");

    let paths = brush_settings_paths(&*engine.published_snapshot());

    assert_owned_by(&paths, "size", BRUSH, UNIFIED);
    assert_owned_by(&paths, "color", BRUSH, UNIFIED);
    assert_owned_by(&paths, "strength", UNIFIED, BRUSH);
    assert_eq!(
        paint_owner_root_of(&*engine.published_snapshot(), PAINT, "size"),
        BRUSH,
        "the header reads the same owner"
    );
}

#[test]
fn the_sculpt_brush_header_reads_size_strength_their_pressure_and_the_direction_from_the_engine() {
    let mut engine = sculpting_cube();
    let snapshot = engine.published_snapshot();
    let rows = live_header_rows(&*snapshot, ChromeMode::Sculpt, &["sculpt.brush".to_owned()]);
    let paths: Vec<&str> = rows.iter().map(|(row, _)| row.path.as_str()).collect();
    let labels: Vec<&str> = rows.iter().map(|(row, _)| row.label.as_str()).filter(|label| !label.is_empty()).collect();

    assert_eq!(labels, ["Size", "Strength"], "the reference's brush_basic_sculpt_settings: {paths:?}");
    assert_eq!(
        paths,
        [
            format!("{UNIFIED}.size"),
            format!("{BRUSH}.use_pressure_size"),
            format!("{BRUSH}.strength"),
            format!("{BRUSH}.use_pressure_strength"),
            format!("{BRUSH}.{DIRECTION_IDENTIFIER}"),
        ]
    );
    assert_eq!(rows.iter().filter(|(row, _)| row.icon.is_some()).count(), 2, "two pressure toggles");
}

#[test]
fn the_sculpt_context_panel_reads_the_same_owners_as_the_brush_settings() {
    let mut engine = sculpting_cube();
    let shown = paint_context_panel_of(PaintMode::Sculpt).unwrap_or_else(|| panic!("sculpting has a context panel"));
    let paths = paths_of_panel(&engine.published_snapshot(), shown.tab, shown.popup.panel_id);

    assert_owned_by(&paths, "size", UNIFIED, BRUSH);
    assert_owned_by(&paths, "strength", BRUSH, UNIFIED);
    assert_owned_by(&paths, "use_pressure_size", BRUSH, UNIFIED);
    assert_owned_by(&paths, "auto_smooth_factor", BRUSH, UNIFIED);
}
