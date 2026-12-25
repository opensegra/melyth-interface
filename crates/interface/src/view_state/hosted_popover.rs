use crate::animation_editors::animation_popover::AnimationPopoverRegion;
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::media_editors::media_popover_kind::MediaPopover;
use crate::media_editors::media_popover_region::MediaPopoverRegion;
use crate::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;

pub struct ViewportHost {
    pub region: ViewportPopoverRegion,
    pub view: Option<u32>,
}

pub struct AnimationHost {
    pub region: AnimationPopoverRegion,
    pub popover: AnimationPopover,
    pub area_key: String,
}

pub struct MediaHost {
    pub region: MediaPopoverRegion,
    pub popover: MediaPopover,
    pub area_key: String,
}

pub enum HostedPopover {
    Viewport(Box<ViewportHost>),
    Animation(Box<AnimationHost>),
    Media(Box<MediaHost>),
}
