use std::ops::Range;

use crate::layout::region_frame::RegionType;

#[derive(Clone, Debug, PartialEq)]
pub struct DrawnSection {
    pub region: RegionType,
    pub draws: Range<usize>,
    pub hits: Vec<Range<usize>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionCuts {
    sections: Vec<DrawnSection>,
    draws_cut: usize,
    hits_cut: usize,
}

impl SectionCuts {
    pub fn cut(&mut self, region: RegionType, draws_len: usize, hits_len: usize) {
        let draws = self.draws_cut..draws_len.max(self.draws_cut);
        let hits = self.hits_cut..hits_len.max(self.hits_cut);

        self.draws_cut = draws.end;
        self.hits_cut = hits.end;

        if draws.is_empty() && hits.is_empty() {
            return;
        }

        match self.sections.last_mut() {
            Some(last) if last.region == region && last.draws.end == draws.start => {
                last.draws.end = draws.end;
                append_hits(&mut last.hits, hits);
            }
            _ => self.sections.push(DrawnSection { region, draws, hits: vec![hits] }),
        }
    }

    pub fn cut_apart(&mut self, region: RegionType, draws_len: usize, hits_len: usize) {
        let draws = self.draws_cut..draws_len.max(self.draws_cut);
        let hits = self.hits_cut..hits_len.max(self.hits_cut);

        self.draws_cut = draws.end;
        self.hits_cut = hits.end;

        if draws.is_empty() && hits.is_empty() {
            return;
        }

        self.sections.push(DrawnSection { region, draws, hits: vec![hits] });
    }

    pub fn attach_hits(&mut self, region: RegionType, hits: Range<usize>) {
        self.hits_cut = self.hits_cut.max(hits.end);

        if hits.is_empty() {
            return;
        }

        match self.sections.iter_mut().rev().find(|section| section.region == region) {
            Some(section) => append_hits(&mut section.hits, hits),
            None => {
                let draws = self.draws_cut..self.draws_cut;

                self.sections.push(DrawnSection { region, draws, hits: vec![hits] });
            }
        }
    }

    pub fn into_sections(self) -> Vec<DrawnSection> {
        self.sections
    }
}

fn append_hits(held: &mut Vec<Range<usize>>, hits: Range<usize>) {
    if hits.is_empty() {
        return;
    }

    match held.last_mut() {
        Some(last) if last.end == hits.start => last.end = hits.end,
        _ => held.push(hits),
    }
}
