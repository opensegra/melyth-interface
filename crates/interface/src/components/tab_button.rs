use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::header_bars::enabled_row;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;

#[derive(Clone, Debug, PartialEq)]
pub struct TabButton<'tab> {
    pub operation: PressedOperation,
    pub title: &'tab str,
    pub label: &'tab str,
    pub icon: Option<&'tab str>,
    pub look: RowLook,
    pub enabled: bool,
    pub matched: bool,
}

pub fn tab_button_row(tab: &TabButton<'_>) -> PanelRow {
    let pressed = PanelRow::Operator {
        operation: tab.operation.clone(),
        label: tab.label.to_owned(),
        icon: tab.icon.map(str::to_owned),
        enabled: true,
    };
    let presented = PanelRow::Presented { look: tab.look, children: vec![pressed] };
    let described = PanelRow::Tooltip { text: tab.title.to_owned(), children: vec![presented] };
    let shown = enabled_row(described, tab.enabled);

    match tab.matched {
        true => shown,
        false => PanelRow::Inactive { children: vec![shown] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(enabled: bool, matched: bool) -> TabButton<'static> {
        TabButton {
            operation: PressedOperation::Menu { menu: "VIEW3D_MT_view".to_owned() },
            title: "View",
            label: "View",
            icon: None,
            look: RowLook::PLAIN.tab(),
            enabled,
            matched,
        }
    }

    #[test]
    fn a_tab_is_a_described_presented_press_dimmed_only_when_unmatched() {
        let PanelRow::Tooltip { text, children } = tab_button_row(&tab(true, true)) else {
            panic!("a tab is described by its title");
        };

        assert_eq!(text, "View");
        let [PanelRow::Presented { children: pressed, .. }] = children.as_slice() else {
            panic!("a tab presents its press");
        };

        assert!(matches!(pressed.as_slice(), [PanelRow::Operator { enabled: true, .. }]));
        assert!(matches!(tab_button_row(&tab(true, false)), PanelRow::Inactive { .. }));
        assert!(format!("{:?}", tab_button_row(&tab(false, true))).contains("enabled: false"));
    }
}
