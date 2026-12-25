use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;

use crate::app_windows::animation_player_region::{ANIMATION_PLAYER_WINDOW, AnimationPlayerRegion};
use crate::app_windows::app_window_catalogue::form_window_definition;
use crate::app_windows::app_window_error::AppWindowError;
use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::command_search_region::CommandSearchRegion;
use crate::app_windows::form_region::FormRegion;
use crate::app_windows::preferences_region::PreferencesRegion;
use crate::app_windows::preferences_sections::{GENERAL_SECTION, preferences_page_form};
use melyth_foundation::names::name_words::words_after;

pub const PREFERENCES_WINDOW: &str = "preferences";
pub const COMMAND_SEARCH_WINDOW: &str = "command_search";

#[derive(Clone)]
pub enum AppWindow {
    Form(FormRegion),
    Preferences(Box<PreferencesRegion>),
    CommandSearch(CommandSearchRegion),
    AnimationPlayer(AnimationPlayerRegion),
}

impl AppWindow {
    pub fn open(window_id: &str) -> Result<Self, AppWindowError> {
        if window_id == PREFERENCES_WINDOW {
            return Ok(Self::Preferences(Box::new(PreferencesRegion::new(GENERAL_SECTION))));
        }
        if window_id == ANIMATION_PLAYER_WINDOW {
            return Ok(Self::AnimationPlayer(AnimationPlayerRegion::new()));
        }
        if window_id == COMMAND_SEARCH_WINDOW {
            return Ok(Self::CommandSearch(CommandSearchRegion::new()));
        }

        if let Some(definition) = words_after(window_id, &["dialog"], '.').and_then(form_window_definition) {
            return Ok(Self::Form(FormRegion::confirming(definition)));
        }

        form_window_definition(window_id)
            .map(|found| Self::Form(FormRegion::from_definition(found)))
            .ok_or_else(|| AppWindowError::UnknownWindow(window_id.to_owned()))
    }

    pub fn preferences_page(section_id: &str) -> Result<Self, AppWindowError> {
        preferences_page_form(section_id)
            .map(|found| Self::Form(FormRegion::from_definition(found)))
            .ok_or_else(|| AppWindowError::UnknownWindow(section_id.to_owned()))
    }

    pub fn adopt(&mut self, snapshot: AppWindowSnapshot) {
        match self {
            Self::Form(region) => region.adopt(snapshot),
            Self::Preferences(region) => region.adopt(snapshot),
            Self::CommandSearch(region) => region.adopt(snapshot),
            Self::AnimationPlayer(region) => region.adopt(snapshot),
        }
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        match self {
            Self::Form(region) => region.laid_out(view, atlas),
            Self::Preferences(region) => region.laid_out(view, atlas),
            Self::CommandSearch(region) => region.laid_out(view, atlas),
            Self::AnimationPlayer(region) => region.laid_out(view, atlas),
        }
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match self {
            Self::Form(region) => region.respond(event),
            Self::Preferences(region) => region.respond(event),
            Self::CommandSearch(region) => region.respond(event),
            Self::AnimationPlayer(region) => region.respond(event),
        }
    }

    pub fn needs_paint(&self) -> bool {
        match self {
            Self::Form(region) => region.needs_paint(),
            Self::Preferences(region) => region.needs_paint(),
            Self::CommandSearch(region) => region.needs_paint(),
            Self::AnimationPlayer(region) => region.needs_paint(),
        }
    }

    pub fn forget_painting(&mut self) {
        match self {
            Self::Form(region) => region.forget_painting(),
            Self::Preferences(region) => region.forget_painting(),
            Self::CommandSearch(region) => region.forget_painting(),
            Self::AnimationPlayer(region) => region.forget_painting(),
        }
    }

    pub fn note_painted(&mut self) {
        match self {
            Self::Form(region) => region.note_painted(),
            Self::Preferences(region) => region.note_painted(),
            Self::CommandSearch(region) => region.note_painted(),
            Self::AnimationPlayer(region) => region.note_painted(),
        }
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        match self {
            Self::Form(region) => region.hovered_tooltip(),
            Self::Preferences(region) => region.hovered_tooltip(),
            Self::CommandSearch(region) => region.hovered_tooltip(),
            Self::AnimationPlayer(region) => region.hovered_tooltip(),
        }
    }

    pub fn is_editing_text(&self) -> bool {
        match self {
            Self::Form(region) => region.is_editing_text(),
            Self::Preferences(region) => region.is_editing_text(),
            Self::CommandSearch(_) | Self::AnimationPlayer(_) => true,
        }
    }
}
