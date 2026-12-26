use crate::animation_editors::animation_popover::AnimationPopoverRegion;
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::data_browsers::file_browser_popovers::FileBrowserPopoverRegion;
use crate::media_editors::media_popover_kind::MediaPopover;
use crate::media_editors::media_popover_region::MediaPopoverRegion;
use crate::named_panels::named_panel::{NamedPanel, NamingPlace};
use crate::named_panels::named_panel_region::NamedPanelRegion;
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

pub struct BrowserHost {
    pub region: FileBrowserPopoverRegion,
    pub workspace: String,
    pub area: i64,
}

pub struct NamedPanelHost {
    pub region: NamedPanelRegion,
    pub panel: NamedPanel,
    pub place: NamingPlace,
}

pub enum HostedPopover {
    Viewport(Box<ViewportHost>),
    Animation(Box<AnimationHost>),
    Media(Box<MediaHost>),
    Browser(Box<BrowserHost>),
    Panel(Box<NamedPanelHost>),
}
