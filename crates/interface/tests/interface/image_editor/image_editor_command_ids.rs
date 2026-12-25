use melyth_actions_core::uv::uv_action::UvAction;
use melyth_interface::image_editor::engine_request::{ImageEditorCommand, PaintFrame, RequestArgument};
use melyth_interface::image_editor::image_tool_field::ImageToolField;
use melyth_actions::operator_ids::Action;

#[test]
fn each_command_names_its_typed_action_or_step() {
    let named = [
        (
            ImageEditorCommand::Apply(Box::new(Action::Uv(UvAction::Select {
                location: [0.25, 0.5],
                radius: Some(0.01),
                extend: Some(true),
                deselect: None,
                toggle: None,
            }))),
            "image_editor.apply:uv_select",
        ),
        (
            ImageEditorCommand::Apply(Box::new(Action::Uv(UvAction::SelectLinked))),
            "image_editor.apply:uv_select_linked",
        ),
        (
            ImageEditorCommand::SetToolSetting {
                field: ImageToolField::UvCustomRegion,
                setting: RequestArgument::Numbers(vec![0.0, 0.25, 0.5, 1.0]),
            },
            "image_editor.tool_setting:uv.custom_region",
        ),
        (
            ImageEditorCommand::PaintBegin {
                frame: PaintFrame {
                    image: 7,
                    region_size_pixels: [800.0, 600.0],
                    image_origin_pixels: [12.5, 40.0],
                    pixels_per_texel: 0.5,
                },
                point_pixels: [100.0, 200.0],
                pressure: 1.0,
                inverted: true,
                gesture: 99,
            },
            "image_editor.paint_begin:99",
        ),
        (ImageEditorCommand::PaintEnd { point_pixels: [103.0, 204.0], gesture: 99 }, "image_editor.paint_end:99"),
    ];

    for (command, operator_id) in named {
        assert_eq!(command.operator_id(), operator_id);
    }
}
