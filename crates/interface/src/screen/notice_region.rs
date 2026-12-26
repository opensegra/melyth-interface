use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitList;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, TextRun, TextStyle};
use melyth_interface_draw::point_rect::RegionPoint;

const TITLE_SIZE_POINTS: f32 = 20.0;
const LINE_SIZE_POINTS: f32 = 13.0;
const LINE_GAP_POINTS: f32 = 8.0;
const NOTICE_BACK: Rgba = Rgba::new(0.114, 0.114, 0.114, 1.0);
const TITLE_COLOUR: Rgba = Rgba::new(0.9, 0.9, 0.9, 1.0);
const LINE_COLOUR: Rgba = Rgba::new(0.6, 0.6, 0.6, 1.0);

#[derive(Clone)]
pub struct NoticeRegion {
    title: String,
    lines: Vec<String>,
    laid_out: Option<(RegionView, LaidOutRegion)>,
    painted: bool,
}

impl NoticeRegion {
    pub fn new(title: &str, lines: &[String]) -> Self {
        Self { title: title.to_owned(), lines: lines.to_vec(), laid_out: None, painted: false }
    }

    pub fn adopt(&mut self, title: &str, lines: &[String]) -> bool {
        if self.title == title && self.lines == lines {
            return false;
        }

        self.title = title.to_owned();
        self.lines = lines.to_vec();
        self.laid_out = None;
        self.painted = false;

        true
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        let stale = self.laid_out.as_ref().is_none_or(|(seen, _)| seen != view);

        if stale {
            let laid_out = self.lay_out(view, atlas);

            self.laid_out = Some((*view, laid_out));
            self.painted = false;
        }

        &self.laid_out.get_or_insert_with(|| (*view, LaidOutRegion::default())).1
    }

    fn lay_out(&self, view: &RegionView, atlas: &mut TextMeasure) -> LaidOutRegion {
        let runs: Vec<(&str, f32, Rgba)> = std::iter::once((self.title.as_str(), TITLE_SIZE_POINTS, TITLE_COLOUR))
            .chain(self.lines.iter().map(|line| (line.as_str(), LINE_SIZE_POINTS, LINE_COLOUR)))
            .collect();
        let block_height: f32 = runs.iter().map(|(_, size, _)| size + LINE_GAP_POINTS).sum();
        let mut baseline_y = 0.5 * (view.height_points - block_height);
        let mut items = Vec::with_capacity(runs.len());

        for (text, size_points, colour) in runs {
            let width = atlas.measure_width_points(text, size_points);

            baseline_y += size_points;
            items.push(DrawItem::Text(TextRun {
                baseline_origin: RegionPoint { x: 0.5 * (view.width_points - width), y: baseline_y },
                text: text.to_owned(),
                size_points,
                colour,
                clip: None,
                style: TextStyle::Widget,
            }));
            baseline_y += LINE_GAP_POINTS;
        }

        LaidOutRegion {
            draw: DrawList { background: Some(NOTICE_BACK), items },
            hits: HitList { targets: Store::new() },
            content_height_points: view.height_points,
        }
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        RegionReply { redraw: matches!(event, RegionEvent::Resized { .. }), ..RegionReply::default() }
    }

    pub fn forget_painting(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }
}
