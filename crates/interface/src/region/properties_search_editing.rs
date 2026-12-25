use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, RegionCommand, RegionReply};
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};
use crate::layout::header_strip::HeaderShown;
use crate::layout::kept_header::{header_shape_of, lay_out_kept_header};
use crate::region::properties_editor::PropertiesEditor;
use crate::region::properties_header::{SEARCH_CONTROL_ID, header_items};
use crate::region::properties_header_press::PropertiesHeaderPress;
use crate::region::properties_search::has_search_match;
use crate::region::tab_layout::panels_of_tab;
use melyth_interface_draw::point_rect::RegionPoint;

impl PropertiesEditor {
    pub fn pinned_part(&self) -> Option<u64> {
        self.pinned_part
    }

    pub fn toggle_pin(&mut self, shown: Option<u64>) -> bool {
        self.pinned_part = match self.pinned_part {
            Some(_) => None,
            None => shown,
        };
        self.forget_composition();

        true
    }

    pub fn forget_pin_of(&mut self, missing: u64) {
        if self.pinned_part == Some(missing) {
            self.pinned_part = None;
        }
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn set_search_query(&mut self, query: String) -> RegionReply {
        if query == self.search_query {
            return RegionReply::default();
        }

        self.search_query = query;
        self.apply_search();
        self.forget_composition();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub(super) fn apply_search(&mut self) {
        self.refresh_search_matches();
        self.apply_region_search();
    }

    pub(super) fn refresh_search_matches(&mut self) {
        let unmatched_tabs: Vec<PropertiesTab> = match &self.navigation {
            Some(navigation) if !self.search_query.trim().is_empty() => navigation
                .tabs()
                .filter(|tab| !has_search_match(&panels_of_tab(&tab.id, &self.content), &self.search_query))
                .map(|tab| tab.tab)
                .collect(),
            _ => Vec::new(),
        };

        if unmatched_tabs != self.unmatched_tabs {
            self.unmatched_tabs = unmatched_tabs;
            self.forget_composition();
        }
    }

    pub(super) fn apply_region_search(&mut self) {
        if let Some(region) = self.shown_tab.and_then(|shown| self.regions.get_mut(&shown))
            && region.set_search_query(&self.search_query)
        {
            self.forget_composition();
        }
    }

    fn header_shape(&self) -> u64 {
        let edited = self.search_editing.as_ref().map(|editing| {
            (editing.widget, editing.text.as_str(), editing.cursor_chars, editing.selection_start_chars)
        });

        header_shape_of(&(
            self.search_query.as_str(),
            edited,
            self.frames.header.width.to_bits(),
            self.frames.header.y.to_bits(),
            self.theme.widget_unit_points.to_bits(),
            self.theme.text_size_points.to_bits(),
        ))
    }

    pub(super) fn lay_out_header_strip(&mut self, atlas: &mut TextMeasure) {
        let bar = self.frames.header;
        let shown = HeaderShown {
            scrolled_points: self.header_strip.offset_points(),
            hovered: self.hovered_header.as_deref(),
            space: SpaceKind::Properties,
        };
        let shape = self.header_shape();

        if !self.kept_header.holds_shape(shape) {
            let items = header_items(&self.search_query, self.search_editing.as_ref(), &self.theme, atlas);

            self.kept_header.hold(shape, items);
            self.header_item_builds += 1;
        }

        self.header = lay_out_kept_header(bar, &mut self.kept_header, shown, &self.theme, atlas);

        self.header_strip.adopt_room(self.header.hidden_points());
    }

    pub fn header_item_builds(&self) -> u64 {
        self.header_item_builds
    }

    pub(super) fn header_control_at(&self, point: RegionPoint) -> Option<String> {
        self.header
            .targets
            .iter()
            .chain(self.context_row_targets.iter())
            .find(|target| target.rect.contains(point))
            .map(|target| target.control_id.clone())
    }

    pub(super) fn header_press_at(&self, point: RegionPoint) -> Option<PropertiesHeaderPress> {
        let target = self.header.targets.iter().find(|target| target.rect.contains(point))?;

        let press = match &target.action {
            HitAction::RunOperator { operation: PressedOperation::EditorTypeMenu } => {
                PropertiesHeaderPress::EditorTypeMenu
            }
            HitAction::SetProperty { control: PropertyControl::Text, .. } => PropertiesHeaderPress::Search,
            _ => PropertiesHeaderPress::Inert,
        };

        Some(press)
    }

    pub(super) fn scroll_header(&mut self, by_points: f32) -> RegionReply {
        if !self.header_strip.nudged(by_points) {
            return RegionReply::default();
        }

        self.forget_composition();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub(super) fn press_header(&mut self, press: PropertiesHeaderPress) -> RegionReply {
        match press {
            PropertiesHeaderPress::EditorTypeMenu => RegionReply {
                commands: vec![RegionCommand::RunOperator { operation: PressedOperation::EditorTypeMenu }],
                ..RegionReply::default()
            },
            PropertiesHeaderPress::Search => self.start_search_editing(),
            PropertiesHeaderPress::Inert => RegionReply::default(),
        }
    }

    pub(super) fn start_search_editing(&mut self) -> RegionReply {
        if self.search_editing.is_some() {
            return RegionReply::default();
        }

        self.search_editing = Some(begin_text_editing(self.search_query.clone()));
        self.query_before_editing.clone_from(&self.search_query);
        self.forget_composition();

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::StartTextEditing { control_id: SEARCH_CONTROL_ID.to_owned() }],
            ..RegionReply::default()
        }
    }

    pub(super) fn type_search_text(&mut self, typed: &str) -> RegionReply {
        let Some(editing) = self.search_editing.as_mut() else { return RegionReply::default() };

        insert_typed_text(editing, typed);

        let query = editing.text.clone();

        self.set_search_query(query);
        self.forget_composition();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub(super) fn edit_search_key(&mut self, key: &str, modifiers: KeyModifiers) -> RegionReply {
        let Some(editing) = self.search_editing.as_mut() else { return RegionReply::default() };

        match apply_text_key(editing, key, modifiers) {
            TextKeyOutcome::Committed => self.finish_search_editing(true),
            TextKeyOutcome::Cancelled => self.finish_search_editing(false),
            TextKeyOutcome::Edited => {
                let query = editing.text.clone();

                self.forget_composition();
                self.set_search_query(query);

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            TextKeyOutcome::Ignored => RegionReply::default(),
        }
    }

    pub(super) fn finish_search_editing(&mut self, keeps_text: bool) -> RegionReply {
        let Some(editing) = self.search_editing.take() else { return RegionReply::default() };

        let query = if keeps_text { editing.text } else { std::mem::take(&mut self.query_before_editing) };

        self.set_search_query(query);
        self.forget_composition();

        RegionReply { redraw: true, commands: vec![RegionCommand::EndTextEditing], ..RegionReply::default() }
    }
}
