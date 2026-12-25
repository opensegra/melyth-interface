use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use super::*;
use crate::panels::panel_row::PanelRow;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportActiveObject;

const CUBE: &str = "objects[\"Cube\"]";

fn snapshot_with(mode: &str, four_d: bool, locked: bool) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::default();

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked });
    snapshot.panels.values.insert(format!("{CUBE}.rotation_mode"), ShownValue::Choice(mode.to_owned()));
    snapshot.panels.values.insert(format!("{CUBE}.lock_rotations_4d"), ShownValue::Flag(four_d));

    snapshot
}

fn columns_of(row: &PanelRow) -> (&[PanelRow], &[PanelRow]) {
    let PanelRow::Split { factor, children } = row else { panic!("a value and lock split, not {row:?}") };
    let [
        PanelRow::Column { children: values, aligned: true, .. },
        PanelRow::Column { children: locks, aligned: true, .. },
    ] = children.as_slice()
    else {
        panic!("two aligned columns, not {children:?}")
    };

    assert_eq!(*factor, 0.8, "v3d_transform_butsR splits at 0.8");

    (values, locks)
}

fn label_of(row: &PanelRow) -> Option<&str> {
    match row {
        PanelRow::Label { text, .. } => Some(text),
        _ => None,
    }
}

fn number_of(row: &PanelRow) -> (String, String, Option<String>, bool) {
    let PanelRow::Property { field, label, control: PropertyControl::Number { unit, .. }, enabled, .. } = row else {
        panic!("a number field, not {row:?}")
    };

    (field.path().to_owned(), label.clone(), unit.clone(), *enabled)
}

fn lock_of(row: &PanelRow) -> (String, Option<String>) {
    let PanelRow::Property { field, control: PropertyControl::Toggle, icon, .. } = row else {
        panic!("a lock toggle, not {row:?}")
    };

    (field.path().to_owned(), icon.clone())
}

#[test]
fn location_is_a_titled_full_width_column_beside_its_padlocks() {
    let panel = object_transform_panel(&snapshot_with("XYZ", false, false));
    let (values, locks) = columns_of(&panel.body[0]);

    assert_eq!(panel.id, TRANSFORM_PANEL_ID);
    assert_eq!(label_of(&values[0]), Some("Location:"));
    assert_eq!(
        values[1..].iter().map(number_of).collect::<Vec<_>>(),
        ["X", "Y", "Z"]
            .iter()
            .enumerate()
            .map(|(element, axis)| (
                format!("{CUBE}.location[{element}]"),
                (*axis).to_owned(),
                Some("LENGTH".to_owned()),
                true
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(label_of(&locks[0]), Some(""));
    assert_eq!(
        locks[1..].iter().map(lock_of).collect::<Vec<_>>(),
        (0..3)
            .map(|element| (format!("{CUBE}.lock_location[{element}]"), Some(LOCK_ICON.to_owned())))
            .collect::<Vec<_>>()
    );
}

#[test]
fn an_euler_rotation_reads_radians_shown_in_degrees_and_the_mode_menu_follows() {
    let panel = object_transform_panel(&snapshot_with("XYZ", false, false));
    let (values, locks) = columns_of(&panel.body[1]);

    assert_eq!(label_of(&values[0]), Some("Rotation:"));
    assert_eq!(number_of(&values[1]).0, format!("{CUBE}.rotation_euler[0]"));
    assert_eq!(number_of(&values[1]).2.as_deref(), Some("ROTATION"));
    assert_eq!(locks.len(), 4);

    let PanelRow::Property { field, label, control: PropertyControl::Choice { options, expanded: false }, .. } =
        &panel.body[2]
    else {
        panic!("the rotation mode menu, not {:?}", panel.body[2])
    };

    assert_eq!(field.path(), format!("{CUBE}.rotation_mode"));
    assert!(label.is_empty());
    assert_eq!(options.len(), 8);
    assert_eq!(options[0].identifier, "QUATERNION");
}

#[test]
fn a_quaternion_shows_w_x_y_z_and_the_4l_lock_column() {
    let unlocked = object_transform_panel(&snapshot_with("QUATERNION", false, false));
    let (values, locks) = columns_of(&unlocked.body[1]);

    assert_eq!(values.len(), 5);
    assert_eq!(number_of(&values[1]), (format!("{CUBE}.rotation_quaternion[0]"), "W".to_owned(), None, true));
    assert!(matches!(&locks[0], PanelRow::Property { label, control: PropertyControl::Toggle, .. } if label == "4L"));
    assert_eq!(label_of(&locks[1]), Some(""), "W has no padlock until 4L is on");
    assert_eq!(lock_of(&locks[2]).0, format!("{CUBE}.lock_rotation[0]"));

    let four_d = object_transform_panel(&snapshot_with("QUATERNION", true, false));
    let (_, locks) = columns_of(&four_d.body[1]);

    assert_eq!(lock_of(&locks[1]).0, format!("{CUBE}.lock_rotation_w"));
}

#[test]
fn an_axis_angle_shows_its_angle_in_degrees() {
    let panel = object_transform_panel(&snapshot_with("AXIS_ANGLE", false, false));
    let (values, _) = columns_of(&panel.body[1]);

    assert_eq!(number_of(&values[1]).2.as_deref(), Some("ROTATION"));
    assert_eq!(number_of(&values[2]).2, None);
}

#[test]
fn scale_has_padlocks_and_dimensions_do_not() {
    let panel = object_transform_panel(&snapshot_with("XYZ", false, false));
    let (values, locks) = columns_of(&panel.body[3]);

    assert_eq!(label_of(&values[0]), Some("Scale:"));
    assert_eq!(lock_of(&locks[3]).0, format!("{CUBE}.lock_scale[2]"));

    let PanelRow::Column { children, aligned: true, .. } = &panel.body[4] else {
        panic!("dimensions are one aligned column, not {:?}", panel.body[4])
    };

    assert_eq!(label_of(&children[0]), Some("Dimensions:"));
    assert_eq!(number_of(&children[3]).0, format!("{CUBE}.dimensions[2]"));
}

#[test]
fn a_locked_object_greys_every_field() {
    let panel = object_transform_panel(&snapshot_with("XYZ", false, true));
    let (values, _) = columns_of(&panel.body[0]);

    assert!(values[1..].iter().all(|row| !number_of(row).3));
}

#[test]
fn no_active_object_asks_for_one() {
    let panel = object_transform_panel(&ViewportChromeSnapshot::default());

    assert_eq!(label_of(&panel.body[0]), Some("Select an object to see its transform."));
}
