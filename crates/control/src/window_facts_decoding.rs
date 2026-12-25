use std::collections::HashMap;

use melyth_engine_session::bevel_hint_state::BevelHintState;
use melyth_engine_session::bevel_hints::BevelHints;
use melyth_engine_session::gesture_modal_hints::GestureModalHints;
use melyth_engine_session::knife_hint_state::KnifeHintState;
use melyth_engine_session::knife_modal_hints::KnifeModalHints;
use melyth_engine_session::loop_cut_hints::LoopCutHints;
use melyth_engine_session::modal_hints::TransformModalHints;
use melyth_interface::top_bar::top_bar_snapshot::ButtonShown;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_interface::window_bars::melyth_window_bars_snapshot::status_hint_of;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface::window_bars::workspace_sidebar_snapshot::{SidebarWorkspace, WorkspaceSection};
use melyth_operators::camera_tools::first_person_hints::first_person_hints;
use melyth_operators::tools_modal_core::look_at_surface_hints::LookAtSurfaceHints;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ModalStatusFact {
    FirstPerson { status: Value },
    LoopCut,
    Bevel { state: BevelHintState },
    Knife { state: KnifeHintState },
    Gesture { map: String },
    LookAtSurface { translating: bool },
    Transform { shown: Vec<String>, toggled: HashMap<String, bool> },
}

fn modal_status_hints(fact: &Value) -> Option<Vec<StatusHint>> {
    let modal = ModalStatusFact::deserialize(fact).ok()?;
    let hints = match modal {
        ModalStatusFact::FirstPerson { status } => first_person_hints(&serde_json::from_value(status).ok()?),
        ModalStatusFact::LoopCut => LoopCutHints::hints(),
        ModalStatusFact::Bevel { state } => BevelHints::hints_for(&state),
        ModalStatusFact::Knife { state } => KnifeModalHints::hints_for(&state),
        ModalStatusFact::Gesture { map } => GestureModalHints::hints_in(&map),
        ModalStatusFact::LookAtSurface { translating } => LookAtSurfaceHints::hints(translating),
        ModalStatusFact::Transform { shown, toggled } => TransformModalHints::hints_toggled(&shown, &toggled),
    };

    Some(hints.iter().map(status_hint_of).collect())
}

pub fn window_facts_of(window: &Value, current: &WindowFacts) -> WindowFacts {
    let flag = |key: &str, fallback: bool| window.get(key).and_then(Value::as_bool).unwrap_or(fallback);
    let entries = |key: &str| window.get(key).and_then(Value::as_array);
    let text_of = |entry: &Value, key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let workspaces = entries("workspaces").map_or_else(
        || current.workspaces.clone(),
        |listed| {
            listed
                .iter()
                .map(|entry| SidebarWorkspace {
                    id: text_of(entry, "id"),
                    title: text_of(entry, "title"),
                    icon: text_of(entry, "icon"),
                    summary: text_of(entry, "summary"),
                    arrives: entry.get("arrives").and_then(Value::as_str).map(str::to_owned),
                    section: WorkspaceSection::from_name(&text_of(entry, "section")),
                })
                .collect()
        },
    );
    let hints = entries("hints").map_or_else(
        || current.hints.clone(),
        |listed| {
            listed
                .iter()
                .map(|entry| StatusHint::from_pair(&text_of(entry, "inputs"), &text_of(entry, "label")))
                .collect()
        },
    );
    let modal_hints = match window.get("modal") {
        Some(Value::Null) => None,
        Some(modal) => modal_status_hints(modal),
        None => current.modal_hints.clone(),
    };
    let check_views = match window.get("check_views").and_then(Value::as_str) {
        Some("enabled") => ButtonShown::Enabled,
        Some("disabled") => ButtonShown::Disabled,
        Some(_) => ButtonShown::Hidden,
        None => current.check_views,
    };

    WindowFacts {
        workspaces,
        hints,
        modal_hints,
        warning: match window.get("warning") {
            Some(Value::String(warning)) => Some(warning.clone()),
            Some(_) => None,
            None => current.warning.clone(),
        },
        hover_description: match window.get("hover_description") {
            Some(Value::String(description)) => Some(description.clone()),
            Some(_) => None,
            None => current.hover_description.clone(),
        },
        leading_inset_points: window
            .get("leading_inset")
            .and_then(Value::as_f64)
            .map_or(current.leading_inset_points, |number| number as f32),
        area_maximized: flag("area_maximized", current.area_maximized),
        status_bar_hidden: flag("status_bar_hidden", current.status_bar_hidden),
        process_footprint_megabytes: match window.get("memory_megabytes") {
            Some(Value::Number(number)) => number.as_f64(),
            Some(_) => None,
            None => current.process_footprint_megabytes,
        },
        ai_clients: match window.get("ai_clients") {
            Some(Value::Number(number)) => number.as_u64().and_then(|count| u32::try_from(count).ok()),
            Some(_) => None,
            None => current.ai_clients,
        },
        check_views,
        shows_statistics: flag("shows_statistics", current.shows_statistics),
        shows_duration: flag("shows_duration", current.shows_duration),
        shows_memory: flag("shows_memory", current.shows_memory),
        shows_version: flag("shows_version", current.shows_version),
        hides_extensions_updates: flag("hides_extensions_updates", current.hides_extensions_updates),
    }
}
