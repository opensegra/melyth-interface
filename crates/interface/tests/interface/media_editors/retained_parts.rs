use std::collections::BTreeSet;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::media_editors::clip_canvas_snapshot::ClipCanvas;
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::media_editors::media_editor_snapshot::{
    MediaContent, MediaEditorSnapshot, ShownRegions, SidebarTab, ToolButton,
};
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::node_id::NO_NODE_INDEX;
use melyth_interface::tree::read_keys::{any_owner, reads_reaching};
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::PointRect;

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 500.0, scroll_y_points: 0.0 };
const CLIP_AREA: i64 = 1;
const TEXT_AREA: i64 = 2;
const SPLIT_AREA: i64 = 3;

fn clip_snapshot() -> MediaEditorSnapshot {
    let clip = ClipCanvas {
        name: "shot".to_owned(),
        picture: Some(PictureId(7)),
        width_pixels: 1920,
        height_pixels: 1080,
        ..ClipCanvas::default()
    };

    MediaEditorSnapshot {
        regions: ShownRegions {
            header: true,
            toolbar: true,
            sidebar: true,
            footer: false,
            footer_on_top: false,
            header_on_bottom: false,
        },
        editor_icon: "TRACKER".to_owned(),
        tools: vec![ToolButton { title: "Select".to_owned(), icon: "RESTRICT_SELECT_OFF".to_owned(), arrives: None }],
        sidebar_tabs: vec![SidebarTab { title: "Track".to_owned(), tab: "track".to_owned() }],
        toolbar_tabs: vec![SidebarTab { title: "Track".to_owned(), tab: "toolbar.clip.track".to_owned() }],
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    }
}

fn readers_by_their_reads(screen: &InterfaceScreen, changed: DataKey) -> BTreeSet<(u32, u32)> {
    let reaching = reads_reaching(changed);

    screen
        .every_shown_area()
        .flat_map(|area| area.widget_tree().widgets())
        .filter(|widget| widget.reads.iter().any(|read| reaching.contains(read)))
        .map(|widget| (widget.node().index, widget.node().generation))
        .collect()
}

#[test]
fn clip_editor_supplies_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::Media { editor: MediaEditorKind::Clip }, &VIEW, 1);

    {
        let media = typed_part_mut::<MediaPartRegion>(part.as_mut()).ok_or("clip editor part missing")?;

        media.region.adopt(clip_snapshot());
    }

    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the clip editor has no retained part tree")?;
    let canvas = tree.canvas.ok_or("the clip editor canvas node is missing")?;
    let canvas_node = tree.tree.node(canvas).map_err(|_| "the clip editor canvas node is stale")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(canvas_node.kind, InterfaceNodeKind::ViewportLayer);
    assert_eq!(regions, [RegionType::Window, RegionType::Tools, RegionType::Ui, RegionType::Header]);

    let mut retained_ids = Vec::new();

    for section in &tree.drawn {
        let node = tree.tree.node(section.node).map_err(|_| "section tree node missing")?;
        let mut widget = node.first_child;
        let section_keys = part.reads_of(section.region);

        while widget != NO_NODE_INDEX {
            for mark in tree.tree.instances_of(widget) {
                if let WidgetMark::Hit(target) = mark {
                    retained_ids.push(target.control_id.as_str());
                    assert!(section_keys.iter().any(|key| {
                        tree.tree
                            .readers_of_key
                            .get(key)
                            .is_some_and(|readers| readers.iter().any(|reader| reader.node.index == widget))
                    }));
                }
            }

            widget = tree.tree.nodes[widget as usize].next_sibling;
        }
    }

    assert!(!retained_ids.is_empty());

    let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

    retained_ids.sort_unstable();
    target_ids.sort_unstable();

    assert_eq!(retained_ids, target_ids);

    Ok(())
}

#[test]
fn clip_editor_key_change_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let mut screen = InterfaceScreen::new(1400.0, 900.0, 2.0);
    let layout = ScreenAreaTree::Split {
        id: SPLIT_AREA,
        direction: SplitDirection::SideBySide,
        fraction: 0.5,
        first: Box::new(ScreenAreaTree::Area {
            id: CLIP_AREA,
            editor: ScreenEditor::Media { editor: MediaEditorKind::Clip },
        }),
        second: Box::new(ScreenAreaTree::Area { id: TEXT_AREA, editor: ScreenEditor::Text }),
    };

    screen.show("layout", Some(layout));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    assert!(!screen.needs_paint());

    let clip_area = screen.shown_area(CLIP_AREA).ok_or("clip area is missing")?;

    assert!(clip_area.widget_tree().is_grafted());

    let window = screen.window_tree();
    let clip_key = any_owner(DataField::ActiveClip);
    let clip_reached: BTreeSet<(u32, u32)> = window
        .widgets_reading(FieldKey::whole(clip_key))
        .into_iter()
        .map(|node| (node.index, node.generation))
        .collect();

    assert!(!clip_reached.is_empty());
    assert_eq!(clip_reached, readers_by_their_reads(&screen, clip_key));

    for node_key in window.widgets_reading(FieldKey::whole(clip_key)) {
        assert_eq!(window.area_of(node_key), Some(CLIP_AREA));
    }

    let text_key = any_owner(DataField::Contents);
    let text_reached: BTreeSet<(u32, u32)> = window
        .widgets_reading(FieldKey::whole(text_key))
        .into_iter()
        .map(|node| (node.index, node.generation))
        .collect();

    assert!(!text_reached.is_empty());
    assert_eq!(text_reached, readers_by_their_reads(&screen, text_key));

    for node_key in window.widgets_reading(FieldKey::whole(text_key)) {
        assert_eq!(window.area_of(node_key), Some(TEXT_AREA));
    }

    Ok(())
}
