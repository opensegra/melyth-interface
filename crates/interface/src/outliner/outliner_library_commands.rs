use crate::outliner::outliner_row_targets::RowTarget;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_library::library_action::LibrarySelectionSet;

pub fn selection_set_of(word: ChoiceWord) -> Option<LibrarySelectionSet> {
    match word {
        ChoiceWord::Selected => Some(LibrarySelectionSet::Selected),
        ChoiceWord::Content => Some(LibrarySelectionSet::Content),
        ChoiceWord::SelectedAndContent => Some(LibrarySelectionSet::SelectedAndContent),
        _ => None,
    }
}

pub fn override_targets(target: &RowTarget) -> Vec<DataBlockKey> {
    let found = match target {
        RowTarget::OverrideBase(block) | RowTarget::OverrideProperty { block, .. } | RowTarget::Block(block) => {
            Some(*block)
        }
        RowTarget::Object(id) | RowTarget::StoredObject(id) => {
            Some(DataBlockKey { kind: DataBlockKind::Object, id: *id })
        }
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => {
            Some(DataBlockKey { kind: DataBlockKind::Collection, id: *id })
        }
        _ => None,
    };

    found.into_iter().collect()
}

pub fn rna_path_of(target: &RowTarget) -> Option<&str> {
    match target {
        RowTarget::Rna(path) => Some(path.as_str()),
        _ => None,
    }
}
