use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetStates;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::{HeaderShown, LaidOutHeader};
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::panels::header_bars::BarOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::header_button_widths::icon_toggle_width_points;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;

#[derive(Default)]
pub struct ChromeHeaderRows {
    pub rows: Vec<PanelRow>,
    pub values: HashMap<String, ShownValue>,
}

pub struct ChromePress<'press> {
    pub operation: PressedOperation,
    pub label: Option<&'press str>,
    pub icon: Option<&'press str>,
    pub tooltip: &'press str,
    pub look: RowLook,
}

pub fn chrome_pressed(press: ChromePress<'_>) -> BarOperation {
    BarOperation::Pressed {
        operation: press.operation,
        icon: press.icon.map(str::to_owned),
        tooltip: press.tooltip.to_owned(),
        look: Some(press.look),
        label: press.label.map(str::to_owned),
        enabled: true,
    }
}

pub fn icon_toggle_pressed(operation: PressedOperation, icon: &str, tooltip: &str, on: bool) -> BarOperation {
    chrome_pressed(ChromePress {
        operation,
        label: Some(""),
        icon: Some(icon),
        tooltip,
        look: RowLook::points(icon_toggle_width_points()).pressed(on),
    })
}

fn popover_operation(popup: ViewportPopup) -> PressedOperation {
    ChromeCommand::OpenMenu { menu: ChromeMenu::Popover(popup), options: Vec::new(), opener: None }.into()
}

pub struct PopoverPress<'press> {
    pub label: Option<&'press str>,
    pub icon: Option<&'press str>,
    pub tooltip: &'press str,
    pub look: RowLook,
}

pub fn popover_pressed(popup: ViewportPopup, press: PopoverPress<'_>) -> BarOperation {
    chrome_pressed(ChromePress {
        operation: popover_operation(popup),
        label: press.label,
        icon: press.icon,
        tooltip: press.tooltip,
        look: press.look.menu(),
    })
}

pub fn recorded_popover_key(popup: ViewportPopup) -> String {
    PressedOperation::Popover { panel: popup.popup_id().to_owned() }.control_id()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptChromeHeader {
    kept: KeptHeader,
    generation: Option<u64>,
    item_builds: u64,
}

impl KeptChromeHeader {
    pub fn item_builds(&self) -> u64 {
        self.item_builds
    }

    pub fn hold_for(
        &mut self,
        generation: u64,
        built: impl FnOnce() -> ChromeHeaderRows,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) {
        if self.generation == Some(generation) {
            return;
        }

        let header = built();

        self.generation = Some(generation);

        if self.kept.hold_rows(header.rows, header.values, theme, atlas) {
            self.item_builds += 1;
        }
    }

    pub fn show_states(&mut self, states: &WidgetStates) -> Option<String> {
        self.kept.show_states(states)
    }

    pub fn laid_out(
        &mut self,
        bar: PointRect,
        shown: HeaderShown<'_>,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) -> LaidOutHeader {
        lay_out_kept_header(bar, &mut self.kept, shown, theme, atlas)
    }
}
