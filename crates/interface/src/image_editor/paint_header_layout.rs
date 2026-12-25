use crate::app_windows::app_window_snapshot::ListedEntry;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_controls::ImageEditorPress;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::image_editor::image_editor_snapshot::{ImageEditorSnapshot, PaintHeaderRow};
use crate::image_editor::image_forms::{DrawnRows, ImageForm, PAINT_HEADER_FORM};

const ROWS_LIST: &str = "paint.rows";
const POPOVERS_LIST: &str = "paint.popovers";
const POPOVER_LOOK: &str = "form.popover";
const COLOUR_ROW: &str = "colour";
const PROPERTY_ROW: &str = "property";
const FLAG_ROW: &str = "flag";
const SLIDER_STEP: f64 = 0.01;

pub fn paint_row_of<'snapshot>(
    snapshot: &'snapshot ImageEditorSnapshot,
    path: &str,
) -> Option<&'snapshot PaintHeaderRow> {
    snapshot.paint_header.iter().find(|row| row.path == path)
}

pub fn colour_of(row: &PaintHeaderRow) -> [f32; 4] {
    let ShownValue::Reals(rgb) = &row.value else { return [0.0, 0.0, 0.0, 1.0] };

    [0, 1, 2, 3].map(|index| rgb.get(index).copied().unwrap_or(1.0) as f32)
}

fn number_control(control: &PropertyControl) -> Option<PropertyControl> {
    let (minimum, maximum, step, precision) = match control {
        PropertyControl::Number { minimum, maximum, step, precision, .. } => (*minimum, *maximum, *step, *precision),
        PropertyControl::Slider { minimum, maximum, precision, .. } => (*minimum, *maximum, SLIDER_STEP, *precision),
        _ => return None,
    };

    Some(PropertyControl::Number { minimum, maximum, step, precision, unit: None, soft_range: None })
}

fn entry_of(row: &PaintHeaderRow, detail: &str) -> ListedEntry {
    ListedEntry { id: row.path.clone(), label: row.label.clone(), detail: detail.to_owned(), enabled: true, picture: 0 }
}

fn supplied_row(form: ImageForm, row: &PaintHeaderRow) -> (ImageForm, Option<ListedEntry>) {
    let path = row.path.as_str();

    match (&row.control, &row.value) {
        (PropertyControl::Colour { .. }, _) => {
            let colour = ShownValue::Reals(colour_of(row).map(f64::from).to_vec());
            let control = PropertyControl::Colour { has_alpha: false };

            (form.controlled(path, control, colour), Some(entry_of(row, COLOUR_ROW)))
        }
        (PropertyControl::Choice { options, .. }, ShownValue::Choice(current)) => {
            let control = PropertyControl::Choice { options: options.clone(), expanded: false };

            (form.controlled(path, control, ShownValue::Choice(current.clone())), Some(entry_of(row, PROPERTY_ROW)))
        }
        (_, ShownValue::Flag(on)) => {
            let operation = PressedOperation::ImagePress(ImageEditorPress::PaintFlag { path: row.path.clone() });
            let flagged = form
                .keyed(path, operation)
                .looking(&format!("{path}.look"), RowLook::PLAIN.pressed(*on))
                .texted(&format!("{path}.icon"), row.icon.as_deref().unwrap_or_default());

            (flagged, Some(entry_of(row, FLAG_ROW)))
        }
        (control, ShownValue::Real(number)) => supplied_number(form, row, control, *number),
        (control, ShownValue::Whole(whole)) => supplied_number(form, row, control, *whole as f64),
        _ => (form, None),
    }
}

fn supplied_number(
    form: ImageForm,
    row: &PaintHeaderRow,
    control: &PropertyControl,
    number: f64,
) -> (ImageForm, Option<ListedEntry>) {
    let Some(control) = number_control(control) else { return (form, None) };

    (form.controlled(&row.path, control, ShownValue::Real(number)), Some(entry_of(row, PROPERTY_ROW)))
}

pub fn paint_header_rows(snapshot: &ImageEditorSnapshot) -> DrawnRows {
    let mut form = ImageForm::default().looking(POPOVER_LOOK, RowLook::PLAIN.with_arrow());
    let mut rows = Vec::with_capacity(snapshot.paint_header.len());
    let mut popovers = Vec::with_capacity(snapshot.paint_popovers.len());

    for row in &snapshot.paint_header {
        let (supplied, entry) = supplied_row(form, row);

        form = supplied;
        rows.extend(entry);
    }

    for (panel, title) in &snapshot.paint_popovers {
        let operation = PressedOperation::ImagePress(ImageEditorPress::PaintPopover { panel: panel.clone() });
        let id = operation.control_id();

        form = form.keyed(&id, operation);
        popovers.push(ListedEntry { id, label: title.clone(), detail: String::new(), enabled: true, picture: 0 });
    }

    form.listed(ROWS_LIST, rows).listed(POPOVERS_LIST, popovers).drawn(PAINT_HEADER_FORM)
}
