use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_tool_field::ImageToolField;
use crate::image_editor::image_view_actions::ImageViewAction;
use crate::image_editor::uv_editor_tools::{BoxPurpose, OneShotSelect, UvModalKind};
use melyth_actions::operator_ids::Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalToggle {
    Sidebar,
    Toolbar,
    ToolSettings,
    Metadata,
    LockBounds,
    LiveUnwrap,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuEffect {
    View(ImageViewAction),
    Toggle(LocalToggle),
    Command(ImageEditorCommand),
    StartModal(UvModalKind),
    RipMove,
    Stitch,
    OneShot(OneShotSelect),
    Box(BoxPurpose),
    NewImage,
    ResizeImage,
    OpenCachedRender,
    SnapCursor(ImageCursorSnapTarget),
    Host(PressedOperation),
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageCursorSnapTarget {
    Pixels,
    Selected,
    Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItemState {
    pub on: Option<bool>,
    pub enabled: bool,
}

pub struct MenuContext<'context> {
    pub snapshot: &'context ImageEditorSnapshot,
    pub settings: &'context ImageAreaSettings,
    pub image_size_pixels: [f64; 2],
    pub area_key: &'context str,
}

pub fn applied(action: Action) -> MenuEffect {
    MenuEffect::Command(ImageEditorCommand::Apply(Box::new(action)))
}

pub fn tool_toggle(field: ImageToolField, on: bool) -> MenuEffect {
    MenuEffect::Command(ImageEditorCommand::SetToolSetting { field, setting: RequestArgument::Flag(on) })
}
