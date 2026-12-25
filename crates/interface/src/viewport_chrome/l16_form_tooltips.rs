use crate::viewport_chrome::l16_form_command::L16FormCommand;

impl L16FormCommand {
    pub fn tooltip(&self) -> &'static str {
        match self {
            Self::ApplyMotionDetail { .. } => "Add the chosen motion detail to the active character's action",
            Self::OnionSkins { .. } => "Show ghosts of the neighbouring poses around the current frame",
            Self::ActionSynopsis { .. } => "Lay out the action's key poses side by side to read it at a glance",
            Self::MotionSummaryImage { .. } => "Render one picture that sums up the action's key poses",
            Self::TcbKeys { .. } => "Set the tension, continuity and bias of the selected keys",
            Self::ShortestPathRotationKeys => "Make every rotation key turn the short way round",
            Self::SphericalRotation { .. } => {
                "Interpolate this bone's rotation along the sphere, or back to Euler angles"
            }
            Self::SyncDanceToMusic => "Time the dance's key poses to the beats of the scene's sound",
            Self::PlayCreatureMotion { .. } => "Play this motion on the creature's rig",
            Self::SetBackdrop { .. } => "Treat the active object as the backdrop, or as an ordinary object again",
            Self::FramePair { .. } => "Frame the two subjects with the chosen camera preset",
            Self::PinActiveInFrame => "Hold the active object at its place in the camera's frame",
            Self::ClearFramePins => "Release every object held in the camera's frame",
            Self::CaptureBoard => "Capture each view next to its reference to compare the outlines",
            Self::ReviewProposal { accept: true, .. } => "Add every proposed part to the project as one step",
            Self::ReviewProposal { accept: false, .. } => "Dismiss the proposal without changing the project",
            Self::ReviewClientChanges { keep: true, .. } => {
                "Keep the assistant's latest changes and stop offering them for review"
            }
            Self::ReviewClientChanges { keep: false, .. } => "Undo the assistant's latest changes as one step",
            Self::BuildFromPhotos => "Align the pictures, then trace every untraced front and side view, as one step",
            Self::MatchToOutlines => {
                "Draw the mesh's silhouette onto its traced outlines, holding the rest of its shape"
            }
            Self::MirrorPart => "Mirror the active part to the other side",
            Self::JoinMeshes => "Join the selected meshes into the active one",
            Self::AlignToActiveX => "Line the selected objects up with the active one along X",
            Self::ImportReferences => "Import front and side pictures to model from",
            Self::AlignReferences => "Line the pictures up so they share one height and centre",
            Self::StartTrace => "Add a part to trace the pictures onto",
            Self::TraceReference { .. } => "Trace the subject's outline in this picture automatically",
            Self::ExportModel => "Export the model as an OBJ file",
            Self::DismissGuide { dismissed: true } => "Hide the next-step guide",
            Self::DismissGuide { dismissed: false } => "Show the next-step guide again",
            Self::SideSlots => "Give the mesh one material slot per side",
            Self::Stylise { .. } => "Restyle the mesh in the chosen look",
            Self::Caricature => "Exaggerate what sets this shape apart from the average",
            Self::FaceCursor => "Turn the active object to face the 3D cursor",
            Self::AddWithSideSlots { .. } => "Add this shape with one material slot per side",
            Self::MaterialPreset { .. } => "Give the active object this material",
            Self::PhysicsMaterial { .. } => "Make the active object behave like this material in physics",
            Self::PhysicsDial { .. } => "Step the physics material's feel up or down",
            Self::PartsListPreset => "Take the part's material from its parts-list entry",
            Self::DrapePattern => "Drape the garment pattern onto the body",
            Self::ExportPatternSvg => "Export the garment pattern pieces as an SVG file",
            Self::PreviewMotionDoodle => "Preview the motion drawn as a doodle",
            Self::ApplyMotionDoodle => "Turn the drawn doodle into keys on the active object",
            Self::ClearToolStroke => "Clear the stroke drawn with the current tool",
            Self::TogglePatternSide => "Switch which side of the pattern is edited",
            Self::RemoveLastPatternPiece => "Remove the pattern piece added last",
            Self::BuildPlush => "Build a sewn plush toy from the pattern",
            Self::PoseAlongLine => "Pose the character along the drawn line of action",
            Self::PlacePuppetSpot => "Place a puppet control spot on the character",
            Self::RecordPuppetPerformance => "Record the puppet performance as keys",
            Self::GenerateBreathing { .. } => "Add a breathing cycle to the character",
            Self::GenerateNaturalIdle { .. } => "Add a natural idle motion in this personality",
            Self::ApplyMood { .. } => "Give the cycle the mood of another cycle",
            Self::TranslateStyle { .. } => "Carry the style of one example motion onto another",
            Self::PoseFromText { .. } => "Pose the character from the written description",
            Self::AlignmentGuides { .. } => "Change the alignment guides shown while moving objects",
            Self::FillWithTetrahedra => "Fill the mesh with tetrahedra for soft-body physics",
            Self::ClearVolumeMesh => "Remove the mesh's tetrahedral volume",
            Self::ShapeKeyBlend { rigid: true } => "Blend the shape keys keeping each part rigid",
            Self::ShapeKeyBlend { rigid: false } => "Blend the shape keys linearly",
            Self::ModalWobble { .. } => "Add a physically shaped wobble to the object",
            Self::LeggedGait { .. } => "Make the legged character walk with this gait",
            Self::SetInterference { .. } => "Let the object push into others, or keep it from passing through them",
            Self::PhysicsWeight { .. } => "Set how strongly physics drives the object against its keys",
            Self::ScatterSelected { .. } => "Scatter copies of the other selected objects over the active surface",
            Self::VariantGallery { .. } => "Make a gallery of variations of the active part",
            Self::InertialHandOver { .. } => "Blend smoothly from the previous action into this one",
            Self::ShowBuildStep { .. } => "Show the model as it was at this build step",
            Self::LastingConstraint { .. } => "Keep this geometric relation true while editing",
            Self::AcceptSculptSuggestions { .. } => "Apply the suggested sculpt strokes",
            Self::RepeatSculptStrokesMirrored { .. } => "Repeat the latest sculpt strokes on the other side",
            Self::ShowVersionChanges { .. } => "Show what changed since the saved version",
            Self::ShowChangedPart { .. } => "Show this changed part",
            Self::HideVersionChanges => "Hide the version changes",
            Self::ShowCutAway { .. } => "Cut the mesh open to look inside its volume",
            Self::HideCutAway => "Close the cut-away view",
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::viewport_chrome::l16_form_command::L16FormCommand;

    #[test]
    fn every_guide_step_says_what_it_does() {
        for form in [
            L16FormCommand::ImportReferences,
            L16FormCommand::AlignReferences,
            L16FormCommand::BuildFromPhotos,
            L16FormCommand::CaptureBoard,
            L16FormCommand::ExportModel,
        ] {
            assert!(form.tooltip().len() > 10, "{form:?} has a tooltip");
        }
    }
}
