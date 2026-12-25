use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::part_hosts::part_host::{AreaRefresh, RefreshEnd, WindowBarRefresh, WindowBarShown};
use melyth_hosting::part_hosts::part_host_factory::part_host_of;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_tree::screen_tree_of_area_node;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::window_tree::WindowTree;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_interface::viewport_chrome::chrome_readings::{chrome_mode_of, chrome_object_kind_of};
use melyth_interface::viewport_chrome::default_tool::DefaultToolContext;
use melyth_screen_values::workspace::Workspace;

pub const WINDOW_NODE: &str = "window:main";
const WINDOW_AREAS: &str = "window";
const WINDOW_WIDTH_POINTS: f32 = 1440.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
pub const PIXELS_PER_POINT: f32 = 2.0;
const STARTUP_TURNS: usize = 4;
const SETTLE_DEADLINE: Duration = Duration::from_secs(5);
const FRAME_INTERVAL: Duration = Duration::from_millis(1);

pub struct HostedScreen {
    pub workspace: String,
    pub screen: InterfaceScreen,
    hosts: ScreenHosts,
    facts: WindowFacts,
    read_through: u64,
    holds_window_areas: bool,
}

pub struct PlacedArea<'screen> {
    pub holder: String,
    pub place: String,
    pub area: &'screen ScreenArea,
    pub window: &'screen WindowTree,
}

impl HostedScreen {
    pub fn workspace_node(&self) -> String {
        format!("workspace:{}", self.workspace)
    }

    pub fn placed_area(&self, area_id: i64) -> Option<PlacedArea<'_>> {
        let area = self.screen.shown_area(area_id)?;
        let (holder, place) = if area.region().family().belongs_to_window() {
            if !self.holds_window_areas {
                return None;
            }

            (WINDOW_NODE.to_owned(), format!("{WINDOW_AREAS}/{area_id}"))
        } else {
            (self.workspace_node(), format!("{}/{area_id}", self.workspace))
        };

        Some(PlacedArea { holder, place, area, window: self.screen.window_tree() })
    }

    pub fn placed_areas(&self) -> Vec<PlacedArea<'_>> {
        let window = self.screen.window_tree();
        let window_areas = self.screen.window_areas().iter().filter(|_| self.holds_window_areas).map(|area| {
            PlacedArea { holder: WINDOW_NODE.to_owned(), place: format!("{WINDOW_AREAS}/{}", area.id), area, window }
        });
        let workspace_areas = self.screen.shown_areas().iter().map(|area| PlacedArea {
            holder: self.workspace_node(),
            place: format!("{}/{}", self.workspace, area.id),
            area,
            window,
        });

        window_areas.chain(workspace_areas).collect()
    }
}

pub struct ShownWindow {
    pub melyth: MelythEngine,
    pub screens: Vec<HostedScreen>,
    atlas: GlyphAtlas,
}

impl ShownWindow {
    pub fn opened() -> ShownWindow {
        let atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT).expect("the interface font reads");
        let screens = Workspace::all()
            .iter()
            .filter_map(|workspace| {
                let tree = workspace.default_layout.as_ref().and_then(screen_tree_of_area_node)?;
                let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

                screen.show(&workspace.id, Some(tree));

                Some(HostedScreen {
                    workspace: workspace.id.clone(),
                    screen,
                    hosts: ScreenHosts::default(),
                    facts: WindowFacts::default(),
                    read_through: 0,
                    holds_window_areas: false,
                })
            })
            .collect();

        connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

        let mut window = ShownWindow { melyth: MelythEngine::started(started_engine_host(0)), screens, atlas };

        if let Some(first) = window.screens.first_mut() {
            first.holds_window_areas = true;
        }

        for position in 0..window.screens.len() {
            settle_screen(&mut window.screens[position].screen, &mut window.atlas, &mut BTreeSet::new());

            for _ in 0..STARTUP_TURNS {
                if window.refreshed_turn(position).is_empty() {
                    break;
                }
            }
        }

        window
    }

    pub fn refreshed_turn(&mut self, position: usize) -> BTreeSet<i64> {
        let hosted = &mut self.screens[position];
        let mut reached = refresh_through_host(&mut self.melyth, hosted);

        settle_screen(&mut hosted.screen, &mut self.atlas, &mut reached);

        reached
    }
}

fn refresh_through_host(melyth: &mut MelythEngine, hosted: &mut HostedScreen) -> BTreeSet<i64> {
    let snapshot = melyth.engine.published_snapshot();
    let context =
        DefaultToolContext { mode: chrome_mode_of(&*snapshot), object_kind: chrome_object_kind_of(&*snapshot) };

    hosted.screen.forget_tools_of_an_earlier_project(melyth.engine.project_epoch());
    hosted.screen.set_tool_context(context);
    melyth.delivered_published_keys();

    let revision = melyth.shown_changes.latest();
    let reached = match melyth.shown_changes.keys_since(hosted.read_through) {
        Some(changed) => hosted.screen.areas_reading(&changed),
        None => hosted.screen.every_shown_area_id(),
    };

    hosted.read_through = revision;

    if reached.is_empty() {
        return reached;
    }

    let active_tools = hosted.screen.active_tools_of_shown_editors();
    let compact_sidebar_points = hosted.screen.chrome().compact_sidebar_points;
    let shown = WindowBarShown { workspace: &hosted.workspace, compact_sidebar_points };

    for area_id in &reached {
        let Some(area) = hosted.screen.shown_area_mut(*area_id) else { continue };

        if area.region().family().belongs_to_window() {
            if area.is_reached_by(&melyth.shown_changes, area.read_revision) {
                let mut bar = WindowBarRefresh { melyth: &mut *melyth, facts: &hosted.facts, shown: &shown };

                part_host_of(area.part()).refresh_window_bar(area, &mut bar);
                area.read_revision = Some(revision);
            }
        } else {
            let key = (hosted.workspace.clone(), area.id);
            let active_tool = active_tools.get(&area.region().family()).map(String::as_str);
            let stale = area.is_reached_by(&melyth.shown_changes, area.read_revision);
            let first_read = !area.has_read;

            area.has_read = true;

            let mut refresh = AreaRefresh {
                melyth: &mut *melyth,
                hosts: &mut hosted.hosts,
                key: &key,
                revision,
                active_tool,
                stale,
                first_read,
            };

            if let RefreshEnd::ReadRevision = part_host_of(area.part()).refresh_values(area, &mut refresh) {
                area.read_revision = Some(revision);
            }
        }

        hosted.screen.note_area_read(*area_id);
    }

    reached
}

fn settle_screen(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas, reached: &mut BTreeSet<i64>) {
    let started = Instant::now();

    loop {
        let frame_areas = screen.every_shown_area().filter(|area| area.needs_paint()).map(|area| area.id);

        reached.extend(frame_areas);

        if reached.is_empty() {
            return;
        }

        screen.composed(atlas);

        let preparing = screen.every_shown_area().any(|area| area.part_work().is_preparing());

        if !preparing || started.elapsed() > SETTLE_DEADLINE {
            return;
        }

        std::thread::sleep(FRAME_INTERVAL);
    }
}

pub fn settle_area(window: &mut WindowTree, area: &mut ScreenArea, atlas: &mut GlyphAtlas) {
    let started = Instant::now();
    let mut items = Vec::new();

    loop {
        items.clear();
        area.append_items(window, &mut items, atlas);

        if !area.part_work().is_preparing() || started.elapsed() > SETTLE_DEADLINE {
            return;
        }

        std::thread::sleep(FRAME_INTERVAL);
    }
}
