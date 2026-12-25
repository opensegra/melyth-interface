use melyth_interface::viewport_chrome::l16_animation_row::L16AnimationRow;
use melyth_actions::operator_ids::Action;
use melyth_operators::l16_animation_row_values::{
    fit_body_row_action, flatten_garment_row_action, readable_preview_row_action, record_creature_motion_row_action,
};
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn l16_animation_row_action(engine: &EngineSnapshot, row: L16AnimationRow) -> Option<Action> {
    match row {
        L16AnimationRow::FitBodyToPosedReference => fit_body_row_action(engine),
        L16AnimationRow::RecordCreatureMotion => record_creature_motion_row_action(engine),
        L16AnimationRow::FlattenGarmentPattern => flatten_garment_row_action(engine),
        L16AnimationRow::PreviewFromReadableView => readable_preview_row_action(engine),
    }
}
