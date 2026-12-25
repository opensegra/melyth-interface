#[test]
fn window_facts_carry_the_sidebar_workspaces_and_build_modal_hints() {
    use melyth_interface::window_bars::status_bar_snapshot::HintInput;
    use melyth_interface::window_bars::window_bar_icons::{MOUSE_LEFT_ICON, OPTION_KEY_ICON};
    use melyth_interface::window_bars::workspace_sidebar_snapshot::WorkspaceSection;

    use melyth_control::window_facts_decoding::window_facts_of;
    use melyth_interface::view_state::window_facts::WindowFacts;

    let window = serde_json::json!({
        "workspaces": [
            {"id": "layout", "title": "Layout", "icon": "VIEW3D", "summary": "Arrange", "arrives": null, "section": "listed"},
            {"id": "rig", "title": "Rig", "icon": "ARMATURE_DATA", "summary": "Bones", "arrives": "L16", "section": "melyth"},
        ],
        "hints": [{"inputs": "click:left", "label": "Select"}],
        "modal": {"kind": "loop_cut"},
        "warning": "Active object has negative scale",
        "memory_megabytes": 412.5,
    });
    let facts = window_facts_of(&window, &WindowFacts::default());

    assert_eq!(facts.workspaces.len(), 2);
    assert_eq!(facts.workspaces[1].section, WorkspaceSection::Melyth);
    assert_eq!(facts.workspaces[1].arrives.as_deref(), Some("L16"));
    assert_eq!(facts.process_footprint_megabytes, Some(412.5));

    let modal = facts.modal_hints.clone().unwrap();

    assert_eq!(modal[0].label, "Confirm");
    assert_eq!(modal[0].inputs, [HintInput::Icon(MOUSE_LEFT_ICON.to_owned())]);
    assert!(
        modal
            .iter()
            .any(|hint| hint.label == "Smoothness" && hint.inputs[0] == HintInput::Icon(OPTION_KEY_ICON.to_owned()))
    );
    assert!(
        modal
            .iter()
            .any(|hint| hint.label == "Number of Cuts" && hint.inputs[0] == HintInput::Key("Page Up".to_owned()))
    );

    let cleared = window_facts_of(&serde_json::json!({"modal": null}), &facts);

    assert!(cleared.modal_hints.is_none());
    assert_eq!(cleared.hints.len(), 1);

    let transform = window_facts_of(
        &serde_json::json!({"modal": {"kind": "transform", "shown": ["CONFIRM", "CANCEL"], "toggled": {}}}),
        &cleared,
    );

    assert!(transform.modal_hints.is_some_and(|hints| !hints.is_empty()));
}
