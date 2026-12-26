use melyth_foundation::data_block_store::Store;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, MediaHeaderShown, ShownRegions,
};
use melyth_interface::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::draw_list::DrawItem;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn sequencer_region(atlas: &mut GlyphAtlas) -> MediaEditorRegion {
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        regions: ShownRegions { footer: true, ..ShownRegions::default() },
        editor_icon: "SEQUENCE".to_owned(),
        header: MediaHeaderShown { arrives: "#159".to_owned(), ..MediaHeaderShown::default() },
        content: MediaContent::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: Store::new(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::Timeline,
            preview: None,
        },
        ..MediaEditorSnapshot::default()
    });
    region.laid_out(&REGION_VIEW, atlas);

    region
}

#[test]
fn the_sequencer_playhead_takes_the_one_playhead_s_reference_measures() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = sequencer_region(&mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let box_heights: Vec<f32> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) if shape.radius_points == 4.0 => Some(shape.rect.height),
            _ => None,
        })
        .collect();
    let stalk_widths: Vec<f32> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(line) if line.from.x == line.to.x && line.width_points > 1.0 => Some(line.width_points),
            _ => None,
        })
        .collect();

    assert!(
        box_heights.contains(&19.0),
        "the frame box leaves the reference's two-point margin in the 23-point scrub strip \
         (box_margin = 2.0f * UI_SCALE_FAC, melyth/source/melyth/editors/animation/time_scrub_ui.cc:113): \
         {box_heights:?}"
    );
    assert!(
        stalk_widths.contains(&3.0),
        "the stalk fills the reference's 2 * U.pixelsize + 1 points \
         (melyth/source/melyth/editors/animation/time_scrub_ui.cc:152-160): {stalk_widths:?}"
    );
    assert!(
        stalk_widths.contains(&5.0),
        "the stalk's shadow adds the reference's one point each side \
         (melyth/source/melyth/editors/animation/time_scrub_ui.cc:152-165): {stalk_widths:?}"
    );

    Ok(())
}

#[test]
fn no_header_or_footer_popover_draws_the_panel_disclosure_icon_for_its_chevron() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = sequencer_region(&mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();
    let chevrons = laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::MenuChevron(_))).count();

    assert!(
        !icons.contains(&"DOWNARROW_HLT"),
        "ICON_DOWNARROW_HLT is the panel disclosure icon alone \
         (melyth/source/melyth/editors/interface/interface_layout.cc:5021, \
         melyth/source/melyth/editors/interface/interface_panel.cc:1151): {icons:?}"
    );
    assert!(
        chevrons > 0,
        "an icon-less forced menu draws shape_preset_trias_from_rect_menu pairs \
         (melyth/source/melyth/editors/interface/interface_layout.cc:2966-2998, \
         melyth/source/melyth/editors/interface/interface_widgets.cc:4160-4186)"
    );

    Ok(())
}
