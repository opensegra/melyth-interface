use melyth_engine::animation_player::animation_player_keys::player_key_named;
use melyth_engine::animation_player::animation_player_state::AnimationPlayerState;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::PointRect;

use crate::animation_player::player_frame_reader::{
    FrameAsk, PlayerFrameError, PlayerFrameReader, PlayerNews, PlayerPixels,
};
use crate::animation_player::rendered_playback::PlayerFootage;
use melyth_interface::app_windows::animation_player_region::{
    AnimationPlayerRegion, CLOSE_WINDOW, FRACTION_PATH, KEY_PRESS, MISSING_TEXT, PICTURE_HEIGHT_PATH, PICTURE_PATH,
    PICTURE_WIDTH_PATH, SHIFTED_KEY_PRESS, SHOWS_INDICATOR_PATH,
};
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::glyph_atlas::text_measure::TextMeasure;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::operations::row_operation::AppWindowOperation;
use melyth_interface::screen::paint_group::{PaintGroup, PaintGroupId, ScreenPaint};

pub const PLAYER_PICTURE: PictureId = PictureId(1);
const PLAYER_GROUP: PaintGroupId = PaintGroupId(1);
const LONGEST_STEP_SECONDS: f64 = 1.0;
const KEYPAD_RETURN_KEY: &str = "enter";
const RETURN_KEY: &str = "return";

pub struct AnimationPlayerWindow {
    reader: PlayerFrameReader,
    frame_step: i64,
    frames_per_second: f64,
    state: Option<AnimationPlayerState>,
    region: AnimationPlayerRegion,
    view: RegionView,
    owed_seconds: f64,
    asked: Option<FrameAsk>,
    shown: Option<FrameAsk>,
    picture_size: Option<[u32; 2]>,
    refusal: String,
}

impl AnimationPlayerWindow {
    pub fn opened(footage: PlayerFootage, (width_points, height_points): (f32, f32)) -> Result<Self, PlayerFrameError> {
        Ok(Self {
            reader: PlayerFrameReader::started(footage.source)?,
            frame_step: footage.frame_step,
            frames_per_second: footage.frames_per_second,
            state: None,
            region: AnimationPlayerRegion::new(),
            view: RegionView { width_points, height_points, scroll_y_points: 0.0 },
            owed_seconds: 0.0,
            asked: None,
            shown: None,
            picture_size: None,
            refusal: String::new(),
        })
    }

    pub fn wants_frames(&self) -> bool {
        match &self.state {
            Some(state) => state.is_playing() || self.asked.is_some(),
            None => self.refusal.is_empty(),
        }
    }

    pub fn needs_paint(&self) -> bool {
        self.region.needs_paint()
    }

    pub fn resized(&mut self, (width_points, height_points): (f32, f32), pixels_per_point: f32) {
        self.view = RegionView { width_points, height_points, scroll_y_points: 0.0 };
        self.region.respond(&RegionEvent::Resized { width_points, height_points, pixels_per_point });
    }

    pub fn closes_after(&mut self, event: &RegionEvent) -> bool {
        if matches!(event, RegionEvent::TextTyped { .. }) {
            return false;
        }

        for command in self.region.respond(event).commands {
            match command {
                RegionCommand::SetProperty { value: ShownValue::Real(fraction), .. } => {
                    if let Some(state) = self.state.as_mut() {
                        state.scrub_to_fraction(fraction);
                    }
                }
                RegionCommand::RunOperator { operation: PressedOperation::AppWindow(pressed) } => {
                    if pressed.is(CLOSE_WINDOW) {
                        return true;
                    }

                    self.pressed(&pressed);
                }
                _ => {}
            }
        }

        false
    }

    fn pressed(&mut self, pressed: &AppWindowOperation) {
        let shift = pressed.is(SHIFTED_KEY_PRESS);
        if !shift && !pressed.is(KEY_PRESS) {
            return;
        }

        let named = match pressed.argument() {
            Some(KEYPAD_RETURN_KEY) => RETURN_KEY,
            Some(named) => named,
            None => return,
        };

        if let (Some(state), Some(key)) = (self.state.as_mut(), player_key_named(named, shift)) {
            state.press(key);
        }
    }

    pub fn stepped(&mut self, elapsed_seconds: f64) -> Option<PlayerPixels> {
        let arrived = self.took_news();

        self.advanced(elapsed_seconds);
        self.asked_for_the_frame();
        self.region.adopt(self.facts());

        if arrived.is_some() {
            self.region.forget_painting();
        }

        arrived
    }

    pub fn refused_picture(&mut self, refusal: &str) {
        self.picture_size = None;
        refusal.clone_into(&mut self.refusal);
        self.region.adopt(self.facts());
    }

    fn took_news(&mut self) -> Option<PlayerPixels> {
        let mut arrived = None;

        while let Some(news) = self.reader.next_news() {
            match news {
                PlayerNews::Opened { frame_count } => {
                    self.state = Some(AnimationPlayerState::new(frame_count, self.frame_step, self.frames_per_second));
                }
                PlayerNews::Refused(refusal) => self.refusal = refusal.to_string(),
                PlayerNews::Frame { ask, picture } => {
                    self.asked = None;
                    self.shown = Some(ask);

                    match picture {
                        Ok(pixels) => {
                            self.picture_size = Some([pixels.width, pixels.height]);
                            self.refusal.clear();
                            arrived = Some(pixels);
                        }
                        Err(refusal) => self.refused_picture(&refusal.to_string()),
                    }
                }
            }
        }

        arrived
    }

    fn advanced(&mut self, elapsed_seconds: f64) {
        let Some(state) = self.state.as_mut() else { return };
        let Some(shown) = self.shown.filter(|_| state.is_playing()) else {
            self.owed_seconds = 0.0;

            return;
        };

        let longest = state.seconds_per_frame().max(LONGEST_STEP_SECONDS);

        self.owed_seconds = (self.owed_seconds + elapsed_seconds).min(longest);

        if !state.skips_frames() {
            if self.owed_seconds >= state.seconds_per_frame() && shown.index == state.index() {
                state.advance();
                self.owed_seconds = 0.0;
            }

            return;
        }

        while self.owed_seconds >= state.seconds_per_frame() && state.is_playing() {
            state.advance();
            self.owed_seconds -= state.seconds_per_frame();
        }
    }

    fn asked_for_the_frame(&mut self) {
        let Some(state) = &self.state else { return };

        let wanted = FrameAsk { index: state.index(), flip: state.flipped() };

        if self.asked.is_none() && self.shown != Some(wanted) && self.reader.ask(wanted) {
            self.asked = Some(wanted);
        }
    }

    fn facts(&self) -> AppWindowSnapshot {
        let mut facts = AppWindowSnapshot::default().with_text(MISSING_TEXT, &self.refusal);

        if let Some([width, height]) = self.picture_size {
            let PictureId(picture) = PLAYER_PICTURE;

            facts = facts
                .with_value(PICTURE_PATH, ShownValue::Whole(picture as i64))
                .with_value(PICTURE_WIDTH_PATH, ShownValue::Whole(i64::from(width)))
                .with_value(PICTURE_HEIGHT_PATH, ShownValue::Whole(i64::from(height)));
        }

        if let Some(state) = self.state.as_ref().filter(|state| state.shows_indicator()) {
            let last = (state.frame_count() - 1).max(1);

            facts = facts
                .with_value(SHOWS_INDICATOR_PATH, ShownValue::Flag(true))
                .with_value(FRACTION_PATH, ShownValue::Real(state.index() as f64 / last as f64));
        }

        facts
    }

    pub fn painted(&mut self, atlas: &mut TextMeasure) -> ScreenPaint {
        let mut paint = ScreenPaint::default();

        if !self.region.needs_paint() {
            paint.keep(PLAYER_GROUP);

            return paint;
        }

        let items = self.region.laid_out(&self.view, atlas).draw.items.clone();
        let bounds = PointRect::new(0.0, 0.0, self.view.width_points, self.view.height_points);

        paint.push(PaintGroup { id: PLAYER_GROUP, bounds, items });
        self.region.note_painted();

        paint
    }
}
