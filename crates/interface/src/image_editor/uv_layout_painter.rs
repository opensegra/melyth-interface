use crate::image_editor_drawing::image_editor_colours::{
    BLACK, UV_DASH, UV_PIN, UV_WIRE_DIMMED_OPACITY, WHITE, faded, uv_edge_selected_colour, uv_face_colour,
    uv_face_selected_colour, uv_shadow_colour, uv_vertex_colour, uv_vertex_selected_colour, uv_wire_colour,
};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_area_settings::{ImageAreaSettings, UvEdgeDisplay};
use crate::image_editor::image_editor_snapshot::{
    CORNER_EDGE_SELECTED, CORNER_PINNED, CORNER_VERTEX_SELECTED, UvMeshShown, UvSelectModeShown, UvToolsShown,
};
use crate::image_editor::image_view_transform::ImageViewTransform;

const VERTEX_SIDE_POINTS: f32 = 4.0;
const PINNED_SIDE_POINTS: f32 = 6.0;
const OUTLINE_WIDTH_POINTS: f32 = 3.0;
const DASH_POINTS: f32 = 2.0;

pub struct UvLayoutStyle {
    pub edge_display: UvEdgeDisplay,
    pub uv_opacity: f32,
    pub shows_faces: bool,
    pub shows_modified_edges: bool,
    pub modified_edge_opacity: f32,
    pub selects_edges: bool,
    pub shows_vertices: bool,
}

impl UvLayoutStyle {
    pub fn of(settings: &ImageAreaSettings, tools: &UvToolsShown) -> Self {
        Self {
            edge_display: settings.edge_display,
            uv_opacity: settings.uv_opacity,
            shows_faces: settings.shows_faces,
            shows_modified_edges: settings.shows_modified_edges,
            modified_edge_opacity: settings.uv_edge_opacity,
            selects_edges: !tools.sync_select && tools.select_mode == UvSelectModeShown::Edge,
            shows_vertices: tools.sync_select || tools.select_mode != UvSelectModeShown::Edge,
        }
    }
}

struct PlacedMesh<'mesh> {
    mesh: &'mesh UvMeshShown,
    points: Vec<RegionPoint>,
}

impl<'mesh> PlacedMesh<'mesh> {
    fn of(mesh: &'mesh UvMeshShown, view: &ImageViewTransform) -> Self {
        Self { mesh, points: mesh.uvs.iter().map(|uv| view.point_of_uv(*uv)).collect() }
    }

    fn faces(&self) -> impl Iterator<Item = (usize, &[RegionPoint])> {
        let mut start = 0_usize;

        self.mesh.corner_counts.iter().enumerate().filter_map(move |(face, count)| {
            let end = start + *count as usize;
            let range = start..end;

            start = end;

            self.points.get(range).map(|points| (face, points))
        })
    }

    fn face_starts(&self) -> impl Iterator<Item = (usize, usize)> {
        let mut start = 0_usize;

        self.mesh.corner_counts.iter().map(move |count| {
            let face_start = start;

            start += *count as usize;

            (face_start, *count as usize)
        })
    }
}

fn fill_polygon(painter: &mut ImageEditorPainter<'_>, points: &[RegionPoint], clip: PointRect, colour: Rgba) {
    let outside = points.iter().all(|point| point.x < clip.x)
        || points.iter().all(|point| point.x > clip.max_x())
        || points.iter().all(|point| point.y < clip.y)
        || points.iter().all(|point| point.y > clip.max_y());
    if points.len() < 3 || outside {
        return;
    }

    painter.draw.push(DrawItem::Polygon(FilledPolygon { points: points.to_vec(), colour }));
}

fn paint_faces(painter: &mut ImageEditorPainter<'_>, placed: &PlacedMesh<'_>, clip: PointRect, style: &UvLayoutStyle) {
    for (face, points) in placed.faces() {
        let selected = placed.mesh.face_selected.get(face).copied().unwrap_or(false);
        let colour = if selected { uv_face_selected_colour() } else { uv_face_colour() };

        fill_polygon(painter, points, clip, faded(colour, style.uv_opacity));
    }
}

fn paint_edges(painter: &mut ImageEditorPainter<'_>, placed: &PlacedMesh<'_>, style: &UvLayoutStyle) {
    let opacity = if style.shows_vertices { style.uv_opacity } else { 1.0 };
    let wire = if style.selects_edges { faded(uv_wire_colour(), UV_WIRE_DIMMED_OPACITY) } else { uv_wire_colour() };
    let passes: &[(f32, Rgba, bool)] = match style.edge_display {
        UvEdgeDisplay::Outline => &[(OUTLINE_WIDTH_POINTS, BLACK, false), (1.0, wire, false)],
        UvEdgeDisplay::Dash => &[(1.0, BLACK, false), (1.0, UV_DASH, true)],
        UvEdgeDisplay::Black => &[(1.0, BLACK, false)],
        UvEdgeDisplay::White => &[(1.0, WHITE, false)],
    };
    let dashed_selection = style.edge_display == UvEdgeDisplay::Dash;

    for (width, colour, dashed) in passes {
        for (start, count) in placed.face_starts() {
            for offset in 0..count {
                let (Some(from), Some(to)) =
                    (placed.points.get(start + offset), placed.points.get(start + (offset + 1) % count))
                else {
                    continue;
                };
                if *dashed {
                    painter.push_dashed_line(*from, *to, DASH_POINTS, faded(*colour, opacity));
                } else {
                    painter.push_line(*from, *to, *width, faded(*colour, opacity));
                }
            }
        }
    }

    for (start, count) in placed.face_starts() {
        for offset in 0..count {
            if !placed.mesh.corner_has(start + offset, CORNER_EDGE_SELECTED) {
                continue;
            }
            let (Some(from), Some(to)) =
                (placed.points.get(start + offset), placed.points.get(start + (offset + 1) % count))
            else {
                continue;
            };
            if dashed_selection {
                painter.push_dashed_line(*from, *to, DASH_POINTS, faded(uv_edge_selected_colour(), opacity));
            } else {
                painter.push_line(*from, *to, 1.0, faded(uv_edge_selected_colour(), opacity));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VertexLook {
    Plain,
    Selected,
    Pinned,
}

impl VertexLook {
    fn of(mesh: &UvMeshShown, corner: usize) -> Self {
        if mesh.corner_has(corner, CORNER_PINNED) {
            return Self::Pinned;
        }

        if mesh.corner_has(corner, CORNER_VERTEX_SELECTED) { Self::Selected } else { Self::Plain }
    }

    fn side_and_colour(self) -> (f32, Rgba) {
        match self {
            Self::Plain => (VERTEX_SIDE_POINTS, uv_vertex_colour()),
            Self::Selected => (VERTEX_SIDE_POINTS, uv_vertex_selected_colour()),
            Self::Pinned => (PINNED_SIDE_POINTS, UV_PIN),
        }
    }
}

fn paint_vertices(painter: &mut ImageEditorPainter<'_>, placed: &PlacedMesh<'_>, clip: PointRect) {
    for pass in [VertexLook::Plain, VertexLook::Selected, VertexLook::Pinned] {
        let (side, colour) = pass.side_and_colour();

        for (corner, point) in placed.points.iter().enumerate() {
            if clip.contains(*point) && VertexLook::of(placed.mesh, corner) == pass {
                painter.push_dot(*point, side, colour);
            }
        }
    }
}

fn paint_modified_edges(
    painter: &mut ImageEditorPainter<'_>,
    mesh: &UvMeshShown,
    view: &ImageViewTransform,
    opacity: f32,
) {
    for edge in &mesh.modified_edges {
        let from = view.point_of_uv([edge[0], edge[1]]);
        let to = view.point_of_uv([edge[2], edge[3]]);

        painter.push_line(from, to, 1.0, faded(uv_shadow_colour(), opacity));
    }
}

pub fn paint_uv_editing(
    painter: &mut ImageEditorPainter<'_>,
    meshes: &[UvMeshShown],
    view: &ImageViewTransform,
    style: &UvLayoutStyle,
) {
    let clip = view.canvas;

    for mesh in meshes {
        let placed = PlacedMesh::of(mesh, view);

        if style.shows_modified_edges {
            paint_modified_edges(painter, mesh, view, style.modified_edge_opacity);
        }
        if style.shows_faces {
            paint_faces(painter, &placed, clip, style);
        }

        paint_edges(painter, &placed, style);

        if style.shows_vertices {
            paint_vertices(painter, &placed, clip);
        }
    }
}

pub fn paint_uv_guide(
    painter: &mut ImageEditorPainter<'_>,
    meshes: &[UvMeshShown],
    view: &ImageViewTransform,
    face_opacity: f32,
    edge_opacity: f32,
) {
    let clip = view.canvas;

    for mesh in meshes {
        let placed = PlacedMesh::of(mesh, view);

        if face_opacity > 0.0 {
            for (_, points) in placed.faces() {
                fill_polygon(painter, points, clip, faded(uv_face_colour(), face_opacity));
            }
        }

        for (start, count) in placed.face_starts() {
            for offset in 0..count {
                if let (Some(from), Some(to)) =
                    (placed.points.get(start + offset), placed.points.get(start + (offset + 1) % count))
                {
                    painter.push_line(*from, *to, 1.0, faded(uv_shadow_colour(), edge_opacity));
                }
            }
        }
    }
}
