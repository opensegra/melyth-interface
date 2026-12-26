use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::editable_theme::{EditableTheme, ThemePresetStore, ThemeRgba};
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_foundation::interface_theme::theme_slots::ThemeValue;
use melyth_foundation::interface_theme::theme_store::{read_theme_store, with_theme_store};
use melyth_foundation::interface_theme::view_background::ViewBackgroundKind;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::property_definitions::property_definition;
use crate::panels::theme_definition_keys::THEME_ROOT;
use crate::region::live_property::LiveProperty;

pub const ACTIVE_THEME_PRESET_PATH: &str = "Theme.active_preset";

pub fn is_theme_path(path: &str) -> bool {
    path.starts_with(THEME_ROOT)
}

pub struct WornThemeValues {
    theme: EditableTheme,
    active_preset: String,
    preset_names: Vec<String>,
}

fn preset_label(name: &str) -> &str {
    match name {
        ThemePresetStore::BUILT_IN_DARK => "Dark",
        ThemePresetStore::BUILT_IN_LIGHT => "Light",
        custom => custom,
    }
}

fn shown_colour(path: &str, colour: ThemeRgba) -> ShownValue {
    let has_alpha = property_definition(path)
        .is_some_and(|definition| matches!(definition.control, PropertyControl::Colour { has_alpha: true }));
    let mut channels = vec![f64::from(colour.red), f64::from(colour.green), f64::from(colour.blue)];

    if has_alpha {
        channels.push(f64::from(colour.alpha));
    }

    ShownValue::Reals(channels)
}

impl WornThemeValues {
    pub fn of_store() -> Option<Self> {
        read_theme_store(|store, _| Self {
            theme: store.active_theme.clone(),
            active_preset: store.active_preset.clone(),
            preset_names: store.preset_names(),
        })
        .ok()
    }

    fn preset_choice(&self) -> LiveProperty {
        let mut names = self.preset_names.clone();

        if !names.contains(&self.active_preset) {
            names.push(self.active_preset.clone());
        }

        let options = names
            .into_iter()
            .map(|name| ChoiceOption {
                label: preset_label(&name).to_owned(),
                identifier: name,
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect();

        LiveProperty {
            value: ShownValue::Choice(self.active_preset.clone()),
            control: Some(PropertyControl::Choice { options, expanded: false }),
            settable: true,
            arrives: None,
        }
    }

    pub fn live_property(&mut self, path: &str) -> Option<LiveProperty> {
        if path == ACTIVE_THEME_PRESET_PATH {
            return Some(self.preset_choice());
        }

        let shown = match self.theme.slot(path.strip_prefix(THEME_ROOT)?)?.held() {
            ThemeValue::Colour(colour) => shown_colour(path, colour),
            ThemeValue::Number(number) => ShownValue::Real(f64::from(number)),
            ThemeValue::Whole(whole) => ShownValue::Whole(i64::from(whole)),
            ThemeValue::Flag(flag) => ShownValue::Flag(flag),
            ThemeValue::ViewBackground(kind) => ShownValue::Choice(kind.token().to_owned()),
        };

        Some(LiveProperty { value: shown, control: None, settable: true, arrives: None })
    }
}

fn number_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Real(real) => Some(*real),
        ShownValue::Whole(whole) => Some(*whole as f64),
        _ => None,
    }
}

fn colour_of(shown: &ShownValue, held: ThemeRgba) -> Option<ThemeRgba> {
    match shown {
        ShownValue::Reals(channels) => match channels.as_slice() {
            [red, green, blue] => Some(ThemeRgba::new(*red as f32, *green as f32, *blue as f32, held.alpha)),
            [red, green, blue, alpha] => Some(ThemeRgba::new(*red as f32, *green as f32, *blue as f32, *alpha as f32)),
            _ => None,
        },
        _ => None,
    }
}

fn store_shown(theme: &mut EditableTheme, field: &str, shown: &ShownValue) -> bool {
    let Some(slot) = theme.slot(field) else { return false };

    let written = match slot.held() {
        ThemeValue::Colour(held) => colour_of(shown, held).map(ThemeValue::Colour),
        ThemeValue::Number(_) => number_of(shown).map(|number| ThemeValue::Number(number as f32)),
        ThemeValue::Whole(_) => number_of(shown).map(|number| ThemeValue::Whole(number.round() as i32)),
        ThemeValue::Flag(_) => match shown {
            ShownValue::Flag(flag) => Some(ThemeValue::Flag(*flag)),
            _ => None,
        },
        ThemeValue::ViewBackground(_) => match shown {
            ShownValue::Choice(token) => ViewBackgroundKind::of_token(token).map(ThemeValue::ViewBackground),
            _ => None,
        },
    };

    written.is_some_and(|written| slot.store(written))
}

fn wear_preset(store: &mut ThemePresetStore, name: &str) -> bool {
    match name {
        ThemePresetStore::BUILT_IN_DARK => store.reset_default(ThemeShade::Dark),
        ThemePresetStore::BUILT_IN_LIGHT => store.reset_default(ThemeShade::Light),
        custom => {
            let Some(preset) = store.custom_presets.get(custom).cloned() else { return false };

            store.wear_theme(preset);
        }
    }

    true
}

pub fn write_theme_value(path: &str, shown: &ShownValue) -> bool {
    let Some(field) = path.strip_prefix(THEME_ROOT) else { return false };

    let stored = with_theme_store(|store, _| match shown {
        ShownValue::Choice(name) | ShownValue::Text(name) if path == ACTIVE_THEME_PRESET_PATH => {
            wear_preset(store, name)
        }
        _ => store_shown(&mut store.active_theme, field, shown),
    });

    stored.unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX_INNER: &str = "user_interface.wcol_box.inner";
    const OUTLINER_BACK: &str = "outliner.space.back";

    #[test]
    fn a_shown_value_is_stored_as_the_kind_its_slot_holds() {
        let mut theme = EditableTheme::from_reference(ThemeShade::Dark);
        let checker_size = "user_interface.transparent_checker_size";

        assert!(store_shown(&mut theme, BOX_INNER, &ShownValue::Reals(vec![1.0, 0.5, 0.0, 0.25])));
        assert_eq!(theme.user_interface.boxed.inner, ThemeRgba::new(1.0, 0.5, 0.0, 0.25));
        assert!(store_shown(&mut theme, OUTLINER_BACK, &ShownValue::Reals(vec![1.0, 0.5, 0.0])));
        assert_eq!(theme.spaces["outliner"].back, ThemeRgba::new(1.0, 0.5, 0.0, 1.0), "the alpha stays");
        assert!(store_shown(
            &mut theme,
            "view_3d.space.gradients.background_type",
            &ShownValue::Choice("RADIAL".to_owned())
        ));
        assert_eq!(theme.view_background, ViewBackgroundKind::Vignette);
        assert!(store_shown(&mut theme, checker_size, &ShownValue::Real(12.0)));
        assert_eq!(theme.user_interface.transparent_checker_size, 12);
        assert!(!store_shown(&mut theme, BOX_INNER, &ShownValue::Flag(true)));
        assert!(!store_shown(&mut theme, "user_interface.nothing", &ShownValue::Real(1.0)));
    }

    #[test]
    fn a_colour_is_shown_with_the_channels_its_row_has() {
        let mut worn = WornThemeValues {
            theme: EditableTheme::from_reference(ThemeShade::Dark),
            active_preset: "Mine".to_owned(),
            preset_names: ThemePresetStore::new(ThemeShade::Dark).preset_names(),
        };
        let mut channels_of = |field: &str| match worn.live_property(&format!("{THEME_ROOT}{field}")) {
            Some(LiveProperty { value: ShownValue::Reals(channels), .. }) => channels.len(),
            other => panic!("{field} shows no color: {other:?}"),
        };

        assert_eq!(channels_of(BOX_INNER), 4);
        assert_eq!(channels_of(OUTLINER_BACK), 3);

        let presets = worn.live_property(ACTIVE_THEME_PRESET_PATH).and_then(|live| live.control);
        let Some(PropertyControl::Choice { options, .. }) = presets else { panic!("the presets are a choice") };
        let labels: Vec<&str> = options.iter().map(|option| option.label.as_str()).collect();

        assert_eq!(labels, ["Dark", "Light", "Mine"]);
    }

    #[test]
    fn choosing_a_preset_wears_it() {
        let mut store = ThemePresetStore::new(ThemeShade::Dark);

        assert!(wear_preset(&mut store, ThemePresetStore::BUILT_IN_LIGHT));
        assert_eq!(store.active_theme, EditableTheme::from_reference(ThemeShade::Light));
        assert!(!wear_preset(&mut store, "nothing saved under this name"));
    }
}
