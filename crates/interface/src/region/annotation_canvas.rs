use std::f32::consts::TAU;

use glam::Vec2;
use melyth_action_values::grease_pencil::annotation::{AnnotationSpace, ArrowEnd};
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::annotation_action::AnnotateMode;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::annotation_facts::{AnnotationStrokeShown, arrow_head_points};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::LineSegment;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::annotation_gesture::{
    AnnotateKeys, AnnotateOptions, AnnotateTarget, AnnotationGesture,
};

use crate::hit_path::region_event::KeyModifiers;
use crate::region::annotation_rows::AnnotationSubject;
use crate::region::live_property_reading::live_property_of;

const PLACEMENT_PATH: &str = "scene.tool_settings.annotation_stroke_placement_view2d";
const VIEW_PLACEMENT: &str = "VIEW";
const PERCENT: f32 = 100.0;
const NEW_STROKE_COLOUR: [f32; 4] = [0.38, 0.61, 0.78, 1.0];
const NEW_STROKE_WIDTH_POINTS: f32 = 3.0;
const ERASER_COLOUR: Rgba = Rgba::new(1.0, 0.39, 0.39, 0.8);
const ERASER_WIDTH_POINTS: f32 = 1.0;
const ERASER_SIDES: usize = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct AnnotationCanvasShown {
    pub subject: Option<AnnotationSubject>,
    pub strokes: Vec<AnnotationStrokeShown>,
    pub space: AnnotationSpace,
    pub colour: [f32; 4],
    pub width_points: f32,
}

impl Default for AnnotationCanvasShown {
    fn default() -> Self {
        Self {
            subject: None,
            strokes: Vec::new(),
            space: AnnotationSpace::Image,
            colour: NEW_STROKE_COLOUR,
            width_points: NEW_STROKE_WIDTH_POINTS,
        }
    }
}

impl AnnotationCanvasShown {
    pub fn of(engine: &dyn SnapshotReads, subject: Option<AnnotationSubject>) -> Self {
        let Some((subject, owner)) = subject.and_then(|found| Some((found, found.owner()?))) else {
            return Self::default();
        };

        let strokes = engine
            .annotation_strokes(owner, subject.owner_id())
            .into_iter()
            .filter(|stroke| stroke.space != AnnotationSpace::World)
            .collect();
        let in_view = live_property_of(engine, PLACEMENT_PATH).value == ShownValue::Choice(VIEW_PLACEMENT.to_owned());
        let look = subject.annotation(engine).and_then(|facts| {
            let layer = facts.active()?;
            let [red, green, blue] = layer.color;

            Some(([red, green, blue, layer.opacity], layer.thickness_pixels as f32))
        });
        let (colour, width_points) = look.unwrap_or((NEW_STROKE_COLOUR, NEW_STROKE_WIDTH_POINTS));

        Self {
            subject: Some(subject),
            strokes,
            space: if in_view { AnnotationSpace::View } else { AnnotationSpace::Image },
            colour,
            width_points,
        }
    }
}

impl AnnotationCanvasShown {
    pub fn shown_if(mut self, shows_annotations: bool) -> Self {
        if !shows_annotations {
            self.strokes.clear();
        }

        self
    }
}

pub struct CanvasPlaces<'place> {
    pub area: PointRect,
    pub to_canvas: &'place dyn Fn(RegionPoint) -> [f32; 2],
    pub to_region: &'place dyn Fn([f32; 2]) -> RegionPoint,
}

impl CanvasPlaces<'_> {
    fn stored(&self, point: RegionPoint, space: AnnotationSpace) -> [f32; 2] {
        if space != AnnotationSpace::View {
            return (self.to_canvas)(point);
        }

        [
            PERCENT * (point.x - self.area.x) / self.area.width.max(1.0),
            PERCENT * (self.area.max_y() - point.y) / self.area.height.max(1.0),
        ]
    }

    fn shown(&self, stored: [f32; 2], space: AnnotationSpace) -> RegionPoint {
        if space != AnnotationSpace::View {
            return (self.to_region)(stored);
        }

        RegionPoint {
            x: self.area.x + stored[0] / PERCENT * self.area.width,
            y: self.area.max_y() - stored[1] / PERCENT * self.area.height,
        }
    }

    fn stored_length(&self, centre: RegionPoint, length_points: f32, space: AnnotationSpace) -> f32 {
        let start = Vec2::from_array(self.stored(centre, space));
        let end = Vec2::from_array(self.stored(RegionPoint { x: centre.x + length_points, y: centre.y }, space));

        start.distance(end)
    }
}

fn point_at(position: Vec2) -> RegionPoint {
    RegionPoint { x: position.x, y: position.y }
}

pub fn annotate_mode_of(variant: &OperatorChoice) -> AnnotateMode {
    let modes = [
        (ChoiceWord::Eraser, AnnotateMode::Eraser),
        (ChoiceWord::DrawStraight, AnnotateMode::DrawStraight),
        (ChoiceWord::DrawPoly, AnnotateMode::DrawPoly),
    ];

    modes.into_iter().find(|(word, _)| variant.names(*word)).map_or(AnnotateMode::Draw, |(_, mode)| mode)
}

pub fn annotate_mode_of_title(title: &str) -> Option<AnnotateMode> {
    match title {
        "Annotate" => Some(AnnotateMode::Draw),
        "Annotate Line" => Some(AnnotateMode::DrawStraight),
        "Annotate Polygon" => Some(AnnotateMode::DrawPoly),
        "Annotate Eraser" => Some(AnnotateMode::Eraser),
        _ => None,
    }
}

pub fn pressed_annotation(mode: AnnotateMode, modifiers: KeyModifiers, point: RegionPoint) -> AnnotationGesture {
    let erases = modifiers.control || modifiers.command;
    let mode = if erases { AnnotateMode::Eraser } else { mode };

    AnnotationGesture::started(mode, AnnotateOptions::default(), Vec2::new(point.x, point.y))
}

pub fn moved_annotation(gesture: &mut AnnotationGesture, point: RegionPoint, modifiers: KeyModifiers) {
    let keys = AnnotateKeys {
        flips_stabilizer: modifiers.shift,
        keeps_axis: modifiers.control || modifiers.command || modifiers.option,
    };

    gesture.move_to(Vec2::new(point.x, point.y), keys);
}

pub fn finished_annotation(
    shown: &AnnotationCanvasShown,
    places: &CanvasPlaces<'_>,
    gesture: &AnnotationGesture,
) -> Option<Action> {
    let subject = shown.subject?;
    let target = AnnotateTarget { owner: subject.owner(), owner_id: subject.owner_id(), space: Some(shown.space) };
    let eraser_radius = places.stored_length(point_at(gesture.pointer()), gesture.eraser_radius_pixels(), shown.space);

    gesture.finished_action(target, eraser_radius, |position| places.stored(point_at(position), shown.space))
}

fn joined(points: &[RegionPoint], width_points: f32, colour: Rgba) -> impl Iterator<Item = LineSegment> + '_ {
    points.windows(2).map(move |pair| LineSegment { from: pair[0], to: pair[1], width_points, colour })
}

fn arrow_lines(points: &[RegionPoint], arrows: [ArrowEnd; 2], width_points: f32, colour: Rgba) -> Vec<LineSegment> {
    let ([first, second, ..], [.., before, last]) = (points, points) else { return Vec::new() };

    [(arrows[0], first, second), (arrows[1], last, before)]
        .into_iter()
        .flat_map(|(style, tip, other)| {
            let head: Vec<RegionPoint> = arrow_head_points(style, [tip.x, tip.y], [other.x, other.y])
                .into_iter()
                .map(|[x, y]| RegionPoint { x, y })
                .collect();

            joined(&head, width_points, colour).collect::<Vec<_>>()
        })
        .collect()
}

fn stroke_lines(stroke: &AnnotationStrokeShown, places: &CanvasPlaces<'_>) -> Vec<LineSegment> {
    let [red, green, blue, alpha] = stroke.color;
    let colour = Rgba::new(red, green, blue, alpha);
    let width_points = stroke.thickness_pixels;
    let mut points: Vec<RegionPoint> =
        stroke.points.iter().map(|[across, up, _]| places.shown([*across, *up], stroke.space)).collect();

    if let [only] = points.as_slice() {
        let half = 0.5 * width_points;

        return vec![LineSegment {
            from: RegionPoint { x: only.x - half, y: only.y },
            to: RegionPoint { x: only.x + half, y: only.y },
            width_points,
            colour,
        }];
    }

    let arrows = arrow_lines(&points, stroke.arrows, width_points, colour);

    if stroke.closes {
        points.extend(points.first().copied());
    }

    joined(&points, width_points, colour).chain(arrows).collect()
}

fn eraser_ring(gesture: &AnnotationGesture) -> Vec<LineSegment> {
    let corners: Vec<RegionPoint> = (0..=ERASER_SIDES)
        .map(|side| {
            let turned = Vec2::from_angle(TAU * side as f32 / ERASER_SIDES as f32);

            point_at(gesture.pointer() + turned * gesture.eraser_radius_pixels())
        })
        .collect();

    joined(&corners, ERASER_WIDTH_POINTS, ERASER_COLOUR).collect()
}

fn gesture_lines(shown: &AnnotationCanvasShown, gesture: &AnnotationGesture) -> Vec<LineSegment> {
    if gesture.erases() {
        return eraser_ring(gesture);
    }

    let [red, green, blue, alpha] = shown.colour;
    let points: Vec<RegionPoint> = gesture.shown_points().into_iter().map(point_at).collect();

    joined(&points, shown.width_points, Rgba::new(red, green, blue, alpha)).collect()
}

pub fn annotation_lines(
    shown: &AnnotationCanvasShown,
    places: &CanvasPlaces<'_>,
    gesture: Option<&AnnotationGesture>,
) -> Vec<LineSegment> {
    let strokes = shown.strokes.iter().flat_map(|stroke| stroke_lines(stroke, places));

    strokes.chain(gesture.into_iter().flat_map(|gesture| gesture_lines(shown, gesture))).collect()
}

#[cfg(test)]
mod tests {
    use melyth_actions::annotation_action::AnnotationAction;

    use super::*;

    const AREA: PointRect = PointRect { x: 100.0, y: 50.0, width: 200.0, height: 100.0 };

    fn halved(point: RegionPoint) -> [f32; 2] {
        [point.x * 0.5, -point.y * 0.5]
    }

    fn doubled(stored: [f32; 2]) -> RegionPoint {
        RegionPoint { x: stored[0] * 2.0, y: -stored[1] * 2.0 }
    }

    const PLACES: CanvasPlaces<'static> = CanvasPlaces { area: AREA, to_canvas: &halved, to_region: &doubled };

    fn shown_in(space: AnnotationSpace) -> AnnotationCanvasShown {
        AnnotationCanvasShown { subject: Some(AnnotationSubject::Image(4)), space, ..AnnotationCanvasShown::default() }
    }

    #[test]
    fn a_stroke_placed_on_the_view_is_stored_in_percent_with_up_upward() {
        let corner = RegionPoint { x: 150.0, y: 75.0 };
        let stored = PLACES.stored(corner, AnnotationSpace::View);

        assert_eq!(stored, [25.0, 75.0]);
        assert_eq!(PLACES.shown(stored, AnnotationSpace::View), corner);
        assert_eq!(PLACES.stored(corner, AnnotationSpace::Image), [75.0, -37.5]);
    }

    #[test]
    fn a_finished_stroke_names_its_owner_and_its_space() {
        let start = RegionPoint { x: 100.0, y: 60.0 };
        let mut gesture = pressed_annotation(AnnotateMode::DrawStraight, KeyModifiers::default(), start);

        moved_annotation(&mut gesture, RegionPoint { x: 140.0, y: 60.0 }, KeyModifiers::default());

        let sent = finished_annotation(&shown_in(AnnotationSpace::Image), &PLACES, &gesture);

        assert!(matches!(
            sent,
            Some(Action::Annotation(AnnotationAction::Annotate {
                owner_id: Some(4),
                space: Some(AnnotationSpace::Image),
                eraser_radius_metres: None,
                ..
            }))
        ));
        assert!(finished_annotation(&AnnotationCanvasShown::default(), &PLACES, &gesture).is_none());
    }

    #[test]
    fn a_held_control_key_erases_with_a_radius_of_the_canvas() {
        let held = KeyModifiers { control: true, ..KeyModifiers::default() };
        let gesture = pressed_annotation(AnnotateMode::Draw, held, RegionPoint { x: 100.0, y: 60.0 });
        let sent = finished_annotation(&shown_in(AnnotationSpace::Image), &PLACES, &gesture);

        assert!(matches!(
            sent,
            Some(Action::Annotation(AnnotationAction::Annotate {
                mode: Some(AnnotateMode::Eraser),
                eraser_radius_metres: Some(radius),
                ..
            })) if (radius - 12.5).abs() < 1.0e-4
        ));
        assert_eq!(gesture_lines(&shown_in(AnnotationSpace::Image), &gesture).len(), ERASER_SIDES);
    }

    #[test]
    fn a_closed_stroke_joins_its_ends_and_a_single_point_is_a_dot() {
        let stroke = |points: Vec<[f32; 3]>, closes| AnnotationStrokeShown {
            points,
            space: AnnotationSpace::Image,
            closes,
            arrows: [ArrowEnd::None; 2],
            color: [1.0; 4],
            thickness_pixels: 4.0,
        };
        let corners = vec![[0.0; 3], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]];

        assert_eq!(stroke_lines(&stroke(corners.clone(), false), &PLACES).len(), 2);
        assert_eq!(stroke_lines(&stroke(corners, true), &PLACES).len(), 3);
        assert_eq!(stroke_lines(&stroke(vec![[5.0; 3]], false), &PLACES).len(), 1);
    }
}
