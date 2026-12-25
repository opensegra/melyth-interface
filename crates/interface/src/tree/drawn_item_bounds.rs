use melyth_interface_draw::draw_list::{DrawItem, TextRun};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const GLYPH_WIDTH_PER_SIZE: f32 = 0.62;
const LINE_HEIGHT_PER_SIZE: f32 = 1.35;
const ANCHOR_INSET_POINTS: f32 = 2.0;

pub fn drawn_bounds(drawn: &DrawItem) -> Option<PointRect> {
    match drawn {
        DrawItem::RoundBox(shape) => Some(shape.rect),
        DrawItem::Icon(mark) => Some(mark.rect),
        DrawItem::Picture(mark) => Some(mark.rect),
        DrawItem::MaskedPicture(masked) => Some(masked.mark.rect),
        DrawItem::HorizontalFade(fade) => Some(fade.rect),
        DrawItem::MenuChevron(chevron) => Some(chevron.button),
        DrawItem::Text(run) => Some(text_bounds(run, 0)),
        DrawItem::StyledText(styled) => Some(text_bounds(&styled.run, styled.quarter_turns)),
        DrawItem::Line(segment) => {
            let half = segment.width_points * 0.5;

            Some(span_of(&[segment.from, segment.to]).inset(-half))
        }
        DrawItem::Polygon(shape) if !shape.points.is_empty() => Some(span_of(&shape.points)),
        DrawItem::Polygon(_) | DrawItem::ClipPush(_) | DrawItem::ClipPop => None,
    }
}

pub fn anchor_of(drawn: &DrawItem) -> Option<RegionPoint> {
    match drawn {
        DrawItem::Text(run) => Some(text_anchor(run)),
        DrawItem::StyledText(styled) => Some(text_anchor(&styled.run)),
        drawn => {
            drawn_bounds(drawn).map(|rect| RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 })
        }
    }
}

fn text_anchor(run: &TextRun) -> RegionPoint {
    RegionPoint { x: run.baseline_origin.x + ANCHOR_INSET_POINTS, y: run.baseline_origin.y - run.size_points * 0.4 }
}

fn text_bounds(run: &TextRun, quarter_turns: u8) -> PointRect {
    let length_points = run.text.chars().count() as f32 * run.size_points * GLYPH_WIDTH_PER_SIZE;
    let line_points = run.size_points * LINE_HEIGHT_PER_SIZE;
    let origin = run.baseline_origin;
    let estimated = match quarter_turns % 2 {
        0 => PointRect::new(origin.x, origin.y - run.size_points, length_points, line_points),
        _ => PointRect::new(origin.x - line_points, origin.y - length_points, 2.0 * line_points, 2.0 * length_points),
    };

    match run.clip {
        Some(clip) => estimated.clipped_to(clip).unwrap_or(PointRect::new(origin.x, origin.y, 0.0, 0.0)),
        None => estimated,
    }
}

fn span_of(points: &[RegionPoint]) -> PointRect {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);

    for point in points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }

    PointRect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}
