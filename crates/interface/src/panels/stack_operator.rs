use crate::panels::properties_content::StackKind;
use melyth_foundation::names::name_words::words_after;

pub const STACK_FAMILY: &str = "properties_stack";

pub const STACK_OPERATOR_PREFIX: &str = "properties_stack.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackVerb {
    Apply,
    Activate,
    MoveUp,
    MoveDown,
    Duplicate,
    Remove,
    FillRange,
}

impl StackVerb {
    pub const ALL: [StackVerb; 7] = [
        StackVerb::Apply,
        StackVerb::Activate,
        StackVerb::MoveUp,
        StackVerb::MoveDown,
        StackVerb::Duplicate,
        StackVerb::Remove,
        StackVerb::FillRange,
    ];

    pub fn is_offered_by(self, kind: StackKind) -> bool {
        match self {
            StackVerb::Apply => {
                matches!(kind, StackKind::Modifier | StackKind::ObjectConstraint | StackKind::BoneConstraint)
            }
            StackVerb::Duplicate => kind != StackKind::StyleModule,
            StackVerb::FillRange => false,
            StackVerb::Activate => kind == StackKind::StripModifier,
            StackVerb::MoveUp | StackVerb::MoveDown | StackVerb::Remove => true,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            StackVerb::Apply => "apply",
            StackVerb::Activate => "activate",
            StackVerb::MoveUp => "move_up",
            StackVerb::MoveDown => "move_down",
            StackVerb::Duplicate => "duplicate",
            StackVerb::Remove => "remove",
            StackVerb::FillRange => "fill_range",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StackVerb::Apply => "Apply",
            StackVerb::Activate => "Set Active",
            StackVerb::MoveUp => "Move Up",
            StackVerb::MoveDown => "Move Down",
            StackVerb::Duplicate => "Duplicate",
            StackVerb::Remove => "Delete",
            StackVerb::FillRange => "Fill Range by Selection",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            StackVerb::Apply => "CHECKMARK",
            StackVerb::Activate => "LAYER_ACTIVE",
            StackVerb::MoveUp => "TRIA_UP",
            StackVerb::MoveDown => "TRIA_DOWN",
            StackVerb::Duplicate => "DUPLICATE",
            StackVerb::Remove => "X",
            StackVerb::FillRange => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackOperator {
    pub kind: StackKind,
    pub verb: StackVerb,
    pub index: usize,
}

impl StackOperator {
    pub fn id(self) -> String {
        format!("{STACK_OPERATOR_PREFIX}{}.{}.{}", self.kind.id(), self.verb.id(), self.index)
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::of_rest(words_after(id, &[STACK_FAMILY], '.')?)
    }

    pub fn of_rest(rest: &str) -> Option<Self> {
        let mut parts = rest.split('.');
        let kind = StackKind::of_id(parts.next()?)?;
        let verb_id = parts.next()?;
        let verb = *STACK_VERBS_BY_ID.get(verb_id)?;
        let index = parts.next()?.parse().ok()?;

        parts.next().is_none().then_some(Self { kind, verb, index })
    }
}

static STACK_VERBS_BY_ID: std::sync::LazyLock<std::collections::HashMap<&'static str, StackVerb>> =
    std::sync::LazyLock::new(|| StackVerb::ALL.into_iter().map(|entry| (entry.id(), entry)).collect());

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::line_style::data::LineStyleModifierStack;

    #[test]
    fn a_stack_operator_round_trips_through_its_id() {
        let operator = StackOperator { kind: StackKind::BoneConstraint, verb: StackVerb::MoveDown, index: 3 };

        assert_eq!(StackOperator::parse(&operator.id()), Some(operator));
        assert_eq!(StackOperator::parse("properties_stack.modifier.explode.0"), None);

        for stack in LineStyleModifierStack::ALL {
            let fills = StackOperator { kind: StackKind::LineStyle(stack), verb: StackVerb::FillRange, index: 1 };

            assert_eq!(StackOperator::parse(&fills.id()), Some(fills));
        }
    }

    #[test]
    fn only_a_strip_modifier_is_made_active_and_none_is_applied() {
        assert!(StackVerb::Activate.is_offered_by(StackKind::StripModifier));
        assert!(!StackVerb::Activate.is_offered_by(StackKind::Modifier));
        assert!(!StackVerb::Apply.is_offered_by(StackKind::StripModifier));
        assert!(!StackVerb::Apply.is_offered_by(StackKind::ShaderEffect));
        assert!(!StackVerb::Duplicate.is_offered_by(StackKind::StyleModule));
    }
}
