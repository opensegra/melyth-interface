use crate::hit_path::hit_list::{HitAction, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::layout_pass::{HitSpec, LayoutPass};
use crate::layout::property_widgets::{LabelWithIcon, PropertyNode};
use crate::layout::widget_identity::widget_id_of;
use crate::layout::widget_look::{WidgetFlags, WidgetLook, off_state_icon_tint};
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::names::name_words::leads_with;

const DECORATOR_ICON_WORD: &str = "DECORATE";
const TOGGLED_SUFFIXES: [(&str, &str); 2] = [("_UNLOCKED", "_LOCKED"), ("_OFF", "_ON")];
const RESTRICTION_WORDS: [&str; 2] = ["HIDE", "RESTRICT"];

pub fn is_embossless_icon(icon: Option<&str>) -> bool {
    icon.is_some_and(|name| name.split('_').next() == Some(DECORATOR_ICON_WORD))
}

pub fn pick_toggle_icon(icon: &str, on: bool) -> String {
    let names_a_restriction = RESTRICTION_WORDS.iter().any(|word| leads_with(icon, &[word], '_'));
    let wants_toggled = on != names_a_restriction;

    TOGGLED_SUFFIXES
        .iter()
        .find_map(|(plain, toggled)| {
            let stem = icon.strip_suffix(plain).or_else(|| icon.strip_suffix(toggled))?;

            Some(format!("{stem}{}", if wants_toggled { toggled } else { plain }))
        })
        .unwrap_or_else(|| icon.to_owned())
}

impl LayoutPass<'_> {
    pub fn paint_icon_toggle(&mut self, property: &PropertyNode<'_>, icon: &str, shown: &ShownValue, rect: PointRect) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let checked = matches!(shown, ShownValue::Flag(true));
        let embossless = is_embossless_icon(Some(icon));
        let flags = WidgetFlags {
            hovered: property.enabled && self.is_hovered(widget),
            selected: checked && !embossless,
            disabled: !property.enabled || self.inactive,
        };
        let look = WidgetLook::resolve(&theme.toggle, flags);
        let shown_icon = pick_toggle_icon(icon, checked);
        let painted = if embossless {
            LabelWithIcon::embossless("", Some(&shown_icon), rect, TextAlignment::Center, look.text)
        } else {
            self.paint_widget_box(rect, &look, &theme.toggle, AlignedNeighbours::NONE);

            LabelWithIcon::embossed("", Some(&shown_icon), rect, TextAlignment::Center, look.text)
        };

        self.paint_label_with_icon(&painted.tinted(off_state_icon_tint(&look, flags)));
        self.push_hit(HitSpec {
            rect,
            widget,
            kind: WidgetKind::Toggle,
            control_id: property.path,
            tooltip: property.label,
            action: HitAction::SetProperty {
                field: property.path.to_owned().into(),
                control: property.control.clone(),
                current: shown.clone(),
                element: None,
            },
            enabled: property.enabled,
        });
    }

    pub fn paint_embossless_operator(
        &mut self,
        operation: &PressedOperation,
        icon: &str,
        enabled: bool,
        rect: PointRect,
    ) {
        let control_id = operation.control_id();
        let id = control_id.as_str();
        let theme = self.theme;
        let widget = widget_id_of(id);
        let flags = WidgetFlags {
            hovered: enabled && self.is_hovered(widget),
            selected: false,
            disabled: !enabled || self.inactive,
        };
        let look = WidgetLook::resolve(&theme.regular, flags);
        let painted = LabelWithIcon::embossless("", Some(icon), rect, TextAlignment::Center, look.text);

        self.paint_label_with_icon(&painted);
        self.push_hit(HitSpec {
            rect,
            widget,
            kind: WidgetKind::Button,
            control_id: id,
            tooltip: "",
            action: HitAction::RunOperator { operation: operation.clone() },
            enabled,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_lock_shows_the_locked_icon() {
        assert_eq!(pick_toggle_icon("DECORATE_UNLOCKED", true), "DECORATE_LOCKED");
        assert_eq!(pick_toggle_icon("DECORATE_UNLOCKED", false), "DECORATE_UNLOCKED");
        assert_eq!(pick_toggle_icon("RADIOBUT_OFF", true), "RADIOBUT_ON");
        assert_eq!(pick_toggle_icon("FAKE_USER_ON", false), "FAKE_USER_OFF");
    }

    #[test]
    fn a_restriction_icon_names_the_restriction_not_the_flag() {
        assert_eq!(pick_toggle_icon("HIDE_OFF", true), "HIDE_OFF");
        assert_eq!(pick_toggle_icon("HIDE_OFF", false), "HIDE_ON");
        assert_eq!(pick_toggle_icon("HIDE_ON", true), "HIDE_OFF");
        assert_eq!(pick_toggle_icon("RESTRICT_SELECT_OFF", true), "RESTRICT_SELECT_OFF");
        assert_eq!(pick_toggle_icon("RESTRICT_SELECT_OFF", false), "RESTRICT_SELECT_ON");
        assert_eq!(pick_toggle_icon("RESTRICT_VIEW_OFF", true), "RESTRICT_VIEW_OFF");
    }

    #[test]
    fn only_decorators_draw_without_emboss() {
        assert!(is_embossless_icon(Some("DECORATE")));
        assert!(is_embossless_icon(Some("DECORATE_KEYFRAME")));
        assert!(!is_embossless_icon(Some("ADD")));
        assert!(!is_embossless_icon(None));
    }
}
