use crate::hosted_engine::engine_of;
use melyth_action_values::animation_core_values::animation_channels::{AnimationEditorMode, ChannelFilter};
use melyth_action_values::animation_core_values::key_operations::{KeyOperation, KeySelection};
use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::actions_animation::animation_actions::AnimationAction;
use melyth_actions::grease_pencil_data_action::GreasePencilDataAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_snapshot::{ChannelLine, ChannelLineKind};
use melyth_interface::animation_editors::melyth_animation_editors_snapshot::channel_lines_of;
use melyth_operators::action_context::ActionContext;

fn layer_filter() -> ChannelFilter {
    ChannelFilter { mode: AnimationEditorMode::GreasePencil, ..ChannelFilter::default() }
}

fn apply(melyth: &mut MelythEngine, action: Action) {
    let context = ActionContext { window: None, source: Source::User };

    apply_action(engine_of(melyth), context, action).unwrap_or_else(|error| panic!("{error}"));
}

fn edit_keys(melyth: &mut MelythEngine, operation: KeyOperation) {
    apply(melyth, Action::Animation(AnimationAction::EditKeys { filter: layer_filter(), operation, cursor: None }));
}

fn hosted_strokes() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let added = GreasePencilDataAction::GreasePencilAdd {
        kind: Some(GreasePencilTemplateKind::Stroke),
        radius_metres: None,
        location_metres: None,
        reference_euler_radians: None,
        stroke_depth_order: None,
        use_lights: None,
        use_in_front: None,
        stroke_depth_offset: None,
    };

    apply(&mut melyth, Action::GreasePencilData(added));

    melyth
}

fn listed_lines(melyth: &mut MelythEngine) -> Vec<ChannelLine> {
    let snapshot = melyth.engine.published_snapshot();
    let rows = snapshot.channel_rows(&layer_filter());
    let shown: Vec<usize> = (0..rows.len()).collect();

    channel_lines_of(&*snapshot, &rows, &shown, AnimationEditorKind::DopeSheet)
}

#[test]
fn the_grease_pencil_mode_lists_the_data_and_its_layers() {
    let lines = listed_lines(&mut hosted_strokes());
    let kinds: Vec<ChannelLineKind> = lines.iter().map(|line| line.kind).collect();

    assert_eq!(kinds[..2], [ChannelLineKind::Summary, ChannelLineKind::StrokeData]);
    assert!(kinds[2..].iter().all(|kind| *kind == ChannelLineKind::Layer));
    assert!(kinds.len() > 2, "the stroke object has a layer with a keyframe");
}

#[test]
fn a_layer_keyframe_is_held_until_the_next_one() {
    let mut melyth = hosted_strokes();
    let selection = KeySelection::All { action: SelectAllAction::Select };

    apply(&mut melyth, Action::Animation(AnimationAction::SelectKeys { filter: layer_filter(), selection }));
    edit_keys(&mut melyth, KeyOperation::Duplicate);
    edit_keys(&mut melyth, KeyOperation::Move { frames: 6.0, values: 0.0, merge: true, snap: false });

    let lines = listed_lines(&mut melyth);
    let layer =
        lines.iter().find(|line| line.kind == ChannelLineKind::Layer).unwrap_or_else(|| panic!("a layer is listed"));

    assert_eq!(layer.keys.len(), 2);
    assert!(layer.keys[0].holds_to_next);
    assert!(!layer.keys[0].selected);
    assert!(layer.keys[1].selected);
}
