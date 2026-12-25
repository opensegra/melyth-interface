use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_application::engine_connection::connect_application_engine;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_content;
use melyth_interface::popup::melyth_shelf_spec::shelf_spec_of;
use melyth_interface::popup::melyth_shelf_spec::starting_shelf_view;
use melyth_operators::select_core::paint_brush_edits::PaintBrushReads;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_brush_shelf::apply_brush_shelf_command;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::shelf_view::ShelfView;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the host holds no engine"))
}

fn starting(content: &AssetShelfContent) -> ShelfView {
    starting_shelf_view(content)
}

#[test]
fn no_paint_mode_docks_no_brush_shelf() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    assert!(brush_shelf_content(&*engine.published_snapshot()).is_none());
}

fn sculpting_engine() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let context = ActionContext { window: None, source: Source::User };
    let added = Action::ObjectAdd(ObjectAddAction::AddCube {
        size_metres: Default::default(),
        generate_uvs: Default::default(),
        name: Default::default(),
        align: Default::default(),
        location_metres: Default::default(),
        reference_euler_radians: Default::default(),
        scale: Default::default(),
    });

    let _ = melyth_application::action_composition::apply_action(&mut engine, context, added);

    let _ = engine.toggle_sculpt_mode(Source::User);

    engine
}

#[test]
fn entering_sculpt_mode_docks_the_sculpt_shelf() {
    let mut engine = sculpting_engine();

    assert_eq!(
        brush_shelf_content(&*engine.published_snapshot()).map(|content| content.id),
        Some("brush_sculpt".to_owned()),
        "the sculpt shelf is docked only while a mesh is being sculpted"
    );
}

#[test]
fn the_sculpt_shelf_lists_the_reference_catalogs_and_marks_the_active_brush() {
    let content = AssetShelfContent::sculpt();
    let spec = shelf_spec_of(&*Engine::startup().published_snapshot(), &content, None, &starting(&content));

    assert_eq!(spec.catalogs, vec!["General", "Paint", "Simulation"]);
    assert_eq!(spec.shelf.as_deref(), Some("brush_sculpt"));
    assert_eq!(spec.chosen.as_deref(), Some("Draw"));
    assert!(spec.entries.iter().all(|entry| entry.drag_payload.is_none()));
}

#[test]
fn a_tile_press_chooses_the_brush_and_a_header_pick_moves_the_view() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let content = AssetShelfContent::sculpt();
    let mut view = starting(&content);

    assert!(apply_brush_shelf_command(&mut melyth.engine, &ShelfPick::Brush("Clay Strips".to_owned()), &mut view));
    assert_eq!(engine_of(&mut melyth).active_paint_brush(PaintMode::Sculpt).bundled.as_deref(), Some("Clay Strips"));

    assert!(apply_brush_shelf_command(&mut melyth.engine, &ShelfPick::Tab("Paint".to_owned()), &mut view));
    assert_eq!(view.tab, "Paint");
}
