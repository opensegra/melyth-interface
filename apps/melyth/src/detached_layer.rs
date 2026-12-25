use std::ffi::c_void;

use objc2::rc::Retained;
use objc2_quartz_core::CAMetalLayer;

pub struct DetachedLayer {
    layer: Retained<CAMetalLayer>,
}

impl DetachedLayer {
    pub fn sized(width_points: f32, height_points: f32, pixels_per_point: f32) -> Self {
        let layer = CAMetalLayer::new();

        layer.setContentsScale(pixels_per_point.into());
        layer.setDrawableSize(objc2_foundation::NSSize {
            width: (width_points * pixels_per_point).into(),
            height: (height_points * pixels_per_point).into(),
        });

        Self { layer }
    }

    pub fn layer(&self) -> &CAMetalLayer {
        &self.layer
    }

    pub fn set_frame(&self, frame: objc2_foundation::NSRect) {
        self.layer.setFrame(frame);
    }

    pub fn set_presents_with_transaction(&self, presents: bool) {
        self.layer.setPresentsWithTransaction(presents);
    }

    pub fn set_hidden(&self, hidden: bool) {
        self.layer.setHidden(hidden);
    }

    pub fn pointer(&self) -> *mut c_void {
        Retained::as_ptr(&self.layer).cast_mut().cast()
    }

    pub fn drawn_surface(&self, instance: &wgpu::Instance) -> Option<wgpu::Surface<'static>> {
        let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(self.pointer());

        unsafe { instance.create_surface_unsafe(target) }.ok()
    }
}
