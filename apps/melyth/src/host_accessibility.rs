use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use melyth_interface::hit_path::hit_list::WidgetKind;
use melyth_interface::screen::accessible_controls::{AccessibleControl, AccessibleRole};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey, NSAccessibilityAnnouncementRequestedNotification,
    NSAccessibilityButtonRole, NSAccessibilityCheckBoxRole, NSAccessibilityColorWellRole, NSAccessibilityElement,
    NSAccessibilityGroupRole, NSAccessibilityImageRole, NSAccessibilityIncrementorRole,
    NSAccessibilityNotificationName, NSAccessibilityPopUpButtonRole, NSAccessibilityRadioButtonRole,
    NSAccessibilityRole, NSAccessibilitySliderRole, NSAccessibilityTextFieldRole, NSView, NSWindow, NSWorkspace,
};
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString};

use crate::host_window::HostWindow;

thread_local! {
    static PRESSED_POINTS: RefCell<Vec<RegionPoint>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C-unwind" {
    fn NSAccessibilityPostNotificationWithUserInfo(
        element: &NSWindow,
        notification: &NSAccessibilityNotificationName,
        user_info: Option<&NSDictionary<NSString, NSString>>,
    );
}

define_class!(
    #[unsafe(super(NSAccessibilityElement))]
    #[name = "MelythControlElement"]
    #[ivars = Cell<Option<RegionPoint>>]
    pub struct HostControlElement;

    impl HostControlElement {
        #[unsafe(method(accessibilityPerformPress))]
        fn __performs_press(&self) -> bool {
            noted_press(self.ivars().get())
        }
    }
);

impl HostControlElement {
    fn new() -> Retained<Self> {
        let element = Self::alloc().set_ivars(Cell::new(None));

        unsafe { msg_send![super(element), init] }
    }
}

fn noted_press(point: Option<RegionPoint>) -> bool {
    let Some(point) = point else { return false };

    PRESSED_POINTS.with_borrow_mut(|pressed| pressed.push(point));

    true
}

pub fn pressed_points() -> Vec<RegionPoint> {
    PRESSED_POINTS.with_borrow_mut(std::mem::take)
}

pub fn assistive_reader_runs() -> bool {
    let workspace = NSWorkspace::sharedWorkspace();

    workspace.isVoiceOverEnabled() || workspace.isSwitchControlEnabled()
}

fn role_of(role: AccessibleRole) -> &'static NSAccessibilityRole {
    let kind = match role {
        AccessibleRole::Viewport => return unsafe { NSAccessibilityImageRole },
        AccessibleRole::Control(kind) => kind,
    };

    unsafe {
        match kind {
            WidgetKind::Button | WidgetKind::PanelHeader => NSAccessibilityButtonRole,
            WidgetKind::Toggle => NSAccessibilityCheckBoxRole,
            WidgetKind::ChoiceOption | WidgetKind::Tab => NSAccessibilityRadioButtonRole,
            WidgetKind::Number => NSAccessibilityIncrementorRole,
            WidgetKind::Slider => NSAccessibilitySliderRole,
            WidgetKind::TextField => NSAccessibilityTextFieldRole,
            WidgetKind::Menu => NSAccessibilityPopUpButtonRole,
            WidgetKind::Colour => NSAccessibilityColorWellRole,
            WidgetKind::ScrollBar => NSAccessibilityGroupRole,
        }
    }
}

fn press_point_of(control: &AccessibleControl) -> Option<RegionPoint> {
    let rect = control.rect;
    let presses = control.enabled && control.role != AccessibleRole::Viewport;

    presses.then(|| RegionPoint { x: rect.x + rect.width / 2.0, y: rect.y + rect.height / 2.0 })
}

fn frame_in_view(rect: PointRect, view_height: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(rect.x.into(), view_height - f64::from(rect.y) - f64::from(rect.height)),
        NSSize::new(rect.width.into(), rect.height.into()),
    )
}

fn described(element: &HostControlElement, control: &AccessibleControl, view: &NSView) {
    let shown = control.shown.as_deref().map(NSString::from_str);
    let shown: Option<&AnyObject> = shown.as_deref().map(|text| text.as_ref());
    let help = control.help.as_deref().map(NSString::from_str);

    element.ivars().set(press_point_of(control));
    element.setAccessibilityRole(Some(role_of(control.role)));
    element.setAccessibilityLabel(Some(&NSString::from_str(&control.label)));
    element.setAccessibilityHelp(help.as_deref());
    element.setAccessibilityIdentifier(Some(&NSString::from_str(&control.key)));
    element.setAccessibilityEnabled(control.enabled);
    unsafe { element.setAccessibilityValue(shown) };
    unsafe { element.setAccessibilityParent(Some(view.as_ref())) };
    element.setAccessibilityFrameInParentSpace(frame_in_view(control.rect, view.bounds().size.height));
}

#[derive(Default)]
pub struct HostAccessibility {
    elements: HashMap<String, Retained<HostControlElement>>,
    controls: Vec<AccessibleControl>,
}

impl HostAccessibility {
    pub fn is_empty(&self) -> bool {
        self.controls.is_empty()
    }

    pub fn shows(&mut self, window: &HostWindow, controls: Vec<AccessibleControl>) {
        if controls == self.controls {
            return;
        }

        let Some(view) = window.view() else { return };

        let mut earlier = std::mem::take(&mut self.elements);
        let mut children: Vec<Retained<AnyObject>> = Vec::with_capacity(controls.len());

        for control in &controls {
            let element = earlier.remove(&control.key).unwrap_or_else(HostControlElement::new);

            described(&element, control, &view);
            children.push(element.clone().into());
            self.elements.insert(control.key.clone(), element);
        }

        view.setAccessibilityElement(true);
        view.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
        unsafe { view.setAccessibilityChildren(Some(&NSArray::from_retained_slice(&children))) };
        self.controls = controls;
    }

    pub fn announces(&self, window: &HostWindow, said: &str) {
        let said = NSString::from_str(said);

        unsafe {
            let facts = NSDictionary::from_slices(&[NSAccessibilityAnnouncementKey], &[&*said]);

            NSAccessibilityPostNotificationWithUserInfo(
                window.native_window(),
                NSAccessibilityAnnouncementRequestedNotification,
                Some(&facts),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save_button(enabled: bool) -> AccessibleControl {
        AccessibleControl {
            key: "3.file.save".to_owned(),
            role: AccessibleRole::Control(WidgetKind::Button),
            label: "Save the file".to_owned(),
            help: None,
            shown: None,
            enabled,
            rect: PointRect::new(10.0, 20.0, 80.0, 30.0),
        }
    }

    #[test]
    fn a_control_near_the_top_of_the_window_is_near_the_top_of_its_unflipped_view() {
        let frame = frame_in_view(PointRect::new(10.0, 20.0, 80.0, 30.0), 600.0);

        assert_eq!(frame, NSRect::new(NSPoint::new(10.0, 550.0), NSSize::new(80.0, 30.0)));
    }

    #[test]
    fn a_press_lands_in_the_middle_of_an_enabled_control_only() {
        assert_eq!(press_point_of(&save_button(true)), Some(RegionPoint { x: 50.0, y: 35.0 }));
        assert_eq!(press_point_of(&save_button(false)), None);

        let scene = AccessibleControl::of_viewport(1, PointRect::new(0.0, 0.0, 400.0, 300.0), "Cube");

        assert_eq!(press_point_of(&scene), None);
    }

    #[test]
    fn a_noted_press_is_handed_over_once() {
        assert!(!noted_press(None));
        assert!(noted_press(Some(RegionPoint { x: 1.0, y: 2.0 })));

        assert_eq!(pressed_points(), vec![RegionPoint { x: 1.0, y: 2.0 }]);
        assert!(pressed_points().is_empty());
    }
}
