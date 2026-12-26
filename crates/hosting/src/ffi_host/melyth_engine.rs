use melyth_actions::render_viewport_tools::WalkMemory;
use melyth_engine_session::engine_host::EngineHost;
use melyth_engine_session::next_steps::SuggestedNextSteps;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::view_scope::ViewScope;
use melyth_interface::timeline::playback_clock::PlaybackClock;
use melyth_interface::view_state::active_tool_state::ActiveToolState;
use melyth_interface::view_state::file_format_settings::FileFormatSettings;
use melyth_interface::view_state::file_select_operation::FileSelectRequest;
use melyth_interface::view_state::popup_host_entry::PopupHostEntry;
use melyth_interface::view_state::region_entry::RegionEntry;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::view_state::shown_changes::ShownChanges;
use melyth_interface::view_state::shown_changes::interface_change_key;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;
use std::collections::{BTreeMap, HashMap, HashSet};

pub type HostedEngine = Box<dyn EngineHost<dyn ViewEngineSession>>;

pub struct MelythEngine {
    pub engine: HostedEngine,
    pub views: BTreeMap<u32, View>,
    pub walk_memory: WalkMemory,
    pub next_view: u32,
    pub configured_views: HashSet<u32>,
    pub regions: BTreeMap<u32, RegionEntry>,
    pub next_region: u32,
    pub shown_changes: ShownChanges,
    pub screens: BTreeMap<u32, ScreenEntry>,
    pub next_screen: u32,
    pub popups: BTreeMap<u32, PopupHostEntry>,
    pub next_popup: u32,
    pub active_tool: ActiveToolState,
    pub next_steps: Option<(u64, SuggestedNextSteps)>,
    pub file_select_wanted: Option<FileSelectRequest>,
    pub used_file_formats: HashMap<&'static str, FileFormatSettings>,
    pub playback: PlaybackClock,
    pub edits_noted: u64,
}

impl MelythEngine {
    pub fn delivered_published_keys(&mut self) -> bool {
        let published = self.engine.take_published_keys();

        self.shown_changes.deliver(published)
    }

    pub fn note_unpublished_change(&mut self) {
        self.edits_noted += 1;

        if !self.delivered_published_keys() {
            self.shown_changes.deliver(vec![interface_change_key()]);
        }
    }

    pub fn started(engine: HostedEngine) -> Self {
        Self {
            engine,
            views: BTreeMap::new(),
            walk_memory: WalkMemory::default(),
            next_view: 1,
            configured_views: HashSet::new(),
            regions: BTreeMap::new(),
            next_region: 0,
            shown_changes: Default::default(),
            next_steps: None,
            screens: BTreeMap::new(),
            next_screen: 0,
            popups: BTreeMap::new(),
            next_popup: 0,
            active_tool: Default::default(),
            file_select_wanted: None,
            used_file_formats: HashMap::new(),
            playback: PlaybackClock::default(),
            edits_noted: 0,
        }
    }

    pub fn with_session(&mut self, view: u32, apply_to_view: impl FnOnce(&mut View, &mut dyn ViewEngineSession)) {
        self.with_session_remembering(view, |found, session, _| apply_to_view(found, session));
    }

    pub fn with_session_remembering(
        &mut self,
        view: u32,
        apply_to_view: impl FnOnce(&mut View, &mut dyn ViewEngineSession, &mut WalkMemory),
    ) {
        let MelythEngine { engine, views, walk_memory, .. } = self;
        let Some(found) = views.get_mut(&view) else {
            return;
        };

        let before = found.parts_before_change(engine.session());
        let mut scope = ViewScope {
            parts: found.local_parts(),
            collections: found.local_collections(),
            object_types: found.object_types(),
            camera: None,
        };

        engine.scope_to_view(scope.clone());
        scope.camera = found.looked_through_camera(engine.session());
        engine.scope_to_view(scope);
        apply_to_view(found, engine.session(), walk_memory);
        engine.scope_to_view(ViewScope::default());
        found.adopt_parts_added_since(before, engine.session());
    }
}

pub fn release_unshown_wire_edges(melyth: &mut MelythEngine) {
    let objects_show_wires = melyth.engine.published_snapshot().any_object_shows_wire();

    if !objects_show_wires && !melyth.views.values().any(View::shows_wireframes) {
        melyth.engine.release_wire_edges();
    }
}
