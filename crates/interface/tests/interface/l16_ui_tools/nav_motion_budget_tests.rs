use melyth_application::engine_connection::connect_application_engine;
use melyth_action_values::document::sewing_pattern::{GarmentSide, PatternPiece};
use std::time::Instant;

use melyth_action_values::document::part::id::PartId;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::heap_tally::counted_allocator::CountedAllocator;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::viewport_chrome::l16_viewport_tool_overlays::draw_viewport_tool_overlays;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_screen_values::l16_ui_tools::{
    AlignmentGuideSpec, L16ViewportTool, L16ViewportToolsViewState, PlayModeViewState, decode_trackpad_object_gesture,
    snap_to_alignment_guides, step_play_mode_input,
};

fn apply(engine: &mut Engine, action: Action) {
    apply_action(engine, ActionContext { window: None, source: Source::User }, action)
        .unwrap_or_else(|error| panic!("{error}"));
}

fn spawn_cube(engine: &mut Engine, name: &str) -> PartId {
    apply(
        engine,
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(2.0),
            generate_uvs: Default::default(),
            name: Some(name.to_owned()),
            align: Default::default(),
            location_metres: Some([0.0, 0.0, 0.0]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    );
    let Some(part) = engine.document.project.parts().iter().find(|part| part.name == name) else { panic!("no part named {name}") };

    part.id
}

#[test]
fn nav_cloth_motion_save_load_and_latency_heap_budgets_chain() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let actor = spawn_cube(&mut engine, "Actor");

    apply(
        &mut engine,
        Action::UiTools(UiToolsAction::ApplyTrackpadObjectGesture {
            finger_count: 2,
            delta_xy: [10.0, -5.0],
            twist_rad: Some(0.25),
            lift_delta: None,
        }),
    );
    assert!(engine.document.project.part(actor).expect("actor").transform.translation_metres[0] > 0.05);
    apply(&mut engine, Action::Interface(InterfaceAction::Undo));
    assert!(engine.document.project.part(actor).expect("actor").transform.translation_metres[0].abs() < 1e-4);

    apply(
        &mut engine,
        Action::UiTools(UiToolsAction::DrapeSewingPattern {
            part_name: Some("Tunic".to_owned()),
            pieces: vec![PatternPiece { outline_metres: vec![[-0.3, 0.0], [0.3, 0.0], [0.3, 0.6], [-0.3, 0.6]], side: GarmentSide::Front }],
            seams: Vec::new(),
            body_part: None,
            drape_height_m: Some(1.0),
        }),
    );
    apply(
        &mut engine,
        Action::UiTools(UiToolsAction::BuildPlushFromSketch {
            outline_2d: vec![[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]],
            inflation_m: Some(0.15),
        }),
    );
    apply(
        &mut engine,
        Action::UiTools(UiToolsAction::StepPlayModeController {
            part: Some(actor),
            move_axis: [0.0, 1.0],
            run: Some(true),
            jump: Some(false),
            crouch: Some(false),
            record: Some(true),
            dt_s: Some(1.0 / 60.0),
        }),
    );
    apply(
        &mut engine,
        Action::UiTools(UiToolsAction::ApplyMotionDoodle {
            part: Some(actor),
            stroke_px: vec![[0.0, 0.0], [40.0, 40.0], [80.0, 0.0]],
            draw_duration_s: Some(0.8),
        }),
    );

    assert!(!engine.history.published.take().is_empty() || engine.history.undo_history.can_undo());

    let save_path = std::env::temp_dir().join("l16_ui_tools_roundtrip.melyth");

    apply(&mut engine, Action::File(FileAction::Save { path: save_path.clone() }));
    apply(
        &mut engine,
        Action::File(FileAction::Open {
            path: save_path.clone(),
            load_ui: false,
        }),
    );

    let _ = std::fs::remove_file(&save_path);

    assert!(engine.document.project.parts().iter().any(|p| p.name == "Tunic"));

    let mut view_state = L16ViewportToolsViewState {
        active_tool: L16ViewportTool::AlignmentGuides,
        touch_box_visible: true,
        ..L16ViewportToolsViewState::default()
    };
    let mut play = PlayModeViewState::default();
    let t_interact = Instant::now();

    for _ in 0..100 {
        let _ = decode_trackpad_object_gesture(2, [4.0, 2.0], 0.1, 0.0, 0.02);
        let _ = snap_to_alignment_guides([1.05, 0.0, 0.0], [0.0, 0.0, 0.0], &AlignmentGuideSpec::default(), 0.2);

        step_play_mode_input(&mut play, [0.5, 0.8], false, false, false, false, 1.0 / 60.0);
    }

    let interact_per_call_ms = t_interact.elapsed().as_secs_f64() * 1000.0 / 100.0;

    assert!(interact_per_call_ms < 1.0, "interaction budget exceeded: {interact_per_call_ms:.3} ms");

    view_state.active_tool = L16ViewportTool::HdriSunHandle;

    let rect = PointRect { x: 0.0, y: 0.0, width: 1280.0, height: 720.0 };
    let t_draw = Instant::now();

    for _ in 0..100 {
        let mut draw_list = DrawList { background: None, items: Vec::with_capacity(64) };
        draw_viewport_tool_overlays(&view_state, rect, &mut draw_list);
    }

    let draw_per_call_ms = t_draw.elapsed().as_secs_f64() * 1000.0 / 100.0;

    assert!(draw_per_call_ms < 2.0, "draw budget exceeded: {draw_per_call_ms:.3} ms");

    let peak_mb = CountedAllocator::in_use() as f64 / (1024.0 * 1024.0);

    assert!(peak_mb < 130.0, "heap budget exceeded: {peak_mb:.2} MB");
}
