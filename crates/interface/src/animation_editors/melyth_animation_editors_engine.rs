use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_action_values::rigging::anim_data::AnimData;
use melyth_action_values::rigging::anim_data::NlaStrip;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::property_catalogue::property_definition;
use melyth_action_values::animation_core_values::nla_operations::StripRef;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_operators::animate_animation_core::animation_channels::{channel_rows, listed_curve};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_interface_core::interface_engine_requests::{
    InterfaceEngineReply, InterfaceEngineRequest, answer_interface_engine_request,
};
use melyth_action_values::animation_core_values::animation_channels::{AnimationChannelKind, ChannelFilter, ChannelRow, CurveRef};
use melyth_action_values::rigging::animation_area::animation_editor::AnimationEditor;
use melyth_action_values::rigging::animation_area::animation_view_toggles::AnimationViewToggle;
use melyth_action_values::rigging::animation_area::marker_target::{ActivePartAnimation, MarkerTarget};
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

pub const RENAMED_CHOICES: [(&str, &str); 1] = [("CONT_ACCEL", "continuous_acceleration")];

pub fn animation_editor_of(kind: AnimationEditorKind) -> AnimationEditor {
    match kind {
        AnimationEditorKind::DopeSheet => AnimationEditor::DopeSheet,
        AnimationEditorKind::Graph => AnimationEditor::Graph,
        AnimationEditorKind::Drivers => AnimationEditor::Drivers,
        AnimationEditorKind::NonlinearAnimation => AnimationEditor::NonlinearAnimation,
    }
}

pub fn other_editor_of(kind: AnimationEditorKind) -> OtherEditor {
    match kind {
        AnimationEditorKind::DopeSheet => OtherEditor::DopeSheet,
        AnimationEditorKind::Graph => OtherEditor::Graph,
        AnimationEditorKind::Drivers => OtherEditor::Drivers,
        AnimationEditorKind::NonlinearAnimation => OtherEditor::NonlinearAnimation,
    }
}

pub fn animation_editor_kind_of(editor: OtherEditor) -> Option<AnimationEditorKind> {
    match editor {
        OtherEditor::DopeSheet => Some(AnimationEditorKind::DopeSheet),
        OtherEditor::Graph => Some(AnimationEditorKind::Graph),
        OtherEditor::Drivers => Some(AnimationEditorKind::Drivers),
        OtherEditor::NonlinearAnimation => Some(AnimationEditorKind::NonlinearAnimation),
        _ => None,
    }
}

pub fn channel_key_at(row_index: usize) -> String {
    row_index.to_string()
}

pub fn channel_index_of(rows: &[ChannelRow], key: &str) -> Option<usize> {
    key.parse::<usize>().ok().filter(|row_index| *row_index < rows.len())
}

pub fn channel_kind_of_key(engine: &EngineSnapshot, filter: &ChannelFilter, key: &str) -> Option<AnimationChannelKind> {
    let rows = channel_rows(engine, filter);

    channel_index_of(&rows, key).map(|row_index| rows[row_index].kind.clone())
}

pub fn serde_name_of<Named: serde::Serialize>(named: &Named) -> String {
    variant_name_or_empty(named)
}

pub fn named_of<Named: serde::de::DeserializeOwned>(name: &str) -> Option<Named> {
    named_variant(name)
}

pub fn rgba_of(colour: [f32; 3]) -> Rgba {
    Rgba::new(colour[0], colour[1], colour[2], 1.0)
}

pub fn curves_of_row(rows: &[ChannelRow], index: usize) -> Vec<CurveRef> {
    let Some(row) = rows.get(index) else { return Vec::new() };
    if let AnimationChannelKind::Curve { curve } = &row.kind {
        return vec![curve.clone()];
    }

    let summary = matches!(row.kind, AnimationChannelKind::Summary);

    rows[index + 1..]
        .iter()
        .take_while(|following| summary || following.depth > row.depth)
        .filter_map(|following| following.kind.curve().cloned())
        .collect()
}

pub fn choices_of(owner: &str, identifier: &str) -> Vec<ChoiceOption> {
    property_definition(owner, identifier)
        .map(|definition| {
            definition
                .choices
                .iter()
                .map(|choice| ChoiceOption {
                    identifier: RENAMED_CHOICES
                        .iter()
                        .find(|(stored, _)| *stored == choice.identifier)
                        .map_or_else(|| choice.identifier.to_lowercase(), |(_, renamed)| (*renamed).to_owned()),
                    label: choice.name.to_owned(),
                    icon: None,
                    tooltip: None,
                    arrives: None,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn active_owner_animation(engine: &EngineSnapshot) -> Option<(AnimatedOwner, Option<AnimData>)> {
    match answer_interface_engine_request(engine, InterfaceEngineRequest::EngineActiveOwnerAnimation).ok()? {
        InterfaceEngineReply::EngineActiveOwnerAnimation(found) => found,
        InterfaceEngineReply::EngineActiveStrip(_) => None,
    }
}

pub fn active_strip(engine: &EngineSnapshot) -> Option<(StripRef, NlaStrip)> {
    match answer_interface_engine_request(engine, InterfaceEngineRequest::EngineActiveStrip).ok()? {
        InterfaceEngineReply::EngineActiveStrip(found) => found,
        InterfaceEngineReply::EngineActiveOwnerAnimation(_) => None,
    }
}

pub fn active_curve_reference(engine: &EngineSnapshot, rows: &[ChannelRow]) -> Option<CurveRef> {
    let curves: Vec<&CurveRef> = rows.iter().filter_map(|row| row.kind.curve()).collect();
    let active =
        curves.iter().find(|reference| listed_curve(engine.project(), reference).is_some_and(|found| found.active));
    let selected =
        || rows.iter().find(|row| row.selected && row.kind.curve().is_some()).and_then(|row| row.kind.curve());

    active.copied().or_else(selected).cloned()
}

pub fn flag_of(shown: &ShownValue) -> Option<bool> {
    match shown {
        ShownValue::Flag(flag) => Some(*flag),
        _ => None,
    }
}

pub fn number_of(shown: &ShownValue) -> Option<f32> {
    match shown {
        ShownValue::Real(real) => Some(*real as f32),
        ShownValue::Whole(whole) => Some(*whole as f32),
        _ => None,
    }
}

pub fn text_of(shown: &ShownValue) -> Option<&str> {
    match shown {
        ShownValue::Choice(text) | ShownValue::Text(text) => Some(text),
        _ => None,
    }
}

pub fn active_part_animation(engine: &EngineSnapshot) -> Option<ActivePartAnimation> {
    let project = engine.project();
    let part = project.active_part()?;
    let found = project.part(part)?;
    let action_of = |owner| project.anim_data_of(owner).and_then(|animation| animation.action).map(|action| action.0);
    let shape_keys_mesh =
        found.mesh.filter(|mesh| project.mesh(*mesh).is_some_and(|shown_mesh| shown_mesh.shape_keys.is_some()));

    Some(ActivePartAnimation {
        part: part.0,
        action: action_of(AnimatedOwner::Object(part)),
        shape_keys_mesh: shape_keys_mesh.map(|mesh| mesh.0),
        shape_keys_action: shape_keys_mesh.and_then(|mesh| action_of(AnimatedOwner::ShapeKeys(mesh))),
    })
}

pub fn marker_target_of(engine: &EngineSnapshot, kind: AnimationEditorKind, area: &str) -> MarkerTarget {
    let mode = engine.view().animation_area.filter(animation_editor_of(kind), area).mode;
    let shows_pose_markers = engine.view().animation_area.is_on(AnimationViewToggle::ShowPoseMarkers, area);
    let active = active_part_animation(engine);

    MarkerTarget::under_pointer(Some(mode), kind == AnimationEditorKind::DopeSheet, shows_pose_markers, active.as_ref())
}

pub fn action_identifier(action: ActionId) -> String {
    action.0.to_string()
}

pub fn action_of_identifier(identifier: &str) -> Option<ActionId> {
    identifier.parse().ok().map(ActionId)
}

pub fn action_options(engine: &EngineSnapshot) -> Vec<ChoiceOption> {
    engine
        .project()
        .actions()
        .iter()
        .map(|action| ChoiceOption {
            identifier: action_identifier(action.id),
            label: action.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}
