use std::collections::HashMap;

use melyth_action_values::rigging::animation_area::animation_area_settings::GraphPivot;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_geometry::pie_menu::PieDirection;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::melyth_animation_editors_engine::{animation_editor_of, serde_name_of};
use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::file_browser_region::FileBrowserRegion;
use crate::data_browsers::file_browser_snapshot::BrowserDisplayMode;
use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::layout::region_frame::{RegionAlignment, RegionType};
use crate::media_editors::media_area_settings::{CLIP_PIVOTS, MediaAreaSettings};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::operations::menu_setting::{MenuSetting, MenuSettingTarget};
use crate::panels::recorded_tables::recorded_menu;
use crate::popup::menu_accelerator_keys::assigned_accelerators;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::pie_menu_spec::{PieAccelerator, PieEntry, PieMenuSpec};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::preferences_editor::preferences_values::preference_value;
use crate::region::live_property_reading::live_property_of;
use crate::region::melyth_region_content::viewport_mode_of;
use crate::screen::area_family::AreaFamily;
use crate::screen::melyth_screen_menus::rows_of_recorded_menu;
use crate::screen::menu_setting_rows::MenuSettingSite;
use crate::viewport_chrome::popover_transform::ORIENTATION_PATH;
use crate::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;

const PIE_SUFFIX: &str = "_pie";
const GAP_KEY: &str = "pie.gap";
const PROPERTY_PREFIX: &str = "property.";
const TOOL_SETTINGS_PREFIX: &str = "tool_settings.";
const MODE_PREFIX: &str = "object.mode_set";
const VIEW_AXIS_PREFIX: &str = "view3d.view_axis";
const SHADING_PATH: &str = "view.shading.type";
const CANVAS_PIVOT_PATH: &str = "scene.tool_settings.transform_pivot_point";
const STROKE_THICKNESS_KEY: &str = "property.use_scale_thickness";
const ONLY_LOCATIONS_KEY: &str = "property.use_transform_pivot_point_align";
const SEQUENCER_PIVOT_ARRIVES: &str = "#3149";
const CHECKED_ICON: &str = "CHECKBOX_HLT";
const UNCHECKED_ICON: &str = "CHECKBOX_DEHLT";
const TRACK_ROWS_START: usize = 4;
const PIE_SLOTS: usize = 8;
const AXIS_SLOTS: usize = 4;

const DEFAULT_ANIMATION_HUNDREDTHS: f64 = 6.0;
const DEFAULT_TAP_HUNDREDTHS: f64 = 20.0;
const DEFAULT_RADIUS_POINTS: f64 = 100.0;
const DEFAULT_THRESHOLD_POINTS: f64 = 12.0;

const CANVAS_PIVOTS: [(&str, &str, &str); 4] = [
    ("BOUNDING_BOX_CENTER", "Bounding Box Center", "PIVOT_BOUNDBOX"),
    ("CURSOR", "2D Cursor", "PIVOT_CURSOR"),
    ("INDIVIDUAL_ORIGINS", "Individual Origins", "PIVOT_INDIVIDUAL"),
    ("MEDIAN_POINT", "Median Point", "PIVOT_MEDIAN"),
];

const TOGGLED_REGIONS: [(RegionType, &str); 6] = [
    (RegionType::Tools, "Tools"),
    (RegionType::Ui, "Sidebar"),
    (RegionType::Header, "Header"),
    (RegionType::Footer, "Footer"),
    (RegionType::AssetShelf, "Asset Shelf"),
    (RegionType::Channels, "Channels"),
];

const OVERFLOW_SLOTS: [[usize; 3]; AXIS_SLOTS] = [[4, 6, 1], [5, 7, 0], [6, 7, 3], [4, 5, 2]];

const MODE_ICONS: [(&str, ViewportMode); 8] = [
    ("", ViewportMode::Object),
    (".edit", ViewportMode::Edit),
    (".sculpt", ViewportMode::Sculpt),
    (".vertex_paint", ViewportMode::VertexPaint),
    (".weight_paint", ViewportMode::WeightPaint),
    (".texture_paint", ViewportMode::TexturePaint),
    (".pose", ViewportMode::Pose),
    (".sculpt_curves", ViewportMode::SculptCurves),
];

const VIEW_AXIS_ICONS: [(&str, &str); 4] =
    [("", "TRIA_LEFT"), (".right", "TRIA_RIGHT"), (".bottom", "TRIA_DOWN"), (".top", "TRIA_UP")];

pub fn is_pie_menu(menu: &str) -> bool {
    menu.ends_with(PIE_SUFFIX)
}

fn gap() -> MenuRow {
    MenuRow { key: GAP_KEY.to_owned(), enabled: false, ..MenuRow::default() }
}

fn is_gap(row: &MenuRow) -> bool {
    row.key == GAP_KEY
}

fn slots_of(rows: Vec<MenuRow>) -> Vec<MenuRow> {
    let mut slots: Vec<MenuRow> = Vec::with_capacity(rows.len());

    for row in rows {
        if row.starts_group && !slots.is_empty() {
            slots.push(gap());
        }

        slots.push(MenuRow { starts_group: false, ..row });
    }

    slots
}

fn placed_rows(rows: &[MenuRow], keys: &[Option<&str>]) -> Vec<MenuRow> {
    keys.iter()
        .map(|key| key.and_then(|key| rows.iter().find(|row| row.key == key).cloned()).unwrap_or_else(gap))
        .map(|row| MenuRow { starts_group: false, ..row })
        .collect()
}

fn canvas_view_slots(rows: &[MenuRow], edits: bool) -> Vec<MenuRow> {
    placed_rows(
        rows,
        &[
            Some("image.view_all"),
            edits.then_some("image.view_selected"),
            edits.then_some("image.view_center_cursor"),
            Some("image.view_zoom_ratio.ratio_1"),
            Some("image.view_all.fit_view"),
        ],
    )
}

fn clip_view_slots(rows: &[MenuRow], mode: ClipEditorMode, view: ClipEditorViewType) -> Option<Vec<MenuRow>> {
    let centres_cursor = mode == ClipEditorMode::Mask;

    match view {
        ClipEditorViewType::Clip => Some(placed_rows(
            rows,
            &[
                Some("clip.view_all"),
                Some("clip.view_selected"),
                centres_cursor.then_some("clip.view_center_cursor"),
                None,
                Some("clip.view_all.fit_view"),
            ],
        )),
        ClipEditorViewType::Graph => {
            Some(placed_rows(rows, &[Some("clip.graph_view_all"), None, Some("clip.graph_center_current_frame")]))
        }
        ClipEditorViewType::DopeSheet => None,
    }
}

fn arriving_pivots(arrives: &str) -> Vec<MenuRow> {
    CANVAS_PIVOTS
        .into_iter()
        .map(|(word, label, icon)| MenuRow {
            key: format!("{PROPERTY_PREFIX}pivot_point.{word}"),
            label: label.to_owned(),
            icon: Some(icon.to_owned()),
            enabled: false,
            arrives: Some(arrives.to_owned()),
            ..MenuRow::default()
        })
        .collect()
}

fn alignment_slot(alignment: RegionAlignment) -> Option<usize> {
    match alignment {
        RegionAlignment::Left => Some(0),
        RegionAlignment::Right => Some(1),
        RegionAlignment::Bottom => Some(2),
        RegionAlignment::Top => Some(3),
        RegionAlignment::Float | RegionAlignment::None => None,
    }
}

fn region_slots(shown: &[(RegionType, usize)]) -> [Option<RegionType>; PIE_SLOTS] {
    let mut slots = [None; PIE_SLOTS];
    let mut waiting: Vec<(RegionType, usize)> = Vec::new();

    for (region, slot) in shown.iter().copied() {
        match slots[slot] {
            None => slots[slot] = Some(region),
            Some(_) => waiting.push((region, slot)),
        }
    }

    waiting.sort_by_key(|(_, slot)| *slot);

    for (region, slot) in waiting {
        let free = OVERFLOW_SLOTS[slot].into_iter().chain(AXIS_SLOTS..PIE_SLOTS).find(|other| slots[*other].is_none());

        if let Some(free) = free {
            slots[free] = Some(region);
        }
    }

    slots
}

fn region_row(region: Option<RegionType>) -> MenuRow {
    let titled = region.and_then(|region| TOGGLED_REGIONS.into_iter().find(|(toggled, _)| *toggled == region));
    let Some((region, title)) = titled else { return gap() };
    let Some(flag) = region.show_flag() else { return gap() };

    MenuRow { key: format!("{PROPERTY_PREFIX}{}", flag.name()), label: title.to_owned(), ..MenuRow::default() }
}

fn shading_icon(word: &str) -> String {
    match word {
        "WIREFRAME" => "SHADING_WIRE".to_owned(),
        "MATERIAL" => "SHADING_TEXTURE".to_owned(),
        _ => format!("SHADING_{word}"),
    }
}

fn operation_icon(key: &str) -> Option<String> {
    if let Some(mode) = key.strip_prefix(MODE_PREFIX) {
        return MODE_ICONS.into_iter().find(|(word, _)| *word == mode).map(|(_, mode)| mode.icon().to_owned());
    }

    let axis = key.strip_prefix(VIEW_AXIS_PREFIX)?;

    VIEW_AXIS_ICONS.into_iter().find(|(word, _)| *word == axis).map(|(_, icon)| icon.to_owned())
}

impl MenuSettingSite<'_> {
    fn pivot_row(&self, (word, label, icon): (&str, &str, &str), target: MenuSettingTarget, on: bool) -> MenuRow {
        let key = format!("{PROPERTY_PREFIX}pivot_point.{word}");
        let setting = MenuSetting { key: key.clone(), area: self.area.id, target };

        MenuRow {
            key,
            label: label.to_owned(),
            icon: Some(icon.to_owned()),
            checked: Some(on),
            one_of_many: true,
            operation: Some(ChoiceMenuOperation::Session(PressedOperation::MenuSetting(setting))),
            ..MenuRow::default()
        }
    }

    fn canvas_pivots(&self) -> Vec<MenuRow> {
        let chosen = live_property_of(self.engine, CANVAS_PIVOT_PATH).value;

        CANVAS_PIVOTS
            .into_iter()
            .map(|pivot| {
                let shown = ShownValue::Choice(pivot.0.to_owned());
                let on = chosen == shown;

                self.pivot_row(pivot, MenuSettingTarget::Document { path: CANVAS_PIVOT_PATH.to_owned(), shown }, on)
            })
            .collect()
    }

    fn clip_pivots(&self) -> Vec<MenuRow> {
        let chosen = MediaAreaSettings::of(self.engine, &self.area_key).pivot();

        CLIP_PIVOTS
            .into_iter()
            .map(|(pivot, label, icon)| {
                let chooses = PressedOperation::MediaEditor(MediaEditorOperator::SetClipPivot { pivot });
                let operation = PressedOperation::InArea { area: self.area.id, operation: Box::new(chooses) };

                MenuRow {
                    key: format!("{PROPERTY_PREFIX}pivot_point.{pivot}"),
                    label: label.to_owned(),
                    icon: Some(icon.to_owned()),
                    checked: Some(pivot == chosen),
                    one_of_many: true,
                    operation: Some(ChoiceMenuOperation::Session(operation)),
                    ..MenuRow::default()
                }
            })
            .collect()
    }

    fn animation_pivots(&self, editor: AnimationEditorKind) -> Vec<MenuRow> {
        let chosen = self.engine.animation_area().settings(&self.area_key, animation_editor_of(editor)).pivot;

        [GraphPivot::BoundingBoxCenter, GraphPivot::Cursor, GraphPivot::IndividualOrigins]
            .into_iter()
            .map(|pivot| {
                let word = serde_name_of(&pivot);
                let target = MenuSettingTarget::AnimationPivot { editor, pivot };

                self.pivot_row((&word, pivot.title(), pivot.icon()), target, pivot == chosen)
            })
            .collect()
    }

    fn display_rows(&self) -> Vec<MenuRow> {
        let Some(region) = self.area.typed_region::<FileBrowserRegion>() else { return Vec::new() };
        let chosen = region.snapshot().display_mode;
        let browses_files = self.area.region().family() == AreaFamily::FileBrowser;

        BrowserDisplayMode::ALL
            .into_iter()
            .filter(|mode| browses_files || *mode != BrowserDisplayMode::VerticalList)
            .map(|mode| {
                let shown = PressedOperation::FileBrowser(FileBrowserCommand::SetDisplayMode(mode));
                let operation = PressedOperation::InArea { area: self.area.id, operation: Box::new(shown) };

                MenuRow {
                    key: format!("{PROPERTY_PREFIX}display_type.{}", mode.identifier()),
                    label: mode.title().to_owned(),
                    icon: Some(mode.icon().to_owned()),
                    checked: Some(mode == chosen),
                    one_of_many: true,
                    operation: Some(ChoiceMenuOperation::Session(operation)),
                    ..MenuRow::default()
                }
            })
            .collect()
    }

    fn region_toggles(&self) -> Vec<MenuRow> {
        let shown: Vec<(RegionType, usize)> = TOGGLED_REGIONS
            .into_iter()
            .filter_map(|(region, _)| Some((region, alignment_slot(self.area.region_alignment(region)?)?)))
            .collect();

        region_slots(&shown).into_iter().map(region_row).collect()
    }

    fn viewport_pivots(&self, mut rows: Vec<MenuRow>) -> Vec<MenuRow> {
        let mode = viewport_mode_of(self.engine);
        let edits_strokes =
            mode == ViewportMode::Edit && self.engine.active_object_type() == Some(ObjectType::GreasePencil);
        let moves_locations = self.engine.active_part().is_none()
            || matches!(mode, ViewportMode::Object | ViewportMode::Pose | ViewportMode::WeightPaint);

        rows.retain(|row| row.key != ONLY_LOCATIONS_KEY || moves_locations);

        if edits_strokes {
            rows.push(MenuRow {
                key: STROKE_THICKNESS_KEY.to_owned(),
                label: "Scale Stroke Thickness".to_owned(),
                ..MenuRow::default()
            });
        }

        rows
    }

    fn tracks_a_clip(&self) -> bool {
        self.engine.clip_editor().mode == ClipEditorMode::Tracking && self.engine.editors_movie_clip().is_some()
    }

    fn pie_rows(&self, menu: &str, rows: Vec<MenuRow>) -> Option<Vec<MenuRow>> {
        let family = self.area.region().family();

        match menu {
            "GRAPH_MT_pivot_pie" => match family {
                AreaFamily::Animation(editor) => Some(self.animation_pivots(editor)),
                _ => None,
            },
            "IMAGE_MT_pivot_pie" => Some(self.canvas_pivots()),
            "CLIP_MT_pivot_pie" => Some(self.clip_pivots()),
            "SEQUENCER_MT_pivot_pie" => Some(arriving_pivots(SEQUENCER_PIVOT_ARRIVES)),
            "FILEBROWSER_MT_view_pie" => Some(self.display_rows()),
            "WM_MT_region_toggle_pie" => Some(self.region_toggles()),
            "VIEW3D_MT_pivot_pie" => Some(self.viewport_pivots(rows)),
            "IMAGE_MT_view_pie" => {
                let region = self.area.typed_region::<ImageEditorRegion>()?;

                Some(canvas_view_slots(&rows, region.snapshot().shows_uv_editing() || region.edits_masks()))
            }
            "CLIP_MT_view_pie" => {
                let state = self.engine.clip_editor();

                clip_view_slots(&rows, state.mode, state.view_type)
            }
            "CLIP_MT_marker_pie" | "CLIP_MT_tracking_pie" | "CLIP_MT_solving_pie" | "CLIP_MT_reconstruction_pie" => {
                self.tracks_a_clip().then(|| slots_of(rows))
            }
            _ => Some(slots_of(rows)),
        }
    }

    fn viewport_choice(&self, path: &str) -> Option<String> {
        let region = self.area.typed_region::<ViewportChromeRegion>()?;

        region.snapshot().panels.choice(path).map(str::to_owned)
    }

    fn show_choice(&self, row: &mut MenuRow) {
        if row.icon.is_none() {
            row.icon = operation_icon(&row.key);
        }

        let Some(field) = row.key.strip_prefix(PROPERTY_PREFIX).filter(|_| row.checked.is_none()) else { return };
        let Some((holder, word)) = field.rsplit_once('.') else { return };

        let word = word.to_uppercase();
        let (chosen, icon) = match holder {
            "shading.type" => (self.viewport_choice(SHADING_PATH), Some(shading_icon(&word))),
            "transform_orientation_slots.type" => {
                (self.viewport_choice(ORIENTATION_PATH), Some(format!("ORIENTATION_{word}")))
            }
            _ if holder.starts_with(TOOL_SETTINGS_PREFIX) => {
                let property = live_property_of(self.engine, &format!("scene.{holder}"));
                let icon = match &property.control {
                    Some(PropertyControl::Choice { options, .. }) => options
                        .iter()
                        .find(|option| option.identifier.eq_ignore_ascii_case(&word))
                        .and_then(|option| option.icon.clone()),
                    _ => None,
                };
                let chosen = match property.value {
                    ShownValue::Choice(chosen) => Some(chosen),
                    _ => None,
                };

                (chosen, icon)
            }
            _ => return,
        };

        row.checked = chosen.map(|chosen| chosen.eq_ignore_ascii_case(&word));
        row.one_of_many = true;
        row.icon = row.icon.take().or(icon);
    }

    pub fn connect_pie(&self, menu: &str, spec: &mut PopupSpec) -> bool {
        let PopupContent::MenuList(list) = &mut spec.content else { return false };
        let Some(rows) = self.pie_rows(menu, std::mem::take(&mut list.rows)) else { return false };

        list.rows = rows;

        self.connect_menu(spec);

        let PopupContent::MenuList(list) = &mut spec.content else { return false };

        if menu == "CLIP_MT_marker_pie" {
            let mut place = 0;

            list.rows.retain(|row| {
                place += 1;

                place <= TRACK_ROWS_START || row.checked.is_some()
            });
        }

        for row in &mut list.rows {
            self.show_choice(row);
        }

        list.rows.iter().any(|row| !is_gap(row))
    }
}

pub struct PieTimings {
    pub radius_points: f32,
    pub threshold_points: f32,
    pub confirm_points: f32,
    pub tap_seconds: f64,
    pub recentre_seconds: f64,
    pub unfold_seconds: f64,
}

impl PieTimings {
    pub fn of(preferences: &HashMap<String, ShownValue>, reduces_motion: bool) -> Self {
        let read = |field: &str, otherwise: f64| match preference_value(field, preferences) {
            ShownValue::Whole(whole) => whole as f64,
            ShownValue::Real(real) => real,
            _ => otherwise,
        };
        let animation = read("PreferencesView.pie_animation_timeout", DEFAULT_ANIMATION_HUNDREDTHS);

        Self {
            radius_points: read("PreferencesView.pie_menu_radius", DEFAULT_RADIUS_POINTS) as f32,
            threshold_points: read("PreferencesView.pie_menu_threshold", DEFAULT_THRESHOLD_POINTS) as f32,
            confirm_points: read("PreferencesView.pie_menu_confirm", 0.0) as f32,
            tap_seconds: PieDirection::tap_seconds(read("PreferencesView.pie_tap_timeout", DEFAULT_TAP_HUNDREDTHS)),
            recentre_seconds: PieDirection::recentre_seconds(read("PreferencesView.pie_initial_timeout", 0.0)),
            unfold_seconds: PieDirection::unfold_seconds(animation, reduces_motion),
        }
    }
}

fn entry_icon(row: &MenuRow) -> Option<String> {
    let toggled = row.checked.filter(|_| !row.one_of_many);

    row.icon.clone().or_else(|| toggled.map(|on| if on { CHECKED_ICON } else { UNCHECKED_ICON }.to_owned()))
}

fn accelerator_of(row: &MenuRow, offset: Option<u32>) -> Option<PieAccelerator> {
    let offset = usize::try_from(offset?).ok()?;
    let letter = row.label.chars().nth(offset)?;

    Some(PieAccelerator { key: letter.to_lowercase().to_string(), offset })
}

fn pie_entries(rows: Vec<MenuRow>) -> Vec<PieEntry> {
    let accelerators = assigned_accelerators(&rows);

    rows.into_iter()
        .zip(accelerators)
        .zip(PieDirection::ALL_CASES)
        .filter(|((row, _), _)| !is_gap(row))
        .map(|((row, offset), direction)| PieEntry {
            direction,
            icon: entry_icon(&row),
            accelerator: accelerator_of(&row, offset),
            on: row.checked == Some(true),
            enabled: row.enabled,
            key: row.key,
            title: row.label,
            arrives: row.arrives,
            operation: row.operation,
        })
        .collect()
}

pub fn pie_rows_popup_spec(menu: &str, anchor: PointRect, confine: PointRect) -> Option<PopupSpec> {
    let recorded = recorded_menu(menu)?;
    let spec_rect = |rect: PointRect| SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height };

    Some(PopupSpec {
        anchor: spec_rect(anchor),
        confine: spec_rect(confine),
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(recorded.title.clone()),
            rows: rows_of_recorded_menu(menu),
            searched_menu: Some(menu.to_owned()),
            ..MenuListSpec::default()
        }),
    })
}

pub fn unfold_as_pie(spec: &mut PopupSpec, timings: &PieTimings, opening_key: Option<String>) -> bool {
    let PopupContent::MenuList(list) = &mut spec.content else { return false };
    let items = pie_entries(slots_of(std::mem::take(&mut list.rows)));

    if items.is_empty() {
        return false;
    }

    let title = list.title.take().unwrap_or_default();

    spec.placement = PopupPlacement::CentredOnAnchor;
    spec.content = PopupContent::PieMenu(PieMenuSpec {
        title,
        items,
        radius_points: timings.radius_points,
        threshold_points: timings.threshold_points,
        confirm_points: timings.confirm_points,
        tap_seconds: timings.tap_seconds,
        recentre_seconds: timings.recentre_seconds,
        opening_key: opening_key.map(|key| key.to_lowercase()),
        opened_seconds: spec.opened_seconds,
        unfold_seconds: timings.unfold_seconds,
    });

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, label: &str) -> MenuRow {
        MenuRow { key: key.to_owned(), label: label.to_owned(), enabled: true, ..MenuRow::default() }
    }

    fn keys(rows: &[MenuRow]) -> Vec<&str> {
        rows.iter().map(|row| row.key.as_str()).collect()
    }

    #[test]
    fn a_separator_leaves_one_direction_empty() {
        let apart = MenuRow { starts_group: true, ..row("third", "Third") };
        let entries = pie_entries(slots_of(vec![row("first", "First"), row("second", "Second"), apart]));

        assert_eq!(
            entries.iter().map(|entry| (entry.key.as_str(), entry.direction)).collect::<Vec<_>>(),
            [("first", PieDirection::West), ("second", PieDirection::East), ("third", PieDirection::North)]
        );
    }

    #[test]
    fn the_clip_view_pie_follows_the_shown_view() {
        let rows = rows_of_recorded_menu("CLIP_MT_view_pie");
        let clip = clip_view_slots(&rows, ClipEditorMode::Tracking, ClipEditorViewType::Clip).unwrap_or_default();
        let graph = clip_view_slots(&rows, ClipEditorMode::Tracking, ClipEditorViewType::Graph).unwrap_or_default();

        assert_eq!(keys(&clip), ["clip.view_all", "clip.view_selected", GAP_KEY, GAP_KEY, "clip.view_all.fit_view"]);
        assert_eq!(keys(&graph), ["clip.graph_view_all", GAP_KEY, "clip.graph_center_current_frame"]);
        assert!(clip_view_slots(&rows, ClipEditorMode::Tracking, ClipEditorViewType::DopeSheet).is_none());
    }

    #[test]
    fn a_second_region_on_the_same_side_takes_the_nearest_diagonal() {
        let slots = region_slots(&[(RegionType::Tools, 0), (RegionType::Ui, 1), (RegionType::Channels, 0)]);

        assert_eq!(slots[0], Some(RegionType::Tools));
        assert_eq!(slots[1], Some(RegionType::Ui));
        assert_eq!(slots[4], Some(RegionType::Channels));
    }

    #[test]
    fn a_toggle_without_an_icon_shows_a_checkbox_and_a_choice_does_not() {
        let toggle = MenuRow { checked: Some(false), ..row("toggle", "Toggle") };
        let choice = MenuRow { checked: Some(true), one_of_many: true, ..row("choice", "Choice") };

        assert_eq!(entry_icon(&toggle).as_deref(), Some(UNCHECKED_ICON));
        assert_eq!(entry_icon(&choice), None);
    }

    #[test]
    fn the_pie_preferences_have_their_reference_defaults() {
        let timings = PieTimings::of(&HashMap::new(), false);

        assert_eq!((timings.radius_points, timings.threshold_points, timings.confirm_points), (100.0, 12.0, 0.0));
        assert!((timings.tap_seconds - 0.2).abs() < 1e-9 && (timings.unfold_seconds - 0.06).abs() < 1e-9);
        assert_eq!(PieTimings::of(&HashMap::new(), true).unfold_seconds, 0.0);
    }
}
