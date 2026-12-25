use crate::hit_path::region_event::KeyModifiers;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_snapshot::{CORNER_VERTEX_SELECTED, ImageEditorSnapshot};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::uv_editor_tools::UvModalKind;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::production::production_action::ProductionAction;
use melyth_actions_core::uv::uv_action::UvAction;
use melyth_screen_values::image_view_geometry::uv_snapping::{UvSnapSettings, UvSnapping};
use melyth_actions::operator_ids::Action;

pub const PICK_RADIUS_POINTS: f32 = 12.0;
const SHEAR_PER_UV: f64 = 4.0;
const SMALLEST_LENGTH: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq)]
pub struct UvModal {
    pub kind: UvModalKind,
    pub gesture: u64,
    pub start: RegionPoint,
    pub last: RegionPoint,
    pub median: [f64; 2],
    pub origin: [f64; 2],
    pub applied_move: [f64; 2],
    pub applied_angle: f64,
    pub applied_scale: f64,
    pub slide_direction: Option<[f64; 2]>,
    pub follows_pointer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum UvTransformStep {
    Translate([f32; 2]),
    Rotate(f32),
    Scale(f32),
    Shear(f32),
}

pub fn begin_gesture(gesture: u64, area_key: &str) -> Vec<ImageEditorCommand> {
    vec![
        ImageEditorCommand::Apply(Box::new(Action::Interface(InterfaceAction::BeginGesture { gesture }))),
        ImageEditorCommand::Apply(Box::new(Action::Production(ProductionAction::RealtimeDragBegin {
            area: area_key.to_owned(),
            parts: Vec::new(),
        }))),
    ]
}

pub fn end_gesture(gesture: u64, cancel: bool) -> ImageEditorCommand {
    ImageEditorCommand::Apply(Box::new(Action::Interface(InterfaceAction::EndGesture { gesture, cancel })))
}

fn selected_uvs(snapshot: &ImageEditorSnapshot) -> impl Iterator<Item = [f64; 2]> + '_ {
    snapshot.uv_meshes.iter().flat_map(|mesh| {
        mesh.uvs
            .iter()
            .enumerate()
            .filter(|(corner, _)| mesh.corner_has(*corner, CORNER_VERTEX_SELECTED))
            .map(|(_, uv)| [f64::from(uv[0]), f64::from(uv[1])])
    })
}

pub fn nearest_corner(
    snapshot: &ImageEditorSnapshot,
    target: [f32; 2],
    reach: f32,
    wants_selected: Option<bool>,
) -> Option<([f64; 2], bool)> {
    let mut best: Option<([f64; 2], bool, f32)> = None;

    for mesh in &snapshot.uv_meshes {
        for (corner, uv) in mesh.uvs.iter().enumerate() {
            let selected = mesh.corner_has(corner, CORNER_VERTEX_SELECTED);
            if wants_selected.is_some_and(|wanted| wanted != selected) {
                continue;
            }

            let distance = (uv[0] - target[0]).hypot(uv[1] - target[1]);

            if distance <= reach && best.is_none_or(|(_, _, found)| distance < found) {
                best = Some(([f64::from(uv[0]), f64::from(uv[1])], selected, distance));
            }
        }
    }

    best.map(|(uv, selected, _)| (uv, selected))
}

fn snap_origin(snapshot: &ImageEditorSnapshot, pointer: [f32; 2], median: [f64; 2]) -> [f64; 2] {
    let base = snapshot.uv_tools.snap_base.as_str();
    let pointer = [f64::from(pointer[0]), f64::from(pointer[1])];
    let mut low = [f64::MAX, f64::MAX];
    let mut high = [f64::MIN, f64::MIN];
    let mut closest: Option<([f64; 2], f64)> = None;

    for uv in selected_uvs(snapshot) {
        low = [low[0].min(uv[0]), low[1].min(uv[1])];
        high = [high[0].max(uv[0]), high[1].max(uv[1])];

        let distance = (uv[0] - pointer[0]).hypot(uv[1] - pointer[1]);

        if closest.is_none_or(|(_, found)| distance < found) {
            closest = Some((uv, distance));
        }
    }

    match base {
        "CLOSEST" => closest.map_or(median, |(uv, _)| uv),
        "CENTER" if low[0] <= high[0] => [0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1])],
        _ => median,
    }
}

pub fn selection_median(snapshot: &ImageEditorSnapshot) -> [f64; 2] {
    snapshot.selected_uv_median().map_or([0.0, 0.0], |median| [f64::from(median[0]), f64::from(median[1])])
}

fn modal_pivot(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings, median: [f64; 2]) -> [f64; 2] {
    match snapshot.uv_tools.pivot.as_str() {
        "CURSOR" => [f64::from(settings.uv_cursor[0]), f64::from(settings.uv_cursor[1])],
        "BOUNDING_BOX_CENTER" => snapshot
            .selected_uv_bounds()
            .map_or(median, |(low, high)| [0.5 * f64::from(low[0] + high[0]), 0.5 * f64::from(low[1] + high[1])]),
        _ => median,
    }
}

impl UvModal {
    pub fn new(
        kind: UvModalKind,
        gesture: u64,
        start: RegionPoint,
        snapshot: &ImageEditorSnapshot,
        settings: &ImageAreaSettings,
        view: &ImageViewTransform,
    ) -> Self {
        let median = modal_pivot(snapshot, settings, selection_median(snapshot));

        Self {
            kind,
            gesture,
            start,
            last: start,
            median,
            origin: snap_origin(snapshot, view.uv_at(start), median),
            applied_move: [0.0, 0.0],
            applied_angle: 0.0,
            applied_scale: 1.0,
            slide_direction: None,
            follows_pointer: false,
        }
    }

    fn transform_step(&self, settings: &ImageAreaSettings, step: UvTransformStep) -> UvAction {
        let pivot = (!matches!(step, UvTransformStep::Translate(_))).then_some(self.pivot());
        let (mut translate, mut rotate, mut scale, mut shear) = (None, None, None, None);

        match step {
            UvTransformStep::Translate(offset) => translate = Some(offset),
            UvTransformStep::Rotate(angle) => rotate = Some(angle),
            UvTransformStep::Scale(factor) => scale = Some([factor, factor]),
            UvTransformStep::Shear(amount) => shear = Some(amount),
        }

        UvAction::Transform {
            translate,
            rotate,
            scale,
            shear,
            clip_to_bounds: Some(settings.locks_bounds),
            live_unwrap: Some(settings.live_unwrap),
            pivot,
            gesture: Some(self.gesture),
        }
    }

    fn pivot(&self) -> [f32; 2] {
        [self.median[0] as f32, self.median[1] as f32]
    }

    pub fn step_to(
        &mut self,
        location: RegionPoint,
        modifiers: KeyModifiers,
        snapshot: &ImageEditorSnapshot,
        settings: &ImageAreaSettings,
        view: &ImageViewTransform,
    ) -> Option<ImageEditorCommand> {
        let rect = view.image_rect();
        let width = f64::from(rect.width.max(1.0));
        let height = f64::from(rect.height.max(1.0));
        let centre = view.point_of_uv([self.median[0] as f32, self.median[1] as f32]);
        let tools = &snapshot.uv_tools;
        let snapping = UvSnapping {
            settings: UvSnapSettings {
                use_snap: tools.use_snap,
                snap_increment: tools.snap_increment,
                snap_grid: tools.snap_grid,
                snap_vertex: tools.snap_vertex,
                rotation_increment_degrees: tools.snap_rotation_increment_degrees,
                rotation_precision_degrees: tools.snap_rotation_precision_degrees,
                affects_move: tools.snap_affects_move,
                affects_rotate: tools.snap_affects_rotate,
                affects_scale: tools.snap_affects_scale,
            },
            uv_per_pixel: 1.0 / (width * view.pixels_per_point).max(1.0),
            holds_control: modifiers.control,
            holds_shift: modifiers.shift,
        };
        let request = match self.kind {
            UvModalKind::Move => {
                let raw =
                    [f64::from(location.x - self.start.x) / width, -f64::from(location.y - self.start.y) / height];
                let reach = PICK_RADIUS_POINTS / rect.width.max(1.0);
                let nearest = nearest_corner(snapshot, view.uv_at(location), reach, Some(false)).map(|(uv, _)| uv);
                let snapped = snapping.snapped_move(raw, self.origin, nearest);
                let step = [snapped[0] - self.applied_move[0], snapped[1] - self.applied_move[1]];

                self.applied_move = snapped;
                if step == [0.0, 0.0] {
                    return None;
                }

                self.transform_step(settings, UvTransformStep::Translate([step[0] as f32, step[1] as f32]))
            }
            UvModalKind::Rotate => {
                let before = f64::from(-(self.start.y - centre.y)).atan2(f64::from(self.start.x - centre.x));
                let after = f64::from(-(location.y - centre.y)).atan2(f64::from(location.x - centre.x));
                let delta =
                    (after - before + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                let snapped = snapping.snapped_rotation(delta);
                let step = snapped - self.applied_angle;

                self.applied_angle = snapped;
                if step == 0.0 {
                    return None;
                }

                self.transform_step(settings, UvTransformStep::Rotate(step as f32))
            }
            UvModalKind::Scale => {
                let before = f64::from((self.start.x - centre.x).hypot(self.start.y - centre.y)).max(1.0);
                let raw = f64::from((location.x - centre.x).hypot(location.y - centre.y)) / before;
                let snapped = snapping.snapped_scale(raw);
                let factor = if self.applied_scale == 0.0 { snapped } else { snapped / self.applied_scale };

                self.applied_scale = snapped;
                if (factor - 1.0).abs() <= 1e-6 {
                    return None;
                }

                self.transform_step(settings, UvTransformStep::Scale(factor as f32))
            }
            UvModalKind::Shear => {
                let step = f64::from(location.x - self.last.x) / width * SHEAR_PER_UV;

                self.transform_step(settings, UvTransformStep::Shear(step as f32))
            }
            UvModalKind::VertexSlide | UvModalKind::EdgeSlide => {
                let step = [f64::from(location.x - self.last.x) / width, -f64::from(location.y - self.last.y) / height];
                let direction = *self.slide_direction.get_or_insert(step);
                let length = direction[0].hypot(direction[1]).max(SMALLEST_LENGTH);
                let along = (step[0] * direction[0] + step[1] * direction[1]) / length;

                let direction = [direction[0] as f32, direction[1] as f32];

                UvAction::Slide {
                    along_edges: Some(self.kind == UvModalKind::EdgeSlide),
                    direction,
                    distance: along as f32,
                    live_unwrap: Some(settings.live_unwrap),
                    gesture: Some(self.gesture),
                }
            }
        };

        self.last = location;

        Some(ImageEditorCommand::Apply(Box::new(Action::Uv(request))))
    }
}
