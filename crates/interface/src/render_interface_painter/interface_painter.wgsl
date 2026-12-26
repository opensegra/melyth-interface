struct Viewport {
    size_pixels: vec4<f32>,
}

@group(0) @binding(0) var<uniform> viewport: Viewport;
@group(0) @binding(1) var glyph_atlas: texture_2d<f32>;
@group(0) @binding(2) var icon_atlas: texture_2d<f32>;
@group(0) @binding(3) var atlas_sampler: sampler;
@group(1) @binding(0) var picture_texture: texture_2d<f32>;

struct PaintInstance {
    @location(0) shape_pixels: vec4<f32>,
    @location(1) corner_radii_pixels: vec4<f32>,
    @location(2) fill_top: vec4<f32>,
    @location(3) fill_bottom: vec4<f32>,
    @location(4) outline: vec4<f32>,
    @location(5) emboss: vec4<f32>,
    @location(6) atlas_uv: vec4<f32>,
    @location(7) clip_pixels: vec4<f32>,
    @location(8) shape_parameters: vec4<f32>,
}

struct PaintVarying {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) pixel_point: vec2<f32>,
    @location(1) atlas_point: vec2<f32>,
    @location(2) @interpolate(flat) shape_pixels: vec4<f32>,
    @location(3) @interpolate(flat) corner_radii_pixels: vec4<f32>,
    @location(4) @interpolate(flat) fill_top: vec4<f32>,
    @location(5) @interpolate(flat) fill_bottom: vec4<f32>,
    @location(6) @interpolate(flat) outline: vec4<f32>,
    @location(7) @interpolate(flat) emboss: vec4<f32>,
    @location(8) @interpolate(flat) clip_pixels: vec4<f32>,
    @location(9) @interpolate(flat) shape_parameters: vec4<f32>,
    @location(10) @interpolate(flat) atlas_steps: vec4<f32>,
}

const SHAPE_ROUND_BOX: u32 = 0u;
const SHAPE_LINE: u32 = 1u;
const SHAPE_GLYPH: u32 = 2u;
const SHAPE_ICON: u32 = 3u;
const SHAPE_PICTURE: u32 = 4u;
const SHAPE_TRIANGLE: u32 = 5u;
const SHAPE_PICTURE_TRIANGLE: u32 = 6u;
const SHAPE_MENU_CHEVRON: u32 = 7u;
const SHAPE_HORIZONTAL_FADE: u32 = 8u;
const ICON_LIGHTNESS_UNDER_DARK_TINT: f32 = 0.6;

fn shape_code(shape_parameters: vec4<f32>) -> u32 {
    return u32(shape_parameters.x + 0.5);
}

fn line_direction(shape_pixels: vec4<f32>) -> vec2<f32> {
    let span = shape_pixels.zw - shape_pixels.xy;
    let span_length = length(span);
    if span_length < 0.0001 {
        return vec2<f32>(1.0, 0.0);
    }

    return span / span_length;
}

fn quad_pixel_point(instance: PaintInstance, corner: vec2<f32>) -> vec2<f32> {
    let shape = shape_code(instance.shape_parameters);
    let reach = instance.shape_parameters.w;
    if shape == SHAPE_TRIANGLE || shape == SHAPE_PICTURE_TRIANGLE || shape == SHAPE_MENU_CHEVRON {
        if corner.y > 0.5 {
            return instance.corner_radii_pixels.xy;
        }

        return mix(instance.shape_pixels.xy, instance.shape_pixels.zw, corner.x);
    }
    if shape == SHAPE_LINE {
        let direction = line_direction(instance.shape_pixels);
        let normal = vec2<f32>(-direction.y, direction.x);
        let span_length = length(instance.shape_pixels.zw - instance.shape_pixels.xy);
        let along = mix(-1.0, span_length + 1.0, corner.x);
        let across = mix(-reach, reach, corner.y);
        return instance.shape_pixels.xy + direction * along + normal * across;
    }

    let quad_min = instance.shape_pixels.xy - vec2<f32>(reach);
    let quad_max = instance.shape_pixels.zw + vec2<f32>(reach);

    return mix(quad_min, quad_max, corner);
}

fn turned_corner(corner: vec2<f32>, quarter_turns: u32) -> vec2<f32> {
    switch quarter_turns {
        case 1u: {
            return vec2<f32>(corner.y, 1.0 - corner.x);
        }
        case 2u: {
            return vec2<f32>(1.0 - corner.x, 1.0 - corner.y);
        }
        case 3u: {
            return vec2<f32>(1.0 - corner.y, corner.x);
        }
        default: {
            return corner;
        }
    }
}

fn picture_rect_point(picture_rect: vec4<f32>, pixel_point: vec2<f32>) -> vec2<f32> {
    let size = max(picture_rect.zw - picture_rect.xy, vec2<f32>(0.0001));

    return (pixel_point - picture_rect.xy) / size;
}

@vertex
fn interface_vs(@builtin(vertex_index) vertex_index: u32, instance: PaintInstance) -> PaintVarying {
    let corner = vec2<f32>(f32(vertex_index & 1u), f32(vertex_index >> 1u));
    let pixel_point = quad_pixel_point(instance, corner);
    let device_point = vec2<f32>(
        pixel_point.x / viewport.size_pixels.x * 2.0 - 1.0,
        1.0 - pixel_point.y / viewport.size_pixels.y * 2.0,
    );

    var painted: PaintVarying;
    painted.clip_position = vec4<f32>(device_point, 0.0, 1.0);
    painted.pixel_point = pixel_point;
    painted.atlas_point = mix(instance.atlas_uv.xy, instance.atlas_uv.zw, corner);
    if shape_code(instance.shape_parameters) == SHAPE_GLYPH {
        let size_pixels = max(instance.shape_pixels.zw - instance.shape_pixels.xy, vec2<f32>(1.0));
        let turns = u32(instance.shape_parameters.y + 0.5);
        let atlas_size = instance.atlas_uv.zw - instance.atlas_uv.xy;
        let origin = turned_corner(vec2<f32>(0.0), turns);
        let across = turned_corner(vec2<f32>(1.0 / size_pixels.x, 0.0), turns) - origin;
        let down = turned_corner(vec2<f32>(0.0, 1.0 / size_pixels.y), turns) - origin;
        let reached = turned_corner((pixel_point - instance.shape_pixels.xy) / size_pixels, turns);
        painted.atlas_point = instance.atlas_uv.xy + atlas_size * reached;
        painted.atlas_steps = vec4<f32>(atlas_size * across, atlas_size * down);
    }
    if shape_code(instance.shape_parameters) == SHAPE_MENU_CHEVRON {
        painted.atlas_point = select(
            mix(instance.atlas_uv.xy, instance.atlas_uv.zw, corner.x),
            instance.emboss.xy,
            corner.y > 0.5,
        );
    }
    if shape_code(instance.shape_parameters) == SHAPE_PICTURE_TRIANGLE {
        let inside = picture_rect_point(instance.fill_bottom, pixel_point);
        painted.atlas_point = mix(instance.atlas_uv.xy, instance.atlas_uv.zw, inside);
    }
    if shape_code(instance.shape_parameters) == SHAPE_ICON {
        let size_pixels = max(instance.shape_pixels.zw - instance.shape_pixels.xy, vec2<f32>(1.0));
        let pixel = (instance.atlas_uv.zw - instance.atlas_uv.xy) / size_pixels;
        painted.atlas_steps = vec4<f32>(pixel.x, 0.0, 0.0, pixel.y);
    }
    painted.shape_pixels = instance.shape_pixels;
    painted.corner_radii_pixels = instance.corner_radii_pixels;
    painted.fill_top = instance.fill_top;
    painted.fill_bottom = instance.fill_bottom;
    painted.outline = instance.outline;
    painted.emboss = instance.emboss;
    painted.clip_pixels = instance.clip_pixels;
    painted.shape_parameters = instance.shape_parameters;

    return painted;
}

fn premultiplied(colour: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(colour.rgb * colour.a, colour.a);
}

fn round_box_colour(painted: PaintVarying) -> vec4<f32> {
    let rect_min = painted.shape_pixels.xy;
    let rect_max = painted.shape_pixels.zw;
    let half_size = 0.5 * (rect_max - rect_min);
    let local_point = painted.pixel_point - 0.5 * (rect_min + rect_max);
    let radii = painted.corner_radii_pixels;
    var radius = select(radii.x, radii.y, local_point.x > 0.0);
    if local_point.y > 0.0 {
        radius = select(radii.w, radii.z, local_point.x > 0.0);
    }

    let corner_offset = abs(local_point) - half_size + vec2<f32>(radius);
    let outside_distance = length(max(corner_offset, vec2<f32>(0.0)))
        + min(max(corner_offset.x, corner_offset.y), 0.0) - radius;
    let inside_distance = -outside_distance;
    let outline_width = painted.shape_parameters.y;
    let emboss_width = painted.shape_parameters.z;
    let corner_fade = select(1.0, clamp((half_size.x - abs(local_point.x)) / radius, 0.0, 1.0), radius > 0.0);
    let emboss_reach = select(0.0, emboss_width * corner_fade, local_point.y > 0.0);
    let shape_mask = smoothstep(-0.5, 0.5, inside_distance);
    let fill_mask = smoothstep(-0.5, 0.5, inside_distance - outline_width);
    let emboss_extent = smoothstep(-0.5, 0.5, inside_distance + emboss_reach);
    let outline_mask = max(shape_mask - fill_mask, 0.0);
    let emboss_mask = max(emboss_extent - shape_mask, 0.0);
    let shade = clamp((painted.pixel_point.y - rect_min.y) / max(rect_max.y - rect_min.y, 0.0001), 0.0, 1.0);
    let fill = mix(painted.fill_top, painted.fill_bottom, shade);

    return premultiplied(fill) * fill_mask + premultiplied(painted.outline) * outline_mask
        + premultiplied(painted.emboss) * emboss_mask;
}

fn menu_chevron_colour(painted: PaintVarying) -> vec4<f32> {
    let bar_size = painted.outline.xy;
    let radius = painted.outline.z;
    let bar_point = painted.atlas_point;
    var sdf_point = bar_point;
    if bar_point.x > bar_size.x * 0.5 {
        sdf_point.x = bar_size.x - bar_point.x;
    }
    if bar_point.y > bar_size.y * 0.5 {
        sdf_point.y = bar_size.y - bar_point.y;
    }

    sdf_point = sdf_point - vec2<f32>(radius);
    let inner_distance = max(0.0, min(sdf_point.x, sdf_point.y));
    let outer_distance = -length(min(sdf_point, vec2<f32>(0.0)));
    let distance = inner_distance + outer_distance + radius;

    return premultiplied(painted.fill_top) * smoothstep(-0.5, 0.5, distance);
}

fn line_colour(painted: PaintVarying) -> vec4<f32> {
    let direction = line_direction(painted.shape_pixels);
    let normal = vec2<f32>(-direction.y, direction.x);
    let span_length = length(painted.shape_pixels.zw - painted.shape_pixels.xy);
    let offset = painted.pixel_point - painted.shape_pixels.xy;
    let along = dot(offset, direction);
    let across = abs(dot(offset, normal));
    let width_coverage = clamp(0.5 * painted.shape_parameters.y + 0.5 - across, 0.0, 1.0);
    let length_coverage = clamp(min(along, span_length - along) + 0.5, 0.0, 1.0);

    return premultiplied(painted.fill_top) * (width_coverage * length_coverage);
}

fn circle_coverage(painted: PaintVarying) -> f32 {
    let radius = painted.shape_parameters.y;
    if radius <= 0.0 {
        return 1.0;
    }

    return clamp(radius - distance(painted.pixel_point, painted.corner_radii_pixels.xy) + 0.5, 0.0, 1.0);
}

fn picture_colour(painted: PaintVarying, origin: vec2<f32>) -> vec4<f32> {
    let texel = textureSampleLevel(picture_texture, atlas_sampler, painted.atlas_point, 0.0);
    let shown = premultiplied(texel * painted.fill_top);
    let checker_size = painted.shape_parameters.z;
    if checker_size <= 0.0 {
        return shown;
    }

    let cell = floor(max(painted.pixel_point - origin, vec2<f32>(0.0)) / checker_size);
    let odd_cell = (u32(cell.x) + u32(cell.y)) % 2u == 1u;
    let checker = select(painted.outline, painted.emboss, odd_cell);
    let under = premultiplied(vec4<f32>(checker.rgb, checker.a * painted.fill_top.a));

    return shown + under * (1.0 - shown.a);
}

fn glyph_coverage_at(painted: PaintVarying, offset_pixels: vec2<f32>) -> f32 {
    let steps = painted.atlas_steps;
    let atlas_point = painted.atlas_point + steps.xy * offset_pixels.x + steps.zw * offset_pixels.y;
    let slot = painted.corner_radii_pixels;
    if any(atlas_point < slot.xy) || any(atlas_point > slot.zw) {
        return 0.0;
    }

    return textureSampleLevel(glyph_atlas, atlas_sampler, atlas_point, 0.0).r;
}

fn small_blur_weight(column: i32, row: i32) -> f32 {
    return f32((2 - abs(column)) * (2 - abs(row))) / 16.0;
}

fn large_blur_weight(column: i32, row: i32) -> f32 {
    let near = min(abs(column), abs(row));
    let far = max(abs(column), abs(row));
    if far == 0 {
        return 8.0 / 80.0;
    }
    if far == 1 {
        return select(5.0, 6.0, near == 0) / 80.0;
    }

    return select(2.0, 1.0, near == 2) / 80.0;
}

fn shadow_coverage(painted: PaintVarying) -> f32 {
    let kind = u32(painted.shape_parameters.z + 0.5);
    let is_outline = kind >= 6u;
    let is_large = kind == 5u;
    let radius = select(1, 2, is_large);
    var blurred = 0.0;
    var widest = 0.0;
    for (var row = -radius; row <= radius; row++) {
        for (var column = -radius; column <= radius; column++) {
            let neighbour = vec2<f32>(f32(column), f32(row)) - painted.emboss.xy;
            let coverage = glyph_coverage_at(painted, neighbour);
            let weight = select(small_blur_weight(column, row), large_blur_weight(column, row), is_large);
            blurred += coverage * weight;
            widest = max(widest, coverage);
        }
    }

    return select(blurred, widest, is_outline);
}

fn glyph_colour(painted: PaintVarying) -> vec4<f32> {
    let front = premultiplied(painted.fill_top) * glyph_coverage_at(painted, vec2<f32>(0.0));
    if painted.shape_parameters.z < 0.5 {
        return front;
    }

    return front + premultiplied(painted.outline) * (shadow_coverage(painted) * (1.0 - front.a));
}

fn desaturated(colour: vec3<f32>, amount: f32) -> vec3<f32> {
    return mix(colour, vec3<f32>(dot(colour, vec3<f32>(0.2126, 0.7152, 0.0722))), amount);
}

fn icon_coverage_around(atlas_point: vec2<f32>, pixel: vec2<f32>) -> f32 {
    var widest = 0.0;
    for (var row = -1; row <= 1; row++) {
        for (var column = -1; column <= 1; column++) {
            let neighbour = atlas_point + pixel * vec2<f32>(f32(column), f32(row));
            widest = max(widest, textureSampleLevel(icon_atlas, atlas_sampler, neighbour, 0.0).a);
        }
    }

    return widest;
}

fn icon_colour(painted: PaintVarying) -> vec4<f32> {
    let texel = textureSampleLevel(icon_atlas, atlas_sampler, painted.atlas_point, 0.0);
    let colouring = painted.shape_parameters.z;
    var shown = tinted_icon(texel, painted.fill_top);
    if colouring < 0.0 {
        shown = vec4<f32>(painted.fill_top.rgb, texel.a * painted.fill_top.a);
    } else {
        shown = vec4<f32>(desaturated(shown.rgb, colouring), shown.a);
    }

    let front = premultiplied(shown);
    let outline_strength = painted.shape_parameters.y;
    if outline_strength <= 0.0 {
        return front;
    }

    let border = icon_coverage_around(painted.atlas_point, vec2<f32>(painted.atlas_steps.x, painted.atlas_steps.w)) * outline_strength;

    return front + vec4<f32>(0.0, 0.0, 0.0, border * (1.0 - front.a));
}

fn tinted_icon(texel: vec4<f32>, tint: vec4<f32>) -> vec4<f32> {
    let brightest = max(texel.r, max(texel.g, texel.b));
    let dimmest = min(texel.r, min(texel.g, texel.b));
    let colourfulness = (brightest - dimmest) / max(brightest, 0.001);
    let keeps_hue = smoothstep(0.1, 0.4, colourfulness);
    let tint_lightness = dot(tint.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let kept_colour = texel.rgb * mix(ICON_LIGHTNESS_UNDER_DARK_TINT, 1.0, tint_lightness);

    return vec4<f32>(mix(texel.rgb * tint.rgb, kept_colour, keeps_hue), texel.a * tint.a);
}

@fragment
fn interface_fs(painted: PaintVarying) -> @location(0) vec4<f32> {
    let frag_point = painted.clip_position.xy;
    let clip = painted.clip_pixels;
    if frag_point.x < clip.x || frag_point.y < clip.y || frag_point.x >= clip.z || frag_point.y >= clip.w {
        discard;
    }

    let shape = shape_code(painted.shape_parameters);
    if shape == SHAPE_ROUND_BOX {
        return round_box_colour(painted);
    }
    if shape == SHAPE_LINE {
        return line_colour(painted);
    }
    if shape == SHAPE_TRIANGLE {
        return premultiplied(painted.fill_top);
    }
    if shape == SHAPE_MENU_CHEVRON {
        return menu_chevron_colour(painted);
    }
    if shape == SHAPE_HORIZONTAL_FADE {
        let span = max(painted.shape_pixels.z - painted.shape_pixels.x, 0.0001);
        let across = clamp((painted.pixel_point.x - painted.shape_pixels.x) / span, 0.0, 1.0);
        return premultiplied(mix(painted.fill_top, painted.fill_bottom, across));
    }
    if shape == SHAPE_PICTURE {
        return picture_colour(painted, painted.shape_pixels.xy) * circle_coverage(painted);
    }
    if shape == SHAPE_PICTURE_TRIANGLE {
        return picture_colour(painted, painted.fill_bottom.xy);
    }
    if shape == SHAPE_GLYPH {
        return glyph_colour(painted);
    }

    return icon_colour(painted);
}
