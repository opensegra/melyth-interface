use melyth_action_values::operator_connection::OperatorId;

const VIEWPORT_ONLY_OPERATIONS: [&str; 1] = [OperatorId::SCREEN_REGION_QUADVIEW.idname()];
const UNOWNED_OPERATIONS: [(&str, &str); 3] = [
    ("USERPREF_MT_save_load", "wm.read_factory_userpref.use_factory_startup_app_template_only"),
    ("TOPBAR_MT_blender_system", OperatorId::WM_DEBUG_MENU.idname()),
    ("TOPBAR_MT_blender_system", OperatorId::WM_OPERATOR_PRESETS_CLEANUP.idname()),
];

pub fn hidden_operations_of(menu: &str, drawn_in_viewport: bool) -> Vec<String> {
    let mut hidden: Vec<String> = Vec::new();

    if !drawn_in_viewport {
        hidden.extend(VIEWPORT_ONLY_OPERATIONS.iter().map(|operation| (*operation).to_owned()));
    }

    hidden.extend(
        UNOWNED_OPERATIONS.iter().filter(|(owner, _)| *owner == menu).map(|(_, operation)| (*operation).to_owned()),
    );

    hidden.sort_unstable();
    hidden.dedup();

    hidden
}

pub fn hidden_operations_in(menu: &str, drawn_in_viewport: bool, also_hidden: &[String]) -> Vec<String> {
    let mut hidden = hidden_operations_of(menu, drawn_in_viewport);

    hidden.extend(also_hidden.iter().cloned());
    hidden.sort_unstable();
    hidden.dedup();

    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_outside_the_viewport_hides_the_quad_view_row() {
        assert_eq!(hidden_operations_of("VIEW3D_MT_view", true), Vec::<String>::new());
        assert_eq!(
            hidden_operations_of("IMAGE_MT_view", false),
            vec![OperatorId::SCREEN_REGION_QUADVIEW.idname().to_owned()]
        );
    }

    #[test]
    fn a_menu_hides_the_operations_it_was_given_beside_its_own() {
        let given = vec![
            OperatorId::VIEW3D_COPYBUFFER.idname().to_owned(),
            OperatorId::SCREEN_REGION_QUADVIEW.idname().to_owned(),
        ];

        assert_eq!(
            hidden_operations_in("IMAGE_MT_view", false, &given),
            vec![
                OperatorId::SCREEN_REGION_QUADVIEW.idname().to_owned(),
                OperatorId::VIEW3D_COPYBUFFER.idname().to_owned()
            ]
        );
        assert_eq!(hidden_operations_in("VIEW3D_MT_view", true, &[]), Vec::<String>::new());
    }

    #[test]
    fn the_preferences_menu_hides_the_row_only_an_app_template_draws() {
        assert_eq!(
            hidden_operations_of("USERPREF_MT_save_load", true),
            vec!["wm.read_factory_userpref.use_factory_startup_app_template_only".to_owned()]
        );
        assert_eq!(hidden_operations_of("USERPREF_MT_view", true), Vec::<String>::new());
    }

    #[test]
    fn the_application_menu_shows_install_application_template() {
        assert_eq!(hidden_operations_of("TOPBAR_MT_blender", true), Vec::<String>::new());
    }

    #[test]
    fn the_system_menu_hides_the_two_rows_with_nothing_to_act_on() {
        assert_eq!(
            hidden_operations_of("TOPBAR_MT_blender_system", true),
            vec![
                OperatorId::WM_DEBUG_MENU.idname().to_owned(),
                OperatorId::WM_OPERATOR_PRESETS_CLEANUP.idname().to_owned()
            ]
        );
    }
}
