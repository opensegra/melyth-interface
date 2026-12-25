use crate::app_windows::form_definition::FormPopupName;
use crate::popup::popup_identity::PopupIdentity;
use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetStates};
use crate::hit_path::region_event::{LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::widget_id_of;
use crate::panels::panel_search_filter::filtered_region;
use crate::tree::kept_region::{KeptRegion, RegionInputs};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_definition::{FormDefinition, LayoutBuilder, PANEL_OPEN_PREFIX, TOOLTIP_TEXT_PREFIX};
use crate::app_windows::form_pictures::place_pictures;
use crate::app_windows::form_table::{LabelMeasure, attach_tooltips, form_of_table, wrap_long_labels};
use crate::app_windows::shown_value_kinds::values_matched_to_controls;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::AppWindowOperation;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

fn apply_panel_openness(panels: &mut [PanelLayout], opened: &HashMap<String, bool>, snapshot: &AppWindowSnapshot) {
    for panel in panels {
        let kept = snapshot.values.get(&format!("{PANEL_OPEN_PREFIX}{}", panel.id));

        if let Some(ShownValue::Flag(open)) = kept {
            panel.closed = !open;
        } else if let Some(open) = opened.get(&panel.id) {
            panel.closed = !open;
        }

        apply_panel_openness(&mut panel.children, opened, snapshot);
    }
}

pub const DIALOG_CONFIRM: &str = "dialog.confirm";
pub const DIALOG_CANCEL: &str = "dialog.cancel";
pub const DIALOG_ACTION_TEXT: &str = "dialog.action";
const DIALOG_BUTTONS_FORM: &str = include_str!("../../data/interface/forms/dialog_buttons.tsv");

fn dialog_buttons(snapshot: &AppWindowSnapshot) -> Option<PanelLayout> {
    form_of_table(DIALOG_BUTTONS_FORM, snapshot).panels.first().cloned()
}

fn find_panel<'layout>(panels: &'layout [PanelLayout], id: &str) -> Option<&'layout PanelLayout> {
    panels.iter().find_map(|panel| if panel.id == id { Some(panel) } else { find_panel(&panel.children, id) })
}

#[derive(Clone)]
struct PreparedFormTarget {
    context_popup: Option<FormPopupName>,
    double_click: Option<AppWindowOperation>,
}

#[derive(Clone)]
pub struct FormRegion {
    definition: FormDefinition,
    live_text: Option<String>,
    snapshot: AppWindowSnapshot,
    layout: Option<RegionLayout>,
    values: HashMap<String, ShownValue>,
    opened: HashMap<String, bool>,
    highlighted: Option<String>,
    behaviour: WidgetBehaviour,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: Option<LaidOutRegion>,
    kept: KeptRegion,
    hits: HitList,
    prepared_targets: HashMap<WidgetId, PreparedFormTarget>,
    painted: bool,
    editing_text: bool,
    confirms: bool,
}

impl FormRegion {
    pub fn new(builder: LayoutBuilder) -> Self {
        Self::from_definition(FormDefinition::plain(builder))
    }

    pub fn from_definition(definition: FormDefinition) -> Self {
        Self {
            definition,
            live_text: None,
            snapshot: AppWindowSnapshot::default(),
            layout: None,
            values: HashMap::new(),
            opened: HashMap::new(),
            highlighted: None,
            behaviour: WidgetBehaviour::new(),
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: None,
            kept: KeptRegion::default(),
            hits: HitList::default(),
            prepared_targets: HashMap::new(),
            painted: false,
            editing_text: false,
            confirms: false,
        }
    }

    pub fn confirming(definition: FormDefinition) -> Self {
        Self { confirms: true, ..Self::from_definition(definition.with_keys(DIALOG_CONFIRM, DIALOG_CANCEL)) }
    }

    pub fn snapshot(&self) -> &AppWindowSnapshot {
        &self.snapshot
    }

    pub fn adopt(&mut self, adopted: AppWindowSnapshot) {
        let snapshot = match self.definition.defaults {
            Some(defaults) => {
                let mut merged = defaults();

                merged.values.extend(adopted.values);
                merged.texts.extend(adopted.texts);
                merged.lists.extend(adopted.lists);

                merged
            }
            None => adopted,
        };
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.layout = None;
        self.forget_layout();
    }

    pub fn edit_named_field(&mut self, control_id: &str) -> RegionReply {
        let reply = self.behaviour.edit_named_field(control_id, &self.hits);

        self.follow_text_editing(&reply);

        reply
    }

    pub fn set_highlighted(&mut self, control_id: Option<String>) {
        if control_id == self.highlighted {
            return;
        }

        self.highlighted = control_id;
        self.forget_layout();
    }

    pub fn scroll_y_points(&self) -> f32 {
        self.view.scroll_y_points
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.layout = None;
            self.forget_layout();
        }

        if self.layout.is_none() {
            let mut built = (self.definition.builder)(&self.snapshot);

            if self.confirms {
                built.panels.extend(dialog_buttons(&self.snapshot));
            }

            if let Some(path) = self.definition.search_filter_path {
                built = filtered_region(built, self.snapshot.text(path));
            }

            apply_panel_openness(&mut built.panels, &self.opened, &self.snapshot);
            attach_tooltips(&mut built, &self.definition, &self.snapshot);

            let mut measure = LabelMeasure {
                atlas: &mut *atlas,
                text_size_points: self.theme.text_size_points,
                widget_unit_points: self.theme.widget_unit_points,
            };

            wrap_long_labels(&mut built, self.view.width_points, &mut measure);

            self.values = values_matched_to_controls(&built, &self.snapshot.values);
            self.layout = Some(built);
        }

        let states = self.shown_states();
        let (values, theme, view) = (&self.values, &self.theme, &self.view);
        let layout = self.layout.get_or_insert_with(RegionLayout::default);

        let hits = &mut self.hits;
        let (definition, snapshot) = (&self.definition, &self.snapshot);
        let tooltip_of = |control_id: &str| {
            let supplied = snapshot.text(&format!("{TOOLTIP_TEXT_PREFIX}{control_id}"));
            let table = definition.parse_tooltip(control_id).map(|tooltip| tooltip.0.to_owned());

            if supplied.is_empty() { table } else { Some(supplied.to_owned()) }
        };

        if self.laid_out.is_none() {
            let inputs =
                RegionInputs { layout, values, states: &states, theme, view, reordering: PanelReordering::Fixed };
            let mut laid = self.kept.laid_out(inputs, atlas).clone();

            place_pictures(&mut laid, view.width_points, &tooltip_of);
            hits.clone_from(&laid.hits);
            self.prepared_targets = laid
                .hits
                .targets
                .iter()
                .map(|target| {
                    let prepared = PreparedFormTarget {
                        context_popup: definition.parse_context_popup(&target.control_id),
                        double_click: definition.parse_double_click_operation(&target.control_id),
                    };

                    (target.widget, prepared)
                })
                .collect();
            self.laid_out = Some(laid);
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    fn shown_states(&self) -> WidgetStates {
        let mut states = self.behaviour.states().clone();

        if let Some(highlighted) = &self.highlighted
            && states.pressed.is_none()
        {
            states.pressed = Some(widget_id_of(highlighted));
        }

        states
    }

    pub fn targets(&self) -> &[HitTarget] {
        &self.hits.targets
    }

    pub fn content_height_points(&self) -> f32 {
        self.laid_out.as_ref().map_or(0.0, |laid| laid.content_height_points)
    }

    pub fn is_editing_text(&self) -> bool {
        self.editing_text
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        let hovered = self.behaviour.states().hovered?;

        self.targets().iter().find(|target| target.widget == hovered)?.tooltip.clone()
    }

    fn label_click_at(&self, point: RegionPoint) -> Option<PressedOperation> {
        let operation = self.definition.label_click_operation?.operation();
        let target = self.target_at(point)?;

        matches!(target.action, HitAction::ShowTooltip).then_some(PressedOperation::AppWindow(operation))
    }

    fn key_operation(&self, key: &str) -> Option<PressedOperation> {
        let chosen = PressedOperation::AppWindow(
            match key {
                "return" => self.definition.return_operation,
                "escape" => self.definition.escape_operation,
                _ => None,
            }?
            .operation(),
        );
        let enabled = self.hits.targets.iter().any(|target| {
            target.enabled && matches!(&target.action, HitAction::RunOperator { operation } if *operation == chosen)
        });

        enabled.then_some(chosen)
    }

    fn target_at(&self, point: RegionPoint) -> Option<&HitTarget> {
        self.hits.target_at(point)
    }

    fn context_popup_at(&self, point: RegionPoint) -> Option<RegionCommand> {
        let target = self.target_at(point).filter(|target| target.enabled)?;
        let popup = self.prepared_targets.get(&target.widget)?.context_popup?.0;

        Some(RegionCommand::OpenPopup {
            popup: PopupIdentity::FormContext { popup, subject: target.control_id.clone() },
            anchor: target.rect,
        })
    }

    fn double_click_at(&self, point: RegionPoint) -> Option<RegionCommand> {
        let target = self.target_at(point).filter(|target| target.enabled)?;
        let operation = self.prepared_targets.get(&target.widget)?.double_click.clone()?;

        Some(RegionCommand::RunOperator { operation: PressedOperation::AppWindow(operation) })
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let RegionEvent::Resized { width_points, height_points, .. } = event {
            self.view.width_points = *width_points;
            self.view.height_points = *height_points;
            self.layout = None;
            self.forget_layout();

            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        if let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } = event
            && let Some(popup) = self.context_popup_at(*point)
        {
            return RegionReply { redraw: true, commands: vec![popup], ..RegionReply::default() };
        }

        if let RegionEvent::KeyPressed { key, .. } = event
            && !self.editing_text
            && let Some(operation) = self.key_operation(key)
        {
            return RegionReply {
                redraw: true,
                commands: vec![RegionCommand::RunOperator { operation }],
                ..RegionReply::default()
            };
        }

        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.hits);

        if let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } = event
            && let Some(operation) = self.label_click_at(*point)
        {
            reply.commands.push(RegionCommand::RunOperator { operation });
        }
        if let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, clicks: 2.., .. } = event
            && let Some(opened) = self.double_click_at(*point)
        {
            reply.commands.push(opened);
        }

        let scrolled = self.behaviour.take_scroll();

        if scrolled != 0.0 {
            self.scroll_by(scrolled);
            reply.redraw = true;
        }

        let toggled: Vec<String> = reply
            .commands
            .iter()
            .filter_map(|command| match command {
                RegionCommand::TogglePanel { id } => Some(id.clone()),
                _ => None,
            })
            .collect();

        reply.commands.retain(|command| !matches!(command, RegionCommand::TogglePanel { .. }));
        for id in toggled {
            self.toggle_panel(&id, &mut reply);
            reply.redraw = true;
        }

        self.follow_text_editing(&reply);
        self.send_live_text(&mut reply);
        self.show_set_values(&reply);
        if &states_before != self.behaviour.states() {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn show_set_values(&mut self, reply: &RegionReply) {
        for command in &reply.commands {
            if let RegionCommand::SetProperty { field: path, value: shown, .. } = command {
                self.snapshot.values.insert(path.path().to_owned(), shown.clone());
                self.values.insert(path.path().to_owned(), shown.clone());
                self.layout = None;
                self.forget_layout();
            }
        }
    }

    fn edited_path(&self) -> Option<String> {
        let edited = self.behaviour.states().editing.widget?;
        let target = self.hits.targets.iter().find(|target| target.widget == edited)?;
        let HitAction::SetProperty { field: path, .. } = &target.action else {
            return None;
        };

        self.definition.is_live_text(path.path()).then(|| path.path().to_owned())
    }

    fn send_live_text(&mut self, reply: &mut RegionReply) {
        let Some(path) = self.edited_path().filter(|_| self.editing_text) else {
            self.live_text = None;
            return;
        };

        let text = self.behaviour.states().editing.text.clone();
        if self.live_text.as_deref() == Some(text.as_str()) {
            return;
        }
        if self.live_text.is_none() {
            self.live_text = Some(text);
            return;
        }

        self.live_text = Some(text.clone());
        reply.commands.push(RegionCommand::SetProperty {
            field: path.into(),
            value: ShownValue::Text(text),
            gesture: None,
        });
        reply.redraw = true;
    }

    fn follow_text_editing(&mut self, reply: &RegionReply) {
        for command in &reply.commands {
            match command {
                RegionCommand::StartTextEditing { .. } => self.editing_text = true,
                RegionCommand::EndTextEditing => self.editing_text = false,
                _ => {}
            }
        }
    }

    fn scroll_by(&mut self, delta_points: f32) {
        let furthest = (self.content_height_points() - self.view.height_points).max(0.0);

        self.view.scroll_y_points = (self.view.scroll_y_points - delta_points).clamp(0.0, furthest);
        self.forget_layout();
    }

    fn toggle_panel(&mut self, id: &str, reply: &mut RegionReply) {
        let closed_now =
            self.layout.as_ref().and_then(|layout| find_panel(&layout.panels, id)).is_some_and(|panel| panel.closed);
        let kept_path = format!("{PANEL_OPEN_PREFIX}{id}");

        if self.snapshot.values.contains_key(&kept_path) {
            reply.commands.push(RegionCommand::SetProperty {
                field: kept_path.into(),
                value: ShownValue::Flag(closed_now),
                gesture: None,
            });
        } else {
            self.opened.insert(id.to_owned(), closed_now);
        }

        self.layout = None;
        self.forget_layout();
    }

    pub fn forget_painting(&mut self) {
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }
}
