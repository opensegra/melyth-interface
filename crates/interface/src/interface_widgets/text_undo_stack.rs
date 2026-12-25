pub const MOST_UNDO_STEPS: usize = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextUndoStack {
    steps: Vec<(String, usize)>,
    at: usize,
}

impl TextUndoStack {
    pub fn holding(text: &str, cursor_chars: usize) -> Self {
        Self { steps: vec![(text.to_owned(), cursor_chars)], at: 0 }
    }

    pub fn push_step(&mut self, text: &str, cursor_chars: usize) {
        if self.steps.get(self.at).is_some_and(|(held, _)| held == text) {
            return;
        }

        self.steps.truncate(self.at + 1);
        self.steps.push((text.to_owned(), cursor_chars));

        if self.steps.len() > MOST_UNDO_STEPS {
            self.steps.remove(0);
        }

        self.at = self.steps.len() - 1;
    }

    pub fn stepped(&mut self, forward: bool) -> Option<(String, usize)> {
        let wanted = if forward {
            self.at.checked_add(1).filter(|at| *at < self.steps.len())?
        } else {
            self.at.checked_sub(1)?
        };

        self.at = wanted;

        self.steps.get(wanted).cloned()
    }
}
