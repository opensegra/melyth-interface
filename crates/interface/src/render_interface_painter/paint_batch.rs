use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use crate::glyph_atlas::GlyphAtlas;
use crate::glyph_atlas::text_style_look::text_style_shadow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, FilledPolygon, IconMark, LineSegment, MaskedPictureMark, PictureId, PictureMark, PictureMask,
    RoundBox, RoundedCorners, TextFace, TextRun,
};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::layout::icon_classes::{
    AUTO_KEYING_ICON, auto_keying_colour, icon_alpha, icon_outline_strength, idle_tool_desaturation,
};
use crate::render_interface_painter::colour_space::TargetColourSpace;
use crate::render_interface_painter::menu_chevron_instances::chevron_triangles;
use crate::render_interface_painter::paint_instance::{PaintInstance, PaintShape};
use crate::render_interface_painter::picture_textures::PictureTextures;
use crate::render_interface_painter::pixel_clip::{PixelClip, PixelClipStack, PixelScissor};
use crate::render_interface_painter::polygon_triangulation::PolygonTriangulation;
use crate::render_interface_painter::quarter_turns::QuarterTurns;

const OUTLINE_WIDTH_POINTS: f32 = 1.0;
const RECOLOURED_ICON: f32 = -1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintFrame {
    pub size_pixels: (u32, u32),
    pub pixels_per_point: f32,
    pub colour_space: TargetColourSpace,
}

#[derive(Clone, Copy)]
pub struct PaintSources<'sources> {
    pub icons: &'sources HashMap<String, [f32; 4]>,
    pub pictures: &'sources PictureTextures,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaintSegment {
    pub scissor: PixelScissor,
    pub instances: Range<u32>,
    pub picture: Option<PictureId>,
}

#[derive(Debug, Default)]
pub struct PaintBatch {
    pub instances: Vec<PaintInstance>,
    pub segments: Vec<PaintSegment>,
    clip_stack: PixelClipStack,
    pub missing_icons: BTreeSet<String>,
    pub missing_pictures: BTreeSet<PictureId>,
    polygon_points: Vec<(f32, f32)>,
    triangulation: PolygonTriangulation,
}

impl PaintBatch {
    pub fn collect_list(&mut self, list: &DrawList, atlas: &mut GlyphAtlas, sources: PaintSources, frame: PaintFrame) {
        self.instances.clear();
        self.segments.clear();
        self.clip_stack.restart(frame.size_pixels);

        for draw_item in &list.items {
            match draw_item {
                DrawItem::RoundBox(round_box) => self.push_round_box(round_box, frame),
                DrawItem::Text(text_run) => {
                    self.push_text_run(text_run, (TextFace::Interface, QuarterTurns::default()), atlas, frame);
                }
                DrawItem::Icon(icon_mark) => self.push_icon(icon_mark, sources.icons, frame),
                DrawItem::Line(line_segment) => self.push_line(line_segment, frame),
                DrawItem::StyledText(styled) => {
                    let turns = QuarterTurns::from_count(styled.quarter_turns);

                    self.push_text_run(&styled.run, (styled.face, turns), atlas, frame);
                }
                DrawItem::Picture(picture_mark) => self.push_picture(picture_mark, sources.pictures, frame),
                DrawItem::MaskedPicture(masked) => self.push_masked_picture(masked, sources.pictures, frame),
                DrawItem::Polygon(polygon) => self.push_polygon(polygon, frame),
                DrawItem::MenuChevron(chevron) => {
                    for triangle in chevron_triangles(chevron, frame.pixels_per_point, frame.colour_space) {
                        self.push_instance(triangle.instance, triangle.bounds, None, None);
                    }
                }
                DrawItem::HorizontalFade(fade) => {
                    let rect = PixelClip::from_points(fade.rect, frame.pixels_per_point);
                    let instance = PaintInstance {
                        shape_pixels: rect.as_shader_rect(),
                        fill_top: frame.colour_space.shader_colour(fade.left),
                        fill_bottom: frame.colour_space.shader_colour(fade.right),
                        shape_parameters: [PaintShape::HorizontalFade.shader_code(), 0.0, 0.0, 0.0],
                        ..PaintInstance::default()
                    };

                    self.push_instance(instance, rect, None, None);
                }
                DrawItem::ClipPush(rect) => {
                    self.clip_stack.push(PixelClip::from_points(*rect, frame.pixels_per_point));
                }
                DrawItem::ClipPop => self.clip_stack.pop(),
            }
        }
    }

    fn push_round_box(&mut self, round_box: &RoundBox, frame: PaintFrame) {
        let scale = frame.pixels_per_point;
        let rect = PixelClip::from_points(round_box.rect, scale);
        let largest_radius_pixels = 0.5 * (rect.max_x - rect.min_x).min(rect.max_y - rect.min_y);
        let radius_pixels = (round_box.radius_points * scale).clamp(0.0, largest_radius_pixels.max(0.0));
        let corner_radius = |corner: RoundedCorners| {
            if round_box.corners.0 & corner.0 != 0 {
                return radius_pixels;
            }

            0.0
        };
        let outline_width_pixels = if round_box.outline.alpha > 0.0 { OUTLINE_WIDTH_POINTS * scale } else { 0.0 };
        let emboss_width_pixels = if round_box.emboss.is_some() { OUTLINE_WIDTH_POINTS * scale } else { 0.0 };
        let reach_pixels = outline_width_pixels + emboss_width_pixels + 1.0;
        let bounds = PixelClip {
            min_x: rect.min_x - reach_pixels,
            min_y: rect.min_y - reach_pixels,
            max_x: rect.max_x + reach_pixels,
            max_y: rect.max_y + reach_pixels,
        };
        let colour_space = frame.colour_space;
        let instance = PaintInstance {
            shape_pixels: rect.as_shader_rect(),
            corner_radii_pixels: [
                corner_radius(RoundedCorners::TOP_LEFT),
                corner_radius(RoundedCorners::TOP_RIGHT),
                corner_radius(RoundedCorners::BOTTOM_RIGHT),
                corner_radius(RoundedCorners::BOTTOM_LEFT),
            ],
            fill_top: colour_space.shader_colour(round_box.fill_top),
            fill_bottom: colour_space.shader_colour(round_box.fill_bottom),
            outline: colour_space.shader_colour(round_box.outline),
            emboss: colour_space.shader_colour(round_box.emboss.unwrap_or(Rgba::new(0.0, 0.0, 0.0, 0.0))),
            atlas_uv: [0.0; 4],
            clip_pixels: [0.0; 4],
            shape_parameters: [
                PaintShape::RoundBox.shader_code(),
                outline_width_pixels,
                emboss_width_pixels,
                reach_pixels,
            ],
        };

        self.push_instance(instance, bounds, None, None);
    }

    fn push_line(&mut self, line_segment: &LineSegment, frame: PaintFrame) {
        let scale = frame.pixels_per_point;
        let width_pixels = line_segment.width_points * scale;
        let reach_pixels = 0.5 * width_pixels + 1.0;
        let from_x = line_segment.from.x * scale;
        let from_y = line_segment.from.y * scale;
        let to_x = line_segment.to.x * scale;
        let to_y = line_segment.to.y * scale;
        let bounds = PixelClip {
            min_x: from_x.min(to_x) - reach_pixels,
            min_y: from_y.min(to_y) - reach_pixels,
            max_x: from_x.max(to_x) + reach_pixels,
            max_y: from_y.max(to_y) + reach_pixels,
        };
        let colour = frame.colour_space.shader_colour(line_segment.colour);
        let instance = PaintInstance {
            shape_pixels: [from_x, from_y, to_x, to_y],
            fill_top: colour,
            fill_bottom: colour,
            shape_parameters: [PaintShape::Line.shader_code(), width_pixels, 0.0, reach_pixels],
            ..PaintInstance::default()
        };

        self.push_instance(instance, bounds, None, None);
    }

    fn push_text_run(
        &mut self,
        text_run: &TextRun,
        (face, turns): (TextFace, QuarterTurns),
        atlas: &mut GlyphAtlas,
        frame: PaintFrame,
    ) {
        let scale = frame.pixels_per_point;
        let colour = frame.colour_space.shader_colour(text_run.colour);
        let run_clip = text_run.clip.map(|rect| PixelClip::from_points(rect, scale));
        let pivot = ((text_run.baseline_origin.x * scale).round(), (text_run.baseline_origin.y * scale).round());
        let glyph_quads = if turns.is_upright() || text_run.clip.is_none() {
            atlas.glyph_quads_in(face, text_run)
        } else {
            atlas.glyph_quads_in(face, &TextRun { clip: None, ..text_run.clone() })
        };

        let shadow = text_style_shadow(text_run.style);
        let (shadow_kind, reach_pixels) = shadow.map_or((0.0, 0.0), |cast| (cast.kind, cast.reach_pixels));
        let shadow_offset = shadow.map_or([0.0; 2], |cast| cast.offset_pixels);
        let shadow_colour = shadow.map_or([0.0; 4], |cast| {
            let alpha = cast.colour.alpha * text_run.colour.alpha;

            frame.colour_space.shader_colour(Rgba { alpha, ..cast.colour })
        });

        for glyph_quad in glyph_quads {
            let rect = turns.turned_rect(PixelClip::from_points(glyph_quad.rect, scale), pivot);
            let bounds = PixelClip {
                min_x: rect.min_x - reach_pixels,
                min_y: rect.min_y - reach_pixels,
                max_x: rect.max_x + reach_pixels,
                max_y: rect.max_y + reach_pixels,
            };
            let instance = PaintInstance {
                shape_pixels: rect.as_shader_rect(),
                corner_radii_pixels: glyph_quad.atlas_uv,
                outline: shadow_colour,
                emboss: [shadow_offset[0], shadow_offset[1], 0.0, 0.0],
                fill_top: colour,
                fill_bottom: colour,
                atlas_uv: glyph_quad.atlas_uv,
                shape_parameters: [PaintShape::Glyph.shader_code(), turns.shader_code(), shadow_kind, reach_pixels],
                ..PaintInstance::default()
            };

            self.push_instance(instance, bounds, run_clip, None);
        }
    }

    fn picture_instance(
        &mut self,
        mark: &PictureMark,
        pictures: &PictureTextures,
        frame: PaintFrame,
    ) -> Option<PaintInstance> {
        let Some(shown) = pictures.shown(mark.picture) else {
            self.missing_pictures.insert(mark.picture);

            return None;
        };

        let scale = frame.pixels_per_point;
        let rect = PixelClip::from_points(mark.rect, scale);
        let tint = frame.colour_space.shader_colour(mark.tint);
        let theme = drawn_theme();
        let checker_size_pixels = if shown.shows_transparency { theme.checker_points * scale } else { 0.0 };

        Some(PaintInstance {
            shape_pixels: rect.as_shader_rect(),
            fill_top: tint,
            fill_bottom: tint,
            outline: frame.colour_space.shader_colour(theme.checker_primary),
            emboss: frame.colour_space.shader_colour(theme.checker_secondary),
            atlas_uv: [0.0, 0.0, 1.0, 1.0],
            shape_parameters: [PaintShape::Picture.shader_code(), 0.0, checker_size_pixels, 0.0],
            ..PaintInstance::default()
        })
    }

    fn push_picture(&mut self, picture_mark: &PictureMark, pictures: &PictureTextures, frame: PaintFrame) {
        let Some(instance) = self.picture_instance(picture_mark, pictures, frame) else { return };

        let rect = PixelClip::from_points(picture_mark.rect, frame.pixels_per_point);

        self.push_instance(instance, rect, None, Some(picture_mark.picture));
    }

    fn push_masked_picture(&mut self, masked: &MaskedPictureMark, pictures: &PictureTextures, frame: PaintFrame) {
        let Some(instance) = self.picture_instance(&masked.mark, pictures, frame) else { return };

        let scale = frame.pixels_per_point;
        let rect = PixelClip::from_points(masked.mark.rect, scale);
        let picture = Some(masked.mark.picture);

        if let Some(outside) = masked.outside_tint {
            let outside = frame.colour_space.shader_colour(outside);

            self.push_instance(
                PaintInstance { fill_top: outside, fill_bottom: outside, ..instance },
                rect,
                None,
                picture,
            );
        }

        match &masked.mask {
            PictureMask::Circle { centre, radius_points } => {
                let radius_pixels = radius_points * scale;
                let centre_pixels = (centre.x * scale, centre.y * scale);
                let circle = PixelClip {
                    min_x: centre_pixels.0 - radius_pixels,
                    min_y: centre_pixels.1 - radius_pixels,
                    max_x: centre_pixels.0 + radius_pixels,
                    max_y: centre_pixels.1 + radius_pixels,
                };
                let circled = PaintInstance {
                    corner_radii_pixels: [centre_pixels.0, centre_pixels.1, 0.0, 0.0],
                    shape_parameters: [
                        PaintShape::Picture.shader_code(),
                        radius_pixels.max(0.0),
                        instance.shape_parameters[2],
                        0.0,
                    ],
                    ..instance
                };

                self.push_instance(circled, rect.intersected(&circle), None, picture);
            }
            PictureMask::Polygon(points) => self.push_picture_polygon(points, instance, picture, frame),
        }
    }

    fn push_picture_polygon(
        &mut self,
        polygon: &[RegionPoint],
        instance: PaintInstance,
        picture: Option<PictureId>,
        frame: PaintFrame,
    ) {
        if polygon.len() < 3 {
            return;
        }

        let scale = frame.pixels_per_point;
        let picture_rect = instance.shape_pixels;
        let mut points = std::mem::take(&mut self.polygon_points);
        let mut triangulation = std::mem::take(&mut self.triangulation);

        points.clear();
        points.extend(polygon.iter().map(|point| (point.x * scale, point.y * scale)));
        triangulation.triangulate(&points);
        for corners in &triangulation.triangles {
            let [first, second, third] = corners.map(|corner| points[corner]);
            let bounds = PixelClip {
                min_x: first.0.min(second.0).min(third.0),
                min_y: first.1.min(second.1).min(third.1),
                max_x: first.0.max(second.0).max(third.0),
                max_y: first.1.max(second.1).max(third.1),
            };
            let triangle = PaintInstance {
                shape_pixels: [first.0, first.1, second.0, second.1],
                corner_radii_pixels: [third.0, third.1, 0.0, 0.0],
                fill_bottom: picture_rect,
                shape_parameters: [PaintShape::PictureTriangle.shader_code(), 0.0, instance.shape_parameters[2], 0.0],
                ..instance
            };

            self.push_instance(triangle, bounds, None, picture);
        }

        self.polygon_points = points;
        self.triangulation = triangulation;
    }

    fn push_polygon(&mut self, polygon: &FilledPolygon, frame: PaintFrame) {
        if polygon.points.len() < 3 || polygon.colour.alpha <= 0.0 {
            return;
        }

        let scale = frame.pixels_per_point;
        let colour = frame.colour_space.shader_colour(polygon.colour);
        let mut points = std::mem::take(&mut self.polygon_points);
        let mut triangulation = std::mem::take(&mut self.triangulation);

        points.clear();
        points.extend(polygon.points.iter().map(|point| (point.x * scale, point.y * scale)));
        triangulation.triangulate(&points);
        for corners in &triangulation.triangles {
            let [first, second, third] = corners.map(|corner| points[corner]);
            let bounds = PixelClip {
                min_x: first.0.min(second.0).min(third.0),
                min_y: first.1.min(second.1).min(third.1),
                max_x: first.0.max(second.0).max(third.0),
                max_y: first.1.max(second.1).max(third.1),
            };
            let instance = PaintInstance {
                shape_pixels: [first.0, first.1, second.0, second.1],
                corner_radii_pixels: [third.0, third.1, 0.0, 0.0],
                fill_top: colour,
                fill_bottom: colour,
                shape_parameters: [PaintShape::Triangle.shader_code(), 0.0, 0.0, 0.0],
                ..PaintInstance::default()
            };

            self.push_instance(instance, bounds, None, None);
        }

        self.polygon_points = points;
        self.triangulation = triangulation;
    }

    fn push_icon(&mut self, icon_mark: &IconMark, icons: &HashMap<String, [f32; 4]>, frame: PaintFrame) {
        let Some(atlas_uv) = icons.get(&icon_mark.icon) else {
            if !self.missing_icons.contains(&icon_mark.icon) {
                self.missing_icons.insert(icon_mark.icon.clone());
            }

            return;
        };

        let rect = PixelClip::from_points(icon_mark.rect, frame.pixels_per_point);
        let is_recoloured = icon_mark.icon == AUTO_KEYING_ICON;
        let worn_tint =
            if is_recoloured { Rgba { alpha: icon_mark.tint.alpha, ..auto_keying_colour() } } else { icon_mark.tint };
        let shown_tint = Rgba { alpha: worn_tint.alpha * icon_alpha(), ..worn_tint };
        let tint = frame.colour_space.shader_colour(shown_tint);
        let colouring = match (is_recoloured, icon_mark.is_idle_tool) {
            (true, _) => RECOLOURED_ICON,
            (false, true) => idle_tool_desaturation(),
            (false, false) => 0.0,
        };
        let outline_strength = icon_outline_strength(&icon_mark.icon, shown_tint);
        let instance = PaintInstance {
            shape_pixels: rect.as_shader_rect(),
            fill_top: tint,
            fill_bottom: tint,
            atlas_uv: *atlas_uv,
            shape_parameters: [PaintShape::Icon.shader_code(), outline_strength, colouring, 0.0],
            ..PaintInstance::default()
        };

        self.push_instance(instance, rect, None, None);
    }

    fn push_instance(
        &mut self,
        mut instance: PaintInstance,
        bounds: PixelClip,
        own_clip: Option<PixelClip>,
        picture: Option<PictureId>,
    ) {
        let region_clip = self.clip_stack.current();
        let instance_clip = own_clip.map_or(region_clip, |clip| region_clip.intersected(&clip));
        if region_clip.is_empty() || instance_clip.is_empty() || !instance_clip.overlaps(&bounds) {
            return;
        }

        instance.clip_pixels = instance_clip.as_shader_rect();

        let scissor = region_clip.scissor();
        let instance_index = self.instances.len() as u32;

        self.instances.push(instance);

        match self.segments.last_mut() {
            Some(segment)
                if segment.scissor == scissor
                    && segment.instances.end == instance_index
                    && (picture.is_none() || segment.picture.is_none() || segment.picture == picture) =>
            {
                segment.instances.end = instance_index + 1;
                segment.picture = segment.picture.or(picture);
            }
            _ => self.segments.push(PaintSegment { scissor, instances: instance_index..instance_index + 1, picture }),
        }
    }
}
