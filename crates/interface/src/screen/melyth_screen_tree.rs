use crate::animation_editors::melyth_animation_editors_engine::animation_editor_kind_of;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_screen_values::screen_layout::area_node::{AreaNode, SplitAxis};
use melyth_screen_values::screen_layout::editor_kind::EditorKind;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

pub fn other_editor_of_media(kind: MediaEditorKind) -> OtherEditor {
    match kind {
        MediaEditorKind::Sequencer => OtherEditor::Sequencer,
        MediaEditorKind::Clip => OtherEditor::Clip,
    }
}

pub fn other_screen_editor_of(editor: OtherEditor) -> Option<ScreenEditor> {
    if let Some(kind) = animation_editor_kind_of(editor) {
        return Some(ScreenEditor::Animation { kind });
    }

    match editor {
        OtherEditor::Sequencer => Some(ScreenEditor::Media { editor: MediaEditorKind::Sequencer }),
        OtherEditor::Clip => Some(ScreenEditor::Media { editor: MediaEditorKind::Clip }),
        OtherEditor::Preferences => Some(ScreenEditor::Preferences),
        OtherEditor::Image => Some(ScreenEditor::Image { uv: false }),
        OtherEditor::Uv => Some(ScreenEditor::Image { uv: true }),
        OtherEditor::Shader => Some(ScreenEditor::Nodes { kind: NodeEditorKind::Shader }),
        OtherEditor::GeometryNodes => Some(ScreenEditor::Nodes { kind: NodeEditorKind::GeometryNodes }),
        OtherEditor::Compositor => Some(ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
        OtherEditor::TextureNodes => Some(ScreenEditor::Nodes { kind: NodeEditorKind::TextureNodes }),
        OtherEditor::Text => Some(ScreenEditor::Text),
        OtherEditor::Console => Some(ScreenEditor::Console),
        OtherEditor::Info => Some(ScreenEditor::Info),
        OtherEditor::Spreadsheet => Some(ScreenEditor::Spreadsheet),
        OtherEditor::FileBrowser => Some(ScreenEditor::FileBrowser { assets: false }),
        OtherEditor::AssetBrowser => Some(ScreenEditor::FileBrowser { assets: true }),
        _ => None,
    }
}

pub fn screen_editor_of_kind(editor: EditorKind) -> Option<ScreenEditor> {
    match editor {
        EditorKind::Viewport {} => Some(ScreenEditor::Viewport),
        EditorKind::Reference { mode } => Some(ScreenEditor::Reference { mode: mode.id().to_owned() }),
        EditorKind::Outliner { display } => Some(ScreenEditor::Outliner { display: display.id().to_owned() }),
        EditorKind::Properties { tab } => Some(ScreenEditor::Properties { tab: tab.id().to_owned() }),
        EditorKind::Timeline {} => Some(ScreenEditor::Timeline),
        EditorKind::Other { editor } => other_screen_editor_of(editor),
    }
}

pub fn screen_tree_of_area_node(node: &AreaNode) -> Option<ScreenAreaTree> {
    match node {
        AreaNode::Area { id, editor } => {
            Some(ScreenAreaTree::Area { id: *id, editor: screen_editor_of_kind(*editor)? })
        }
        AreaNode::Split { id, axis, fraction, first, second } => Some(ScreenAreaTree::Split {
            id: *id,
            direction: match axis {
                SplitAxis::SideBySide => SplitDirection::SideBySide,
                SplitAxis::Stacked => SplitDirection::Stacked,
            },
            fraction: *fraction as f32,
            first: Box::new(screen_tree_of_area_node(first)?),
            second: Box::new(screen_tree_of_area_node(second)?),
        }),
    }
}
