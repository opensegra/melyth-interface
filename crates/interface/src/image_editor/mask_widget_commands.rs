use crate::hit_path::region_event::RegionCommand;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_controls::MaskPress;
use crate::image_editor::image_editor_snapshot::MaskShown;
use crate::image_editor::image_field::ImageField;
use melyth_actions::mask::mask_action::{MaskAction, MaskLayerDirection, MaskPropertyOwner};
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

fn applied(action: MaskAction) -> Vec<RegionCommand> {
    vec![RegionCommand::RunOperator { operation: ImageEditorCommand::Apply(Box::new(Action::Mask(action))).into() }]
}

fn set_property(owner: MaskPropertyOwner, property: &str, new_value: ShownValue) -> Vec<RegionCommand> {
    applied(MaskAction::SetProperty {
        owner,
        layer: None,
        spline: None,
        point: None,
        feather: None,
        property: property.to_owned(),
        value: new_value,
    })
}

fn whole_of(shown: &ShownValue) -> Option<i64> {
    match shown {
        ShownValue::Whole(whole) => Some(*whole),
        ShownValue::Real(real) => Some(real.round() as i64),
        _ => None,
    }
}

fn real_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Whole(whole) => Some(*whole as f64),
        ShownValue::Real(real) => Some(*real),
        _ => None,
    }
}

pub fn mask_field_commands(mask: &MaskShown, field: ImageField, shown: &ShownValue) -> Option<Vec<RegionCommand>> {
    let commands = match (field, shown) {
        (ImageField::MaskBrowse, ShownValue::Choice(identifier)) => {
            let chosen = identifier.parse::<u64>().ok().filter(|id| mask.has_mask(*id));

            chosen.map_or_else(Vec::new, |id| applied(MaskAction::SetActiveMask { mask: Some(id) }))
        }
        (ImageField::MaskName, ShownValue::Text(text)) => {
            set_property(MaskPropertyOwner::Mask, "name", ShownValue::Text(text.clone()))
        }
        (ImageField::MaskFrameStart, _) => whole_of(shown).map_or_else(Vec::new, |frame| {
            set_property(MaskPropertyOwner::Mask, "frame_start", ShownValue::Whole(frame))
        }),
        (ImageField::MaskFrameEnd, _) => whole_of(shown).map_or_else(Vec::new, |frame| {
            set_property(MaskPropertyOwner::Mask, "frame_end", ShownValue::Whole(frame))
        }),
        (ImageField::MaskLayerAlpha, _) => real_of(shown).map_or_else(Vec::new, |alpha| {
            set_property(MaskPropertyOwner::Layer, "alpha", ShownValue::Real(alpha.clamp(0.0, 1.0)))
        }),
        (ImageField::MaskLayerInvert, ShownValue::Flag(flag)) => {
            set_property(MaskPropertyOwner::Layer, "invert", ShownValue::Flag(*flag))
        }
        (ImageField::OverlayShowMaskSpline, ShownValue::Flag(_)) => {
            set_property(MaskPropertyOwner::Editing, "show_mask_spline", shown.clone())
        }
        (ImageField::OverlayShowMaskOverlay, ShownValue::Flag(_)) => {
            set_property(MaskPropertyOwner::Editing, "show_mask_overlay", shown.clone())
        }
        (ImageField::OverlayMaskDisplay, ShownValue::Choice(_)) => {
            set_property(MaskPropertyOwner::Editing, "mask_display_type", shown.clone())
        }
        (ImageField::OverlayMaskOverlayMode, ShownValue::Choice(_)) => {
            set_property(MaskPropertyOwner::Editing, "mask_overlay_mode", shown.clone())
        }
        (ImageField::OverlayMaskBlendFactor, _) => real_of(shown).map_or_else(Vec::new, |factor| {
            set_property(MaskPropertyOwner::Editing, "blend_factor", ShownValue::Real(factor.clamp(0.0, 1.0)))
        }),
        _ => return None,
    };

    Some(commands)
}

pub fn mask_press_commands(press: MaskPress) -> Vec<RegionCommand> {
    match press {
        MaskPress::NewMask => applied(MaskAction::New { name: None }),
        MaskPress::Unlink => applied(MaskAction::SetActiveMask { mask: None }),
        MaskPress::LayerAdd => applied(MaskAction::LayerNew { name: None }),
        MaskPress::LayerRemove => applied(MaskAction::LayerRemove),
        MaskPress::LayerUp => applied(MaskAction::LayerMove { direction: Some(MaskLayerDirection::Up) }),
        MaskPress::LayerDown => applied(MaskAction::LayerMove { direction: Some(MaskLayerDirection::Down) }),
        MaskPress::LayerRow(index) => i64::try_from(index).map_or_else(
            |_| Vec::new(),
            |index| set_property(MaskPropertyOwner::Mask, "active_layer_index", ShownValue::Whole(index)),
        ),
    }
}
