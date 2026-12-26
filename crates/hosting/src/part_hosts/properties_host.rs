use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::data::data_actions::data_reads::DataRead;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::region::live_property_reading::parse_engine_path;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::region::properties_reads::reaches_properties_structure;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface_draw::point_rect::PointRect;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::melyth_screen_pictures::upload_properties_previews;
use crate::interface_region_content::melyth_region_file_open::file_open_request;
use crate::interface_region_content::melyth_region_properties::{
    read_changed_values, read_every_shown_value, refresh_properties_editor,
};
use crate::interface_region_content::properties_commands::apply_properties_command;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, PropertySet, RefreshEnd, applied_property,
};
use melyth_interface::region::properties_preference_rows::is_preference_path;
use melyth_interface::region::property_animation_rows::property_animation_facts;
use melyth_interface::region::property_field_menu_spec::property_field_menu_spec;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;

pub struct PropertiesPartHost;

fn copied_data_path(melyth: &mut MelythEngine, path: &str, with_root: bool) -> Option<String> {
    let path = parse_engine_path(path).ok()?;

    melyth.engine.data_read_text(DataRead::CopyDataPath { path, with_root })
}

pub fn properties_editor_of(area: &ScreenArea) -> Option<&PropertiesEditor> {
    area.typed_region::<PropertiesEditor>()
}

pub fn properties_editor_of_mut(area: &mut ScreenArea) -> Option<&mut PropertiesEditor> {
    area.typed_region_mut::<PropertiesEditor>()
}

pub fn take_properties_report(area: &mut ScreenArea) {
    if let Some(editor) = properties_editor_of_mut(area) {
        editor.take_report();
    }
}

impl PartHost for PropertiesPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let Some(editor) = properties_editor_of_mut(area) else { return RefreshEnd::ReadRevision };

        if let Some(preferences) = &refresh.hosts.preferences_values {
            editor.adopt_preferences(&preferences.values);
        }

        let content_stale = editor.take_content_stale();
        let tab_changed = editor.chosen_properties_tab() != editor.shown_properties_tab();
        let changed = editor.values_read_through().and_then(|through| refresh.melyth.shown_changes.keys_since(through));
        let structure_reached = refresh.first_read
            || content_stale
            || tab_changed
            || changed.as_deref().is_none_or(reaches_properties_structure);
        let published = refresh.melyth.engine.published_snapshot();
        let revision = refresh.revision;

        if structure_reached {
            area.read_snapshot_on_part(SnapshotRead::new("properties_content", published.clone(), |engine, region| {
                let Some(editor) = typed_part_mut::<PropertiesEditor>(region) else { return };

                let subject = editor.shown_subject();

                refresh_properties_editor(editor, engine, &subject);
            }));
            area.read_snapshot_on_part(SnapshotRead::new("properties_values", published, move |engine, region| {
                let Some(editor) = typed_part_mut::<PropertiesEditor>(region) else { return };

                read_every_shown_value(editor, engine, revision);
            }));

            return RefreshEnd::ReadRevision;
        }

        let Some(changed) = changed.filter(|written| !written.is_empty()) else { return RefreshEnd::ReadRevision };

        area.read_snapshot_on_part(SnapshotRead::new("properties_changes", published, move |engine, region| {
            let Some(editor) = typed_part_mut::<PropertiesEditor>(region) else { return };

            read_changed_values(editor, engine, revision, &changed);
        }));

        RefreshEnd::ReadRevision
    }

    fn popup_spec(
        &self,
        engine: &dyn SnapshotReads,
        _area: &ScreenArea,
        popup: &PopupIdentity,
        anchor: PointRect,
        bounds: PointRect,
    ) -> Option<PopupSpec> {
        let PopupIdentity::PropertyField { path } = popup else { return None };

        Some(property_field_menu_spec(path, property_animation_facts(engine, path), anchor, bounds))
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        if !is_preference_path(property.path) {
            return applied_property(run, property);
        }

        run.outcome.preference_sets.push(PreferenceSet {
            area: area.id,
            path: property.path.to_owned(),
            value: property.value.clone(),
        });

        Vec::new()
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let Some(editor) = properties_editor_of_mut(area) else { return Vec::new() };

        let melyth = &mut *run.melyth;
        let area_id = press.area_id;

        if let PressedOperation::CopyDataPath { path, with_root } = press.operation {
            run.outcome.clipboard = copied_data_path(melyth, path, *with_root);
        } else if press.operation.operator() == Some(OperatorId::BUTTONS_TOGGLE_PIN) {
            let shown = melyth.engine.published_snapshot().active_part().map(|active| active.0);

            editor.toggle_pin(shown);
        } else if let Some(applied) = apply_properties_command(melyth, editor, press.operation) {
            run.outcome.engine_changed |= applied;
        } else if let Some(request) = file_open_request(&*melyth.engine.published_snapshot(), editor, press.operation) {
            run.outcome.cache_file_open = Some((area_id, request));
        } else {
            run.outcome.operator = Some((press.operation.clone(), area_id));
        }

        Vec::new()
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(editor) = properties_editor_of(area) else { return };

        upload_properties_previews(pictures.melyth, pictures.surface, editor);
    }
}
