use melyth_action_values::operator_connection::OperatorId;
use std::collections::BTreeSet;

use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_json_edge::rpc_server::{RpcError, code};
use serde_json::Value;

use crate::host_app_replies::{
    AreaFrames, ControlChanges, ControlListing, EndedPlayback, HoveredContext, InteractionReport, KeymapProbe,
    KindTimings, LayoutFaults, ListedControl, OutsideControl, OverlappingControls, PaintingTally, RanOperator, RanStep,
    RouteTrace, SavedScreenshot, SetValue, ShownScreen, StartedCase, TypedText, UnroutedTrace, ViewCensus, rect_points,
    reply_value,
};

use crate::component_shot::written_shot;
use crate::host_control_ids::qualified_control_id;
use crate::host_events::ScrollDirection;
use crate::host_interaction_timings::{HostInteractionTimings, interaction_kind_of};
use crate::interface_session::{InterfaceSession, parse_bound_operation};
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::keymap::shortcut::Shortcut;
use melyth_foundation::names::variant_names::variant_name;
use melyth_hosting::interface_orchestrator::view_operators::unrouted_operators;
use melyth_interface::screen::paint_tally::PaintTally;
use melyth_interface::screen::screen_reply::ScreenRoute;
use melyth_foundation::file_system::text_file_reading::read_utf8_text;
use melyth_screen::input::interaction_timings::{InteractionPercentiles, InteractionRecord, InteractionRing};

const SMART_ZOOM_STEP: &str = "smart_zoom";
const OUTSIDE_THE_WINDOW_POINTS: f32 = 0.5;
const NEAREST_IDS_SHOWN: usize = 6;
const REPLY_BUDGET_BYTES: usize = 18_000;
const WHEEL_NOTCH_POINTS: f32 = 10.0;
const TWIN_HARNESS_ARGUMENT: &str = "-twinHarness";

pub struct ShownControl {
    pub area: Option<i64>,
    pub raw: String,
    pub acts: &'static str,
    pub id: String,
    pub role: &'static str,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub operator: Option<String>,
    pub property: Option<String>,
    pub rect: PointRect,
    pub in_popup: bool,
}

fn role_of(kind: WidgetKind) -> &'static str {
    match kind {
        WidgetKind::Button => "button",
        WidgetKind::Toggle => "toggle",
        WidgetKind::ChoiceOption => "choice",
        WidgetKind::Number => "number",
        WidgetKind::Slider => "slider",
        WidgetKind::TextField => "text",
        WidgetKind::Menu => "menu",
        WidgetKind::Colour => "colour",
        WidgetKind::PanelHeader => "panel",
        WidgetKind::Tab => "tab",
        WidgetKind::ScrollBar => "scrollbar",
    }
}

fn acts_of(action: &HitAction) -> &'static str {
    match action {
        HitAction::SetProperty { .. } => "set_property",
        HitAction::RunOperator { .. } => "run_operator",
        HitAction::ChooseOperation { .. } => "choose_operation",
        HitAction::TogglePanel { .. } => "toggle_panel",
        HitAction::Scroll => "scroll",
        HitAction::DragArea { .. } => "drag",
        HitAction::ShowTooltip => "tooltip_only",
    }
}

fn shown_control(area: Option<i64>, family: Option<&'static str>, target: &HitTarget, in_popup: bool) -> ShownControl {
    let operator = match &target.action {
        HitAction::RunOperator { operation } => Some(operation.control_id()),
        _ => None,
    };
    let property = match &target.action {
        HitAction::SetProperty { field: path, .. } => Some(path.path().to_owned()),
        _ => None,
    };

    ShownControl {
        area,
        raw: target.control_id.clone(),
        acts: acts_of(&target.action),
        id: qualified_control_id(area, family, &target.control_id),
        role: role_of(target.kind),
        enabled: target.enabled,
        tooltip: target.tooltip.clone(),
        operator,
        property,
        rect: target.rect,
        in_popup,
    }
}

pub fn shown_controls(session: &mut InterfaceSession) -> Vec<ShownControl> {
    let families = session.area_families();
    let mut shown: Vec<ShownControl> = session
        .screen_targets()
        .iter()
        .map(|(area, target)| shown_control(Some(*area), families.get(area).copied(), target, false))
        .collect();

    shown.extend(session.popup_targets().iter().map(|target| shown_control(None, None, target, true)));

    shown
}

fn listed_control(control: &ShownControl) -> Value {
    reply_value(&ListedControl {
        id: &control.id,
        area: control.area,
        role: control.role,
        acts: control.acts,
        enabled: control.enabled,
        tooltip: control.tooltip.as_deref(),
        operator: control.operator.as_deref(),
        property: control.property.as_deref(),
        in_popup: control.in_popup,
        rect: rect_points(control.rect),
    })
}

fn kept_by_area(control: &ShownControl, area: Option<&str>) -> bool {
    match area {
        None => true,
        Some(prefix) => control.id.starts_with(prefix) || control.area.is_some_and(|id| id.to_string() == prefix),
    }
}

fn kept_by_filter(control: &ShownControl, filter: Option<&str>) -> bool {
    match filter {
        None => true,
        Some(word) => control.id.to_lowercase().contains(&word.to_lowercase()),
    }
}

fn text_of(action: &Value, key: &str) -> Option<String> {
    action.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn asked_control(action: &Value) -> Result<String, RpcError> {
    text_of(action, "control").ok_or_else(|| RpcError::new(code::INVALID_PARAMS, "the call names no control"))
}

fn nearest_ids(controls: &[ShownControl], asked: &str) -> Vec<String> {
    let wanted = asked.to_lowercase();
    let mut near: Vec<String> = controls
        .iter()
        .filter(|control| {
            let id = control.id.to_lowercase();

            id.contains(&wanted) || wanted.contains(&id)
        })
        .map(|control| control.id.clone())
        .collect();

    near.sort();
    near.dedup();
    near.truncate(NEAREST_IDS_SHOWN);

    near
}

fn addressed(controls: &[ShownControl], asked: &str) -> Vec<usize> {
    let exact: Vec<usize> =
        controls.iter().enumerate().filter(|(_, control)| control.id == asked).map(|(at, _)| at).collect();

    match exact.is_empty() {
        false => exact,
        true => controls.iter().enumerate().filter(|(_, control)| control.raw == asked).map(|(at, _)| at).collect(),
    }
}

fn found_control(controls: &[ShownControl], asked: &str) -> Result<PointRect, RpcError> {
    let addresses = addressed(controls, asked);

    if addresses.len() > 1 {
        let shown: Vec<&str> = addresses.iter().map(|at| controls[*at].id.as_str()).collect();

        return Err(RpcError::new(
            code::REJECTED,
            format!("{asked} is drawn {} times; name one of {}", addresses.len(), shown.join(", ")),
        ));
    }

    if let Some(found) = addresses.first().map(|at| &controls[*at]) {
        if !found.enabled {
            return Err(RpcError::new(code::REJECTED, format!("{asked} is on screen but disabled")));
        }

        return Ok(found.rect);
    }

    let near = nearest_ids(controls, asked);
    let said = match near.is_empty() {
        true => format!("no control on screen is called {asked}"),
        false => format!("no control on screen is called {asked}; the nearest are {}", near.join(", ")),
    };

    Err(RpcError::new(code::REJECTED, said))
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + rect.width / 2.0, y: rect.y + rect.height / 2.0 }
}

fn every_id(controls: &[ShownControl]) -> BTreeSet<String> {
    controls.iter().map(|control| control.id.clone()).collect()
}

pub(crate) fn pressed_at(session: &mut InterfaceSession, point: RegionPoint) {
    session.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    session.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    session.respond(&RegionEvent::PointerReleased {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
}

fn settled(session: &mut InterfaceSession) {
    session.advance(0.0);
    session.refreshed_areas();
    session.composed_items();
}

fn traced(route: Option<ScreenRoute>) -> Value {
    match route {
        None => reply_value(&UnroutedTrace { routed: false }),
        Some(route) => reply_value(&RouteTrace {
            area: route.area,
            control: route.control,
            control_enabled: route.control_enabled,
            stop: route.stop.map(|stop| format!("{stop:?}")),
        }),
    }
}

fn what_changed(before: &BTreeSet<String>, after: &BTreeSet<String>) -> ControlChanges {
    ControlChanges {
        appeared: after.difference(before).cloned().collect(),
        disappeared: before.difference(after).cloned().collect(),
        played: None,
        ignored: None,
        trace: None,
    }
}

fn ui_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let area = text_of(action, "area");
    let filter = text_of(action, "filter");
    let from = action.get("from").and_then(Value::as_u64).unwrap_or(0) as usize;
    let controls = shown_controls(session);
    let wanted: Vec<&ShownControl> = controls
        .iter()
        .filter(|control| kept_by_area(control, area.as_deref()) && kept_by_filter(control, filter.as_deref()))
        .collect();
    let mut listed: Vec<Value> = Vec::new();
    let mut written = 0;
    let mut next = None;

    for (at, control) in wanted.iter().enumerate().skip(from) {
        let entry = listed_control(control);

        written += entry.to_string().len();

        if written > REPLY_BUDGET_BYTES && !listed.is_empty() {
            next = Some(at);

            break;
        }

        listed.push(entry);
    }

    let mut seen = BTreeSet::new();
    let mut duplicated = BTreeSet::new();

    for control in &controls {
        if !seen.insert(control.id.clone()) {
            duplicated.insert(control.id.clone());
        }
    }

    Ok(reply_value(&ControlListing {
        controls: listed,
        this: HoveredContext {
            area: session.hovered_area(),
            workspace: session.shown_workspace(),
            popup_open: session.popups_open(),
            popups: session.popup_kinds(),
        },
        areas: session
            .shown_area_frames()
            .iter()
            .map(|area| AreaFrames {
                id: area.id,
                family: area.family,
                outer: rect_points(area.outer),
                frame: rect_points(area.frame),
                content: rect_points(area.content),
            })
            .collect(),
        shown: wanted.len(),
        from,
        next,
        duplicated: duplicated.into_iter().collect(),
        unrouted: unrouted_operators(),
    }))
}

fn press_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let asked = asked_control(action)?;
    let controls = shown_controls(session);
    let rect = found_control(&controls, &asked)?;
    let before = every_id(&controls);

    let point = centre_of(rect);
    let route = session.routed(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    pressed_at(session, point);
    settled(session);

    let after = every_id(&shown_controls(session));
    let reply = ControlChanges { trace: Some(traced(route)), ..what_changed(&before, &after) };

    Ok(reply_value(&reply))
}

fn scroll_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let asked = asked_control(action)?;
    let controls = shown_controls(session);
    let rect = found_control(&controls, &asked)?;
    let delta_x_points = action.get("dx").and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let delta_y_points = action.get("dy").and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let point = centre_of(rect);
    let before = every_id(&controls);
    let scrolled = RegionEvent::Scrolled { point, delta_x_points, delta_y_points };
    let route = session.routed(&scrolled);

    session.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    session.respond(&scrolled);
    settled(session);

    let after = every_id(&shown_controls(session));
    let reply = ControlChanges { trace: Some(traced(route)), ..what_changed(&before, &after) };

    Ok(reply_value(&reply))
}

fn type_text_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let asked = asked_control(action)?;
    let text = text_of(action, "text").unwrap_or_default();
    let controls = shown_controls(session);
    let rect = found_control(&controls, &asked)?;

    pressed_at(session, centre_of(rect));
    session.respond(&RegionEvent::TextTyped { text: text.clone() });
    settled(session);

    Ok(reply_value(&TypedText { typed: text }))
}

fn set_value_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let asked = asked_control(action)?;
    let wanted = text_of(action, "value").unwrap_or_default();
    let controls = shown_controls(session);
    let rect = found_control(&controls, &asked)?;

    pressed_at(session, centre_of(rect));
    session.respond(&RegionEvent::TextTyped { text: wanted.clone() });
    session.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });
    settled(session);

    Ok(reply_value(&SetValue { set: wanted }))
}

fn run_operator_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let operator =
        text_of(action, "operator").ok_or_else(|| RpcError::new(code::INVALID_PARAMS, "the call names no operator"))?;

    ran_operator_reply(session, &operator)
}

fn ran_operator_reply(session: &mut InterfaceSession, operator: &str) -> Result<Value, RpcError> {
    let ran = parse_bound_operation(operator).is_some_and(|operation| session.run_operator(&operation));

    settled(session);

    match ran {
        true => Ok(reply_value(&RanOperator { ran: operator })),
        false => Err(RpcError::new(code::REJECTED, format!("{operator} did not run here"))),
    }
}

fn overlapping(first: &ShownControl, second: &ShownControl) -> bool {
    first.rect.x < second.rect.max_x()
        && second.rect.x < first.rect.max_x()
        && first.rect.y < second.rect.max_y()
        && second.rect.y < first.rect.max_y()
}

fn layout_faults_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let area = text_of(action, "area");
    let bounds = session.screen_bounds();
    let controls: Vec<ShownControl> =
        shown_controls(session).into_iter().filter(|control| kept_by_area(control, area.as_deref())).collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut shared: BTreeSet<String> = BTreeSet::new();
    let mut nameless = 0_usize;
    let mut outside = Vec::new();
    let mut overlaps = Vec::new();

    for control in &controls {
        if control.id.is_empty() {
            nameless += 1;
        } else if !seen.insert(control.id.clone()) {
            shared.insert(control.id.clone());
        }

        if control.rect.x < bounds.x - OUTSIDE_THE_WINDOW_POINTS
            || control.rect.y < bounds.y - OUTSIDE_THE_WINDOW_POINTS
            || control.rect.max_x() > bounds.max_x() + OUTSIDE_THE_WINDOW_POINTS
            || control.rect.max_y() > bounds.max_y() + OUTSIDE_THE_WINDOW_POINTS
        {
            outside.push(OutsideControl { id: &control.id, rect: rect_points(control.rect) });
        }
    }

    for (index, first) in controls.iter().enumerate() {
        for second in controls.iter().skip(index + 1) {
            if first.in_popup != second.in_popup || first.area != second.area {
                continue;
            }
            if first.id.is_empty() || second.id.is_empty() || !overlapping(first, second) {
                continue;
            }

            overlaps.push(OverlappingControls { ids: [first.id.clone(), second.id.clone()] });
        }
    }

    Ok(reply_value(&LayoutFaults {
        counted: controls.len(),
        shared_ids: shared.into_iter().collect(),
        nameless,
        outside_the_window: outside,
        overlapping: overlaps,
    }))
}

fn modifiers_of(named: &Value) -> KeyModifiers {
    let listed = named.as_array().map(Vec::as_slice).unwrap_or_default();
    let has = |wanted: &str| listed.iter().any(|named| named.as_str() == Some(wanted));

    KeyModifiers {
        shift: has("shift"),
        control: has("control"),
        option: has("option"),
        command: has("command"),
        numeric_pad: has("numpad"),
    }
}

fn button_of(named: Option<&str>) -> LogicalPointerButton {
    match named {
        Some("right") => LogicalPointerButton::Secondary,
        Some("middle") => LogicalPointerButton::Middle,
        Some("back") => LogicalPointerButton::Back,
        Some("forward") => LogicalPointerButton::Forward,
        _ => LogicalPointerButton::Primary,
    }
}

fn point_of(step: &Value) -> RegionPoint {
    RegionPoint {
        x: step.get("x").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        y: step.get("y").and_then(Value::as_f64).unwrap_or(0.0) as f32,
    }
}

fn region_of_step(step: &Value) -> Option<RegionEvent> {
    let named = step.get("kind").and_then(Value::as_str).unwrap_or_default();
    let modifiers = modifiers_of(step.get("modifiers").unwrap_or(&Value::Null));
    let point = point_of(step);
    let button = button_of(step.get("button").and_then(Value::as_str));

    let region = match named {
        "move" | "drag" => RegionEvent::PointerMoved { point, modifiers },
        "down" => RegionEvent::PointerPressed {
            point,
            button,
            modifiers,
            clicks: step.get("clicks").and_then(Value::as_u64).unwrap_or(1).clamp(1, 255) as u8,
        },
        "up" => RegionEvent::PointerReleased { point, button, modifiers },
        "scroll" | "wheel" => {
            let points = if named == "wheel" { WHEEL_NOTCH_POINTS } else { 1.0 };
            let delta_x_points = step.get("dx").and_then(Value::as_f64).unwrap_or(0.0) as f32 * points;
            let delta_y_points = step.get("dy").and_then(Value::as_f64).unwrap_or(0.0) as f32 * points;

            match modifiers == KeyModifiers::default() {
                true => RegionEvent::Scrolled { point, delta_x_points, delta_y_points },
                false => RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers },
            }
        }
        "pinch" => RegionEvent::Magnified {
            point,
            scale_delta: step.get("magnification").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        },
        "key" => {
            let key = step.get("key").and_then(Value::as_str).unwrap_or_default().to_lowercase();

            RegionEvent::KeyPressed { key, modifiers }
        }
        _ => return None,
    };

    Some(region)
}

fn played_step(session: &mut InterfaceSession, timings: &mut HostInteractionTimings, step: &Value) -> bool {
    if step.get("kind").and_then(Value::as_str) == Some("wait") {
        session.advance(step.get("ms").and_then(Value::as_u64).unwrap_or(0) as f32 / 1000.0);

        return true;
    }

    if step.get("kind").and_then(Value::as_str) == Some(SMART_ZOOM_STEP) {
        session.ran_smart_zoom_binding(point_of(step), modifiers_of(step.get("modifiers").unwrap_or(&Value::Null)));

        return true;
    }

    let Some(region) = region_of_step(step) else { return false };

    let named_kind = step.get("kind").and_then(Value::as_str).unwrap_or_default();

    if session.navigated(&region) {
        return true;
    }

    let kind = interaction_kind_of(&region, session.control_at_point(&region).as_deref());

    if let Some(kind) = kind {
        timings.began(kind, session.paint_tally());
    }

    let worked = std::time::Instant::now();
    let taken = session.respond(&region);
    let direction = ScrollDirection { precise: named_kind != "wheel", inverted: false };

    if !navigated_by_scrolled_step(session, &region, &direction) && !taken && !direction.precise {
        session.ran_wheel_binding(&region);
    }

    timings.worked(worked.elapsed());

    true
}

fn navigated_by_scrolled_step(
    session: &mut InterfaceSession,
    region: &RegionEvent,
    direction: &ScrollDirection,
) -> bool {
    let (point, modifiers, deltas) = match region {
        RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
            (*point, KeyModifiers::default(), (*delta_x_points, *delta_y_points))
        }
        RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
            (*point, *modifiers, (*delta_x_points, *delta_y_points))
        }
        _ => return false,
    };

    session.navigated_by_scroll(point, modifiers, deltas, direction).is_some()
}

fn inject_input_reply(
    session: &mut InterfaceSession,
    timings: &mut HostInteractionTimings,
    action: &Value,
) -> Result<Value, RpcError> {
    let steps = action
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| RpcError::new(code::INVALID_PARAMS, "the call names no steps"))?;
    let before = every_id(&shown_controls(session));
    let mut played = 0_usize;
    let mut ignored: Vec<String> = Vec::new();

    for step in steps {
        match played_step(session, timings, step) {
            true => played += 1,
            false => ignored.push(step.get("kind").and_then(Value::as_str).unwrap_or("?").to_owned()),
        }
    }

    settled(session);

    let after = every_id(&shown_controls(session));
    let reply = ControlChanges { played: Some(played), ignored: Some(ignored), ..what_changed(&before, &after) };

    Ok(reply_value(&reply))
}

fn twin_start_reply(session: &mut InterfaceSession) -> Result<Value, RpcError> {
    if !std::env::args().any(|argument| argument == TWIN_HARNESS_ARGUMENT) {
        return Err(RpcError::new(
            code::REJECTED,
            "twin_start resets the project, so only a copy opened with -twinHarness answers it",
        ));
    }

    if !session.started_twin_case() {
        return Err(RpcError::new(code::REJECTED, "the startup project or the Layout workspace could not be shown"));
    }

    settled(session);

    Ok(reply_value(&StartedCase { started: true }))
}

fn twin_show_editor_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let space =
        text_of(action, "space").ok_or_else(|| RpcError::new(code::INVALID_PARAMS, "the call names no space"))?;
    let shown =
        session.shown_editor_for_twin(&space, text_of(action, "mode").as_deref(), text_of(action, "tool").as_deref());

    settled(session);

    shown.map_err(|refusal| RpcError::new(code::REJECTED, refusal.to_string()))
}

fn twin_step_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let ran = session.ran_twin_step(action);

    settled(session);

    ran.map(|()| reply_value(&RanStep { ran: action.get("op") }))
        .map_err(|refusal| RpcError::new(code::REJECTED, refusal.to_string()))
}

fn show_screen_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let asked = text_of(action, "workspace").or_else(|| session.shown_workspace());
    let Some(workspace) = asked else {
        return Err(RpcError::new(code::REJECTED, "no workspace is on screen to show again"));
    };

    let closed = session.closed_popups();

    if !session.shown_screen_again(&workspace) {
        return Err(RpcError::new(code::REJECTED, format!("the window knows no workspace called {workspace}")));
    }

    session.show_opening_mode(&workspace);
    settled(session);

    let shown = ShownScreen {
        mode: format!("{:?}", session.shown_viewport_mode()),
        popups_closed: closed,
        controls: shown_controls(session).len(),
        workspace,
    };

    Ok(reply_value(&shown))
}

fn save_screenshot_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let path = text_of(action, "path")
        .ok_or_else(|| RpcError::new(code::INVALID_PARAMS, "the call names no path to write the shot to"))?;
    let (rgba, width_pixels, height_pixels) = session
        .painted_shot()
        .map_err(|error| RpcError::new(code::REJECTED, format!("the window could not be painted: {error}")))?;

    written_shot(&rgba, width_pixels, height_pixels, std::path::Path::new(&path))
        .map_err(|error| RpcError::new(code::REJECTED, format!("the shot could not be written: {error}")))?;

    let bounds = session.screen_bounds();

    Ok(reply_value(&SavedScreenshot {
        path,
        width_points: bounds.width,
        height_points: bounds.height,
        width_pixels,
        height_pixels,
        pixels_per_point: session.pixels_per_point(),
    }))
}

fn keymap_probe_reply(session: &mut InterfaceSession, action: &Value) -> Result<Value, RpcError> {
    let named = text_of(action, "key").unwrap_or_else(|| "t".to_owned()).to_lowercase();
    let key = Shortcut::pressed_key_named(&named).unwrap_or(named.clone());
    let family = session.hovered_family();
    let mode = session.keymap_mode();
    let tool = session.active_tool();
    let live = session.live_keymaps(family);
    let pressed = crate::host_keymap::pressed_operators(&key, ModifierFlags::NONE, &live).into_iter().next();
    let keymaps = {
        let mut named: Vec<String> = live.into_iter().collect();

        named.sort();

        named
    };

    Ok(reply_value(&KeymapProbe {
        asked: named,
        key,
        hovered_area: session.hovered_area_id(),
        family: family.map(|family| format!("{family:?}")),
        focus_passes_through: session.focus_passes_through(),
        popups_open: session.popups_open(),
        mode: format!("{mode:?}"),
        tool,
        keymaps,
        operator: pressed.map(|found| found.operation),
    }))
}

fn painting_tally(tally: PaintTally) -> PaintingTally {
    PaintingTally {
        composes: tally.composes,
        reused_composes: tally.reused_composes,
        areas_shown: tally.areas_shown,
        areas_relaid: tally.areas_relaid,
        items_composed: tally.items_composed,
        needed_share: tally.needed_share(),
        painted_share: tally.painted_share(),
        overpaint: tally.overpaint(),
    }
}

fn samples_of(ring: &InteractionRing, named: impl Fn(&InteractionRecord) -> f64) -> Vec<f64> {
    ring.records.iter().map(named).collect()
}

fn median_u64_of(mut taken: Vec<u64>) -> u64 {
    taken.sort_unstable();

    match taken.len() {
        0 => 0,
        held => taken[held / 2],
    }
}

fn median_f64_of(mut taken: Vec<f64>) -> f64 {
    taken.sort_by(|first, second| first.partial_cmp(second).unwrap_or(std::cmp::Ordering::Equal));

    match taken.len() {
        0 => 0.0,
        held => taken[held / 2],
    }
}

pub fn interaction_timings_reply(
    session: &mut InterfaceSession,
    timings: &mut HostInteractionTimings,
    action: &Value,
) -> Result<Value, RpcError> {
    let layers = timings.layer_changes();
    let (held_views, shown_views, view_areas) = session.view_census();
    let views = ViewCensus { held: held_views, shown: shown_views, areas: view_areas };
    let mut kinds = std::collections::BTreeMap::new();

    for (kind, ring) in timings.kinds() {
        let blasts = timings.blasts_of(kind);
        let composes = median_u64_of(blasts.iter().map(|blast| blast.composes).collect());
        let areas_relaid = median_u64_of(blasts.iter().map(|blast| blast.areas_relaid).collect());
        let relaid_points = median_f64_of(blasts.iter().map(|blast| blast.relaid_square_points).collect());
        let latency = samples_of(&ring, |record| record.latency_milliseconds);
        let work = samples_of(&ring, |record| record.work_milliseconds);
        let engine = samples_of(&ring, |record| record.engine_milliseconds);
        let interface = samples_of(&ring, InteractionRecord::interface_milliseconds);
        let named = variant_name(&kind);

        kinds.insert(
            named.unwrap_or_else(|| format!("{kind:?}")),
            KindTimings {
                count: ring.records.len(),
                latency: InteractionPercentiles::of_samples(&latency),
                work: InteractionPercentiles::of_samples(&work),
                engine: InteractionPercentiles::of_samples(&engine),
                interface: InteractionPercentiles::of_samples(&interface),
                composes_per_event: composes,
                areas_relaid_per_event: areas_relaid,
                relaid_square_points_per_event: relaid_points,
            },
        );
    }

    let answered = reply_value(&InteractionReport {
        kinds,
        paint: timings.paint_percentiles(),
        painting: painting_tally(timings.tally()),
        turns: timings.turns(),
        viewport_renders: timings.viewport_renders(),
        viewport_redraws_asked: timings.viewport_redraws_asked(),
        viewport_redraw_tags: timings.redraw_tags(),
        views,
        layers,
    });

    if action.get("reset").and_then(Value::as_bool).unwrap_or(false) {
        timings.forgotten();
        session.forget_paint_tally();
    }

    Ok(answered)
}

pub fn answered_app_request(
    session: &mut InterfaceSession,
    timings: &mut HostInteractionTimings,
    action: &Value,
    window_number: isize,
) -> Result<Value, RpcError> {
    let named = action.get("action").and_then(Value::as_str).unwrap_or_default();

    if named == "interaction_timings" {
        return interaction_timings_reply(session, timings, action);
    }

    match named {
        "ui" => ui_reply(session, action),
        "show_screen" => show_screen_reply(session, action),
        "press" => press_reply(session, action),
        "scroll_control" => scroll_reply(session, action),
        "set_value" => set_value_reply(session, action),
        "type_text" => type_text_reply(session, action),
        "run_operator" => run_operator_reply(session, action),
        "toggle_local_view" => {
            let frames_selected = action.get("frame_selected").and_then(Value::as_bool).unwrap_or(true);
            let operator = if frames_selected {
                OperatorId::VIEW3D_LOCALVIEW.idname()
            } else {
                "view3d.localview.no_frame_selected"
            };

            ran_operator_reply(session, operator)
        }
        "clear_view_render_region" => ran_operator_reply(session, OperatorId::VIEW3D_CLEAR_RENDER_BORDER.idname()),
        "layout_faults" => layout_faults_reply(session, action),
        "keymap_probe" => keymap_probe_reply(session, action),
        "save_screenshot" => save_screenshot_reply(session, action),
        "inject_input" => inject_input_reply(session, timings, action),
        "twin_start" => twin_start_reply(session),
        "twin_digest" => {
            let mut digest = session.twin_digest();

            digest["window_number"] = reply_value(&window_number);

            Ok(digest)
        }
        "twin_show_editor" => twin_show_editor_reply(session, action),
        "twin_end_playback" => {
            let playing = session.ended_twin_playback();

            settled(session);

            Ok(reply_value(&EndedPlayback { playing }))
        }
        "twin_step" => twin_step_reply(session, action),
        "add_theme_preset" | "remove_theme_preset" | "save_theme_preset" | "reset_default_theme" | "install_theme" => {
            theme_reply(named, action)
        }
        other => Err(RpcError::new(code::REJECTED, format!("the Rust host does not answer {other} yet"))),
    }
}

fn theme_reply(named: &str, action: &Value) -> Result<Value, RpcError> {
    use melyth_interface::app_windows::theme_preset_changes::{
        add_theme_preset, install_theme_xml, remove_theme_preset, reset_default_theme, save_theme_preset,
    };

    let name = action.get("name").and_then(Value::as_str).unwrap_or_default();
    let changed = match named {
        "add_theme_preset" => add_theme_preset(name),
        "remove_theme_preset" => remove_theme_preset(name),
        "save_theme_preset" => save_theme_preset(name),
        "reset_default_theme" => reset_default_theme(),
        _ => {
            let path = std::path::Path::new(action.get("path").and_then(Value::as_str).unwrap_or_default());
            let xml_text = read_utf8_text(path)
                .map_err(|error| RpcError::new(code::INVALID_PARAMS, format!("{}: {error}", path.display())))?;
            let file_stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or("Imported Theme");

            install_theme_xml(&xml_text, file_stem)
        }
    };

    let key = match named {
        "remove_theme_preset" => "removed",
        "reset_default_theme" => "active_preset",
        _ => "name",
    };

    changed
        .map(|preset| reply_value(&std::collections::BTreeMap::from([(key, preset)])))
        .map_err(|error| RpcError::new(code::REJECTED, error.to_string()).with_kind(error.kind()))
}
