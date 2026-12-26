use glam::{Mat4, Vec4};
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::text_caret::caret_is_shown;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::apply_media_editor_operator;
use melyth_hosting::ffi_screen::melyth_screen_commands::{emptied_copy_buffers, ended_playback, started_new_project};
use melyth_hosting::ffi_screen::melyth_screen_tool_keys::shown_tool_record_mode;
use melyth_hosting::part_hosts::window_bar_hosts::status_bar_of;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::mask_editor_tools::MaskEditorTool;
use melyth_interface::image_editor::uv_editor_tools::UvEditorTool;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::melyth_region_content::viewport_mode_of;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::melyth_screen_tool_keys::active_object_data;
use melyth_interface::screen::melyth_screen_tool_keys::engine_mode_identifier;
use melyth_interface::screen::melyth_screen_tree::screen_editor_of_kind;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface_draw::draw_list::{DrawItem, TextFace, TextRun};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_layout::area_node::AreaNode;
use melyth_screen_values::screen_layout::editor_kind::{EditorFamily, EditorKind, PropertiesTab};
use melyth_screen_values::screen_layout::editor_tool::ToolMember;
use melyth_screen_values::screen_layout::mode_keymaps::ActiveObjectData;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use melyth_screen_values::screen_layout::viewport_mode::EditedData;
use melyth_screen_values::workspace::Workspace;
use melyth_screen_values::workspace::editor_type_choices::{EditorTypeChoice, EditorTypeChoices};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;
use serde_json::Value;

use super::twin_digest_replies::{
    AreaPoints, EditMeshCounts, MenuRowReading, ObjectTransform, OpenMenu, ReferenceViewReading, ShownEditorArea,
    StatusTextReading, TooltipReading, TwinDigest, reading_value,
};

use super::InterfaceSession;
use super::key_route::KeyRoute;
use melyth_hosting::interface_orchestrator::view_operators::forget_unrouted_operators;
use melyth_hosting::interface_orchestrator::view_operators::unrouted_operators;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;

const DIGITS_SCALE: f64 = 10_000.0;
const STARTING_WORKSPACE: &str = "layout";
const SOURCE_TO_MELYTH_AXES: Mat4 = Mat4::from_cols(Vec4::X, Vec4::NEG_Z, Vec4::Y, Vec4::W);

#[derive(Debug, thiserror::Error)]
pub enum TwinSetUpRefusal {
    #[error("Melyth has no editor of the reference's type {space}")]
    NoSuchEditor { space: String },
    #[error("Melyth's {space} has no {mode} mode to choose")]
    NoSuchMode { space: String, mode: String },
    #[error("the window shows no area that could become {space}")]
    NoAreaToChange { space: String },
    #[error("the area could not be changed into {space}")]
    EditorNotShown { space: String },
    #[error("Melyth could not switch its video sequencer to {mode}")]
    SequencerModeRejected { mode: String },
    #[error("Melyth could not switch its image editor to {mode}")]
    ImageModeRejected { mode: String },
    #[error("Melyth has no tool {tool}")]
    NoSuchTool { tool: String },
    #[error("Melyth does not replay the reference's {operator} as a step yet")]
    UnknownStep { operator: String },
    #[error("the step {operator} names no {property}")]
    StepWithout { operator: String, property: String },
    #[error("Melyth's {space} has no {region} region it can show or hide")]
    NoSuchRegion { space: String, region: String },
    #[error("Melyth knows no workspace called {workspace}")]
    NoSuchWorkspace { workspace: String },
    #[error("Melyth has no menu {menu}")]
    NoSuchMenu { menu: String },
    #[error("Melyth's {space} has no tab {tab}")]
    NoSuchTab { space: String, tab: String },
}

fn layout_has_viewport(node: &AreaNode) -> bool {
    match node {
        AreaNode::Area { editor, .. } => matches!(editor, EditorKind::Viewport {}),
        AreaNode::Split { first, second, .. } => layout_has_viewport(first) || layout_has_viewport(second),
    }
}

fn is_grease_pencil_brush_mode(mode: &str) -> bool {
    matches!(mode, "PAINT_GREASE_PENCIL" | "SCULPT_GREASE_PENCIL" | "VERTEX_GREASE_PENCIL" | "WEIGHT_GREASE_PENCIL")
}

fn reference_context_of(tab: &str) -> String {
    PropertiesTab::of_id(tab).map_or_else(|| tab.to_uppercase(), |known| known.reference_context().to_owned())
}

fn rounded(number: f64) -> f64 {
    (number * DIGITS_SCALE).round() / DIGITS_SCALE
}

fn chosen_kind_of(editor: &ScreenEditor) -> Option<EditorKind> {
    EditorTypeChoices::all()
        .into_iter()
        .find(|choice| screen_editor_of_kind(choice.editor).is_some_and(|shown| shown.is_same_choice_as(editor)))
        .map(|choice| choice.editor)
}

pub(super) fn reference_types_of(editor: &ScreenEditor) -> (String, String) {
    let family = chosen_kind_of(editor).map(EditorKind::family);
    let space = family.and_then(EditorFamily::space).unwrap_or("NONE");
    let ui_type = family.and_then(EditorFamily::ui_type).unwrap_or("NONE");

    (space.to_owned(), ui_type.to_owned())
}

fn choice_for(space: &str, mode: Option<&str>) -> Result<EditorTypeChoice, TwinSetUpRefusal> {
    let wanted_ui_type = match (space, mode) {
        ("IMAGE_EDITOR", Some("UV")) => Some(OtherEditor::Uv.ui_type()),
        ("IMAGE_EDITOR", Some("VIEW")) | ("IMAGE_EDITOR", None) => Some(OtherEditor::Image.ui_type()),
        ("IMAGE_EDITOR", Some("MASK" | "PAINT")) => Some(OtherEditor::Image.ui_type()),
        ("SEQUENCE_EDITOR", Some(mode)) if sequencer_mode_of(mode).is_some() => Some(OtherEditor::Sequencer.ui_type()),
        (_, Some(mode)) => {
            return Err(TwinSetUpRefusal::NoSuchMode { space: space.to_owned(), mode: mode.to_owned() });
        }
        (_, None) => None,
    };

    EditorTypeChoices::all()
        .into_iter()
        .find(|choice| {
            let family = choice.editor.family();

            family.space() == Some(space) && wanted_ui_type.is_none_or(|ui_type| family.ui_type() == Some(ui_type))
        })
        .ok_or_else(|| TwinSetUpRefusal::NoSuchEditor { space: space.to_owned() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecordedImageTool {
    Mask(MaskEditorTool),
    Uv(UvEditorTool),
}

fn parse_recorded_image_tool(space: &str, mode: Option<&str>, idname: &str) -> Option<RecordedImageTool> {
    if space != "IMAGE_EDITOR" {
        return None;
    }

    match mode {
        Some("MASK") => {
            MaskEditorTool::ALL.into_iter().find(|tool| tool.idname() == idname).map(RecordedImageTool::Mask)
        }
        Some("UV") => UvEditorTool::ALL.into_iter().find(|tool| tool.idname() == idname).map(RecordedImageTool::Uv),
        _ => None,
    }
}

fn sequencer_mode_of(mode: &str) -> Option<SequencerViewType> {
    match mode {
        "SEQUENCER" => Some(SequencerViewType::Sequencer),
        "PREVIEW" => Some(SequencerViewType::Preview),
        "SEQUENCER_PREVIEW" => Some(SequencerViewType::SequencerPreview),
        _ => None,
    }
}

fn reals_of(shown: ShownValue) -> Value {
    match shown {
        ShownValue::Reals(numbers) => reading_value(&numbers.into_iter().map(rounded).collect::<Vec<f64>>()),
        ShownValue::Real(number) => reading_value(&[rounded(number)]),
        _ => Value::Null,
    }
}

pub(super) fn pixel_rect(rect: PointRect, pixels_per_point: f32) -> [i64; 4] {
    let scale = pixels_per_point as f64;

    [
        (rect.x as f64 * scale).round() as i64,
        (rect.y as f64 * scale).round() as i64,
        (rect.width as f64 * scale).round() as i64,
        (rect.height as f64 * scale).round() as i64,
    ]
}

fn united(rects: &[PointRect]) -> Option<PointRect> {
    let first = rects.first()?;
    let (mut left, mut top, mut right, mut bottom) = (first.x, first.y, first.max_x(), first.max_y());

    for rect in rects {
        left = left.min(rect.x);
        top = top.min(rect.y);
        right = right.max(rect.max_x());
        bottom = bottom.max(rect.max_y());
    }

    Some(PointRect::new(left, top, right - left, bottom - top))
}

impl InterfaceSession {
    pub fn twin_digest(&mut self) -> Value {
        self.melyth.engine.refresh_solved_meshes();

        let pixels_per_point = self.pixels_per_point;
        let window_height = self.entry.screen.bounds().height;
        let workspace = self
            .shown_workspace()
            .map(|id| Workspace::blender_named(&id).map(|known| known.title.clone()).unwrap_or(id));
        let areas = self.reference_areas(window_height, pixels_per_point);
        let window_types: Vec<Value> = areas.iter().map(|area| area[0].clone()).collect();
        let snapshot = self.melyth.engine.published_snapshot();
        let name_of = |part| snapshot.object_facts(part).map(|found| found.name);
        let active = snapshot.active_part().and_then(name_of);
        let mut selected: Vec<String> = snapshot.selected_parts().into_iter().filter_map(name_of).collect();
        let mut objects: Vec<String> = snapshot.every_object_row().into_iter().map(|row| row.name).collect();
        let mode = viewport_mode_of(&*snapshot);

        selected.sort();
        objects.sort();

        let transform = active.as_ref().map(|name| {
            let read = |property: &str| {
                reals_of(live_property_of(&*snapshot, &format!("objects[\"{name}\"].{property}")).value)
            };

            ObjectTransform { location: read("location"), rotation: read("rotation_euler"), scale: read("scale") }
        });
        let mode_identifier = engine_mode_identifier(&*snapshot, mode);
        let edits_mesh = active.is_some()
            && mode_identifier == "EDIT"
            && active_object_data(&*snapshot) == ActiveObjectData::Edited(EditedData::Mesh);
        let edit_mesh = snapshot.edit_statistics().filter(|_| edits_mesh).map(|counted| {
            reading_value(&EditMeshCounts { verts: counted.vertices, edges: counted.edges, faces: counted.faces })
        });
        let history = self.melyth.engine.history_facts();
        let last_operator = history.last_operator.as_deref().and_then(|id| {
            let (family, name) = id.split_once('.')?;

            Some(format!("{}_OT_{name}", family.to_uppercase()))
        });
        let operators_run = history.operators_run;
        let frame = snapshot.scene_timing().map(|timing| timing.frame_current);
        let dirty = history.holds_unsaved_work;
        let undo_name = history.next_undo_name;
        let tool = self.workspace_viewport_tool(mode_identifier);

        let digest = TwinDigest {
            workspace,
            windows: [window_types],
            areas,
            regions: [self.reference_regions(window_height, pixels_per_point)],
            mode: if active.is_some() { mode_identifier } else { "OBJECT" },
            active,
            selected,
            objects,
            transform,
            edit_mesh,
            view: self.reference_view(),
            properties_tab: self
                .shown_properties_tabs()
                .into_iter()
                .find(|tab| !tab.is_empty())
                .map(|tab| reference_context_of(&tab)),
            tool,
            last_operator,
            key_route: self.last_key_route.as_ref().map(KeyRoute::reading),
            unrouted: unrouted_operators(),
            operators_run,
            frame: reading_value(&frame),
            dirty,
            open_menu: self.open_menus(),
            tooltip: self.shown_tooltip(pixels_per_point),
            status_text: self.status_text(),
            header_text: self.modal_header_text(),
            undo_name,
            cursor: format!("{:?}", self.cursor),
            area_points: self.area_points(),
            glyph_boxes: self.glyph_boxes(pixels_per_point),
            view_animating: self.views_animating,
            caret_blinks: self.blinks_a_caret(),
            caret_hidden: self.blinks_a_caret() && !caret_is_shown(),
            needs_paint: self.needs_paint(),
        };

        reading_value(&digest)
    }

    fn workspace_viewport_tool(&self, mode_identifier: &str) -> Option<String> {
        let workspace_has_viewport = self
            .shown_workspace()
            .and_then(|id| Workspace::blender_named(&id))
            .and_then(|workspace| workspace.default_layout.as_ref())
            .is_some_and(layout_has_viewport);

        if self.largest_area_of("VIEW_3D").is_none() && !workspace_has_viewport {
            return None;
        }

        let title = self.entry.screen.active_tool_of(AreaFamily::Viewport)?;

        if is_grease_pencil_brush_mode(mode_identifier) {
            let resolved = (title != "Select Box")
                .then(|| ToolMember::recorded_identity(title, Some(mode_identifier)))
                .flatten()
                .or_else(|| ToolMember::recorded_identity("Brush", Some(mode_identifier)));

            return Some(resolved.map_or_else(|| title.to_owned(), |tool| tool.idname.clone()));
        }

        let mode = shown_tool_record_mode(&self.entry.screen);
        let idname =
            ToolMember::recorded_identity(title, mode).map_or_else(|| title.to_owned(), |tool| tool.idname.clone());

        Some(idname)
    }

    fn reference_areas(&self, window_height: f32, pixels_per_point: f32) -> Vec<Value> {
        self.entry
            .screen
            .every_shown_area()
            .filter(|area| !area.region().family().belongs_to_window())
            .map(|area| {
                let (space, ui_type) = reference_types_of(&area.editor);
                let flipped = PointRect::new(
                    area.frame.x,
                    window_height - area.frame.max_y(),
                    area.frame.width,
                    area.frame.height,
                );
                let [x, y, width, height] = pixel_rect(flipped, pixels_per_point);

                reading_value(&(space, ui_type, x, y, width, height))
            })
            .collect()
    }

    fn area_points(&self) -> Vec<AreaPoints> {
        self.entry
            .screen
            .every_shown_area()
            .filter(|area| !area.region().family().belongs_to_window())
            .map(|area| {
                let (space, ui_type) = reference_types_of(&area.editor);
                let rect = |rect: PointRect| [rect.x, rect.y, rect.width, rect.height];

                AreaPoints {
                    space,
                    ui_type,
                    id: area.id,
                    outer: rect(area.outer),
                    frame: rect(area.frame),
                    content: rect(area.content),
                }
            })
            .collect()
    }

    fn largest_view(&self) -> Option<&View> {
        let area = self
            .entry
            .screen
            .every_shown_area()
            .filter(|area| area.region().draws_scene_view() && area.bound_view.is_some())
            .max_by(|first, second| {
                (first.outer.width * first.outer.height).total_cmp(&(second.outer.width * second.outer.height))
            })?;

        self.melyth.views.get(&area.bound_view?)
    }

    fn reference_view(&self) -> Option<ReferenceViewReading> {
        let view = self.largest_view()?;

        let perspective = match (view.is_through_camera(), view.camera.orthographic) {
            (true, _) => "CAMERA",
            (false, true) => "ORTHO",
            (false, false) => "PERSP",
        };
        let matrix = view.region_view_matrix() * SOURCE_TO_MELYTH_AXES;
        let rows: Vec<Vec<f64>> =
            (0..4).map(|row| matrix.row(row).to_array().iter().map(|cell| rounded(*cell as f64)).collect()).collect();
        let shading = serde_json::to_value(view.shading.kind)
            .ok()
            .and_then(|named| named.as_str().map(str::to_uppercase))
            .unwrap_or_default();

        Some(ReferenceViewReading {
            perspective,
            distance: rounded(view.view_distance_metres() as f64),
            matrix: rows,
            shading,
        })
    }

    fn open_menus(&self) -> Vec<Value> {
        self.popups
            .popups()
            .iter()
            .filter_map(|popup| match &popup.region {
                PopupRegion::MenuList(menu) => {
                    let spec = menu.spec();
                    let rows = spec
                        .rows
                        .iter()
                        .map(|row| MenuRowReading {
                            label: &row.label,
                            shortcut: row.shortcut.as_deref(),
                            enabled: row.enabled,
                            checked: row.checked,
                        })
                        .collect();

                    Some(reading_value(&OpenMenu {
                        kind: popup.kind,
                        title: Some(spec.title.as_deref()),
                        rows: Some(rows),
                    }))
                }
                PopupRegion::PieMenu(pie) => {
                    let spec = pie.spec();
                    let rows = spec
                        .items
                        .iter()
                        .map(|entry| MenuRowReading {
                            label: &entry.title,
                            shortcut: None,
                            enabled: entry.enabled,
                            checked: entry.on.then_some(true),
                        })
                        .collect();

                    Some(reading_value(&OpenMenu {
                        kind: popup.kind,
                        title: Some(Some(spec.title.as_str())),
                        rows: Some(rows),
                    }))
                }
                PopupRegion::Tooltip(_) => None,
                _ => Some(reading_value(&OpenMenu { kind: popup.kind, title: None, rows: None })),
            })
            .collect()
    }

    fn shown_tooltip(&self, pixels_per_point: f32) -> Option<TooltipReading> {
        self.popups.popups().iter().find_map(|popup| match &popup.region {
            PopupRegion::Tooltip(tooltip) => {
                Some(TooltipReading { lines: tooltip.shown_lines(), rect: pixel_rect(popup.rect, pixels_per_point) })
            }
            _ => None,
        })
    }

    fn status_text(&self) -> Option<Value> {
        let bar = self.entry.screen.every_shown_area().find_map(status_bar_of)?;
        let snapshot = bar.snapshot();
        let hints: Vec<&str> = snapshot.hints.iter().map(|hint| hint.label.as_str()).collect();

        Some(reading_value(&StatusTextReading {
            hints,
            description: snapshot.hover_description.as_deref(),
            warning: snapshot.warning.as_deref(),
            statistics: snapshot.statistics.as_deref(),
            info: bar.info_text().to_owned(),
        }))
    }

    fn modal_header_text(&self) -> Option<String> {
        let view = self.largest_view()?;

        self.melyth.engine.modal_transform_text(view.view_id)
    }

    fn glyph_boxes(&mut self, pixels_per_point: f32) -> Vec<[i64; 4]> {
        let Some(list) = self.composed_with_popups() else { return Vec::new() };

        let runs: Vec<(TextFace, TextRun)> = list
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Text(run) => Some((TextFace::Interface, run.clone())),
                DrawItem::StyledText(styled) => Some((styled.face, styled.run.clone())),
                _ => None,
            })
            .collect();

        runs.iter()
            .filter_map(|(face, run)| {
                let quads: Vec<PointRect> =
                    self.atlas.glyph_quads_in(*face, run).into_iter().map(|quad| quad.rect).collect();

                united(&quads).map(|rect| pixel_rect(rect, pixels_per_point))
            })
            .collect()
    }

    pub fn started_twin_case(&mut self) -> bool {
        self.closed_popups();
        self.last_key_route = None;
        forget_unrouted_operators();

        emptied_copy_buffers(&mut self.melyth)
            && started_new_project(&mut self.melyth)
            && self.shown_screen_again(STARTING_WORKSPACE)
    }

    pub fn shown_editor_for_twin(
        &mut self,
        space: &str,
        mode: Option<&str>,
        tool: Option<&str>,
    ) -> Result<Value, TwinSetUpRefusal> {
        let mut target = self.largest_area_of(space);

        if target.is_none() || mode.is_some() {
            let choice = choice_for(space, mode)?;
            let area_id = target
                .or_else(|| self.largest_area_of("VIEW_3D"))
                .ok_or_else(|| TwinSetUpRefusal::NoAreaToChange { space: space.to_owned() })?;
            let editor = screen_editor_of_kind(choice.editor)
                .ok_or_else(|| TwinSetUpRefusal::NoSuchEditor { space: space.to_owned() })?;
            let unchanged =
                self.entry.screen.every_shown_area().any(|area| area.id == area_id && area.editor == editor);

            if !unchanged && !self.entry.screen.show_editor_in_area(area_id, &editor) {
                return Err(TwinSetUpRefusal::EditorNotShown { space: space.to_owned() });
            }

            if space == "SEQUENCE_EDITOR"
                && let Some(mode) = mode
                && let Some(view_type) = sequencer_mode_of(mode)
                && !apply_media_editor_operator(&mut self.melyth, MediaEditorOperator::SetViewType { view_type })
            {
                return Err(TwinSetUpRefusal::SequencerModeRejected { mode: mode.to_owned() });
            }

            if space == "IMAGE_EDITOR"
                && let Some(mode) = mode.filter(|mode| *mode != "UV")
                && !self.chosen_image_editor_mode(area_id, mode)
            {
                return Err(TwinSetUpRefusal::ImageModeRejected { mode: mode.to_owned() });
            }

            self.refreshed_areas();
            target = Some(area_id);
        }

        let area_id = target.ok_or_else(|| TwinSetUpRefusal::NoAreaToChange { space: space.to_owned() })?;
        let centre = self
            .entry
            .screen
            .every_shown_area()
            .find(|area| area.id == area_id)
            .map(|area| RegionPoint {
                x: area.content.x + area.content.width / 2.0,
                y: area.content.y + area.content.height / 2.0,
            })
            .ok_or_else(|| TwinSetUpRefusal::NoAreaToChange { space: space.to_owned() })?;

        self.respond(&RegionEvent::PointerMoved { point: centre, modifiers: KeyModifiers::default() });

        let image_tool = tool.and_then(|idname| parse_recorded_image_tool(space, mode, idname));

        if let Some(RecordedImageTool::Mask(mask_tool)) = image_tool {
            self.chosen_image_mask_tool(area_id, mask_tool);
            self.refreshed_areas();
        } else if let Some(RecordedImageTool::Uv(uv_tool)) = image_tool {
            self.chosen_image_uv_tool(area_id, uv_tool);
            self.refreshed_areas();
        } else if let Some(idname) = tool {
            let mode = (space == "VIEW_3D").then(|| shown_tool_record_mode(&self.entry.screen)).flatten();
            let title = ToolMember::recorded_title(idname, mode)
                .ok_or_else(|| TwinSetUpRefusal::NoSuchTool { tool: idname.to_owned() })?;

            self.entry.screen.set_active_tool(Some(title));
            self.refreshed_areas();
        }

        self.melyth.engine.start_from_current_state();

        Ok(reading_value(&ShownEditorArea { area: area_id }))
    }

    fn chosen_image_editor_mode(&mut self, area_id: i64, identifier: &str) -> bool {
        let Some(mode) = ImageEditorMode::from_identifier(identifier) else { return false };
        let Some(area) = self.entry.screen.area_mut(area_id) else { return false };
        let Some(image) = typed_part_mut::<ImageEditorRegion>(area.region_mut()) else { return false };

        image.choose_mode(mode);

        true
    }

    fn chosen_image_mask_tool(&mut self, area_id: i64, tool: MaskEditorTool) {
        let Some(area) = self.entry.screen.area_mut(area_id) else { return };
        let Some(image) = typed_part_mut::<ImageEditorRegion>(area.region_mut()) else { return };

        image.choose_mask_tool(tool);
    }

    pub fn ended_twin_playback(&mut self) -> bool {
        let playing = ended_playback(&mut self.melyth);

        if playing {
            self.refreshed_areas();
        }

        playing
    }

    fn chosen_image_uv_tool(&mut self, area_id: i64, tool: UvEditorTool) {
        let Some(area) = self.entry.screen.area_mut(area_id) else { return };
        let Some(image) = typed_part_mut::<ImageEditorRegion>(area.region_mut()) else { return };

        image.choose_uv_tool(tool);
    }

    pub(super) fn largest_area_of(&self, space: &str) -> Option<i64> {
        self.entry
            .screen
            .every_shown_area()
            .filter(|area| !area.region().family().belongs_to_window())
            .filter(|area| reference_types_of(&area.editor).0 == space)
            .max_by(|first, second| {
                (first.outer.width * first.outer.height).total_cmp(&(second.outer.width * second.outer.height))
            })
            .map(|area| area.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_image_tool_is_read_only_in_its_own_mode() {
        assert_eq!(
            parse_recorded_image_tool("IMAGE_EDITOR", Some("MASK"), "builtin.move"),
            Some(RecordedImageTool::Mask(MaskEditorTool::Move))
        );
        assert_eq!(
            parse_recorded_image_tool("IMAGE_EDITOR", Some("UV"), "sculpt.uv_sculpt_relax"),
            Some(RecordedImageTool::Uv(UvEditorTool::Relax))
        );
        assert_eq!(parse_recorded_image_tool("IMAGE_EDITOR", Some("PAINT"), "builtin.move"), None);
        assert_eq!(parse_recorded_image_tool("VIEW_3D", Some("MASK"), "builtin.move"), None);
    }
}
