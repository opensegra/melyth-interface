use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::drag_payload::DragPayload;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{DrawItem, DrawList};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::layout_colours::{editor_border, editor_outline};
use crate::screen::area_spacing::AREA_EDGE_REACH_POINTS;
use crate::screen::draw_list_translation::filled_box;
use crate::screen::screen_area::ScreenArea;
use crate::screen::screen_area_tree::{CORNER_REACH_POINTS, ScreenAreaTree, ScreenEditor, SplitLine, corner_zones_of};
use crate::screen::window_tree::WindowTree;
use melyth_foundation::data_block_store::Store;
use melyth_interface_draw::draw_list::RoundBox;
use melyth_interface_draw::draw_list::RoundedCorners;

pub const SPLIT_REACH_POINTS: f32 = AREA_EDGE_REACH_POINTS;
const SEE_THROUGH: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
const EDITOR_OUTLINE_POINTS: f32 = 1.0;
const DROP_ACCENT_RADIUS_POINTS: f32 = 2.0;
const DROP_ACCENT_FILL_ALPHA: f32 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct CarriedDrag {
    pub payload: DragPayload,
    pub from: PointRect,
    pub over: Option<PointRect>,
}

pub struct ScreenState {
    workspace_id: String,
    tree: ScreenAreaTree,
    maximized_from: Option<ScreenAreaTree>,
    uses_inspector: bool,
    placed_in: PointRect,
    pixels_per_point: f32,
    areas: Store<ScreenArea>,
    lines: Store<SplitLine>,
    composed: DrawList,
    composed_current: bool,
    painted: bool,
    carried: Option<CarriedDrag>,
    active_area: Option<i64>,
}

impl ScreenState {
    pub fn new(workspace_id: &str, tree: ScreenAreaTree, placed_in: PointRect, pixels_per_point: f32) -> Self {
        let mut screen = Self {
            workspace_id: workspace_id.to_owned(),
            tree,
            maximized_from: None,
            uses_inspector: false,
            placed_in,
            pixels_per_point,
            areas: Default::default(),
            lines: Default::default(),
            composed: DrawList { background: Some(SEE_THROUGH), items: Vec::new() },
            composed_current: false,
            painted: false,
            carried: None,
            active_area: None,
        };

        screen.place_areas();

        screen
    }

    pub fn tree(&self) -> &ScreenAreaTree {
        &self.tree
    }

    pub fn uses_inspector(&self) -> bool {
        self.uses_inspector
    }

    pub fn set_uses_inspector(&mut self, uses_inspector: bool) -> bool {
        if uses_inspector == self.uses_inspector {
            return false;
        }

        self.uses_inspector = uses_inspector;

        true
    }

    pub fn placed_in(&self) -> PointRect {
        self.placed_in
    }

    pub fn adopt_tree(&mut self, tree: ScreenAreaTree) -> bool {
        if tree == self.tree {
            return false;
        }

        self.tree = tree;
        self.place_areas();

        true
    }

    pub fn placed_editors(&self) -> Vec<(i64, ScreenEditor)> {
        let behind = self.maximized_from.iter().flat_map(ScreenAreaTree::editors);

        self.tree.editors().into_iter().chain(behind).collect()
    }

    pub fn is_maximized(&self) -> bool {
        self.maximized_from.is_some()
    }

    pub fn edit_tree(&mut self, edited: Option<ScreenAreaTree>) -> bool {
        let Some(tree) = edited else { return false };

        self.maximized_from = None;

        self.adopt_tree(tree)
    }

    pub fn toggle_maximized(&mut self, area_id: i64) -> bool {
        if let Some(previous) = self.maximized_from.take() {
            return self.adopt_tree(previous);
        }

        let Some(alone) = self.tree.only_area(area_id) else { return false };

        if alone == self.tree {
            return false;
        }

        self.maximized_from = Some(self.tree.clone());

        self.adopt_tree(alone)
    }

    pub fn show_editor_in_area(&mut self, area_id: i64, shown: &ScreenEditor) -> bool {
        if let Some(previous) = &mut self.maximized_from {
            previous.showing_editor(area_id, shown);
        }

        if !self.tree.showing_editor(area_id, shown) {
            return false;
        }

        self.place_areas();
        self.note_changed();

        true
    }

    pub fn set_fraction(&mut self, split_id: i64, fraction: f32) -> bool {
        if !self.tree.setting_fraction(split_id, fraction) {
            return false;
        }

        self.place_areas();

        true
    }

    pub fn place_in(&mut self, placed_in: PointRect, pixels_per_point: f32) -> bool {
        if (placed_in, pixels_per_point) == (self.placed_in, self.pixels_per_point) {
            return false;
        }

        self.placed_in = placed_in;
        self.pixels_per_point = pixels_per_point;
        self.place_areas();

        true
    }

    pub fn areas(&self) -> &Store<ScreenArea> {
        &self.areas
    }

    pub fn areas_mut(&mut self) -> &mut [ScreenArea] {
        &mut self.areas
    }

    pub fn area_mut(&mut self, id: i64) -> Option<&mut ScreenArea> {
        self.areas.by_id_mut(id)
    }

    pub fn area_at(&self, point: RegionPoint) -> Option<&ScreenArea> {
        self.areas.iter().find(|area| area.frame.contains(point))
    }

    pub fn corner_zone_at(&self, point: RegionPoint) -> Option<i64> {
        self.areas
            .iter()
            .rev()
            .find(|area| corner_zones_of(area.frame, CORNER_REACH_POINTS).iter().any(|zone| zone.contains(point)))
            .map(|area| area.id)
    }

    pub fn split_line_at(&self, point: RegionPoint) -> Option<SplitLine> {
        self.lines.iter().rev().find(|line| line.grab_rect(SPLIT_REACH_POINTS).contains(point)).copied()
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted || self.areas.iter().any(ScreenArea::needs_paint)
    }

    pub fn forget_painting(&mut self) {
        self.note_changed();

        for area in &mut self.areas {
            area.forget_painting();
        }
    }

    pub fn carry_drag(&mut self, payload: DragPayload, from: PointRect) {
        self.carried = Some(CarriedDrag { payload, from, over: None });
        self.note_changed();
    }

    pub fn carried_drag(&self) -> Option<&CarriedDrag> {
        self.carried.as_ref()
    }

    pub fn take_carried_drag(&mut self) -> Option<CarriedDrag> {
        let carried = self.carried.take();

        if carried.is_some() {
            self.note_changed();
        }

        carried
    }

    pub fn show_active_area(&mut self, area: Option<i64>) {
        if self.active_area != area {
            self.active_area = area;
            self.note_changed();
        }
    }

    pub fn carry_drag_over(&mut self, over: Option<PointRect>) -> bool {
        let Some(carried) = &mut self.carried else { return false };
        if carried.over == over {
            return false;
        }

        carried.over = over;
        self.note_changed();

        true
    }

    pub fn composed(&mut self, window: &mut WindowTree, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> &DrawList {
        if self.composed_current && !self.areas.iter().any(ScreenArea::needs_paint) {
            return &self.composed;
        }

        let mut items = std::mem::take(&mut self.composed.items);

        items.clear();
        items.extend(gap_items_of(&self.areas, self.active_area, theme));
        for area in &mut self.areas {
            area.append_items(window, &mut items, atlas);
        }

        if let Some(over) = self.carried.as_ref().and_then(|carried| carried.over) {
            items.push(drop_accent_of(over, theme));
        }

        self.composed.items = items;
        self.composed_current = true;

        &self.composed
    }

    pub fn overlay_items(&self, theme: &InterfaceTheme) -> Vec<DrawItem> {
        let mut items = gap_items_of(&self.areas, self.active_area, theme);

        if let Some(over) = self.carried.as_ref().and_then(|carried| carried.over) {
            items.push(drop_accent_of(over, theme));
        }

        items
    }

    pub fn step_region_blend(&mut self) -> bool {
        let mut blending = false;

        for area in &mut self.areas {
            blending |= area.step_region_blend();
        }

        if blending {
            self.note_changed();
        }

        blending
    }

    fn note_changed(&mut self) {
        self.composed_current = false;
        self.painted = false;
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
        for area in &mut self.areas {
            area.note_painted();
        }
    }

    fn place_areas(&mut self) {
        let screen = self.placed_in;
        let frames = self.tree.area_frames(screen, self.pixels_per_point);
        let mut kept = std::mem::take(&mut self.areas).into_vec();
        let pixels_per_point = self.pixels_per_point;
        let workspace_id = self.workspace_id.clone();

        self.lines = self.tree.split_lines(screen, self.pixels_per_point).into();
        self.areas = frames
            .iter()
            .map(|placed| match kept.iter().position(|area| area.matches(placed)) {
                Some(index) => {
                    let mut area = kept.swap_remove(index);

                    area.adopt_frame(placed, pixels_per_point);

                    area
                }
                None => ScreenArea::new(placed, pixels_per_point, &workspace_id),
            })
            .collect();
        self.note_changed();
    }
}

fn outline_of(area: &ScreenArea, active_area: Option<i64>) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        outline: editor_outline(active_area == Some(area.id)),
        ..filled_box(area.frame.inset(-EDITOR_OUTLINE_POINTS), SEE_THROUGH)
    })
}

pub fn gap_items_of(areas: &[ScreenArea], active_area: Option<i64>, theme: &InterfaceTheme) -> Vec<DrawItem> {
    let mut items = Vec::new();

    for area in areas {
        let (outer, frame) = (area.outer, area.frame);
        let strips = [
            PointRect::new(outer.x, outer.y, outer.width, frame.y - outer.y),
            PointRect::new(outer.x, frame.max_y(), outer.width, outer.max_y() - frame.max_y()),
            PointRect::new(outer.x, frame.y, frame.x - outer.x, frame.height),
            PointRect::new(frame.max_x(), frame.y, outer.max_x() - frame.max_x(), frame.height),
        ];

        items.extend(
            strips
                .into_iter()
                .filter(|strip| strip.width > 0.0 && strip.height > 0.0)
                .map(|strip| DrawItem::RoundBox(filled_box(strip, editor_border()))),
        );

        if !area.region().draws_scene_view() {
            items.push(DrawItem::RoundBox(filled_box(frame, theme.region_background)));
        }

        items.push(outline_of(area, active_area));
    }

    items
}

fn drop_accent_of(over: PointRect, theme: &InterfaceTheme) -> DrawItem {
    let accent = theme.regular.inner_selected;
    let fill = Rgba::new(accent.red, accent.green, accent.blue, DROP_ACCENT_FILL_ALPHA);

    DrawItem::RoundBox(RoundBox {
        rect: over,
        radius_points: DROP_ACCENT_RADIUS_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: fill,
        fill_bottom: fill,
        outline: theme.regular.outline_selected,
        emboss: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::default_theme::default_theme;
    use crate::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};

    #[test]
    fn every_area_is_outlined_and_the_active_one_has_its_own_colour() {
        let areas = [1, 2].map(|id| {
            let left = 200.0 * id as f32;
            let placed = ScreenAreaFrame {
                id,
                editor: ScreenEditor::Outliner,
                rect: PointRect::new(left, 0.0, 200.0, 100.0),
                meets_window_top: false,
            };

            ScreenArea::new(&placed, 1.0, "layout")
        });
        let outlines_of = |active: Option<i64>| -> Vec<Rgba> {
            gap_items_of(&areas, active, &default_theme())
                .iter()
                .filter_map(|drawn| match drawn {
                    DrawItem::RoundBox(shape) if shape.fill_top == SEE_THROUGH => Some(shape.outline),
                    _ => None,
                })
                .collect()
        };
        let idle = outlines_of(None);
        let pointed = outlines_of(Some(1));

        assert_eq!(idle.len(), areas.len());
        assert_eq!(idle.iter().zip(&pointed).filter(|(before, after)| before != after).count(), 1);
    }
}
