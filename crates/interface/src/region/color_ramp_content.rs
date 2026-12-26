use melyth_action_values::curves::text_color_band::ColorBand;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::mapping_edits::ColorRampOwner;
use melyth_action_values::modifiers::color_ramps::ModifierRamp;
use melyth_action_values::rigging::line_style::data::LineStyleModifierStack;
use melyth_action_values::rigging::line_style::id::LineStyleId;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::RampStop;

use crate::panels::properties_content::{CurveWidgetOwner, PropertiesContent, RampContent};
use crate::panels::template_widgets::{ramp_colour_suffix, ramp_position_suffix};

pub const RAMP_PREFIX: &str = "colour_ramp.";
pub const PAINT_BRUSH_OWNER: &str = "paint_brush";
pub const TEXTURE_OWNER: &str = "texture";

pub const LINE_STYLE_OWNER: &str = "line_style";

const MODIFIER_OWNER: &str = "modifier";

fn rgba_of(colour: [f32; 4]) -> Rgba {
    Rgba::new(colour[0], colour[1], colour[2], colour[3])
}

pub fn ramp_content_of(
    control_id: String,
    owner: ColorRampOwner,
    stops: &[(f32, [f32; 4])],
    active: usize,
) -> RampContent {
    RampContent {
        control_id,
        owner: CurveWidgetOwner::Ramp(owner),
        stops: stops
            .iter()
            .map(|(position, colour)| RampStop { position: *position, colour: rgba_of(*colour) })
            .collect(),
        active: (active < stops.len()).then_some(active),
    }
}

pub fn ramp_locals(ramp: &RampContent, content: &mut PropertiesContent) {
    let Some(stop) = ramp.active.and_then(|index| ramp.stops.get(index)) else { return };

    let colour = stop.colour;

    content.local_values.extend([
        (format!("{}{}", ramp.control_id, ramp_position_suffix()), ShownValue::Real(f64::from(stop.position))),
        (
            format!("{}{}", ramp.control_id, ramp_colour_suffix()),
            ShownValue::Reals([colour.red, colour.green, colour.blue, colour.alpha].map(f64::from).to_vec()),
        ),
    ]);
}

pub fn add_modifier_ramp(
    family: String,
    (part, index, ramp): (PartId, u32, ModifierRamp),
    band: &ColorBand,
    content: &mut PropertiesContent,
) {
    let stops: Vec<(f32, [f32; 4])> = band.stops.iter().map(|stop| (stop.position, stop.color)).collect();
    let shown = ramp_content_of(
        format!("{RAMP_PREFIX}{MODIFIER_OWNER}.{}.{index}.{}", part.0, ramp.field_path()),
        ColorRampOwner::Modifier { part: part.0, index, ramp },
        &stops,
        band.active,
    );

    ramp_locals(&shown, content);
    content.ramps.push((family, shown));
}

fn parse_modifier_ramp(owner: &str) -> Option<ColorRampOwner> {
    let mut words = owner.strip_prefix(MODIFIER_OWNER)?.strip_prefix('.')?.splitn(3, '.');
    let part = words.next()?.parse().ok()?;
    let index = words.next()?.parse().ok()?;
    let field = words.next()?;
    let ramp = ModifierRamp::ALL.into_iter().find(|ramp| ramp.field_path() == field)?;

    Some(ColorRampOwner::Modifier { part, index, ramp })
}

pub fn add_line_style_ramp(
    family: String,
    (line_style, stack, index): (LineStyleId, LineStyleModifierStack, u32),
    band: &ColorBand,
    content: &mut PropertiesContent,
) {
    let stops: Vec<(f32, [f32; 4])> = band.stops.iter().map(|stop| (stop.position, stop.color)).collect();
    let shown = ramp_content_of(
        format!("{RAMP_PREFIX}{LINE_STYLE_OWNER}.{}.{}.{index}", line_style.0, stack.identifier()),
        ColorRampOwner::LineStyleModifier { line_style: line_style.0, stack, index },
        &stops,
        band.active,
    );

    ramp_locals(&shown, content);
    content.ramps.push((family, shown));
}

fn parse_line_style_ramp(owner: &str) -> Option<ColorRampOwner> {
    let mut words = owner.strip_prefix(LINE_STYLE_OWNER)?.strip_prefix('.')?.splitn(3, '.');
    let line_style = words.next()?.parse().ok()?;
    let stack = LineStyleModifierStack::named(words.next()?)?;
    let index = words.next()?.parse().ok()?;

    Some(ColorRampOwner::LineStyleModifier { line_style, stack, index })
}

pub fn parse_ramp_owner(paint_mode: Option<PaintMode>, control_id: &str) -> Option<ColorRampOwner> {
    let owner = control_id.strip_prefix(RAMP_PREFIX)?;
    if owner == PAINT_BRUSH_OWNER {
        return Some(ColorRampOwner::PaintBrush { paint_mode });
    }

    if let Some(found) = parse_modifier_ramp(owner) {
        return Some(found);
    }

    if let Some(found) = parse_line_style_ramp(owner) {
        return Some(found);
    }

    let texture: u64 = owner.strip_prefix(TEXTURE_OWNER)?.strip_prefix('.')?.parse().ok()?;

    Some(ColorRampOwner::Texture { texture })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_modifier_ramp_is_named_by_an_id_that_reads_back_to_its_owner() {
        for ramp in ModifierRamp::ALL {
            let mut content = PropertiesContent::default();

            add_modifier_ramp("family".to_owned(), (PartId(7), 2, ramp), &ColorBand::new(false), &mut content);

            let (family, shown) = &content.ramps[0];
            let owner = ColorRampOwner::Modifier { part: 7, index: 2, ramp };

            assert_eq!(family, "family");
            assert_eq!(parse_ramp_owner(None, &shown.control_id), Some(owner));
            assert_eq!(content.local_values.len(), 2, "the active stop shows its position and color");
        }

        assert_eq!(parse_ramp_owner(None, "colour_ramp.modifier.7.2.no_such_ramp"), None);
        assert_eq!(parse_ramp_owner(None, "colour_ramp.texture.4"), Some(ColorRampOwner::Texture { texture: 4 }));
    }
}
