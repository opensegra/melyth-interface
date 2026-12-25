use glam::Vec2;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::command::tracing_commands::SetBoneCagePayload;
use melyth_action_values::document::command::tracing_commands::SetJointMarkPayload;
use melyth_action_values::document::command::tracing_commands::SetJointWidthPayload;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::reference::Guides;
use melyth_action_values::document::reference::ReferenceId;
use melyth_action_values::geometry::transform::bezier::BezierPoint;
use melyth_action_values::rigging::mesh_data::Outline;
use melyth_actions::pipeline::PipelineAction;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_foundation::names::variant_names::named_variant;

use crate::reference_editor::reference_command::{OutlineTarget, ReferenceCommand};
use crate::reference_editor::reference_snapshot::{OutlinePoint, PixelPoint};

use melyth_actions::press_plan::PressPlan;
use melyth_io_core::project_values_settings_core_export::editable_placement::EditablePlacement;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub enum ReferencePress {
    Plan(PressPlan),
    AutoOutline(Box<Action>),
}

fn pair(point: PixelPoint) -> [f32; 2] {
    [point.x, point.y]
}

fn vector(point: PixelPoint) -> Vec2 {
    Vec2::new(point.x, point.y)
}

fn bezier_of(point: &OutlinePoint) -> BezierPoint {
    BezierPoint {
        anchor: vector(point.anchor),
        handle_in: vector(point.handle_in),
        handle_out: vector(point.handle_out),
    }
}

fn part_and_reference(target: OutlineTarget) -> (PartId, ReferenceId) {
    (PartId(target.part), ReferenceId(target.reference))
}

fn set_placement_plan(
    engine: &EngineSnapshot,
    reference: u64,
    height_metres: f64,
    u: f64,
    v: f64,
    flip: bool,
    gesture: Option<u64>,
) -> PressPlan {
    let Some(found) = engine.project().references().by_id(ReferenceId(reference)) else {
        return PressPlan::default();
    };

    let edited = EditablePlacement { height_metres, u, v, flip, ..EditablePlacement::of_reference(found) };

    PressPlan::of_command(Command::SetPlacement { id: ReferenceId(reference), placement: edited.placement() }, gesture)
}

fn outline_command_plan(command: &ReferenceCommand) -> Option<PressPlan> {
    let applied = match command {
        ReferenceCommand::ClearOutline { target } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_command(Command::SetOutline { part, reference, outline: None }, None)
        }
        ReferenceCommand::StartOutline { target, at, gesture } => {
            let (part, reference) = part_and_reference(*target);
            let outline = Outline { points: vec![BezierPoint::corner(vector(*at))], closed: false };

            PressPlan::of_command(Command::SetOutline { part, reference, outline: Some(outline) }, Some(*gesture))
        }
        ReferenceCommand::InsertPoint { target, index, at, gesture } => {
            let (part, reference) = part_and_reference(*target);
            let point = BezierPoint::corner(vector(*at));

            PressPlan::of_command(Command::InsertPoint { part, reference, index: *index, point }, Some(*gesture))
        }
        ReferenceCommand::SetPoint { target, index, point, gesture } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_command(
                Command::SetPoint { part, reference, index: *index, point: bezier_of(point) },
                Some(*gesture),
            )
        }
        ReferenceCommand::RemovePoint { target, index, gesture } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_command(Command::RemovePoint { part, reference, index: *index }, Some(*gesture))
        }
        ReferenceCommand::CloseOutline { target, gesture } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_command(Command::SetClosed { part, reference, closed: true }, Some(*gesture))
        }
        ReferenceCommand::AutoOutlineBox { target, corner, opposite } => {
            PressPlan::of_action(PipelineAction::AutoOutline {
                part: target.part,
                reference: target.reference,
                within: Some([corner.x, corner.y, opposite.x, opposite.y]),
                lasso: None,
                mode: None,
            })
        }
        ReferenceCommand::EditCutout { target, mode, lasso } => PressPlan::of_action(PipelineAction::AutoOutline {
            part: target.part,
            reference: target.reference,
            within: None,
            lasso: Some(lasso.iter().map(|point| pair(*point)).collect()),
            mode: named_variant(mode.word()),
        }),
        ReferenceCommand::SnapToEdges { target } => PressPlan::of_action(PipelineAction::SnapToEdges {
            part: target.part,
            reference: target.reference,
            radius: None,
        }),
        ReferenceCommand::MagneticSegment { target, from, to } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_action(UiToolsAction::RunMagneticLasso {
                reference: Some(reference),
                part: Some(part),
                seed_px: image_pixel(*from),
                cursor_px: image_pixel(*to),
            })
        }
        ReferenceCommand::InsertSnappedPoint { target, index, at } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_action(UiToolsAction::PlaceEdgeSnappedPoint {
                reference: Some(reference),
                part: Some(part),
                index: *index,
                at_px: [at.x, at.y],
            })
        }
        ReferenceCommand::RefineOutline { target } => {
            let (part, reference) = part_and_reference(*target);

            PressPlan::of_action(UiToolsAction::SnapPenAndRefineSnake {
                reference: Some(reference),
                part: Some(part),
                outline_px: Vec::new(),
                snap_enabled: Some(true),
                iterations: None,
            })
        }
        _ => return None,
    };

    Some(applied)
}

fn other_command_plan(engine: &EngineSnapshot, command: ReferenceCommand) -> PressPlan {
    match command {
        ReferenceCommand::SetBackgroundHidden { reference, hidden } => {
            PressPlan::of_command(Command::SetBackgroundHidden { id: ReferenceId(reference), hidden }, None)
        }
        ReferenceCommand::Align { reference, guides, gesture } => PressPlan::of_action(PipelineAction::Align {
            reference,
            guides: Guides {
                top: guides.top,
                bottom: guides.bottom,
                center: guides.center,
                height: guides.height_metres,
            },
            gesture: Some(gesture),
        }),
        ReferenceCommand::AutoAlign { height_metres } => {
            PressPlan::of_action(PipelineAction::AutoAlign { height: height_metres })
        }
        ReferenceCommand::SetAlignedHeight { height_metres } => {
            PressPlan::of_action(PipelineAction::SetAlignedHeight { height: height_metres })
        }
        ReferenceCommand::SetJointMark { reference, joint, at, gesture } => PressPlan::of_command(
            Command::SetJointMark(SetJointMarkPayload {
                reference: ReferenceId(reference),
                joint,
                at: at.map(pair),
                placed: true,
            }),
            Some(gesture),
        ),
        ReferenceCommand::SetJointWidth { reference, joint, first, second, gesture } => PressPlan::of_command(
            Command::SetJointWidth(SetJointWidthPayload {
                reference: ReferenceId(reference),
                joint,
                edges: Some([pair(first), pair(second)]),
            }),
            Some(gesture),
        ),
        ReferenceCommand::MeasureWidths { reference } => {
            PressPlan::of_action(PipelineAction::MeasureWidths { reference: Some(reference) })
        }
        ReferenceCommand::RemoveSkeleton => PressPlan::of_command(Command::SetSkeleton { skeleton: None }, None),
        ReferenceCommand::WrapBones => PressPlan::of_action(PipelineAction::WrapBones { bones: None }),
        ReferenceCommand::MoveCageHandle { reference, bone, ring, side, at, gesture } => {
            let Some(side) = named_variant(&side) else { return PressPlan::default() };

            PressPlan::of_action(PipelineAction::MoveCageHandle {
                reference,
                bone,
                ring,
                side,
                at: pair(at),
                gesture: Some(gesture),
            })
        }
        ReferenceCommand::AddCageRing { bone, along } => {
            PressPlan::of_action(PipelineAction::AddCageRing { bone, along })
        }
        ReferenceCommand::RemoveCageRing { bone, ring } => {
            PressPlan::of_action(PipelineAction::RemoveCageRing { bone, ring })
        }
        ReferenceCommand::RemoveBoneCage { bone } => {
            PressPlan::of_command(Command::SetBoneCage(SetBoneCagePayload { bone, cage: None }), None)
        }
        ReferenceCommand::SetView { reference, view } => match named_variant(&view) {
            Some(view) => PressPlan::of_command(Command::SetView { id: ReferenceId(reference), view }, None),
            None => PressPlan::default(),
        },
        ReferenceCommand::SetPlacement { reference, height_metres, u, v, flip, gesture } => {
            set_placement_plan(engine, reference, height_metres, u, v, flip, gesture)
        }
        ReferenceCommand::RemoveReference { reference } => {
            PressPlan::of_command(Command::RemoveReference { id: ReferenceId(reference) }, None)
        }
        _ => PressPlan::default(),
    }
}

pub fn reference_command_press(engine: &EngineSnapshot, command: ReferenceCommand) -> ReferencePress {
    if let ReferenceCommand::AutoOutline { target } = command {
        return ReferencePress::AutoOutline(Box::new(
            PipelineAction::AutoOutline {
                part: target.part,
                reference: target.reference,
                within: None,
                lasso: None,
                mode: None,
            }
            .into(),
        ));
    }
    if let Some(plan) = outline_command_plan(&command) {
        return ReferencePress::Plan(plan);
    }

    ReferencePress::Plan(other_command_plan(engine, command))
}

fn image_pixel(point: PixelPoint) -> [u32; 2] {
    [point.x.round().max(0.0) as u32, point.y.round().max(0.0) as u32]
}
