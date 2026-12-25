use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSApplicationTerminateReply, NSWindow, NSWindowDelegate};

thread_local! {
    static ASKS_FIRST: Cell<bool> = const { Cell::new(false) };
    static QUIT_ASKED: Cell<bool> = const { Cell::new(false) };
}

pub fn ask_before_quitting(asks: bool) {
    ASKS_FIRST.set(asks);
}

pub fn quit_was_asked() -> bool {
    QUIT_ASKED.replace(false)
}

fn may_close_now() -> bool {
    if !ASKS_FIRST.get() {
        return true;
    }

    QUIT_ASKED.set(true);

    false
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MelythQuitRequests"]
    pub struct HostQuitRequests;

    unsafe impl NSObjectProtocol for HostQuitRequests {}

    unsafe impl NSApplicationDelegate for HostQuitRequests {
        #[unsafe(method(applicationShouldTerminate:))]
        fn __should_terminate(&self, _sender: &NSApplication) -> NSApplicationTerminateReply {
            match may_close_now() {
                true => NSApplicationTerminateReply::TerminateNow,
                false => NSApplicationTerminateReply::TerminateCancel,
            }
        }
    }

    unsafe impl NSWindowDelegate for HostQuitRequests {
        #[unsafe(method(windowShouldClose:))]
        fn __should_close(&self, _sender: &NSWindow) -> bool {
            may_close_now()
        }
    }
);

impl HostQuitRequests {
    pub fn answering(application: &NSApplication, window: &NSWindow, main: MainThreadMarker) -> Retained<Self> {
        let requests: Retained<Self> = unsafe { msg_send![Self::alloc(main), init] };

        application.setDelegate(Some(ProtocolObject::from_ref(&*requests)));
        window.setDelegate(Some(ProtocolObject::from_ref(&*requests)));

        requests
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_with_nothing_to_lose_closes_at_once() {
        ask_before_quitting(false);

        assert!(may_close_now());
        assert!(!quit_was_asked());
    }

    #[test]
    fn a_session_with_unsaved_work_waits_and_is_asked_once() {
        ask_before_quitting(true);

        assert!(!may_close_now());
        assert!(quit_was_asked());
        assert!(!quit_was_asked());
    }
}
