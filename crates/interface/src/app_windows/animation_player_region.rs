use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitList;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, PictureId, PictureMark, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::app_windows::app_window_reply::CLOSE_WINDOW_OPERATOR;
use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::AppWindowOperationName;

pub const ANIMATION_PLAYER_WINDOW: &str = "animation_player";
pub const PICTURE_PATH: &str = "player.picture";
pub const PICTURE_WIDTH_PATH: &str = "player.picture_width";
pub const PICTURE_HEIGHT_PATH: &str = "player.picture_height";
pub const FRACTION_PATH: &str = "player.fraction";
pub const SHOWS_INDICATOR_PATH: &str = "player.shows_indicator";
pub const MISSING_TEXT: &str = "player.missing";
pub const SCRUB_PATH: &str = "player.scrub";
pub const KEY_OPERATION: &str = "player.key";
pub const SHIFTED_KEY_OPERATION: &str = "player.key.shift";
pub const BACKGROUND: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
const UNTINTED: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const MISSING_COLOUR: Rgba = Rgba::new(0.6, 0.6, 0.6, 1.0);
const INDICATOR_COLOUR: Rgba = Rgba::new(0.28, 0.45, 0.85, 1.0);
const INDICATOR_WIDTH_POINTS: f32 = 2.0;
const TEXT_SIZE_POINTS: f32 = 13.0;

#[derive(Clone)]
pub struct AnimationPlayerRegion {
    snapshot: AppWindowSnapshot,
    view: RegionView,
    laid_out: Option<LaidOutRegion>,
    painted: bool,
    scrubbing: bool,
}

impl Default for AnimationPlayerRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn fitted_rect(view: &RegionView, width_pixels: f64, height_pixels: f64) -> PointRect {
    if width_pixels <= 0.0 || height_pixels <= 0.0 {
        return PointRect::new(0.0, 0.0, view.width_points, view.height_points);
    }

    let scale = (view.width_points / width_pixels as f32).min(view.height_points / height_pixels as f32);
    let width = width_pixels as f32 * scale;
    let height = height_pixels as f32 * scale;

    PointRect::new((view.width_points - width) * 0.5, (view.height_points - height) * 0.5, width, height)
}

pub const KEY_PRESS: AppWindowOperationName = AppWindowOperationName::of(KEY_OPERATION);
pub const SHIFTED_KEY_PRESS: AppWindowOperationName = AppWindowOperationName::of(SHIFTED_KEY_OPERATION);
pub const CLOSE_WINDOW: AppWindowOperationName = AppWindowOperationName::of(CLOSE_WINDOW_OPERATOR);

fn key_operation(key: &str, modifiers: KeyModifiers) -> PressedOperation {
    let name = if modifiers.shift { SHIFTED_KEY_PRESS } else { KEY_PRESS };

    PressedOperation::AppWindow(name.with_argument(key))
}

impl AnimationPlayerRegion {
    pub fn new() -> Self {
        Self {
            snapshot: AppWindowSnapshot::default(),
            view: RegionView::default(),
            laid_out: None,
            painted: false,
            scrubbing: false,
        }
    }

    pub fn adopt(&mut self, snapshot: AppWindowSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.forget_painting();
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.forget_painting();
        }

        let (snapshot, shown_view) = (&self.snapshot, self.view);

        self.laid_out.get_or_insert_with(|| lay_out_player(snapshot, &shown_view, atlas))
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn forget_painting(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        None
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_painting();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } => {
                self.scrubbing = true;

                self.scrub_to(*point)
            }
            RegionEvent::PointerMoved { point, .. } if self.scrubbing => self.scrub_to(*point),
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } => {
                self.scrubbing = false;

                RegionReply::default()
            }
            RegionEvent::KeyPressed { key, .. } if key == "escape" => RegionReply {
                commands: vec![RegionCommand::RunOperator {
                    operation: PressedOperation::AppWindow(CLOSE_WINDOW.operation()),
                }],
                ..RegionReply::default()
            },
            RegionEvent::KeyPressed { key, modifiers } => RegionReply {
                commands: vec![RegionCommand::RunOperator { operation: key_operation(key, *modifiers) }],
                ..RegionReply::default()
            },
            RegionEvent::TextTyped { text } => RegionReply {
                commands: text
                    .chars()
                    .map(|typed| RegionCommand::RunOperator {
                        operation: PressedOperation::AppWindow(KEY_PRESS.with_argument(typed.to_string())),
                    })
                    .collect(),
                ..RegionReply::default()
            },
            _ => RegionReply::default(),
        }
    }

    fn scrub_to(&self, point: RegionPoint) -> RegionReply {
        let fraction = (point.x / self.view.width_points.max(1.0)).clamp(0.0, 1.0);

        RegionReply {
            commands: vec![RegionCommand::SetProperty {
                field: SCRUB_PATH.to_owned().into(),
                value: ShownValue::Real(f64::from(fraction)),
                gesture: None,
            }],
            ..RegionReply::default()
        }
    }
}

fn lay_out_player(snapshot: &AppWindowSnapshot, view: &RegionView, atlas: &mut TextMeasure) -> LaidOutRegion {
    let mut draw = DrawList { background: Some(BACKGROUND), items: Vec::new() };
    let picture = snapshot.number(PICTURE_PATH).unwrap_or_default();

    if picture > 0.0 {
        let width_pixels = snapshot.number(PICTURE_WIDTH_PATH).unwrap_or_default();
        let height_pixels = snapshot.number(PICTURE_HEIGHT_PATH).unwrap_or_default();
        let rect = fitted_rect(view, width_pixels, height_pixels);

        draw.push(DrawItem::Picture(PictureMark { rect, picture: PictureId(picture as u64), tint: UNTINTED }));
    } else {
        let missing = snapshot.text(MISSING_TEXT);
        let width = atlas.measure_width_points(missing, TEXT_SIZE_POINTS);
        let baseline_origin = RegionPoint { x: (view.width_points - width) * 0.5, y: view.height_points * 0.5 };

        draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: missing.to_owned(),
            size_points: TEXT_SIZE_POINTS,
            colour: MISSING_COLOUR,
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    if snapshot.flag(SHOWS_INDICATOR_PATH) {
        let fraction = snapshot.number(FRACTION_PATH).unwrap_or_default() as f32;
        let x = (view.width_points - INDICATOR_WIDTH_POINTS) * fraction.clamp(0.0, 1.0);

        draw.push(DrawItem::RoundBox(RoundBox {
            rect: PointRect::new(x, 0.0, INDICATOR_WIDTH_POINTS, view.height_points),
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: INDICATOR_COLOUR,
            fill_bottom: INDICATOR_COLOUR,
            outline: INDICATOR_COLOUR,
            emboss: None,
        }));
    }

    LaidOutRegion { draw, hits: HitList::default(), content_height_points: view.height_points }
}
