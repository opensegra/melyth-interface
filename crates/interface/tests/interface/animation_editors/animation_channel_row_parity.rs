use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface::animation_editors::animation_command::{AnimationEditorCommand, ChannelToggle};
use melyth_interface::animation_editors::animation_editor_icons::pivot_icon_of;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, DiamondKey, FrameRange, KeyKind,
};
use melyth_interface::animation_editors::editor_geometry::{
    channel_row_points, channel_skip_points, channel_step_points,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const CURVE_BAND: Rgba = Rgba::new(1.0, 0.0, 1.0, 1.0);
const GROUP_BAND: Rgba = Rgba::new(0.0, 1.0, 1.0, 1.0);
const COLLAPSED_SUMMARY_GREY: f32 = 48.0 / 255.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn region_with(
    editor: AnimationEditorKind,
    snapshot: AnimationEditorsSnapshot,
    atlas: &mut GlyphAtlas,
) -> AnimationEditorsRegion {
    let mut region = AnimationEditorsRegion::new(editor, "area.1");

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 400.0, pixels_per_point: 2.0 });
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn snapshot_of(channels: Vec<ChannelLine>) -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels,
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn toggle_id(channel: &str, setting: ChannelToggle) -> String {
    AnimationEditorCommand::FlipChannelSetting { channel: channel.to_owned(), setting }.operator_id()
}

fn hit_rect_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn icons_in(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, within: PointRect) -> Vec<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark)
                if (mark.rect.x + 0.5 * mark.rect.width - within.x - 0.5 * within.width).abs() < 1.5
                    && (mark.rect.y + 0.5 * mark.rect.height - within.y - 0.5 * within.height).abs() < 1.5 =>
            {
                Some(mark.icon.clone())
            }
            _ => None,
        })
        .collect()
}

fn boxes_filled(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, fill: Rgba) -> Vec<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(drawn_box)
                if (drawn_box.fill_top.red - fill.red).abs() < 0.01
                    && (drawn_box.fill_top.green - fill.green).abs() < 0.01
                    && (drawn_box.fill_top.blue - fill.blue).abs() < 0.01 =>
            {
                Some(drawn_box.rect)
            }
            _ => None,
        })
        .collect()
}

fn band_alpha_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, fill: Rgba) -> Option<f32> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(drawn_box)
            if (drawn_box.fill_top.red - fill.red).abs() < 0.01
                && (drawn_box.fill_top.blue - fill.blue).abs() < 0.01
                && drawn_box.fill_top.alpha > 0.0 =>
        {
            Some(drawn_box.fill_top.alpha)
        }
        _ => None,
    })
}

#[test]
fn a_muted_channel_shows_a_clear_checkbox_and_a_live_one_shows_a_ticked_box() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![
        ChannelLine { muted: true, ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve) },
        ChannelLine::new("curve.y", "Y Location", ChannelLineKind::Curve),
    ];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(channels), &mut atlas);

    let muted_cell =
        hit_rect_of(&mut region, &mut atlas, &toggle_id("curve.x", ChannelToggle::Mute)).ok_or("no mute cell")?;
    let live_cell =
        hit_rect_of(&mut region, &mut atlas, &toggle_id("curve.y", ChannelToggle::Mute)).ok_or("no mute cell")?;

    assert_eq!(icons_in(&mut region, &mut atlas, muted_cell), vec!["CHECKBOX_DEHLT".to_owned()]);
    assert_eq!(icons_in(&mut region, &mut atlas, live_cell), vec!["CHECKBOX_HLT".to_owned()]);

    Ok(())
}

#[test]
fn the_group_colour_strip_sits_outside_every_right_hand_toggle() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![ChannelLine {
        group_colour: Some(GROUP_BAND),
        ..ChannelLine::new("group.0", "Transform", ChannelLineKind::Group)
    }];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(channels), &mut atlas);

    let protect =
        hit_rect_of(&mut region, &mut atlas, &toggle_id("group.0", ChannelToggle::Protect)).ok_or("no lock")?;
    let mute = hit_rect_of(&mut region, &mut atlas, &toggle_id("group.0", ChannelToggle::Mute)).ok_or("no mute")?;
    let strips = boxes_filled(&mut region, &mut atlas, GROUP_BAND);
    let strip = strips.first().ok_or("no group colour strip")?;

    assert_eq!(strips.len(), 1, "one group colour strip per row");
    assert!(strip.x >= protect.max_x(), "the strip is outside the lock toggle");
    assert!(mute.max_x() <= protect.x, "mute reads left of the lock");

    Ok(())
}

fn widest_key_mark(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas) -> f32 {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(box_drawn)
                if (box_drawn.rect.width - box_drawn.rect.height).abs() < 0.01
                    && box_drawn.radius_points >= 0.5 * box_drawn.rect.width - 0.01 =>
            {
                Some(box_drawn.rect.width)
            }
            _ => None,
        })
        .fold(0.0_f32, f32::max)
}

#[test]
fn a_generated_key_is_three_quarters_of_a_keyframe() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let row_of = |kind: KeyKind| {
        let keys = vec![DiamondKey { frame: 40.0, kind, ..DiamondKey::default() }];

        vec![ChannelLine { keys, ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve) }]
    };
    let mut keyframe_region =
        region_with(AnimationEditorKind::DopeSheet, snapshot_of(row_of(KeyKind::Keyframe)), &mut atlas);
    let mut generated_region =
        region_with(AnimationEditorKind::DopeSheet, snapshot_of(row_of(KeyKind::Generated)), &mut atlas);

    let keyframe = widest_key_mark(&mut keyframe_region, &mut atlas);
    let generated = widest_key_mark(&mut generated_region, &mut atlas);

    assert!(keyframe > 0.0, "the keyframe diamond is drawn");
    assert!(
        (generated / keyframe - 0.75).abs() < 0.001,
        "a generated key is 0.75 of a keyframe, drawn {generated} against {keyframe}"
    );

    Ok(())
}

#[test]
fn a_curve_row_shows_its_colour_band_then_its_visibility_toggle() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels =
        vec![ChannelLine { colour: Some(CURVE_BAND), ..ChannelLine::new("curve.x", "X", ChannelLineKind::Curve) }];
    let mut region = region_with(AnimationEditorKind::Graph, snapshot_of(channels.clone()), &mut atlas);

    let eye = hit_rect_of(&mut region, &mut atlas, &toggle_id("curve.x", ChannelToggle::Hide)).ok_or("no eye")?;
    let bands = boxes_filled(&mut region, &mut atlas, CURVE_BAND);
    let band = bands.first().ok_or("no colour band")?;

    assert!(band.max_x() <= eye.x, "the band reads left of the eye");
    assert_eq!(icons_in(&mut region, &mut atlas, eye), vec!["HIDE_OFF".to_owned()]);
    assert_eq!(band_alpha_of(&mut region, &mut atlas, CURVE_BAND), Some(1.0));

    let hidden = vec![ChannelLine {
        colour: Some(CURVE_BAND),
        hidden: true,
        ..ChannelLine::new("curve.x", "X", ChannelLineKind::Curve)
    }];
    let mut hidden_region = region_with(AnimationEditorKind::Graph, snapshot_of(hidden), &mut atlas);
    let hidden_eye =
        hit_rect_of(&mut hidden_region, &mut atlas, &toggle_id("curve.x", ChannelToggle::Hide)).ok_or("no eye")?;

    assert_eq!(icons_in(&mut hidden_region, &mut atlas, hidden_eye), vec!["HIDE_ON".to_owned()]);
    assert_eq!(band_alpha_of(&mut hidden_region, &mut atlas, CURVE_BAND), Some(0.3));

    let mut nla_region = region_with(AnimationEditorKind::NonlinearAnimation, snapshot_of(channels), &mut atlas);

    assert!(
        hit_rect_of(&mut nla_region, &mut atlas, &toggle_id("curve.x", ChannelToggle::Hide)).is_none(),
        "the left toggles belong to the Dope Sheet and Graph Editor"
    );

    Ok(())
}

#[test]
fn a_channel_row_shows_the_type_icon_of_its_kind() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![
        ChannelLine::new("summary", "Summary", ChannelLineKind::Summary),
        ChannelLine::new("owner", "Cube", ChannelLineKind::Owner),
        ChannelLine::new("action", "CubeAction", ChannelLineKind::Action),
        ChannelLine::new("shape_key", "Key", ChannelLineKind::ShapeKey),
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
    ];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(channels), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let drawn: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.rect.max_x() < 200.0 => Some(mark.icon.clone()),
            _ => None,
        })
        .collect();

    for expected in ["OBJECT_DATA", "ACTION", "SHAPEKEY_DATA"] {
        assert!(drawn.contains(&expected.to_owned()), "missing {expected} in {drawn:?}");
    }

    Ok(())
}

#[test]
fn a_collapsed_summary_row_is_not_tinted() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let collapsed =
        vec![ChannelLine { expanded: false, ..ChannelLine::new("summary", "Summary", ChannelLineKind::Summary) }];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(collapsed), &mut atlas);
    let grey = Rgba::new(COLLAPSED_SUMMARY_GREY, COLLAPSED_SUMMARY_GREY, COLLAPSED_SUMMARY_GREY, 1.0);
    let rows = boxes_filled(&mut region, &mut atlas, grey);

    assert!(rows.iter().any(|rect| rect.height == 16.0), "the collapsed summary row takes the header fill");

    let expanded = vec![ChannelLine::new("summary", "Summary", ChannelLineKind::Summary)];
    let mut expanded_region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(expanded), &mut atlas);
    let expanded_rows = boxes_filled(&mut expanded_region, &mut atlas, grey);

    assert!(
        !expanded_rows.iter().any(|rect| rect.height == 16.0),
        "an expanded summary row keeps the active animation tint"
    );

    Ok(())
}

#[test]
fn every_unbuilt_dope_sheet_mode_names_the_issue_it_arrives_in() {
    use melyth_interface::animation_editors::editor_property::dope_sheet_mode_options;

    let options = dope_sheet_mode_options();
    let arrival_of = |identifier: &str| {
        options.iter().find(|option| option.identifier == identifier).and_then(|option| option.arrives.clone())
    };

    assert_eq!(arrival_of("dope_sheet"), None);
    assert_eq!(arrival_of("action"), None);
    assert_eq!(arrival_of("shape_key"), None);
    assert_eq!(arrival_of("grease_pencil"), None);
    assert_eq!(arrival_of("mask"), Some("#1211".to_owned()));
    assert_eq!(arrival_of("cache_file"), Some("#1659".to_owned()));
}

#[test]
fn the_pivot_enum_draws_reference_icon_names() {
    assert_eq!(pivot_icon_of("BOUNDING_BOX_CENTER"), "PIVOT_BOUNDBOX");
    assert_eq!(pivot_icon_of("CURSOR"), "PIVOT_CURSOR");
    assert_eq!(pivot_icon_of("INDIVIDUAL_ORIGINS"), "PIVOT_INDIVIDUAL");
}

fn toggles_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, channel: &str) -> Vec<ChannelToggle> {
    [ChannelToggle::Solo, ChannelToggle::Protect, ChannelToggle::Mute]
        .into_iter()
        .filter(|setting| hit_rect_of(region, atlas, &toggle_id(channel, *setting)).is_some())
        .collect()
}

#[test]
fn the_visibility_toggle_belongs_to_the_value_editors_curves_and_groups() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
        ChannelLine::new("group.0", "Transform", ChannelLineKind::Group),
    ];

    for editor in [AnimationEditorKind::Graph, AnimationEditorKind::Drivers] {
        let mut region = region_with(editor, snapshot_of(channels.clone()), &mut atlas);

        for channel in ["curve.x", "group.0"] {
            assert!(
                hit_rect_of(&mut region, &mut atlas, &toggle_id(channel, ChannelToggle::Hide)).is_some(),
                "{channel} shows the eye in {editor:?}"
            );
        }
    }

    for editor in [AnimationEditorKind::DopeSheet, AnimationEditorKind::NonlinearAnimation] {
        let mut region = region_with(editor, snapshot_of(channels.clone()), &mut atlas);

        for channel in ["curve.x", "group.0"] {
            assert!(
                hit_rect_of(&mut region, &mut atlas, &toggle_id(channel, ChannelToggle::Hide)).is_none(),
                "{channel} shows no eye in {editor:?}"
            );
        }
    }

    Ok(())
}

#[test]
fn every_channel_kind_carries_the_settings_its_editor_gives_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let listed = vec![
        ChannelLine::new("summary", "Summary", ChannelLineKind::Summary),
        ChannelLine::new("owner", "Cube", ChannelLineKind::Owner),
        ChannelLine::new("action", "CubeAction", ChannelLineKind::Action),
        ChannelLine::new("group.0", "Transform", ChannelLineKind::Group),
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
    ];
    let mut sheet = region_with(AnimationEditorKind::DopeSheet, snapshot_of(listed), &mut atlas);
    let locked_and_muted = vec![ChannelToggle::Protect, ChannelToggle::Mute];

    assert_eq!(toggles_of(&mut sheet, &mut atlas, "summary"), Vec::new());
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "owner"), Vec::new());
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "action"), Vec::new());
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "group.0"), locked_and_muted);
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "curve.x"), locked_and_muted);

    let tracks = vec![
        ChannelLine::new("owner", "Cube", ChannelLineKind::Owner),
        ChannelLine::new("track.0", "NlaTrack", ChannelLineKind::NlaTrack),
    ];
    let mut nla = region_with(AnimationEditorKind::NonlinearAnimation, snapshot_of(tracks), &mut atlas);

    assert_eq!(toggles_of(&mut nla, &mut atlas, "owner"), vec![ChannelToggle::Mute]);
    assert_eq!(
        toggles_of(&mut nla, &mut atlas, "track.0"),
        vec![ChannelToggle::Solo, ChannelToggle::Protect, ChannelToggle::Mute]
    );

    Ok(())
}

#[test]
fn layers_lock_and_mute_while_their_groups_only_lock() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let listed = vec![
        ChannelLine::new("strokes", "Stroke", ChannelLineKind::StrokeData),
        ChannelLine::new("group", "Characters", ChannelLineKind::LayerGroup),
        ChannelLine::new("layer", "Lines", ChannelLineKind::Layer),
    ];

    assert!(listed[0].is_expandable());
    assert!(listed[1].is_expandable());
    assert!(!listed[2].is_expandable());

    let mut sheet = region_with(AnimationEditorKind::DopeSheet, snapshot_of(listed), &mut atlas);

    assert_eq!(toggles_of(&mut sheet, &mut atlas, "strokes"), Vec::new());
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "group"), vec![ChannelToggle::Protect]);
    assert_eq!(toggles_of(&mut sheet, &mut atlas, "layer"), vec![ChannelToggle::Protect, ChannelToggle::Mute]);

    Ok(())
}

#[test]
fn a_track_drops_its_lock_and_mute_while_another_solos_or_it_is_tweaked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let soloed = vec![
        ChannelLine {
            solo: true,
            owner_has_solo_track: true,
            ..ChannelLine::new("track.0", "Solo", ChannelLineKind::NlaTrack)
        },
        ChannelLine { owner_has_solo_track: true, ..ChannelLine::new("track.1", "Quiet", ChannelLineKind::NlaTrack) },
    ];
    let mut region = region_with(AnimationEditorKind::NonlinearAnimation, snapshot_of(soloed), &mut atlas);

    assert_eq!(
        toggles_of(&mut region, &mut atlas, "track.0"),
        vec![ChannelToggle::Solo, ChannelToggle::Protect, ChannelToggle::Mute]
    );
    assert_eq!(toggles_of(&mut region, &mut atlas, "track.1"), vec![ChannelToggle::Solo]);

    let tweaked =
        vec![ChannelLine { tweaked: true, ..ChannelLine::new("track.0", "Tweaked", ChannelLineKind::NlaTrack) }];
    let mut tweaking = region_with(AnimationEditorKind::NonlinearAnimation, snapshot_of(tweaked), &mut atlas);

    assert_eq!(toggles_of(&mut tweaking, &mut atlas, "track.0"), vec![ChannelToggle::Solo]);

    Ok(())
}

#[test]
fn a_channel_row_is_eight_tenths_of_a_unit_tall_and_steps_by_a_tenth_more() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let lines = vec![
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
        ChannelLine::new("curve.y", "Y Location", ChannelLineKind::Curve),
    ];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(lines), &mut atlas);
    let unit = reference_scale_roots().widget_unit_points();
    let first = hit_rect_of(&mut region, &mut atlas, &toggle_id("curve.x", ChannelToggle::Mute))
        .ok_or("no mute toggle on the first row")?;
    let second = hit_rect_of(&mut region, &mut atlas, &toggle_id("curve.y", ChannelToggle::Mute))
        .ok_or("no mute toggle on the second row")?;

    assert_eq!(channel_row_points(), 0.8 * unit, "the row height is the reference's channel height");
    assert_eq!(channel_skip_points(), 0.1 * unit, "the gap between rows is the reference's channel skip");
    assert_eq!(channel_step_points(), 0.9 * unit, "the step is the height plus the skip");
    assert!(
        (second.y - first.y - channel_step_points()).abs() < 0.01,
        "consecutive rows step by {} points",
        second.y - first.y
    );

    Ok(())
}
