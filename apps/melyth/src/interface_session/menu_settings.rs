use super::*;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::TextPropertiesChange;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::animation_area_engine_requests::AnimationAreaEngineRequest;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use melyth_hosting::ffi_editor_snapshots::melyth_animation_editors_engine::answer_area_request;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::store_media_area_settings;
use melyth_hosting::interface_region_content::property_apply::apply_property;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{AREA_PIVOT, SHOW_CURSOR};
use melyth_interface::animation_editors::melyth_animation_editors_engine::serde_name_of;
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use melyth_interface::media_editors::media_area_settings::changed_area_flag;
use melyth_interface::operations::menu_setting::{MenuSetting, MenuSettingTarget};
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::menu_setting_rows::{MenuSettingSite, holds_setting_rows, is_quick_setup_row};
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::text_editors::text_editor_region::TextEditorRegion;
use melyth_interface::text_editors::view_flag::ViewFlag;

impl InterfaceSession {
    pub(super) fn connected_menu_settings(&mut self, spec: &mut PopupSpec) {
        if !holds_setting_rows(spec) {
            return;
        }

        let Some(area_id) = operator_area_of_screen(&self.entry.screen) else { return };

        self.on_setting_site(area_id, |site| site.connect_menu(spec));
    }

    pub(super) fn on_setting_site<Answer>(
        &mut self,
        area_id: i64,
        connect: impl FnOnce(&MenuSettingSite) -> Answer,
    ) -> Option<Answer> {
        let workspace = self.shown_workspace()?;
        let area_key = editor_area_key(&workspace, area_id);
        let spreadsheet_shows_internal =
            self.entry.hosts.spreadsheet(&(workspace, area_id)).settings.shows_internal_attributes;
        let area = self.entry.screen.every_shown_area().find(|shown| shown.id == area_id)?;
        let snapshot = self.melyth.engine.published_snapshot();
        let site = MenuSettingSite {
            area,
            area_key,
            engine: &*snapshot,
            preferences: &self.preferences_state.window,
            spreadsheet_shows_internal,
            shows_status_bar: self.entry.screen.chrome().shows_status_bar,
        };

        Some(connect(&site))
    }

    pub(super) fn ran_menu_setting(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::MenuSetting(setting) = operation else { return None };

        let ran = self.applied_menu_setting(setting);

        if ran {
            self.entry.hosts.record_operator(&setting.key);
            self.entry.screen.forget_area_values(setting.area);
            self.entry.screen.ask_area(setting.area);
            self.refreshed_areas();
        }

        Some(ran)
    }

    fn applied_menu_setting(&mut self, setting: &MenuSetting) -> bool {
        let Some(workspace) = self.shown_workspace() else { return false };

        let area = editor_area_key(&workspace, setting.area);

        match &setting.target {
            MenuSettingTarget::AnimationView(toggle) => {
                let request = AnimationAreaEngineRequest::AnimationViewToggleFlip { area, toggle: *toggle };

                self.noted_change(|session| answer_area_request(&mut session.melyth, request))
            }
            MenuSettingTarget::GraphCursor { shown } => {
                let shown = ShownValue::Flag(*shown);

                apply_animation_editors_property(
                    &mut self.melyth,
                    AnimationEditorKind::Graph,
                    &area,
                    SHOW_CURSOR,
                    (&shown, None),
                );
                self.melyth.note_unpublished_change();

                true
            }
            MenuSettingTarget::AnimationPivot { editor, pivot } => {
                let shown = ShownValue::Choice(serde_name_of(pivot));

                apply_animation_editors_property(&mut self.melyth, *editor, &area, AREA_PIVOT, (&shown, None));
                self.melyth.note_unpublished_change();

                true
            }
            MenuSettingTarget::Preference { path, shown } => {
                self.adopted_preference_sets(&[PreferenceSet {
                    area: setting.area,
                    path: path.clone(),
                    value: shown.clone(),
                }]);

                if is_quick_setup_row(&setting.key) {
                    self.open_quick_setup();
                }

                true
            }
            MenuSettingTarget::MediaArea { flag, shown } => {
                let changed = changed_area_flag(&area, *flag, *shown);

                self.noted_change(|session| store_media_area_settings(&mut session.melyth, changed))
            }
            MenuSettingTarget::Document { path, shown } => {
                self.noted_change(|session| apply_property(&mut session.melyth, path, shown, None))
            }
            MenuSettingTarget::TextView(flag) => self.flipped_text_view(setting.area, *flag),
            MenuSettingTarget::TextRegisters { registers } => {
                let properties =
                    TextPropertiesChange { use_module: Some(*registers), ..TextPropertiesChange::default() };

                self.applied_setter_action(Action::Text(TextAction::SetProperties { text: None, properties }))
            }
            MenuSettingTarget::Image(item) => self.applied_image_setting(setting.area, *item),
            MenuSettingTarget::InternalAttributes { shown } => {
                self.entry.hosts.spreadsheet(&(workspace, setting.area)).settings.shows_internal_attributes = *shown;

                true
            }
            MenuSettingTarget::StatusBar => self.flipped_status_bar(),
        }
    }

    fn noted_change(&mut self, change: impl FnOnce(&mut Self) -> bool) -> bool {
        let changed = change(self);

        if changed {
            self.melyth.note_unpublished_change();
        }

        changed
    }

    fn flipped_text_view(&mut self, area: i64, flag: ViewFlag) -> bool {
        let Some(area) = self.entry.screen.area_mut(area) else { return false };
        let Some(region) = area.typed_region_mut::<TextEditorRegion>() else { return false };

        region.flip_view(flag);
        area.region_mut().forget_painting();

        true
    }

    fn applied_image_setting(&mut self, area: i64, item: ImageMenuItem) -> bool {
        let Some(shown) = self.entry.screen.area_mut(area) else { return false };
        let Some(region) = shown.typed_region_mut::<ImageEditorRegion>() else { return false };

        let commands = region.apply_menu_item(item);

        shown.region_mut().forget_painting();

        for command in commands {
            if let RegionCommand::RunOperator { operation } = command {
                ran_operator_in_area(&mut self.melyth, &mut self.entry, area, &operation);
            }
        }

        true
    }

    fn flipped_status_bar(&mut self) -> bool {
        self.hides_status_bar = self.entry.screen.chrome().shows_status_bar;

        let chrome = WindowChrome { shows_status_bar: !self.hides_status_bar, ..self.entry.screen.chrome().clone() };

        self.set_chrome(chrome)
    }
}
