use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_viewport_chrome::l16_form_commands::applied_l16_form;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::l16_form_command::L16FormCommand;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::volume_mesh_operators::tetrahedralize;
use melyth_screen_values::l16_ui_tools::CutAwayAxis;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

const HEIGHT_TOLERANCE_METRES: f32 = 1.0e-4;

fn cut_heights(state: &L16ToolsHostState) -> Vec<f32> {
    state.cut_away_segments.iter().flatten().map(|point| point[2]).collect()
}

fn shown_at(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, depth_eighths: u8) -> bool {
    applied_l16_form(melyth, state, &L16FormCommand::ShowCutAway { axis: CutAwayAxis::Z, depth_eighths })
}

#[test]
fn a_cut_away_slices_the_cubes_tetrahedra_on_one_plane_steps_deeper_and_hides() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut state = L16ToolsHostState::default();

    assert!(!shown_at(&mut melyth, &mut state, 4), "a mesh without tetrahedra has nothing to cut");
    assert!(state.view.cut_away.is_none());

    tetrahedralize(engine_of(&mut melyth), None, (Some(0.5), None), Source::User)
        .unwrap_or_else(|error| panic!("{error}"));

    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(shown_at(&mut melyth, &mut state, 4));

    let middle = cut_heights(&state);
    let shown = state.view.cut_away.unwrap_or_else(|| panic!("the cut is shown"));

    assert!(!middle.is_empty() && shown.cut_tetrahedra > 0 && !shown.over_budget, "{shown:?}");
    assert!(middle.iter().all(|height| (height - middle[0]).abs() < HEIGHT_TOLERANCE_METRES), "one plane");

    assert!(shown_at(&mut melyth, &mut state, 6));

    let deeper = cut_heights(&state);

    assert!(deeper.iter().all(|height| *height > middle[0] + HEIGHT_TOLERANCE_METRES), "6/8 lies above 4/8");
    assert_eq!(state.view.cut_away.map(|view| view.depth_eighths), Some(6));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps, "showing a cut adds no undo step");

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::HideCutAway));
    assert!(state.cut_away_segments.is_empty() && state.view.cut_away.is_none() && state.cut_away_source.is_none());
}
