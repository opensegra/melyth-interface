use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_command::{AnimationEditorCommand, DragTarget};

pub const CIRCLE_RADIUS_POINTS: f32 = 25.0;
const DRAG_THRESHOLD_POINTS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxArea {
    Canvas,
    Markers,
    Channels,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasGesture {
    Scrub {
        gesture: u64,
        frame: i64,
    },
    Pan {
        last: RegionPoint,
    },
    Click {
        start: RegionPoint,
        click: AnimationEditorCommand,
    },
    Box {
        area: BoxArea,
        start: RegionPoint,
        current: RegionPoint,
        extend: bool,
        deselect: bool,
        click: Option<AnimationEditorCommand>,
    },
    PendingDrag {
        start: RegionPoint,
        target: DragTarget,
        click: Option<AnimationEditorCommand>,
    },
    Dragging {
        start: RegionPoint,
        target: DragTarget,
        sent: (f32, f32),
    },
    Lasso {
        points: Vec<RegionPoint>,
        deselect: bool,
        click: Option<AnimationEditorCommand>,
    },
    ZoomBox {
        start: RegionPoint,
        current: RegionPoint,
    },
}

impl CanvasGesture {
    pub fn scrubbed_frame(&self) -> Option<i64> {
        match self {
            Self::Scrub { frame, .. } => Some(*frame),
            _ => None,
        }
    }

    pub fn box_rect_in(&self, channels: bool) -> Option<PointRect> {
        let in_channels = matches!(self, Self::Box { area: BoxArea::Channels, .. });

        if in_channels == channels { self.box_rect() } else { None }
    }

    fn box_rect(&self) -> Option<PointRect> {
        let (Self::Box { start, current, .. } | Self::ZoomBox { start, current }) = self else { return None };
        if (current.x - start.x).abs() < DRAG_THRESHOLD_POINTS && (current.y - start.y).abs() < DRAG_THRESHOLD_POINTS {
            return None;
        }

        Some(PointRect::new(
            start.x.min(current.x),
            start.y.min(current.y),
            (current.x - start.x).abs(),
            (current.y - start.y).abs(),
        ))
    }
}

pub fn moved_far(start: RegionPoint, point: RegionPoint) -> bool {
    (point.x - start.x).abs() >= DRAG_THRESHOLD_POINTS || (point.y - start.y).abs() >= DRAG_THRESHOLD_POINTS
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CircleSelect {
    pub centre: Option<RegionPoint>,
    pub painting: bool,
    pub deselect: bool,
}
