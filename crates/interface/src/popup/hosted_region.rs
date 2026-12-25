use crate::hit_path::hit_list::{HitAction, HitList};
use crate::hit_path::menu_choice::{ChoiceMenuOperation, MenuChoice};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::popup::hosted_key::HostedKey;
use crate::popup::hosted_region_spec::HostedRegionSpec;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_painter::LaidOutPopup;
use crate::popup::popup_reply::{PickedValue, RegionPopupReply};

pub struct HostedRegion {
    spec: HostedRegionSpec,
    laid: LaidOutPopup,
    events: Vec<RegionEvent>,
}

impl HostedRegion {
    pub fn new(spec: HostedRegionSpec) -> Self {
        Self { spec, laid: LaidOutPopup::default(), events: Vec::new() }
    }

    pub fn host(&self) -> Option<&HostedKey> {
        self.spec.host.as_ref()
    }

    pub fn size_points(&self) -> (f32, f32) {
        (self.spec.width_points, self.spec.height_points)
    }

    pub fn supply(&mut self, draw: DrawList, hits: HitList, size_points: (f32, f32)) {
        self.laid = LaidOutPopup { draw, hits };
        (self.spec.width_points, self.spec.height_points) = size_points;
    }

    pub fn laid_out(&self) -> &LaidOutPopup {
        &self.laid
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        let PopupEvent::Region(region_event) = event else { return RegionPopupReply::default() };

        if self.spec.host == Some(HostedKey::Splash) {
            return self.pressed_in_place(region_event);
        }

        self.events.push(region_event.clone());

        RegionPopupReply::default()
    }

    fn pressed_in_place(&self, event: &RegionEvent) -> RegionPopupReply {
        let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } = event else {
            return RegionPopupReply::default();
        };
        let Some(target) = self.laid.hits.target_at(*point).filter(|target| target.enabled) else {
            return RegionPopupReply::default();
        };
        let HitAction::RunOperator { operation } = &target.action else { return RegionPopupReply::default() };

        let picked = PickedValue::Operation(ChoiceMenuOperation::Session(operation.clone()));

        RegionPopupReply::picked(target.control_id.clone(), picked, true)
    }

    pub fn adopt_pick(&mut self, control_id: &str, picked: &PickedValue) -> bool {
        let Some(choice) = menu_choice_of(picked) else { return false };

        self.events.push(RegionEvent::MenuChosen { control_id: control_id.to_owned(), choice });

        true
    }

    pub fn take_events(&mut self) -> Vec<RegionEvent> {
        std::mem::take(&mut self.events)
    }
}

pub fn menu_choice_of(picked: &PickedValue) -> Option<MenuChoice> {
    match picked {
        PickedValue::Choice(chosen) => Some(MenuChoice::Value(chosen.clone())),
        PickedValue::Operation(chosen) => Some(MenuChoice::from(chosen.clone())),
        _ => None,
    }
}

pub fn operation_menu_of(choices: &[OperationChoice]) -> MenuListSpec {
    let mut menu = choice_menu_of(&choices.iter().map(|choice| choice.option.clone()).collect::<Vec<_>>());

    for (row, choice) in menu.rows.iter_mut().zip(choices) {
        row.operation = Some(ChoiceMenuOperation::Region(choice.operation.clone()));
    }

    menu
}

pub fn choice_menu_of(options: &[ChoiceOption]) -> MenuListSpec {
    MenuListSpec {
        rows: options
            .iter()
            .map(|option| MenuRow {
                key: option.identifier.clone(),
                label: option.label.clone(),
                icon: option.icon.clone(),
                shortcut: None,
                chord: None,
                enabled: option.arrives.is_none(),
                checked: None,
                starts_group: false,
                arrives: option.arrives.clone(),
                tooltip: option.tooltip.clone(),
                ..MenuRow::default()
            })
            .collect(),
        ..MenuListSpec::default()
    }
}
