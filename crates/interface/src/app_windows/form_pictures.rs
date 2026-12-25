use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::widget_identity::widget_id_of;
use crate::operations::row_operation::AppWindowOperation;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::names::name_words::words_after;
use melyth_interface_draw::draw_list::{DrawItem, PictureId, PictureMark};
use melyth_interface_draw::point_rect::PointRect;

pub const PICTURE_ICON_PREFIX: &str = "picture:";
pub const PICTURE_ROW_POINTS: f32 = 20.0;
const UNTINTED: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

struct PictureRequest {
    picture: PictureId,
    width_points: f32,
    height_points: f32,
    operator_id: String,
}

fn picture_request_of(icon: &str) -> Option<PictureRequest> {
    let mut parts = words_after(icon, &["picture"], ':')?.splitn(4, ':');
    let picture = PictureId(parts.next()?.parse().ok()?);
    let width_points = parts.next()?.parse().ok()?;
    let height_points = parts.next()?.parse().ok()?;
    let operator_id = parts.next().unwrap_or_default().to_owned();

    Some(PictureRequest { picture, width_points, height_points, operator_id })
}

fn picture_rect(marker_rect: PointRect, request: &PictureRequest, region_width_points: f32) -> PointRect {
    let centre_x = marker_rect.x + marker_rect.width * 0.5;
    let row_top = marker_rect.y + marker_rect.height * 0.5 - PICTURE_ROW_POINTS * 0.5;
    let room = (2.0 * centre_x.min(region_width_points - centre_x)).max(1.0);
    let scale = (room / request.width_points).min(1.0);
    let width = request.width_points * scale;
    let height = request.height_points * scale;

    PointRect::new(centre_x - width * 0.5, row_top, width, height)
}

pub const PICTURE_CONTROL_PREFIX: &str = "picture.";

pub fn place_pictures(laid: &mut LaidOutRegion, region_width_points: f32, tooltip_of: &dyn Fn(&str) -> Option<String>) {
    for draw_item in &mut laid.draw.items {
        let DrawItem::Icon(mark) = draw_item else { continue };
        let Some(request) = picture_request_of(&mark.icon) else { continue };

        let rect = picture_rect(mark.rect, &request, region_width_points);
        let pressed = AppWindowOperation::named(&request.operator_id).map(PressedOperation::AppWindow);
        let control_id = match &pressed {
            Some(operation) => operation.control_id(),
            None => format!("{PICTURE_CONTROL_PREFIX}{}", request.picture.0),
        };
        let tooltip = tooltip_of(&control_id);

        if pressed.is_some() || tooltip.is_some() {
            let action = match pressed {
                Some(operation) => HitAction::RunOperator { operation },
                None => HitAction::Scroll,
            };
            laid.hits.targets.push(HitTarget {
                rect,
                widget: widget_id_of(&control_id),
                kind: WidgetKind::Button,
                control_id,
                tooltip,
                action,
                enabled: true,
                ..HitTarget::default()
            });
        }

        *draw_item = DrawItem::Picture(PictureMark { rect, picture: request.picture, tint: UNTINTED });
    }
}

pub fn shown_pictures(laid: &LaidOutRegion) -> Vec<PictureId> {
    laid.draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.picture),
            _ => None,
        })
        .collect()
}
