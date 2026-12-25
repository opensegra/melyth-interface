use melyth_interface_orchestrator::ffi_view::view::viewport_shade::drawn_shade_frame_settings;
use melyth_foundation::interface_theme::drawn_theme::{draw_with, drawn_revision};
use melyth_foundation::interface_theme::theme_choice::{ThemeChoice, ThemeShade};
use melyth_render::renderer_core_viewport_new::renderer::FrameSettings;

const VIEWPORTS_ATTACHED: usize = 3;

fn viewports_painting(wanted: &FrameSettings) -> usize {
    (0..VIEWPORTS_ATTACHED)
        .filter(|_| {
            let painted = drawn_shade_frame_settings();

            painted.background == wanted.background && painted.grid_color == wanted.grid_color
        })
        .count()
}

#[test]
fn every_attached_viewport_paints_the_new_shade_in_the_turn_the_theme_changed() {
    let dark = FrameSettings::default();
    let light = FrameSettings::light();

    assert_ne!(dark.background, light.background, "the shades differ, so a surface left behind is visible");

    draw_with(ThemeChoice::Dark, ThemeShade::Dark);

    let revision_before = drawn_revision();

    assert_eq!(viewports_painting(&dark), VIEWPORTS_ATTACHED, "every viewport starts in the drawn dark shade");
    assert!(draw_with(ThemeChoice::Light, ThemeShade::Dark), "choosing light swaps the drawn shade");
    assert_eq!(drawn_revision(), revision_before + 1, "the swap is one revision, not one per surface");
    assert_eq!(
        viewports_painting(&light),
        VIEWPORTS_ATTACHED,
        "every attached viewport paints the new shade with no display-link tick in between"
    );
    assert_eq!(viewports_painting(&dark), 0, "no viewport is left in the old shade");
    assert!(draw_with(ThemeChoice::MatchSystem, ThemeShade::Dark), "match system follows the machine back to dark");
    assert_eq!(viewports_painting(&dark), VIEWPORTS_ATTACHED, "the machine's shade reaches every viewport alike");
}
