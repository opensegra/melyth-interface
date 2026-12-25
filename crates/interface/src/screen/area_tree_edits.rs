use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

pub const HALF_SPLIT_FRACTION: f32 = 0.5;

impl ScreenAreaTree {
    pub fn largest_id(&self) -> i64 {
        match self {
            ScreenAreaTree::Area { id, .. } => *id,
            ScreenAreaTree::Split { id, first, second, .. } => (*id).max(first.largest_id()).max(second.largest_id()),
        }
    }

    pub fn editor_of(&self, area_id: i64) -> Option<&ScreenEditor> {
        match self {
            ScreenAreaTree::Area { id, editor } => (*id == area_id).then_some(editor),
            ScreenAreaTree::Split { first, second, .. } => {
                first.editor_of(area_id).or_else(|| second.editor_of(area_id))
            }
        }
    }

    pub fn area_count(&self) -> usize {
        match self {
            ScreenAreaTree::Area { .. } => 1,
            ScreenAreaTree::Split { first, second, .. } => first.area_count() + second.area_count(),
        }
    }

    pub fn split_at_area(&self, area_id: i64, direction: SplitDirection, fraction: f32) -> Option<ScreenAreaTree> {
        let split_id = self.largest_id() + 1;
        let new_area_id = split_id + 1;

        self.replacing_area(area_id, &|id, editor| ScreenAreaTree::Split {
            id: split_id,
            direction,
            fraction,
            first: Box::new(ScreenAreaTree::Area { id, editor: editor.clone() }),
            second: Box::new(ScreenAreaTree::Area { id: new_area_id, editor: editor.clone() }),
        })
    }

    pub fn closing_area(&self, area_id: i64) -> Option<ScreenAreaTree> {
        let ScreenAreaTree::Split { id, direction, fraction, first, second } = self else { return None };

        if first.is_area(area_id) {
            return Some((**second).clone());
        }
        if second.is_area(area_id) {
            return Some((**first).clone());
        }

        if let Some(closed) = first.closing_area(area_id) {
            return Some(ScreenAreaTree::Split {
                id: *id,
                direction: *direction,
                fraction: *fraction,
                first: Box::new(closed),
                second: second.clone(),
            });
        }

        second.closing_area(area_id).map(|closed| ScreenAreaTree::Split {
            id: *id,
            direction: *direction,
            fraction: *fraction,
            first: first.clone(),
            second: Box::new(closed),
        })
    }

    pub fn joining_areas(&self, kept: i64, removed: i64) -> Option<ScreenAreaTree> {
        let ScreenAreaTree::Split { id, direction, fraction, first, second } = self else { return None };

        if (first.is_area(kept) && second.is_area(removed)) || (first.is_area(removed) && second.is_area(kept)) {
            return self.only_area(kept);
        }

        if let Some(joined) = first.joining_areas(kept, removed) {
            return Some(ScreenAreaTree::Split {
                id: *id,
                direction: *direction,
                fraction: *fraction,
                first: Box::new(joined),
                second: second.clone(),
            });
        }

        second.joining_areas(kept, removed).map(|joined| ScreenAreaTree::Split {
            id: *id,
            direction: *direction,
            fraction: *fraction,
            first: first.clone(),
            second: Box::new(joined),
        })
    }

    pub fn swapping_editors(&self, one: i64, other: i64) -> Option<ScreenAreaTree> {
        let one_editor = self.editor_of(one)?.clone();
        let other_editor = self.editor_of(other)?.clone();

        if one == other || one_editor == other_editor {
            return None;
        }

        let mut swapped = self.clone();

        swapped.showing_editor(one, &other_editor);
        swapped.showing_editor(other, &one_editor);

        Some(swapped)
    }

    pub fn only_area(&self, area_id: i64) -> Option<ScreenAreaTree> {
        self.editor_of(area_id).map(|editor| ScreenAreaTree::Area { id: area_id, editor: editor.clone() })
    }

    fn is_area(&self, area_id: i64) -> bool {
        matches!(self, ScreenAreaTree::Area { id, .. } if *id == area_id)
    }

    fn replacing_area(
        &self,
        area_id: i64,
        replacement: &dyn Fn(i64, &ScreenEditor) -> ScreenAreaTree,
    ) -> Option<ScreenAreaTree> {
        match self {
            ScreenAreaTree::Area { id, editor } => (*id == area_id).then(|| replacement(*id, editor)),
            ScreenAreaTree::Split { id, direction, fraction, first, second } => {
                let (first, second) = match first.replacing_area(area_id, replacement) {
                    Some(replaced) => (Box::new(replaced), second.clone()),
                    None => (first.clone(), Box::new(second.replacing_area(area_id, replacement)?)),
                };

                Some(ScreenAreaTree::Split { id: *id, direction: *direction, fraction: *fraction, first, second })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
        ScreenAreaTree::Area { id, editor }
    }

    fn layout() -> ScreenAreaTree {
        ScreenAreaTree::Split {
            id: 4,
            direction: SplitDirection::Stacked,
            fraction: 0.9,
            first: Box::new(area(1, ScreenEditor::Viewport)),
            second: Box::new(ScreenAreaTree::Split {
                id: 5,
                direction: SplitDirection::SideBySide,
                fraction: 0.5,
                first: Box::new(area(2, ScreenEditor::Timeline)),
                second: Box::new(area(3, ScreenEditor::Text)),
            }),
        }
    }

    #[test]
    fn a_split_keeps_the_area_first_and_adds_a_copy_with_fresh_ids() {
        let split = layout().split_at_area(1, SplitDirection::Stacked, HALF_SPLIT_FRACTION);

        let Some(ScreenAreaTree::Split { first, .. }) = &split else { panic!("the root stays a split") };

        assert_eq!(
            **first,
            ScreenAreaTree::Split {
                id: 6,
                direction: SplitDirection::Stacked,
                fraction: HALF_SPLIT_FRACTION,
                first: Box::new(area(1, ScreenEditor::Viewport)),
                second: Box::new(area(7, ScreenEditor::Viewport)),
            }
        );
        assert_eq!(split.map(|tree| tree.area_count()), Some(4));
        assert_eq!(layout().split_at_area(99, SplitDirection::SideBySide, HALF_SPLIT_FRACTION), None);
    }

    #[test]
    fn closing_an_area_gives_its_place_to_its_sibling() {
        let closed = layout().closing_area(2);

        assert_eq!(
            closed,
            Some(ScreenAreaTree::Split {
                id: 4,
                direction: SplitDirection::Stacked,
                fraction: 0.9,
                first: Box::new(area(1, ScreenEditor::Viewport)),
                second: Box::new(area(3, ScreenEditor::Text)),
            })
        );
        assert_eq!(layout().closing_area(1).map(|tree| tree.area_count()), Some(2));
        assert_eq!(area(1, ScreenEditor::Viewport).closing_area(1), None, "the last area cannot close");
    }

    #[test]
    fn joining_keeps_the_dragged_area_in_place_of_its_sibling() {
        let joined = layout().joining_areas(3, 2);

        assert_eq!(
            joined,
            Some(ScreenAreaTree::Split {
                id: 4,
                direction: SplitDirection::Stacked,
                fraction: 0.9,
                first: Box::new(area(1, ScreenEditor::Viewport)),
                second: Box::new(area(3, ScreenEditor::Text)),
            })
        );
        assert_eq!(layout().joining_areas(1, 2), None, "areas that do not share a whole edge stay apart");
    }

    #[test]
    fn swapping_trades_the_two_areas_editors() {
        let swapped = layout().swapping_editors(1, 3);

        assert_eq!(swapped.as_ref().and_then(|tree| tree.editor_of(1)), Some(&ScreenEditor::Text));
        assert_eq!(swapped.as_ref().and_then(|tree| tree.editor_of(3)), Some(&ScreenEditor::Viewport));
        assert_eq!(layout().swapping_editors(1, 1), None);
    }
}
