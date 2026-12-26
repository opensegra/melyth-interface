use glam::Mat4;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::object_rotation::RotationMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::matrix_rows::{MATRIX_ROTATION_MODE, ShownMatrix, rotation_mode_identifier};
use crate::panels::properties_content::PropertiesContent;
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::read_property;

fn parent_inverse_of(engine: &dyn SnapshotReads, part: PartId) -> Option<Mat4> {
    let name = engine.object_facts(part)?.name;
    let numbers =
        read_property(engine, &format!("objects[\"{}\"].matrix_parent_inverse", quoted(&name)))?.as_floats()?;
    let columns = <[f64; 16]>::try_from(numbers).ok()?;

    Some(Mat4::from_cols_array(&columns.map(|number| number as f32)))
}

pub fn add_parent_inverse(
    engine: &dyn SnapshotReads,
    part: Option<PartId>,
    mode: RotationMode,
    content: &mut PropertiesContent,
) {
    let Some(matrix) = part.and_then(|part| parent_inverse_of(engine, part)) else { return };

    content.parent_inverse = Some(ShownMatrix { matrix, mode });
    content
        .local_values
        .push((MATRIX_ROTATION_MODE.to_owned(), ShownValue::Choice(rotation_mode_identifier(mode).to_owned())));
}
