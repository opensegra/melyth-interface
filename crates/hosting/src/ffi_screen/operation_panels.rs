use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::editor_part::EditorPart;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::last_operation_facts;
use melyth_interface::viewport_chrome::melyth_viewport_operation_glue::insert_operation_specials;
use melyth_interface::viewport_chrome::setting_path::SettingOwner;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::applied_pressed_in_chrome;
use crate::part_hosts::part_host::AreaCommandRun;

fn operation_panels_of(engine: &dyn SnapshotReads) -> Option<ViewportPanelsSnapshot> {
    let mut panels = ViewportPanelsSnapshot::default();

    panels.last_operation = last_operation_facts(engine, &mut panels.values);
    panels.last_operation.as_ref()?;
    insert_operation_specials(&mut panels, engine);

    Some(panels)
}

pub fn claim_last_operation(
    melyth: &mut MelythEngine,
    screen: &InterfaceScreen,
    hosts: &mut ScreenHosts,
    workspace: &str,
) {
    let snapshot = melyth.engine.published_snapshot();
    let Some(marker) = snapshot.shown_operation().map(|shown| shown.marker) else {
        hosts.last_operation_owner = None;

        return;
    };

    if hosts.last_operation_owner.as_ref().is_some_and(|(owned, _)| *owned == marker) {
        return;
    }

    let owner = screen
        .hovered_area()
        .filter(|hovered| {
            screen.shown_area(*hovered).is_some_and(|area| area.region().family().hosts_operation_panel())
        })
        .or_else(|| screen.shown_areas().iter().find(|area| area.part() == EditorPart::Viewport).map(|area| area.id));

    hosts.last_operation_owner = owner.map(|area| (marker, (workspace.to_owned(), area)));
}

pub fn place_operation_panel(
    melyth: &mut MelythEngine,
    screen: &mut InterfaceScreen,
    hosts: &ScreenHosts,
    revision: u64,
) {
    let owner = hosts.last_operation_owner.as_ref().map(|(_, (_, area))| *area);

    for area in screen.every_shown_area_mut() {
        let hosted = owner == Some(area.id) && area.part() != EditorPart::Viewport && area.shows_operation_panel();

        if hosted && area.has_operation_panel_of(revision) {
            continue;
        }

        let panels = if hosted { operation_panels_of(&*melyth.engine.published_snapshot()) } else { None };

        area.adopt_operation_panel(panels, revision);
    }
}

fn adjusts_last_operation(operation: &PressedOperation) -> bool {
    match operation {
        PressedOperation::Setting(change) | PressedOperation::Chrome(ChromeCommand::ChangeSetting { change }) => {
            change.owner() == SettingOwner::Operation
        }
        _ => false,
    }
}

pub fn applied_operation_panel_press(
    area: &mut ScreenArea,
    run: &mut AreaCommandRun<'_>,
    operation: &PressedOperation,
) -> bool {
    if area.part() == EditorPart::Viewport || !adjusts_last_operation(operation) {
        return false;
    }

    run.outcome.engine_changed |= applied_pressed_in_chrome(run.melyth, None, operation);
    area.read_revision = None;

    true
}
