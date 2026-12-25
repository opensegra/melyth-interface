use crate::ffi_host::melyth_engine::{HostedEngine, MelythEngine};
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::node_editor::melyth_node_editor_commands::{area, readout_of};
use melyth_interface::node_editor::melyth_node_editor_outcome::{
    NodeEditorAreaRequest, NodeEditorOutcome, applied_outcome,
};
use melyth_interface::node_editor::node_editor_press::{
    InsertedOnLink, NodeEditorPress, NodeTranslation, created_tree_outcome, insert_offset_plan, insert_on_link_plan,
    moved_offsets, node_editor_operator_press, node_editor_property_press, node_locations_x,
    resolve_node_editor_operation, tool_tree_settings_plan,
};
use melyth_interface::operations::node_editor_operator::{InsertRequest, NodeEditorOperator};
use melyth_interface::view_state::node_editor_place::NodeEditorPlace;

fn perform_node_plan(melyth: &mut MelythEngine, plan: PressPlan) -> bool {
    let performed = melyth.engine.perform_press_plan(plan);

    melyth.note_unpublished_change();

    performed
}

fn create_tree(melyth: &mut MelythEngine, action: Action, tool: bool) -> NodeEditorOutcome {
    let performed = melyth.engine.start_or_apply_action(action).ok().flatten();

    melyth.note_unpublished_change();

    let created = performed.as_ref().map(|done| done.created().to_vec()).unwrap_or_default();
    let outcome = created_tree_outcome(&*melyth.engine.published_snapshot(), &created);

    if tool && let NodeEditorOutcome::Area(NodeEditorAreaRequest::ShowTree(Some(tree))) = outcome {
        perform_node_plan(melyth, tool_tree_settings_plan(tree));
    }

    outcome
}

fn moved_and_inserted(
    engine: &mut HostedEngine,
    tree: u64,
    (detach, translate): (Option<PressPlan>, Option<PressPlan>),
    insert: Option<InsertRequest>,
) -> Option<(InsertedOnLink, bool)> {
    if let Some(detach) = detach
        && !engine.perform_press_plan(detach)
    {
        return None;
    }
    if let Some(translate) = translate {
        engine.perform_press_plan(translate);
    }

    let request = insert?;
    let (plan, inserted) = insert_on_link_plan(&*engine.published_snapshot(), tree, &request);

    if !engine.perform_press_plan(plan) {
        return None;
    }

    inserted.map(|inserted| (inserted, request.rightwards))
}

fn translate(melyth: &mut MelythEngine, translation: NodeTranslation) -> NodeEditorOutcome {
    let NodeTranslation { tree, detach, translate, insert, uses_insert_offset } = translation;

    melyth.engine.begin_one_undo_step();

    let inserted = moved_and_inserted(&mut melyth.engine, tree, (detach, translate), insert);

    melyth.engine.end_one_undo_step();

    melyth.note_unpublished_change();

    let Some((inserted, rightwards)) = inserted.filter(|_| uses_insert_offset) else {
        return applied_outcome(true);
    };

    let before = node_locations_x(&*melyth.engine.published_snapshot(), tree);

    perform_node_plan(melyth, insert_offset_plan(tree, &inserted, rightwards));

    let after = node_locations_x(&*melyth.engine.published_snapshot(), tree);

    area(NodeEditorAreaRequest::AnimateInsertOffset(moved_offsets(&before, &after)))
}

fn perform_node_press(melyth: &mut MelythEngine, press: NodeEditorPress) -> NodeEditorOutcome {
    match press {
        NodeEditorPress::Outcome(outcome) => outcome,
        NodeEditorPress::Plan(plan) => applied_outcome(perform_node_plan(melyth, plan)),
        NodeEditorPress::PlanThenArea(plan, request) => match perform_node_plan(melyth, plan) {
            true => area(request),
            false => applied_outcome(false),
        },
        NodeEditorPress::CreateTree { action, tool } => create_tree(melyth, *action, tool),
        NodeEditorPress::Translate(translation) => translate(melyth, translation),
        NodeEditorPress::DragGizmo(read) => {
            let answer = melyth.engine.drag_node_gizmo(read);

            melyth.note_unpublished_change();

            match answer {
                Ok(Some(backdrop)) => {
                    area(NodeEditorAreaRequest::MoveBackdrop { zoom: backdrop.zoom, offset: backdrop.offset })
                }
                Ok(None) => applied_outcome(true),
                Err(_) => applied_outcome(false),
            }
        }
        NodeEditorPress::SampleBackdrop(read) => match melyth.engine.sample_image(read) {
            Some(sample) => area(NodeEditorAreaRequest::ShowReadout(readout_of(&sample))),
            None => applied_outcome(false),
        },
    }
}

pub fn apply_node_editor_operation(
    melyth: &mut MelythEngine,
    place: &NodeEditorPlace,
    operation: &PressedOperation,
) -> NodeEditorOutcome {
    let PressedOperation::Operator { operator, choice } = operation else { return applied_outcome(false) };

    let resolved = resolve_node_editor_operation(&*melyth.engine.published_snapshot(), place, *operator, choice);
    let Some(operator) = resolved else { return applied_outcome(false) };

    apply_node_editor_operator(melyth, place, operator)
}

pub fn apply_node_editor_operator(
    melyth: &mut MelythEngine,
    place: &NodeEditorPlace,
    operator: NodeEditorOperator,
) -> NodeEditorOutcome {
    let press = node_editor_operator_press(&*melyth.engine.published_snapshot(), place, &operator);

    perform_node_press(melyth, press)
}

pub fn apply_node_editor_property(
    melyth: &mut MelythEngine,
    place: &NodeEditorPlace,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> NodeEditorOutcome {
    let press = node_editor_property_press(&*melyth.engine.published_snapshot(), place, path, shown, gesture);

    perform_node_press(melyth, press)
}
