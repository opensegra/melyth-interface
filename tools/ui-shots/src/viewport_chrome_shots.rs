use std::collections::BTreeMap;

use melyth_interface_draw::draw_list::{DrawItem, DrawList};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_theme::interface_scale::{REFERENCE_DEFAULT_TEXT_POINTS, reference_scale_roots};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::{PopupPlace, PopupRegion};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;

use crate::interface_shot::{HEADER_HEIGHT, InterfaceShot, TIP_HEIGHT, TIP_PADDING_ACROSS, WIDGET_UNIT};
use crate::shot_scene::object_mode_chrome;
use crate::ui_shot_error::UiShotError;

pub const VIEWPORT_HEADER: &str = "viewport-header";
pub const HEADER_TOOLTIP: &str = "header-tooltip";

const VIEWPORT_WIDTH_POINTS: f32 = 1280.0;
const VIEWPORT_HEIGHT_POINTS: f32 = 720.0;
const TOOLTIP_MARGIN_POINTS: f32 = 10.0;
const FULL_WIDTH_TOLERANCE_POINTS: f32 = 0.5;

fn chrome_view() -> RegionView {
    RegionView { width_points: VIEWPORT_WIDTH_POINTS, height_points: VIEWPORT_HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn header_bar_height_points(list: &DrawList, width_points: f32) -> Option<f32> {
    list.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(shape)
            if shape.rect.x == 0.0
                && shape.rect.y == 0.0
                && (shape.rect.width - width_points).abs() <= FULL_WIDTH_TOLERANCE_POINTS =>
        {
            Some(shape.rect.height)
        }
        _ => None,
    })
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn leftmost_header_target_with_a_tooltip(
    region: &ViewportChromeRegion,
    header_height_points: f32,
) -> Option<HitTarget> {
    region
        .targets()
        .iter()
        .filter(|target| target.rect.max_y() <= header_height_points && target.tooltip.is_some())
        .min_by(|first, second| first.rect.x.total_cmp(&second.rect.x).then(first.rect.y.total_cmp(&second.rect.y)))
        .cloned()
}

fn leftmost_text_left_points(list: &DrawList) -> Option<f32> {
    list.items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.baseline_origin.x),
            _ => None,
        })
        .min_by(f32::total_cmp)
}

fn highest_text_top_points(list: &DrawList, ascent_points: f32) -> Option<f32> {
    list.items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.baseline_origin.y - ascent_points),
            _ => None,
        })
        .min_by(f32::total_cmp)
}

pub fn compose_viewport_header_shot(glyphs: &mut GlyphAtlas) -> Result<InterfaceShot, UiShotError> {
    let mut region = ViewportChromeRegion::new();
    let view = chrome_view();

    region.adopt(object_mode_chrome());

    let draw = region.laid_out(&view, glyphs).draw.clone();
    let header_height_points =
        header_bar_height_points(&draw, view.width_points).ok_or(UiShotError::MissingHeaderBar)?;
    let measures = BTreeMap::from([
        (HEADER_HEIGHT, header_height_points),
        (WIDGET_UNIT, reference_scale_roots().widget_unit_points()),
    ]);

    Ok(InterfaceShot {
        name: VIEWPORT_HEADER,
        draw,
        width_points: view.width_points,
        height_points: view.height_points,
        shown_height_points: header_height_points,
        note: format!(
            "ViewportChromeRegion in Object Mode on a mesh, laid out at {}x{} points and cropped to its {header_height_points} point header bar",
            view.width_points, view.height_points
        ),
        measures,
        words: BTreeMap::new(),
    })
}

pub fn compose_header_tooltip_shot(glyphs: &mut GlyphAtlas) -> Result<InterfaceShot, UiShotError> {
    let mut region = ViewportChromeRegion::new();
    let view = chrome_view();

    region.adopt(object_mode_chrome());

    let header_height_points = {
        let laid_out = region.laid_out(&view, glyphs);

        header_bar_height_points(&laid_out.draw, view.width_points).ok_or(UiShotError::MissingHeaderBar)?
    };
    let hovered =
        leftmost_header_target_with_a_tooltip(&region, header_height_points).ok_or(UiShotError::NoHeaderTooltip)?;
    let moved = RegionEvent::PointerMoved { point: centre_of(hovered.rect), modifiers: KeyModifiers::default() };
    let replied = region.respond(&moved).tooltip;
    let said = replied.or_else(|| region.hovered_tooltip().map(str::to_owned));
    let tooltip = said.ok_or(UiShotError::NoHeaderTooltip)?;
    let lines: Vec<String> = tooltip.split('\n').filter(|line| !line.trim().is_empty()).map(str::to_owned).collect();
    let bubble = PopupContent::Report(TextBubbleSpec { lines, icon: None, icon_tint: None, max_width_points: None });
    let place = PopupPlace {
        placement: PopupPlacement::BelowAnchor,
        anchor: hovered.rect,
        anchor_shows_text: false,
        confine: PointRect::new(0.0, 0.0, view.width_points, view.height_points),
        opened_seconds: 0.0,
    };
    let mut opened = PopupRegion::open(bubble, &place, glyphs);
    let bubble_draw = opened.region.laid_out(glyphs).draw.clone();
    let bubble_rect = opened.rect;
    let metrics = glyphs.line_metrics(REFERENCE_DEFAULT_TEXT_POINTS);
    let line_height_points = metrics.ascent_points + metrics.descent_points;
    let padding_across_points = leftmost_text_left_points(&bubble_draw).unwrap_or_default();
    let padding_down_points = highest_text_top_points(&bubble_draw, metrics.ascent_points).unwrap_or_default();
    let measures = BTreeMap::from([
        (TIP_PADDING_ACROSS, padding_across_points / line_height_points),
        (TIP_HEIGHT, (line_height_points + 2.0 * padding_down_points) / line_height_points),
    ]);
    let mut draw = region.laid_out(&view, glyphs).draw.clone();

    for bubble_item in &bubble_draw.items {
        draw.push(bubble_item.moved_by(RegionPoint { x: bubble_rect.x, y: bubble_rect.y }));
    }

    let shown_height_points = (bubble_rect.max_y() + TOOLTIP_MARGIN_POINTS).min(view.height_points);

    Ok(InterfaceShot {
        name: HEADER_TOOLTIP,
        draw,
        width_points: view.width_points,
        height_points: view.height_points,
        shown_height_points,
        note: format!(
            "the tooltip of the header control {}, hovered through ViewportChromeRegion and drawn by the production text bubble. It says: {}. Its padding is measured from the bubble's own draw list, {padding_across_points} points across and {padding_down_points} points down, against a {line_height_points} point line",
            hovered.control_id,
            tooltip.replace('\n', " / ")
        ),
        measures,
        words: BTreeMap::new(),
    })
}
