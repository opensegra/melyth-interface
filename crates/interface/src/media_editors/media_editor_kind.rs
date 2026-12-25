#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaEditorKind {
    Sequencer,
    Clip,
}

impl MediaEditorKind {
    pub fn name(self) -> &'static str {
        match self {
            MediaEditorKind::Sequencer => "sequencer",
            MediaEditorKind::Clip => "clip",
        }
    }
}
