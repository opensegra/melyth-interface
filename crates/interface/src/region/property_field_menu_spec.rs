use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::region::property_animation_rows::{PropertyAnimationFacts, property_animation_rows};
use crate::region::property_field_menu::{COPY_DATA_PATH_ROW, COPY_FULL_DATA_PATH_ROW, MENU_TITLE, UNSET_PROPERTY_ROW};
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::point_rect::PointRect;

const MENU_WIDTH_POINTS: f32 = 260.0;
const UNSET_PROPERTY_TITLE: &str = "Unset Property";
const COPY_DATA_PATH_TITLE: &str = "Copy Data Path";
const COPY_FULL_DATA_PATH_TITLE: &str = "Copy Full Data Path";

fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

pub fn property_field_menu_spec(
    path: &str,
    facts: PropertyAnimationFacts,
    anchor: PointRect,
    confine: PointRect,
) -> PopupSpec {
    let copy_row = |key: &str, label: &str, with_root: bool, starts_group: bool| MenuRow {
        key: key.to_owned(),
        label: label.to_owned(),
        operation: Some(ChoiceMenuOperation::Region(PressedOperation::CopyDataPath {
            path: path.to_owned(),
            with_root,
        })),
        starts_group,
        ..MenuRow::default()
    };
    let mut rows = property_animation_rows(path, facts);
    let follows_animation = !rows.is_empty();

    rows.extend([
        MenuRow {
            key: UNSET_PROPERTY_ROW.to_owned(),
            label: UNSET_PROPERTY_TITLE.to_owned(),
            operation: Some(ChoiceMenuOperation::Region(PressedOperation::UnsetProperty { path: path.to_owned() })),
            starts_group: follows_animation,
            ..MenuRow::default()
        },
        copy_row(COPY_DATA_PATH_ROW, COPY_DATA_PATH_TITLE, false, true),
        copy_row(COPY_FULL_DATA_PATH_ROW, COPY_FULL_DATA_PATH_TITLE, true, false),
        MenuRow {
            key: OperatorId::WM_DOC_VIEW_MANUAL_UI_CONTEXT.idname().to_owned(),
            label: "Online Manual".to_owned(),
            starts_group: true,
            operation: Some(ChoiceMenuOperation::Region(PressedOperation::PropertyManual { path: path.to_owned() })),
            ..MenuRow::default()
        },
    ]);

    PopupSpec {
        anchor: spec_rect(anchor),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(MENU_TITLE.to_owned()),
            rows,
            width_points: Some(MENU_WIDTH_POINTS),
            ..MenuListSpec::default()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_offers_unset_and_both_data_path_copies_as_typed_rows() {
        let bounds = PointRect::new(0.0, 0.0, 1200.0, 800.0);
        let path = "objects[\"Cube\"].location[2]";
        let spec = property_field_menu_spec(path, PropertyAnimationFacts::default(), bounds, bounds);

        let PopupContent::MenuList(list) = &spec.content else { panic!("a property field menu is a menu list") };

        assert_eq!(list.rows.len(), 4);
        assert_eq!(
            list.rows[3].operation,
            Some(ChoiceMenuOperation::Region(PressedOperation::PropertyManual { path: path.to_owned() }))
        );
        assert_eq!(list.rows[0].key, UNSET_PROPERTY_ROW);
        assert!(list.rows.iter().all(|row| row.enabled && row.arrives.is_none()));
        assert_eq!(
            list.rows[1].operation,
            Some(ChoiceMenuOperation::Region(PressedOperation::CopyDataPath {
                path: path.to_owned(),
                with_root: false
            }))
        );
        assert_eq!(
            list.rows[2].operation,
            Some(ChoiceMenuOperation::Region(PressedOperation::CopyDataPath {
                path: path.to_owned(),
                with_root: true
            }))
        );
        assert!(list.rows[1].starts_group);
    }
}
