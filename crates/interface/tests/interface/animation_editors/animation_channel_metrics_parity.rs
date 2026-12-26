use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, DiamondKey, FrameRange, KeyHandle, KeyKind,
    KeyframeInterpolation, StripBox, StripLook,
};
use melyth_interface::animation_editors::editor_geometry::{
    EditorGeometry, SCRUB_HEIGHT_POINTS, channel_icon_width_points, channel_indent_points,
    channel_no_expand_pad_points, channel_row_points, channel_skip_points, channel_text_drop_points,
    colour_band_visibility_offset_points, colour_band_width_points, group_colour_rect_width_points,
    key_icon_side_points, marker_name_offset_points, nla_track_points, rename_least_width_points, row_step_points_of,
    scroll_bar_width_points, slider_width_points,
};
use melyth_interface::animation_editors::key_extremes::KeyExtreme;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::layout::header_side::HeaderSide;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const NAME_OFFSET_POINTS: f32 = 3.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn snapshot_of(channels: Vec<ChannelLine>) -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels,
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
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

fn name_run_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, name: &str) -> Option<(f32, f32)> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::Text(run) if run.text == name => Some((run.baseline_origin.x, run.baseline_origin.y)),
        _ => None,
    })
}

fn outlined_boxes(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas) -> Vec<(PointRect, f32)> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(drawn_box) if drawn_box.outline.alpha > 0.0 => {
                Some((drawn_box.rect, drawn_box.radius_points))
            }
            _ => None,
        })
        .collect()
}

fn dope_sheet_geometry() -> EditorGeometry {
    EditorGeometry::of_region(AnimationEditorKind::DopeSheet, 1200.0, 400.0, true, false, true, HeaderSide::Top)
}

#[test]
fn the_first_channel_row_starts_a_channel_skip_below_the_scrub_strip() {
    let geometry = dope_sheet_geometry();

    let below_the_body = geometry.rows.y - geometry.canvas.y;

    assert_eq!(
        below_the_body,
        SCRUB_HEIGHT_POINTS + channel_skip_points(),
        "ANIM_UI_get_first_channel_top is the scrub margin plus ANIM_UI_get_channel_skip, 23 + 2 = 25 \
         (melyth/source/melyth/editors/animation/anim_channels_defines.cc:5158, :5152-5155), measured \
         from the body below the editor's header band"
    );
    assert_eq!(below_the_body, 25.0, "25 points at the factory default widget unit of 20");
}

#[test]
fn an_nla_track_is_one_and_a_fifth_units_tall_where_a_channel_row_is_four_fifths() {
    assert_eq!(
        nla_track_points(),
        24.0,
        "NLATRACK_HEIGHT is 1.2 * U.widget_unit with strip curves on, the default SNLA_SHOW_MARKERS \
         (melyth/source/melyth/editors/include/ED_anim_api.hh:534-538, space_nla/space_nla.cc:65)"
    );
    assert_eq!(
        row_step_points_of(AnimationEditorKind::NonlinearAnimation),
        26.0,
        "NLATRACK_STEP adds NLATRACK_SKIP, 2 points (ED_anim_api.hh:537-538)"
    );
    assert_eq!(channel_row_points(), 16.0, "a dope-sheet channel row stays ANIM_UI_get_channel_height");
    assert_eq!(row_step_points_of(AnimationEditorKind::DopeSheet), 18.0, "and steps by ANIM_UI_get_channel_step");
}

#[test]
fn the_marker_band_is_the_reference_s_own_marker_margin() {
    let geometry = dope_sheet_geometry();
    let band = geometry.marker_band.expect("the marker band is shown");

    assert_eq!(
        band.height, 34.0,
        "UI_MARKER_MARGIN_Y is 34 * UI_SCALE_FAC (melyth/source/melyth/editors/include/UI_view2d.hh:490, \
         used at editors/animation/anim_markers.cc:632)"
    );
}

#[test]
fn a_marker_name_sits_three_fifths_of_an_icon_from_its_line() {
    assert_eq!(
        marker_name_offset_points(),
        9.6,
        "the marker name is drawn at UI_ICON_SIZE * 0.6 from the marker line \
         (melyth/source/melyth/editors/animation/anim_markers.cc:499)"
    );
}

#[test]
fn a_key_mark_is_half_a_widget_unit_across() {
    assert_eq!(
        key_icon_side_points(),
        10.0,
        "the keylist icon size is U.widget_unit * 0.5 * yscale_fac, yscale 1.0 at the factory default \
         (melyth/source/melyth/editors/animation/keyframes_draw.cc:217, \
         anim_channels_defines.cc:5136-5144)"
    );
}

#[test]
fn the_channel_metrics_come_from_the_reference_s_own_fractions() {
    assert_eq!(
        channel_indent_points(),
        7.0,
        "INDENT_STEP_SIZE is 0.35 * U.widget_unit \
         (melyth/source/melyth/editors/animation/anim_channels_defines.cc:97)"
    );
    assert_eq!(
        channel_no_expand_pad_points(),
        4.0,
        "a row with no expand widget is padded by 0.2 * U.widget_unit (anim_channels_defines.cc:5228-5235)"
    );
    assert_eq!(
        channel_text_drop_points(),
        4.0,
        "ytext is the row centre less 0.2 * U.widget_unit (anim_channels_defines.cc:5209)"
    );
    assert_eq!(
        colour_band_width_points(),
        6.0,
        "GRAPH_COLOR_BAND_WIDTH is 0.3 * U.widget_unit (anim_channels_defines.cc:5055)"
    );
    assert_eq!(
        colour_band_visibility_offset_points(),
        9.0,
        "GRAPH_ICON_VISIBILITY_OFFSET is GRAPH_COLOR_BAND_WIDTH * 1.5 (anim_channels_defines.cc:5057)"
    );
    assert_eq!(
        group_colour_rect_width_points(),
        8.0,
        "CHANNEL_COLOR_RECT_WIDTH is 0.5 * ICON_WIDTH (anim_channels_defines.cc:5049, :5059)"
    );
    assert_eq!(slider_width_points(), 80.0, "SLIDER_WIDTH is 4 * U.widget_unit (anim_channels_defines.cc:5051)");
    assert_eq!(
        rename_least_width_points(),
        20.0,
        "RENAME_TEXT_MIN_WIDTH is U.widget_unit (anim_channels_defines.cc:5053, :6250-6256)"
    );
    assert_eq!(
        scroll_bar_width_points(),
        11.0,
        "V2D_SCROLL_WIDTH is 0.45 * U.widget_unit + 2 * U.pixelsize \
         (melyth/source/melyth/editors/include/UI_view2d.hh:79, used at anim_channels_defines.cc:5349-5353)"
    );
}

#[test]
fn a_curve_row_takes_no_left_pad_and_an_unexpandable_row_takes_a_fifth_of_a_unit() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
        ChannelLine::new("key.1", "Shape Key", ChannelLineKind::ShapeKey),
    ];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(channels), &mut atlas);
    let (curve_x, _) = name_run_of(&mut region, &mut atlas, "X Location").ok_or("no curve name drawn")?;
    let (key_x, _) = name_run_of(&mut region, &mut atlas, "Shape Key").ok_or("no shape key name drawn")?;

    assert_eq!(
        curve_x, NAME_OFFSET_POINTS,
        "an F-Curve row takes neither the expand cell nor the padding, and the name is 3 points on \
         (melyth/source/melyth/editors/animation/anim_channels_defines.cc:5228-5235, :5321)"
    );
    assert_eq!(
        key_x,
        channel_no_expand_pad_points() + channel_icon_width_points() + NAME_OFFSET_POINTS,
        "a row with no expand widget takes 0.2 * U.widget_unit of padding, then its type icon's ICON_WIDTH \
         (anim_channels_defines.cc:5228-5241)"
    );

    Ok(())
}

#[test]
fn each_depth_indents_by_seven_points_and_the_name_baseline_drops_a_fifth_of_a_unit() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels = vec![
        ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve),
        ChannelLine { depth: 2, ..ChannelLine::new("curve.y", "Y Location", ChannelLineKind::Curve) },
    ];
    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot_of(channels), &mut atlas);
    let (first_x, first_baseline) = name_run_of(&mut region, &mut atlas, "X Location").ok_or("no first name")?;
    let (second_x, _) = name_run_of(&mut region, &mut atlas, "Y Location").ok_or("no second name")?;
    let geometry = dope_sheet_geometry();
    let centre_y = geometry.rows.y + 0.5 * channel_row_points();

    assert_eq!(
        second_x - first_x,
        2.0 * channel_indent_points(),
        "two depths of INDENT_STEP_SIZE, 0.35 * U.widget_unit each (anim_channels_defines.cc:97)"
    );
    assert!(
        (first_baseline - (centre_y + channel_text_drop_points())).abs() < 0.01,
        "ytext is y - 0.2 * U.widget_unit from the row centre, which is 4 points below it on screen \
         (anim_channels_defines.cc:5205-5209); the baseline read {first_baseline} against {}",
        centre_y + channel_text_drop_points()
    );

    Ok(())
}

#[test]
fn an_nla_strip_fills_its_track_with_no_inset_and_no_corner_radius() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let strip = StripBox {
        name: "Walk".to_owned(),
        start: 10.0,
        end: 40.0,
        selected: false,
        active: false,
        muted: false,
        look: StripLook::Clip,
        influence: Vec::new(),
        local_marker_frames: Vec::new(),
    };
    let channels =
        vec![ChannelLine { strips: vec![strip], ..ChannelLine::new("track.0", "NlaTrack", ChannelLineKind::NlaTrack) }];
    let mut region = region_with(AnimationEditorKind::NonlinearAnimation, snapshot_of(channels), &mut atlas);
    let geometry = EditorGeometry::of_region(
        AnimationEditorKind::NonlinearAnimation,
        1200.0,
        400.0,
        true,
        false,
        true,
        HeaderSide::Top,
    );
    let drawn = outlined_boxes(&mut region, &mut atlas);
    let (rect, radius) = drawn.first().copied().ok_or("no strip box drawn")?;

    assert_eq!(
        rect.y, geometry.rows.y,
        "the strip fills yminc..ymaxc with no inset (melyth/source/melyth/editors/space_nla/nla_draw.cc:495-497)"
    );
    assert_eq!(rect.height, nla_track_points(), "and is as tall as NLATRACK_HEIGHT (ED_anim_api.hh:534-538)");
    assert_eq!(radius, 0.0, "draw_roundbox_4fv takes 0.0 for both the fill and the outline (nla_draw.cc:497, :558)");

    Ok(())
}

fn key_with(handle: KeyHandle, frame: f32) -> DiamondKey {
    DiamondKey {
        frame,
        selected: false,
        kind: KeyKind::Keyframe,
        handle,
        interpolation: KeyframeInterpolation::Bezier,
        extreme: KeyExtreme::default(),
        holds_to_next: false,
    }
}

#[test]
fn a_key_s_outline_follows_its_handle_type_whether_or_not_interpolation_is_shown() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let half = 0.5 * key_icon_side_points();
    let circle_radius = (2.0 / std::f32::consts::PI).sqrt() * half;
    let square_reach = std::f32::consts::FRAC_1_SQRT_2 * half;

    let clamped = vec![ChannelLine {
        keys: vec![key_with(KeyHandle::AutoClamped, 20.0)],
        ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve)
    }];
    let mut circles = region_with(AnimationEditorKind::DopeSheet, snapshot_of(clamped), &mut atlas);
    let drawn_circles = outlined_boxes(&mut circles, &mut atlas);

    assert!(
        drawn_circles.iter().any(|(rect, radius)| {
            (rect.width - 2.0 * circle_radius).abs() < 0.01 && (*radius - circle_radius).abs() < 0.01
        }),
        "an auto-clamped handle draws GPU_KEYFRAME_SHAPE_CIRCLE at circle_scale sqrt(2/pi) \
         (source/melyth/editors/animation/keyframes_draw.cc:145-149, \
         source/melyth/gpu/shaders/gpu_shader_keyframe_shape_vert.glsl:10, :65), \
         and drew {drawn_circles:?}"
    );

    let vectors = vec![ChannelLine {
        keys: vec![key_with(KeyHandle::Vector, 20.0)],
        ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve)
    }];
    let mut squares = region_with(AnimationEditorKind::DopeSheet, snapshot_of(vectors), &mut atlas);
    let drawn_squares = outlined_boxes(&mut squares, &mut atlas);

    assert!(
        drawn_squares.iter().any(|(rect, radius)| (rect.width - 2.0 * square_reach).abs() < 0.01 && *radius == 0.0),
        "a vector handle draws GPU_KEYFRAME_SHAPE_SQUARE at square_scale sqrt(0.5) \
         (keyframes_draw.cc:153-155, gpu_shader_keyframe_shape_vert.glsl:12, :71), \
         and drew {drawn_squares:?}"
    );

    Ok(())
}
