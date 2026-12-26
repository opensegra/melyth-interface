use melyth_interface_draw::point_rect::RegionPoint;

use crate::animation_editors::animation_command::{KeyPick, StripPick};
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLineKind, CurvePart};
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_geometry::{CURVE_PICK_RADIUS_POINTS, EditorGeometry, key_icon_side_points};
use crate::animation_editors::graph_canvas::handles_shown;

#[derive(Clone, Debug, PartialEq)]
pub struct KeyHit {
    pub row: usize,
    pub frame: f32,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurvePointPick {
    pub curve: usize,
    pub frame: f32,
    pub part: CurvePart,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StripHit {
    pub row: usize,
    pub strip: usize,
    pub selected: bool,
}

pub struct CanvasPicker<'snapshot> {
    pub snapshot: &'snapshot AnimationEditorsSnapshot,
    pub geometry: &'snapshot EditorGeometry,
    pub axes: &'snapshot CanvasAxes,
    pub scroll_points: f32,
}

impl CanvasPicker<'_> {
    pub fn row_at(&self, y: f32) -> Option<usize> {
        self.geometry.row_at(y, self.scroll_points).filter(|row| *row < self.snapshot.channels.len())
    }

    pub fn key_threshold_frames(&self) -> f32 {
        0.5 * key_icon_side_points() / self.axes.points_per_frame()
    }

    pub fn key_at(&self, point: RegionPoint) -> Option<KeyHit> {
        let row = self.row_at(point.y)?;
        let frame = self.axes.frame_at_x(point.x);
        let threshold = self.key_threshold_frames();
        let nearest = self.snapshot.channels[row]
            .keys
            .iter()
            .min_by(|first, second| (first.frame - frame).abs().total_cmp(&(second.frame - frame).abs()))?;
        if (nearest.frame - frame).abs() > threshold {
            return None;
        }

        Some(KeyHit { row, frame: nearest.frame, selected: nearest.selected })
    }

    pub fn curve_point_at(&self, point: RegionPoint) -> Option<CurvePointPick> {
        let display = &self.snapshot.display;
        let mut best: Option<(CurvePointPick, f32)> = None;

        for (curve_index, curve) in self.snapshot.curves.iter().enumerate() {
            if !curve.keys_editable(display.only_selected_curve_keyframes) {
                continue;
            }

            for key in &curve.points {
                let parts: &[CurvePart] = if handles_shown(curve, key, display) {
                    &[CurvePart::Key, CurvePart::LeftHandle, CurvePart::RightHandle]
                } else {
                    &[CurvePart::Key]
                };
                for part in parts {
                    let [frame, shown_value] = key.position_of(*part);
                    let distance =
                        (self.axes.x_of_frame(frame) - point.x).hypot(self.axes.y_of_value(shown_value) - point.y);

                    if distance <= CURVE_PICK_RADIUS_POINTS
                        && best.as_ref().is_none_or(|(_, nearest)| distance < *nearest)
                    {
                        let pick = CurvePointPick {
                            curve: curve_index,
                            frame: key.frame,
                            part: *part,
                            selected: key.part_selected(*part),
                        };
                        best = Some((pick, distance));
                    }
                }
            }
        }

        best.map(|(pick, _)| pick)
    }

    pub fn strip_at(&self, point: RegionPoint) -> Option<StripHit> {
        let row = self.row_at(point.y)?;
        let line = &self.snapshot.channels[row];
        if line.kind != ChannelLineKind::NlaTrack {
            return None;
        }

        let frame = self.axes.frame_at_x(point.x);
        let strip = line.strips.iter().position(|strip| frame >= strip.start && frame <= strip.end)?;

        Some(StripHit { row, strip, selected: line.strips[strip].selected })
    }

    pub fn element_at(&self, editor: AnimationEditorKind, point: RegionPoint) -> bool {
        match editor {
            AnimationEditorKind::DopeSheet => self.key_at(point).is_some(),
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => self.curve_point_at(point).is_some(),
            AnimationEditorKind::NonlinearAnimation => self.strip_at(point).is_some(),
        }
    }

    pub fn rows_between(&self, top_y: f32, bottom_y: f32) -> Option<(usize, usize)> {
        let count = self.snapshot.channels.len();
        if count == 0 {
            return None;
        }

        let first = self.geometry.row_at(top_y, self.scroll_points).unwrap_or(0).min(count - 1);
        let last = self.geometry.row_at(bottom_y, self.scroll_points).unwrap_or(0).clamp(first, count - 1);

        Some((first, last))
    }

    pub fn strips_in(&self, first_row: usize, last_row: usize, frames: [f32; 2]) -> Vec<StripPick> {
        let mut picked = Vec::new();

        for row in first_row..=last_row {
            let Some(line) = self.snapshot.channels.get(row) else { break };
            if line.kind != ChannelLineKind::NlaTrack {
                continue;
            }

            for (index, strip) in line.strips.iter().enumerate() {
                if strip.end >= frames[0] && strip.start <= frames[1] {
                    picked.push(StripPick { channel: line.key.clone(), strip: index });
                }
            }
        }

        picked
    }

    pub fn keys_where(&self, uses_values: bool, inside: impl Fn(RegionPoint) -> bool) -> Vec<KeyPick> {
        let mut picked = Vec::new();

        if uses_values {
            let only_selected = self.snapshot.display.only_selected_curve_keyframes;

            for curve in self.snapshot.curves.iter().filter(|curve| curve.keys_editable(only_selected)) {
                for key in &curve.points {
                    let at = RegionPoint { x: self.axes.x_of_frame(key.frame), y: self.axes.y_of_value(key.key_value) };
                    if inside(at) {
                        picked.push(KeyPick { channel: curve.key.clone(), frame: key.frame });
                    }
                }
            }

            return picked;
        }

        for (index, line) in self.snapshot.channels.iter().enumerate() {
            let centre_y = self.geometry.row_top(index, self.scroll_points) + 0.5 * self.geometry.row_height_points;
            for key in &line.keys {
                if inside(RegionPoint { x: self.axes.x_of_frame(key.frame), y: centre_y }) {
                    picked.push(KeyPick { channel: line.key.clone(), frame: key.frame });
                }
            }
        }

        picked
    }
}
