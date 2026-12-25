use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

use crate::cache_strips::cache_strip::{CacheStripKind, CacheStripState};

pub const SOFT_BODY_CACHE: Rgba = Rgba::new(1.0, 0.4, 0.02, 1.0);
pub const PARTICLES_CACHE: Rgba = Rgba::new(1.0, 0.1, 0.02, 1.0);
pub const CLOTH_CACHE: Rgba = Rgba::new(0.1, 0.1, 0.75, 1.0);
pub const SMOKE_CACHE: Rgba = Rgba::new(0.2, 0.2, 0.2, 1.0);
pub const DYNAMIC_PAINT_CACHE: Rgba = Rgba::new(1.0, 0.1, 0.75, 1.0);
pub const RIGID_BODY_CACHE: Rgba = Rgba::new(1.0, 0.6, 0.0, 1.0);
pub const CACHE_BACK_MIX: f32 = 0.6;

const SIMULATED_FRAMES_FALLBACK: Rgba = Rgba::new(114.0 / 255.0, 30.0 / 255.0, 101.0 / 255.0, 1.0);
const BAKED_ALPHA: f32 = 1.0;
const SETTLED_ALPHA: f32 = 0.7;
const BAKING_SECOND_ALPHA: f32 = 0.35;
const PREVIEWED_ALPHA: f32 = 0.45;

pub fn simulated_frames() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::DopeSheet, "simulated_frames", SIMULATED_FRAMES_FALLBACK);

    HELD.drawn()
}

fn cache_back() -> Rgba {
    space_colours(SpaceKind::DopeSheet).back
}

pub fn mixed_toward_frame_area_back(colour: Rgba, towards: f32) -> Rgba {
    let back = cache_back();
    let mixed = |from: f32, to: f32| from + (to - from) * towards;

    Rgba::new(mixed(colour.red, back.red), mixed(colour.green, back.green), mixed(colour.blue, back.blue), colour.alpha)
}

pub fn colour_at_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

pub fn halved_colour(colour: Rgba) -> Rgba {
    Rgba::new(0.5 * colour.red, 0.5 * colour.green, 0.5 * colour.blue, colour.alpha)
}

fn kind_colour(kind: CacheStripKind) -> Rgba {
    match kind {
        CacheStripKind::SoftBody => SOFT_BODY_CACHE,
        CacheStripKind::Particles => PARTICLES_CACHE,
        CacheStripKind::Cloth => CLOTH_CACHE,
        CacheStripKind::Smoke => SMOKE_CACHE,
        CacheStripKind::DynamicPaint => DYNAMIC_PAINT_CACHE,
        CacheStripKind::RigidBody => RIGID_BODY_CACHE,
        CacheStripKind::SimulationNodes => simulated_frames(),
    }
}

pub fn toned_cache_colour(kind: CacheStripKind) -> Rgba {
    if kind == CacheStripKind::SimulationNodes {
        return kind_colour(kind);
    }

    mixed_toward_frame_area_back(kind_colour(kind), CACHE_BACK_MIX)
}

pub fn cache_strip_tones(kind: CacheStripKind, state: CacheStripState) -> (Rgba, Rgba) {
    let base = toned_cache_colour(kind);

    match state {
        CacheStripState::Baked => (colour_at_alpha(base, BAKED_ALPHA), colour_at_alpha(base, BAKED_ALPHA)),
        CacheStripState::Cached => (colour_at_alpha(base, SETTLED_ALPHA), colour_at_alpha(base, SETTLED_ALPHA)),
        CacheStripState::Outdated => {
            (colour_at_alpha(base, SETTLED_ALPHA), colour_at_alpha(halved_colour(base), SETTLED_ALPHA))
        }
        CacheStripState::Baking => (colour_at_alpha(base, SETTLED_ALPHA), colour_at_alpha(base, BAKING_SECOND_ALPHA)),
        CacheStripState::Previewed => (colour_at_alpha(base, PREVIEWED_ALPHA), colour_at_alpha(base, PREVIEWED_ALPHA)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_carries_its_own_pair_of_tones() {
        let base = toned_cache_colour(CacheStripKind::Cloth);
        let tones = |state| cache_strip_tones(CacheStripKind::Cloth, state);

        assert_eq!(tones(CacheStripState::Baked), (colour_at_alpha(base, 1.0), colour_at_alpha(base, 1.0)));
        assert_eq!(tones(CacheStripState::Cached), (colour_at_alpha(base, 0.7), colour_at_alpha(base, 0.7)));
        assert_eq!(
            tones(CacheStripState::Outdated),
            (colour_at_alpha(base, 0.7), colour_at_alpha(halved_colour(base), 0.7)),
            "action_draw.cc:611-625 keeps alpha 0.7 and halves the second colour of an outdated cache"
        );
        assert_eq!(tones(CacheStripState::Baking), (colour_at_alpha(base, 0.7), colour_at_alpha(base, 0.35)));
        assert_eq!(tones(CacheStripState::Previewed), (colour_at_alpha(base, 0.45), colour_at_alpha(base, 0.45)));
    }

    #[test]
    fn the_cloth_tone_is_the_reference_colour_mixed_toward_the_frame_area() {
        let toned = toned_cache_colour(CacheStripKind::Cloth);
        let expected = mixed_toward_frame_area_back(CLOTH_CACHE, CACHE_BACK_MIX);

        assert_eq!(toned, expected);
        assert_eq!(toned_cache_colour(CacheStripKind::SimulationNodes), simulated_frames());
    }

    #[test]
    fn every_kind_carries_the_reference_colour_action_draw_gives_it() {
        let colours: Vec<Rgba> = CacheStripKind::ALL.iter().map(|kind| kind_colour(*kind)).collect();

        assert_eq!(
            colours[..6],
            [
                Rgba::new(1.0, 0.4, 0.02, 1.0),
                Rgba::new(1.0, 0.1, 0.02, 1.0),
                Rgba::new(0.1, 0.1, 0.75, 1.0),
                Rgba::new(0.2, 0.2, 0.2, 1.0),
                Rgba::new(1.0, 0.1, 0.75, 1.0),
                Rgba::new(1.0, 0.6, 0.0, 1.0),
            ],
            "timeline_cache_color_get at action_draw.cc:561-609 gives the six point-cache types these colours"
        );
    }
}
