use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_reply::CLOSE_WINDOW_OPERATOR;
use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_definition::FormDefinition;
use crate::app_windows::form_region::FormRegion;
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::AppWindowOperation;
use crate::panels::panel_row::RegionLayout;

pub const QUERY_PATH: &str = "search.query";
pub const PLACEHOLDER_TEXT: &str = "search.placeholder";
pub const RESULTS_LIST: &str = "search.results";
pub const RESULT_OPERATOR_PREFIX: &str = "search.result.";
pub const FAVOURITE_POPUP: &str = "search.favourite_menu";
static RESULT_POPUPS: [(&str, &str); 1] = [(RESULT_OPERATOR_PREFIX, FAVOURITE_POPUP)];
const SHOWN_QUERY_TEXT: &str = "search.shown_query";
const SEARCH_RESULT_OPERATION: &str = "search.result";
const COMMAND_SEARCH_FORM: &str = include_str!("../../data/interface/forms/command_search.tsv");

fn result_operator_id(entry: &ListedEntry) -> String {
    result_operation(entry).control_id()
}

fn result_operation(entry: &ListedEntry) -> PressedOperation {
    PressedOperation::AppWindow(
        const { AppWindowOperation::constant(SEARCH_RESULT_OPERATION) }.with_argument(entry.id.clone()),
    )
}

pub fn command_search_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let query = snapshot.choice(QUERY_PATH);
    let shown_query = if query.is_empty() { snapshot.text(PLACEHOLDER_TEXT).to_owned() } else { format!("{query}|") };

    form_of_table(COMMAND_SEARCH_FORM, &snapshot.clone().with_text(SHOWN_QUERY_TEXT, &shown_query))
}

#[derive(Clone)]
pub struct CommandSearchRegion {
    form: FormRegion,
    chosen: usize,
}

impl Default for CommandSearchRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandSearchRegion {
    pub fn new() -> Self {
        let definition = FormDefinition::plain(command_search_layout).with_context_popups(&RESULT_POPUPS);

        Self { form: FormRegion::from_definition(definition), chosen: 0 }
    }

    pub fn query(&self) -> &str {
        self.form.snapshot().choice(QUERY_PATH)
    }

    pub fn adopt(&mut self, snapshot: AppWindowSnapshot) {
        let count = snapshot.list(RESULTS_LIST).len();

        if snapshot.choice(QUERY_PATH) != self.query() {
            self.chosen = 0;
        }

        self.chosen = self.chosen.min(count.saturating_sub(1));
        self.form.adopt(snapshot);
        self.highlight_chosen();
    }

    fn highlight_chosen(&mut self) {
        let chosen = self.form.snapshot().list(RESULTS_LIST).get(self.chosen).map(result_operator_id);

        self.form.set_highlighted(chosen);
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        self.form.laid_out(view, atlas)
    }

    pub fn content_height_points(&self) -> f32 {
        self.form.content_height_points()
    }

    pub fn needs_paint(&self) -> bool {
        self.form.needs_paint()
    }

    pub fn forget_painting(&mut self) {
        self.form.forget_painting();
    }

    pub fn note_painted(&mut self) {
        self.form.note_painted();
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        self.form.hovered_tooltip()
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::TextTyped { text } => {
                let typed = format!("{}{text}", self.query());

                self.change_query(typed)
            }
            RegionEvent::KeyPressed { key, .. } => self.press_key(key),
            _ => self.form.respond(event),
        }
    }

    fn press_key(&mut self, key: &str) -> RegionReply {
        let count = self.form.snapshot().list(RESULTS_LIST).len();
        let mut reply = RegionReply::default();

        match key {
            "up" => self.chosen = self.chosen.saturating_sub(1),
            "down" => self.chosen = (self.chosen + 1).min(count.saturating_sub(1)),
            "delete" => {
                let mut shortened = self.query().to_owned();

                shortened.pop();

                return self.change_query(shortened);
            }
            "return" => {
                if let Some(entry) =
                    self.form.snapshot().list(RESULTS_LIST).get(self.chosen).filter(|entry| entry.enabled)
                {
                    reply.commands.push(RegionCommand::RunOperator { operation: result_operation(entry) });
                }
            }
            "escape" => reply.commands.push(RegionCommand::RunOperator {
                operation: PressedOperation::AppWindow(const { AppWindowOperation::constant(CLOSE_WINDOW_OPERATOR) }),
            }),
            _ => return reply,
        }

        self.highlight_chosen();
        reply.redraw = true;

        reply
    }

    fn change_query(&mut self, query: String) -> RegionReply {
        let snapshot = self.form.snapshot().clone().with_value(QUERY_PATH, ShownValue::Text(query.clone()));

        self.chosen = 0;
        self.form.adopt(snapshot);
        self.highlight_chosen();

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::SetProperty {
                field: QUERY_PATH.to_owned().into(),
                value: ShownValue::Text(query),
                gesture: None,
            }],
            ..RegionReply::default()
        }
    }
}
