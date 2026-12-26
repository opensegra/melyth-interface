use melyth_action_values::animation_core_values::marker_operations::MarkerOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

use crate::animation_editors::editor_geometry::MARKER_BAND_POINTS;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::KeyModifiers;
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::timeline::frame_view::FrameView;
use crate::timeline::scene_markers::SceneMarkers;

const SHORTEST_ANIMATED_REGION_POINTS: f32 = 1.1 * HEADER_POINTS;
const PICK_POINTS: f32 = 6.0;
const DRAG_THRESHOLD_POINTS: f32 = 3.0;
const RENAME_PANEL: &str = "TOPBAR_PT_name_marker";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkerPlot {
    pub band: PointRect,
    pub frames: FrameView,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MarkerGesture {
    Pending { start: RegionPoint, moves: bool, click: Option<MarkerOperation> },
    Box { start: RegionPoint, reached: RegionPoint, extend: bool, deselect: bool, click: Option<MarkerOperation> },
    WaitingBox { corner: RegionPoint },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkerAnswer {
    pub gesture: Option<MarkerGesture>,
    pub operation: Option<PressedOperation>,
}

impl MarkerAnswer {
    fn kept(gesture: MarkerGesture) -> Self {
        Self { gesture: Some(gesture), operation: None }
    }

    fn edited(operation: Option<MarkerOperation>) -> Self {
        Self { gesture: None, operation: operation.map(edited_markers) }
    }
}

fn edited_markers(operation: MarkerOperation) -> PressedOperation {
    let action = Action::Animation(AnimationAction::EditMarkers { operation, pose_markers_of: None });

    MediaEditorOperator::EditCanvas { action: Box::new(action) }.into()
}

fn moved_far(start: RegionPoint, point: RegionPoint) -> bool {
    (point.x - start.x).hypot(point.y - start.y) >= DRAG_THRESHOLD_POINTS
}

const DESELECT: MarkerOperation = MarkerOperation::Select { frame: None, extend: false, camera: false };

impl MarkerPlot {
    pub fn below(area: PointRect, region_height_points: f32, frames: FrameView) -> Option<Self> {
        if region_height_points <= SHORTEST_ANIMATED_REGION_POINTS + MARKER_BAND_POINTS {
            return None;
        }

        let height = MARKER_BAND_POINTS.min(area.height).max(0.0);
        let band = PointRect::new(area.x, area.max_y() - height, area.width, height);

        Some(Self { band, frames })
    }

    fn frame_at(&self, point: RegionPoint) -> f32 {
        self.frames.frame_at_x(point.x - self.band.x)
    }

    pub fn pressed(
        &self,
        markers: &SceneMarkers,
        current_frame: f32,
        (point, modifiers, clicks): (RegionPoint, KeyModifiers, u8),
    ) -> MarkerAnswer {
        if clicks >= 2 && modifiers == KeyModifiers::default() {
            let operation = PressedOperation::Popover { panel: RENAME_PANEL.to_owned() };

            return MarkerAnswer { gesture: None, operation: Some(operation) };
        }

        let extend = modifiers.shift;
        let held_control = modifiers.control || modifiers.command;
        let frame = self.frame_at(point);
        let distance = |marked: i32| (marked as f32 - frame).abs();
        let nearest = markers
            .marks
            .iter()
            .min_by(|first, second| distance(first.frame).total_cmp(&distance(second.frame)))
            .filter(|marker| distance(marker.frame) * self.frames.points_per_frame() <= PICK_POINTS);
        let Some(marker) = nearest else {
            return MarkerAnswer::kept(empty_press(point, frame < current_frame, (extend, held_control)));
        };

        let select = MarkerOperation::Select { frame: Some(marker.frame), extend, camera: held_control };
        let moves = !markers.locked && !extend;

        match marker.selected && moves {
            true => MarkerAnswer::kept(MarkerGesture::Pending { start: point, moves, click: Some(select) }),
            false => MarkerAnswer {
                gesture: moves.then_some(MarkerGesture::Pending { start: point, moves, click: None }),
                operation: Some(edited_markers(select)),
            },
        }
    }

    pub fn released(&self, gesture: MarkerGesture) -> MarkerAnswer {
        match gesture {
            MarkerGesture::Pending { click, .. } => MarkerAnswer::edited(click),
            MarkerGesture::Box { start, reached, click, .. } if click.is_some() && !moved_far(start, reached) => {
                MarkerAnswer::edited(click)
            }
            MarkerGesture::Box { start, reached, extend, deselect, .. } => {
                let passed = [self.frame_at(start), self.frame_at(reached)];
                let frames = [passed[0].min(passed[1]).ceil() as i32, passed[0].max(passed[1]).floor() as i32];

                MarkerAnswer::edited(if frames[0] <= frames[1] {
                    Some(MarkerOperation::SelectBox { frames, extend, deselect })
                } else {
                    (!extend && !deselect).then_some(DESELECT)
                })
            }
            waiting @ MarkerGesture::WaitingBox { .. } => MarkerAnswer::kept(waiting),
        }
    }
}

fn empty_press(point: RegionPoint, left: bool, (extend, held_control): (bool, bool)) -> MarkerGesture {
    let side = MarkerOperation::SelectSide { left, extend };

    if held_control && extend {
        return MarkerGesture::Pending { start: point, moves: false, click: Some(side) };
    }

    MarkerGesture::Box {
        start: point,
        reached: point,
        extend,
        deselect: held_control,
        click: Some(if held_control { side } else { DESELECT }),
    }
}

impl MarkerGesture {
    pub fn moved_to(self, point: RegionPoint) -> MarkerAnswer {
        match self {
            Self::Pending { start, moves: true, .. } if moved_far(start, point) => MarkerAnswer {
                gesture: None,
                operation: Some(PressedOperation::Operator {
                    operator: OperatorId::MARKER_MOVE,
                    choice: OperatorChoice::of_word(ChoiceWord::Tweak),
                }),
            },
            Self::Box { start, extend, deselect, click, .. } => {
                MarkerAnswer::kept(Self::Box { start, reached: point, extend, deselect, click })
            }
            Self::WaitingBox { .. } => MarkerAnswer::kept(Self::WaitingBox { corner: point }),
            held => MarkerAnswer::kept(held),
        }
    }

    pub fn placed_at(&self, point: RegionPoint, modifiers: KeyModifiers) -> Option<Self> {
        matches!(self, Self::WaitingBox { .. }).then_some(Self::Box {
            start: point,
            reached: point,
            extend: modifiers.shift,
            deselect: modifiers.shift,
            click: None,
        })
    }

    pub fn box_corners(&self) -> Option<[RegionPoint; 2]> {
        match self {
            Self::Box { start, reached, .. } if moved_far(*start, *reached) => Some([*start, *reached]),
            _ => None,
        }
    }

    pub fn waiting_corner(&self) -> Option<RegionPoint> {
        match self {
            Self::WaitingBox { corner } => Some(*corner),
            _ => None,
        }
    }
}
