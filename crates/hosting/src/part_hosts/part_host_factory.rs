use melyth_interface::screen::editor_part::{BrowserMode, EditorPart};

use crate::part_hosts::animation_host::AnimationPartHost;
use crate::part_hosts::data_browser_hosts::{AssetBrowserPartHost, FileBrowserPartHost, SpreadsheetPartHost};
use crate::part_hosts::image_host::ImagePartHost;
use crate::part_hosts::media_host::MediaPartHost;
use crate::part_hosts::node_editor_host::NodeEditorPartHost;
use crate::part_hosts::outliner_host::OutlinerPartHost;
use crate::part_hosts::part_host::PartHost;
use crate::part_hosts::preferences_host::PreferencesPartHost;
use crate::part_hosts::properties_host::PropertiesPartHost;
use crate::part_hosts::reference_host::ReferencePartHost;
use crate::part_hosts::text_hosts::{ConsolePartHost, InfoPartHost, TextPartHost};
use crate::part_hosts::timeline_host::TimelinePartHost;
use crate::part_hosts::viewport_host::ViewportPartHost;
use crate::part_hosts::window_bar_hosts::{
    NoticePartHost, StatusBarPartHost, TopBarPartHost, WorkspaceSidebarPartHost,
};

pub fn part_host_of(part: EditorPart) -> &'static dyn PartHost {
    match part {
        EditorPart::Viewport => &ViewportPartHost,
        EditorPart::Properties => &PropertiesPartHost,
        EditorPart::Outliner => &OutlinerPartHost,
        EditorPart::Timeline => &TimelinePartHost,
        EditorPart::TopBar => &TopBarPartHost,
        EditorPart::WorkspaceSidebar => &WorkspaceSidebarPartHost,
        EditorPart::StatusBar => &StatusBarPartHost,
        EditorPart::Notice => &NoticePartHost,
        EditorPart::Image(_) => &ImagePartHost,
        EditorPart::NodeEditor(_) => &NodeEditorPartHost,
        EditorPart::DopeSheet | EditorPart::Graph(_) | EditorPart::NonlinearAnimation => &AnimationPartHost,
        EditorPart::Sequencer | EditorPart::Clip => &MediaPartHost,
        EditorPart::Preferences => &PreferencesPartHost,
        EditorPart::Text => &TextPartHost,
        EditorPart::Console => &ConsolePartHost,
        EditorPart::Info => &InfoPartHost,
        EditorPart::Spreadsheet => &SpreadsheetPartHost,
        EditorPart::FileBrowser(BrowserMode::Files) => &FileBrowserPartHost,
        EditorPart::FileBrowser(BrowserMode::Assets) => &AssetBrowserPartHost,
        EditorPart::Reference => &ReferencePartHost,
    }
}
