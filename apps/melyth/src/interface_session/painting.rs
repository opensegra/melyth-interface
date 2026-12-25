use super::*;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::screen::paint_group::{POPUPS_GROUP, PaintGroup};
use melyth_interface_draw::draw_list::DrawItem;

const SEE_THROUGH_BACKGROUND: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

impl InterfaceSession {
    pub fn composed_items(&mut self) -> usize {
        self.entry.screen.composed(&mut self.atlas).map_or(0, |list| list.items.len())
    }

    pub(super) fn composed_with_popups(&mut self) -> Option<DrawList> {
        let over = self.popups.frame().and_then(|frame| {
            let drawn = self.popups.composed(&mut self.atlas)?.clone();

            Some((frame, drawn))
        });
        let list = self.entry.screen.composed(&mut self.atlas)?;
        let Some((frame, drawn)) = over else { return Some(list.clone()) };

        let mut items = list.items.clone();

        items.extend(drawn.items.iter().map(|drawn| drawn.moved_by(RegionPoint { x: frame.x, y: frame.y })));

        Some(DrawList { background: list.background, items })
    }

    pub fn painted_shot(&mut self) -> Result<(Vec<u8>, u32, u32), HostError> {
        let bounds = self.entry.screen.bounds();
        let Some(list) = self.composed_with_popups() else {
            return Err(HostError::NoPainter);
        };

        let (mut surface, _layer) = offscreen_surface_with_alpha(bounds.width, bounds.height, self.pixels_per_point)?;
        let packed = packed_icon_atlas(&self.supplied_icons.names, self.pixels_per_point)?;
        let atlas = packed.atlas;

        surface.set_icon_atlas(&atlas.rgba, atlas.width_pixels, atlas.height_pixels, atlas.cells)?;

        let (interface, width_pixels, height_pixels) = surface.painted_rgba(&list).ok_or(HostError::NoPainter)?;
        let viewports = self.rendered_viewport_pixels();
        let composed = composed_shot(&interface, (width_pixels, height_pixels), self.pixels_per_point, &viewports);

        Ok((composed, width_pixels, height_pixels))
    }

    fn painted_retained(&mut self, background: Rgba) -> Result<bool, HostError> {
        let mut paint = self.entry.screen.painted_groups(&mut self.atlas);
        let popups_changed = self.popups.needs_paint() || self.popups_drawn_over;
        let over = self.popups.frame().and_then(|frame| {
            let drawn = self.popups.composed(&mut self.atlas)?;
            let items: Vec<DrawItem> =
                drawn.items.iter().map(|drawn| drawn.moved_by(RegionPoint { x: frame.x, y: frame.y })).collect();

            Some(PaintGroup { id: POPUPS_GROUP, bounds: frame, items })
        });

        self.popups_drawn_over = over.is_some();

        match over {
            Some(group) if popups_changed => paint.push(group),
            Some(group) => paint.keep(group.id),
            None => {}
        }

        let mut wanted = BTreeSet::new();

        for group in &paint.changed {
            wanted.extend(group.items.iter().filter_map(|drawn| match drawn {
                DrawItem::Icon(mark) => Some(mark.icon.clone()),
                _ => None,
            }));
        }

        supply_icons(&mut self.entry.surface, &mut self.supplied_icons, wanted, self.pixels_per_point)?;

        let presented = self.entry.surface.paint_retained(&paint, background);

        self.popups.note_painted();
        self.entry.screen.note_painted();

        Ok(presented)
    }

    pub fn note_painted(&mut self) {
        self.entry.screen.note_painted();
    }

    pub fn show_again(&mut self) {
        self.entry.surface.show_again();
    }

    pub fn owes_presentation(&self) -> bool {
        self.entry.surface.owes_presentation()
    }

    pub(super) fn repaint_every_region(&mut self) {
        for area in self.entry.screen.every_shown_area_mut() {
            area.region_mut().forget_painting();
        }
    }

    pub(super) fn repaint_text_editing_region(&mut self) {
        let Some(area_id) = self.entry.screen.text_editing_area() else { return };
        let Some(area) = self.entry.screen.area_mut(area_id) else { return };

        area.region_mut().forget_painting();
    }

    pub fn painted(&mut self) -> Result<bool, HostError> {
        self.painted_over(SEE_THROUGH_BACKGROUND)
    }

    pub(super) fn painted_over(&mut self, background: Rgba) -> Result<bool, HostError> {
        if !self.entry.surface.paints_retained() {
            return Err(HostError::NoPainter);
        }

        self.painted_retained(background)
    }
}
