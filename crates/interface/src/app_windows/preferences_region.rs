use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_nodes::stacked_form;
use crate::app_windows::form_region::FormRegion;
use crate::app_windows::form_table::form_of_table;
use crate::app_windows::laid_out_shift::{append_shifted, event_point, shift_command, shifted_event};
use crate::app_windows::preferences_pages::addons_page::INSTALL_PYTHON_OPERATOR;
use crate::app_windows::preferences_sections::{
    DRIVERS_SECTION, PREFERENCES_SECTIONS, PreferencesSection, SEARCH_TEXT, preferences_page_form,
};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::AppWindowOperationName;
use crate::panels::panel_row::RegionLayout;

pub const SECTION_OPERATOR_PREFIX: &str = "preferences.section.";
pub const SAVE_PREFERENCES_OPERATOR: &str = "preferences.save";
pub const AUTO_SAVE_PATH: &str = "preferences.auto_save";
pub const CHANGED_PATH: &str = "preferences.changed";
pub const REQUESTED_SECTION_TEXT: &str = "preferences.requested_section";
const SIDEBAR_WIDTH_POINTS: f32 = 160.0;
const SECTION_LIST: &str = "preferences.section_list";
const GROUP_START: &str = "group";
const SECTIONS_FORM: &str = include_str!("../../data/interface/forms/preferences_sections.tsv");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PointerSide {
    Sidebar,
    Page,
}

const SECTION_OPERATION: &str = "preferences.section";
const SECTION_PRESS: AppWindowOperationName = AppWindowOperationName::of(SECTION_OPERATION);
const INSTALL_PYTHON_PRESS: AppWindowOperationName = AppWindowOperationName::of(INSTALL_PYTHON_OPERATOR);

fn section_entry(section: &PreferencesSection) -> ListedEntry {
    let label = match section.arrives {
        Some(arrival) => format!("{} (arrives in {arrival})", section.title),
        None => section.title.to_owned(),
    };
    let detail = if section.starts_group { GROUP_START.to_owned() } else { String::new() };

    ListedEntry { id: section.id.to_owned(), label, detail, enabled: section.arrives.is_none(), picture: 0 }
}

fn sidebar_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let sections = PREFERENCES_SECTIONS.iter().map(section_entry).collect();

    form_of_table(SECTIONS_FORM, &snapshot.clone().with_list(SECTION_LIST, sections))
}

fn empty_layout(_snapshot: &AppWindowSnapshot) -> RegionLayout {
    stacked_form(Vec::new())
}

#[derive(Clone)]
pub struct PreferencesRegion {
    section: String,
    sidebar: FormRegion,
    page: FormRegion,
    view: RegionView,
    pointer_side: Option<PointerSide>,
    composed: Option<LaidOutRegion>,
}

impl PreferencesRegion {
    pub fn new(section: &str) -> Self {
        let mut region = Self {
            section: String::new(),
            sidebar: FormRegion::new(sidebar_layout),
            page: FormRegion::new(empty_layout),
            view: RegionView::default(),
            pointer_side: None,
            composed: None,
        };

        region.show_section(section);

        region
    }

    pub fn section(&self) -> &str {
        &self.section
    }

    pub fn show_section(&mut self, section: &str) -> bool {
        let Some(form) = preferences_page_form(section) else { return false };
        if section == self.section {
            return false;
        }

        let snapshot = self.page.snapshot().clone();

        self.section = section.to_owned();
        self.page = FormRegion::from_definition(form);
        self.page.adopt(snapshot);
        self.sidebar.set_highlighted(Some(format!("{SECTION_OPERATOR_PREFIX}{section}")));
        self.composed = None;

        true
    }

    pub fn adopt(&mut self, snapshot: AppWindowSnapshot) {
        let requested = snapshot.text(REQUESTED_SECTION_TEXT).to_owned();

        if !requested.is_empty() {
            self.show_section(&requested);
        }

        self.sidebar.adopt(snapshot.clone());
        self.page.adopt(snapshot);

        if self.sidebar.needs_paint() || self.page.needs_paint() {
            self.composed = None;
        }
    }

    fn sidebar_width(&self) -> f32 {
        SIDEBAR_WIDTH_POINTS.min(self.view.width_points * 0.5)
    }

    fn page_view(&self) -> RegionView {
        RegionView { width_points: (self.view.width_points - self.sidebar_width()).max(0.0), ..self.view }
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.composed = None;
        }
        if self.sidebar.needs_paint() || self.page.needs_paint() {
            self.composed = None;
        }

        let sidebar_view = RegionView { width_points: self.sidebar_width(), ..self.view };
        let page_view = self.page_view();
        let offset_x = sidebar_view.width_points;
        let (sidebar, page) = (&mut self.sidebar, &mut self.page);

        self.composed.get_or_insert_with(|| {
            let mut composed = LaidOutRegion::default();

            append_shifted(&mut composed, sidebar.laid_out(&sidebar_view, atlas), 0.0);
            append_shifted(&mut composed, page.laid_out(&page_view, atlas), offset_x);

            composed
        })
    }

    pub fn needs_paint(&self) -> bool {
        self.composed.is_none() || self.sidebar.needs_paint() || self.page.needs_paint()
    }

    pub fn forget_painting(&mut self) {
        self.sidebar.forget_painting();
        self.page.forget_painting();
        self.composed = None;
    }

    pub fn note_painted(&mut self) {
        self.sidebar.note_painted();
        self.page.note_painted();
    }

    pub fn is_editing_text(&self) -> bool {
        self.page.is_editing_text()
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        self.sidebar.hovered_tooltip().or_else(|| self.page.hovered_tooltip())
    }

    fn filter_key_operator(&self, event: &RegionEvent) -> Option<OperatorId> {
        let RegionEvent::KeyPressed { key, modifiers } = event else { return None };
        if key != "f" || self.page.is_editing_text() || self.sidebar.is_editing_text() {
            return None;
        }

        match (modifiers.command, modifiers.option) {
            (true, false) => Some(OperatorId::PREFERENCES_START_FILTER),
            (false, true) => Some(OperatorId::PREFERENCES_CLEAR_FILTER),
            _ => None,
        }
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(operator) = self.filter_key_operator(event) {
            return match operator {
                OperatorId::PREFERENCES_START_FILTER => self.start_filter(),
                OperatorId::PREFERENCES_CLEAR_FILTER => self.clear_filter(),
                _ => RegionReply::default(),
            };
        }

        if let RegionEvent::Resized { width_points, height_points, pixels_per_point } = event {
            self.view.width_points = *width_points;
            self.view.height_points = *height_points;
            self.composed = None;

            let sidebar_resize = RegionEvent::Resized {
                width_points: self.sidebar_width(),
                height_points: *height_points,
                pixels_per_point: *pixels_per_point,
            };

            self.sidebar.respond(&sidebar_resize);

            let page_resize = RegionEvent::Resized {
                width_points: self.page_view().width_points,
                height_points: *height_points,
                pixels_per_point: *pixels_per_point,
            };

            return self.page.respond(&page_resize);
        }

        let side = match event_point(event) {
            Some(point) if point.x < self.sidebar_width() && !self.page.is_editing_text() => PointerSide::Sidebar,
            Some(_) => PointerSide::Page,
            None if matches!(event, RegionEvent::PointerLeft) => {
                self.pointer_side = None;
                self.sidebar.respond(event);

                return self.page.respond(event);
            }
            None => PointerSide::Page,
        };
        let mut reply = RegionReply::default();

        if self.pointer_side.is_some_and(|before| before != side) {
            let left = match side {
                PointerSide::Sidebar => self.page.respond(&RegionEvent::PointerLeft),
                PointerSide::Page => self.sidebar.respond(&RegionEvent::PointerLeft),
            };
            reply.redraw |= left.redraw;
        }
        if event_point(event).is_some() {
            self.pointer_side = Some(side);
        }

        let answered = match side {
            PointerSide::Sidebar => self.respond_in_sidebar(event),
            PointerSide::Page => self.respond_in_page(event),
        };

        reply.redraw |= answered.redraw;
        reply.cursor = answered.cursor;
        reply.hides_cursor |= answered.hides_cursor;
        reply.tooltip = answered.tooltip;
        reply.commands = answered.commands;

        reply
    }

    pub fn start_filter(&mut self) -> RegionReply {
        self.sidebar.edit_named_field(SEARCH_TEXT)
    }

    pub fn clear_filter(&mut self) -> RegionReply {
        let mut reply = RegionReply::default();

        reply.commands.push(RegionCommand::SetProperty {
            field: SEARCH_TEXT.to_owned().into(),
            value: ShownValue::Text(String::new()),
            gesture: None,
        });
        reply.redraw = true;

        reply
    }

    fn respond_in_sidebar(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = self.sidebar.respond(event);
        let chosen = reply.commands.iter().find_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::AppWindow(operation) }
                if operation.is(SECTION_PRESS) =>
            {
                operation.argument().map(str::to_owned)
            }
            _ => None,
        });
        let cleared = reply
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::RunOperator { operation } if operation.operator() == Some(OperatorId::PREFERENCES_CLEAR_FILTER)));

        if let Some(section) = chosen {
            reply.redraw |= self.show_section(&section);
        }
        if cleared {
            let clearing = self.clear_filter();

            reply.commands.extend(clearing.commands);
            reply.redraw = true;
        }

        reply
    }

    fn respond_in_page(&mut self, event: &RegionEvent) -> RegionReply {
        let offset_x = self.sidebar_width();
        let mut reply = self.page.respond(&shifted_event(event, -offset_x));

        for command in &mut reply.commands {
            shift_command(command, offset_x);
        }

        let asked_for_python = reply
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::RunOperator { operation: PressedOperation::AppWindow(operation) } if operation.is(INSTALL_PYTHON_PRESS)));

        if asked_for_python {
            reply.redraw |= self.show_section(DRIVERS_SECTION);
        }

        reply
    }
}
