use melyth_interface::glyph_raster::glyph_outline::{OutlineVector, RasterGlyphOutline};

pub const INTERFACE_FONT_BYTES: &[u8] =
    include_bytes!("../../../../../../melyth-engine/crates/io-formats/assets/fonts/Inter-variable.ttf");
pub const WEIGHT_DESIGN: i64 = 400;

const REFERENCE_TEXT: &str = include_str!("data/inter_reference.txt");

#[derive(Clone, Debug, Default)]
pub struct ReferenceBitmap {
    pub left: i64,
    pub top: i64,
    pub width: usize,
    pub rows: usize,
    pub coverage: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct ReferenceGlyph {
    pub character: u32,
    pub glyph_index: u32,
    pub unscaled: RasterGlyphOutline,
    pub unscaled_advance: i64,
    pub advance_x: i64,
    pub linear_horizontal_advance: i64,
    pub lsb_delta: i64,
    pub rsb_delta: i64,
    pub hinted: RasterGlyphOutline,
    pub bitmap: ReferenceBitmap,
}

#[derive(Clone, Debug, Default)]
pub struct ReferenceSize {
    pub size_pixels: i64,
    pub x_scale: i64,
    pub y_scale: i64,
    pub x_ppem: i64,
    pub ascender: i64,
    pub descender: i64,
    pub height: i64,
    pub normalized: Vec<i64>,
    pub glyphs: Vec<ReferenceGlyph>,
}

impl ReferenceSize {
    pub fn design_coordinates(&self) -> [i64; 2] {
        [self.size_pixels << 16, WEIGHT_DESIGN << 16]
    }
}

fn numbers(text: &str) -> Vec<i64> {
    text.split_whitespace().filter_map(|word| word.parse().ok()).collect()
}

fn outline_from(text: &str) -> RasterGlyphOutline {
    let mut sections = text.split('|');
    let points_text = sections.next().unwrap_or("");
    let contours_text = sections.next().unwrap_or("");
    let flags_text = sections.next().unwrap_or("");
    let mut outline =
        RasterGlyphOutline { flags: numbers(flags_text).first().copied().unwrap_or(0) as u32, ..Default::default() };

    for triple in points_text.split_whitespace().skip(1) {
        let values: Vec<i64> = triple.split(',').filter_map(|number| number.parse().ok()).collect();
        if let [x, y, tag] = values[..] {
            outline.points.push(OutlineVector { x, y });
            outline.tags.push(tag as u8);
        }
    }

    outline.contour_ends = numbers(contours_text).into_iter().map(|end| end as u16).collect();

    outline
}

fn bitmap_from(text: &str) -> ReferenceBitmap {
    let words: Vec<&str> = text.split_whitespace().collect();
    let number_at = |index: usize| words.get(index).and_then(|word| word.parse::<i64>().ok()).unwrap_or(0);
    let hex = words.get(4).copied().unwrap_or("-");
    let coverage = if hex == "-" {
        Vec::new()
    } else {
        (0..hex.len() / 2).filter_map(|index| u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()).collect()
    };

    ReferenceBitmap {
        left: number_at(0),
        top: number_at(1),
        width: number_at(2) as usize,
        rows: number_at(3) as usize,
        coverage,
    }
}

pub fn reference_sizes() -> Vec<ReferenceSize> {
    let mut sizes: Vec<ReferenceSize> = Vec::new();

    for line in REFERENCE_TEXT.lines() {
        let (label, rest) = line.split_once(' ').unwrap_or((line, ""));
        let Some(size) = sizes.last_mut().filter(|_| label != "size") else {
            if label == "size" {
                let values = numbers(rest);
                sizes.push(ReferenceSize {
                    size_pixels: values[0],
                    x_scale: values[1],
                    y_scale: values[2],
                    x_ppem: values[3],
                    ascender: values[4],
                    descender: values[5],
                    height: values[6],
                    ..ReferenceSize::default()
                });
            }

            continue;
        };

        match label {
            "normalized" => size.normalized = numbers(rest),
            "glyph" => {
                let values = numbers(rest);
                size.glyphs.push(ReferenceGlyph {
                    character: values[1] as u32,
                    glyph_index: values[2] as u32,
                    ..ReferenceGlyph::default()
                });
            }
            _ => {
                let Some(glyph) = size.glyphs.last_mut() else { continue };

                match label {
                    "unscaled" => glyph.unscaled = outline_from(rest),
                    "unscaled_advance" => glyph.unscaled_advance = numbers(rest)[0],
                    "advance" => {
                        let values = numbers(rest);

                        glyph.advance_x = values[0];
                        glyph.linear_horizontal_advance = values[1];
                        glyph.lsb_delta = values[2];
                        glyph.rsb_delta = values[3];
                    }
                    "hinted" => glyph.hinted = outline_from(rest),
                    "bitmap" => glyph.bitmap = bitmap_from(rest),
                    _ => {}
                }
            }
        }
    }

    sizes
}
