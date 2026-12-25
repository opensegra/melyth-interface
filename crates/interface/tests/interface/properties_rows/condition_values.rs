use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::condition_clause::{ClauseTest, ConditionClause, Measure, parsed_clause};

const OTHER_CHOICE: &str = "__another_choice__";
const CONTEXT_PREFIX: &str = "context.";
const NEVER_CLAUSE: &str = "never";
const ALTERNATIVE_SEPARATOR: &str = "||";
const CLAUSE_SEPARATOR: &str = "&&";

pub fn alternatives_of(condition: &str) -> Vec<Vec<ConditionClause>> {
    condition
        .split(ALTERNATIVE_SEPARATOR)
        .map(|alternative| alternative.split(CLAUSE_SEPARATOR).map(|clause| parsed_clause(clause.trim())).collect())
        .collect()
}

pub fn is_typed_clause(clause: &ConditionClause) -> bool {
    matches!(clause.test, ClauseTest::Ordered { .. } | ClauseTest::Exists { .. } | ClauseTest::IsType { .. })
        || clause.compared_path.starts_with(CONTEXT_PREFIX)
}

fn ordered_value(
    clause: &ConditionClause,
    meets: bool,
    values: &mut HashMap<String, ShownValue>,
) -> Option<ShownValue> {
    let ClauseTest::Ordered { measure, ordering, bound } = &clause.test else { return None };

    for path in bound.paths() {
        values.entry(path.clone()).or_insert(ShownValue::Whole(0));
    }

    let total = bound.total(values)?;
    let chosen = [total, total + 1.0, total - 1.0]
        .into_iter()
        .filter(|candidate| *measure == Measure::Value || *candidate >= 0.0)
        .find(|candidate| ordering.holds(*candidate, total) == meets)?;

    Some(match measure {
        Measure::Value => ShownValue::Real(chosen),
        Measure::Count => ShownValue::Whole(chosen as i64),
    })
}

pub fn set_clause(clause: &ConditionClause, meets: bool, values: &mut HashMap<String, ShownValue>) -> bool {
    let path = clause.compared_path.clone();
    let chosen = match &clause.test {
        ClauseTest::PanelState(_) => return meets && clause.source != NEVER_CLAUSE,
        ClauseTest::Truthy { negated } => ShownValue::Flag(meets != *negated),
        ClauseTest::Equal { expected } if meets => ShownValue::Choice(expected.clone()),
        ClauseTest::NotEqual { expected } if !meets => ShownValue::Choice(expected.clone()),
        ClauseTest::Equal { .. } | ClauseTest::NotEqual { .. } => ShownValue::Choice(OTHER_CHOICE.to_owned()),
        ClauseTest::HasFlag { flag } => ShownValue::Text(if meets { flag.clone() } else { OTHER_CHOICE.to_owned() }),
        ClauseTest::Exists { negated } if meets != *negated => ShownValue::Flag(true),
        ClauseTest::Exists { .. } => ShownValue::Missing,
        ClauseTest::IsType { type_name, negated } => {
            let found = if meets != *negated { type_name.clone() } else { OTHER_CHOICE.to_owned() };

            values.insert(clause.read_paths[0].clone(), ShownValue::Text(found));

            return true;
        }
        ClauseTest::ReadOnly { negated } => {
            values.insert(clause.read_paths[0].clone(), ShownValue::Flag(meets != *negated));

            return true;
        }
        ClauseTest::EndsWith { suffixes, negated } => match suffixes.first() {
            Some(suffix) if meets != *negated => ShownValue::Text(suffix.clone()),
            _ => ShownValue::Text(OTHER_CHOICE.to_owned()),
        },
        ClauseTest::Ordered { .. } => match ordered_value(clause, meets, values) {
            Some(shown) => shown,
            None => return false,
        },
    };

    values.insert(path, chosen);

    true
}

pub fn meeting_values(alternative: &[ConditionClause]) -> Option<HashMap<String, ShownValue>> {
    let mut values = HashMap::new();

    alternative.iter().all(|clause| set_clause(clause, true, &mut values)).then_some(values)
}

pub fn failing_values(alternative: &[ConditionClause], failed: usize) -> Option<HashMap<String, ShownValue>> {
    let mut values = HashMap::new();
    let others_met = alternative
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != failed)
        .all(|(_, clause)| set_clause(clause, true, &mut values));

    (others_met && set_clause(&alternative[failed], false, &mut values)).then_some(values)
}
