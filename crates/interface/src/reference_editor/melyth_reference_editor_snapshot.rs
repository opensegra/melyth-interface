use crate::reference_editor::reference_snapshot::{
    CageHandleShown, CageShown, GridLineShown, GridShown, GuidesShown, JointCheckShown, JointRequestShown, JointShown,
    OutlinePoint, OutlineShown, OutlineStatus, PartShown, PixelPoint, ReferenceEditorSnapshot, ReferenceModeShown,
    ReferenceShown, ViewAlignment,
};
use crate::reference_editor::reference_view_state::ReferenceViewState;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::reference::ReferenceId;
use melyth_action_values::document::reference::ViewKind;
use melyth_action_values::rigging::bone::usd_skeleton::Skeleton;
use melyth_engine_view::engine_view_core::body_width::body_width_at;
use melyth_engine_view::view_core::joint_checklist::joint_checklist;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_io_core::project_values_settings_core_export::editable_placement::EditablePlacement;
use melyth_io_core::project_values_settings_core_export::image_grid::GridLine;
use melyth_io_core::project_values_settings_core_export::image_grid::ImageGrid;
use melyth_operators::select_core::bone_cages::cage_handles;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::select_core::engine::release_wire_edges::ReferenceAlignmentReads;
use melyth_rigging_core::usd_settings::skeleton::SkeletonRules;
use melyth_screen_values::screen_layout::editor_kind::ReferenceMode;
use std::collections::HashSet;

pub fn mode_icon(mode: ReferenceMode) -> &'static str {
    match mode {
        ReferenceMode::Image => "IMAGE_REFERENCE",
        ReferenceMode::CutOut => "MOD_MASK",
        ReferenceMode::Align => "SNAP_GRID",
        ReferenceMode::Rig => "ARMATURE_DATA",
        ReferenceMode::Net => "MOD_LATTICE",
    }
}

pub fn view_word(view: ViewKind) -> String {
    variant_name_or_empty(&view)
}

pub fn joint_title(joint: &str) -> String {
    Skeleton::title_of(joint)
}

pub fn pixel(point: [f32; 2]) -> PixelPoint {
    PixelPoint::new(point[0], point[1])
}

pub fn reference_pictures(engine: &EngineSnapshot) -> Vec<(PictureId, u64)> {
    engine.project().references().iter().map(|reference| (PictureId(reference.id.0), reference.id.0)).collect()
}

pub fn references_shown(engine: &EngineSnapshot) -> Vec<ReferenceShown> {
    let project = engine.project();

    project
        .references()
        .iter()
        .map(|reference| {
            let placement = EditablePlacement::of_reference(reference);

            ReferenceShown {
                id: reference.id.0,
                name: reference.name.clone(),
                view_id: view_word(reference.view),
                view_label: reference.view.label().to_owned(),
                width_pixels: reference.size.width as f32,
                height_pixels: reference.size.height as f32,
                picture: PictureId(reference.id.0),
                background_hidden: project.hidden_backgrounds().contains(&reference.id),
                guides: reference.guides.map(|guides| GuidesShown {
                    top: guides.top,
                    bottom: guides.bottom,
                    center: guides.center,
                    height_metres: guides.height,
                }),
                aligned: reference.is_aligned(),
                top_or_bottom: reference.view.is_top_or_bottom(),
                height_metres: placement.height_metres,
                offset_u: placement.u,
                offset_v: placement.v,
                flip: placement.flip,
            }
        })
        .collect()
}

pub fn outline_of(engine: &EngineSnapshot, part: PartId, reference: ReferenceId) -> Option<OutlineShown> {
    let outline = engine.project().mesh_of(part)?.outlines.get(&reference)?;

    Some(OutlineShown {
        points: outline
            .points
            .iter()
            .map(|point| OutlinePoint {
                anchor: PixelPoint::new(point.anchor.x, point.anchor.y),
                handle_in: PixelPoint::new(point.handle_in.x, point.handle_in.y),
                handle_out: PixelPoint::new(point.handle_out.x, point.handle_out.y),
                mirrored: point.is_mirrored(),
            })
            .collect(),
        closed: outline.closed,
    })
}

pub fn part_shown(engine: &EngineSnapshot) -> Option<PartShown> {
    let project = engine.project();
    let part = project.part(project.selection().active?)?;
    let is_mesh = part.kind.data_title() == Some("Mesh");

    Some(PartShown {
        id: part.id.0,
        name: part.name.clone(),
        is_mesh,
        icon: if is_mesh { "OUTLINER_OB_MESH" } else { "OUTLINER_OB_EMPTY" }.to_owned(),
    })
}

pub fn fill_outlines(engine: &EngineSnapshot, snapshot: &mut ReferenceEditorSnapshot, reference: Option<ReferenceId>) {
    let project = engine.project();
    let active = snapshot.part.as_ref().map(|part| PartId(part.id));

    if let Some(reference) = reference {
        for part in project.parts() {
            let Some(outline) = outline_of(engine, part.id, reference) else { continue };

            if outline.closed && outline.points.len() >= 3 {
                snapshot.cutouts.push(outline.clone());
            }
            if Some(part.id) == active {
                snapshot.outline = Some(outline);
            } else {
                snapshot.other_outlines.push(outline);
            }
        }
    }
    if let Some(active) = active {
        snapshot.outline_statuses = project
            .references()
            .iter()
            .map(|listed| OutlineStatus {
                label: format!("{} ({})", listed.name, listed.view.label()),
                closed: outline_of(engine, active, listed.id).map(|outline| outline.closed),
            })
            .collect();
    }
}

pub fn fill_skeleton(
    engine: &EngineSnapshot,
    snapshot: &mut ReferenceEditorSnapshot,
    state: &ReferenceViewState,
    reference: Option<ReferenceId>,
) {
    let checklist = joint_checklist(engine.project());
    let Some(skeleton) = engine.project().skeleton().clone() else { return };

    let marks = reference.and_then(|id| skeleton.marks.get(&id));
    let widths = reference.and_then(|id| skeleton.widths.get(&id));
    let placed = reference.and_then(|id| skeleton.placed.get(&id));

    snapshot.has_skeleton = true;
    snapshot.joints = skeleton
        .joints
        .iter()
        .map(|joint| JointShown {
            name: joint.name.clone(),
            title: joint_title(&joint.name),
            side: Skeleton::side_of(&joint.name),
            parent: joint.parent.clone(),
            mark: marks.and_then(|marks| marks.get(&joint.name)).copied().map(pixel),
            placed: placed.is_some_and(|names| names.contains(&joint.name)),
            width: widths.and_then(|widths| widths.get(&joint.name)).map(|edges| [pixel(edges[0]), pixel(edges[1])]),
            check: checklist.as_ref().and_then(|list| list.check(&joint.name)).map(|check| JointCheckShown {
                placed_views: check.placed_views,
                seen_views: check.seen_views,
                solved: check.solved,
                height_disagreement_cm: check.height_disagreement_cm,
                view_error_px: check
                    .view_errors_px
                    .iter()
                    .find(|view| reference.is_some_and(|shown| shown.0 == view.reference))
                    .map(|view| view.error_px),
            }),
        })
        .collect();

    let order: Vec<String> = checklist
        .as_ref()
        .map(|list| list.joints.iter().map(|check| check.joint.clone()).collect())
        .unwrap_or_else(|| skeleton.joints.iter().map(|joint| joint.name.clone()).collect());

    snapshot.measure_order =
        order.into_iter().filter(|joint| marks.is_some_and(|marks| marks.contains_key(joint))).collect();
    if let Some(list) = &checklist {
        snapshot.has_checklist = true;
        snapshot.placed_joints = list.placed;
        snapshot.required_joints = list.required;
        snapshot.next_joint = list.next.as_ref().map(|next| JointRequestShown {
            joint: next.joint.clone(),
            reference: next.reference,
            prompt: next.prompt.clone(),
        });
    }

    snapshot.cages = skeleton
        .joints
        .iter()
        .filter_map(|joint| {
            let cage = skeleton.cages.get(&joint.name)?;
            let section_title = joint_title(&joint.name);
            let title = match &joint.parent {
                Some(parent) => format!("{} → {}", joint_title(parent), section_title.to_lowercase()),
                None => section_title.clone(),
            };

            Some(CageShown {
                bone: joint.name.clone(),
                title,
                section_title,
                rings_along: cage.rings.iter().map(|ring| ring.along).collect(),
            })
        })
        .collect();

    if let (true, Some(joint), Some(reference)) = (state.measuring_widths, &state.active_joint, reference) {
        snapshot.suggested_edges =
            body_width_at(engine.project(), reference, joint).map(|edges| [pixel(edges[0]), pixel(edges[1])]);
    }
}

pub fn fill_cage_handles(engine: &EngineSnapshot, snapshot: &mut ReferenceEditorSnapshot, reference: ReferenceId) {
    snapshot.cage_handles = cage_handles(engine.project(), reference)
        .into_iter()
        .map(|handle| CageHandleShown {
            side: variant_name_or_empty(&handle.side),
            bone: handle.bone,
            ring: handle.ring,
            at: pixel(handle.at),
            centre: pixel(handle.centre),
        })
        .collect();
}

pub fn grid_shown(engine: &EngineSnapshot, reference: ReferenceId, rows: i64) -> Option<GridShown> {
    let reference = engine.project().references().by_id(reference)?;
    let grid = ImageGrid::of_reference(reference, rows);
    let lines = |listed: Vec<GridLine>| {
        listed
            .into_iter()
            .map(|line| GridLineShown { position_pixels: line.position_pixels as f32, index: line.index })
            .collect()
    };

    Some(GridShown {
        spacing_pixels: grid.spacing_pixels as f32,
        origin: PixelPoint::new(grid.origin_x as f32, grid.origin_y as f32),
        rows: lines(grid.rows()),
        columns: lines(grid.columns()),
        width_pixels: grid.width_pixels as f32,
        height_pixels: grid.height_pixels as f32,
    })
}

pub fn reference_editor_snapshot(engine: &EngineSnapshot, state: &ReferenceViewState) -> ReferenceEditorSnapshot {
    let references = references_shown(engine);
    let shown_ids: HashSet<_> = references.iter().map(|reference| reference.id).collect();
    let active = state
        .active_reference
        .filter(|id| shown_ids.contains(id))
        .or_else(|| references.first().map(|reference| reference.id))
        .map(ReferenceId);
    let mut snapshot = ReferenceEditorSnapshot {
        modes: ReferenceMode::ALL_CASES
            .into_iter()
            .map(|mode| ReferenceModeShown {
                id: mode.id().to_owned(),
                title: mode.title().to_owned(),
                icon: mode_icon(mode).to_owned(),
            })
            .collect(),
        view_choices: ViewKind::ALL
            .into_iter()
            .map(|view| ChoiceOption {
                identifier: view_word(view),
                label: view.label().to_owned(),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect(),
        alignments: engine
            .project()
            .references()
            .iter()
            .map(|reference| ViewAlignment {
                label: format!("{} ({})", reference.name, reference.view.label()),
                top_or_bottom: reference.view.is_top_or_bottom(),
                aligned: reference.is_aligned(),
            })
            .collect(),
        references: references.into(),
        part: part_shown(engine),
        aligned_height_metres: engine.aligned_height(),
        ..ReferenceEditorSnapshot::default()
    };

    fill_outlines(engine, &mut snapshot, active);
    fill_skeleton(engine, &mut snapshot, state, active);
    if let Some(reference) = active {
        fill_cage_handles(engine, &mut snapshot, reference);
        if state.shows_grid {
            snapshot.grid = grid_shown(engine, reference, state.grid_rows);
        }
    }

    snapshot
}
