use melyth_foundation::interface_theme::theme_store::with_theme_store;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_snapshot::{
    ChannelLine, ChannelLineKind, CurveKeyPoint, CurveLine, FrameRange, StripBox, StripLook, StripTweak,
};
use melyth_interface::animation_editors::editor_colours::{canvas_back, key_border_colour, row_background_of};
use melyth_interface::animation_editors::editor_geometry::usable_keyframe_scale;
use melyth_interface::animation_editors::nla_canvas::strip_fill_of;

fn strip(look: StripLook, tweak: StripTweak) -> StripBox {
    StripBox { look, tweak, ..StripBox::default() }
}

fn curve(active: bool, selected: [bool; 3]) -> CurveLine {
    CurveLine {
        key: "curve.x".to_owned(),
        name: "X Location".to_owned(),
        reference: None,
        colour: None,
        selected: true,
        locked: false,
        muted: false,
        hidden: false,
        active,
        points: selected.map(|selected| CurveKeyPoint { selected, ..CurveKeyPoint::default() }).to_vec(),
        samples: Vec::new(),
        sampled: FrameRange { first: 0.0, last: 1.0 },
        baked_ends: None,
    }
}

#[test]
fn each_editor_draws_its_own_background_and_key_borders() {
    let changed = with_theme_store(|store, _| {
        let black = store.active_theme.slot("graph_editor.space.back").map(|slot| slot.held());
        let border = store.active_theme.slot("nla_editor.space.text_hi").map(|slot| slot.held());

        [("nla_editor.space.back", black), ("nla_editor.keyframe_border_selected", border)]
            .into_iter()
            .all(|(path, held)| held.zip(store.active_theme.slot(path)).is_some_and(|(held, slot)| slot.store(held)))
    });

    assert!(matches!(changed, Ok(true)), "both colours are written");
    assert_eq!(canvas_back(AnimationEditorKind::NonlinearAnimation), canvas_back(AnimationEditorKind::Graph));
    assert_ne!(
        key_border_colour(AnimationEditorKind::NonlinearAnimation, true),
        key_border_colour(AnimationEditorKind::NonlinearAnimation, false),
        "a selected key has the border of the selected keys"
    );
}

#[test]
fn a_keyframe_scale_of_nothing_counts_as_one() {
    assert_eq!(usable_keyframe_scale(2.0), 2.0);
    assert_eq!(usable_keyframe_scale(0.0), 1.0);
}

#[test]
fn a_tweaked_strip_its_duplicates_and_a_sound_strip_have_their_own_colours() {
    let plain = strip_fill_of(&strip(StripLook::Clip, StripTweak::None));
    let tweaked = strip_fill_of(&strip(StripLook::Clip, StripTweak::Tweaked));
    let duplicate = strip_fill_of(&strip(StripLook::Clip, StripTweak::SharesTheTweakedAction));
    let sound = strip_fill_of(&strip(StripLook::Sound, StripTweak::None));

    assert_ne!(plain, tweaked);
    assert_ne!(tweaked, duplicate);
    assert_ne!(plain, sound);
    assert_eq!(tweaked.alpha, 1.0, "the strip is drawn opaque");
}

#[test]
fn the_active_group_has_its_own_row_colour() {
    let idle = ChannelLine::new("group.0", "Transform", ChannelLineKind::Group);
    let active = ChannelLine { active: true, ..idle.clone() };

    assert_ne!(row_background_of(&idle), row_background_of(&active));
}

#[test]
fn the_active_key_is_the_first_selected_key_of_the_active_curve() {
    assert_eq!(curve(true, [false, true, true]).active_key(), Some(1));
    assert_eq!(curve(true, [false; 3]).active_key(), None);
    assert_eq!(curve(false, [true; 3]).active_key(), None);
}
