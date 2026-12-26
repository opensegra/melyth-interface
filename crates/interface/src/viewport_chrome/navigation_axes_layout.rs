use crate::hit_path::hit_list::WidgetKind;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas};
use crate::viewport_chrome::chrome_colours::TRANSPARENT;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeDragKind};
use crate::viewport_chrome::view_overlay_layout::{AXIS_GIZMO_OFFSET_POINTS, AXIS_GIZMO_POINTS};
use crate::viewport_chrome::viewport_guides_snapshot::{AxesStyle, ScreenAxisFacts};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

pub const AXES_CONTROL_ID: &str = "viewport.axes";
const BUBBLE_POINTS: f32 = 17.0;
const AXIS_LINE_POINTS: f32 = 2.0;
const ARM_MARGIN_POINTS: f32 = 2.0;
const HIDDEN_AXIS_ALPHA: f32 = 0.3;
const HOVER_FILL: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.15);
const POSITIVE_LABEL: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
const NEGATIVE_LABEL: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const SIMPLE_AXES_MARGIN_POINTS: f32 = 30.0;
const SIMPLE_LABEL_GAP_POINTS: f32 = 4.0;
const BRIGHTNESS_STEPS: f32 = 10.0;
const AXIS_LETTERS: [&str; 3] = ["X", "Y", "Z"];
const AXES_TOOLTIP: &str = "Click: view along this axis\nDrag: rotate the view";

pub fn axis_code(axis: &ScreenAxisFacts) -> usize {
    axis.axis_index * 2 + usize::from(!axis.positive)
}

fn ball_size(panels: &ViewportPanelsSnapshot) -> f32 {
    panels.guides.axes_size_points.unwrap_or(AXIS_GIZMO_POINTS)
}

pub fn axes_ball_rect(panels: &ViewportPanelsSnapshot, right: f32, top: f32) -> Option<PointRect> {
    if panels.guides.axes_style != AxesStyle::Interactive || panels.guides.axes.is_empty() {
        return None;
    }

    let size = ball_size(panels);

    Some(PointRect::new(right - size - AXIS_GIZMO_OFFSET_POINTS, top + AXIS_GIZMO_OFFSET_POINTS, size, size))
}

fn arm_of(rect: PointRect) -> f32 {
    0.5 * (rect.width - BUBBLE_POINTS) - ARM_MARGIN_POINTS
}

fn spot_of(axis: &ScreenAxisFacts, rect: PointRect) -> RegionPoint {
    let arm = arm_of(rect);

    RegionPoint { x: rect.x + 0.5 * rect.width + axis.right * arm, y: rect.y + 0.5 * rect.height - axis.up * arm }
}

pub fn axis_at(panels: &ViewportPanelsSnapshot, rect: PointRect, point: RegionPoint) -> Option<ScreenAxisFacts> {
    panels.guides.axes.iter().rev().copied().find(|axis| {
        let spot = spot_of(axis, rect);

        (point.x - spot.x).hypot(point.y - spot.y) <= 0.5 * BUBBLE_POINTS
    })
}

fn push_centred_label(canvas: &mut ChromeCanvas<'_>, text: &str, centre: RegionPoint, colour: Rgba) {
    let width = canvas.measure_text(text);
    let baseline_y = centre.y + 0.5 * (canvas.ascent_points - canvas.descent_points);

    canvas.draw.push(DrawItem::Text(TextRun {
        baseline_origin: RegionPoint { x: (centre.x - 0.5 * width).round(), y: baseline_y.round() },
        text: text.to_owned(),
        size_points: canvas.theme.text_size_points,
        colour,
        clip: None,
        style: TextStyle::Plain,
    }));
}

fn push_bubble(canvas: &mut ChromeCanvas<'_>, spot: RegionPoint, fill: Rgba, outline: Rgba) {
    let rect = PointRect::new(spot.x - 0.5 * BUBBLE_POINTS, spot.y - 0.5 * BUBBLE_POINTS, BUBBLE_POINTS, BUBBLE_POINTS);

    canvas.draw.push(DrawItem::RoundBox(RoundBox {
        rect,
        radius_points: 0.5 * BUBBLE_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: fill,
        fill_bottom: fill,
        outline,
        emboss: None,
    }));
}

pub fn lay_out_axes_ball(canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot, rect: PointRect) {
    let control_id = AXES_CONTROL_ID.to_owned();
    let widget = crate::layout::widget_identity::widget_id_of(&control_id);
    let centre = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let hovered_axis = canvas.states.hovered_axis;

    if canvas.states.is_lit(widget) || canvas.states.is_pressed(widget) {
        canvas.push_fill(rect, 0.5 * rect.width, RoundedCorners::ALL, HOVER_FILL);
    }

    for axis in &panels.guides.axes {
        let spot = spot_of(axis, rect);
        let letter = AXIS_LETTERS.get(axis.axis_index).copied().unwrap_or_default();

        if axis.positive {
            canvas.draw.push(DrawItem::Line(LineSegment {
                from: centre,
                to: spot,
                width_points: AXIS_LINE_POINTS,
                colour: axis.colour,
            }));
            push_bubble(canvas, spot, axis.colour, TRANSPARENT);
            push_centred_label(canvas, letter, spot, POSITIVE_LABEL);
        } else {
            let faded = Rgba::new(axis.colour.red, axis.colour.green, axis.colour.blue, HIDDEN_AXIS_ALPHA);

            push_bubble(canvas, spot, faded, axis.colour);

            if hovered_axis == Some(axis_code(axis)) {
                push_centred_label(canvas, &format!("-{letter}"), spot, NEGATIVE_LABEL);
            }
        }
    }

    canvas.push_bare_target(ButtonSpec {
        rect,
        control_id,
        kind: WidgetKind::Button,
        tooltip: Some(AXES_TOOLTIP.to_owned()),
        operation: ChromeCommand::Drag { gesture: ChromeDragKind::Orbit }.into(),
    });
}

pub fn lay_out_simple_axes(canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot, bottom: f32, left: f32) {
    let AxesStyle::Simple { length_points, brightness } = panels.guides.axes_style else { return };

    let origin = RegionPoint { x: left + SIMPLE_AXES_MARGIN_POINTS, y: bottom - SIMPLE_AXES_MARGIN_POINTS };
    let alpha = (brightness / BRIGHTNESS_STEPS).clamp(0.0, 1.0);

    for axis in panels.guides.axes.iter().filter(|axis| axis.positive) {
        let tip = RegionPoint { x: origin.x + axis.right * length_points, y: origin.y - axis.up * length_points };
        let colour = Rgba::new(axis.colour.red, axis.colour.green, axis.colour.blue, alpha);
        let label_at = RegionPoint {
            x: tip.x + axis.right * SIMPLE_LABEL_GAP_POINTS,
            y: tip.y - axis.up * SIMPLE_LABEL_GAP_POINTS,
        };

        canvas.draw.push(DrawItem::Line(LineSegment { from: origin, to: tip, width_points: AXIS_LINE_POINTS, colour }));
        push_centred_label(canvas, AXIS_LETTERS.get(axis.axis_index).copied().unwrap_or_default(), label_at, colour);
    }
}
