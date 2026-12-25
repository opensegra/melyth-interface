use crate::glyph_raster::fixed_arithmetic::pixel_round;
use crate::glyph_raster::glyph_outline::{OutlineBox, OutlineVector, RasterGlyphOutline};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyph;

use super::composite_glyph::{
    ARGS_ARE_XY_VALUES, GlyphComponent, OVERLAP_COMPOUND, USE_MY_METRICS, place_component, read_components,
};
use super::font_variation::AdvanceDirection;
use super::glyph_side_metrics::read_side_metrics;
use super::glyph_variations::PhantomDeltaSuppression;
use super::phantom_points::PhantomPoints;
use super::simple_glyph::read_simple_glyph;
use super::true_type_face::TrueTypeFace;
use super::unscaled_glyph_metrics::{check_outline, compute_unscaled_metrics};

const GLYPH_HEADER_SIZE: usize = 10;
const OUTLINE_OVERLAP: u32 = 0x40;

#[derive(Clone, Copy, Debug, Default)]
struct LoaderMetrics {
    phantom: PhantomPoints,
    linear_advance: i32,
    vertical_advance: i32,
}

pub struct TrueTypeGlyphLoader<'a> {
    face: &'a TrueTypeFace,
    outline: RasterGlyphOutline,
    first_component_flags: Option<u16>,
    composite_ancestors: Vec<u32>,
    current_glyph: u32,
    bounding_box: OutlineBox,
    left_bearing: i32,
    advance: i32,
    top_bearing: i32,
    is_linear_defined: bool,
    metrics: LoaderMetrics,
}

impl<'a> TrueTypeGlyphLoader<'a> {
    pub fn load_unscaled(face: &'a TrueTypeFace, glyph_index: u32) -> Result<UnscaledGlyph, GlyphRasterError> {
        let mut loader = Self {
            face,
            outline: RasterGlyphOutline::default(),
            first_component_flags: None,
            composite_ancestors: Vec::new(),
            current_glyph: glyph_index,
            bounding_box: OutlineBox::default(),
            left_bearing: 0,
            advance: 0,
            top_bearing: 0,
            is_linear_defined: false,
            metrics: LoaderMetrics::default(),
        };

        loader.load_glyph(glyph_index, 0)?;

        let origin_x = loader.metrics.phantom.horizontal_origin.x;

        if origin_x != 0 {
            loader.outline.translate(-origin_x, 0);
        }

        let metrics =
            compute_unscaled_metrics(face, &loader.outline, &loader.metrics.phantom, loader.metrics.linear_advance);

        check_outline(&loader.outline)
            .ok_or(GlyphRasterError::GlyphMalformed { glyph_index, reason: "its assembled outline is inconsistent" })?;

        Ok(UnscaledGlyph { outline: loader.outline, metrics })
    }

    fn malformed(&self, reason: &'static str) -> GlyphRasterError {
        GlyphRasterError::GlyphMalformed { glyph_index: self.current_glyph, reason }
    }

    fn load_glyph(&mut self, glyph_index: u32, depth: usize) -> Result<(), GlyphRasterError> {
        let face = self.face;
        if glyph_index >= face.glyph_count {
            return Err(GlyphRasterError::GlyphOutOfRange { glyph_index, glyph_count: face.glyph_count });
        }

        self.current_glyph = glyph_index;

        let font_bytes = face.font_bytes.as_slice();
        let location = face.locations.locate(font_bytes, glyph_index);
        let mut glyph_bytes: &[u8] = &[];
        let mut contour_count: i16 = 0;

        if location.byte_count > 0 {
            let glyf_start =
                face.locations.glyf_start().ok_or(self.malformed("it has outline data but no glyf table"))?;
            let start = glyf_start + location.offset;

            glyph_bytes = font_bytes
                .get(start..start + location.byte_count)
                .ok_or(self.malformed("its outline data runs past the end of the font"))?;
            if glyph_bytes.len() < GLYPH_HEADER_SIZE {
                return Err(self.malformed("its glyph header is truncated"));
            }

            contour_count = i16::from_be_bytes([glyph_bytes[0], glyph_bytes[1]]);

            let read_header_value =
                |offset: usize| i64::from(i16::from_be_bytes([glyph_bytes[offset], glyph_bytes[offset + 1]]));

            self.bounding_box = OutlineBox {
                x_min: read_header_value(2),
                y_min: read_header_value(4),
                x_max: read_header_value(6),
                y_max: read_header_value(8),
            };
        }

        let is_empty = location.byte_count == 0 || contour_count == 0;

        if is_empty {
            self.bounding_box = OutlineBox::default();
        }

        self.read_glyph_metrics(glyph_index);
        self.set_phantom_points();

        if is_empty {
            let mut phantom_points = self.phantom_point_array().to_vec();
            return self.vary_points(&mut phantom_points, &[]);
        }

        let body = &glyph_bytes[GLYPH_HEADER_SIZE..];

        if contour_count > 0 {
            self.load_simple_glyph(body, contour_count as usize)
        } else {
            self.load_composite_glyph(body, glyph_index, depth)
        }
    }

    fn read_glyph_metrics(&mut self, glyph_index: u32) {
        let face = self.face;
        let font_bytes = face.font_bytes.as_slice();
        let horizontal = read_side_metrics(font_bytes, &face.header.horizontal, glyph_index);
        let advance_width = face.variation.as_ref().map_or(horizontal.advance, |variation| {
            variation.vary_advance(font_bytes, AdvanceDirection::Horizontal, glyph_index, horizontal.advance)
        });
        let (top_bearing, advance_height) = match &face.header.vertical {
            Some(vertical_table) => {
                let vertical = read_side_metrics(font_bytes, vertical_table, glyph_index);
                let advance_height = face.variation.as_ref().map_or(vertical.advance, |variation| {
                    variation.vary_advance(font_bytes, AdvanceDirection::Vertical, glyph_index, vertical.advance)
                });

                (vertical.bearing, advance_height)
            }
            None => self.emulated_vertical_metrics(),
        };

        self.left_bearing = i32::from(horizontal.bearing);
        self.advance = i32::from(advance_width);
        self.top_bearing = i32::from(top_bearing);
        self.metrics.vertical_advance = i32::from(advance_height);

        if !self.is_linear_defined {
            self.is_linear_defined = true;
            self.metrics.linear_advance = i32::from(advance_width);
        }
    }

    fn emulated_vertical_metrics(&self) -> (i16, u16) {
        let y_max = self.bounding_box.y_max;
        let (ascender, descender) = match self.face.os2 {
            Some(os2) => (i64::from(os2.typo_ascender), i64::from(os2.typo_descender)),
            None => {
                let horizontal = self.face.header.horizontal.header;
                (i64::from(horizontal.ascender), i64::from(horizontal.descender))
            }
        };

        ((ascender - y_max) as i16, (ascender - descender).unsigned_abs() as u16)
    }

    fn set_phantom_points(&mut self) {
        let bounding_box = self.bounding_box;
        let origin_x = bounding_box.x_min - i64::from(self.left_bearing);
        let top_y = bounding_box.y_max + i64::from(self.top_bearing);

        self.metrics.phantom = PhantomPoints {
            horizontal_origin: OutlineVector { x: origin_x, y: 0 },
            horizontal_advance: OutlineVector { x: origin_x + i64::from(self.advance), y: 0 },
            vertical_origin: OutlineVector { x: 0, y: top_y },
            vertical_advance: OutlineVector { x: 0, y: top_y - i64::from(self.metrics.vertical_advance) },
        };
    }

    fn phantom_point_array(&self) -> [OutlineVector; 4] {
        let phantom = self.metrics.phantom;

        [phantom.horizontal_origin, phantom.horizontal_advance, phantom.vertical_origin, phantom.vertical_advance]
    }

    fn vary_points(&mut self, points: &mut [OutlineVector], contour_ends: &[u16]) -> Result<(), GlyphRasterError> {
        let face = self.face;
        let Some(variation) = face.variation.as_ref().filter(|variation| variation.is_variation) else {
            return Ok(());
        };
        if !variation.is_blend_active {
            return Err(self.malformed("the font's variation is not active after a failed coordinate change"));
        }
        let Some(glyph_variations) = &variation.glyph_variations else {
            return Ok(());
        };

        let suppression = PhantomDeltaSuppression {
            horizontal: variation.horizontal_advance_variations.is_some(),
            vertical: variation.vertical_advance_variations.is_some(),
        };
        let unrounded = glyph_variations.apply_glyph_deltas(
            face.font_bytes.as_slice(),
            variation.active_normalized_coordinates(),
            self.current_glyph,
            points,
            contour_ends,
            suppression,
        )?;
        let Some(unrounded) = unrounded else {
            return Ok(());
        };

        let phantom_start = points.len() - 4;

        if !suppression.horizontal {
            self.metrics.phantom.horizontal_origin = points[phantom_start];
            self.metrics.phantom.horizontal_advance = points[phantom_start + 1];

            let advance_26_6 = unrounded.horizontal_advance_26_6.x - unrounded.horizontal_origin_26_6.x;

            self.metrics.linear_advance = (pixel_round(advance_26_6) / 64) as i32;
        }
        if !suppression.vertical {
            self.metrics.phantom.vertical_origin = points[phantom_start + 2];
            self.metrics.phantom.vertical_advance = points[phantom_start + 3];

            let advance_26_6 = unrounded.vertical_advance_26_6.y - unrounded.vertical_origin_26_6.y;

            self.metrics.vertical_advance = (pixel_round(advance_26_6) / 64) as i32;
        }

        Ok(())
    }

    fn load_simple_glyph(&mut self, body: &[u8], contour_count: usize) -> Result<(), GlyphRasterError> {
        let glyph = read_simple_glyph(body, contour_count).map_err(|defect| self.malformed(defect.reason()))?;

        if glyph.has_overlap_flag {
            self.outline.flags |= OUTLINE_OVERLAP;
        }

        let point_count = glyph.points.len();
        let mut points = glyph.points;

        points.extend_from_slice(&self.phantom_point_array());
        self.vary_points(&mut points, &glyph.contour_ends)?;
        self.metrics.phantom = PhantomPoints {
            horizontal_origin: points[point_count],
            horizontal_advance: points[point_count + 1],
            vertical_origin: points[point_count + 2],
            vertical_advance: points[point_count + 3],
        };

        let base_point_count = self.outline.points.len() as u16;

        self.outline.points.extend_from_slice(&points[..point_count]);
        self.outline.tags.extend_from_slice(&glyph.tags);
        self.outline.contour_ends.extend(glyph.contour_ends.iter().map(|&end| end.wrapping_add(base_point_count)));

        Ok(())
    }

    fn load_composite_glyph(&mut self, body: &[u8], glyph_index: u32, depth: usize) -> Result<(), GlyphRasterError> {
        self.composite_ancestors.truncate(depth);
        if self.composite_ancestors.contains(&glyph_index) {
            return Err(self.malformed("its components refer back to itself"));
        }

        self.composite_ancestors.push(glyph_index);

        let start_point = self.outline.points.len();
        let mut components =
            read_components(body, self.face.glyph_count).ok_or(self.malformed("its component list is malformed"))?;

        self.vary_component_offsets(&mut components)?;
        if let Some(first) = components.first() {
            self.first_component_flags.get_or_insert(first.flags);
        }

        for component in &components {
            let saved_metrics = self.metrics;
            let base_point_count = self.outline.points.len();

            self.load_glyph(component.glyph_index, depth + 1)?;
            if component.flags & USE_MY_METRICS == 0 {
                self.metrics = saved_metrics;
            }
            if self.outline.points.len() == base_point_count {
                continue;
            }

            place_component(component, &mut self.outline.points, start_point, base_point_count)
                .ok_or(self.malformed("a component anchors to a point that does not exist"))?;
        }

        if self.first_component_flags.is_some_and(|flags| flags & OVERLAP_COMPOUND != 0) {
            self.outline.flags |= OUTLINE_OVERLAP;
        }

        Ok(())
    }

    fn vary_component_offsets(&mut self, components: &mut [GlyphComponent]) -> Result<(), GlyphRasterError> {
        if !self.face.variation.as_ref().is_some_and(|variation| variation.is_variation) {
            return Ok(());
        }

        let mut points: Vec<OutlineVector> = components
            .iter()
            .map(|component| OutlineVector { x: i64::from(component.argument_1), y: i64::from(component.argument_2) })
            .collect();
        let contour_ends: Vec<u16> = (0..components.len()).map(|index| index as u16).collect();

        points.extend_from_slice(&self.phantom_point_array());
        self.vary_points(&mut points, &contour_ends)?;

        for (component, point) in components.iter_mut().zip(&points) {
            if component.flags & ARGS_ARE_XY_VALUES != 0 {
                component.argument_1 = i32::from(point.x as i16);
                component.argument_2 = i32::from(point.y as i16);
            }
        }

        Ok(())
    }
}
