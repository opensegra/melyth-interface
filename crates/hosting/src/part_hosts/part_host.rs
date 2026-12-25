use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionReply};
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::draw_list_translation::command_in_screen;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::PointRect;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_region_content::property_apply::apply_property;
use melyth_engine_session::picture_source::PictureSource;
use melyth_interface::screen::screen_command_outcome::CommandOutcome;
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};
use melyth_interface::view_state::window_facts::WindowFacts;

pub struct WindowBarShown<'workspace> {
    pub workspace: &'workspace str,
    pub compact_sidebar_points: f32,
}

pub struct WindowBarRefresh<'run> {
    pub melyth: &'run mut MelythEngine,
    pub facts: &'run WindowFacts,
    pub shown: &'run WindowBarShown<'run>,
}

pub struct AreaRefresh<'run> {
    pub melyth: &'run mut MelythEngine,
    pub hosts: &'run mut ScreenHosts,
    pub key: &'run AreaKey,
    pub revision: u64,
    pub active_tool: Option<&'run str>,
    pub stale: bool,
    pub first_read: bool,
}

pub enum RefreshEnd {
    ReadRevision,
    LeftUnread,
}

pub struct AreaCommandRun<'run> {
    pub melyth: &'run mut MelythEngine,
    pub hosts: &'run mut ScreenHosts,
    pub key: &'run AreaKey,
    pub outcome: &'run mut CommandOutcome,
}

pub struct PropertySet<'run> {
    pub path: &'run str,
    pub value: &'run ShownValue,
    pub gesture: Option<u64>,
}

pub struct OperatorPress<'run> {
    pub operation: &'run PressedOperation,
    pub bound_view: Option<u32>,
    pub area_id: i64,
    pub family: AreaFamily,
    pub content: PointRect,
}

impl OperatorPress<'_> {
    pub fn forwarded(&self, reply: RegionReply) -> Vec<AreaCommand> {
        reply
            .commands
            .into_iter()
            .map(|command| AreaCommand {
                area: self.area_id,
                family: self.family,
                command: command_in_screen(command, self.content),
            })
            .collect()
    }
}

pub struct PictureRun<'run> {
    pub melyth: &'run mut MelythEngine,
    pub surface: &'run mut RetainedWindow,
    pub hosts: &'run ScreenHosts,
    pub key: &'run AreaKey,
    pub wanted: &'run mut Vec<(PictureId, PictureSource)>,
}

pub trait PartHost: Sync {
    fn refresh_window_bar(&self, _area: &mut ScreenArea, _bar: &mut WindowBarRefresh<'_>) {}

    fn refresh_values(&self, _area: &mut ScreenArea, _refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        RefreshEnd::ReadRevision
    }

    fn popup_spec(
        &self,
        _engine: &EngineSnapshot,
        _area: &ScreenArea,
        _popup: &PopupIdentity,
        _anchor: PointRect,
        _bounds: PointRect,
    ) -> Option<PopupSpec> {
        None
    }

    fn applied_area_command(
        &self,
        _area: &mut ScreenArea,
        _run: &mut AreaCommandRun<'_>,
        _command: &RegionCommand,
    ) -> bool {
        false
    }

    fn set_property(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        applied_property(run, property)
    }

    fn run_operator(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        left_to_app_operator(run, press)
    }

    fn want_pictures(&self, _area: &ScreenArea, _pictures: &mut PictureRun<'_>) {}
}

pub fn applied_property(run: &mut AreaCommandRun<'_>, property: &PropertySet<'_>) -> Vec<AreaCommand> {
    run.outcome.engine_changed |= apply_property(run.melyth, property.path, property.value, property.gesture);

    Vec::new()
}

pub fn left_to_app_operator(run: &mut AreaCommandRun<'_>, press: &OperatorPress<'_>) -> Vec<AreaCommand> {
    run.outcome.operator = Some((press.operation.clone(), press.area_id));

    Vec::new()
}

pub fn left_to_app(command: &RegionCommand, area_id: i64, outcome: &mut CommandOutcome) {
    if let Some(operation) = command.run_operation() {
        outcome.operator = Some((operation.clone(), area_id));
    }
}
