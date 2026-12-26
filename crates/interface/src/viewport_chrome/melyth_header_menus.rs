use crate::panels::header_menu::HeaderMenu;
use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};

pub const NODE_TOOLS_MENU: &str = "GEO_MT_node_operator_unassigned";
const NODE_TOOLS_TITLE: &str = "Unassigned Node Tools";
const VIEW_MENU: (&str, &str) = ("View", "VIEW3D_MT_view");

pub fn header_menus_of(mode: ChromeMode, object_kind: Option<ChromeObjectKind>) -> Vec<HeaderMenu> {
    let mut menus = vec![header_menu(VIEW_MENU.0, VIEW_MENU.1)];

    match (mode, object_kind) {
        (ChromeMode::Edit, Some(kind)) => push_edit_menus(&mut menus, kind),
        (ChromeMode::Edit, None) | (ChromeMode::Object, _) => {
            menus.push(header_menu("Select", "VIEW3D_MT_select_object"));
            menus.push(header_menu("Add", "VIEW3D_MT_add"));

            if object_kind.is_some() {
                menus.push(header_menu("Object", "VIEW3D_MT_object"));
            }
        }
        (ChromeMode::Pose, _) => {
            menus.push(header_menu("Select", "VIEW3D_MT_select_pose"));
            menus.push(header_menu("Pose", "VIEW3D_MT_pose"));
        }
        (ChromeMode::Sculpt, _) => {
            menus.push(header_menu("Sculpt", "VIEW3D_MT_sculpt"));
            menus.push(header_menu("Mask", "VIEW3D_MT_mask"));
            menus.push(header_menu("Face Sets", "VIEW3D_MT_face_sets"));
        }
        (ChromeMode::WeightPaint, _) => menus.push(header_menu("Weights", "VIEW3D_MT_paint_weight")),
        (ChromeMode::VertexPaint, _) => menus.push(header_menu("Paint", "VIEW3D_MT_paint_vertex")),
        (ChromeMode::TexturePaint, _) => {}
        (ChromeMode::SculptCurves, _) => {
            menus.push(header_menu("Select", "VIEW3D_MT_select_sculpt_curves"));
            menus.push(header_menu("Curves", "VIEW3D_MT_curves"));
        }
        (ChromeMode::ParticleEdit, _) => {
            menus.push(header_menu("Select", "VIEW3D_MT_select_particle"));
            menus.push(header_menu("Particle", "VIEW3D_MT_particle"));
        }
        (ChromeMode::PaintGreasePencil, _) => menus.push(header_menu("Draw", "VIEW3D_MT_paint_grease_pencil")),
        (ChromeMode::WeightGreasePencil, _) => menus.push(header_menu("Weights", "VIEW3D_MT_weight_grease_pencil")),
        (ChromeMode::VertexGreasePencil, _) => {
            menus.push(header_menu("Select", "VIEW3D_MT_select_edit_grease_pencil"));
            menus.push(header_menu("Paint", "VIEW3D_MT_paint_vertex_grease_pencil"));
        }
        (ChromeMode::SculptGreasePencil, _) => {}
    }

    menus
}

pub fn node_tools_menu() -> HeaderMenu {
    header_menu(NODE_TOOLS_TITLE, NODE_TOOLS_MENU)
}

fn push_edit_menus(menus: &mut Vec<HeaderMenu>, kind: ChromeObjectKind) {
    let suffix = kind.edit_menu_suffix();

    menus.push(header_menu("Select", &format!("VIEW3D_MT_select_edit_{suffix}")));
    if let Some(add_menu) = edit_add_menu_of(kind) {
        menus.push(header_menu("Add", add_menu));
    }

    let object_suffix = if kind == ChromeObjectKind::Text { "font" } else { suffix };

    menus.push(header_menu(kind.edit_menu_title(), &format!("VIEW3D_MT_edit_{object_suffix}")));

    match kind {
        ChromeObjectKind::Mesh => {
            menus.push(header_menu("Vertex", "VIEW3D_MT_edit_mesh_vertices"));
            menus.push(header_menu("Edge", "VIEW3D_MT_edit_mesh_edges"));
            menus.push(header_menu("Face", "VIEW3D_MT_edit_mesh_faces"));
            menus.push(header_menu("UV", "VIEW3D_MT_uv_map"));
        }
        ChromeObjectKind::Curve | ChromeObjectKind::Surface => {
            menus.push(header_menu("Control Points", "VIEW3D_MT_edit_curve_ctrlpoints"));
            menus.push(header_menu("Segments", "VIEW3D_MT_edit_curve_segments"));
        }
        ChromeObjectKind::HairCurves => {
            menus.push(header_menu("Control Points", "VIEW3D_MT_edit_curves_control_points"));
            menus.push(header_menu("Segments", "VIEW3D_MT_edit_curves_segments"));
        }
        _ => {}
    }
}

fn edit_add_menu_of(kind: ChromeObjectKind) -> Option<&'static str> {
    match kind {
        ChromeObjectKind::Mesh => Some("VIEW3D_MT_mesh_add"),
        ChromeObjectKind::Curve => Some("VIEW3D_MT_curve_add"),
        ChromeObjectKind::HairCurves => Some("VIEW3D_MT_edit_curves_add"),
        ChromeObjectKind::Surface => Some("VIEW3D_MT_surface_add"),
        ChromeObjectKind::Metaball => Some("VIEW3D_MT_metaball_add"),
        ChromeObjectKind::Armature => Some("TOPBAR_MT_edit_armature_add"),
        _ => None,
    }
}

fn header_menu(title: &str, menu_id: &str) -> HeaderMenu {
    HeaderMenu { title: title.to_owned(), menu_id: menu_id.to_owned() }
}
