use glam::Vec2;
use melyth_action_values::grease_pencil::annotation::{AnnotationOwnerKind, AnnotationSpace, ArrowEnd};
use melyth_actions::annotation_action::{AnnotateMode, AnnotationAction};
use melyth_actions::operator_ids::Action;

const ERASER_RADIUS_STEP_PIXELS: f32 = 5.0;
const SMALLEST_ERASER_RADIUS_PIXELS: f32 = 1.0;

pub const STANDARD_ERASER_RADIUS_PIXELS: f32 = 25.0;
pub const LARGEST_ERASER_RADIUS_PIXELS: f32 = 500.0;
pub const STANDARD_AXIS_STEP_PIXELS: f32 = 1.0;
pub const STANDARD_STEP_PIXELS: f32 = 2.0;
pub const STANDARD_STABILIZER_RADIUS_PIXELS: f32 = 35.0;
pub const STANDARD_STABILIZER_FACTOR: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnotateOptions {
    pub stabilizes: bool,
    pub stabilizer_radius_pixels: f32,
    pub stabilizer_factor: f32,
    pub arrows: [ArrowEnd; 2],
    pub eraser_radius_pixels: f32,
    pub axis_step_pixels: f32,
    pub step_pixels: f32,
}

impl Default for AnnotateOptions {
    fn default() -> Self {
        Self {
            stabilizes: false,
            stabilizer_radius_pixels: STANDARD_STABILIZER_RADIUS_PIXELS,
            stabilizer_factor: STANDARD_STABILIZER_FACTOR,
            arrows: [ArrowEnd::None; 2],
            eraser_radius_pixels: STANDARD_ERASER_RADIUS_PIXELS,
            axis_step_pixels: STANDARD_AXIS_STEP_PIXELS,
            step_pixels: STANDARD_STEP_PIXELS,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnnotateKeys {
    pub flips_stabilizer: bool,
    pub keeps_axis: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnnotateTarget {
    pub owner: Option<AnnotationOwnerKind>,
    pub owner_id: Option<u64>,
    pub space: Option<AnnotationSpace>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeptAxis {
    Across,
    Up,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnnotationGesture {
    mode: AnnotateMode,
    options: AnnotateOptions,
    points: Vec<Vec2>,
    pointer: Vec2,
    kept_axis: Option<KeptAxis>,
}

impl AnnotationGesture {
    pub fn started(mode: AnnotateMode, options: AnnotateOptions, pixel: Vec2) -> Self {
        Self { mode, options, points: vec![pixel], pointer: pixel, kept_axis: None }
    }

    pub fn mode(&self) -> AnnotateMode {
        self.mode
    }

    pub fn is_polygon(&self) -> bool {
        self.mode == AnnotateMode::DrawPoly
    }

    pub fn erases(&self) -> bool {
        self.mode == AnnotateMode::Eraser
    }

    pub fn pointer(&self) -> Vec2 {
        self.pointer
    }

    pub fn eraser_radius_pixels(&self) -> f32 {
        self.options.eraser_radius_pixels
    }

    pub fn change_eraser_radius(&mut self, grows: bool) {
        let step = if grows { ERASER_RADIUS_STEP_PIXELS } else { -ERASER_RADIUS_STEP_PIXELS };

        self.options.eraser_radius_pixels = (self.options.eraser_radius_pixels + step)
            .clamp(SMALLEST_ERASER_RADIUS_PIXELS, LARGEST_ERASER_RADIUS_PIXELS);
    }

    fn anchor(&self) -> Vec2 {
        self.points.last().copied().unwrap_or(self.pointer)
    }

    fn axis_kept_to(&mut self, pixel: Vec2, keeps_axis: bool) -> Vec2 {
        if self.erases() || !keeps_axis {
            self.kept_axis = None;

            return pixel;
        }

        let anchor = self.anchor();
        let travelled = (pixel - anchor).abs();

        if self.kept_axis.is_none() && travelled != Vec2::ZERO {
            self.kept_axis = Some(if travelled.x >= travelled.y { KeptAxis::Across } else { KeptAxis::Up });
        }

        match self.kept_axis {
            Some(KeptAxis::Across) => Vec2::new(pixel.x, anchor.y),
            Some(KeptAxis::Up) => Vec2::new(anchor.x, pixel.y),
            None => pixel,
        }
    }

    fn stabilized(&self, pixel: Vec2) -> Option<Vec2> {
        let anchor = self.anchor();

        (pixel.distance(anchor) > self.options.stabilizer_radius_pixels)
            .then(|| pixel.lerp(anchor, self.options.stabilizer_factor))
    }

    fn has_moved_enough(&self, pixel: Vec2) -> bool {
        let travelled = (pixel - self.anchor()).abs();
        let both_axes = travelled.x > self.options.axis_step_pixels && travelled.y > self.options.axis_step_pixels;

        both_axes || travelled.length() > self.options.step_pixels
    }

    pub fn move_to(&mut self, pixel: Vec2, keys: AnnotateKeys) {
        let pixel = self.axis_kept_to(pixel, keys.keeps_axis);

        self.pointer = pixel;

        let stabilizes = self.mode == AnnotateMode::Draw && self.options.stabilizes != keys.flips_stabilizer;
        let added = match self.mode {
            AnnotateMode::DrawStraight | AnnotateMode::DrawPoly => None,
            AnnotateMode::Draw if stabilizes => self.stabilized(pixel),
            AnnotateMode::Draw | AnnotateMode::Eraser => self.has_moved_enough(pixel).then_some(pixel),
        };

        self.points.extend(added);
    }

    pub fn add_corner(&mut self) {
        if self.is_polygon() && self.points.last() != Some(&self.pointer) {
            self.points.push(self.pointer);
            self.kept_axis = None;
        }
    }

    pub fn shown_points(&self) -> Vec<Vec2> {
        let mut shown = self.points.clone();

        if shown.last() != Some(&self.pointer) {
            shown.push(self.pointer);
        }

        shown
    }

    fn finished_points(&self) -> Option<Vec<Vec2>> {
        let finished = match self.mode {
            AnnotateMode::DrawStraight => vec![*self.points.first()?, self.pointer],
            AnnotateMode::DrawPoly | AnnotateMode::Draw | AnnotateMode::Eraser => self.points.clone(),
        };
        let needs_two = matches!(self.mode, AnnotateMode::DrawStraight | AnnotateMode::DrawPoly);
        let has_length = finished.first() != finished.last() || finished.len() > 2;

        (!needs_two || has_length).then_some(finished)
    }

    pub fn finished_action(
        &self,
        target: AnnotateTarget,
        eraser_radius: f32,
        placed: impl Fn(Vec2) -> [f32; 2],
    ) -> Option<Action> {
        let points = self
            .finished_points()?
            .into_iter()
            .map(|pixel| {
                let [across, up] = placed(pixel);

                [across, up, 0.0]
            })
            .collect();
        let arrows = (self.mode == AnnotateMode::DrawStraight).then_some(self.options.arrows);

        Some(Action::Annotation(AnnotationAction::Annotate {
            owner: target.owner,
            owner_id: target.owner_id,
            mode: Some(self.mode),
            points: Some(points),
            space: target.space,
            use_stabilizer: None,
            stabilizer_radius: None,
            stabilizer_factor: None,
            arrowstyle_start: arrows.map(|[start, _]| start),
            arrowstyle_end: arrows.map(|[_, end]| end),
            eraser_radius_metres: self.erases().then_some(eraser_radius),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: AnnotateKeys = AnnotateKeys { flips_stabilizer: false, keeps_axis: false };
    const ON_AXIS: AnnotateKeys = AnnotateKeys { flips_stabilizer: false, keeps_axis: true };

    fn began(mode: AnnotateMode) -> AnnotationGesture {
        AnnotationGesture::started(mode, AnnotateOptions::default(), Vec2::ZERO)
    }

    fn sent_points(gesture: &AnnotationGesture) -> Option<Vec<[f32; 3]>> {
        let action = gesture.finished_action(AnnotateTarget::default(), 1.0, |pixel| pixel.to_array())?;
        let Action::Annotation(AnnotationAction::Annotate { points, .. }) = action else { return None };

        points
    }

    #[test]
    fn a_freehand_stroke_skips_steps_that_are_too_small() {
        let mut gesture = began(AnnotateMode::Draw);

        for x in [0.5, 1.5, 3.0, 3.5, 9.0] {
            gesture.move_to(Vec2::new(x, 0.0), FREE);
        }

        assert_eq!(sent_points(&gesture), Some(vec![[0.0; 3], [3.0, 0.0, 0.0], [9.0, 0.0, 0.0]]));
    }

    #[test]
    fn a_stabilized_stroke_waits_for_the_radius_and_trails_the_pointer() {
        let mut gesture = began(AnnotateMode::Draw);
        let held = AnnotateKeys { flips_stabilizer: true, keeps_axis: false };

        gesture.move_to(Vec2::new(30.0, 0.0), held);
        assert_eq!(gesture.points.len(), 1);

        gesture.move_to(Vec2::new(40.0, 0.0), held);
        assert_eq!(gesture.points, [Vec2::ZERO, Vec2::new(10.0, 0.0)]);
    }

    #[test]
    fn a_line_keeps_the_axis_it_first_moved_along() {
        let mut gesture = began(AnnotateMode::DrawStraight);

        gesture.move_to(Vec2::new(10.0, 4.0), ON_AXIS);
        gesture.move_to(Vec2::new(12.0, 40.0), ON_AXIS);

        assert_eq!(sent_points(&gesture), Some(vec![[0.0; 3], [12.0, 0.0, 0.0]]));
        assert_eq!(sent_points(&began(AnnotateMode::DrawStraight)), None);
    }

    #[test]
    fn a_polygon_sends_its_corners_and_not_the_pointer() {
        let mut gesture = began(AnnotateMode::DrawPoly);

        assert_eq!(sent_points(&gesture), None);

        gesture.move_to(Vec2::new(10.0, 0.0), FREE);
        gesture.add_corner();
        gesture.add_corner();
        gesture.move_to(Vec2::new(10.0, 10.0), FREE);

        assert_eq!(sent_points(&gesture), Some(vec![[0.0; 3], [10.0, 0.0, 0.0]]));
        assert_eq!(gesture.shown_points().len(), 3);
    }

    #[test]
    fn the_wheel_changes_the_eraser_in_steps_and_never_to_nothing() {
        let mut gesture = began(AnnotateMode::Eraser);

        gesture.change_eraser_radius(true);
        assert_eq!(gesture.eraser_radius_pixels(), 30.0);

        for _ in 0..10 {
            gesture.change_eraser_radius(false);
        }

        assert_eq!(gesture.eraser_radius_pixels(), SMALLEST_ERASER_RADIUS_PIXELS);
        assert_eq!(sent_points(&gesture), Some(vec![[0.0; 3]]));
    }

    #[test]
    fn a_longer_point_distance_skips_the_points_between() {
        let points_placed = |step_pixels: f32| {
            let options = AnnotateOptions { axis_step_pixels: step_pixels, step_pixels, ..AnnotateOptions::default() };
            let mut gesture = AnnotationGesture::started(AnnotateMode::Draw, options, Vec2::ZERO);

            for across in 1..=40 {
                gesture.move_to(Vec2::new(across as f32, 0.0), AnnotateKeys::default());
            }

            gesture.points.len()
        };

        assert!(points_placed(20.0) < points_placed(2.0));
    }
}
