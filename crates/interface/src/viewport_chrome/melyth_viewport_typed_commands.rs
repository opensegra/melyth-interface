use crate::viewport_chrome::chrome_command::{ChromeCommand, WeightCommand};
use crate::viewport_chrome::chrome_mode::MeshSelectKind;
use melyth_action_values::rigging::preferences::defaults::blank_image;
use melyth_action_values::rigging::preferences::defaults::image_side;
use melyth_actions::mesh::mesh_select_actions::mesh_select_action::MeshSelectAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_foundation::mesh::ElementKind;
use melyth_foundation::names::variant_names::named_variant;
use melyth_actions::operator_ids::Action;
use melyth_actions::actions_paint::PaintAction;
use melyth_actions::actions_sculpt::sculpt_action::SculptAction;
use melyth_action_values::sculpt_paint::sculpt_choices::{MaskBoundaryMode, MaskSettingsSource};

fn element_kind_of(kind: MeshSelectKind) -> ElementKind {
    match kind {
        MeshSelectKind::Vertex => ElementKind::Vertex,
        MeshSelectKind::Edge => ElementKind::Edge,
        MeshSelectKind::Face => ElementKind::Face,
    }
}

fn weight_action_of(command: WeightCommand, group: Option<usize>) -> Option<Action> {
    let object_data = match (command, group) {
        (WeightCommand::PasteVertexWeight, Some(weight_group)) => {
            ObjectDataAction::PasteVertexWeight { part: None, weight_group }
        }
        (WeightCommand::DeleteVertexWeight, Some(weight_group)) => {
            ObjectDataAction::DeleteVertexWeight { part: None, weight_group }
        }
        (WeightCommand::SetActiveWeightGroup, Some(weight_group)) => {
            ObjectDataAction::SetActiveWeightGroup { part: None, weight_group }
        }
        (WeightCommand::CopyActiveVertexWeights, None) => ObjectDataAction::CopyActiveVertexWeights { part: None },
        (WeightCommand::NormalizeActiveVertex, None) => ObjectDataAction::NormalizeActiveVertex { part: None },
        _ => return None,
    };

    Some(Action::ObjectData(object_data))
}

pub fn typed_chrome_action(command: &ChromeCommand) -> Option<Action> {
    match command {
        ChromeCommand::SetMeshSelectMode { kind, extend, expand } => {
            Some(Action::MeshSelect(MeshSelectAction::SetMeshSelectMode {
                kind: element_kind_of(*kind),
                extend: Some(*extend),
                expand: Some(*expand),
            }))
        }
        ChromeCommand::ToggleDynamicTopology => Some(Action::Sculpt(SculptAction::DynamicTopologyToggle)),
        ChromeCommand::MaskFromCavity => Some(Action::Sculpt(SculptAction::MaskFromCavity {
            mix_mode: None,
            mix_factor: None,
            settings_source: Some(MaskSettingsSource::Scene),
            factor: None,
            blur_steps: None,
            use_curve: None,
            invert: None,
        })),
        ChromeCommand::MaskFromBoundary { face_sets } => Some(Action::Sculpt(SculptAction::MaskFromBoundary {
            mix_mode: None,
            mix_factor: None,
            settings_source: Some(MaskSettingsSource::Scene),
            boundary_mode: Some(match face_sets {
                true => MaskBoundaryMode::FaceSets,
                false => MaskBoundaryMode::Mesh,
            }),
            propagation_steps: None,
        })),
        ChromeCommand::AddTexturePaintSlot { layer } => {
            let layer = named_variant(layer.as_str())?;

            Some(Action::Paint(PaintAction::AddTexturePaintSlot {
                layer,
                name: None,
                color: None,
                width: image_side(),
                height: image_side(),
                alpha: true,
                generated_type: blank_image(),
                float: false,
                tiled: false,
            }))
        }
        ChromeCommand::RunWeightCommand { command, group } => weight_action_of(*command, *group),
        _ => None,
    }
}
