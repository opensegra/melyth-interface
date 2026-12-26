use crate::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use crate::ffi_editor_snapshots::melyth_media_editors_snapshot::store_media_area_settings;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::{
    applied_pressed_in_chrome, viewport_chrome_snapshot, viewport_chrome_snapshot_in_view,
};
use crate::interface_region_content::property_apply::apply_property;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_popover::AnimationPopoverRegion;
use melyth_interface::animation_editors::animation_snapshot::{FrameRange, SnapshotRequest};
use melyth_interface::animation_editors::melyth_animation_editors_snapshot::animation_editors_snapshot;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_area_settings::changed_area_row;
use melyth_interface::media_editors::media_popover_region::{MediaPopoverRegion, media_popover_shown};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::hosted_region::{choice_menu_of, operation_menu_of};
use melyth_interface::popup::popup_reply::{PopupId, StackReply};
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::region::playback_screen_rows::changed_screen_row;
use melyth_interface::screen::melyth_popup_hosted::{
    POPOVER_SAMPLE_COUNT, PickerRequest, icon_grid_cells, supply_hosted,
};
use melyth_interface::view_state::hosted_popover::{AnimationHost, HostedPopover, MediaHost, ViewportHost};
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

fn adopt_media_values(melyth: &mut MelythEngine, host: &mut MediaHost) {
    host.region.adopt(media_popover_shown(&*melyth.engine.published_snapshot(), host.popover, &host.area_key));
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
        HostedKey::Media { popover, area_key } => {
            let popover = *popover;
            let mut host = MediaHost { region: MediaPopoverRegion::new(popover), popover, area_key: area_key.clone() };

            adopt_media_values(melyth, &mut host);

            Some(HostedPopover::Media(Box::new(host)))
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

            engine_changed |= deliver_events(melyth, popover, (id, events), &mut requests, &mut answered.operations);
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
    (id, events): (PopupId, Vec<RegionEvent>),
    requests: &mut Vec<PickerRequest>,
    operations: &mut Vec<PressedOperation>,
) -> bool {
    match popover {
        HostedPopover::Viewport(host) => deliver_viewport_events(melyth, host.as_mut(), id, events, requests),
        HostedPopover::Animation(host) => deliver_animation_events(melyth, host.as_mut(), id, events, requests),
        HostedPopover::Media(host) => deliver_media_events(melyth, host.as_mut(), (id, events), requests, operations),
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

fn deliver_media_events(
    melyth: &mut MelythEngine,
    host: &mut MediaHost,
    (id, events): (PopupId, Vec<RegionEvent>),
    requests: &mut Vec<PickerRequest>,
    operations: &mut Vec<PressedOperation>,
) -> bool {
    let mut changed = false;

    for event in events {
        for command in host.region.respond(&event).commands {
            match command {
                RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                    changed |= applied_media_setting(melyth, host, &path, (&shown, gesture));
                }
                RegionCommand::RunOperator { operation } => operations.push(operation),
                RegionCommand::OpenOperationMenu { control_id, choices, below } => {
                    requests.push(PickerRequest::Operations { owner: id, control_id, choices, below });
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    requests.push(PickerRequest::Choices { owner: id, control_id, options, below });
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
