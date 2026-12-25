use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::glyph_raster::fixed_arithmetic::{multiply_divide, multiply_fixed};
use crate::glyph_raster::interface_glyph_renderer::{HintedGlyphMetrics, InterfaceGlyphRenderer};
use ttf_parser::kern::{Format, Subtable};
use ttf_parser::{Face, GlyphId};

use crate::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use crate::glyph_atlas::glyph_size::GlyphSize;
use crate::glyph_atlas::line_metrics::LineMetrics;
use crate::glyph_atlas::stand_in_glyph::stand_in_of;

const SAMPLED_BYTES: usize = 65_536;
const KERNING_FULL_PPEM: i64 = 25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphMetrics {
    pub advance_26_6: i64,
    pub lsb_delta_26_6: i64,
    pub rsb_delta_26_6: i64,
    pub box_x_min_26_6: i64,
    pub box_x_max_26_6: i64,
}

impl GlyphMetrics {
    fn of(hinted: &HintedGlyphMetrics) -> Self {
        Self {
            advance_26_6: hinted.advance_26_6,
            lsb_delta_26_6: hinted.lsb_delta_26_6,
            rsb_delta_26_6: hinted.rsb_delta_26_6,
            box_x_min_26_6: hinted.control_box_26_6.x_min,
            box_x_max_26_6: hinted.control_box_26_6.x_max,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlyphBitmap {
    pub left_pixels: i64,
    pub top_pixels: i64,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub coverage: Vec<u8>,
}

pub struct FaceFont {
    font_bytes: &'static [u8],
    face: Face<'static>,
    kerning: Option<Subtable<'static>>,
    is_fixed_width: bool,
    pub unit_line_metrics: LineMetrics,
}

struct SharedFace {
    byte_count: usize,
    sampled_hash: u64,
    face: Arc<FaceFont>,
}

thread_local! {
    static SHARED_FACES: RefCell<Vec<SharedFace>> = const { RefCell::new(Vec::new()) };
    static THREAD_RENDERERS: RefCell<Vec<(usize, InterfaceGlyphRenderer)>> = const { RefCell::new(Vec::new()) };
}

fn sampled_hash_of(font_bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    let head = &font_bytes[..font_bytes.len().min(SAMPLED_BYTES)];
    let tail = &font_bytes[font_bytes.len().saturating_sub(SAMPLED_BYTES)..];

    head.hash(&mut hasher);
    tail.hash(&mut hasher);

    hasher.finish()
}

impl FaceFont {
    fn parsed(font_bytes: &'static [u8]) -> Result<(Self, InterfaceGlyphRenderer), GlyphAtlasError> {
        let face = Face::parse(font_bytes, 0)
            .map_err(|_| GlyphAtlasError::FontRejected { reason: "its tables could not be parsed" })?;
        let units_per_em = f32::from(face.units_per_em());
        if units_per_em <= 0.0 {
            return Err(GlyphAtlasError::MissingHorizontalMetrics);
        }

        let renderer = InterfaceGlyphRenderer::parse(font_bytes)?;
        let is_fixed_width = renderer.is_fixed_width();
        let kerning = face.tables().kern.and_then(|table| {
            table
                .subtables
                .into_iter()
                .find(|subtable| subtable.horizontal && matches!(subtable.format, Format::Format0(_)))
        });
        let unit_line_metrics = LineMetrics {
            ascent_points: f32::from(face.ascender()) / units_per_em,
            descent_points: -f32::from(face.descender()) / units_per_em,
            line_gap_points: f32::from(face.line_gap()) / units_per_em,
        };

        Ok((Self { font_bytes, face, kerning, is_fixed_width, unit_line_metrics }, renderer))
    }

    pub fn shared(font_bytes: &[u8]) -> Result<Arc<Self>, GlyphAtlasError> {
        let sampled_hash = sampled_hash_of(font_bytes);
        let known = SHARED_FACES.with_borrow(|faces| {
            faces
                .iter()
                .find(|shared| shared.byte_count == font_bytes.len() && shared.sampled_hash == sampled_hash)
                .map(|shared| shared.face.clone())
        });
        if let Some(face) = known {
            face.prepare_thread_renderer();

            return Ok(face);
        }

        let kept_bytes: &'static [u8] = Box::leak(font_bytes.to_vec().into_boxed_slice());
        let (parsed_face, renderer) = Self::parsed(kept_bytes)?;
        let face = Arc::new(parsed_face);

        THREAD_RENDERERS.with_borrow_mut(|renderers| renderers.push((kept_bytes.as_ptr() as usize, renderer)));
        SHARED_FACES.with_borrow_mut(|faces| {
            faces.push(SharedFace { byte_count: font_bytes.len(), sampled_hash, face: face.clone() })
        });

        Ok(face)
    }

    fn prepare_thread_renderer(&self) {
        self.with_thread_renderer(|_renderer| Some(()));
    }

    pub(crate) fn is_thread_renderer_prepared(&self) -> bool {
        let font_address = self.font_bytes.as_ptr() as usize;

        THREAD_RENDERERS.with_borrow(|renderers| renderers.iter().any(|(address, _)| *address == font_address))
    }

    fn with_thread_renderer<Measured>(
        &self,
        measure: impl FnOnce(&mut InterfaceGlyphRenderer) -> Option<Measured>,
    ) -> Option<Measured> {
        let font_address = self.font_bytes.as_ptr() as usize;

        THREAD_RENDERERS.with_borrow_mut(|renderers| {
            let index = match renderers.iter().position(|(address, _)| *address == font_address) {
                Some(index) => index,
                None => {
                    renderers.push((font_address, InterfaceGlyphRenderer::parse(self.font_bytes).ok()?));
                    renderers.len() - 1
                }
            };

            measure(&mut renderers[index].1)
        })
    }

    pub fn is_fixed_width(&self) -> bool {
        self.is_fixed_width
    }

    pub fn glyph_index(&self, character: char) -> u16 {
        self.face
            .glyph_index(character)
            .or_else(|| stand_in_of(character).and_then(|drawn_with| self.face.glyph_index(drawn_with)))
            .map_or(0, |glyph| glyph.0)
    }

    pub fn kerning_26_6(&self, left_glyph: u16, right_glyph: u16, size: GlyphSize) -> i64 {
        let Some(kerning) = &self.kerning else { return 0 };
        let Some(units) = kerning.glyphs_kerning(GlyphId(left_glyph), GlyphId(right_glyph)) else { return 0 };
        let Some(size_metrics) =
            self.with_thread_renderer(|renderer| renderer.size_metrics(i64::from(size.sixty_fourths_of_pixel)).ok())
        else {
            return 0;
        };

        let scaled = multiply_fixed(i64::from(units), size_metrics.x_scale);
        if i64::from(size_metrics.x_ppem) < KERNING_FULL_PPEM {
            return multiply_divide(scaled, i64::from(size_metrics.x_ppem), KERNING_FULL_PPEM);
        }

        scaled
    }

    pub fn glyph_metrics(&self, glyph_index: u16, size: GlyphSize) -> GlyphMetrics {
        self.with_thread_renderer(|renderer| {
            renderer.measure_glyph(u32::from(glyph_index), i64::from(size.sixty_fourths_of_pixel)).ok()
        })
        .map_or(GlyphMetrics::default(), |hinted| GlyphMetrics::of(&hinted))
    }

    pub fn rasterised_glyph(&self, glyph_index: u16, size: GlyphSize) -> (GlyphMetrics, GlyphBitmap) {
        let Some(rendered) = self.with_thread_renderer(|renderer| {
            renderer.render_glyph(u32::from(glyph_index), i64::from(size.sixty_fourths_of_pixel)).ok()
        }) else {
            return (GlyphMetrics::default(), GlyphBitmap::default());
        };

        let bitmap = GlyphBitmap {
            left_pixels: rendered.bitmap_left_pixels,
            top_pixels: rendered.bitmap_top_pixels,
            width_pixels: rendered.width_pixels as u32,
            height_pixels: rendered.rows_pixels as u32,
            coverage: rendered.coverage,
        };

        (GlyphMetrics::of(&rendered.metrics), bitmap)
    }
}
