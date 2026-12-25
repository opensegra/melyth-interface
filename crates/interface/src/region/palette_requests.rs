use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_action_values::sculpt_paint::palette_data::{Palette, PaletteOrder};
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::data_block_template::{browse_path, browsed_family_of};
use crate::panels::palette_rows::{
    PALETTE_FAMILY, PALETTE_NAME_PATH, PALETTE_SORT_PATH, PaletteContent, swatch_index_of, swatch_path,
};
use crate::panels::properties_content::PropertiesContent;
use crate::region::melyth_region_data_blocks::choices_of;

fn shown_palette(engine: &dyn SnapshotReads, paint_mode: Option<PaintMode>) -> Option<&Palette> {
    match paint_mode {
        Some(mode) => engine.palette_of_mode(mode),
        None => engine.active_palette(),
    }
}

pub fn add_palette(engine: &dyn SnapshotReads, paint_mode: Option<PaintMode>, content: &mut PropertiesContent) {
    let chosen = shown_palette(engine, paint_mode);
    let shown = chosen.map_or(ShownValue::Missing, |palette| ShownValue::Choice(palette.id.0.to_string()));

    content.local_values.push((browse_path(PALETTE_FAMILY), shown));
    content.data_block_choices.push((PALETTE_FAMILY.to_owned(), choices_of(engine, DataBlockKind::Palette)));

    let Some(palette) = chosen else { return };

    content.palette = Some(PaletteContent { colour_count: palette.colors.len(), active_colour: palette.active_color });
    content.data_block_names.push((PALETTE_FAMILY.to_owned(), PALETTE_NAME_PATH.to_owned()));
    content.local_values.push((PALETTE_NAME_PATH.to_owned(), ShownValue::Text(palette.name.clone())));
    content.local_values.extend(
        palette
            .colors
            .iter()
            .enumerate()
            .map(|(index, found)| (swatch_path(index), ShownValue::Reals(found.color.map(f64::from).to_vec()))),
    );
}

pub fn named_data_block(engine: &dyn SnapshotReads, kind: DataBlockKind, shown: &ShownValue) -> Option<String> {
    let ShownValue::Choice(identifier) = shown else { return None };

    let id = identifier.parse::<u64>().ok()?;

    engine.data_block_rows(kind).into_iter().find(|row| row.id == id).map(|row| row.name)
}

fn order_of(identifier: &str) -> Option<PaletteOrder> {
    match identifier {
        "HSV" => Some(PaletteOrder::Hsv),
        "SVH" => Some(PaletteOrder::Svh),
        "VHS" => Some(PaletteOrder::Vhs),
        "LUMINANCE" => Some(PaletteOrder::Luminance),
        _ => None,
    }
}

fn swatch_edit(
    engine: &dyn SnapshotReads,
    paint_mode: Option<PaintMode>,
    index: usize,
    shown: &ShownValue,
) -> Option<PaintAction> {
    match shown {
        ShownValue::Flag(true) => Some(PaintAction::SelectPaletteColor { index, paint_mode }),
        ShownValue::Reals(channels) => {
            let [red, green, blue, ..] = channels.as_slice() else { return None };
            let weight = shown_palette(engine, paint_mode)?.colors.get(index)?.weight;

            Some(PaintAction::SetPaletteColor {
                index,
                color: [*red, *green, *blue].map(|found| found as f32),
                weight,
                paint_mode,
            })
        }
        _ => None,
    }
}

pub fn palette_request(
    engine: &dyn SnapshotReads,
    paint_mode: Option<PaintMode>,
    path: &str,
    shown: &ShownValue,
) -> Option<Action> {
    if browsed_family_of(path) == Some(PALETTE_FAMILY) {
        let name = named_data_block(engine, DataBlockKind::Palette, shown)?;

        return Some(Action::Paint(PaintAction::ChoosePalette { name: Some(name), paint_mode }));
    }
    if let Some(index) = swatch_index_of(path) {
        return swatch_edit(engine, paint_mode, index, shown).map(Action::Paint);
    }

    let edit = match (path, shown) {
        (PALETTE_NAME_PATH, ShownValue::Text(name)) => {
            PaintAction::RenamePalette { palette: shown_palette(engine, paint_mode)?.name.clone(), name: name.clone() }
        }
        (PALETTE_SORT_PATH, ShownValue::Choice(identifier)) => {
            PaintAction::SortPalette { order: order_of(identifier)?, paint_mode }
        }
        _ => return None,
    };

    Some(Action::Paint(edit))
}
