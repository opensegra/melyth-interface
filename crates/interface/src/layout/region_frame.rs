use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegionType {
    Header,
    ToolHeader,
    Tools,
    Ui,
    Window,
    Footer,
    Channels,
    NavigationBar,
    ToolProps,
    Execute,
    AssetShelf,
    AssetShelfHeader,
    Hud,
    Preview,
    Scrubbing,
}

impl RegionType {
    pub const ALL: [RegionType; 15] = [
        Self::Header,
        Self::ToolHeader,
        Self::Tools,
        Self::Ui,
        Self::Window,
        Self::Footer,
        Self::Channels,
        Self::NavigationBar,
        Self::ToolProps,
        Self::Execute,
        Self::AssetShelf,
        Self::AssetShelfHeader,
        Self::Hud,
        Self::Preview,
        Self::Scrubbing,
    ];

    pub fn reference_name(self) -> &'static str {
        match self {
            Self::Header => "HEADER",
            Self::ToolHeader => "TOOL_HEADER",
            Self::Tools => "TOOLS",
            Self::Ui => "UI",
            Self::Window => "WINDOW",
            Self::Footer => "FOOTER",
            Self::Channels => "CHANNELS",
            Self::NavigationBar => "NAVIGATION_BAR",
            Self::ToolProps => "TOOL_PROPS",
            Self::Execute => "EXECUTE",
            Self::AssetShelf => "ASSET_SHELF",
            Self::AssetShelfHeader => "ASSET_SHELF_HEADER",
            Self::Hud => "HUD",
            Self::Preview => "PREVIEW",
            Self::Scrubbing => "SCRUBBING",
        }
    }

    pub fn of_reference_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|region| region.reference_name() == name)
    }

    pub fn show_flag(self) -> Option<ChoiceWord> {
        let flag = match self {
            Self::Header => ChoiceWord::ShowRegionHeader,
            Self::ToolHeader => ChoiceWord::ShowRegionToolHeader,
            Self::Tools => ChoiceWord::ShowRegionToolbar,
            Self::Ui => ChoiceWord::ShowRegionUi,
            Self::Footer => ChoiceWord::ShowRegionFooter,
            Self::Channels => ChoiceWord::ShowRegionChannels,
            Self::ToolProps => ChoiceWord::ShowRegionToolProps,
            Self::AssetShelf => ChoiceWord::ShowRegionAssetShelf,
            Self::Hud => ChoiceWord::ShowRegionHud,
            Self::Window
            | Self::NavigationBar
            | Self::Execute
            | Self::AssetShelfHeader
            | Self::Preview
            | Self::Scrubbing => {
                return None;
            }
        };

        Some(flag)
    }

    pub fn parse_show_flag(flag: &str) -> Option<Self> {
        let word = ChoiceWord::parse_word(flag)?;

        Self::ALL.into_iter().find(|region| region.show_flag() == Some(word))
    }

    fn is_header_kind(self) -> bool {
        matches!(self, Self::Header | Self::ToolHeader | Self::Footer | Self::AssetShelfHeader)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionAlignment {
    Top,
    Bottom,
    Left,
    Right,
    Float,
    None,
}

impl RegionAlignment {
    pub fn flipped(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            other => other,
        }
    }

    pub fn reference_name(self) -> &'static str {
        match self {
            Self::Top => "TOP",
            Self::Bottom => "BOTTOM",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
            Self::Float => "FLOAT",
            Self::None => "NONE",
        }
    }

    fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewPlacement {
    Hidden,
    Whole,
    AboveMain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionPixelRect {
    pub x_min: i32,
    pub y_min: i32,
    pub x_max: i32,
    pub y_max: i32,
}

impl RegionPixelRect {
    pub const EMPTY: RegionPixelRect = RegionPixelRect { x_min: 0, y_min: 0, x_max: 0, y_max: 0 };

    pub fn width(&self) -> i32 {
        self.x_max - self.x_min
    }

    pub fn height(&self) -> i32 {
        self.y_max - self.y_min
    }

    fn sanitized(mut self) -> Self {
        if self.x_min > self.x_max {
            std::mem::swap(&mut self.x_min, &mut self.x_max);
        }
        if self.y_min > self.y_max {
            std::mem::swap(&mut self.y_min, &mut self.y_max);
        }

        self
    }

    fn intersects(&self, other: &RegionPixelRect) -> bool {
        self.x_min <= other.x_max && other.x_min <= self.x_max && self.y_min <= other.y_max && other.y_min <= self.y_max
    }

    fn translated_x(self, by: i32) -> Self {
        Self { x_min: self.x_min + by, x_max: self.x_max + by, ..self }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegionFrame {
    pub region: RegionType,
    pub alignment: RegionAlignment,
    pub overlaps: bool,
    pub hidden: bool,
    pub hidden_by_user: bool,
    pub size_points: i32,
    pub preferred_points: i32,
    pub uses_tabs: bool,
    pub snaps_to_toolbar_columns: bool,
    pub splits_previous: bool,
    pub resizable: bool,
}

impl RegionFrame {
    pub fn new(region: RegionType, alignment: RegionAlignment, preferred_points: i32) -> Self {
        Self {
            region,
            alignment,
            overlaps: false,
            hidden: false,
            hidden_by_user: false,
            size_points: 0,
            preferred_points,
            uses_tabs: false,
            snaps_to_toolbar_columns: false,
            splits_previous: false,
            resizable: true,
        }
    }

    pub fn operation_panel() -> Self {
        Self { hidden: true, ..Self::new(RegionType::Hud, RegionAlignment::Float, 0) }
    }

    pub fn overlapping(mut self) -> Self {
        self.overlaps = true;
        self
    }

    pub fn hidden_at_start(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self.hidden_by_user = hidden;

        self
    }

    pub fn with_tabs(mut self) -> Self {
        self.uses_tabs = true;
        self
    }

    pub fn snapping_to_toolbar_columns(mut self) -> Self {
        self.snaps_to_toolbar_columns = true;
        self
    }

    pub fn splitting_previous(mut self) -> Self {
        self.splits_previous = true;
        self
    }

    pub fn without_user_resize(mut self) -> Self {
        self.resizable = false;
        self
    }

    pub fn sized(mut self, size_points: i32) -> Self {
        self.size_points = size_points;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedRegion {
    pub region: RegionType,
    pub alignment: RegionAlignment,
    pub pixels: RegionPixelRect,
    pub rect: Option<PointRect>,
    pub hidden: bool,
    pub overlaps: bool,
    pub too_small: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionEdge {
    LeftToTopRight,
    RightToTopLeft,
    TopToBottomRight,
    BottomToTopLeft,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionScale {
    pub region: RegionType,
    pub edge: RegionEdge,
    pub start_pointer_pixels: (i32, i32),
    pub start_size_points: i32,
    pub largest_points: i32,
    pub started_hidden: bool,
}

pub const HEADER_SIZE_POINTS: i32 = 26;
pub const PREVIEW_HEIGHT_SHARE: f32 = 0.4;
const PREVIEW_SMALLEST_POINTS: i32 = 10;
pub const WIDGET_UNIT_POINTS: i32 = 20;
pub const LARGEST_REGION_POINTS: i32 = 1000;
pub const TOOLBAR_COLUMN_POINTS: f32 = 40.0;
pub const TOOLBAR_MARGIN_POINTS: f32 = 16.0;
pub const PANEL_CATEGORY_MIN_WIDTH_POINTS: f32 = 26.0;
pub const PANEL_CATEGORY_MIN_SNAP_WIDTH_POINTS: f32 = 45.0;
pub const PANEL_MIN_DRAW_WIDTH_POINTS: f32 = 160.0;
const TOOLBAR_SNAP_COLUMNS: [f32; 3] = [1.0, 2.0, 2.7];
const EDGE_PAD_OUT_POINTS: f32 = 3.0;
const EDGE_PAD_OUT_HEADER_POINTS: f32 = 2.0;
const EDGE_PAD_IN_POINTS: f32 = 4.0;
const EDGE_PAD_IN_HEADER_POINTS: f32 = 1.0;
const TAB_SIZE_X_POINTS: f32 = 20.0;
const TAB_SIZE_Y_POINTS: f32 = 10.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionFrames {
    frames: Vec<RegionFrame>,
    scaling: Option<RegionScale>,
}

fn rect_fits_width(rect: &RegionPixelRect, size: i32) -> i32 {
    rect.width() + 1 - size
}

fn rect_fits_height(rect: &RegionPixelRect, size: i32) -> i32 {
    rect.height() + 1 - size
}

impl RegionFrames {
    pub fn new(frames: Vec<RegionFrame>) -> Self {
        Self { frames, scaling: None }
    }

    pub fn frames(&self) -> &[RegionFrame] {
        &self.frames
    }

    pub fn frame(&self, region: RegionType) -> Option<&RegionFrame> {
        self.frames.iter().find(|frame| frame.region == region)
    }

    fn frame_mut(&mut self, region: RegionType) -> Option<&mut RegionFrame> {
        self.frames.iter_mut().find(|frame| frame.region == region)
    }

    pub fn hides_operation_panel(&self) -> bool {
        self.frame(RegionType::Hud).is_some_and(|frame| frame.hidden_by_user)
    }

    pub fn toggle_operation_panel(&mut self) {
        if let Some(frame) = self.frame_mut(RegionType::Hud) {
            frame.hidden_by_user = !frame.hidden_by_user;

            return;
        }

        let before_window = self.frames.len().saturating_sub(1);

        self.frames.insert(before_window, RegionFrame { hidden_by_user: true, ..RegionFrame::operation_panel() });
    }

    pub fn is_shown(&self, region: RegionType) -> bool {
        self.frame(region).is_some_and(|frame| !frame.hidden)
    }

    pub fn set_shown(&mut self, region: RegionType, shown: bool) -> bool {
        let header_hidden =
            region == RegionType::ToolHeader && self.frame(RegionType::Header).is_some_and(|header| header.hidden);
        let Some(frame) = self.frame_mut(region) else { return false };

        frame.hidden_by_user = !shown;
        frame.hidden = !shown || header_hidden;

        if region == RegionType::Header
            && let Some(tool_header) = self.frame_mut(RegionType::ToolHeader)
        {
            tool_header.hidden = !shown || tool_header.hidden_by_user;
        }

        true
    }

    pub fn place_preview(&mut self, placement: PreviewPlacement, area_height_points: f32) -> bool {
        let Some(frame) = self.frame_mut(RegionType::Preview) else { return false };

        let available_points = (area_height_points - HEADER_SIZE_POINTS as f32).max(0.0);
        let shared_points = (PREVIEW_HEIGHT_SHARE * available_points).round() as i32;
        let main_points = available_points as i32 - frame.size_points;
        let (hidden, alignment, size_points) = match placement {
            PreviewPlacement::Hidden => (true, frame.alignment, frame.size_points),
            PreviewPlacement::Whole => (false, RegionAlignment::None, frame.size_points),
            PreviewPlacement::AboveMain
                if frame.size_points < PREVIEW_SMALLEST_POINTS || main_points < PREVIEW_SMALLEST_POINTS =>
            {
                (false, RegionAlignment::Top, shared_points)
            }
            PreviewPlacement::AboveMain => (false, RegionAlignment::Top, frame.size_points),
        };
        let changed = frame.hidden != hidden || frame.alignment != alignment || frame.size_points != size_points;

        frame.hidden = hidden;
        frame.hidden_by_user = hidden;
        frame.alignment = alignment;
        frame.size_points = size_points;

        changed
    }

    pub fn flipped(&mut self, region: RegionType) -> bool {
        let Some(frame) = self.frame_mut(region) else { return false };

        let alignment = frame.alignment.flipped();

        if alignment == frame.alignment {
            return false;
        }

        frame.alignment = alignment;

        true
    }

    pub fn toggled(&mut self, region: RegionType) -> bool {
        let Some(frame) = self.frame(region) else { return false };

        let shown = if region == RegionType::ToolHeader { frame.hidden_by_user } else { frame.hidden };

        self.set_shown(region, shown)
    }

    pub fn placed(&mut self, area: PointRect, pixels_per_point: f32) -> Vec<PlacedRegion> {
        let scale = pixels_per_point.max(1.0);
        let to_pixels = |points: f32| (points * scale).round() as i32;
        let area_pixels = RegionPixelRect {
            x_min: to_pixels(area.x),
            y_min: to_pixels(-area.max_y()),
            x_max: to_pixels(area.max_x()) - 1,
            y_max: to_pixels(-area.y) - 1,
        };
        let mut remainder = area_pixels;
        let mut overlap_remainder = area_pixels;
        let mut placed: Vec<PlacedRegion> = Vec::with_capacity(self.frames.len());
        let count = self.frames.len();

        for index in 0..count {
            let frame = self.frames[index].clone();
            let alignment = if index + 1 == count && frame.alignment != RegionAlignment::Float {
                RegionAlignment::None
            } else {
                frame.alignment
            };
            let splits = frame.splits_previous && placed.last().is_some_and(|previous| previous.rect.is_some());
            let mut split = placed.last().map_or(RegionPixelRect::EMPTY, |previous| previous.pixels);
            let mut split_overlap = split;
            let (mut pixels, mut too_small) = if splits {
                self.placed_pixels(&frame, alignment, scale, &mut split, &mut split_overlap)
            } else {
                self.placed_pixels(&frame, alignment, scale, &mut remainder, &mut overlap_remainder)
            };

            if splits
                && !frame.hidden
                && !too_small
                && let Some(previous) = placed.last_mut()
            {
                previous.pixels = split;
                previous.rect = Some(point_rect_of(split, scale));
            }

            if pixels.width() + 1 > 1 && !frame.hidden && !too_small {
                if alignment.is_horizontal() {
                    self.frames[index].size_points = ((pixels.width() + 1) as f32 + 0.5).div_euclid(scale) as i32;
                } else if matches!(alignment, RegionAlignment::Top | RegionAlignment::Bottom)
                    && !frame.region.is_header_kind()
                {
                    self.frames[index].size_points = ((pixels.height() + 1) as f32 + 0.5).div_euclid(scale) as i32;
                }
            }

            if frame.overlaps && alignment != RegionAlignment::Float && !frame.hidden && !too_small {
                match overlap_fixed(&placed, alignment, pixels, area_pixels, scale) {
                    Some(fixed) => pixels = fixed,
                    None => too_small = true,
                }
            }

            if frame.hidden || too_small {
                let base = match (splits, frame.overlaps) {
                    (true, _) => split,
                    (false, true) => overlap_remainder,
                    (false, false) => remainder,
                };

                pixels = collapsed_to_edge(base, alignment);
            }

            if !frame.overlaps {
                overlap_remainder = remainder;
            }

            let shown = !frame.hidden && !too_small;
            let rect = shown.then(|| point_rect_of(pixels, scale));

            placed.push(PlacedRegion {
                region: frame.region,
                alignment: frame.alignment,
                pixels,
                rect,
                hidden: frame.hidden,
                overlaps: frame.overlaps,
                too_small,
            });
        }

        placed
    }

    fn preferred_pixels(&self, frame: &RegionFrame, scale: f32) -> (i32, i32) {
        let sized = |size: i32| (scale * (size as f32 + 0.5)) as i32;
        let preferred =
            if frame.size_points > 1 { sized(frame.size_points) } else { frame.preferred_points * scale as i32 };

        match frame.region {
            RegionType::Header | RegionType::ToolHeader => (preferred, (HEADER_SIZE_POINTS as f32 * scale) as i32),
            _ => (preferred, preferred),
        }
    }

    fn placed_pixels(
        &self,
        frame: &RegionFrame,
        alignment: RegionAlignment,
        scale: f32,
        remainder: &mut RegionPixelRect,
        overlap_remainder: &mut RegionPixelRect,
    ) -> (RegionPixelRect, bool) {
        let (mut preferred_x, mut preferred_y) = self.preferred_pixels(frame, scale);

        if frame.hidden {
            return (RegionPixelRect::EMPTY, false);
        }

        if alignment == RegionAlignment::Float {
            return (RegionPixelRect::EMPTY, true);
        }

        if rect_fits_height(remainder, 1) < 0 || rect_fits_width(remainder, 1) < 0 {
            return (RegionPixelRect::EMPTY, true);
        }

        match alignment {
            RegionAlignment::None => {
                let taken = *remainder;

                *remainder = RegionPixelRect::EMPTY;

                (taken, false)
            }
            RegionAlignment::Top | RegionAlignment::Bottom => {
                let bounds = if frame.overlaps { overlap_remainder } else { remainder };

                if preferred_y == 0 || rect_fits_height(bounds, preferred_y) < -2 * scale as i32 {
                    return (RegionPixelRect::EMPTY, true);
                }

                let fits = rect_fits_height(bounds, preferred_y);

                if fits < 0 {
                    preferred_y += fits;
                }

                let mut taken = *bounds;

                if alignment == RegionAlignment::Top {
                    taken.y_min = taken.y_max - preferred_y + 1;
                    bounds.y_max = taken.y_min - 1;
                } else {
                    taken.y_max = taken.y_min + preferred_y - 1;
                    bounds.y_min = taken.y_max + 1;
                }

                *bounds = bounds.sanitized();

                (taken, false)
            }
            RegionAlignment::Left | RegionAlignment::Right => {
                let bounds = if frame.overlaps { overlap_remainder } else { remainder };
                let width = bounds.width() + 1;

                if preferred_x == 0 {
                    return (RegionPixelRect::EMPTY, true);
                }

                if width < preferred_x {
                    let least = if frame.uses_tabs {
                        PANEL_CATEGORY_MIN_SNAP_WIDTH_POINTS
                    } else {
                        TOOLBAR_MARGIN_POINTS + TOOLBAR_COLUMN_POINTS
                    };
                    let least_pixels = (scale * least) as i32;

                    if width > least_pixels {
                        let taken = *bounds;

                        bounds.x_max = bounds.x_min - 1;

                        return (taken, false);
                    }

                    if frame.uses_tabs {
                        let tabs = (PANEL_CATEGORY_MIN_WIDTH_POINTS * scale) as i32;

                        if width < tabs {
                            return (RegionPixelRect::EMPTY, true);
                        }

                        let mut taken = *bounds;

                        if alignment == RegionAlignment::Right {
                            taken.x_min = taken.x_max - tabs + 1;
                            bounds.x_max = taken.x_min - 1;
                        } else {
                            taken.x_max = taken.x_min + tabs - 1;
                            bounds.x_min = taken.x_max + 1;
                        }

                        *bounds = bounds.sanitized();

                        return (taken, false);
                    }

                    return (RegionPixelRect::EMPTY, true);
                }

                if frame.uses_tabs {
                    let snap = ((PANEL_CATEGORY_MIN_WIDTH_POINTS + PANEL_MIN_DRAW_WIDTH_POINTS) * scale) as i32;

                    if preferred_x < snap {
                        preferred_x = (PANEL_CATEGORY_MIN_WIDTH_POINTS * scale) as i32;
                    }
                }

                let fits = rect_fits_width(bounds, preferred_x);

                if fits < 0 {
                    preferred_x += fits;
                }

                let mut taken = *bounds;

                if alignment == RegionAlignment::Right {
                    taken.x_min = taken.x_max - preferred_x + 1;
                    bounds.x_max = taken.x_min - 1;
                } else {
                    taken.x_max = taken.x_min + preferred_x - 1;
                    bounds.x_min = taken.x_max + 1;
                }

                *bounds = bounds.sanitized();

                (taken, false)
            }
            RegionAlignment::Float => (RegionPixelRect::EMPTY, true),
        }
    }

    pub fn scaling(&self) -> Option<&RegionScale> {
        self.scaling.as_ref()
    }

    pub fn edge_hit(&self, placed: &[PlacedRegion], pixel: (i32, i32), scale: f32) -> Option<(RegionType, RegionEdge)> {
        placed.iter().rev().find_map(|shown| {
            let frame = self.frame(shown.region)?;
            let edge = scaled_edge(frame)?;
            let zone =
                if shown.hidden { hidden_tab_zone(shown.pixels, edge, scale) } else { edge_zone(shown, edge, scale) };
            let inside =
                pixel.0 >= zone.x_min && pixel.0 <= zone.x_max && pixel.1 >= zone.y_min && pixel.1 <= zone.y_max;

            (inside && (shown.hidden || shown.rect.is_some())).then_some((shown.region, edge))
        })
    }

    pub fn begin_scale(
        &mut self,
        placed: &[PlacedRegion],
        area_pixels: (i32, i32),
        region: RegionType,
        edge: RegionEdge,
        pointer_pixels: (i32, i32),
        scale: f32,
    ) -> bool {
        let Some(shown) = placed.iter().find(|shown| shown.region == region) else { return false };

        let largest_pixels = largest_region_pixels(placed, shown, area_pixels, edge);
        let Some(frame) = self.frame_mut(region) else { return false };

        let started_hidden = frame.hidden;

        if frame.size_points == 0 {
            let width = shown.pixels.width() + 1;
            let height = shown.pixels.height() + 1;

            frame.size_points = ((if is_side(edge) { width } else { height }) as f32 / scale) as i32;
        }

        if started_hidden {
            frame.size_points = 0;
        }

        self.scaling = Some(RegionScale {
            region,
            edge,
            start_pointer_pixels: pointer_pixels,
            start_size_points: frame.size_points,
            largest_points: ((largest_pixels as f32 / scale) as i32).clamp(0, LARGEST_REGION_POINTS),
            started_hidden,
        });

        true
    }

    pub fn continue_scale(&mut self, pointer_pixels: (i32, i32), scale: f32) -> bool {
        let Some(scaling) = self.scaling else { return false };
        let Some(frame) = self.frame_mut(scaling.region) else { return false };

        let side = is_side(scaling.edge);
        let mut delta_pixels = if side {
            pointer_pixels.0 - scaling.start_pointer_pixels.0
        } else {
            pointer_pixels.1 - scaling.start_pointer_pixels.1
        };

        if matches!(scaling.edge, RegionEdge::LeftToTopRight | RegionEdge::BottomToTopLeft) {
            delta_pixels = -delta_pixels;
        }

        let delta_points = (delta_pixels as f32 / scale) as i32;
        let unsnapped = scaling.start_size_points + delta_points;
        let mut size = unsnapped.clamp(0, scaling.largest_points);

        if side && frame.snaps_to_toolbar_columns {
            let snapped = toolbar_snapped_points(size);

            if (size - snapped).abs() < 2 * WIDGET_UNIT_POINTS && snapped <= scaling.largest_points {
                size = snapped;
            }
        }

        let collapse = if !side {
            WIDGET_UNIT_POINTS as f32 / 4.0
        } else if frame.uses_tabs {
            PANEL_CATEGORY_MIN_WIDTH_POINTS * 0.75
        } else {
            WIDGET_UNIT_POINTS as f32
        };
        let before = (frame.size_points, frame.hidden);

        if (unsnapped as f32) < collapse {
            frame.size_points = scaling.start_size_points;
            frame.hidden = true;
            frame.hidden_by_user = true;
        } else {
            frame.size_points = size;
            frame.hidden = false;
            frame.hidden_by_user = false;
        }

        before != (frame.size_points, frame.hidden)
    }

    pub fn finish_scale(&mut self) -> bool {
        self.scaling.take().is_some()
    }
}

fn toolbar_snapped_points(size: i32) -> i32 {
    let units: Vec<i32> = TOOLBAR_SNAP_COLUMNS
        .iter()
        .map(|columns| (columns * TOOLBAR_COLUMN_POINTS + TOOLBAR_MARGIN_POINTS) as i32)
        .collect();
    let last = units.last().copied().unwrap_or(size);

    if size > last {
        return size;
    }

    units.into_iter().min_by_key(|unit| (unit - size).abs()).unwrap_or(size)
}

fn is_side(edge: RegionEdge) -> bool {
    matches!(edge, RegionEdge::LeftToTopRight | RegionEdge::RightToTopLeft)
}

fn scaled_edge(frame: &RegionFrame) -> Option<RegionEdge> {
    if !frame.resizable {
        return None;
    }

    match (frame.region, frame.alignment) {
        (
            RegionType::Window
            | RegionType::Header
            | RegionType::ToolHeader
            | RegionType::NavigationBar
            | RegionType::Preview
            | RegionType::Scrubbing,
            _,
        ) => None,
        (_, RegionAlignment::Left) => Some(RegionEdge::RightToTopLeft),
        (_, RegionAlignment::Right) => Some(RegionEdge::LeftToTopRight),
        (_, RegionAlignment::Bottom) => Some(RegionEdge::TopToBottomRight),
        (_, RegionAlignment::Top) => Some(RegionEdge::BottomToTopLeft),
        _ => None,
    }
}

fn edge_zone(shown: &PlacedRegion, edge: RegionEdge, scale: f32) -> RegionPixelRect {
    let narrow = shown.region.is_header_kind();
    let pad_out = ((if narrow { EDGE_PAD_OUT_HEADER_POINTS } else { EDGE_PAD_OUT_POINTS }) * scale) as i32;
    let pad_in = ((if narrow { EDGE_PAD_IN_HEADER_POINTS } else { EDGE_PAD_IN_POINTS }) * scale) as i32;
    let rect = shown.pixels;
    let zone = match edge {
        RegionEdge::TopToBottomRight => RegionPixelRect {
            x_min: rect.x_min,
            y_min: rect.y_max + pad_out,
            x_max: rect.x_max,
            y_max: rect.y_max - pad_in,
        },
        RegionEdge::BottomToTopLeft => RegionPixelRect {
            x_min: rect.x_min,
            y_min: rect.y_min + pad_out,
            x_max: rect.x_max,
            y_max: rect.y_min - pad_in,
        },
        RegionEdge::LeftToTopRight => RegionPixelRect {
            x_min: rect.x_min - pad_out,
            y_min: rect.y_min,
            x_max: rect.x_min + pad_in,
            y_max: rect.y_max,
        },
        RegionEdge::RightToTopLeft => RegionPixelRect {
            x_min: rect.x_max - pad_in,
            y_min: rect.y_min,
            x_max: rect.x_max + pad_out,
            y_max: rect.y_max,
        },
    };

    zone.sanitized()
}

fn hidden_tab_zone(rect: RegionPixelRect, edge: RegionEdge, scale: f32) -> RegionPixelRect {
    let tab_x = (TAB_SIZE_X_POINTS * scale) as i32;
    let tab_y = (TAB_SIZE_Y_POINTS * scale) as i32;
    let pixel = scale as i32;
    let zone = match edge {
        RegionEdge::TopToBottomRight => RegionPixelRect {
            x_min: rect.x_max - 2 * tab_x,
            y_min: rect.y_max - pixel,
            x_max: rect.x_max - tab_x,
            y_max: rect.y_max + tab_y,
        },
        RegionEdge::BottomToTopLeft => RegionPixelRect {
            x_min: rect.x_max - 2 * tab_x,
            y_min: rect.y_min - tab_y,
            x_max: rect.x_max - tab_x,
            y_max: rect.y_min + pixel,
        },
        RegionEdge::LeftToTopRight => RegionPixelRect {
            x_min: rect.x_min - tab_y,
            y_min: rect.y_max - 2 * tab_x,
            x_max: rect.x_min + pixel,
            y_max: rect.y_max - tab_x,
        },
        RegionEdge::RightToTopLeft => RegionPixelRect {
            x_min: rect.x_max - pixel,
            y_min: rect.y_max - 2 * tab_x,
            x_max: rect.x_max + tab_y,
            y_max: rect.y_max - tab_x,
        },
    };

    zone.sanitized()
}

fn largest_region_pixels(
    placed: &[PlacedRegion],
    scaled: &PlacedRegion,
    area_pixels: (i32, i32),
    edge: RegionEdge,
) -> i32 {
    let mut largest = if is_side(edge) { area_pixels.0 } else { area_pixels.1 };

    for other in placed.iter().filter(|other| other.region != scaled.region) {
        let width = if other.rect.is_some() { other.pixels.width() + 1 } else { 0 };
        let height = if other.rect.is_some() { other.pixels.height() + 1 } else { 0 };

        match (scaled.alignment, other.alignment) {
            (RegionAlignment::Left, RegionAlignment::Right) | (RegionAlignment::Right, RegionAlignment::Left) => {
                largest -= width;
            }
            (RegionAlignment::Top, RegionAlignment::Bottom) | (RegionAlignment::Bottom, RegionAlignment::Top) => {
                largest -= height;
            }
            (RegionAlignment::Top | RegionAlignment::Bottom, _) if other.region.is_header_kind() => {
                largest -= height;
            }
            _ => {}
        }
    }

    largest
}

fn overlap_fixed(
    placed: &[PlacedRegion],
    alignment: RegionAlignment,
    pixels: RegionPixelRect,
    area: RegionPixelRect,
    scale: f32,
) -> Option<RegionPixelRect> {
    let shown_overlapping = |earlier: &&PlacedRegion| {
        earlier.rect.is_some() && earlier.overlaps && earlier.alignment != RegionAlignment::Float
    };
    let mut moved = pixels;
    let same_side = placed.iter().rev().filter(shown_overlapping).find(|earlier| earlier.pixels.intersects(&pixels));

    if let Some(earlier) = same_side {
        if earlier.alignment != alignment {
            return None;
        }

        let earlier_width = earlier.pixels.width() + 1;
        let widget = (WIDGET_UNIT_POINTS as f32 * scale) as i32;
        let area_width = area.width() + 1;

        match alignment {
            RegionAlignment::Left if moved.x_max + earlier_width > area_width - widget => return None,
            RegionAlignment::Left => moved = moved.translated_x(earlier_width),
            RegionAlignment::Right if moved.x_min - earlier_width < widget => return None,
            RegionAlignment::Right => moved = moved.translated_x(-earlier_width),
            _ => {}
        }
    }

    let crosses = placed
        .iter()
        .filter(shown_overlapping)
        .any(|earlier| earlier.alignment != alignment && earlier.pixels.intersects(&moved));

    (!crosses).then_some(moved)
}

fn collapsed_to_edge(base: RegionPixelRect, alignment: RegionAlignment) -> RegionPixelRect {
    let mut rect = base;

    match alignment {
        RegionAlignment::Top => rect.y_min = rect.y_max,
        RegionAlignment::Bottom => rect.y_max = rect.y_min,
        RegionAlignment::Right => rect.x_min = rect.x_max,
        RegionAlignment::Left => rect.x_max = rect.x_min,
        _ => rect.x_max = rect.x_min,
    }

    rect.sanitized()
}

fn point_rect_of(pixels: RegionPixelRect, scale: f32) -> PointRect {
    let width = (pixels.width() + 1) as f32 / scale;
    let height = (pixels.height() + 1) as f32 / scale;
    let x = pixels.x_min as f32 / scale;
    let top = -((pixels.y_max + 1) as f32) / scale;

    PointRect::new(x, top, width, height)
}

pub fn pixel_of_point(point: RegionPoint, scale: f32) -> (i32, i32) {
    ((point.x * scale).floor() as i32, (-point.y * scale).floor() as i32)
}
