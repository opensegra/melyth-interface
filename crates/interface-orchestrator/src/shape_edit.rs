use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::grease_pencil_edit_action::GreasePencilEditAction;
use melyth_actions::operator_ids::Action;

const HIT_REACH_PIXELS: f32 = 20.0;
const HANDLE_REACH_PIXELS: f32 = 600.0;
const SNAP_SINE: f32 = 0.382_683_43;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeShape {
    Line,
    Polyline,
    Arc,
    Curve,
    Box,
    Circle,
}

impl StrokeShape {
    pub fn of_operator(operator: OperatorId) -> Option<StrokeShape> {
        match operator {
            OperatorId::GREASE_PENCIL_PRIMITIVE_LINE => Some(StrokeShape::Line),
            OperatorId::GREASE_PENCIL_PRIMITIVE_POLYLINE => Some(StrokeShape::Polyline),
            OperatorId::GREASE_PENCIL_PRIMITIVE_ARC => Some(StrokeShape::Arc),
            OperatorId::GREASE_PENCIL_PRIMITIVE_CURVE => Some(StrokeShape::Curve),
            OperatorId::GREASE_PENCIL_PRIMITIVE_BOX => Some(StrokeShape::Box),
            OperatorId::GREASE_PENCIL_PRIMITIVE_CIRCLE => Some(StrokeShape::Circle),
            _ => None,
        }
    }

    fn controls_per_segment(self) -> usize {
        match self {
            StrokeShape::Line | StrokeShape::Polyline => 1,
            StrokeShape::Arc | StrokeShape::Box | StrokeShape::Circle => 2,
            StrokeShape::Curve => 3,
        }
    }

    fn starting_subdivision(self) -> u32 {
        match self {
            StrokeShape::Line | StrokeShape::Polyline => 6,
            StrokeShape::Arc | StrokeShape::Curve => 62,
            StrokeShape::Box => 3,
            StrokeShape::Circle => 94,
        }
    }

    pub fn has_center(self) -> bool {
        matches!(self, StrokeShape::Box | StrokeShape::Circle)
    }

    pub fn extrudes(self) -> bool {
        !self.has_center()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShapeMotion {
    Idle,
    Extruding,
    Grabbing(usize),
    MovingAll,
    Rotating,
    Scaling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeTransform {
    Move,
    Rotate,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlRank {
    Join,
    Handle,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownControl {
    pub pixel: Vec2,
    pub rank: ControlRank,
    pub is_active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeEdit {
    shape: StrokeShape,
    controls: Vec<Vec2>,
    saved_controls: Vec<Vec2>,
    subdivision: u32,
    motion: ShapeMotion,
    start_pixel: Vec2,
    pointer: Vec2,
}

fn sign_of(offset: Vec2) -> Vec2 {
    Vec2::new(1.0f32.copysign(offset.x), 1.0f32.copysign(offset.y))
}

fn snapped_offset(shape: StrokeShape, offset: Vec2) -> Vec2 {
    let length = offset.length();
    if length == 0.0 {
        return offset;
    }

    match shape {
        StrokeShape::Box => sign_of(offset) * offset.abs().max_element(),
        StrokeShape::Circle => sign_of(offset) * length * std::f32::consts::FRAC_1_SQRT_2,
        _ => {
            let along = offset.abs() / length;
            let kept = |share: f32| if share > SNAP_SINE { 1.0 } else { 0.0 };

            sign_of(offset) * Vec2::new(kept(along.x), kept(along.y)).normalize_or_zero() * length
        }
    }
}

impl ShapeEdit {
    pub fn started(shape: StrokeShape, pixel: Vec2) -> ShapeEdit {
        let controls = vec![pixel; shape.controls_per_segment() + 1];

        ShapeEdit {
            shape,
            saved_controls: controls.clone(),
            controls,
            subdivision: shape.starting_subdivision(),
            motion: ShapeMotion::Extruding,
            start_pixel: pixel,
            pointer: pixel,
        }
    }

    pub fn shape(&self) -> StrokeShape {
        self.shape
    }

    pub fn subdivision(&self) -> u32 {
        self.subdivision
    }

    pub fn is_idle(&self) -> bool {
        self.motion == ShapeMotion::Idle
    }

    pub fn has_one_segment(&self) -> bool {
        self.controls.len() == self.shape.controls_per_segment() + 1
    }

    pub fn change_subdivision(&mut self, more: bool) {
        self.subdivision = if more { self.subdivision + 1 } else { self.subdivision.saturating_sub(1) };
    }

    fn center(&self) -> Vec2 {
        if self.shape.has_center() {
            return self.controls[1];
        }

        self.controls.iter().sum::<Vec2>() / self.controls.len() as f32
    }

    fn rank_of(&self, control: usize) -> ControlRank {
        if self.shape.has_center() {
            return if control == 1 { ControlRank::Center } else { ControlRank::Join };
        }

        match control % self.shape.controls_per_segment() {
            0 => ControlRank::Join,
            _ => ControlRank::Handle,
        }
    }

    fn control_at(&self, pixel: Vec2) -> Option<usize> {
        let distance_of = |control: usize| self.controls[control].distance(pixel);
        let touched = (0..self.controls.len()).rev().find(|control| distance_of(*control) < HIT_REACH_PIXELS);

        touched.or_else(|| {
            (0..self.controls.len())
                .filter(|control| self.rank_of(*control) == ControlRank::Handle)
                .filter(|control| distance_of(*control) < HANDLE_REACH_PIXELS)
                .min_by(|first, second| distance_of(*first).total_cmp(&distance_of(*second)))
        })
    }

    fn begin_motion(&mut self, motion: ShapeMotion, pixel: Vec2) {
        self.saved_controls.clone_from(&self.controls);
        self.start_pixel = pixel;
        self.pointer = pixel;
        self.motion = motion;
    }

    fn begin_extrusion(&mut self, pixel: Vec2) {
        let Some(last) = self.controls.last().copied() else { return };

        self.begin_motion(ShapeMotion::Extruding, last);
        self.pointer = pixel;

        let is_unplaced = self.has_one_segment() && self.controls.iter().all(|control| *control == last);

        if !is_unplaced {
            self.controls.extend(std::iter::repeat_n(last, self.shape.controls_per_segment()));
        }

        self.extrude_to(pixel, false, false);
    }

    pub fn press(&mut self, pixel: Vec2) {
        if self.motion != ShapeMotion::Idle {
            return;
        }

        match self.control_at(pixel) {
            Some(1) if self.shape.has_center() => self.begin_motion(ShapeMotion::MovingAll, pixel),
            Some(control) => self.begin_motion(ShapeMotion::Grabbing(control), pixel),
            None if self.shape == StrokeShape::Polyline => self.begin_extrusion(pixel),
            None => self.begin_motion(ShapeMotion::MovingAll, pixel),
        }
    }

    pub fn release(&mut self) {
        self.motion = ShapeMotion::Idle;
    }

    pub fn extrude(&mut self, pixel: Vec2) {
        if self.is_idle() && self.shape.extrudes() {
            self.begin_extrusion(pixel);
        }
    }

    pub fn transform(&mut self, transform: ShapeTransform, pixel: Vec2) {
        if !self.is_idle() {
            return;
        }

        let motion = match transform {
            ShapeTransform::Move => ShapeMotion::MovingAll,
            ShapeTransform::Rotate => ShapeMotion::Rotating,
            ShapeTransform::Scale => ShapeMotion::Scaling,
        };

        self.begin_motion(motion, pixel);
    }

    pub fn step_back(&mut self) -> bool {
        if self.is_idle() {
            return false;
        }

        self.controls.clone_from(&self.saved_controls);
        self.motion = ShapeMotion::Idle;

        true
    }

    pub fn move_to(&mut self, pixel: Vec2, aligned: bool, centered: bool) {
        self.pointer = pixel;

        match self.motion {
            ShapeMotion::Idle => {}
            ShapeMotion::Extruding => self.extrude_to(pixel, aligned, centered),
            ShapeMotion::Grabbing(control) => self.grab_to(control, pixel),
            ShapeMotion::MovingAll => {
                let offset = pixel - self.start_pixel;

                self.place_from_saved(|saved, _| saved + offset);
            }
            ShapeMotion::Rotating => {
                let start = self.start_pixel;

                self.place_from_saved(|saved, center| {
                    let angle = (start - center).angle_to(pixel - center);

                    if angle.is_finite() { center + Vec2::from_angle(angle).rotate(saved - center) } else { saved }
                });
            }
            ShapeMotion::Scaling => {
                let start = self.start_pixel;

                self.place_from_saved(|saved, center| {
                    let scale = pixel.distance(center) / start.distance(center).max(f32::EPSILON);

                    center + (saved - center) * scale
                });
            }
        }
    }

    fn place_from_saved(&mut self, placed: impl Fn(Vec2, Vec2) -> Vec2) {
        self.controls.clone_from(&self.saved_controls);

        let center = self.center();

        for control in &mut self.controls {
            *control = placed(*control, center);
        }
    }

    fn grab_to(&mut self, control: usize, pixel: Vec2) {
        let offset = pixel - self.start_pixel;
        let follows_offset = self.rank_of(control) == ControlRank::Handle;

        self.controls[control] = if follows_offset { self.saved_controls[control] + offset } else { pixel };

        if self.shape.has_center() {
            self.controls[1] = self.controls[0].midpoint(self.controls[2]);
        }
    }

    fn extrude_to(&mut self, pixel: Vec2, aligned: bool, centered: bool) {
        let pulled = pixel - self.start_pixel;
        let offset = if aligned { snapped_offset(self.shape, pulled) } else { pulled };
        let from_center = centered && self.has_one_segment();
        let first = if from_center { self.start_pixel - offset } else { self.start_pixel };
        let last = self.start_pixel + offset;
        let steps = self.shape.controls_per_segment();
        let base = self.controls.len() - 1 - steps;

        for step in 0..=steps {
            self.controls[base + step] = first.lerp(last, step as f32 / steps as f32);
        }
    }

    pub fn shown_controls(&self) -> Vec<ShownControl> {
        let active = match self.motion {
            ShapeMotion::Grabbing(control) => Some(control),
            ShapeMotion::Idle => self.control_at(self.pointer),
            _ => None,
        };

        self.controls
            .iter()
            .enumerate()
            .map(|(control, pixel)| ShownControl {
                pixel: *pixel,
                rank: self.rank_of(control),
                is_active: active == Some(control),
            })
            .collect()
    }

    pub fn action(&self) -> Action {
        let control_points = if self.shape.has_center() { &self.controls[1..] } else { &self.controls[..] };
        let control_points = Some(control_points.iter().map(|control| control.to_array()).collect());
        let subdivision = Some(self.subdivision);

        Action::GreasePencilEdit(match self.shape {
            StrokeShape::Line => GreasePencilEditAction::PrimitiveLine {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
            StrokeShape::Polyline => GreasePencilEditAction::PrimitivePolyline {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
            StrokeShape::Arc => GreasePencilEditAction::PrimitiveArc {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
            StrokeShape::Curve => GreasePencilEditAction::PrimitiveCurve {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
            StrokeShape::Box => GreasePencilEditAction::PrimitiveBox {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
            StrokeShape::Circle => GreasePencilEditAction::PrimitiveCircle {
                subdivision,
                control_points,
                plane_origin_metres: None,
                plane_x_axis: None,
                plane_y_axis: None,
                radius_metres: None,
                opacity: None,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Vec2 = Vec2::new(100.0, 100.0);

    fn dragged(shape: StrokeShape, to: Vec2, aligned: bool, centered: bool) -> ShapeEdit {
        let mut edit = ShapeEdit::started(shape, START);

        edit.move_to(to, aligned, centered);

        edit
    }

    #[test]
    fn a_box_is_dragged_from_corner_to_corner_or_from_its_center() {
        let cornered = dragged(StrokeShape::Box, Vec2::new(300.0, 200.0), false, false);
        let centered = dragged(StrokeShape::Box, Vec2::new(300.0, 200.0), false, true);

        assert_eq!(cornered.controls, [START, Vec2::new(200.0, 150.0), Vec2::new(300.0, 200.0)]);
        assert_eq!(centered.controls, [Vec2::new(-100.0, 0.0), START, Vec2::new(300.0, 200.0)]);
        assert!(matches!(
            cornered.action(),
            Action::GreasePencilEdit(GreasePencilEditAction::PrimitiveBox {
                control_points: Some(points),
                subdivision: Some(3),
                plane_origin_metres: None,
                ..
            }) if points == [[200.0, 150.0], [300.0, 200.0]]
        ));
    }

    #[test]
    fn shift_makes_a_square_and_turns_a_line_in_eighths() {
        let square = dragged(StrokeShape::Box, Vec2::new(300.0, 60.0), true, false);
        let level = dragged(StrokeShape::Line, Vec2::new(200.0, 110.0), true, false);
        let diagonal = dragged(StrokeShape::Line, Vec2::new(200.0, 180.0), true, false);
        let run = diagonal.controls[1] - START;

        assert_eq!(square.controls[2], Vec2::new(300.0, -100.0));
        assert_eq!(level.controls[1].y, START.y);
        assert!((run.x - run.y).abs() < 1e-3);
    }

    #[test]
    fn a_polyline_adds_a_point_at_each_press_and_steps_back_one() {
        let mut edit = ShapeEdit::started(StrokeShape::Polyline, START);

        edit.release();
        edit.press(Vec2::new(200.0, 100.0));
        edit.release();
        assert_eq!(edit.controls.len(), 2, "a click places the first point only");

        edit.press(Vec2::new(200.0, 200.0));
        assert_eq!(edit.controls, [START, Vec2::new(200.0, 100.0), Vec2::new(200.0, 200.0)]);

        assert!(edit.step_back());
        assert_eq!(edit.controls, [START, Vec2::new(200.0, 100.0)]);
        assert!(!edit.step_back(), "an idle edit is cancelled instead");
    }

    #[test]
    fn a_line_extrudes_from_its_end() {
        let mut edit = dragged(StrokeShape::Line, Vec2::new(200.0, 100.0), false, false);

        edit.release();
        edit.extrude(Vec2::new(200.0, 160.0));

        assert_eq!(edit.controls, [START, Vec2::new(200.0, 100.0), Vec2::new(200.0, 160.0)]);
        assert!(!edit.has_one_segment());
    }

    #[test]
    fn grabbing_a_corner_keeps_the_center_between_the_corners() {
        let mut edit = dragged(StrokeShape::Circle, Vec2::new(300.0, 300.0), false, false);

        edit.release();
        edit.press(Vec2::new(300.0, 300.0));
        edit.move_to(Vec2::new(500.0, 300.0), false, false);

        assert_eq!(edit.controls, [START, Vec2::new(300.0, 200.0), Vec2::new(500.0, 300.0)]);
    }

    #[test]
    fn an_arc_handle_is_dragged_from_far_away_by_the_pointers_travel() {
        let mut edit = dragged(StrokeShape::Arc, Vec2::new(300.0, 100.0), false, false);

        edit.release();
        edit.press(Vec2::new(200.0, 400.0));
        edit.move_to(Vec2::new(200.0, 350.0), false, false);

        assert_eq!(edit.controls, [START, Vec2::new(200.0, 50.0), Vec2::new(300.0, 100.0)]);
    }

    #[test]
    fn scaling_and_rotating_keep_the_center() {
        let mut edit = dragged(StrokeShape::Line, Vec2::new(300.0, 100.0), false, false);

        edit.release();
        edit.transform(ShapeTransform::Scale, Vec2::new(300.0, 100.0));
        edit.move_to(Vec2::new(250.0, 100.0), false, false);
        edit.release();
        assert_eq!(edit.controls, [Vec2::new(150.0, 100.0), Vec2::new(250.0, 100.0)]);

        edit.transform(ShapeTransform::Rotate, Vec2::new(250.0, 100.0));
        edit.move_to(Vec2::new(200.0, 150.0), false, false);
        assert!(edit.controls[1].distance(Vec2::new(200.0, 150.0)) < 1e-3);
    }

    #[test]
    fn the_subdivision_never_goes_below_none() {
        let mut edit = ShapeEdit::started(StrokeShape::Box, START);

        for _ in 0..5 {
            edit.change_subdivision(false);
        }

        assert_eq!(edit.subdivision(), 0);
    }
}
