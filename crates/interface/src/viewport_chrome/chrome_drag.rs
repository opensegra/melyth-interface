use crate::hit_path::region_event::{KeyModifiers, RegionCommand};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_command::ChromeDragKind;
use crate::viewport_chrome::chrome_command::{ChromeCommand, GesturePhase, NavigationCommand};
use crate::viewport_chrome::chrome_layout::ChromeLayout;
use crate::viewport_chrome::navigation_axes_layout::{axis_at, axis_code};
use crate::viewport_chrome::setting_path::SettingChange;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

pub const QUAD_CENTRE_PATH: &str = "view.quad_view.centre";
const CLICK_DISTANCE_POINTS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromeDrag {
    pub kind: ChromeDragKind,
    pub start: RegionPoint,
    pub moved: bool,
    pub area: Option<PointRect>,
}

fn orbit_command(phase: GesturePhase, point: RegionPoint) -> RegionCommand {
    RegionCommand::RunOperator {
        operation: ChromeCommand::OrbitView { phase, x_points: point.x, y_points: point.y }.into(),
    }
}

fn pose_frame_command(phase: GesturePhase, point: RegionPoint) -> RegionCommand {
    RegionCommand::RunOperator {
        operation: ChromeCommand::DrawPoseFrame { phase, x_points: point.x, y_points: point.y }.into(),
    }
}

fn tool_stroke_command(phase: GesturePhase, point: RegionPoint, held_shift: bool) -> RegionCommand {
    RegionCommand::RunOperator {
        operation: ChromeCommand::DrawToolStroke { phase, x_points: point.x, y_points: point.y, held_shift }.into(),
    }
}

fn navigation_drag_command(navigation: NavigationCommand, phase: GesturePhase, point: RegionPoint) -> RegionCommand {
    RegionCommand::RunOperator {
        operation: ChromeCommand::DragNavigation { navigation, phase, x_points: point.x, y_points: point.y }.into(),
    }
}

pub fn begin_drag(
    kind: ChromeDragKind,
    point: RegionPoint,
    layout: Option<&ChromeLayout>,
) -> (ChromeDrag, Vec<RegionCommand>) {
    let area = layout.and_then(|layout| match kind {
        ChromeDragKind::Orbit => layout.axes_rect,
        ChromeDragKind::QuadCentre => layout.quad_area,
        ChromeDragKind::DrawPoseFrame | ChromeDragKind::DrawToolStroke | ChromeDragKind::Navigate { .. } => None,
    });
    let drag = ChromeDrag { kind, start: point, moved: false, area };
    let commands = match kind {
        ChromeDragKind::Orbit => vec![orbit_command(GesturePhase::Begin, point)],
        ChromeDragKind::QuadCentre => Vec::new(),
        ChromeDragKind::DrawPoseFrame => vec![pose_frame_command(GesturePhase::Begin, point)],
        ChromeDragKind::DrawToolStroke => vec![tool_stroke_command(GesturePhase::Begin, point, false)],
        ChromeDragKind::Navigate { navigation } => {
            vec![navigation_drag_command(navigation, GesturePhase::Begin, point)]
        }
    };

    (drag, commands)
}

pub fn continue_drag(drag: &mut ChromeDrag, point: RegionPoint, modifiers: KeyModifiers) -> Vec<RegionCommand> {
    if (point.x - drag.start.x).hypot(point.y - drag.start.y) >= CLICK_DISTANCE_POINTS {
        drag.moved = true;
    }

    match drag.kind {
        ChromeDragKind::Orbit => vec![orbit_command(GesturePhase::Move, point)],
        ChromeDragKind::DrawPoseFrame => vec![pose_frame_command(GesturePhase::Move, point)],
        ChromeDragKind::DrawToolStroke => vec![tool_stroke_command(GesturePhase::Move, point, modifiers.shift)],
        ChromeDragKind::Navigate { navigation } => vec![navigation_drag_command(navigation, GesturePhase::Move, point)],
        ChromeDragKind::QuadCentre => {
            let Some(area) = drag.area else { return Vec::new() };
            if area.width <= 0.0 || area.height <= 0.0 {
                return Vec::new();
            }

            let width_share = f64::from((point.x - area.x) / area.width);
            let height_share_from_bottom = f64::from(1.0 - (point.y - area.y) / area.height);
            let snaps = if modifiers.control { 1.0 } else { 0.0 };
            let change = SettingChange::new(
                QUAD_CENTRE_PATH,
                ShownValue::Reals(vec![width_share, height_share_from_bottom, snaps]),
            );

            vec![RegionCommand::RunOperator { operation: change.into() }]
        }
    }
}

pub fn finish_drag(drag: ChromeDrag, point: RegionPoint, snapshot: &ViewportChromeSnapshot) -> Vec<RegionCommand> {
    if let ChromeDragKind::Navigate { navigation } = drag.kind {
        let mut commands = vec![navigation_drag_command(navigation, GesturePhase::End, point)];

        if !drag.moved && navigation == NavigationCommand::Zoom {
            commands.push(RegionCommand::RunOperator { operation: ChromeCommand::Navigate { navigation }.into() });
        }

        return commands;
    }
    if drag.kind == ChromeDragKind::DrawPoseFrame {
        let mut commands = vec![pose_frame_command(GesturePhase::End, point)];

        if !drag.moved {
            commands.push(RegionCommand::RunOperator {
                operation: ChromeCommand::FlipPoseJointAt { x_points: point.x, y_points: point.y }.into(),
            });
        }

        return commands;
    }
    if drag.kind == ChromeDragKind::DrawToolStroke {
        return vec![tool_stroke_command(GesturePhase::End, point, false)];
    }
    if drag.kind != ChromeDragKind::Orbit {
        return Vec::new();
    }

    let mut commands = vec![orbit_command(GesturePhase::End, point)];
    let clicked = drag.area.filter(|_| !drag.moved).and_then(|rect| axis_at(&snapshot.panels, rect, point));

    if let Some(axis) = clicked {
        commands.push(RegionCommand::RunOperator {
            operation: ChromeCommand::LookAlong { axis_index: axis.axis_index, positive: axis.positive }.into(),
        });
    }

    commands
}

pub fn hovered_axis_at(
    layout: Option<&ChromeLayout>,
    snapshot: &ViewportChromeSnapshot,
    point: RegionPoint,
) -> Option<usize> {
    let rect = layout?.axes_rect.filter(|rect| rect.contains(point))?;

    axis_at(&snapshot.panels, rect, point).map(|axis| axis_code(&axis))
}
