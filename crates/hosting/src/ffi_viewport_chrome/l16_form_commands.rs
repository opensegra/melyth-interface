use std::time::Instant;

use melyth_action_values::rigging::align_objects::{AlignMode, AlignRelativeTo};
use melyth_action_values::rigging::part_selection::RegionSelect;
use melyth_action_values::rigging::shape_keys::ShapeKeyBlend;
use melyth_action_values::sculpt_paint::sculpt_repeat_placement::SculptRepeatPlacement;
use melyth_actions::mesh::mesh_surface_actions::mesh_surface_action::{
    CARICATURE_STRENGTH, MeshSurfaceAction, STYLISE_STRENGTH,
};
use melyth_actions::object::{ObjectAction, ObjectAddAction, ObjectDataAction};
use melyth_actions::pipeline::PipelineAction;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_actions::workflow::WorkflowAction;

use melyth_interface::view_state::file_select_operation::FileSelectOperation;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::chrome_command::GesturePhase;
use melyth_interface::viewport_chrome::l16_form_command::{L16FormCommand, MotionDetailSource, SlottedPrimitive};
use melyth_actions::operator_ids::Action;
use melyth_operators::l16_animation_row_values::{
    breathing_row_action, creature_play_row_action, drape_pattern_row_action, hand_over_row_action,
    legged_gait_row_action, modal_wobble_row_action, mood_row_action, motion_detail_from_action_row_action,
    motion_detail_from_clip_row_action, natural_idle_row_action, onion_row_action, shortest_rotation_row_action,
    spherical_rotation_row_action, style_row_action, summary_image_row_action, synopsis_row_action,
    tcb_keys_row_action, text_pose_row_action,
};
use melyth_operators::l16_physics_row_values::{interference_row_action, physics_weight_row_action};
use melyth_operators::motion_doodle_gait::DOODLE_FRAMES_PER_SECOND;
use melyth_operators::motion_doodle_segments::segment_motion_doodle;
use melyth_operators::rule_based_scatter::scatter_row_action;
use melyth_operators::select_core::l16_ui_tools::outline_match_brush::DEFAULT_OUTLINE_FAIRNESS;
use melyth_screen::pattern_editor_intents::{
    add_pattern_piece, move_pattern_point, pattern_point_under, pick_pattern_edge, remove_last_pattern_piece,
    spaced_outline_metres, toggle_pattern_side,
};
use melyth_screen_values::l16_ui_tools::{DoodleSegmentView, L16ViewportTool};

use crate::ffi_viewport_chrome::stroke_actions::{
    doodle_apply_row_action, doodle_preview_row_action, line_of_action_row_action,
    plush_row_action, puppet_performance_row_action, puppet_spot_row_action,
};
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::asked_file_select_of;
use crate::ffi_viewport_chrome::l16_cut_away::{hidden_cut_away, shown_cut_away};
use crate::ffi_viewport_chrome::l16_version_changes::{hidden_version_changes, shown_version_changes};
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_panels_glue::apply_chrome_action;

const CLICK_LENGTH_POINTS: f32 = 4.0;

fn stroke_length_points(stroke: &[[f32; 2]]) -> f32 {
    stroke.windows(2).map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1])).sum()
}

fn clear_tool_stroke(state: &mut L16ToolsHostState) {
    state.view.tool_stroke_px.clear();
    state.view.tool_stroke_seconds = 0.0;
    state.view.doodle_segments.clear();
}

pub fn refresh_pattern_editor(melyth: &MelythEngine, state: &mut L16ToolsHostState) {
    let active = melyth.engine.active_garment_patterns();

    state.view.active_has_garment_pattern = active.is_some();
    let Some((stored, pattern)) = active else { return };
    if state.pattern_grab.is_some() || state.stroke_began_at.is_some() {
        return;
    }

    let editor = &mut state.view.pattern_editor;

    if state.pattern_edited {
        if stored.pieces != editor.pieces || stored.seams != editor.seams {
            return;
        }

        state.pattern_edited = false;
    }

    if editor.pieces != pattern.pieces || editor.seams != pattern.seams {
        editor.pieces.clone_from(&pattern.pieces);
        editor.seams.clone_from(&pattern.seams);
        editor.pending_edge = None;
    }
}

fn finish_pattern_stroke(state: &mut L16ToolsHostState, point: [f32; 2]) {
    if state.pattern_grab.take().is_some() {
        return;
    }

    let stroke = std::mem::take(&mut state.view.tool_stroke_px);

    if stroke_length_points(&stroke) < CLICK_LENGTH_POINTS {
        state.pattern_edited |= pick_pattern_edge(&mut state.view.pattern_editor, point);

        return;
    }

    state.pattern_edited |= add_pattern_piece(&mut state.view.pattern_editor, &stroke);
}

pub fn draw_tool_stroke(state: &mut L16ToolsHostState, phase: GesturePhase, point: [f32; 2]) {
    let drafts_pattern = state.view.active_tool == L16ViewportTool::SewingPattern2d;

    match phase {
        GesturePhase::Begin => {
            clear_tool_stroke(state);
            state.stroke_began_at = Some(Instant::now());
            state.pattern_grab =
                if drafts_pattern { pattern_point_under(&state.view.pattern_editor, point) } else { None };
            state.view.tool_stroke_px.push(point);
        }
        GesturePhase::Move => match state.pattern_grab {
            Some(grab) => {
                state.pattern_edited |= move_pattern_point(&mut state.view.pattern_editor, grab, point);
            }
            None => state.view.tool_stroke_px.push(point),
        },
        GesturePhase::End => {
            state.view.tool_stroke_px.push(point);
            state.view.tool_stroke_seconds =
                state.stroke_began_at.take().map_or(0.0, |began| began.elapsed().as_secs_f32());

            if drafts_pattern {
                finish_pattern_stroke(state, point);
            }

            if state.view.active_tool == L16ViewportTool::MotionDoodle {
                state.view.doodle_segments =
                    doodle_segment_views(&state.view.tool_stroke_px, state.view.tool_stroke_seconds);
            }
        }
    }
}

fn doodle_segment_views(stroke_px: &[[f32; 2]], draw_duration_s: f32) -> Vec<DoodleSegmentView> {
    segment_motion_doodle(stroke_px, draw_duration_s, DOODLE_FRAMES_PER_SECOND)
        .into_iter()
        .map(|segment| DoodleSegmentView {
            motion: format!("{:?}", segment.parsed.kind),
            first_point: segment.first_point,
            last_point: segment.last_point,
        })
        .collect()
}

fn applied_optional(melyth: &mut MelythEngine, action: Option<Action>) -> bool {
    action.is_some_and(|action| apply_chrome_action(melyth, action))
}

pub fn applied_l16_form(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, form: &L16FormCommand) -> bool {
    let snapshot = melyth.engine.published_snapshot();
    let engine = snapshot.as_ref();

    match form {
        L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Action(name) } => {
            applied_optional(melyth, motion_detail_from_action_row_action(engine, name))
        }
        L16FormCommand::ApplyMotionDetail { source: MotionDetailSource::Clip(name) } => {
            applied_optional(melyth, motion_detail_from_clip_row_action(engine, name))
        }
        L16FormCommand::SetBackdrop { enabled } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::SetObjectBackdrop { part: None, is_backdrop: *enabled }),
        ),
        L16FormCommand::FramePair { preset, keep_framed } => {
            let selection = melyth.engine.project().selection();
            let Some(subject_a) = selection.active else { return false };
            if selection.selected.len() != 2 || !selection.selected.contains(&subject_a) {
                return false;
            }
            let Some(subject_b) = selection.selected.into_iter().find(|id| *id != subject_a) else { return false };

            let shot = if *keep_framed {
                WorkflowAction::KeepTwoSubjectsFramed { subject_a, subject_b, preset: *preset, distance_m: None }
            } else {
                WorkflowAction::FrameTwoSubjects { subject_a, subject_b, preset: *preset, distance_m: None }
            };

            apply_chrome_action(melyth, Action::Workflow(shot))
        }
        L16FormCommand::CaptureBoard => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::UpdateCompareBoard { cell_size: None, scale_metres_per_pixel: None }),
        ),
        L16FormCommand::ReviewProposal { generation, accept } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::ReviewProposalBatch { batch_id: generation.to_string(), accept: *accept }),
        ),
        L16FormCommand::ReviewClientChanges { step_count, keep } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::ReviewClientChanges { step_count: usize::from(*step_count), keep: *keep }),
        ),
        L16FormCommand::MirrorPart => {
            let Some(part) = melyth.engine.project().selection().active else { return false };

            apply_chrome_action(melyth, Action::Pipeline(PipelineAction::MirrorPart { part: part.0 }))
        }
        L16FormCommand::JoinMeshes => apply_chrome_action(melyth, Action::Object(ObjectAction::JoinObjects)),
        L16FormCommand::AlignToActiveX => apply_chrome_action(
            melyth,
            Action::Object(ObjectAction::AlignObjects {
                align_axis: [true, false, false],
                align_mode: AlignMode::Centers,
                bb_quality: true,
                relative_to: AlignRelativeTo::Active,
            }),
        ),
        L16FormCommand::ImportReferences => {
            asked_file_select_of(melyth, FileSelectOperation::ImportReferences);

            false
        }
        L16FormCommand::AlignReferences => {
            apply_chrome_action(melyth, Action::Pipeline(PipelineAction::AutoAlign { height: None }))
        }
        L16FormCommand::MatchToOutlines => {
            let Some(part) = melyth.engine.project().selection().active else { return false };
            let Some(region) = melyth.engine.whole_part_match_region(part, DEFAULT_OUTLINE_FAIRNESS) else {
                return false;
            };

            apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::ApplyMatchBrush {
                    part: Some(part),
                    stroke_center: region.center.to_array(),
                    radius_m: region.radius_m,
                    target_points: Vec::new(),
                    fairness_weight: Some(region.fairness),
                }),
            )
        }
        L16FormCommand::BuildFromPhotos => {
            apply_chrome_action(melyth, Action::Workflow(WorkflowAction::BuildFromPhotos))
        }
        L16FormCommand::StartTrace => {
            apply_chrome_action(melyth, Action::Pipeline(PipelineAction::NewPart { name: "Trace".to_owned() }))
        }
        L16FormCommand::TraceReference { part, reference } => apply_chrome_action(
            melyth,
            Action::Pipeline(PipelineAction::AutoOutline {
                part: *part,
                reference: *reference,
                within: None,
                lasso: None,
                mode: None,
            }),
        ),
        L16FormCommand::ExportModel => {
            use melyth_interface::view_state::file_select_operation::FileSelectFormat;

            asked_file_select_of(melyth, FileSelectOperation::Export(FileSelectFormat::Obj));

            false
        }
        L16FormCommand::DismissGuide { dismissed } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::AdvanceGuidedWorkflow { dismiss: Some(*dismissed) }),
        ),
        L16FormCommand::PinActiveInFrame => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::PinPointInFrame {
                camera: None,
                world_point_metres: None,
                part: None,
                frame_point: None,
            }),
        ),
        L16FormCommand::ClearFramePins => {
            apply_chrome_action(melyth, Action::Workflow(WorkflowAction::ClearFramePins { camera: None }))
        }
        L16FormCommand::SideSlots => {
            apply_chrome_action(melyth, Action::ObjectData(ObjectDataAction::AddSideMaterialSlots { part: None }))
        }
        L16FormCommand::Stylise { style } => apply_chrome_action(
            melyth,
            Action::MeshSurface(MeshSurfaceAction::StyliseMesh {
                part: None,
                style: *style,
                strength: STYLISE_STRENGTH,
                example_part: None,
            }),
        ),
        L16FormCommand::Caricature => apply_chrome_action(
            melyth,
            Action::MeshSurface(MeshSurfaceAction::CaricatureMesh {
                part: None,
                strength: CARICATURE_STRENGTH,
                relative_to_part: None,
            }),
        ),
        L16FormCommand::FaceCursor => {
            let cursor = melyth.engine.project().cursor();

            apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::SnapAssetFrontUp {
                    part: None,
                    target_point: cursor.location_metres,
                    local_front: None,
                    local_up: None,
                }),
            )
        }
        L16FormCommand::AddWithSideSlots { primitive } => apply_chrome_action(
            melyth,
            Action::ObjectData(ObjectDataAction::AddWithSideMaterialSlots { add: unset_addition_of(*primitive) }),
        ),
        L16FormCommand::MaterialPreset { preset } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::ApplyMaterialPreset {
                part: None,
                preset: Some(preset.clone()),
                roughness: None,
            }),
        ),
        L16FormCommand::PhysicsMaterial { material } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::SetPhysicsMaterialIntent {
                part: None,
                material: Some(material.clone()),
                heavier: None,
                stiffer: None,
                bouncier: None,
                wetter: None,
            }),
        ),
        L16FormCommand::PhysicsDial { step } => {
            let (heavier, bouncier, wetter) = step.heavier_bouncier_wetter();

            apply_chrome_action(
                melyth,
                Action::Workflow(WorkflowAction::SetPhysicsMaterialIntent {
                    part: None,
                    material: None,
                    heavier: Some(heavier),
                    stiffer: None,
                    bouncier: Some(bouncier),
                    wetter: Some(wetter),
                }),
            )
        }
        L16FormCommand::FillWithTetrahedra => apply_chrome_action(
            melyth,
            Action::MeshSurface(MeshSurfaceAction::Tetrahedralize {
                part: None,
                element_size_metres: None,
                max_tetrahedra: None,
            }),
        ),
        L16FormCommand::ClearVolumeMesh => {
            apply_chrome_action(melyth, Action::MeshSurface(MeshSurfaceAction::ClearVolumeMesh { part: None }))
        }
        L16FormCommand::ShapeKeyBlend { rigid } => {
            let blend = if *rigid { ShapeKeyBlend::Rigid } else { ShapeKeyBlend::Linear };

            apply_chrome_action(melyth, Action::MeshSurface(MeshSurfaceAction::SetShapeKeyBlend { part: None, blend }))
        }
        L16FormCommand::ShowVersionChanges { detail } => shown_version_changes(melyth, state, *detail),
        L16FormCommand::HideVersionChanges => hidden_version_changes(state),
        L16FormCommand::ShowCutAway { axis, depth_eighths } => shown_cut_away(melyth, state, *axis, *depth_eighths),
        L16FormCommand::HideCutAway => hidden_cut_away(state),
        L16FormCommand::ShowChangedPart { part } => apply_chrome_action(
            melyth,
            Action::Object(ObjectAction::SelectParts {
                parts: vec![*part],
                mode: RegionSelect::Set,
                gesture: None,
                tool: None,
            }),
        ),
        L16FormCommand::ShowBuildStep { parts, .. } => apply_chrome_action(
            melyth,
            Action::Object(ObjectAction::SelectParts {
                parts: parts.clone(),
                mode: RegionSelect::Set,
                gesture: None,
                tool: None,
            }),
        ),
        L16FormCommand::AcceptSculptSuggestions { indices } => apply_chrome_action(
            melyth,
            Action::UiTools(UiToolsAction::AcceptSculptSuggestions {
                suggestions: indices.iter().map(|index| usize::from(*index)).collect(),
            }),
        ),
        L16FormCommand::RepeatSculptStrokesMirrored { strokes } => apply_chrome_action(
            melyth,
            Action::UiTools(UiToolsAction::RepeatSculptWorkflow {
                strokes: usize::from(*strokes),
                placement: SculptRepeatPlacement::MirroredSide,
            }),
        ),
        L16FormCommand::LastingConstraint { kind } => {
            let selection = melyth.engine.project().selection();
            let Some(active) = selection.active else { return false };
            let Some(other) = selection.selected.iter().copied().find(|part| *part != active) else { return false };

            apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::AddAndSolveGeometricConstraint {
                    kind: *kind,
                    part_a: active,
                    part_b: other,
                    target_value: None,
                }),
            )
        }
        L16FormCommand::VariantGallery { count } => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::GenerateVariantGallery {
                part: None,
                count: usize::from(*count),
                fixed_height_m: None,
                held_parameters: Vec::new(),
            }),
        ),
        L16FormCommand::AlignmentGuides { choice } => {
            let guides_on = melyth.engine.project().tool_settings().snap_alignment_guides;
            let (on, angle_degrees, distance_metres) = choice.on_angle_and_distance(guides_on);

            apply_chrome_action(
                melyth,
                Action::UiTools(UiToolsAction::SetAlignmentGuides { on, angle_degrees, distance_metres }),
            )
        }
        L16FormCommand::PartsListPreset => apply_chrome_action(
            melyth,
            Action::Workflow(WorkflowAction::ApplyMaterialPreset { part: None, preset: None, roughness: None }),
        ),
        L16FormCommand::OnionSkins { neighbours, frame_step } => {
            applied_optional(melyth, onion_row_action(engine, *neighbours, *frame_step))
        }
        L16FormCommand::TcbKeys { preset } => {
            applied_optional(melyth, tcb_keys_row_action(engine, preset.tension_continuity_bias()))
        }
        L16FormCommand::ShortestPathRotationKeys => {
            applied_optional(melyth, shortest_rotation_row_action(engine))
        }
        L16FormCommand::SphericalRotation { bone, spherical } => {
            applied_optional(melyth, spherical_rotation_row_action(engine, bone, *spherical))
        }
        L16FormCommand::ActionSynopsis { pose_count } => {
            applied_optional(melyth, synopsis_row_action(engine, *pose_count))
        }
        L16FormCommand::MotionSummaryImage { pose_count, view } => {
            applied_optional(melyth, summary_image_row_action(engine, *pose_count, *view))
        }
        L16FormCommand::SyncDanceToMusic => {
            asked_file_select_of(melyth, FileSelectOperation::DanceMusic);

            false
        }
        L16FormCommand::PlayCreatureMotion { motion_action } => {
            applied_optional(melyth, creature_play_row_action(engine, motion_action))
        }
        L16FormCommand::DrapePattern => {
            let pattern = &state.view.pattern_editor;
            let action = drape_pattern_row_action(engine, pattern.pieces.clone(), pattern.seams.clone());

            applied_optional(melyth, action)
        }
        L16FormCommand::ExportPatternSvg => {
            asked_file_select_of(melyth, FileSelectOperation::ExportPatternSvg);

            false
        }
        L16FormCommand::PreviewMotionDoodle => applied_optional(
            melyth,
            doodle_preview_row_action(&state.view.tool_stroke_px, state.view.tool_stroke_seconds),
        ),
        L16FormCommand::ApplyMotionDoodle => {
            let applied = applied_optional(
                melyth,
                doodle_apply_row_action(&state.view.tool_stroke_px, state.view.tool_stroke_seconds),
            );

            if applied {
                clear_tool_stroke(state);
            }

            applied
        }
        L16FormCommand::ClearToolStroke => {
            clear_tool_stroke(state);

            false
        }
        L16FormCommand::TogglePatternSide => {
            toggle_pattern_side(&mut state.view.pattern_editor);

            false
        }
        L16FormCommand::RemoveLastPatternPiece => {
            state.pattern_edited |= remove_last_pattern_piece(&mut state.view.pattern_editor);

            false
        }
        L16FormCommand::BuildPlush => {
            let outline_metres = spaced_outline_metres(&state.view.tool_stroke_px);
            let applied = applied_optional(melyth, plush_row_action(outline_metres));

            if applied {
                clear_tool_stroke(state);
            }

            applied
        }
        L16FormCommand::PoseAlongLine => {
            let applied = applied_optional(melyth, line_of_action_row_action(&state.view.tool_stroke_px));

            if applied {
                clear_tool_stroke(state);
            }

            applied
        }
        L16FormCommand::PlacePuppetSpot => {
            let applied = applied_optional(melyth, puppet_spot_row_action(&state.view.tool_stroke_px));

            if applied {
                clear_tool_stroke(state);
            }

            applied
        }
        L16FormCommand::RecordPuppetPerformance => {
            let action = puppet_performance_row_action(&state.view.tool_stroke_px, state.view.tool_stroke_seconds);
            let applied = applied_optional(melyth, action);

            if applied {
                clear_tool_stroke(state);
            }

            applied
        }
        L16FormCommand::GenerateBreathing { calm, talking } => {
            applied_optional(melyth, breathing_row_action(engine, (*calm, *talking)))
        }
        L16FormCommand::ModalWobble { preset, pace } => {
            let settings = (pace.speed_factor(), pace.amplitude_factor(), pace.stays_in_place());

            applied_optional(melyth, modal_wobble_row_action(engine, preset.mode_weights(), settings))
        }
        L16FormCommand::GenerateNaturalIdle { personality } => {
            applied_optional(melyth, natural_idle_row_action(engine, *personality))
        }
        L16FormCommand::SetInterference { enabled } => {
            applied_optional(melyth, interference_row_action(engine, *enabled))
        }
        L16FormCommand::ScatterSelected { count } => {
            applied_optional(melyth, scatter_row_action(engine, usize::from(*count)))
        }
        L16FormCommand::PhysicsWeight { percent } => {
            applied_optional(melyth, physics_weight_row_action(engine, f32::from(*percent) / 100.0))
        }
        L16FormCommand::LeggedGait { gait, along_path } => {
            applied_optional(melyth, legged_gait_row_action(engine, *gait, *along_path))
        }
        L16FormCommand::ApplyMood { neutral_cycle, mood_cycle } => {
            applied_optional(melyth, mood_row_action(engine, (neutral_cycle, mood_cycle)))
        }
        L16FormCommand::TranslateStyle { plain_example, styled_example } => {
            applied_optional(melyth, style_row_action(engine, (plain_example, styled_example)))
        }
        L16FormCommand::PoseFromText { prompt } => {
            applied_optional(melyth, text_pose_row_action(engine, prompt))
        }
        L16FormCommand::InertialHandOver { from_action } => {
            applied_optional(melyth, hand_over_row_action(engine, from_action))
        }
    }
}

fn unset_addition_of(primitive: SlottedPrimitive) -> ObjectAddAction {
    match primitive {
        SlottedPrimitive::Plane => ObjectAddAction::AddPlane {
            size_metres: None,
            generate_uvs: None,
            name: None,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
        },
        SlottedPrimitive::Cube => ObjectAddAction::AddCube {
            size_metres: None,
            generate_uvs: None,
            name: None,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
            scale: None,
        },
        SlottedPrimitive::Cylinder => ObjectAddAction::AddCylinder {
            vertices: None,
            radius_metres: None,
            depth_metres: None,
            cap_fill: None,
            generate_uvs: None,
            name: None,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
            scale: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern_host() -> L16ToolsHostState {
        let mut state = L16ToolsHostState::default();

        state.view.active_tool = L16ViewportTool::SewingPattern2d;

        state
    }

    fn drawn_square(state: &mut L16ToolsHostState, origin: [f32; 2]) {
        let [x, y] = origin;

        draw_tool_stroke(state, GesturePhase::Begin, [x, y]);

        for point in [[x + 200.0, y], [x + 200.0, y + 200.0], [x, y + 200.0]] {
            draw_tool_stroke(state, GesturePhase::Move, point);
        }

        draw_tool_stroke(state, GesturePhase::End, [x, y]);
    }

    #[test]
    fn a_drag_in_the_pattern_editor_draws_a_piece_and_two_clicks_sew_a_seam() {
        let mut state = pattern_host();

        drawn_square(&mut state, [0.0, 0.0]);
        drawn_square(&mut state, [400.0, 0.0]);

        assert_eq!(state.view.pattern_editor.pieces.len(), 2);
        assert!(state.view.tool_stroke_px.is_empty());

        for point in [[100.0, 0.0], [400.0, 100.0]] {
            draw_tool_stroke(&mut state, GesturePhase::Begin, point);
            draw_tool_stroke(&mut state, GesturePhase::End, point);
        }

        assert_eq!(state.view.pattern_editor.seams.len(), 1);
    }

    #[test]
    fn a_drag_from_a_corner_moves_that_corner_and_draws_no_new_piece() {
        let mut state = pattern_host();

        drawn_square(&mut state, [0.0, 0.0]);
        draw_tool_stroke(&mut state, GesturePhase::Begin, [200.0, 0.0]);
        draw_tool_stroke(&mut state, GesturePhase::Move, [240.0, 0.0]);
        draw_tool_stroke(&mut state, GesturePhase::End, [240.0, 0.0]);

        assert_eq!(state.view.pattern_editor.pieces.len(), 1);
        assert_eq!(state.view.pattern_editor.pieces[0].outline_metres[1], [0.6, 0.0]);
    }

    #[test]
    fn a_doodle_stroke_is_kept_with_its_drawing_time_for_the_preview_and_apply_rows() {
        let mut state = L16ToolsHostState::default();

        state.view.active_tool = L16ViewportTool::MotionDoodle;
        draw_tool_stroke(&mut state, GesturePhase::Begin, [0.0, 0.0]);
        draw_tool_stroke(&mut state, GesturePhase::Move, [50.0, -30.0]);
        draw_tool_stroke(&mut state, GesturePhase::End, [100.0, 0.0]);

        assert_eq!(state.view.tool_stroke_px, vec![[0.0, 0.0], [50.0, -30.0], [100.0, 0.0]]);
        assert!(state.view.tool_stroke_seconds >= 0.0);
        assert!(doodle_preview_row_action(&state.view.tool_stroke_px, state.view.tool_stroke_seconds).is_some());
        assert_eq!(state.view.doodle_segments.len(), 1, "the stroke is read into its motions as it ends");
    }
}
