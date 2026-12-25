#[test]
fn a_capture_record_names_every_field_a_caller_checks() {
    use melyth_interface_orchestrator::ffi_view::view::view_capture_state::{CapturedSamples, CapturedViewState};

    let state = CapturedViewState {
        shading: "Rendered",
        samples: Some(CapturedSamples { taken: 12, total: 64 }),
        converged: false,
        compiling_materials: true,
        refused_shader: Some("no such texture".to_owned()),
        covered: true,
        size: [1280, 720],
        camera: Some("Camera".to_owned()),
    };
    let written = serde_json::to_value(&state).expect("a capture record must serialize");
    let named: Vec<&String> = written.as_object().expect("an object").keys().collect();

    assert_eq!(
        named,
        ["camera", "compiling_materials", "converged", "covered", "refused_shader", "samples", "shading", "size"],
        "the screenshot reply promises these names to every caller"
    );
    assert_eq!(written["samples"], serde_json::json!({ "taken": 12, "total": 64 }));
    assert_eq!(written["size"], serde_json::Value::from(vec![1280, 720]));
}
