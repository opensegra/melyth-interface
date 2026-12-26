use crate::hit_path::hit_list::{HitTarget, WidgetKind, WidgetStates};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderShown};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::PointRect;

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_header_rows::KeptChromeHeader;
use crate::viewport_chrome::header_layout::shown_states;
use crate::viewport_chrome::tool_settings_items::tool_settings_header_of;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

pub const TOOL_SETTINGS_HEIGHT_POINTS: f32 = 26.0;

pub struct ToolSettingsBand<'band> {
    pub snapshot: &'band ViewportChromeSnapshot,
    pub snapshot_generation: u64,
    pub top: f32,
    pub width_points: f32,
    pub field_states: WidgetStates,
}

pub struct ToolSettingsStrip {
    pub bottom: f32,
    pub field_targets: Vec<HitTarget>,
}

fn shown_field_states(canvas: &ChromeCanvas<'_>, fields: &WidgetStates) -> WidgetStates {
    let chrome = shown_states(canvas);

    WidgetStates {
        hovered: fields.dragging.or(fields.hovered).or(chrome.hovered),
        pressed: fields.pressed.or(chrome.pressed),
        dragging: fields.dragging,
        landing: None,
        editing: fields.editing.clone(),
    }
}

fn edits_in_place(kind: WidgetKind) -> bool {
    matches!(kind, WidgetKind::Number | WidgetKind::Slider)
}

const HEADER_SEPARATOR_POINTS: f32 = 1.0;
const HEADER_SEPARATOR: Rgba = Rgba::new(0.08, 0.08, 0.08, 1.0);

pub fn lay_out_tool_settings(
    canvas: &mut ChromeCanvas<'_>,
    kept: &mut KeptChromeHeader,
    band: &ToolSettingsBand<'_>,
    strip: &mut HeaderStrip,
) -> ToolSettingsStrip {
    let bar = PointRect::new(0.0, band.top, band.width_points, TOOL_SETTINGS_HEIGHT_POINTS);

    if band.width_points <= 0.0 {
        return ToolSettingsStrip { bottom: bar.max_y(), field_targets: Vec::new() };
    }

    let snapshot = band.snapshot;

    kept.hold_for(band.snapshot_generation, || tool_settings_header_of(snapshot), canvas.theme, canvas.atlas);

    let states = shown_field_states(canvas, &band.field_states);
    let hovered = kept.show_states(&states);
    let shown =
        HeaderShown { scrolled_points: strip.offset_points(), hovered: hovered.as_deref(), space: SpaceKind::View3d };
    let laid = kept.laid_out(bar, shown, canvas.theme, canvas.atlas);
    let mut field_targets = Vec::new();

    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, band.width_points);

    canvas.draw.items.extend(laid.draw.items);
    canvas.push_fill(
        PointRect::new(0.0, band.top, band.width_points, HEADER_SEPARATOR_POINTS),
        0.0,
        RoundedCorners::NONE,
        HEADER_SEPARATOR,
    );

    for target in laid.targets {
        if edits_in_place(target.kind) {
            field_targets.push(target);

            continue;
        }

        canvas.hits.targets.push(target);
    }

    ToolSettingsStrip { bottom: bar.max_y(), field_targets }
}
