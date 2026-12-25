#[cfg(test)]
mod tests {
    use melyth_interface_draw::point_rect::PointRect;
    use melyth_interface::hit_path::menu_choice::ChoiceMenuOperation;
    use melyth_interface::hit_path::pressed_operation::PressedOperation;
    use melyth_interface::popup::popup_spec::PopupContent;
    use melyth_interface::screen::melyth_screen_editor_types::editor_type_menu_spec;
    use melyth_screen_values::workspace::editor_type_choices::EditorTypeChoices;

    #[test]
    fn the_menu_offers_every_editor_the_window_can_show() {
        let bounds = PointRect::new(0.0, 0.0, 1200.0, 800.0);
        let spec = editor_type_menu_spec(1, bounds, bounds);
        let PopupContent::MenuList(list) = &spec.content else { panic!("an editor type menu is a menu list") };

        assert!(list.rows.len() > EditorTypeChoices::all().len());
        assert!(list.rows.iter().any(|row| row.label == "3D Viewport"));
        assert!(list.rows.iter().any(|row| row.heading));
    }

    #[test]
    fn a_chosen_row_carries_the_editor_and_the_area_it_shows_it_in() {
        let bounds = PointRect::new(0.0, 0.0, 1200.0, 800.0);
        let spec = editor_type_menu_spec(5, bounds, bounds);
        let PopupContent::MenuList(list) = &spec.content else { panic!("an editor type menu is a menu list") };

        let outliner = list
            .rows
            .iter()
            .find(|row| row.label == "Outliner")
            .unwrap_or_else(|| panic!("the menu offers an outliner"));

        assert!(matches!(
            &outliner.operation,
            Some(ChoiceMenuOperation::Session(PressedOperation::ShowEditor { area: 5, .. }))
        ));
        assert!(list.rows.iter().filter(|row| row.heading).all(|row| row.operation.is_none()));
    }
}
