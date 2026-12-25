use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::hit_path::region_event::CursorShape;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameVibrantDark, NSAppearanceNameVibrantLight, NSApplication,
    NSApplicationActivationPolicy, NSBackingStoreType, NSColor, NSColorSpace, NSCursor, NSPasteboard,
    NSPasteboardTypePNG, NSPasteboardTypeString, NSScreen, NSView, NSWindow, NSWindowOcclusionState, NSWindowStyleMask,
    NSWorkspace,
};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::detached_layer::DetachedLayer;
use objc2_foundation::{NSData, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CAMetalLayer};

use crate::host_error::HostError;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownTitleBar {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub transparent: bool,
    pub dark: bool,
}

pub fn system_reduces_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

pub fn write_pasteboard_text(text: &str) -> bool {
    let pasteboard = NSPasteboard::generalPasteboard();

    pasteboard.clearContents();

    pasteboard.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString })
}

pub fn write_pasteboard_png(encoded: &[u8]) -> bool {
    let pasteboard = NSPasteboard::generalPasteboard();

    pasteboard.clearContents();

    pasteboard.setData_forType(Some(&NSData::with_bytes(encoded)), unsafe { NSPasteboardTypePNG })
}

pub struct HostWindow {
    window: Retained<NSWindow>,
    root: Retained<CALayer>,
    layer: Retained<CAMetalLayer>,
    width_points: f32,
    height_points: f32,
    pixels_per_point: f32,
}

fn cursor_of(shape: CursorShape) -> Retained<NSCursor> {
    match shape {
        CursorShape::Arrow => NSCursor::arrowCursor(),
        CursorShape::Text => NSCursor::IBeamCursor(),
        CursorShape::HorizontalResize => NSCursor::columnResizeCursor(),
        CursorShape::VerticalResize => NSCursor::rowResizeCursor(),
        CursorShape::Hand => NSCursor::openHandCursor(),
    }
}

const LIGHT_TITLE_BAR_ABOVE_VALUE: f32 = 0.5;

fn shows_title_bar_in(window: &NSWindow, title_bar_colour: Rgba) {
    let background = NSColor::colorWithRed_green_blue_alpha(
        title_bar_colour.red.into(),
        title_bar_colour.green.into(),
        title_bar_colour.blue.into(),
        1.0,
    );
    let brightest_component = title_bar_colour.red.max(title_bar_colour.green).max(title_bar_colour.blue);
    let appearance_name = match brightest_component > LIGHT_TITLE_BAR_ABOVE_VALUE {
        true => unsafe { NSAppearanceNameVibrantLight },
        false => unsafe { NSAppearanceNameVibrantDark },
    };

    window.setBackgroundColor(Some(&background));
    window.setAppearance(NSAppearance::appearanceNamed(appearance_name).as_deref());
    window.setTitlebarAppearsTransparent(true);
}

fn fitted_content_points(
    main: MainThreadMarker,
    style: NSWindowStyleMask,
    width_points: f32,
    height_points: f32,
) -> (f32, f32) {
    let Some(screen) = NSScreen::mainScreen(main) else { return (width_points, height_points) };

    let room = NSWindow::contentRectForFrameRect_styleMask(screen.visibleFrame(), style, main).size;

    (width_points.min(room.width.floor() as f32), height_points.min(room.height.floor() as f32))
}

impl HostWindow {
    pub fn shows_cursor(&self, shape: CursorShape, hidden: bool) {
        cursor_of(shape).set();

        match hidden {
            true => NSCursor::hide(),
            false => NSCursor::unhide(),
        }
    }

    pub fn opened_in_background(
        title: &str,
        title_bar_colour: Rgba,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
    ) -> Result<Self, HostError> {
        let main = MainThreadMarker::new().ok_or(HostError::NotTheMainThread)?;
        let application = NSApplication::sharedApplication(main);

        application.setActivationPolicy(NSApplicationActivationPolicy::Regular);

        let style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable
            | NSWindowStyleMask::Resizable;
        let (width_points, height_points) = fitted_content_points(main, style, width_points, height_points);
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width_points.into(), height_points.into()));
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(main),
                frame,
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };

        window.setTitle(&NSString::from_str(title));
        shows_title_bar_in(&window, title_bar_colour);
        window.setAcceptsMouseMovedEvents(true);
        unsafe { window.setReleasedWhenClosed(false) };

        let view = NSView::initWithFrame(NSView::alloc(main), frame);
        let layer = CAMetalLayer::new();

        layer.setContentsScale(pixels_per_point.into());
        layer.setDrawableSize(NSSize::new(
            (width_points * pixels_per_point).into(),
            (height_points * pixels_per_point).into(),
        ));

        let root = CALayer::new();

        root.setContentsScale(pixels_per_point.into());
        layer.setOpaque(false);
        view.setLayer(Some(&root));
        view.setWantsLayer(true);
        window.setContentView(Some(&view));

        if windows_kept_behind() {
            window.orderBack(None);
        } else {
            window.center();
            window.makeKeyAndOrderFront(None);
            application.activate();
        }

        let shown = view.bounds().size;
        let width_points = shown.width as f32;
        let height_points = shown.height as f32;

        layer.setFrame(view.bounds());
        layer.setDrawableSize(NSSize::new(
            (width_points * pixels_per_point).into(),
            (height_points * pixels_per_point).into(),
        ));

        root.addSublayer(&layer);

        Ok(Self { window, root, layer, width_points, height_points, pixels_per_point })
    }

    pub fn shown_title_bar(&self) -> ShownTitleBar {
        let colour = self.window.backgroundColor();
        let colour = colour.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()).unwrap_or(colour);
        let dark = self
            .window
            .appearance()
            .is_some_and(|appearance| appearance.name().isEqualToString(unsafe { NSAppearanceNameVibrantDark }));

        ShownTitleBar {
            red: colour.redComponent() as f32,
            green: colour.greenComponent() as f32,
            blue: colour.blueComponent() as f32,
            transparent: self.window.titlebarAppearsTransparent(),
            dark,
        }
    }

    pub fn resized_to_its_view(&mut self) -> Option<(f32, f32)> {
        let view = self.window.contentView()?;
        let shown = view.bounds().size;
        let width_points = shown.width as f32;
        let height_points = shown.height as f32;

        if width_points == self.width_points && height_points == self.height_points {
            return None;
        }

        self.width_points = width_points;
        self.height_points = height_points;
        crate::layer_transaction::shown_at_once(|| {
            self.layer.setFrame(view.bounds());
            self.layer.setDrawableSize(NSSize::new(
                (width_points * self.pixels_per_point).into(),
                (height_points * self.pixels_per_point).into(),
            ));
        });

        Some((width_points, height_points))
    }

    pub fn place_layer_under_interface(&self, under: &DetachedLayer, frame: PointRect) {
        let flipped = NSRect::new(
            NSPoint::new(frame.x.into(), (self.height_points - frame.y - frame.height).into()),
            NSSize::new(frame.width.into(), frame.height.into()),
        );

        under.set_frame(flipped);
    }

    pub fn set_presents_with_transaction(&self, presents: bool) {
        self.layer.setPresentsWithTransaction(presents);
    }

    pub fn hide_interface(&self) {
        self.layer.setHidden(true);
    }

    pub fn layer_under_interface(&self, frame: PointRect) -> DetachedLayer {
        let under = DetachedLayer::sized(frame.width, frame.height, self.pixels_per_point);
        let flipped = NSRect::new(
            NSPoint::new(frame.x.into(), (self.height_points - frame.y - frame.height).into()),
            NSSize::new(frame.width.into(), frame.height.into()),
        );

        under.set_frame(flipped);
        self.root.insertSublayer_below(under.layer(), Some(&self.layer));

        under
    }

    pub fn point_in_view(&self, location: NSPoint, measured_in_window: bool) -> Option<RegionPoint> {
        let view = self.window.contentView()?;
        let in_window = if measured_in_window { location } else { self.window.convertPointFromScreen(location) };
        let inside = view.convertPoint_fromView(in_window, None);
        let bounds = view.bounds();

        Some(RegionPoint { x: inside.x as f32, y: (bounds.size.height - inside.y) as f32 })
    }

    pub fn on_screen(&self) -> bool {
        self.window.occlusionState().contains(NSWindowOcclusionState::Visible)
    }

    pub fn hosts_its_layer(&self) -> bool {
        let Some(view) = self.window.contentView() else {
            return false;
        };
        let Some(hosted) = view.layer() else {
            return false;
        };

        std::ptr::eq(Retained::as_ptr(&hosted).cast::<u8>(), Retained::as_ptr(&self.layer).cast::<u8>())
    }

    pub fn layer_pointer(&self) -> *mut std::ffi::c_void {
        Retained::as_ptr(&self.layer).cast_mut().cast()
    }

    pub fn view(&self) -> Option<Retained<NSView>> {
        self.window.contentView()
    }

    pub fn native_window(&self) -> &NSWindow {
        &self.window
    }

    pub fn number(&self) -> isize {
        self.window.windowNumber()
    }

    pub fn screen_origin(&self) -> NSPoint {
        self.window.frame().origin
    }

    pub fn size_points(&self) -> (f32, f32) {
        (self.width_points, self.height_points)
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }

    pub fn shown(&self) {
        self.window.orderFront(None);
    }

    pub fn raised(&self) {
        if !windows_kept_behind() {
            self.window.makeKeyAndOrderFront(None);
        }
    }

    pub fn toggle_full_screen(&self) {
        self.window.toggleFullScreen(None);
    }

    pub fn closed_by_hand(&self) -> bool {
        !self.window.isVisible()
    }

    pub fn closed(&self) {
        self.window.orderOut(None);
    }
}

static WINDOWS_KEPT_BEHIND: AtomicBool = AtomicBool::new(false);

pub fn keep_windows_behind() {
    WINDOWS_KEPT_BEHIND.store(true, Ordering::Relaxed);
}

fn windows_kept_behind() -> bool {
    WINDOWS_KEPT_BEHIND.load(Ordering::Relaxed) || std::env::var_os("MELYTH_HOST_IN_BACKGROUND").is_some()
}
