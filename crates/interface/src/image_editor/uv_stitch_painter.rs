use melyth_engine_session::uv_layout::UvStitchPreview;
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor_drawing::image_editor_colours::{
    UV_VERTEX_SIZE, stitch_active_colour, stitch_edge_colour, stitch_face_colour, stitch_stitchable_colour,
    stitch_unstitchable_colour,
};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;

const OUTLINE_POINTS: f32 = 1.0;
const VERTEX_SIZE_FACTOR: f32 = 2.0;

pub fn paint_uv_stitch(painter: &mut ImageEditorPainter<'_>, preview: &UvStitchPreview, view: &ImageViewTransform) {
    let placed =
        |polygon: &Vec<[f32; 2]>| -> Vec<RegionPoint> { polygon.iter().map(|uv| view.point_of_uv(*uv)).collect() };

    for polygon in &preview.static_polygons {
        painter.draw.push(DrawItem::Polygon(FilledPolygon { points: placed(polygon), colour: stitch_active_colour() }));
    }

    for polygon in &preview.moved_polygons {
        let points = placed(polygon);

        painter.draw.push(DrawItem::Polygon(FilledPolygon { points: points.clone(), colour: stitch_face_colour() }));

        for (from, to) in points.iter().zip(points.iter().cycle().skip(1)) {
            painter.push_line(*from, *to, OUTLINE_POINTS, stitch_edge_colour());
        }
    }

    for (marks, colour) in
        [(&preview.stitchable, stitch_stitchable_colour()), (&preview.unstitchable, stitch_unstitchable_colour())]
    {
        if preview.vertex_mode {
            for uv in marks {
                painter.push_dot(view.point_of_uv(*uv), VERTEX_SIZE_FACTOR * UV_VERTEX_SIZE.drawn(), colour);
            }
        } else {
            for [from, to] in marks.as_chunks::<2>().0 {
                painter.push_line(view.point_of_uv(*from), view.point_of_uv(*to), OUTLINE_POINTS, colour);
            }
        }
    }
}
