use std::collections::BTreeSet;

use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_render_core::interface_icons::icon_atlas_pack::packed_icon_atlas;

use crate::host_error::HostError;

pub(super) fn supply_icons(
    surface: &mut RetainedWindow,
    supplied: &mut BTreeSet<String>,
    wanted: BTreeSet<String>,
    pixels_per_point: f32,
) -> Result<(), HostError> {
    if wanted.is_subset(supplied) {
        return Ok(());
    }

    supplied.extend(wanted);

    let packed = packed_icon_atlas(supplied, pixels_per_point)?;
    let atlas = packed.atlas;

    surface.set_icon_atlas(&atlas.rgba, atlas.width_pixels, atlas.height_pixels, atlas.cells)?;

    Ok(())
}
