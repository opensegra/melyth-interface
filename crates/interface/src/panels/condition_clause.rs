use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::panel_state_context::{PanelStateContext, PreparedStateClause};

const FLAG_OPERATOR: &str = " has ";
const ENDS_OPERATOR: &str = " ends ";
const NOT_ENDS_OPERATOR: &str = " ends not ";
const EXISTS_SUFFIX: &str = " exists";
const MISSING_SUFFIX: &str = " missing";
const TYPE_OPERATOR: &str = " is ";
const NOT_TYPE_OPERATOR: &str = " is not ";
const COUNT_MARK: char = '#';
const CONTEXT_PREFIX: &str = "context.";
const TYPE_FIELD: &str = ".rna_type";
const READ_ONLY_SUFFIX: &str = " readonly";
const EDITABLE_SUFFIX: &str = " editable";
const READ_ONLY_FIELD: &str = ".is_property_readonly";
const QUOTE: char = '"';
const ORDERING_OPERATORS: [(&str, Ordering); 6] = [
    (" >= ", Ordering::AtLeast),
    (" <= ", Ordering::AtMost),
    (" != ", Ordering::Unequal),
    (" == ", Ordering::Equal),
    (" > ", Ordering::Greater),
    (" < ", Ordering::Less),
];
const ADDED_TERM: &str = "+";
const SUBTRACTED_TERM: &str = "-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordering {
    Greater,
    AtLeast,
    Less,
    AtMost,
    Equal,
    Unequal,
}

impl Ordering {
    pub fn holds(self, measured: f64, bound: f64) -> bool {
        match self {
            Ordering::Greater => measured > bound,
            Ordering::AtLeast => measured >= bound,
            Ordering::Less => measured < bound,
            Ordering::AtMost => measured <= bound,
            Ordering::Equal => (measured - bound).abs() <= f64::EPSILON,
            Ordering::Unequal => (measured - bound).abs() > f64::EPSILON,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Value,
    Count,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoundTerm {
    Number(f64),
    Path(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bound {
    terms: Vec<(f64, BoundTerm)>,
}

impl Bound {
    fn parsed(text: &str) -> Option<Bound> {
        let mut terms = Vec::new();
        let mut sign = 1.0;

        for token in text.split_whitespace() {
            match token {
                ADDED_TERM => sign = 1.0,
                SUBTRACTED_TERM => sign = -1.0,
                _ if token.starts_with(QUOTE) => return None,
                _ => {
                    let term =
                        token.parse::<f64>().map_or_else(|_| BoundTerm::Path(token.to_owned()), BoundTerm::Number);

                    terms.push((sign, term));
                    sign = 1.0;
                }
            }
        }

        (!terms.is_empty()).then_some(Bound { terms })
    }

    pub fn paths(&self) -> impl Iterator<Item = &String> {
        self.terms.iter().filter_map(|(_, term)| match term {
            BoundTerm::Path(path) => Some(path),
            BoundTerm::Number(_) => None,
        })
    }

    fn rooted(&self, root_of_path: &dyn Fn(&str) -> Option<String>) -> Bound {
        let terms = self
            .terms
            .iter()
            .map(|(sign, term)| match term {
                BoundTerm::Path(path) => {
                    (*sign, BoundTerm::Path(root_of_path(path).unwrap_or_else(|| path.to_owned())))
                }
                BoundTerm::Number(number) => (*sign, BoundTerm::Number(*number)),
            })
            .collect();

        Bound { terms }
    }

    pub fn total(&self, values: &HashMap<String, ShownValue>) -> Option<f64> {
        self.terms.iter().try_fold(0.0, |sum, (sign, term)| {
            let amount = match term {
                BoundTerm::Number(number) => *number,
                BoundTerm::Path(path) => number_of(values.get(path)?)?,
            };

            Some(sum + sign * amount)
        })
    }
}

#[derive(Clone, Debug)]
pub enum ClauseTest {
    PanelState(PreparedStateClause),
    HasFlag { flag: String },
    NotEqual { expected: String },
    Equal { expected: String },
    Truthy { negated: bool },
    Ordered { measure: Measure, ordering: Ordering, bound: Bound },
    Exists { negated: bool },
    IsType { type_name: String, negated: bool },
    EndsWith { suffixes: Vec<String>, negated: bool },
    ReadOnly { negated: bool },
}

#[derive(Clone, Debug)]
pub struct ConditionClause {
    pub source: String,
    pub compared_path: String,
    pub read_paths: Vec<String>,
    pub test: ClauseTest,
}

impl ConditionClause {
    pub fn rooted(&self, root_of_path: &dyn Fn(&str) -> Option<String>) -> Option<ConditionClause> {
        let bound_paths_rooted = match &self.test {
            ClauseTest::Ordered { bound, .. } => bound.paths().any(|path| root_of_path(path).is_some()),
            _ => false,
        };
        let compared = root_of_path(&self.compared_path);

        if compared.is_none() && !bound_paths_rooted {
            return None;
        }

        let compared = compared.unwrap_or_else(|| self.compared_path.clone());
        let test = match &self.test {
            ClauseTest::Ordered { measure, ordering, bound } => {
                ClauseTest::Ordered { measure: *measure, ordering: *ordering, bound: bound.rooted(root_of_path) }
            }
            unbound => unbound.clone(),
        };

        Some(clause_of(&self.source, &compared, test))
    }
}

fn quoted(expected: &str) -> String {
    expected.trim().trim_matches(QUOTE).to_owned()
}

fn quoted_list(listed: &str) -> Vec<String> {
    listed.split_whitespace().map(quoted).collect()
}

fn clause_of(source: &str, compared_path: &str, test: ClauseTest) -> ConditionClause {
    let mut read_paths = vec![compared_path.to_owned()];

    match &test {
        ClauseTest::Ordered { bound, .. } => read_paths.extend(bound.paths().cloned()),
        ClauseTest::IsType { .. } => read_paths = vec![format!("{compared_path}{TYPE_FIELD}")],
        ClauseTest::ReadOnly { .. } => read_paths = vec![read_only_path(compared_path)],
        _ => {}
    }

    read_paths.retain(|path| !path.is_empty());

    ConditionClause { source: source.to_owned(), compared_path: compared_path.to_owned(), read_paths, test }
}

fn ordered_clause(source: &str) -> Option<ConditionClause> {
    let (at, operator, ordering) = ORDERING_OPERATORS
        .iter()
        .filter_map(|(operator, ordering)| source.find(operator).map(|at| (at, *operator, *ordering)))
        .min_by_key(|(at, operator, _)| (*at, usize::MAX - operator.len()))?;
    let (measured, bound) = (&source[..at], &source[at + operator.len()..]);
    let measured = measured.trim();

    if matches!(ordering, Ordering::Equal | Ordering::Unequal) && bound.trim().starts_with(QUOTE) {
        let test = match ordering {
            Ordering::Equal => ClauseTest::Equal { expected: quoted(bound) },
            _ => ClauseTest::NotEqual { expected: quoted(bound) },
        };

        return Some(clause_of(source, measured, test));
    }

    let (measure, path) = match measured.strip_prefix(COUNT_MARK) {
        Some(counted) => (Measure::Count, counted),
        None => (Measure::Value, measured),
    };
    let test = ClauseTest::Ordered { measure, ordering, bound: Bound::parsed(bound)? };

    Some(clause_of(source, path, test))
}

pub fn read_only_path(path: &str) -> String {
    format!("{path}{READ_ONLY_FIELD}")
}

pub fn parsed_clause(clause: &str) -> ConditionClause {
    if let Some(prepared) = PreparedStateClause::of(clause) {
        return ConditionClause {
            source: clause.to_owned(),
            compared_path: String::new(),
            read_paths: Vec::new(),
            test: ClauseTest::PanelState(prepared),
        };
    }
    if let Some(path) = clause.strip_suffix(READ_ONLY_SUFFIX) {
        return clause_of(clause, path.trim(), ClauseTest::ReadOnly { negated: false });
    }
    if let Some(path) = clause.strip_suffix(EDITABLE_SUFFIX) {
        return clause_of(clause, path.trim(), ClauseTest::ReadOnly { negated: true });
    }
    if let Some(path) = clause.strip_suffix(EXISTS_SUFFIX) {
        return clause_of(clause, path.trim(), ClauseTest::Exists { negated: false });
    }
    if let Some(path) = clause.strip_suffix(MISSING_SUFFIX) {
        return clause_of(clause, path.trim(), ClauseTest::Exists { negated: true });
    }
    if let Some((path, type_name)) = clause.split_once(NOT_TYPE_OPERATOR) {
        return clause_of(clause, path.trim(), ClauseTest::IsType { type_name: quoted(type_name), negated: true });
    }
    if let Some((path, type_name)) = clause.split_once(TYPE_OPERATOR) {
        return clause_of(clause, path.trim(), ClauseTest::IsType { type_name: quoted(type_name), negated: false });
    }
    if let Some((path, suffixes)) = clause.split_once(NOT_ENDS_OPERATOR) {
        return clause_of(clause, path.trim(), ClauseTest::EndsWith { suffixes: quoted_list(suffixes), negated: true });
    }
    if let Some((path, suffixes)) = clause.split_once(ENDS_OPERATOR) {
        return clause_of(
            clause,
            path.trim(),
            ClauseTest::EndsWith { suffixes: quoted_list(suffixes), negated: false },
        );
    }
    if let Some((path, flag)) = clause.split_once(FLAG_OPERATOR) {
        return clause_of(clause, path.trim(), ClauseTest::HasFlag { flag: quoted(flag) });
    }
    if let Some(ordered) = ordered_clause(clause) {
        return ordered;
    }
    if let Some((path, expected)) = clause.split_once("!=") {
        return clause_of(clause, path.trim(), ClauseTest::NotEqual { expected: quoted(expected) });
    }
    if let Some((path, expected)) = clause.split_once("==") {
        return clause_of(clause, path.trim(), ClauseTest::Equal { expected: quoted(expected) });
    }

    let path = clause.trim_start_matches('!').trim();

    clause_of(clause, path, ClauseTest::Truthy { negated: clause.starts_with('!') })
}

fn number_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Flag(flag) => Some(f64::from(u8::from(*flag))),
        ShownValue::Whole(whole) => Some(*whole as f64),
        ShownValue::Real(real) => Some(*real),
        ShownValue::Text(text) | ShownValue::Choice(text) => text.trim().parse().ok(),
        ShownValue::Reals(_) | ShownValue::Flags(_) | ShownValue::Missing => None,
    }
}

fn count_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Whole(whole) => Some(*whole as f64),
        ShownValue::Reals(reals) => Some(reals.len() as f64),
        ShownValue::Flags(flags) => Some(flags.len() as f64),
        ShownValue::Text(text) | ShownValue::Choice(text) => {
            Some(text.split(',').filter(|listed| !listed.trim().is_empty()).count() as f64)
        }
        ShownValue::Flag(_) | ShownValue::Real(_) | ShownValue::Missing => None,
    }
}

fn is_unread(shown: Option<&ShownValue>) -> bool {
    matches!(shown, None | Some(ShownValue::Missing))
}

pub fn is_clause_met(
    clause: &ConditionClause,
    values: &HashMap<String, ShownValue>,
    states: &PanelStateContext,
) -> bool {
    let path = clause.compared_path.as_str();

    match &clause.test {
        ClauseTest::PanelState(prepared) => states.prepared_clause_holds(prepared),
        ClauseTest::HasFlag { flag } => includes_flag(path, flag, values),
        ClauseTest::NotEqual { expected } => compared(path, expected, values).is_none_or(|equal| !equal),
        ClauseTest::Equal { expected } => compared(path, expected, values).unwrap_or(true),
        ClauseTest::Truthy { negated } => is_truthy_met(path, *negated, values),
        ClauseTest::Ordered { measure, ordering, bound } => {
            let measured = values.get(path).and_then(|shown| match measure {
                Measure::Value => number_of(shown),
                Measure::Count => count_of(shown),
            });

            match (measured, bound.total(values)) {
                (Some(measured), Some(bound)) => ordering.holds(measured, bound),
                _ => true,
            }
        }
        ClauseTest::Exists { negated } => match values.get(path) {
            None => true,
            Some(ShownValue::Missing) => *negated,
            Some(_) => !*negated,
        },
        ClauseTest::IsType { type_name, negated } => match values.get(&clause.read_paths[0]) {
            Some(ShownValue::Text(found) | ShownValue::Choice(found)) => (found == type_name) != *negated,
            _ => true,
        },
        ClauseTest::ReadOnly { negated } => match values.get(&clause.read_paths[0]) {
            Some(ShownValue::Flag(read_only)) => *read_only != *negated,
            _ => true,
        },
        ClauseTest::EndsWith { suffixes, negated } => match values.get(path) {
            Some(ShownValue::Text(found) | ShownValue::Choice(found)) => {
                suffixes.iter().any(|suffix| found.ends_with(suffix.as_str())) != *negated
            }
            _ => true,
        },
    }
}

pub fn is_polled_clause_met(
    clause: &ConditionClause,
    values: &HashMap<String, ShownValue>,
    states: &PanelStateContext,
) -> bool {
    if clause.read_paths.iter().any(|path| !values.contains_key(path)) {
        return false;
    }
    if !clause.read_paths.iter().any(|path| values.get(path) == Some(&ShownValue::Missing)) {
        return is_clause_met(clause, values, states);
    }

    match &clause.test {
        ClauseTest::PanelState(prepared) => states.prepared_clause_holds(prepared),
        ClauseTest::NotEqual { .. } => true,
        ClauseTest::Truthy { negated }
        | ClauseTest::Exists { negated }
        | ClauseTest::IsType { negated, .. }
        | ClauseTest::EndsWith { negated, .. } => *negated,
        ClauseTest::HasFlag { .. }
        | ClauseTest::Equal { .. }
        | ClauseTest::Ordered { .. }
        | ClauseTest::ReadOnly { .. } => false,
    }
}

fn is_truthy_met(path: &str, negated: bool, values: &HashMap<String, ShownValue>) -> bool {
    let shown = values.get(path);

    if is_unread(shown) {
        return !path.starts_with(CONTEXT_PREFIX) || !negated;
    }

    let truthy = match shown {
        Some(ShownValue::Flag(flag)) => *flag,
        Some(ShownValue::Whole(whole)) => *whole != 0,
        Some(ShownValue::Real(real)) => *real != 0.0,
        Some(ShownValue::Text(text) | ShownValue::Choice(text)) => !text.is_empty(),
        Some(ShownValue::Reals(reals)) => reals.iter().any(|real| *real != 0.0),
        Some(ShownValue::Flags(flags)) => flags.iter().any(|flag| *flag),
        Some(ShownValue::Missing) | None => true,
    };

    truthy != negated
}

fn includes_flag(path: &str, flag: &str, values: &HashMap<String, ShownValue>) -> bool {
    match values.get(path) {
        Some(ShownValue::Text(listed) | ShownValue::Choice(listed)) => {
            listed.split([',', ' ']).any(|listed_flag| listed_flag == flag)
        }
        Some(_) => false,
        None => true,
    }
}

fn compared(path: &str, expected: &str, values: &HashMap<String, ShownValue>) -> Option<bool> {
    let shown = match values.get(path)? {
        ShownValue::Choice(text) | ShownValue::Text(text) => text.clone(),
        ShownValue::Flag(flag) => flag.to_string(),
        ShownValue::Whole(whole) => whole.to_string(),
        ShownValue::Real(real) => real.to_string(),
        ShownValue::Reals(_) | ShownValue::Flags(_) | ShownValue::Missing => return None,
    };

    Some(shown.eq_ignore_ascii_case(expected))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::shown_condition::{Condition, condition_paths, is_condition_met};

    fn met(source: &str, values: &HashMap<String, ShownValue>) -> bool {
        is_condition_met(&Condition::from(source), values, &PanelStateContext::default())
    }

    #[test]
    fn a_number_comparison_reads_both_sides_and_unknown_sides_show() {
        let values = HashMap::from([
            ("Bone.bbone_segments".to_owned(), ShownValue::Whole(4)),
            ("Strip.left_handle".to_owned(), ShownValue::Whole(10)),
            ("Strip.duration".to_owned(), ShownValue::Whole(5)),
            ("Scene.frame_current".to_owned(), ShownValue::Whole(12)),
            ("Curve.extrude".to_owned(), ShownValue::Real(0.0)),
        ]);

        assert!(met("Bone.bbone_segments > 1", &values));
        assert!(!met("Bone.bbone_segments <= 1", &values));
        assert!(!met("Curve.extrude > 0", &values));
        assert!(met(
            "Scene.frame_current >= Strip.left_handle && Scene.frame_current <= Strip.left_handle + Strip.duration",
            &values
        ));
        assert!(!met("Scene.frame_current > Strip.left_handle + Strip.duration - 1", &values));
        assert!(met("Unread.amount > 3", &values));
        assert_eq!(
            condition_paths(&Condition::from("Scene.frame_current <= Strip.left_handle + Strip.duration")),
            vec!["Scene.frame_current".to_owned(), "Strip.left_handle".to_owned(), "Strip.duration".to_owned()]
        );
    }

    #[test]
    fn a_count_an_attribute_test_and_a_type_test_are_typed_clauses() {
        let values = HashMap::from([
            ("Object.material_slots".to_owned(), ShownValue::Text("Red, Blue".to_owned())),
            ("TrackToConstraint.head_tail".to_owned(), ShownValue::Real(0.5)),
            ("ActionConstraint.head_tail".to_owned(), ShownValue::Missing),
            ("SpaceProperties.pin_id.rna_type".to_owned(), ShownValue::Text("ParticleSettings".to_owned())),
            ("Text.name".to_owned(), ShownValue::Text("shader.osl".to_owned())),
        ]);

        assert!(met("#Object.material_slots > 1", &values));
        assert!(!met("#Object.material_slots > 2", &values));
        assert!(met("TrackToConstraint.head_tail exists", &values));
        assert!(met("Text.name ends \".osl\" \".oso\"", &values));
        assert!(!met("Text.name ends not \".osl\" \".oso\"", &values));
        assert!(!met("ActionConstraint.head_tail exists", &values));
        assert!(met("ActionConstraint.head_tail missing", &values));
        assert!(met("SpaceProperties.pin_id is \"ParticleSettings\"", &values));
        assert!(!met("SpaceProperties.pin_id is not \"ParticleSettings\"", &values));
        assert!(!met("SpaceProperties.pin_id is \"Texture\"", &values));
        assert_eq!(
            condition_paths(&Condition::from("SpaceProperties.pin_id is \"Texture\" && #Object.material_slots > 1")),
            vec!["SpaceProperties.pin_id.rna_type".to_owned(), "Object.material_slots".to_owned()]
        );
    }

    #[test]
    fn a_read_only_clause_reads_the_editability_the_editor_publishes() {
        let values = HashMap::from([
            (read_only_path("AssetMetaData.license"), ShownValue::Flag(true)),
            (read_only_path("AssetMetaData.author"), ShownValue::Flag(false)),
        ]);

        assert!(met("AssetMetaData.license readonly", &values));
        assert!(!met("AssetMetaData.license editable", &values));
        assert!(met("AssetMetaData.author editable", &values));
        assert!(met("AssetMetaData.copyright editable", &values));
        assert_eq!(
            condition_paths(&Condition::from("AssetMetaData.author editable")),
            vec!["AssetMetaData.author.is_property_readonly".to_owned()]
        );
    }

    #[test]
    fn an_unpublished_context_member_is_present_as_the_panel_poll_requires() {
        let mut values = HashMap::new();

        assert!(met("context.bone", &values));
        assert!(!met("!context.bone", &values));
        assert!(met("context.mode == \"POSE\"", &values));

        values.insert("context.bone".to_owned(), ShownValue::Missing);
        assert!(!met("!context.bone", &values));

        values.insert("context.bone".to_owned(), ShownValue::Text(String::new()));
        assert!(met("!context.bone", &values));
    }

    #[test]
    fn a_quoted_value_holding_an_operator_stays_an_equality() {
        let values = HashMap::from([("a.b".to_owned(), ShownValue::Choice("x >= y".to_owned()))]);

        assert!(met("a.b == \"x >= y\"", &values));
        assert!(!met("a.b != \"x >= y\"", &values));
    }
}
