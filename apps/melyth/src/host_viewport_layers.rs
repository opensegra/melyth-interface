use melyth_interface_draw::point_rect::PointRect;
use melyth_render::renderer_core_viewport_new::gpu::GpuContext;
use melyth_render::renderer_core_viewport_new::window_surface::WindowSurface;

use crate::detached_layer::DetachedLayer;
use crate::host_window::HostWindow;
use crate::interface_session::InterfaceSession;
use crate::layer_transaction::shown_at_once;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_render::renderer_core_viewport_new::gpu::Gpu;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct LayerChanges {
    pub moved: u64,
    pub hidden: u64,
    pub shown_again: u64,
    pub bound: u64,
}

pub struct ViewportLayers {
    placed: Store<PlacedViewportLayer>,
    pixels_per_point: f32,
    changes: LayerChanges,
}

struct PlacedViewportLayer {
    workspace: String,
    area_id: i64,
    content: PointRect,
    shown: bool,
    layer: DetachedLayer,
}

fn pixels_of(points: f32, pixels_per_point: f32) -> u32 {
    (points * pixels_per_point).max(1.0) as u32
}

fn rebound(session: &mut InterfaceSession, context: &GpuContext, placed: &PlacedViewportLayer, pixels_per_point: f32) {
    let Some((viewport, gpu)) = ViewportLayers::placed_surface(context, placed, pixels_per_point) else {
        return;
    };

    session.bind_viewport(placed.area_id, viewport, gpu);
}

impl ViewportLayers {
    pub fn none(pixels_per_point: f32) -> Self {
        Self { placed: Default::default(), pixels_per_point, changes: LayerChanges::default() }
    }

    pub fn changes(&self) -> LayerChanges {
        self.changes
    }

    pub fn forget_changes(&mut self) {
        self.changes = LayerChanges::default();
    }

    pub fn set_presents_with_transaction(&self, presents: bool) {
        for placed in self.placed.iter() {
            placed.layer.set_presents_with_transaction(presents);
        }
    }

    pub fn areas(&self) -> Vec<(i64, PointRect)> {
        self.placed.iter().filter(|placed| placed.shown).map(|placed| (placed.area_id, placed.content)).collect()
    }

    pub fn synced(&mut self, window: &HostWindow, session: &mut InterfaceSession, context: &GpuContext) -> Vec<i64> {
        shown_at_once(|| self.laid_out(window, session, context))
    }

    fn laid_out(&mut self, window: &HostWindow, session: &mut InterfaceSession, context: &GpuContext) -> Vec<i64> {
        let Some(workspace) = session.shown_workspace() else {
            return Vec::new();
        };

        let shown = session.viewport_areas();
        let mut changed = Vec::new();

        for placed in &mut self.placed {
            if placed.workspace == workspace && shown.iter().any(|(area_id, _)| *area_id == placed.area_id) {
                continue;
            }
            if placed.shown {
                placed.shown = false;
                placed.layer.set_hidden(true);
                self.changes.hidden += 1;
            }
        }

        for (area_id, content) in shown {
            let bound = session.viewport_bound(area_id);

            if let Some(placed) = self.placed.by_id_mut((workspace.to_owned(), area_id)) {
                if placed.shown && placed.content == content && bound {
                    continue;
                }

                if !placed.shown {
                    placed.layer.set_hidden(false);
                    self.changes.shown_again += 1;
                }

                placed.shown = true;
                placed.content = content;
                self.changes.moved += 1;
                window.place_layer_under_interface(&placed.layer, content);

                if bound {
                    session.resize_viewport(
                        area_id,
                        pixels_of(content.width, self.pixels_per_point),
                        pixels_of(content.height, self.pixels_per_point),
                    );
                } else {
                    rebound(session, context, placed, self.pixels_per_point);
                }

                changed.push(area_id);

                continue;
            }

            if self.bound(window, session, context, (&workspace, area_id), content) {
                changed.push(area_id);
            }
        }

        changed
    }

    fn placed_surface(
        context: &GpuContext,
        placed: &PlacedViewportLayer,
        pixels_per_point: f32,
    ) -> Option<(WindowSurface, Gpu)> {
        let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(placed.layer.pointer());
        let drawn = unsafe { context.instance.create_surface_unsafe(target) }.ok()?;

        WindowSurface::new(
            drawn,
            pixels_of(placed.content.width, pixels_per_point),
            pixels_of(placed.content.height, pixels_per_point),
        )
    }

    fn bound(
        &mut self,
        window: &HostWindow,
        session: &mut InterfaceSession,
        context: &GpuContext,
        (workspace, area_id): (&str, i64),
        content: PointRect,
    ) -> bool {
        let layer = window.layer_under_interface(content);
        let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer.pointer());
        let Ok(drawn) = (unsafe { context.instance.create_surface_unsafe(target) }) else {
            return false;
        };
        let Some((viewport, gpu)) = WindowSurface::new(
            drawn,
            pixels_of(content.width, self.pixels_per_point),
            pixels_of(content.height, self.pixels_per_point),
        ) else {
            return false;
        };

        let bound = session.bind_viewport(area_id, viewport, gpu);

        self.changes.bound += 1;
        self.placed.push(PlacedViewportLayer { workspace: workspace.to_owned(), area_id, content, shown: true, layer });

        bound
    }
}

impl StoredBlock for PlacedViewportLayer {
    type Key = (String, i64);

    fn store_key(&self) -> (String, i64) {
        (self.workspace.clone(), self.area_id)
    }
}
