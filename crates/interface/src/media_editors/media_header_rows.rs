use std::collections::HashMap;

use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::hit_list::{TextEditing, WidgetStates};
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::hit_path::region_event::RegionCommand;
use crate::layout::header_strip::{HeaderStrip, arrives_tooltip};
use crate::layout::kept_header::KeptHeader;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::{BarOperation, BarValues, DRAWN_LABEL_KEY, header_bar, header_bar_rows, icon_keyed};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;
use crate::timeline::header_rows::{HEADER_REGION, SEQUENCER_SPACE};
use crate::viewport_chrome::chrome_command::ChromeMenu;

use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView, DOPESHEET_SORT_METHODS};
use crate::media_editors::clip_header_operation::{
    ClipDopesheetDisplayChange, ClipGraphDisplayFlag, ClipHeaderOperation,
};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{MediaContent, MediaEditor, MediaEditorSnapshot};
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::sequencer_preview_snapshot::SequencerViewShown;

pub const CLIP_SPACE: &str = "clip_editor";
pub const HEADER_CHOICES_PREFIX: &str = "media.header_choices.";

const VIEW_TYPE_PATH: &str = "SpaceSequenceEditor.view_type";
const SNAP_PATH: &str = "ToolSettings.use_snap_sequencer";
const CLIP_MODE_PATH: &str = "SpaceClipEditor.mode";
const CLIP_VIEW_PATH: &str = "SpaceClipEditor.view";
const SORT_METHOD_PATH: &str = "MovieTrackingDopesheet.sort_method";
const POPOVER_PART: &str = "_PT_";
const SNAP_ON_ICON: &str = "SNAP_ON";
const SNAP_OFF_ICON: &str = "SNAP_OFF";
const ONLY_SELECTED_ICON: &str = "RESTRICT_SELECT_OFF";
const HIDDEN_ICON: &str = "GHOST_ENABLED";
const SORT_DESCENDING_ICON: &str = "SORT_DESC";
const SORT_ASCENDING_ICON: &str = "SORT_ASC";
const ONLY_SELECTED_TOOLTIP: &str = "Only Show Selected: only include channels relating to selected objects and data";
const HIDDEN_TOOLTIP: &str = "Display Hidden: include channels from objects that are not visible";

type ViewTypeEntry = (SequencerViewShown, SequencerViewType, &'static str, &'static str);

static VIEW_TYPES: [ViewTypeEntry; 3] = [
    (SequencerViewShown::Timeline, SequencerViewType::Sequencer, "SEQUENCER", "Sequencer"),
    (SequencerViewShown::Preview, SequencerViewType::Preview, "PREVIEW", "Preview"),
    (
        SequencerViewShown::TimelineAndPreview,
        SequencerViewType::SequencerPreview,
        "SEQUENCER_PREVIEW",
        "Sequencer & Preview",
    ),
];

const ARRIVING_TEMPLATES: [(&str, &str, &str); 3] = [
    ("template.ID.sequencer_scene", "New", "ADD"),
    ("template.ID.clip", "Open", "FILE_FOLDER"),
    ("template.ID.mask", "New", "ADD"),
];

const GRAPH_DISPLAY_TOGGLES: [(ClipGraphDisplayFlag, &str, &str, &str); 5] = [
    (
        ClipGraphDisplayFlag::OnlySelected,
        "SpaceClipEditor.show_graph_only_selected",
        ONLY_SELECTED_ICON,
        ONLY_SELECTED_TOOLTIP,
    ),
    (ClipGraphDisplayFlag::Hidden, "SpaceClipEditor.show_graph_hidden", HIDDEN_ICON, HIDDEN_TOOLTIP),
    (
        ClipGraphDisplayFlag::Frames,
        "SpaceClipEditor.show_graph_frames",
        "SEQUENCE",
        "Display Frames: display the reprojection error curve for every solved frame",
    ),
    (
        ClipGraphDisplayFlag::TracksMotion,
        "SpaceClipEditor.show_graph_tracks_motion",
        "GRAPH",
        "Display Tracks Motion: display the speed curves for the tracks",
    ),
    (
        ClipGraphDisplayFlag::TracksError,
        "SpaceClipEditor.show_graph_tracks_error",
        "ANIM",
        "Display Tracks Error: display the reprojection error curve for the tracks",
    ),
];

type ShownValues = HashMap<String, ShownValue>;
type BarOperations = HashMap<String, BarOperation>;

struct RecordedControl {
    key: String,
    title: String,
    icon: Option<String>,
    labelled: bool,
    popover: bool,
}

fn flag(path: &str, on: bool) -> (String, ShownValue) {
    (path.to_owned(), ShownValue::Flag(on))
}

fn choice(path: &str, word: &str) -> (String, ShownValue) {
    (path.to_owned(), ShownValue::Choice(word.to_owned()))
}

fn capitalised(word: &str) -> String {
    let mut letters = word.chars();

    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn title_of(label: &str, key: &str) -> String {
    if !label.is_empty() {
        return label.to_owned();
    }

    let name = key.rsplit('.').next().unwrap_or(key);
    let name = name.rsplit(POPOVER_PART).next().unwrap_or(name);

    name.split('_').filter(|word| !word.is_empty()).map(capitalised).collect::<Vec<_>>().join(" ")
}

fn template_control(control_id: &str) -> Option<RecordedControl> {
    let (_, title, icon) = ARRIVING_TEMPLATES.iter().find(|(template, ..)| *template == control_id)?;

    Some(RecordedControl {
        key: control_id.to_owned(),
        title: (*title).to_owned(),
        icon: Some((*icon).to_owned()),
        labelled: true,
        popover: false,
    })
}

fn operator_control(operation: &PressedOperation, label: &str, icon: Option<&str>) -> Option<RecordedControl> {
    let control_id = operation.control_id();

    match operation {
        PressedOperation::Menu { .. }
        | PressedOperation::MenuContents { .. }
        | PressedOperation::Template { template: PanelTemplate::EditorType, .. } => None,
        PressedOperation::Template { template: PanelTemplate::Id, .. } => template_control(&control_id),
        _ => Some(RecordedControl {
            key: icon.map_or_else(|| control_id.clone(), |icon| icon_keyed(&control_id, icon)),
            title: title_of(label, &control_id),
            icon: icon.map(str::to_owned),
            labelled: false,
            popover: matches!(operation, PressedOperation::Popover { .. }),
        }),
    }
}

fn recorded_controls(rows: &[PanelRow]) -> Vec<RecordedControl> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Property { field, label, icon, .. } => vec![RecordedControl {
                key: field.path().to_owned(),
                title: title_of(label, field.path()),
                icon: icon.clone(),
                labelled: label.is_empty() && icon.is_none(),
                popover: false,
            }],
            PanelRow::Operator { operation, label, icon, .. } => {
                operator_control(operation, label, icon.as_deref()).into_iter().collect()
            }
            other => recorded_controls(other.child_rows()),
        })
        .collect()
}

fn arriving(control: &RecordedControl, arrives: &str) -> BarOperation {
    let label = match &control.icon {
        Some(icon) if !control.labelled => icon_keyed(&control.title, icon),
        _ => control.title.clone(),
    };

    BarOperation::Pressed {
        operation: PressedOperation::Arriving { issue: arrives.to_owned(), label },
        icon: control.icon.clone(),
        tooltip: arrives_tooltip(&control.title, arrives),
        look: control.popover.then_some(RowLook::PLAIN.menu()),
        label: control.labelled.then(|| control.title.clone()),
        enabled: false,
    }
}

fn with_arrivals(space: &str, mut operations: BarOperations, arrives: &str) -> BarOperations {
    let recorded = header_bar(space, HEADER_REGION).map(|bar| recorded_controls(&bar.body)).unwrap_or_default();

    for control in &recorded {
        operations.entry(control.key.clone()).or_insert_with(|| arriving(control, arrives));
    }

    operations
}

fn media_press(operator: MediaEditorOperator) -> PressedOperation {
    PressedOperation::MediaEditor(operator)
}

fn clip_press(operation: ClipHeaderOperation) -> PressedOperation {
    media_press(MediaEditorOperator::ClipHeader(operation))
}

fn toggle(operation: PressedOperation, icon: &str, tooltip: &str, on: bool) -> BarOperation {
    BarOperation::Pressed {
        operation,
        icon: Some(icon.to_owned()),
        tooltip: tooltip.to_owned(),
        look: Some(RowLook::units(1.0).pressed(on)),
        label: None,
        enabled: true,
    }
}

fn choice_of(identifier: &str, label: &str, icon: Option<&str>, operation: PressedOperation) -> OperationChoice {
    let option = ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: icon.map(str::to_owned),
        tooltip: None,
        arrives: None,
    };

    OperationChoice { option, operation }
}

fn choices_opener(
    menu: &str,
    shown: (&str, Option<&str>),
    tooltip: &str,
    choices: Vec<OperationChoice>,
) -> BarOperation {
    let (label, icon) = shown;

    BarOperation::Pressed {
        operation: PressedOperation::OpenChoices {
            menu: ChromeMenu::Named(format!("{HEADER_CHOICES_PREFIX}{menu}")),
            choices,
        },
        icon: icon.map(str::to_owned),
        tooltip: tooltip.to_owned(),
        look: Some(RowLook::PLAIN.menu()),
        label: Some(label.to_owned()),
        enabled: true,
    }
}

fn view_type_entry(snapshot: &MediaEditorSnapshot) -> &'static ViewTypeEntry {
    let shown = snapshot.sequencer_view();

    VIEW_TYPES.iter().find(|entry| entry.0 == shown).unwrap_or(&VIEW_TYPES[0])
}

fn sequencer_read(snapshot: &MediaEditorSnapshot, shows_menus: bool) -> ShownValues {
    let header = &snapshot.header;
    let (_, _, view_type, _) = view_type_entry(snapshot);

    HashMap::from([
        flag("Area.show_menus", shows_menus),
        choice(VIEW_TYPE_PATH, view_type),
        choice("Space.view_type", view_type),
        flag("Space.show_markers", header.shows_markers),
        flag("context.sequencer_scene", header.has_a_sequencer_scene),
        flag("Scene.tool_settings", true),
        flag("ToolSettings.sequencer_tool_settings", true),
        flag("SpaceSequenceEditor.show_gizmo", true),
        flag("SpaceSequenceEditor.show_overlays", true),
    ])
}

fn sequencer_operations(snapshot: &MediaEditorSnapshot) -> BarOperations {
    let (_, _, _, title) = view_type_entry(snapshot);
    let snaps = snapshot.header.snaps;
    let view_types = VIEW_TYPES
        .iter()
        .map(|(_, view_type, identifier, label)| {
            choice_of(identifier, label, None, media_press(MediaEditorOperator::SetViewType { view_type: *view_type }))
        })
        .collect();
    let snap_icon = if snaps { SNAP_ON_ICON } else { SNAP_OFF_ICON };

    HashMap::from([
        (
            VIEW_TYPE_PATH.to_owned(),
            choices_opener("view_type", (title, None), "View Type: type of the Sequencer view", view_types),
        ),
        (
            SNAP_PATH.to_owned(),
            toggle(media_press(MediaEditorOperator::ToggleSnapSequencer), snap_icon, "Use Snapping", snaps),
        ),
    ])
}

fn clip_canvas_of(content: &MediaContent) -> Option<&ClipCanvas> {
    match content {
        MediaContent::Clip { clip } => clip.as_ref(),
        MediaContent::Sequencer { .. } => None,
    }
}

fn solve_error_of(snapshot: &MediaEditorSnapshot) -> Option<f32> {
    clip_canvas_of(&snapshot.content).filter(|canvas| canvas.view == ClipEditorView::Clip)?.solve_error_pixels
}

fn clip_read(snapshot: &MediaEditorSnapshot, shows_menus: bool) -> ShownValues {
    let header = &snapshot.header;
    let view = header.clip_view.identifier();
    let mode = if header.masks_the_clip { "MASK" } else { "TRACKING" };
    let solve_error = solve_error_of(snapshot);
    let shows_a_clip = clip_canvas_of(&snapshot.content).is_some();
    let mut read = HashMap::from([
        flag("Area.show_menus", shows_menus),
        choice(CLIP_MODE_PATH, mode),
        choice(CLIP_VIEW_PATH, view),
        choice("Space.view", view),
        flag("SpaceClipEditor.clip", shows_a_clip),
        flag("Space.clip", shows_a_clip),
        flag("MovieTrackingReconstruction.is_valid", solve_error.is_some()),
        flag("ToolSettings.use_proportional_edit_mask", false),
        flag("SpaceClipEditor.show_gizmo", true),
    ]);

    if let Some(error_pixels) = solve_error {
        read.insert(DRAWN_LABEL_KEY.to_owned(), ShownValue::Text(format!("Solve error: {error_pixels:.2} px")));
    }

    read
}

fn graph_toggles(canvas: &ClipCanvas) -> BarOperations {
    let shown = canvas.graph_display;

    GRAPH_DISPLAY_TOGGLES
        .iter()
        .map(|(flag, path, icon, tooltip)| {
            let on = match flag {
                ClipGraphDisplayFlag::OnlySelected => shown.show_only_selected,
                ClipGraphDisplayFlag::Hidden => shown.show_hidden,
                ClipGraphDisplayFlag::Frames => shown.show_frames,
                ClipGraphDisplayFlag::TracksMotion => shown.show_tracks_motion,
                ClipGraphDisplayFlag::TracksError => shown.show_tracks_error,
            };
            let operation = clip_press(ClipHeaderOperation::SetGraphDisplay { flag: *flag, shown: !on });

            ((*path).to_owned(), toggle(operation, icon, tooltip, on))
        })
        .collect()
}

fn dopesheet_controls(canvas: &ClipCanvas) -> BarOperations {
    let shown = canvas.dopesheet.display;
    let change = |display: ClipDopesheetDisplayChange| clip_press(ClipHeaderOperation::SetDopesheetDisplay(display));
    let invert_icon = if shown.use_invert_sort { SORT_DESCENDING_ICON } else { SORT_ASCENDING_ICON };
    let sort_title = DOPESHEET_SORT_METHODS
        .iter()
        .find(|(identifier, _)| *identifier == shown.sort_method)
        .map_or(shown.sort_method, |(_, title)| *title);
    let sort_methods = DOPESHEET_SORT_METHODS
        .iter()
        .map(|(identifier, title)| {
            choice_of(identifier, title, None, change(ClipDopesheetDisplayChange::SortMethod(identifier)))
        })
        .collect();

    HashMap::from([
        (
            "MovieTrackingDopesheet.show_only_selected".to_owned(),
            toggle(
                change(ClipDopesheetDisplayChange::OnlySelected(!shown.show_only_selected)),
                ONLY_SELECTED_ICON,
                ONLY_SELECTED_TOOLTIP,
                shown.show_only_selected,
            ),
        ),
        (
            "MovieTrackingDopesheet.show_hidden".to_owned(),
            toggle(
                change(ClipDopesheetDisplayChange::Hidden(!shown.show_hidden)),
                HIDDEN_ICON,
                HIDDEN_TOOLTIP,
                shown.show_hidden,
            ),
        ),
        (
            SORT_METHOD_PATH.to_owned(),
            choices_opener(
                "sort_method",
                (sort_title, None),
                "Sort Method: method to be used to sort channels",
                sort_methods,
            ),
        ),
        (
            "MovieTrackingDopesheet.use_invert_sort".to_owned(),
            toggle(
                change(ClipDopesheetDisplayChange::InvertSort(!shown.use_invert_sort)),
                invert_icon,
                "Invert Sort: invert the sort order of the channels",
                shown.use_invert_sort,
            ),
        ),
    ])
}

fn clip_operations(snapshot: &MediaEditorSnapshot) -> BarOperations {
    let header = &snapshot.header;
    let view = header.clip_view;
    let mode = if header.masks_the_clip { "Mask" } else { "Tracking" };
    let views = ClipEditorView::EVERY
        .iter()
        .map(|shown| {
            choice_of(
                shown.identifier(),
                shown.title(),
                Some(shown.icon()),
                clip_press(ClipHeaderOperation::SetView(*shown)),
            )
        })
        .collect();
    let mode_control = RecordedControl {
        key: CLIP_MODE_PATH.to_owned(),
        title: mode.to_owned(),
        icon: None,
        labelled: true,
        popover: false,
    };
    let mut operations = HashMap::from([
        (CLIP_MODE_PATH.to_owned(), arriving(&mode_control, &header.arrives)),
        (
            CLIP_VIEW_PATH.to_owned(),
            choices_opener("clip_view", (view.title(), Some(view.icon())), "View: type of the clip editor view", views),
        ),
    ]);

    if let Some(canvas) = clip_canvas_of(&snapshot.content) {
        operations.extend(graph_toggles(canvas));
        operations.extend(dopesheet_controls(canvas));
    }

    operations
}

pub fn header_rows(snapshot: &MediaEditorSnapshot, shows_menus: bool) -> Vec<PanelRow> {
    let (space, read, live) = match snapshot.editor() {
        MediaEditor::Sequencer => {
            (SEQUENCER_SPACE, sequencer_read(snapshot, shows_menus), sequencer_operations(snapshot))
        }
        MediaEditor::Clip => (CLIP_SPACE, clip_read(snapshot, shows_menus), clip_operations(snapshot)),
    };
    let operations = with_arrivals(space, live, &snapshot.header.arrives);
    let states = PanelStateContext::default();
    let fields = HashMap::new();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: &snapshot.editor_icon,
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    header_bar_rows(space, HEADER_REGION, &values)
}

pub fn header_choice_command(control_id: &str, choice: &MenuChoice) -> Option<RegionCommand> {
    let MenuChoice::Region(operation) = choice else { return None };

    control_id.starts_with(HEADER_CHOICES_PREFIX).then(|| RegionCommand::RunOperator { operation: operation.clone() })
}

pub fn lay_out_header(
    painter: &mut MediaPainter<'_>,
    header: PointRect,
    (snapshot, shows_menus): (&MediaEditorSnapshot, bool),
    kept: &mut KeptHeader,
    strip: &mut HeaderStrip,
) {
    if header.height <= 0.0 || header.width <= 0.0 {
        return;
    }

    kept.hold_rows(header_rows(snapshot, shows_menus), HashMap::new(), painter.theme, painter.atlas);

    let states = WidgetStates {
        hovered: painter.hovered,
        pressed: painter.pressed,
        dragging: None,
        editing: TextEditing::default(),
    };
    let hovered = kept.show_states(&states);
    let laid =
        strip.laid_out_kept(header, kept, hovered.as_deref(), SpaceKind::Sequencer, painter.theme, painter.atlas);

    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

#[cfg(test)]
#[path = "media_header_rows_tests.rs"]
mod media_header_rows_tests;
