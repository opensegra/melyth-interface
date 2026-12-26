use melyth_action_values::preference_values::playback_editors::PlayInEditor;

use crate::screen::editor_part::{EditorPart, GraphMode, ImageMode};

fn is_animation_editor(part: EditorPart) -> bool {
    matches!(part, EditorPart::Timeline | EditorPart::DopeSheet | EditorPart::Graph(_) | EditorPart::NonlinearAnimation)
}

pub fn plays_along(part: EditorPart, began_in: Option<EditorPart>, plays_in: &dyn Fn(PlayInEditor) -> bool) -> bool {
    let from_animation = began_in.is_some_and(is_animation_editor);

    match part {
        EditorPart::Viewport => plays_in(PlayInEditor::Viewports) || from_animation,
        EditorPart::Graph(GraphMode::Curves | GraphMode::Drivers) | EditorPart::NonlinearAnimation => {
            plays_in(PlayInEditor::AnimationEditors) || from_animation
        }
        EditorPart::DopeSheet => {
            from_animation
                || [PlayInEditor::AnimationEditors, PlayInEditor::ActiveEditor, PlayInEditor::Viewports]
                    .into_iter()
                    .any(plays_in)
        }
        EditorPart::Properties => plays_in(PlayInEditor::PropertiesEditors),
        EditorPart::Sequencer => {
            plays_in(PlayInEditor::SequenceEditors) || plays_in(PlayInEditor::AnimationEditors) || from_animation
        }
        EditorPart::NodeEditor(_) => plays_in(PlayInEditor::NodeEditors),
        EditorPart::Image(ImageMode::Image | ImageMode::Uv | ImageMode::Mask) => {
            plays_in(PlayInEditor::ImageEditors) || from_animation
        }
        EditorPart::Clip => plays_in(PlayInEditor::ClipEditors) || from_animation,
        EditorPart::Spreadsheet => plays_in(PlayInEditor::SpreadsheetEditors),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_plays_along_when_its_own_setting_is_on() {
        let only_nodes = |editor: PlayInEditor| editor == PlayInEditor::NodeEditors;

        assert!(!plays_along(EditorPart::Viewport, None, &only_nodes));
        assert!(!plays_along(EditorPart::Properties, None, &only_nodes));
        assert!(plays_along(EditorPart::Timeline, None, &only_nodes));
        assert!(plays_along(EditorPart::Outliner, None, &only_nodes));
    }

    #[test]
    fn playback_begun_in_an_animation_editor_reaches_the_views_that_show_time() {
        let nothing = |_: PlayInEditor| false;
        let began_in = Some(EditorPart::Timeline);

        for part in
            [EditorPart::Viewport, EditorPart::Graph(GraphMode::Curves), EditorPart::Sequencer, EditorPart::Clip]
        {
            assert!(plays_along(part, began_in, &nothing));
            assert!(!plays_along(part, Some(EditorPart::Properties), &nothing));
        }
        assert!(!plays_along(EditorPart::Properties, began_in, &nothing));
        assert!(!plays_along(EditorPart::Spreadsheet, began_in, &nothing));
    }
}
