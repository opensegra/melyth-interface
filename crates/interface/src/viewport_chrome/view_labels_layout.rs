use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::{info_shadow, rgba_from_hex};
use crate::viewport_chrome::viewport_panels_snapshot::{PanelLabelAnchor, ViewLabel, ViewportPanelsSnapshot};

const OUTLINE: Rgba = rgba_from_hex(0x0000_00ff);
const OUTLINE_OFFSETS: [(f32, f32); 8] =
    [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];
const AUTO_KEY_TEXT: &str = "Auto Keying On";
const AUTO_KEY_RED: Rgba = rgba_from_hex(0xff33_33ff);
const AUTO_KEY_WHITE: Rgba = rgba_from_hex(0xffff_ffff);
const AUTO_KEY_DOT_POINTS: f32 = 10.0;
const AUTO_KEY_TOP_POINTS: f32 = 10.0;
const AUTO_KEY_GAP_POINTS: f32 = 4.0;
const AUTO_KEY_ROW_POINTS: f32 = 16.0;
const NAVIGATION_RESERVE_POINTS: f32 = 90.0;

fn push_run(canvas: &mut ChromeCanvas<'_>, text: &str, origin: RegionPoint, colour: Rgba) {
    canvas.draw.push(DrawItem::Text(TextRun {
        baseline_origin: origin,
        text: text.to_owned(),
        size_points: widget_text_points(),
        colour,
        clip: None,
        style: TextStyle::Plain,
    }));
}

fn baseline_origin_of(canvas: &mut ChromeCanvas<'_>, label: &ViewLabel) -> RegionPoint {
    let width = canvas.atlas.measure_width_points(&label.text, widget_text_points());
    let metrics = canvas.atlas.line_metrics(widget_text_points());

    match label.anchor {
        PanelLabelAnchor::BottomLeft => {
            RegionPoint { x: label.x_points, y: label.y_points - metrics.descent_points.abs() }
        }
        PanelLabelAnchor::Left => RegionPoint {
            x: label.x_points,
            y: label.y_points + 0.5 * (metrics.ascent_points - metrics.descent_points.abs()),
        },
        PanelLabelAnchor::Centre => RegionPoint {
            x: label.x_points - 0.5 * width,
            y: label.y_points + 0.5 * (metrics.ascent_points - metrics.descent_points.abs()),
        },
    }
}

pub fn lay_out_view_labels(canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot, area: PointRect) {
    for label in &panels.labels {
        if !area.contains(RegionPoint { x: label.x_points, y: label.y_points }) {
            continue;
        }

        let origin = baseline_origin_of(canvas, label);

        let outline = if label.outlined { OUTLINE } else { info_shadow() };

        for (sideways, down) in OUTLINE_OFFSETS {
            push_run(canvas, &label.text, RegionPoint { x: origin.x + sideways, y: origin.y + down }, outline);
        }

        push_run(canvas, &label.text, origin, label.colour);
    }
}

pub fn lay_out_auto_keying_warning(
    canvas: &mut ChromeCanvas<'_>,
    panels: &ViewportPanelsSnapshot,
    right: f32,
    top: f32,
) {
    if !panels.auto_keying_warning {
        return;
    }

    let text_width = canvas.measure_text(AUTO_KEY_TEXT).ceil();
    let row_width = text_width + AUTO_KEY_DOT_POINTS + AUTO_KEY_GAP_POINTS;
    let row = PointRect::new(
        right - NAVIGATION_RESERVE_POINTS - row_width,
        top + AUTO_KEY_TOP_POINTS,
        row_width,
        AUTO_KEY_ROW_POINTS,
    );
    let text_x = row.x + AUTO_KEY_DOT_POINTS + AUTO_KEY_GAP_POINTS;
    let dot = PointRect::new(
        row.x,
        row.y + 0.5 * (row.height - AUTO_KEY_DOT_POINTS),
        AUTO_KEY_DOT_POINTS,
        AUTO_KEY_DOT_POINTS,
    );

    canvas.push_fill(dot, 0.5 * AUTO_KEY_DOT_POINTS, RoundedCorners::ALL, AUTO_KEY_RED);
    canvas.push_text(
        AUTO_KEY_TEXT,
        text_x + 1.0,
        PointRect::new(row.x, row.y + 1.0, row.width, row.height),
        info_shadow(),
    );
    canvas.push_text(AUTO_KEY_TEXT, text_x, row, AUTO_KEY_WHITE);
}
