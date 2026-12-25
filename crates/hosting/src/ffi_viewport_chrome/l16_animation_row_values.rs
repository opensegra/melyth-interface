use melyth_engine_session::active_part_request::ActivePartRequest;
use melyth_interface::viewport_chrome::l16_animation_row::L16AnimationRow;

pub fn l16_animation_row_request(row: L16AnimationRow) -> ActivePartRequest {
    match row {
        L16AnimationRow::FitBodyToPosedReference => ActivePartRequest::FitBodyToPosedReference,
        L16AnimationRow::RecordCreatureMotion => ActivePartRequest::RecordCreatureMotion,
        L16AnimationRow::FlattenGarmentPattern => ActivePartRequest::FlattenGarmentPattern,
        L16AnimationRow::PreviewFromReadableView => ActivePartRequest::PreviewFromReadableView,
    }
}
