use std::collections::BTreeMap;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetKind;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;

use crate::interface_shot::{
    BLOCK_WIDTH, CHOICE_OPTIONS, InterfaceShot, OPENED_SURFACE, PANEL_TITLE, TOGGLE_CONTROLS, controls_of_kind,
};
use crate::shot_scene::object_mode_chrome;

pub const TRANSFORM_ORIENTATIONS: &str = "transform-orientations";
pub const TRANSFORM_PIVOT_POINT: &str = "transform-pivot-point";
pub const OBJECT_TYPES_VISIBILITY: &str = "object-types-visibility";

const MELYTH_OPENS: &str = "a popover panel";

pub fn popover_of_name(name: &str) -> Option<ViewportPopup> {
    match name {
        TRANSFORM_ORIENTATIONS => Some(ViewportPopup::TransformOrientations),
        TRANSFORM_PIVOT_POINT => Some(ViewportPopup::PivotPoint),
        OBJECT_TYPES_VISIBILITY => Some(ViewportPopup::ObjectTypes),
        _ => None,
    }
}

pub fn compose_popover_shot(name: &'static str, popup: ViewportPopup, glyphs: &mut GlyphAtlas) -> InterfaceShot {
    let mut region = ViewportPopoverRegion::new(popup);

    region.adopt(object_mode_chrome());

    let (width_points, height_points) = region.preferred_size(glyphs);
    let block_width_points = region.width_points();
    let view = RegionView { width_points, height_points, scroll_y_points: 0.0 };
    let laid_out = region.laid_out(&view, glyphs);
    let draw = laid_out.draw.clone();
    let measures = BTreeMap::from([
        (BLOCK_WIDTH, block_width_points),
        (CHOICE_OPTIONS, controls_of_kind(&laid_out.hits, WidgetKind::ChoiceOption)),
        (TOGGLE_CONTROLS, controls_of_kind(&laid_out.hits, WidgetKind::Toggle)),
    ]);
    let words = BTreeMap::from([(PANEL_TITLE, popup.title().to_owned()), (OPENED_SURFACE, MELYTH_OPENS.to_owned())]);

    InterfaceShot {
        name,
        draw,
        width_points,
        height_points,
        shown_height_points: height_points,
        note: format!(
            "the {} popup from ViewportPopoverRegion at its own preferred {width_points}x{height_points} points, around a {block_width_points} point block",
            popup.title()
        ),
        measures,
        words,
    }
}
