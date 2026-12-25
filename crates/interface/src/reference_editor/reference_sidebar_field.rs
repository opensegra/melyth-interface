use crate::reference_editor::reference_sidebar_control::ReferenceSidebarControl;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceSidebarField {
    Control(ReferenceSidebarControl),
    GridRows,
    View { reference: u64 },
    Height { reference: u64 },
    OffsetU { reference: u64 },
    OffsetV { reference: u64 },
    RealHeight,
}

impl ReferenceSidebarField {
    pub fn control(&self) -> String {
        match self {
            ReferenceSidebarField::Control(control) => control.control(),
            ReferenceSidebarField::GridRows => "rows".to_owned(),
            ReferenceSidebarField::View { reference } => format!("view.{reference}"),
            ReferenceSidebarField::Height { reference } => format!("height.{reference}"),
            ReferenceSidebarField::OffsetU { reference } => format!("u.{reference}"),
            ReferenceSidebarField::OffsetV { reference } => format!("v.{reference}"),
            ReferenceSidebarField::RealHeight => "real_height".to_owned(),
        }
    }

    pub fn parsed(control: &str) -> Option<ReferenceSidebarField> {
        let (verb, argument) = control.split_once('.').unwrap_or((control, ""));
        let reference = argument.parse().ok();

        let parsed = match (verb, reference) {
            ("rows", _) => ReferenceSidebarField::GridRows,
            ("real_height", _) => ReferenceSidebarField::RealHeight,
            ("view", Some(reference)) => ReferenceSidebarField::View { reference },
            ("height", Some(reference)) => ReferenceSidebarField::Height { reference },
            ("u", Some(reference)) => ReferenceSidebarField::OffsetU { reference },
            ("v", Some(reference)) => ReferenceSidebarField::OffsetV { reference },
            _ => ReferenceSidebarField::Control(ReferenceSidebarControl::parsed(control)?),
        };

        Some(parsed)
    }
}
