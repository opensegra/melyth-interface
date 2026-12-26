use melyth_engine_session::picture_source::PictureSource;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::panels::studio_light_rows::{InstalledLight, LISTED_KINDS};
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::screen::screen_reply::AreaCommand;

use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::{kind_identifier, studio_light_picture};
use melyth_interface_draw::draw_list::PictureId;

use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, PartHost, PictureRun, PropertySet, RefreshEnd};

pub struct PreferencesPartHost;

fn installed_lights(engine: &dyn SnapshotReads) -> Vec<InstalledLight> {
    LISTED_KINDS
        .into_iter()
        .flat_map(|kind| engine.studio_lights(kind))
        .filter(|entry| entry.installed)
        .map(|entry| InstalledLight {
            picture: studio_light_picture(&kind_identifier(entry.kind), &entry.name, false),
            entry: entry.clone(),
        })
        .collect()
}

impl PartHost for PreferencesPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let published = refresh.melyth.engine.published_snapshot();

        if let Some(preferences) = area.typed_region_mut::<PreferencesArea>() {
            preferences.adopt_installed_lights(installed_lights(&*published));
        }

        let Some(values) = refresh.hosts.preferences_values.as_ref() else { return RefreshEnd::ReadRevision };

        let held = area
            .typed_region::<PreferencesArea>()
            .is_none_or(|shown| shown.holds_preference_values(&values.values) && shown.holds_current_keymap());

        if held {
            return RefreshEnd::ReadRevision;
        }

        if let Some(preferences) = area.typed_region_mut::<PreferencesArea>() {
            preferences.adopt_preference_values(&values.values);
            preferences.adopt_current_keymap();
        }

        RefreshEnd::ReadRevision
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        if let Some(preferences) = area.typed_region_mut::<PreferencesArea>() {
            preferences.adopt_preference_value(property.path, property.value);
        }

        run.outcome.preference_sets.push(PreferenceSet {
            area: area.id,
            path: property.path.to_owned(),
            value: property.value.clone(),
        });

        Vec::new()
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(preferences) = area.typed_region::<PreferencesArea>() else { return };

        pictures.wanted.extend(preferences.shown_installed_lights().iter().map(|light| {
            let kind = kind_identifier(light.entry.kind);

            (
                PictureId(light.picture),
                PictureSource::StudioLight { kind, name: light.entry.name.clone(), flipped: false },
            )
        }));
    }
}
