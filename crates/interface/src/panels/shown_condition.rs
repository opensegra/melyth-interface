use std::collections::HashMap;
use std::sync::Arc;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::condition_clause::{ConditionClause, is_clause_met, is_polled_clause_met, parsed_clause};
use crate::panels::panel_state_context::PanelStateContext;

#[derive(Debug)]
struct ParsedCondition {
    source: String,
    alternatives: Vec<Vec<ConditionClause>>,
    unsupplied_reads_fail: bool,
}

#[derive(Clone, Debug)]
pub struct Condition {
    prepared: Arc<ParsedCondition>,
}

impl Eq for Condition {}

impl PartialEq for Condition {
    fn eq(&self, other: &Condition) -> bool {
        Arc::ptr_eq(&self.prepared, &other.prepared)
            || (self.prepared.source == other.prepared.source
                && self.prepared.unsupplied_reads_fail == other.prepared.unsupplied_reads_fail)
    }
}

impl From<&str> for Condition {
    fn from(source: &str) -> Condition {
        Condition::parsed(source)
    }
}

impl From<String> for Condition {
    fn from(source: String) -> Condition {
        Condition::parsed(&source)
    }
}

impl From<&String> for Condition {
    fn from(source: &String) -> Condition {
        Condition::parsed(source)
    }
}

impl Condition {
    pub fn parsed(source: &str) -> Condition {
        Condition::prepared(source, false)
    }

    pub fn polled(source: &str) -> Condition {
        Condition::prepared(source, true)
    }

    fn prepared(source: &str, unsupplied_reads_fail: bool) -> Condition {
        let alternatives = source
            .split("||")
            .map(|alternative| alternative.split("&&").map(|clause| parsed_clause(clause.trim())).collect())
            .collect();

        Condition {
            prepared: Arc::new(ParsedCondition { source: source.to_owned(), alternatives, unsupplied_reads_fail }),
        }
    }

    pub fn source(&self) -> &str {
        &self.prepared.source
    }

    pub fn read_paths(&self) -> Vec<String> {
        self.prepared.alternatives.iter().flatten().flat_map(|clause| clause.read_paths.iter().cloned()).collect()
    }

    pub fn is_met(&self, values: &HashMap<String, ShownValue>, states: &PanelStateContext) -> bool {
        let clause_met = if self.prepared.unsupplied_reads_fail { is_polled_clause_met } else { is_clause_met };

        self.prepared
            .alternatives
            .iter()
            .any(|alternative| alternative.iter().all(|clause| clause_met(clause, values, states)))
    }

    pub fn unsupplied_reads(&self, values: &HashMap<String, ShownValue>) -> Vec<String> {
        self.read_paths().into_iter().filter(|path| !values.contains_key(path)).collect()
    }
}

pub fn condition_paths(condition: &Condition) -> Vec<String> {
    condition.read_paths()
}

pub fn is_condition_met(
    condition: &Condition,
    values: &HashMap<String, ShownValue>,
    states: &PanelStateContext,
) -> bool {
    condition.is_met(values, states)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_condition_matches_its_value_and_unknown_paths_show() {
        let values = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("CYCLES".to_owned()))]);

        let states = PanelStateContext::of_recorded("object=camera", &[], &[], None);

        assert!(is_condition_met(&Condition::from("scene.render.engine == \"CYCLES\""), &values, &states));
        assert!(!is_condition_met(&Condition::from("scene.render.engine == \"BLENDER_EEVEE\""), &values, &states));
        assert!(is_condition_met(
            &Condition::from("scene.render.engine != \"BLENDER_EEVEE\" && unknown.path"),
            &values,
            &states
        ));
        assert!(!is_condition_met(
            &Condition::from("state in objectMesh && scene.render.engine == \"CYCLES\""),
            &values,
            &states
        ));
        assert_eq!(condition_paths(&Condition::from("a.b == \"X\" && !c.d")), vec!["a.b".to_owned(), "c.d".to_owned()]);
        assert_eq!(condition_paths(&Condition::from("a.b has \"X\"")), vec!["a.b".to_owned()]);

        let flags = HashMap::from([
            ("m.data_types_verts".to_owned(), ShownValue::Text("VGROUP_WEIGHTS, COLOR_VERTEX".to_owned())),
            ("m.use_bisect_axis".to_owned(), ShownValue::Reals(vec![0.0, 1.0, 0.0])),
            ("m.use_axis".to_owned(), ShownValue::Reals(vec![0.0, 0.0, 0.0])),
        ]);

        assert!(is_condition_met(&Condition::from("m.data_types_verts has \"COLOR_VERTEX\""), &flags, &states));
        assert!(!is_condition_met(&Condition::from("m.data_types_verts has \"VGROUP\""), &flags, &states));
        assert!(is_condition_met(&Condition::from("m.use_bisect_axis"), &flags, &states));
        assert!(!is_condition_met(&Condition::from("m.use_axis"), &flags, &states));
        assert_eq!(
            condition_paths(&Condition::from("state in objectMesh|objectCamera && a.b")),
            vec!["a.b".to_owned()]
        );
    }

    #[test]
    fn a_polled_condition_fails_on_an_unsupplied_read_and_reads_missing_as_none() {
        let states = PanelStateContext::default();
        let supplied = HashMap::from([
            ("context.active_object".to_owned(), ShownValue::Flag(true)),
            ("Object.type".to_owned(), ShownValue::Choice("MESH".to_owned())),
            ("Mesh.polygons".to_owned(), ShownValue::Whole(6)),
            ("context.edit_object".to_owned(), ShownValue::Missing),
        ]);
        let mesh = Condition::polled("context.active_object && Object.type == \"MESH\" && #Mesh.polygons > 0");

        assert!(mesh.is_met(&supplied, &states));
        assert!(mesh.unsupplied_reads(&supplied).is_empty());
        assert!(!Condition::polled("context.active_object && unknown.path").is_met(&supplied, &states));
        assert!(!Condition::polled("!unknown.path").is_met(&supplied, &states));
        assert!(!Condition::polled("unknown.path != \"MESH\"").is_met(&supplied, &states));
        assert!(!Condition::polled("#unknown.path > 0").is_met(&supplied, &states));
        assert!(Condition::parsed("context.active_object && unknown.path").is_met(&supplied, &states));
        assert_eq!(
            Condition::polled("context.active_object && unknown.path").unsupplied_reads(&supplied),
            vec!["unknown.path".to_owned()]
        );
        assert!(!Condition::polled("context.edit_object").is_met(&supplied, &states));
        assert!(Condition::polled("!context.edit_object").is_met(&supplied, &states));
        assert!(Condition::polled("context.edit_object missing").is_met(&supplied, &states));
        assert!(!Condition::polled("context.edit_object exists").is_met(&supplied, &states));
        assert!(!Condition::polled("context.edit_object == \"MESH\"").is_met(&supplied, &states));
        assert!(Condition::polled("context.edit_object != \"MESH\"").is_met(&supplied, &states));
        assert!(Condition::polled("context.active_object || unknown.path").is_met(&supplied, &states));
        assert_ne!(Condition::polled("a.b"), Condition::parsed("a.b"));
    }
}
