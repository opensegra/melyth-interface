use melyth_action_values::operator_connection::choice::OperatorChoice;
use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::region_event::KeyModifiers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerPlace {
    pub view: u32,
    pub pixel: (u32, u32),
    pub has_motion: bool,
    pub modifiers: KeyModifiers,
}

#[derive(Clone, Copy, Debug)]
pub struct ViewOperatorPlace {
    pub view: u32,
    pub pixel: (f32, f32),
    pub has_motion: bool,
    pub modifiers: KeyModifiers,
}

impl ViewOperatorPlace {
    pub fn of(place: PointerPlace) -> Self {
        Self {
            view: place.view,
            pixel: (place.pixel.0 as f32, place.pixel.1 as f32),
            has_motion: place.has_motion,
            modifiers: place.modifiers,
        }
    }
}

const VIEW_OPERATORS_FINISHING_AND_PASSING_THROUGH: [OperatorId; 1] = [OperatorId::VIEW3D_CURSOR3D];

pub fn finishes_and_passes_through(operator: OperatorId) -> bool {
    VIEW_OPERATORS_FINISHING_AND_PASSING_THROUGH.contains(&operator)
}

pub type ViewOperatorRun = fn(&mut MelythEngine, ViewOperatorPlace, &OperatorChoice) -> bool;

pub struct ViewOperator {
    pub id: OperatorId,
    pub choice: &'static str,
    pub run: ViewOperatorRun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorRouting {
    Ran,
    RanPassingThrough,
    NotAViewOperator,
    WantsAPointerInAView,
    Refused,
}

thread_local! {
    static UNROUTED_OPERATORS: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

pub fn note_unrouted_operator(id: &str) {
    UNROUTED_OPERATORS.with_borrow_mut(|unrouted| {
        unrouted.insert(id.to_owned());
    });
}

pub fn unrouted_operators() -> Vec<String> {
    UNROUTED_OPERATORS.with_borrow(|unrouted| unrouted.iter().cloned().collect())
}

pub fn forget_unrouted_operators() {
    UNROUTED_OPERATORS.with_borrow_mut(BTreeSet::clear);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unrouted_operator_is_remembered_until_it_is_forgotten() {
        forget_unrouted_operators();
        note_unrouted_operator("view3d.something");

        assert_eq!(unrouted_operators(), vec!["view3d.something".to_owned()]);

        forget_unrouted_operators();

        assert!(unrouted_operators().is_empty());
    }
}
