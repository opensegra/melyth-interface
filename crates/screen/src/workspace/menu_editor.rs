use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

pub struct MenuEditor;

impl MenuEditor {
    pub fn prefixes() -> Vec<(&'static str, String)> {
        vec![
            ("VIEW3D_MT_", EditorFamily::Viewport.id().to_owned()),
            ("TIME_MT_", EditorFamily::Timeline.id().to_owned()),
            ("OUTLINER_MT_", EditorFamily::Outliner.id().to_owned()),
            ("DOPESHEET_MT_", OtherEditor::DopeSheet.raw_value().to_owned()),
            ("GRAPH_MT_", OtherEditor::Graph.raw_value().to_owned()),
            ("NLA_MT_", OtherEditor::NonlinearAnimation.raw_value().to_owned()),
            ("IMAGE_MT_", OtherEditor::Image.raw_value().to_owned()),
            ("NODE_MT_", OtherEditor::Shader.raw_value().to_owned()),
            ("SEQUENCER_MT_", OtherEditor::Sequencer.raw_value().to_owned()),
            ("CLIP_MT_", OtherEditor::Clip.raw_value().to_owned()),
            ("TEXT_MT_", OtherEditor::Text.raw_value().to_owned()),
            ("CONSOLE_MT_", OtherEditor::Console.raw_value().to_owned()),
            ("FILEBROWSER_MT_", OtherEditor::FileBrowser.raw_value().to_owned()),
            ("ASSETBROWSER_MT_", OtherEditor::AssetBrowser.raw_value().to_owned()),
            ("SPREADSHEET_MT_", OtherEditor::Spreadsheet.raw_value().to_owned()),
            ("USERPREF_MT_", OtherEditor::Preferences.raw_value().to_owned()),
            ("INFO_MT_view", OtherEditor::Info.raw_value().to_owned()),
            ("INFO_MT_info", OtherEditor::Info.raw_value().to_owned()),
            ("INFO_MT_context_menu", OtherEditor::Info.raw_value().to_owned()),
        ]
    }

    pub fn editor_drawing(menu_id: &str) -> Option<String> {
        Self::prefixes().into_iter().find(|(prefix, _)| menu_id.starts_with(prefix)).map(|(_, editor)| editor)
    }

    pub fn serving_key(key: &str, editor: &str) -> String {
        format!("{key}@{editor}")
    }
}
