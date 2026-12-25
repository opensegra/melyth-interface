use crate::reference_editor::reference_view_state::OutlineSelect;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceAreaRequest {
    ChooseOutlineSelect(Option<OutlineSelect>),
}
