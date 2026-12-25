use glam::{Vec2, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::geometric_constraint_kind::GeometricConstraintKind;
use melyth_action_values::rigging::shape_keys::ShapeKeyBlend;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_actions::workflow::WorkflowAction;
use melyth_interface::view_state::file_select_operation::FileSelectOperation;
use melyth_interface::view_state::l16_tools_host_state::{L16ToolsHostState, PoseJointGrab};
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, GesturePhase};
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_actions::operator_ids::Action;
use melyth_operators::animation_panel_host::animation_panel_rows;
use melyth_operators::effort_dial_steps::effort_step_action;
use melyth_screen::l16_ui_tools_intents::{
    drawn_pose_frame_points, place_pose_frame_joint, pose_frame_joint_under, select_l16_viewport_tool,
    show_solved_pose_frame, show_two_suns_warning,
};
use melyth_screen_values::l16_ui_tools::{AnglePick, ConstraintGlyphView, L16ViewportTool, L16ViewportToolsViewState, TrackpadDrives};
use melyth_engine_session::l16_tool_reads::{SculptSuggestionPreview, SimilarMatchMarker, SurfaceFindingMarker};

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::asked_file_select_of;
use crate::ffi_viewport_chrome::l16_animation_row_values::l16_animation_row_request;
use crate::ffi_viewport_chrome::l16_cut_away::{cut_away_is_stale, hidden_cut_away, projected_cut_away_lines};
use crate::ffi_viewport_chrome::l16_form_commands::{applied_l16_form, draw_tool_stroke, refresh_pattern_editor};
use crate::ffi_viewport_chrome::l16_prop_drag::{PropDragGesture, drag_prop};
use crate::ffi_viewport_chrome::l16_version_changes::projected_version_change_boxes;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_guides_glue::started_readable_view_turn;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_panels_glue::apply_chrome_action;
use crate::ffi_viewport_chrome::motion_clip_actions::{motion_clip_apply_action, motion_clip_remove_action};
use crate::ffi_viewport_chrome::surface_navigation::{angle_pick_started, angle_picked_camera, glided_camera};
use crate::ffi_viewport_chrome::tool_row_actions::{
    SURFACE_THRESHOLD_HIGHEST_MM, SURFACE_THRESHOLD_LOWEST_MM, SURFACE_THRESHOLD_STEP_MM, animation_check_action,
    loft_step_action,
};
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

const JOINT_GRAB_RADIUS_POINTS: f32 = 10.0;

pub fn is_l16_tool_command(command: &ChromeCommand) -> bool {
    matches!(
        command,
        ChromeCommand::SelectL16Tool { .. }
            | ChromeCommand::DrawPoseFrame { .. }
            | ChromeCommand::FlipPoseJointAt { .. }
            | ChromeCommand::SolvePoseFrame
            | ChromeCommand::ClearPoseFrame
            | ChromeCommand::MergeTwoSuns
            | ChromeCommand::RunSurfaceCheck
            | ChromeCommand::PreviewSimilarShapes
            | ChromeCommand::ClearSurfaceFindings
            | ChromeCommand::FixSurfaceMarker { .. }
            | ChromeCommand::ReplaceSimilarShapes
            | ChromeCommand::StepSurfaceThreshold { .. }
            | ChromeCommand::ToggleSurfaceAsymmetry
            | ChromeCommand::CycleTrackpadDrives
            | ChromeCommand::StepLoftExponent { .. }
            | ChromeCommand::ToggleMotionLibrary
            | ChromeCommand::SelectMotionClip { .. }
            | ChromeCommand::ImportMotionClip
            | ChromeCommand::ApplyMotionClip
            | ChromeCommand::RemoveMotionClip
            | ChromeCommand::ToggleAnimationPanel
            | ChromeCommand::RunAnimationPanelCheck
            | ChromeCommand::FixAnimationPanelFindings
            | ChromeCommand::StepEffortDial { .. }
            | ChromeCommand::FindOverdrawnStrokes
            | ChromeCommand::RunL16AnimationRow { .. }
            | ChromeCommand::MergeOverdrawnGroups
            | ChromeCommand::AimCameraAtReadableView
            | ChromeCommand::DrawToolStroke { .. }
            | ChromeCommand::TurnToReadableView
            | ChromeCommand::RunL16Form { .. }
    )
}

fn reference_guide(melyth: &MelythEngine, part: Option<PartId>) -> melyth_screen_values::l16_ui_tools::ReferenceGuide {
    use melyth_action_values::document::reference::ViewKind;
    use melyth_action_values::io::export::custom_property::CustomValue;
    use melyth_screen_values::l16_ui_tools::ReferenceGuide;

    let project = melyth.engine.project();
    let checks = melyth.engine.reference_guide_checks();
    let references = project.references();
    let front = references.iter().find(|reference| reference.view == ViewKind::Front);
    let side = references.iter().find(|reference| reference.view.is_side());
    let pair = [front, side];
    let missing = pair.into_iter().flatten().find(|reference| {
        part.and_then(|id| project.outline_of(id, reference.id))
            .is_none_or(|outline| !outline.closed || outline.points.len() < 3)
    });
    let dismissed = project.active_scene().is_some_and(|scene| {
        scene.custom_properties.iter().any(|property| {
            property.name == "maker_guided_dismissed" && matches!(&property.value, CustomValue::Bool(true))
        })
    });

    ReferenceGuide {
        photos: references.len(),
        has_front_and_side: front.is_some() && side.is_some(),
        aligned: pair.into_iter().flatten().all(|reference| reference.is_aligned()),
        trace_part: part.map(|id| id.0),
        missing_outline: missing.map(|reference| reference.id.0),
        checked: checks.compared,
        exported: checks.exported,
        dismissed,
    }
}

pub fn refreshed_l16_view(
    melyth: &mut MelythEngine,
    hosts: &mut ScreenHosts,
    key: &AreaKey,
    (bound_view, readers_changed): (Option<u32>, bool),
) -> L16ViewportToolsViewState {
    let state = hosts.l16_tools.entry(key.clone()).or_default();

    state.bound_view = bound_view;

    let snapshot = melyth.engine.published_snapshot();
    let tool_settings = snapshot.project.tool_settings();

    state.view.alignment_guides_on = tool_settings.snap_alignment_guides;
    state.view.has_saved_version = snapshot.document_path.is_some();
    state.view.guide_angle_degrees = tool_settings.snap_guide_angle_degrees.round() as u16;
    state.view.guide_ring_centimetres = (tool_settings.snap_guide_distance_metres * 100.0).round() as u16;
    state.view.proposal_review = melyth.engine.proposal_review();
    state.view.client_changes_review = melyth.engine.client_changes_review();

    if readers_changed {
        let facts = melyth.engine.tool_strip_facts();
        let warning = facts.two_suns.map(|found| (found.first, found.second, found.angle_radians));

        show_two_suns_warning(&mut state.view, warning);
        state.view.motion_clips = melyth.engine.motion_clip_rows();
        state.view.animation_rows = animation_panel_rows(snapshot.as_ref());
        state.view.effort_action_name = melyth.engine.active_action_name();
        state.view.form_action_names = facts.action_names;
        state.view.recorded_motion_names = facts.recorded_motion_names;
        state.view.build_history = melyth.engine.latest_build_history_rows();
        state.lasting_constraint_pairs = facts.lasting_constraint_pairs;
        refresh_pattern_editor(melyth, state);

        let project = &snapshot.project;
        let active = project.selection().active;

        let selection = project.selection();

        state.view.can_compare_references =
            project.references().iter().any(|reference| !reference.view.is_top_or_bottom());
        state.view.can_frame_pair = selection.selected.len() == 2
            && project
                .active_scene()
                .and_then(|scene| scene.camera)
                .is_some_and(|camera| !selection.selected.contains(&camera));
        state.view.active_backdrop = facts.active_is_backdrop;
        state.view.active_mesh_in_object_mode =
            active.is_some_and(|id| project.mesh_of(id).is_some() && !project.editing_parts().contains(&id));
        state.view.active_has_rigid_body = state.view.active_mesh_in_object_mode
            && active.and_then(|id| project.part(id)).is_some_and(|part| part.physics.rigid_body.is_some());
        state.view.in_object_mode = project.editing_parts().is_empty() && project.sculpting_parts().is_empty();

        let active_mesh = active.and_then(|id| project.mesh_of(id));

        state.view.active_has_volume_mesh = active_mesh.is_some_and(|mesh| mesh.volume_mesh.is_some());
        state.view.active_shape_key_rigid = active_mesh
            .and_then(|mesh| mesh.shape_keys.as_ref())
            .filter(|keys| keys.active > 0)
            .and_then(|keys| keys.keys.get(keys.active))
            .map(|key| key.blend == ShapeKeyBlend::Rigid);

        state.view.active_has_recipe = facts.active_has_recipe;
        state.view.constraint_pair_ready = state.view.in_object_mode
            && selection.selected.len() == 2
            && active.is_some_and(|id| selection.selected.contains(&id));

        state.view.frame_pin_count = facts.frame_pin_count;
        state.view.can_pin_active_in_frame = facts.can_pin_active_in_frame;
        state.view.active_bone_name = active
            .and_then(|id| project.armature_of(id))
            .and_then(|armature| armature.active_bone.and_then(|index| armature.bones.get(index as usize)))
            .map(|bone| bone.name.clone());
        state.view.active_parts_list_preset = facts.active_parts_list_preset;
        state.view.has_ghost_subject = facts.has_ghost_subject;

        let preferences = snapshot.preferences.suggestion_preferences;

        state.view.suggestion_limit =
            if preferences.suggest_next_steps { preferences.most_offered as usize } else { 0 };
        state.view.guide = Some(reference_guide(melyth, facts.traceable_part));
        state.view.selected_mesh_names = if state.view.active_mesh_in_object_mode
            && selection.selected.iter().all(|&part| project.mesh_of(part).is_some())
        {
            selection.selected.iter().filter_map(|&part| project.part(part).map(|found| found.name.clone())).collect()
        } else {
            Vec::new()
        };
        state.view.active_is_armature = facts.active_is_armature;
        state.view.gait_path_name = facts.gait_path_name;
        state.view.active_interference = facts.active_interference;
        state.view.spring_chain_weight = facts.spring_chain_weight;
        state.view.scatter_object_count = facts.scatter_object_count;
        state.view.can_match_to_outlines = facts.can_match_to_outlines;

        let surface_check = melyth.engine.surface_check_choice();

        state.view.surface_threshold_mm = surface_check.threshold_millimetres;
        state.view.surface_check_asymmetry = surface_check.checks_asymmetry;
        state.view.loft_exponent = melyth.engine.active_loft().map(|(_, loft)| loft.exponent);

        let selected_is_gone = state
            .view
            .motion_selected_clip
            .as_ref()
            .is_some_and(|name| !state.view.motion_clips.iter().any(|clip| &clip.name == name));

        if selected_is_gone {
            state.view.motion_selected_clip = None;
        }
    }

    if !state.surface_markers.is_empty() {
        state.view.surface_findings = projected_markers(melyth, bound_view, &state.surface_markers);
    }

    state.view.constraint_glyphs =
        projected_constraint_glyphs(melyth, &snapshot, bound_view, &state.lasting_constraint_pairs);
    state.view.version_change_boxes = projected_version_change_boxes(melyth, bound_view, &state.version_change_regions);

    if state.cut_away_source.is_some_and(|source| cut_away_is_stale(melyth, source)) {
        hidden_cut_away(state);
    }

    state.view.cut_away_lines = projected_cut_away_lines(melyth, bound_view, &state.cut_away_segments);
    (state.view.sculpt_suggestions, state.view.sculpt_pattern_strokes) =
        projected_sculpt_suggestions(melyth, bound_view);

    if !state.similar_world_markers.is_empty() {
        state.view.similar_matches = projected_similar_matches(melyth, bound_view, &state.similar_world_markers);
        state.view.similar_replacement_ready = state.similar_replacement.is_some();
    }

    state.view.clone()
}

fn projected_markers(
    melyth: &MelythEngine,
    bound_view: Option<u32>,
    markers: &[SurfaceFindingMarker],
) -> Vec<SurfaceFindingMarker> {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)) else { return Vec::new() };

    let projection = shown.view_projection();
    let points_per_pixel = 1.0 / shown.pixels_per_point.max(1.0);

    markers
        .iter()
        .filter_map(|marker| {
            let screen = projection.screen_point_of(Vec3::from(marker.position))?;

            Some(SurfaceFindingMarker {
                position: [screen.x * points_per_pixel, screen.y * points_per_pixel, 0.0],
                ..marker.clone()
            })
        })
        .collect()
}

fn projected_sculpt_suggestions(
    melyth: &MelythEngine,
    bound_view: Option<u32>,
) -> (Vec<SculptSuggestionPreview>, usize) {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)) else { return (Vec::new(), 0) };

    melyth.engine.sculpt_suggestion_previews(&shown.view_projection(), shown.pixels_per_point.max(1.0))
}

fn projected_constraint_glyphs(
    melyth: &MelythEngine,
    snapshot: &EngineSnapshot,
    bound_view: Option<u32>,
    pairs: &[(GeometricConstraintKind, PartId, PartId)],
) -> Vec<ConstraintGlyphView> {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)).filter(|_| !pairs.is_empty()) else {
        return Vec::new();
    };

    let projection = shown.view_projection();
    let points_per_pixel = 1.0 / shown.pixels_per_point.max(1.0);
    let solved = &snapshot.evaluated_outputs.solved_facts;
    let anchor_of = |part: PartId| {
        let world = solved.world_matrix(part)?;
        let screen = projection.screen_point_of(world.w_axis.truncate())?;

        Some([screen.x * points_per_pixel, screen.y * points_per_pixel, 0.0])
    };

    pairs
        .iter()
        .enumerate()
        .filter_map(|(index, (kind, driver, follower))| {
            Some(ConstraintGlyphView {
                id: index as u32,
                kind: *kind,
                anchor_a: anchor_of(*driver)?,
                anchor_b: anchor_of(*follower)?,
                target_value: 0.0,
            })
        })
        .collect()
}

fn projected_similar_matches(
    melyth: &MelythEngine,
    bound_view: Option<u32>,
    markers: &[SimilarMatchMarker],
) -> Vec<SimilarMatchMarker> {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)) else { return Vec::new() };

    let projection = shown.view_projection();
    let points_per_pixel = 1.0 / shown.pixels_per_point.max(1.0);

    markers
        .iter()
        .filter_map(|marker| {
            let screen = projection.screen_point_of(Vec3::from(marker.position))?;

            Some(SimilarMatchMarker {
                position: [screen.x * points_per_pixel, screen.y * points_per_pixel, 0.0],
                ..marker.clone()
            })
        })
        .collect()
}

pub fn adopt_l16_view(region: &mut ViewportChromeRegion, view: &L16ViewportToolsViewState) {
    if region.snapshot().panels.l16_tools == *view {
        return;
    }

    let mut updated = region.snapshot().clone();

    updated.panels.l16_tools = view.clone();
    region.adopt(updated);
}

pub fn applied_l16_tool_command(
    melyth: &mut MelythEngine,
    state: &mut L16ToolsHostState,
    command: &ChromeCommand,
) -> bool {
    match command {
        ChromeCommand::SelectL16Tool { tool } => {
            select_l16_viewport_tool(&mut state.view, *tool);

            false
        }
        ChromeCommand::DrawPoseFrame { phase, x_points, y_points } => {
            draw_pose_frame(state, *phase, [*x_points, *y_points]);

            false
        }
        ChromeCommand::FlipPoseJointAt { x_points, y_points } => {
            let grab = state.grab.take();

            if grab.is_some_and(|grab| grab.was_new) {
                return false;
            }

            match pose_frame_joint_under(&state.view, [*x_points, *y_points], JOINT_GRAB_RADIUS_POINTS) {
                Some(joint) => solved_drawn_pose(melyth, state, Some(joint)),
                None => false,
            }
        }
        ChromeCommand::SolvePoseFrame => solved_drawn_pose(melyth, state, None),
        ChromeCommand::ClearPoseFrame => {
            state.view.pose_frame_joints.clear();
            state.grab = None;

            false
        }
        ChromeCommand::MergeTwoSuns => apply_chrome_action(
            melyth,
            Action::UiTools(UiToolsAction::AimSunRig {
                direction: None,
                azimuth_deg: None,
                elevation_deg: None,
                hdri_sun_azimuth_deg: None,
                merge_two_suns: Some(true),
            }),
        ),
        ChromeCommand::RunSurfaceCheck => {
            let applied = apply_chrome_action(melyth, surface_check_action(None, None));

            refresh_surface_markers(melyth, state);

            applied
        }
        ChromeCommand::PreviewSimilarShapes => {
            match melyth.engine.similar_preview() {
                Some(preview) => {
                    state.similar_template = Some(preview.template);
                    state.similar_replacement = preview.replacement;
                    state.similar_world_markers = preview.markers;
                }
                None => clear_similar_preview(state),
            }

            false
        }
        ChromeCommand::ReplaceSimilarShapes => {
            let (Some(template_part), Some(replacement)) = (state.similar_template, state.similar_replacement) else {
                return false;
            };

            clear_similar_preview(state);

            apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::FindAndReplaceSimilarShapes {
                    template_part,
                    scale_tolerance: None,
                    shape_tolerance: None,
                    rotation_tolerance_deg: None,
                    replacement_scale: None,
                    replacement_part: Some(replacement),
                    preview_only: None,
                    replace_material: Some(true),
                }),
            )
        }
        ChromeCommand::ClearSurfaceFindings => {
            state.surface_markers.clear();
            state.view.surface_findings.clear();

            false
        }
        ChromeCommand::FixSurfaceMarker { id } => {
            let Some(position) = (*id as usize)
                .checked_sub(1)
                .and_then(|slot| state.surface_markers.get(slot))
                .filter(|marker| marker.id == *id)
                .map(|marker| marker.position)
            else {
                return false;
            };

            let applied = apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::FixSurfaceFinding { part: None, position, patch_radius_m: None }),
            );

            refresh_surface_markers(melyth, state);

            applied
        }
        ChromeCommand::StepSurfaceThreshold { up } => {
            let current = melyth.engine.surface_check_choice().threshold_millimetres;
            let step = if *up { SURFACE_THRESHOLD_STEP_MM } else { -SURFACE_THRESHOLD_STEP_MM };
            let wanted = (current + step).clamp(SURFACE_THRESHOLD_LOWEST_MM, SURFACE_THRESHOLD_HIGHEST_MM);
            let applied = apply_chrome_action(melyth, surface_check_action(Some(wanted), None));

            refresh_surface_markers(melyth, state);

            applied
        }
        ChromeCommand::ToggleSurfaceAsymmetry => {
            let checked = melyth.engine.surface_check_choice().checks_asymmetry;
            let applied = apply_chrome_action(melyth, surface_check_action(None, Some(!checked)));

            refresh_surface_markers(melyth, state);

            applied
        }
        ChromeCommand::CycleTrackpadDrives => {
            state.view.trackpad_drives = state.view.trackpad_drives.next();

            false
        }
        ChromeCommand::StepLoftExponent { up } => {
            let Some((part, loft)) = melyth.engine.active_loft() else { return false };

            let applied = apply_chrome_action(melyth, loft_step_action(part, loft, *up));

            state.view.loft_exponent = melyth.engine.active_loft().map(|(_, loft)| loft.exponent);

            applied
        }
        ChromeCommand::ToggleMotionLibrary => {
            state.view.motion_library_open = !state.view.motion_library_open;

            if state.view.motion_library_open {
                state.view.motion_clips = melyth.engine.motion_clip_rows();
            }

            false
        }
        ChromeCommand::SelectMotionClip { name } => {
            state.view.motion_selected_clip = Some(name.clone());

            false
        }
        ChromeCommand::ImportMotionClip => {
            asked_file_select_of(melyth, FileSelectOperation::ImportMotionClip);

            false
        }
        ChromeCommand::ApplyMotionClip => {
            let (Some(name), Some(armature)) =
                (state.view.motion_selected_clip.clone(), melyth.engine.project().selection().active)
            else {
                return false;
            };

            apply_chrome_action(melyth, motion_clip_apply_action(armature, &name))
        }
        ChromeCommand::RemoveMotionClip => match state.view.motion_selected_clip.take() {
            Some(name) => apply_chrome_action(melyth, motion_clip_remove_action(&name)),
            None => false,
        },
        ChromeCommand::ToggleAnimationPanel => {
            state.view.animation_panel_open = !state.view.animation_panel_open;

            if state.view.animation_panel_open {
                let snapshot = melyth.engine.published_snapshot();

                state.view.animation_rows = animation_panel_rows(snapshot.as_ref());
                state.view.effort_action_name = melyth.engine.active_action_name();
            }

            false
        }
        ChromeCommand::RunAnimationPanelCheck => apply_chrome_action(melyth, animation_check_action(false)),
        ChromeCommand::FixAnimationPanelFindings => apply_chrome_action(melyth, animation_check_action(true)),
        ChromeCommand::AimCameraAtReadableView => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::FindMostReadableView { part: None, aim_camera: Some(true) }),
        ),
        ChromeCommand::DrawToolStroke { phase, x_points, y_points, held_shift } => {
            if state.view.active_tool == L16ViewportTool::PropSupportCarry {
                return drag_prop(
                    melyth,
                    state,
                    PropDragGesture { phase: *phase, point: [*x_points, *y_points], held_shift: *held_shift },
                );
            }

            draw_tool_stroke(state, *phase, [*x_points, *y_points]);

            false
        }
        ChromeCommand::RunL16Form { form } => applied_l16_form(melyth, state, form),
        ChromeCommand::TurnToReadableView => {
            state.pending_view_turn = started_readable_view_turn(melyth);

            false
        }
        ChromeCommand::RunL16AnimationRow { row } => {
            let action = melyth.engine.action_on_active_part(l16_animation_row_request(*row));

            action.is_some_and(|action| apply_chrome_action(melyth, action))
        }
        ChromeCommand::FindOverdrawnStrokes => {
            state.view.overdrawn_group_count = Some(melyth.engine.overdrawn_group_count());

            false
        }
        ChromeCommand::MergeOverdrawnGroups => {
            let applied = apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::MergeOverdrawnDrawingStrokes {
                    part: None,
                    cluster_radius_m: None,
                    preview: Some(false),
                }),
            );

            state.view.overdrawn_group_count = None;

            applied
        }
        ChromeCommand::StepEffortDial { dial, up } => {
            let Some(action_name) = melyth.engine.active_action_name() else { return false };

            apply_chrome_action(melyth, effort_step_action(&action_name, *dial, *up))
        }
        _ => false,
    }
}

fn clear_similar_preview(state: &mut L16ToolsHostState) {
    state.similar_template = None;
    state.similar_replacement = None;
    state.similar_world_markers.clear();
    state.view.similar_matches.clear();
    state.view.similar_replacement_ready = false;
}

fn surface_check_action(bump_threshold_mm: Option<f32>, check_asymmetry: Option<bool>) -> Action {
    Action::UiTools(UiToolsAction::RunSurfaceCheck { part: None, bump_threshold_mm, check_asymmetry })
}

fn refresh_surface_markers(melyth: &MelythEngine, state: &mut L16ToolsHostState) {
    state.surface_markers = melyth.engine.surface_finding_markers();
}

fn draw_pose_frame(state: &mut L16ToolsHostState, phase: GesturePhase, point: [f32; 2]) {
    match phase {
        GesturePhase::Begin => {
            let existing = pose_frame_joint_under(&state.view, point, JOINT_GRAB_RADIUS_POINTS);
            let joint = existing.unwrap_or(state.view.pose_frame_joints.len());

            state.grab = Some(PoseJointGrab { joint, was_new: existing.is_none() });
            place_pose_frame_joint(&mut state.view, joint, point);
        }
        GesturePhase::Move => {
            if let Some(grab) = state.grab {
                place_pose_frame_joint(&mut state.view, grab.joint, point);
            }
        }
        GesturePhase::End => {}
    }
}

fn solved_drawn_pose(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, flip: Option<usize>) -> bool {
    let drawn_px = drawn_pose_frame_points(&state.view);

    if drawn_px.is_empty() {
        return false;
    }

    let applied = apply_chrome_action(
        melyth,
        Action::UiTools(UiToolsAction::SolvePoseFromFrame {
            part: None,
            drawn_px,
            second_view_px: None,
            toggle_flip_joint: flip,
            temporal_weight: None,
        }),
    );

    if applied && let Some(solved) = melyth.engine.solved_pose_frame() {
        show_solved_pose_frame(&mut state.view, &solved.depth_signs, &solved.flipped_joints);
    }

    applied
}

pub fn trackpad_drives_of(hosts: &ScreenHosts, key: &AreaKey) -> TrackpadDrives {
    hosts.l16_tools.get(key).map_or(TrackpadDrives::View, |state| state.view.trackpad_drives)
}

pub fn glided_view_by_trackpad(
    melyth: &mut MelythEngine,
    hosts: &ScreenHosts,
    key: &AreaKey,
    view_id: u32,
    finger_points: [f32; 2],
    view_size_points: (f32, f32),
) -> bool {
    if trackpad_drives_of(hosts, key) != TrackpadDrives::SurfaceGlide {
        return false;
    }

    let MelythEngine { engine, views, .. } = melyth;
    let Some(view) = views.get_mut(&view_id) else { return false };

    let session = engine.session();
    let surface_hit_and_normal = |origin, direction| session.surface_hit_and_normal(origin, direction);

    if let Some(glided) = glided_camera(surface_hit_and_normal, &view.camera, Vec2::from(finger_points), view_size_points)
    {
        view.camera = glided;
        view.tag_redraw();
    }

    true
}

pub fn angle_pick_started_by_trackpad(
    melyth: &mut MelythEngine,
    hosts: &ScreenHosts,
    key: &AreaKey,
    view_id: u32,
    pointer_points: [f32; 2],
    view_size_points: (f32, f32),
) -> Option<AnglePick> {
    if trackpad_drives_of(hosts, key) != TrackpadDrives::SurfaceGlide {
        return None;
    }

    let MelythEngine { engine, views, .. } = melyth;
    let view = views.get(&view_id)?;
    let session = engine.session();
    let surface_hit_and_normal = |origin, direction| session.surface_hit_and_normal(origin, direction);

    angle_pick_started(surface_hit_and_normal, &view.camera, Vec2::from(pointer_points), Vec2::from(view_size_points))
}

pub fn angle_picked_view(melyth: &mut MelythEngine, view_id: u32, pick: &AnglePick, offset_points: [f32; 2]) {
    if let Some(view) = melyth.views.get_mut(&view_id) {
        view.camera = angle_picked_camera(pick, Vec2::from(offset_points));
        view.tag_redraw();
    }
}

pub fn moved_objects_by_trackpad(
    melyth: &mut MelythEngine,
    hosts: &ScreenHosts,
    key: &AreaKey,
    lifting: bool,
    finger_points: [f32; 2],
) -> bool {
    if trackpad_drives_of(hosts, key) != TrackpadDrives::Objects {
        return false;
    }

    let (finger_count, delta_xy, lift_delta) =
        if lifting { (3, [finger_points[0], 0.0], Some(finger_points[1])) } else { (2, finger_points, None) };

    apply_chrome_action(
        melyth,
        Action::UiTools(UiToolsAction::ApplyTrackpadObjectGesture {
            finger_count,
            delta_xy,
            twist_rad: None,
            lift_delta,
        }),
    )
}

pub fn turned_objects_by_trackpad(
    melyth: &mut MelythEngine,
    hosts: &ScreenHosts,
    key: &AreaKey,
    anticlockwise_degrees: f32,
) -> bool {
    if anticlockwise_degrees == 0.0 || trackpad_drives_of(hosts, key) != TrackpadDrives::Objects {
        return false;
    }

    apply_chrome_action(
        melyth,
        Action::UiTools(UiToolsAction::ApplyTrackpadObjectGesture {
            finger_count: 2,
            delta_xy: [0.0, 0.0],
            twist_rad: Some(anticlockwise_degrees.to_radians()),
            lift_delta: None,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_on_empty_space_places_the_next_joint_and_a_press_on_a_joint_grabs_it() {
        let mut state = L16ToolsHostState::default();

        draw_pose_frame(&mut state, GesturePhase::Begin, [10.0, 10.0]);
        draw_pose_frame(&mut state, GesturePhase::End, [10.0, 10.0]);
        draw_pose_frame(&mut state, GesturePhase::Begin, [60.0, 10.0]);
        draw_pose_frame(&mut state, GesturePhase::Move, [64.0, 12.0]);

        assert_eq!(state.view.pose_frame_joints.len(), 2);
        assert_eq!(state.view.pose_frame_joints[1].position_px, [64.0, 12.0]);

        draw_pose_frame(&mut state, GesturePhase::Begin, [12.0, 11.0]);

        assert_eq!(state.grab, Some(PoseJointGrab { joint: 0, was_new: false }));
        assert_eq!(state.view.pose_frame_joints.len(), 2);
    }

    #[test]
    fn only_the_pose_and_sun_commands_are_l16_tool_commands() {
        assert!(is_l16_tool_command(&ChromeCommand::SolvePoseFrame));
        assert!(is_l16_tool_command(&ChromeCommand::MergeTwoSuns));
        assert!(!is_l16_tool_command(&ChromeCommand::ToggleSidebar));
    }
}
