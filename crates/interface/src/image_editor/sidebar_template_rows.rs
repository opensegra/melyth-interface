use crate::app_windows::app_window_snapshot::ListedEntry;
use crate::hit_path::hit_list::TextEditing;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::row_look::RowLook;
use crate::panels::scope_shape::ScopeShape;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::image_editor::generated_pictures::histogram_curves;
use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_controls::{ImageListKind, SLOT_RENAME, UV_VERTEX_X, UV_VERTEX_Y};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_forms::{
    ACTIVE_TOOL_FORM, DrawnRows, ImageForm, LIST_FORM, METADATA_FORM, SCOPE_FORM, UV_VERTEX_FORM,
};
use crate::image_editor::image_view_transform::UV_SPACE_PIXELS;
use crate::image_editor::tool_column::active_tool_title;
use crate::image_editor::tool_settings_layout::active_tool_rows;

pub const LARGEST_UV: f64 = 100_000.0;

const SCOPE_HEIGHT_POINTS: f32 = 100.0;
const SQUARE_SCOPE_HEIGHT_POINTS: f32 = 200.0;
const NO_IMAGE: &str = "form.no_image";
const SCOPE_KEY: &str = "scope";
const SCOPE_HEIGHT: &str = "form.scope_height";
const HAS_MEDIAN: &str = "form.has_median";
const TOOL_TITLE: &str = "form.tool_title";
const RENAME_PATH: &str = "form.rename_path";
const LINES_LIST: &str = "lines";
const FIELDS_LIST: &str = "fields";
const RENAME_DETAIL: &str = "rename";
const RENDERED_ICON: &str = "RENDER_RESULT";
const SLOT_ICON: &str = "IMAGE";
const FILLED_TILE_ICON: &str = "SNAP_FACE";

pub struct SidebarFacts<'facts> {
    pub snapshot: &'facts ImageEditorSnapshot,
    pub settings: &'facts ImageAreaSettings,
    pub waveform: Option<PictureId>,
    pub vectorscope: Option<PictureId>,
    pub slot_rename: Option<&'facts (usize, TextEditing)>,
}

struct ShownLine {
    label: String,
    icon: Option<&'static str>,
    is_active: bool,
    renaming: Option<TextEditing>,
}

pub fn uv_coordinate_scale(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> [f64; 2] {
    if !settings.shows_pixel_coordinates {
        return [1.0, 1.0];
    }

    snapshot.picture.as_ref().map_or([UV_SPACE_PIXELS, UV_SPACE_PIXELS], |picture| {
        [f64::from(picture.width_pixels), f64::from(picture.height_pixels)]
    })
}

pub fn coordinate_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: -LARGEST_UV,
        maximum: LARGEST_UV,
        step: 0.01,
        precision: 3,
        unit: None,
        soft_range: None,
    }
}

fn no_image_rows() -> DrawnRows {
    ImageForm::default().flagged(NO_IMAGE, true).drawn(SCOPE_FORM)
}

pub fn uv_vertex_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    let scale = uv_coordinate_scale(facts.snapshot, facts.settings);
    let median = facts.snapshot.selected_uv_median();
    let shown = median.map_or([0.0, 0.0], |median| [f64::from(median[0]) * scale[0], f64::from(median[1]) * scale[1]]);

    ImageForm::default()
        .flagged(HAS_MEDIAN, median.is_some())
        .controlled(UV_VERTEX_X, coordinate_control(), ShownValue::Real(shown[0]))
        .controlled(UV_VERTEX_Y, coordinate_control(), ShownValue::Real(shown[1]))
        .drawn(UV_VERTEX_FORM)
}

pub fn active_tool_template_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    let title = active_tool_title(facts.snapshot, facts.settings).unwrap_or_default();
    let mut rows = ImageForm::default().texted(TOOL_TITLE, &title).drawn(ACTIVE_TOOL_FORM);

    rows.extend(active_tool_rows(facts.snapshot, facts.settings));

    rows
}

fn list_rows(kind: ImageListKind, lines: Vec<ShownLine>) -> DrawnRows {
    let mut form =
        ImageForm::default().texted(RENAME_PATH, SLOT_RENAME).controlling(SLOT_RENAME, PropertyControl::Text);
    let mut entries = Vec::with_capacity(lines.len());

    for (index, line) in lines.into_iter().enumerate() {
        let id = format!("line.{index}");
        let mut entry =
            ListedEntry { id: id.clone(), label: line.label, detail: String::new(), enabled: true, picture: 0 };

        match line.renaming {
            Some(held) => {
                form = form.shown(SLOT_RENAME, ShownValue::Text(held.text.clone())).edited(held);
                entry.detail = RENAME_DETAIL.to_owned();
            }
            None => {
                let look = RowLook::PLAIN.flat().text_left().pressed(line.is_active);

                form = form
                    .keyed(&id, PressedOperation::ImagePress(kind.press_of(index as u64)))
                    .looking(&format!("{id}.look"), look)
                    .texted(&format!("{id}.icon"), line.icon.unwrap_or_default());
            }
        }

        entries.push(entry);
    }

    form.listed(LINES_LIST, entries).drawn(LIST_FORM)
}

pub fn render_slot_list(facts: &SidebarFacts<'_>) -> DrawnRows {
    let slots = &facts.snapshot.render_slots;
    let lines = slots
        .slots
        .iter()
        .enumerate()
        .map(|(index, slot)| ShownLine {
            label: slot.name.clone(),
            icon: Some(if slot.is_rendered { RENDERED_ICON } else { SLOT_ICON }),
            is_active: index == slots.active,
            renaming: facts.slot_rename.filter(|(renamed, _)| *renamed == index).map(|(_, editing)| editing.clone()),
        })
        .collect();

    list_rows(ImageListKind::RenderSlots, lines)
}

pub fn tile_list(facts: &SidebarFacts<'_>) -> DrawnRows {
    let Some(details) = facts.snapshot.details.as_ref() else { return DrawnRows::default() };

    let lines = details
        .tiles
        .iter()
        .enumerate()
        .map(|(index, tile)| ShownLine {
            label: tile.shown_label(),
            icon: tile.is_filled.then_some(FILLED_TILE_ICON),
            is_active: index == details.active_tile,
            renaming: None,
        })
        .collect();

    list_rows(ImageListKind::Tiles, lines)
}

pub fn mask_layer_list(facts: &SidebarFacts<'_>) -> DrawnRows {
    let mask = &facts.snapshot.mask;
    let lines = mask
        .layers
        .iter()
        .enumerate()
        .map(|(index, layer)| ShownLine {
            label: layer.name.clone(),
            icon: None,
            is_active: mask.active_layer == Some(index),
            renaming: None,
        })
        .collect();

    list_rows(ImageListKind::MaskLayers, lines)
}

pub fn metadata_rows(facts: &SidebarFacts<'_>) -> Option<DrawnRows> {
    if !facts.snapshot.shows_render_result() {
        return None;
    }

    let fields = facts.snapshot.render_slots.metadata.fields();
    let entries = fields
        .into_iter()
        .map(|(name, text)| ListedEntry {
            id: name.to_owned(),
            label: name.to_owned(),
            detail: text.to_owned(),
            enabled: true,
            picture: 0,
        })
        .collect();

    Some(ImageForm::default().listed(FIELDS_LIST, entries).drawn(METADATA_FORM))
}

fn scope_rows(shape: ScopeShape) -> DrawnRows {
    let height_points = match shape {
        ScopeShape::Picture { square: true, .. } => SQUARE_SCOPE_HEIGHT_POINTS,
        _ => SCOPE_HEIGHT_POINTS,
    };

    ImageForm::default().texted(SCOPE_HEIGHT, &height_points.to_string()).scoped(SCOPE_KEY, shape).drawn(SCOPE_FORM)
}

pub fn histogram_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    let settings = facts.settings;
    let scopes = facts.snapshot.scopes.as_ref().filter(|_| facts.snapshot.picture.is_some());

    scopes.map_or_else(no_image_rows, |scopes| {
        scope_rows(ScopeShape::Curves {
            curves: histogram_curves(&scopes.histogram, settings.histogram_mode),
            filled: !settings.shows_histogram_line,
        })
    })
}

pub fn sample_line_histogram_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    let settings = facts.settings;
    let Some(histogram) = facts.snapshot.sample_line_histogram.as_ref() else { return DrawnRows::default() };

    scope_rows(ScopeShape::Curves {
        curves: histogram_curves(histogram, settings.sample_line_mode),
        filled: !settings.shows_sample_line_line,
    })
}

fn scope_picture_rows(facts: &SidebarFacts<'_>, picture: Option<PictureId>, square: bool) -> DrawnRows {
    let scopes = facts.snapshot.scopes.as_ref().filter(|_| facts.snapshot.picture.is_some());

    match (scopes, picture) {
        (Some(_), Some(picture)) => scope_rows(ScopeShape::Picture { picture: picture.0, square }),
        _ => no_image_rows(),
    }
}

pub fn waveform_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    scope_picture_rows(facts, facts.waveform, false)
}

pub fn vectorscope_rows(facts: &SidebarFacts<'_>) -> DrawnRows {
    scope_picture_rows(facts, facts.vectorscope, true)
}
