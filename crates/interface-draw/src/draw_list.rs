use std::collections::BTreeSet;

use crate::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundedCorners(pub u8);

impl RoundedCorners {
    pub const NONE: Self = Self(0);
    pub const TOP_LEFT: Self = Self(1);
    pub const TOP_RIGHT: Self = Self(2);
    pub const BOTTOM_RIGHT: Self = Self(4);
    pub const BOTTOM_LEFT: Self = Self(8);
    pub const ALL: Self = Self(15);
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoundBox {
    pub rect: PointRect,
    pub radius_points: f32,
    pub corners: RoundedCorners,
    pub fill_top: Rgba,
    pub fill_bottom: Rgba,
    pub outline: Rgba,
    pub emboss: Option<Rgba>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextStyle {
    #[default]
    Widget,
    PanelTitle,
    Tooltip,
    Plain,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub baseline_origin: RegionPoint,
    pub text: String,
    pub size_points: f32,
    pub colour: Rgba,
    pub clip: Option<PointRect>,
    pub style: TextStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IconMark {
    pub rect: PointRect,
    pub icon: String,
    pub tint: Rgba,
    pub is_idle_tool: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextFace {
    #[default]
    Interface,
    Monospace,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StyledTextRun {
    pub run: TextRun,
    pub face: TextFace,
    pub quarter_turns: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PictureId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct PictureMark {
    pub rect: PointRect,
    pub picture: PictureId,
    pub tint: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PictureMask {
    Polygon(Vec<RegionPoint>),
    Circle { centre: RegionPoint, radius_points: f32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskedPictureMark {
    pub mark: PictureMark,
    pub mask: PictureMask,
    pub outside_tint: Option<Rgba>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilledPolygon {
    pub points: Vec<RegionPoint>,
    pub colour: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalFade {
    pub rect: PointRect,
    pub left: Rgba,
    pub right: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuChevron {
    pub button: PointRect,
    pub colour: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineSegment {
    pub from: RegionPoint,
    pub to: RegionPoint,
    pub width_points: f32,
    pub colour: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawItem {
    RoundBox(RoundBox),
    Text(TextRun),
    Icon(IconMark),
    Line(LineSegment),
    StyledText(StyledTextRun),
    Picture(PictureMark),
    MaskedPicture(MaskedPictureMark),
    Polygon(FilledPolygon),
    MenuChevron(MenuChevron),
    HorizontalFade(HorizontalFade),
    ClipPush(PointRect),
    ClipPop,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawList {
    pub background: Option<Rgba>,
    pub items: Vec<DrawItem>,
}

impl DrawItem {
    pub fn moved_by(&self, by: RegionPoint) -> DrawItem {
        let rect = |rect: PointRect| PointRect::new(rect.x + by.x, rect.y + by.y, rect.width, rect.height);
        let point = |point: RegionPoint| RegionPoint { x: point.x + by.x, y: point.y + by.y };
        let text = |run: &TextRun| TextRun {
            baseline_origin: point(run.baseline_origin),
            clip: run.clip.map(rect),
            ..run.clone()
        };

        match self {
            DrawItem::RoundBox(shape) => DrawItem::RoundBox(RoundBox { rect: rect(shape.rect), ..shape.clone() }),
            DrawItem::Text(run) => DrawItem::Text(text(run)),
            DrawItem::Icon(mark) => DrawItem::Icon(IconMark { rect: rect(mark.rect), ..mark.clone() }),
            DrawItem::Line(segment) => {
                DrawItem::Line(LineSegment { from: point(segment.from), to: point(segment.to), ..segment.clone() })
            }
            DrawItem::StyledText(styled) => {
                DrawItem::StyledText(StyledTextRun { run: text(&styled.run), ..styled.clone() })
            }
            DrawItem::Picture(mark) => DrawItem::Picture(PictureMark { rect: rect(mark.rect), ..mark.clone() }),
            DrawItem::MaskedPicture(masked) => DrawItem::MaskedPicture(MaskedPictureMark {
                mark: PictureMark { rect: rect(masked.mark.rect), ..masked.mark.clone() },
                mask: match &masked.mask {
                    PictureMask::Polygon(points) => PictureMask::Polygon(points.iter().copied().map(point).collect()),
                    PictureMask::Circle { centre, radius_points } => {
                        PictureMask::Circle { centre: point(*centre), radius_points: *radius_points }
                    }
                },
                outside_tint: masked.outside_tint,
            }),
            DrawItem::Polygon(shape) => DrawItem::Polygon(FilledPolygon {
                points: shape.points.iter().copied().map(point).collect(),
                colour: shape.colour,
            }),
            DrawItem::MenuChevron(chevron) => {
                DrawItem::MenuChevron(MenuChevron { button: rect(chevron.button), colour: chevron.colour })
            }
            DrawItem::HorizontalFade(fade) => {
                DrawItem::HorizontalFade(HorizontalFade { rect: rect(fade.rect), ..*fade })
            }
            DrawItem::ClipPush(clip) => DrawItem::ClipPush(rect(*clip)),
            DrawItem::ClipPop => DrawItem::ClipPop,
        }
    }
}

impl DrawItem {
    pub fn faded_by(&self, alpha: f32) -> DrawItem {
        let faded = |colour: Rgba| Rgba { alpha: colour.alpha * alpha, ..colour };
        let text = |run: &TextRun| TextRun { colour: faded(run.colour), ..run.clone() };

        match self {
            DrawItem::RoundBox(shape) => DrawItem::RoundBox(RoundBox {
                fill_top: faded(shape.fill_top),
                fill_bottom: faded(shape.fill_bottom),
                outline: faded(shape.outline),
                emboss: shape.emboss.map(faded),
                ..shape.clone()
            }),
            DrawItem::Text(run) => DrawItem::Text(text(run)),
            DrawItem::Icon(mark) => DrawItem::Icon(IconMark { tint: faded(mark.tint), ..mark.clone() }),
            DrawItem::Line(segment) => DrawItem::Line(LineSegment { colour: faded(segment.colour), ..segment.clone() }),
            DrawItem::StyledText(styled) => {
                DrawItem::StyledText(StyledTextRun { run: text(&styled.run), ..styled.clone() })
            }
            DrawItem::Picture(mark) => DrawItem::Picture(PictureMark { tint: faded(mark.tint), ..mark.clone() }),
            DrawItem::MaskedPicture(masked) => DrawItem::MaskedPicture(MaskedPictureMark {
                mark: PictureMark { tint: faded(masked.mark.tint), ..masked.mark.clone() },
                mask: masked.mask.clone(),
                outside_tint: masked.outside_tint.map(faded),
            }),
            DrawItem::Polygon(shape) => {
                DrawItem::Polygon(FilledPolygon { colour: faded(shape.colour), points: shape.points.clone() })
            }
            DrawItem::MenuChevron(chevron) => {
                DrawItem::MenuChevron(MenuChevron { button: chevron.button, colour: faded(chevron.colour) })
            }
            DrawItem::HorizontalFade(fade) => {
                DrawItem::HorizontalFade(HorizontalFade { left: faded(fade.left), right: faded(fade.right), ..*fade })
            }
            DrawItem::ClipPush(clip) => DrawItem::ClipPush(*clip),
            DrawItem::ClipPop => DrawItem::ClipPop,
        }
    }

    pub fn shown_picture(&self) -> Option<PictureId> {
        match self {
            DrawItem::Picture(mark) => Some(mark.picture),
            DrawItem::MaskedPicture(masked) => Some(masked.mark.picture),
            _ => None,
        }
    }
}

impl DrawList {
    pub fn push(&mut self, draw_item: DrawItem) {
        self.items.push(draw_item);
    }

    pub fn icon_names(&self) -> BTreeSet<String> {
        self.items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Icon(mark) => Some(mark.icon.clone()),
                _ => None,
            })
            .collect()
    }
}
