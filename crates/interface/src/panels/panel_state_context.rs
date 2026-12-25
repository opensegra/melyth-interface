use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::panel_subject::PanelSubject;
use crate::panels::subject_condition::SubjectCondition;
use melyth_foundation::names::name_words::words_after;

const PANEL_STATE_NAMES: &str = include_str!("../../data/interface/panels/panel_states.tsv");
const SCENE_STATE_FAMILIES: [&str; 9] =
    ["engine", "output", "freestyle", "views", "shading", "snap", "proportional", "orientation", "automasking"];
const INDEPENDENT_STATE_FAMILIES: [&str; 5] = ["shading", "snap", "proportional", "orientation", "automasking"];
const NEVER_SHOWN: &str = "never";
const STATE_IN_WORDS: [&str; 2] = ["state", "in"];
const STATE_NOT_IN_WORDS: [&str; 3] = ["state", "not", "in"];
const SUBJECT_WORDS: [&str; 1] = ["subject"];
const CLAUSE_SEPARATOR: char = ' ';
const LISTED_SEPARATOR: char = '|';
const EMPTY_SUBJECT: &str = "{}";
const MEMBER_BITS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelClause<'clause> {
    Never,
    States { listed: &'clause str, negated: bool },
    Subject(&'clause str),
}

impl<'clause> PanelClause<'clause> {
    fn of(clause: &'clause str) -> Option<Self> {
        if clause == NEVER_SHOWN {
            return Some(Self::Never);
        }
        if let Some(listed) = words_after(clause, &STATE_NOT_IN_WORDS, CLAUSE_SEPARATOR) {
            return Some(Self::States { listed, negated: true });
        }
        if let Some(listed) = words_after(clause, &STATE_IN_WORDS, CLAUSE_SEPARATOR) {
            return Some(Self::States { listed, negated: false });
        }

        words_after(clause, &SUBJECT_WORDS, CLAUSE_SEPARATOR).map(Self::Subject)
    }
}

fn state_family(name: &str) -> &str {
    let end = name.find(|character: char| character.is_ascii_uppercase()).unwrap_or(name.len());

    &name[..end]
}
const DEVELOPER_EXTRAS_STATE: &str = "developerExtras";
const CYCLES_DEBUG_STATE: &str = "developerCyclesDebug";
const CYCLES_DEBUG_STATE_ON_ANOTHER_SYSTEM: &str = "developerCyclesDebugSystemOther";
const CYCLES_ENGINE_STATE: &str = "engineCycles";
const OBJECT_MESH_STATE: &str = "objectMesh";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KnownState {
    name: &'static str,
    index: usize,
}

#[derive(Clone, Debug)]
pub struct ListedStates {
    members: Vec<u64>,
    negated: bool,
    names_independent_families: [bool; INDEPENDENT_STATE_FAMILIES.len()],
    names_only_cycles_debug: bool,
    listed_object_count: usize,
    lists_developer_extras: bool,
    lists_object_mesh: bool,
    lists_cycles_debug: bool,
}

impl ListedStates {
    fn of(listed_text: &str, negated: bool) -> Self {
        let names = state_names();
        let mut states = ListedStates {
            members: vec![0_u64; names.names.len().div_ceil(MEMBER_BITS)],
            negated,
            names_independent_families: [false; INDEPENDENT_STATE_FAMILIES.len()],
            names_only_cycles_debug: true,
            listed_object_count: 0,
            lists_developer_extras: false,
            lists_object_mesh: false,
            lists_cycles_debug: false,
        };

        for listed in listed_text.split(LISTED_SEPARATOR) {
            let traits = match names.index_by_name.get(listed) {
                Some(index) => {
                    states.members[index / MEMBER_BITS] |= 1_u64 << (index % MEMBER_BITS);
                    names.traits[*index]
                }
                None => StateTraits::of(listed),
            };

            if let Some(family) = traits.independent_family {
                states.names_independent_families[family] = true;
            }

            states.names_only_cycles_debug &= traits.is_cycles_debug;
            states.listed_object_count += usize::from(!traits.is_scene);
            states.lists_developer_extras |= listed == DEVELOPER_EXTRAS_STATE;
            states.lists_object_mesh |= listed == OBJECT_MESH_STATE;
            states.lists_cycles_debug |= listed == cycles_debug_state_name();
        }

        if negated {
            let member_count: u32 = states.members.iter().map(|word| word.count_ones()).sum();

            states.names_only_cycles_debug = member_count as usize == names.index_by_name.len();
        }

        states
    }

    fn shows(&self, state: &KnownState) -> bool {
        let listed = self
            .members
            .get(state.index / MEMBER_BITS)
            .is_some_and(|word| word >> (state.index % MEMBER_BITS) & 1 == 1);

        listed != self.negated
    }

    fn shows_listed(&self, listed: bool) -> bool {
        listed != self.negated
    }
}

#[derive(Clone, Debug)]
pub struct PreparedSubject {
    text: String,
    condition: Option<SubjectCondition>,
}

#[derive(Clone, Debug)]
pub enum PreparedStateClause {
    Never,
    States(ListedStates),
    Subject(PreparedSubject),
}

impl PreparedStateClause {
    pub fn of(clause: &str) -> Option<Self> {
        let prepared = match PanelClause::of(clause)? {
            PanelClause::Never => Self::Never,
            PanelClause::States { listed, negated } => Self::States(ListedStates::of(listed, negated)),
            PanelClause::Subject(condition) => {
                let text = condition.trim();

                Self::Subject(PreparedSubject { text: text.to_owned(), condition: SubjectCondition::parse(text) })
            }
        };

        Some(prepared)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanelStateContext {
    object_states: Vec<KnownState>,
    scene_states: Vec<KnownState>,
    view_states: Vec<KnownState>,
    subjects: Vec<PanelSubject>,
    shows_developer_extras: bool,
    shows_cycles_debug: bool,
    shows_cycles_engine: bool,
}

#[derive(Clone, Copy)]
struct StateTraits {
    independent_family: Option<usize>,
    is_scene: bool,
    is_cycles_debug: bool,
}

impl StateTraits {
    fn of(name: &str) -> StateTraits {
        let family = state_family(name);

        StateTraits {
            independent_family: INDEPENDENT_STATE_FAMILIES.iter().position(|independent| *independent == family),
            is_scene: SCENE_STATE_FAMILIES.contains(&family),
            is_cycles_debug: name == CYCLES_DEBUG_STATE || name == CYCLES_DEBUG_STATE_ON_ANOTHER_SYSTEM,
        }
    }
}

struct StateNames {
    names: Vec<&'static str>,
    traits: Vec<StateTraits>,
    index_by_name: HashMap<&'static str, usize>,
    object_count: usize,
}

static STATE_NAMES: OnceLock<StateNames> = OnceLock::new();

fn state_names() -> &'static StateNames {
    STATE_NAMES.get_or_init(|| {
        let names: Vec<&'static str> = PANEL_STATE_NAMES.lines().filter(|line| !line.is_empty()).collect();
        let traits: Vec<StateTraits> = names.iter().map(|name| StateTraits::of(name)).collect();
        let object_count = traits.iter().filter(|traits| !traits.is_scene).count();
        let mut index_by_name = HashMap::with_capacity(names.len());

        for (index, name) in names.iter().enumerate() {
            index_by_name.entry(*name).or_insert(index);
        }

        StateNames { names, traits, index_by_name, object_count }
    })
}

pub fn state_name_of(recorded: &str) -> Option<&'static str> {
    let wanted = camel_name_of(&recorded.split(',').collect::<Vec<&str>>());

    state_names().names.iter().copied().find(|name| *name == wanted)
}

fn known_states(names: Vec<&'static str>) -> Vec<KnownState> {
    let index_by_name = &state_names().index_by_name;

    names
        .into_iter()
        .filter_map(|name| index_by_name.get(name).map(|index| KnownState { name, index: *index }))
        .collect()
}

fn camel_name_of(tokens: &[&str]) -> String {
    let mut words: Vec<&str> = Vec::new();
    let mut previous_value = "";

    for token in tokens {
        match token.split_once('=') {
            Some((key, shown)) => {
                if key != previous_value {
                    words.extend(key.split('_'));
                }

                words.extend(shown.split('_'));
                previous_value = shown;
            }
            None => {
                words.extend(token.split('_'));
                previous_value = token;
            }
        }
    }

    let mut camel = String::with_capacity(tokens.iter().map(|token| token.len()).sum());

    for (index, word) in words.iter().enumerate() {
        let mut letters = word.chars();
        if index == 0 {
            camel.push_str(word);
        } else if let Some(first) = letters.next() {
            camel.extend(first.to_uppercase());
            camel.push_str(letters.as_str());
        }
    }

    camel
}

fn combined_state_of(first: &str, second: &str) -> Option<&'static str> {
    let mut tokens: Vec<&str> = Vec::new();

    for token in first.split(',').chain(second.split(',')) {
        if !tokens.contains(&token) {
            tokens.push(token);
        }
    }

    let (head, rest) = tokens.split_first()?;
    let mut ordered: Vec<&str> = vec![head];
    let mut found = None;

    permute_into(rest, &mut ordered, &mut |candidate| {
        found = found.or_else(|| {
            let wanted = camel_name_of(candidate);

            state_names().names.iter().copied().find(|name| *name == wanted)
        });
    });

    found
}

fn permute_into<'token>(
    remaining: &[&'token str],
    ordered: &mut Vec<&'token str>,
    visit: &mut dyn FnMut(&[&'token str]),
) {
    if remaining.is_empty() {
        visit(ordered);
        return;
    }

    for index in 0..remaining.len() {
        let mut rest = remaining.to_vec();
        let chosen = rest.remove(index);

        ordered.push(chosen);
        permute_into(&rest, ordered, visit);
        ordered.pop();
    }
}

fn required_states(recorded: &[&str]) -> Vec<&'static str> {
    let mut sorted: Vec<(usize, &str, &'static str)> = recorded
        .iter()
        .filter_map(|id| {
            let name = state_name_of(id)?;
            let index = state_names().names.iter().position(|known| *known == name)?;

            Some((index, *id, name))
        })
        .collect();

    sorted.sort_by_key(|(index, _, _)| *index);
    sorted.dedup_by_key(|(index, _, _)| *index);

    if sorted.len() < 2 {
        return sorted.into_iter().map(|(_, _, name)| name).collect();
    }

    let mut required = Vec::new();

    for (first_index, (_, first_id, first_name)) in sorted.iter().enumerate() {
        for (_, second_id, second_name) in &sorted[first_index + 1..] {
            match combined_state_of(first_id, second_id) {
                Some(combined) => required.push(combined),
                None => required.extend([*first_name, *second_name]),
            }
        }
    }

    required.sort_unstable();
    required.dedup();

    required
}

impl PanelStateContext {
    pub fn of_recorded(base: &str, deviations: &[&str], scene_states: &[&str], subject: Option<PanelSubject>) -> Self {
        let object_recorded: Vec<&str> = if deviations.is_empty() { vec![base] } else { deviations.to_vec() };

        Self {
            object_states: known_states(required_states(&object_recorded)),
            scene_states: known_states(required_states(scene_states)),
            view_states: Vec::new(),
            subjects: subject.into_iter().collect(),
            shows_developer_extras: false,
            shows_cycles_debug: false,
            shows_cycles_engine: names_the_cycles_engine(scene_states),
        }
    }

    pub fn with_view_states(mut self, recorded: &[&str]) -> Self {
        self.view_states = known_states(recorded.iter().filter_map(|state| state_name_of(state)).collect());

        self
    }

    pub fn with_subject(mut self, subject: PanelSubject) -> Self {
        self.subjects.push(subject);

        self
    }

    pub fn with_developer_extras(mut self, shown: bool) -> Self {
        self.shows_developer_extras = shown;

        self
    }

    pub fn with_cycles_debug(mut self, shown: bool) -> Self {
        self.shows_cycles_debug = shown;

        self
    }

    pub fn subject(&self) -> Option<&PanelSubject> {
        self.subjects.first()
    }

    pub fn clause_holds(&self, clause: &str) -> Option<bool> {
        PreparedStateClause::of(clause).map(|prepared| self.prepared_clause_holds(&prepared))
    }

    pub fn prepared_clause_holds(&self, clause: &PreparedStateClause) -> bool {
        match clause {
            PreparedStateClause::Never => false,
            PreparedStateClause::States(listed) => self.shows_states(listed),
            PreparedStateClause::Subject(subject) => self.holds_subject(subject),
        }
    }

    fn holds_subject(&self, subject: &PreparedSubject) -> bool {
        let matching = subject.condition.as_ref().and_then(|parsed| {
            self.subjects.iter().find(|found| parsed.rules.iter().any(|rule| rule.mode == found.mode))
        });
        let Some(chosen) = matching.or_else(|| self.subjects.first()) else {
            return subject.text == EMPTY_SUBJECT;
        };

        subject.condition.as_ref().is_none_or(|parsed| parsed.holds(Some(chosen)))
    }

    fn shows_states(&self, listed: &ListedStates) -> bool {
        for (family, names_family) in INDEPENDENT_STATE_FAMILIES.iter().zip(listed.names_independent_families) {
            if !names_family {
                continue;
            }

            let mut active = self.view_states.iter().filter(|state| state_family(state.name) == *family).peekable();

            if active.peek().is_none() {
                if listed.negated {
                    continue;
                }

                return false;
            }

            return if listed.negated {
                active.all(|state| listed.shows(state))
            } else {
                active.any(|state| listed.shows(state))
            };
        }

        if listed.names_only_cycles_debug {
            return self.shows_the_cycles_debug_state() && listed.shows_listed(listed.lists_cycles_debug);
        }

        let shown = self.shows_scene_and_object_states(listed);
        let shows_developer_extras = listed.shows_listed(listed.lists_developer_extras);

        if !self.shows_developer_extras || shows_developer_extras == listed.shows_listed(listed.lists_object_mesh) {
            return shown;
        }

        shows_developer_extras
    }

    fn shows_the_cycles_debug_state(&self) -> bool {
        self.shows_developer_extras && self.shows_cycles_debug && self.shows_cycles_engine
    }

    fn shows_scene_and_object_states(&self, listed: &ListedStates) -> bool {
        let shows_objects = || {
            if self.object_states.is_empty() {
                return listed.shows_listed(listed.lists_object_mesh);
            }

            self.object_states.iter().all(|state| listed.shows(state))
        };

        if self.scene_states.is_empty() {
            return shows_objects();
        }

        let object_count = state_names().object_count;
        let shown_objects = if listed.negated {
            object_count.saturating_sub(listed.listed_object_count)
        } else {
            listed.listed_object_count
        };
        let ignores_objects = shown_objects == 0 || shown_objects == object_count;

        self.scene_states.iter().all(|state| listed.shows(state)) && (ignores_objects || shows_objects())
    }
}

fn names_the_cycles_engine(scene_states: &[&str]) -> bool {
    scene_states.iter().any(|recorded| state_name_of(recorded) == Some(CYCLES_ENGINE_STATE))
}

fn cycles_debug_state_name() -> &'static str {
    if cfg!(target_os = "macos") { CYCLES_DEBUG_STATE } else { CYCLES_DEBUG_STATE_ON_ANOTHER_SYSTEM }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorded_states_name_their_panel_state() {
        let pairs = [
            ("object=mesh", "objectMesh"),
            ("object=mesh,lists=2,parent", "objectMeshLists2Parent"),
            ("object=camera,camera=ortho", "objectCameraOrtho"),
            ("object=light,light=spot,parent", "objectLightSpotParent"),
            ("object=empty,display=image", "objectEmptyDisplayImage"),
            ("object=lightprobe,lightprobe=sphere", "objectLightprobeSphere"),
            ("object=mesh,mode=vertex_paint", "objectMeshModeVertexPaint"),
            ("object=curve,dimensions=2d", "objectCurveDimensions2d"),
            (
                "object=armature,mode=pose,iksolver=itasc,itasc=simulation,steps=fixed,solver=dls",
                "objectArmatureModePoseIksolverItascSimulationStepsFixedSolverDls",
            ),
            ("engine=cycles", "engineCycles"),
            ("outliner=data_api", "outlinerDataApi"),
        ];

        for (recorded, name) in pairs {
            assert_eq!(state_name_of(recorded), Some(name), "{recorded}");
        }
    }

    #[test]
    fn two_deviations_read_their_combined_state() {
        let edge_edit = PanelStateContext::of_recorded(
            "object=mesh",
            &["object=mesh,mode=edit", "object=mesh,select=edge"],
            &[],
            None,
        );

        assert_eq!(
            edge_edit.object_states.iter().map(|state| state.name).collect::<Vec<_>>(),
            vec!["objectMeshSelectEdgeModeEdit"]
        );
        assert_eq!(edge_edit.clause_holds("state in objectMeshSelectEdgeModeEdit"), Some(true));
        assert_eq!(edge_edit.clause_holds("state in objectMeshModeEdit"), Some(false));
    }

    #[test]
    fn a_camera_hides_mesh_panels_and_scene_states_gate_engine_panels() {
        let camera = PanelStateContext::of_recorded("object=camera", &[], &["engine=cycles"], None);

        assert_eq!(camera.clause_holds("state in objectMesh|objectMeshParent"), Some(false));
        assert_eq!(camera.clause_holds("state not in objectMesh"), Some(true));
        assert_eq!(camera.clause_holds("state in engineCycles"), Some(true));
        assert_eq!(camera.clause_holds("state in engineWorkbench"), Some(false));
        assert_eq!(camera.clause_holds("never"), Some(false));
        assert_eq!(camera.clause_holds("render.engine == \"CYCLES\""), None);
    }

    #[test]
    fn a_developer_row_follows_the_developer_extras_preference() {
        let plain = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let developer = plain.clone().with_developer_extras(true);

        assert_eq!(plain.clause_holds("state in developerExtras"), Some(false));
        assert_eq!(developer.clause_holds("state in developerExtras"), Some(true));
        assert_eq!(plain.clause_holds("state not in developerExtras"), Some(true));
        assert_eq!(developer.clause_holds("state not in developerExtras"), Some(false));
        assert_eq!(plain.clause_holds("state in objectMesh|developerExtras"), Some(true));
        assert_eq!(developer.clause_holds("state in objectMesh|developerExtras"), Some(true));
    }

    #[test]
    fn a_cycles_debug_row_needs_developer_extras_cycles_debug_and_the_cycles_engine() {
        let clause = "state in developerCyclesDebug|developerCyclesDebugSystemOther";
        let cycles = PanelStateContext::of_recorded("object=mesh", &[], &["engine=cycles"], None);
        let workbench = PanelStateContext::of_recorded("object=mesh", &[], &["engine=workbench"], None);
        let movie_cycles = PanelStateContext::of_recorded("object=mesh", &[], &["engine=cycles", "output=movie"], None);
        let debugging = |states: PanelStateContext| states.with_developer_extras(true).with_cycles_debug(true);

        assert_eq!(cycles.clause_holds(clause), Some(false));
        assert_eq!(cycles.clone().with_developer_extras(true).clause_holds(clause), Some(false));
        assert_eq!(debugging(cycles).clause_holds(clause), Some(true));
        assert_eq!(debugging(movie_cycles).clause_holds(clause), Some(true));
        assert_eq!(debugging(workbench).clause_holds(clause), Some(false));
    }

    #[test]
    fn a_brush_condition_reads_the_brush_beside_a_texture() {
        let texture = PanelSubject { mode: "brush".to_owned(), subject_type: "image".to_owned(), fields: Vec::new() };
        let brush = PanelSubject {
            mode: "sculpt".to_owned(),
            subject_type: "draw".to_owned(),
            fields: vec![("use_unified_size".to_owned(), "true".to_owned())],
        };
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], Some(texture)).with_subject(brush);

        assert_eq!(states.clause_holds(r#"subject {"sculpt":{"types":["draw"]}}"#), Some(true));
        assert_eq!(states.clause_holds(r#"subject {"sculpt":{"fields":{"use_unified_size":["false"]}}}"#), Some(false));
        assert_eq!(states.clause_holds(r#"subject {"brush":{"types":["image"]}}"#), Some(true));
    }
}
