mod bevel;
mod curve_pen;
mod inset;
mod knife;
mod loop_cut;
mod point_normals;

use crate::interface_orchestrator::view_operators::ViewOperator;
use melyth_action_values::operator_connection::OperatorId;

pub const POLY_BUILD_TOOL: &str = "mesh.poly_build";

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::MESH_BEVEL, choice: "", run: bevel::began_bevel },
    ViewOperator { id: OperatorId::MESH_INSET, choice: "", run: inset::began_inset },
    ViewOperator { id: OperatorId::MESH_KNIFE_TOOL, choice: "", run: knife::began_knife },
    ViewOperator { id: OperatorId::MESH_LOOPCUT_SLIDE, choice: "", run: loop_cut::began_loop_cut },
    ViewOperator { id: OperatorId::MESH_LOOPCUT, choice: "", run: loop_cut::began_loop_cut },
    ViewOperator { id: OperatorId::MESH_POINT_NORMALS, choice: "", run: point_normals::began_point_normals },
    ViewOperator { id: OperatorId::CURVE_DRAW, choice: "", run: curve_pen::began_curve_draw },
    ViewOperator { id: OperatorId::CURVES_DRAW, choice: "", run: curve_pen::began_curves_draw },
    ViewOperator { id: OperatorId::CURVE_PEN, choice: "", run: curve_pen::began_curve_pen },
    ViewOperator { id: OperatorId::CURVES_PEN, choice: "", run: curve_pen::began_curves_pen },
];

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn mesh_tool_drag_rows_resolve_their_operator_ids_and_variants() {
        for (id, expected_base, expected_variant) in [
            ("mesh.bevel.vertices", OperatorId::MESH_BEVEL.idname(), "vertices"),
            ("mesh.inset.release_confirm", OperatorId::MESH_INSET.idname(), "release_confirm"),
            (
                "mesh.knife_tool.only_selected.no_use_occlude_geometry",
                OperatorId::MESH_KNIFE_TOOL.idname(),
                "only_selected.no_use_occlude_geometry",
            ),
            (OperatorId::MESH_LOOPCUT_SLIDE.idname(), OperatorId::MESH_LOOPCUT_SLIDE.idname(), ""),
            (OperatorId::MESH_LOOPCUT.idname(), OperatorId::MESH_LOOPCUT.idname(), ""),
            (OperatorId::MESH_POINT_NORMALS.idname(), OperatorId::MESH_POINT_NORMALS.idname(), ""),
            ("curve.draw.no_wait_for_input", OperatorId::CURVE_DRAW.idname(), "no_wait_for_input"),
            ("curves.pen.cycle_handle_type", OperatorId::CURVES_PEN.idname(), "cycle_handle_type"),
        ] {
            let found = find_view_operator(id);

            assert_eq!(
                found.map(|(row, variant)| (row.id.idname(), variant.text())),
                Some((expected_base, expected_variant.to_owned()))
            );
        }
    }
}
