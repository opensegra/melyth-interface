use melyth_action_values::animation_core_values::marker_operations::MarkerOperation;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_action_values::rigging::timeline_marker::TimelineMarker;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::node_operations::NodeOperation;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::melyth_animation_editors_engine::marker_target_of;
use crate::named_panels::named_panel::{NamingPlace, NamingSpace};
use crate::region::live_property_reading::live_property_of;
use crate::region::melyth_region_content::viewport_mode_of;
use crate::region::path_key_quoting::quoted;
use crate::region::property_press::property_action_of;
use crate::region::strip_tab_reading::{ACTIVE_STRIP, active_strip_of};

pub const MARKER_NAME: &str = "TimelineMarker.name";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NamedKind {
    Strip,
    Node,
    NlaStrip,
    Bone,
    Object,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum NameTarget {
    Property { path: String },
    Node { tree: u64, node: i32 },
    NlaStrip,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeldName {
    text: String,
    target: NameTarget,
}

impl NamedKind {
    fn identifier(self) -> &'static str {
        match self {
            Self::Strip => "STRIP",
            Self::Node => "NODE",
            Self::NlaStrip => "NLA_STRIP",
            Self::Bone => "BONE",
            Self::Object => "OBJECT",
        }
    }

    fn name_path(self) -> &'static str {
        match self {
            Self::Strip => "Strip.name",
            Self::Node => "Node.label",
            Self::NlaStrip => "NlaStrip.name",
            Self::Bone => "Bone.name",
            Self::Object => "Object.name",
        }
    }
}

fn node_name(engine: &dyn SnapshotReads, tree: Option<u64>) -> Option<HeldName> {
    let tree = tree?;
    let shown = engine.node_trees().into_iter().find(|found| found.id.0 == tree)?;
    let active = shown.active_node?;
    let node = shown.nodes.iter().find(|node| node.identifier == active)?;

    Some(HeldName { text: node.label.clone(), target: NameTarget::Node { tree, node: active } })
}

fn property_name(engine: &dyn SnapshotReads, path: String) -> Option<HeldName> {
    let ShownValue::Text(text) = live_property_of(engine, &path).value else { return None };

    Some(HeldName { text, target: NameTarget::Property { path } })
}

fn strip_name(engine: &dyn SnapshotReads) -> Option<HeldName> {
    let strip = active_strip_of(engine)?;

    Some(HeldName { text: strip.name.clone(), target: NameTarget::Property { path: format!("{ACTIVE_STRIP}.name") } })
}

fn bone_name(engine: &dyn SnapshotReads) -> Option<HeldName> {
    let armature = engine.object_facts(engine.active_part()?)?.armature?;
    let bone = armature.active_bone?;

    property_name(engine, format!("armatures[\"{}\"].bones[\"{}\"].name", quoted(&armature.name), quoted(&bone.name)))
}

fn object_name(engine: &dyn SnapshotReads) -> Option<HeldName> {
    let facts = engine.object_facts(engine.active_part()?)?;

    property_name(engine, format!("objects[\"{}\"].name", quoted(&facts.name)))
}

fn names_a_bone(engine: &dyn SnapshotReads) -> bool {
    let is_armature = engine
        .active_part()
        .and_then(|part| engine.object_facts(part))
        .is_some_and(|facts| matches!(facts.kind, ObjectKind::Armature { .. }));

    match viewport_mode_of(engine) {
        ViewportMode::Pose => true,
        ViewportMode::Edit => is_armature,
        _ => false,
    }
}

fn active_name(engine: &dyn SnapshotReads, space: NamingSpace) -> (NamedKind, Option<HeldName>) {
    match space {
        NamingSpace::Strips => (NamedKind::Strip, strip_name(engine)),
        NamingSpace::Nodes { tree, .. } => (NamedKind::Node, node_name(engine, tree)),
        NamingSpace::Animation(AnimationEditorKind::NonlinearAnimation) => {
            let held = engine
                .active_nla_strip()
                .map(|(_, strip)| HeldName { text: strip.name.clone(), target: NameTarget::NlaStrip });

            (NamedKind::NlaStrip, held)
        }
        NamingSpace::Animation(_) | NamingSpace::Scene if names_a_bone(engine) => (NamedKind::Bone, bone_name(engine)),
        NamingSpace::Animation(_) | NamingSpace::Scene => (NamedKind::Object, object_name(engine)),
    }
}

pub fn active_name_reads(engine: &dyn SnapshotReads, space: NamingSpace) -> Vec<(String, ShownValue)> {
    let (kind, held) = active_name(engine, space);
    let mut reads = vec![
        ("NamedItem.kind".to_owned(), ShownValue::Choice(kind.identifier().to_owned())),
        ("NamedItem.found".to_owned(), ShownValue::Flag(held.is_some())),
    ];

    reads.extend(held.map(|held| (kind.name_path().to_owned(), ShownValue::Text(held.text))));

    reads
}

pub fn active_name_plan(engine: &dyn SnapshotReads, space: NamingSpace, shown: &ShownValue) -> Option<PressPlan> {
    let ShownValue::Text(name) = shown else { return None };
    let held = active_name(engine, space).1?;

    match held.target {
        NameTarget::Property { path } => property_action_of(engine, &path, shown, None).map(PressPlan::of_action),
        NameTarget::Node { tree, node } => Some(PressPlan::of_action(NodeAction::EditNodes {
            tree,
            operation: NodeOperation::SetLabel { node, label: name.clone() },
            gesture: None,
        })),
        NameTarget::NlaStrip => {
            let (reference, strip) = engine.active_nla_strip()?;
            let mut renamed = strip.clone();

            renamed.name.clone_from(name);

            Some(PressPlan::of_action(AnimationAction::ReplaceStrip { strip: reference, with: Box::new(renamed) }))
        }
    }
}

fn marker_target(engine: &dyn SnapshotReads, place: &NamingPlace) -> MarkerTarget {
    match place.space {
        NamingSpace::Animation(kind) => marker_target_of(engine, kind, &place.area_key),
        _ => MarkerTarget::Scene,
    }
}

fn selected_marker<'snapshot>(
    engine: &'snapshot dyn SnapshotReads,
    place: &NamingPlace,
) -> Option<&'snapshot TimelineMarker> {
    let markers = match marker_target(engine, place) {
        MarkerTarget::Action(action) => &engine.action(ActionId(action))?.markers,
        MarkerTarget::Scene if place.space == NamingSpace::Strips => &engine.sequencer_timing()?.markers,
        MarkerTarget::Scene => &engine.scene_timing()?.markers,
    };

    markers.iter().find(|marker| marker.selected)
}

fn marker_kind(marker: &TimelineMarker, target: MarkerTarget) -> &'static str {
    match (marker.camera, target) {
        (Some(_), _) => "CAMERA",
        (None, MarkerTarget::Action(_)) => "POSE",
        (None, MarkerTarget::Scene) => "SCENE",
    }
}

pub fn marker_name_reads(engine: &dyn SnapshotReads, place: &NamingPlace) -> Vec<(String, ShownValue)> {
    let locked = engine.scene_timing().is_some_and(|timing| timing.markers_locked);
    let marker = selected_marker(engine, place);
    let mut reads = vec![
        ("NamedMarker.locked".to_owned(), ShownValue::Flag(locked)),
        ("NamedMarker.found".to_owned(), ShownValue::Flag(marker.is_some())),
    ];

    if let Some(marker) = marker {
        let kind = marker_kind(marker, marker_target(engine, place));

        reads.push(("NamedMarker.kind".to_owned(), ShownValue::Choice(kind.to_owned())));
        reads.push((MARKER_NAME.to_owned(), ShownValue::Text(marker.name.clone())));
    }

    reads
}

pub fn marker_name_plan(engine: &dyn SnapshotReads, place: &NamingPlace, shown: &ShownValue) -> Option<PressPlan> {
    let ShownValue::Text(name) = shown else { return None };

    selected_marker(engine, place)?;

    Some(PressPlan::of_action(AnimationAction::EditMarkers {
        operation: MarkerOperation::Rename { name: name.clone() },
        pose_markers_of: marker_target(engine, place).pose_markers_of().map(ActionId),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::named_panels::named_panel::NamedPanel;
    use crate::panels::panel_tables::panels_of_tab;
    use crate::panels::panel_tables::tab_of_panel;
    use crate::region::tab_layout::property_paths_of;

    #[test]
    fn a_marker_on_an_action_is_a_pose_marker() {
        let marker = TimelineMarker { name: "Step".to_owned(), frame: 4, selected: true, camera: None };

        assert_eq!(marker_kind(&marker, MarkerTarget::Scene), "SCENE");
        assert_eq!(marker_kind(&marker, MarkerTarget::Action(3)), "POSE");
    }

    #[test]
    fn every_kind_of_name_has_a_recorded_row() {
        let tab = tab_of_panel(NamedPanel::RenameActive.panel_id()).unwrap_or_default();
        let paths = property_paths_of(panels_of_tab(tab));

        for kind in [NamedKind::Strip, NamedKind::Node, NamedKind::NlaStrip, NamedKind::Bone, NamedKind::Object] {
            assert!(paths.iter().any(|path| path == kind.name_path()), "{}", kind.name_path());
        }
    }
}
