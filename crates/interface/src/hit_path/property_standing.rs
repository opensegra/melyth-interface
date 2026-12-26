use melyth_action_values::rigging::key_state::KeyState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyStanding {
    Changed,
    Keyed,
    Animated,
    Driven,
    Overridden,
}

impl PropertyStanding {
    pub fn of_key_state(state: KeyState) -> Option<Self> {
        match state {
            KeyState::None => None,
            KeyState::Animated => Some(Self::Animated),
            KeyState::Keyed => Some(Self::Keyed),
            KeyState::Changed => Some(Self::Changed),
            KeyState::Driven => Some(Self::Driven),
        }
    }
}
