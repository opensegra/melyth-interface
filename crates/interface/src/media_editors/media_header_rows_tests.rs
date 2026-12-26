use crate::glyph_atlas::GlyphAtlas;
use crate::hit_path::hit_list::{HitList, WidgetId};
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderItem;
use crate::layout::widget_identity::widget_id_of;
use crate::media_editors::clip_canvas_snapshot::{ClipDopesheetCanvas, ClipDopesheetDisplayShown};
use crate::media_editors::media_editor_snapshot::MediaHeaderShown;
use crate::media_editors::media_geometry::HEADER_HEIGHT_POINTS;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::DrawList;

use super::*;

const ARRIVES: &str = "#159";
const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

fn system_atlas() -> GlyphAtlas {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

    GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
}

fn sequencer_snapshot() -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        editor_icon: "SEQUENCE".to_owned(),
        header: MediaHeaderShown {
            arrives: ARRIVES.to_owned(),
            has_a_sequencer_scene: true,
            shows_markers: true,
            snaps: true,
            ..MediaHeaderShown::default()
        },
        ..MediaEditorSnapshot::default()
    }
}

fn previewing_snapshot() -> MediaEditorSnapshot {
    let mut snapshot = sequencer_snapshot();

    if let MediaContent::Sequencer { view, .. } = &mut snapshot.content {
        *view = SequencerViewShown::Preview;
    }

    snapshot
}

fn clip_snapshot(canvas: ClipCanvas) -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        editor_icon: "TRACKER".to_owned(),
        header: MediaHeaderShown {
            arrives: ARRIVES.to_owned(),
            masks_the_clip: canvas.masking,
            clip_view: canvas.view,
            ..MediaHeaderShown::default()
        },
        content: MediaContent::Clip { clip: Some(canvas) },
        ..MediaEditorSnapshot::default()
    }
}

fn operators_of(rows: &[PanelRow]) -> Vec<(PressedOperation, bool)> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, enabled, .. } => vec![(operation.clone(), *enabled)],
            other => operators_of(other.child_rows()),
        })
        .collect()
}

fn control_ids_of(snapshot: &MediaEditorSnapshot, shows_menus: bool) -> Vec<String> {
    operators_of(&header_rows(snapshot, shows_menus)).iter().map(|(operation, _)| operation.control_id()).collect()
}

fn labels_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Label { text, .. } => vec![text.clone()],
            other => labels_of(other.child_rows()),
        })
        .collect()
}

fn choices_of(snapshot: &MediaEditorSnapshot, control_id: &str) -> Vec<OperationChoice> {
    operators_of(&header_rows(snapshot, true))
        .into_iter()
        .find_map(|(operation, _)| match operation {
            PressedOperation::OpenChoices { menu, choices } if menu.id() == control_id => Some(choices),
            _ => None,
        })
        .unwrap_or_default()
}

fn assert_in_order(found: &[String], wanted: &[&str]) {
    let mut rest = found.iter();

    for control_id in wanted {
        assert!(rest.any(|found| found == control_id), "{control_id} is missing or out of order in {found:?}");
    }
}

#[test]
fn the_sequencer_header_draws_the_recorded_rows_in_the_reference_s_order() {
    let found = control_ids_of(&sequencer_snapshot(), true);

    assert_in_order(
        &found,
        &[
            "menu.editor_type",
            "media.header_choices.view_type",
            "menu.SEQUENCER_MT_view",
            "menu.SEQUENCER_MT_select",
            "menu.SEQUENCER_MT_marker",
            "menu.SEQUENCER_MT_add",
            "menu.SEQUENCER_MT_strip",
            "menu.SEQUENCER_MT_image",
            "arriving.#159.New",
            "arriving.#159.Overlap Mode",
            "property.use_snap_sequencer",
            "popover.SEQUENCER_PT_snapping",
            "sequencer.show_overlays_set:true",
            "popover.SEQUENCER_PT_overlay",
        ],
    );
    assert!(!found.iter().any(|control_id| control_id == "media.header_choices.display_mode"), "{found:?}");
}

#[test]
fn the_preview_view_draws_the_recorded_preview_rows_instead_of_the_scene_template() {
    let found = control_ids_of(&previewing_snapshot(), true);

    assert_in_order(
        &found,
        &[
            "arriving.#159.Pivot Point",
            "property.use_snap_sequencer",
            "media.header_choices.display_mode",
            "media.header_choices.preview_channels",
            "arriving.#159.Show Gizmo@GIZMO",
            "popover.SEQUENCER_PT_gizmo_display",
        ],
    );
    assert!(!found.iter().any(|control_id| control_id == "arriving.#159.New"), "{found:?}");
}

#[test]
fn a_scene_with_no_sequence_editor_drops_the_marker_and_add_menus_and_snapping() {
    let snapshot = MediaEditorSnapshot {
        header: MediaHeaderShown { has_a_sequencer_scene: false, ..sequencer_snapshot().header },
        ..sequencer_snapshot()
    };
    let found = control_ids_of(&snapshot, true);

    assert_in_order(&found, &["menu.SEQUENCER_MT_view", "menu.SEQUENCER_MT_select", "menu.SEQUENCER_MT_strip"]);

    for dropped in ["menu.SEQUENCER_MT_marker", "menu.SEQUENCER_MT_add", "property.use_snap_sequencer"] {
        assert!(!found.iter().any(|control_id| control_id == dropped), "{dropped} in {found:?}");
    }
}

#[test]
fn the_view_type_menu_offers_the_three_recorded_view_types() {
    let choices = choices_of(&sequencer_snapshot(), "media.header_choices.view_type");
    let identifiers: Vec<&str> = choices.iter().map(|choice| choice.option.identifier.as_str()).collect();

    assert_eq!(identifiers, ["SEQUENCER", "PREVIEW", "SEQUENCER_PREVIEW"]);
    assert!(matches!(
        choices[1].operation,
        PressedOperation::MediaEditor(MediaEditorOperator::SetViewType { view_type: SequencerViewType::Preview })
    ));
}

#[test]
fn the_clip_header_draws_the_recorded_tracking_rows_and_the_solve_error() {
    let canvas = ClipCanvas { solve_error_pixels: Some(0.5), ..ClipCanvas::default() };
    let snapshot = clip_snapshot(canvas);

    assert_in_order(
        &control_ids_of(&snapshot, true),
        &[
            "menu.editor_type",
            "media.header_choices.clip_mode",
            "media.header_choices.clip_view",
            "menu.CLIP_MT_view",
            "menu.CLIP_MT_select",
            "menu.CLIP_MT_clip",
            "menu.CLIP_MT_track",
            "menu.CLIP_MT_reconstruction",
            "clip.open",
            "arriving.#159.Pivot Point",
            "popover.CLIP_PT_display",
        ],
    );
    assert!(labels_of(&header_rows(&snapshot, true)).contains(&"Solve error: 0.50 px".to_owned()));
}

#[test]
fn the_clip_view_menu_carries_one_typed_operation_per_view() {
    let snapshot = clip_snapshot(ClipCanvas::default());
    let views: Vec<String> = choices_of(&snapshot, "media.header_choices.clip_view")
        .iter()
        .map(|choice| choice.operation.control_id())
        .collect();

    assert_eq!(views, ["clip.view_set:CLIP", "clip.view_set:GRAPH", "clip.view_set:DOPESHEET"]);
}

#[test]
fn the_graph_view_offers_its_five_recorded_display_toggles() {
    let snapshot = clip_snapshot(ClipCanvas { view: ClipEditorView::Graph, ..ClipCanvas::default() });
    let toggles: Vec<(PressedOperation, bool)> = operators_of(&header_rows(&snapshot, true))
        .into_iter()
        .filter(|(operation, _)| operation.control_id().starts_with("clip.graph_display_set:"))
        .collect();

    assert_eq!(toggles.len(), 5);
    assert!(toggles.iter().all(|(_, enabled)| *enabled));
}

#[test]
fn the_dope_sheet_view_offers_its_filters_its_sort_menu_and_the_invert_toggle() {
    let display =
        ClipDopesheetDisplayShown { sort_method: "AVERAGE_ERROR", use_invert_sort: true, ..Default::default() };
    let canvas = ClipCanvas {
        view: ClipEditorView::DopeSheet,
        dopesheet: ClipDopesheetCanvas { display, ..ClipDopesheetCanvas::default() },
        ..ClipCanvas::default()
    };
    let snapshot = clip_snapshot(canvas);
    let found = control_ids_of(&snapshot, true);
    let toggles: Vec<&String> =
        found.iter().filter(|control_id| control_id.starts_with("clip.dopesheet_display_set:")).collect();

    assert_eq!(toggles.len(), 3, "{found:?}");
    assert!(toggles.iter().any(|control_id| control_id.ends_with("use_invert_sort:false")), "{toggles:?}");
    assert_eq!(choices_of(&snapshot, "media.header_choices.sort_method").len(), DOPESHEET_SORT_METHODS.len());
}

#[test]
fn mask_mode_draws_the_recorded_masking_menus_and_no_view_menu() {
    let snapshot = clip_snapshot(ClipCanvas { masking: true, ..ClipCanvas::default() });
    let found = control_ids_of(&snapshot, true);

    assert_in_order(
        &found,
        &["media.header_choices.clip_mode", "menu.CLIP_MT_view", "menu.MASK_MT_select", "menu.MASK_MT_mask"],
    );
    assert!(!found.iter().any(|control_id| control_id == "media.header_choices.clip_view"), "{found:?}");
}

#[test]
fn the_pivot_control_offers_the_four_pivots() {
    let snapshot = clip_snapshot(ClipCanvas { masking: true, ..ClipCanvas::default() });
    let offered = choices_of(&snapshot, "media.header_choices.clip_pivot");

    assert_eq!(offered.len(), 4);
    assert_eq!(
        offered[1].operation,
        PressedOperation::MediaEditor(MediaEditorOperator::SetClipPivot { pivot: "CURSOR" })
    );
}

#[test]
fn the_mask_picker_offers_every_mask_beside_the_new_button() {
    let mut snapshot = clip_snapshot(ClipCanvas { masking: true, ..ClipCanvas::default() });

    snapshot.header.masks = vec![(3, "Sky".to_owned()), (5, "Face".to_owned())];
    snapshot.header.active_mask = Some(5);

    let offered = choices_of(&snapshot, "media.header_choices.mask");

    assert_eq!(offered.len(), 2);
    assert_eq!(offered[0].operation, PressedOperation::MediaEditor(MediaEditorOperator::EditMask { mask: 3 }));
    assert!(control_ids_of(&snapshot, true).iter().any(|control_id| control_id == "mask.new"));
}

#[test]
fn the_mode_menu_switches_between_tracking_and_mask() {
    let modes: Vec<String> = choices_of(&clip_snapshot(ClipCanvas::default()), "media.header_choices.clip_mode")
        .iter()
        .map(|choice| choice.operation.control_id())
        .collect();

    assert_eq!(modes, ["clip.mode_set:TRACKING", "clip.mode_set:MASK"]);
}

#[test]
fn hidden_menus_load_one_collapsed_menu_button() {
    let collapsed = operators_of(&header_rows(&sequencer_snapshot(), false))
        .into_iter()
        .filter(|(operation, _)| matches!(operation, PressedOperation::CollapsedMenus { .. }))
        .count();

    assert_eq!(collapsed, 1);
}

fn laid_once(
    atlas: &mut GlyphAtlas,
    theme: &InterfaceTheme,
    snapshot: &MediaEditorSnapshot,
    kept: &mut KeptHeader,
    hovered: Option<WidgetId>,
) {
    let mut draw = DrawList::default();
    let mut hits = HitList::default();
    let header = PointRect::new(0.0, 0.0, 1200.0, HEADER_HEIGHT_POINTS);
    let mut painter = MediaPainter::new(&mut draw, &mut hits, atlas, theme, hovered, None);
    let mut strip = HeaderStrip::default();

    lay_out_header(&mut painter, header, (snapshot, true), kept, &mut strip);
}

#[test]
fn every_unbuilt_control_stays_disabled_with_its_arrival() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let mut kept = KeptHeader::default();

    laid_once(&mut atlas, &theme, &sequencer_snapshot(), &mut kept, None);

    let unbuilt: Vec<(bool, String)> = kept
        .items()
        .iter()
        .filter_map(|placed| match placed {
            HeaderItem::Menu(control) | HeaderItem::Button(control) | HeaderItem::Toggle { control, .. }
                if control.control_id.starts_with("arriving.") =>
            {
                Some((control.enabled, control.tooltip.clone()))
            }
            _ => None,
        })
        .collect();

    assert!(!unbuilt.is_empty());
    assert!(unbuilt.iter().all(|(enabled, tooltip)| !enabled && tooltip.ends_with("arrives with #159")), "{unbuilt:?}");
}

#[test]
fn the_header_measures_its_labels_once_and_keeps_them_while_its_rows_hold() {
    let mut atlas = system_atlas();
    let theme = default_theme();
    let snapshot = sequencer_snapshot();
    let mut kept = KeptHeader::default();

    laid_once(&mut atlas, &theme, &snapshot, &mut kept, None);

    let measured = kept.measured_widths().as_ptr();
    let held = kept.items().as_ptr();

    laid_once(&mut atlas, &theme, &snapshot, &mut kept, Some(widget_id_of("property.use_snap_sequencer")));

    assert_eq!(kept.measured_widths().as_ptr(), measured, "the header measured its labels again");
    assert_eq!(kept.items().as_ptr(), held, "the header built its items again");
}
