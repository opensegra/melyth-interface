use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::node_editor::node_reads::node_pieces_reached;
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::region::annotation_rows::is_annotation_row_path;
use melyth_interface::region::custom_property_reading::CustomPropertyPath;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::part_regions::node_editor_part::AnimatedNodeEditor;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::ffi_editor_snapshots::melyth_node_editor_commands::{
    apply_node_editor_operation, apply_node_editor_operator, apply_node_editor_property,
};
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, PropertySet, RefreshEnd, applied_property,
};
use melyth_engine_session::picture_source::PictureSource;
use melyth_interface::node_editor::melyth_node_editor_outcome::NodeEditorAreaRequest;
use melyth_interface::node_editor::melyth_node_editor_outcome::NodeEditorOutcome;
use melyth_interface::node_editor::melyth_node_editor_snapshot::{
    NodePictureSource, followed_node_tree, node_editor_pictures, node_editor_snapshot, node_editor_snapshot_patch,
};
use melyth_interface::screen::screen_command_outcome::CommandOutcome;
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};
use melyth_interface::view_state::screen_entry::ScreenEntry;

pub struct NodeEditorPartHost;

impl PartHost for NodeEditorPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let Some(animated) = area.typed_region_mut::<AnimatedNodeEditor>() else { return RefreshEnd::ReadRevision };

        let region = &mut animated.region;
        let place = refresh.hosts.node_place(refresh.key, animated.kind);
        let before = place.clone();
        let published = refresh.melyth.engine.published_snapshot();

        place.options = *region.options();
        place.pixels_per_point = region.pixels_per_point();
        place.backdrop_points_per_pixel = region.backdrop_points_per_pixel();
        if !place.pinned
            && let Some(tree) = followed_node_tree(&*published, place)
            && place.path.first() != Some(&tree)
        {
            place.path = vec![tree];
        }

        let place_moved = *place != before;

        if refresh.stale || place_moved {
            let shown_place = place.clone();
            let revision = refresh.revision;
            let pieces = (!place_moved && !refresh.first_read)
                .then(|| {
                    region
                        .values_read_through()
                        .and_then(|through| refresh.melyth.shown_changes.keys_since(through))
                        .as_deref()
                        .and_then(node_pieces_reached)
                })
                .flatten();

            area.read_snapshot_on_part(SnapshotRead::new("node_editor", published, move |engine, region| {
                let Some(animated) = typed_part_mut::<AnimatedNodeEditor>(region) else { return };

                let patched = pieces.and_then(|pieces| {
                    node_editor_snapshot_patch(engine, &shown_place, animated.region.snapshot(), pieces)
                });

                animated.region.adopt(patched.unwrap_or_else(|| node_editor_snapshot(engine, &shown_place)));
                animated.region.note_values_read_through(revision);
            }));
        }

        RefreshEnd::ReadRevision
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        if is_annotation_row_path(property.path) || CustomPropertyPath::parse(property.path).is_some() {
            return applied_property(run, property);
        }

        let area_id = area.id;
        let Some(animated) = area.typed_region_mut::<AnimatedNodeEditor>() else { return Vec::new() };

        let place = run.hosts.node_place(run.key, animated.kind).clone();
        let node_outcome =
            apply_node_editor_property(run.melyth, &place, property.path, property.value, property.gesture);
        let target = NodeOutcomeTarget { hosts: &mut *run.hosts, key: run.key, area_id, outcome: &mut *run.outcome };

        adopt_node_outcome(node_outcome, None, &mut animated.region, target)
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let Some(animated) = area.typed_region_mut::<AnimatedNodeEditor>() else { return Vec::new() };

        let kind = animated.kind;
        let place = run.hosts.node_place(run.key, kind).clone();

        if kind == NodeEditorKind::Compositor && matches!(press.operation, PressedOperation::AssetShelf(_)) {
            return Vec::new();
        }

        let node_outcome = match press.operation {
            PressedOperation::NodeEditor(operator) => apply_node_editor_operator(run.melyth, &place, operator.clone()),
            operation => apply_node_editor_operation(run.melyth, &place, operation),
        };
        let target = NodeOutcomeTarget {
            hosts: &mut *run.hosts,
            key: run.key,
            area_id: press.area_id,
            outcome: &mut *run.outcome,
        };

        adopt_node_outcome(node_outcome, Some(press.operation), &mut animated.region, target)
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(animated) = area.typed_region::<AnimatedNodeEditor>() else { return };
        let Some(place) = pictures.hosts.node_places.get(pictures.key) else { return };

        pictures.wanted.extend(
            node_editor_pictures(&*pictures.melyth.engine.published_snapshot(), place, animated.region.snapshot())
                .into_iter()
                .map(|source| {
                    let picture = source.picture_id();

                    match source {
                        NodePictureSource::NodePreview { subject, .. } => {
                            (picture, PictureSource::DataPreview(subject))
                        }
                        NodePictureSource::ViewerImage { image, channels, .. } => {
                            (picture, PictureSource::Image(ImageId(image), channels))
                        }
                    }
                }),
        );
    }
}

struct NodeOutcomeTarget<'run> {
    hosts: &'run mut ScreenHosts,
    key: &'run AreaKey,
    area_id: i64,
    outcome: &'run mut CommandOutcome,
}

fn adopt_node_outcome(
    node_outcome: NodeEditorOutcome,
    left_over: Option<&PressedOperation>,
    region: &mut NodeEditorRegion,
    target: NodeOutcomeTarget<'_>,
) -> Vec<AreaCommand> {
    let NodeOutcomeTarget { hosts, key, area_id, outcome } = target;
    let request = match node_outcome {
        NodeEditorOutcome::Applied(changed) => {
            match left_over {
                Some(operation) => outcome.adopt_applied(changed, operation, area_id),
                None => outcome.engine_changed |= changed,
            }

            return Vec::new();
        }
        NodeEditorOutcome::Area(request) => request,
    };
    let Some(place) = hosts.node_places.get_mut(key) else { return Vec::new() };

    match request {
        NodeEditorAreaRequest::ShowTree(tree) => place.path = tree.into_iter().collect(),
        NodeEditorAreaRequest::EnterGroup { group, .. } => place.path.push(group),
        NodeEditorAreaRequest::ExitGroup => {
            let base = usize::from(place.kind != NodeEditorKind::TextureNodes);

            if place.path.len() > base {
                place.path.pop();
            }
        }
        NodeEditorAreaRequest::TogglePin => place.pinned = !place.pinned,
        NodeEditorAreaRequest::OpenMenu(menu) => outcome.operator = Some((PressedOperation::Menu { menu }, area_id)),
        NodeEditorAreaRequest::RunAppOperator(operator) => outcome.operator = Some((operator, area_id)),
        NodeEditorAreaRequest::SetShaderKind(shader_kind) => place.shader_kind = shader_kind,
        NodeEditorAreaRequest::SetTextureKind(texture_kind) => place.texture_kind = texture_kind,
        NodeEditorAreaRequest::SetGeometryContext(context) => place.geometry_context = context,
        NodeEditorAreaRequest::MoveBackdrop { zoom, offset } => region.move_backdrop(zoom, offset),
        NodeEditorAreaRequest::ShowReadout(readout) => region.set_backdrop_readout(Some(readout)),
        NodeEditorAreaRequest::AnimateInsertOffset(offsets) => region.animate_insert_offset(offsets),
    }

    outcome.engine_changed = true;

    Vec::new()
}

pub fn drop_on_node_area(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    point: RegionPoint,
    operator_at: impl FnOnce([f32; 2]) -> Option<NodeEditorOperator>,
) -> bool {
    let ScreenEntry { screen, hosts, .. } = entry;
    let Some(workspace) = screen.shown_workspace().map(str::to_owned) else { return false };
    let Some(area_id) = screen.shown_screen().and_then(|state| state.area_at(point)).map(|area| area.id) else {
        return false;
    };
    let Some(area) = screen.area_mut(area_id) else { return false };

    let local = area.local_point(point);
    let Some(animated) = area.typed_region_mut::<AnimatedNodeEditor>() else { return false };

    let place = hosts.node_place(&(workspace, area_id), animated.kind).clone();
    let Some(operator) = operator_at(animated.region.node_view().tree_point(local)) else { return false };

    let added = matches!(apply_node_editor_operator(melyth, &place, operator), NodeEditorOutcome::Applied(true));

    if added {
        area.read_revision = None;
    }

    added
}
