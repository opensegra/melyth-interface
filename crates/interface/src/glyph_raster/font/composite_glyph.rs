use crate::glyph_raster::fixed_arithmetic::{FIXED_ONE, SixteenDotSixteen, multiply_fixed};
use crate::glyph_raster::glyph_outline::OutlineVector;

use super::font_frame::FontFrame;
use super::vector_length::vector_length;

const ARGS_ARE_WORDS: u16 = 0x0001;
pub const ARGS_ARE_XY_VALUES: u16 = 0x0002;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_AN_XY_SCALE: u16 = 0x0040;
const WE_HAVE_A_2X2: u16 = 0x0080;
pub const USE_MY_METRICS: u16 = 0x0200;
pub const OVERLAP_COMPOUND: u16 = 0x0400;
const SCALED_COMPONENT_OFFSET: u16 = 0x0800;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentTransform {
    xx: SixteenDotSixteen,
    xy: SixteenDotSixteen,
    yx: SixteenDotSixteen,
    yy: SixteenDotSixteen,
}

impl ComponentTransform {
    const IDENTITY: Self = Self { xx: FIXED_ONE, xy: 0, yx: 0, yy: FIXED_ONE };

    fn transform(&self, point: OutlineVector) -> OutlineVector {
        OutlineVector {
            x: multiply_fixed(point.x, self.xx) + multiply_fixed(point.y, self.xy),
            y: multiply_fixed(point.x, self.yx) + multiply_fixed(point.y, self.yy),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlyphComponent {
    pub flags: u16,
    pub glyph_index: u32,
    pub argument_1: i32,
    pub argument_2: i32,
    transform: ComponentTransform,
}

impl GlyphComponent {
    fn has_scale(&self) -> bool {
        self.flags & (WE_HAVE_A_SCALE | WE_HAVE_AN_XY_SCALE | WE_HAVE_A_2X2) != 0
    }
}

pub fn read_components(body: &[u8], glyph_count: u32) -> Option<Vec<GlyphComponent>> {
    let mut frame = FontFrame::new(body);
    let mut components = Vec::new();

    loop {
        if frame.bytes_left() < 4 {
            return None;
        }

        let flags = frame.frame_u16();
        let glyph_index = u32::from(frame.frame_u16());
        if glyph_index >= glyph_count {
            return None;
        }

        let mut field_bytes = 2;

        if flags & ARGS_ARE_WORDS != 0 {
            field_bytes += 2;
        }
        if flags & WE_HAVE_A_SCALE != 0 {
            field_bytes += 2;
        } else if flags & WE_HAVE_AN_XY_SCALE != 0 {
            field_bytes += 4;
        } else if flags & WE_HAVE_A_2X2 != 0 {
            field_bytes += 8;
        }

        if field_bytes > frame.bytes_left() {
            return None;
        }

        let (argument_1, argument_2) = match (flags & ARGS_ARE_XY_VALUES != 0, flags & ARGS_ARE_WORDS != 0) {
            (true, true) => (i32::from(frame.frame_i16()), i32::from(frame.frame_i16())),
            (true, false) => (i32::from(frame.read_i8()?), i32::from(frame.read_i8()?)),
            (false, true) => (i32::from(frame.frame_u16()), i32::from(frame.frame_u16())),
            (false, false) => (i32::from(frame.frame_u8()), i32::from(frame.frame_u8())),
        };
        let mut read_scale = || SixteenDotSixteen::from(frame.frame_i16()) * 4;
        let transform = if flags & WE_HAVE_A_SCALE != 0 {
            let scale = read_scale();
            ComponentTransform { xx: scale, yy: scale, ..ComponentTransform::IDENTITY }
        } else if flags & WE_HAVE_AN_XY_SCALE != 0 {
            let xx = read_scale();
            let yy = read_scale();

            ComponentTransform { xx, yy, ..ComponentTransform::IDENTITY }
        } else if flags & WE_HAVE_A_2X2 != 0 {
            let xx = read_scale();
            let yx = read_scale();
            let xy = read_scale();
            let yy = read_scale();

            ComponentTransform { xx, xy, yx, yy }
        } else {
            ComponentTransform::IDENTITY
        };

        components.push(GlyphComponent { flags, glyph_index, argument_1, argument_2, transform });

        if flags & MORE_COMPONENTS == 0 {
            return Some(components);
        }
    }
}

pub fn place_component(
    component: &GlyphComponent,
    points: &mut [OutlineVector],
    start_point: usize,
    base_point_count: usize,
) -> Option<()> {
    let has_scale = component.has_scale();

    if has_scale {
        for point in &mut points[base_point_count..] {
            *point = component.transform.transform(*point);
        }
    }

    let (offset_x, offset_y) = if component.flags & ARGS_ARE_XY_VALUES == 0 {
        let base_anchor = component.argument_1 as u32 as usize + start_point;
        let component_anchor = component.argument_2 as u32 as usize + base_point_count;
        if base_anchor >= base_point_count || component_anchor >= points.len() {
            return None;
        }

        let base = points[base_anchor];
        let anchor = points[component_anchor];

        (base.x.wrapping_sub(anchor.x), base.y.wrapping_sub(anchor.y))
    } else {
        let mut offset_x = i64::from(component.argument_1);
        let mut offset_y = i64::from(component.argument_2);
        if offset_x == 0 && offset_y == 0 {
            return Some(());
        }
        if has_scale && component.flags & SCALED_COMPONENT_OFFSET != 0 {
            let transform = component.transform;

            offset_x = multiply_fixed(offset_x, vector_length(transform.xx, transform.xy));
            offset_y = multiply_fixed(offset_y, vector_length(transform.yy, transform.yx));
        }

        (offset_x, offset_y)
    };

    if offset_x != 0 || offset_y != 0 {
        for point in &mut points[base_point_count..] {
            point.x += offset_x;
            point.y += offset_y;
        }
    }

    Some(())
}
