use crate::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::{
    applied_pressed_in_chrome, viewport_chrome_snapshot, viewport_chrome_snapshot_in_view,
};
use crate::interface_region_content::property_apply::apply_property;
use melyth_interface::animation_editors::animation_popover::AnimationPopoverRegion;
use melyth_interface::animation_editors::animation_snapshot::{FrameRange, SnapshotRequest};
use melyth_interface::animation_editors::melyth_animation_editors_snapshot::animation_editors_snapshot;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::hosted_region::{choice_menu_of, operation_menu_of};
use melyth_interface::popup::popup_reply::{PopupId, StackReply};
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::screen::melyth_popup_hosted::{
    POPOVER_SAMPLE_COUNT, PickerRequest, icon_grid_cells, supply_hosted,
};
use melyth_interface::view_state::hosted_popover::{AnimationHost, HostedPopover, ViewportHost};
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;
use std::collections::BTreeMap;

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

pub fn hosted_popover_of(melyth: &mut MelythEngine, key: &HostedKey) -> Option<HostedPopover> {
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
        HostedKey::Splash => None,
    }
}

pub fn adopt_hosted_events(
    melyth: &mut MelythEngine,
    stack: &mut PopupStack,
    hosted: &mut BTreeMap<u32, HostedPopover>,
    atlas: &mut GlyphAtlas,
    answered: &mut StackReply,
) -> bool {
    let mut engine_changed = false;

    loop {
        let delivered = stack.take_hosted_events();
        if delivered.is_empty() {
            break;
        }

        let mut requests = Vec::new();

        for (id, _, events) in delivered {
            let Some(popover) = hosted.get_mut(&id.0) else { continue };

            engine_changed |= deliver_events(melyth, popover, id, events, &mut requests);
            supply_hosted(stack, id, popover, atlas);
        }

        for request in requests {
            let opened = match request {
                PickerRequest::Choices { owner, control_id, options, below } => {
                    stack.open_choice_menu(owner, &control_id, below, choice_menu_of(&options), atlas)
                }
                PickerRequest::Operations { owner, control_id, choices, below } => {
                    stack.open_choice_menu(owner, &control_id, below, operation_menu_of(&choices), atlas)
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

    engine_changed
}

fn deliver_events(
    melyth: &mut MelythEngine,
    popover: &mut HostedPopover,
    id: PopupId,
    events: Vec<RegionEvent>,
    requests: &mut Vec<PickerRequest>,
) -> bool {
    match popover {
        HostedPopover::Viewport(host) => deliver_viewport_events(melyth, host.as_mut(), id, events, requests),
        HostedPopover::Animation(host) => deliver_animation_events(melyth, host.as_mut(), id, events, requests),
    }
}

fn deliver_viewport_events(
    melyth: &mut MelythEngine,
    host: &mut ViewportHost,
    id: PopupId,
    events: Vec<RegionEvent>,
    requests: &mut Vec<PickerRequest>,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::RunOperator { operation } => {
                    changed |= applied_pressed_in_chrome(melyth, host.view, &operation);
                }
                RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                    changed |= apply_property(melyth, &path, &shown, gesture);
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below } => {
                    requests.push(PickerRequest::IconGrid {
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
    requests: &mut Vec<PickerRequest>,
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
                    requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
                }
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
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
