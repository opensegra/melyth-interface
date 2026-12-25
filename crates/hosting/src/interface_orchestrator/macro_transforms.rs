use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_engine_session::transform_kind::ExtrudeMove;
use melyth_interface_orchestrator::ffi_view::view_macro_transforms::MacroFirstStep;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::modal_transform::next_gesture;
use crate::interface_orchestrator::view_operators::{ViewOperator, ViewOperatorPlace};

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::OBJECT_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::OBJECT_DUPLICATE_MOVE_LINKED, choice: "", run: began_linked_duplicate },
    ViewOperator { id: OperatorId::MESH_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::CURVE_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::CURVES_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::ARMATURE_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::MBALL_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::POINTCLOUD_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::GREASE_PENCIL_DUPLICATE_MOVE, choice: "", run: began_duplicate },
    ViewOperator { id: OperatorId::GREASE_PENCIL_EXTRUDE_MOVE, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::ARMATURE_EXTRUDE_MOVE, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::ARMATURE_EXTRUDE_FORKED, choice: "", run: began_extrude_forked },
    ViewOperator { id: OperatorId::CURVE_EXTRUDE_MOVE, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::CURVES_EXTRUDE_MOVE, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::VIEW3D_EDIT_MESH_EXTRUDE_MOVE_NORMAL, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_REGION_MOVE, choice: "", run: began_extrude_region },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_CONTEXT_MOVE, choice: "", run: began_extrude_context },
    ViewOperator {
        id: OperatorId::VIEW3D_EDIT_MESH_EXTRUDE_MOVE_SHRINK_FATTEN,
        choice: "",
        run: began_extrude_along_normals,
    },
    ViewOperator {
        id: OperatorId::VIEW3D_EDIT_MESH_EXTRUDE_INDIVIDUAL_MOVE,
        choice: "",
        run: began_extrude_individual,
    },
    ViewOperator {
        id: OperatorId::MESH_EXTRUDE_REGION_SHRINK_FATTEN,
        choice: "",
        run: began_extrude_region_shrink_fatten,
    },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_FACES_MOVE, choice: "", run: began_extrude_faces_shrink_fatten },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_EDGES_MOVE, choice: "", run: began_extrude_edges },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_VERTICES_MOVE, choice: "", run: began_extrude_vertices },
    ViewOperator { id: OperatorId::VIEW3D_EDIT_MESH_EXTRUDE_MANIFOLD_NORMAL, choice: "", run: began_extrude_manifold },
    ViewOperator { id: OperatorId::MESH_EXTRUDE_MANIFOLD, choice: "", run: began_extrude_manifold },
    ViewOperator { id: OperatorId::MESH_OFFSET_EDGE_LOOPS_SLIDE, choice: "", run: began_offset_edge_slide },
];

fn began_macro(melyth: &mut MelythEngine, place: ViewOperatorPlace, first_step: MacroFirstStep) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = next_gesture();
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_macro_transform(session, first_step, pixel, gesture);
    });

    began
}

fn began_duplicate(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Duplicate { linked: false })
}

fn began_linked_duplicate(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Duplicate { linked: true })
}

fn began_extrude_region(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Region))
}

fn began_extrude_forked(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Forked))
}

fn began_extrude_context(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Context))
}

fn began_extrude_along_normals(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::AlongNormals))
}

fn began_extrude_individual(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Individual))
}

fn began_extrude_region_shrink_fatten(
    melyth: &mut MelythEngine,
    place: ViewOperatorPlace,
    _variant: &OperatorChoice,
) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::RegionShrinkFatten))
}

fn began_extrude_faces_shrink_fatten(
    melyth: &mut MelythEngine,
    place: ViewOperatorPlace,
    _variant: &OperatorChoice,
) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::FacesShrinkFatten))
}

fn began_extrude_edges(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Edges))
}

fn began_extrude_vertices(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Vertices))
}

fn began_extrude_manifold(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::Extrude(ExtrudeMove::Manifold))
}

fn began_offset_edge_slide(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_macro(melyth, place, MacroFirstStep::OffsetEdgeLoops { caps_endpoint: false })
}

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn every_macro_with_a_modal_translate_is_a_view_operator() {
        for id in [
            OperatorId::OBJECT_DUPLICATE_MOVE,
            OperatorId::OBJECT_DUPLICATE_MOVE_LINKED,
            OperatorId::MESH_DUPLICATE_MOVE,
            OperatorId::POINTCLOUD_DUPLICATE_MOVE,
            OperatorId::ARMATURE_EXTRUDE_MOVE,
            OperatorId::ARMATURE_EXTRUDE_FORKED,
            OperatorId::VIEW3D_EDIT_MESH_EXTRUDE_MOVE_NORMAL,
            OperatorId::MESH_OFFSET_EDGE_LOOPS_SLIDE,
            OperatorId::GREASE_PENCIL_DUPLICATE_MOVE,
            OperatorId::GREASE_PENCIL_EXTRUDE_MOVE,
        ] {
            let found = find_view_operator(id.idname());

            assert_eq!(found.map(|(row, variant)| (row.id, variant.text())), Some((id, String::new())), "{id}");
        }
    }
}
