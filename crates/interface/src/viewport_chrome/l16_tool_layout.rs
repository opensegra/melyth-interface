use melyth_action_values::document::version_change_detail::VersionChangeDetail;
use melyth_action_values::rigging::geometric_constraint_kind::GeometricConstraintKind;
use melyth_action_values::rigging::two_shot_preset::TwoShotPresetKind;
use melyth_actions::mesh::mesh_surface_actions::mesh_surface_action::MeshStyle;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::l16_ui_tools::{L16ViewportTool, L16ViewportToolsViewState};

use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::operations::l16_adaptive_ui::{NextEdit, NextEditSuggestion, suggest_next_edits_for_selection};
use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas};
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeDragKind};
use crate::viewport_chrome::l16_animation_action_rows::form_choice;
use crate::viewport_chrome::l16_animation_panel_layout::lay_out_animation_panel;
use crate::viewport_chrome::l16_form_command::{
    GALLERY_VARIANTS, GuideChoice, L16FormCommand, PhysicsDialStep, SlottedPrimitive,
};
use crate::viewport_chrome::l16_guide_strip::lay_out_guide_strip;
use crate::viewport_chrome::l16_mesh_strip_choices::{push_cut_away_choices, push_scatter_choices};
use crate::viewport_chrome::l16_motion_panel_layout::lay_out_motion_library;
use crate::viewport_chrome::l16_stroke_tool_layout::{
    lay_out_stroke_tool_buttons, lay_out_stroke_tool_pad, stroke_tool_select_buttons_of,
};
use crate::viewport_chrome::l16_viewport_tool_overlays::draw_viewport_tool_overlays;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_foundation::interface_draw_list::rgba::Rgba;

const PAD_INSET_POINTS: f32 = 40.0;
const MIRRORED_WORKFLOW_STROKES: usize = 3;
const FIX_TARGET_POINTS: f32 = 16.0;
const FIX_TOOLTIP: &str = "Fair only this flagged patch";
const PAD_CONTROL_ID: &str = "l16.pose_frame.pad";
const PAD_TOOLTIP: &str = "Click to place the next joint, drag a joint to move it, click a joint to flip its depth";
const WARNING_TEXT_COLOUR: Rgba = Rgba { red: 0.98, green: 0.36, blue: 0.3, alpha: 1.0 };
const STATUS_TEXT_COLOUR: Rgba = Rgba { red: 0.9, green: 0.92, blue: 0.98, alpha: 1.0 };

pub fn pose_frame_pad_of(area: PointRect) -> Option<PointRect> {
    let pad = PointRect::new(
        area.x + PAD_INSET_POINTS,
        area.y + PAD_INSET_POINTS,
        area.width - 2.0 * PAD_INSET_POINTS,
        area.height - 2.0 * PAD_INSET_POINTS,
    );

    (pad.width > 0.0 && pad.height > 0.0).then_some(pad)
}

pub fn l16_tool_buttons_of(panels: &ViewportPanelsSnapshot) -> Vec<(&'static str, ChromeCommand)> {
    let tools = &panels.l16_tools;
    let drawing = tools.active_tool == L16ViewportTool::DrawFramePose;
    let mut buttons: Vec<(&'static str, ChromeCommand)> = next_edits_of(tools)
        .first()
        .map(|primary| (primary.label, ChromeCommand::RunL16Form { form: next_edit_command(primary.edit) }))
        .into_iter()
        .collect();

    buttons.push(("Check Surface", ChromeCommand::RunSurfaceCheck));
    buttons.push(("Preview Similar", ChromeCommand::PreviewSimilarShapes));

    if tools.similar_replacement_ready && !tools.similar_matches.is_empty() {
        buttons.push(("Replace Similar", ChromeCommand::ReplaceSimilarShapes));
    }

    if !tools.surface_findings.is_empty() {
        buttons.push(("Clear Findings", ChromeCommand::ClearSurfaceFindings));
    }

    buttons.push(("Threshold -", ChromeCommand::StepSurfaceThreshold { up: false }));
    buttons.push(("Threshold +", ChromeCommand::StepSurfaceThreshold { up: true }));
    buttons.push(("Asymmetry", ChromeCommand::ToggleSurfaceAsymmetry));

    if tools.in_object_mode {
        buttons.push((tools.trackpad_drives.label(), ChromeCommand::CycleTrackpadDrives));
    }

    match drawing {
        true => buttons.push(("Stop Drawing Pose", ChromeCommand::SelectL16Tool { tool: L16ViewportTool::None })),
        false => buttons.push(("Draw Pose", ChromeCommand::SelectL16Tool { tool: L16ViewportTool::DrawFramePose })),
    }

    if drawing && !tools.pose_frame_joints.is_empty() {
        buttons.push(("Solve Pose", ChromeCommand::SolvePoseFrame));
        buttons.push(("Clear Pose", ChromeCommand::ClearPoseFrame));
    }

    if tools.two_suns_warning.is_some() {
        buttons.push(("Merge Suns", ChromeCommand::MergeTwoSuns));
    }

    buttons.push(("Readable View", ChromeCommand::TurnToReadableView));
    buttons.push(("Camera to Readable View", ChromeCommand::AimCameraAtReadableView));
    buttons.push(("Find Overdrawn", ChromeCommand::FindOverdrawnStrokes));

    if tools.overdrawn_group_count.is_some_and(|groups| groups > 0) {
        buttons.push(("Merge Overdrawn", ChromeCommand::MergeOverdrawnGroups));
    }

    buttons.push(("Motion Library", ChromeCommand::ToggleMotionLibrary));
    buttons.push(("Animation Check", ChromeCommand::ToggleAnimationPanel));

    buttons.extend(stroke_tool_select_buttons_of(tools));

    if tools.loft_exponent.is_some() {
        buttons.push(("Rounder", ChromeCommand::StepLoftExponent { up: false }));
        buttons.push(("Boxier", ChromeCommand::StepLoftExponent { up: true }));
    }

    buttons
}

pub fn l16_tool_status_of(panels: &ViewportPanelsSnapshot) -> Option<(String, Rgba)> {
    let tools = &panels.l16_tools;

    if let Some(warning) = &tools.two_suns_warning {
        return Some((format!("Two suns disagree by {:.0} degrees", warning.angle_deg), WARNING_TEXT_COLOUR));
    }

    if !tools.surface_findings.is_empty() {
        let open = tools.surface_findings.iter().filter(|finding| !finding.fixed).count();

        return Some((format!("Surface findings: {open}"), WARNING_TEXT_COLOUR));
    }

    if let Some(groups) = tools.overdrawn_group_count {
        return Some((format!("Overdrawn groups to merge: {groups}"), STATUS_TEXT_COLOUR));
    }

    if tools.active_tool == L16ViewportTool::DrawFramePose {
        return Some((format!("Joints placed: {}", tools.pose_frame_joints.len()), STATUS_TEXT_COLOUR));
    }

    surface_settings_status_of(tools)
        .or_else(|| tools.loft_exponent.map(|exponent| format!("Loft exponent {exponent:.2}")))
        .map(|text| (text, STATUS_TEXT_COLOUR))
}

pub fn surface_settings_status_of(tools: &L16ViewportToolsViewState) -> Option<String> {
    (tools.surface_threshold_mm > 0.0).then(|| {
        let asymmetry = if tools.surface_check_asymmetry { "on" } else { "off" };

        format!("Surface threshold {:.1} mm, asymmetry {asymmetry}", tools.surface_threshold_mm)
    })
}

pub fn l16_review_choices_of(panels: &ViewportPanelsSnapshot) -> Vec<OperationChoice> {
    let mut choices = Vec::new();

    if let Some((generation, summary)) = &panels.l16_tools.proposal_review {
        choices.extend([("Accept all", true), ("Reject all", false)].map(|(action, accept)| {
            form_choice(
                format!("{action} · {summary}"),
                L16FormCommand::ReviewProposal { generation: *generation, accept },
            )
        }));
    }

    if let Some((client, count)) = &panels.l16_tools.client_changes_review
        && let Ok(step_count) = u16::try_from(*count)
    {
        choices.extend([("Keep", true), ("Reject", false)].map(|(action, keep)| {
            form_choice(
                format!("{action} {count} changes from {client}"),
                L16FormCommand::ReviewClientChanges { step_count, keep },
            )
        }));
    }

    choices
}

fn next_edits_of(tools: &L16ViewportToolsViewState) -> Vec<NextEditSuggestion> {
    let selected: Vec<_> = tools.selected_mesh_names.iter().map(String::as_str).collect();

    suggest_next_edits_for_selection(&selected).into_iter().take(tools.suggestion_limit).collect()
}

fn next_edit_command(edit: NextEdit) -> L16FormCommand {
    match edit {
        NextEdit::MirrorPart => L16FormCommand::MirrorPart,
        NextEdit::JoinParts => L16FormCommand::JoinMeshes,
        NextEdit::AlignToActiveX => L16FormCommand::AlignToActiveX,
    }
}

pub fn l16_object_choices_of(panels: &ViewportPanelsSnapshot) -> Vec<OperationChoice> {
    let tools = &panels.l16_tools;
    let mut choices: Vec<OperationChoice> = tools
        .active_backdrop
        .map(|backdrop| {
            let label = if backdrop { "Include in Framing" } else { "Mark as Backdrop" };

            form_choice(label.to_owned(), L16FormCommand::SetBackdrop { enabled: !backdrop })
        })
        .into_iter()
        .collect();

    for suggestion in next_edits_of(tools).into_iter().skip(1).rev() {
        let mut choice = form_choice(suggestion.label.to_owned(), next_edit_command(suggestion.edit));

        choice.option.tooltip = Some(suggestion.preview_description);
        choices.insert(0, choice);
    }

    if tools.can_compare_references {
        choices.push(form_choice("Capture Compare Board".to_owned(), L16FormCommand::CaptureBoard));
    }

    if tools.active_mesh_in_object_mode && tools.can_match_to_outlines {
        choices.push(form_choice("Match to Outlines".to_owned(), L16FormCommand::MatchToOutlines));
    }

    if tools.can_frame_pair {
        for preset in [TwoShotPresetKind::TwoShot, TwoShotPresetKind::OverTheShoulder, TwoShotPresetKind::Profile] {
            let label = preset.label();

            choices.push(form_choice(
                format!("Camera · {label}"),
                L16FormCommand::FramePair { preset, keep_framed: false },
            ));
            choices.push(form_choice(
                format!("Camera · {label} · keep framed over the range"),
                L16FormCommand::FramePair { preset, keep_framed: true },
            ));
        }
    }

    if tools.in_object_mode {
        for group in &tools.build_history {
            let repeated = if group.repeats > 1 { format!(" ×{}", group.repeats) } else { String::new() };
            let steps = if group.first_step == group.last_step {
                format!("step {}", group.first_step)
            } else {
                format!("steps {}–{}", group.first_step, group.last_step)
            };

            choices.push(form_choice(
                format!("History · {}{repeated} · {steps}", group.label),
                L16FormCommand::ShowBuildStep { first_step: group.first_step, parts: group.parts.clone() },
            ));
        }
    }

    if tools.in_object_mode && tools.has_saved_version {
        for detail in VersionChangeDetail::ALL {
            choices.push(form_choice(
                format!("Changes Since Saved · {}", detail.label()),
                L16FormCommand::ShowVersionChanges { detail },
            ));
        }
    }

    for (index, row) in tools.version_changes.iter().enumerate() {
        let command = match row.part {
            Some(part) => L16FormCommand::ShowChangedPart { part },
            None => L16FormCommand::ShowVersionChanges { detail: VersionChangeDetail::PerPart },
        };
        let mut choice = form_choice(format!("Changed · {}", row.line), command);

        choice.option.identifier = format!("{}#{index}", choice.option.identifier);
        choices.push(choice);
    }

    if !tools.version_changes.is_empty() {
        choices.push(form_choice("Changes · Hide".to_owned(), L16FormCommand::HideVersionChanges));
    }

    for (index, suggestion) in tools.sculpt_suggestions.iter().enumerate() {
        let side = if suggestion.mirrored { "Mirrored" } else { "Next" };
        let label = format!("Sculpt · Accept {side} Stroke ({:.0}%)", suggestion.confidence * 100.0);

        choices.push(form_choice(label, L16FormCommand::AcceptSculptSuggestions { indices: vec![index as u8] }));
    }

    if tools.sculpt_suggestions.len() > 1 {
        let indices = (0..tools.sculpt_suggestions.len() as u8).collect();

        choices.push(form_choice(
            "Sculpt · Accept All Suggested Strokes".to_owned(),
            L16FormCommand::AcceptSculptSuggestions { indices },
        ));
    }

    if tools.sculpt_suggestions.iter().any(|suggestion| suggestion.mirrored) {
        for strokes in
            [1, MIRRORED_WORKFLOW_STROKES].into_iter().filter(|strokes| *strokes <= tools.sculpt_pattern_strokes)
        {
            let label = if strokes == 1 {
                "Sculpt · Repeat Last Stroke Mirrored".to_owned()
            } else {
                format!("Sculpt · Repeat Last {strokes} Strokes Mirrored")
            };

            choices.push(form_choice(label, L16FormCommand::RepeatSculptStrokesMirrored { strokes: strokes as u8 }));
        }
    }

    if tools.constraint_pair_ready {
        for kind in GeometricConstraintKind::ALL {
            choices.push(form_choice(
                format!("Constraint · {} to Active", kind.label()),
                L16FormCommand::LastingConstraint { kind },
            ));
        }
    }

    if tools.can_pin_active_in_frame {
        choices.push(form_choice("Camera · Pin Active Object in Frame".to_owned(), L16FormCommand::PinActiveInFrame));
    }
    if tools.frame_pin_count > 0 {
        choices.push(form_choice(
            format!("Camera · Clear {} Frame Pins", tools.frame_pin_count),
            L16FormCommand::ClearFramePins,
        ));
    }

    if tools.in_object_mode {
        for primitive in SlottedPrimitive::ALL {
            choices.push(form_choice(
                format!("Add {} with Top, Bottom and Side Slots", primitive.label()),
                L16FormCommand::AddWithSideSlots { primitive },
            ));
        }
    }

    if tools.active_mesh_in_object_mode {
        for (style, label) in
            [(MeshStyle::Cube, "Cube"), (MeshStyle::Faceted, "Faceted"), (MeshStyle::Rounded, "Rounded")]
        {
            choices.push(form_choice(format!("Shape · Stylise {label}"), L16FormCommand::Stylise { style }));
        }

        choices.push(form_choice("Shape · Caricature".to_owned(), L16FormCommand::Caricature));
        choices.push(form_choice("Mesh · Fill with Tetrahedra".to_owned(), L16FormCommand::FillWithTetrahedra));

        if let Some(enabled) = tools.active_interference {
            let label = if enabled { "Physics · Interference Off" } else { "Physics · Interference On" };

            choices.push(form_choice(label.to_owned(), L16FormCommand::SetInterference { enabled: !enabled }));
        }

        push_scatter_choices(tools, &mut choices);

        if tools.active_has_volume_mesh {
            choices.push(form_choice("Mesh · Clear Volume Mesh".to_owned(), L16FormCommand::ClearVolumeMesh));
            push_cut_away_choices(tools, &mut choices);
        }

        match tools.active_shape_key_rigid {
            Some(false) => choices
                .push(form_choice("Shape Key · Blend Rigid".to_owned(), L16FormCommand::ShapeKeyBlend { rigid: true })),
            Some(true) => choices.push(form_choice(
                "Shape Key · Blend Linear".to_owned(),
                L16FormCommand::ShapeKeyBlend { rigid: false },
            )),
            None => {}
        }

        if tools.active_has_recipe {
            choices.push(form_choice(
                format!("Recipe · Variant Gallery ({GALLERY_VARIANTS})"),
                L16FormCommand::VariantGallery { count: GALLERY_VARIANTS },
            ));
        }

        choices.push(form_choice("Object · Face 3D Cursor".to_owned(), L16FormCommand::FaceCursor));
        choices.push(form_choice("Add Top, Bottom and Side Slots".to_owned(), L16FormCommand::SideSlots));
        if let Some(preset) = &tools.active_parts_list_preset {
            choices
                .push(form_choice(format!("Material · From Parts List ({preset})"), L16FormCommand::PartsListPreset));
        }

        for name in ["Skin", "Eye", "Hair", "Cotton", "Denim", "Leather", "Metal", "Plastic", "Glass"] {
            choices.push(form_choice(
                format!("Material · {name}"),
                L16FormCommand::MaterialPreset { preset: name.to_owned() },
            ));
        }

        for name in ["Cotton", "Rubber", "Wood", "Steel", "Water", "Hair"] {
            choices.push(form_choice(
                format!("Physics · {name}"),
                L16FormCommand::PhysicsMaterial { material: name.to_owned() },
            ));
        }

        if tools.active_has_rigid_body {
            for step in PhysicsDialStep::ALL {
                choices.push(form_choice(format!("Physics · {}", step.label()), L16FormCommand::PhysicsDial { step }));
            }
        }
    }

    choices.extend(alignment_guide_choices(tools));

    choices
}

fn alignment_guide_choices(tools: &L16ViewportToolsViewState) -> Vec<OperationChoice> {
    if tools.guide_angle_degrees == 0 {
        return Vec::new();
    }

    let toggle = if tools.alignment_guides_on { "Snap · Alignment Guides Off" } else { "Snap · Alignment Guides On" };
    let mut choices =
        vec![form_choice(toggle.to_owned(), L16FormCommand::AlignmentGuides { choice: GuideChoice::Toggle })];

    for degrees in GuideChoice::ANGLE_STEPS_DEGREES.into_iter().filter(|degrees| *degrees != tools.guide_angle_degrees)
    {
        choices.push(form_choice(
            format!("Snap · Guide Lines Every {degrees}°"),
            L16FormCommand::AlignmentGuides { choice: GuideChoice::AngleStep { degrees } },
        ));
    }

    for centimetres in GuideChoice::RING_STEPS_CENTIMETRES
        .into_iter()
        .filter(|centimetres| *centimetres != tools.guide_ring_centimetres)
    {
        choices.push(form_choice(
            format!("Snap · Guide Rings Every {} m", f32::from(centimetres) / 100.0),
            L16FormCommand::AlignmentGuides { choice: GuideChoice::RingStep { centimetres } },
        ));
    }

    choices
}

pub fn lay_out_l16_tools(canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot, area: PointRect) {
    let tools = &panels.l16_tools;

    draw_viewport_tool_overlays(tools, PointRect::new(0.0, 0.0, area.max_x(), area.max_y()), &mut canvas.draw);

    if tools.active_tool == L16ViewportTool::DrawFramePose
        && let Some(pad) = pose_frame_pad_of(area)
    {
        canvas.push_bare_target(ButtonSpec {
            rect: pad,
            control_id: PAD_CONTROL_ID.to_owned(),
            kind: WidgetKind::Button,
            tooltip: Some(PAD_TOOLTIP.to_owned()),
            operation: ChromeCommand::Drag { gesture: ChromeDragKind::DrawPoseFrame }.into(),
        });
    }

    lay_out_stroke_tool_pad(canvas, tools, area);

    for finding in tools.surface_findings.iter().filter(|finding| !finding.fixed) {
        canvas.push_bare_target(ButtonSpec {
            rect: PointRect::new(
                finding.position[0] - FIX_TARGET_POINTS * 0.5,
                finding.position[1] - FIX_TARGET_POINTS * 0.5,
                FIX_TARGET_POINTS,
                FIX_TARGET_POINTS,
            ),
            control_id: format!("l16.surface_check.fix_target:{}", finding.id),
            kind: WidgetKind::Button,
            tooltip: Some(FIX_TOOLTIP.to_owned()),
            operation: ChromeCommand::FixSurfaceMarker { id: finding.id }.into(),
        });
    }

    lay_out_motion_library(canvas, tools, area);
    lay_out_animation_panel(canvas, tools, area);
    lay_out_stroke_tool_buttons(canvas, tools, area);

    lay_out_guide_strip(canvas, tools, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::viewport_chrome::l16_stroke_tool_layout::STROKE_TOOLS;
    use melyth_engine_session::l16_tool_reads::{BuildHistoryRowView, SculptSuggestionPreview, VersionChangeRowView};
    use melyth_screen_values::l16_ui_tools::{PoseFrameJointView, TrackpadDrives, TwoSunsWarningView};

    #[test]
    fn a_mesh_with_its_own_geometry_and_traced_outlines_offers_match_to_outlines() {
        let mut panels = ViewportPanelsSnapshot::default();
        let offered = |panels: &ViewportPanelsSnapshot| {
            l16_object_choices_of(panels).iter().any(|choice| choice.option.identifier == "sculpt.match_outlines")
        };

        panels.l16_tools.active_mesh_in_object_mode = true;

        assert!(!offered(&panels));

        panels.l16_tools.can_match_to_outlines = true;

        assert!(offered(&panels));
    }

    #[test]
    fn a_clients_unreviewed_changes_are_offered_to_keep_or_reject_with_their_count() {
        let mut panels = ViewportPanelsSnapshot::default();

        assert!(l16_review_choices_of(&panels).is_empty());

        panels.l16_tools.client_changes_review = Some(("assistant".to_owned(), 3));

        let choices = l16_review_choices_of(&panels);
        let identifiers: Vec<_> = choices.iter().map(|choice| choice.option.identifier.as_str()).collect();

        assert_eq!(identifiers, ["client_changes:3:true", "client_changes:3:false"]);
        assert_eq!(choices[1].option.label, "Reject 3 changes from assistant");
    }

    #[test]
    fn only_a_mesh_in_object_mode_offers_slots_and_presets() {
        let mut panels = ViewportPanelsSnapshot::default();

        assert!(l16_object_choices_of(&panels).is_empty());
        panels.l16_tools.active_backdrop = Some(true);
        assert_eq!(l16_object_choices_of(&panels)[0].option.identifier, "backdrop:false");
        panels.l16_tools.active_mesh_in_object_mode = true;
        assert!(l16_object_choices_of(&panels).iter().any(|choice| choice.option.identifier == "materials.side_slots"));
        assert!(
            l16_object_choices_of(&panels).iter().any(|choice| choice.option.identifier == "materials.preset:Glass")
        );
    }

    #[test]
    fn a_mesh_offers_tetrahedra_and_its_volume_and_shape_key_choices_only_when_they_apply() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.active_mesh_in_object_mode = true;

        let identifiers = |panels: &ViewportPanelsSnapshot| -> Vec<String> {
            l16_object_choices_of(panels).into_iter().map(|choice| choice.option.identifier).collect()
        };

        assert!(identifiers(&panels).contains(&"mesh.tetrahedralize".to_owned()));
        assert!(!identifiers(&panels).contains(&"mesh.clear_volume".to_owned()));
        assert!(!identifiers(&panels).iter().any(|identifier| identifier.starts_with("shape_key.")));

        assert!(!identifiers(&panels).contains(&"recipe.variant_gallery".to_owned()));

        panels.l16_tools.active_has_volume_mesh = true;
        panels.l16_tools.active_shape_key_rigid = Some(false);
        panels.l16_tools.active_has_recipe = true;

        assert!(identifiers(&panels).contains(&"recipe.variant_gallery".to_owned()));
        assert!(identifiers(&panels).contains(&"mesh.clear_volume".to_owned()));
        assert!(identifiers(&panels).contains(&"shape_key.blend_rigid:true".to_owned()));
    }

    #[test]
    fn a_mesh_offers_the_interference_switch_opposite_to_its_own() {
        let mut panels = ViewportPanelsSnapshot::default();
        let identifiers = |panels: &ViewportPanelsSnapshot| -> Vec<String> {
            l16_object_choices_of(panels).into_iter().map(|choice| choice.option.identifier).collect()
        };

        panels.l16_tools.active_mesh_in_object_mode = true;

        assert!(identifiers(&panels).iter().all(|identifier| !identifier.starts_with("physics.interference")));

        panels.l16_tools.active_interference = Some(false);

        assert!(identifiers(&panels).contains(&"physics.interference:true".to_owned()));

        panels.l16_tools.active_interference = Some(true);

        assert!(identifiers(&panels).contains(&"physics.interference:false".to_owned()));
    }

    #[test]
    fn a_saved_project_offers_its_changes_at_three_details_and_each_changed_row_selects_its_part() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.in_object_mode = true;
        assert!(l16_object_choices_of(&panels).iter().all(|choice| !choice.option.identifier.starts_with("changes.")));

        panels.l16_tools.has_saved_version = true;
        panels.l16_tools.version_changes = vec![
            VersionChangeRowView { line: "Cube: moved 1.50 m".to_owned(), part: Some(7) },
            VersionChangeRowView { line: "Cube: turned 30°".to_owned(), part: Some(7) },
        ];

        let choices = l16_object_choices_of(&panels);
        let labels: Vec<&str> = choices.iter().map(|choice| choice.option.label.as_str()).collect();

        for detail in VersionChangeDetail::ALL {
            assert!(labels.contains(&format!("Changes Since Saved · {}", detail.label()).as_str()), "{labels:?}");
        }

        let rows: Vec<&OperationChoice> =
            choices.iter().filter(|choice| choice.option.label.starts_with("Changed · ")).collect();

        assert_eq!(rows.len(), 2);
        assert_ne!(rows[0].option.identifier, rows[1].option.identifier, "two changes of one part are two choices");
        assert_eq!(
            rows[0].operation,
            PressedOperation::from(ChromeCommand::RunL16Form { form: L16FormCommand::ShowChangedPart { part: 7 } })
        );
        assert!(labels.contains(&"Changes · Hide"));
    }

    #[test]
    fn the_strip_lists_the_latest_build_steps_in_object_mode_and_each_selects_its_parts() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.build_history = vec![BuildHistoryRowView {
            label: "Move".to_owned(),
            repeats: 3,
            first_step: 4,
            last_step: 6,
            parts: vec![7],
        }];

        assert!(l16_object_choices_of(&panels).iter().all(|choice| !choice.option.identifier.starts_with("history.")));

        panels.l16_tools.in_object_mode = true;

        let choices = l16_object_choices_of(&panels);
        let Some(shown) = choices.iter().find(|choice| choice.option.identifier == "history.step:4") else {
            panic!("the move steps are listed")
        };

        assert_eq!(shown.option.label, "History · Move ×3 · steps 4–6");
        assert_eq!(
            shown.operation,
            PressedOperation::from(ChromeCommand::RunL16Form {
                form: L16FormCommand::ShowBuildStep { first_step: 4, parts: vec![7] }
            })
        );
    }

    #[test]
    fn shown_sculpt_suggestions_are_offered_one_by_one_and_together_and_the_mirror_repeats_only_strokes_made() {
        let mut panels = ViewportPanelsSnapshot::default();
        let suggestion = |mirrored: bool| SculptSuggestionPreview {
            stroke_points: vec![[1.0, 2.0], [3.0, 4.0]],
            confidence: 0.9,
            mirrored,
        };

        assert!(l16_object_choices_of(&panels).iter().all(|choice| !choice.option.identifier.starts_with("sculpt.")));

        panels.l16_tools.sculpt_suggestions = vec![suggestion(false), suggestion(true)];
        panels.l16_tools.sculpt_pattern_strokes = 2;

        let choices = l16_object_choices_of(&panels);
        let labels: Vec<&str> = choices.iter().map(|choice| choice.option.label.as_str()).collect();

        assert!(labels.contains(&"Sculpt · Accept Next Stroke (90%)"), "{labels:?}");
        assert!(labels.contains(&"Sculpt · Accept Mirrored Stroke (90%)"), "{labels:?}");
        assert!(labels.contains(&"Sculpt · Repeat Last Stroke Mirrored"), "{labels:?}");
        assert!(!labels.contains(&"Sculpt · Repeat Last 3 Strokes Mirrored"), "{labels:?}");

        let Some(all) = choices.iter().find(|choice| choice.option.label == "Sculpt · Accept All Suggested Strokes")
        else {
            panic!("both suggestions can be accepted together")
        };

        assert_eq!(
            all.operation,
            PressedOperation::from(ChromeCommand::RunL16Form {
                form: L16FormCommand::AcceptSculptSuggestions { indices: vec![0, 1] }
            })
        );
    }

    #[test]
    fn the_strip_offers_alignment_guides_and_only_the_steps_not_already_chosen() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.guide_angle_degrees = 15;
        panels.l16_tools.guide_ring_centimetres = 50;

        let identifiers: Vec<String> =
            l16_object_choices_of(&panels).into_iter().map(|choice| choice.option.identifier).collect();

        assert!(identifiers.contains(&"snap.guides".to_owned()));
        assert!(identifiers.contains(&"snap.guides.angle:45".to_owned()));
        assert!(!identifiers.contains(&"snap.guides.angle:15".to_owned()));
        assert!(identifiers.contains(&"snap.guides.ring:100".to_owned()));
        assert!(!identifiers.contains(&"snap.guides.ring:50".to_owned()));
        assert!(
            l16_object_choices_of(&panels).iter().any(|choice| choice.option.label == "Snap · Alignment Guides On")
        );

        panels.l16_tools.alignment_guides_on = true;

        assert!(
            l16_object_choices_of(&panels).iter().any(|choice| choice.option.label == "Snap · Alignment Guides Off")
        );
    }

    #[test]
    fn a_mesh_in_object_mode_offers_three_styles_and_a_caricature() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.active_backdrop = Some(false);

        let shapes = |panels: &ViewportPanelsSnapshot| -> Vec<String> {
            l16_object_choices_of(panels)
                .into_iter()
                .map(|choice| choice.option.identifier)
                .filter(|identifier| identifier.starts_with("shape."))
                .collect()
        };

        assert!(shapes(&panels).is_empty());
        panels.l16_tools.active_mesh_in_object_mode = true;
        assert_eq!(
            shapes(&panels),
            ["shape.stylise:Cube", "shape.stylise:Faceted", "shape.stylise:Rounded", "shape.caricature"]
        );
        assert!(l16_object_choices_of(&panels).iter().any(|choice| choice.option.identifier == "object.face_cursor"));
        assert!(
            l16_object_choices_of(&panels).iter().any(|choice| choice.option.identifier == "physics.material:Rubber")
        );
        assert!(
            !l16_object_choices_of(&panels).iter().any(|choice| choice.option.identifier == "physics.dial:Heavier")
        );

        panels.l16_tools.active_has_rigid_body = true;

        let dials: Vec<String> = l16_object_choices_of(&panels)
            .into_iter()
            .map(|choice| choice.option.identifier)
            .filter(|identifier| identifier.starts_with("physics.dial:"))
            .collect();

        assert_eq!(
            dials,
            [
                "physics.dial:Heavier",
                "physics.dial:Lighter",
                "physics.dial:Bouncier",
                "physics.dial:Duller",
                "physics.dial:Wetter"
            ]
        );
    }

    #[test]
    fn object_mode_offers_a_plane_cube_and_cylinder_with_side_slots() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.in_object_mode = true;

        let identifiers: Vec<String> =
            l16_object_choices_of(&panels).into_iter().map(|choice| choice.option.identifier).collect();

        assert_eq!(
            identifiers,
            ["materials.add_slotted:Plane", "materials.add_slotted:Cube", "materials.add_slotted:Cylinder"]
        );
    }

    #[test]
    fn frame_pins_are_offered_until_three_are_pinned_and_cleared_while_any_are() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.can_pin_active_in_frame = true;
        panels.l16_tools.frame_pin_count = 2;

        let identifiers: Vec<String> =
            l16_object_choices_of(&panels).into_iter().map(|choice| choice.option.identifier).collect();

        assert_eq!(identifiers, ["camera.pin_active", "camera.clear_pins"]);
    }

    #[test]
    fn a_part_with_a_parts_list_preset_offers_it_beside_the_named_presets() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.active_mesh_in_object_mode = true;
        assert!(
            !l16_object_choices_of(&panels)
                .iter()
                .any(|choice| choice.option.identifier == "materials.parts_list_preset")
        );

        panels.l16_tools.active_parts_list_preset = Some("cloth_denim".to_owned());

        let choices = l16_object_choices_of(&panels);
        let offered = choices.iter().find(|choice| choice.option.identifier == "materials.parts_list_preset");

        assert_eq!(
            offered.map(|choice| choice.option.label.as_str()),
            Some("Material · From Parts List (cloth_denim)")
        );
    }

    fn drawing_with_joints(count: usize) -> ViewportPanelsSnapshot {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.active_tool = L16ViewportTool::DrawFramePose;
        panels.l16_tools.pose_frame_joints = (0..count)
            .map(|joint| PoseFrameJointView { joint, position_px: [0.0, 0.0], depth_sign: 1.0, flipped: false })
            .collect();

        panels
    }

    #[test]
    fn an_idle_snapshot_offers_only_the_start_button() {
        let buttons = l16_tool_buttons_of(&ViewportPanelsSnapshot::default());

        assert_eq!(buttons.len(), 11 + STROKE_TOOLS.len());
        assert_eq!(buttons[0].1, ChromeCommand::RunSurfaceCheck);
        assert_eq!(buttons[2].1, ChromeCommand::StepSurfaceThreshold { up: false });
        assert_eq!(buttons[4].1, ChromeCommand::ToggleSurfaceAsymmetry);
        assert_eq!(buttons[5].1, ChromeCommand::SelectL16Tool { tool: L16ViewportTool::DrawFramePose });
        assert_eq!(buttons[6].1, ChromeCommand::TurnToReadableView);
        assert_eq!(buttons[7].1, ChromeCommand::AimCameraAtReadableView);
        assert_eq!(buttons[8].1, ChromeCommand::FindOverdrawnStrokes);
        assert_eq!(buttons[9].1, ChromeCommand::ToggleMotionLibrary);
        assert_eq!(buttons[10].1, ChromeCommand::ToggleAnimationPanel);
    }

    #[test]
    fn found_overdrawn_groups_add_the_merge_button_and_none_found_do_not() {
        let mut panels = ViewportPanelsSnapshot::default();
        let offers_merge = |panels: &ViewportPanelsSnapshot| {
            l16_tool_buttons_of(panels).iter().any(|(_, command)| *command == ChromeCommand::MergeOverdrawnGroups)
        };

        panels.l16_tools.overdrawn_group_count = Some(0);
        assert!(!offers_merge(&panels));

        panels.l16_tools.overdrawn_group_count = Some(2);
        assert!(offers_merge(&panels));
        assert_eq!(l16_tool_status_of(&panels).map(|(text, _)| text).as_deref(), Some("Overdrawn groups to merge: 2"));
    }

    #[test]
    fn drawing_with_joints_offers_stop_solve_and_clear() {
        let buttons = l16_tool_buttons_of(&drawing_with_joints(2));
        let commands: Vec<&ChromeCommand> = buttons.iter().map(|(_, command)| command).collect();

        assert!(commands.contains(&&ChromeCommand::SelectL16Tool { tool: L16ViewportTool::None }));
        assert!(commands.contains(&&ChromeCommand::SolvePoseFrame));
        assert!(commands.contains(&&ChromeCommand::ClearPoseFrame));
    }

    #[test]
    fn a_lofted_part_offers_rounder_and_boxier_and_shows_its_exponent() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.loft_exponent = Some(2.5);

        let buttons = l16_tool_buttons_of(&panels);
        let last_two: Vec<&ChromeCommand> = buttons.iter().rev().take(2).map(|(_, command)| command).collect();

        assert_eq!(buttons.len(), 13 + STROKE_TOOLS.len());
        assert_eq!(
            last_two,
            vec![&ChromeCommand::StepLoftExponent { up: true }, &ChromeCommand::StepLoftExponent { up: false }]
        );
        assert_eq!(l16_tool_status_of(&panels).map(|(text, _)| text).as_deref(), Some("Loft exponent 2.50"));
        assert_eq!(ChromeCommand::StepLoftExponent { up: true }.operator_id(), "l16.loft.exponent.up");
    }

    #[test]
    fn the_first_next_edit_is_one_strip_button_and_the_rest_stay_in_the_object_menu() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.selected_mesh_names = vec!["Arm".to_owned(), "Hand".to_owned()];
        panels.l16_tools.suggestion_limit = 3;

        let buttons = l16_tool_buttons_of(&panels);
        let object: Vec<String> =
            l16_object_choices_of(&panels).into_iter().map(|choice| choice.option.label).collect();

        assert_eq!(buttons[0], ("Join Selected", ChromeCommand::RunL16Form { form: L16FormCommand::JoinMeshes }));
        assert_eq!(object.first().map(String::as_str), Some("Align Centres on Active X"));
        assert!(!object.iter().any(|label| label == "Join Selected"));

        panels.l16_tools.suggestion_limit = 0;

        assert_eq!(l16_tool_buttons_of(&panels)[0].1, ChromeCommand::RunSurfaceCheck);
        assert!(
            !l16_object_choices_of(&panels).iter().any(|choice| choice.option.label == "Align Centres on Active X")
        );
    }

    #[test]
    fn object_mode_offers_the_trackpad_choice_named_for_what_a_scroll_moves() {
        let mut panels = ViewportPanelsSnapshot::default();

        assert!(
            !l16_tool_buttons_of(&panels).iter().any(|(_, command)| *command == ChromeCommand::CycleTrackpadDrives)
        );

        panels.l16_tools.in_object_mode = true;

        assert!(l16_tool_buttons_of(&panels).contains(&("Trackpad: View", ChromeCommand::CycleTrackpadDrives)));

        panels.l16_tools.trackpad_drives = TrackpadDrives::Objects;

        assert!(l16_tool_buttons_of(&panels).contains(&("Trackpad: Objects", ChromeCommand::CycleTrackpadDrives)));

        panels.l16_tools.trackpad_drives = TrackpadDrives::SurfaceGlide;

        assert!(l16_tool_buttons_of(&panels).contains(&("Trackpad: Glide", ChromeCommand::CycleTrackpadDrives)));
    }

    #[test]
    fn drawing_with_no_joints_offers_no_solve() {
        let buttons = l16_tool_buttons_of(&drawing_with_joints(0));

        assert!(!buttons.iter().any(|(_, command)| *command == ChromeCommand::SolvePoseFrame));
    }

    #[test]
    fn the_two_suns_warning_adds_the_merge_button_and_a_status_in_degrees() {
        let mut panels = ViewportPanelsSnapshot::default();

        panels.l16_tools.two_suns_warning = Some(TwoSunsWarningView { first: 0, second: 1, angle_deg: 90.0 });

        assert!(l16_tool_buttons_of(&panels).iter().any(|(_, command)| *command == ChromeCommand::MergeTwoSuns));
        assert_eq!(
            l16_tool_status_of(&panels).map(|(text, _)| text),
            Some("Two suns disagree by 90 degrees".to_owned())
        );
    }

    #[test]
    fn the_pad_sits_inside_the_scene_and_is_absent_when_the_scene_is_tiny() {
        let pad = pose_frame_pad_of(PointRect::new(0.0, 60.0, 400.0, 300.0));

        assert_eq!(pad, Some(PointRect::new(40.0, 100.0, 320.0, 220.0)));
        assert_eq!(pose_frame_pad_of(PointRect::new(0.0, 0.0, 70.0, 70.0)), None);
    }

    #[test]
    fn the_status_names_the_saved_threshold_and_whether_asymmetry_is_checked() {
        let mut panels = ViewportPanelsSnapshot::default();

        assert_eq!(l16_tool_status_of(&panels), None);

        panels.l16_tools.surface_threshold_mm = 2.0;
        panels.l16_tools.surface_check_asymmetry = true;

        assert_eq!(
            l16_tool_status_of(&panels).map(|(text, _)| text),
            Some("Surface threshold 2.0 mm, asymmetry on".to_owned())
        );
    }

    #[test]
    fn the_replace_button_waits_for_matches_and_a_replacement_shape() {
        let mut panels = ViewportPanelsSnapshot::default();
        let has_replace = |panels: &ViewportPanelsSnapshot| {
            l16_tool_buttons_of(panels).iter().any(|(_, command)| *command == ChromeCommand::ReplaceSimilarShapes)
        };

        panels.l16_tools.similar_replacement_ready = true;

        assert!(!has_replace(&panels));

        panels.l16_tools.similar_matches.push(melyth_engine_session::l16_tool_reads::SimilarMatchMarker {
            part: 4,
            position: [10.0, 10.0, 0.0],
            rotation_deg: 0.0,
            scale_ratio: 1.0,
        });

        assert!(has_replace(&panels));
    }
}
