use super::cjk_metrics::CjkMetrics;
use super::latin_metrics::LatinMetrics;
use super::script_classes::UnicodeRange;
use super::style_classes::{FALLBACK_STYLE, NO_SCRIPT_STYLE, STYLE_CLASSES, StyleClass, WritingSystem};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

const STYLE_MASK: u16 = 0x3FFF;
const STYLE_UNASSIGNED: u16 = STYLE_MASK;
const STYLE_NONBASE: u16 = 0x4000;

#[derive(Clone, Debug)]
pub enum WritingSystemMetrics {
    Unhinted,
    Latin(LatinMetrics),
    Cjk(CjkMetrics),
}

#[derive(Clone, Debug)]
pub struct StyleMetrics {
    pub style_class: &'static StyleClass,
    pub system: WritingSystemMetrics,
}

#[derive(Clone, Debug)]
pub struct FaceGlobals {
    glyph_styles: Vec<u16>,
    style_metrics: Vec<Option<StyleMetrics>>,
}

fn glyphs_in_range(
    first_glyph: u32,
    mapped_characters: &[(u32, u32)],
    range: &UnicodeRange,
    glyph_count: u32,
) -> Vec<u32> {
    let mut glyphs = Vec::new();

    if first_glyph != 0 && first_glyph < glyph_count {
        glyphs.push(first_glyph);
    }

    let start = mapped_characters.partition_point(|&(code, _)| code <= range.first);

    for &(code, glyph) in &mapped_characters[start..] {
        if glyph == 0 || code > range.last {
            break;
        }
        if glyph < glyph_count {
            glyphs.push(glyph);
        }
    }

    glyphs
}

fn compute_style_coverage<S: UnscaledGlyphSource>(source: &S) -> Vec<u16> {
    let glyph_count = source.glyph_count();
    let mut glyph_styles = vec![STYLE_UNASSIGNED; glyph_count as usize];
    let mapped_characters = source.mapped_characters();

    for (style_index, style_class) in STYLE_CLASSES.iter().enumerate() {
        if !style_class.has_default_coverage {
            continue;
        }

        let style = style_index as u16;

        for range in style_class.script.ranges {
            let first_glyph = source.glyph_index(range.first);
            for glyph in glyphs_in_range(first_glyph, &mapped_characters, range, glyph_count) {
                let glyph_style = &mut glyph_styles[glyph as usize];
                if *glyph_style & STYLE_MASK == STYLE_UNASSIGNED {
                    *glyph_style = style;
                }
            }
        }

        for range in style_class.script.nonbase_ranges {
            let first_glyph = source.glyph_index(range.first);
            for glyph in glyphs_in_range(first_glyph, &mapped_characters, range, glyph_count) {
                let glyph_style = &mut glyph_styles[glyph as usize];
                if *glyph_style & STYLE_MASK == style {
                    *glyph_style |= STYLE_NONBASE;
                }
            }
        }
    }

    for glyph_style in &mut glyph_styles {
        if *glyph_style & STYLE_MASK == STYLE_UNASSIGNED {
            *glyph_style = (*glyph_style & !STYLE_MASK) | FALLBACK_STYLE;
        }
    }

    glyph_styles
}

fn initialize_style_metrics<S: UnscaledGlyphSource>(
    source: &S,
    style_class: &'static StyleClass,
) -> Option<StyleMetrics> {
    let system = match style_class.writing_system {
        WritingSystem::Dummy => WritingSystemMetrics::Unhinted,
        WritingSystem::Latin => WritingSystemMetrics::Latin(LatinMetrics::initialize(source, style_class)?),
        WritingSystem::Cjk => WritingSystemMetrics::Cjk(CjkMetrics::initialize(source, style_class, true)),
        WritingSystem::Indic => WritingSystemMetrics::Cjk(CjkMetrics::initialize(source, style_class, false)),
    };

    Some(StyleMetrics { style_class, system })
}

impl FaceGlobals {
    pub fn new<S: UnscaledGlyphSource>(source: &S) -> Self {
        Self { glyph_styles: compute_style_coverage(source), style_metrics: vec![None; STYLE_CLASSES.len()] }
    }

    pub fn metrics_for_glyph<S: UnscaledGlyphSource>(
        &mut self,
        source: &S,
        glyph_index: u32,
    ) -> Result<(&mut StyleMetrics, bool), GlyphRasterError> {
        let Some(&glyph_style) = self.glyph_styles.get(glyph_index as usize) else {
            return Err(GlyphRasterError::GlyphOutOfRange { glyph_index, glyph_count: self.glyph_styles.len() as u32 });
        };

        let mut style = usize::from(glyph_style & STYLE_UNASSIGNED);

        loop {
            let metrics =
                self.style_metrics[style].take().or_else(|| initialize_style_metrics(source, &STYLE_CLASSES[style]));
            if let Some(metrics) = metrics {
                let is_nonbase = self.glyph_styles[glyph_index as usize] & STYLE_NONBASE != 0;
                return Ok((self.style_metrics[style].insert(metrics), is_nonbase));
            }

            let disabled = style as u16;

            for glyph_style in &mut self.glyph_styles {
                if *glyph_style & STYLE_MASK == disabled {
                    *glyph_style = NO_SCRIPT_STYLE;
                }
            }

            style = usize::from(self.glyph_styles[glyph_index as usize] & STYLE_UNASSIGNED);
        }
    }
}
