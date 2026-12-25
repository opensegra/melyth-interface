use std::collections::HashMap;

use crate::hit_path::hit_list::{HitTarget, WidgetKind};
use crate::outliner::outliner_property_cell::titled_words;
use crate::screen::screen_tooltips::hovered_control_of;
use melyth_interface_draw::point_rect::PointRect;

const VIEWPORT_LABEL: &str = "3D viewport";
const CHOSEN_WORD: &str = "selected";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessibleRole {
    Control(WidgetKind),
    Viewport,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccessibleControl {
    pub key: String,
    pub role: AccessibleRole,
    pub label: String,
    pub help: Option<String>,
    pub shown: Option<String>,
    pub enabled: bool,
    pub rect: PointRect,
}

impl AccessibleControl {
    pub fn of_viewport(area: i64, rect: PointRect, scene: &str) -> Self {
        Self {
            key: format!("viewport.{area}"),
            role: AccessibleRole::Viewport,
            label: VIEWPORT_LABEL.to_owned(),
            help: None,
            shown: Some(scene.to_owned()),
            enabled: true,
            rect,
        }
    }

    fn of_target(area: i64, target: &HitTarget) -> Option<Self> {
        if target.kind == WidgetKind::ScrollBar || target.rect.width <= 0.0 || target.rect.height <= 0.0 {
            return None;
        }

        let words = hovered_control_of(area, target)?.spec;
        let (label, help) = match (words.label, words.description) {
            (Some(label), description) => (label, description),
            (None, description) => (description?, None),
        };
        let option = target.option_offered().map(|offered| offered.identifier);
        let (label, shown) = match option {
            Some(option) => {
                let chosen = words.shown_value.as_deref() == Some(option.as_str());
                let named = format!("{label}: {}", titled_words(&option.to_lowercase()));

                (named, chosen.then(|| CHOSEN_WORD.to_owned()))
            }
            None => (label, words.shown_value),
        };

        Some(Self {
            key: format!("{area}.{}", target.control_id),
            role: AccessibleRole::Control(target.kind),
            label,
            help,
            shown,
            enabled: target.enabled,
            rect: target.rect,
        })
    }
}

pub fn accessible_controls<'targets>(
    targets: impl IntoIterator<Item = (i64, &'targets HitTarget)>,
) -> Vec<AccessibleControl> {
    let mut repeats: HashMap<String, usize> = HashMap::new();
    let mut controls: Vec<AccessibleControl> =
        targets.into_iter().filter_map(|(area, target)| AccessibleControl::of_target(area, target)).collect();

    for control in &mut controls {
        let seen = repeats.entry(control.key.clone()).or_default();

        if *seen > 0 {
            control.key = format!("{}#{seen}", control.key);
        }

        *seen += 1;
    }

    controls
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::hit_list::HitAction;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;
    use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

    fn target(kind: WidgetKind, control_id: &str, tooltip: Option<&str>) -> HitTarget {
        HitTarget {
            rect: PointRect::new(10.0, 20.0, 80.0, 20.0),
            kind,
            control_id: control_id.to_owned(),
            tooltip: tooltip.map(str::to_owned),
            enabled: true,
            ..HitTarget::default()
        }
    }

    fn mode_option(element: u8) -> HitTarget {
        let options = ["SOLID", "WIREFRAME"].map(|identifier| ChoiceOption {
            identifier: identifier.to_owned(),
            label: identifier.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        });
        let action = HitAction::SetProperty {
            field: "shading.type".to_owned().into(),
            control: PropertyControl::Choice { options: options.to_vec(), expanded: true },
            current: ShownValue::Choice("SOLID".to_owned()),
            element: Some(element),
        };

        HitTarget { action, ..target(WidgetKind::ChoiceOption, "shading.type", Some("Shading")) }
    }

    #[test]
    fn a_control_is_spoken_with_the_words_its_tooltip_shows() {
        let save = target(WidgetKind::Button, "file.save", Some("Save the file"));
        let controls = accessible_controls([(3, &save)]);

        assert_eq!(controls.len(), 1);
        assert_eq!(controls[0].label, "Save the file");
        assert_eq!(controls[0].role, AccessibleRole::Control(WidgetKind::Button));
        assert_eq!(controls[0].rect, save.rect);
    }

    #[test]
    fn each_option_of_a_choice_has_its_own_name_and_only_the_chosen_one_says_so() {
        let (solid, wireframe) = (mode_option(0), mode_option(1));
        let controls = accessible_controls([(3, &solid), (3, &wireframe)]);

        assert_eq!(controls[0].label, "Shading: Solid");
        assert_eq!(controls[0].shown.as_deref(), Some("selected"));
        assert_eq!(controls[1].label, "Shading: Wireframe");
        assert_eq!(controls[1].shown, None);
        assert_ne!(controls[0].key, controls[1].key);
    }

    #[test]
    fn a_scroll_bar_and_a_silent_mark_are_left_out() {
        let bar = target(WidgetKind::ScrollBar, "bar", Some("Scroll"));
        let mark = target(WidgetKind::Button, "mark", None);

        assert!(accessible_controls([(3, &bar), (3, &mark)]).is_empty());
    }
}
