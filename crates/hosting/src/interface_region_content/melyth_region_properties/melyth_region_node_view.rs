#[cfg(test)]
mod tests {
    use melyth_action_values::rigging::driver::node_socket::SocketValue;
    use melyth_actions::node_operations::operations::NodeOperation;
    use melyth_actions::node_operations::operations::SocketRef;
    use melyth_actions::node_operations::operations::SocketSide;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;
    use melyth_interface::panels::node_view_rows::remove_link_choice;
    use melyth_interface::region::melyth_region_node_view::link_edit_request;
    use melyth_interface::region::melyth_region_node_view::link_options_of;
    use melyth_interface::region::melyth_region_node_view::socket_edit_request;
    use melyth_actions::actions_nodes::NodeAction;
    use melyth_action_values::node_editor::node_link_menu::LinkMenu;
    use melyth_actions::operator_ids::Action;

    use melyth_action_values::node_editor::node_link_menu::LinkMenuColumn;
    use melyth_action_values::node_editor::node_link_menu::LinkMenuItem;

    #[test]
    fn a_strength_edit_sets_the_background_socket() {
        let request = socket_edit_request(7, 2, "Strength", &ShownValue::Real(2.0), None);

        assert_eq!(
            request,
            Some(Action::Node(NodeAction::EditNodes {
                tree: 7,
                operation: NodeOperation::SetSocketValue {
                    socket: SocketRef { node: 2, socket: "Strength".to_owned() },
                    side: SocketSide::Input,
                    setting: SocketValue::Float(2.0),
                },
                gesture: None,
            }))
        );
    }

    #[test]
    fn link_choices_round_trip_into_node_edits() {
        let menu = LinkMenu {
            columns: vec![LinkMenuColumn {
                title: "Shader".to_owned(),
                items: vec![LinkMenuItem {
                    idname: "ShaderNodeBackground".to_owned(),
                    group: None,
                    output: "Background".to_owned(),
                    title: "Background".to_owned(),
                    node: None,
                }],
            }],
            linked: true,
        };
        let options = link_options_of(&menu, true);
        let chosen = &options[0].identifier;
        let linked = link_edit_request(4, 0, "Surface", chosen);
        let removed = link_edit_request(4, 0, "Surface", remove_link_choice());

        assert_eq!(options.len(), 2);
        assert!(matches!(
            linked,
            Action::Node(NodeAction::EditNodes { operation: NodeOperation::LinkToInput { ref idname, .. }, .. })
                if idname == "ShaderNodeBackground"
        ));
        assert!(matches!(
            removed,
            Action::Node(NodeAction::EditNodes { operation: NodeOperation::RemoveInputNodes { .. }, .. })
        ));
    }

    #[test]
    fn colours_keep_an_opaque_alpha() {
        let request = socket_edit_request(7, 2, "Color", &ShownValue::Reals(vec![0.5, 0.5, 0.5]), Some(4));
        let Some(Action::Node(NodeAction::EditNodes {
            operation: NodeOperation::SetSocketValue { setting: SocketValue::Rgba(channels), .. },
            ..
        })) = request
        else {
            panic!("a colour edit must set an Rgba socket value");
        };

        assert_eq!(channels[3], 1.0);
    }
}
