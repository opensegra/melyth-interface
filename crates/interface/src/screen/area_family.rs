use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AreaFamily {
    Viewport,
    Properties,
    Outliner,
    Timeline,
    TopBar,
    WorkspaceSidebar,
    StatusBar,
    Notice,
    Image,
    Uv,
    Nodes(NodeEditorKind),
    Animation(AnimationEditorKind),
    Media(MediaEditorKind),
    Preferences,
    Text,
    Console,
    Info,
    Spreadsheet,
    FileBrowser,
    AssetBrowser,
    Reference,
}

impl AreaFamily {
    pub fn name(self) -> &'static str {
        match self {
            AreaFamily::Viewport => "viewport",
            AreaFamily::Properties => "properties",
            AreaFamily::Outliner => "outliner",
            AreaFamily::Timeline => "timeline",
            AreaFamily::TopBar => "top_bar",
            AreaFamily::WorkspaceSidebar => "workspace_sidebar",
            AreaFamily::StatusBar => "status_bar",
            AreaFamily::Notice => "notice",
            AreaFamily::Image => "image",
            AreaFamily::Uv => "uv",
            AreaFamily::Nodes(NodeEditorKind::Shader) => "shader_nodes",
            AreaFamily::Nodes(NodeEditorKind::GeometryNodes) => "geometry_nodes",
            AreaFamily::Nodes(NodeEditorKind::Compositor) => "compositor",
            AreaFamily::Nodes(NodeEditorKind::TextureNodes) => "texture_nodes",
            AreaFamily::Animation(AnimationEditorKind::DopeSheet) => "dope_sheet",
            AreaFamily::Animation(AnimationEditorKind::Graph) => "graph",
            AreaFamily::Animation(AnimationEditorKind::Drivers) => "drivers",
            AreaFamily::Animation(AnimationEditorKind::NonlinearAnimation) => "nonlinear_animation",
            AreaFamily::Media(MediaEditorKind::Sequencer) => "sequencer",
            AreaFamily::Media(MediaEditorKind::Clip) => "clip",
            AreaFamily::Preferences => "preferences",
            AreaFamily::Text => "text",
            AreaFamily::Console => "console",
            AreaFamily::Info => "info",
            AreaFamily::Spreadsheet => "spreadsheet",
            AreaFamily::FileBrowser => "file_browser",
            AreaFamily::AssetBrowser => "asset_browser",
            AreaFamily::Reference => "reference",
        }
    }

    pub fn belongs_to_window(self) -> bool {
        matches!(self, AreaFamily::TopBar | AreaFamily::WorkspaceSidebar | AreaFamily::StatusBar)
    }

    pub fn hosts_operation_panel(self) -> bool {
        matches!(
            self,
            AreaFamily::Viewport
                | AreaFamily::Image
                | AreaFamily::Uv
                | AreaFamily::Timeline
                | AreaFamily::Animation(_)
                | AreaFamily::Media(_)
        )
    }

    pub fn uses_mode_tools(self) -> bool {
        matches!(self, AreaFamily::Viewport)
    }

    pub fn editor_family(self) -> Option<EditorFamily> {
        match self {
            AreaFamily::Viewport => Some(EditorFamily::Viewport),
            AreaFamily::Properties => Some(EditorFamily::Properties),
            AreaFamily::Outliner => Some(EditorFamily::Outliner),
            AreaFamily::Timeline => Some(EditorFamily::Timeline),
            AreaFamily::Reference => Some(EditorFamily::Reference),
            AreaFamily::Image => Some(EditorFamily::Other(OtherEditor::Image)),
            AreaFamily::Uv => Some(EditorFamily::Other(OtherEditor::Uv)),
            AreaFamily::Nodes(NodeEditorKind::Shader) => Some(EditorFamily::Other(OtherEditor::Shader)),
            AreaFamily::Nodes(NodeEditorKind::GeometryNodes) => Some(EditorFamily::Other(OtherEditor::GeometryNodes)),
            AreaFamily::Nodes(NodeEditorKind::Compositor) => Some(EditorFamily::Other(OtherEditor::Compositor)),
            AreaFamily::Nodes(NodeEditorKind::TextureNodes) => Some(EditorFamily::Other(OtherEditor::TextureNodes)),
            AreaFamily::Animation(AnimationEditorKind::DopeSheet) => Some(EditorFamily::Other(OtherEditor::DopeSheet)),
            AreaFamily::Animation(AnimationEditorKind::Graph) => Some(EditorFamily::Other(OtherEditor::Graph)),
            AreaFamily::Animation(AnimationEditorKind::Drivers) => Some(EditorFamily::Other(OtherEditor::Drivers)),
            AreaFamily::Animation(AnimationEditorKind::NonlinearAnimation) => {
                Some(EditorFamily::Other(OtherEditor::NonlinearAnimation))
            }
            AreaFamily::Media(MediaEditorKind::Sequencer) => Some(EditorFamily::Other(OtherEditor::Sequencer)),
            AreaFamily::Media(MediaEditorKind::Clip) => Some(EditorFamily::Other(OtherEditor::Clip)),
            AreaFamily::Preferences => Some(EditorFamily::Other(OtherEditor::Preferences)),
            AreaFamily::Text => Some(EditorFamily::Other(OtherEditor::Text)),
            AreaFamily::Console => Some(EditorFamily::Other(OtherEditor::Console)),
            AreaFamily::Info => Some(EditorFamily::Other(OtherEditor::Info)),
            AreaFamily::Spreadsheet => Some(EditorFamily::Other(OtherEditor::Spreadsheet)),
            AreaFamily::FileBrowser => Some(EditorFamily::Other(OtherEditor::FileBrowser)),
            AreaFamily::AssetBrowser => Some(EditorFamily::Other(OtherEditor::AssetBrowser)),
            AreaFamily::TopBar | AreaFamily::WorkspaceSidebar | AreaFamily::StatusBar | AreaFamily::Notice => None,
        }
    }
}
