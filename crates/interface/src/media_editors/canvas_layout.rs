use melyth_interface_draw::draw_list::{DrawItem, PictureMark};
use melyth_interface_draw::point_rect::PointRect;

use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::clip_dopesheet_layout::lay_out_clip_dopesheet;
use crate::media_editors::clip_frame_strip_layout::paint_frame_strip;
use crate::media_editors::clip_graph_layout::lay_out_clip_graph;
use crate::media_editors::clip_overlay_layout::lay_out_clip_overlays;
use crate::media_editors::media_colours::{
    CLIP_FRAME_EDGE, PICTURE_TINT, clip_back, clip_metadata_back, clip_metadata_text, notice_text, notice_title,
};
use crate::media_editors::media_editor_snapshot::ContentNotice;
use crate::media_editors::media_painter::MediaPainter;
use crate::region::metadata_boxes_drawing::MetadataPainter;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const NOTICE_LINE_GAP_POINTS: f32 = 6.0;

fn paint_clip_metadata(painter: &mut MediaPainter<'_>, picture: PointRect, clip: &ClipCanvas) {
    let mut metadata = MetadataPainter {
        draw: &mut *painter.draw,
        atlas: &mut *painter.atlas,
        theme: painter.theme,
        back: clip_metadata_back(),
        text: clip_metadata_text(),
    };

    metadata.paint(picture, &clip.metadata);
}

pub fn lay_out_clip_canvas(
    painter: &mut MediaPainter<'_>,
    canvas: PointRect,
    clip: Option<&ClipCanvas>,
    picture: Option<PointRect>,
) {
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
    let (Some(clip), Some(picture)) = (clip, picture) else { return };

    painter.push_clip(canvas);

    if let Some(drawn) = clip.picture {
        painter.push_item(DrawItem::Picture(PictureMark { rect: picture, picture: drawn, tint: PICTURE_TINT }));
    }

    paint_clip_metadata(painter, picture, clip);

    painter.push_horizontal_line(picture.y - 0.5, picture.x - 1.0, picture.max_x() + 1.0, CLIP_FRAME_EDGE);
    painter.push_horizontal_line(picture.max_y() + 0.5, picture.x - 1.0, picture.max_x() + 1.0, CLIP_FRAME_EDGE);
    painter.push_vertical_line(picture.x - 0.5, picture.y, picture.max_y(), 1.0, CLIP_FRAME_EDGE);
    painter.push_vertical_line(picture.max_x() + 0.5, picture.y, picture.max_y(), 1.0, CLIP_FRAME_EDGE);
    lay_out_clip_overlays(painter, canvas, picture, clip);
    paint_frame_strip(painter, canvas, &clip.frame_strip);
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
