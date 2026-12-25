use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_action_values::document::reference::ViewKind;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use glam::{Quat, Vec3};
use melyth_actions::interface::interface_actions::InterfaceAction;

use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::data_blocks::armature::Bone;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::data_blocks::armature_pose::PoseChannel;
use melyth_action_values::rigging::driver::drivers_fcurve::FCurve;
use melyth_interface::viewport_chrome::l16_form_command::MotionDetailSource;
use melyth_operators::armature_motion_clips::{commit_armature_clip, keys_of};
use melyth_hosting::ffi_viewport_chrome::tool_row_actions::pattern_svg_row_action;
use melyth_operators::l16_animation_row_values::{record_creature_motion_row_action, recorded_motion_names};
use melyth_video_editing_core::audio_mix_core::pcm_buffer::PcmBuffer;
use melyth_actions::media_action::MediaAction;
use melyth_video_editing_core::media_core::media_backend::MediaBackend;
use melyth_action_values::video_editing::media_backend_kind::MediaBackendKind;
use melyth_action_values::video_editing::mixdown_kinds::{MixdownCodec, MixdownContainer, SampleFormat};
use melyth_video_editing_core::media_core::mixdown_settings::MixdownSettings;
use melyth_video_editing_core::media_native_tools::native_backend::NativeBackend;
use melyth_application::session_client_core::job_runner::advance_jobs;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

const SAMPLE_RATE_HZ: u32 = 48_000;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_foundation::mesh::angle_between_rotations;
use melyth_foundation::mesh::{AttributeValues, MATERIAL_INDEX};
use melyth_operators::session_action_core::action_registry::side_slotted_addition::SIDE_SLOTTED_ADDITION_LABEL;
use melyth_operators::session_material_core::side_material_slots::SIDE_SLOT_NAMES;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::file_select_actions::applied_file_select;
use melyth_hosting::ffi_viewport_chrome::l16_form_commands::{applied_l16_form, draw_tool_stroke, refresh_pattern_editor};
use melyth_interface::view_state::file_select_operation::{FileSelectOperation, FileSelectProperties};
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::chrome_command::GesturePhase;
use melyth_interface::viewport_chrome::l16_form_command::{GuideChoice, L16FormCommand, PhysicsDialStep, SlottedPrimitive, TcbPreset, WobblePace, WobblePreset};
use melyth_actions::operator_ids::Action;
use melyth_actions::workflow::WorkflowAction;
use melyth_hosting::ffi_editor_snapshots::melyth_image_editor_snapshot::apply_image_editor_typed;
use melyth_hosting::ffi_viewport_chrome::l16_tool_commands::{
    applied_l16_tool_command, moved_objects_by_trackpad, turned_objects_by_trackpad,
};
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_screen_values::l16_ui_tools::TrackpadDrives;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::image_editor::engine_request::ImageEditorCommand;
use melyth_interface::text_editors::info_log::{InfoLog, InfoReportKind};
use melyth_operators::session_preset_core::scene_rendering::rendered_size;
use melyth_operators::action_context::ActionContext;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::rigging::idle_personality::IdlePersonality;
use melyth_actions::data::data_actions::data_action::DataAction;
use melyth_action_values::animation_core_values::keying_targets::KeyTarget;
use melyth_actions::actions_animation::animation_actions::AnimationAction;
use melyth_operators::l16_animation_row_values::{
    creature_play_row_action, dance_sync_row_action, drape_pattern_row_action, motion_detail_from_action_row_action,
    hand_over_row_action, natural_idle_row_action, project_action_names, text_pose_row_action,
};
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_action_values::rigging::part_selection::RegionSelect;
use melyth_actions::mesh::mesh_surface_actions::mesh_surface_action::MeshStyle;
use melyth_screen_values::l16_ui_tools::L16ViewportTool;

fn drawn_stroke(state: &mut L16ToolsHostState, points: &[[f32; 2]]) {
    let Some((first, rest)) = points.split_first() else { return };
    let Some((last, middle)) = rest.split_last() else { return };

    draw_tool_stroke(state, GesturePhase::Begin, *first);

    for point in middle {
        draw_tool_stroke(state, GesturePhase::Move, *point);
    }

    draw_tool_stroke(state, GesturePhase::End, *last);
}

fn square(origin: [f32; 2]) -> Vec<[f32; 2]> {
    let [x, y] = origin;

    vec![[x, y], [x + 200.0, y], [x + 200.0, y + 200.0], [x, y + 200.0], [x, y]]
}

fn sewn_front_and_back(state: &mut L16ToolsHostState, melyth: &mut MelythEngine) {
    state.view.active_tool = L16ViewportTool::SewingPattern2d;
    drawn_stroke(state, &square([0.0, 0.0]));
    applied_l16_form(melyth, state, &L16FormCommand::TogglePatternSide);
    drawn_stroke(state, &square([400.0, 0.0]));
    drawn_stroke(state, &[[200.0, 100.0], [200.0, 100.0]]);
    drawn_stroke(state, &[[400.0, 100.0], [400.0, 100.0]]);
}

#[test]
fn the_drape_row_drapes_the_pieces_and_seams_drawn_in_the_pattern_editor() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();

    sewn_front_and_back(&mut state, &mut melyth);

    let pattern = state.view.pattern_editor.clone();
    let gathered = drape_pattern_row_action(melyth.engine.published_snapshot().as_ref(), pattern.pieces.clone(), pattern.seams.clone());

    assert_eq!(pattern.pieces.len(), 2);
    assert_eq!(pattern.seams.len(), 1);
    assert!(matches!(
        gathered,
        Some(Action::UiTools(UiToolsAction::DrapeSewingPattern { ref pieces, ref seams, .. })) if *pieces == pattern.pieces && *seams == pattern.seams
    ));
    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::DrapePattern));
}

#[test]
fn the_doodle_preview_row_reads_the_stroke_drawn_with_the_motion_doodle_tool() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();

    state.view.active_tool = L16ViewportTool::MotionDoodle;
    drawn_stroke(&mut state, &[[0.0, 0.0], [60.0, -10.0], [120.0, 0.0], [180.0, -10.0]]);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PreviewMotionDoodle));
}

#[test]
fn the_pattern_svg_and_dance_rows_ask_for_their_file_through_the_file_browser() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();

    assert!(!applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ExportPatternSvg));
    assert_eq!(melyth.file_select_wanted.as_ref().map(|asked| asked.operation.clone()), Some(FileSelectOperation::ExportPatternSvg));

    assert!(!applied_l16_form(&mut melyth, &mut state, &L16FormCommand::SyncDanceToMusic));
    assert_eq!(melyth.file_select_wanted.as_ref().map(|asked| asked.operation.clone()), Some(FileSelectOperation::DanceMusic));

    let no_dance = applied_file_select(
        &mut melyth,
        &FileSelectOperation::DanceMusic,
        &["/tmp/beats.wav".to_owned()],
        FileSelectProperties::default(),
    );

    assert!(!no_dance, "with no active action there is no dance to sync");
    assert!(matches!(
        pattern_svg_row_action("/tmp/pattern.svg".into()),
        Action::UiTools(UiToolsAction::ExportSewingPatternSvg { part: None, .. })
    ));
}

#[test]
fn the_creature_row_plays_the_picked_motion_on_the_active_armature() {
    let mut melyth = connected_melyth();
    let performed = apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddArmature {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let armature = performed.created().first().copied().unwrap_or_default();

    let part = PartId(armature);
    let mut rig = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .armature_of(part)
        .cloned()
        .expect("armature");
    let mut bones = vec![Bone::new("spine", [0.0, -0.3, 0.6], [0.0, 0.3, 0.6])];

    for (side, x) in [("L", 0.1), ("R", -0.1)] {
        let thigh = bones.len() as u32;

        bones.push(Bone { parent: Some(0), ..Bone::new(&format!("thigh.{side}"), [x, 0.0, 0.6], [x, 0.0, 0.3]) });
        bones.push(Bone {
            parent: Some(thigh),
            use_connect: true,
            ..Bone::new(&format!("shin.{side}"), [x, 0.0, 0.3], [x, -0.02, 0.02])
        });
    }

    rig.bones = bones;
    engine_of(&mut melyth).execute(Command::SetArmature { armature: Box::new(rig) }, Source::User, None).expect("rig");

    let mut travel = FCurve::new(r#"pose.bones["spine"].location"#, 0);

    travel.keys = keys_of([(1.0, 0.0), (6.0, 0.1)].into_iter());
    commit_armature_clip(engine_of(&mut melyth), (part, "Stomp"), vec![travel], Source::User, "Step").expect("clip");
    assert!(recorded_motion_names(melyth.engine.published_snapshot().as_ref()).is_empty());

    let record = record_creature_motion_row_action(melyth.engine.published_snapshot().as_ref()).expect("record");

    apply_action(engine_of(&mut melyth), ActionContext { window: None, source: Source::User }, record).expect("recorded");

    let recordings = recorded_motion_names(melyth.engine.published_snapshot().as_ref());

    assert_eq!(recordings, ["Stomp (any body)"]);

    let motion_action = recordings[0].clone();
    let steps = engine_of(&mut melyth).history.undo_history.position();
    let form = L16FormCommand::PlayCreatureMotion { motion_action: motion_action.clone() };

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &form));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert!(project_action_names(melyth.engine.published_snapshot().as_ref()).iter().any(|name| name.starts_with("Stomp (any body) on ")));

    let gathered = creature_play_row_action(melyth.engine.published_snapshot().as_ref(), &motion_action);
    let shown = format!("{gathered:?}");

    assert!(matches!(gathered, Some(Action::Rigging(_))), "{shown}");
    assert!(shown.contains("PlayCreatureAgnosticAnimation"), "{shown}");
    assert!(shown.contains(&format!("armature_part: {armature}")), "{shown}");
    assert!(shown.contains("\"Stomp (any body)\""), "{shown}");
}

#[test]
fn a_line_of_action_drawn_up_and_to_the_right_leans_the_spine_and_keeps_it_straight_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let performed = apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddArmature {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let part = PartId(performed.created().first().copied().unwrap_or_default());
    let mut rig = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .armature_of(part)
        .cloned()
        .unwrap_or_else(|| panic!("armature"));

    rig.bones = vec![
        Bone::new("spine", [0.0, 0.0, 0.0], [0.0, 0.0, 0.3]),
        Bone { parent: Some(0), ..Bone::new("spine.001", [0.0, 0.0, 0.3], [0.0, 0.0, 0.6]) },
        Bone { parent: Some(1), ..Bone::new("neck", [0.0, 0.0, 0.6], [0.0, 0.0, 0.8]) },
    ];
    engine_of(&mut melyth).execute(Command::SetArmature { armature: Box::new(rig) }, Source::User, None).unwrap_or_else(|error| panic!("{error}"));

    let mut state = L16ToolsHostState::default();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    state.view.active_tool = L16ViewportTool::LineOfActionPose;
    drawn_stroke(&mut state, &[[0.0, 0.0], [50.0, -50.0], [100.0, -100.0]]);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PoseAlongLine));
    assert!(state.view.tool_stroke_px.is_empty());
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Pose By Line Of Action"));

    let pose = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(part)
        .and_then(|found| found.pose.as_deref().cloned())
        .unwrap_or_else(|| panic!("a pose"));
    let turn_of = |name: &str| {
        let channel = pose.channel(name).unwrap_or_else(|| panic!("{name}"));
        let [scalar, x, y, z] = channel.rotation_quaternion;

        Quat::from_xyzw(x, y, z, scalar).to_axis_angle().1
    };

    assert!((turn_of("spine") - std::f32::consts::FRAC_PI_4).abs() < 1e-3, "the spine leans 45 degrees: {}", turn_of("spine"));
    assert!(turn_of("spine.001") < 1e-3, "a straight line keeps the next bone straight on the spine: {}", turn_of("spine.001"));
}

fn single_spine_armature(melyth: &mut MelythEngine) -> PartId {
    let performed = apply_action(
        engine_of(melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddArmature {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let part = PartId(performed.created().first().copied().unwrap_or_default());
    let mut rig = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .armature_of(part)
        .cloned()
        .unwrap_or_else(|| panic!("armature"));

    rig.bones = vec![Bone::new("spine", [0.0, 0.0, 0.0], [0.0, 0.0, 0.3])];
    engine_of(melyth).execute(Command::SetArmature { armature: Box::new(rig) }, Source::User, None).unwrap_or_else(|error| panic!("{error}"));

    part
}

fn spine_turn(melyth: &MelythEngine, part: PartId) -> Quat {
    let pose = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(part)
        .and_then(|found| found.pose.as_deref().cloned())
        .unwrap_or_else(|| panic!("a pose"));
    let [scalar, x, y, z] = pose.channel("spine").unwrap_or_else(|| panic!("spine")).rotation_quaternion;

    Quat::from_xyzw(x, y, z, scalar)
}

#[test]
fn two_kept_poses_and_a_stroke_between_them_record_a_performance_as_keys_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let part = single_spine_armature(&mut melyth);
    let mut state = L16ToolsHostState::default();
    let bent = Quat::from_rotation_x(0.8);

    state.view.active_tool = L16ViewportTool::SpatialPuppet;
    drawn_stroke(&mut state, &[[10.0, 10.0], [0.0, 0.0]]);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PlacePuppetSpot));

    let mut pose = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(part)
        .and_then(|found| found.pose.as_deref().cloned())
        .unwrap_or_default();

    pose.channels.retain(|channel| channel.name != "spine");
    pose.channels.push(PoseChannel { rotation_quaternion: [bent.w, bent.x, bent.y, bent.z], ..PoseChannel::new("spine") });

    engine_of(&mut melyth).execute(Command::SetPose { part, pose: Some(Box::new(pose)) }, Source::User, None).unwrap_or_else(|error| panic!("{error}"));
    drawn_stroke(&mut state, &[[90.0, 0.0], [100.0, 0.0]]);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PlacePuppetSpot));

    let steps = engine_of(&mut melyth).history.undo_history.position();

    drawn_stroke(&mut state, &[[0.0, 0.0], [50.0, 0.0], [100.0, 0.0]]);
    state.view.tool_stroke_seconds = 1.0;

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::RecordPuppetPerformance));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Record Puppet Performance"));
    assert!(angle_between_rotations(spine_turn(&melyth, part), bent) < 1e-3, "the stroke ends on the bent spot");

    let animation = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .anim_data_of(AnimatedOwner::Object(part))
        .unwrap_or_else(|| panic!("keys were made"));
    let action = animation
        .action
        .and_then(|id| hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").action(id))
        .unwrap_or_else(|| panic!("an action"));
    let slot = animation.slot.and_then(|handle| action.slot(handle)).unwrap_or_else(|| panic!("a slot"));
    let keyed = slot.curves.iter().find(|curve| curve.addresses(r#"pose.bones["spine"].rotation_quaternion"#, 0)).unwrap_or_else(|| panic!("the spine is keyed"));

    assert_eq!(keyed.keys.len(), 25, "one second at 24 frames a second, ends included");
}

#[test]
fn a_plush_outline_sketched_with_the_plush_tool_builds_the_stuffed_toy_at_real_size() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let parts_before = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len();

    state.view.active_tool = L16ViewportTool::PlushSketch;
    drawn_stroke(&mut state, &[[0.0, 0.0], [80.0, -40.0], [160.0, 0.0], [160.0, 120.0], [80.0, 160.0], [0.0, 120.0], [0.0, 0.0]]);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::BuildPlush));
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len(),
        parts_before + 1
    );
    assert!(state.view.tool_stroke_px.is_empty());

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let toy = project.selection().active.unwrap_or_else(|| panic!("the toy is active"));
    let pattern = project.mesh_of(toy).and_then(|mesh| mesh.garment_pattern.as_deref()).unwrap_or_else(|| panic!("no pattern on the toy"));

    assert_eq!(pattern.pieces.len(), 2);
    assert_eq!(pattern.seams.len(), pattern.pieces[0].outline_metres.len());
    assert!(!pattern.seam_pairs.is_empty());
}

const CUBE_LOCATION: &str = "objects[\"Cube\"].location";

fn keyed_cube() -> MelythEngine {
    let mut melyth = connected_melyth();
    let context = || ActionContext { window: None, source: Source::User };
    let path = PropertyPath::parse(CUBE_LOCATION).unwrap_or_else(|error| panic!("{error}"));
    let moved = Action::Data(DataAction::SetProperty {
        path,
        value: PropertyValue::Floats(vec![1.0, 0.0, 0.0]),
        scope: Default::default(),
        gesture: Default::default(),
    });
    let keyed = Action::Animation(AnimationAction::InsertKeyframes {
        target: KeyTarget::Property { path: CUBE_LOCATION.to_owned(), all: true },
    });

    apply_action(engine_of(&mut melyth), context(), moved).unwrap_or_else(|error| panic!("{error}"));
    apply_action(engine_of(&mut melyth), context(), keyed).unwrap_or_else(|error| panic!("{error}"));

    melyth
}

#[test]
fn the_motion_detail_row_carries_the_picked_project_action_onto_the_active_action() {
    let mut melyth = keyed_cube();
    let names = project_action_names(melyth.engine.published_snapshot().as_ref());
    let Some(keyed) = names.first().cloned() else { panic!("keying the cube makes an action") };

    let gathered = motion_detail_from_action_row_action(melyth.engine.published_snapshot().as_ref(), &keyed);
    let shown = format!("{gathered:?}");

    assert!(matches!(gathered, Some(Action::Rigging(_))), "{shown}");
    assert!(shown.contains("ApplyMotionDetailTexture"), "{shown}");
    assert_eq!(shown.matches(&format!("\"{keyed}\"")).count(), 2, "the active action and the capture: {shown}");
}

#[test]
fn the_dance_sync_row_syncs_the_active_action_to_the_chosen_music() {
    let mut melyth = keyed_cube();
    let names = project_action_names(melyth.engine.published_snapshot().as_ref());
    let Some(keyed) = names.first().cloned() else { panic!("keying the cube makes an action") };

    let gathered = dance_sync_row_action(melyth.engine.published_snapshot().as_ref(), "/tmp/beats.wav".to_owned());
    let shown = format!("{gathered:?}");

    assert!(shown.contains("SyncDanceToMusicBeats"), "{shown}");
    assert!(shown.contains(&format!("dance_actions: [\"{keyed}\"]")), "{shown}");
    assert!(shown.contains("\"/tmp/beats.wav\""), "{shown}");
}

#[test]
fn the_idle_row_lives_on_the_active_armature_and_breathing_waits_for_one() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let breathe = L16FormCommand::GenerateBreathing { calm: true, talking: false };

    assert!(!applied_l16_form(&mut melyth, &mut state, &breathe), "no armature is active");

    let performed = apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddArmature {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let armature = performed.created().first().copied().unwrap_or_default();
    let shown = format!("{:?}", natural_idle_row_action(melyth.engine.published_snapshot().as_ref(), IdlePersonality::Tired));

    assert!(shown.contains("GenerateNaturalIdle"), "{shown}");
    assert!(shown.contains(&format!("armature_part: {armature}")), "{shown}");
    assert!(shown.contains("Tired"), "{shown}");

    let posed = format!("{:?}", text_pose_row_action(melyth.engine.published_snapshot().as_ref(), "Sit"));

    assert!(posed.contains("GeneratePoseAnimationFromText") && posed.contains("\"Sit\""), "{posed}");
}


#[test]
fn confirming_the_svg_browser_writes_the_draped_pattern() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let path = std::env::temp_dir().join(format!("melyth-form-{}.svg", std::process::id()));

    sewn_front_and_back(&mut state, &mut melyth);
    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::DrapePattern));
    finish_jobs(&mut melyth);
    engine_of(&mut melyth).refresh_solved_meshes();
    refresh_pattern_editor(&melyth, &mut state);
    assert!(state.view.active_has_garment_pattern);
    assert!(!state.pattern_edited);

    let mut reopened = L16ToolsHostState::default();

    refresh_pattern_editor(&melyth, &mut reopened);
    assert_eq!(reopened.view.pattern_editor.pieces, state.view.pattern_editor.pieces);
    assert_eq!(reopened.view.pattern_editor.seams, state.view.pattern_editor.seams);
    applied_l16_form(&mut melyth, &mut reopened, &L16FormCommand::RemoveLastPatternPiece);
    refresh_pattern_editor(&melyth, &mut reopened);
    assert_eq!(reopened.view.pattern_editor.pieces.len(), 1);

    applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ExportPatternSvg);

    let request = melyth.file_select_wanted.take().expect("export request");

    assert!(applied_file_select(&mut melyth, &request.operation, &[path.display().to_string()], FileSelectProperties::default()));

    let svg = std::fs::read_to_string(&path).expect("exported pattern");

    std::fs::remove_file(path).expect("remove exported pattern");
    assert!(svg.contains("<svg") && svg.contains("</svg>"));
}

fn stepping_cube() -> MelythEngine {
    let mut melyth = keyed_cube();
    let mut action = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").actions()[0].clone();

    action.slots[0].curves[0].keys = keys_of([0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0]
        .into_iter().enumerate().map(|(step, offset)| (1.0 + step as f32 * 5.0, offset)));
    engine_of(&mut melyth)
        .execute(Command::SetAction { action: Box::new(action) }, Source::User, None)
        .unwrap_or_else(|error| panic!("steps: {error:?}"));

    melyth
}

#[test]
fn picking_a_capture_bakes_the_active_action_and_leaves_the_capture_alone() {
    use melyth_action_values::rigging::drivers::action::ActionId;

    let mut melyth = stepping_cube();
    let mut capture = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").actions()[0].clone();

    let engine = engine_of(&mut melyth);

    capture.id = ActionId(engine.history.undo_history.reserve_id(&engine.document.project));
    capture.name = "Jitter".to_owned();
    capture.slots[0].curves[0].keys = keys_of((0..=60).map(|step| (step as f32, (step % 2) as f32)));
    engine_of(&mut melyth).execute(Command::AddAction { action: Box::new(capture.clone()) }, Source::User, None).expect("capture");

    let form = L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Action(capture.name.clone()) };

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &form));

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let baked = &project.actions()[0].slots[0].curves[0].keys;

    assert_eq!(baked.len(), 31);
    assert!(baked[1].value() < 0.2);
    assert_eq!(project.action(capture.id).expect("capture").slots[0].curves[0].keys, capture.slots[0].curves[0].keys);
}

fn click_track(name: &str, beat_seconds: f32, seconds: f32) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("melyth-dance-beats-{}", std::process::id()));
    let path = folder.join(name);
    let beat_samples = (beat_seconds * SAMPLE_RATE_HZ as f32) as usize;
    let click_samples = SAMPLE_RATE_HZ as usize / 50;
    let samples = (0..(seconds * SAMPLE_RATE_HZ as f32) as usize)
        .map(|sample| match sample % beat_samples < click_samples {
            true => (sample as f32 * 0.0575).sin() * 0.9,
            false => 0.0,
        })
        .collect();
    let buffer = PcmBuffer { sample_rate_hz: SAMPLE_RATE_HZ, channel_count: 1, samples };
    let settings = MixdownSettings {
        container: MixdownContainer::Wav,
        codec: MixdownCodec::Pcm,
        format: SampleFormat::S16,
        ..MixdownSettings::default()
    };

    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));
    NativeBackend::new().write_mixdown(&path, &buffer, &settings).unwrap_or_else(|error| panic!("{error}"));

    path
}

#[test]
fn confirming_the_dance_browser_places_beats_on_the_timeline() {
    let mut melyth = stepping_cube();
    let mut state = L16ToolsHostState::default();
    let music = click_track("form.wav", 0.5, 4.0);

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::Media(MediaAction::MediaBackendSet { backend: MediaBackendKind::Native }),
    ).expect("native reader");
    applied_l16_form(&mut melyth, &mut state, &L16FormCommand::SyncDanceToMusic);

    let request = melyth.file_select_wanted.take().expect("music request");
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_file_select(&mut melyth, &request.operation, &[music.display().to_string()], FileSelectProperties::default()));
    std::fs::remove_file(music).expect("remove track");

    let scene =
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").active_scene().expect("scene");

    assert!(scene.timing.markers.iter().filter(|marker| marker.name.starts_with("Beat ")).count() >= 4);
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}


fn finish_jobs(melyth: &mut MelythEngine) {
    let started = Instant::now();
    while engine_of(melyth).jobs.ledger.is_running() {
        assert!(started.elapsed() < Duration::from_secs(60));
        advance_jobs(engine_of(melyth), None);
        std::thread::yield_now();
    }
}

#[test]
fn ghost_choices_publish_the_neighbouring_poses_without_moving_the_timeline() {
    let mut melyth = stepping_cube();
    let mut state = L16ToolsHostState::default();
    let frame = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .expect("scene")
        .timing
        .frame_current;
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::OnionSkins { neighbours: 1, frame_step: 1 }));
    finish_jobs(&mut melyth);

    let overlay = engine_of(&mut melyth).evaluated.ghost_overlay.as_ref().expect("ghosts");

    assert!(overlay.strokes.iter().any(|stroke| stroke.earlier));
    assert!(overlay.strokes.iter().any(|stroke| !stroke.earlier));
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .active_scene()
            .expect("scene")
            .timing
            .frame_current,
        frame
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::OnionSkins { neighbours: 0, frame_step: 1 }));
    finish_jobs(&mut melyth);
    assert!(engine_of(&mut melyth).evaluated.ghost_overlay.is_none());
}

#[test]
fn the_every_fifth_frame_choice_publishes_later_ghosts() {
    let mut melyth = stepping_cube();
    let mut state = L16ToolsHostState::default();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::OnionSkins { neighbours: 2, frame_step: 5 }));
    finish_jobs(&mut melyth);

    let overlay = engine_of(&mut melyth).evaluated.ghost_overlay.as_ref().expect("ghosts");

    assert!(overlay.strokes.iter().any(|stroke| !stroke.earlier));
}

#[test]
fn the_summary_choice_adds_one_image_of_the_motion_in_one_undo_step() {
    let mut melyth = stepping_cube();
    let mut state = L16ToolsHostState::default();
    let frame = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .expect("scene")
        .timing
        .frame_current;
    let steps = engine_of(&mut melyth).history.undo_history.position();
    let images = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").images().len();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::MotionSummaryImage { pose_count: 3, view: ViewKind::Left }));
    finish_jobs(&mut melyth);

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let summary = project.images().iter().find(|image| image.name.starts_with("Motion Summary")).expect("a summary image");

    assert_eq!(project.images().len(), images + 1);
    assert_eq!(summary.packed.len(), 1);
    assert_eq!(summary.buffer.as_ref().map(|buffer| buffer.width), Some(512));
    assert_eq!(project.active_scene().expect("scene").timing.frame_current, frame);
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_slotted_cube_choice_adds_a_cube_with_top_bottom_and_side_slots_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let parts = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::AddWithSideSlots { primitive: SlottedPrimitive::Cube }));

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let cube = project.selection().active.expect("the new cube is active");
    let geometry = project.mesh_of(cube).expect("a mesh").imported.as_ref().expect("faces written").geometry();
    let Some(AttributeValues::Int(indices)) = geometry.attributes.get(MATERIAL_INDEX).map(|attribute| &attribute.values) else {
        panic!("no material index on the faces");
    };

    let mut per_slot = [0; 3];

    for &index in indices {
        per_slot[index as usize] += 1;
    }

    assert_eq!(project.parts().len(), parts + 1);
    assert_eq!(per_slot, [1, 1, 4]);
    for name in SIDE_SLOT_NAMES {
        assert!(project.materials().iter().any(|material| material.name == name), "no material {name}");
    }

    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some(SIDE_SLOTTED_ADDITION_LABEL));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);

    let engine = engine_of(&mut melyth);

    engine.history.undo_history.undo(&mut engine.document.project).expect("undo");

    assert_eq!(hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len(), parts);
    assert!(
        !hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .materials()
            .iter()
            .any(|material| material.name == "Sides")
    );
}

#[test]
fn the_tight_tcb_choice_reshapes_the_active_actions_keys_in_one_undo_step() {
    let mut melyth = stepping_cube();
    let before = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").actions()[0].slots[0]
        .curves[0]
        .keys
        .clone();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &L16FormCommand::TcbKeys { preset: TcbPreset::Tight }));

    let after = &hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").actions()[0].slots[0]
        .curves[0]
        .keys;

    assert_eq!(after.len(), before.len());
    assert_ne!(after, &before);
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_key_interpolation_choices_apply_nothing_without_an_active_action() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(!applied_l16_form(&mut melyth, &mut state, &L16FormCommand::TcbKeys { preset: TcbPreset::CatmullRom }));
    assert!(!applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ShortestPathRotationKeys));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);
}

#[test]
fn the_rounded_stylise_choice_reshapes_the_active_cube_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .expect("the start-up cube is active");
    let before =
        format!("{:?}", hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").mesh_of(cube));
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &L16FormCommand::Stylise { style: MeshStyle::Rounded }));

    assert_ne!(
        format!("{:?}", hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").mesh_of(cube)),
        before
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Stylise"));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_face_cursor_choice_turns_the_active_cube_toward_the_cursor_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .expect("the start-up cube is active");
    let at = Vec3::from(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .part(cube)
            .expect("the cube is in the project")
            .transform
            .translation_metres,
    );
    let place = Action::Interface(InterfaceAction::SetCursor {
        location_metres: (at + Vec3::new(5.0, 0.0, 0.0)).to_array(),
        reference_euler_radians: None,
    });

    apply_action(engine_of(&mut melyth), ActionContext { window: None, source: Source::User }, place).unwrap_or_else(|error| panic!("{error}"));

    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &L16FormCommand::FaceCursor));

    let turn = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(cube)
        .expect("the cube is in the project")
        .transform
        .rotation();

    assert!((turn * Vec3::Z - Vec3::X).length() < 1e-4, "the default front faces the cursor: {:?}", turn * Vec3::Z);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Snap Asset Front/Up"));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_heavier_and_duller_dials_adjust_the_rubber_cube_from_its_own_rigid_body_one_undo_step_each() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube is active"));
    let body_of = |melyth: &MelythEngine| {
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .part(cube)
            .and_then(|part| part.physics.rigid_body.clone())
            .unwrap_or_else(|| panic!("the cube has a rigid body"))
    };

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PhysicsMaterial { material: "Rubber".to_owned() }));

    let rubber = body_of(&melyth);
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PhysicsDial { step: PhysicsDialStep::Heavier }));

    let heavier = body_of(&melyth);

    assert!((heavier.mass - 1.25 * rubber.mass).abs() < 1e-3 * rubber.mass, "heavier by a half step weighs a quarter more: {} after {}", heavier.mass, rubber.mass);
    assert_eq!((heavier.restitution, heavier.friction), (rubber.restitution, rubber.friction));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::PhysicsDial { step: PhysicsDialStep::Duller }));

    let duller = body_of(&melyth);

    assert!((duller.restitution - (rubber.restitution - 0.175)).abs() < 1e-5, "duller by a half step: {}", duller.restitution);
    assert!((duller.mass - heavier.mass).abs() < 1e-3 * heavier.mass);
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 2);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Set Physics Material"));
}

#[test]
fn a_dial_on_a_cube_without_a_rigid_body_is_refused_and_changes_nothing() {
    let mut melyth = connected_melyth();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube is active"));
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(!applied_l16_form(
        &mut melyth,
        &mut L16ToolsHostState::default(),
        &L16FormCommand::PhysicsDial { step: PhysicsDialStep::Wetter }
    ));
    assert!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .part(cube)
            .is_some_and(|part| part.physics.rigid_body.is_none())
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);
}

#[test]
fn an_inspected_render_pixel_reports_the_cube_and_each_lamp_in_the_status_banner_without_an_undo_step() {
    let mut melyth = connected_melyth();
    let mut info_log = InfoLog::default();
    let scene = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .unwrap_or_else(|| panic!("the start-up scene"));
    let [width, height] = rendered_size(scene);
    let steps = engine_of(&mut melyth).history.undo_history.position();
    let inspect = Action::Workflow(WorkflowAction::InspectDarkPixel { pixel_xy: [width / 2, height / 2], part: None });

    assert!(apply_image_editor_typed(&mut melyth, &mut info_log, ImageEditorCommand::Apply(Box::new(inspect))));

    let banner = info_log.banner().unwrap_or_else(|| panic!("the report reaches the status banner"));

    assert_eq!(banner.kind, InfoReportKind::Info);
    assert!(banner.text.contains("· Cube ·"), "the centre of the start-up camera shows the cube: {}", banner.text);
    assert!(banner.text.contains("Light "), "the start-up lamp is listed with its path: {}", banner.text);
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);
}

#[test]
fn a_two_finger_scroll_moves_the_selected_cube_over_the_ground_only_while_the_trackpad_moves_objects() {
    let mut melyth = connected_melyth();
    let mut hosts = ScreenHosts::default();
    let key = ("Layout".to_owned(), 1);
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube is active"));
    let start = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(cube)
        .map(|part| part.transform.translation_metres)
        .unwrap_or_else(|| panic!("the cube"));
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(!moved_objects_by_trackpad(&mut melyth, &hosts, &key, false, [10.0, 5.0]));

    let state = hosts.l16_tools.entry(key.clone()).or_default();

    assert!(!applied_l16_tool_command(&mut melyth, state, &ChromeCommand::CycleTrackpadDrives));
    assert_eq!(state.view.trackpad_drives, TrackpadDrives::Objects);
    assert!(moved_objects_by_trackpad(&mut melyth, &hosts, &key, false, [10.0, 5.0]));

    let moved = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(cube)
        .map(|part| part.transform.translation_metres)
        .unwrap_or_else(|| panic!("the cube"));

    assert!((moved[0] - start[0] - 0.2).abs() < 1e-4, "ten points right is 0.2 m along X: {moved:?}");
    assert!((moved[1] - start[1]).abs() < 1e-4, "the cube stays on the ground (Y up here): {moved:?}");
    assert!((moved[2] - start[2] + 0.1).abs() < 1e-4, "five points away is 0.1 m along the reference's Y: {moved:?}");
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Trackpad Object Gesture"));
}

#[test]
fn a_twist_turns_the_selected_cube_about_up_in_one_undo_step_only_while_the_trackpad_moves_objects() {
    let mut melyth = connected_melyth();
    let mut hosts = ScreenHosts::default();
    let key = ("Layout".to_owned(), 1);
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube is active"));
    let placed = |melyth: &MelythEngine| {
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .part(cube)
            .map(|part| part.transform)
            .unwrap_or_else(|| panic!("the cube"))
    };
    let start = placed(&melyth);
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(!turned_objects_by_trackpad(&mut melyth, &hosts, &key, 30.0), "the trackpad drives the view at first");
    assert_eq!(placed(&melyth), start);

    let state = hosts.l16_tools.entry(key.clone()).or_default();

    assert!(!applied_l16_tool_command(&mut melyth, state, &ChromeCommand::CycleTrackpadDrives));
    assert!(!turned_objects_by_trackpad(&mut melyth, &hosts, &key, 0.0), "a resting twist is no step");
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);
    assert!(turned_objects_by_trackpad(&mut melyth, &hosts, &key, 30.0));

    let turned = placed(&melyth);
    let [about_x, about_y, about_z] = turned.reference_euler_radians;

    assert!((about_z - start.reference_euler_radians[2] - 30.0_f32.to_radians()).abs() < 1e-4, "30° anticlockwise about the reference's Z: {about_z}");
    assert!((about_x - start.reference_euler_radians[0]).abs() < 1e-4 && (about_y - start.reference_euler_radians[1]).abs() < 1e-4);
    assert_eq!(turned.translation_metres, start.translation_metres, "a twist does not move the cube");
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Trackpad Object Gesture"));
}

#[test]
fn the_rubber_physics_choice_gives_the_active_cube_a_bouncy_rigid_body_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .expect("the start-up cube is active");
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &L16FormCommand::PhysicsMaterial { material: "Rubber".to_owned() }));

    let body = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(cube)
        .and_then(|part| part.physics.rigid_body.clone())
        .expect("the cube has a rigid body");

    assert_eq!(body.restitution, 0.82);
    assert!((body.mass - 8.0 * 1150.0).abs() < 1.0, "a 2 m rubber cube weighs {} kg", body.mass);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Set Physics Material"));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_guide_choices_turn_alignment_guides_on_and_set_their_steps_each_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(
        &mut melyth,
        &mut state,
        &L16FormCommand::AlignmentGuides { choice: GuideChoice::Toggle }
    ));
    assert!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .snap_alignment_guides
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::AlignmentGuides { choice: GuideChoice::AngleStep { degrees: 30 } }));
    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::AlignmentGuides { choice: GuideChoice::RingStep { centimetres: 25 } }));

    let settings = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").tool_settings();

    assert_eq!((settings.snap_guide_angle_degrees, settings.snap_guide_distance_metres), (30.0, 0.25));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 3);

    assert!(applied_l16_form(
        &mut melyth,
        &mut state,
        &L16FormCommand::AlignmentGuides { choice: GuideChoice::Toggle }
    ));
    assert!(
        !hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .snap_alignment_guides
    );
}

#[test]
fn the_tetrahedra_choices_fill_the_start_up_cube_and_clear_it_each_in_one_undo_step() {
    let mut melyth = connected_melyth();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .expect("the start-up cube is active");
    let mut state = L16ToolsHostState::default();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::FillWithTetrahedra));

    let filled_of = |melyth: &MelythEngine| {
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .mesh_of(cube)
            .and_then(|mesh| mesh.volume_mesh.as_ref())
            .map(|volume| volume.tetrahedron_count())
    };
    let waited = Instant::now();

    while filled_of(&melyth).is_none() && waited.elapsed() < Duration::from_secs(60) {
        advance_jobs(engine_of(&mut melyth), None);
        std::thread::sleep(Duration::from_millis(16));
    }

    let filled = filled_of(&melyth);

    assert!(filled.is_some_and(|count| count > 0), "{filled:?}");

    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ClearVolumeMesh));
    assert!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .mesh_of(cube)
            .is_some_and(|mesh| mesh.volume_mesh.is_none())
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_second_mode_wobble_keys_the_active_armature_in_one_undo_step() {
    let mut melyth = connected_melyth();

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddArmature {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &L16FormCommand::ModalWobble { preset: WobblePreset::SecondMode, pace: WobblePace::Even }));
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Generate Modal Locomotion"));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
}

#[test]
fn the_hand_over_row_hands_the_picked_action_into_the_active_one_with_the_automatic_duration() {
    let mut melyth = keyed_cube();
    let names = project_action_names(melyth.engine.published_snapshot().as_ref());
    let Some(keyed) = names.first().cloned() else { panic!("keying the cube makes an action") };

    let gathered = hand_over_row_action(melyth.engine.published_snapshot().as_ref(), "Captured Walk");
    let shown = format!("{gathered:?}");

    assert!(shown.contains("TransitionActionsInertial"), "{shown}");
    assert!(shown.contains(&format!("action_name: \"{keyed}\"")) && shown.contains("from_action: \"Captured Walk\""), "{shown}");
    assert!(shown.contains("duration_sec: None"), "{shown}");
}

#[test]
fn a_build_step_choice_selects_the_parts_that_step_made() {
    let mut melyth = connected_melyth();

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(1.0),
            generate_uvs: Default::default(),
            name: Some("Crate".to_owned()),
            align: Default::default(),
            location_metres: Some([3.0, 0.0, 0.0]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let Some(crate_part) = project.parts().iter().find(|part| part.name == "Crate").map(|part| part.id) else {
        panic!("the crate is added")
    };

    let cube = project.parts().iter().find(|part| part.name == "Cube").map(|part| part.id);
    let rows = melyth.engine.latest_build_history_rows();
    let Some(added) = rows.iter().find(|row| row.parts.contains(&crate_part.0)) else { panic!("the addition is a build step: {rows:?}") };

    let form = L16FormCommand::ShowBuildStep { first_step: added.first_step, parts: added.parts.clone() };

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::Object(ObjectAction::SelectParts { parts: cube.map(|id| vec![id.0]).unwrap_or_default(), mode: RegionSelect::Set, gesture: None, tool: None }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &form));

    let selected = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").selection().selected;

    assert!(selected.len() == 1 && selected.contains(&crate_part), "{selected:?}");
}

#[test]
fn the_interference_choice_turns_the_active_mesh_s_interference_on_and_off_one_step_each() {
    let mut melyth = connected_melyth();
    let mut state = L16ToolsHostState::default();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube"));
    let interference = |melyth: &MelythEngine| {
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .part(cube)
            .and_then(|part| part.physics.interference)
            .map(|held| held.enabled)
    };
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::SetInterference { enabled: true }));
    assert_eq!(interference(&melyth), Some(true));
    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::SetInterference { enabled: false }));
    assert_eq!(interference(&melyth), Some(false));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 2);
}

fn connected_melyth() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    MelythEngine::started(started_engine_host(0))
}
