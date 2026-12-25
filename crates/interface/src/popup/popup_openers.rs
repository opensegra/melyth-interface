use std::collections::BTreeMap;

use crate::popup::popup_reply::{PopupId, StackReply};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupOpener {
    pub area: Option<i64>,
    pub control_id: String,
}

#[derive(Default)]
pub struct PopupOpeners {
    openers: BTreeMap<PopupId, PopupOpener>,
}

impl PopupOpeners {
    pub fn note_opened(&mut self, reply: &StackReply, opener: &PopupOpener) {
        for id in &reply.opened {
            self.openers.insert(*id, opener.clone());
        }
    }

    pub fn take_dismissed(&mut self, reply: &StackReply) -> Vec<PopupOpener> {
        let closed_by_a_choice = !reply.choices.is_empty();
        let closed: Vec<PopupOpener> = reply.closed.iter().filter_map(|id| self.openers.remove(id)).collect();

        match closed_by_a_choice {
            true => Vec::new(),
            false => closed,
        }
    }

    pub fn forget_all(&mut self) -> Vec<PopupOpener> {
        std::mem::take(&mut self.openers).into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::popup::popup_reply::{PickedValue, PopupChoice};

    fn opener(control_id: &str) -> PopupOpener {
        PopupOpener { area: Some(3), control_id: control_id.to_owned() }
    }

    #[test]
    fn a_popup_replaced_or_closed_outside_reports_its_opener_once() {
        let mut openers = PopupOpeners::default();
        let first = StackReply { opened: vec![PopupId(1)], ..StackReply::default() };
        let second = StackReply { opened: vec![PopupId(2)], closed: vec![PopupId(1)], ..StackReply::default() };

        openers.note_opened(&first, &opener("tool_group.select"));

        assert_eq!(openers.take_dismissed(&second), vec![opener("tool_group.select")]);
        assert_eq!(openers.take_dismissed(&second), Vec::new());
    }

    #[test]
    fn a_popup_closed_by_its_choice_is_not_dismissed() {
        let mut openers = PopupOpeners::default();
        let opened = StackReply { opened: vec![PopupId(4)], ..StackReply::default() };
        let chosen = StackReply {
            closed: vec![PopupId(4)],
            choices: vec![PopupChoice { popup: PopupId(4), control_id: "x".to_owned(), picked: PickedValue::Pressed }],
            ..StackReply::default()
        };

        openers.note_opened(&opened, &opener("VIEW3D_MT_view"));

        assert!(openers.take_dismissed(&chosen).is_empty());
        assert!(openers.forget_all().is_empty());
    }
}
