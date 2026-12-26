use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitTarget, WidgetId, WidgetKind};
use crate::hit_path::region_event::RegionCommand;
use crate::layout::widget_identity::widget_id_of;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::properties_content::{PropertiesContent, StackKind};

const ACTIVATED_STACKS: [StackKind; 2] = [StackKind::Modifier, StackKind::StripModifier];
const ACTIVE_FIELD: &str = "is_active";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveStackPanels {
    path_of_panel: Vec<(String, String)>,
}

impl ActiveStackPanels {
    pub fn of(panels: &[PanelDefinition], content: &PropertiesContent) -> Self {
        let path_of_panel = ACTIVATED_STACKS
            .into_iter()
            .flat_map(|kind| {
                content.stack(kind).iter().enumerate().map(move |(index, entry)| {
                    (format!("{}.{index}", kind.id()), format!("{}.{ACTIVE_FIELD}", entry.path))
                })
            })
            .filter(|(id, _)| panels.iter().any(|panel| panel.id == *id))
            .collect();

        Self { path_of_panel }
    }

    pub fn paths(&self) -> impl Iterator<Item = String> {
        self.path_of_panel.iter().map(|(_, path)| path.clone())
    }

    pub fn active_among(&self, values: &HashMap<String, ShownValue>) -> Vec<WidgetId> {
        self.path_of_panel
            .iter()
            .filter(|(_, path)| values.get(path) == Some(&ShownValue::Flag(true)))
            .map(|(id, _)| widget_id_of(id))
            .collect()
    }

    pub fn activation_at(
        &self,
        point: RegionPoint,
        targets: &[HitTarget],
        values: &HashMap<String, ShownValue>,
    ) -> Option<RegionCommand> {
        let headers = targets.iter().filter(|target| target.kind == WidgetKind::PanelHeader);
        let held = headers
            .filter(|header| header.rect.y <= point.y)
            .filter_map(|header| {
                let (_, path) = self.path_of_panel.iter().find(|(id, _)| *id == header.control_id)?;

                Some((header.rect.y, path))
            })
            .max_by(|(first, _), (second, _)| first.total_cmp(second));
        let (_, path) = held?;

        if values.get(path) != Some(&ShownValue::Flag(false)) {
            return None;
        }

        Some(RegionCommand::SetProperty {
            field: PanelField::of(path.clone()),
            value: ShownValue::Flag(true),
            gesture: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface_draw::point_rect::PointRect;

    fn stacked() -> ActiveStackPanels {
        ActiveStackPanels {
            path_of_panel: vec![
                ("first".to_owned(), "a.is_active".to_owned()),
                ("second".to_owned(), "b.is_active".to_owned()),
            ],
        }
    }

    fn header(id: &str, y: f32) -> HitTarget {
        HitTarget {
            rect: PointRect::new(0.0, y, 100.0, 20.0),
            kind: WidgetKind::PanelHeader,
            control_id: id.to_owned(),
            ..HitTarget::default()
        }
    }

    fn first_is_active() -> HashMap<String, ShownValue> {
        HashMap::from([
            ("a.is_active".to_owned(), ShownValue::Flag(true)),
            ("b.is_active".to_owned(), ShownValue::Flag(false)),
        ])
    }

    #[test]
    fn the_panel_whose_block_is_active_is_the_outlined_one() {
        assert_eq!(stacked().active_among(&first_is_active()), [widget_id_of("first")]);
    }

    #[test]
    fn a_press_in_a_panel_body_makes_its_block_the_active_one() {
        let targets = [header("first", 0.0), header("second", 60.0)];
        let values = first_is_active();
        let pressed = |y: f32| stacked().activation_at(RegionPoint { x: 10.0, y }, &targets, &values);

        assert!(pressed(30.0).is_none(), "the first one is active already");
        assert!(matches!(
            pressed(90.0),
            Some(RegionCommand::SetProperty { field, value: ShownValue::Flag(true), .. }) if field.path() == "b.is_active"
        ));
    }
}
