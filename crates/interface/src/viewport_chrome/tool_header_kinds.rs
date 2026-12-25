use crate::viewport_chrome::chrome_mode::ChromeMode;
use melyth_action_values::operator_connection::OperatorId;

pub const BRUSH_PAINT_TOOL_TITLE: &str = "Brush";
pub const GRADIENT_PAINT_TOOL_TITLE: &str = "Gradient";
pub const ROTATE_GIZMO_IDENTIFIER: &str = "rotate";
const SHEAR_TOOL_TITLE: &str = "Shear";
const PLACEMENT_KIND: &str = "placement";
const CURSOR_KIND: &str = "cursor";
const DRAG_KIND: &str = "drag";
const GESTURE_LINE_KIND: &str = "sculpt.gesture_line";
const WEIGHT_GRADIENT_KIND: &str = OperatorId::PAINT_WEIGHT_GRADIENT.idname();
const WEIGHT_VALUE_KIND: &str = "paint.weight_value";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChosenSculptTool<'tool> {
    Brush,
    Gesture { target_title: &'tool str, line: bool },
    MeshFilter,
    ClothFilter,
    ColourFilter,
    EditFaceSet,
    MaskByColour,
    Transform,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChosenTools<'tools> {
    pub placement_primitive: Option<&'tools str>,
    pub cursor_chosen: bool,
    pub measure_chosen: bool,
    pub annotate_tool_title: Option<&'tools str>,
    pub sculpt_tool: Option<ChosenSculptTool<'tools>>,
    pub paint_tool_title: Option<&'tools str>,
    pub shown_edit_curve_tool_title: Option<&'tools str>,
    pub shown_edit_mesh_tool_title: Option<&'tools str>,
    pub gizmo_identifier: Option<&'tools str>,
    pub select_tool_title: &'tools str,
    pub tool_falls_back: bool,
}

pub fn tool_header_key(title: &str) -> String {
    title.to_lowercase().chars().map(|letter| if letter.is_alphanumeric() { letter } else { '_' }).collect()
}

fn sculpt_kinds_of(tool: ChosenSculptTool<'_>) -> Vec<String> {
    match tool {
        ChosenSculptTool::Brush => vec!["sculpt.brush".to_owned()],
        ChosenSculptTool::Gesture { target_title, line } => {
            let mut kinds = vec![format!("sculpt.gesture.{}", tool_header_key(target_title))];

            if line {
                kinds.push(GESTURE_LINE_KIND.to_owned());
            }

            kinds
        }
        ChosenSculptTool::MeshFilter => vec![OperatorId::SCULPT_MESH_FILTER.idname().to_owned()],
        ChosenSculptTool::ClothFilter => vec![OperatorId::SCULPT_CLOTH_FILTER.idname().to_owned()],
        ChosenSculptTool::ColourFilter => vec![OperatorId::SCULPT_COLOR_FILTER.idname().to_owned()],
        ChosenSculptTool::EditFaceSet => vec!["sculpt.edit_face_set".to_owned()],
        ChosenSculptTool::MaskByColour => vec![OperatorId::SCULPT_MASK_BY_COLOR.idname().to_owned()],
        ChosenSculptTool::Transform => Vec::new(),
    }
}

fn weight_paint_kinds_of(paint_tool_title: Option<&str>) -> Vec<String> {
    let Some(title) = paint_tool_title else { return Vec::new() };

    let mut kinds = Vec::new();

    if title == GRADIENT_PAINT_TOOL_TITLE {
        kinds.push(WEIGHT_GRADIENT_KIND.to_owned());
    }
    if title == BRUSH_PAINT_TOOL_TITLE || title == GRADIENT_PAINT_TOOL_TITLE {
        kinds.push(WEIGHT_VALUE_KIND.to_owned());
    }

    kinds
}

fn transform_kinds_of(tools: &ChosenTools<'_>) -> Vec<String> {
    match tools.gizmo_identifier {
        Some(identifier) => vec![format!("gizmo.{identifier}"), DRAG_KIND.to_owned()],
        None => vec![format!("select.{}", tool_header_key(tools.select_tool_title))],
    }
}

pub fn tool_header_kinds_of(mode: ChromeMode, tools: &ChosenTools<'_>) -> Vec<String> {
    if let Some(primitive) = tools.placement_primitive {
        return vec![PLACEMENT_KIND.to_owned(), format!("{PLACEMENT_KIND}.{primitive}")];
    }
    if tools.cursor_chosen {
        return vec![CURSOR_KIND.to_owned()];
    }
    if let Some(title) = tools.annotate_tool_title {
        return vec![tool_header_key(title)];
    }
    if tools.measure_chosen || mode == ChromeMode::Pose {
        return Vec::new();
    }

    match mode {
        ChromeMode::Sculpt => return tools.sculpt_tool.map(sculpt_kinds_of).unwrap_or_default(),
        ChromeMode::WeightPaint => return weight_paint_kinds_of(tools.paint_tool_title),
        ChromeMode::VertexPaint | ChromeMode::TexturePaint | ChromeMode::SculptCurves => return Vec::new(),
        ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => return Vec::new(),
        ChromeMode::Object | ChromeMode::Edit | ChromeMode::Pose => {}
    }

    let edit_tool = match mode {
        ChromeMode::Edit => tools
            .shown_edit_curve_tool_title
            .map(|title| format!("edit_curve.{}", tool_header_key(title)))
            .or_else(|| tools.shown_edit_mesh_tool_title.map(|title| format!("edit_mesh.{}", tool_header_key(title)))),
        _ => None,
    };

    let Some(kind) = edit_tool else { return transform_kinds_of(tools) };

    let mut kinds = vec![kind];

    if tools.tool_falls_back {
        kinds.push(DRAG_KIND.to_owned());
    }

    kinds
}

pub fn tool_header_orientation_gizmo<'tools>(mode: ChromeMode, tools: &ChosenTools<'tools>) -> Option<&'tools str> {
    let shears = mode == ChromeMode::Edit
        && (tools.shown_edit_mesh_tool_title == Some(SHEAR_TOOL_TITLE)
            || tools.shown_edit_curve_tool_title == Some(SHEAR_TOOL_TITLE));

    if shears {
        return Some(ROTATE_GIZMO_IDENTIFIER);
    }

    tools.gizmo_identifier
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selecting(select_tool_title: &str) -> ChosenTools<'_> {
        ChosenTools { select_tool_title, ..ChosenTools::default() }
    }

    #[test]
    fn a_title_becomes_a_kind_key_in_lower_case_with_every_other_character_a_rule() {
        assert_eq!(tool_header_key("Select Box"), "select_box");
        assert_eq!(tool_header_key("Shrink/Fatten"), "shrink_fatten");
        assert_eq!(tool_header_key("Extrude to Cursor"), "extrude_to_cursor");
        assert_eq!(tool_header_key("Face Set"), "face_set");
        assert_eq!(tool_header_key("Mask by Color"), "mask_by_color");
    }

    #[test]
    fn a_placement_tool_shows_the_shared_rows_and_its_own_primitive() {
        let tools = ChosenTools { placement_primitive: Some("uv_sphere"), ..selecting("Select Box") };

        assert_eq!(tool_header_kinds_of(ChromeMode::Object, &tools), ["placement", "placement.uv_sphere"]);
        assert_eq!(tool_header_kinds_of(ChromeMode::Sculpt, &tools), ["placement", "placement.uv_sphere"]);
    }

    #[test]
    fn the_cursor_tool_shows_only_its_own_rows() {
        let tools = ChosenTools { cursor_chosen: true, ..selecting("Select Box") };

        assert_eq!(tool_header_kinds_of(ChromeMode::Object, &tools), ["cursor"]);
    }

    #[test]
    fn the_measure_tool_and_pose_mode_show_nothing() {
        let measuring = ChosenTools { measure_chosen: true, ..selecting("Select Box") };
        let posing = ChosenTools { gizmo_identifier: Some("move"), ..selecting("Select Box") };

        assert!(tool_header_kinds_of(ChromeMode::Object, &measuring).is_empty());
        assert!(tool_header_kinds_of(ChromeMode::Pose, &posing).is_empty());
    }

    #[test]
    fn an_annotate_tool_shows_its_own_rows_in_every_mode() {
        let tools = ChosenTools { annotate_tool_title: Some("Annotate Line"), ..selecting("Select Box") };

        for mode in [ChromeMode::Object, ChromeMode::Pose, ChromeMode::Sculpt, ChromeMode::PaintGreasePencil] {
            assert_eq!(tool_header_kinds_of(mode, &tools), ["annotate_line"]);
        }
    }

    #[test]
    fn every_sculpt_tool_names_its_own_rows() {
        let sculpting = |tool| ChosenTools { sculpt_tool: Some(tool), ..selecting("Select Box") };
        let kinds = |tool| tool_header_kinds_of(ChromeMode::Sculpt, &sculpting(tool));

        assert_eq!(kinds(ChosenSculptTool::Brush), ["sculpt.brush"]);
        assert_eq!(kinds(ChosenSculptTool::MeshFilter), [OperatorId::SCULPT_MESH_FILTER.idname()]);
        assert_eq!(kinds(ChosenSculptTool::ClothFilter), [OperatorId::SCULPT_CLOTH_FILTER.idname()]);
        assert_eq!(kinds(ChosenSculptTool::ColourFilter), [OperatorId::SCULPT_COLOR_FILTER.idname()]);
        assert_eq!(kinds(ChosenSculptTool::EditFaceSet), ["sculpt.edit_face_set"]);
        assert_eq!(kinds(ChosenSculptTool::MaskByColour), [OperatorId::SCULPT_MASK_BY_COLOR.idname()]);
        assert!(kinds(ChosenSculptTool::Transform).is_empty());
    }

    #[test]
    fn a_sculpt_gesture_names_its_target_and_a_line_gesture_adds_its_own_rows() {
        let gesturing = |target_title, line| ChosenTools {
            sculpt_tool: Some(ChosenSculptTool::Gesture { target_title, line }),
            ..selecting("Select Box")
        };

        for target in ["Mask", "Hide", "Face Set", "Trim", "Project"] {
            assert_eq!(
                tool_header_kinds_of(ChromeMode::Sculpt, &gesturing(target, false)),
                [format!("sculpt.gesture.{}", tool_header_key(target))]
            );
        }

        assert_eq!(
            tool_header_kinds_of(ChromeMode::Sculpt, &gesturing("Trim", true)),
            ["sculpt.gesture.trim", "sculpt.gesture_line"]
        );
    }

    #[test]
    fn weight_paint_shows_the_gradient_and_value_rows_and_the_other_paint_modes_show_none() {
        let painting = |title| ChosenTools { paint_tool_title: Some(title), ..selecting("Select Box") };

        assert_eq!(
            tool_header_kinds_of(ChromeMode::WeightPaint, &painting(GRADIENT_PAINT_TOOL_TITLE)),
            [OperatorId::PAINT_WEIGHT_GRADIENT.idname(), "paint.weight_value"]
        );
        assert_eq!(
            tool_header_kinds_of(ChromeMode::WeightPaint, &painting(BRUSH_PAINT_TOOL_TITLE)),
            ["paint.weight_value"]
        );
        assert!(tool_header_kinds_of(ChromeMode::WeightPaint, &painting("Blur")).is_empty());
        assert!(tool_header_kinds_of(ChromeMode::VertexPaint, &painting(BRUSH_PAINT_TOOL_TITLE)).is_empty());
        assert!(tool_header_kinds_of(ChromeMode::TexturePaint, &painting(BRUSH_PAINT_TOOL_TITLE)).is_empty());
    }

    #[test]
    fn an_edit_mesh_tool_names_its_rows_and_adds_the_drag_rows_when_the_tool_falls_back() {
        let editing = |falls_back| ChosenTools {
            shown_edit_mesh_tool_title: Some("Shrink/Fatten"),
            tool_falls_back: falls_back,
            ..selecting("Select Box")
        };

        assert_eq!(tool_header_kinds_of(ChromeMode::Edit, &editing(false)), ["edit_mesh.shrink_fatten"]);
        assert_eq!(tool_header_kinds_of(ChromeMode::Edit, &editing(true)), ["edit_mesh.shrink_fatten", "drag"]);
    }

    #[test]
    fn an_edit_curve_tool_wins_over_an_edit_mesh_tool() {
        let editing = ChosenTools {
            shown_edit_curve_tool_title: Some("Curve Pen"),
            shown_edit_mesh_tool_title: Some("Bevel"),
            tool_falls_back: true,
            ..selecting("Select Box")
        };

        assert_eq!(tool_header_kinds_of(ChromeMode::Edit, &editing), ["edit_curve.curve_pen", "drag"]);
    }

    #[test]
    fn an_edit_tool_outside_edit_mode_is_not_read() {
        let tools = ChosenTools { shown_edit_mesh_tool_title: Some("Bevel"), ..selecting("Select Box") };

        assert_eq!(tool_header_kinds_of(ChromeMode::Object, &tools), ["select.select_box"]);
    }

    #[test]
    fn every_select_tool_names_its_own_rows_while_no_gizmo_is_chosen() {
        for title in ["Tweak", "Select Box", "Select Circle", "Select Lasso"] {
            assert_eq!(
                tool_header_kinds_of(ChromeMode::Object, &selecting(title)),
                [format!("select.{}", tool_header_key(title))]
            );
        }
    }

    #[test]
    fn every_gizmo_tool_names_its_own_rows_and_always_the_drag_rows() {
        for identifier in ["move", "rotate", "scale", "transform", "scale_cage"] {
            let tools = ChosenTools { gizmo_identifier: Some(identifier), ..selecting("Select Box") };

            assert_eq!(
                tool_header_kinds_of(ChromeMode::Object, &tools),
                [format!("gizmo.{identifier}"), "drag".to_owned()]
            );
        }
    }

    #[test]
    fn the_orientation_follows_the_chosen_gizmo_until_a_shear_tool_asks_for_rotation() {
        let moving = ChosenTools { gizmo_identifier: Some("move"), ..selecting("Select Box") };
        let shearing_mesh = ChosenTools {
            shown_edit_mesh_tool_title: Some("Shear"),
            gizmo_identifier: Some("move"),
            ..selecting("Select Box")
        };
        let shearing_curve = ChosenTools { shown_edit_curve_tool_title: Some("Shear"), ..selecting("Select Box") };

        assert_eq!(tool_header_orientation_gizmo(ChromeMode::Object, &moving), Some("move"));
        assert_eq!(tool_header_orientation_gizmo(ChromeMode::Edit, &shearing_mesh), Some("rotate"));
        assert_eq!(tool_header_orientation_gizmo(ChromeMode::Edit, &shearing_curve), Some("rotate"));
        assert_eq!(tool_header_orientation_gizmo(ChromeMode::Object, &shearing_mesh), Some("move"));
        assert_eq!(tool_header_orientation_gizmo(ChromeMode::Object, &selecting("Select Box")), None);
    }
}
