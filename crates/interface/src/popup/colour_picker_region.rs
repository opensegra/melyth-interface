use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::popup::colour_picker_spec::{ColourPickerSpec, PickerMode};
use crate::popup::colour_space::{HueSaturationValue, hex_of_rgb, hsv_of_rgb, rgb_of_hex, rgb_of_hsv};
use crate::popup::popup_colours::{
    BUTTON_INNER_HOVER, FIELD_INNER_HOVER, TRANSPARENT, button_inner, button_outline, check_mark, field_inner,
    menu_back_inner, menu_back_outline, menu_item_selected, menu_text, menu_text_dimmed,
};
use crate::popup::popup_event::{DELETE_KEY, PopupEvent, RETURN_KEY};
use crate::popup::popup_painter::{LaidOutPopup, PopupPainter};
use crate::popup::popup_reply::{PickedValue, PopupPick, RegionPopupReply};

pub const PICKER_WIDTH_POINTS: f32 = 220.0;
pub const PICKER_PADDING_POINTS: f32 = 10.0;
pub const WHEEL_DIAMETER_POINTS: f32 = 160.0;
pub const VALUE_SLIDER_WIDTH_POINTS: f32 = 18.0;
pub const PICKER_ROW_POINTS: f32 = 20.0;
pub const PICKER_ROW_GAP_POINTS: f32 = 4.0;
pub const WHEEL_CELLS: usize = 28;
pub const FIELD_DRAG_POINTS_PER_UNIT: f32 = 200.0;
const LABEL_WIDTH_POINTS: f32 = 28.0;
const WIDGET_RADIUS_POINTS: f32 = 4.0;
const MARKER_POINTS: f32 = 8.0;
const HEX_DIGITS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerPart {
    Wheel,
    ValueSlider,
    Mode(PickerMode),
    Field(usize),
    Alpha,
    Hex,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FieldDrag {
    part: PickerPart,
    start_x: f32,
    start_amount: f32,
}

pub struct ColourPickerRegion {
    control_id: String,
    shown: HueSaturationValue,
    alpha: f32,
    has_alpha: bool,
    mode: PickerMode,
    hex_typed: Option<String>,
    dragging: Option<FieldDrag>,
    hovered: Option<PickerPart>,
    laid_out: Option<LaidOutPopup>,
}

fn wheel_rect() -> PointRect {
    PointRect::new(PICKER_PADDING_POINTS, PICKER_PADDING_POINTS, WHEEL_DIAMETER_POINTS, WHEEL_DIAMETER_POINTS)
}

fn value_slider_rect() -> PointRect {
    let wheel = wheel_rect();

    PointRect::new(
        PICKER_WIDTH_POINTS - PICKER_PADDING_POINTS - VALUE_SLIDER_WIDTH_POINTS,
        wheel.y,
        VALUE_SLIDER_WIDTH_POINTS,
        wheel.height,
    )
}

fn row_rect(row: usize) -> PointRect {
    let top =
        wheel_rect().max_y() + PICKER_ROW_GAP_POINTS * 2.0 + row as f32 * (PICKER_ROW_POINTS + PICKER_ROW_GAP_POINTS);

    PointRect::new(PICKER_PADDING_POINTS, top, PICKER_WIDTH_POINTS - 2.0 * PICKER_PADDING_POINTS, PICKER_ROW_POINTS)
}

fn field_rect(row: usize) -> PointRect {
    let line = row_rect(row);

    PointRect::new(line.x + LABEL_WIDTH_POINTS, line.y, line.width - LABEL_WIDTH_POINTS, line.height)
}

fn rgba_of(rgb: [f32; 3], alpha: f32) -> Rgba {
    Rgba::new(rgb[0], rgb[1], rgb[2], alpha)
}

impl ColourPickerRegion {
    pub fn new(spec: ColourPickerSpec) -> Self {
        let [red, green, blue, alpha] = spec.colour;

        Self {
            control_id: spec.control_id,
            shown: hsv_of_rgb(red, green, blue),
            alpha,
            has_alpha: spec.has_alpha,
            mode: spec.mode,
            hex_typed: None,
            dragging: None,
            hovered: None,
            laid_out: None,
        }
    }

    pub fn colour(&self) -> [f32; 4] {
        let [red, green, blue] = rgb_of_hsv(self.shown);

        [red, green, blue, self.alpha]
    }

    pub fn mode(&self) -> PickerMode {
        self.mode
    }

    fn field_rows(&self) -> usize {
        3 + usize::from(self.has_alpha)
    }

    fn hex_row(&self) -> usize {
        1 + self.field_rows()
    }

    pub fn size_points(&self) -> (f32, f32) {
        (PICKER_WIDTH_POINTS, row_rect(self.hex_row()).max_y() + PICKER_PADDING_POINTS)
    }

    pub fn part_rect(&self, part: PickerPart) -> PointRect {
        match part {
            PickerPart::Wheel => wheel_rect(),
            PickerPart::ValueSlider => value_slider_rect(),
            PickerPart::Mode(mode) => {
                let line = row_rect(0);
                let half = line.width * 0.5;
                let left = if mode == PickerMode::Rgb { line.x } else { line.x + half };

                PointRect::new(left, line.y, half, line.height)
            }
            PickerPart::Field(index) => field_rect(1 + index),
            PickerPart::Alpha => field_rect(4),
            PickerPart::Hex => field_rect(self.hex_row()),
        }
    }

    fn parts(&self) -> Vec<PickerPart> {
        let mut parts = vec![
            PickerPart::Wheel,
            PickerPart::ValueSlider,
            PickerPart::Mode(PickerMode::Rgb),
            PickerPart::Mode(PickerMode::Hsv),
            PickerPart::Field(0),
            PickerPart::Field(1),
            PickerPart::Field(2),
            PickerPart::Hex,
        ];

        if self.has_alpha {
            parts.push(PickerPart::Alpha);
        }

        parts
    }

    fn part_at(&self, point: RegionPoint) -> Option<PickerPart> {
        self.parts().into_iter().find(|part| {
            let rect = self.part_rect(*part);

            if *part == PickerPart::Wheel {
                let radius = rect.width * 0.5;
                let dx = point.x - (rect.x + radius);
                let dy = point.y - (rect.y + radius);

                return dx * dx + dy * dy <= radius * radius;
            }

            rect.contains(point)
        })
    }

    fn amount_of(&self, part: PickerPart) -> f32 {
        let rgb = rgb_of_hsv(self.shown);

        match (part, self.mode) {
            (PickerPart::Field(index), PickerMode::Rgb) => rgb.get(index).copied().unwrap_or(0.0),
            (PickerPart::Field(0), PickerMode::Hsv) => self.shown.hue,
            (PickerPart::Field(1), PickerMode::Hsv) => self.shown.saturation,
            (PickerPart::Field(_), PickerMode::Hsv) => self.shown.value,
            (PickerPart::Alpha, _) => self.alpha,
            _ => 0.0,
        }
    }

    fn set_amount(&mut self, part: PickerPart, amount: f32) {
        let amount = amount.clamp(0.0, 1.0);

        match (part, self.mode) {
            (PickerPart::Field(index), PickerMode::Rgb) => {
                let mut rgb = rgb_of_hsv(self.shown);

                if let Some(channel) = rgb.get_mut(index) {
                    *channel = amount;
                }

                let hue = self.shown.hue;

                self.shown = hsv_of_rgb(rgb[0], rgb[1], rgb[2]);

                if self.shown.saturation == 0.0 {
                    self.shown.hue = hue;
                }
            }
            (PickerPart::Field(0), PickerMode::Hsv) => self.shown.hue = amount,
            (PickerPart::Field(1), PickerMode::Hsv) => self.shown.saturation = amount,
            (PickerPart::Field(_), PickerMode::Hsv) => self.shown.value = amount,
            (PickerPart::Alpha, _) => self.alpha = amount,
            _ => {}
        }
    }

    fn changed(&mut self) -> RegionPopupReply {
        self.laid_out = None;

        RegionPopupReply::picked(self.control_id.clone(), PickedValue::Colour(self.colour()), false)
    }

    fn set_from_wheel(&mut self, point: RegionPoint) -> RegionPopupReply {
        let rect = wheel_rect();
        let radius = rect.width * 0.5;
        let dx = point.x - (rect.x + radius);
        let dy = point.y - (rect.y + radius);

        self.shown.hue = ((-dy).atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0);
        self.shown.saturation = ((dx * dx + dy * dy).sqrt() / radius).min(1.0);

        self.changed()
    }

    fn set_from_slider(&mut self, point: RegionPoint) -> RegionPopupReply {
        let rect = value_slider_rect();

        self.shown.value = (1.0 - (point.y - rect.y) / rect.height).clamp(0.0, 1.0);

        self.changed()
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => self.move_to(*point),
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => self.press_at(*point),
            PopupEvent::Region(RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. }) => {
                let Some(_) = self.dragging.take() else { return RegionPopupReply::default() };

                RegionPopupReply {
                    redraw: true,
                    picks: vec![PopupPick { control_id: self.control_id.clone(), picked: PickedValue::Released }],
                    ..RegionPopupReply::default()
                }
            }
            PopupEvent::Region(RegionEvent::TextTyped { text }) => self.type_hex(text),
            PopupEvent::Region(RegionEvent::KeyPressed { key, .. }) if key == DELETE_KEY => {
                let Some(typed) = self.hex_typed.as_mut() else { return RegionPopupReply::default() };

                typed.pop();
                self.laid_out = None;

                RegionPopupReply::redrawn(true)
            }
            PopupEvent::Region(RegionEvent::KeyPressed { key, .. }) if key == RETURN_KEY => self.commit_hex(),
            _ => RegionPopupReply::default(),
        }
    }

    fn move_to(&mut self, point: RegionPoint) -> RegionPopupReply {
        if let Some(drag) = self.dragging {
            return match drag.part {
                PickerPart::Wheel => self.set_from_wheel(point),
                PickerPart::ValueSlider => self.set_from_slider(point),
                part => {
                    let wanted = drag.start_amount + (point.x - drag.start_x) / FIELD_DRAG_POINTS_PER_UNIT;

                    self.set_amount(part, wanted);

                    self.changed()
                }
            };
        }

        let hovered = self.part_at(point);
        if hovered == self.hovered {
            return RegionPopupReply::default();
        }

        self.hovered = hovered;
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn press_at(&mut self, point: RegionPoint) -> RegionPopupReply {
        let Some(part) = self.part_at(point) else { return RegionPopupReply::default() };

        if part != PickerPart::Hex {
            self.hex_typed = None;
        }

        match part {
            PickerPart::Wheel => {
                self.dragging = Some(FieldDrag { part, start_x: point.x, start_amount: 0.0 });

                self.set_from_wheel(point)
            }
            PickerPart::ValueSlider => {
                self.dragging = Some(FieldDrag { part, start_x: point.x, start_amount: 0.0 });

                self.set_from_slider(point)
            }
            PickerPart::Mode(mode) => {
                self.mode = mode;
                self.laid_out = None;

                RegionPopupReply::redrawn(true)
            }
            PickerPart::Field(_) | PickerPart::Alpha => {
                self.dragging = Some(FieldDrag { part, start_x: point.x, start_amount: self.amount_of(part) });

                RegionPopupReply::default()
            }
            PickerPart::Hex => {
                self.hex_typed = Some(String::new());
                self.laid_out = None;

                RegionPopupReply::redrawn(true)
            }
        }
    }

    fn type_hex(&mut self, text: &str) -> RegionPopupReply {
        let Some(typed) = self.hex_typed.as_mut() else { return RegionPopupReply::default() };

        for character in text.chars().filter(char::is_ascii_hexdigit) {
            if typed.len() < HEX_DIGITS {
                typed.push(character.to_ascii_uppercase());
            }
        }

        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn commit_hex(&mut self) -> RegionPopupReply {
        let Some(typed) = self.hex_typed.take() else { return RegionPopupReply::default() };
        let Some([red, green, blue]) = rgb_of_hex(&typed) else {
            self.laid_out = None;

            return RegionPopupReply::redrawn(true);
        };

        self.shown = hsv_of_rgb(red, green, blue);

        self.changed()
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
        let (width, height) = self.size_points();

        painter.panel(
            PointRect::new(0.0, 0.0, width, height),
            WIDGET_RADIUS_POINTS + 2.0,
            menu_back_inner(),
            menu_back_outline(),
        );
        self.paint_wheel(&mut painter);
        self.paint_value_slider(&mut painter);
        self.paint_rows(&mut painter);

        painter.finish()
    }

    fn paint_wheel(&self, painter: &mut PopupPainter) {
        let rect = wheel_rect();
        let radius = rect.width * 0.5;
        let cell = rect.width / WHEEL_CELLS as f32;

        for row in 0..WHEEL_CELLS {
            for column in 0..WHEEL_CELLS {
                let dx = (column as f32 + 0.5) * cell - radius;
                let dy = (row as f32 + 0.5) * cell - radius;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance > radius {
                    continue;
                }

                let hue = ((-dy).atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0);
                let rgb =
                    rgb_of_hsv(HueSaturationValue { hue, saturation: distance / radius, value: self.shown.value });
                let fill = rgba_of(rgb, 1.0);
                let square =
                    PointRect::new(rect.x + column as f32 * cell, rect.y + row as f32 * cell, cell + 0.5, cell + 0.5);

                painter.round_box(square, 0.0, fill, fill);
            }
        }

        let angle = self.shown.hue * std::f32::consts::TAU;
        let reach = self.shown.saturation * radius;
        let marker = PointRect::new(
            rect.x + radius + reach * angle.cos() - MARKER_POINTS * 0.5,
            rect.y + radius - reach * angle.sin() - MARKER_POINTS * 0.5,
            MARKER_POINTS,
            MARKER_POINTS,
        );

        painter.round_box(marker, MARKER_POINTS * 0.5, TRANSPARENT, check_mark());
        painter.hit(rect, "hue_saturation", WidgetKind::Colour, "Hue and Saturation", true);
    }

    fn paint_value_slider(&self, painter: &mut PopupPainter) {
        let rect = value_slider_rect();
        let brightest = rgb_of_hsv(HueSaturationValue { value: 1.0, ..self.shown });
        let marker_y = rect.y + (1.0 - self.shown.value) * rect.height;

        painter.gradient_box(
            rect,
            WIDGET_RADIUS_POINTS,
            rgba_of(brightest, 1.0),
            Rgba::new(0.0, 0.0, 0.0, 1.0),
            button_outline(),
        );
        painter.line(
            RegionPoint { x: rect.x - 2.0, y: marker_y },
            RegionPoint { x: rect.max_x() + 2.0, y: marker_y },
            2.0,
            check_mark(),
        );
        painter.hit(rect, "value", WidgetKind::Slider, "Value", true);
    }

    fn paint_rows(&self, painter: &mut PopupPainter) {
        for mode in [PickerMode::Rgb, PickerMode::Hsv] {
            let rect = self.part_rect(PickerPart::Mode(mode));
            let chosen = self.mode == mode;
            let fill = if chosen { menu_item_selected() } else { button_inner() };
            let (title, control) = if mode == PickerMode::Rgb { ("RGB", "mode.rgb") } else { ("HSV", "mode.hsv") };

            painter.round_box(rect, WIDGET_RADIUS_POINTS, fill, button_outline());
            painter.text_centred_in(rect, title, menu_text());
            painter.hit(rect, control, WidgetKind::Tab, title, true);
        }

        let labels = if self.mode == PickerMode::Rgb { ["R", "G", "B"] } else { ["H", "S", "V"] };
        let fields =
            (0..3).map(|index| (PickerPart::Field(index), labels.get(index).copied().unwrap_or_default(), 1 + index));
        let alpha = self.has_alpha.then_some((PickerPart::Alpha, "A", 4));

        for (part, label, row) in fields.chain(alpha) {
            let line = row_rect(row);
            let rect = self.part_rect(part);
            let lit = self.hovered == Some(part) || self.dragging.is_some_and(|drag| drag.part == part);

            painter.text_in(line, line.x, label, menu_text_dimmed());
            painter.round_box(
                rect,
                WIDGET_RADIUS_POINTS,
                if lit { FIELD_INNER_HOVER } else { field_inner() },
                button_outline(),
            );
            painter.text_centred_in(rect, &format!("{:.3}", self.amount_of(part)), menu_text());
            painter.hit(rect, &format!("field.{}", label.to_lowercase()), WidgetKind::Number, label, true);
        }

        let line = row_rect(self.hex_row());
        let rect = self.part_rect(PickerPart::Hex);
        let editing = self.hex_typed.is_some();
        let shown = self.hex_typed.clone().unwrap_or_else(|| hex_of_rgb(rgb_of_hsv(self.shown)));
        let fill = if editing || self.hovered == Some(PickerPart::Hex) { BUTTON_INNER_HOVER } else { field_inner() };

        painter.text_in(line, line.x, "Hex", menu_text_dimmed());
        painter.round_box(rect, WIDGET_RADIUS_POINTS, fill, button_outline());
        painter.text_centred_in(rect, &format!("#{shown}"), menu_text());
        painter.hit(rect, "hex", WidgetKind::TextField, "Hex", true);
    }
}
