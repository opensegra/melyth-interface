use melyth_application::engine_connection::connect_application_engine;
use glam::{Mat4, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::property_scope::PropertyScope;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_actions::workflow::WorkflowAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::session_pick_core::selected_property_edit::SelectedPropertyEditEngine;
use melyth_operators::session_preset_core::l16_anim_markers::{
    CHECK_MARKER_PREFIX, block_markers, finding_markers, markers_replacing_prefix,
};
use melyth_operators::session_preset_core::l16_anim_scene::{
    LimbSegment, ScenePropBox, box_pairs, check_limbs_against_props, is_limb_bone_name, nearest_seat, world_box_of,
};
use melyth_operators::session_preset_core::l16_anim_ui::{
    AnimCheckFootSide, AnimCheckProblemKind, BakedMotionFrame, IntentActionBlockKind, IntentActionBlockSpec,
    apply_minimal_anim_fix, bake_intent_action_block, gravity_jump_air_time_sec, run_animation_check,
};
use melyth_operators::session_preset_core::l16_motion_keys::latest_baked_motion;

const FPS: f32 = 24.0;
const EARTH_GRAVITY: f32 = 9.81;

fn block(kind: IntentActionBlockKind, end_frame: u32, target_world: [f32; 3]) -> IntentActionBlockSpec {
    IntentActionBlockSpec {
        kind,
        start_frame: 1,
        end_frame,
        target_world,
        jump_height_m: 0.8,
        speed: 1.0,
        weight: 1.0,
        style_snappy_to_smooth: 0.6,
        seat_hip_height_m: None,
    }
}

#[test]
fn walk_block_keeps_planted_feet_still_and_moves_the_root() {
    let frames =
        bake_intent_action_block(&block(IntentActionBlockKind::WalkTo, 49, [0.0, 0.0, 3.0]), FPS, EARTH_GRAVITY);
    let report = run_animation_check(&frames, &[], 1.0);
    let slides = report.findings.iter().filter(|finding| finding.kind == AnimCheckProblemKind::FootSliding).count();
    let last = frames.last().expect("frames");

    assert_eq!(slides, 0);
    assert!((last.root_pos[2] - 3.0).abs() < 1.0e-4);
    assert!(frames.iter().any(|frame| frame.left_planted != frame.right_planted));
}

#[test]
fn jump_block_airtime_follows_gravity_and_has_a_crouch_and_landing() {
    let spec = block(IntentActionBlockKind::Jump, 24, [0.0, 0.0, 1.5]);
    let frames = bake_intent_action_block(&spec, FPS, EARTH_GRAVITY);
    let airborne = frames.iter().filter(|frame| !frame.left_planted).count() as f32;
    let expected = gravity_jump_air_time_sec(spec.jump_height_m, EARTH_GRAVITY) * FPS;
    let lowest_hip = frames.iter().map(|frame| frame.root_pos[1]).fold(f32::MAX, f32::min);
    let report = run_animation_check(&frames, &[], 1.0);

    assert!((airborne - expected).abs() <= 1.5);
    assert!(lowest_hip < 0.9);
    assert!(report.findings.iter().all(|finding| finding.kind != AnimCheckProblemKind::FootSliding));
    assert!((frames.last().expect("frames").root_pos[2] - 1.5).abs() < 1.0e-4);
}

#[test]
fn sit_block_leans_in_before_lowering_and_keeps_feet_planted() {
    let frames =
        bake_intent_action_block(&block(IntentActionBlockKind::SitOn, 25, [0.0, 0.0, -0.3]), FPS, EARTH_GRAVITY);
    let highest_hip = frames.iter().map(|frame| frame.root_pos[1]).fold(f32::MIN, f32::max);
    let report = run_animation_check(&frames, &[], 1.0);

    assert!(highest_hip > 0.9);
    assert!(frames.iter().all(|frame| frame.left_planted && frame.right_planted));
    assert!(report.findings.iter().all(|finding| finding.kind != AnimCheckProblemKind::FootSliding));
}

#[test]
fn right_foot_slide_fix_moves_the_right_foot_back_by_the_slide() {
    let planted = |right_x: f32| BakedMotionFrame {
        frame: 1,
        root_pos: [0.0, 0.9, 0.0],
        left_foot_pos: [-0.12, 0.0, 0.0],
        right_foot_pos: [right_x, 0.0, 0.0],
        left_planted: true,
        right_planted: true,
    };
    let mut frames = vec![planted(0.12), BakedMotionFrame { frame: 2, ..planted(0.14) }];
    let report = run_animation_check(&frames, &[], 1.0);
    let finding =
        report.findings.iter().find(|finding| finding.kind == AnimCheckProblemKind::FootSliding).expect("slide");

    assert_eq!(finding.foot_side, Some(AnimCheckFootSide::Right));
    assert!((finding.magnitude_mm - 20.0).abs() < 0.01);

    apply_minimal_anim_fix(&mut frames[1], finding);

    assert!((frames[1].right_foot_pos[0] - 0.12).abs() < 1.0e-5);
    assert!((frames[1].left_foot_pos[0] + 0.12).abs() < 1.0e-5);
}

#[test]
fn placed_block_bakes_to_keys_and_the_check_reads_them_back() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let context = || ActionContext { window: None, source: Source::User };

    assert!(
        apply_action(
            &mut engine,
            context(),
            Action::Workflow(WorkflowAction::RunAnimationCheck { part: None, auto_fix: None })
        )
        .is_err()
    );

    apply_action(
        &mut engine,
        context(),
        Action::Workflow(WorkflowAction::PlaceIntentActionBlock {
            kind: "walk_to".to_owned(),
            start_frame: 1,
            end_frame: 49,
            target_world: [0.0, 0.0, 3.0],
            jump_height_m: None,
            style_snappy_to_smooth: None,
            speed: None,
            weight: None,
            seat_part: None,
        }),
    )
    .expect("place block");

    let (name, frames) = latest_baked_motion(&engine).expect("baked motion");

    assert_eq!(name, "Walk To 1-49");
    assert_eq!(frames.len(), 49);
    assert!((frames[48].root_pos[2] - 3.0).abs() < 1.0e-4);

    apply_action(
        &mut engine,
        context(),
        Action::Workflow(WorkflowAction::RunAnimationCheck { part: None, auto_fix: Some(true) }),
    )
    .expect("check");
}

fn airborne_frames_of_a_placed_jump(engine: &mut Engine) -> usize {
    apply_action(
        engine,
        ActionContext { window: None, source: Source::User },
        Action::Workflow(WorkflowAction::PlaceIntentActionBlock {
            kind: "jump".to_owned(),
            start_frame: 1,
            end_frame: 24,
            target_world: [0.0, 0.0, 1.0],
            jump_height_m: Some(0.8),
            style_snappy_to_smooth: None,
            speed: None,
            weight: None,
            seat_part: None,
        }),
    )
    .unwrap_or_else(|error| panic!("place jump: {error}"));

    let (_, frames) = latest_baked_motion(engine).unwrap_or_else(|| panic!("baked jump"));

    frames.iter().filter(|frame| !frame.left_planted).count()
}

fn set_scene_gravity(engine: &mut Engine, gravity: [f64; 3]) {
    let path = PropertyPath::parse("scene.gravity").unwrap_or_else(|error| panic!("{error}"));

    engine
        .set_property(&path, PropertyValue::Floats(gravity.to_vec()), PropertyScope::Active, Source::User, None)
        .unwrap_or_else(|error| panic!("scene.gravity: {error}"));
}

#[test]
fn a_placed_jump_stays_in_the_air_as_long_as_the_scene_s_own_gravity_says() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut earth = Engine::startup();

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut moon = Engine::startup();

    set_scene_gravity(&mut moon, [0.0, 0.0, -1.62]);

    let on_earth = airborne_frames_of_a_placed_jump(&mut earth) as f32;
    let on_moon = airborne_frames_of_a_placed_jump(&mut moon) as f32;

    assert!((on_earth - gravity_jump_air_time_sec(0.8, EARTH_GRAVITY) * FPS).abs() <= 1.5, "{on_earth}");
    assert!((on_moon - gravity_jump_air_time_sec(0.8, 1.62) * FPS).abs() <= 1.5, "{on_moon}");
}

#[test]
fn a_jump_in_a_scene_without_gravity_is_refused() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    set_scene_gravity(&mut engine, [0.0, 0.0, 0.0]);

    let placed = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Workflow(WorkflowAction::PlaceIntentActionBlock {
            kind: "jump".to_owned(),
            start_frame: 1,
            end_frame: 24,
            target_world: [0.0, 0.0, 1.0],
            jump_height_m: None,
            style_snappy_to_smooth: None,
            speed: None,
            weight: None,
            seat_part: None,
        }),
    );

    assert!(placed.is_err());
}

fn chair_box(part: u64) -> ScenePropBox {
    ScenePropBox { part: PartId(part), low: [-0.25, 0.0, 0.75], high: [0.25, 0.45, 1.25] }
}

#[test]
fn sit_block_lowers_the_hips_to_the_seat_surface_height() {
    let mut spec = block(IntentActionBlockKind::SitOn, 25, [0.0, 0.0, 1.0]);

    spec.seat_hip_height_m = Some(0.55);

    let frames = bake_intent_action_block(&spec, FPS, EARTH_GRAVITY);

    assert!((frames.last().expect("frames").root_pos[1] - 0.55).abs() < 1.0e-4);
}

#[test]
fn the_nearest_seat_within_reach_is_chosen_and_names_the_hip_height() {
    let boxes = [chair_box(7), ScenePropBox { part: PartId(8), low: [4.0, 0.0, 4.0], high: [4.5, 0.5, 4.5] }];
    let seat = nearest_seat(&boxes, [0.1, 0.0, 0.9], None).expect("seat");

    assert_eq!(seat.part, PartId(7));
    assert!((seat.centre_z - 1.0).abs() < 1.0e-6);
    assert!((seat.hip_height_m - 0.55).abs() < 1.0e-6);
    assert!(nearest_seat(&boxes, [9.0, 0.0, 9.0], None).is_none());
    assert_eq!(nearest_seat(&boxes, [9.0, 0.0, 9.0], Some(PartId(8))).expect("requested").part, PartId(8));
}

#[test]
fn a_world_box_covers_the_moved_corners_of_a_local_box() {
    let (low, high) =
        world_box_of(Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0)), Vec3::splat(-0.5), Vec3::splat(0.5));

    assert_eq!(low, [0.5, 1.5, 2.5]);
    assert_eq!(high, [1.5, 2.5, 3.5]);
}

#[test]
fn backdrops_and_limb_bones_are_told_apart_by_name() {
    use melyth_operators::view_tools::backdrop::is_backdrop_name;

    assert!(is_backdrop_name("Ground Plane"));
    assert!(!is_backdrop_name("Armchair"));
    assert!(is_limb_bone_name("upper_arm.L"));
    assert!(is_limb_bone_name("Hand.R"));
    assert!(!is_limb_bone_name("spine"));
}

#[test]
fn an_arm_through_an_armrest_is_found_and_pushed_out_the_nearest_face() {
    let armrest = ([0.2, 0.5, 0.75], [0.3, 0.7, 1.25]);
    let arm = LimbSegment { bone_name: "forearm.R".to_owned(), head: [0.0, 0.6, 1.0], tail: [0.28, 0.6, 1.0] };
    let clear = LimbSegment { bone_name: "forearm.L".to_owned(), head: [-0.1, 0.9, 1.0], tail: [-0.3, 0.9, 1.0] };
    let findings = check_limbs_against_props(12, &[arm, clear], &[armrest]);

    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].frame, 12);
    assert_eq!(findings[0].kind, AnimCheckProblemKind::LimbThroughProp);
    assert!(findings[0].fix_delta[0] < 0.0);
    assert!(!findings[0].kind.is_fixable_in_baked_motion());
}

#[test]
fn the_seat_box_can_be_left_out_of_the_prop_boxes_the_check_receives() {
    let boxes = [chair_box(7), chair_box(9)];

    assert_eq!(box_pairs(&boxes, Some(PartId(7))).len(), 1);
    assert_eq!(box_pairs(&boxes, None).len(), 2);
}

#[test]
fn findings_become_one_marker_per_frame_and_kind_and_replace_the_last_run() {
    let mut frames: Vec<BakedMotionFrame> = Vec::new();

    for (frame, left_x) in [(1_u32, 0.0_f32), (2, 0.01), (3, 0.02)] {
        frames.push(BakedMotionFrame {
            frame,
            root_pos: [0.0, 0.9, 0.0],
            left_foot_pos: [left_x, 0.0, 0.0],
            right_foot_pos: [0.12, 0.0, 0.0],
            left_planted: true,
            right_planted: true,
        });
    }

    let report = run_animation_check(&frames, &[], 1.0);
    let markers = finding_markers(&report.findings);

    assert_eq!(markers.len(), 2);
    assert!(markers.iter().all(|marker| marker.name.starts_with(CHECK_MARKER_PREFIX)));

    let kept = block_markers("Walk To", 1, 49);
    let replaced = markers_replacing_prefix(
        &markers_replacing_prefix(&kept, CHECK_MARKER_PREFIX, markers.clone()),
        CHECK_MARKER_PREFIX,
        Vec::new(),
    );

    assert_eq!(replaced, kept);
    assert_eq!(kept[1].frame, 49);
}

#[test]
fn a_foot_below_the_floor_is_measured_in_millimetres_and_lifted_by_that_depth() {
    let mut frames = vec![BakedMotionFrame {
        frame: 4,
        root_pos: [0.0, 0.88, 0.0],
        left_foot_pos: [-0.12, -0.02, 0.0],
        right_foot_pos: [0.12, 0.0, 0.0],
        left_planted: true,
        right_planted: true,
    }];
    let report = run_animation_check(&frames, &[], 1.0);
    let finding =
        report.findings.iter().find(|finding| finding.kind == AnimCheckProblemKind::FloorPenetration).expect("sinks");

    assert_eq!(finding.frame, 4);
    assert!((finding.magnitude_mm - 20.0).abs() < 0.01);

    apply_minimal_anim_fix(&mut frames[0], finding);

    assert!(frames[0].left_foot_pos[1].abs() < 1.0e-5);
    assert!(run_animation_check(&frames, &[], 1.0).findings.is_empty());
}

#[test]
fn hips_outside_the_feet_are_off_balance_and_moved_back_to_the_support_edge_only() {
    let mut frames = vec![BakedMotionFrame {
        frame: 9,
        root_pos: [0.5, 0.9, 0.0],
        left_foot_pos: [-0.12, 0.0, 0.0],
        right_foot_pos: [0.12, 0.0, 0.0],
        left_planted: true,
        right_planted: true,
    }];
    let report = run_animation_check(&frames, &[], 1.0);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.kind == AnimCheckProblemKind::BalanceOutOfSupport)
        .expect("off balance");

    assert!((finding.magnitude_mm - 230.0).abs() < 0.1);

    apply_minimal_anim_fix(&mut frames[0], finding);

    assert!((frames[0].root_pos[0] - 0.27).abs() < 1.0e-5);
    assert!(run_animation_check(&frames, &[], 1.0).findings.is_empty());
}
