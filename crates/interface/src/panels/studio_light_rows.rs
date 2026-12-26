use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::rigging::studio_light_library::StudioLightKind;
use melyth_engine_session::studio_light_entry::StudioLightEntry;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;

const LIGHTS_PER_ROW: usize = 4;
const PREVIEW_POINTS: f32 = 60.0;
const KIND_SEPARATOR: char = '.';
const REMOVE_ICON: &str = "REMOVE";
const REMOVE_TOOLTIP: &str = "Uninstall Studio Light";
const COPY_ICON: &str = "IMPORT";
const COPY_TOOLTIP: &str = "Copy Studio Light Settings";

pub const LISTED_KINDS: [StudioLightKind; 3] =
    [StudioLightKind::Studio, StudioLightKind::Matcap, StudioLightKind::World];

const LIST_PANELS: [(&str, StudioLightKind, &str); 3] = [
    ("USERPREF_PT_studiolight_lights", StudioLightKind::Studio, "No custom Studio Lights configured"),
    ("USERPREF_PT_studiolight_matcaps", StudioLightKind::Matcap, "No custom MatCaps configured"),
    ("USERPREF_PT_studiolight_world", StudioLightKind::World, "No custom HDRIs configured"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct InstalledLight {
    pub entry: StudioLightEntry,
    pub picture: u64,
}

pub fn light_operation(operator: OperatorId, kind: StudioLightKind, name: &str) -> PressedOperation {
    let named = format!("{}{KIND_SEPARATOR}{name}", kind.folder());

    PressedOperation::Operator { operator, choice: OperatorChoice::of_parts(vec![ChoicePart::Text(named)]) }
}

pub fn named_light(choice: &OperatorChoice) -> Option<(StudioLightKind, String)> {
    let (folder, name) = choice.free_text()?.split_once(KIND_SEPARATOR)?;
    let kind = LISTED_KINDS.into_iter().find(|kind| kind.folder() == folder)?;

    Some((kind, name.to_owned()))
}

fn light_card(light: &InstalledLight) -> PanelRow {
    let StudioLightEntry { name, kind, .. } = &light.entry;
    let button = |operator, tooltip: &str, icon: &str| PanelRow::Tooltip {
        text: tooltip.to_owned(),
        children: vec![PanelRow::Operator {
            operation: light_operation(operator, *kind, name),
            label: String::new(),
            icon: Some(icon.to_owned()),
            enabled: true,
        }],
    };
    let mut buttons = vec![button(OperatorId::PREFERENCES_STUDIOLIGHT_UNINSTALL, REMOVE_TOOLTIP, REMOVE_ICON)];

    if *kind == StudioLightKind::Studio {
        buttons.push(button(OperatorId::PREFERENCES_STUDIOLIGHT_COPY_SETTINGS, COPY_TOOLTIP, COPY_ICON));
    }

    let preview = PanelRow::Picture { picture: light.picture, height_points: PREVIEW_POINTS };
    let buttons = PanelRow::Column { children: buttons, aligned: false, heading: None };

    PanelRow::Boxed {
        children: vec![
            PanelRow::Row { children: vec![preview, buttons], aligned: false },
            PanelRow::Label { text: name.clone(), icon: None },
        ],
    }
}

pub fn studio_light_rows(panel_id: &str, lights: &[InstalledLight]) -> Vec<PanelRow> {
    let Some((_, kind, empty_text)) = LIST_PANELS.iter().find(|(panel, ..)| *panel == panel_id) else {
        return Vec::new();
    };
    let cards: Vec<PanelRow> = lights.iter().filter(|light| light.entry.kind == *kind).map(light_card).collect();

    if cards.is_empty() {
        return vec![PanelRow::Label { text: (*empty_text).to_owned(), icon: None }];
    }

    let empty_cell = PanelRow::Column { children: Vec::new(), aligned: false, heading: None };

    cards
        .chunks(LIGHTS_PER_ROW)
        .map(|shown| {
            let mut children = shown.to_vec();

            children.resize(LIGHTS_PER_ROW, empty_cell.clone());

            PanelRow::Row { children, aligned: false }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(name: &str, kind: StudioLightKind) -> InstalledLight {
        InstalledLight {
            entry: StudioLightEntry { name: name.to_owned(), kind, installed: true, light: None },
            picture: 7,
        }
    }

    fn operations_of(rows: &[PanelRow]) -> Vec<PressedOperation> {
        rows.iter()
            .flat_map(|row| match row {
                PanelRow::Operator { operation, .. } => vec![operation.clone()],
                other => operations_of(other.child_rows()),
            })
            .collect()
    }

    #[test]
    fn only_a_studio_light_offers_its_settings() {
        let lights = [installed("key.v2.sl", StudioLightKind::Studio), installed("clay.exr", StudioLightKind::Matcap)];
        let studio = operations_of(&studio_light_rows("USERPREF_PT_studiolight_lights", &lights));
        let matcap = operations_of(&studio_light_rows("USERPREF_PT_studiolight_matcaps", &lights));

        assert_eq!(studio.len(), 2);
        assert_eq!(
            matcap,
            [light_operation(OperatorId::PREFERENCES_STUDIOLIGHT_UNINSTALL, StudioLightKind::Matcap, "clay.exr")]
        );

        let PressedOperation::Operator { choice, .. } = &studio[0] else { panic!("the button names an operator") };

        assert_eq!(named_light(choice), Some((StudioLightKind::Studio, "key.v2.sl".to_owned())));
    }

    #[test]
    fn lights_fill_rows_of_four_and_an_empty_list_says_so() {
        let lights: Vec<InstalledLight> =
            (0..5).map(|index| installed(&format!("{index}.exr"), StudioLightKind::World)).collect();
        let rows = studio_light_rows("USERPREF_PT_studiolight_world", &lights);

        assert_eq!(rows.iter().map(|row| row.child_rows().len()).collect::<Vec<_>>(), [4, 4]);
        assert_eq!(
            studio_light_rows("USERPREF_PT_studiolight_matcaps", &lights),
            [PanelRow::Label { text: "No custom MatCaps configured".to_owned(), icon: None }]
        );
    }
}
