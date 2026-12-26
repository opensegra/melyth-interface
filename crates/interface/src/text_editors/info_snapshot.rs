#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoRowKind {
    #[default]
    Operation,
    Property,
    Debug,
    Info,
    Warning,
    Error,
}

impl InfoRowKind {
    pub fn icon(self) -> &'static str {
        match self {
            InfoRowKind::Operation => "CHECKMARK",
            InfoRowKind::Property => "OPTIONS",
            InfoRowKind::Debug => "SYSTEM",
            InfoRowKind::Info => "INFO",
            InfoRowKind::Warning => "ERROR",
            InfoRowKind::Error => "CANCEL",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InfoRow {
    pub id: i64,
    pub kind: InfoRowKind,
    pub text: String,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InfoSnapshot {
    pub reports: Vec<InfoRow>,
    pub empty_message: String,
}
