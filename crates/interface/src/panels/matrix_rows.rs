use glam::{Mat3, Mat4, Quat, Vec3};
use melyth_action_values::grease_pencil::object_rotation::RotationMode;
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone, PropertyControl};
use melyth_interface_draw::property_units::DisplayUnit;

use crate::fields::panel_field::PanelField;
use crate::panels::enum_choices::{enum_choices_of, enum_options_of};
use crate::panels::panel_row::PanelRow;

pub const MATRIX_ROTATION_MODE: &str = "matrix.rotation_mode";

const ROTATION_MODE_PROPERTY: &str = "Object.rotation_mode";
const LABEL_SPLIT_FACTOR: f32 = 0.4;
const SHEAR_WARNING: &str = "Matrix has a shear";
const WARNING_ICON: &str = "ERROR";
const LEAST_SHEAR: f32 = 1e-5;
const UNIT_DECIMALS: u8 = 5;
const COEFFICIENT_DECIMALS: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownMatrix {
    pub matrix: Mat4,
    pub mode: RotationMode,
}

struct MatrixParts {
    location: Vec3,
    rotation: Quat,
    scale: Vec3,
    has_shear: bool,
}

pub fn rotation_mode_named(identifier: &str) -> Option<RotationMode> {
    let position = enum_choices_of(ROTATION_MODE_PROPERTY).iter().position(|choice| choice.identifier == identifier)?;

    RotationMode::ALL.get(position).copied()
}

pub fn rotation_mode_identifier(mode: RotationMode) -> &'static str {
    let position = RotationMode::ALL.iter().position(|listed| *listed == mode).unwrap_or_default();

    enum_choices_of(ROTATION_MODE_PROPERTY).get(position).map_or("", |choice| choice.identifier)
}

fn matrix_parts(matrix: Mat4) -> MatrixParts {
    let turned = Mat3::from_mat4(matrix);
    let side = if turned.determinant() < 0.0 { -1.0 } else { 1.0 };
    let axes = [turned.x_axis, turned.y_axis, turned.z_axis];
    let directions = axes.map(|axis| axis.normalize_or_zero() * side);
    let has_shear = [(0, 1), (0, 2), (1, 2)]
        .into_iter()
        .any(|(first, second): (usize, usize)| axes[first].dot(axes[second]).abs() > LEAST_SHEAR);

    MatrixParts {
        location: matrix.w_axis.truncate(),
        rotation: Quat::from_mat3(&Mat3::from_cols(directions[0], directions[1], directions[2])),
        scale: Vec3::from_array(std::array::from_fn(|index| directions[index].dot(axes[index]))),
        has_shear,
    }
}

fn shown_text(unit: DisplayUnit<'_>, number: f32) -> String {
    let decimals = if unit == DisplayUnit::Plain { COEFFICIENT_DECIMALS } else { UNIT_DECIMALS };

    unit.shown_real_text(f64::from(number), decimals)
}

fn split_row(label: &str, shown: PanelRow) -> PanelRow {
    PanelRow::Split {
        factor: LABEL_SPLIT_FACTOR,
        children: vec![
            PanelRow::StyledLabel {
                text: label.to_owned(),
                icon: None,
                alignment: LabelAlignment::Right,
                tone: LabelTone::Normal,
            },
            shown,
        ],
    }
}

fn number_column(numbers: Vec<(&str, String)>) -> PanelRow {
    let children =
        numbers.into_iter().map(|(label, text)| split_row(label, PanelRow::Label { text, icon: None })).collect();

    PanelRow::Column { children, aligned: true, heading: None }
}

fn axis_column(labels: [&'static str; 3], unit: DisplayUnit<'_>, numbers: [f32; 3]) -> PanelRow {
    number_column(labels.into_iter().zip(numbers.map(|number| shown_text(unit, number))).collect())
}

fn rotation_column(mode: RotationMode, rotation: Quat) -> PanelRow {
    if mode.is_euler() {
        return axis_column(["Rotation X", "Y", "Z"], DisplayUnit::Rotation, mode.euler_radians(rotation));
    }

    let (first, others) = if mode == RotationMode::AxisAngle {
        let (axis, angle) = rotation.to_axis_angle();
        let axis = if angle.abs() < f32::EPSILON { Vec3::Y } else { axis };

        (shown_text(DisplayUnit::Rotation, angle), axis)
    } else {
        (shown_text(DisplayUnit::Plain, rotation.w), rotation.xyz())
    };
    let [x, y, z] = others.to_array().map(|number| shown_text(DisplayUnit::Plain, number));

    number_column(vec![("Rotation W", first), ("X", x), ("Y", y), ("Z", z)])
}

pub fn matrix_rows(shown: &ShownMatrix) -> PanelRow {
    let parts = matrix_parts(shown.matrix);
    let mode = PanelRow::Property {
        field: PanelField::of(MATRIX_ROTATION_MODE.to_owned()),
        label: String::new(),
        control: PropertyControl::Choice { options: enum_options_of(ROTATION_MODE_PROPERTY), expanded: false },
        icon: None,
        enabled: true,
    };
    let warning = PanelRow::Label { text: SHEAR_WARNING.to_owned(), icon: Some(WARNING_ICON.to_owned()) };
    let columns = [
        axis_column(["Location X", "Y", "Z"], DisplayUnit::Length, parts.location.to_array()),
        rotation_column(shown.mode, parts.rotation),
        split_row("Mode", mode),
        axis_column(["Scale X", "Y", "Z"], DisplayUnit::Plain, parts.scale.to_array()),
    ];

    PanelRow::Boxed { children: parts.has_shear.then_some(warning).into_iter().chain(columns).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(matrix: Mat4, mode: RotationMode) -> String {
        format!("{:?}", matrix_rows(&ShownMatrix { matrix, mode }))
    }

    #[test]
    fn every_rotation_mode_is_named_as_its_choice() {
        for mode in RotationMode::ALL {
            assert_eq!(rotation_mode_named(rotation_mode_identifier(mode)), Some(mode));
        }

        assert_eq!(rotation_mode_identifier(RotationMode::AxisAngle), "AXIS_ANGLE");
        assert_eq!(rotation_mode_named("Other"), None);
    }

    #[test]
    fn a_mirrored_matrix_has_a_negative_scale_on_every_axis() {
        let parts = matrix_parts(Mat4::from_scale(Vec3::new(-2.0, 3.0, 4.0)));

        assert!(parts.scale.abs_diff_eq(Vec3::new(-2.0, -3.0, -4.0), 1e-5));
        assert!(!parts.has_shear);
    }

    #[test]
    fn the_numbers_follow_the_rotation_mode() {
        let matrix = Mat4::from_rotation_translation(Quat::from_rotation_z(90.0_f32.to_radians()), Vec3::X * 2.0);

        assert!(drawn(matrix, RotationMode::Xyz).contains("90°"));
        assert!(drawn(matrix, RotationMode::Xyz).contains("2 m"));
        assert!(drawn(matrix, RotationMode::Quaternion).contains("0.707"));
        assert!(!drawn(matrix, RotationMode::Xyz).contains(SHEAR_WARNING));
    }

    #[test]
    fn a_shear_is_named() {
        let sheared = Mat4::from_mat3(Mat3::from_cols(Vec3::X, Vec3::new(0.5, 1.0, 0.0), Vec3::Z));

        assert!(drawn(sheared, RotationMode::Xyz).contains(SHEAR_WARNING));
    }
}
