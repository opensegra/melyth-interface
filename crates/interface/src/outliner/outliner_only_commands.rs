use crate::outliner::outliner_operator::BoxSelectMode;
use crate::outliner::outliner_own_selection::OutlinerOwnSelection;
use melyth_action_values::rigging::outliner_drops::DroppedRow;
use melyth_actions::outliner_view::OutlinerShownRow;
use melyth_actions::outliner_view::outliner_element::OutlinerElement;
use melyth_actions::production::production_action::OutlinerBoxMode;

pub fn box_mode_of(mode: BoxSelectMode) -> OutlinerBoxMode {
    match mode {
        BoxSelectMode::Set => OutlinerBoxMode::Set,
        BoxSelectMode::Add => OutlinerBoxMode::Add,
        BoxSelectMode::Subtract => OutlinerBoxMode::Sub,
    }
}

pub fn dropped_row(row: &OutlinerShownRow, own_selection: &OutlinerOwnSelection) -> Option<DroppedRow> {
    match row.element {
        OutlinerElement::Object { id } if own_selection.objects.contains(&id) => {
            Some(DroppedRow::Object { id, from: row.container })
        }
        OutlinerElement::Collection { id } if own_selection.collections.contains(&id) => {
            Some(DroppedRow::Collection { id })
        }
        _ => None,
    }
}
