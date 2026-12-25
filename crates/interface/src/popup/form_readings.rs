use melyth_interface_draw::point_rect::PointRect;

use crate::popup::form_rows::FormRow;
use crate::popup::popup_colours::{menu_text, menu_text_dimmed};
use crate::popup::popup_painter::PopupPainter;

pub const READING_INDENT_POINTS: f32 = 12.0;

fn reading_of<'rows>(rows: &'rows [FormRow], wanted: &str) -> Option<&'rows str> {
    rows.iter().find_map(|row| match row {
        FormRow::Reading { key, reading, .. } if key == wanted => Some(reading.as_str()),
        _ => None,
    })
}

pub fn adopt_readings(shown: &mut [FormRow], fresh: &[FormRow]) -> bool {
    let mut changed = false;

    for row in shown.iter_mut() {
        let FormRow::Reading { key, reading, .. } = row else { continue };
        let Some(latest) = reading_of(fresh, key) else { continue };

        if reading != latest {
            latest.clone_into(reading);
            changed = true;
        }
    }

    changed
}

pub fn paint_reading(painter: &mut PopupPainter, line: PointRect, label: &str, reading: &str, indented: bool) {
    let label_left = line.x + if indented { READING_INDENT_POINTS } else { 0.0 };
    let reading_left = painter.text_right_in(line, line.max_x(), reading, menu_text());
    let label_room = PointRect::new(line.x, line.y, (reading_left - line.x).max(0.0), line.height);

    painter.text_in(label_room, label_left, label, menu_text_dimmed());
}
