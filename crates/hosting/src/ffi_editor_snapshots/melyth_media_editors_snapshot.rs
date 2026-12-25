use crate::ffi_editor_snapshots::melyth_animation_editors_engine::answer_area_request;
use crate::ffi_host::melyth_engine::MelythEngine;

use melyth_actions::operator_ids::Action;
use melyth_engine_session::animation_area_engine_requests::AnimationAreaEngineRequest;
use melyth_foundation::preference_defaults::PreferenceDefaults;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_widget_press::MediaWidgetPress;
use melyth_interface::media_editors::melyth_media_editors_clip_commands::clip_widget_action;
use melyth_interface::media_editors::melyth_media_editors_snapshot::sequencer_action_of;

pub fn apply_media_editor_action(melyth: &mut MelythEngine, action: Action) -> bool {
    melyth.engine.start_or_apply_action(action).is_ok()
}

pub fn store_media_area_settings(melyth: &mut MelythEngine, changed: PreferenceDefaults) -> bool {
    let request = AnimationAreaEngineRequest::AnimationAreaStoreDefaults { defaults: changed };

    answer_area_request(melyth, request)
}

pub fn apply_media_widget_press(melyth: &mut MelythEngine, press: &MediaWidgetPress) -> bool {
    let Some(action) = clip_widget_action(press) else { return false };

    apply_media_editor_action(melyth, action)
}

pub fn apply_media_editor_operator(melyth: &mut MelythEngine, operator: MediaEditorOperator) -> bool {
    let Some(action) = sequencer_action_of(&*melyth.engine.published_snapshot(), operator) else { return false };

    melyth.engine.start_or_apply_action(action).is_ok()
}
