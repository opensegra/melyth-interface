import sys

import freetype

SIZES_PIXELS = (18, 20, 22, 24, 26)
CHARACTERS = "".join(chr(code) for code in range(32, 127)) + "…—’×°·éü"
WEIGHT = 400.0
LIGHT_LOAD = freetype.FT_LOAD_TARGET_LIGHT | freetype.FT_LOAD_NO_BITMAP
UNSCALED_LOAD = freetype.FT_LOAD_NO_SCALE | freetype.FT_LOAD_NO_BITMAP


def outline_line(label, slot):
    outline = slot.outline
    count = outline.n_points
    points = " ".join(
        "%d,%d,%d" % (outline.points[index].x, outline.points[index].y, outline.tags[index] & 3)
        for index in range(count)
    )
    contours = " ".join(str(outline.contours[index]) for index in range(outline.n_contours))
    return "%s %d %s | %s | %d" % (label, count, points, contours, outline.flags)


def glyph_block(face, size_pixels, character):
    lines = []
    glyph_index = face.get_char_index(character)
    face.load_glyph(glyph_index, UNSCALED_LOAD)
    lines.append(outline_line("unscaled", face.glyph._FT_GlyphSlot.contents))
    lines.append("unscaled_advance %d" % face.glyph._FT_GlyphSlot.contents.advance.x)

    face.load_glyph(glyph_index, LIGHT_LOAD)
    slot = face.glyph._FT_GlyphSlot.contents
    lines.append("advance %d %d %d %d" % (slot.advance.x, slot.linearHoriAdvance, slot.lsb_delta, slot.rsb_delta))
    lines.append(outline_line("hinted", slot))

    face.glyph.render(freetype.FT_RENDER_MODE_NORMAL)
    bitmap = face.glyph.bitmap
    coverage = bytearray()
    for row in range(bitmap.rows):
        start = row * bitmap.pitch
        coverage.extend(bitmap.buffer[start : start + bitmap.width])
    lines.append(
        "bitmap %d %d %d %d %s"
        % (face.glyph.bitmap_left, face.glyph.bitmap_top, bitmap.width, bitmap.rows, coverage.hex() or "-")
    )
    return ["glyph %d %d %d" % (size_pixels, ord(character), glyph_index)] + lines


def main():
    font_path, output_path = sys.argv[1], sys.argv[2]
    face = freetype.Face(font_path)
    out = ["freetype %d.%d.%d" % freetype.version()]
    for size_pixels in SIZES_PIXELS:
        face.set_char_size(size_pixels * 64, 0, 72, 72)
        face.set_var_design_coords((float(size_pixels), WEIGHT))
        metrics = face.size
        out.append(
            "size %d %d %d %d %d %d %d"
            % (
                size_pixels,
                metrics.x_scale,
                metrics.y_scale,
                metrics.x_ppem,
                metrics.ascender,
                metrics.descender,
                metrics.height,
            )
        )
        out.append("normalized %s" % " ".join(str(int(round(value * 65536))) for value in face.get_var_blend_coords()))
        for character in CHARACTERS:
            out.extend(glyph_block(face, size_pixels, character))
    with open(output_path, "w") as handle:
        handle.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
