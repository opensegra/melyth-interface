use melyth_application::engine_connection::connect_application_engine;
use std::time::Instant;

use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::two_shot_preset::TwoShotPresetKind;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::workflow::WorkflowAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_interface::operations::l16_adaptive_ui::{NextEdit, suggest_next_edits_for_selection};
use melyth_interface::view_state::l16_guided_workflow::GuidedWorkflowBarState;
use melyth_io_core::perf::memory_budget::audit_memory_budget;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::session_preset_core::frame_pins::{camera_view_pose_of, frame_pins_of, frame_tangents_of, held_view_pose};
use melyth_geometry::screen_pinned_camera::{CameraEyePose, frame_point_of};
use glam::Vec3;
use melyth_actions::pipeline::PipelineAction;
use melyth_action_values::document::proposal::PartProposal;

fn apply(engine: &mut Engine, action: Action) {
    apply_action(engine, ActionContext { window: None, source: Source::User }, action)
        .unwrap_or_else(|error| panic!("{error}"));
}

fn spawn_cube(engine: &mut Engine, name: &str, location: [f32; 3]) -> PartId {
    apply(
        engine,
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(1.0),
            generate_uvs: Default::default(),
            name: Some(name.to_owned()),
            align: Default::default(),
            location_metres: Some(location),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    );
    let Some(part) = engine.document.project.parts().iter().find(|part| part.name == name) else { panic!("no part named {name}") };

    part.id
}

#[test]
fn workflows_suggestions_rpc_and_budgets() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let actor_a = spawn_cube(&mut engine, "ActorA", [-1.0, 0.0, 0.0]);
    let actor_b = spawn_cube(&mut engine, "ActorB", [1.0, 0.0, 0.0]);
    let camera = engine.document.project.active_scene().and_then(|scene| scene.camera).unwrap_or_else(|| panic!("startup camera"));
    let before = engine.document.project.part(camera).map(|part| part.transform);
    let step = engine.history.undo_history.position();

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::FrameTwoSubjects {
            subject_a: actor_a,
            subject_b: actor_b,
            preset: TwoShotPresetKind::OverTheShoulder,
            distance_m: Some(2.4),
        }),
    );
    assert_ne!(engine.document.project.part(camera).map(|part| part.transform), before);
    assert_eq!(engine.history.undo_history.position(), step + 1);

    apply(&mut engine, Action::Workflow(WorkflowAction::FindMostReadableView { part: Some(actor_a), aim_camera: None }));
    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::PlaceIntentActionBlock {
            kind: "jump".to_owned(),
            start_frame: 1,
            end_frame: 24,
            target_world: [0.0, 0.0, 1.5],
            jump_height_m: Some(0.8),
            style_snappy_to_smooth: Some(0.6),
            speed: None,
            weight: None,
            seat_part: None,
        }),
    );
    apply(&mut engine, Action::Workflow(WorkflowAction::RunAnimationCheck { part: Some(actor_a), auto_fix: Some(true) }));

    let bar = GuidedWorkflowBarState::evaluate(2, 2, true, 1, false, false, false);

    assert_eq!(bar.progress_label(), "5 of 6");
    assert!(bar.visible);
    apply(&mut engine, Action::Workflow(WorkflowAction::AdvanceGuidedWorkflow { dismiss: Some(false) }));
    apply(&mut engine, Action::Workflow(WorkflowAction::NewFromSample { sample: "bottle".to_owned() }));
    apply(&mut engine, Action::Workflow(WorkflowAction::BuildBugReport { property_path: Some("Material.Roughness".to_owned()) }));

    apply(&mut engine, Action::Pipeline(PipelineAction::ProposeParts {
        summary: Some("Add a sleeve".to_owned()),
        parts: vec![PartProposal {
            name: "Sleeve".to_owned(), info: Default::default(), regions: Vec::new(), reason: None,
        }],
    }));

    let generation = engine.tools.proposal_generation;
    let step = engine.history.undo_history.position();

    apply(&mut engine, Action::Workflow(WorkflowAction::ReviewProposalBatch { batch_id: generation.to_string(), accept: true }));
    assert!(engine.tools.proposal.is_none());
    assert!(engine.document.project.parts().iter().any(|part| part.name == "Sleeve"));
    assert_eq!(engine.history.undo_history.position(), step + 1);

    apply(&mut engine, Action::Workflow(WorkflowAction::CreateMacroFromHistory { macro_name: "BevelMirror".to_owned(), step_count: 3, keep_recorded_objects: None }));
    apply(&mut engine, Action::Workflow(WorkflowAction::GenerateLessonFromRecipe { recipe_name: "BevelMirror".to_owned() }));
    assert!(engine.document.project.texts().iter().any(|text| text.name.contains("BevelMirror") && text.contents().contains("1. ")));
    apply(&mut engine, Action::Workflow(WorkflowAction::GenerateVariantGallery { part: Some(actor_a), count: 4, fixed_height_m: Some(0.45), held_parameters: Vec::new() }));
    apply(&mut engine, Action::Workflow(WorkflowAction::SuggestNextEdits));
    apply(&mut engine, Action::Workflow(WorkflowAction::DescribeAccessibilityFocus));

    let edits = suggest_next_edits_for_selection(&["Sleeve.L"]);

    assert_eq!(edits.iter().map(|suggestion| suggestion.edit).collect::<Vec<_>>(), [NextEdit::MirrorPart]);

    let t_interact = Instant::now();

    apply(&mut engine, Action::Workflow(WorkflowAction::SuggestNextEdits));
    assert!(t_interact.elapsed().as_millis() < 50);

    let budget = audit_memory_budget(1_000_000, 18 * 1024 * 1024, 64 * 1024 * 1024, 0, 0);

    assert!(budget.within_peak_ceiling);
}

#[test]
fn keeping_two_subjects_framed_keys_the_camera_on_every_frame_in_one_undo_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let actor_a = spawn_cube(&mut engine, "KeptA", [-1.0, 0.0, 0.0]);
    let actor_b = spawn_cube(&mut engine, "KeptB", [1.0, 0.0, 0.0]);
    let scene = engine.document.project.active_scene().unwrap_or_else(|| panic!("scene"));
    let (camera, start, end, current) = (
        scene.camera.unwrap_or_else(|| panic!("startup camera")),
        scene.timing.frame_start,
        scene.timing.frame_end,
        scene.timing.frame_current,
    );
    let step = engine.history.undo_history.position();

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::KeepTwoSubjectsFramed {
            subject_a: actor_a,
            subject_b: actor_b,
            preset: TwoShotPresetKind::Profile,
            distance_m: Some(3.0),
        }),
    );

    let project = &engine.document.project;
    let action = project
        .anim_data_of(AnimatedOwner::Object(camera))
        .and_then(|animation| animation.action)
        .and_then(|id| project.action(id))
        .unwrap_or_else(|| panic!("the camera is keyed"));
    let keyed_frames = |path: &str| -> Vec<usize> {
        action.slots.iter().flat_map(|slot| slot.curves.iter()).filter(|curve| curve.path == path).map(|curve| curve.keys.len()).collect()
    };
    let frames = (end - start + 1) as usize;

    assert_eq!(keyed_frames("location"), vec![frames; 3]);
    assert!(!keyed_frames("rotation_euler").is_empty() || !keyed_frames("rotation_quaternion").is_empty());
    assert_eq!(engine.history.undo_history.position(), step + 1);
    assert_eq!(project.active_scene().map(|scene| scene.timing.frame_current), Some(current));

    let same_place = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Workflow(WorkflowAction::KeepTwoSubjectsFramed { subject_a: actor_a, subject_b: actor_a, preset: TwoShotPresetKind::TwoShot, distance_m: None }),
    );

    assert!(same_place.is_err(), "one subject twice is refused");
}

#[test]
fn pinned_points_stay_in_the_frame_as_the_camera_moves_and_clear_in_one_undo_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let camera = engine.document.project.active_scene().and_then(|scene| scene.camera).expect("a scene camera");
    let first = spawn_cube(&mut engine, "PinnedA", [0.0, 0.0, 0.0]);
    let second = spawn_cube(&mut engine, "PinnedB", [1.0, 0.5, 0.0]);
    let steps = engine.history.undo_history.position();

    for part in [first, second] {
        apply(
            &mut engine,
            Action::Workflow(WorkflowAction::PinPointInFrame { camera: None, world_point_metres: None, part: Some(part), frame_point: None }),
        );
    }

    let pins = frame_pins_of(&engine.document.project, camera);
    let tangents = frame_tangents_of(&engine, camera).expect("a perspective camera");
    let viewed = camera_view_pose_of(&mut engine, camera).expect("camera pose");
    let (held_eye, held_rotation) =
        held_view_pose(&engine, camera, viewed.eye + Vec3::new(0.4, 0.2, -0.3), viewed.rotation).expect("two pins hold after a move");

    assert_eq!(pins.len(), 2);
    assert_eq!(engine.history.undo_history.position(), steps + 2);
    for pin in &pins {
        let seen = frame_point_of(CameraEyePose { eye: held_eye, rotation: held_rotation }, tangents, pin.world_point).expect("in front");

        assert!((seen - pin.frame_point).length() < 1e-3, "{seen:?} drifted from {:?}", pin.frame_point);
    }

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::PinPointInFrame { camera: None, world_point_metres: Some([0.0, 1.0, 0.0]), part: None, frame_point: None }),
    );

    let refused = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Workflow(WorkflowAction::PinPointInFrame { camera: None, world_point_metres: Some([0.5, 0.0, 0.5]), part: None, frame_point: None }),
    );

    assert_eq!(refused.err().map(|error| error.kind()), Some("frame_pins_too_many"));

    apply(&mut engine, Action::Workflow(WorkflowAction::ClearFramePins { camera: None }));
    assert!(frame_pins_of(&engine.document.project, camera).is_empty());

    engine.history.undo_history.undo(&mut engine.document.project).expect("undo");
    assert_eq!(frame_pins_of(&engine.document.project, camera).len(), 3);
}


#[test]
fn an_ai_clients_two_edits_are_rejected_together_by_the_user_and_one_undo_restores_them() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let client = || ActionContext { window: None, source: Source::Client("assistant".to_owned()) };
    let parts_before = engine.document.project.parts().len();

    for name in ["Left", "Right"] {
        let add = Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(1.0),
            generate_uvs: Default::default(),
            name: Some(name.to_owned()),
            align: Default::default(),
            location_metres: Some([0.0, 0.0, 0.0]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        });

        apply_action(&mut engine, client(), add).unwrap_or_else(|error| panic!("{error}"));
    }

    let Some(change_set) = engine.history.undo_history.client_change_set() else { panic!("the client's edits are a change set") };

    let step_count = change_set.step_count();

    assert!(step_count >= 2, "each add is at least one step, got {step_count}");

    let stale = Action::Workflow(WorkflowAction::ReviewClientChanges { step_count: step_count + 1, keep: false });

    assert!(apply_action(&mut engine, ActionContext { window: None, source: Source::User }, stale).is_err(), "a stale count is refused");

    let by_client = Action::Workflow(WorkflowAction::ReviewClientChanges { step_count, keep: false });

    assert!(apply_action(&mut engine, client(), by_client).is_err(), "the client cannot review its own edits");

    apply(&mut engine, Action::Workflow(WorkflowAction::ReviewClientChanges { step_count, keep: false }));

    assert_eq!(engine.document.project.parts().len(), parts_before, "one rejection removes both cubes");
    assert!(engine.history.undo_history.client_change_set().is_none());

    engine.undo().unwrap_or_else(|error| panic!("{error}"));

    let names: Vec<_> = engine.document.project.parts().iter().map(|part| part.name.as_str()).collect();

    assert!(names.contains(&"Left") && names.contains(&"Right"), "one undo brings both back: {names:?}");
}
