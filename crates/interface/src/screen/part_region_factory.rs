use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::data_browsers::file_browser_region::FileBrowserRegion;
use crate::data_browsers::file_browser_snapshot::BrowserKind;
use crate::data_browsers::spreadsheet_region::SpreadsheetRegion;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::layout::region_frame::RegionFrames;
use crate::layout::region_view::RegionView;
use crate::outliner::outliner_region::OutlinerRegion;
use crate::reference_editor::reference_editor_region::ReferenceEditorRegion;
use crate::region::properties_editor::PropertiesEditor;
use crate::screen::notice_region::NoticeRegion;
use crate::screen::part_region::PartRegion;
use crate::screen::part_regions::media_part::MediaPartRegion;
use crate::screen::part_regions::node_editor_part::AnimatedNodeEditor;
use crate::screen::preferences_area::PreferencesArea;
use crate::screen::region_frame_tables::*;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::text_editors::console_region::ConsoleRegion;
use crate::text_editors::info_region::InfoRegion;
use crate::text_editors::text_editor_region::TextEditorRegion;
use crate::timeline::timeline_region::TimelineRegion;
use crate::top_bar::top_bar_region::TopBarRegion;
use crate::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use crate::window_bars::status_bar_region::StatusBarRegion;
use crate::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;

pub fn part_region_for(editor: &ScreenEditor, view: &RegionView, area_id: i64) -> Box<dyn PartRegion> {
    match editor {
        ScreenEditor::Viewport => Box::new(ViewportChromeRegion::default()),
        ScreenEditor::Properties { tab } => {
            let mut properties = PropertiesEditor::new(view.width_points, view.height_points);

            properties.request_tab(tab);

            Box::new(properties)
        }
        ScreenEditor::Outliner { display } => Box::new(OutlinerRegion::with_display(display)),
        ScreenEditor::Timeline => Box::new(TimelineRegion::default()),
        ScreenEditor::TopBar => Box::new(TopBarRegion::default()),
        ScreenEditor::WorkspaceSidebar => Box::new(WorkspaceSidebarRegion::default()),
        ScreenEditor::StatusBar => Box::new(StatusBarRegion::default()),
        ScreenEditor::Notice { title, lines } => Box::new(NoticeRegion::new(title, lines)),
        ScreenEditor::Image { uv } => Box::new(ImageEditorRegion::new(*uv)),
        ScreenEditor::Nodes { kind } => Box::new(AnimatedNodeEditor::of_kind(*kind)),
        ScreenEditor::Animation { kind } => Box::new(AnimationEditorsRegion::new(*kind, &area_id.to_string())),
        ScreenEditor::Media { editor } => Box::new(MediaPartRegion::of_kind(*editor)),
        ScreenEditor::Preferences => Box::new(PreferencesArea::default()),
        ScreenEditor::Text => Box::new(TextEditorRegion::default()),
        ScreenEditor::Console => Box::new(ConsoleRegion::default()),
        ScreenEditor::Info => Box::new(InfoRegion::default()),
        ScreenEditor::Spreadsheet => Box::new(SpreadsheetRegion::default()),
        ScreenEditor::FileBrowser { assets: true } => Box::new(FileBrowserRegion::showing(BrowserKind::Assets)),
        ScreenEditor::FileBrowser { assets: false } => Box::new(FileBrowserRegion::showing(BrowserKind::Files)),
        ScreenEditor::Reference { mode } => Box::new(ReferenceEditorRegion::with_mode(mode)),
    }
}

pub fn region_frames_of(editor: &ScreenEditor, workspace_id: &str, area_width_points: Option<f32>) -> RegionFrames {
    let frames = match editor {
        ScreenEditor::Viewport => viewport_frames(workspace_id),
        ScreenEditor::TopBar | ScreenEditor::StatusBar => bar_frames(),
        ScreenEditor::WorkspaceSidebar | ScreenEditor::Notice { .. } => window_frames(),
        ScreenEditor::Properties { .. } => properties_frames(workspace_id),
        ScreenEditor::Timeline => timeline_frames(),
        ScreenEditor::Animation { kind } => animation_frames(*kind, workspace_id),
        ScreenEditor::Image { uv } => image_frames(*uv, workspace_id),
        ScreenEditor::Nodes { kind } => node_frames(*kind, workspace_id),
        ScreenEditor::Media { editor } => media_frames(*editor),
        ScreenEditor::Preferences => preferences_frames(area_width_points),
        ScreenEditor::Text => text_frames(workspace_id),
        ScreenEditor::Info => info_frames(workspace_id),
        ScreenEditor::Spreadsheet => spreadsheet_frames(),
        ScreenEditor::FileBrowser { .. } => file_browser_frames(),
        ScreenEditor::Outliner { .. } | ScreenEditor::Console | ScreenEditor::Reference { .. } => {
            header_and_window_frames()
        }
    };

    RegionFrames::new(frames)
}
