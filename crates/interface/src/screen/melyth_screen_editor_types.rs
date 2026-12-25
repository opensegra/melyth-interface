use crate::hit_path::menu_choice::{ChoiceMenuOperation, MenuChoice};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::PopupContent;
use crate::popup::popup_spec::PopupSpec;
use crate::screen::melyth_screen_tree::screen_editor_of_kind;
use crate::view_state::screen_entry::ScreenEntry;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::workspace::editor_type_choices::EditorTypeChoices;

pub const MENU_CONTROL_PREFIX: &str = "menu.editor_type|";

pub const CHOICE_AREA_MARK: char = '|';

pub const MENU_TITLE: &str = "Editor Type";

pub const MENU_WIDTH_POINTS: f32 = 220.0;

pub fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

pub fn editor_type_menu_control_id(area_id: i64) -> String {
    format!("{MENU_CONTROL_PREFIX}{area_id}")
}

pub fn editor_type_choice_key(operation: &str, area_id: i64) -> String {
    format!("{operation}{CHOICE_AREA_MARK}{area_id}")
}

pub fn editor_type_menu_spec(area_id: i64, below: PointRect, confine: PointRect) -> PopupSpec {
    let mut rows: Vec<MenuRow> = Vec::new();

    for choice in EditorTypeChoices::all() {
        if let Some(group) = &choice.heading {
            rows.push(MenuRow {
                key: group.clone(),
                label: group.clone(),
                heading: true,
                enabled: false,
                starts_group: !rows.is_empty(),
                ..MenuRow::default()
            });
        }

        let show = PressedOperation::ShowEditor { area: area_id, editor: choice.editor };

        rows.push(MenuRow {
            key: editor_type_choice_key(&choice.operation, area_id),
            label: choice.title.clone(),
            icon: Some(choice.icon.clone()),
            operation: Some(ChoiceMenuOperation::Session(show)),
            ..MenuRow::default()
        });
    }

    PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(MENU_TITLE.to_owned()),
            rows,
            width_points: Some(MENU_WIDTH_POINTS),
            ..MenuListSpec::default()
        }),
    }
}

pub fn shown_editor_chosen(entry: &mut ScreenEntry, choice: &MenuChoice) -> bool {
    let MenuChoice::Session(PressedOperation::ShowEditor { area, editor: kind }) = choice else { return false };
    let Some(editor) = screen_editor_of_kind(*kind) else { return false };

    entry.screen.show_editor_in_area(*area, &editor)
}
