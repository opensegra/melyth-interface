use melyth_interface_draw::draw_list::{DrawItem, PictureMark};
use melyth_interface_draw::point_rect::PointRect;

use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::clip_dopesheet_layout::lay_out_clip_dopesheet;
use crate::media_editors::clip_graph_layout::lay_out_clip_graph;
use crate::media_editors::clip_overlay_layout::lay_out_clip_overlays;
use crate::media_editors::media_colours::{CLIP_FRAME_EDGE, PICTURE_TINT, clip_back, notice_text, notice_title};
use crate::media_editors::media_editor_snapshot::ContentNotice;
use crate::media_editors::media_painter::MediaPainter;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const FRAME_FILL_FRACTION: f32 = 0.9;
const NOTICE_LINE_GAP_POINTS: f32 = 6.0;

pub fn clip_picture_rect(canvas: PointRect, clip: &ClipCanvas) -> Option<PointRect> {
    if clip.width_pixels == 0 || clip.height_pixels == 0 || canvas.width <= 0.0 || canvas.height <= 0.0 {
        return None;
    }

    let aspect = clip.width_pixels as f32 / clip.height_pixels as f32;
    let room_width = FRAME_FILL_FRACTION * canvas.width;
    let room_height = FRAME_FILL_FRACTION * canvas.height;
    let width = room_width.min(room_height * aspect);
    let height = width / aspect;

    Some(PointRect::new(
        (canvas.x + 0.5 * (canvas.width - width)).round(),
        (canvas.y + 0.5 * (canvas.height - height)).round(),
        width.round(),
        height.round(),
    ))
}

pub fn lay_out_clip_canvas(painter: &mut MediaPainter<'_>, canvas: PointRect, clip: Option<&ClipCanvas>) {
    if let Some(shown) = clip {
        match shown.view {
            ClipEditorView::Graph => {
                lay_out_clip_graph(painter, canvas, shown);
                return;
            }
            ClipEditorView::DopeSheet => {
                lay_out_clip_dopesheet(painter, canvas, shown);
                return;
            }
            ClipEditorView::Clip => {}
        }
    }

    painter.push_flat_box(canvas, clip_back());
    let Some((clip, picture)) = clip.and_then(|clip| clip_picture_rect(canvas, clip).map(|picture| (clip, picture)))
    else {
        return;
    };

    if let Some(drawn) = clip.picture {
        painter.push_item(DrawItem::Picture(PictureMark { rect: picture, picture: drawn, tint: PICTURE_TINT }));
    }

    painter.push_horizontal_line(picture.y - 0.5, picture.x - 1.0, picture.max_x() + 1.0, CLIP_FRAME_EDGE);
    painter.push_horizontal_line(picture.max_y() + 0.5, picture.x - 1.0, picture.max_x() + 1.0, CLIP_FRAME_EDGE);
    painter.push_vertical_line(picture.x - 0.5, picture.y, picture.max_y(), 1.0, CLIP_FRAME_EDGE);
    painter.push_vertical_line(picture.max_x() + 0.5, picture.y, picture.max_y(), 1.0, CLIP_FRAME_EDGE);
    painter.push_clip(canvas);
    lay_out_clip_overlays(painter, picture, clip);
    painter.pop_clip();
}

pub fn lay_out_notice(painter: &mut MediaPainter<'_>, area: PointRect, notice: &ContentNotice) {
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let line_height = painter.line_height().ceil() + NOTICE_LINE_GAP_POINTS;
    let line_count = if notice.title.is_some() { 2.0 } else { 1.0 };
    let mut y = (area.y + 0.5 * (area.height - line_count * line_height)).round();

    if let Some(title) = &notice.title {
        painter.push_text(
            title,
            PointRect::new(area.x, y, area.width, line_height),
            TextAlignment::Center,
            notice_title(),
        );
        y += line_height;
    }

    painter.push_text(
        &notice.body,
        PointRect::new(area.x, y, area.width, line_height),
        TextAlignment::Center,
        notice_text(),
    );
}
