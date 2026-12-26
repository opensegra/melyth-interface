use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::image_setting_change::{ImageSetting, image_settings_action};
use crate::media_editors::clip_panel_content::clip_path;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::operations::menu_setting::{MenuSetting, MenuSettingTarget};
use crate::popup::menu_list_spec::MenuRow;
use crate::region::live_property_reading::live_property_of;
use crate::region::strip_tab_reading::ACTIVE_STRIP;
use crate::screen::area_family::AreaFamily;
use crate::screen::screen_area::ScreenArea;

pub const COLOUR_SPACE_MENU: &str = "UI_MT_color_space_select";
const COLOUR_SPACE_KEY: &str = "property.colorspace_settings.name";
const SPACE_NAME: &str = "colorspace_settings.name";

fn space_row(name: &str, chosen: bool, operation: PressedOperation) -> MenuRow {
    MenuRow {
        key: format!("{COLOUR_SPACE_KEY}.{name}"),
        label: name.to_owned(),
        checked: Some(chosen),
        one_of_many: true,
        operation: Some(ChoiceMenuOperation::Session(operation)),
        ..MenuRow::default()
    }
}

fn image_rows(area: &ScreenArea) -> Vec<MenuRow> {
    let Some(region) = area.typed_region::<ImageEditorRegion>() else { return Vec::new() };
    let snapshot = region.snapshot();
    let (Some(image), Some(details)) = (region.settings.image, snapshot.details.as_ref()) else { return Vec::new() };

    snapshot
        .colour_spaces
        .iter()
        .map(|name| {
            let changed = image_settings_action(image, ImageSetting::ColourSpace(name.clone()));
            let command = ImageEditorCommand::Apply(Box::new(Action::File(changed)));
            let operation =
                PressedOperation::InArea { area: area.id, operation: Box::new(PressedOperation::ImageEditor(command)) };

            space_row(name, details.colour_space == *name, operation)
        })
        .collect()
}

fn document_rows(area: &ScreenArea, engine: &dyn SnapshotReads, path: &str) -> Vec<MenuRow> {
    let shown = live_property_of(engine, path);
    let Some(PropertyControl::Choice { options, .. }) = &shown.control else { return Vec::new() };

    options
        .iter()
        .map(|option| {
            let chosen = ShownValue::Choice(option.identifier.clone());
            let is_chosen = shown.value == chosen;
            let setting = MenuSetting {
                key: COLOUR_SPACE_KEY.to_owned(),
                area: area.id,
                target: MenuSettingTarget::Document { path: path.to_owned(), shown: chosen },
            };

            space_row(&option.identifier, is_chosen, PressedOperation::MenuSetting(setting))
        })
        .collect()
}

pub fn colour_space_rows(area: &ScreenArea, engine: &dyn SnapshotReads) -> Vec<MenuRow> {
    match area.region().family() {
        AreaFamily::Image | AreaFamily::Uv => image_rows(area),
        AreaFamily::Media(MediaEditorKind::Clip) => engine
            .editors_movie_clip()
            .map(|clip| document_rows(area, engine, &clip_path(clip, SPACE_NAME)))
            .unwrap_or_default(),
        AreaFamily::Media(MediaEditorKind::Sequencer) => {
            document_rows(area, engine, &format!("{ACTIVE_STRIP}.{SPACE_NAME}"))
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_space_row_marks_the_chosen_space_among_the_others() {
        let row = space_row("Linear Rec.709", true, PressedOperation::EditorTypeMenu);

        assert_eq!(row.key, "property.colorspace_settings.name.Linear Rec.709");
        assert_eq!((row.checked, row.one_of_many, row.enabled), (Some(true), true, true));
    }
}
