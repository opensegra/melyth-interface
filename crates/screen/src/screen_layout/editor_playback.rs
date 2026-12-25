use melyth_rigging_core::action_values_preferences_tools_requests::playback_editors::PlayInEditor;

use melyth_screen_values::screen_layout::other_editor::OtherEditor;

pub fn play_in_editor(editor: OtherEditor) -> Option<PlayInEditor> {
    match editor {
        OtherEditor::Image | OtherEditor::Uv => Some(PlayInEditor::ImageEditors),
        OtherEditor::Compositor | OtherEditor::TextureNodes | OtherEditor::GeometryNodes | OtherEditor::Shader => {
            Some(PlayInEditor::NodeEditors)
        }
        OtherEditor::Sequencer => Some(PlayInEditor::SequenceEditors),
        OtherEditor::Clip => Some(PlayInEditor::ClipEditors),
        OtherEditor::DopeSheet | OtherEditor::Graph | OtherEditor::Drivers | OtherEditor::NonlinearAnimation => {
            Some(PlayInEditor::AnimationEditors)
        }
        OtherEditor::Spreadsheet => Some(PlayInEditor::SpreadsheetEditors),
        OtherEditor::Text
        | OtherEditor::Console
        | OtherEditor::Info
        | OtherEditor::FileBrowser
        | OtherEditor::AssetBrowser
        | OtherEditor::Preferences => None,
    }
}
