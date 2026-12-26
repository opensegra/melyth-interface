use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::app_windows::app_window_catalogue::form_window_definition;
use crate::app_windows::form_region::FormRegion;
use crate::data_browsers::file_browser_snapshot::FileFormatShown;
use crate::data_browsers::region_painter::RegionPainter;
use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::region_event::{LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::widget_id_of;
use crate::screen::draw_list_translation::{
    command_in_screen, moved_event, pointer_point_of, translated_item, translated_targets,
};
use crate::view_state::file_format_settings::{FORMAT_SETTING_PREFIX, format_setting_path};

#[derive(Clone)]
pub struct FileFormatForm {
    form_id: &'static str,
    form: FormRegion,
    rect: PointRect,
    pressed: bool,
    hovered: bool,
    tooltip: Option<String>,
}

fn target_in_browser(target: HitTarget) -> HitTarget {
    let control_id = format_setting_path(&target.control_id);
    let action = match target.action {
        HitAction::SetProperty { field, control, current, element } => HitAction::SetProperty {
            field: PanelField::of(format_setting_path(field.path())),
            control,
            current,
            element,
        },
        other => other,
    };

    HitTarget { widget: widget_id_of(&control_id), control_id, action, ..target }
}

fn command_in_browser(command: RegionCommand) -> RegionCommand {
    match command {
        RegionCommand::SetProperty { field, value: shown, gesture } => RegionCommand::SetProperty {
            field: PanelField::of(format_setting_path(field.path())),
            value: shown,
            gesture,
        },
        RegionCommand::OpenMenu { control_id, options, below } => {
            RegionCommand::OpenMenu { control_id: format_setting_path(&control_id), options, below }
        }
        RegionCommand::OpenOperationMenu { control_id, choices, below } => {
            RegionCommand::OpenOperationMenu { control_id: format_setting_path(&control_id), choices, below }
        }
        RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below } => RegionCommand::OpenIconGrid {
            control_id: format_setting_path(&control_id),
            options,
            pictures,
            chosen,
            below,
        },
        RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below } => {
            RegionCommand::OpenColourPicker { control_id: format_setting_path(&control_id), colour, has_alpha, below }
        }
        RegionCommand::StartTextEditing { control_id } => {
            RegionCommand::StartTextEditing { control_id: format_setting_path(&control_id) }
        }
        other => other,
    }
}

fn own_menu_event(event: &RegionEvent) -> Option<RegionEvent> {
    let own_id = |control_id: &str| control_id.strip_prefix(FORMAT_SETTING_PREFIX).map(str::to_owned);

    match event {
        RegionEvent::MenuChosen { control_id, choice } => {
            Some(RegionEvent::MenuChosen { control_id: own_id(control_id)?, choice: choice.clone() })
        }
        RegionEvent::MenuDismissed { control_id } => {
            Some(RegionEvent::MenuDismissed { control_id: own_id(control_id)? })
        }
        RegionEvent::ColourChosen { control_id, colour } => {
            Some(RegionEvent::ColourChosen { control_id: own_id(control_id)?, colour: *colour })
        }
        _ => None,
    }
}

impl FileFormatForm {
    pub fn adopted(kept: Option<FileFormatForm>, shown: Option<&FileFormatShown>) -> Option<FileFormatForm> {
        let shown = shown?;
        let mut form = match kept.filter(|kept| kept.form_id == shown.form_id) {
            Some(kept) => kept,
            None => FileFormatForm {
                form_id: shown.form_id,
                form: FormRegion::from_definition(form_window_definition(shown.form_id)?),
                rect: PointRect::default(),
                pressed: false,
                hovered: false,
                tooltip: None,
            },
        };

        form.form.adopt(shown.values.clone());

        Some(form)
    }

    pub fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    pub fn is_editing_text(&self) -> bool {
        self.form.is_editing_text()
    }

    pub fn forget_painting(&mut self) {
        self.form.forget_painting();
    }

    pub fn append_into(&mut self, painter: &mut RegionPainter<'_>, rect: PointRect) {
        self.rect = rect;
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let view = RegionView { width_points: rect.width, height_points: rect.height, ..RegionView::default() };
        let laid = self.form.laid_out(&view, painter.atlas);

        painter.push_clip(rect);
        painter.draw.items.extend(laid.draw.items.iter().map(|drawn| translated_item(drawn, rect.x, rect.y)));

        for target in translated_targets(&laid.hits.targets, rect) {
            painter.push_hit(target_in_browser(target));
        }

        painter.pop_clip();
        self.form.note_painted();
    }

    pub fn respond(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        if let Some(own) = own_menu_event(event) {
            return Some(self.answered(&own));
        }

        match event {
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } if self.is_editing_text() => {
                Some(self.answered(event))
            }
            _ => self.respond_to_pointer(event),
        }
    }

    fn respond_to_pointer(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let point = pointer_point_of(event)?;

        if !self.pressed && !self.rect.contains(point) {
            return None;
        }

        match event {
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => self.pressed = true,
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } => self.pressed = false,
            _ => {}
        }

        self.hovered = true;

        Some(self.answered(event))
    }

    pub fn respond_outside(&mut self, event: &RegionEvent) -> RegionReply {
        let leaves_text = matches!(event, RegionEvent::PointerPressed { .. }) && self.is_editing_text();

        if leaves_text {
            return self.answered(event);
        }

        let leaves = matches!(event, RegionEvent::PointerMoved { .. } | RegionEvent::PointerLeft) && self.hovered;

        if !leaves {
            return RegionReply::default();
        }

        self.hovered = false;

        self.answered(&RegionEvent::PointerLeft)
    }

    fn answered(&mut self, event: &RegionEvent) -> RegionReply {
        let local = moved_event(event, RegionPoint { x: -self.rect.x, y: -self.rect.y });
        let mut reply = self.form.respond(&local);

        reply.commands = reply
            .commands
            .into_iter()
            .map(|command| command_in_browser(command_in_screen(command, self.rect)))
            .collect();
        self.tooltip = self.form.hovered_tooltip();

        reply
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_browsers::file_format_values::file_format_values;
    use crate::view_state::file_format_settings::FileFormatSettings;
    use crate::view_state::file_select_operation::{FileSelectFormat, FileSelectOperation};

    fn shown_of(operation: &FileSelectOperation) -> Option<FileFormatShown> {
        let settings = FileFormatSettings::of_operation(operation)?;

        Some(FileFormatShown { form_id: settings.form_id(), values: file_format_values(&settings) })
    }

    #[test]
    fn every_format_with_settings_has_a_form() {
        for format in FileSelectFormat::ALL {
            for operation in [FileSelectOperation::Import(format), FileSelectOperation::Export(format)] {
                let Some(shown) = shown_of(&operation) else { continue };

                assert!(FileFormatForm::adopted(None, Some(&shown)).is_some(), "{operation:?} has no form");
            }
        }
    }

    #[test]
    fn a_menu_of_another_control_is_left_to_the_browser() {
        let shown = shown_of(&FileSelectOperation::Export(FileSelectFormat::Obj));
        let mut form =
            FileFormatForm::adopted(None, shown.as_ref()).unwrap_or_else(|| panic!("OBJ export has no form"));

        let dismissed = |control_id: String| RegionEvent::MenuDismissed { control_id };

        assert_eq!(form.respond(&dismissed("file_browser.sort_method".to_owned())), None);
        assert!(form.respond(&dismissed(format_setting_path("up_axis"))).is_some());
    }
}
