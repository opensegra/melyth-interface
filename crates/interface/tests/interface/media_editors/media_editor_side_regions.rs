use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    MediaContent, MediaEditorSnapshot, MediaHeaderShown, ShownRegions, SidebarTab,
};
use melyth_interface::media_editors::media_geometry::{SIDEBAR_WIDTH_POINTS, TAB_STRIP_WIDTH_POINTS};
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, region_with, target};

const AREA: i64 = 1;
const TRACK_TAB: &str = "toolbar.clip.track";
const ANNOTATION_TAB: &str = "toolbar.clip.annotation";

fn tab(title: &str, tab: &str) -> SidebarTab {
    SidebarTab { title: title.to_owned(), tab: tab.to_owned() }
}

fn clip_with_toolbar(clip_view: ClipEditorView) -> MediaEditorSnapshot {
    let clip = ClipCanvas { width_pixels: 1920, height_pixels: 1080, ..ClipCanvas::default() };

    MediaEditorSnapshot {
        regions: ShownRegions { toolbar: true, ..ShownRegions::default() },
        header: MediaHeaderShown { clip_view, ..MediaHeaderShown::default() },
        toolbar_tabs: vec![tab("Track", TRACK_TAB), tab("Annotation", ANNOTATION_TAB)],
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    }
}

fn click(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let modifiers = KeyModifiers::default();
    let button = LogicalPointerButton::Primary;
    let mut commands = Vec::new();

    for event in [
        RegionEvent::PointerMoved { point: at, modifiers },
        RegionEvent::PointerPressed { point: at, button, modifiers, clicks: 1 },
        RegionEvent::PointerReleased { point: at, button, modifiers },
    ] {
        commands.extend(region.respond(&event).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands
}

fn centre_of(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, control: &str) -> Option<RegionPoint> {
    let rect = target(&region.laid_out(&REGION_VIEW, atlas).hits.targets, control)?.rect;

    Some(RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height })
}

#[test]
fn the_clip_toolbar_stands_left_of_the_picture_and_switches_its_tab() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(clip_with_toolbar(ClipEditorView::Clip), &mut atlas);
    let canvas = region.clip_view_transform().ok_or("no clip view")?.canvas;

    assert_eq!(canvas.x, SIDEBAR_WIDTH_POINTS);
    assert_eq!(region.toolbar_tab(), TRACK_TAB);

    let at = centre_of(&mut region, &mut atlas, "toolbar_tab.toolbar.clip.annotation").ok_or("no Annotation tab")?;

    assert!(at.x < TAB_STRIP_WIDTH_POINTS, "a toolbar on the left has its tabs on its left edge");

    let commands = click(&mut region, &mut atlas, at);

    assert!(commands.is_empty());
    assert_eq!(region.toolbar_tab(), ANNOTATION_TAB);

    Ok(())
}

#[test]
fn the_graph_view_of_the_clip_editor_has_no_toolbar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(clip_with_toolbar(ClipEditorView::Graph), &mut atlas);
    let targets = &region.laid_out(&REGION_VIEW, &mut atlas).hits.targets;

    assert!(
        target(targets, "toolbar_tab.toolbar.clip.track").is_none(),
        "clip_tools_region_poll asks for the clip view"
    );

    Ok(())
}

#[test]
fn showing_a_region_of_the_area_shows_it_in_the_media_editor() {
    for editor in [MediaEditorKind::Sequencer, MediaEditorKind::Clip] {
        let tree = ScreenAreaTree::Area { id: AREA, editor: ScreenEditor::Media { editor } };
        let mut screen = InterfaceScreen::new(1280.0, 720.0, 2.0);
        let shown = |screen: &InterfaceScreen| {
            let regions = screen
                .shown_area(AREA)
                .and_then(|area| area.typed_region::<MediaPartRegion>())
                .map(|media| media.region.snapshot().regions);

            regions.unwrap_or_else(|| panic!("no media region for {editor:?}"))
        };

        screen.show("layout", Some(tree));

        assert!(!shown(&screen).toolbar && !shown(&screen).sidebar, "{editor:?} starts without side regions");
        assert!(screen.toggle_area_region(AREA, RegionType::Tools));
        assert!(screen.toggle_area_region(AREA, RegionType::Ui));
        assert!(shown(&screen).toolbar && shown(&screen).sidebar, "{editor:?}");
    }
}
