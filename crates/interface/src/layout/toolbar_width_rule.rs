pub const TWO_COLUMNS_PAST_POINTS: f32 = 80.0;
pub const LABELLED_PAST_POINTS: f32 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarArrangement {
    pub columns: u32,
    pub labelled: bool,
}

pub fn toolbar_arrangement_of(width_points: f32) -> ToolbarArrangement {
    if width_points > LABELLED_PAST_POINTS {
        return ToolbarArrangement { columns: 1, labelled: true };
    }

    let columns = if width_points > TWO_COLUMNS_PAST_POINTS { 2 } else { 1 };

    ToolbarArrangement { columns, labelled: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toolbar_takes_the_reference_arrangement_at_each_width() {
        assert_eq!(toolbar_arrangement_of(56.0), ToolbarArrangement { columns: 1, labelled: false });
        assert_eq!(toolbar_arrangement_of(80.0), ToolbarArrangement { columns: 1, labelled: false });
        assert_eq!(toolbar_arrangement_of(96.5), ToolbarArrangement { columns: 2, labelled: false });
        assert_eq!(toolbar_arrangement_of(120.0), ToolbarArrangement { columns: 2, labelled: false });
        assert_eq!(toolbar_arrangement_of(124.0), ToolbarArrangement { columns: 1, labelled: true });
    }
}
