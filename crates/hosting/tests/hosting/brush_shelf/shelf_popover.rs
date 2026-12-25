use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_engine_of;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface_draw::point_rect::PointRect;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::paint_brush_edits::PaintBrushReads;

use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::brush_shelf_popover::{applied_brush_shelf_pick, brush_shelf_popover_spec};

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the host holds no engine"))
}

fn window() -> PointRect {
    PointRect::new(0.0, 0.0, 1280.0, 773.0)
}

fn sculpting() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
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

    let _ = melyth_application::action_composition::apply_action(engine_of(&mut melyth), context, added);
    let _ = engine_of(&mut melyth).toggle_sculpt_mode(Source::User);

    melyth
}

#[test]
fn the_popover_shows_the_active_mode_s_brush_shelf_at_the_pointer() {
    let mut melyth = sculpting();
    let mut hosts = ScreenHosts::default();
    let pointer = PointRect::new(400.0, 300.0, 1.0, 1.0);
    let spec = brush_shelf_popover_spec(&mut melyth, &mut hosts, pointer, window());
    let spec = spec.unwrap_or_else(|| panic!("a sculpted mesh has a brush shelf"));

    let PopupContent::AssetShelf(shelf) = &spec.content else { panic!("the popover holds the asset shelf") };

    assert_eq!(shelf.shelf.as_deref(), Some("brush_sculpt"));
    assert!(!spec.closes_on_leave, "the reference keeps the shelf popover open until a click outside");
}

#[test]
fn no_paint_mode_opens_no_popover() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut hosts = ScreenHosts::default();

    assert!(brush_shelf_popover_spec(&mut melyth, &mut hosts, window(), window()).is_none());
}

#[test]
fn a_brush_picked_in_the_popover_becomes_the_active_brush() {
    let mut melyth = sculpting();
    let mut hosts = ScreenHosts::default();

    assert!(applied_brush_shelf_pick(&mut melyth, &mut hosts, &ShelfPick::Brush("Clay Strips".to_owned())));
    assert_eq!(engine_of(&mut melyth).active_paint_brush(PaintMode::Sculpt).bundled.as_deref(), Some("Clay Strips"));
}
