use melyth_foundation::interface_theme::drawn_theme::drawn_shade;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_render::renderer_core_viewport_new::renderer::FrameSettings;

pub fn drawn_shade_frame_settings() -> FrameSettings {
    match drawn_shade() {
        ThemeShade::Light => FrameSettings::light(),
        ThemeShade::Dark => FrameSettings::default(),
    }
}
