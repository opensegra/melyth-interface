use std::collections::HashMap;

use crate::fields::panel_field::PanelField;
use crate::hit_path::list_row_drop::RowLanding;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::property_standing::PropertyStanding;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WidgetId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WidgetKind {
    #[default]
    Button,
    Toggle,
    ChoiceOption,
    Number,
    Slider,
    TextField,
    Menu,
    Colour,
    PanelHeader,
    Tab,
    ScrollBar,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum HitAction {
    SetProperty {
        field: PanelField,
        control: PropertyControl,
        current: ShownValue,
        element: Option<u8>,
    },
    RunOperator {
        operation: crate::hit_path::pressed_operation::PressedOperation,
    },
    ChooseOperation {
        choices: Vec<OperationChoice>,
    },
    TogglePanel {
        id: String,
    },
    Scroll,
    DragArea {
        control_id: String,
    },
    #[default]
    ShowTooltip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OfferedOption {
    pub identifier: String,
    pub rect: PointRect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceBand {
    pub target: HitTarget,
    pub options: Vec<OfferedOption>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitTarget {
    pub rect: PointRect,
    pub widget: WidgetId,
    pub kind: WidgetKind,
    pub control_id: String,
    pub tooltip: Option<String>,
    pub label: Option<String>,
    pub drawn_text: String,
    pub action: HitAction,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HoveredControlFacts {
    pub control_id: String,
    pub property_path: Option<String>,
    pub operator_id: Option<String>,
    pub enabled: bool,
}

impl HitTarget {
    pub fn picks_alpha(&self) -> bool {
        match &self.action {
            HitAction::SetProperty { control: PropertyControl::Colour { has_alpha }, .. } => *has_alpha,
            HitAction::SetProperty { control: PropertyControl::PaletteSwatch { .. }, .. } => false,
            _ => true,
        }
    }

    pub fn hovered_control_facts(&self) -> HoveredControlFacts {
        let property_path = match &self.action {
            HitAction::SetProperty { field, .. } => Some(field.path().to_owned()),
            _ => None,
        };
        let operator_id = match &self.action {
            HitAction::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        };

        HoveredControlFacts { control_id: self.control_id.clone(), property_path, operator_id, enabled: self.enabled }
    }

    pub fn shown_value(&self) -> Option<String> {
        match &self.action {
            HitAction::SetProperty { current, .. } => current.shown_text(),
            _ => None,
        }
    }

    pub fn offered_options(&self) -> Option<Vec<String>> {
        let HitAction::SetProperty { control, .. } = &self.action else { return None };

        match control {
            PropertyControl::Choice { options, .. }
            | PropertyControl::ChoiceGrid { options, .. }
            | PropertyControl::IconView { options, .. }
            | PropertyControl::Search { options } => {
                Some(options.iter().map(|option| option.identifier.clone()).collect())
            }
            _ => None,
        }
    }

    pub fn option_offered(&self) -> Option<OfferedOption> {
        let HitAction::SetProperty { element: Some(element), .. } = &self.action else { return None };

        let identifier = self.offered_options()?.get(usize::from(*element))?.clone();

        Some(OfferedOption { identifier, rect: self.rect })
    }
}

pub fn merged_option_bands(targets: &[HitTarget]) -> Vec<ChoiceBand> {
    let mut bands: Vec<ChoiceBand> = Vec::with_capacity(targets.len());

    for target in targets {
        let offered = target.option_offered().filter(|_| target.kind == WidgetKind::ChoiceOption);
        let joins = offered.is_some()
            && bands.last().is_some_and(|last| {
                last.target.kind == WidgetKind::ChoiceOption && last.target.control_id == target.control_id
            });

        match (bands.last_mut(), offered) {
            (Some(last), Some(offered)) if joins => {
                last.target.rect = last.target.rect.union(offered.rect);
                last.options.push(offered);
            }
            (_, offered) => bands.push(ChoiceBand { target: target.clone(), options: offered.into_iter().collect() }),
        }
    }

    bands
}

pub fn kind_name(kind: WidgetKind) -> &'static str {
    match kind {
        WidgetKind::Button => "button",
        WidgetKind::Toggle => "toggle",
        WidgetKind::ChoiceOption => "choice_option",
        WidgetKind::Number => "number",
        WidgetKind::Slider => "slider",
        WidgetKind::TextField => "text_field",
        WidgetKind::Menu => "menu",
        WidgetKind::Colour => "colour",
        WidgetKind::PanelHeader => "panel_header",
        WidgetKind::Tab => "tab",
        WidgetKind::ScrollBar => "scroll_bar",
    }
}

impl StoredBlock for HitTarget {
    type Key = String;

    fn store_key(&self) -> String {
        self.control_id.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitList {
    pub targets: Store<HitTarget>,
}

impl HitList {
    pub fn target_at(&self, point: RegionPoint) -> Option<&HitTarget> {
        self.targets.iter().rev().find(|target| target.rect.contains(point))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEditing {
    pub widget: Option<WidgetId>,
    pub text: String,
    pub cursor_chars: usize,
    pub selection_start_chars: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchedPanels {
    pub matching: Vec<WidgetId>,
    pub in_preferences: bool,
    pub unmatched_choices: Vec<WidgetId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetStates {
    pub hovered: Option<WidgetId>,
    pub pressed: Option<WidgetId>,
    pub dragging: Option<WidgetId>,
    pub landing: Option<RowLanding>,
    pub editing: TextEditing,
    pub standings: HashMap<WidgetId, PropertyStanding>,
    pub searched: SearchedPanels,
    pub active_panels: Vec<WidgetId>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface_draw::layout_tree::ChoiceOption;

    fn option(identifier: &str) -> ChoiceOption {
        ChoiceOption {
            identifier: identifier.to_owned(),
            label: identifier.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        }
    }

    fn band_segment(path: &str, x: f32, y: f32, element: u8) -> HitTarget {
        HitTarget {
            rect: PointRect::new(x, y, 100.0, 20.0),
            widget: WidgetId(0),
            kind: WidgetKind::ChoiceOption,
            control_id: path.to_owned(),
            tooltip: None,
            action: HitAction::SetProperty {
                field: path.to_owned().into(),
                control: PropertyControl::Choice {
                    options: vec![option("match_system"), option("light"), option("dark")],
                    expanded: true,
                },
                current: ShownValue::Text("dark".to_owned()),
                element: Some(element),
            },
            enabled: true,
            ..HitTarget::default()
        }
    }

    #[test]
    fn an_expanded_choice_is_one_element_spanning_its_options() {
        let band = vec![
            band_segment("themes.theme", 0.0, 10.0, 0),
            band_segment("themes.theme", 100.0, 10.0, 1),
            band_segment("themes.theme", 200.0, 10.0, 2),
        ];
        let merged = merged_option_bands(&band);

        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].target.rect, PointRect::new(0.0, 10.0, 300.0, 20.0));
        assert_eq!(
            merged[0].options.iter().map(|offered| offered.identifier.clone()).collect::<Vec<_>>(),
            vec!["match_system".to_owned(), "light".to_owned(), "dark".to_owned()]
        );
    }

    #[test]
    fn every_option_keeps_the_rect_it_was_drawn_in() {
        let grid = vec![
            band_segment("themes.theme", 0.0, 10.0, 0),
            band_segment("themes.theme", 100.0, 10.0, 1),
            band_segment("themes.theme", 0.0, 30.0, 2),
        ];
        let merged = merged_option_bands(&grid);

        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].target.rect, PointRect::new(0.0, 10.0, 200.0, 40.0));
        assert_eq!(merged[0].options[2].rect, PointRect::new(0.0, 30.0, 100.0, 20.0));
    }

    #[test]
    fn two_choices_side_by_side_stay_two_elements() {
        let bands = vec![band_segment("themes.theme", 0.0, 10.0, 0), band_segment("themes.contrast", 100.0, 10.0, 0)];

        assert_eq!(merged_option_bands(&bands).len(), 2);
    }

    #[test]
    fn a_control_that_offers_nothing_reports_no_options() {
        let mut button = band_segment("themes.theme", 0.0, 10.0, 0);

        button.kind = WidgetKind::Button;
        button.action =
            HitAction::RunOperator { operation: crate::hit_path::pressed_operation::PressedOperation::EditorTypeMenu };

        assert_eq!(button.offered_options(), None);
        assert!(merged_option_bands(&[button])[0].options.is_empty());
    }
}
