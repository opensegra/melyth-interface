use std::collections::HashMap;

use crate::app_windows::form_table::{CURVE_GROUND, CURVE_LINE, CURVE_POINTS, CURVE_SELECTED, CURVE_VIEW};
use crate::image_editor_drawing::canvas_controls::{TOOL_SETTINGS_BAR, control_layout};
use crate::image_editor_drawing::image_editor_colours::{TOOL_SETTINGS_BACK, header_edge};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::image_editor_drawing::image_editor_widgets::choice_option;
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::{ChoiceOption, CurvePoints, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_controls::{
    ImageEditorPress, SAMPLE_SIZE, SCULPT_FALLOFF, SCULPT_FALLOFF_CURVE, SCULPT_RELAX_METHOD, SCULPT_SIZE,
    SCULPT_STRENGTH, TOOL_CIRCLE_RADIUS, TOOL_SELECT_MODE,
};
use crate::image_editor::image_editor_shown::{RELAX_METHODS, SCULPT_FALLOFFS};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_forms::{DrawnRows, ImageForm, TOOL_SETTINGS_FORM};
use crate::image_editor::paint_header_layout::paint_header_rows;
use crate::image_editor::tool_column::active_tool_title;
use crate::image_editor::uv_editor_tools::{SELECT_MODES, UvEditorTool, select_mode_icon, select_mode_title};
use crate::layout::header_strip::{HeaderShown, HeaderStrip};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SELECTS_BY_REGION: &str = "form.selects_by_region";
const CIRCLE: &str = "form.circle";
const SCULPTS: &str = "form.sculpts";
const RELAXES: &str = "form.relaxes";
const SAMPLES: &str = "form.samples";
const FRACTION_STEP: f64 = 0.01;
const FRACTION_PRECISION: u8 = 3;
const STRIP_MARGIN_POINTS: f32 = 8.0;
const LABEL_WIDTH_POINTS: f32 = 110.0;
const LARGEST_RADIUS_PIXELS: f64 = 10_000.0;
pub const LARGEST_SCULPT_SIZE: f64 = 10_000.0;
const LARGEST_SAMPLE_SIZE: f64 = 128.0;

pub fn select_mode_options() -> Vec<ChoiceOption> {
    SELECT_MODES
        .into_iter()
        .filter_map(|mode| {
            let identifier = mode.variant_name()?;

            Some(choice_option(identifier, select_mode_title(mode), Some(select_mode_icon(mode))))
        })
        .collect()
}

fn number_control(minimum: f64, maximum: f64, whole: bool) -> PropertyControl {
    let (step, precision) = if whole { (1.0, 0) } else { (FRACTION_STEP, FRACTION_PRECISION) };

    PropertyControl::Number { minimum, maximum, step, precision, unit: None, soft_range: None }
}

fn named_choice(names: &[(&str, &str)]) -> PropertyControl {
    let options = names.iter().map(|(identifier, title)| choice_option(identifier, title, None)).collect();

    PropertyControl::Choice { options, expanded: false }
}

fn sculpt_form(form: ImageForm, snapshot: &ImageEditorSnapshot) -> ImageForm {
    let sculpt = &snapshot.uv_sculpt;
    let curve: Option<&CurvePoints> = sculpt.falloff_curve.first();
    let axes_of = |points: fn(&CurvePoints) -> &Vec<[f32; 2]>| -> ShownValue {
        let axes = curve.map(|curve| points(curve).iter().flat_map(|point| point.map(f64::from)).collect());

        ShownValue::Reals(axes.unwrap_or_default())
    };
    let selected = curve.map(|points| points.selected.clone()).unwrap_or_default();

    form.controlled(SCULPT_SIZE, number_control(1.0, LARGEST_SCULPT_SIZE, true), ShownValue::Real(sculpt.size_pixels))
        .controlled(SCULPT_STRENGTH, number_control(0.0, 1.0, false), ShownValue::Real(sculpt.strength))
        .controlled(SCULPT_FALLOFF, named_choice(&SCULPT_FALLOFFS), ShownValue::Choice(sculpt.falloff.clone()))
        .controlled(SCULPT_RELAX_METHOD, named_choice(&RELAX_METHODS), ShownValue::Choice(sculpt.relax_method.clone()))
        .read(&format!("{SCULPT_FALLOFF_CURVE}{CURVE_POINTS}"), axes_of(|curve| &curve.points))
        .read(&format!("{SCULPT_FALLOFF_CURVE}{CURVE_LINE}"), axes_of(|curve| &curve.line))
        .read(&format!("{SCULPT_FALLOFF_CURVE}{CURVE_GROUND}"), axes_of(|curve| &curve.ground))
        .read(&format!("{SCULPT_FALLOFF_CURVE}{CURVE_SELECTED}"), ShownValue::Flags(selected))
        .read(
            &format!("{SCULPT_FALLOFF_CURVE}{CURVE_VIEW}"),
            ShownValue::Reals(sculpt.falloff_view.map(f64::from).to_vec()),
        )
        .pressed(ImageEditorPress::SculptOptions.into())
}

fn uv_tool_rows(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> DrawnRows {
    let tool = settings.uv_tool;
    let select_modes = PropertyControl::Choice { options: select_mode_options(), expanded: true };
    let select_mode = settings.uv_tool_select_mode.variant_name().unwrap_or_default().to_owned();
    let form = ImageForm::plain()
        .flagged(SELECTS_BY_REGION, tool.selects_by_region())
        .flagged(CIRCLE, tool == UvEditorTool::SelectCircle)
        .flagged(SCULPTS, tool.sculpt_brush().is_some())
        .flagged(RELAXES, tool == UvEditorTool::Relax)
        .controlled(TOOL_SELECT_MODE, select_modes, ShownValue::Choice(select_mode))
        .controlled(
            TOOL_CIRCLE_RADIUS,
            number_control(1.0, LARGEST_RADIUS_PIXELS, true),
            ShownValue::Real(settings.uv_circle_radius_pixels),
        );

    sculpt_form(form, snapshot).drawn(TOOL_SETTINGS_FORM)
}

pub fn active_tool_rows(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> DrawnRows {
    if snapshot.shows_uv_editing() {
        return uv_tool_rows(snapshot, settings);
    }
    if snapshot.is_uv_editor || settings.mode(snapshot.in_texture_paint) != ImageEditorMode::View {
        return DrawnRows::default();
    }

    ImageForm::default()
        .flagged(SAMPLES, true)
        .controlled(
            SAMPLE_SIZE,
            number_control(1.0, LARGEST_SAMPLE_SIZE, true),
            ShownValue::Real(f64::from(settings.sample_size)),
        )
        .drawn(TOOL_SETTINGS_FORM)
}

fn innermost(row: &PanelRow) -> &PanelRow {
    match row {
        PanelRow::Tooltip { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Presented { children, .. } => children.first().map_or(row, innermost),
        _ => row,
    }
}

fn shows_in_header(row: &PanelRow) -> bool {
    match innermost(row) {
        PanelRow::Property { control: PropertyControl::Toggle | PropertyControl::Text, .. } => false,
        PanelRow::Property { .. } => true,
        PanelRow::Row { aligned: true, children } => {
            children.iter().all(|child| matches!(innermost(child), PanelRow::Operator { .. }))
        }
        _ => false,
    }
}

fn tool_setting_bar_rows(drawn: DrawnRows) -> (Vec<PanelRow>, HashMap<String, ShownValue>) {
    let rows = drawn.rows.into_iter().filter(shows_in_header).collect();

    (rows, drawn.values)
}

pub fn lay_out_tool_settings(
    painter: &mut ImageEditorPainter<'_>,
    strip: PointRect,
    snapshot: &ImageEditorSnapshot,
    settings: &ImageAreaSettings,
    shown_strip: (&mut HeaderStrip, &mut KeptHeader),
) {
    if strip.height <= 0.0 || strip.width <= 0.0 {
        return;
    }

    let (scroll, kept) = shown_strip;
    let title = active_tool_title(snapshot, settings).unwrap_or_default();
    let paints = !snapshot.is_uv_editor
        && !snapshot.shows_render()
        && settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Paint;
    let rows = if paints { paint_header_rows(snapshot) } else { active_tool_rows(snapshot, settings) };
    let layout =
        control_layout(TOOL_SETTINGS_BAR, &[("title", title.as_str())], None, RowLook::points(LABEL_WIDTH_POINTS));
    let mut bars: Vec<PanelRow> = layout.panels.first().map(|panel| panel.body.clone()).unwrap_or_default();
    let (shown, values) = tool_setting_bar_rows(rows);

    if let Some(PanelRow::Bar { children }) = bars.first_mut() {
        children.extend(shown);
    }

    kept.hold_rows(bars, values, painter.theme, painter.atlas);

    let hovered = kept.show_states(painter.states);
    let shown =
        HeaderShown { scrolled_points: scroll.offset_points(), hovered: hovered.as_deref(), space: SpaceKind::Image };

    painter.push_flat_box(strip, TOOL_SETTINGS_BACK);
    painter.push_line(
        RegionPoint { x: strip.x, y: strip.max_y() - 0.5 },
        RegionPoint { x: strip.max_x(), y: strip.max_y() - 0.5 },
        1.0,
        header_edge(),
    );

    let laid = lay_out_kept_header(strip, kept, shown, painter.theme, painter.atlas);

    scroll.adopt_measured(laid.content_width_points + 2.0 * STRIP_MARGIN_POINTS, strip.width);
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}
