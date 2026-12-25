use std::cell::RefCell;
use std::collections::HashMap;

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{AnyThread, define_class, msg_send};
use objc2_app_kit::NSMenuItem;

thread_local! {
    static NAMED_OPERATORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static OPERATOR_TAGS: RefCell<HashMap<String, isize>> = RefCell::new(HashMap::new());
    static PICKED_OPERATORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn tag_of_operator(id: &str) -> isize {
    if let Some(tag) = OPERATOR_TAGS.with_borrow(|tags| tags.get(id).copied()) {
        return tag;
    }

    let tag = NAMED_OPERATORS.with_borrow_mut(|named| {
        named.push(id.to_owned());

        (named.len() - 1) as isize
    });

    OPERATOR_TAGS.with_borrow_mut(|tags| tags.insert(id.to_owned(), tag));

    tag
}

pub(crate) fn open_help_url(url: &str) -> bool {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};

    let Some(destination) = NSURL::URLWithString(&NSString::from_str(url)) else { return false };

    NSWorkspace::sharedWorkspace().openURL(&destination)
}

pub fn picked_operators() -> Vec<String> {
    PICKED_OPERATORS.with_borrow_mut(std::mem::take)
}

fn noted_pick(tag: isize) {
    let Ok(index) = usize::try_from(tag) else {
        return;
    };
    let Some(id) = NAMED_OPERATORS.with_borrow(|named| named.get(index).cloned()) else {
        return;
    };

    PICKED_OPERATORS.with_borrow_mut(|picked| picked.push(id));
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "MelythMenuChoices"]
    pub struct HostMenuChoices;

    impl HostMenuChoices {
        #[unsafe(method(melythRunOperator:))]
        fn __picked_operator(&self, sender: &NSMenuItem) {
            noted_pick(sender.tag());
        }

        #[unsafe(method(validateMenuItem:))]
        fn __validates(&self, _sender: &NSMenuItem) -> bool {
            true
        }
    }
);

impl HostMenuChoices {
    pub fn new() -> Retained<Self> {
        unsafe { msg_send![Self::alloc(), init] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn an_operator_keeps_one_tag_and_comes_back_when_its_row_is_picked() {
        let first = tag_of_operator(OperatorId::WM_OPEN_MAINFILE.idname());
        let second = tag_of_operator(OperatorId::WM_SAVE_AS_MAINFILE.idname());

        assert_eq!(tag_of_operator(OperatorId::WM_OPEN_MAINFILE.idname()), first);
        assert_ne!(first, second);

        noted_pick(second);
        noted_pick(first);

        assert_eq!(
            picked_operators(),
            vec![OperatorId::WM_SAVE_AS_MAINFILE.idname().to_owned(), OperatorId::WM_OPEN_MAINFILE.idname().to_owned()]
        );
        assert!(picked_operators().is_empty());
    }

    #[test]
    fn a_tag_no_operator_was_given_names_nothing_to_run() {
        noted_pick(-1);
        noted_pick(isize::MAX);

        assert!(picked_operators().is_empty());
    }
}
