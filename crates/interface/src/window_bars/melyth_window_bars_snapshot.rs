use crate::window_bars::status_bar_snapshot::{
    ExtensionsUpdates, HintInput, INFO_SEPARATOR, RunningJob, StatusBarSnapshot, StatusHint,
};
use crate::window_bars::window_bar_icons::{
    MOUSE_LEFT_ICON, MOUSE_MIDDLE_ICON, MOUSE_MOVE_ICON, MOUSE_RIGHT_ICON, MOUSE_WHEEL_ICON,
};
use crate::window_bars::workspace_sidebar_snapshot::{SidebarWorkspace, WorkspaceSidebarSnapshot};
use melyth_action_values::document::running_work_ids::JobKind;
use melyth_engine_session::gesture_modal_maps::ModalMouseButton;
use melyth_engine_session::modal_hints::{ModalHint, ModalInput};
use melyth_foundation::heap_tally::heap_in_use_bytes;
use melyth_engine_session::running_work::RunningWork;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::preference_values::animation_display_preferences::timecode_style;
use melyth_action_values::preference_values::interface_preferences::RenderDisplay;

const DURATION_BREVITY: i64 = -2;
const SCENE_COLLECTION_TITLE: &str = "Scene Collection";
const TRACKPAD_PAN_ICON: &str = "MOUSE_MOVE";

pub fn status_hint_of(hint: &ModalHint) -> StatusHint {
    let modifiers = hint.modifiers.chars().map(|modifier| HintInput::from_token(&modifier.to_string()));
    let inputs = hint.inputs.iter().map(|input| match input {
        ModalInput::Mouse(ModalMouseButton::Left) => HintInput::Icon(MOUSE_LEFT_ICON.to_owned()),
        ModalInput::Mouse(ModalMouseButton::Right) => HintInput::Icon(MOUSE_RIGHT_ICON.to_owned()),
        ModalInput::Mouse(ModalMouseButton::Middle) => HintInput::Icon(MOUSE_MIDDLE_ICON.to_owned()),
        ModalInput::TrackpadPan => HintInput::Icon(TRACKPAD_PAN_ICON.to_owned()),
        ModalInput::PointerMove => HintInput::Icon(MOUSE_MOVE_ICON.to_owned()),
        ModalInput::Wheel => HintInput::Icon(MOUSE_WHEEL_ICON.to_owned()),
        ModalInput::Key(key) => HintInput::from_token(key),
    });

    StatusHint { inputs: modifiers.chain(inputs).collect(), label: hint.label.clone() }
}

pub fn workspace_sidebar_snapshot(
    workspaces: &[SidebarWorkspace],
    shown: &str,
    compact_below_points: f32,
) -> WorkspaceSidebarSnapshot {
    WorkspaceSidebarSnapshot { workspaces: workspaces.to_vec().into(), shown: shown.to_owned(), compact_below_points }
}

pub fn status_bar_snapshot(engine: &EngineSnapshot, hints: Vec<StatusHint>) -> StatusBarSnapshot {
    StatusBarSnapshot {
        hints,
        hover_description: None,
        warning: None,
        job: running_job_of(engine),
        statistics: Some(scene_statistics_of(engine)),
        scene_duration: scene_duration_of(engine),
        allocator_in_use_bytes: Some(heap_in_use_bytes() as u64),
        version: Some(env!("CARGO_PKG_VERSION").to_owned()),
        extensions_updates: extensions_updates_of(engine),
    }
}

fn extensions_updates_of(engine: &EngineSnapshot) -> Option<ExtensionsUpdates> {
    let blocked = engine.blocked_extension_count();

    if blocked > 0 {
        return Some(ExtensionsUpdates::Blocked { count: blocked as u32 });
    }

    if !engine.extensions_go_online() {
        return Some(ExtensionsUpdates::Offline);
    }

    let upgrades = engine.extension_upgrade_count();

    (upgrades > 0).then_some(ExtensionsUpdates::Available { count: upgrades as u32 })
}

fn scene_duration_of(engine: &EngineSnapshot) -> Option<String> {
    let timing = engine.scene_timing()?;
    let frames_per_second = f64::from(timing.frames_per_second());
    let frame_count = i64::from(timing.frame_end - timing.frame_start) + 1;
    let shown_frame = i64::from(timing.frame_current - timing.frame_start) + 1;
    let timecode = timecode_style(&engine.animation_area().defaults).text_of_seconds(
        frame_count as f64 / frames_per_second,
        frames_per_second,
        DURATION_BREVITY,
    );

    Some(format!("Duration: {timecode} (Frame {shown_frame}/{frame_count})"))
}

fn scene_statistics_of(engine: &EngineSnapshot) -> String {
    let counts = engine.mesh_counts();
    let active = engine.active_part().and_then(|part| engine.object_facts(part));
    let objects = format!("Objects:{}/{}", engine.selected_parts().len(), engine.object_count());
    let mut fields: Vec<String> = Vec::new();

    if let Some(editing) = engine.edit_statistics() {
        fields.extend(active.as_ref().map(|part| part.name.clone()));
        fields.extend(editing.status_fields(active.as_ref().map(|part| &part.kind), counts.triangles));
    } else {
        let collection = engine
            .active_collection()
            .and_then(|collection| engine.collection(collection))
            .map_or(SCENE_COLLECTION_TITLE, |collection| collection.name.as_str());

        fields.push(collection.to_owned());
        fields.extend(active.map(|part| part.name.clone()));
        fields.push(format!("Verts:{} | Faces:{} | Tris:{}", counts.vertices, counts.faces, counts.triangles));
    }

    fields.push(objects);

    fields.join(INFO_SEPARATOR)
}

fn job_title_of(work: &RunningWork) -> String {
    match &work.client {
        None => work.label.clone(),
        Some(client) => format!("{} ({client})", work.label),
    }
}

pub fn running_job_of(engine: &EngineSnapshot) -> Option<RunningJob> {
    let running = engine.running_work();
    let newest = running.first()?;

    Some(RunningJob {
        id: newest.id.0,
        title: job_title_of(newest),
        done: newest.done,
        total: newest.total,
        others_running: running.len() - 1,
        kind: newest.kind,
        stopping: newest.is_stopping,
        shows_render_view: newest.kind == JobKind::Render
            && RenderDisplay::chosen(&engine.animation_area().defaults) != RenderDisplay::None,
        started: newest.started,
    })
}
