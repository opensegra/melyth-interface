use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::melyth_screen_app_operators::ran_app_operator;
use melyth_hosting::ffi_screen::melyth_screen_keymap_runs::{binding_polls, toggled_tool_setting};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::melyth_screen_keymap_runs::chrome_operator_of_binding;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_operators::select_core::engine::engine_core::HistoryPart;

fn history_of(melyth: &mut MelythEngine) -> &HistoryPart {
    let engine = hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the host holds no engine"));

    &engine.history
}

fn bound(text: &str) -> BoundOperation {
    BoundOperation::parse_bound_operation(text).unwrap_or_else(|| panic!("a keymap operation"))
}

#[test]
fn the_grease_pencil_select_mask_keys_toggle_one_mask_each_as_a_registered_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    for (text, sculpt, vertex) in [
        ("property.use_gpencil_select_mask_point", [true, false, false], [false; 3]),
        ("property.use_gpencil_select_mask_stroke", [true, true, false], [false; 3]),
        ("property.use_gpencil_vertex_select_mask_segment", [true, true, false], [false, false, true]),
    ] {
        assert!(toggled_tool_setting(&mut melyth, &bound(text)));

        let tool = &hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .grease_pencil_paint;
        let sculpt_masks = tool.sculpt_selection_masking;
        let vertex_masks = tool.vertex_selection_masking;

        assert_eq!([sculpt_masks.point, sculpt_masks.stroke, sculpt_masks.segment], sculpt);
        assert_eq!([vertex_masks.point, vertex_masks.stroke, vertex_masks.segment], vertex);
    }

    assert_eq!(history_of(&mut melyth).operator_history.len(), 3);
    assert!(toggled_tool_setting(&mut melyth, &bound("property.use_gpencil_select_mask_point")));
    assert!(
        !hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .grease_pencil_paint
            .sculpt_selection_masking
            .point
    );
}

#[test]
fn a_tool_setting_toggle_is_one_registered_context_toggle() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let held = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .tool_settings()
        .proportional_objects;

    assert!(toggled_tool_setting(&mut melyth, &bound("property.use_proportional_edit_objects")));
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .proportional_objects,
        !held
    );
    assert_eq!(
        history_of(&mut melyth).operator_history.last().and_then(|operation| operation.action.operator_id()),
        Some(OperatorId::WM_CONTEXT_TOGGLE.idname())
    );
    assert!(!toggled_tool_setting(&mut melyth, &bound("property.show_region_ui")));
    assert_eq!(history_of(&mut melyth).operator_history.len(), 1);
}

#[test]
fn the_animation_editors_snap_toggle_flips_the_keyframing_snap() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let held = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .tool_settings()
        .keyframing
        .snap_keys;

    assert!(
        toggled_tool_setting(&mut melyth, &bound("property.use_snap_anim")),
        "Shift Tab in the Dope Sheet toggles tool_settings.use_snap_anim (melyth_default.py, rna_scene.cc)"
    );
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref())
            .expect("the host holds an engine")
            .tool_settings()
            .keyframing
            .snap_keys,
        !held
    );
}

#[test]
fn a_paint_mask_toggle_flips_the_active_mesh_s_mask() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let active_mask = |melyth: &MelythEngine| {
        let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");

        project.active_part().and_then(|part| project.mesh_of(part)).map(|mesh| mesh.sculpt.use_paint_mask)
    };
    let held = active_mask(&melyth);

    assert!(toggled_tool_setting(&mut melyth, &bound("property.use_paint_mask")));
    assert_eq!(active_mask(&melyth), held.map(|mask| !mask), "the toggle reaches mesh.use_paint_mask (rna_mesh.cc)");
}

#[test]
fn a_marker_binding_does_not_poll_in_a_scene_without_markers() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert!(!binding_polls(&mut melyth, &bound("marker.select_all.select")));
    assert!(!binding_polls(&mut melyth, &bound(OperatorId::MARKER_SELECT_LEFTRIGHT.idname())));
    assert!(binding_polls(&mut melyth, &bound("object.select_all.select")));
    assert!(binding_polls(&mut melyth, &bound(OperatorId::SCREEN_ANIMATION_PLAY.idname())));
}

#[test]
fn a_binding_whose_run_is_cancelled_takes_its_key_and_runs_nothing() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert!(
        binding_polls(&mut melyth, &bound(OperatorId::OBJECT_SELECT_MORE.idname())),
        "a cancelled exec ends the handler loop (wm_event_system.cc:2837-2841): the key is not passed on"
    );
    assert!(ran_app_operator(&mut melyth, &PressedOperation::of_operator(OperatorId::OBJECT_SELECT_MORE), None));
    assert!(history_of(&mut melyth).operator_history.is_empty(), "and nothing registers");
}

#[test]
fn shift_q_and_shift_alt_q_toggle_the_view_s_grease_pencil_edit_line_overlays() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert_eq!(
        chrome_operator_of_binding(&bound("property.use_gpencil_edit_lines")),
        Some(ChromeCommand::ToggleGreasePencilEditLines),
        "space_data.overlay.use_gpencil_edit_lines is the view's own overlay setting (rna_space.cc)"
    );
    assert_eq!(
        chrome_operator_of_binding(&bound("property.use_gpencil_multiedit_line_only")),
        Some(ChromeCommand::ToggleGreasePencilMultieditLines)
    );
    assert!(!toggled_tool_setting(&mut melyth, &bound("property.use_gpencil_edit_lines")), "not a tool setting");
}
