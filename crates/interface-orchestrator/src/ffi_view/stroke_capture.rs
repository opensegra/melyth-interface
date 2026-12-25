use glam::Vec2;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_action_values::stroke_points::StrokePoint;
use melyth_actions::actions_physics::curves_sculpt_action::{CurvesSculptAction, CurvesStrokeMode};
use melyth_actions::grease_pencil_edit_action::GreasePencilEditAction;
use melyth_actions::grease_pencil_paint_action::{BrushToggle, GreasePencilPaintAction, StrokeMode};
use melyth_actions::node_operations::curve_tools::{CurvesPenEvent, CurvesPenOptions};
use melyth_actions::operator_ids::Action;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrokeCaptureKind {
    Draw,
    Sculpt,
    Vertex,
    Weight,
    EraseLasso,
    Trim,
    Pen { options: CurvesPenOptions },
    Gradient,
    CurvesSculpt,
}

impl StrokeCaptureKind {
    pub fn mode(self) -> ObjectMode {
        match self {
            StrokeCaptureKind::Draw | StrokeCaptureKind::EraseLasso | StrokeCaptureKind::Trim => {
                ObjectMode::PaintGreasePencil
            }
            StrokeCaptureKind::Sculpt => ObjectMode::SculptGreasePencil,
            StrokeCaptureKind::Vertex => ObjectMode::VertexGreasePencil,
            StrokeCaptureKind::Weight => ObjectMode::WeightGreasePencil,
            StrokeCaptureKind::Pen { .. } | StrokeCaptureKind::Gradient => ObjectMode::Edit,
            StrokeCaptureKind::CurvesSculpt => ObjectMode::SculptCurves,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StrokeCapture {
    pub kind: StrokeCaptureKind,
    pub mode: StrokeMode,
    pub brush_toggle: BrushToggle,
    pub points: Vec<StrokePoint>,
}

impl StrokeCapture {
    pub fn finished_action(self) -> Action {
        let StrokeCapture { kind, mode, brush_toggle, points: stroke } = self;
        let (width, height, look, orthographic, frame) = (None, None, None, None, None);
        let paint = match kind {
            StrokeCaptureKind::Draw => GreasePencilPaintAction::BrushStroke {
                stroke,
                mode: Some(mode),
                brush_toggle: Some(brush_toggle),
                width,
                height,
                look,
                orthographic,
                frame,
            },
            StrokeCaptureKind::Sculpt => GreasePencilPaintAction::SculptPaint {
                stroke,
                mode: Some(mode),
                brush_toggle: Some(brush_toggle),
                width,
                height,
                look,
                orthographic,
                frame,
            },
            StrokeCaptureKind::Vertex => GreasePencilPaintAction::VertexBrushStroke {
                stroke,
                mode: Some(mode),
                width,
                height,
                look,
                orthographic,
                frame,
            },
            StrokeCaptureKind::Weight => GreasePencilPaintAction::WeightBrushStroke {
                stroke,
                mode: Some(mode),
                width,
                height,
                look,
                orthographic,
                frame,
            },
            StrokeCaptureKind::EraseLasso => {
                GreasePencilPaintAction::EraseLasso { path: stroke, width, height, look, orthographic, frame }
            }
            StrokeCaptureKind::Trim => {
                GreasePencilPaintAction::StrokeTrim { path: stroke, width, height, look, orthographic, frame }
            }
            StrokeCaptureKind::Pen { options } => return pen_action(options, &stroke),
            StrokeCaptureKind::Gradient => return gradient_action(&stroke),
            StrokeCaptureKind::CurvesSculpt => return curves_action(stroke, mode, brush_toggle),
        };

        Action::GreasePencilPaint(paint)
    }
}

fn curves_action(stroke: Vec<StrokePoint>, mode: StrokeMode, brush_toggle: BrushToggle) -> Action {
    let mode = match (brush_toggle, mode) {
        (BrushToggle::Smooth, _) | (_, StrokeMode::Smooth) => CurvesStrokeMode::Smooth,
        (_, StrokeMode::Invert) => CurvesStrokeMode::Invert,
        (_, StrokeMode::Normal) => CurvesStrokeMode::Normal,
    };

    Action::CurvesSculpt(CurvesSculptAction::BrushStroke { stroke, mode: Some(mode), view: None })
}

fn pen_action(options: CurvesPenOptions, stroke: &[StrokePoint]) -> Action {
    let mut events: Vec<CurvesPenEvent> = Vec::with_capacity(stroke.len() + 1);

    if let Some(first) = stroke.first() {
        events.push(CurvesPenEvent::Press { x: first.x, y: first.y });
    }

    events.extend(stroke.iter().skip(1).map(|point| CurvesPenEvent::Move { x: point.x, y: point.y }));

    if let Some(last) = stroke.last() {
        events.push(CurvesPenEvent::Release { x: last.x, y: last.y });
    }

    Action::GreasePencilEdit(GreasePencilEditAction::Pen {
        events,
        options,
        width: None,
        height: None,
        look: None,
        orthographic: None,
        frame: None,
        pixels_per_point: None,
        curve_handles: None,
    })
}

fn gradient_action(stroke: &[StrokePoint]) -> Action {
    let (start, end) = match (stroke.first(), stroke.last()) {
        (Some(first), Some(last)) => ((first.x, first.y), (last.x, last.y)),
        _ => ((0.0, 0.0), (0.0, 0.0)),
    };

    Action::GreasePencilEdit(GreasePencilEditAction::TextureGradient {
        xstart: start.0 as i32,
        ystart: start.1 as i32,
        xend: end.0 as i32,
        yend: end.1 as i32,
        width: None,
        height: None,
        look: None,
        orthographic: None,
        frame: None,
    })
}

pub fn stroke_point(pixel: Vec2) -> StrokePoint {
    StrokePoint { x: pixel.x, y: pixel.y, pressure: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_capture_strokes_with_its_brush_mode_and_toggle_through_every_point() {
        let capture = StrokeCapture {
            kind: StrokeCaptureKind::Sculpt,
            mode: StrokeMode::Invert,
            brush_toggle: BrushToggle::Smooth,
            points: vec![stroke_point(Vec2::new(10.0, 20.0)), stroke_point(Vec2::new(30.0, 40.0))],
        };
        let Action::GreasePencilPaint(GreasePencilPaintAction::SculptPaint { stroke, mode, brush_toggle, .. }) =
            capture.finished_action()
        else {
            panic!("a sculpt capture finishes as a sculpt stroke");
        };

        assert_eq!(stroke.len(), 2);
        assert_eq!(mode, Some(StrokeMode::Invert));
        assert_eq!(brush_toggle, Some(BrushToggle::Smooth));
    }

    #[test]
    fn a_curves_stroke_smooths_with_shift_and_inverts_with_control() {
        for (mode, brush_toggle, expected) in [
            (StrokeMode::Normal, BrushToggle::None, CurvesStrokeMode::Normal),
            (StrokeMode::Invert, BrushToggle::None, CurvesStrokeMode::Invert),
            (StrokeMode::Normal, BrushToggle::Smooth, CurvesStrokeMode::Smooth),
        ] {
            let points = vec![stroke_point(Vec2::ZERO), stroke_point(Vec2::ONE)];
            let capture = StrokeCapture { kind: StrokeCaptureKind::CurvesSculpt, mode, brush_toggle, points };

            assert!(matches!(
                capture.finished_action(),
                Action::CurvesSculpt(CurvesSculptAction::BrushStroke { stroke, mode: Some(found), view: None })
                    if found == expected && stroke.len() == 2
            ));
        }

        assert_eq!(StrokeCaptureKind::CurvesSculpt.mode(), ObjectMode::SculptCurves);
    }

    #[test]
    fn a_lasso_capture_finishes_as_its_path_in_draw_mode() {
        let lasso = StrokeCapture {
            kind: StrokeCaptureKind::EraseLasso,
            mode: StrokeMode::Normal,
            brush_toggle: BrushToggle::None,
            points: vec![stroke_point(Vec2::ZERO), stroke_point(Vec2::ONE), stroke_point(Vec2::X)],
        };

        assert_eq!(StrokeCaptureKind::Trim.mode(), ObjectMode::PaintGreasePencil);
        assert!(matches!(
            lasso.finished_action(),
            Action::GreasePencilPaint(GreasePencilPaintAction::EraseLasso { path, .. }) if path.len() == 3
        ));
    }

    #[test]
    fn a_pen_drag_presses_moves_and_releases_where_the_pointer_went_and_a_gradient_spans_the_drag() {
        let points = vec![
            stroke_point(Vec2::new(10.0, 20.0)),
            stroke_point(Vec2::new(14.0, 26.0)),
            stroke_point(Vec2::new(40.0, 60.0)),
        ];
        let options = CurvesPenOptions::on_press(Default::default(), 0.01);
        let pen = StrokeCapture {
            kind: StrokeCaptureKind::Pen { options },
            mode: StrokeMode::Normal,
            brush_toggle: BrushToggle::None,
            points: points.clone(),
        };
        let Action::GreasePencilEdit(GreasePencilEditAction::Pen { events, options: carried, .. }) =
            pen.finished_action()
        else {
            panic!("a pen capture finishes as grease_pencil.pen");
        };

        assert_eq!(carried, options);
        assert_eq!(
            events,
            vec![
                CurvesPenEvent::Press { x: 10.0, y: 20.0 },
                CurvesPenEvent::Move { x: 14.0, y: 26.0 },
                CurvesPenEvent::Move { x: 40.0, y: 60.0 },
                CurvesPenEvent::Release { x: 40.0, y: 60.0 },
            ]
        );

        let gradient = StrokeCapture {
            kind: StrokeCaptureKind::Gradient,
            mode: StrokeMode::Normal,
            brush_toggle: BrushToggle::None,
            points,
        };

        assert!(matches!(
            gradient.finished_action(),
            Action::GreasePencilEdit(GreasePencilEditAction::TextureGradient {
                xstart: 10,
                ystart: 20,
                xend: 40,
                yend: 60,
                ..
            })
        ));
        assert_eq!(StrokeCaptureKind::Gradient.mode(), ObjectMode::Edit);
    }
}
