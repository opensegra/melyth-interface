use melyth_action_values::mask::data_block::MaskEditing;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::mask::mask_action::{MaskAction, MaskPropertyOwner};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::mask_overlay::mask_canvas_shown::{MASK_DISPLAY_CHOICES, MASK_OVERLAY_CHOICES};
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

pub const CLIP_SPACE_PREFIX: &str = "SpaceClipEditor.";
const CURSOR_LOCATION: &str = "cursor_location";
const CURSOR_LIMIT: f64 = 10_000.0;
const CURSOR_PRECISION: u8 = 3;
const BLEND_STEP: f64 = 0.01;

fn cursor_row(location: [f32; 2]) -> LiveProperty {
    let control = PropertyControl::Vector {
        length: 2,
        minimum: -CURSOR_LIMIT,
        maximum: CURSOR_LIMIT,
        precision: CURSOR_PRECISION,
        unit: None,
    };

    settable_row(ShownValue::Reals(location.iter().map(|along| f64::from(*along)).collect()), control)
}

pub fn choice_row<Kind: Copy + PartialEq>(choices: &[(&str, &str, Kind)], current: Kind) -> LiveProperty {
    let chosen = choices.iter().find(|(_, _, kind)| *kind == current).map_or("", |(identifier, _, _)| *identifier);
    let options = choices
        .iter()
        .map(|(identifier, label, _)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();

    settable_row(ShownValue::Choice(chosen.to_owned()), PropertyControl::Choice { options, expanded: false })
}

fn mask_row(editing: &MaskEditing, field: &str) -> Option<LiveProperty> {
    let flag = |on: bool| settable_row(ShownValue::Flag(on), PropertyControl::Toggle);

    Some(match field {
        "show_mask_spline" => flag(editing.show_spline),
        "show_mask_overlay" => flag(editing.show_overlay),
        "mask_display_type" => choice_row(&MASK_DISPLAY_CHOICES, editing.display_type),
        "mask_overlay_mode" => choice_row(&MASK_OVERLAY_CHOICES, editing.overlay_mode),
        "blend_factor" => {
            let control = PropertyControl::Number {
                minimum: 0.0,
                maximum: 1.0,
                step: BLEND_STEP,
                precision: CURSOR_PRECISION,
                unit: None,
                soft_range: None,
            };

            settable_row(ShownValue::Real(f64::from(editing.blend_factor)), control)
        }
        _ => return None,
    })
}

pub fn clip_editor_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let field = path.strip_prefix(CLIP_SPACE_PREFIX)?;
    if field == CURSOR_LOCATION {
        let cursor = engine.clip_editor().cursor;

        return Some(cursor_row([cursor.x, cursor.y]));
    }

    mask_row(engine.mask_editing(), field)
}

pub fn clip_editor_request(path: &str, shown: &ShownValue) -> Option<Action> {
    let field = path.strip_prefix(CLIP_SPACE_PREFIX)?;
    let written = match (field, shown) {
        (CURSOR_LOCATION, ShownValue::Reals(reals)) => {
            let [across, up] = reals.as_slice() else { return None };

            return Some(Action::Clip(ClipAction::CursorSet { location: Some([*across as f32, *up as f32]) }));
        }
        ("show_mask_spline" | "show_mask_overlay", ShownValue::Flag(_))
        | ("mask_display_type" | "mask_overlay_mode", ShownValue::Choice(_))
        | ("blend_factor", ShownValue::Real(_)) => shown.clone(),
        _ => return None,
    };

    Some(Action::Mask(MaskAction::SetProperty {
        owner: MaskPropertyOwner::Editing,
        layer: None,
        spline: None,
        point: None,
        feather: None,
        property: field.to_owned(),
        value: written,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_row_moves_the_clip_cursor() {
        let request = clip_editor_request("SpaceClipEditor.cursor_location", &ShownValue::Reals(vec![0.25, 0.5]));

        assert!(matches!(request, Some(Action::Clip(ClipAction::CursorSet { location: Some([0.25, 0.5]) }))));
    }

    #[test]
    fn a_mask_row_writes_the_mask_editing_settings() {
        let request = clip_editor_request("SpaceClipEditor.show_mask_overlay", &ShownValue::Flag(true));
        let Some(Action::Mask(MaskAction::SetProperty { owner, property, .. })) = request else {
            panic!("the row writes a mask setting")
        };

        assert_eq!((owner, property.as_str()), (MaskPropertyOwner::Editing, "show_mask_overlay"));
    }

    #[test]
    fn a_row_of_another_space_or_kind_is_not_taken() {
        assert!(clip_editor_request("SpaceImageEditor.blend_factor", &ShownValue::Real(0.5)).is_none());
        assert!(clip_editor_request("SpaceClipEditor.mask_display_type", &ShownValue::Flag(true)).is_none());
    }

    #[test]
    fn the_mask_rows_show_the_editing_settings() {
        let editing = MaskEditing { show_overlay: true, ..MaskEditing::default() };

        assert_eq!(mask_row(&editing, "show_mask_overlay").map(|row| row.value), Some(ShownValue::Flag(true)));
        assert!(mask_row(&editing, "show_names").is_none());
    }
}
