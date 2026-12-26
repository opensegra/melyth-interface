use crate::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use crate::ffi_editor_snapshots::melyth_asset_browser_snapshot::apply_asset_browser_command;
use crate::ffi_editor_snapshots::melyth_media_editors_snapshot::store_media_area_settings;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::brush_shelf_popover::applied_brush_shelf_pick;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::{
    applied_pressed_in_chrome, viewport_chrome_snapshot, viewport_chrome_snapshot_in_view,
};
use crate::interface_region_content::property_apply::apply_property;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_popover::AnimationPopoverRegion;
use melyth_interface::animation_editors::animation_snapshot::{FrameRange, SnapshotRequest};
use melyth_interface::animation_editors::melyth_animation_editors_snapshot::animation_editors_snapshot;
use melyth_interface::data_browsers::asset_detail_edits::AssetDetailEdit;
use melyth_interface::data_browsers::file_browser_commands::FileBrowserCommand;
use melyth_interface::data_browsers::file_browser_popovers::FileBrowserPopoverRegion;
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::{AssetBrowserOutcome, asset_popover_snapshot};
use melyth_interface::data_browsers::melyth_file_browser_snapshot::{
    FileBrowserOutcome, apply_file_browser_command, file_browser_snapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_area_settings::changed_area_row;
use melyth_interface::media_editors::media_popover_region::{MediaPopoverRegion, media_popover_shown};
use melyth_interface::named_panels::named_panel::NamedPanel;
use melyth_interface::named_panels::named_panel_reading::{named_panel_plan, named_panel_row_plan, named_panel_shown};
use melyth_interface::named_panels::named_panel_region::NamedPanelRegion;
use melyth_interface::named_panels::shelf_display::{SHELF_PREFERENCES, ShelfDisplayShown, shelf_display_pick};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::hosted_region::{choice_menu_of, operation_menu_of};
use melyth_interface::popup::popup_reply::{PopupId, StackReply};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::popup::viewport_shelf::viewport_shelf_content;
use melyth_interface::preferences_editor::preferences_values::{preference_value, rooted_preference_path};
use melyth_interface::region::playback_screen_rows::changed_screen_row;
use melyth_interface::screen::melyth_popup_hosted::{
    POPOVER_SAMPLE_COUNT, PickerRequest, icon_grid_cells, supply_hosted,
};
use melyth_interface::screen::melyth_screen_menus::reference_menu_popup_spec;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::view_state::hosted_popover::{
    AnimationHost, BrowserHost, HostedPopover, MediaHost, NamedPanelHost, ViewportHost,
};
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;
use std::collections::BTreeMap;

#[derive(Default)]
struct HostedAsks {
    requests: Vec<PickerRequest>,
    operations: Vec<PressedOperation>,
    preferences: Vec<PreferenceSet>,
}

#[derive(Default)]
pub struct HostedOutcome {
    pub engine_changed: bool,
    pub preferences: Vec<PreferenceSet>,
}

fn chrome_snapshot_of(melyth: &mut MelythEngine, view: Option<u32>) -> ViewportChromeSnapshot {
    view.and_then(|view| viewport_chrome_snapshot_in_view(melyth, view))
        .unwrap_or_else(|| viewport_chrome_snapshot(&*melyth.engine.published_snapshot()))
}

fn adopt_animation_snapshot(melyth: &mut MelythEngine, host: &mut AnimationHost) {
    let request = SnapshotRequest { frames: FrameRange { first: 0.0, last: 0.0 }, samples: POPOVER_SAMPLE_COUNT };
    let snapshot = animation_editors_snapshot(
        &*melyth.engine.published_snapshot(),
        host.popover.editor(),
        &host.area_key,
        request,
        None,
    );

    host.region.adopt(snapshot);
}

fn adopt_media_values(melyth: &mut MelythEngine, host: &mut MediaHost) {
    host.region.adopt(media_popover_shown(&*melyth.engine.published_snapshot(), host.popover, &host.area_key));
}

fn shelf_display_shown(melyth: &mut MelythEngine, hosts: &mut ScreenHosts, panel: NamedPanel) -> ShelfDisplayShown {
    if panel != NamedPanel::ShelfDisplay {
        return ShelfDisplayShown::default();
    }

    let view = viewport_shelf_content(&*melyth.engine.published_snapshot())
        .map(|content| hosts.shelf_view(&content.id, content.default_preview_size as f32).clone());
    let preferences = hosts
        .preferences_values
        .iter()
        .flat_map(|held| SHELF_PREFERENCES.map(|path| (path.to_owned(), preference_value(path, &held.values))))
        .collect();

    ShelfDisplayShown { view, preferences }
}

fn adopt_named_panel(melyth: &mut MelythEngine, hosts: &mut ScreenHosts, host: &mut NamedPanelHost) {
    let shelf = shelf_display_shown(melyth, hosts, host.panel);

    host.region.adopt(named_panel_shown(&*melyth.engine.published_snapshot(), host.panel, &host.place, &shelf));
}

fn adopt_browser_snapshot(melyth: &mut MelythEngine, entry: &mut ScreenEntry, host: &mut BrowserHost) {
    let key = (host.workspace.clone(), host.area);
    let snapshot = match host.region.popover().shows_assets() {
        true => asset_popover_snapshot(&*melyth.engine.published_snapshot(), entry.hosts.asset_browser(&key)),
        false => file_browser_snapshot(entry.hosts.file_browser(&key)),
    };

    host.region.adopt(snapshot);
}

pub fn hosted_popover_of(melyth: &mut MelythEngine, entry: &mut ScreenEntry, key: &HostedKey) -> Option<HostedPopover> {
    match key {
        HostedKey::Viewport { view, popup } => {
            let (view, mut region) = (*view, ViewportPopoverRegion::new(*popup));

            region.adopt(chrome_snapshot_of(melyth, view));

            Some(HostedPopover::Viewport(Box::new(ViewportHost { region, view })))
        }
        HostedKey::Animation { popover, area_key, search_focused } => {
            let popover = *popover;
            let mut host =
                AnimationHost { region: AnimationPopoverRegion::new(popover), popover, area_key: area_key.clone() };

            adopt_animation_snapshot(melyth, &mut host);

            if *search_focused {
                host.region.focus_search();
            }

            Some(HostedPopover::Animation(Box::new(host)))
        }
        HostedKey::Media { popover, area_key } => {
            let popover = *popover;
            let mut host = MediaHost { region: MediaPopoverRegion::new(popover), popover, area_key: area_key.clone() };

            adopt_media_values(melyth, &mut host);

            Some(HostedPopover::Media(Box::new(host)))
        }
        HostedKey::Browser { popover, workspace, area } => {
            let mut host = BrowserHost {
                region: FileBrowserPopoverRegion::new(*popover),
                workspace: workspace.clone(),
                area: *area,
            };

            adopt_browser_snapshot(melyth, entry, &mut host);

            Some(HostedPopover::Browser(Box::new(host)))
        }
        HostedKey::Panel { panel, place } => {
            let mut host =
                NamedPanelHost { region: NamedPanelRegion::new(*panel), panel: *panel, place: place.clone() };

            adopt_named_panel(melyth, &mut entry.hosts, &mut host);

            Some(HostedPopover::Panel(Box::new(host)))
        }
        HostedKey::Splash => None,
    }
}

pub fn refresh_hosted_popover(melyth: &mut MelythEngine, entry: &mut ScreenEntry, popover: &mut HostedPopover) {
    match popover {
        HostedPopover::Viewport(host) => host.region.adopt(chrome_snapshot_of(melyth, host.view)),
        HostedPopover::Animation(host) => adopt_animation_snapshot(melyth, host.as_mut()),
        HostedPopover::Media(host) => adopt_media_values(melyth, host.as_mut()),
        HostedPopover::Panel(host) => adopt_named_panel(melyth, &mut entry.hosts, host.as_mut()),
        HostedPopover::Browser(host) => adopt_browser_snapshot(melyth, entry, host.as_mut()),
    }
}

pub fn adopt_hosted_events(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    stack: &mut PopupStack,
    hosted: &mut BTreeMap<u32, HostedPopover>,
    atlas: &mut GlyphAtlas,
    answered: &mut StackReply,
) -> HostedOutcome {
    let mut outcome = HostedOutcome::default();

    loop {
        let delivered = stack.take_hosted_events();
        if delivered.is_empty() {
            break;
        }

        let mut asks = HostedAsks::default();

        for (id, _, events) in delivered {
            let Some(popover) = hosted.get_mut(&id.0) else { continue };

            outcome.engine_changed |= match popover {
                HostedPopover::Browser(host) => {
                    deliver_browser_events(melyth, entry, host.as_mut(), (id, events), &mut asks)
                }
                popover => deliver_events(melyth, &mut entry.hosts, popover, (id, events), &mut asks),
            };
            supply_hosted(stack, id, popover, atlas);
        }

        answered.operations.append(&mut asks.operations);
        outcome.preferences.append(&mut asks.preferences);

        for request in asks.requests {
            let opened = match request {
                PickerRequest::Choices { owner, control_id, options, below } => {
                    stack.open_choice_menu(owner, &control_id, below, choice_menu_of(&options), atlas)
                }
                PickerRequest::Operations { owner, control_id, choices, below } => {
                    stack.open_choice_menu(owner, &control_id, below, operation_menu_of(&choices), atlas)
                }
                PickerRequest::RecordedMenu { owner, control_id, menu, below } => {
                    let recorded = reference_menu_popup_spec(&menu, below, below, false).map(|spec| spec.content);
                    let Some(PopupContent::MenuList(rows)) = recorded else { continue };

                    stack.open_choice_menu(owner, &control_id, below, rows, atlas)
                }
                PickerRequest::Close { popup } => {
                    let closing = stack.close(popup);

                    answered.closed.extend(closing.closed.iter().copied());

                    closing
                }
                PickerRequest::IconGrid { owner, control_id, cells, chosen, below } => {
                    stack.open_icon_grid(owner, &control_id, below, cells, chosen, atlas)
                }
            };

            answered.opened.extend(opened.opened);
        }

        answered.redraw = true;
    }

    hosted.retain(|id, _| stack.popup(PopupId(*id)).is_some());
    answered.frame = stack.frame();

    outcome
}

fn deliver_events(
    melyth: &mut MelythEngine,
    hosts: &mut ScreenHosts,
    popover: &mut HostedPopover,
    (id, events): (PopupId, Vec<RegionEvent>),
    asks: &mut HostedAsks,
) -> bool {
    match popover {
        HostedPopover::Viewport(host) => deliver_viewport_events(melyth, host.as_mut(), id, events, asks),
        HostedPopover::Animation(host) => deliver_animation_events(melyth, host.as_mut(), id, events, asks),
        HostedPopover::Media(host) => deliver_media_events(melyth, host.as_mut(), (id, events), asks),
        HostedPopover::Panel(host) => deliver_panel_events(melyth, hosts, host.as_mut(), (id, events), asks),
        HostedPopover::Browser(_) => false,
    }
}

fn browser_takes(operation: &PressedOperation, shows_assets: bool) -> bool {
    let command = RegionCommand::RunOperator { operation: operation.clone() };

    FileBrowserCommand::of_region_command(&command).is_some()
        || (shows_assets && AssetDetailEdit::of_command(&command).is_some())
}

fn deliver_browser_events(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    host: &mut BrowserHost,
    (id, events): (PopupId, Vec<RegionEvent>),
    asks: &mut HostedAsks,
) -> bool {
    let key = (host.workspace.clone(), host.area);
    let shows_assets = host.region.popover().shows_assets();
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::OpenMenu { control_id, options, below } => {
                    asks.requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    asks.requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::RunOperator { operation } if !browser_takes(&operation, shows_assets) => {
                    asks.operations.push(operation);
                }
                command if shows_assets => {
                    let state = entry.hosts.asset_browser(&key);
                    let outcome = apply_asset_browser_command(&mut melyth.engine, state, &command);

                    changed |= matches!(outcome, AssetBrowserOutcome::Changed);
                }
                command => {
                    let outcome = apply_file_browser_command(entry.hosts.file_browser(&key), &command);

                    changed |= matches!(outcome, FileBrowserOutcome::Changed);
                }
            }
        }
    }

    if changed {
        if let Some(area) = entry.screen.area_mut(host.area) {
            area.read_revision = None;
        }

        entry.screen.ask_area(host.area);
        adopt_browser_snapshot(melyth, entry, host);
    }

    false
}

fn deliver_viewport_events(
    melyth: &mut MelythEngine,
    host: &mut ViewportHost,
    id: PopupId,
    events: Vec<RegionEvent>,
    asks: &mut HostedAsks,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::RunOperator { operation } => match operation {
                    PressedOperation::Chrome(_)
                    | PressedOperation::Setting(_)
                    | PressedOperation::AreaDrag(_)
                    | PressedOperation::RampStop { .. }
                    | PressedOperation::ListRow(_) => {
                        changed |= applied_pressed_in_chrome(melyth, host.view, &operation);
                    }
                    PressedOperation::Template { .. } if applied_pressed_in_chrome(melyth, host.view, &operation) => {
                        changed = true;
                    }
                    operation => asks.operations.push(operation),
                },
                RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                    changed |= apply_property(melyth, &path, &shown, gesture);
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    asks.requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    asks.requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below } => {
                    asks.requests.push(PickerRequest::IconGrid {
                        owner: id,
                        control_id,
                        cells: icon_grid_cells(&options, &pictures),
                        chosen,
                        below,
                    });
                }
                _ => {}
            }
        }
    }

    if changed {
        melyth.note_unpublished_change();
        host.region.adopt(chrome_snapshot_of(melyth, host.view));
    }

    changed
}

fn deliver_animation_events(
    melyth: &mut MelythEngine,
    host: &mut AnimationHost,
    id: PopupId,
    events: Vec<RegionEvent>,
    asks: &mut HostedAsks,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                    let edited = apply_animation_editors_property(
                        melyth,
                        host.popover.editor(),
                        &host.area_key,
                        &path,
                        (&shown, gesture),
                    );

                    changed |= edited.applied || !edited.changed_preferences.stored.is_empty();
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    asks.requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    asks.requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::RunOperator { operation } => asks.operations.push(operation),
                _ => {}
            }
        }
    }

    if changed {
        melyth.note_unpublished_change();
        adopt_animation_snapshot(melyth, host);
    }

    changed
}

fn applied_media_setting(
    melyth: &mut MelythEngine,
    host: &MediaHost,
    path: &str,
    (shown, gesture): (&ShownValue, Option<u64>),
) -> bool {
    match changed_area_row(&host.area_key, path, shown).or_else(|| changed_screen_row(path, shown)) {
        Some(changed) => store_media_area_settings(melyth, changed),
        None => apply_property(melyth, path, shown, gesture),
    }
}

fn applied_shelf_display(
    melyth: &mut MelythEngine,
    hosts: &mut ScreenHosts,
    path: &str,
    shown: ShownValue,
    asks: &mut HostedAsks,
) -> bool {
    if SHELF_PREFERENCES.contains(&path) {
        asks.preferences.push(PreferenceSet { area: 0, path: rooted_preference_path(path), value: shown });

        return false;
    }

    let view = shelf_display_shown(melyth, hosts, NamedPanel::ShelfDisplay).view;
    let Some(pick) = view.and_then(|view| shelf_display_pick(&view, path, &shown)) else { return false };

    applied_brush_shelf_pick(melyth, hosts, &pick);

    true
}

fn deliver_panel_events(
    melyth: &mut MelythEngine,
    hosts: &mut ScreenHosts,
    host: &mut NamedPanelHost,
    (id, events): (PopupId, Vec<RegionEvent>),
    asks: &mut HostedAsks,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            let plan = match command {
                RegionCommand::SetProperty { field: path, value: shown, .. }
                    if host.panel == NamedPanel::ShelfDisplay =>
                {
                    changed |= applied_shelf_display(melyth, hosts, &path, shown, asks);

                    None
                }
                RegionCommand::SetProperty { field: path, value: shown, .. } => {
                    if host.panel.asks_for_one_name() {
                        asks.requests.push(PickerRequest::Close { popup: id });
                    }

                    named_panel_plan(&*melyth.engine.published_snapshot(), host.panel, &host.place, &path, &shown)
                }
                RegionCommand::RunOperator { operation: PressedOperation::ListRow(row) } => {
                    named_panel_row_plan(&*melyth.engine.published_snapshot(), &row)
                }
                RegionCommand::RunOperator { operation } => {
                    let control_id = operation.control_id();

                    match (operation, host.region.control_rect(&control_id)) {
                        (PressedOperation::Menu { menu }, Some(below)) => {
                            asks.requests.push(PickerRequest::RecordedMenu { owner: id, control_id, menu, below });
                        }
                        (operation, _) => asks.operations.push(operation),
                    }

                    None
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    asks.requests.push(PickerRequest::Choices { owner: id, control_id, options, below });

                    None
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    asks.requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });

                    None
                }
                _ => None,
            };

            changed |= plan.is_some_and(|plan| melyth.engine.perform_press_plan(plan));
        }
    }

    if changed {
        melyth.note_unpublished_change();
        adopt_named_panel(melyth, hosts, host);
    }

    changed
}

fn deliver_media_events(
    melyth: &mut MelythEngine,
    host: &mut MediaHost,
    (id, events): (PopupId, Vec<RegionEvent>),
    asks: &mut HostedAsks,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                    changed |= applied_media_setting(melyth, host, &path, (&shown, gesture));
                }
                RegionCommand::RunOperator { operation } => asks.operations.push(operation),
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    asks.requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    asks.requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                _ => {}
            }
        }
    }

    if changed {
        melyth.note_unpublished_change();
        adopt_media_values(melyth, host);
    }

    changed
}
