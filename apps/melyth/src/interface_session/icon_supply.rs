use std::collections::BTreeSet;

use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_render_core::interface_icons::icon_atlas_pack::packed_icon_atlas;
use melyth_render_core::interface_icons::icon_set::drawn_icon_revision;

use crate::host_error::HostError;

#[derive(Default)]
pub struct SuppliedIcons {
    pub names: BTreeSet<String>,
    drawn_revision: u64,
}

pub(super) fn supply_icons(
    surface: &mut RetainedWindow,
    supplied: &mut SuppliedIcons,
    wanted: BTreeSet<String>,
    pixels_per_point: f32,
) -> Result<(), HostError> {
    let drawn_revision = drawn_icon_revision();
    if supplied.drawn_revision == drawn_revision && wanted.is_subset(&supplied.names) {
        return Ok(());
    }

    supplied.names.extend(wanted);

    let packed = packed_icon_atlas(&supplied.names, pixels_per_point)?;
    let atlas = packed.atlas;

    surface.set_icon_atlas(&atlas.rgba, atlas.width_pixels, atlas.height_pixels, atlas.cells)?;
    supplied.drawn_revision = drawn_revision;

    Ok(())
}
