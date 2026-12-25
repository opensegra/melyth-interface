use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::screen::screen_reply::AreaCommand;

use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, PartHost, PropertySet, RefreshEnd};

pub struct PreferencesPartHost;

impl PartHost for PreferencesPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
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
}
