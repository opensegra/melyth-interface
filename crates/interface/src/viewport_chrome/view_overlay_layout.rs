use crate::hit_path::hit_list::WidgetKind;
use crate::layout::widget_identity::widget_id_of;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas, ICON_POINTS};
use crate::viewport_chrome::chrome_colours::{
    NAVIGATION_BACK, NAVIGATION_LIT, NAVIGATION_PRESSED, icon_tint, info_shadow, info_text,
};
use crate::viewport_chrome::chrome_command::ChromeDragKind;
use crate::viewport_chrome::chrome_command::{ChromeCommand, NavigationCommand};
use crate::viewport_chrome::header_layout::navigation_tooltip;
use crate::viewport_chrome::outlined_text::push_outlined_text;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_foundation::interface_draw_list::rgba::Rgba;

const INFO_OFFSET_POINTS: f32 = 10.0;
const INFO_LINE_GAP_POINTS: f32 = 3.0;
const INFO_BLOCK_GAP_POINTS: f32 = 8.0;
const INFO_COLUMN_GAP_POINTS: f32 = 16.0;
const INFO_ALARM: Rgba = crate::viewport_chrome::chrome_colours::rgba_from_hex(0xff45_3aff);
pub const AXIS_GIZMO_POINTS: f32 = 80.0;
pub const AXIS_GIZMO_OFFSET_POINTS: f32 = 10.0;
const NAVIGATION_BUTTON_POINTS: f32 = 28.0;
const NAVIGATION_BUTTON_MARGIN_POINTS: f32 = 2.0;
const NAVIGATION_COLUMN_FACTOR: f32 = 0.75;
const NAVIGATION_FIRST_FACTOR: f32 = 2.2;

pub fn lay_out_view_info(canvas: &mut ChromeCanvas<'_>, snapshot: &ViewportChromeSnapshot, left: f32, top: f32) {
    let panels = &snapshot.panels;
    let playback_rate = panels.guides.playback_rate.as_ref();
    if snapshot.view_info_lines.is_empty()
        && panels.timing_rows.is_empty()
        && panels.statistic_rows.is_empty()
        && playback_rate.is_none()
    {
        return;
    }

    let x = (left + INFO_OFFSET_POINTS).round();
    let line_height = canvas.ascent_points + canvas.descent_points + INFO_LINE_GAP_POINTS;
    let mut baseline_y = (top + INFO_OFFSET_POINTS + canvas.ascent_points).round();

    if let Some(rate) = playback_rate {
        let colour = if rate.falls_behind { INFO_ALARM } else { info_text() };

        push_shadowed(canvas, &rate.text, RegionPoint { x, y: baseline_y }, colour);
        baseline_y += line_height.round();
    }

    for line in &snapshot.view_info_lines {
        push_shadowed(canvas, line, RegionPoint { x, y: baseline_y }, info_text());
        baseline_y += line_height.round();
    }

    for rows in [&panels.timing_rows, &panels.statistic_rows] {
        if rows.is_empty() {
            continue;
        }

        baseline_y += INFO_BLOCK_GAP_POINTS;

        let label_width = rows.iter().map(|row| canvas.measure_text(&row.label).ceil()).fold(0.0, f32::max);

        for row in rows.iter() {
            let value_colour = if row.alarming { INFO_ALARM } else { info_text() };

            push_shadowed(canvas, &row.label, RegionPoint { x, y: baseline_y }, info_text());
            push_shadowed(
                canvas,
                &row.value,
                RegionPoint { x: x + label_width + INFO_COLUMN_GAP_POINTS, y: baseline_y },
                value_colour,
            );
            baseline_y += line_height.round();
        }
    }
}

fn push_shadowed(canvas: &mut ChromeCanvas<'_>, text: &str, origin: RegionPoint, colour: Rgba) {
    let size_points = canvas.theme.text_size_points;

    push_outlined_text(&mut canvas.draw, text, origin, size_points, colour, info_shadow());
}

pub fn navigation_commands_of(snapshot: &ViewportChromeSnapshot) -> Vec<NavigationCommand> {
    let mut commands = vec![NavigationCommand::Zoom, NavigationCommand::Pan, NavigationCommand::CameraView];

    if snapshot.through_camera {
        commands.push(NavigationCommand::CameraLock);
    } else {
        commands.push(NavigationCommand::Projection);
    }

    commands
}

fn navigation_icon_of(navigation: NavigationCommand, snapshot: &ViewportChromeSnapshot) -> &'static str {
    match navigation {
        NavigationCommand::Zoom => "VIEW_ZOOM",
        NavigationCommand::Pan => "VIEW_PAN",
        NavigationCommand::CameraView if snapshot.through_camera => "VIEW_CAMERA",
        NavigationCommand::CameraView => "VIEW_CAMERA_UNSELECTED",
        NavigationCommand::Projection if snapshot.orthographic => "VIEW_ORTHO",
        NavigationCommand::Projection => "VIEW_PERSPECTIVE",
        NavigationCommand::CameraLock if snapshot.camera_locked => "VIEW_LOCKED",
        NavigationCommand::CameraLock => "VIEW_UNLOCKED",
    }
}

pub fn lay_out_navigation(
    canvas: &mut ChromeCanvas<'_>,
    snapshot: &ViewportChromeSnapshot,
    right: f32,
    top: f32,
    bottom: f32,
) {
    if !snapshot.navigation_shown {
        return;
    }

    let axis_offset = AXIS_GIZMO_OFFSET_POINTS + 0.5 * AXIS_GIZMO_POINTS;
    let step = NAVIGATION_BUTTON_POINTS + NAVIGATION_BUTTON_MARGIN_POINTS;
    let centre_x = (right - step * NAVIGATION_COLUMN_FACTOR).round();
    let mut centre_y = (top + axis_offset * NAVIGATION_FIRST_FACTOR).round();

    for navigation in navigation_commands_of(snapshot) {
        let rect = PointRect::new(
            centre_x - 0.5 * NAVIGATION_BUTTON_POINTS,
            centre_y - 0.5 * NAVIGATION_BUTTON_POINTS,
            NAVIGATION_BUTTON_POINTS,
            NAVIGATION_BUTTON_POINTS,
        );
        if rect.max_y() > bottom || rect.x < 0.0 {
            return;
        }

        push_navigation_button(canvas, snapshot, navigation, rect);
        centre_y += step;
    }
}

fn push_navigation_button(
    canvas: &mut ChromeCanvas<'_>,
    snapshot: &ViewportChromeSnapshot,
    navigation: NavigationCommand,
    rect: PointRect,
) {
    let control_id = format!("viewport.navigate.{}", navigation.operator_id());
    let widget = widget_id_of(&control_id);
    let fill = if canvas.states.is_pressed(widget) {
        NAVIGATION_PRESSED
    } else if canvas.states.is_lit(widget) {
        NAVIGATION_LIT
    } else {
        NAVIGATION_BACK
    };
    let operation = if navigation.navigates_by_drag() {
        ChromeCommand::Drag { gesture: ChromeDragKind::Navigate { navigation } }
    } else {
        ChromeCommand::Navigate { navigation }
    };

    canvas.push_fill(rect, 0.5 * rect.width, RoundedCorners::ALL, fill);
    canvas.push_centred_icon(rect, ICON_POINTS, navigation_icon_of(navigation, snapshot), icon_tint());
    canvas.push_bare_target(ButtonSpec {
        rect,
        control_id,
        kind: WidgetKind::Button,
        tooltip: Some(navigation_tooltip(navigation).to_owned()),
        operation: operation.into(),
    });
}
