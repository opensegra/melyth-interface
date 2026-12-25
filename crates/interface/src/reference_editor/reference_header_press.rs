pub const MODE_MENU_CONTROL: &str = "header.mode";

const REFERENCE_CONTROL_PREFIX: &str = "header.reference.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceHeaderPress {
    ModeMenu,
    SetMode { mode: String },
    ShowReference(u64),
}

impl ReferenceHeaderPress {
    pub fn control_id(&self) -> String {
        match self {
            ReferenceHeaderPress::ModeMenu => MODE_MENU_CONTROL.to_owned(),
            ReferenceHeaderPress::SetMode { mode } => format!("{MODE_MENU_CONTROL}.{mode}"),
            ReferenceHeaderPress::ShowReference(reference) => format!("{REFERENCE_CONTROL_PREFIX}{reference}"),
        }
    }
}
