use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::screen::area_family::AreaFamily;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ImageMode {
    Image,
    Uv,
    Mask,
}

impl ImageMode {
    pub fn of_shown(is_uv_editor: bool, shown: ImageEditorMode) -> ImageMode {
        match (is_uv_editor, shown) {
            (true, _) => ImageMode::Uv,
            (false, ImageEditorMode::Mask) => ImageMode::Mask,
            (false, ImageEditorMode::View | ImageEditorMode::Paint) => ImageMode::Image,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GraphMode {
    Curves,
    Drivers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BrowserMode {
    Files,
    Assets,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorPart {
    Viewport,
    Properties,
    Outliner,
    Timeline,
    TopBar,
    WorkspaceSidebar,
    StatusBar,
    Notice,
    Image(ImageMode),
    NodeEditor(NodeEditorKind),
    DopeSheet,
    Graph(GraphMode),
    NonlinearAnimation,
    Sequencer,
    Clip,
    Preferences,
    Text,
    Console,
    Info,
    Spreadsheet,
    FileBrowser(BrowserMode),
    Reference,
}

impl EditorPart {
    pub fn of_family(family: AreaFamily) -> EditorPart {
        match family {
            AreaFamily::Viewport => EditorPart::Viewport,
            AreaFamily::Properties => EditorPart::Properties,
            AreaFamily::Outliner => EditorPart::Outliner,
            AreaFamily::Timeline => EditorPart::Timeline,
            AreaFamily::TopBar => EditorPart::TopBar,
            AreaFamily::WorkspaceSidebar => EditorPart::WorkspaceSidebar,
            AreaFamily::StatusBar => EditorPart::StatusBar,
            AreaFamily::Notice => EditorPart::Notice,
            AreaFamily::Image => EditorPart::Image(ImageMode::Image),
            AreaFamily::Uv => EditorPart::Image(ImageMode::Uv),
            AreaFamily::Nodes(kind) => EditorPart::NodeEditor(kind),
            AreaFamily::Animation(AnimationEditorKind::DopeSheet) => EditorPart::DopeSheet,
            AreaFamily::Animation(AnimationEditorKind::Graph) => EditorPart::Graph(GraphMode::Curves),
            AreaFamily::Animation(AnimationEditorKind::Drivers) => EditorPart::Graph(GraphMode::Drivers),
            AreaFamily::Animation(AnimationEditorKind::NonlinearAnimation) => EditorPart::NonlinearAnimation,
            AreaFamily::Media(MediaEditorKind::Sequencer) => EditorPart::Sequencer,
            AreaFamily::Media(MediaEditorKind::Clip) => EditorPart::Clip,
            AreaFamily::Preferences => EditorPart::Preferences,
            AreaFamily::Text => EditorPart::Text,
            AreaFamily::Console => EditorPart::Console,
            AreaFamily::Info => EditorPart::Info,
            AreaFamily::Spreadsheet => EditorPart::Spreadsheet,
            AreaFamily::FileBrowser => EditorPart::FileBrowser(BrowserMode::Files),
            AreaFamily::AssetBrowser => EditorPart::FileBrowser(BrowserMode::Assets),
            AreaFamily::Reference => EditorPart::Reference,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EditorPart::Viewport => "viewport",
            EditorPart::Properties => "properties",
            EditorPart::Outliner => "outliner",
            EditorPart::Timeline => "timeline",
            EditorPart::TopBar => "top_bar",
            EditorPart::WorkspaceSidebar => "workspace_sidebar",
            EditorPart::StatusBar => "status_bar",
            EditorPart::Notice => "notice",
            EditorPart::Image(_) => "image",
            EditorPart::NodeEditor(_) => "node_editor",
            EditorPart::DopeSheet => "dope_sheet",
            EditorPart::Graph(_) => "graph",
            EditorPart::NonlinearAnimation => "nonlinear_animation",
            EditorPart::Sequencer => "sequencer",
            EditorPart::Clip => "clip",
            EditorPart::Preferences => "preferences",
            EditorPart::Text => "text",
            EditorPart::Console => "console",
            EditorPart::Info => "info",
            EditorPart::Spreadsheet => "spreadsheet",
            EditorPart::FileBrowser(_) => "file_browser",
            EditorPart::Reference => "reference",
        }
    }
}

impl AreaFamily {
    pub fn part(self) -> EditorPart {
        EditorPart::of_family(self)
    }

    pub fn part_name(self) -> &'static str {
        self.part().name()
    }
}
