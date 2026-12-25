use melyth_action_values::document::part::id::PartId;
use melyth_interface::data_browsers::melyth_data_browsers_snapshot::{shown_spreadsheet_part, spreadsheet_fetch};
use melyth_interface::view_state::spreadsheet_view_settings::SpreadsheetViewSettings;
use std::ops::Range;

use crate::ffi_host::melyth_engine::HostedEngine;

pub fn prepare_spreadsheet(
    engine: &mut HostedEngine,
    settings: &mut SpreadsheetViewSettings,
    wanted_rows: Range<usize>,
) {
    let part = shown_spreadsheet_part(engine.project(), settings);

    settings.is_pinned &= settings.shown_part.is_some_and(|kept| engine.project().part(PartId(kept)).is_some());
    if settings.shown_part != part {
        if let Some(released) = settings.shown_part.take() {
            engine.release_mesh_spreadsheet(PartId(released));
        }

        settings.shown_part = part;
    }

    if let Some(part) = part {
        engine.prepare_spreadsheet(spreadsheet_fetch(part, settings, wanted_rows));
    }
}
