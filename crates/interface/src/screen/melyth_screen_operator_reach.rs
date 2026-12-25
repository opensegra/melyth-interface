use crate::screen::melyth_screen_keymap_runs::pressed_binding_of;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_actions::keymap::keymap_binding::BlenderKeymap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperatorReach {
    Table,
    Blocked(String),
    Region,
    Control,
    Shortcut(String),
    Drawn,
    Variant(String),
    Missing,
}

impl OperatorReach {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Blocked(_) => "blocked",
            Self::Region => "region",
            Self::Control => "control",
            Self::Shortcut(_) => "shortcut",
            Self::Drawn => "drawn",
            Self::Variant(_) => "variant",
            Self::Missing => "missing",
        }
    }

    pub fn is_reachable(&self) -> bool {
        !matches!(self, Self::Missing)
    }

    pub fn named(&self) -> Option<&str> {
        match self {
            Self::Blocked(reason) => Some(reason),
            Self::Shortcut(operator) => Some(operator),
            Self::Variant(operator) => Some(operator),
            _ => None,
        }
    }
}

pub fn operator_reach_rows(swept: &[(String, OperatorReach)]) -> String {
    let mut written = String::new();

    for (id, reach) in swept {
        written.push_str(id);
        written.push('\t');
        written.push_str(reach.word());

        if let Some(named) = reach.named() {
            written.push('\t');
            written.push_str(named);
        }

        written.push('\n');
    }

    written
}

pub fn shortcut_of(id: &str) -> Option<String> {
    pressed_binding_of(&BoundOperation::parse_bound_operation(id)?)?;

    let bound: Vec<String> = BlenderKeymap::generated()
        .iter()
        .filter(|binding| binding.operation == id)
        .map(|binding| binding.shortcut.label())
        .collect();

    match bound.is_empty() {
        true => None,
        false => Some(bound.join(" ")),
    }
}

pub fn operator_reach_ledger(swept: &[(String, OperatorReach)]) -> String {
    let counted = |word: &str| swept.iter().filter(|(_, reach)| reach.word() == word).count();
    let missing: Vec<&str> =
        swept.iter().filter(|(_, reach)| *reach == OperatorReach::Missing).map(|(id, _)| id.as_str()).collect();
    let mut written = String::new();

    written.push_str("# Operator reach, swept\n\n");
    written.push_str("Written by `melyth-operator-sweep`. One id per line under Missing.\n\n");
    written.push_str("Every id Melyth draws, registers, performs under a control or binds to a key.\n");
    written.push_str("A shortcut reach means a key press runs it through `pressed_binding_of`, and is\n");
    written.push_str("named with the key. A binding alone grants no reach, because an unhandled one\n");
    written.push_str("falls through to running the id as an operator.\n\n");
    written.push_str("A variant is an id of the shape `operator.argument` whose operator is itself\n");
    written.push_str("reachable. Whether that argument is offered is a per-control question the id-level\n");
    written.push_str("sweep cannot answer, so it is counted apart from the five that run.\n\n");
    written.push_str("| Reach | Ids |\n|---|---|\n");
    written.push_str(&format!("| table | {} |\n", counted("table")));
    written.push_str(&format!("| blocked | {} |\n", counted("blocked")));
    written.push_str(&format!("| region | {} |\n", counted("region")));
    written.push_str(&format!("| control | {} |\n", counted("control")));
    written.push_str(&format!("| shortcut | {} |\n", counted("shortcut")));
    written.push_str(&format!("| drawn | {} |\n", counted("drawn")));
    written.push_str(&format!("| variant | {} |\n", counted("variant")));
    written.push_str(&format!("| missing | {} |\n", missing.len()));
    written.push_str(&format!("| swept | {} |\n\n", swept.len()));
    written.push_str("## Missing\n\n");

    for id in missing {
        written.push_str(id);
        written.push('\n');
    }

    written
}
