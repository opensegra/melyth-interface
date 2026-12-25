use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::region_event::{RegionCommand, RegionReply};
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::{settable_row, whole_number_control, whole_number_of};
use crate::text_editors::text_editor_body::{LARGEST_MARGIN_COLUMN, LARGEST_TEXT_POINTS, SMALLEST_TEXT_POINTS};
use crate::text_editors::text_editor_region::TextEditorRegion;

const SHOW_MARGIN: &str = "SpaceTextEditor.show_margin";
const MARGIN_COLUMN: &str = "SpaceTextEditor.margin_column";
const FONT_SIZE: &str = "SpaceTextEditor.font_size";
const FIND_TEXT: &str = "SpaceTextEditor.find_text";
const FIND_PANEL: &str = "TEXT_PT_find";

impl TextEditorRegion {
    pub(super) fn view_rows(&self) -> HashMap<String, LiveProperty> {
        let margin_column = ShownValue::Whole(self.settings.margin_column as i64);
        let font_size = ShownValue::Whole(self.advances.size_points().round() as i64);

        HashMap::from([
            (
                SHOW_MARGIN.to_owned(),
                settable_row(ShownValue::Flag(self.settings.shows_margin), PropertyControl::Toggle),
            ),
            (
                MARGIN_COLUMN.to_owned(),
                settable_row(margin_column, whole_number_control(0.0, LARGEST_MARGIN_COLUMN as f64)),
            ),
            (
                FONT_SIZE.to_owned(),
                settable_row(
                    font_size,
                    whole_number_control(f64::from(SMALLEST_TEXT_POINTS), f64::from(LARGEST_TEXT_POINTS)),
                ),
            ),
        ])
    }

    pub fn set_view_property(&mut self, path: &str, shown: &ShownValue) -> bool {
        match (path, shown) {
            (SHOW_MARGIN, ShownValue::Flag(shows)) => self.settings.shows_margin = *shows,
            (MARGIN_COLUMN, _) => {
                let Some(column) = whole_number_of(shown) else { return false };

                self.settings.margin_column = column.clamp(0, LARGEST_MARGIN_COLUMN as i64) as usize;
            }
            (FONT_SIZE, _) => {
                let Some(points) = whole_number_of(shown) else { return false };

                self.zoom_by(points as f32 - self.advances.size_points(), &mut RegionReply::default());
            }
            _ => return false,
        }

        self.show_view_rows();
        self.forget_layout();

        true
    }

    pub(super) fn show_view_rows(&mut self) {
        let rows = self.view_rows();

        self.sidebar.adopt_view_rows(rows);
    }

    pub fn set_regions_shown(&mut self, footer: bool, sidebar_width_points: Option<f32>) {
        let shows_sidebar = sidebar_width_points.is_some();
        let sidebar_width = sidebar_width_points.unwrap_or(self.sidebar_width_points);

        if footer == self.snapshot.shows_footer
            && shows_sidebar == self.snapshot.shows_sidebar
            && sidebar_width == self.sidebar_width_points
        {
            return;
        }

        self.snapshot.shows_footer = footer;
        self.snapshot.shows_sidebar = shows_sidebar;
        self.sidebar_width_points = sidebar_width;
        self.refresh_rows();
        self.clamp_scroll();
        self.forget_layout();
    }

    pub fn shows_sidebar(&self) -> bool {
        self.snapshot.shows_sidebar
    }

    pub fn start_find(&mut self) -> RegionReply {
        self.focused = false;
        self.gesture = None;
        self.sidebar.ask_to_edit(FIND_PANEL, FIND_TEXT);
        self.forget_layout();

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::StartTextEditing { control_id: FIND_TEXT.to_owned() }],
            ..RegionReply::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margin_and_the_font_size_belong_to_the_editor() {
        let mut region = TextEditorRegion::new();

        assert!(region.set_view_property(SHOW_MARGIN, &ShownValue::Flag(true)));
        assert!(region.set_view_property(MARGIN_COLUMN, &ShownValue::Whole(5_000)));
        assert!(region.set_view_property(FONT_SIZE, &ShownValue::Whole(20)));
        assert!(!region.set_view_property(FIND_TEXT, &ShownValue::Text("cube".to_owned())));

        let rows = region.view_rows();
        let shown = |path: &str| rows.get(path).map(|row| row.value.clone());

        assert_eq!(shown(SHOW_MARGIN), Some(ShownValue::Flag(true)));
        assert_eq!(shown(MARGIN_COLUMN), Some(ShownValue::Whole(1_024)));
        assert_eq!(shown(FONT_SIZE), Some(ShownValue::Whole(20)));
    }

    #[test]
    fn the_sidebar_follows_the_regions_of_the_area() {
        let mut region = TextEditorRegion::new();

        region.set_regions_shown(false, Some(240.0));
        assert!(region.shows_sidebar());

        region.set_regions_shown(true, None);
        assert!(!region.shows_sidebar());
        assert!(region.snapshot().shows_footer);
    }

    #[test]
    fn asking_to_find_starts_editing_the_find_field() {
        let mut region = TextEditorRegion::new();
        let reply = region.start_find();

        assert!(matches!(reply.commands.as_slice(), [RegionCommand::StartTextEditing { .. }]));
        assert!(!region.is_focused());
    }
}
