use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_command::{AnimationEditorCommand, ChannelToggle};
use crate::animation_editors::animation_editor_icons::{
    ACTION_TYPE_ICON, COLLAPSED_ICON, EXPANDED_ICON, HIDDEN_ICON, LAYER_GROUP_TYPE_ICON, LOCKED_ICON, MUTED_ICON,
    OWNER_TYPE_ICON, PUSH_DOWN_ICON, SHAPE_KEY_TYPE_ICON, SOLO_ICON, STROKE_DATA_TYPE_ICON, UNLOCKED_ICON,
    UNMUTED_ICON, VISIBLE_ICON,
};
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLine, ChannelLineKind};
use crate::animation_editors::canvas_controls::{CHANNEL_SLIDER, ICON_ACTION, TEXT_FIELD};
use crate::animation_editors::editor_colours::{
    CHANNEL_ICON, DISABLED_ALPHA, ERROR_TEXT, channel_list_back, channel_text, channel_text_selected, region_edge,
    row_background_of, selected_row_colour, with_alpha,
};
use crate::animation_editors::editor_field_path::FieldPath;
use crate::animation_editors::editor_geometry::{
    EditorGeometry, channel_icon_width_points, channel_indent_points, channel_no_expand_pad_points,
    channel_text_drop_points, colour_band_visibility_offset_points, colour_band_width_points,
    group_colour_rect_width_points, rename_least_width_points, scroll_bar_width_points, slider_width_points,
};
use crate::animation_editors::editor_painter::EditorPainter;

const GROUP_COLOUR_MARGIN_POINTS: f32 = 2.0;
const NAME_OFFSET_POINTS: f32 = 3.0;
const RENAME_MARGIN_POINTS: f32 = 3.0;
const SOLO_PADDING_FACTOR: f32 = 0.2;
const SOLO_TOOLTIP: &str = "NLA Track is the only one evaluated in this animation data-block, with all others muted";
const HIDDEN_BAND_ALPHA: f32 = 0.3;

struct RowParts {
    expand: Option<PointRect>,
    type_icon: Option<PointRect>,
    colour: Option<PointRect>,
    visibility: Option<PointRect>,
    name: PointRect,
    group_colour: Option<PointRect>,
    slider: Option<PointRect>,
    toggles: Vec<(ChannelToggle, PointRect)>,
    push_down: Option<PointRect>,
}

fn type_icon_of(kind: ChannelLineKind) -> Option<&'static str> {
    match kind {
        ChannelLineKind::Owner => Some(OWNER_TYPE_ICON),
        ChannelLineKind::Action | ChannelLineKind::NlaAction => Some(ACTION_TYPE_ICON),
        ChannelLineKind::ShapeKey => Some(SHAPE_KEY_TYPE_ICON),
        ChannelLineKind::StrokeData => Some(STROKE_DATA_TYPE_ICON),
        ChannelLineKind::LayerGroup => Some(LAYER_GROUP_TYPE_ICON),
        ChannelLineKind::Summary
        | ChannelLineKind::Group
        | ChannelLineKind::Curve
        | ChannelLineKind::Layer
        | ChannelLineKind::NlaTrack => None,
    }
}

fn shows_visibility_toggle(editor: AnimationEditorKind, line: &ChannelLine) -> bool {
    editor.uses_values() && matches!(line.kind, ChannelLineKind::Curve | ChannelLineKind::Group)
}

fn setting_toggles_of(editor: AnimationEditorKind, line: &ChannelLine) -> Vec<ChannelToggle> {
    let in_nla = editor == AnimationEditorKind::NonlinearAnimation;

    match line.kind {
        ChannelLineKind::Summary | ChannelLineKind::Action | ChannelLineKind::NlaAction => Vec::new(),
        ChannelLineKind::Owner | ChannelLineKind::StrokeData => {
            if in_nla {
                vec![ChannelToggle::Mute]
            } else {
                Vec::new()
            }
        }
        ChannelLineKind::NlaTrack => {
            let mut toggles = vec![ChannelToggle::Solo];

            if line.shows_track_settings() {
                toggles.extend([ChannelToggle::Protect, ChannelToggle::Mute]);
            }

            toggles
        }
        ChannelLineKind::LayerGroup => vec![ChannelToggle::Protect],
        ChannelLineKind::Group | ChannelLineKind::Curve | ChannelLineKind::ShapeKey | ChannelLineKind::Layer => {
            vec![ChannelToggle::Protect, ChannelToggle::Mute]
        }
    }
}

fn left_pad_points(line: &ChannelLine) -> f32 {
    if line.is_expandable() || matches!(line.kind, ChannelLineKind::Curve | ChannelLineKind::Layer) {
        return 0.0;
    }

    channel_no_expand_pad_points()
}

fn right_inset_points(editor: AnimationEditorKind, line: &ChannelLine) -> f32 {
    let scrolled_kind = matches!(line.kind, ChannelLineKind::Curve | ChannelLineKind::Group);

    if editor.uses_values() && scrolled_kind { scroll_bar_width_points() } else { 0.0 }
}

fn row_parts_of(editor: AnimationEditorKind, line: &ChannelLine, row: PointRect, shows_slider: bool) -> RowParts {
    let icon_cell = channel_icon_width_points();
    let band_width = colour_band_width_points();
    let group_rect_width = group_colour_rect_width_points();
    let mut left = row.x + left_pad_points(line) + line.depth as f32 * channel_indent_points();
    let expand = line.is_expandable().then(|| {
        let rect = PointRect::new(left, row.y, icon_cell, row.height);

        left += icon_cell;

        rect
    });
    let type_icon = type_icon_of(line.kind).map(|_| {
        let rect = PointRect::new(left, row.y, icon_cell, row.height);

        left += icon_cell;

        rect
    });
    let strip_height = (row.height - 2.0 * GROUP_COLOUR_MARGIN_POINTS).max(0.0);
    let colour = line.colour.map(|_| {
        let rect = PointRect::new(left, row.y + GROUP_COLOUR_MARGIN_POINTS, band_width, strip_height);

        left += colour_band_visibility_offset_points();

        rect
    });
    let visibility = shows_visibility_toggle(editor, line).then(|| {
        let rect = PointRect::new(left, row.y, icon_cell, row.height);

        left += icon_cell;

        rect
    });

    let mut right = row.max_x() - right_inset_points(editor, line);
    let mut toggles = Vec::new();
    let mut push_down = None;
    let group_colour = line.group_colour.map(|_| {
        let rect = PointRect::new(
            right - group_rect_width - GROUP_COLOUR_MARGIN_POINTS,
            row.y + GROUP_COLOUR_MARGIN_POINTS,
            group_rect_width,
            strip_height,
        );

        right -= group_rect_width + 2.0 * GROUP_COLOUR_MARGIN_POINTS;

        rect
    });

    if line.kind == ChannelLineKind::NlaAction {
        if line.can_push_down {
            right -= icon_cell;
            push_down = Some(PointRect::new(right, row.y, icon_cell, row.height));
        }
    } else {
        for setting in &setting_toggles_of(editor, line) {
            right -= icon_cell;
            toggles.push((*setting, PointRect::new(right, row.y, icon_cell, row.height)));

            if *setting == ChannelToggle::Solo {
                right -= SOLO_PADDING_FACTOR * icon_cell;
            }
        }
    }

    let slider_width = slider_width_points();
    let slider = (shows_slider && line.slider.is_some()).then(|| {
        let rect = PointRect::new(right - slider_width, row.y + 1.0, slider_width, row.height - 2.0);

        right = rect.x;

        rect
    });
    let name_left = left + NAME_OFFSET_POINTS;

    RowParts {
        expand,
        type_icon,
        colour,
        visibility,
        name: PointRect::new(name_left, row.y, (right - name_left).max(0.0), row.height),
        group_colour,
        slider,
        toggles,
        push_down,
    }
}

pub fn row_rect(geometry: &EditorGeometry, index: usize, scroll_points: f32) -> PointRect {
    let list = geometry.channel_list;

    PointRect::new(
        list.x,
        geometry.row_top(index, scroll_points),
        (list.width - 1.0).max(0.0),
        geometry.row_height_points,
    )
}

fn rename_rect_of(name: PointRect, row: PointRect) -> PointRect {
    let width = (row.max_x() - name.x - RENAME_MARGIN_POINTS).max(rename_least_width_points());

    PointRect::new(name.x, row.y, width, row.height)
}

pub fn rename_target_of(
    snapshot: &AnimationEditorsSnapshot,
    editor: AnimationEditorKind,
    line: &ChannelLine,
    row: PointRect,
) -> HitTarget {
    let shows_slider = editor == AnimationEditorKind::DopeSheet && snapshot.display.show_sliders;
    let path = FieldPath::ChannelName { channel: line.key.clone() }.path();

    HitTarget {
        rect: rename_rect_of(row_parts_of(editor, line, row, shows_slider).name, row),
        widget: widget_id_of(&path),
        kind: WidgetKind::TextField,
        control_id: path.clone(),
        tooltip: Some("Name".to_owned()),
        action: HitAction::SetProperty {
            field: path.into(),
            control: PropertyControl::Text,
            current: ShownValue::Text(line.editable_name.clone().unwrap_or_default()),
            element: None,
        },
        enabled: true,
        ..HitTarget::default()
    }
}

fn name_colour_of(line: &ChannelLine) -> Rgba {
    if line.error.is_some() {
        return ERROR_TEXT;
    }

    let colour = if line.selected { channel_text_selected() } else { channel_text() };

    if line.muted { with_alpha(colour, DISABLED_ALPHA) } else { colour }
}

pub struct ChannelListFrame<'frame> {
    pub geometry: &'frame EditorGeometry,
    pub editor: AnimationEditorKind,
    pub snapshot: &'frame AnimationEditorsSnapshot,
    pub scroll_points: f32,
    pub renaming: Option<&'frame str>,
}

pub fn lay_out_channel_list(painter: &mut EditorPainter<'_>, frame: &ChannelListFrame<'_>) {
    let geometry = frame.geometry;
    let list = geometry.channel_list;
    if list.width <= 0.0 || list.height <= 0.0 {
        return;
    }

    painter.push_flat_box(list, channel_list_back());
    painter.push_vertical_line(list.max_x() - 0.5, list.y, list.max_y(), 1.0, region_edge());

    let rows_clip = PointRect::new(list.x, geometry.rows.y, list.width - 1.0, geometry.rows.height);

    painter.push_clip(rows_clip);
    for index in geometry.visible_rows(frame.snapshot.channels.len(), frame.scroll_points) {
        let line = &frame.snapshot.channels[index];
        place_row(painter, frame, line, row_rect(geometry, index, frame.scroll_points));
    }

    painter.pop_clip();
}

fn place_channel_action(
    painter: &mut EditorPainter<'_>,
    command: AnimationEditorCommand,
    icon: &str,
    tooltip: &str,
    cell: PointRect,
) {
    painter.place_table_control(ICON_ACTION, &[("icon", icon), ("tooltip", tooltip)], Some(command.into()), cell);
}

fn place_row(painter: &mut EditorPainter<'_>, frame: &ChannelListFrame<'_>, line: &ChannelLine, row: PointRect) {
    let shows_slider = frame.editor == AnimationEditorKind::DopeSheet && frame.snapshot.display.show_sliders;
    let parts = row_parts_of(frame.editor, line, row, shows_slider);

    painter.push_flat_box(row, row_background_of(line));
    if line.selected {
        painter.push_flat_box(row, selected_row_colour());
    }
    if let (Some(cell), Some(icon)) = (parts.type_icon, type_icon_of(line.kind)) {
        painter.push_icon(cell, icon, CHANNEL_ICON);
    }
    if let Some(cell) = parts.visibility {
        let command =
            AnimationEditorCommand::FlipChannelSetting { channel: line.key.clone(), setting: ChannelToggle::Hide };
        let icon = if line.hidden { HIDDEN_ICON } else { VISIBLE_ICON };

        place_channel_action(painter, command, icon, "F-Curve visibility in Graph Editor", cell);
    }
    if let Some(cell) = parts.expand {
        let command =
            AnimationEditorCommand::FlipChannelSetting { channel: line.key.clone(), setting: ChannelToggle::Expand };
        let icon = if line.expanded { EXPANDED_ICON } else { COLLAPSED_ICON };
        let tooltip = if line.expanded { "Collapse" } else { "Expand" };

        place_channel_action(painter, command, icon, tooltip, cell);
    }
    if let (Some(rect), Some(colour)) = (parts.colour, line.colour) {
        let band = if line.hidden { with_alpha(colour, HIDDEN_BAND_ALPHA) } else { colour };

        painter.push_flat_box(rect, band);
    }
    if let (Some(rect), Some(colour)) = (parts.group_colour, line.group_colour) {
        painter.push_flat_box(rect, colour);
    }
    if let (Some(rect), Some(slider)) = (parts.slider, &line.slider) {
        painter.show_value(&slider.path, ShownValue::Real(slider.shown_value));
        painter.place_table_control(CHANNEL_SLIDER, &[("path", slider.path.as_str())], None, rect);
    }
    if let Some(cell) = parts.push_down {
        let command = AnimationEditorCommand::PushDown { channel: line.key.clone() };
        let tooltip = "Push action down on to the NLA stack as a new strip";

        place_channel_action(painter, command, PUSH_DOWN_ICON, tooltip, cell);
    }

    for (setting, cell) in &parts.toggles {
        let (icon, tooltip) = match setting {
            ChannelToggle::Protect => (if line.locked { LOCKED_ICON } else { UNLOCKED_ICON }, "Lock"),
            ChannelToggle::Solo => (SOLO_ICON, SOLO_TOOLTIP),
            _ => (if line.muted { MUTED_ICON } else { UNMUTED_ICON }, "Mute"),
        };
        let command = AnimationEditorCommand::FlipChannelSetting { channel: line.key.clone(), setting: *setting };

        place_channel_action(painter, command, icon, tooltip, *cell);
    }

    if frame.renaming == Some(line.key.as_str()) {
        let target = rename_target_of(frame.snapshot, frame.editor, line, row);

        if let HitAction::SetProperty { field: path, current, .. } = &target.action {
            painter.show_value(path, current.clone());
            painter.place_table_control(TEXT_FIELD, &[("path", path.path()), ("tooltip", "Name")], None, target.rect);
        }
    } else {
        let baseline_y = row.y + 0.5 * row.height + channel_text_drop_points();

        painter.push_clipped_text_at(&line.name, parts.name, baseline_y, name_colour_of(line));
    }
}
