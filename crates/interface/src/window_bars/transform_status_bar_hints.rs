use melyth_engine_session::transform_shown::ShownModalItem;
use crate::window_bars::transform_status_hints::transform_status_hints;

use crate::window_bars::melyth_window_bars_snapshot::status_hint_of;
use crate::window_bars::status_bar_snapshot::StatusHint;

pub fn transform_status_bar_hints(items: &[ShownModalItem]) -> Vec<StatusHint> {
    transform_status_hints(items).iter().map(status_hint_of).collect()
}
