use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaintGroupId(pub u64);

pub const GAPS_GROUP: PaintGroupId = PaintGroupId(0);
pub const POPUPS_GROUP: PaintGroupId = PaintGroupId(u64::MAX - 1);
const AREA_GROUP_BASE: u64 = 1 << 32;

#[derive(Clone, Debug, PartialEq)]
pub struct PaintGroup {
    pub id: PaintGroupId,
    pub bounds: PointRect,
    pub items: Vec<DrawItem>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenPaint {
    pub changed: Vec<PaintGroup>,
    pub shown: Vec<PaintGroupId>,
}

impl ScreenPaint {
    pub fn is_unchanged(&self) -> bool {
        self.changed.is_empty()
    }

    pub fn push(&mut self, group: PaintGroup) {
        self.shown.push(group.id);
        self.changed.push(group);
    }

    pub fn keep(&mut self, id: PaintGroupId) {
        self.shown.push(id);
    }
}

const AREA_WIDGET_SHIFT: u32 = 20;

pub fn area_widget_group_id(area_id: i64, widget_index: usize) -> PaintGroupId {
    let area_slot = u64::from(area_id as u32) << AREA_WIDGET_SHIFT;

    PaintGroupId(AREA_GROUP_BASE + area_slot + widget_index as u64)
}
