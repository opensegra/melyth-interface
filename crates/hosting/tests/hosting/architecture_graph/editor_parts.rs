use std::collections::BTreeSet;

use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::screen::melyth_screen_tree::screen_editor_of_kind;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_area_tree::ScreenAreaFrame;
use melyth_interface::screen::window_tree::WindowTree;
use melyth_screen_values::screen_layout::editor_kind::{
    EditorFamily, EditorKind, OutlinerDisplay, PropertiesTab, ReferenceMode,
};

use crate::graph_rows::{COORDINATION_LAYER, GraphRows, UI_LAYER};
use crate::hosted_window::{PIXELS_PER_POINT, settle_area};

const AREA_ID: i64 = 1;
const GRAPH_WORKSPACE: &str = "graph";

pub fn add_editor_parts(rows: &mut GraphRows, parts_on_tree: &BTreeSet<String>) {
    let rect = PointRect::new(0.0, 0.0, 600.0, 400.0);
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT).expect("the interface font reads");
    let mut window = WindowTree::new();

    for (editor_node, kind) in EditorFamily::ALL_CASES.into_iter().flat_map(editor_kinds_of) {
        let Some(shown) = screen_editor_of_kind(kind) else {
            rows.add_edge(UI_LAYER, editor_node.as_str(), "shown-by", "part:none");
            continue;
        };

        let placed = ScreenAreaFrame { id: AREA_ID, editor: shown, rect, meets_window_top: false };
        let mut area = ScreenArea::new(&placed, PIXELS_PER_POINT, GRAPH_WORKSPACE);
        let part_node = format!("part:{}", area.part().name());

        rows.add_edge(UI_LAYER, editor_node.as_str(), "shown-by", part_node.as_str());

        if !parts_on_tree.contains(&part_node) {
            rows.add_edge(UI_LAYER, editor_node.as_str(), "not-sampled", "tree:no-workspace-shows-this-editor");
        }

        settle_area(&mut window, &mut area, &mut atlas);

        if area.part_work().prepared_region_count() > 0 {
            rows.add_edge(COORDINATION_LAYER, part_node.as_str(), "runs-on", format!("worker:{}", area.part().name()));
        }
    }
}

fn editor_kinds_of(family: EditorFamily) -> Vec<(String, EditorKind)> {
    let editor_node = format!("editor:{}", family.id());

    match family {
        EditorFamily::Viewport => vec![(editor_node, EditorKind::Viewport {})],
        EditorFamily::Timeline => vec![(editor_node, EditorKind::Timeline {})],
        EditorFamily::Outliner => {
            vec![(editor_node, EditorKind::Outliner { display: OutlinerDisplay::ALL_CASES[0] })]
        }
        EditorFamily::Properties => vec![(editor_node, EditorKind::Properties { tab: PropertiesTab::ALL_CASES[0] })],
        EditorFamily::Reference => ReferenceMode::ALL_CASES
            .into_iter()
            .map(|mode| (format!("{editor_node}/{}", mode.id()), EditorKind::Reference { mode }))
            .collect(),
        EditorFamily::Other(editor) => {
            vec![(format!("editor:{}/{}", editor.space(), family.id()), EditorKind::Other { editor })]
        }
    }
}
