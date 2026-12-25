use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;

use crate::interface_orchestrator::view_operators::{ViewOperator, ViewOperatorPlace};

static NEXT_GESTURE: AtomicU64 = AtomicU64::new(1_000_000);

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::TRANSFORM_TRANSLATE, choice: "", run: began_translate },
    ViewOperator { id: OperatorId::TRANSFORM_ROTATE, choice: "", run: began_rotate },
    ViewOperator { id: OperatorId::TRANSFORM_RESIZE, choice: "", run: began_resize },
    ViewOperator { id: OperatorId::TRANSFORM_MIRROR, choice: "", run: began_mirror },
    ViewOperator { id: OperatorId::TRANSFORM_TOSPHERE, choice: "", run: began_to_sphere },
    ViewOperator { id: OperatorId::TRANSFORM_SHEAR, choice: "", run: began_shear },
    ViewOperator { id: OperatorId::TRANSFORM_BEND, choice: "", run: began_bend },
    ViewOperator { id: OperatorId::TRANSFORM_PUSH_PULL, choice: "", run: began_push_pull },
    ViewOperator { id: OperatorId::TRANSFORM_SHRINK_FATTEN, choice: "", run: began_shrink_fatten },
    ViewOperator { id: OperatorId::TRANSFORM_EDGE_SLIDE, choice: "", run: began_edge_slide },
    ViewOperator { id: OperatorId::TRANSFORM_VERT_SLIDE, choice: "", run: began_vert_slide },
    ViewOperator { id: OperatorId::TRANSFORM_EDGE_CREASE, choice: "", run: began_edge_crease },
    ViewOperator { id: OperatorId::TRANSFORM_TILT, choice: "", run: began_tilt },
    ViewOperator { id: OperatorId::TRANSFORM_SKIN_RESIZE, choice: "", run: began_skin_resize },
    ViewOperator { id: OperatorId::TRANSFORM_BBONE_RESIZE, choice: "", run: began_bbone_resize },
    ViewOperator { id: OperatorId::TRANSFORM_TRANSFORM, choice: "bone_envelope_dist", run: began_bone_distance },
    ViewOperator { id: OperatorId::TRANSFORM_TRANSFORM, choice: "bone_roll", run: began_bone_roll },
    ViewOperator { id: OperatorId::TRANSFORM_TRANSFORM, choice: "curve_shrinkfatten", run: began_curve_radius },
    ViewOperator { id: OperatorId::TRANSFORM_FROM_GIZMO, choice: "", run: began_from_gizmo },
];

pub(crate) fn next_gesture() -> u64 {
    NEXT_GESTURE.fetch_add(1, Ordering::Relaxed)
}

fn began_named(melyth: &mut MelythEngine, place: ViewOperatorPlace, kind: &str) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = next_gesture();
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_transform_named(session, kind, pixel, gesture);
    });

    began
}

fn began_texture_space_named(melyth: &mut MelythEngine, place: ViewOperatorPlace, kind: &str) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = next_gesture();
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_texture_space_transform_named(session, kind, pixel, gesture);
    });

    began
}

fn began_translate(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    if variant.names(ChoiceWord::CursorTransform) {
        let pixel = Vec2::new(place.pixel.0, place.pixel.1);
        let gesture = next_gesture();
        let mut began = false;

        melyth.with_session(place.view, |view, session| {
            began = view.begin_cursor_transform(session, pixel, gesture);
        });

        return began;
    }

    if variant.names(ChoiceWord::TextureSpace) {
        return began_texture_space_named(melyth, place, "Move");
    }

    began_named(melyth, place, "Move")
}

fn began_rotate(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "Rotate")
}

fn began_resize(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    if variant.names(ChoiceWord::TextureSpace) {
        return began_texture_space_named(melyth, place, "Scale");
    }

    began_named(melyth, place, "Scale")
}

fn began_mirror(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "Mirror")
}

fn began_to_sphere(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "ToSphere")
}

fn began_shear(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "Shear")
}

fn began_bend(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "Bend")
}

fn began_push_pull(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "PushPull")
}

fn began_shrink_fatten(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "ShrinkFatten")
}

fn began_edge_slide(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "EdgeSlide")
}

fn began_vert_slide(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "VertexSlide")
}

fn began_edge_crease(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "EdgeCrease")
}

fn began_tilt(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "CurveTilt")
}

fn began_skin_resize(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "SkinResize")
}

fn began_bbone_resize(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "BoneSize")
}

fn began_bone_distance(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "BoneDistance")
}

fn began_bone_roll(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "BoneRoll")
}

fn began_curve_radius(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "CurveRadius")
}

fn began_from_gizmo(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_named(melyth, place, "Move")
}

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn modal_transform_rows_resolve_their_operator_ids_and_variants() {
        for (id, expected_base, expected_choice, expected_variant) in [
            (OperatorId::TRANSFORM_TRANSLATE.idname(), OperatorId::TRANSFORM_TRANSLATE.idname(), "", ""),
            (
                "transform.translate.cursor_transform.release_confirm",
                OperatorId::TRANSFORM_TRANSLATE.idname(),
                "",
                "cursor_transform.release_confirm",
            ),
            (OperatorId::TRANSFORM_ROTATE.idname(), OperatorId::TRANSFORM_ROTATE.idname(), "", ""),
            ("transform.resize.texture_space", OperatorId::TRANSFORM_RESIZE.idname(), "", "texture_space"),
            (
                "transform.transform.bone_roll.release_confirm",
                OperatorId::TRANSFORM_TRANSFORM.idname(),
                "bone_roll",
                "release_confirm",
            ),
            (OperatorId::TRANSFORM_EDGE_SLIDE.idname(), OperatorId::TRANSFORM_EDGE_SLIDE.idname(), "", ""),
        ] {
            let found = find_view_operator(id);

            assert_eq!(
                found.map(|(row, variant)| (row.id.idname(), row.choice, variant.text())),
                Some((expected_base, expected_choice, expected_variant.to_owned()))
            );
        }

        assert!(find_view_operator("transform.transform.align").is_none());
    }

    #[test]
    fn the_transform_tool_s_drag_begins_its_default_drag_action_a_move() {
        let found = find_view_operator(OperatorId::TRANSFORM_FROM_GIZMO.idname());

        assert_eq!(
            found.map(|(row, variant)| (row.id, variant.text())),
            Some((OperatorId::TRANSFORM_FROM_GIZMO, String::new())),
            "the Transform tool's drag is a view operator, as transform_from_gizmo_invoke runs the drag action's translate"
        );
    }
}
