use glam::{Mat3, Mat4, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::property_scope::PropertyScope;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_action_values::rigging::unit_settings::UnitSettings;
use melyth_action_values::sculpt_paint::brush::common_choices::BrushCurvesSculptBrushType;
use melyth_action_values::sculpt_paint::choices::SculptDetailTypeMethod;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_action_values::unit_text::length_text;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::view_projection::ViewProjection;

const MOST_GRID_LINES: f64 = 500.0;
const SMALLEST_VOXEL_METRES: f64 = 0.0001;
const VOXEL_SHARE_PER_PIXEL: f64 = 0.25;
const DETAIL_PER_PIXEL: f64 = 0.08;
const SLOW_SHARE: f64 = 0.05;
const POINTS_PER_DOUBLING: f64 = 200.0;
const FIRST_MINIMUM_DISTANCE_METRES: f64 = 0.01;
const LENGTH_DIGITS: i32 = 3;
const MINIMUM_DISTANCE: &str = "scene.tool_settings.curves_sculpt.brush.curves_sculpt_settings.minimum_distance";
const UNIFIED_CURVES_BRUSH: &str = "scene.tool_settings.curves_sculpt.unified_paint_settings";

pub const SIZE_EDIT_OPERATORS: [OperatorId; 3] = [
    OperatorId::OBJECT_VOXEL_SIZE_EDIT,
    OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT,
    OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeMotion {
    Linear { change_per_pixel: f64 },
    Doubling { pixels: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum SizeReadout {
    Length { label: &'static str, units: UnitSettings },
    Decimal { label: &'static str },
    Percent { label: &'static str },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DottedBrush {
    pub radius_pixels: f32,
    pub curves_to_world: Mat4,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SizeEditStart {
    pub operator: OperatorId,
    pub target: PropertyPath,
    pub motion: SizeMotion,
    pub range: [f64; 2],
    pub initial: f64,
    pub readout: SizeReadout,
    pub dotted_brush: Option<DottedBrush>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SlowAnchor {
    x_pixels: f64,
    size: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SizeEdit {
    start: SizeEditStart,
    start_x_pixels: f64,
    last_x_pixels: f64,
    slow_anchor: Option<SlowAnchor>,
    current: f64,
}

impl SizeEdit {
    pub fn started(start: SizeEditStart, x_pixels: f64) -> SizeEdit {
        let current = start.initial;

        SizeEdit { start, start_x_pixels: x_pixels, last_x_pixels: x_pixels, slow_anchor: None, current }
    }

    pub fn operator(&self) -> OperatorId {
        self.start.operator
    }

    pub fn current(&self) -> f64 {
        self.current
    }

    pub fn dotted_brush(&self) -> Option<DottedBrush> {
        self.start.dotted_brush
    }

    pub fn is_precise_with_shift(&self) -> bool {
        matches!(self.start.motion, SizeMotion::Linear { .. })
    }

    pub fn confirms_on_release(&self) -> bool {
        self.is_precise_with_shift()
    }

    pub fn move_to(&mut self, x_pixels: f64, slow: bool) {
        let unclamped = match self.start.motion {
            SizeMotion::Linear { change_per_pixel } => {
                let here = SlowAnchor { x_pixels: self.last_x_pixels, size: self.current };

                self.slow_anchor = slow.then(|| self.slow_anchor.unwrap_or(here));

                match self.slow_anchor {
                    Some(anchor) => anchor.size + (x_pixels - anchor.x_pixels) * change_per_pixel * SLOW_SHARE,
                    None => self.start.initial + (x_pixels - self.start_x_pixels) * change_per_pixel,
                }
            }
            SizeMotion::Doubling { pixels } => self.start.initial * ((x_pixels - self.start_x_pixels) / pixels).exp2(),
        };

        self.last_x_pixels = x_pixels;
        self.current = unclamped.max(self.start.range[0]).min(self.start.range[1]);
    }

    pub fn status_text(&self) -> String {
        match &self.start.readout {
            SizeReadout::Length { label, units } => {
                format!("{label}: {}", length_text(self.current, LENGTH_DIGITS, units))
            }
            SizeReadout::Decimal { label } => format!("{label}: {:.4}", self.current),
            SizeReadout::Percent { label } => format!("{label}: {:.1}%", self.current),
        }
    }

    pub fn committed_action(self) -> Action {
        Action::Data(DataAction::SetProperty {
            path: self.start.target,
            value: PropertyValue::Float(self.current),
            scope: PropertyScope::default(),
            gesture: None,
        })
    }
}

fn numbers_at(snapshot: &dyn SnapshotReads, path: &str) -> Option<Vec3> {
    let numbers = snapshot.property_reading(&PropertyPath::parse(path).ok()?)?.value?.as_floats()?;
    let [x, y, z] = numbers[..] else { return None };

    Some(Vec3::new(x as f32, y as f32, z as f32))
}

fn own_extents(snapshot: &dyn SnapshotReads, part: PartId, object_to_world: Mat4) -> Option<Vec3> {
    let object = snapshot.animated_owner_path(AnimatedOwner::Object(part))?;
    let dimensions = numbers_at(snapshot, &format!("{object}.dimensions"))?;
    let scale = object_to_world.to_scale_rotation_translation().0.abs();
    let unscaled = Vec3::select(scale.cmpgt(Vec3::ZERO), dimensions / scale, Vec3::ZERO);

    Some(unscaled)
}

pub fn largest_voxel_metres(extents: Vec3, toward_viewer: Vec3) -> f64 {
    let facing = toward_viewer.abs();
    let (first, second) = if facing.x >= facing.y && facing.x >= facing.z {
        (extents.y, extents.z)
    } else if facing.y >= facing.z {
        (extents.x, extents.z)
    } else {
        (extents.x, extents.y)
    };

    f64::from(first.max(second)) * 0.5
}

fn voxel_size_start(snapshot: &dyn SnapshotReads, view: &ViewProjection) -> Option<SizeEditStart> {
    let part = snapshot.active_part()?;
    let mesh = snapshot.object_facts(part)?.mesh?;
    let mesh_path = snapshot.animated_owner_path(AnimatedOwner::Mesh(mesh))?;
    let path = PropertyPath::parse(&format!("{mesh_path}.remesh_voxel_size")).ok()?;
    let stored = snapshot.property_reading(&path)?.value?.as_float()?;
    let object_to_world = snapshot.world_matrix(part)?;
    let world_to_object = Mat3::from_mat4(object_to_world.inverse());
    let toward_viewer = world_to_object * (view.camera.rotation() * Vec3::Z);
    let largest = largest_voxel_metres(own_extents(snapshot, part, object_to_world)?, toward_viewer);
    let finest = largest / MOST_GRID_LINES;
    let range = [finest.max(SMALLEST_VOXEL_METRES), largest];

    (largest > 0.0).then(|| SizeEditStart {
        operator: OperatorId::OBJECT_VOXEL_SIZE_EDIT,
        target: path,
        motion: SizeMotion::Linear { change_per_pixel: -finest * VOXEL_SHARE_PER_PIXEL },
        range,
        initial: stored.max(range[0]).min(range[1]),
        readout: SizeReadout::Length { label: "Voxel Size", units: snapshot.unit_settings().clone() },
        dotted_brush: None,
    })
}

fn detail_size_start(snapshot: &dyn SnapshotReads) -> Option<SizeEditStart> {
    let settings = &snapshot.paint_modes().sculpt_settings;
    let (field, stored, range, change_per_pixel, readout) = match settings.detail_type_method {
        SculptDetailTypeMethod::Constant | SculptDetailTypeMethod::Manual => (
            "constant_detail_resolution",
            settings.constant_detail_resolution,
            [1.0, 500.0],
            DETAIL_PER_PIXEL,
            SizeReadout::Decimal { label: "Resolution" },
        ),
        SculptDetailTypeMethod::Brush => (
            "detail_percent",
            settings.detail_percent,
            [0.5, 100.0],
            -DETAIL_PER_PIXEL,
            SizeReadout::Percent { label: "Detail Percentage" },
        ),
        SculptDetailTypeMethod::Relative => (
            "detail_size",
            settings.detail_size,
            [0.5, 40.0],
            -DETAIL_PER_PIXEL,
            SizeReadout::Decimal { label: "Detail Size" },
        ),
    };

    Some(SizeEditStart {
        operator: OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT,
        target: PropertyPath::parse(&format!("scene.tool_settings.sculpt.{field}")).ok()?,
        motion: SizeMotion::Linear { change_per_pixel },
        range,
        initial: f64::from(stored),
        readout,
        dotted_brush: None,
    })
}

fn unified_curves_diameter(snapshot: &dyn SnapshotReads) -> Option<i64> {
    let read = |identifier: &str| {
        snapshot.property_value(&PropertyPath::parse(&format!("{UNIFIED_CURVES_BRUSH}.{identifier}")).ok()?)
    };
    if read("use_unified_size")? != PropertyValue::Boolean(true) {
        return None;
    }

    match read("size")? {
        PropertyValue::Int(diameter) => Some(diameter),
        _ => None,
    }
}

fn minimum_distance_start(snapshot: &dyn SnapshotReads, pixels_per_point: f32) -> Option<SizeEditStart> {
    let brush = snapshot.active_brush(PaintMode::SculptCurves)?;
    let diameter_pixels = unified_curves_diameter(snapshot).unwrap_or(i64::from(brush.common.size));
    let curves_to_world = snapshot.world_matrix(snapshot.active_part()?)?;
    let stored = f64::from(brush.curves_sculpt.minimum_distance);

    Some(SizeEditStart {
        operator: OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT,
        target: PropertyPath::parse(MINIMUM_DISTANCE).ok()?,
        motion: SizeMotion::Doubling { pixels: POINTS_PER_DOUBLING * f64::from(pixels_per_point) },
        range: [0.0, f64::from(f32::MAX)],
        initial: if stored > 0.0 { stored } else { FIRST_MINIMUM_DISTANCE_METRES },
        readout: SizeReadout::Length { label: "Minimum Distance", units: snapshot.unit_settings().clone() },
        dotted_brush: Some(DottedBrush { radius_pixels: diameter_pixels as f32 * 0.5, curves_to_world }),
    })
}

pub fn size_edit_polls(snapshot: &dyn SnapshotReads, operator: OperatorId) -> bool {
    let mode = snapshot.mode_facts().mode;

    match operator {
        OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT => {
            mode == ObjectMode::Sculpt && snapshot.tool_mode_facts().dynamic_topology
        }
        OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT => {
            mode == ObjectMode::SculptCurves
                && snapshot
                    .active_brush(PaintMode::SculptCurves)
                    .is_some_and(|brush| brush.common.curves_sculpt_brush_type == BrushCurvesSculptBrushType::Density)
        }
        _ => true,
    }
}

pub fn size_edit_start(
    snapshot: &dyn SnapshotReads,
    operator: OperatorId,
    view: &ViewProjection,
    pixels_per_point: f32,
) -> Option<SizeEditStart> {
    if !size_edit_polls(snapshot, operator) {
        return None;
    }

    match operator {
        OperatorId::OBJECT_VOXEL_SIZE_EDIT => voxel_size_start(snapshot, view),
        OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT => detail_size_start(snapshot),
        OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT => minimum_distance_start(snapshot, pixels_per_point),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXACT: f64 = 1e-9;

    fn minimum_distance_path() -> PropertyPath {
        PropertyPath::parse(MINIMUM_DISTANCE).unwrap_or_else(|error| panic!("{MINIMUM_DISTANCE}: {error}"))
    }

    fn start(motion: SizeMotion, initial: f64, range: [f64; 2]) -> SizeEditStart {
        SizeEditStart {
            operator: OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT,
            target: minimum_distance_path(),
            motion,
            range,
            initial,
            readout: SizeReadout::Decimal { label: "Detail Size" },
            dotted_brush: None,
        }
    }

    fn assert_size(edit: &SizeEdit, expected: f64) {
        assert!((edit.current() - expected).abs() < EXACT, "{} is not {expected}", edit.current());
    }

    #[test]
    fn a_relative_detail_shrinks_to_the_right_and_stays_in_its_range() {
        let motion = SizeMotion::Linear { change_per_pixel: -DETAIL_PER_PIXEL };
        let mut edit = SizeEdit::started(start(motion, 12.0, [0.5, 40.0]), 100.0);

        edit.move_to(150.0, false);
        assert_size(&edit, 8.0);

        edit.move_to(1000.0, false);
        assert_size(&edit, 0.5);

        edit.move_to(-1000.0, false);
        assert_size(&edit, 40.0);
    }

    #[test]
    fn shift_moves_a_twentieth_from_where_it_was_pressed() {
        let motion = SizeMotion::Linear { change_per_pixel: DETAIL_PER_PIXEL };
        let mut edit = SizeEdit::started(start(motion, 10.0, [1.0, 500.0]), 0.0);

        edit.move_to(100.0, false);
        edit.move_to(200.0, true);
        assert_size(&edit, 18.4);

        edit.move_to(300.0, true);
        assert_size(&edit, 18.8);

        edit.move_to(300.0, false);
        assert_size(&edit, 34.0);
    }

    #[test]
    fn the_minimum_distance_doubles_every_two_hundred_points() {
        let mut edit =
            SizeEdit::started(start(SizeMotion::Doubling { pixels: 400.0 }, 0.01, [0.0, f64::from(f32::MAX)]), 50.0);

        edit.move_to(450.0, false);
        assert_size(&edit, 0.02);

        edit.move_to(-350.0, true);
        assert_size(&edit, 0.005);
    }

    #[test]
    fn the_largest_voxel_is_half_the_longer_side_of_the_face_seen() {
        let extents = Vec3::new(2.0, 4.0, 6.0);

        assert_eq!(largest_voxel_metres(extents, Vec3::X), 3.0);
        assert_eq!(largest_voxel_metres(extents, Vec3::NEG_Y), 3.0);
        assert_eq!(largest_voxel_metres(extents, Vec3::new(0.1, 0.2, -0.9)), 2.0);
    }

    #[test]
    fn a_confirmed_minimum_distance_sets_the_brush_setting() {
        let edit = SizeEdit::started(start(SizeMotion::Doubling { pixels: 1.0 }, 0.25, [0.0, 1.0]), 0.0);

        assert!(matches!(
            edit.committed_action(),
            Action::Data(DataAction::SetProperty { path, value: PropertyValue::Float(chosen), gesture: None, .. })
                if path == minimum_distance_path() && chosen == 0.25
        ));
    }
}
