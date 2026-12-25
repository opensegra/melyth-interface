use melyth_actions_core::uv::uv_action::UvSculptTool;
use melyth_interface::image_editor::uv_editor_tools::UvEditorTool;

fn tool_named(idname: &str) -> Option<UvEditorTool> {
    UvEditorTool::ALL.into_iter().find(|tool| tool.idname() == idname)
}

#[test]
fn every_uv_tool_has_its_own_reference_tool_idname() {
    for tool in UvEditorTool::ALL {
        assert_eq!(tool_named(tool.idname()), Some(tool), "{} names one tool", tool.idname());
    }
}

#[test]
fn the_relax_uv_tool_is_the_relax_sculpt_brush_with_its_own_keymap() {
    let relax = tool_named("sculpt.uv_sculpt_relax");

    assert_eq!(relax, Some(UvEditorTool::Relax));
    assert_eq!(relax.and_then(UvEditorTool::sculpt_brush), Some(UvSculptTool::Relax));
    assert_eq!(relax.map(UvEditorTool::keymap), Some("Image Editor Tool: Uv, Relax"));
}
