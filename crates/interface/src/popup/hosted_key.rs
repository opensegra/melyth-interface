use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostedPopoverOpening {
    Viewport(ViewportPopup),
    Animation { popover: AnimationPopover, search_focused: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostedKey {
    Viewport { view: Option<u32>, popup: ViewportPopup },
    Animation { popover: AnimationPopover, area_key: String, search_focused: bool },
    Splash,
}
