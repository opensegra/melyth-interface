use melyth_action_values::sculpt_paint::curve_data::PaintCurve;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::panels::data_block_template::{browse_path, browsed_family_of};
use crate::panels::palette_rows::{PAINT_CURVE_FAMILY, PAINT_CURVE_NAME_PATH};
use crate::panels::properties_content::PropertiesContent;

fn curve_option(curve: &PaintCurve) -> ChoiceOption {
    ChoiceOption {
        identifier: curve.id.0.to_string(),
        label: curve.name.clone(),
        icon: None,
        tooltip: None,
        arrives: None,
    }
}

fn curve_of_brush(engine: &dyn SnapshotReads, mode: PaintMode) -> Option<&PaintCurve> {
    let chosen = engine.active_brush(mode)?.paint_curve?;

    engine.paint_modes().paint_curves.iter().find(|curve| curve.id == chosen)
}

pub fn add_paint_curves(engine: &dyn SnapshotReads, mode: PaintMode, content: &mut PropertiesContent) {
    let chosen = curve_of_brush(engine, mode);
    let shown = chosen.map_or(ShownValue::Missing, |curve| ShownValue::Choice(curve.id.0.to_string()));
    let options = engine.paint_modes().paint_curves.iter().map(curve_option).collect();

    content.local_values.push((browse_path(PAINT_CURVE_FAMILY), shown));
    content.data_block_choices.push((PAINT_CURVE_FAMILY.to_owned(), options));

    if let Some(curve) = chosen {
        content.data_block_names.push((PAINT_CURVE_FAMILY.to_owned(), PAINT_CURVE_NAME_PATH.to_owned()));
        content.local_values.push((PAINT_CURVE_NAME_PATH.to_owned(), ShownValue::Text(curve.name.clone())));
    }
}

pub fn paint_curve_request(
    engine: &dyn SnapshotReads,
    paint_mode: Option<PaintMode>,
    path: &str,
    shown: &ShownValue,
) -> Option<Action> {
    let edit = match shown {
        ShownValue::Choice(identifier) if browsed_family_of(path) == Some(PAINT_CURVE_FAMILY) => {
            let curves = &engine.paint_modes().paint_curves;
            let chosen = curves.iter().find(|curve| curve.id.0.to_string() == *identifier)?;

            PaintAction::ChoosePaintCurve { name: Some(chosen.name.clone()), paint_mode }
        }
        ShownValue::Text(name) if path == PAINT_CURVE_NAME_PATH => {
            let mode = paint_mode.or(engine.active_paint_mode()).unwrap_or(PaintMode::TexturePaint);

            PaintAction::RenamePaintCurve {
                paint_curve: curve_of_brush(engine, mode)?.name.clone(),
                name: name.clone(),
            }
        }
        _ => return None,
    };

    Some(Action::Paint(edit))
}
