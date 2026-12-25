use crate::hit_path::hit_list::HitTarget;
use crate::layout::header_strip::HeaderStrip;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_press::ChromeWidgetStates;
use crate::viewport_chrome::tool_column_layout::{RememberedMember, ToolColumn, ToolColumnBand, lay_out_tool_column};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Debug, PartialEq)]
struct ToolColumnKey {
    snapshot_generation: u64,
    band_bits: [u32; 3],
    offset_bits: u32,
    states: ChromeWidgetStates,
    remembered: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptToolColumn {
    key: Option<ToolColumnKey>,
    items: Vec<DrawItem>,
    targets: Vec<HitTarget>,
    right_x: f32,
    band: PointRect,
    builds: u64,
}

pub struct ToolColumnShown<'shown> {
    pub snapshot: &'shown ViewportChromeSnapshot,
    pub snapshot_generation: u64,
    pub remembered: &'shown [RememberedMember<'shown>],
    pub band: ToolColumnBand,
}

impl KeptToolColumn {
    pub fn builds(&self) -> u64 {
        self.builds
    }

    pub fn laid_out(
        &mut self,
        canvas: &mut ChromeCanvas<'_>,
        shown: &ToolColumnShown<'_>,
        strip: &mut HeaderStrip,
    ) -> ToolColumn {
        let key = ToolColumnKey {
            snapshot_generation: shown.snapshot_generation,
            band_bits: [shown.band.top.to_bits(), shown.band.bottom.to_bits(), shown.band.width_points.to_bits()],
            offset_bits: strip.offset_points().to_bits(),
            states: canvas.states,
            remembered: shown
                .remembered
                .iter()
                .map(|remembered| (remembered.group_head.to_owned(), remembered.member.to_owned()))
                .collect(),
        };

        if self.key.as_ref() == Some(&key) {
            canvas.draw.items.extend(self.items.iter().cloned());
            canvas.hits.targets.extend(self.targets.iter().cloned());

            return ToolColumn { right_x: self.right_x, band: self.band };
        }

        let (first_item, first_target) = (canvas.draw.items.len(), canvas.hits.targets.len());
        let column = lay_out_tool_column(canvas, shown.snapshot, shown.remembered, &shown.band, strip);

        self.items = canvas.draw.items[first_item..].to_vec();
        self.targets = canvas.hits.targets[first_target..].to_vec();
        self.right_x = column.right_x;
        self.band = column.band;
        self.key = Some(key);
        self.builds += 1;

        column
    }
}
