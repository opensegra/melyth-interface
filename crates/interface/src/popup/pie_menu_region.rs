use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::widget_look::{WidgetFlags, WidgetLook};
use crate::popup::pie_menu_spec::{PieAccelerator, PieEntry, PieMenuSpec};
use crate::popup::popup_colours::{DISABLED_ALPHA, menu_text_dimmed, with_alpha};
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_geometry::{outset, union_of};
use crate::popup::popup_painter::{CHECKED_ICON, LaidOutPopup, PopupPainter, UNIT_POINTS};
use crate::popup::popup_reply::{PickedValue, RegionPopupReply};
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_screen_values::screen_geometry::pie_menu::{PieDirection, PieOffset, PiePlacement};

const ITEM_PADDING_POINTS: f32 = 10.0;
const ITEM_GAP_POINTS: f32 = 8.0;
const CHECK_SIDE_POINTS: f32 = 12.0;
const RING_GAP_POINTS: f32 = 2.0;
const RING_WIDTH_POINTS: f32 = 6.0;
const RING_EDGE_POINTS: f32 = 1.0;
const RING_SEGMENTS: usize = 48;
const POINTED_ARC_RADIANS: f32 = std::f32::consts::FRAC_PI_4;
const POINTED_ARC_SEGMENTS: usize = 8;
const EDGE_ROOM_POINTS: f32 = 8.0;
const UNDERLINE_DROP_POINTS: f32 = 2.0;
const DRAG_START_SQUARED_POINTS: f32 = 50.0;
const NUMPAD_PREFIX: &str = "numpad_";
const REST_CHECK_SECONDS: f64 = 0.02;
const REST_POINTS: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
struct GestureEnd {
    point: RegionPoint,
    seconds: f64,
}

pub struct PieMenuRegion {
    spec: PieMenuSpec,
    rect: PointRect,
    centre: RegionPoint,
    spawn: RegionPoint,
    item_rects: Vec<PointRect>,
    title_rect: PointRect,
    pointer: PieOffset,
    laid_out: Option<LaidOutPopup>,
    unfold_share: f32,
    last_point: RegionPoint,
    holds_opening_key: bool,
    was_dragged: bool,
    was_tapped: bool,
    gesture_end: Option<GestureEnd>,
}

fn slot_icon(entry: &PieEntry) -> Option<&str> {
    match entry.icon.as_deref() {
        Some(named) if !named.is_empty() => Some(named),
        _ => entry.on.then_some(CHECKED_ICON),
    }
}

fn item_width_points(atlas: &mut TextMeasure, entry: &PieEntry) -> f32 {
    let check = if slot_icon(entry).is_some() { CHECK_SIDE_POINTS + ITEM_GAP_POINTS } else { 0.0 };
    let title = atlas.measure_width_points(&entry.title, widget_text_points());
    let arrives = entry
        .arrives
        .as_deref()
        .map_or(0.0, |arrives| ITEM_GAP_POINTS + atlas.measure_width_points(arrives, widget_text_points()));
    let digit = atlas.measure_width_points(&entry.direction.digit().to_string(), widget_text_points());

    (2.0 * ITEM_PADDING_POINTS + check + title + arrives + ITEM_GAP_POINTS + digit).ceil()
}

fn ring_radius_points(spec: &PieMenuSpec) -> f32 {
    spec.threshold_points + RING_GAP_POINTS
}

fn unfold_share_at(seconds_open: f64, unfold_seconds: f64) -> f32 {
    if unfold_seconds <= 0.0 {
        return 1.0;
    }

    let progress = (seconds_open / unfold_seconds).clamp(0.0, 1.0);

    (1.0 - (1.0 - progress).powi(2)) as f32
}

fn flipped(rect: ScreenRect) -> PointRect {
    PointRect::new(rect.x as f32, -(rect.y + rect.height) as f32, rect.width as f32, rect.height as f32)
}

fn unflipped(rect: PointRect) -> ScreenRect {
    ScreenRect::new(f64::from(rect.x), -f64::from(rect.y + rect.height), f64::from(rect.width), f64::from(rect.height))
}

fn offset_between(from: RegionPoint, to: RegionPoint) -> PieOffset {
    PieOffset { dx: f64::from(to.x - from.x), dy: f64::from(to.y - from.y) }
}

fn length_points(offset: PieOffset) -> f32 {
    (offset.dx * offset.dx + offset.dy * offset.dy).sqrt() as f32
}

impl PieMenuRegion {
    pub fn new(spec: PieMenuSpec, pointer: RegionPoint, confine: PointRect, atlas: &mut TextMeasure) -> Self {
        let ring = ring_radius_points(&spec) + RING_WIDTH_POINTS;
        let ring_rect = PointRect::new(-ring, -ring, 2.0 * ring, 2.0 * ring);
        let title_width = atlas.measure_width_points(&spec.title, widget_text_points()).ceil();
        let title_size = ScreenSize::new(f64::from(title_width), f64::from(UNIT_POINTS));
        let radius = f64::from(spec.radius_points);
        let item_sizes: Vec<ScreenSize> = spec
            .items
            .iter()
            .map(|entry| ScreenSize::new(f64::from(item_width_points(atlas, entry)), f64::from(UNIT_POINTS)))
            .collect();
        let items_from_centre: Vec<PointRect> = spec
            .items
            .iter()
            .zip(&item_sizes)
            .map(|(entry, size)| flipped(PiePlacement::item_rect(entry.direction, *size, radius)))
            .collect();
        let sizes_by_direction =
            spec.items.iter().zip(&item_sizes).map(|(entry, size)| (entry.direction, *size)).collect();
        let bounds_up = PiePlacement::bounds(&sizes_by_direction, title_size, radius);
        let bounds = union_of(flipped(bounds_up), ring_rect);
        let title_from_centre = flipped(ScreenRect::new(
            -title_size.width / 2.0,
            PieDirection::TITLE_RISE_POINTS - title_size.height / 2.0,
            title_size.width,
            title_size.height,
        ));
        let centre_up = PiePlacement::centre(
            ScreenPoint::new(f64::from(pointer.x), -f64::from(pointer.y)),
            unflipped(bounds),
            unflipped(confine),
        );
        let centre = RegionPoint { x: centre_up.x as f32, y: -centre_up.y as f32 };
        let rect = outset(
            PointRect::new(bounds.x + centre.x, bounds.y + centre.y, bounds.width, bounds.height),
            EDGE_ROOM_POINTS,
        );
        let local = |point: RegionPoint| RegionPoint { x: point.x - rect.x, y: point.y - rect.y };
        let centre_local = local(centre);
        let moved = |from_centre: PointRect| {
            PointRect::new(
                from_centre.x + centre_local.x,
                from_centre.y + centre_local.y,
                from_centre.width,
                from_centre.height,
            )
        };

        Self {
            item_rects: items_from_centre.into_iter().map(moved).collect(),
            title_rect: moved(title_from_centre),
            spawn: local(pointer),
            centre: centre_local,
            rect,
            pointer: PieOffset::default(),
            last_point: local(pointer),
            holds_opening_key: spec.opening_key.is_some(),
            was_dragged: false,
            was_tapped: false,
            gesture_end: None,
            spec,
            laid_out: None,
            unfold_share: 1.0,
        }
        .unfolded_at(0.0)
    }

    fn unfolded_at(mut self, seconds_open: f64) -> Self {
        self.unfold_share = unfold_share_at(seconds_open, self.spec.unfold_seconds);

        self
    }

    pub fn wants_frames(&self) -> bool {
        self.unfold_share < 1.0 || self.gesture_end.is_some()
    }

    pub fn spec(&self) -> &PieMenuSpec {
        &self.spec
    }

    pub fn unfold_share(&self) -> f32 {
        self.unfold_share
    }

    fn advance_unfold(&mut self, now_seconds: f64) -> RegionPopupReply {
        let share = unfold_share_at(now_seconds - self.spec.opened_seconds, self.spec.unfold_seconds);
        if share == self.unfold_share {
            return RegionPopupReply::default();
        }

        self.unfold_share = share;
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn advance_frame(&mut self, now_seconds: f64) -> RegionPopupReply {
        let unfolded = self.advance_unfold(now_seconds);
        let Some(end) = self.gesture_end else { return unfolded };

        if now_seconds - end.seconds <= REST_CHECK_SECONDS {
            return unfolded;
        }

        self.gesture_end = Some(GestureEnd { point: self.last_point, seconds: now_seconds });

        let rests = length_points(offset_between(end.point, self.last_point)) < REST_POINTS;
        let chosen = self.highlighted().filter(|_| rests).cloned();

        match chosen {
            Some(entry) => self.choose(Some(&entry), true),
            None => unfolded,
        }
    }

    pub fn rect(&self) -> PointRect {
        self.rect
    }

    pub fn centre(&self) -> RegionPoint {
        self.centre
    }

    pub fn item_rects(&self) -> &[PointRect] {
        &self.item_rects
    }

    pub fn highlighted(&self) -> Option<&PieEntry> {
        let pointed = PieDirection::pointed_by(self.pointer, f64::from(self.spec.threshold_points))?;

        self.spec.items.iter().find(|entry| entry.direction == pointed)
    }

    pub fn respond(&mut self, event: &PopupEvent, now_seconds: f64) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => self.follow(*point, now_seconds),
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => {
                self.follow(*point, now_seconds);

                let chosen = self.highlighted().cloned();

                self.choose(chosen.as_ref(), true)
            }
            PopupEvent::Region(RegionEvent::PointerPressed { .. }) => RegionPopupReply::closing(),
            PopupEvent::Region(RegionEvent::KeyPressed { key, .. }) => self.press_key(key),
            PopupEvent::KeyReleased { key } => self.release_key(key, now_seconds),
            PopupEvent::FrameTick => self.advance_frame(now_seconds),
            _ => RegionPopupReply::default(),
        }
    }

    fn follow(&mut self, point: RegionPoint, now_seconds: f64) -> RegionPopupReply {
        let measured_from =
            if now_seconds - self.spec.opened_seconds < self.spec.recentre_seconds { self.spawn } else { self.centre };
        let before = self.highlighted().map(|entry| entry.direction);
        let was_pointing = length_points(self.pointer) > self.spec.threshold_points;

        self.pointer = offset_between(measured_from, point);

        let pointing = length_points(self.pointer) > self.spec.threshold_points;
        let confirm = self.spec.confirm_points;
        let drag = offset_between(self.spawn, point);

        self.last_point = point;
        self.was_dragged |= length_points(drag).powi(2) > DRAG_START_SQUARED_POINTS;

        if !self.was_tapped && confirm > 0.0 && length_points(self.pointer) >= self.spec.threshold_points + confirm {
            self.gesture_end = Some(GestureEnd { point, seconds: now_seconds });
        }

        let changed = pointing || was_pointing || before != self.highlighted().map(|entry| entry.direction);

        if changed {
            self.laid_out = None;
        }

        RegionPopupReply::redrawn(changed)
    }

    fn choose(&self, entry: Option<&PieEntry>, or_else_close: bool) -> RegionPopupReply {
        match entry {
            Some(entry) if entry.enabled => {
                let picked = match &entry.operation {
                    Some(chosen) => PickedValue::Operation(chosen.clone()),
                    None => PickedValue::Pressed,
                };

                RegionPopupReply::picked(entry.key.clone(), picked, true)
            }
            _ if or_else_close => RegionPopupReply::closing(),
            _ => RegionPopupReply::default(),
        }
    }

    fn is_opening_key(&self, key: &str) -> bool {
        self.spec.opening_key.as_deref().is_some_and(|opening| opening == key.to_lowercase())
    }

    fn press_key(&self, key: &str) -> RegionPopupReply {
        if self.holds_opening_key && self.is_opening_key(key) {
            return RegionPopupReply::default();
        }

        let mut characters = key.strip_prefix(NUMPAD_PREFIX).unwrap_or(key).chars();
        let typed_direction = match (characters.next(), characters.next()) {
            (Some(character), None) => PieDirection::typed(character),
            _ => None,
        };

        if let Some(direction) = typed_direction {
            let entry = self.spec.items.iter().find(|entry| entry.direction == direction);

            return self.choose(entry, false);
        }

        let typed = key.to_lowercase();
        let entry = self
            .spec
            .items
            .iter()
            .find(|entry| entry.accelerator.as_ref().is_some_and(|accelerator| accelerator.key == typed));

        self.choose(entry, false)
    }

    fn release_key(&mut self, key: &str, now_seconds: f64) -> RegionPopupReply {
        if !self.holds_opening_key || !self.is_opening_key(key) {
            return RegionPopupReply::default();
        }

        self.holds_opening_key = false;

        if !self.was_dragged && now_seconds - self.spec.opened_seconds < self.spec.tap_seconds {
            self.was_tapped = true;

            return RegionPopupReply::default();
        }

        self.choose(self.highlighted(), true)
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            let laid_out = self.lay_out(atlas);

            self.laid_out = Some(laid_out);
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let mut painter = PopupPainter::new(atlas);
        let highlighted = self.highlighted().map(|entry| entry.direction);

        self.paint_ring(&mut painter);
        painter.text_centred_in(self.title_rect, &self.spec.title, menu_text_dimmed());

        for (entry, rect) in self.spec.items.iter().zip(&self.item_rects) {
            let share = self.unfold_share;
            let shown = PointRect::new(
                self.centre.x + (rect.x + rect.width * 0.5 - self.centre.x) * share - rect.width * 0.5,
                self.centre.y + (rect.y + rect.height * 0.5 - self.centre.y) * share - rect.height * 0.5,
                rect.width,
                rect.height,
            );

            paint_item(&mut painter, entry, shown, highlighted == Some(entry.direction), share);
            painter.hit(*rect, &entry.key, WidgetKind::Button, &entry.title, entry.enabled);
        }

        painter.finish()
    }

    fn paint_ring_edges(&self, painter: &mut PopupPainter) {
        let inner_radius = ring_radius_points(&self.spec);
        let outline = drawn_theme().pie_menu.outline;

        for radius in [inner_radius, inner_radius + RING_WIDTH_POINTS] {
            let point_at = |segment: usize| {
                let angle = std::f32::consts::TAU * segment as f32 / RING_SEGMENTS as f32;

                RegionPoint { x: self.centre.x + radius * angle.cos(), y: self.centre.y + radius * angle.sin() }
            };

            for segment in 0..RING_SEGMENTS {
                painter.line(point_at(segment), point_at(segment + 1), RING_EDGE_POINTS, outline);
            }
        }
    }

    fn paint_ring(&self, painter: &mut PopupPainter) {
        let radius = ring_radius_points(&self.spec) + RING_WIDTH_POINTS * 0.5;
        let point_at = |angle: f32| RegionPoint {
            x: self.centre.x + radius * angle.cos(),
            y: self.centre.y + radius * angle.sin(),
        };
        let full_turn = std::f32::consts::TAU;
        let colours = drawn_theme().pie_menu;
        let ring = WidgetLook::resolve(&colours, WidgetFlags::default());
        let pointed = WidgetLook { inner: colours.inner_selected, ..ring };

        for segment in 0..RING_SEGMENTS {
            let start = full_turn * segment as f32 / RING_SEGMENTS as f32;
            let end = full_turn * (segment + 1) as f32 / RING_SEGMENTS as f32;

            painter.line(point_at(start), point_at(end), RING_WIDTH_POINTS, ring_colour_at(&ring, start));
        }

        self.paint_ring_edges(painter);

        if length_points(self.pointer) <= self.spec.threshold_points {
            return;
        }

        let middle = self.pointer.dy.atan2(self.pointer.dx) as f32;
        let first = middle - POINTED_ARC_RADIANS * 0.5;

        for segment in 0..POINTED_ARC_SEGMENTS {
            let start = first + POINTED_ARC_RADIANS * segment as f32 / POINTED_ARC_SEGMENTS as f32;
            let end = first + POINTED_ARC_RADIANS * (segment + 1) as f32 / POINTED_ARC_SEGMENTS as f32;

            painter.line(point_at(start), point_at(end), RING_WIDTH_POINTS, ring_colour_at(&pointed, start));
        }
    }
}

fn ring_colour_at(look: &WidgetLook, angle: f32) -> Rgba {
    look.fill_at(0.5 + 0.5 * angle.sin())
}

fn paint_item(painter: &mut PopupPainter, entry: &PieEntry, rect: PointRect, highlighted: bool, unfold_share: f32) {
    let lit = highlighted && entry.enabled;
    let alpha = unfold_share * if entry.enabled { 1.0 } else { DISABLED_ALPHA };
    let colours = drawn_theme().pie_menu;
    let look = WidgetLook::resolve(&colours, WidgetFlags { selected: lit || entry.on, ..WidgetFlags::default() });
    let text = with_alpha(look.text, alpha);
    let dimmed = with_alpha(menu_text_dimmed(), alpha);
    let mut x = rect.x + ITEM_PADDING_POINTS;

    painter.gradient_box(
        rect,
        colours.roundness * rect.height,
        with_alpha(look.fill_top(), unfold_share),
        with_alpha(look.fill_bottom(), unfold_share),
        with_alpha(look.outline, unfold_share),
    );

    if let Some(drawn) = slot_icon(entry) {
        let slot = PointRect::new(x, rect.y, CHECK_SIDE_POINTS, rect.height);

        painter.icon_centred_in(slot, drawn, CHECK_SIDE_POINTS, text);

        x += CHECK_SIDE_POINTS + ITEM_GAP_POINTS;
    }

    let title_left = x;

    x = painter.text_in(rect, x, &entry.title, text);
    if let Some(accelerator) = &entry.accelerator {
        underline_accelerator(painter, entry, accelerator, title_left, rect, text);
    }
    if let Some(arrives) = &entry.arrives {
        x = painter.text_in(rect, x + ITEM_GAP_POINTS, arrives, dimmed);
    }

    let digit = entry.direction.digit().to_string();

    painter.text_right_in(rect, (rect.max_x() - ITEM_PADDING_POINTS).max(x), &digit, dimmed);
}

fn underline_accelerator(
    painter: &mut PopupPainter,
    entry: &PieEntry,
    accelerator: &PieAccelerator,
    title_left: f32,
    rect: PointRect,
    colour: Rgba,
) {
    let before: String = entry.title.chars().take(accelerator.offset).collect();
    let marked: String = entry.title.chars().skip(accelerator.offset).take(1).collect();
    if marked.is_empty() {
        return;
    }

    let start = title_left + painter.measure(&before, widget_text_points());
    let width = painter.measure(&marked, widget_text_points());
    let underline_y = painter.baseline_in(rect, widget_text_points()) + UNDERLINE_DROP_POINTS;

    painter.line(
        RegionPoint { x: start, y: underline_y },
        RegionPoint { x: start + width, y: underline_y },
        1.0,
        colour,
    );
}
