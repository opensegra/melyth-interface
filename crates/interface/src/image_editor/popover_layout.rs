use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

use crate::image_editor_drawing::embedded_layout::{
    EmbeddedRegion, EmbeddedRows, lay_out_embedded, lay_out_embedded_region, push_laid_out,
};
use crate::image_editor_drawing::image_editor_colours::{popover_back, popover_outline};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::image_editor_drawing::image_editor_widgets::choice_option;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::panels::header_bars::{BarValues, bound_popover_panels};
use crate::panels::panel_state_context::PanelStateContext;
use crate::region::tab_layout::region_layout_of;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_controls::{
    ImageEditorPress, NEW_IMAGE_ALPHA, NEW_IMAGE_COLOUR, NEW_IMAGE_FLOAT, NEW_IMAGE_HEIGHT, NEW_IMAGE_KIND,
    NEW_IMAGE_NAME, NEW_IMAGE_TILED, NEW_IMAGE_WIDTH, RESIZE_HEIGHT, RESIZE_WIDTH, SCULPT_ALL_ISLANDS,
    SCULPT_LOCK_BORDERS,
};
use crate::image_editor::image_editor_shown::GeneratedKindShown;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_forms::{DrawnRows, ImageForm, NEW_IMAGE_FORM, RESIZE_IMAGE_FORM, SCULPT_OPTIONS_FORM};
use crate::image_editor::popover_bindings::popover_bindings;

const POPOVER_ROWS_KEY: &str = "image_editor.popover";
const DIALOG_WIDTH_POINTS: f32 = 320.0;
const DECLARED_WIDTH_UNITS: [(&str, f32); 3] =
    [("IMAGE_PT_gizmo_display", 8.0), ("IMAGE_PT_overlay", 14.0), ("IMAGE_PT_proportional_edit", 8.0)];
const POPOVER_PADDING_POINTS: f32 = 8.0;
const POPOVER_GAP_POINTS: f32 = 4.0;
const POPOVER_RADIUS_POINTS: f32 = 6.0;
const LARGEST_IMAGE_SIDE: f64 = 65536.0;

#[derive(Clone, Debug, PartialEq)]
pub struct NewImageDraft {
    pub name: String,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub kind: GeneratedKindShown,
    pub colour: [f32; 4],
    pub has_alpha: bool,
    pub is_float: bool,
    pub is_tiled: bool,
}

impl Default for NewImageDraft {
    fn default() -> Self {
        Self {
            name: "Untitled".to_owned(),
            width_pixels: 1024,
            height_pixels: 1024,
            kind: GeneratedKindShown::Blank,
            colour: [0.0, 0.0, 0.0, 1.0],
            has_alpha: true,
            is_float: false,
            is_tiled: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopoverKind {
    Overlays,
    Gizmos,
    Snapping,
    Proportional,
    SculptOptions,
    NewImage(NewImageDraft),
    ResizeImage { image: u64, size_pixels: [u32; 2] },
}

impl PopoverKind {
    pub fn is_dialog(&self) -> bool {
        matches!(self, Self::NewImage(_) | Self::ResizeImage { .. })
    }

    pub fn panel_id(&self) -> Option<&'static str> {
        match self {
            Self::Overlays => Some("IMAGE_PT_overlay"),
            Self::Gizmos => Some("IMAGE_PT_gizmo_display"),
            Self::Snapping => Some("IMAGE_PT_snapping"),
            Self::Proportional => Some("IMAGE_PT_proportional_edit"),
            Self::SculptOptions => Some("IMAGE_PT_uv_sculpt_options"),
            Self::NewImage(_) | Self::ResizeImage { .. } => None,
        }
    }

    pub fn width_units(&self) -> Option<f32> {
        static WIDTHS: LazyLock<HashMap<&'static str, f32>> =
            LazyLock::new(|| DECLARED_WIDTH_UNITS.iter().copied().collect());

        let panel_id = self.panel_id()?;

        Some(WIDTHS.get(panel_id).copied().unwrap_or_else(|| reference_scale_roots().default_popover_width_units()))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenPopover {
    pub kind: PopoverKind,
    pub anchor: PointRect,
}

pub struct PopoverInputs<'inputs> {
    pub snapshot: &'inputs ImageEditorSnapshot,
    pub settings: &'inputs ImageAreaSettings,
    pub closed_panels: &'inputs BTreeSet<String>,
}

fn size_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: 1.0,
        maximum: LARGEST_IMAGE_SIDE,
        step: 1.0,
        precision: 0,
        unit: None,
        soft_range: None,
    }
}

fn dialog_form() -> ImageForm {
    ImageForm::plain().pressed(ImageEditorPress::DialogCancel.into()).pressed(ImageEditorPress::DialogConfirm.into())
}

fn new_image_rows(draft: &NewImageDraft) -> DrawnRows {
    let kinds =
        GeneratedKindShown::ALL.iter().map(|kind| choice_option(kind.identifier(), kind.title(), None)).collect();
    let kind_control = PropertyControl::Choice { options: kinds, expanded: false };
    let colour = ShownValue::Reals(draft.colour.map(f64::from).to_vec());

    dialog_form()
        .shown(NEW_IMAGE_NAME, ShownValue::Text(draft.name.clone()))
        .controlled(NEW_IMAGE_WIDTH, size_control(), ShownValue::Real(f64::from(draft.width_pixels)))
        .controlled(NEW_IMAGE_HEIGHT, size_control(), ShownValue::Real(f64::from(draft.height_pixels)))
        .controlled(NEW_IMAGE_KIND, kind_control, ShownValue::Choice(draft.kind.identifier().to_owned()))
        .shown(NEW_IMAGE_COLOUR, colour)
        .shown(NEW_IMAGE_ALPHA, ShownValue::Flag(draft.has_alpha))
        .shown(NEW_IMAGE_FLOAT, ShownValue::Flag(draft.is_float))
        .shown(NEW_IMAGE_TILED, ShownValue::Flag(draft.is_tiled))
        .drawn(NEW_IMAGE_FORM)
}

fn resize_rows(size_pixels: [u32; 2]) -> DrawnRows {
    dialog_form()
        .controlled(RESIZE_WIDTH, size_control(), ShownValue::Real(f64::from(size_pixels[0])))
        .controlled(RESIZE_HEIGHT, size_control(), ShownValue::Real(f64::from(size_pixels[1])))
        .drawn(RESIZE_IMAGE_FORM)
}

fn sculpt_option_rows(inputs: &PopoverInputs<'_>) -> DrawnRows {
    let sculpt = &inputs.snapshot.uv_sculpt;

    ImageForm::default()
        .shown(SCULPT_LOCK_BORDERS, ShownValue::Flag(sculpt.locks_borders))
        .shown(SCULPT_ALL_ISLANDS, ShownValue::Flag(sculpt.sculpts_all_islands))
        .drawn(SCULPT_OPTIONS_FORM)
}

fn recorded_panel(kind: &PopoverKind) -> Option<&'static str> {
    match kind {
        PopoverKind::Overlays | PopoverKind::Gizmos | PopoverKind::Snapping | PopoverKind::Proportional => {
            kind.panel_id()
        }
        PopoverKind::SculptOptions | PopoverKind::NewImage(_) | PopoverKind::ResizeImage { .. } => None,
    }
}

fn form_rows(kind: &PopoverKind, inputs: &PopoverInputs<'_>) -> DrawnRows {
    match kind {
        PopoverKind::NewImage(draft) => new_image_rows(draft),
        PopoverKind::ResizeImage { size_pixels, .. } => resize_rows(*size_pixels),
        PopoverKind::SculptOptions => sculpt_option_rows(inputs),
        PopoverKind::Overlays | PopoverKind::Gizmos | PopoverKind::Snapping | PopoverKind::Proportional => {
            DrawnRows::default()
        }
    }
}

fn lay_out_recorded(
    painter: &mut ImageEditorPainter<'_>,
    panel_id: &str,
    inputs: &PopoverInputs<'_>,
    size_points: [f32; 2],
) -> LaidOutRegion {
    let bindings = popover_bindings(inputs.snapshot, inputs.settings);
    let states = PanelStateContext::default();
    let data_blocks = HashMap::new();
    let bar = BarValues {
        editor_icon: "",
        read: &bindings.reads,
        states: &states,
        fields: &bindings.fields,
        operations: &bindings.operations,
        data_blocks: &data_blocks,
    };
    let definitions = bound_popover_panels(panel_id, &bar);
    let opened = definitions
        .iter()
        .map(|definition| (definition.id.clone(), !inputs.closed_panels.contains(&definition.id)))
        .collect();
    let mut values = bindings.values;

    values.extend(bindings.reads);

    let layout = region_layout_of(&definitions, &opened, &HashMap::new(), &values, &states);
    let region = EmbeddedRegion { layout: &layout, values: &values, states: painter.states };

    lay_out_embedded_region(painter, POPOVER_ROWS_KEY, region, size_points[0], size_points[1])
}

fn lay_out_form(
    painter: &mut ImageEditorPainter<'_>,
    kind: &PopoverKind,
    inputs: &PopoverInputs<'_>,
    size_points: [f32; 2],
) -> LaidOutRegion {
    let drawn = form_rows(kind, inputs);
    let rows = EmbeddedRows { nodes: drawn.rows, values: drawn.values, states: painter.states };

    lay_out_embedded(painter, POPOVER_ROWS_KEY, rows, size_points[0], size_points[1])
}

pub fn popover_width_points(open: &OpenPopover, theme: &InterfaceTheme) -> f32 {
    match open.kind.width_units() {
        Some(units) => reference_scale_roots().popover_width_points(units, theme.text_size_points),
        None => DIALOG_WIDTH_POINTS,
    }
}

pub fn popover_rect(open: &OpenPopover, width: f32, content_height_points: f32, bounds: PointRect) -> PointRect {
    let height = content_height_points + 2.0 * POPOVER_PADDING_POINTS;

    if open.kind.is_dialog() {
        let x = bounds.x + 0.5 * (bounds.width - width);
        let y = bounds.y + 0.5 * (bounds.height - height);

        return PointRect::new(x.max(bounds.x), y.max(bounds.y), width, height);
    }

    let x = (open.anchor.max_x() - width).clamp(bounds.x, (bounds.max_x() - width).max(bounds.x));
    let y = open.anchor.max_y() + POPOVER_GAP_POINTS;

    PointRect::new(x, y, width, height)
}

pub fn lay_out_popover(
    painter: &mut ImageEditorPainter<'_>,
    open: &OpenPopover,
    inputs: &PopoverInputs<'_>,
    bounds: PointRect,
) -> PointRect {
    let width = popover_width_points(open, painter.theme);
    let inner_size = [width - 2.0 * POPOVER_PADDING_POINTS, bounds.height - 2.0 * POPOVER_PADDING_POINTS];
    let laid = match recorded_panel(&open.kind) {
        Some(panel_id) => lay_out_recorded(painter, panel_id, inputs, inner_size),
        None => lay_out_form(painter, &open.kind, inputs, inner_size),
    };
    let rect = popover_rect(open, width, laid.content_height_points, bounds);

    painter.push_round_box(RoundBox {
        rect,
        radius_points: POPOVER_RADIUS_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: popover_back(),
        fill_bottom: popover_back(),
        outline: popover_outline(),
        emboss: None,
    });
    painter.push_clip(rect);
    push_laid_out(painter, &laid, rect.inset(POPOVER_PADDING_POINTS));
    painter.pop_clip();

    rect
}
