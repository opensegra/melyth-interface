use std::time::{Duration, Instant};

use melyth_foundation::isolated_work::work_event::WorkOwner;
use melyth_foundation::part_workers::PartWorkers;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::layout::region_view::RegionView;
use crate::screen::editor_part::EditorPart;
use crate::screen::part_region::PartRegion;
use crate::screen::snapshot_read::SnapshotRead;

const PART_LANE: WorkOwner = WorkOwner(0);
const PREPARE_DEADLINE: Duration = Duration::from_millis(250);

pub struct PreparedRegion {
    pub generation: u64,
    pub region: Box<dyn PartRegion>,
    pub items: Vec<DrawItem>,
    pub targets: Vec<HitTarget>,
    pub measure: TextMeasure,
}

pub enum PartOutcome {
    Prepared(PreparedRegion),
    Restarted,
}

pub struct PartWork {
    part: EditorPart,
    workers: PartWorkers<PreparedRegion>,
    prepared_regions: u32,
}

impl PartWork {
    pub fn of_part(part: EditorPart) -> PartWork {
        PartWork { part, workers: PartWorkers::new(PREPARE_DEADLINE), prepared_regions: 0 }
    }

    pub fn part(&self) -> EditorPart {
        self.part
    }

    pub fn is_preparing(&self) -> bool {
        self.workers.is_preparing(PART_LANE)
    }

    pub fn restarts(&self) -> u32 {
        self.workers.restarts_of(PART_LANE)
    }

    pub fn prepared_region_count(&self) -> u32 {
        self.prepared_regions
    }

    pub fn ask(
        &mut self,
        region: &dyn PartRegion,
        generation: u64,
        frame: (RegionView, PointRect),
        atlas: &TextMeasure,
        reads: Vec<SnapshotRead>,
    ) {
        let mut copied = region.box_clone();
        let mut measure = atlas.detached();
        let (view, content) = frame;

        self.workers.prepare(
            PART_LANE,
            move |cancel| {
                let mut items = Vec::new();

                if cancel.is_raised() {
                    return PreparedRegion { generation, region: copied, items, targets: Vec::new(), measure };
                }

                for read in &reads {
                    read.apply_to(copied.as_mut());
                }

                let targets = copied.append_translated_items(&mut items, &view, content, &mut measure);

                PreparedRegion { generation, region: copied, items, targets, measure }
            },
            Instant::now(),
        );
    }

    pub fn take_outcome(&mut self) -> Option<PartOutcome> {
        let now = Instant::now();
        let finished = self.workers.take_finished(now).pop().map(|(_, prepared)| PartOutcome::Prepared(prepared));
        let restarted = !self.workers.take_restarted().is_empty();

        match (finished, restarted) {
            (_, true) => Some(PartOutcome::Restarted),
            (Some(prepared), false) => {
                self.prepared_regions += 1;

                Some(prepared)
            }
            (None, false) => None,
        }
    }
}
