use crate::hit_path::hit_list::{HitAction, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::label_with_icon::LabelWithIcon;
use crate::layout::layout_pass::{HitSpec, LayoutPass};
use crate::layout::property_widgets::PropertyNode;
use crate::layout::widget_identity::widget_id_of;
use crate::layout::widget_look::{WidgetFlags, WidgetLook, off_state_icon_tint};
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::names::name_words::leads_with;

const DECORATOR_ICON_WORD: &str = "DECORATE";
const TOGGLED_SUFFIXES: [(&str, &str); 2] = [("_UNLOCKED", "_LOCKED"), ("_OFF", "_ON")];
const RESTRICTION_WORDS: [&str; 2] = ["HIDE", "RESTRICT"];
const HIDE_FIELD: &str = "hide";
const TOGGLED_ICONS: [(&str, &str); 5] = [
    ("UNLOCKED", "LOCKED"),
    ("CLIPUV_HLT", "CLIPUV_DEHLT"),
    ("SELECT_INTERSECT", "SELECT_DIFFERENCE"),
    ("DISCLOSURE_TRI_RIGHT", "DISCLOSURE_TRI_DOWN"),
    ("CHECKBOX_DEHLT", "CHECKBOX_HLT"),
];

pub fn is_embossless_icon(icon: Option<&str>) -> bool {
    icon.is_some_and(|name| name.split('_').next() == Some(DECORATOR_ICON_WORD))
}

pub fn pick_toggle_icon(icon: &str, on: bool) -> String {
    let names_a_restriction = RESTRICTION_WORDS.iter().any(|word| leads_with(icon, &[word], '_'));
    let wants_toggled = on != names_a_restriction;

    if let Some((plain, toggled)) = TOGGLED_ICONS.iter().find(|(plain, toggled)| icon == *plain || icon == *toggled) {
        return if wants_toggled { *toggled } else { *plain }.to_owned();
    }

    TOGGLED_SUFFIXES
        .iter()
        .find_map(|(plain, toggled)| {
            let stem = icon.strip_suffix(plain).or_else(|| icon.strip_suffix(toggled))?;

            Some(format!("{stem}{}", if wants_toggled { toggled } else { plain }))
        })
        .unwrap_or_else(|| icon.to_owned())
}

fn sets_the_restriction(path: &str) -> bool {
    path.rsplit('.').next() == Some(HIDE_FIELD)
}

impl LayoutPass<'_> {
    pub fn paint_icon_toggle(&mut self, property: &PropertyNode<'_>, icon: &str, shown: &ShownValue, rect: PointRect) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let checked = matches!(shown, ShownValue::Flag(true));
        let embossless = is_embossless_icon(Some(icon)) || self.presented.flat == Some(true);
        let flags = WidgetFlags {
            hovered: property.enabled && self.is_hovered(widget),
            selected: checked && !embossless,
            disabled: !property.enabled || self.inactive,
            standing: if embossless { None } else { self.states.standings.get(&widget).copied() },
        };
        let look = WidgetLook::resolve(&theme.toggle, flags);
        let shown_icon = pick_toggle_icon(icon, checked != sets_the_restriction(property.path));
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
            standing: None,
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
    fn a_hide_field_shows_the_closed_eye_while_it_is_on() {
        assert!(sets_the_restriction("grease_pencils[\"A\"].layers[\"B\"].hide"));
        assert!(!sets_the_restriction("view.show_object_viewport_mesh"));
        assert_eq!(pick_toggle_icon("HIDE_OFF", false), "HIDE_ON");
    }

    #[test]
    fn icons_without_a_shared_stem_change_in_pairs() {
        assert_eq!(pick_toggle_icon("UNLOCKED", true), "LOCKED");
        assert_eq!(pick_toggle_icon("CLIPUV_HLT", true), "CLIPUV_DEHLT");
        assert_eq!(pick_toggle_icon("SELECT_INTERSECT", false), "SELECT_INTERSECT");
    }

    #[test]
    fn only_decorators_draw_without_emboss() {
        assert!(is_embossless_icon(Some("DECORATE")));
        assert!(is_embossless_icon(Some("DECORATE_KEYFRAME")));
        assert!(!is_embossless_icon(Some("ADD")));
        assert!(!is_embossless_icon(None));
    }
}
