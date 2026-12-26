use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use crate::media_editors::media_popover_kind::MediaPopover;
use crate::named_panels::named_panel::{NamedPanel, NamingPlace};
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostedPopoverOpening {
    Viewport(ViewportPopup),
    Animation { popover: AnimationPopover, search_focused: bool },
    Media(MediaPopover),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostedKey {
    Viewport { view: Option<u32>, popup: ViewportPopup },
    Animation { popover: AnimationPopover, area_key: String, search_focused: bool },
    Media { popover: MediaPopover, area_key: String },
    Browser { popover: FileBrowserPopover, workspace: String, area: i64 },
    Panel { panel: NamedPanel, place: NamingPlace },
    Splash,
}
