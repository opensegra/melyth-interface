use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::KeyframeEdit;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{KeyframeDecorator, PropertiesContent};
use crate::panels::template_texts::{TemplateText, template_pairs, template_text, template_words};
use melyth_foundation::names::name_words::leads_with;

const LABEL_SPLIT_FACTOR: f32 = 0.4;
const WORD_SEPARATOR: char = '_';

fn lock_of(identifier: &str) -> Option<&'static str> {
    template_pairs(TemplateText::LockedValues)
        .find(|(locked_value, _)| *locked_value == identifier)
        .map(|(_, lock)| lock)
}

fn is_locked_name(identifier: &str) -> bool {
    template_pairs(TemplateText::LockedValues).any(|(_, lock)| lock == identifier)
}

fn blank_label() -> PanelRow {
    PanelRow::Label { text: String::new(), icon: Some(template_text(TemplateText::DecoratorBlankIcon).to_owned()) }
}

pub fn keyframe_decorator(path: &str, state: KeyframeDecorator, enabled: bool) -> PanelRow {
    let (edit, icon, tooltip, clickable) = match state {
        KeyframeDecorator::Plain => {
            (KeyframeEdit::Insert, TemplateText::DecoratePlainIcon, TemplateText::KeyframeInsertTooltip, true)
        }
        KeyframeDecorator::Animated => {
            (KeyframeEdit::Insert, TemplateText::DecorateAnimatedIcon, TemplateText::KeyframeInsertTooltip, true)
        }
        KeyframeDecorator::Keyed => {
            (KeyframeEdit::Delete, TemplateText::DecorateKeyedIcon, TemplateText::KeyframeDeleteTooltip, true)
        }
        KeyframeDecorator::Overridden => {
            (KeyframeEdit::Insert, TemplateText::DecorateOverrideIcon, TemplateText::KeyframeInsertTooltip, true)
        }
        KeyframeDecorator::Driven => {
            (KeyframeEdit::Insert, TemplateText::DecorateDrivenIcon, TemplateText::KeyframeDrivenTooltip, false)
        }
    };

    PanelRow::Tooltip {
        text: template_text(tooltip).to_owned(),
        children: vec![PanelRow::Operator {
            operation: PressedOperation::Keyframe { path: path.to_owned(), edit },
            label: String::new(),
            icon: Some(template_text(icon).to_owned()),
            enabled: enabled && clickable,
        }],
    }
}

struct LockedValue<'node> {
    path: &'node str,
    label: &'node str,
    length: u8,
    precision: u8,
    unit: &'node Option<String>,
    enabled: bool,
}

pub fn with_lock_columns(nodes: Vec<PanelRow>, content: &PropertiesContent) -> Vec<PanelRow> {
    let lock_paths: Vec<String> = nodes
        .iter()
        .filter_map(unwrapped_property_path)
        .filter(|path| leads_with(identifier_of(path), &[template_text(TemplateText::LockWord)], WORD_SEPARATOR))
        .map(str::to_owned)
        .collect();
    let has_lock = |path: &str| lock_paths.iter().any(|found| found == path);
    let mut consumed = false;

    let rewritten: Vec<PanelRow> = nodes
        .into_iter()
        .map(|node| match lock_rows_of(&node, &has_lock, content) {
            Some(rows) => {
                consumed = true;

                rows
            }
            None => node,
        })
        .collect();
    if !consumed {
        return rewritten;
    }

    rewritten
        .into_iter()
        .filter(|node| {
            unwrapped_property_path(node).is_none_or(|path| {
                let identifier = identifier_of(path);

                identifier != template_text(TemplateText::FourDLock) && !is_locked_name(identifier)
            })
        })
        .map(|node| rotation_mode_row(node, content))
        .collect()
}

fn rotation_mode_row(node: PanelRow, content: &PropertiesContent) -> PanelRow {
    let PanelRow::Property { field: path, label, control: control @ PropertyControl::Choice { .. }, icon, enabled } =
        node
    else {
        return node;
    };
    if identifier_of(&path) != template_text(TemplateText::RotationMode) {
        return PanelRow::Property { field: path, label, control, icon, enabled };
    }

    let decorator = keyframe_decorator(&path, content.decorator_of(&path), enabled);
    let menu = PanelRow::Property { field: path, label: String::new(), control, icon, enabled };

    PanelRow::Row {
        children: vec![
            PanelRow::Split {
                factor: LABEL_SPLIT_FACTOR,
                children: vec![
                    PanelRow::StyledLabel {
                        text: label,
                        icon: None,
                        alignment: LabelAlignment::Right,
                        tone: LabelTone::Normal,
                    },
                    PanelRow::Row { children: vec![menu, blank_label()], aligned: true },
                ],
            },
            decorator,
        ],
        aligned: true,
    }
}

fn unwrapped_property_path(node: &PanelRow) -> Option<&str> {
    match node {
        PanelRow::Shown { children, .. } if children.len() == 1 => unwrapped_property_path(&children[0]),
        _ => node.property_path(),
    }
}

fn identifier_of(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

fn sibling_path(path: &str, identifier: &str) -> String {
    match path.rsplit_once('.') {
        Some((owner, _)) => format!("{owner}.{identifier}"),
        None => identifier.to_owned(),
    }
}

fn lock_rows_of(node: &PanelRow, has_lock: &dyn Fn(&str) -> bool, content: &PropertiesContent) -> Option<PanelRow> {
    match node {
        PanelRow::Shown { condition, children } if children.len() == 1 => {
            let rows = lock_rows_of(&children[0], has_lock, content)?;

            Some(PanelRow::Shown { condition: condition.clone(), children: vec![rows] })
        }
        PanelRow::Property {
            field: path,
            label,
            control: PropertyControl::Vector { length, precision, unit, .. },
            enabled,
            ..
        } => {
            let identifier = identifier_of(path);
            let lock = lock_of(identifier)?;
            let lock_path = sibling_path(path, lock);
            if !has_lock(&lock_path) {
                return None;
            }

            let four_d_lock = sibling_path(path, template_text(TemplateText::FourDLock));
            let locked = LockedValue { path, label, length: *length, precision: *precision, unit, enabled: *enabled };

            let four_d = has_lock(&four_d_lock).then_some(four_d_lock.as_str());

            Some(locked_value_rows(&locked, &lock_path, four_d, content))
        }
        _ => None,
    }
}

fn locked_value_rows(
    locked: &LockedValue<'_>,
    lock_path: &str,
    four_d_lock: Option<&str>,
    content: &PropertiesContent,
) -> PanelRow {
    let axes_text = if locked.length == 4 { TemplateText::FourAxes } else { TemplateText::ThreeAxes };
    let axes: Vec<&str> = template_words(axes_text).collect();
    let mut labels = Vec::with_capacity(axes.len());
    let mut numbers = Vec::with_capacity(axes.len());
    let mut locks = Vec::with_capacity(axes.len());
    let mut decorators = Vec::with_capacity(axes.len());

    for (element, axis) in axes.iter().enumerate() {
        let element_path = format!("{}[{element}]", locked.path);
        let text = if element == 0 { format!("{} {axis}", locked.label) } else { (*axis).to_owned() };
        let element_lock = match (locked.length, four_d_lock) {
            (4, Some(four_d)) if element == 0 => Some(four_d.to_owned()),
            (4, _) if element == 0 => None,
            (4, _) => Some(format!("{lock_path}[{}]", element - 1)),
            _ => Some(format!("{lock_path}[{element}]")),
        };

        labels.push(PanelRow::StyledLabel {
            text,
            icon: None,
            alignment: LabelAlignment::Right,
            tone: LabelTone::Normal,
        });
        numbers.push(PanelRow::Property {
            field: PanelField::of(element_path.clone()),
            label: String::new(),
            control: PropertyControl::Number {
                minimum: f64::NEG_INFINITY,
                maximum: f64::INFINITY,
                step: 1.0,
                precision: locked.precision,
                unit: locked.unit.clone(),
                soft_range: None,
            },
            icon: None,
            enabled: locked.enabled,
        });
        locks.push(lock_node(element_lock, locked.label, locked.enabled));
        decorators.push(keyframe_decorator(&element_path, content.decorator_of(&element_path), locked.enabled));
    }

    PanelRow::Row {
        children: vec![
            PanelRow::Split {
                factor: LABEL_SPLIT_FACTOR,
                children: vec![
                    PanelRow::Column { children: labels, aligned: true, heading: None },
                    PanelRow::Row {
                        children: vec![
                            PanelRow::Column { children: numbers, aligned: true, heading: None },
                            PanelRow::Column { children: locks, aligned: true, heading: None },
                        ],
                        aligned: true,
                    },
                ],
            },
            PanelRow::Column { children: decorators, aligned: true, heading: None },
        ],
        aligned: true,
    }
}

fn lock_node(lock_path: Option<String>, label: &str, enabled: bool) -> PanelRow {
    let Some(path) = lock_path else {
        return blank_label();
    };

    PanelRow::Tooltip {
        text: template_text(TemplateText::LockTooltip).replace("{label}", label),
        children: vec![PanelRow::Property {
            field: PanelField::of(path),
            label: String::new(),
            control: PropertyControl::Toggle,
            icon: Some(template_text(TemplateText::LockIcon).to_owned()),
            enabled,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::property_button_ids::{
        keyframe_decorator_id, keyframed_path_of, unkey_decorator_id, unkeyed_path_of,
    };

    fn vector(path: &str, label: &str, length: u8) -> PanelRow {
        PanelRow::Property {
            field: PanelField::of(path.to_owned()),
            label: label.to_owned(),
            control: PropertyControl::Vector { length, minimum: 0.0, maximum: 1.0, precision: 5, unit: None },
            icon: None,
            enabled: true,
        }
    }

    fn toggle(path: &str) -> PanelRow {
        PanelRow::Property {
            field: PanelField::of(path.to_owned()),
            label: "Lock".to_owned(),
            control: PropertyControl::Toggle,
            icon: None,
            enabled: true,
        }
    }

    fn debug_text(nodes: &[PanelRow]) -> String {
        format!("{nodes:?}")
    }

    #[test]
    fn locks_become_icons_beside_each_element() {
        let nodes = with_lock_columns(
            vec![vector("objects[\"Cube\"].location", "Location", 3), toggle("objects[\"Cube\"].lock_location")],
            &PropertiesContent::default(),
        );
        let text = debug_text(&nodes);

        assert_eq!(nodes.len(), 1);
        assert!(text.contains("objects[\\\"Cube\\\"].location[2]"));
        assert!(text.contains("objects[\\\"Cube\\\"].lock_location[0]"));
        assert!(text.contains("DECORATE_UNLOCKED"));
        assert!(text.contains("Location X"));
        assert!(text.contains("Keyframe { path: \"objects[\\\"Cube\\\"].location[1]\", edit: Insert }"));
    }

    #[test]
    fn a_quaternion_takes_the_four_d_lock_first() {
        let nodes = with_lock_columns(
            vec![
                vector("bone.rotation_quaternion", "Rotation", 4),
                toggle("bone.lock_rotation_w"),
                toggle("bone.lock_rotation"),
            ],
            &PropertiesContent::default(),
        );
        let text = debug_text(&nodes);

        assert_eq!(nodes.len(), 1);
        assert!(text.contains("\"bone.lock_rotation_w\""));
        assert!(text.contains("bone.lock_rotation[2]"));
        assert!(text.contains("Rotation W"));
    }

    #[test]
    fn the_decorator_column_sits_outside_the_label_split() {
        let nodes = with_lock_columns(
            vec![vector("objects[\"Cube\"].location", "Location", 3), toggle("objects[\"Cube\"].lock_location")],
            &PropertiesContent::default(),
        );
        let outside = match nodes.as_slice() {
            [PanelRow::Row { children, aligned: true }] => match children.as_slice() {
                [PanelRow::Split { children: split, .. }, PanelRow::Column { children: decorators, .. }] => {
                    split.len() == 2 && decorators.len() == 3 && !debug_text(split).contains("DECORATE\"")
                }
                _ => false,
            },
            _ => false,
        };

        assert!(outside, "the split must divide only what the decorator column leaves: {nodes:?}");
    }

    #[test]
    fn a_value_without_its_lock_is_left_alone() {
        let nodes = vec![vector("objects[\"Cube\"].delta_location", "Delta Location", 3)];

        assert_eq!(with_lock_columns(nodes.clone(), &PropertiesContent::default()), nodes);
    }

    #[test]
    fn decorators_show_the_key_state_and_a_keyed_dot_deletes() {
        let keyed = format!("{:?}", keyframe_decorator("a.b[0]", KeyframeDecorator::Keyed, true));
        let driven = keyframe_decorator("a.b[0]", KeyframeDecorator::Driven, true);

        assert!(keyed.contains("DECORATE_KEYFRAME") && keyed.contains("edit: Delete"));
        assert!(
            format!("{:?}", keyframe_decorator("a.b[0]", KeyframeDecorator::Animated, true))
                .contains("DECORATE_ANIMATE")
        );
        assert!(matches!(&driven, PanelRow::Tooltip { children, .. }
            if matches!(&children[0], PanelRow::Operator { enabled: false, icon: Some(icon), .. } if icon == "DECORATE_DRIVER")));
    }

    #[test]
    fn decorator_ids_round_trip() {
        assert_eq!(unkeyed_path_of(&unkey_decorator_id("a.b[1]")), Some("a.b[1]"));
        assert_eq!(keyframed_path_of(&keyframe_decorator_id("a.b[1]")), Some("a.b[1]"));
        assert_eq!(keyframed_path_of("decorator.keyframe:"), None);
    }

    #[test]
    fn the_rotation_mode_is_a_labelled_split_row_with_a_blank_beside_its_menu() {
        let mode = PanelRow::Property {
            field: PanelField::of("objects[\"Cube\"].rotation_mode".to_owned()),
            label: "Mode".to_owned(),
            control: PropertyControl::Choice { options: Vec::new(), expanded: false },
            icon: None,
            enabled: true,
        };
        let nodes = with_lock_columns(
            vec![
                vector("objects[\"Cube\"].rotation_euler", "Rotation", 3),
                toggle("objects[\"Cube\"].lock_rotation"),
                mode,
            ],
            &PropertiesContent::default(),
        );
        let shaped = matches!(nodes.last(), Some(PanelRow::Row { children, aligned: true }) if matches!(
            children.as_slice(),
            [PanelRow::Split { children: split, .. }, _] if matches!(
                split.as_slice(),
                [PanelRow::StyledLabel { text, .. }, PanelRow::Row { children: values, aligned: true }]
                    if text == "Mode" && matches!(
                        values.as_slice(),
                        [PanelRow::Property { label, .. }, PanelRow::Label { icon: Some(icon), .. }]
                            if label.is_empty() && icon == "BLANK1"
                    )
            )
        ));

        assert!(shaped, "{}", debug_text(&nodes));
    }
}
