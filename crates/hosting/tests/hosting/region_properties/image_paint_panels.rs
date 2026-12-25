use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::session_client_core::job_runner::start_or_apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::interface_region_content::melyth_region_properties::image_paint_content::image_paint_content_of;
use melyth_interface::image_editor::tool_panels::TOOL_PANELS_TAB;
use melyth_interface::panels::content_panels::panels_with_content;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

const PAINT_PANELS: [&str; 14] = [
    "IMAGE_PT_active_tool",
    "IMAGE_PT_paint_select",
    "IMAGE_PT_paint_settings",
    "IMAGE_PT_paint_color",
    "IMAGE_PT_paint_swatches",
    "IMAGE_PT_paint_settings_advanced",
    "IMAGE_PT_paint_clone",
    "IMAGE_PT_tools_brush_texture",
    "IMAGE_PT_tools_mask_texture",
    "IMAGE_PT_paint_stroke",
    "IMAGE_PT_paint_stroke_smooth_stroke",
    "IMAGE_PT_paint_curve",
    "IMAGE_PT_tools_brush_display",
    "IMAGE_PT_tools_imagepaint_symmetry",
];

#[test]
fn the_image_editor_paint_panels_edit_the_image_brush_in_object_mode() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let context = ActionContext { window: None, source: Source::User };

    start_or_apply_action(&mut engine, context, Action::Paint(PaintAction::NewPalette { paint_mode: None }))
        .unwrap_or_else(|error| panic!("the image brush takes a palette: {error}"));

    let content = image_paint_content_of(&*engine.published_snapshot());
    let panels = panels_with_content(TOOL_PANELS_TAB, &content);
    let ids: Vec<&str> = panels.iter().map(|panel| panel.id.as_str()).collect();
    let body_of = |id: &str| panels.iter().find(|panel| panel.id == id).map(|panel| format!("{:?}", panel.body));

    assert_eq!(ids, PAINT_PANELS);
    assert_eq!(content.root_of("sidebar", "Brush"), Some("scene.tool_settings.image_paint.brush"));
    assert!(content.palette.is_some(), "the palette is shown without a paint mode");
    assert!(
        body_of("IMAGE_PT_tools_imagepaint_symmetry")
            .is_some_and(|body| body.contains("scene.tool_settings.image_paint.tile_x")),
        "Tiling edits the image brush's settings"
    );
    assert!(body_of("IMAGE_PT_paint_stroke").is_some_and(|body| body.contains("paint_curve")));
}
