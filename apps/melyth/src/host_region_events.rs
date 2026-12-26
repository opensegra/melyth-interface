use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface_draw::point_rect::RegionPoint;
use objc2_app_kit::{NSEvent, NSEventType};

use crate::host_events::{ScrollDirection, moved, pressed, released, scrolled};
use crate::host_keys::{key_events, key_name, media_key_events};

pub fn key_of(event: &NSEvent) -> Option<String> {
    let unmodified = event.charactersIgnoringModifiers().unwrap_or_default().to_string();

    key_name(event.keyCode(), &unmodified)
}

pub fn region_events_at(event: &NSEvent, point: Option<RegionPoint>) -> Vec<RegionEvent> {
    let flags = event.modifierFlags().bits();

    if event.r#type() == NSEventType::KeyDown {
        let unmodified = event.charactersIgnoringModifiers().unwrap_or_default().to_string();
        let typed = event.characters().unwrap_or_default().to_string();

        return key_events(event.keyCode(), flags, &unmodified, &typed);
    }
    if event.r#type() == NSEventType::SystemDefined {
        return media_key_events(event.subtype().0, event.data1());
    }

    let Some(point) = point else { return Vec::new() };

    let pointed = match event.r#type() {
        NSEventType::MouseMoved
        | NSEventType::LeftMouseDragged
        | NSEventType::RightMouseDragged
        | NSEventType::OtherMouseDragged => Some(moved(point, flags)),
        NSEventType::LeftMouseDown | NSEventType::RightMouseDown | NSEventType::OtherMouseDown => {
            let clicks = event.clickCount().clamp(1, u8::MAX.into()) as u8;

            Some(pressed(point, event.buttonNumber(), flags, clicks))
        }
        NSEventType::LeftMouseUp | NSEventType::RightMouseUp | NSEventType::OtherMouseUp => {
            Some(released(point, event.buttonNumber(), flags))
        }
        NSEventType::ScrollWheel => Some(scrolled(
            point,
            event.scrollingDeltaX() as f32,
            event.scrollingDeltaY() as f32,
            flags,
            &ScrollDirection {
                precise: event.hasPreciseScrollingDeltas(),
                inverted: event.isDirectionInvertedFromDevice(),
            },
        )),
        NSEventType::Magnify => Some(RegionEvent::Magnified { point, scale_delta: event.magnification() as f32 }),
        _ => None,
    };

    pointed.into_iter().collect()
}
