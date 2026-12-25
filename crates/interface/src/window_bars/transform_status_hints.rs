use std::collections::HashMap;

use melyth_engine_session::modal_hints::{ModalHint, TransformModalHints};
use melyth_engine_session::transform_shown::ShownModalItem;

pub fn transform_status_hints(items: &[ShownModalItem]) -> Vec<ModalHint> {
    let shown: Vec<String> = items.iter().map(|shown_item| shown_item.modal_item.keymap_name().to_owned()).collect();
    let toggled: HashMap<String, bool> = items
        .iter()
        .filter_map(|shown_item| shown_item.is_on.map(|is_on| (shown_item.modal_item.keymap_name().to_owned(), is_on)))
        .collect();

    TransformModalHints::hints_toggled(&shown, &toggled)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use melyth_engine_session::transform_shown::TransformModalItem;

    #[test]
    fn every_item_has_its_own_keymap_name() {
        let items = [
            TransformModalItem::Confirm,
            TransformModalItem::Cancel,
            TransformModalItem::AxisX,
            TransformModalItem::AxisY,
            TransformModalItem::AxisZ,
            TransformModalItem::PlaneX,
            TransformModalItem::PlaneY,
            TransformModalItem::PlaneZ,
            TransformModalItem::ClearConstraints,
            TransformModalItem::SetSnapBase,
            TransformModalItem::SetSnapBaseOff,
            TransformModalItem::SnapInvert,
            TransformModalItem::SnapToggle,
            TransformModalItem::AddSnapPoint,
            TransformModalItem::RemoveSnapPoint,
            TransformModalItem::ProportionalSizeUp,
            TransformModalItem::ProportionalSizeDown,
            TransformModalItem::ProportionalSize,
            TransformModalItem::Move,
            TransformModalItem::Rotate,
            TransformModalItem::Trackball,
            TransformModalItem::Resize,
            TransformModalItem::AutomaticConstraint,
            TransformModalItem::AutomaticConstraintPlane,
            TransformModalItem::Precision,
            TransformModalItem::Navigate,
            TransformModalItem::VertexEdgeSlide,
            TransformModalItem::SlideClamp,
            TransformModalItem::SlideEven,
            TransformModalItem::SlideFlipped,
        ];
        let names: HashSet<&str> = items.iter().map(|modal_item| modal_item.keymap_name()).collect();

        assert_eq!(names.len(), items.len());
        assert_eq!(TransformModalItem::Confirm.keymap_name(), "CONFIRM");
        assert_eq!(TransformModalItem::Move.keymap_name(), "TRANSLATE");
    }

    #[test]
    fn confirm_and_cancel_become_status_hints() {
        let items = [
            ShownModalItem { modal_item: TransformModalItem::Confirm, is_on: None },
            ShownModalItem { modal_item: TransformModalItem::Cancel, is_on: None },
        ];

        assert!(!transform_status_hints(&items).is_empty());
    }
}
