use melyth_interface::popup::colour_picker_region::{FIELD_DRAG_POINTS_PER_UNIT, PickerPart};
use melyth_interface::popup::colour_picker_spec::{ColourPickerSpec, PickerMode};
use melyth_interface::popup::popup_geometry::{ANCHOR_OVERLAP_POINTS, PopupPlacement, SpecRect};
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::PickedValue;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface_draw::hue_saturation_value::{hex_of_rgb, hsv_of_rgb, rgb_of_hex, rgb_of_hsv};

use crate::support::{TestOutcome, key, load_system_atlas, moved, open_in, pressed, released, spec_of, typed};
use melyth_interface::popup::popup_reply::PopupChoice;

const COLOUR_TOLERANCE: f32 = 1e-3;

fn picker() -> PopupContent {
    PopupContent::ColourPicker(ColourPickerSpec {
        control_id: "world.color".to_owned(),
        colour: [0.2, 0.4, 0.6, 1.0],
        has_alpha: true,
        mode: PickerMode::Hsv,
    })
}

fn swatch() -> SpecRect {
    SpecRect { x: 400.0, y: 100.0, width: 120.0, height: 20.0 }
}

fn picked_colour(choices: &[PopupChoice]) -> Option<[f32; 4]> {
    choices.iter().find_map(|choice| match choice.picked {
        PickedValue::Colour(colour) => Some(colour),
        _ => None,
    })
}

fn part_centre(stack: &PopupStack, part: PickerPart) -> Option<(f32, f32)> {
    let popup = stack.popups().first()?;
    let PopupRegion::ColourPicker(region) = &popup.region else { return None };

    let rect = region.part_rect(part);

    Some((popup.rect.x + rect.x + rect.width * 0.5, popup.rect.y + rect.y + rect.height * 0.5))
}

#[test]
fn colour_conversions_round_trip() {
    let shown = hsv_of_rgb(0.2, 0.4, 0.6);
    let back = rgb_of_hsv(shown);

    assert!((back[0] - 0.2).abs() < COLOUR_TOLERANCE && (back[1] - 0.4).abs() < COLOUR_TOLERANCE);
    assert_eq!(hex_of_rgb([1.0, 0.5, 0.0]), "FF8000");
    assert_eq!(rgb_of_hex("#f80"), Some([1.0, 0x88 as f32 / 255.0, 0.0]));
    assert_eq!(rgb_of_hex("12345"), None);
}

#[test]
fn the_picker_opens_below_its_swatch_and_the_wheel_centre_is_white() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(&mut stack, &mut atlas, spec_of(picker(), swatch(), PopupPlacement::BelowAnchor))?;

    let anchor = swatch();
    let rect = stack.popups().first().ok_or("no picker")?.rect;
    let (wheel_x, wheel_y) = part_centre(&stack, PickerPart::Wheel).ok_or("no wheel")?;
    let pressed_reply = stack.respond(&pressed(wheel_x, wheel_y), 0.0, &mut atlas);
    let colour = picked_colour(&pressed_reply.choices).ok_or("no colour")?;
    let ended = stack.respond(&released(wheel_x, wheel_y), 0.0, &mut atlas);
    let shown = hsv_of_rgb(0.2, 0.4, 0.6).value;
    let hanging_y = anchor.y + anchor.height - ANCHOR_OVERLAP_POINTS;

    assert!(
        (rect.y - hanging_y).abs() < 0.01 && (rect.x - anchor.x).abs() < 0.01,
        "the picker overlaps the swatch's bottom edge by offset_overlap (interface_region_popup.cc:289)"
    );
    assert!(colour.iter().take(3).all(|channel| (channel - shown).abs() < COLOUR_TOLERANCE), "{colour:?}");
    assert_eq!(ended.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Released));
    assert!(!stack.is_empty());

    Ok(())
}

#[test]
fn the_value_slider_the_fields_and_hex_change_the_colour() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(&mut stack, &mut atlas, spec_of(picker(), swatch(), PopupPlacement::BelowAnchor))?;

    let popup_rect = stack.popups().first().ok_or("no picker")?.rect;
    let (slider_x, _) = part_centre(&stack, PickerPart::ValueSlider).ok_or("no slider")?;
    let darkest = stack.respond(&pressed(slider_x, popup_rect.y + 170.0 - 0.5), 0.0, &mut atlas);

    stack.respond(&released(slider_x, popup_rect.y + 170.0), 0.0, &mut atlas);

    let (mode_x, mode_y) = part_centre(&stack, PickerPart::Mode(PickerMode::Rgb)).ok_or("no mode")?;

    stack.respond(&pressed(mode_x, mode_y), 0.0, &mut atlas);

    let (red_x, red_y) = part_centre(&stack, PickerPart::Field(0)).ok_or("no red field")?;

    stack.respond(&pressed(red_x, red_y), 0.0, &mut atlas);

    let reddened = stack.respond(&moved(red_x + 0.5 * FIELD_DRAG_POINTS_PER_UNIT, red_y), 0.0, &mut atlas);

    stack.respond(&released(red_x, red_y), 0.0, &mut atlas);

    let (hex_x, hex_y) = part_centre(&stack, PickerPart::Hex).ok_or("no hex")?;

    stack.respond(&pressed(hex_x, hex_y), 0.0, &mut atlas);
    stack.respond(&typed("00ff00zz"), 0.0, &mut atlas);

    let hexed = stack.respond(&key("return"), 0.0, &mut atlas);

    let dark = picked_colour(&darkest.choices).ok_or("no dark colour")?;
    let red = picked_colour(&reddened.choices).ok_or("no red")?;
    let green = picked_colour(&hexed.choices).ok_or("no green")?;

    assert!(dark.iter().take(3).all(|channel| *channel < 0.01), "{dark:?}");
    assert!((red[0] - 0.5).abs() < 0.01, "{red:?}");
    assert!((green[1] - 1.0).abs() < COLOUR_TOLERANCE && green[0].abs() < COLOUR_TOLERANCE, "{green:?}");

    Ok(())
}
