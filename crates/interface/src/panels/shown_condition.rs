use std::collections::HashMap;
use std::sync::Arc;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::condition_clause::{ConditionClause, is_clause_met, is_polled_clause_met, parsed_clause};
use crate::panels::panel_state_context::PanelStateContext;

#[derive(Debug)]
struct ParsedCondition {
    source: String,
    alternatives: Vec<Vec<Arc<ConditionClause>>>,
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
            .map(|alternative| alternative.split("&&").map(|clause| Arc::new(parsed_clause(clause.trim()))).collect())
            .collect();

        Condition {
            prepared: Arc::new(ParsedCondition { source: source.to_owned(), alternatives, unsupplied_reads_fail }),
        }
    }

    pub fn joined(first: &Condition, second: &Condition) -> Condition {
        let mut alternatives = first.prepared.alternatives.clone();
        let mut following = second.prepared.alternatives.iter().cloned();

        if let (Some(last), Some(next)) = (alternatives.last_mut(), following.next()) {
            last.extend(next);
        }

        alternatives.extend(following);

        Condition {
            prepared: Arc::new(ParsedCondition {
                source: format!("{} && {}", first.source(), second.source()),
                alternatives,
                unsupplied_reads_fail: first.prepared.unsupplied_reads_fail || second.prepared.unsupplied_reads_fail,
            }),
        }
    }

    pub fn rooted(&self, root_of_path: &dyn Fn(&str) -> Option<String>) -> Condition {
        let mut rooted_paths = Vec::new();
        let alternatives = self
            .prepared
            .alternatives
            .iter()
            .map(|alternative| {
                alternative
                    .iter()
                    .map(|clause| match clause.rooted(root_of_path) {
                        Some(rooted) => {
                            rooted_paths.extend(rooted.read_paths.iter().cloned());

                            Arc::new(rooted)
                        }
                        None => Arc::clone(clause),
                    })
                    .collect()
            })
            .collect();

        if rooted_paths.is_empty() {
            return self.clone();
        }

        Condition {
            prepared: Arc::new(ParsedCondition {
                source: format!("{} [{}]", self.source(), rooted_paths.join(", ")),
                alternatives,
                unsupplied_reads_fail: self.prepared.unsupplied_reads_fail,
            }),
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
    fn joined_conditions_read_as_their_joined_text() {
        let texts = [
            "state in objectMesh|objectCamera",
            "a.b == \"X\" || !c.d",
            "subject {\"brush\": true}",
            "e.f || g.h && i.j",
        ];

        for first in texts {
            for second in texts {
                let joined = Condition::joined(&Condition::from(first), &Condition::from(second));
                let written = Condition::from(format!("{first} && {second}"));

                assert_eq!(joined, written);
                assert_eq!(format!("{:?}", joined.prepared), format!("{:?}", written.prepared));
            }
        }
    }

    #[test]
    fn a_rooted_condition_reads_the_paths_of_its_owner() {
        let root_of_path = |path: &str| path.strip_prefix("Light.").map(|field| format!("objects[\"Is it\"].data.{field}"));
        let written = Condition::from("Light.type == \"AREA\" && context.scene || Light.size > Light.shape + 1");
        let rooted = written.rooted(&root_of_path);
        let states = PanelStateContext::default();
        let point = HashMap::from([
            ("objects[\"Is it\"].data.type".to_owned(), ShownValue::Choice("POINT".to_owned())),
            ("objects[\"Is it\"].data.size".to_owned(), ShownValue::Real(1.0)),
            ("objects[\"Is it\"].data.shape".to_owned(), ShownValue::Real(1.0)),
        ]);

        assert!(written.is_met(&point, &states));
        assert!(!rooted.is_met(&point, &states));
        assert_ne!(written, rooted);
        assert_eq!(
            rooted.read_paths(),
            [
                "objects[\"Is it\"].data.type",
                "context.scene",
                "objects[\"Is it\"].data.size",
                "objects[\"Is it\"].data.shape"
            ]
        );
        assert_eq!(Condition::from("context.scene").rooted(&root_of_path), Condition::from("context.scene"));
    }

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
