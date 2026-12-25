const STATE_WORDS: usize = 3;
const FIRST_VIEWPORT_STATE: &str = "shadingWireframe";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct StateBits([u64; STATE_WORDS]);

impl StateBits {
    fn with_state(mut self, state_index: usize) -> Self {
        if let Some(word) = self.0.get_mut(state_index / 64) {
            *word |= 1 << (state_index % 64);
        }

        self
    }

    fn and(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] & other.0[index]))
    }

    fn and_not(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] & !other.0[index]))
    }

    fn is_empty(self) -> bool {
        self.0.iter().all(|word| *word == 0)
    }
}

fn state_bits_of_hex(shown_in_hex: &str) -> Option<StateBits> {
    let mut bits = StateBits::default();

    for (digit_index, digit) in shown_in_hex.bytes().rev().enumerate() {
        let nibble = char::from(digit).to_digit(16)?;
        for bit in 0..4 {
            if nibble >> bit & 1 == 1 {
                bits = bits.with_state(digit_index * 4 + bit);
            }
        }
    }

    Some(bits)
}

struct RenderFactors {
    engine: &'static str,
    movie: bool,
    freestyle: bool,
    stereo: bool,
}

fn render_factors_of(state_name: &str) -> RenderFactors {
    let state_name = state_name.to_ascii_lowercase();
    let engine = if state_name.contains("engineworkbench") {
        "BLENDER_WORKBENCH"
    } else if state_name.contains("enginecycles") {
        "CYCLES"
    } else {
        "BLENDER_EEVEE"
    };

    RenderFactors {
        engine,
        movie: state_name.contains("outputmovie"),
        freestyle: state_name.contains("freestyleon"),
        stereo: state_name.contains("viewsstereo"),
    }
}

type FactorTest = fn(&RenderFactors) -> bool;

const RENDER_CLAUSES: [(&str, FactorTest); 12] = [
    ("render.engine == \"BLENDER_EEVEE\"", |factors| factors.engine == "BLENDER_EEVEE"),
    ("render.engine == \"BLENDER_WORKBENCH\"", |factors| factors.engine == "BLENDER_WORKBENCH"),
    ("render.engine == \"CYCLES\"", |factors| factors.engine == "CYCLES"),
    ("render.engine != \"BLENDER_EEVEE\"", |factors| factors.engine != "BLENDER_EEVEE"),
    ("render.engine != \"BLENDER_WORKBENCH\"", |factors| factors.engine != "BLENDER_WORKBENCH"),
    ("render.engine != \"CYCLES\"", |factors| factors.engine != "CYCLES"),
    ("render.is_movie_format", |factors| factors.movie),
    ("!render.is_movie_format", |factors| !factors.movie),
    ("render.use_freestyle", |factors| factors.freestyle),
    ("!render.use_freestyle", |factors| !factors.freestyle),
    ("render.use_multiview", |factors| factors.stereo),
    ("!render.use_multiview", |factors| !factors.stereo),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StateDomain {
    Properties,
    ViewportHeader,
}

pub struct RenderStateConditions {
    clauses: Vec<(String, StateBits)>,
    every_state: StateBits,
    properties_states: StateBits,
}

impl RenderStateConditions {
    pub fn new(state_names: &[&str]) -> Self {
        let factors: Vec<RenderFactors> = state_names.iter().map(|name| render_factors_of(name)).collect();
        let every_state = (0..state_names.len()).fold(StateBits::default(), StateBits::with_state);
        let single: Vec<(String, StateBits)> = RENDER_CLAUSES
            .iter()
            .map(|(text, holds)| {
                let bits = factors
                    .iter()
                    .enumerate()
                    .filter(|(_, state)| holds(state))
                    .fold(StateBits::default(), |bits, (index, _)| bits.with_state(index));
                ((*text).to_owned(), bits)
            })
            .collect();

        let mut clauses = single.clone();

        for (first_index, (first_text, first_bits)) in single.iter().enumerate() {
            for (second_text, second_bits) in &single[first_index + 1..] {
                clauses.push((format!("{first_text} && {second_text}"), first_bits.and(*second_bits)));
            }
        }

        let properties_end = state_names.iter().position(|name| *name == FIRST_VIEWPORT_STATE).unwrap_or(state_names.len());
        let properties_states = (0..properties_end).fold(StateBits::default(), StateBits::with_state);

        Self { clauses, every_state, properties_states }
    }

    fn states_of(&self, domain: StateDomain) -> StateBits {
        match domain {
            StateDomain::Properties => self.properties_states,
            StateDomain::ViewportHeader => self.every_state,
        }
    }

    pub fn restricts(&self, panel_shown_in_hex: &str, item_shown_in_hex: &str, domain: StateDomain) -> bool {
        let every_state = self.states_of(domain);

        if item_shown_in_hex.is_empty() {
            return false;
        }

        let panel_states = if panel_shown_in_hex.is_empty() {
            Some(every_state)
        } else {
            state_bits_of_hex(panel_shown_in_hex).map(|bits| bits.and(every_state))
        };
        let item_states =
            panel_states.zip(state_bits_of_hex(item_shown_in_hex)).map(|(panel, listed)| listed.and(panel));

        panel_states.zip(item_states).is_some_and(|(panel, listed)| !panel.and_not(listed).is_empty())
    }

    pub fn item_condition(
        &self,
        panel_shown_in_hex: &str,
        item_shown_in_hex: &str,
        domain: StateDomain,
    ) -> Option<String> {
        let every_state = self.states_of(domain);

        if item_shown_in_hex.is_empty() {
            return None;
        }

        let panel_states = if panel_shown_in_hex.is_empty() {
            every_state
        } else {
            state_bits_of_hex(panel_shown_in_hex)?.and(every_state)
        };
        let item_states = state_bits_of_hex(item_shown_in_hex)?.and(panel_states);
        if panel_states.and_not(item_states).is_empty() || item_states.is_empty() {
            return None;
        }

        self.clauses
            .iter()
            .find(|(_, clause_states)| clause_states.and(panel_states) == item_states)
            .map(|(text, _)| text.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{RenderStateConditions, StateDomain};

    const STATE_NAMES: [&str; 6] =
        ["objectMesh", "objectCamera", "engineWorkbench", "engineCycles", "outputMovie", "engineCyclesOutputMovie"];

    #[test]
    fn an_item_shown_only_with_cycles_reads_as_an_engine_condition() {
        let conditions = RenderStateConditions::new(&STATE_NAMES);

        assert_eq!(conditions.item_condition("", "28", StateDomain::Properties).as_deref(), Some("render.engine == \"CYCLES\""));
    }

    #[test]
    fn an_item_hidden_for_movies_reads_as_a_negated_movie_condition() {
        let conditions = RenderStateConditions::new(&STATE_NAMES);

        assert_eq!(conditions.item_condition("", "f", StateDomain::Properties).as_deref(), Some("!render.is_movie_format"));
    }

    #[test]
    fn object_dependent_and_panel_wide_items_have_no_condition() {
        let conditions = RenderStateConditions::new(&STATE_NAMES);

        assert_eq!(conditions.item_condition("", "3e", StateDomain::Properties), None);
        assert_eq!(conditions.item_condition("3f", "3f", StateDomain::Properties), None);
        assert_eq!(conditions.item_condition("", "", StateDomain::Properties), None);
    }

    #[test]
    fn states_of_the_viewport_header_never_hide_a_properties_row() {
        let names = ["objectMesh", "engineWorkbench", "engineCycles", "outputMovie", "shadingWireframe", "shadingXray"];
        let conditions = RenderStateConditions::new(&names);

        assert_eq!(
            conditions.item_condition("", "7", StateDomain::Properties).as_deref(),
            Some("!render.is_movie_format")
        );
        assert_eq!(conditions.item_condition("", "7", StateDomain::ViewportHeader), None);
    }
}
